//! YAML subset: real official imports, shared values, quotas and archive closure.

use std::fmt::Write;
use std::fs;
use std::time::{SystemTime, UNIX_EPOCH};
use xiao_bytecode::decode_xiaoc;
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, DriverRequest, FrontendCompiler, FrontendRequest,
    FrontendVmDriver, build_archive, standard_library_module_loader,
};
use xiao_vm::{ModuleLoader, VmEvent};

#[path = "support/stdlib_evidence_native.rs"]
mod native;

fn output(source: &str) -> String {
    let request = DriverRequest::new(FrontendRequest::from_text(source))
        .with_capabilities(xiao_intrinsics::CAPABILITY_STDOUT)
        .unwrap()
        .with_event_capacity(1024);
    let outcome = FrontendVmDriver::new().run(&request);
    assert!(
        outcome.is_success() && outcome.report().is_none(),
        "{outcome:?}"
    );
    outcome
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
        .collect()
}

#[test]
fn tutorial_matches_page_and_vm() {
    let page = include_str!("../../../../../docs/UseDocs/library/yaml.md");
    let source = include_str!("../../../../../tests/fixtures/docs/yaml/tutorial.xiao");
    let golden = include_str!("../../../../../tests/fixtures/docs/yaml/tutorial.stdout");
    for (lang, expected) in [("xiao", source), ("text", golden)] {
        let (_, body) = page.split_once(&format!("```{lang}\n")).unwrap();
        assert_eq!(body.split_once("```").unwrap().0, expected);
    }
    for spelling in ["std.yaml", "stdlib.yaml"] {
        assert_eq!(output(&source.replace("std.yaml", spelling)), golden);
    }
}

fn check(cases: &[(&str, &str)]) {
    let (program, golden) = yaml_program(cases);
    assert_eq!(output(&program), golden);
}

fn yaml_program(cases: &[(&str, &str)]) -> (String, String) {
    let mut program = String::from(
        r#"import stdlib.yaml as yaml
import std.json as json
def show(str source) -> none
    try
        print(json.stringify(yaml.parse(source)))
    catch bad as TypeError
        print("TypeError/" + error_code(bad))
    catch limit as ResourceError
        print("ResourceError/" + error_code(limit))
"#,
    );
    let mut golden = String::new();
    for (source, expected) in cases {
        writeln!(program, "show({})", serde_json::to_string(source).unwrap()).unwrap();
        writeln!(golden, "{expected}").unwrap();
    }
    (program, golden)
}

#[test]
fn single_document_and_scalar_resolution() {
    check(&[
        ("", "null"),
        (" # only\n--- # empty\r\n", "null"),
        (
            "a:\r\n  # comment\r\n  -\r\n  - x: 1\r\n    y: {}\r\nb:  ",
            r#"{"a":[null,{"x":1,"y":{}}],"b":null}"#,
        ),
        (
            "- - a\n  - b\n- [[], {k: 'it''s ok'}]",
            r#"[["a","b"],[[],{"k":"it's ok"}]]"#,
        ),
        (
            "url: https://example.org/a#b # tail\nkey: hi there  ",
            r#"{"key":"hi there","url":"https://example.org/a#b"}"#,
        ),
        (
            r##"{"a:b":"# \\ \" \n \u96ea\uD83D\uDE00", true: 'null'}"##,
            r##"{"a:b":"# \\ \" \n 雪😀","true":"null"}"##,
        ),
        (
            "[yes, on, OFF, True, Null, ~, 012, +2, 0xFF, .inf, 2026-01-01]",
            r#"["yes","on","OFF","True","Null","~","012","+2","0xFF",".inf","2026-01-01"]"#,
        ),
        (
            "[9007199254740993, -0, 1.20E-03, 2e+5, true, false, null]",
            "[9007199254740993,-0,1.20E-03,2e+5,true,false,null]",
        ),
        ("'&literal *value !text'", r#""&literal *value !text""#),
        ("x: a\\b\"c", r#"{"x":"a\\b\"c"}"#),
        (&"雪".repeat(513), &format!("\"{}\"", "雪".repeat(513))),
    ]);
}

#[test]
fn rejects_unsafe_or_ambiguous_syntax_and_recovers() {
    let invalid = [
        "x: &a [a]",
        "*a",
        "[&a [*a, *a]]",
        "{k: !custom value}",
        "!!str 1",
        "<<: {x: 1}",
        "%YAML 1.2",
        "--- one",
        "---\n---",
        "a: 1\n---\nb: 2",
        "...",
        "x: |\n  v",
        "x: >",
        "? complex",
        ": empty",
        "'': empty",
        "{\"\": 0}",
        "  root",
        "a:\n  b: c\n d: e",
        "a: b\n  c: d",
        "a: b\n- x",
        "a:\n- x",
        "a: b: c",
        "x: - a",
        "x:\tvalue",
        "a: x\rb: y",
        "\u{feff}key: value",
        "\"bad\\q\"",
        "\"\\uDE00\"",
        "\"\\uD800\"",
        "\"\\u12\"",
        "'unclosed",
        "\"x\"#tail",
        "a\nb",
        "[1,]",
        "[,1]",
        "[1,,2]",
        "[key:]",
        "[-]",
        "{a: b:, c: d}",
        "{key:}",
        "[{x: 1]",
        "[1,\n2]",
        "{} extra",
    ];
    let mut cases: Vec<_> = invalid
        .into_iter()
        .map(|s| (s, "TypeError/JSON_SYNTAX"))
        .collect();
    cases.extend([
        (r#"{a: 1, "\u0061": 2}"#, "TypeError/JSON_DUPLICATE_KEY"),
        ("a: 1\n'a': 2", "TypeError/JSON_DUPLICATE_KEY"),
        ("a: 1", r#"{"a":1}"#),
    ]);
    check(&cases);
}

#[test]
fn flow_mapping_colons_and_string_keys() {
    check(&[
        ("{a:b: 2}", r#"{"a:b":2}"#),
        ("{a:: b}", r#"{"a:":"b"}"#),
        (
            r#"{urn:example: {x: [http://host/path, a:b]}, "x:y":1}"#,
            r#"{"urn:example":{"x":["http://host/path","a:b"]},"x:y":1}"#,
        ),
        ("{x:[1], y:{}}", r#"{"x":[1],"y":{}}"#),
        ("{key:value}", "TypeError/JSON_SYNTAX"),
        ("{a:1, a:2}", "TypeError/JSON_SYNTAX"),
        (r#"{a:b: 1, "a\u003ab": 2}"#, "TypeError/JSON_DUPLICATE_KEY"),
        ("{'<<': 1}", r#"{"<<":1}"#),
        ("{<<: {key: 1}}", "TypeError/JSON_SYNTAX"),
    ]);
}

#[test]
fn raw_characters_and_document_markers() {
    check(&[
        ("a:\n  ---\nb:\n  ...", r#"{"a":"---","b":"..."}"#),
        ("---#literal", r#""---#literal""#),
        ("a: 1\n... # end", "TypeError/JSON_SYNTAX"),
        ("a: 1\n--- # second\nb: 2", "TypeError/JSON_SYNTAX"),
        ("a: b\r", "TypeError/JSON_SYNTAX"),
        ("a: b\u{0008}", "TypeError/JSON_SYNTAX"),
        ("# \u{007f}", "TypeError/JSON_SYNTAX"),
        ("a: \u{0085}", "TypeError/JSON_SYNTAX"),
        ("a: \u{2028}", "TypeError/JSON_SYNTAX"),
        ("a: \u{2029}", "TypeError/JSON_SYNTAX"),
        ("a: \u{fffe}", "TypeError/JSON_SYNTAX"),
        ("a: \u{ffff}", "TypeError/JSON_SYNTAX"),
        (r#""a\u0000b""#, r#""a\u0000b""#),
    ]);
}

#[test]
fn limits_span_block_and_flow() {
    let flow = format!("{}0{}", "[".repeat(64), "]".repeat(64));
    let mixed = format!("- {}0{}", "[".repeat(63), "]".repeat(63));
    let block = format!("{}0", "- ".repeat(64));
    let number = "9".repeat(256);
    check(&[
        (&flow, &flow),
        (&block, &flow),
        (&mixed, &flow),
        (
            &format!("key: {flow}"),
            "ResourceError/DATA_DEPTH_LIMIT_EXCEEDED",
        ),
        (
            &format!("- {block}"),
            "ResourceError/DATA_DEPTH_LIMIT_EXCEEDED",
        ),
        (&number, &number),
        (
            &format!("{number}0"),
            "ResourceError/DATA_NUMBER_LIMIT_EXCEEDED",
        ),
    ]);
}

#[test]
#[ignore = "large quota vectors; use a release test profile"]
fn large_utf8_and_node_limits() {
    let (program, golden) = large_quota_program();
    assert_eq!(output(&program), golden);
}

fn large_quota_program() -> (String, String) {
    let field = "雪".repeat(87_381) + "x";
    let nodes = format!("[{}0]", "0,".repeat(65_534));
    let comment = format!("#{}abc", "\u{1f642}".repeat(262_143));
    let backslashes = "\\".repeat(262_144);
    yaml_program(&[
        (&field, &format!("\"{field}\"")),
        (
            &format!("{field}x"),
            "ResourceError/DATA_STRING_LIMIT_EXCEEDED",
        ),
        (&nodes, &nodes),
        (
            &format!("- {nodes}"),
            "ResourceError/DATA_NODE_LIMIT_EXCEEDED",
        ),
        (&comment, "null"),
        (
            &format!("{comment}d"),
            "ResourceError/DATA_INPUT_LIMIT_EXCEEDED",
        ),
        (
            &format!("x: {backslashes}\ny: {backslashes}"),
            "ResourceError/DATA_INPUT_LIMIT_EXCEEDED",
        ),
    ])
}

#[test]
#[ignore = "requires explicit LLVM tools and this worktree's release Runtime"]
fn yaml_native_rejections() {
    let at_depth = format!("{}1{}", "[".repeat(64), "]".repeat(64));
    let number = "9".repeat(256);
    let (program, golden) = yaml_program(&[
        ("x: &anchor [1]", "TypeError/JSON_SYNTAX"),
        ("x: *anchor", "TypeError/JSON_SYNTAX"),
        ("x: !unknown [1]", "TypeError/JSON_SYNTAX"),
        ("x: 2\n---\nx: 3", "TypeError/JSON_SYNTAX"),
        (r#"{a: 1, "\u0061": 2}"#, "TypeError/JSON_DUPLICATE_KEY"),
        (r#""\uD800""#, "TypeError/JSON_SYNTAX"),
        (&at_depth, &at_depth),
        (
            &format!("- {at_depth}"),
            "ResourceError/DATA_DEPTH_LIMIT_EXCEEDED",
        ),
        (&number, &number),
        (&"9".repeat(257), "ResourceError/DATA_NUMBER_LIMIT_EXCEEDED"),
        (
            "url: 'https://host/#literal'",
            r#"{"url":"https://host/#literal"}"#,
        ),
    ]);
    let native = native::NativeEvidence::new();
    for (name, source) in [
        ("stdlib", program.clone()),
        ("std", program.replacen("stdlib.yaml", "std.yaml", 1)),
    ] {
        assert_eq!(output(&source), golden);
        for level in [0, 3] {
            let executable = native.build(name, &source, level, xiao_intrinsics::CAPABILITY_STDOUT);
            native::NativeEvidence::check(&executable, golden.as_bytes());
        }
    }
}

#[test]
#[ignore = "large quota vectors; requires explicit LLVM tools and a release Runtime"]
fn yaml_large_quotas_native() {
    let (program, golden) = large_quota_program();
    let native = native::NativeEvidence::new();
    for level in [0, 3] {
        let executable = native.build(
            "yaml-quotas",
            &program,
            level,
            xiao_intrinsics::CAPABILITY_STDOUT,
        );
        native::NativeEvidence::check(&executable, golden.as_bytes());
    }
}

/// Measure the large-quota program in fresh VM and native processes on Linux.
#[cfg(target_os = "linux")]
#[test]
#[ignore = "release RSS measurement; requires GNU time and explicit LLVM tools"]
fn yaml_large_quotas_peak_rss_linux() {
    use std::process::Command;

    let measure = |label: &str, executable: &std::path::Path, args: &[&str]| {
        let output = Command::new("/usr/bin/time")
            .args(["-f", "%M %e", "--"])
            .arg(executable)
            .args(args)
            .env("LC_ALL", "C")
            .current_dir(executable.parent().unwrap())
            .output()
            .unwrap();
        assert!(output.status.success(), "{label}: {output:?}");
        let stderr = std::str::from_utf8(&output.stderr).unwrap().trim();
        let (rss, seconds) = stderr.split_once(' ').unwrap();
        let peak_kib: u64 = rss.parse().unwrap();
        let elapsed_seconds: f64 = seconds.parse().unwrap();
        assert!(peak_kib > 0 && elapsed_seconds.is_finite());
        println!(
            "YAML large quotas {label}: peak_kib={peak_kib} elapsed_seconds={elapsed_seconds:.2}"
        );
        output.stdout
    };

    let vm = measure(
        "VM",
        &std::env::current_exe().unwrap(),
        &["large_utf8_and_node_limits", "--ignored", "--exact"],
    );
    assert!(
        String::from_utf8(vm)
            .unwrap()
            .contains("1 passed; 0 failed")
    );

    let (program, golden) = large_quota_program();
    let native = native::NativeEvidence::new();
    for level in [0, 3] {
        let executable = native.build(
            "yaml-quotas",
            &program,
            level,
            xiao_intrinsics::CAPABILITY_STDOUT,
        );
        assert_eq!(
            measure(&format!("LLVM-O{level}"), &executable, &[]),
            golden.as_bytes()
        );
    }
}

#[test]
fn yaml_exports_only_parse() {
    for spelling in ["std.yaml", "stdlib.yaml"] {
        for source in [
            format!("from {spelling} import _check\n_check(\"x\")\n"),
            format!("import {spelling} as yaml\nyaml._check(\"x\")\n"),
        ] {
            let error = FrontendCompiler::new()
                .compile(&FrontendRequest::from_text(source))
                .unwrap_err();
            assert!(
                error
                    .diagnostics
                    .iter()
                    .any(|d| { d.code() == xiao_modules::MISSING_IMPORT_SYMBOL_CODE }),
                "{error:?}"
            );
        }
    }
    let module = standard_library_module_loader()
        .compile("stdlib.yaml")
        .unwrap()
        .unwrap();
    assert_eq!(module.ir.module_exports, ["parse"]);
}

#[test]
fn imports_share_one_typed_module() {
    for spelling in ["std.yaml", "stdlib.yaml"] {
        let source = format!("import {spelling} as y\ny.parse(1)\n");
        let error = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap_err();
        assert!(error.diagnostics.iter().any(|d| d.code() == "X04-TYPE-002"));
    }
    let request = DriverRequest::new(FrontendRequest::from_text(
        r#"from std.yaml import parse
import stdlib.yaml as y
import std.json as j
if not j.equal(parse("x: [1]"), y.parse("{x:[1]}"))
    raise Error()
"#,
    ))
    .with_capabilities(0)
    .unwrap();
    let outcome = FrontendVmDriver::new().run(&request);
    assert!(outcome.is_success(), "{outcome:?}");
    let events = outcome.as_executed().unwrap().events();
    for name in ["stdlib.yaml", "stdlib.json"] {
        let loads = events
            .iter()
            .filter(|e| matches!(e, VmEvent::ModuleLoaded { module } if module == name));
        assert_eq!(loads.count(), 1, "{name}");
    }
}

#[test]
fn yaml_only_import_pins_json_without_capabilities() {
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let temp = std::env::temp_dir().canonicalize().unwrap();
    let root = temp.join(format!("xiao-yaml-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let input = root.join("main.xiao");
    fs::write(
        &input,
        "from stdlib.yaml import parse\nvalue = parse(\"x: [1, true]\")\n",
    )
    .unwrap();
    let mut request = ArchiveBuildRequest::new(&input);
    request.cache_root = Some(root.join("cache"));
    let first = build_archive(&request, &CancellationToken::new()).unwrap();
    let second = build_archive(&request, &CancellationToken::new()).unwrap();
    assert_eq!(first.digest, second.digest);
    assert!(second.modules.iter().all(|m| m.hit));
    assert_eq!(second.index.required_capabilities, 0);
    assert_eq!(second.index.stdlib_modules, ["stdlib.json", "stdlib.yaml"]);
    let bytes = fs::read(second.output).unwrap();
    let archive = xiao_xar::decode_xar(&bytes).unwrap();
    let entry = decode_xiaoc(&archive.read_entry().unwrap()).unwrap();
    for prefix in ["stdlib.yaml:sha256=", "stdlib.json:sha256="] {
        assert!(
            entry
                .metadata
                .dependencies
                .iter()
                .any(|d| d.starts_with(prefix))
        );
    }
    fs::remove_file(input).unwrap();
    let result = xiao_xar::run_archive_with_module_loader(
        &bytes,
        xiao_xar::XarRunOptions {
            capabilities: 0,
            ..Default::default()
        },
        None,
        Some(&standard_library_module_loader()),
    )
    .unwrap();
    assert!(result.result.is_success(), "{:?}", result.report);
    assert_eq!(root.canonicalize().unwrap(), root);
    fs::remove_dir_all(root).unwrap();
}
