//! 用独立标准库根与普通包验证规范身份、逐项导出和源码移除。

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};

use serde_json::{Value, json};
use xiao_driver::{CORE_VERSION, PROTOCOL_VERSION, read_frame, write_frame};
use xiao_package::{CacheLayout, ENVIRONMENT_METADATA_FILE, source_directory_digest};

/// 每项分别验证两种路径、三种导入方式和真实导出移除。
const EXPORTS: [(&str, &str, &str); 15] = [
    ("regex", "compile", "\"a\""),
    ("regex", "find", "m.compile(\"a\"), \"a\""),
    ("regex", "is_full_match", "m.compile(\"a\"), \"a\""),
    ("regex", "captures", "m.compile(\"a\"), \"a\""),
    ("regex", "replace_all", "m.compile(\"a\"), \"a\", \"b\""),
    ("compression", "gzip_compress", "[], 0"),
    ("compression", "gzip_decompress", "m.gzip_compress([], 0)"),
    ("compression", "zlib_compress", "[], 0"),
    ("compression", "zlib_decompress", "m.zlib_compress([], 0)"),
    ("fmt", "format_text", "\"{}\", \"猫\""),
    ("fmt", "format_integer", "\"{:x}\", -1"),
    ("fmt", "format_float", "\"{:.0f}\", 2.5"),
    ("fmt", "pad_left", "\"猫\", 2, \"雪\""),
    ("fmt", "pad_right", "\"猫\", 2, \"雪\""),
    ("fmt", "format_int", "-31, 16"),
];

/// 核对两种别名都从真实源码加载，且独立命名空间只加载一次。
pub(super) fn check(root: &Path) {
    let library = root.join("library");
    fs::create_dir(&library).unwrap();
    for (module, export, arguments) in EXPORTS {
        let path = library.join(format!("{module}.xiao"));
        let original = fs::read_to_string(super::stdlib().join(path.file_name().unwrap())).unwrap();
        let declaration = format!("def {export}(");
        let start = original.find(&declaration).unwrap();
        let end = original[start + 1..]
            .find("\ndef ")
            .map_or(original.len(), |offset| start + 1 + offset);
        let removed = format!("{}{}", &original[..start], &original[end..]);
        for (state, expected) in [
            ("full", None),
            ("missing-export", Some("X05-MODULE-005")),
            ("missing-module", Some("X05-MODULE-004")),
        ] {
            match state {
                "full" => fs::write(&path, &original).unwrap(),
                "missing-export" => fs::write(&path, &removed).unwrap(),
                _ => fs::remove_file(&path).unwrap(),
            }
            for prefix in ["std", "stdlib"] {
                let path = format!("{prefix}.{module}");
                for (mode, text) in [
                    (
                        "qualified",
                        format!("import {path} as m\nm.{export}({arguments})\n"),
                    ),
                    (
                        "selected",
                        format!(
                            "import {path} as m\nfrom {path} import {export} as op\nop({arguments})\n"
                        ),
                    ),
                    (
                        "unaliased",
                        format!(
                            "import {path} as m\nfrom {path} import {export}\n{export}({arguments})\n"
                        ),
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
                                .any(|diagnostic| diagnostic["code"] == code),
                            "{text} {result}"
                        );
                        assert!(result["events"].as_array().unwrap().is_empty());
                    } else {
                        super::assert_execution(&result, &[&format!("stdlib.{module}")]);
                    }
                    super::write_json(
                        &root.join(format!("{prefix}-{module}-{export}-{mode}-{state}.json")),
                        &result,
                    );
                }
            }
        }
    }
    let mixed = "import std.regex as left\nfrom stdlib import regex as right\nleft.compile(\"a\")\nright.compile(\"b\")\n";
    let result = super::run_source(mixed, None, 0);
    super::assert_execution(&result, &["stdlib.regex"]);
    super::write_json(&root.join("mixed-canonical-module.json"), &result);
    package(root);
    println!(
        "B6C {} 项逐导出双导入检查及普通包隔离通过",
        EXPORTS.len() * 18
    );
}

/// 用生产协议执行源码，统计每次进程加载的真实模块。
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

/// 普通包同名模块在官方模块已加载的进程中保持自己的签名和结果。
fn package(root: &Path) {
    let package = root.join("package");
    fs::create_dir(&package).unwrap();
    for (module, export) in [
        ("regex", "compile"),
        ("compression", "gzip_compress"),
        ("fmt", "format_text"),
    ] {
        fs::write(
            package.join(format!("{module}.xiao")),
            format!("def {export}() -> int\n    return 99\n"),
        )
        .unwrap();
    }
    let digest = source_directory_digest(&package).unwrap();
    let layout = CacheLayout::from_environment().unwrap();
    let object = layout.source_object_path(&digest).unwrap();
    fs::create_dir_all(&object).unwrap();
    for entry in fs::read_dir(&package).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), object.join(entry.file_name())).unwrap();
    }
    let environment = layout.global_environment_path("global").unwrap();
    fs::create_dir_all(&environment).unwrap();
    super::write_json(
        &environment.join(ENVIRONMENT_METADATA_FILE),
        &json!({
            "metadata_version":2,"logical_name":"global","directory_name":environment.file_name().unwrap().to_str().unwrap(),
            "config_fingerprint":"config","toolchain_fingerprint":"toolchain","target_fingerprint":"target","environment_fingerprint":"environment",
            "lockfile_summary":null,"package_mappings":[{"package":{"name":"toolpkg","version":"1.0.0",
            "source":{"source_id":"path:/toolpkg","alias":null,"display_name":"toolpkg"}},
            "object":{"digest":digest,"object_kind":"source"}}],
        }),
    );
    let source = [
        super::SOURCE,
        "\nrequire(toolpkg.regex.compile() == 99)\n",
        "require(toolpkg.compression.gzip_compress() == 99)\n",
        "require(toolpkg.fmt.format_text() == 99)\n",
    ]
    .concat();
    let result = super::run_source(&source, None, 0);
    super::assert_execution(
        &result,
        &[
            "stdlib.regex",
            "stdlib.compression",
            "stdlib.fmt",
            "package:toolpkg.regex",
            "package:toolpkg.compression",
            "package:toolpkg.fmt",
        ],
    );
    super::write_json(&root.join("package-isolation.json"), &result);
}
