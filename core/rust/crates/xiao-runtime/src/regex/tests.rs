//! 冻结表、匹配和替换向量，以及共享安全点和分配验收。

use std::time::{Duration, Instant};

use serde_json::Value;
use xiao_runtime_abi::native_control::Interruption;

use super::pattern::{MAX_NESTING, MAX_NFA_BYTES, MAX_NFA_STATES, MAX_PATTERN, MAX_REPEAT};
use super::replacement::{MAX_MATCHES, MAX_OUTPUT, MAX_REPLACE_WORK, MAX_TEMPLATE};
use super::*;
use crate::allocation_testing::{StringAllocationFailure, heap_observation::HeapCallScope};

const INVALID_PATTERN: &str = "REGEX_INVALID_PATTERN";
const UNSUPPORTED_SYNTAX: &str = "REGEX_UNSUPPORTED_SYNTAX";
const INVALID_REPLACEMENT: &str = "REGEX_INVALID_REPLACEMENT";
const LIMIT_EXCEEDED: &str = "REGEX_LIMIT_EXCEEDED";
const CACHE_ACCEPTANCE_BYTES: usize = 2_097_152;

fn ready() -> std::result::Result<(), Interruption> {
    Ok(())
}

fn string(text: impl Into<String>) -> StringHandle {
    StringHandle::new(text).unwrap()
}

fn program(source: &str) -> RegexProgram {
    compile(&string(source), ready).unwrap_or_else(|error| panic!("{source:?}: {error:?}"))
}

fn raw<T>(compiled: &RegexProgram, read: impl FnOnce(&Program) -> T) -> T {
    compiled
        .0
        .with_payload(RuntimeTypeTag::RegexProgram, read)
        .unwrap()
}

fn integers(array: ArrayHandle) -> Vec<i64> {
    array
        .with_elements(|elements| {
            elements
                .iter()
                .map(|value| match value {
                    RuntimeValue::Int(value) => *value,
                    value => panic!("正则区间元素不是整数: {value:?}"),
                })
                .collect()
        })
        .unwrap()
}

fn replace(compiled: &RegexProgram, text: &str, template: &str) -> Result<String, Interruption> {
    Ok(compiled
        .replace_all(&string(text), &string(template), ready)?
        .to_string()?)
}

fn runtime_error<T: std::fmt::Debug>(result: Result<T, Interruption>) -> RuntimeError {
    match result.unwrap_err() {
        Failure::Runtime(error) => error,
        failure => panic!("预期 Runtime 错误，实际 {failure:?}"),
    }
}

fn assert_limit<T: std::fmt::Debug>(result: Result<T, Interruption>, reason: &str) {
    let error = runtime_error(result);
    assert_eq!(error.code(), LIMIT_EXCEEDED, "{error:?}");
    assert_eq!(error.kind(), RuntimeErrorKind::Resource);
    assert!(error.message().contains(reason), "{error:?}");
}

fn assert_interrupted<T>(result: Result<T, Interruption>, expected: Interruption) {
    match result {
        Err(Failure::Interrupted(reason)) => assert_eq!(reason.code(), expected.code()),
        _ => panic!("预期根中断 {}", expected.code()),
    }
}

#[test]
fn frozen_manifest_and_error_identities() {
    let manifest: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/freeze.json"
    )))
    .unwrap();
    let limits = manifest["regex"]["limits"].as_object().unwrap();
    let expected = [
        ("pattern_utf8", MAX_PATTERN as u64),
        ("nfa_bytes_each", MAX_NFA_BYTES as u64),
        ("nfa_states_each", MAX_NFA_STATES as u64),
        ("ast_nesting", u64::from(MAX_NESTING)),
        ("capture_groups", MAX_GROUPS as u64),
        ("counted_repetition_endpoint", u64::from(MAX_REPEAT)),
        ("text_utf8", MAX_TEXT as u64),
        ("replacement_utf8", MAX_TEMPLATE as u64),
        ("replacement_result_utf8", MAX_OUTPUT as u64),
        ("work_per_search", MAX_SEARCH_WORK),
        ("replace_work", MAX_REPLACE_WORK),
        ("replace_matches", MAX_MATCHES as u64),
    ];
    assert_eq!(limits.len(), expected.len());
    for (name, maximum) in expected {
        assert_eq!(limits[name]["max"], maximum, "{name}");
        assert_eq!(limits[name]["error"], LIMIT_EXCEEDED, "{name}");
    }
    assert_eq!(
        manifest["regex"]["search_cache_acceptance_bytes"],
        CACHE_ACCEPTANCE_BYTES
    );
    assert_eq!(manifest["regex"]["unicode_version"], "16.0.0");
    assert_eq!(
        manifest["common"]["checkpoint_bytes"],
        crate::operation_control::CHECKPOINT_BYTES
    );
    assert_eq!(
        manifest["common"]["checkpoint_items"],
        crate::operation_control::CHECKPOINT_NODES
    );
    assert_eq!(
        manifest["common"]["root_cancel_code"],
        Interruption::Cancelled.code()
    );
    assert_eq!(
        manifest["common"]["root_deadline_code"],
        Interruption::Deadline.code()
    );

    let compiled = program("x");
    let wrong_payload = RegexProgram(string("x").into_strong_handle());
    let input = string("x");
    let template = string("y");
    let allocation = StringAllocationFailure::after(0);
    let failed_output = runtime_error(compiled.replace_all(&input, &template, ready));
    assert!(allocation.was_triggered());
    drop(allocation);
    let errors = [
        (
            runtime_error(compile(&string("["), ready)),
            INVALID_PATTERN,
            RuntimeErrorKind::Other,
            "Error",
        ),
        (
            runtime_error(compile(&string(r"\1"), ready)),
            UNSUPPORTED_SYNTAX,
            RuntimeErrorKind::Other,
            "Error",
        ),
        (
            runtime_error(replace(&compiled, "", "$")),
            INVALID_REPLACEMENT,
            RuntimeErrorKind::Other,
            "Error",
        ),
        (
            runtime_error(compile(&string("x{1025}"), ready)),
            LIMIT_EXCEEDED,
            RuntimeErrorKind::Resource,
            "ResourceError",
        ),
        (
            runtime_error(wrong_payload.find(&string("x"), || Err(Interruption::Cancelled))),
            "X06-RUNTIME-002",
            RuntimeErrorKind::Type,
            "TypeError",
        ),
        (
            failed_output,
            "X06-RUNTIME-011",
            RuntimeErrorKind::Resource,
            "ResourceError",
        ),
    ];
    for (error, code, kind, name) in errors {
        assert_eq!(error.code(), code);
        assert_eq!(error.kind(), kind);
        let entry = manifest["error_codes"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["code"] == code)
            .unwrap();
        assert_eq!(entry["kind"], name);
    }
}

#[test]
fn dialect_rejects_in_parse_and_ast_order() {
    for source in [
        r"(a)\1",
        r"\0",
        r"\9",
        "(?=x)",
        "(?!x)",
        "(?<=x)",
        "(?<!x)",
        "(?P<x>a)",
        "(?<x>a)",
        "(a+)+",
        "ab**",
        "a?++",
        "(?:ab?){2}",
        "[a[b]]",
        "[a&&b]",
        "[a--b]",
        "[a~~b]",
        r"\b{start}",
        r"\b{end-half}",
        r"\<",
        r"\>",
        "(?u:a)",
        "(?-u:a)",
        "(?U)a",
        "(?R)a",
        "(?x:a)",
        "(?u:a)b{1025}",
        "(?u:a)\\p{XiaoFake}",
    ] {
        let result = runtime_error(compile(&string(source), ready));
        assert_eq!(result.code(), UNSUPPORTED_SYNTAX, "{source:?}");
    }
    for source in [
        "[",
        "[z-a]",
        r"\p{XiaoFake}",
        r"\p{Script=XiaoFake}",
        r"\q",
        r"\x{110000}",
        "(?q:a)",
        "a{4294967296}",
        "a{3,2}",
        "(?u:a)(",
    ] {
        assert_eq!(
            runtime_error(compile(&string(source), ready)).code(),
            INVALID_PATTERN,
            "{source:?}"
        );
    }
    assert_limit(compile(&string("b{1025}(?u:a)"), ready), "量词端点");
    assert_limit(compile(&string("b{1025}\\p{XiaoFake}"), ready), "量词端点");
    assert_limit(
        compile(&string("[".repeat(MAX_PATTERN + 1)), ready),
        "模式字节",
    );
}

#[test]
fn pattern_depth_groups_and_counted_repetition_limits() {
    let source = "(?:)".repeat(1_023) + "🙂";
    assert_eq!(source.len(), MAX_PATTERN);
    assert!(
        program(&source)
            .is_full_match(&string("🙂"), ready)
            .unwrap()
    );
    assert_limit(compile(&string(source + "x"), ready), "模式字节");

    let nested = |depth| "(?:".repeat(depth) + "x" + &")".repeat(depth);
    assert!(
        program(&nested(32))
            .is_full_match(&string("x"), ready)
            .unwrap()
    );
    assert_limit(compile(&string(nested(33)), ready), "解析深度");
    let compiled = program(&"(x)".repeat(16));
    assert_eq!(
        compiled
            .captures(&string("x".repeat(16)), ready)
            .unwrap()
            .len(),
        34
    );
    assert_limit(compile(&string("(x)".repeat(17)), ready), "捕获组数");

    for source in ["a{1024}", "a{1024,}", "a{1023,1024}"] {
        assert!(
            program(source)
                .is_full_match(&string("a".repeat(1024)), ready)
                .unwrap()
        );
    }
    for source in ["a{1025}", "a{1025,}", "a{0,1025}"] {
        assert_limit(compile(&string(source), ready), "量词端点");
    }
}

#[test]
fn nfa_byte_and_state_limits() {
    let compiled = program("a{1024}a{1019}");
    raw(&compiled, |program| {
        for re in [&program.search, &program.full] {
            assert_eq!(re.get_nfa().states().len(), MAX_NFA_STATES);
            assert!(re.get_nfa().memory_usage() <= MAX_NFA_BYTES);
        }
    });
    assert_limit(compile(&string("a{1024}a{1020}"), ready), "NFA 状态数");
    assert_limit(compile(&string(r"\Aa{1024}a{1020}"), ready), "NFA 状态数");
    assert_limit(compile(&string(r"\pL{1024}"), ready), "NFA 编译字节");
    assert!(check_limit(MAX_NFA_BYTES, MAX_NFA_BYTES, "NFA 字节").is_ok());
    assert_limit(
        check_limit(MAX_NFA_BYTES + 1, MAX_NFA_BYTES, "NFA 字节").map_err(Into::into),
        "NFA 字节",
    );
}

#[test]
fn leftmost_first_capture_slots_and_scalar_boundaries() {
    for (source, text, expected) in [
        ("b|ab", "🙂ab", &[1, 3][..]),
        ("a|aa", "猫aa", &[1, 2]),
        ("aa|a", "猫aa", &[1, 3]),
        ("a+", "猫aaa", &[1, 4]),
        ("a+?", "猫aaa", &[1, 2]),
        ("a{1,3}?", "猫aaa", &[1, 2]),
        ("", "🙂", &[0, 0]),
        ("\\z", "猫🙂", &[2, 2]),
        ("z", "猫🙂", &[]),
    ] {
        assert_eq!(
            integers(program(source).find(&string(text), ready).unwrap()),
            expected,
            "{source}"
        );
    }
    for (source, text, expected) in [
        (r"(\pL+)=([0-9]+)", "🙂猫=42", &[1, 5, 1, 2, 3, 5][..]),
        ("(a)?(b*)", "b", &[0, 1, -1, -1, 0, 1]),
        ("(a)?(b*)", "猫", &[0, 0, -1, -1, 0, 0]),
        ("(ab)+", "🙂abab", &[1, 5, 3, 5]),
        ("((a)|(b))+", "ab", &[0, 2, 1, 2, 0, 1, 1, 2]),
        ("(a){0}(猫)(x){0}", "猫", &[0, 1, -1, -1, 0, 1, -1, -1]),
        ("(a){0}", "a", &[0, 0, -1, -1]),
        ("(猫)", "🙂", &[]),
    ] {
        assert_eq!(
            integers(program(source).captures(&string(text), ready).unwrap()),
            expected,
            "{source}"
        );
    }
}

#[test]
fn unicode_properties_case_folding_and_no_normalization() {
    for (source, text, expected) in [
        (r"\p{Script=Greek}+", "x Ωμ y", &[2, 4][..]),
        (r"\p{sc=Grek}+", "🙂Ω", &[1, 2]),
        (r"\PL", "猫🙂", &[1, 2]),
        (r"\P{Nd}", "𝟙猫", &[1, 2]),
        (r"\d", "𝟙", &[0, 1]),
        (r"\D", "𝟙A", &[1, 2]),
        (r"\s", "\u{2003}", &[0, 1]),
        (r"\S", "\u{2003}猫", &[1, 2]),
        (r"\w+", "猫e\u{301}𝟙_\u{200c}\u{200d}🙂", &[0, 7]),
        (r"\W", "猫🙂", &[1, 2]),
        (r"\b\w+\b", " 猫\u{301} ", &[1, 3]),
        (r"\B", "猫猫", &[1, 1]),
        (r"\p{Age=16.0}", "\u{1c89}", &[0, 1]),
        (r"[0-9]", "𝟙", &[]),
        (r"[[:alpha:]]", "猫", &[]),
        (r"(?i)[[:alpha:]]", "K", &[0, 1]),
        (r"[^a-c[:digit:]\d\pL]", "A٣🙂", &[2, 3]),
        (r"[\pL[:digit:]_]+", "🙂Ω1_", &[1, 4]),
        (r"(?i:k)", "K", &[0, 1]),
        (r"(?i:ß)", "SS", &[]),
        (r"(?i:ß)", "ẞ", &[0, 1]),
        ("é", "e\u{301}", &[]),
        (r"\x{1F642}\+\n", "猫🙂+\n", &[1, 4]),
    ] {
        assert_eq!(
            integers(program(source).find(&string(text), ready).unwrap()),
            expected,
            "{source:?}"
        );
    }
}

#[test]
fn global_and_scoped_flags_and_absolute_full_match() {
    for (source, text, expected) in [
        (r"(?i)k(?-i:k)(?-i)k", "Kkk", true),
        (r"(?i)k(?-i:k)(?-i)k", "KKk", false),
        (r"(?i:k)k", "KK", false),
        (r"(?s:.)(?-s:.)", "\n\r", true),
        (r"(?s).(?-s).", "\n\n", false),
        (r".", "\r", true),
        (r".", "\n", false),
        (r"^X$", "X\n", false),
        (r"(?m)^X$", "X\n", false),
        (r"(?m)^X$\n", "X\n", true),
        (r"(?m)\AX\z", "X\n", false),
        (r"(?m-s:^X$)", "X", true),
        ("a|aa", "aa", true),
        ("a|aa", "aaa", false),
        ("a+?", "aaa", true),
        ("(?:)", "", true),
        ("(?:)", "🙂", false),
    ] {
        assert_eq!(
            program(source).is_full_match(&string(text), ready).unwrap(),
            expected,
            "{source:?}"
        );
    }
    for (source, text, expected) in [
        (r"(?m)^.$", "X\r\nY\n", &[3, 4][..]),
        (r"(?m)^X\r$", "X\r\n", &[0, 2]),
        (r"(?m)(?-m:^X$)", "Y\nX", &[]),
        (r"(?m)\AX\z", "Y\nX", &[]),
        (r"X$", "X\n", &[]),
    ] {
        assert_eq!(
            integers(program(source).find(&string(text), ready).unwrap()),
            expected,
            "{source}"
        );
    }
}

#[test]
fn text_byte_and_per_search_work_limits() {
    let short = program("x");
    let at = string("🙂".repeat(MAX_TEXT / 4));
    let over = string("🙂".repeat(MAX_TEXT / 4) + "x");
    assert!(short.find(&at, ready).unwrap().is_empty());
    assert!(!short.is_full_match(&at, ready).unwrap());
    assert!(short.captures(&at, ready).unwrap().is_empty());
    assert_limit(short.find(&over, ready), "搜索文本字节");
    assert_limit(short.captures(&over, ready), "搜索文本字节");
    assert_limit(short.is_full_match(&over, ready), "搜索文本字节");
    assert_limit(
        short.replace_all(&over, &string("$"), ready),
        "搜索文本字节",
    );

    let dense = program("a{1024}a{1019}");
    let exact = string("x".repeat(4_095));
    assert!(dense.find(&exact, ready).unwrap().is_empty());
    assert!(dense.captures(&exact, ready).unwrap().is_empty());
    assert!(!dense.is_full_match(&exact, ready).unwrap());
    assert_eq!(
        dense.replace_all(&exact, &string(""), ready).unwrap().len(),
        4_095
    );
    let over = string("x".repeat(4_096));
    assert_limit(dense.find(&over, ready), "搜索工作量");
    assert_limit(dense.captures(&over, ready), "搜索工作量");
    assert_limit(dense.is_full_match(&over, ready), "搜索工作量");
    assert_limit(dense.replace_all(&over, &string(""), ready), "搜索工作量");
    assert_eq!(
        runtime_error(dense.replace_all(&over, &string("$"), ready)).code(),
        INVALID_REPLACEMENT
    );

    let omitted = program(&"(x){0}".repeat(16));
    assert_limit(
        omitted.find(&string("x".repeat(MAX_TEXT)), ready),
        "搜索工作量",
    );
}

#[test]
fn replacement_template_and_empty_progress_preserve_context() {
    let compiled = program(r"(\pL+)=([0-9]+)");
    assert_eq!(
        replace(&compiled, "猫=42 Ω=7", r"${2}:${1}$$").unwrap(),
        "42:猫$ 7:Ω$"
    );
    assert_eq!(
        replace(&program("(a)?(b)"), "b", r"${0}${1}\\${2}").unwrap(),
        r"b\\b"
    );
    assert_eq!(
        replace(&program("(x){0}(a)"), "a", r"${1}${2}").unwrap(),
        "a"
    );
    let groups = program(&"()".repeat(16));
    assert_eq!(replace(&groups, "", "${16}ok${0}").unwrap(), "ok");
    for template in [
        "$",
        "$0",
        "$1",
        "$word",
        "${}",
        "${0",
        "${-1}",
        "${+1}",
        "${1 }",
        "${01}",
        "${00}",
        "${١}",
        "${3}",
        "${9999999999999999999999999999999}",
    ] {
        assert_eq!(
            runtime_error(replace(&compiled, "没有匹配", template)).code(),
            INVALID_REPLACEMENT,
            "{template}"
        );
    }
    let input = string("没有匹配");
    {
        let same = compiled.replace_all(&input, &string("$$"), ready).unwrap();
        assert_eq!(input.strong_count(), 2);
        assert_eq!(same.strong_count(), 2);
    }
    assert_eq!(input.strong_count(), 1);

    for (source, text, expected) in [
        ("", "", "|"),
        ("", "猫🙂", "|猫|🙂|"),
        ("a*", "a", "||"),
        ("a*", "ab", "||b|"),
        (r"\A|.", "猫🙂", "|猫|"),
        (r"a|\A猫", "a猫", "|猫"),
        (r"(?m)^", "猫\r\n🙂\n", "|猫\r\n|🙂\n|"),
        (r"\b", "猫🙂Bar", "|猫|🙂|Bar|"),
        (r"$", "猫\n", "猫\n|"),
    ] {
        assert_eq!(
            replace(&program(source), text, "|").unwrap(),
            expected,
            "{source:?}"
        );
    }
}

#[test]
fn replacement_template_match_and_output_limits() {
    let compiled = program("a");
    let large = "🙂".repeat(MAX_TEMPLATE / 4);
    assert_eq!(replace(&compiled, "a", &large).unwrap(), large);
    assert_limit(
        replace(&compiled, "", &(large.clone() + "$")),
        "替换模板字节",
    );
    assert_eq!(
        replace(&compiled, &"a".repeat(MAX_MATCHES), "b").unwrap(),
        "b".repeat(MAX_MATCHES)
    );
    assert_limit(
        replace(&compiled, &"a".repeat(MAX_MATCHES + 1), "b"),
        "替换命中数",
    );

    let count = MAX_OUTPUT / MAX_TEMPLATE;
    let at = "a".repeat(count);
    let out = replace(&compiled, &at, &large).unwrap();
    assert_eq!(out.len(), MAX_OUTPUT);
    assert_eq!(out, large.repeat(count));
    assert_limit(
        replace(&compiled, &(at.clone() + "x"), &large),
        "替换结果字节",
    );
    assert_limit(replace(&compiled, &(at + "a"), &large), "替换结果字节");
}

#[test]
fn replacement_charges_the_terminal_miss_to_cumulative_work() {
    let compiled = program("aaa");
    assert_eq!(
        raw(&compiled, |program| program.search.get_nfa().states().len()),
        8
    );
    let prefix = "xaaa".repeat(31);
    let tail = "x".repeat(131_133 - prefix.len());
    let at = prefix + &tail;
    assert_eq!(
        replace(&compiled, &at, "!").unwrap(),
        "x!".repeat(31) + &tail
    );
    let over = "xaaa".repeat(30) + "aaa" + "x" + &tail;
    assert_eq!(over.len(), at.len());
    assert_limit(replace(&compiled, &over, "!"), "搜索工作量");
    assert_limit(
        replace(&program("a.*z|a"), &"a".repeat(32_768), "b"),
        "搜索工作量",
    );
}

#[test]
fn bounded_patterns_preserve_capture_order_and_utf8() {
    let symbols = [
        "a", "猫", ".", "?", "+", "(", ")", "[", "]", "|", "\\", "{", "1", "}",
    ];
    let mut random = 0x256de619872c91e9_u64;
    let mut accepted = 0;
    let input = string("x猫e\u{301}😀x");
    let identity = string("${0}");
    for _ in 0..2_048 {
        let mut source = String::new();
        for _ in 0..8 {
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            source.push_str(symbols[(random % symbols.len() as u64) as usize]);
        }
        if let Ok(compiled) = compile(&string(source), ready) {
            let first = integers(compiled.find(&input, ready).unwrap());
            let groups = integers(compiled.captures(&input, ready).unwrap());
            assert_eq!(first, groups[..first.len()]);
            for span in groups.chunks_exact(2) {
                assert!(
                    span == [-1, -1]
                        || (0 <= span[0] && span[0] <= span[1] && span[1] <= input.len() as i64)
                );
            }
            assert_eq!(
                compiled
                    .replace_all(&input, &identity, ready)
                    .unwrap()
                    .to_string()
                    .unwrap(),
                input.to_string().unwrap()
            );
            accepted += 1;
        }
    }
    assert_eq!(accepted, 164);
    println!("有界模式 2048 项，接纳 {accepted} 项");
}

#[test]
fn root_control_and_failed_publication_release_results() {
    let oversized = string("x".repeat(MAX_PATTERN + 1));
    assert_interrupted(
        compile(&oversized, || Err(Interruption::Cancelled)),
        Interruption::Cancelled,
    );
    for stop in [2, 3] {
        let mut calls = 0;
        let source = string("[");
        assert_interrupted(
            compile(&source, || {
                calls += 1;
                if calls == stop {
                    Err(Interruption::Deadline)
                } else {
                    ready()
                }
            }),
            Interruption::Deadline,
        );
        assert_eq!(calls, stop);
    }

    let compiled = program("(猫)");
    let alias = compiled.clone();
    drop(compiled);
    let input = string("猫");
    for stop in [4, 5] {
        let mut calls = 0;
        assert_interrupted(
            alias.find(&input, || {
                calls += 1;
                if calls == stop {
                    Err(Interruption::Deadline)
                } else {
                    ready()
                }
            }),
            Interruption::Deadline,
        );
    }
    let long_template = string("x".repeat(1_024) + "$bad");
    let mut calls = 0;
    assert_interrupted(
        alias.replace_all(&input, &long_template, || {
            calls += 1;
            if calls == 2 {
                Err(Interruption::Cancelled)
            } else {
                ready()
            }
        }),
        Interruption::Cancelled,
    );

    let template = string("🙂${0}");
    let heap = HeapCallScope::new();
    let allocation = StringAllocationFailure::after(0);
    let error = runtime_error(alias.replace_all(&input, &template, ready));
    assert_eq!(error.code(), "X06-RUNTIME-011");
    assert_eq!(error.kind(), RuntimeErrorKind::Resource);
    assert!(allocation.was_triggered());
    drop(error);
    drop(allocation);
    assert_eq!(heap.live_bytes(), 0);

    let mut calls = 0;
    let output = alias
        .replace_all(&input, &template, || {
            calls += 1;
            ready()
        })
        .unwrap();
    assert_eq!(output.to_string().unwrap(), "🙂猫");
    drop(output);
    let finish = calls;
    calls = 0;
    assert_interrupted(
        alias.replace_all(&input, &template, || {
            calls += 1;
            if calls == finish {
                Err(Interruption::Cancelled)
            } else {
                ready()
            }
        }),
        Interruption::Cancelled,
    );
    assert_eq!(heap.live_bytes(), 0);
    assert_eq!(
        integers(alias.captures(&input, ready).unwrap()),
        [0, 1, 0, 1]
    );
}

#[test]
fn max_legal_host_pause_and_cache() {
    let mut samples = Vec::new();
    let source = string("(?:)".repeat(1_023) + "🙂");
    let mut previous = Instant::now();
    let mut checkpoint = || {
        let now = Instant::now();
        samples.push(now.duration_since(previous));
        previous = now;
        ready()
    };
    drop(compile(&source, &mut checkpoint).unwrap());
    let pattern_pause = samples.into_iter().max().unwrap();
    let source = string("a{1024}a{1019}");
    let text = string("a".repeat(4_095));
    let mut maximum = Duration::ZERO;
    let mut previous = Instant::now();
    let mut checkpoint = || {
        let now = Instant::now();
        maximum = maximum.max(now.duration_since(previous));
        previous = now;
        ready()
    };
    let dense = compile(&source, &mut checkpoint).unwrap();
    assert_eq!(
        integers(dense.find(&text, &mut checkpoint).unwrap()),
        [0, 2_043]
    );

    let maximal = program(&("(a)".repeat(16) + "a{1024}a{971}"));
    let empty = string("");
    raw(&maximal, |program| {
        assert_eq!(program.groups, MAX_GROUPS);
        assert_eq!(program.search.get_nfa().states().len(), MAX_NFA_STATES);
        assert_eq!(program.search.get_nfa().group_info().slot_len(), 34);
    });
    let heap = HeapCallScope::new();
    assert!(maximal.captures(&empty, ready).unwrap().is_empty());
    let cache_peak = heap.peak_live_bytes();
    assert_eq!(heap.live_bytes(), 0);
    assert!(cache_peak <= CACHE_ACCEPTANCE_BYTES);
    println!(
        "最大模式字节间隔 {pattern_pause:?}，最大状态与工作量间隔 {maximum:?}，缓存路径堆峰值 {cache_peak} 字节"
    );
    if !cfg!(debug_assertions) {
        assert!(pattern_pause.max(maximum) <= Duration::from_millis(250));
    }
}

#[test]
fn large_empty_alternation_host_pause() {
    use regex_automata::nfa::thompson::{NFA, State};
    use regex_syntax::hir::{Hir, Look};

    let source = "(?:".to_owned() + &"|".repeat(4_000) + "a)z";
    let compiled = program(&source);
    let hir = regex_syntax::parse(&source).unwrap();
    let unoptimized = [
        NFA::compiler().build_from_hir(&hir).unwrap(),
        NFA::compiler()
            .build_from_hir(&Hir::concat(vec![
                Hir::look(Look::Start),
                hir,
                Hir::look(Look::End),
            ]))
            .unwrap(),
    ];
    raw(&compiled, |program| {
        for (raw, optimized) in unoptimized.iter().zip([&program.search, &program.full]) {
            let optimized = optimized.get_nfa();
            assert_eq!(raw.states().len(), optimized.states().len());
            assert!(raw.states().iter().any(|state| {
                matches!(state, State::Union { alternates } if alternates.len() == 4_001)
            }));
            assert!(optimized.states().iter().all(|state| {
                !matches!(state, State::Union { alternates } if alternates.len() > 3)
            }));
        }
    });
    assert_eq!(
        integers(compiled.find(&string("az"), ready).unwrap()),
        [0, 2]
    );
    assert!(compiled.is_full_match(&string("z"), ready).unwrap());
    assert!(compiled.is_full_match(&string("az"), ready).unwrap());
    let nested = program("(a|||(b)|)(z)");
    assert_eq!(
        integers(nested.captures(&string("bz"), ready).unwrap()),
        [0, 2, 0, 1, 0, 1, 1, 2]
    );
    assert_eq!(
        integers(nested.captures(&string("z"), ready).unwrap()),
        [0, 1, 0, 0, -1, -1, 0, 1]
    );
    assert!(
        program("(?:|||a){2}")
            .is_full_match(&string("aa"), ready)
            .unwrap()
    );
    let over = "(?:".to_owned() + &"|".repeat(1_000) + "a){20}";
    assert_limit(compile(&string(over), ready), "NFA 编译字节");

    let text = string("x".repeat(MAX_TEXT));
    let mut maximum = Duration::ZERO;
    let mut previous = Instant::now();
    let matched = compiled
        .find(&text, || {
            let now = Instant::now();
            maximum = maximum.max(now.duration_since(previous));
            previous = now;
            ready()
        })
        .unwrap();
    assert!(matched.is_empty());
    println!("空分支压力最大安全点间隔 {maximum:?}");
    if !cfg!(debug_assertions) {
        assert!(maximum <= Duration::from_millis(250));
    }
}
