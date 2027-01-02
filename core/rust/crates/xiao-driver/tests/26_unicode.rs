//! 26-UNICODE: production import, scalar boundaries and unconditional case mappings.

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use xiao_codegen_llvm::{CodegenOptions, TargetDescription, Toolchain};
use xiao_driver::{
    DriverOutcome, DriverRequest, FrontendCompiler, FrontendNativeDriver, FrontendRequest,
    FrontendVmDriver, NativeBuildRequest,
};
use xiao_intrinsics::CAPABILITY_STDOUT;
use xiao_vm::VmEvent;

#[path = "support/stdlib_evidence_native.rs"]
mod native;

const UNICODE: &str = include_str!("../../../../../stdlib/unicode.xiao");

/// Match the entire documented example and stdout, including the last newline.
fn example() -> ([(&'static str, String); 2], &'static str) {
    let page = include_str!("../../../../../docs/UseDocs/library/unicode.md");
    let source = include_str!("../../../../../tests/fixtures/docs/unicode/tutorial.xiao");
    let golden = include_str!("../../../../../tests/fixtures/docs/unicode/tutorial.stdout");
    for (language, expected) in [("xiao", source), ("text", golden)] {
        let prefix = format!("```{language}\n");
        assert_eq!(page.matches(&prefix).count(), 1);
        let body = page.split_once(&prefix).unwrap().1;
        assert_eq!(body.split_once("```").unwrap().0, expected);
    }
    (
        [
            ("std", source.to_owned()),
            ("stdlib", source.replace("import std.", "import stdlib.")),
        ],
        golden,
    )
}

/// Exercise the same module via both spellings on the VM and LLVM frontend.
#[test]
fn unicode_tutorial_vm() {
    let (sources, golden) = example();
    for (_, source) in sources {
        vm_and_llvm(&source, CAPABILITY_STDOUT, golden);
    }
}

fn vm_and_llvm(source: &str, capabilities: u64, expected: &str) {
    vm(source, capabilities, expected);
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap();
    let options = CodegenOptions::for_target(TargetDescription::host())
        .with_capabilities(capabilities)
        .unwrap();
    xiao_codegen_llvm::lower_program(&artifact.ir, &options).unwrap();
}

/// Run both tutorial spellings and the long-path selected import at O0 and O3.
#[test]
#[ignore = "requires explicit LLVM, target and runtime library"]
fn unicode_tutorial_native() {
    let (sources, golden) = example();
    let target = TargetDescription::host();
    assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
    let required = |key: &str| std::env::var_os(key).expect(key);
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let root = std::env::temp_dir().join(format!(
        "xiao-26-unicode-{}-{}",
        std::process::id(),
        stamp.as_nanos()
    ));
    fs::create_dir(&root).unwrap();
    let cases = sources
        .into_iter()
        .map(|(alias, source)| (alias, source, golden))
        .chain([
            (
                "stdlib-select",
                "from stdlib.unicode import lower\nprint(lower(\"AİΣ\" + chr(93856)))\n".to_owned(),
                "ai\u{307}σ\u{16ebb}\n",
            ),
            (
                "std-boundaries",
                r#"import std.unicode as u
print(u.category("") == "" and u.category("e" + chr(769)) == "")
print(u.is_space(chr(133)) and not u.is_space(chr(8203)))
for point in [-1, 55296, 57343, 1114112]
    try
        u.upper(chr(point))
    catch failure as TypeError
        print(error_code(failure))
"#
                .to_owned(),
                "true\ntrue\nX06-RUNTIME-012\nX06-RUNTIME-012\nX06-RUNTIME-012\nX06-RUNTIME-012\n",
            ),
        ]);
    for (alias, source, expected) in cases {
        vm(&source, CAPABILITY_STDOUT, expected);
        for level in [0, 3] {
            let task = root.join(format!("{alias}-o{level}"));
            fs::create_dir(&task).unwrap();
            let executable = task.join(format!("unicode{}", std::env::consts::EXE_SUFFIX));
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(&source),
                target.clone(),
                tools.clone(),
                &executable,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(CAPABILITY_STDOUT)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            );
            let built = FrontendNativeDriver::new().build(&request).unwrap();
            assert!(
                built
                    .frontend
                    .ir()
                    .modules
                    .iter()
                    .any(|module| module.name == "stdlib.unicode")
            );
            let output = Command::new(executable)
                .current_dir(&task)
                .env_clear()
                .output()
                .unwrap();
            assert!(output.status.success(), "{alias} O{level}: {output:?}");
            assert!(output.stderr.is_empty(), "{alias} O{level}: {output:?}");
            assert_eq!(output.stdout, expected.as_bytes(), "{alias} O{level}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}

/// Compare exact output and require a successful exit without diagnostics.
fn vm(source: &str, capabilities: u64, expected: &str) {
    let request = DriverRequest::new(FrontendRequest::from_text(source))
        .with_capabilities(capabilities)
        .unwrap();
    let outcome = FrontendVmDriver::new().run(&request);
    assert_eq!(outcome.exit_code().as_process_code(), 0, "{outcome:?}");
    assert!(
        outcome.is_success() && outcome.report().is_none(),
        "{outcome:?}"
    );
    let stdout: String = outcome
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| {
            if let VmEvent::IntrinsicOutput { text } = event {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(stdout, expected);
}

/// An ordinary program can use both directions and the predicates without stdout.
#[test]
fn unicode_no_capability() {
    for prefix in ["std", "stdlib"] {
        let source = format!(
            "from {prefix}.unicode import lower, upper, is_letter\nif not is_letter(lower(upper(\"é\")))\n    raise Error(code = \"FAILED\")\n"
        );
        vm_and_llvm(&source, 0, "");
    }
}

#[test]
fn unicode_selected_import_scope() {
    for prefix in ["std", "stdlib"] {
        let source = format!(
            "from {prefix}.unicode import lower, is_letter\n\
             def category(str value) -> str\n    return value + \"!\"\n\
             print(category(lower(\"A\")))\nprint(is_letter(\"A\"))\n"
        );
        vm_and_llvm(&source, CAPABILITY_STDOUT, "a!\ntrue\n");

        let source = format!("from {prefix}.unicode import lower\nprint(upper(\"A\"))\n");
        let error = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .expect_err("upper was not imported");
        assert!(
            error
                .diagnostics()
                .iter()
                .any(|d| d.code() == "X02-TYPE-001"),
            "{prefix}: {error:?}"
        );
    }
}

/// Include all reachable GC values, supplementary planes and noncharacters.
#[test]
fn unicode_categories() {
    vm(
        r#"import std.unicode as u
for c in "Aéǅʰ汉" + chr(769) + "ा" + chr(8413) + "٣Ⅷ²_-()«»。+€^😀 " + chr(8232) + chr(8233) + chr(0) + chr(8205) + chr(57344) + chr(1114111)
    print(u.category(c))
print(u.category(chr(55295)))
print(u.category(chr(65536)))
print(u.category(chr(64976)))
print(u.category(chr(93856)))
print(u.category(chr(93883)))
print(u.lower(chr(93856)) == chr(93883))
print(u.upper(chr(93883)) == chr(93856))
print(u.is_number("²"))
print(u.is_letter("Ⅷ"))
print(u.is_control(chr(8205)))
print(u.is_control(chr(127)))
for c in "\t" + chr(11) + chr(13) + chr(133) + chr(12288) + chr(8232) + chr(8233) + chr(8203) + chr(65279)
    print(u.is_space(c))
"#,
        CAPABILITY_STDOUT,
        concat!(
            "Lu\nLl\nLt\nLm\nLo\nMn\nMc\nMe\nNd\nNl\nNo\nPc\nPd\nPs\nPe\nPi\nPf\nPo\n",
            "Sm\nSc\nSk\nSo\nZs\nZl\nZp\nCc\nCf\nCo\nCn\nCn\nLo\nCn\nLu\nLl\ntrue\ntrue\n",
            "true\nfalse\nfalse\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\ntrue\nfalse\nfalse\n"
        ),
    );
}

/// A grapheme cluster need not be one scalar. No normalization or final sigma.
#[test]
fn unicode_string_boundaries() {
    vm(
        r#"import std.unicode as u
import std.text as t
print("[" + u.category("") + u.category("ab") + u.category("e" + chr(769)) + "]")
print(u.is_letter(""))
print(u.is_number("12"))
print(u.is_space("\r\n"))
print(u.is_symbol("👩" + chr(8205) + "💻"))
print("[" + u.lower("") + u.upper("") + "]")
print(u.lower("ΟΣ IİẞＡ𐐀"))
print(u.upper("ﬃ ßıａ𐐨😀"))
print(u.upper("e" + chr(769)) == "E" + chr(769))
print(t.upper_ascii("aßé"))
print(u.upper(t.repeat("ß", 129)) == t.repeat("S", 258))
print(u.lower(t.repeat("İ", 128)) == t.repeat("i" + chr(775), 128))
print(u.category(t.repeat("Z", 1048576)) == "")
"#,
        CAPABILITY_STDOUT,
        "[]\nfalse\nfalse\nfalse\nfalse\n[]\nοσ ii\u{307}ßａ𐐨\nFFI SSIＡ𐐀😀\ntrue\nAßé\ntrue\ntrue\ntrue\n",
    );
}

#[test]
fn unicode_ascii_case_matches_rust() {
    vm(
        ASCII_CASE_PROGRAM,
        CAPABILITY_STDOUT,
        &ascii_case_expected(),
    );
}

fn ascii_case_expected() -> String {
    let ascii: String = (0_u8..128).map(char::from).collect();
    format!(
        "{}\n{}\n",
        ascii.to_ascii_lowercase(),
        ascii.to_ascii_uppercase()
    )
}

const ASCII_CASE_PROGRAM: &str = r#"from std.unicode import lower, upper
ascii = ""
n = 0
while n < 128
    ascii = ascii + chr(n)
    n = n + 1
print(lower(ascii))
print(upper(ascii))
"#;

#[test]
fn unicode_uses_existing_error_codes() {
    let run = |expression| {
        let source = format!("import std.unicode as u\n{expression}\n");
        FrontendVmDriver::new().run(&DriverRequest::new(FrontendRequest::from_text(source)))
    };
    for expression in [
        "u.category(42)",
        "u.is_letter(true)",
        "u.lower([1, 2])",
        "u.upper(42)",
    ] {
        let outcome = run(expression);
        assert!(matches!(outcome, DriverOutcome::Frontend(_)), "{outcome:?}");
        assert_eq!(
            outcome.code(),
            Some("X04-TYPE-002"),
            "{expression}: {outcome:?}"
        );
    }
    for expression in [
        "u.category(chr(-1))",
        "u.is_space(chr(55296))",
        "u.lower(chr(57343))",
        "u.upper(chr(1114112))",
    ] {
        let outcome = run(expression);
        assert_eq!(outcome.exit_code().as_process_code(), 3, "{outcome:?}");
        assert_eq!(
            outcome.code(),
            Some("X06-RUNTIME-012"),
            "{expression}: {outcome:?}"
        );
    }
}

/// Check every changed scalar and reject extra or missing rows against pinned Rust.
#[test]
fn unicode_mapping_data_matches_rust() {
    assert_eq!(char::UNICODE_VERSION, (17, 0, 0));
    let mut tables = UNICODE
        .lines()
        .filter_map(|line| line.trim().strip_prefix("mappings = \"")?.strip_suffix('"'));
    for upper in [false, true] {
        let mut actual = tables.next().unwrap().chars();
        for c in (128..=0x10ffff).filter_map(char::from_u32) {
            let mapped = if upper {
                c.to_uppercase().collect::<String>()
            } else {
                c.to_lowercase().collect()
            };
            if mapped.chars().eq([c]) {
                continue;
            }
            assert_eq!(actual.next(), Some(c));
            assert_eq!(
                actual
                    .by_ref()
                    .take(3)
                    .collect::<String>()
                    .trim_end_matches(' '),
                mapped,
                "{c:?}"
            );
        }
        assert_eq!(actual.next(), None);
    }
    assert_eq!(tables.next(), None);
}

/// Compare every legal scalar through the VM. The UCD gate independently checks the table
/// used here as a classification oracle; Rust supplies the two mapping oracles.
#[test]
#[ignore = "sweep of all Unicode scalars; use a release test profile"]
fn unicode_all_scalars_vm() {
    let ranges = scalar_category_ranges();
    let chunks = scalar_chunks(16_384);
    let workers = std::thread::available_parallelism().map_or(1, |n| n.get().min(8));
    let count: u32 = std::thread::scope(|scope| {
        let jobs: Vec<_> = chunks
            .chunks(chunks.len().div_ceil(workers))
            .map(|work| {
                let ranges = &ranges;
                scope.spawn(move || {
                    for &(start, end) in work {
                        vm(&scalar_chunk_program(start, end, ranges), 0, "");
                    }
                    let checked: u32 = work.iter().map(|(start, end)| end - start).sum();
                    println!(
                        "Unicode VM U+{:04X}..U+{:04X}: {checked} scalars",
                        work[0].0,
                        work.last().unwrap().1 - 1
                    );
                    checked
                })
            })
            .collect();
        jobs.into_iter().map(|job| job.join().unwrap()).sum()
    });
    unicode_ascii_case_matches_rust();
    assert_eq!(count, 1_112_064);
    println!("Unicode VM category/lower/upper: {count} scalars each");
}

/// Run the same oracle through compiled executables at both optimization levels.
#[test]
#[ignore = "release scalar sweep; requires explicit LLVM tools and a release Runtime"]
fn unicode_all_scalars_native() {
    let native = native::NativeEvidence::new();
    let ranges = scalar_category_ranges();
    let chunks = scalar_chunks(65_536);
    for level in [0, 3] {
        let executable = native.build("ascii-case", ASCII_CASE_PROGRAM, level, CAPABILITY_STDOUT);
        native::NativeEvidence::check(&executable, ascii_case_expected().as_bytes());
        let mut checked = 0;
        for &(start, end) in &chunks {
            let source = scalar_chunk_program(start, end, &ranges);
            let executable = native.build(&format!("scalars-{start:X}"), &source, level, 0);
            native::NativeEvidence::check(&executable, b"");
            checked += end - start;
        }
        assert_eq!(checked, 1_112_064);
        println!("Unicode LLVM O{level} category/lower/upper: {checked} scalars each");
    }
}

fn scalar_category_ranges() -> Vec<(u32, &'static str)> {
    assert_eq!(char::UNICODE_VERSION, (17, 0, 0));
    let encoded = UNICODE
        .lines()
        .find_map(|line| line.trim().strip_prefix("runs = \"")?.strip_suffix('"'))
        .unwrap();
    let ranges: Vec<_> = encoded
        .as_bytes()
        .chunks_exact(6)
        .map(|row| {
            let start = row[..4]
                .iter()
                .fold(0, |acc, digit| acc * 40 + u32::from(digit - b'0'));
            (start, std::str::from_utf8(&row[4..]).unwrap())
        })
        .collect();
    assert_eq!(ranges[0].0, 0);
    ranges
}

fn scalar_chunks(size: usize) -> Vec<(u32, u32)> {
    [(0, 128), (128, 0xd800), (0xe000, 0x110000)]
        .into_iter()
        .flat_map(|(first, last)| {
            (first..last)
                .step_by(size)
                .map(move |start| (start, last.min(start + size as u32)))
        })
        .collect()
}

/// Decode the expected classes with a forward scan.
fn scalar_chunk_program(start: u32, end: u32, ranges: &[(u32, &str)]) -> String {
    let mut range = ranges.partition_point(|(next, _)| *next <= start) - 1;
    let mut categories = String::new();
    for point in start..end {
        while ranges
            .get(range + 1)
            .is_some_and(|(next, _)| *next <= point)
        {
            range += 1;
        }
        categories.push_str(ranges[range].1);
    }
    let mut source = format!(
        r#"import stdlib.unicode as u
expected = "{categories}"
point = {start}
offset = 0
while point < {end}
    if u.category(chr(point)) != expected[offset] + expected[offset + 1]
        raise Error(code = "CATEGORY_" + str(point))
    offset = offset + 2
    point = point + 1
"#
    );
    if start >= 128 {
        // Separators preserve per-scalar boundaries even when the map expands.
        let mut input = String::new();
        let mut lower = String::new();
        let mut upper = String::new();
        for point in start..end {
            let c = char::from_u32(point).unwrap();
            input.extend([c, '|']);
            lower.extend(c.to_lowercase().chain(['|']));
            upper.extend(c.to_uppercase().chain(['|']));
        }
        source.push_str(&format!(
            r#"input = "{input}"
if u.lower(input) != "{lower}"
    raise Error(code = "LOWER_{start}")
if u.upper(input) != "{upper}"
    raise Error(code = "UPPER_{start}")
"#
        ));
    }
    source
}

/// The real resolver must reject a removed export through either spelling and import form.
#[test]
fn unicode_each_api_requires_its_export() {
    let removed = "XIAO_TEST_REMOVED_UNICODE_API";
    if let Ok(api) = std::env::var(removed) {
        for prefix in ["std", "stdlib"] {
            for text in [
                format!("from {prefix}.unicode import {api} as op\nop(\"é\")\n"),
                format!("import {prefix}.unicode as u\nu.{api}(\"é\")\n"),
            ] {
                let error = FrontendCompiler::new()
                    .compile(&FrontendRequest::from_text(&text))
                    .unwrap_err();
                assert!(
                    error
                        .diagnostics()
                        .iter()
                        .any(|d| d.is_error()
                            && d.code() == xiao_modules::MISSING_IMPORT_SYMBOL_CODE),
                    "{text}: {error:?}"
                );
            }
        }
        let retained = if api == "upper" { "lower" } else { "upper" };
        vm(
            &format!("from std.unicode import {retained}\n{retained}(\"é\")\n"),
            0,
            "",
        );
        return;
    }

    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let library = std::env::temp_dir().join(format!(
        "xiao-unicode-removal-{}-{}",
        std::process::id(),
        stamp.as_nanos()
    ));
    fs::create_dir(&library).unwrap();
    for api in [
        "category",
        "is_letter",
        "is_number",
        "is_mark",
        "is_punctuation",
        "is_symbol",
        "is_control",
        "is_space",
        "lower",
        "upper",
    ] {
        let signature = format!("def {api}(");
        let start = UNICODE.find(&signature).unwrap();
        let modified = if api == "category" {
            // The predicates still need the same internal implementation.
            UNICODE.replace("category(", "_category(")
        } else {
            let end = UNICODE[start + 1..]
                .find("\ndef ")
                .map_or(UNICODE.len(), |offset| start + offset + 2);
            format!("{}{}", &UNICODE[..start], &UNICODE[end..])
        };
        fs::write(library.join("unicode.xiao"), modified).unwrap();
        let output = Command::new(std::env::current_exe().unwrap())
            .args([
                "unicode_each_api_requires_its_export",
                "--exact",
                "--nocapture",
            ])
            .env(removed, api)
            .env("XIAO_STDLIB_ROOT", &library)
            .output()
            .unwrap();
        assert!(
            output.status.success() && output.stderr.is_empty(),
            "{api}: {}\n{}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
    }
    fs::remove_dir_all(library).unwrap();
}
