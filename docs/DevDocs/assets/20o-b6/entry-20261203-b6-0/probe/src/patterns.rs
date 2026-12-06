use regex_automata::{
    Input,
    nfa::thompson::{NFA, pikevm::PikeVM},
};
use regex_syntax::{
    ast::{
        self, AssertionKind, Ast, ClassSet, ClassSetItem, ErrorKind, Flag, Flags, FlagsItemKind,
        GroupKind, RepetitionKind, RepetitionRange,
    },
    hir::{Hir, Look, translate::Translator},
};

const PATTERN_LIMIT: usize = 4096;
const STATES_LIMIT: usize = 2048;
const NFA_LIMIT: usize = 262144;
const SEARCH_WORK: usize = 16777216;
const REPLACE_WORK: usize = 67108864;
const MATCH_LIMIT: usize = 1024;
const LIMIT: &str = "REGEX_LIMIT_EXCEEDED";
const INVALID: &str = "REGEX_INVALID_PATTERN";
const UNSUPPORTED: &str = "REGEX_UNSUPPORTED_SYNTAX";

fn flags(flags: &Flags) -> Result<(), &'static str> {
    if flags.items.iter().all(|item| {
        matches!(
            item.kind,
            FlagsItemKind::Negation
                | FlagsItemKind::Flag(
                    Flag::CaseInsensitive | Flag::MultiLine | Flag::DotMatchesNewLine
                )
        )
    }) {
        Ok(())
    } else {
        Err(UNSUPPORTED)
    }
}

fn simple_class(set: &ClassSet) -> bool {
    fn simple_item(item: &ClassSetItem) -> bool {
        match item {
            ClassSetItem::Bracketed(_) => false,
            ClassSetItem::Union(items) => items.items.iter().all(simple_item),
            _ => true,
        }
    }
    match set {
        ClassSet::Item(item) => simple_item(item),
        ClassSet::BinaryOp(_) => false,
    }
}

fn admit(ast: &Ast, in_repeat: bool) -> Result<(), &'static str> {
    match ast {
        Ast::Flags(set) => flags(&set.flags)?,
        Ast::Group(group) => {
            match &group.kind {
                GroupKind::CaptureIndex(index) if *index > 16 => return Err(LIMIT),
                GroupKind::CaptureName { .. } => return Err(UNSUPPORTED),
                GroupKind::NonCapturing(group_flags) => flags(group_flags)?,
                GroupKind::CaptureIndex(_) => {}
            }
            admit(&group.ast, in_repeat)?;
        }
        Ast::Repetition(rep) => {
            if in_repeat {
                return Err(UNSUPPORTED);
            }
            let greatest = match rep.op.kind {
                RepetitionKind::Range(
                    RepetitionRange::Exactly(max)
                    | RepetitionRange::AtLeast(max)
                    | RepetitionRange::Bounded(_, max),
                ) => max,
                _ => 0,
            };
            if greatest > 1024 {
                return Err(LIMIT);
            }
            admit(&rep.ast, true)?;
        }
        Ast::Concat(concat) => {
            for child in &concat.asts {
                admit(child, in_repeat)?;
            }
        }
        Ast::Alternation(alt) => {
            for child in &alt.asts {
                admit(child, in_repeat)?;
            }
        }
        Ast::ClassBracketed(class) if !simple_class(&class.kind) => return Err(UNSUPPORTED),
        Ast::Assertion(assertion)
            if !matches!(
                assertion.kind,
                AssertionKind::StartLine
                    | AssertionKind::EndLine
                    | AssertionKind::StartText
                    | AssertionKind::EndText
                    | AssertionKind::WordBoundary
                    | AssertionKind::NotWordBoundary
            ) =>
        {
            return Err(UNSUPPORTED);
        }
        _ => {}
    }
    Ok(())
}

fn compile(source: &str, full: bool) -> Result<PikeVM, &'static str> {
    if source.len() > PATTERN_LIMIT {
        return Err(LIMIT);
    }
    let ast = ast::parse::ParserBuilder::new()
        .nest_limit(32)
        .build()
        .parse(source)
        .map_err(|error| match error.kind() {
            ErrorKind::UnsupportedBackreference | ErrorKind::UnsupportedLookAround => UNSUPPORTED,
            ErrorKind::NestLimitExceeded(_) => LIMIT,
            _ => INVALID,
        })?;
    admit(&ast, false)?;
    let mut hir = Translator::new()
        .translate(source, &ast)
        .map_err(|_| INVALID)?;
    if full {
        hir = Hir::concat(vec![Hir::look(Look::Start), hir, Hir::look(Look::End)]);
    }
    let nfa = NFA::compiler()
        .configure(NFA::config().nfa_size_limit(Some(NFA_LIMIT)))
        .build_from_hir(&hir)
        .map_err(|error| {
            if error.size_limit().is_some() {
                LIMIT
            } else {
                INVALID
            }
        })?;
    if nfa.states().len() > STATES_LIMIT || nfa.memory_usage() > NFA_LIMIT {
        return Err(LIMIT);
    }
    PikeVM::builder().build_from_nfa(nfa).map_err(|_| INVALID)
}

fn scalar_spans(re: &PikeVM, text: &str) -> Vec<i64> {
    let mut cache = re.create_cache();
    let mut caps = re.create_captures();
    re.captures(&mut cache, text, &mut caps);
    if !caps.is_match() {
        return Vec::new();
    }
    caps.iter()
        .flat_map(|group| match group {
            Some(span) => [
                text[..span.start].chars().count() as i64,
                text[..span.end].chars().count() as i64,
            ],
            None => [-1, -1],
        })
        .collect()
}

fn replace(
    re: &PikeVM,
    text: &str,
    fragments: &[Result<&str, usize>],
) -> Result<String, &'static str> {
    let mut cache = re.create_cache();
    let mut caps = re.create_captures();
    let mut out = String::new();
    let slots = re.get_nfa().group_info().slot_len();
    let mut cursor = 0;
    let mut copied = 0;
    let mut count = 0;
    let mut total = 0;
    while cursor <= text.len() {
        let work = re.get_nfa().states().len() * slots * (text.len() - cursor + 1);
        total += work;
        if work > SEARCH_WORK || total > REPLACE_WORK {
            return Err(LIMIT);
        }
        re.captures(
            &mut cache,
            Input::new(text).span(cursor..text.len()),
            &mut caps,
        );
        let Some(found) = caps.get_match() else { break };
        count += 1;
        if count > MATCH_LIMIT {
            return Err(LIMIT);
        }
        out.push_str(&text[copied..found.start()]);
        for fragment in fragments {
            match fragment {
                Ok(literal) => out.push_str(literal),
                Err(group) => {
                    if let Some(span) = caps.get_group(*group) {
                        out.push_str(&text[span.range()]);
                    }
                }
            }
        }
        copied = found.end();
        cursor = found.end();
        if found.is_empty() {
            let Some(next) = text[cursor..].chars().next() else {
                break;
            };
            cursor += next.len_utf8();
        }
    }
    out.push_str(&text[copied..]);
    Ok(out)
}

pub fn run() {
    for pattern in [
        r"(a)\1",
        "(?<=x)y",
        "(?=a)",
        "(a+)+",
        "ab**",
        "(?:ab?){2}",
        "(?u:a)",
        "(?P<word>a)",
        "[a&&b]",
        r"\b{start}",
        r"\p{XiaoFake}",
        "[",
        "a{1025}",
        r"\pL{1024}",
    ] {
        let error = compile(pattern, false).unwrap_err();
        println!("V|pike|reject|{pattern:?} {error}");
    }
    for (label, pattern) in [
        ("pattern-at", "(?:)".repeat(1024)),
        ("pattern-over", "a".repeat(4097)),
        (
            "depth-32",
            format!("{}x{}", "(?:".repeat(32), ")".repeat(32)),
        ),
        (
            "depth-33",
            format!("{}x{}", "(?:".repeat(33), ")".repeat(33)),
        ),
        ("groups-16", "(a)".repeat(16)),
        ("groups-17", "(a)".repeat(17)),
        ("repeat-1024", "a{1024}".to_owned()),
        ("repeat-1025", "a{1025}".to_owned()),
    ] {
        println!(
            "V|pike|boundary|{label} {:?}",
            compile(&pattern, false).map(|_| ())
        );
    }
    for (pattern, text) in [
        (r"\p{Script=Greek}+", "x Ωμ y"),
        (r"(?i:k)", "K"),
        (r"\d", "𝟙"),
        (r"[0-9]", "𝟙"),
        (r"[[:alpha:]]", "猫"),
        (r"(?i:ß)", "SS"),
        (r"\s", "\u{2003}"),
        (r"\b\w+\b", " 猫 "),
        (r"\p{Age=16.0}", "\u{1c89}"),
        (r"(?m)^.$", "X\r\nY\n"),
        (r"(?s).", "\n"),
        (r"X$", "X\n"),
        (r"a|aa", "aa"),
        (r"a+?", "aa"),
        (r"(a)?(b*)", "b"),
        (r"(ab)+", "abab"),
        ("", "🙂"),
    ] {
        let re = compile(pattern, false).unwrap();
        println!(
            "V|pike|span|{pattern:?} {text:?} {:?}",
            scalar_spans(&re, text)
        );
    }
    let tutorial = compile(r"(\p{L}+)=([0-9]+)", false).unwrap();
    let full = compile(r"(\p{L}+)=([0-9]+)", true).unwrap();
    let spans = scalar_spans(&tutorial, "🙂猫=42");
    for value in [spans[0], spans[1], spans[2], spans[3], spans[4], spans[5]] {
        println!("V|pike|tutorial|{value}");
    }
    println!(
        "V|pike|tutorial|{}",
        full.is_match(&mut full.create_cache(), "猫=42")
    );
    println!(
        "V|pike|tutorial|{}",
        full.is_match(&mut full.create_cache(), "🙂猫=42")
    );
    println!(
        "V|pike|tutorial|{}",
        replace(&tutorial, "猫=42 Ω=7", &[Err(2), Ok(":"), Err(1), Ok("$")]).unwrap()
    );
    let empty = compile("", false).unwrap();
    println!(
        "V|pike|tutorial|{}",
        replace(&empty, "猫🙂", &[Ok("-")]).unwrap()
    );
    println!("V|pike|tutorial|{}", compile("(a+)+", false).unwrap_err());
    let alternate = compile("a|aa", true).unwrap();
    println!(
        "V|pike|alternate-full|{}",
        alternate.is_match(&mut alternate.create_cache(), "aa")
    );
    let single = compile("a", false).unwrap();
    println!(
        "V|pike|replace-1024|{}",
        replace(&single, &"a".repeat(1024), &[Ok("b")])
            .unwrap()
            .len()
    );
    println!(
        "V|pike|replace-1025|{}",
        replace(&single, &"a".repeat(1025), &[Ok("b")]).unwrap_err()
    );
    let pathological = compile("a.*z|a", false).unwrap();
    println!(
        "V|pike|replace-work|{}",
        replace(&pathological, &"a".repeat(32768), &[Ok("b")]).unwrap_err()
    );
    for pattern in [r"\p{L}+", "(?:a|aa)+z", "a{1024}"] {
        let re = compile(pattern, false).unwrap();
        let cache = re.create_cache();
        println!(
            "S|pike|{pattern:?}|states={} slots={} nfa={} cache={}",
            re.get_nfa().states().len(),
            re.get_nfa().group_info().slot_len(),
            re.get_nfa().memory_usage(),
            cache.memory_usage()
        );
        for length in [4096, 16384, 65536, 262144] {
            let text = "a".repeat(length);
            let mut cache = re.create_cache();
            let start = std::time::Instant::now();
            let matched = re.is_match(&mut cache, &text);
            println!(
                "M|pike|{pattern:?}|{length} {matched} {} ns",
                start.elapsed().as_nanos()
            );
        }
    }
    let samples = [
        "a", "猫", ".", "?", "+", "(", ")", "[", "]", "|", "\\", "{", "1", "}",
    ];
    let mut random = 0x256de619872c91e9_u64;
    let mut accepted = 0;
    for _ in 0..2048 {
        let mut pattern = String::new();
        for _ in 0..8 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            pattern.push_str(samples[(random % samples.len() as u64) as usize]);
        }
        if let Ok(re) = compile(&pattern, false) {
            let text = "x猫e\u{301}😀x";
            let mut cache = re.create_cache();
            let mut caps = re.create_captures();
            re.captures(&mut cache, text, &mut caps);
            for span in caps.iter().flatten() {
                assert!(text.is_char_boundary(span.start) && text.is_char_boundary(span.end));
            }
            accepted += 1;
        }
    }
    println!("V|pike|bounded-fuzz|2048 {accepted}");
}
