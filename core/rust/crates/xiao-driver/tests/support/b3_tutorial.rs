//! 六份 UseDocs 完整示例的字节守卫和生产 VM 对照。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::{Value, json};
use xiao_artifacts::Digest256;
use xiao_driver::protocol::RunArguments;
use xiao_driver::{DriverRequest, FrontendRequest, FrontendVmDriver, RunOptions};
use xiao_runtime::arguments::ArgumentsSnapshot;
use xiao_runtime::time::TimeContext;
use xiao_vm::VmEvent;

/// B3-0E 为正式接线冻结的独立清单。
const FREEZE: &str = include_str!(
    "../../../../../../docs/DevDocs/assets/20o-b3/entry-20261124-b3-0e/tutorials.json"
);
/// 正式教程页面中的完整 Xiao 示例标记。
const FENCE: &str = "<!-- b3-executable-example -->\n```xiao\n";

/// 当前精确命令的证据目录，由维护门禁为每次尝试单独创建。
pub(super) fn evidence_root() -> Option<PathBuf> {
    std::env::var_os("XIAO_B3_TUTORIAL_EVIDENCE").map(PathBuf::from)
}

/// 从文件原件计算字节数和摘要。
pub(super) fn file_identity(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    json!({"path": path, "bytes": bytes.len(), "sha256": Digest256::of_bytes(&bytes).as_hex()})
}

/// 将结构化回执保存在原件旁边。
pub(super) fn write_json(path: &Path, value: &Value) {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap();
    bytes.push(b'\n');
    fs::write(path, bytes).unwrap();
}

/// Markdown 中显式标记的完整示例及其冻结运行材料。
pub(super) struct Tutorial {
    /// 规范模块身份。
    pub(super) canonical: String,
    /// 完整示例执行所需能力。
    pub(super) capabilities: u64,
    /// 第一条导入保持原样的示例。
    source: String,
    /// 仅替换第一条导入的示例。
    alias: String,
    /// 两条执行路径共用的冻结黄金。
    pub(super) golden: Vec<u8>,
    /// 冻结的合成输入。
    pub(super) input: Value,
    /// 捕获后经标准输出展示的错误码。
    pub(super) caught: Option<&'static str>,
}

/// 验证一份冻结的 UTF-8/LF 字节串、长度及摘要。
fn check_bytes(label: &str, bytes: &[u8], frozen: &Value) {
    assert!(std::str::from_utf8(bytes).is_ok(), "{label}");
    assert!(!bytes.contains(&b'\r') && bytes.ends_with(b"\n"), "{label}");
    assert_eq!(
        bytes.len(),
        frozen["bytes"].as_u64().unwrap() as usize,
        "{label}"
    );
    assert_eq!(
        Digest256::of_bytes(bytes).as_hex(),
        frozen["sha256"].as_str().unwrap(),
        "{label}"
    );
}

impl Tutorial {
    /// 从待发布页面提取示例并验证所有冻结输入。
    pub(super) fn load(module: &str) -> Self {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        let manifest: Value = serde_json::from_str(FREEZE).unwrap();
        let frozen = &manifest["cases"][module];
        let prefix = repo.join(frozen["product_fixture_prefix"].as_str().unwrap());
        let page_path = repo.join(format!("docs/UseDocs/library/{module}.md"));
        let page = fs::read_to_string(&page_path).unwrap();
        assert!(
            !page.contains('\r') && page.ends_with('\n'),
            "{page_path:?}"
        );
        let (before, body) = page.split_once(FENCE).expect("缺少标记后的完整 Xiao 示例");
        assert!(
            !before.contains("```xiao\n") && !body.contains("```xiao\n"),
            "{page_path:?}"
        );
        let closing_fence = body.find("\n```\n").expect("缺少结束代码围栏");
        let source = &body[..=closing_fence];
        let import = format!("from std.{module} import ");
        assert!(source.starts_with(&import), "{page_path:?}");
        let alias = source.replacen(&import, &format!("from stdlib.{module} import "), 1);
        let fixture = prefix.with_extension("xiao");
        let golden_path = prefix.with_extension("stdout");
        let input_path = prefix.with_extension("input.json");
        let golden = fs::read(&golden_path).unwrap();
        check_bytes("source", source.as_bytes(), &frozen["assets"]["source"]);
        assert_eq!(
            source.as_bytes(),
            fs::read(&fixture).unwrap(),
            "{fixture:?}"
        );
        check_bytes("stdlib alias", alias.as_bytes(), &frozen["alias_source"]);
        check_bytes("golden", &golden, &frozen["assets"]["golden"]);
        let (_, printed) = body[closing_fence..].split_once("\n```text\n").unwrap();
        let end = printed.find("\n```\n").unwrap();
        assert_eq!(&printed.as_bytes()[..=end], golden, "{page_path:?}");
        let input = if frozen["assets"]["input"].is_null() {
            Value::Null
        } else {
            let bytes = fs::read(&input_path).unwrap();
            check_bytes("input", &bytes, &frozen["assets"]["input"]);
            serde_json::from_slice(&bytes).unwrap()
        };
        let canonical = frozen["canonical_module"].as_str().unwrap().to_owned();
        assert_eq!(canonical, format!("stdlib.{module}"));
        let mask = frozen["capabilities"]["mask"].as_str().unwrap();
        let capabilities = u64::from_str_radix(mask.strip_prefix("0x").unwrap(), 16).unwrap();
        let caught = match module {
            "fs" => Some("FS_EXISTS"),
            "time" | "log" => Some("X06-RUNTIME-012"),
            _ => None,
        };
        if let Some(directory) = evidence_root() {
            write_json(
                &directory.join("fixtures.json"),
                &json!({
                    "page": file_identity(&page_path), "fixture": file_identity(&fixture),
                    "golden": file_identity(&golden_path),
                    "input": (!input.is_null()).then(|| file_identity(&input_path)),
                    "example": {"bytes": source.len(), "sha256": Digest256::of_bytes(source.as_bytes()).as_hex()},
                    "alias_source": frozen["alias_source"],
                    "canonical_module": canonical, "capabilities": capabilities, "caught_error": caught,
                }),
            );
        }
        Self {
            canonical,
            capabilities,
            source: source.to_owned(),
            alias,
            golden,
            input,
            caught,
        }
    }

    /// 按冻结顺序提供两份实际执行的示例。
    pub(super) fn sources(&self) -> [(&'static str, &str); 2] {
        [("std", &self.source), ("stdlib", &self.alias)]
    }

    /// 从输入文件读取时间测试需要的墙钟和单调钟。
    pub(super) fn clock(&self) -> (i64, u64) {
        (
            self.input["wall_clock_unix_ms"].as_i64().unwrap(),
            self.input["monotonic_elapsed_ns"].as_u64().unwrap_or(0),
        )
    }

    /// 经生产驱动执行一条导入路径，保留 stdout 与 VM 诊断。
    pub(super) fn run_vm(&self, alias: &str, source: &str) -> String {
        let mut request = DriverRequest::new(FrontendRequest::from_text(source))
            .with_capabilities(self.capabilities)
            .unwrap();
        let mut driver = FrontendVmDriver::new();
        let outcome = match self.canonical.as_str() {
            "stdlib.args" => {
                let arguments: RunArguments = serde_json::from_value(self.input.clone()).unwrap();
                request = request
                    .with_arguments_snapshot(ArgumentsSnapshot::try_from(arguments).unwrap());
                driver.run(&request)
            }
            "stdlib.env" => {
                let options = RunOptions {
                    environment: Some(
                        serde_json::from_value(self.input["environment"].clone()).unwrap(),
                    ),
                    ..RunOptions::default()
                };
                driver.run_with_environment(&request, options.environment_snapshot().unwrap())
            }
            "stdlib.time" | "stdlib.log" => {
                let (wall, mono) = self.clock();
                TimeContext::fixed(wall, mono).with_vm_clock(|| driver.run(&request))
            }
            _ => driver.run(&request),
        };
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
        let code = outcome.code();
        let exit = outcome.exit_code().as_process_code();
        let diagnostics = if outcome.is_success() && outcome.report().is_none() {
            String::new()
        } else {
            format!("{outcome:?}")
        };
        let caught = self
            .caught
            .filter(|code| stdout.lines().any(|line| line == *code));
        if let Some(root) = evidence_root() {
            let directory = root.join(alias);
            fs::create_dir(&directory).unwrap();
            fs::write(directory.join("source.xiao"), source.as_bytes()).unwrap();
            fs::write(directory.join("expected.stdout"), &self.golden).unwrap();
            fs::write(directory.join("stdout.bin"), stdout.as_bytes()).unwrap();
            fs::write(directory.join("stderr.bin"), diagnostics.as_bytes()).unwrap();
            write_json(
                &directory.join("vm.json"),
                &json!({"alias": alias, "module": self.canonical, "loaded_modules": modules,
                        "capabilities": self.capabilities, "exit": exit, "error": code,
                        "caught_error_in_stdout": caught,
                        "cwd": std::env::current_dir().unwrap()}),
            );
        }
        assert_eq!(exit, 0, "{alias}: {outcome:?}");
        assert!(
            code.is_none() && diagnostics.is_empty(),
            "{alias}: {outcome:?}"
        );
        assert!(
            modules.contains(&self.canonical.as_str()),
            "{alias}: {modules:?}"
        );
        assert_eq!(caught, self.caught, "{alias}: {stdout:?}");
        assert_eq!(stdout.as_bytes(), self.golden, "{alias}");
        stdout
    }
}
