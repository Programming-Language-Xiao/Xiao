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
        .chain(std::iter::once((
            "stdlib-select",
            "from stdlib.unicode import lower\nprint(lower(\"AİΣ\" + chr(93856)))\n".to_owned(),
            "ai\u{307}σ\u{16ebb}\n",
        )));
    for (alias, source, expected) in cases {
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
    let ascii: String = (0_u8..128).map(char::from).collect();
    let expected = format!(
        "{}\n{}\n",
        ascii.to_ascii_lowercase(),
        ascii.to_ascii_uppercase()
    );
    vm(
        r#"from std.unicode import lower, upper
ascii = ""
n = 0
while n < 128
    ascii = ascii + chr(n)
    n = n + 1
print(lower(ascii))
print(upper(ascii))
"#,
        CAPABILITY_STDOUT,
        &expected,
    );
}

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
    let source = include_str!("../../../../../stdlib/unicode.xiao");
    let mut tables = source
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
