//! 从 B4 UseDocs 提取示例，核对独立冻结夹具并执行生产 VM。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use xiao_artifacts::Digest256;
use xiao_driver::{DriverRequest, FrontendRequest, FrontendVmDriver};
use xiao_vm::VmEvent;

/// 冻结清单中的源码及标准输出摘要。
const FREEZE: &str =
    include_str!("../../../../../../docs/DevDocs/assets/20o-b4/entry-20261201-b4-0/tutorials.json");
/// B4 页面中完整示例的围栏。
const FENCE: &str = "<!-- b4-executable-example -->\n```xiao\n";

/// 当前精确命令专属的证据目录。
pub(super) fn evidence_root() -> Option<PathBuf> {
    std::env::var_os("XIAO_B4_TUTORIAL_EVIDENCE").map(PathBuf::from)
}

/// 为产物回执记录原件路径、字节数和摘要。
pub(super) fn file_identity(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    json!({"path": path, "bytes": bytes.len(), "sha256": Digest256::of_bytes(&bytes).as_hex()})
}

/// 将结构化回执与原件一起保存。
pub(super) fn write_json(path: &Path, value: &Value) {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap();
    bytes.push(b'\n');
    fs::write(path, bytes).unwrap();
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

/// 含两种导入拼写、独立标准输出和最小执行能力的完整示例。
pub(super) struct Tutorial {
    /// 原页源码及仅交换 import 行拼写后的源码。
    pub(super) sources: [(&'static str, String); 2],
    /// 运行应加载的规范模块。
    pub(super) modules: Vec<String>,
    /// 冻结的 UTF-8/LF 标准输出。
    pub(super) golden: Vec<u8>,
    /// 打印所需的能力，模块自身需要的能力为零。
    pub(super) capabilities: u64,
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

    /// 执行两个源码变体，在断言前留存原始用户输出和诊断。
    pub(super) fn check_vm(&self) {
        for (variant, source) in &self.sources {
            let request = DriverRequest::new(FrontendRequest::from_text(source))
                .with_capabilities(self.capabilities)
                .unwrap();
            let outcome = FrontendVmDriver::new().run(&request);
            let mut stdout = String::new();
            let mut modules = Vec::new();
            if let Some(execution) = outcome.as_executed() {
                for event in execution.events() {
                    match event {
                        VmEvent::IntrinsicOutput { text } => stdout.push_str(text),
                        VmEvent::ModuleLoaded { module } => modules.push(module.as_str()),
                        _ => {}
                    }
                }
            }
            let exit = outcome.exit_code().as_process_code();
            let diagnostics = if outcome.is_success() && outcome.report().is_none() {
                String::new()
            } else {
                format!("{outcome:?}")
            };
            if let Some(root) = evidence_root() {
                let task = root.join(variant);
                fs::create_dir(&task).unwrap();
                fs::write(task.join("source.xiao"), source).unwrap();
                fs::write(task.join("stdout.bin"), stdout.as_bytes()).unwrap();
                fs::write(task.join("stderr.bin"), diagnostics.as_bytes()).unwrap();
                write_json(
                    &task.join("vm.json"),
                    &json!({"variant": variant, "exit": exit, "error": outcome.code(),
                            "capabilities": self.capabilities, "loaded_modules": modules}),
                );
            }
            assert_eq!(exit, 0, "{variant}: {outcome:?}");
            assert!(
                outcome.code().is_none() && diagnostics.is_empty(),
                "{variant}"
            );
            assert!(
                self.modules
                    .iter()
                    .all(|name| modules.contains(&name.as_str()))
            );
            assert_eq!(stdout.as_bytes(), self.golden, "{variant}");
        }
    }
}
