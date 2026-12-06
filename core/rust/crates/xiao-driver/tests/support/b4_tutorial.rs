//! 从 B4 UseDocs 提取示例，核对独立冻结夹具并执行生产 VM。

use std::fs;
use std::path::{Path, PathBuf};

use crate::tutorial_execution::Tutorial;
pub(super) use crate::tutorial_execution::{file_identity, write_json};
use serde_json::Value;
use xiao_artifacts::Digest256;

/// 冻结清单中的源码及标准输出摘要。
const FREEZE: &str =
    include_str!("../../../../../../docs/DevDocs/assets/20o-b4/entry-20261201-b4-0/tutorials.json");
/// B4 页面中完整示例的围栏。
const FENCE: &str = "<!-- b4-executable-example -->\n```xiao\n";

/// 当前精确命令专属的证据目录。
pub(super) fn evidence_root() -> Option<PathBuf> {
    std::env::var_os("XIAO_B4_TUTORIAL_EVIDENCE").map(PathBuf::from)
}

/// 核对 UseDocs 代码块、正式夹具与冻结原件的完整字节。
fn frozen_bytes(repo: &Path, case: &Value, key: &str, contents: &[u8]) {
    let freeze_root = repo.join("docs/DevDocs/assets/20o-b4/entry-20261201-b4-0");
    let frozen = &case[key];
    let expected = fs::read(freeze_root.join(frozen["path"].as_str().unwrap())).unwrap();
    let fixture = fs::read(repo.join(case["future_fixture"][key].as_str().unwrap())).unwrap();
    assert_eq!(expected.len() as u64, frozen["bytes"].as_u64().unwrap());
    assert_eq!(
        Digest256::of_bytes(&expected).as_hex(),
        frozen["sha256"].as_str().unwrap()
    );
    assert_eq!(fixture, expected, "{key}: 夹具与冻结原件不符");
    assert_eq!(contents, expected, "{key}: 页面与冻结原件不符");
}

impl Tutorial {
    /// 提取正式页面的完整示例和标准输出，再按冻结清单交换导入。
    pub(super) fn load(module: &str) -> Self {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(4)
            .unwrap();
        let freeze: Value = serde_json::from_str(FREEZE).unwrap();
        let id = format!("{module}.tutorial");
        let case = freeze["cases"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["id"] == id)
            .unwrap();
        let page_path = repo.join(format!("docs/UseDocs/library/{module}.md"));
        let page = fs::read_to_string(&page_path).unwrap();
        let (before, body) = page.split_once(FENCE).expect("缺少完整示例标记");
        assert!(!before.contains("```xiao\n") && !body.contains("```xiao\n"));
        let (source, rest) = body.split_once("\n```\n").expect("缺少示例结束围栏");
        let (_, output) = rest.split_once("\n```text\n").expect("缺少输出围栏");
        let (output, _) = output.split_once("\n```\n").expect("缺少输出结束围栏");
        let source = format!("{source}\n");
        let golden = format!("{output}\n").into_bytes();
        frozen_bytes(repo, case, "source", source.as_bytes());
        frozen_bytes(repo, case, "stdout", &golden);
        assert_eq!(case["golden_exit"], 0);
        assert_eq!(case["golden_stderr_bytes"], 0);
        assert_eq!(case["module_capability_mask"], 0);

        let mut modules = Vec::new();
        let mut swapped = source.clone();
        for (name, aliases) in case["import_aliases"].as_object().unwrap() {
            let from = format!("import {} as {name}\n", aliases[0].as_str().unwrap());
            let to = format!("import {} as {name}\n", aliases[1].as_str().unwrap());
            assert_eq!(
                source
                    .lines()
                    .filter(|line| *line == from.trim_end())
                    .count(),
                1
            );
            swapped = swapped.replacen(&from, &to, 1);
            modules.push(format!("stdlib.{name}"));
        }
        Self {
            sources: [("as-written", source), ("swapped", swapped)],
            modules,
            golden,
            capabilities: case["runner_capability_mask"].as_u64().unwrap(),
        }
    }
}
