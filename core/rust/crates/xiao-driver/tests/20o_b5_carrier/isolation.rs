//! 以真实核心验证双导入、导出移除与普通包隔离。

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};
use xiao_driver::{CORE_VERSION, PROTOCOL_VERSION, read_frame, write_frame};
use xiao_package::{CacheLayout, ENVIRONMENT_METADATA_FILE, source_directory_digest};

/// 四模块依次验证两种拼写、三种导入方式和三种源码状态。
pub(super) fn check(root: &Path) {
    let library = root.join("library");
    fs::create_dir(&library).unwrap();
    for (module, export, arguments) in [
        ("decimal", "parse", "\"1\""),
        ("fractions", "make", "lint(1), lint(2)"),
        ("statistics", "mean", "[1.0]"),
        ("random", "seed", "lint(0)"),
    ] {
        let path = library.join(format!("{module}.xiao"));
        let real = fs::read(super::stdlib().join(path.file_name().unwrap())).unwrap();
        for (state, expected) in [
            ("full", None),
            ("missing-export", Some("X05-MODULE-005")),
            ("missing-module", Some("X05-MODULE-004")),
        ] {
            match state {
                "full" => fs::write(&path, &real).unwrap(),
                "missing-export" => {
                    let text = std::str::from_utf8(&real)
                        .unwrap()
                        .replace(&format!("def {export}("), "def hidden(");
                    fs::write(&path, text).unwrap();
                }
                _ => fs::remove_file(&path).unwrap(),
            }
            for prefix in ["std", "stdlib"] {
                for (mode, text) in [
                    (
                        "qualified",
                        format!("import {prefix}.{module} as m\nm.{export}({arguments})\n"),
                    ),
                    (
                        "selected",
                        format!("from {prefix}.{module} import {export} as op\nop({arguments})\n"),
                    ),
                    (
                        "selected-unaliased",
                        format!("from {prefix}.{module} import {export}\n{export}({arguments})\n"),
                    ),
                ] {
                    let result = run_core(&library, &text);
                    if let Some(code) = expected {
                        assert_eq!(result["exit_code"], 1, "{text} {result}");
                        assert!(
                            result["diagnostics"]
                                .as_array()
                                .unwrap()
                                .iter()
                                .any(|diag| diag["code"] == code),
                            "{text} {result}"
                        );
                        assert!(result["events"].as_array().unwrap().is_empty());
                    } else {
                        super::assert_execution(&result, &[&format!("stdlib.{module}")]);
                    }
                    super::write_json(
                        &root.join(format!("{prefix}-{module}-{mode}-{state}.json")),
                        &result,
                    );
                }
            }
        }
    }
    package(root);
}

/// 用生产协议为每个源码状态启动独立解析环境。
fn run_core(library: &Path, text: &str) -> Value {
    let mut child = Command::new(env!("CARGO_BIN_EXE_xiao-core"))
        .env("XIAO_STDLIB_ROOT", library)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    write_frame(&mut input, &json!({
        "type":"hello","request_id":"hello","protocol_version":PROTOCOL_VERSION,"core_version":CORE_VERSION,
    })).unwrap();
    write_frame(&mut input, &super::source_request(text, None, 0)).unwrap();
    drop(input);
    let output = child.wait_with_output().unwrap();
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{output:?}"
    );
    let mut frames = output.stdout.as_slice();
    read_frame(&mut frames).unwrap().unwrap();
    serde_json::from_slice(&read_frame(&mut frames).unwrap().unwrap()).unwrap()
}

/// 同进程调用四个同名包模块，检查命名空间、结果与私有原语限制。
fn package(root: &Path) {
    let package = root.join("package");
    fs::create_dir(&package).unwrap();
    for (module, name) in [
        ("decimal", "parse"),
        ("fractions", "make"),
        ("statistics", "mean"),
        ("random", "seed"),
    ] {
        fs::write(
            package.join(format!("{module}.xiao")),
            format!("def {name}() -> int\n    return 99\n"),
        )
        .unwrap();
    }
    let digest = source_directory_digest(&package).unwrap();
    let layout = CacheLayout::from_environment().unwrap();
    let object = layout.source_object_path(&digest).unwrap();
    fs::create_dir_all(&object).unwrap();
    for file in fs::read_dir(&package).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), object.join(file.file_name())).unwrap();
    }
    let environment = layout.global_environment_path("global").unwrap();
    fs::create_dir_all(&environment).unwrap();
    super::write_json(
        &environment.join(ENVIRONMENT_METADATA_FILE),
        &json!({
            "metadata_version":2,"logical_name":"global","directory_name":environment.file_name().unwrap().to_str().unwrap(),
            "config_fingerprint":"config","toolchain_fingerprint":"toolchain","target_fingerprint":"target","environment_fingerprint":"environment",
            "lockfile_summary":null,"package_mappings":[{"package":{"name":"numericpkg","version":"1.0.0",
            "source":{"source_id":"path:/numericpkg","alias":null,"display_name":"numericpkg"}},
            "object":{"digest":digest,"object_kind":"source"}}],
        }),
    );
    let source = [
        super::SOURCE,
        "require(numericpkg.decimal.parse() == 99)\n",
        "require(numericpkg.fractions.make() == 99)\n",
        "require(numericpkg.statistics.mean() == 99)\n",
        "require(numericpkg.random.seed() == 99)\n",
    ]
    .concat();
    let result = super::run_source(&source, None, 0);
    let modules = [
        super::MODULES.as_slice(),
        &[
            "package:numericpkg.decimal",
            "package:numericpkg.fractions",
            "package:numericpkg.statistics",
            "package:numericpkg.random",
        ],
    ]
    .concat();
    super::assert_execution(&result, &modules);
    super::write_json(&root.join("package-isolation.json"), &result);
}
