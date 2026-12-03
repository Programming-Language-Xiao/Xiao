//! 从正式页面提取 B6 示例并核对冻结字节。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use xiao_intrinsics::CAPABILITY_STDOUT;

use crate::tutorial_execution::Tutorial;
pub(super) use crate::tutorial_execution::{file_identity, write_json};

/// 当前精确入口的证据目录。
pub(super) fn evidence_root() -> Option<PathBuf> {
    std::env::var_os("XIAO_B6_TUTORIAL_EVIDENCE").map(PathBuf::from)
}

/// 读取唯一标记围栏内的原始字节并与夹具和冻结件对照。
fn checked_block<'a>(
    page: &'a str,
    kind: &str,
    fence: &str,
    repo: &Path,
    freeze: &Path,
    case: &Value,
) -> &'a str {
    let prefix = format!("<!-- b6-{kind} -->\n```{fence}\n");
    assert_eq!(page.matches(&prefix).count(), 1, "{kind}");
    let (_, body) = page.split_once(&prefix).unwrap();
    let (contents, _) = body.split_once("\n```\n").unwrap();
    let contents = &body[..contents.len() + 1];
    let frozen = fs::read(freeze.join(case[kind].as_str().unwrap())).unwrap();
    let fixture = fs::read(repo.join(case[format!("target_{kind}")].as_str().unwrap())).unwrap();
    assert_eq!(fixture, frozen, "{kind}: 正式夹具偏离冻结原件");
    assert_eq!(contents.as_bytes(), frozen, "{kind}: 页面偏离冻结原件");
    contents
}

impl Tutorial {
    /// 从正式页加载完整示例，另一变体只替换指定的导入路径。
    pub(super) fn load(module: &str, page: &str, test: &str, backend: &str) -> Self {
        if let Some(root) = evidence_root() {
            write_json(
                &root.join("test-process.json"),
                &json!({"pid": std::process::id(), "test": test,
                        "binary": file_identity(&std::env::current_exe().unwrap())}),
            );
        }
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(4)
            .unwrap();
        let freeze = repo.join("docs/DevDocs/assets/20o-b6/entry-20261203-b6-0");
        let manifest: Value =
            serde_json::from_slice(&fs::read(freeze.join("tutorials.json")).unwrap()).unwrap();
        let canonical = format!("stdlib.{module}");
        let case = manifest["examples"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["module"] == canonical)
            .unwrap();
        assert_eq!(case[format!("{backend}_exact")], test);
        assert_eq!(case["native_profiles"], serde_json::json!(["O0", "O3"]));
        assert_eq!(manifest["exit_code"], 0);
        assert_eq!(manifest["stderr_utf8"], "");

        let page =
            fs::read_to_string(repo.join(format!("docs/UseDocs/library/{page}.md"))).unwrap();
        let source = checked_block(&page, "source", "xiao", repo, &freeze, case);
        let golden = checked_block(&page, "stdout", "text", repo, &freeze, case);
        let short = case["imports"]["std"].as_array().unwrap();
        let full = case["imports"]["stdlib"].as_array().unwrap();
        let mut swapped = source.to_owned();
        let mut modules = Vec::new();
        assert_eq!(short.len(), full.len());
        for (short, full) in short.iter().zip(full) {
            let full = full.as_str().unwrap();
            let original = format!("import {} as ", short.as_str().unwrap());
            assert_eq!(
                source
                    .lines()
                    .filter(|line| line.starts_with(&original))
                    .count(),
                1
            );
            swapped = swapped.replacen(&original, &format!("import {full} as "), 1);
            modules.push(full.to_owned());
        }
        Self {
            sources: [("as-written", source.to_owned()), ("swapped", swapped)],
            modules,
            golden: golden.as_bytes().to_vec(),
            capabilities: CAPABILITY_STDOUT,
        }
    }
}
