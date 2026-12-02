//! B5C 的静态承载、归档回放、能力与 Windows 原生产物。

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};
use xiao_driver::{
    CORE_VERSION, CancellationToken, DriverRequest, FrontendContext, FrontendRequest,
    FrontendVmDriver, PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunControl, RunOptions,
    SourceIdentity, dispatch,
};

#[path = "20o_b5_carrier/isolation.rs"]
mod isolation;
#[path = "20o_b5_carrier/products.rs"]
mod products;
#[path = "20o_b5_carrier/types.rs"]
mod types;

const SOURCE: &str = include_str!("20o_b5_carrier/numeric.xiao");
const MODULES: [&str; 4] = [
    "stdlib.decimal",
    "stdlib.fractions",
    "stdlib.statistics",
    "stdlib.random",
];
const TASK: &str = "XIAO_B5C_TASK";

/// 对账冻结声明、静态签名、IR、两种 TAC 编码及官方模块隔离。
#[test]
fn carrier_types_ir_tac() {
    isolated("carrier_types_ir_tac", |root| {
        types::check();
        isolation::check(root);
        println!("B5C 35 项签名、编号与双宽度 TAC，双导入与普通包隔离通过");
    });
}

/// 验证冷写、热命中、删源及两种便携载体的回放。
#[test]
fn carrier_replays_xiaoc_and_xar() {
    isolated("carrier_replays_xiaoc_and_xar", products::replay);
}

/// 验证零能力、Runtime 错误、根控制优先级与重试。
#[test]
fn carrier_capabilities_and_run_control() {
    isolated("carrier_capabilities_and_run_control", |root| {
        for (name, body, code) in [
            ("parse", "d.parse(\"1.\")", "X06-RUNTIME-012"),
            ("resource", "d.parse(\"1e4097\")", "X06-RUNTIME-033"),
            (
                "divide",
                "d.div(d.parse(\"1\"), d.parse(\"0\"), 2, \"floor\")",
                "X06-RUNTIME-013",
            ),
            ("empty", "s.mean([])", "STATISTICS_EMPTY"),
            ("sample", "s.stddev([1.0], true)", "X06-RUNTIME-012"),
            (
                "overflow",
                "s.variance([1e300, -1e300], false)",
                "X06-RUNTIME-009",
            ),
            ("seed", "r.seed(lint(-1))", "X06-RUNTIME-012"),
        ] {
            let text = format!(
                "import std.decimal as d\nimport stdlib.statistics as s\nimport std.random as r\n{body}\n"
            );
            let result = run_source(&text, None, 0);
            assert_eq!(result["exit_code"], 3, "{result}");
            assert_eq!(result["report"]["code"], code, "{result}");
            write_json(&root.join(format!("{name}.json")), &result);
        }
        let path = root.join("main.xiao");
        fs::write(&path, SOURCE).unwrap();
        let run = |control| {
            FrontendVmDriver::new().run(
                &DriverRequest::new(request(&path))
                    .with_capabilities(0)
                    .unwrap()
                    .with_control(control),
            )
        };
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let deadline = RunControl::new().with_timeout(Duration::ZERO);
        for (control, code) in [
            (
                deadline.clone().with_cancellation(cancelled),
                "X09-DRIVER-001",
            ),
            (deadline, "X09-DRIVER-002"),
        ] {
            let result = run(control);
            assert_eq!(result.code(), Some(code));
            assert_eq!(result.exit_code().as_process_code(), 2);
            assert!(result.as_executed().is_none());
        }
        assert!(run(RunControl::new()).is_success());
        println!("B5C 零能力、Runtime 错误、取消优先及运行重试通过");
    });
}

/// 使用同一程序对比 VM、O0 与 O3，核对产品验证器与退出码。
#[test]
#[ignore = "需要显式 LLVM 工具链与本批发布 Runtime"]
fn carrier_native_matches_vm() {
    isolated("carrier_native_matches_vm", products::native);
}

/// 在独立的标准库根设置和缓存环境中执行，按需保留原始产物。
fn isolated(name: &str, check: impl FnOnce(&Path)) {
    if let Some(task) = std::env::var_os(TASK) {
        check(Path::new(&task));
        return;
    }
    let keep = std::env::var_os("XIAO_B5C_EVIDENCE");
    let base = keep.as_ref().map_or_else(std::env::temp_dir, PathBuf::from);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::path::absolute(base)
        .unwrap()
        .join(format!("b5c-{name}-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--include-ignored", "--nocapture"])
        .env(TASK, &root)
        .env("XIAO_HOME", root.join("home"))
        .env("XIAO_STDLIB_ROOT", stdlib())
        .env_remove("XIAO_ACTIVE_ENV")
        .current_dir(&root)
        .output()
        .unwrap();
    println!("B5C {}", root.display());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines().filter(|line| line.starts_with("B5C")) {
        println!("{line}");
    }
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{:?}\n{stdout}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    if keep.is_none() {
        fs::remove_dir_all(root).unwrap();
    }
}

/// 官方源码根。
fn stdlib() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
        .join("stdlib")
}

/// 两组源交换全部短写与全写，保持用例和预期相同。
fn sources() -> [(&'static str, String); 2] {
    [
        ("decimal-short", SOURCE.to_owned()),
        (
            "decimal-full",
            SOURCE
                .replace("stdlib.", "%full%.")
                .replace("std.", "stdlib.")
                .replace("%full%.", "std.")
                .replace("from stdlib import ", "from %full% import ")
                .replace("from std import ", "from stdlib import ")
                .replace("from %full% import ", "from std import "),
        ),
    ]
}

/// 为文件源码设置独立项目根。
fn request(path: &Path) -> FrontendRequest {
    let mut context = FrontendContext::host();
    context.project_root = Some(path.parent().unwrap().to_path_buf());
    FrontendRequest::from_file(path)
        .unwrap()
        .with_context(context)
}

/// 保留运行中的全部测试事件。
fn options(capabilities: u64) -> RunOptions {
    RunOptions {
        capabilities,
        event_capacity: 4096,
        ..Default::default()
    }
}

/// 制作同一生产协议的运行请求，供本进程与独立库根共用。
fn source_request(text: &str, path: Option<&Path>, capabilities: u64) -> ProtocolRequest {
    ProtocolRequest::Run {
        request_id: "b5c-source".into(),
        protocol_version: PROTOCOL_VERSION,
        core_version: CORE_VERSION,
        language_version: "0.1.0".into(),
        runtime_version: "0.1.0".into(),
        locale: None,
        target: ProtocolTarget::host(),
        optimization: Default::default(),
        source: SourceIdentity {
            module: "main".into(),
            path: path.map(|path| path.display().to_string()),
            text: text.into(),
        },
        options: options(capabilities),
    }
}

/// 通过生产协议执行源码。
fn run_source(text: &str, path: Option<&Path>, capabilities: u64) -> Value {
    serde_json::to_value(dispatch(source_request(text, path, capabilities))).unwrap()
}

/// 通过生产协议回放文件载体。
fn run_artifact(path: &Path, operation: &str) -> Value {
    let request = json!({
        "type": operation, "request_id": "b5c-artifact",
        "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
        "path": path, "options": options(0),
    });
    serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
}

/// 检查零输出和规范模块加载序列，拒绝事件丢失。
fn assert_execution(result: &Value, modules: &[&str]) {
    assert_eq!(result["exit_code"], 0, "{result}");
    assert_eq!(result["metrics"]["dropped_events"], 0);
    let events = result["events"].as_array().unwrap();
    assert!(
        events
            .iter()
            .all(|event| event["kind"] != "intrinsic_output")
    );
    let loaded: Vec<_> = events
        .iter()
        .filter(|event| event["kind"] == "module_loaded")
        .map(|event| event["data"]["module"].as_str().unwrap())
        .skip(1)
        .collect();
    assert_eq!(loaded, modules);
}

/// 保存产品的原始结构化结果。
fn write_json(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
