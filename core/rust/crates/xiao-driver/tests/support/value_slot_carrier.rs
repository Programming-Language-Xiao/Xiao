//! B5/B6 值槽载体使用的独立运行环境与协议请求。

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};
use xiao_driver::{
    CORE_VERSION, FrontendContext, FrontendRequest, PROTOCOL_VERSION, ProtocolRequest,
    ProtocolTarget, RunOptions, SourceIdentity, dispatch,
};

/// 在独立的标准库根设置和缓存环境中执行，按需保留原始产物。
pub(super) fn isolated(batch: &str, name: &str, check: impl FnOnce(&Path)) {
    let task = format!("XIAO_{batch}_TASK");
    let tag = batch.to_ascii_lowercase();
    if let Some(task) = std::env::var_os(&task) {
        check(Path::new(&task));
        return;
    }
    let keep = std::env::var_os(format!("XIAO_{batch}_EVIDENCE"));
    let base = keep.as_ref().map_or_else(std::env::temp_dir, PathBuf::from);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::path::absolute(base)
        .unwrap()
        .join(format!("{tag}-{name}-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--include-ignored", "--nocapture"])
        .env(&task, &root)
        .env("XIAO_HOME", root.join("home"))
        .env("XIAO_STDLIB_ROOT", stdlib())
        .env_remove("XIAO_ACTIVE_ENV")
        .current_dir(&root)
        .output()
        .unwrap();
    println!("{batch} {}", root.display());
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines().filter(|line| line.starts_with(batch)) {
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
pub(super) fn stdlib() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
        .join("stdlib")
}

/// 为文件源码设置独立项目根。
pub(super) fn request(path: &Path) -> FrontendRequest {
    let mut context = FrontendContext::host();
    context.project_root = Some(path.parent().unwrap().to_path_buf());
    FrontendRequest::from_file(path)
        .unwrap()
        .with_context(context)
}

/// 保留运行中的全部测试事件。
pub(super) fn options(capabilities: u64) -> RunOptions {
    RunOptions {
        capabilities,
        event_capacity: 4096,
        ..Default::default()
    }
}

/// 制作同一生产协议的运行请求，供本进程与独立库根共用。
pub(super) fn source_request(
    text: &str,
    path: Option<&Path>,
    capabilities: u64,
) -> ProtocolRequest {
    ProtocolRequest::Run {
        request_id: "value-slot-source".into(),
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
pub(super) fn run_source(text: &str, path: Option<&Path>, capabilities: u64) -> Value {
    serde_json::to_value(dispatch(source_request(text, path, capabilities))).unwrap()
}

/// 通过生产协议回放文件载体。
pub(super) fn run_artifact(path: &Path, operation: &str) -> Value {
    let request = json!({
        "type": operation, "request_id": "value-slot-artifact",
        "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
        "path": path, "options": options(0),
    });
    serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
}

/// 检查零输出和规范模块加载序列，拒绝事件丢失。
pub(super) fn assert_execution(result: &Value, modules: &[&str]) {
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
pub(super) fn write_json(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
