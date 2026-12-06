//! 五份 B7 正式教程的 VM 与受控原生精确入口。

#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;
#[path = "support/tutorial_execution.rs"]
mod tutorial_execution;

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use tutorial_execution::{Tutorial, check_native};
use xiao_artifacts::Digest256;

pub(crate) use tutorial_execution::{file_identity, write_json};

/// 共享夹具读取本测试目标的证据目录。
use crate as tutorial;

/// 当前精确入口的证据目录。
pub(crate) fn evidence_root() -> Option<PathBuf> {
    std::env::var_os("XIAO_B7_TUTORIAL_EVIDENCE").map(PathBuf::from)
}

/// 提取有最后换行的围栏原文。
fn block<'a>(page: &'a str, marker: &str, language: &str) -> &'a str {
    let prefix = format!("{marker}\x60\x60\x60{language}\n");
    assert_eq!(page.matches(&prefix).count(), 1);
    let (_, body) = page.split_once(&prefix).unwrap();
    let (text, _) = body.split_once("\n\x60\x60\x60\n").unwrap();
    &body[..text.len() + 1]
}

/// 正式页面与冻结草案比较原字节，并核对两种导入的摘要。
fn load(module: &str, test: &str) -> Tutorial {
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let freeze = repo.join("docs/DevDocs/assets/20o-b7/entry-20261204-b7-0");
    let manifest: Value =
        serde_json::from_slice(&fs::read(freeze.join("tutorials.json")).unwrap()).unwrap();
    let canonical = format!("stdlib.{module}");
    let entry = manifest["tutorials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|entry| entry["module"] == canonical)
        .unwrap();
    let draft = fs::read_to_string(freeze.join(entry["draft"].as_str().unwrap()))
        .unwrap()
        .replace("\r\n", "\n");
    let page = fs::read_to_string(repo.join(format!("docs/UseDocs/library/{module}.md"))).unwrap();
    assert!(!page.contains('\r'));
    assert!(page.contains("\nstatus: verified\n"));
    let source = block(&page, "<!-- b7-source -->\n", "xiao");
    let golden = block(&page, "<!-- b7-stdout -->\n", "text");
    assert_eq!(source, block(&draft, "", "xiao"));
    assert_eq!(golden, block(&draft, "", "text"));
    let sources = [
        ("as-written", source.to_owned()),
        ("swapped", source.replace("import std.", "import stdlib.")),
    ];
    for (alias, (_, source)) in ["std", "stdlib"].into_iter().zip(&sources) {
        assert_eq!(
            Digest256::of_bytes(source.as_bytes()).as_hex(),
            entry["code"][alias]
        );
    }
    assert_eq!(
        Digest256::of_bytes(golden.as_bytes()).as_hex(),
        entry["stdout"]["sha256"]
    );
    assert_eq!(golden.len() as u64, entry["stdout"]["bytes"]);
    assert_eq!(Digest256::of_bytes(b"").as_hex(), entry["stderr"]["sha256"]);
    assert_eq!(entry["stderr"]["bytes"], 0);
    assert_eq!(entry["exit"], 0);
    if let Some(root) = evidence_root() {
        fs::create_dir_all(&root).unwrap();
        write_json(
            &root.join("test-process.json"),
            &json!({
                "pid": std::process::id(), "test": test,
                "binary": file_identity(&std::env::current_exe().unwrap()),
            }),
        );
    }
    let modules = source
        .lines()
        .filter_map(|line| line.strip_prefix("import std."))
        .map(|import| format!("stdlib.{}", import.split_whitespace().next().unwrap()))
        .collect();
    Tutorial {
        sources,
        modules,
        golden: golden.as_bytes().to_vec(),
        capabilities: entry["capability_mask"].as_u64().unwrap(),
    }
}

/// 每份教程独立调用两个后端，原生入口显式使用发布工具链。
macro_rules! tutorial_entries {
    ($($module:literal => $vm:ident, $native:ident;)+) => {$(
        #[test]
        fn $vm() {
            load($module, stringify!($vm)).check_vm();
        }

        #[test]
        #[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
        fn $native() {
            check_native(&load($module, stringify!($native)), $module, "b7-6b");
        }
    )+};
}

tutorial_entries! {
    "hash" => b7b_hash_tutorial_vm, b7b_hash_tutorial_native;
    "hmac" => b7b_hmac_tutorial_vm, b7b_hmac_tutorial_native;
    "csprng" => b7b_csprng_tutorial_vm, b7b_csprng_tutorial_native;
    "aead" => b7b_aead_tutorial_vm, b7b_aead_tutorial_native;
    "tls" => b7b_tls_tutorial_vm, b7b_tls_tutorial_native;
}
