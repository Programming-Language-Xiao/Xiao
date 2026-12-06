//! 官方库移除和普通包隔离。

use serde_json::{Value, json};
use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
};
use xiao_driver::{CORE_VERSION, PROTOCOL_VERSION, ProtocolTarget, read_frame, write_frame};
use xiao_package::{CacheLayout, ENVIRONMENT_METADATA_FILE, source_directory_digest};

/// 在独立标准库根和包缓存中区分模块、导出与内部原语。
pub(super) fn check(root: &Path) {
    let library = root.join("library");
    fs::create_dir(&library).unwrap();
    fs::write(
        library.join("json.xiao"),
        "def new_null() -> json_value\n    return json_new_null()\n",
    )
    .unwrap();
    for prefix in ["std", "stdlib"] {
        for module in ["json", "toml"] {
            let text = format!("from {prefix}.{module} import parse\nparse(\"null\")\n");
            let request = json!({
                "type":"run", "request_id":"check", "protocol_version":PROTOCOL_VERSION, "core_version":CORE_VERSION,
                "language_version":"0.1.0", "runtime_version":"0.1.0", "target":ProtocolTarget::host(),
                "source":{"module":"main","path":null,"text":text}, "options":super::options(0),
                "optimization":{"level":0,"debug":false},
            });
            let mut child = Command::new(env!("CARGO_BIN_EXE_xiao-core"))
                .env("XIAO_STDLIB_ROOT", &library)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
                .unwrap();
            let mut input = child.stdin.take().unwrap();
            write_frame(&mut input, &json!({
                "type":"hello","request_id":"hello","protocol_version":PROTOCOL_VERSION,"core_version":CORE_VERSION,
            })).unwrap();
            write_frame(&mut input, &request).unwrap();
            drop(input);
            let output = child.wait_with_output().unwrap();
            let mut frames = output.stdout.as_slice();
            read_frame(&mut frames).unwrap().unwrap();
            let response: Value =
                serde_json::from_slice(&read_frame(&mut frames).unwrap().unwrap()).unwrap();
            assert_eq!(response["exit_code"], 1, "{response}");
            assert!(
                response["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"]
                        == if module == "json" {
                            "X05-MODULE-005"
                        } else {
                            "X05-MODULE-004"
                        }),
                "{response}"
            );
            assert!(response["events"].as_array().unwrap().is_empty());
            super::write_json(
                &root.join(format!("missing-{prefix}-{module}.json")),
                &response,
            );
        }
    }

    let package = root.join("package");
    fs::create_dir(&package).unwrap();
    for module in ["json", "toml"] {
        fs::write(
            package.join(format!("{module}.xiao")),
            "def parse() -> int\n    return 99\n",
        )
        .unwrap();
    }
    let digest = source_directory_digest(&package).unwrap();
    let layout = CacheLayout::from_environment().unwrap();
    let object = layout.source_object_path(&digest).unwrap();
    fs::create_dir_all(&object).unwrap();
    for module in ["json", "toml"] {
        let name = format!("{module}.xiao");
        fs::copy(package.join(&name), object.join(name)).unwrap();
    }
    let environment = layout.global_environment_path("global").unwrap();
    fs::create_dir_all(&environment).unwrap();
    super::write_json(
        &environment.join(ENVIRONMENT_METADATA_FILE),
        &json!({
            "metadata_version":2,"logical_name":"global","directory_name":environment.file_name().unwrap().to_str().unwrap(),
            "config_fingerprint":"config","toolchain_fingerprint":"toolchain","target_fingerprint":"target","environment_fingerprint":"environment",
            "lockfile_summary":null,"package_mappings":[{"package":{"name":"datapkg","version":"1.0.0",
                "source":{"source_id":"path:/datapkg","alias":null,"display_name":"datapkg"}},
                "object":{"digest":digest,"object_kind":"source"}}],
        }),
    );
    let result = super::run_source(
        "import std.json as j\nimport stdlib.toml as t\nprint(datapkg.json.parse())\nprint(datapkg.toml.parse())\nprint(j.stringify(t.parse(\"a=1\")))\n",
        None,
        super::options(xiao_intrinsics::CAPABILITY_STDOUT),
    );
    super::assert_execution(
        &result,
        &[
            "stdlib.json",
            "stdlib.toml",
            "package:datapkg.json",
            "package:datapkg.toml",
        ],
        "99\n99\n{\"a\":1}\n",
    );
    super::write_json(&root.join("package-isolation.json"), &result);
}
