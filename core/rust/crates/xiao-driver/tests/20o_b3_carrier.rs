//! B3-6 的官方导入、类型化 IR 和生产字节码回归。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use xiao_artifacts::Digest256;
use xiao_bytecode::lower_program;
use xiao_codegen_llvm::{CodegenError, NativeBuild};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, DriverRequest, FrontendCompiler,
    FrontendRequest, FrontendVmDriver, PROTOCOL_VERSION, ProtocolRequest, ProtocolResponse,
    ProtocolTarget, RunOptions, SourceIdentity, build_archive, dispatch,
};
use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_STDOUT, DeclarationStatus, IntrinsicId, by_id};
use xiao_ir::{IrExpressionKind, IrModule, IrStatementKind};
use xiao_package::{CacheLayout, ENVIRONMENT_METADATA_FILE, source_directory_digest};
use xiao_runtime::time::TimeContext;
use xiao_standard_library::{STANDARD_LIBRARY_ROOT_ENV, canonical_module_identity};
use xiao_vm::VmEvent;

/// B3-6B 的前端与生产字节码断言，复用本文件的冻结导出清单。
#[path = "20o_b3_carrier/types_ir_tac.rs"]
mod types_ir_tac;

/// 同源 VM、可移植产物和真实归档回放。
#[path = "20o_b3_carrier/replays.rs"]
mod replays;

/// Windows、Linux 和 macOS 使用相同的原生验收入口。
#[path = "20o_b3_carrier/native.rs"]
mod carrier_native;

#[path = "20o_b3_carrier/run_control.rs"]
/// 六模块的能力、运行控制与宿主提交验收。
mod run_control;

/// 六模块结果的并发值、运行快照与边界清理验收。
#[path = "20o_b3_carrier/concurrency.rs"]
mod concurrency;

/// 验证公开模块结果在既有并发边界的通过和拒绝行为。
#[test]
fn carrier_concurrency_value_boundaries() {
    replays::isolated_with_evidence(
        "carrier_concurrency_value_boundaries",
        "B3-6E",
        "XIAO_B3_6E_EVIDENCE",
        concurrency::check,
    );
}

/// 验证六模块的能力、执行中断和宿主提交边界。
#[test]
fn carrier_capabilities_and_run_control() {
    replays::isolated_with_evidence(
        "carrier_capabilities_and_run_control",
        "B3-6D",
        "XIAO_B3_6D_EVIDENCE",
        run_control::check,
    );
}

/// 使用真实工具链构建两档，并用产品验证器核对 Runtime 组件。
#[test]
#[ignore = "需要指定目标、LLVM 工具链及两份发布 Runtime"]
fn carrier_native_matches_vm() {
    replays::isolated("carrier_native_matches_vm", carrier_native::check);
}

/// 核对两条导入路径和六模块混合程序的缓存及删源回放。
#[test]
fn carrier_replays_xiaoc_and_xar() {
    replays::isolated("carrier_replays_xiaoc_and_xar", replays::check);
}

/// 精确验证六模块的调用类型、所有权和两种宽度的 TAC 往返。
#[test]
fn carrier_types_ir_tac() {
    types_ir_tac::check();
}

/// 两条公开导入路径。
const PREFIXES: [&str; 2] = ["std", "stdlib"];
/// 隔离子进程的任务路径。
const TASK_ENV: &str = "XIAO_B3_6A_CARRIER_TASK";
/// 保留混合导入中的完整 VM 事件。
const EVENT_CAPACITY: usize = 4096;
/// 负例中一旦进入用户代码就会观察到的输出。
const USER_PRINT: &str = "print(\"carrier user code ran\")\n";
/// 用户代码正常执行时的对应输出。
const USER_OUTPUT: &str = "carrier user code ran\n";

/// 冻结的导出及包装器调用形状。
struct Export {
    name: &'static str,
    arguments: &'static str,
    parameters: &'static [&'static str],
    intrinsic: Option<u32>,
    returns_value: bool,
}

/// 构造一个只转发位置参数的宿主包装器条目。
const fn wrapper(
    name: &'static str,
    arguments: &'static str,
    parameters: &'static [&'static str],
    intrinsic: u32,
    returns_value: bool,
) -> Export {
    Export {
        name,
        arguments,
        parameters,
        intrinsic: Some(intrinsic),
        returns_value,
    }
}

/// 逐项登记 B3-6 的冻结导出，每组第一项用于混合导入。
const MODULES: &[(&str, &[Export])] = &[
    (
        "time",
        &[
            wrapper("utc_now", "\"ms\"", &["unit"], 49, true),
            wrapper("monotonic", "\"ns\"", &["unit"], 50, true),
            wrapper("format_utc", "0, \"ms\"", &["unix_time", "unit"], 51, true),
            wrapper("sleep", "0, \"ms\"", &["duration", "unit"], 52, false),
        ],
    ),
    (
        "args",
        &[
            wrapper("program_name", "", &[], 53, true),
            wrapper("argv", "", &[], 54, true),
        ],
    ),
    (
        "cli",
        &[Export {
            name: "split_terminator",
            arguments: "[\"x\", \"--\", \"y\"]",
            parameters: &["values"],
            intrinsic: None,
            returns_value: true,
        }],
    ),
    (
        "fs",
        &[
            wrapper("list_dir", "\"demo\"", &["path"], 56, true),
            wrapper(
                "write_text",
                "\"demo/a.txt\", \"x\", false",
                &["path", "text", "overwrite"],
                55,
                false,
            ),
            wrapper("remove", "\"demo/a.txt\"", &["path"], 57, false),
            wrapper(
                "rename",
                "\"demo/a.txt\", \"demo/b.txt\", false",
                &["source", "destination", "overwrite"],
                58,
                false,
            ),
            wrapper("metadata", "\"demo/a.txt\"", &["path"], 59, true),
        ],
    ),
    (
        "env",
        &[
            wrapper("get", "\"XIAO_CARRIER\"", &["name"], 60, true),
            wrapper(
                "set",
                "\"XIAO_CARRIER\", \"x\"",
                &["name", "value"],
                61,
                false,
            ),
            wrapper("unset", "\"XIAO_CARRIER\"", &["name"], 62, true),
        ],
    ),
    (
        "log",
        &[wrapper(
            "write",
            "\"info\", \"carrier\", \"stdout\"",
            &["level", "message", "target"],
            63,
            false,
        )],
    ),
];

/// 持有本测试排他创建的任务根目录。
struct TaskDirectory(PathBuf);

impl Drop for TaskDirectory {
    fn drop(&mut self) {
        if let (Ok(path), Ok(temp)) = (self.0.canonicalize(), std::env::temp_dir().canonicalize())
            && path.parent() == Some(temp.as_path())
            && path
                .file_name()
                .is_some_and(|name| name.to_string_lossy().starts_with("xiao-b3-6a-"))
        {
            fs::remove_dir_all(path).unwrap();
        }
    }
}

/// 定位仓库内的正式源码和夹具。
fn repository() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
}

/// 只在测试子进程内设置官方源码根、缓存和工作目录。
#[test]
fn carrier_imports_exports_and_isolation() {
    with_isolated_standard_library("carrier_imports_exports_and_isolation", check_carrier);
}

/// 官方时间模块移除导出后，两种路径的限定成员和选择导入均在前端拒绝。
#[test]
fn official_qualified_member_missing_export_is_source_rejected() {
    with_isolated_standard_library(
        "official_qualified_member_missing_export_is_source_rejected",
        check_qualified_member_removal,
    );
}

/// 给测试子进程分配可变的官方源码副本和独立缓存。
fn with_isolated_standard_library(name: &str, check: impl FnOnce(&Path)) {
    if let Some(task) = std::env::var_os(TASK_ENV) {
        check(Path::new(&task));
        return;
    }

    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::env::temp_dir().join(format!("xiao-b3-6a-{}-{stamp}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let task = TaskDirectory(root);
    let stdlib = task.0.join("stdlib");
    let work = task.0.join("work");
    fs::create_dir(&stdlib).unwrap();
    fs::create_dir(&work).unwrap();
    fs::create_dir(work.join("demo")).unwrap();
    for entry in fs::read_dir(repository().join("stdlib")).unwrap() {
        let entry = entry.unwrap();
        if entry
            .path()
            .extension()
            .is_some_and(|extension| extension == "xiao")
        {
            fs::copy(entry.path(), stdlib.join(entry.file_name())).unwrap();
        }
    }
    let output = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--nocapture"])
        .env(TASK_ENV, &task.0)
        .env(STANDARD_LIBRARY_ROOT_ENV, stdlib)
        .env("XIAO_HOME", task.0.join("home"))
        .env_remove("XIAO_ACTIVE_ENV")
        .current_dir(work)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    for line in stdout.lines().filter(|line| line.starts_with("B3-6")) {
        println!("{line}");
    }
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "隔离子进程退出 {:?}\n{stdout}\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(stdout.contains(&format!("test {name} ... ok")));
}

/// 用固定时间验证合法调用，并对照移除后的诊断和用户事件。
fn check_qualified_member_removal(task: &Path) {
    let official = task.join("stdlib/time.xiao");
    let original = fs::read_to_string(&official).unwrap();
    let removed = &original[original.find("def monotonic(").unwrap()..];
    let options = RunOptions {
        capabilities: CAPABILITY_CLOCK | CAPABILITY_STDOUT,
        ..RunOptions::default()
    };
    let run = |source: &str| {
        TimeContext::fixed(0, 0).with_vm_clock(|| run_source(source, options.clone()))
    };
    let mut missing = Vec::new();
    for prefix in PREFIXES {
        let qualified = [
            format!("import {prefix}.time\n{USER_PRINT}print({prefix}.time.utc_now(\"ms\"))\n"),
            format!("import {prefix}.time as time\n{USER_PRINT}print(time.utc_now(\"ms\"))\n"),
            format!("from {prefix} import time\n{USER_PRINT}print(time.utc_now(\"ms\"))\n"),
        ];
        for source in &qualified {
            assert_run(
                run(source),
                source,
                format!("{USER_OUTPUT}0\n").as_bytes(),
                &["stdlib.time"],
            );
        }
        let selected = format!("{USER_PRINT}from {prefix}.time import utc_now\n");
        missing.extend([selected].into_iter().chain(qualified));
    }
    fs::write(&official, removed).unwrap();
    let mut responses: Vec<_> = missing.iter().map(|source| run(source)).collect();

    // 项目依赖在导入之前已有用户语句，入口编译应发现依赖里的成员错误。
    let main = task.join("work/main.xiao");
    let entry = format!("{USER_PRINT}import helper\n");
    let dependency = "import std.time as clock\ndef read()\n    return (clock).utc_now(\"ms\")\n";
    fs::write(&main, &entry).unwrap();
    fs::write(main.with_file_name("helper.xiao"), dependency).unwrap();
    missing.push(dependency.into());
    responses.push(run_source_at(&entry, Some(&main), options.clone()));

    // 重新赋值的选择导入绑定已指向表对象，沿该对象的成员规则处理。
    let shadow = "from std import time\n[ClockFixture]\n    utc_now = 7\ntime = ClockFixture\nprint(time.utc_now)\n";
    assert_run(run(shadow), shadow, b"7\n", &["stdlib.time"]);

    for (source, response) in missing.iter().zip(&responses) {
        let raw = serde_json::to_value(response).unwrap();
        let stdout: String = raw["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["kind"] == "intrinsic_output")
            .map(|event| event["data"]["text"].as_str().unwrap())
            .collect();
        println!(
            "B3-6-FIX-A source={source:?} exit={} stdout={stdout:?} diagnostics={} report={}",
            raw["exit_code"], raw["diagnostics"], raw["report"]
        );
    }
    for (source, response) in missing.iter().zip(responses) {
        let ProtocolResponse::Result {
            exit_code: 1,
            diagnostics,
            events,
            metrics: None,
            report: None,
            ..
        } = response
        else {
            panic!("{source}{response:?}");
        };
        assert!(events.is_empty(), "{source}{events:?}");
        let diagnostic = diagnostics
            .iter()
            .find(|item| item.code == "X05-MODULE-005")
            .unwrap_or_else(|| panic!("{source}{diagnostics:?}"));
        assert_eq!(diagnostic.message_id, "x05.module.missing_import_symbol");
        let params = serde_json::to_value(&diagnostic.params).unwrap();
        assert_eq!(params["target"]["value"], "stdlib.time");
        assert_eq!(params["symbol"]["value"], "utc_now");
        let span = diagnostic.span.unwrap();
        assert_eq!(&source[span.start..span.end], "utc_now");
    }
}

/// 只借用冻结清单里登记的产品输入和黄金。
struct Tutorial {
    source: [String; 2],
    golden: Vec<u8>,
    options: RunOptions,
    clock: (i64, u64),
}

impl Tutorial {
    /// 复算原始字节及仅替换首条模块导入的别名字节。
    fn load(case: &Value, module: &str) -> Self {
        let prefix = repository().join(case["product_fixture_prefix"].as_str().unwrap());
        let source = fs::read_to_string(prefix.with_extension("xiao")).unwrap();
        let golden = fs::read(prefix.with_extension("stdout")).unwrap();
        let import = format!("from std.{module} import ");
        assert!(source.starts_with(&import));
        let alias = source.replacen(&import, &format!("from stdlib.{module} import "), 1);
        assert_frozen(source.as_bytes(), &case["assets"]["source"]);
        assert_frozen(alias.as_bytes(), &case["alias_source"]);
        assert_frozen(&golden, &case["assets"]["golden"]);
        let input = if case["assets"].get("input").is_some() {
            let bytes = fs::read(prefix.with_extension("input.json")).unwrap();
            assert_frozen(&bytes, &case["assets"]["input"]);
            serde_json::from_slice::<Value>(&bytes).unwrap()
        } else {
            Value::Null
        };
        let options = RunOptions {
            capabilities: u64::from_str_radix(
                case["capabilities"]["mask"]
                    .as_str()
                    .unwrap()
                    .strip_prefix("0x")
                    .unwrap(),
                16,
            )
            .unwrap(),
            arguments: (module == "args").then(|| serde_json::from_value(input.clone()).unwrap()),
            environment: input
                .get("environment")
                .map(|entries| serde_json::from_value(entries.clone()).unwrap()),
            event_capacity: EVENT_CAPACITY,
            timeout_ms: Some(30_000),
            ..Default::default()
        };
        let clock = (
            input["wall_clock_unix_ms"].as_i64().unwrap_or_default(),
            input["monotonic_elapsed_ns"].as_u64().unwrap_or_default(),
        );
        Self {
            source: [source, alias],
            golden,
            options,
            clock,
        }
    }

    /// 每次回放从冻结的墙钟和单调钟位置开始。
    fn clock(&self) -> TimeContext {
        TimeContext::fixed(self.clock.0, self.clock.1)
    }
}

/// 用原始 UTF-8/LF 字节对账冻结摘要。
fn assert_frozen(bytes: &[u8], record: &Value) {
    assert_eq!(bytes.len() as u64, record["bytes"].as_u64().unwrap());
    assert_eq!(
        Digest256::of_bytes(bytes).as_hex(),
        record["sha256"].as_str().unwrap()
    );
    assert!(
        std::str::from_utf8(bytes).is_ok() && !bytes.contains(&b'\r') && bytes.ends_with(b"\n")
    );
}

/// 通过源码协议入口执行，保留实际诊断、退出码和加载事件。
fn run_source(source: &str, options: RunOptions) -> ProtocolResponse {
    run_source_at(source, None, options)
}

/// 使用可选的实际源码路径执行同一源码协议入口。
fn run_source_at(source: &str, path: Option<&Path>, options: RunOptions) -> ProtocolResponse {
    dispatch(ProtocolRequest::Run {
        request_id: "b3-6a-source".into(),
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
            text: source.into(),
        },
        options,
    })
}

/// 对比完整的 VM 输出字节和去重前的模块加载序列。
fn assert_run(response: ProtocolResponse, context: &str, expected: &[u8], modules: &[&str]) {
    let ProtocolResponse::Result {
        exit_code: 0,
        report: None,
        events,
        metrics: Some(metrics),
        ..
    } = response
    else {
        panic!("{context}: {response:?}");
    };
    assert_eq!(metrics.dropped_events, 0, "{context}");
    let output: String = events
        .iter()
        .filter(|event| event.kind == "intrinsic_output")
        .map(|event| event.data["text"].as_str().unwrap())
        .collect();
    let loaded: Vec<_> = events
        .iter()
        .filter(|event| event.kind == "module_loaded")
        .map(|event| event.data["module"].as_str().unwrap())
        .collect();
    assert_eq!(output.as_bytes(), expected, "{context}: {output:?}");
    // 首个加载事件属于入口，其余事件才是本次导入的模块。
    assert_eq!(loaded.get(1..), Some(modules), "{context}: {loaded:?}");
}

/// 源码拒绝在 VM 指标和事件产生前返回。
fn assert_rejected(label: &str, source: &str, code: &str, target: &str) {
    let response = run_source(source, RunOptions::default());
    let ProtocolResponse::Result {
        exit_code: 1,
        exit_name,
        diagnostics,
        report: None,
        events,
        metrics: None,
        ..
    } = response
    else {
        panic!("{label}: {response:?}");
    };
    assert_eq!(exit_name, "source_rejected");
    assert!(events.is_empty(), "{label}: {events:?}");
    assert!(
        diagnostics
            .iter()
            .any(|item| item.code == code && item.message.contains(target)),
        "{label}: {diagnostics:?}"
    );
    println!("B3-6A reject={label} code={code} exit=1 events=0");
}

/// 对照真实 IR 模块的导出集合及每个函数体的转发形状。
fn assert_exports(module: &str, imported: &IrModule, exports: &[Export]) {
    let mut actual: Vec<_> = imported
        .symbols
        .iter()
        .map(|symbol| {
            assert_eq!((&*symbol.kind, &*symbol.origin), ("function", "local"));
            symbol.name.as_str()
        })
        .collect();
    let mut expected: Vec<_> = exports.iter().map(|export| export.name).collect();
    actual.sort_unstable();
    expected.sort_unstable();
    assert_eq!(actual, expected, "{}", imported.name);
    for export in exports {
        let name = export.name;
        let function = imported.body.iter().find(|statement| {
            matches!(&statement.kind, IrStatementKind::Function { name: item, .. } if item.text == name)
        }).unwrap();
        let IrStatementKind::Function {
            parameters, body, ..
        } = &function.kind
        else {
            unreachable!();
        };
        let parameters: Vec<_> = parameters
            .iter()
            .map(|param| param.name.text.as_str())
            .collect();
        assert_eq!(parameters, export.parameters, "{module}.{name}");
        if let Some(id) = export.intrinsic {
            let declaration = by_id(IntrinsicId::new(id).unwrap()).unwrap();
            assert_eq!(declaration.public_name, format!("os_{module}_{name}"));
            assert_eq!(declaration.status, DeclarationStatus::Active);
            let value = match (&body[..], export.returns_value) {
                ([statement], true) => match &statement.kind {
                    IrStatementKind::Return { value: Some(value) } => value,
                    kind => panic!("{module}.{name}: {kind:?}"),
                },
                ([statement], false) => match &statement.kind {
                    IrStatementKind::Expression { value } => value,
                    kind => panic!("{module}.{name}: {kind:?}"),
                },
                _ => panic!("{module}.{name}: {body:?}"),
            };
            let IrExpressionKind::IntrinsicCall {
                id: actual,
                arguments,
            } = &value.kind
            else {
                panic!("{module}.{name}: {value:?}");
            };
            assert_eq!(*actual, id);
            assert_eq!(arguments.len(), parameters.len());
            for (argument, parameter) in arguments.iter().zip(parameters) {
                assert_eq!(
                    (argument.kind.as_str(), &argument.name),
                    ("positional", &None)
                );
                assert!(matches!(&argument.value.kind,
                    IrExpressionKind::Name { name } if name.text == parameter));
            }
        } else {
            let IrStatementKind::Return { value: Some(value) } = &body.last().unwrap().kind else {
                panic!("{module}.{name}: 缺少语言数组返回");
            };
            let IrExpressionKind::Array { elements } = &value.kind else {
                panic!("{module}.{name}: {value:?}");
            };
            assert_eq!(elements.len(), 2);
            for (element, group) in elements.iter().zip(["before", "after"]) {
                assert!(
                    matches!(&element.kind, IrExpressionKind::Name { name } if name.text == group)
                );
            }
        }
    }
}

/// 用同一应用里的选择导入和模块限定访问证明两条路径共享初始化。
fn mixed_source(module: &str, export: &Export) -> String {
    let Export {
        name, arguments, ..
    } = export;
    format!(
        "from std.{module} import {name} as short_name\n\
         from stdlib.{module} import {name} as long_name\n\
         import std.{module}\n\
         import stdlib.{module} as qualified\n\
         short_name({arguments})\nlong_name({arguments})\n\
         std.{module}.{name}({arguments})\nqualified.{name}({arguments})\n{USER_PRINT}"
    )
}

/// 混合调用的固定输出，包括 log 导出的四条写入。
fn mixed_output(module: &str) -> String {
    if module == "log" {
        "2000-01-01T00:00:00.000Z INFO carrier\n".repeat(4) + USER_OUTPUT
    } else {
        USER_OUTPUT.to_owned()
    }
}

/// 对照双路径冻结夹具，并对每个模块执行移除和重放。
fn check_carrier(task: &Path) {
    let manifest: Value = serde_json::from_str(include_str!(
        "../../../../../docs/DevDocs/assets/20o-b3/entry-20261124-b3-0e/tutorials.json"
    ))
    .unwrap();
    let registry: Value =
        serde_json::from_str(include_str!("../../../../../docs/module-registry.json")).unwrap();
    assert_eq!(manifest["aliases"], json!(PREFIXES));
    assert_eq!(manifest["alias_rule"], "replace_first_module_import_only");
    assert_eq!(MODULES.len(), 6);
    assert_eq!(
        MODULES
            .iter()
            .map(|(_, exports)| exports.len())
            .sum::<usize>(),
        16
    );
    for &(module, exports) in MODULES {
        let identity = format!("stdlib.{module}");
        let case = &manifest["cases"][module];
        assert_eq!(case["canonical_module"], identity);
        let entry = registry["modules"]
            .as_array()
            .unwrap()
            .iter()
            .find(|entry| entry["id"] == identity)
            .unwrap();
        let status = entry["status"].as_str().expect("模块登记状态");
        assert!(
            matches!(status, "planned" | "verified"),
            "{identity}: {status}"
        );
        let page =
            fs::read_to_string(repository().join(format!("docs/UseDocs/library/{module}.md")))
                .expect("读取正式教程");
        let page = page.replace("\r\n", "\n");
        let front_matter = page
            .strip_prefix("---\n")
            .and_then(|page| page.split_once("\n---\n"))
            .expect("读取正式教程元数据")
            .0;
        let mut page_statuses = front_matter
            .lines()
            .filter_map(|line| line.strip_prefix("status: "));
        assert_eq!(page_statuses.next(), Some(status), "{identity}");
        assert!(page_statuses.next().is_none(), "{identity}");
        assert!(
            entry["code"]
                .as_array()
                .unwrap()
                .contains(&json!(format!("stdlib/{module}.xiao")))
        );
        let tutorial = Tutorial::load(case, module);
        let mut loaded = vec![identity.as_str()];
        match module {
            "time" => loaded.push("stdlib.text"),
            "fs" => loaded.push("stdlib.os"),
            _ => {}
        }
        for (prefix, source) in PREFIXES.into_iter().zip(&tutorial.source) {
            let import = format!("{prefix}.{module}");
            assert_eq!(
                canonical_module_identity(&import).as_deref(),
                Some(identity.as_str())
            );
            let artifact = FrontendCompiler::new()
                .compile(&FrontendRequest::from_text(source))
                .unwrap();
            let alternate = format!("std.{module}");
            let interfaces: Vec<_> = artifact
                .ir
                .modules
                .iter()
                .filter(|item| item.name == identity || item.name == alternate)
                .collect();
            assert_eq!(interfaces.len(), 1, "{import}");
            assert_eq!(interfaces[0].name, identity);
            assert_exports(module, interfaces[0], exports);
            tutorial.clock().with_vm_clock(|| {
                assert_run(
                    run_source(source, tutorial.options.clone()),
                    &import,
                    &tutorial.golden,
                    &loaded,
                );
            });
            println!(
                "B3-6A tutorial={import} canonical={identity} exports={} stdout_bytes={} exit=0",
                exports.len(),
                tutorial.golden.len()
            );
        }
        assert_eq!(fs::read_dir("demo").unwrap().count(), 0, "{module}");
        check_module_removal(task, module, &identity, &tutorial, exports);
        check_export_removal(task, module, &identity, exports);
    }
    check_package_isolation(task);
}

/// 核对实际归档索引、同源克隆 IR 和单个官方模块移除后的诊断。
fn check_module_removal(
    task: &Path,
    module: &str,
    identity: &str,
    tutorial: &Tutorial,
    exports: &[Export],
) {
    let source = mixed_source(module, &exports[0]);
    let golden = mixed_output(module);
    let app = task.join(module);
    fs::create_dir(&app).unwrap();
    let input = app.join("main.xiao");
    fs::write(&input, &source).unwrap();
    let mut build = ArchiveBuildRequest::new(&input);
    build.cache_root = Some(task.join("archive-cache"));
    let archive = build_archive(&build, &CancellationToken::new()).unwrap();
    let raw = fs::read(&archive.output).unwrap();
    let decoded = xiao_xar::decode_xar(&raw).unwrap();
    let index = decoded.index();
    assert_eq!(
        (
            index.schema_major,
            index.schema_minor,
            index.generator_version
        ),
        (1, 1, Some(xiao_codegen_llvm::CODEGEN_VERSION))
    );
    assert_eq!(index.runtime_abi_min, xiao_runtime_abi::ABI_ENCODED_VERSION);
    assert_eq!(index.runtime_abi_max, index.runtime_abi_min);
    assert_eq!(index.stdlib_interface_version, 1);
    assert_eq!(index.stdlib_modules, [identity]);
    assert_eq!(index.entries.len(), 1);
    let entry = xiao_bytecode::decode_xiaoc(&decoded.read_entry().unwrap()).unwrap();
    assert!(
        entry
            .program
            .functions
            .iter()
            .all(|function| { exports.iter().all(|export| function.name != export.name) })
    );
    let replay = || {
        dispatch(ProtocolRequest::RunArchive {
            request_id: "b3-6a-archive".into(),
            protocol_version: PROTOCOL_VERSION,
            core_version: CORE_VERSION,
            locale: None,
            path: archive.output.display().to_string(),
            options: tutorial.options.clone(),
            diagnostics: None,
            debug: false,
        })
    };
    let frontend = FrontendRequest::from_text(&source);
    let artifact = FrontendCompiler::new().compile(&frontend).unwrap();
    let cloned = artifact.clone();
    let driver = DriverRequest::new(frontend)
        .with_capabilities(tutorial.options.capabilities)
        .unwrap()
        .with_event_capacity(EVENT_CAPACITY);
    fs::remove_file(&input).unwrap();
    tutorial.clock().with_vm_clock(|| {
        assert_run(
            run_source(&source, tutorial.options.clone()),
            "混合导入",
            golden.as_bytes(),
            &[identity],
        );
    });
    tutorial.clock().with_vm_clock(|| {
        assert_run(replay(), "归档重放", golden.as_bytes(), &[identity]);
    });
    println!(
        "B3-6A mixed={identity} vm_loads=1 archive_loads=1 requirements=1 app_removed=true exit=0"
    );

    let program = lower_program(&cloned.ir);
    let no_loader = xiao_vm::run_request(
        &xiao_vm::RunRequest::new(&cloned.ir, &program).with_event_capacity(EVENT_CAPACITY),
    );
    let xiao_vm::RunResult::Error(error) = no_loader.result else {
        panic!("{identity}: {no_loader:?}");
    };
    assert_eq!(error.code(), "X06-RUNTIME-012");
    assert!(error.message().contains("未注册模块编译器"), "{error:?}");
    assert_no_user_output(&no_loader.events, &[]);
    println!("B3-6A missing_loader={identity} code=X06-RUNTIME-012 output=0 imports=0");

    let official = task.join("stdlib").join(format!("{module}.xiao"));
    let original = fs::read(&official).unwrap();
    fs::remove_file(&official).unwrap();
    for prefix in PREFIXES {
        let label = format!("{prefix}.{module}");
        let missing = format!("{USER_PRINT}from {label} import {}\n", exports[0].name);
        assert_rejected(&label, &missing, "X05-MODULE-004", identity);
    }
    let outcome = FrontendVmDriver::new().run_artifact(&cloned, &driver);
    assert_eq!(
        outcome.exit_code().as_process_code(),
        3,
        "{identity}: {outcome:?}"
    );
    assert_eq!(outcome.code(), Some("X06-RUNTIME-012"));
    assert!(
        outcome.report().unwrap().message.contains(identity),
        "{outcome:?}"
    );
    assert_no_user_output(outcome.as_executed().unwrap().events(), &[]);
    println!(
        "B3-6A removed={identity} carrier=cloned-ir code=X06-RUNTIME-012 exit=3 output=0 imports=0"
    );
    let response = replay();
    let ProtocolResponse::Error {
        exit_code: 2,
        error,
        report: None,
        ..
    } = response
    else {
        panic!("{identity}: {response:?}");
    };
    assert_eq!(error.code, "X17-XAR-008");
    assert!(error.message.contains(identity), "{error:?}");
    println!("B3-6A removed={identity} carrier=archive code=X17-XAR-008 exit=2 preflight=true");
    fs::write(&official, original).unwrap();
    tutorial.clock().with_vm_clock(|| {
        assert_run(
            replay(),
            "恢复源码后重放原归档",
            golden.as_bytes(),
            &[identity],
        );
    });
    assert_eq!(fs::read(&archive.output).unwrap(), raw);
    println!("B3-6A restored={identity} archive_loads=1 exit=0");
}

/// VM 已进入入口时，允许其加载事件和指定的官方依赖事件。
fn assert_no_user_output(events: &[VmEvent], dependencies: &[&str]) {
    let mut modules = Vec::new();
    for event in events {
        match event {
            VmEvent::IntrinsicOutput { text } => panic!("意外用户输出：{text:?}"),
            VmEvent::ModuleLoaded { module } => modules.push(module.as_str()),
            _ => {}
        }
    }
    assert_eq!(modules.get(1..), Some(dependencies), "{modules:?}");
}

/// 使用原始源码和克隆 IR 分别验证每个选中导出的移除。
fn check_export_removal(task: &Path, module: &str, identity: &str, exports: &[Export]) {
    let official = task.join("stdlib").join(format!("{module}.xiao"));
    let original = fs::read_to_string(&official).unwrap();
    for export in exports {
        let Export {
            name, arguments, ..
        } = export;
        let start = original.find(&format!("def {name}(")).unwrap();
        let end = original[start + 1..]
            .find("\ndef ")
            .map_or(original.len(), |next| start + 1 + next);
        let removed = format!("{}{}", &original[..start], &original[end..]);
        for prefix in PREFIXES {
            let label = format!("{prefix}.{module}.{name}");
            let import = format!("from {prefix}.{module} import {name} as selected");
            let source = format!("{import}\n{USER_PRINT}selected({arguments})\n");
            let request = FrontendRequest::from_text(source);
            let artifact = FrontendCompiler::new().compile(&request).unwrap();
            let native = NativeBuild::new();
            native
                .lower(&artifact.ir, &Default::default())
                .unwrap_or_else(|error| panic!("{label}: {error:?}"));
            let mut broken = artifact.ir.clone();
            let body = &mut broken
                .modules
                .iter_mut()
                .find(|item| item.name == identity)
                .unwrap()
                .body;
            let before = body.len();
            body.retain(|statement| {
                !matches!(&statement.kind, IrStatementKind::Function { name: function, .. } if function.text == *name)
            });
            assert_eq!(before - body.len(), 1, "{label}");
            let result = native.lower(&broken, &Default::default());
            let Err(CodegenError::Unsupported {
                feature,
                span: Some(span),
            }) = result
            else {
                panic!("{label}: {result:?}");
            };
            assert_eq!(feature, format!("官方函数 {identity}.{name} 未静态链接"));
            assert_eq!((span.start, span.end), (0, import.len()), "{label}");
            println!(
                "B3-6A removed={label} carrier=llvm canonical={identity}.{name} reason=Unsupported span={}..{}",
                span.start, span.end
            );

            let missing = format!("{USER_PRINT}from {prefix}.{module} import {name}\n");
            fs::write(&official, &removed).unwrap();
            assert_rejected(&label, &missing, "X05-MODULE-005", identity);
            let outcome =
                FrontendVmDriver::new().run_artifact(&artifact, &DriverRequest::new(request));
            assert_eq!(
                outcome.exit_code().as_process_code(),
                3,
                "{label}: {outcome:?}"
            );
            assert_eq!(outcome.code(), Some("X06-RUNTIME-012"), "{label}");
            let message = &outcome.report().unwrap().message;
            assert!(
                message.contains(&format!("官方标准库模块 {module}"))
                    && message.contains(&format!("导出 ascii:{name} 不存在")),
                "{label}: {message}"
            );
            assert_no_user_output(outcome.as_executed().unwrap().events(), &[identity]);
            println!(
                "B3-6A removed={label} carrier=cloned-ir canonical={identity} code=X06-RUNTIME-012 exit=3 output=0 imports=1"
            );
            fs::write(&official, &original).unwrap();
        }
    }
    for prefix in PREFIXES {
        let name = exports[0].name;
        let source = format!(
            "{USER_PRINT}from {prefix}.{module} import {name} as correct_alias\nprint(wrong_alias)\n"
        );
        assert_rejected(
            &format!("{prefix}.{module}:wrong_alias"),
            &source,
            "X02-TYPE-001",
            "wrong_alias",
        );
    }
}

/// 安装同名包的可读环境映射，由真实驱动加载官方路径和普通包对照。
fn check_package_isolation(task: &Path) {
    let source = task.join("package-source");
    fs::create_dir(&source).unwrap();
    for &(module, exports) in MODULES {
        fs::write(
            source.join(format!("{module}.xiao")),
            format!(
                "print(\"package module initialized\")\npackage_value = 99\ndef {}() -> int\n    return 99\n",
                exports[0].name,
            ),
        )
        .unwrap();
    }
    let digest = source_directory_digest(&source).unwrap();
    let layout = CacheLayout::from_environment().unwrap();
    let package = layout.source_object_path(&digest).unwrap();
    fs::create_dir_all(&package).unwrap();
    for entry in fs::read_dir(&source).unwrap() {
        let entry = entry.unwrap();
        fs::copy(entry.path(), package.join(entry.file_name())).unwrap();
    }
    let environment = layout.global_environment_path("global").unwrap();
    fs::create_dir_all(&environment).unwrap();
    let install = |roots: &[&str]| {
        let mappings: Vec<_> = roots.iter().map(|root| json!({
            "package": { "name": root, "version": "1.0.0",
                "source": { "source_id": format!("path:/{root}"), "alias": null, "display_name": root } },
            "object": { "digest": digest, "object_kind": "source" }
        })).collect();
        fs::write(
            environment.join(ENVIRONMENT_METADATA_FILE),
            json!({
                "metadata_version": 2, "logical_name": "global",
                "directory_name": environment.file_name().unwrap().to_str().unwrap(),
                "config_fingerprint": "config", "toolchain_fingerprint": "toolchain",
                "target_fingerprint": "target", "environment_fingerprint": "environment",
                "lockfile_summary": null, "package_mappings": mappings
            })
            .to_string(),
        )
        .unwrap();
    };
    install(&["carrier", "std"]);
    for &(module, exports) in MODULES {
        let identity = format!("stdlib.{module}");
        let package = format!("package:carrier.{module}");
        let mixed = mixed_source(module, &exports[0]);
        let expected = mixed_output(module);
        let options = RunOptions {
            capabilities: 0xA7,
            event_capacity: EVENT_CAPACITY,
            ..Default::default()
        };
        TimeContext::fixed(946_684_800_000, 0).with_vm_clock(|| {
            assert_run(
                run_source(&mixed, options.clone()),
                &identity,
                expected.as_bytes(),
                &[&identity],
            );
        });
        let source = format!("print(carrier.{module}.package_value)\n{mixed}");
        let output = format!("package module initialized\n99\n{expected}");
        TimeContext::fixed(946_684_800_000, 0).with_vm_clock(|| {
            assert_run(
                run_source(&source, options),
                &identity,
                output.as_bytes(),
                &[&package, &identity],
            );
        });
        println!(
            "B3-6A isolation={identity} official_loads=1 ordinary={package} ordinary_loads=1 exit=0"
        );
    }
    install(&["stdlib"]);
    for &(module, _) in MODULES {
        for prefix in PREFIXES {
            let source = format!("{USER_PRINT}import {prefix}.{module}\n");
            assert_rejected(
                &format!("{prefix}.{module}:reserved_package"),
                &source,
                "X05-MODULE-003",
                "stdlib",
            );
        }
    }
}
