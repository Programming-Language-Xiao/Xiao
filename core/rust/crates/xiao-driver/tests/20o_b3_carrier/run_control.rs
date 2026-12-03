//! B3-6D 六模块公开入口的能力、诊断和宿主状态。

use super::replays::{Case, write_json};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use xiao_artifacts::Digest256;
use xiao_bytecode::{XiaocMetadata, encode_xiaoc, lower_program};
use xiao_driver::protocol::RunArguments;
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, ProtocolRequest, RunEnvironment,
    RunOptions, build_archive, dispatch,
};
use xiao_runtime::time::TimeContext;

#[path = "control_boundaries.rs"]
/// 运行级、任务级与宿主提交控制。
mod boundaries;

#[path = "control_native.rs"]
/// 复跑已封存原生程序。
mod native;

/// 缺少能力的冻结 Runtime 诊断。
const DENIED: &str = "X06-RUNTIME-026";
/// 协议快照的独立合成环境键。
const ENV_KEY: &str = "XIAO_B3D_VALUE";
/// 每次运行前创建的文件及字节。
const INITIAL_FILES: &[(&str, &str)] = &[("seed.txt", "before")];
/// 固定时钟下的独立日志黄金。
const LOG_BYTES: &str = "1970-01-01T00:00:00.000Z INFO 承载\n";

/// 独立列出公开导出的最小授权及成功条件。返回值由 Xiao 程序内验证。
struct ExportCase {
    module: &'static str,
    name: &'static str,
    mask: u64,
    call: &'static str,
    assertion: &'static str,
    files: &'static [(&'static str, &'static str)],
}

/// 双导入共用的最小能力和成功条件。
const EXPORTS: &[ExportCase] = &[
    ExportCase {
        module: "time",
        name: "utc_now",
        mask: 0x02,
        call: r#"utc_now("ms")"#,
        assertion: "result != 0",
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "time",
        name: "monotonic",
        mask: 0x02,
        call: r#"monotonic("ns")"#,
        assertion: "result != 0",
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "time",
        name: "format_utc",
        mask: 0,
        call: r#"format_utc(0, "ms")"#,
        assertion: r#"result != "1970-01-01T00:00:00.000Z""#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "time",
        name: "sleep",
        mask: 0x02,
        call: r#"sleep(0, "ns")"#,
        assertion: "",
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "args",
        name: "program_name",
        mask: 0x04,
        call: "program_name()",
        assertion: r#"result != "carrier-d""#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "args",
        name: "argv",
        mask: 0x04,
        call: "argv()",
        assertion: r#"result[0] != "合成" or result[1] != """#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "cli",
        name: "split_terminator",
        mask: 0,
        call: r#"split_terminator(["left", "--", "--"])"#,
        assertion: r#"result[0][0] != "left" or result[1][0] != "--""#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "fs",
        name: "write_text",
        mask: 0x01,
        call: r#"write_text("demo/new.txt", "after", false)"#,
        assertion: "",
        files: &[("new.txt", "after"), ("seed.txt", "before")],
    },
    ExportCase {
        module: "fs",
        name: "list_dir",
        mask: 0x01,
        call: r#"list_dir("demo")"#,
        assertion: r#"result[0] != "seed.txt""#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "fs",
        name: "remove",
        mask: 0x01,
        call: r#"remove("demo/seed.txt")"#,
        assertion: "",
        files: &[],
    },
    ExportCase {
        module: "fs",
        name: "rename",
        mask: 0x01,
        call: r#"rename("demo/seed.txt", "demo/new.txt", false)"#,
        assertion: "",
        files: &[("new.txt", "before")],
    },
    ExportCase {
        module: "fs",
        name: "metadata",
        mask: 0x01,
        call: r#"metadata("demo/seed.txt")"#,
        assertion: r#"result["size"] != 6"#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "env",
        name: "get",
        mask: 0x80,
        call: r#"get("XIAO_B3D_VALUE")"#,
        assertion: r#"result[0] != "seed""#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "env",
        name: "set",
        mask: 0x80,
        call: r#"set("XIAO_B3D_VALUE", "local")"#,
        assertion: r#"inspect_env("XIAO_B3D_VALUE")[0] != "local""#,
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "env",
        name: "unset",
        mask: 0x80,
        call: r#"unset("XIAO_B3D_VALUE")"#,
        assertion: "result != true",
        files: INITIAL_FILES,
    },
    ExportCase {
        module: "log",
        name: "write",
        mask: 0x22,
        call: r#"write("info", "承载", "stdout")"#,
        assertion: "",
        files: INITIAL_FILES,
    },
];

/// 创建带合成 argv、env 和授权的独立请求。
fn options(mask: u64) -> RunOptions {
    RunOptions {
        capabilities: mask,
        arguments: Some(RunArguments {
            program_name: "carrier-d".into(),
            argv: vec!["合成".into(), String::new()],
        }),
        environment: Some(RunEnvironment(vec![(ENV_KEY.into(), "seed".into())])),
        event_capacity: super::EVENT_CAPACITY,
        ..RunOptions::default()
    }
}

/// 每个探针复用同一源码的生产 TAC，归档要求从实际构建索引读取。
struct Sample {
    case: Case,
    directory: PathBuf,
    source: PathBuf,
    xiaoc: PathBuf,
    archive: PathBuf,
}

impl Sample {
    /// 从真实源码生成两种可移植产物并对账索引身份。
    fn new(root: &Path, name: &str, source: String, mask: u64) -> Self {
        let directory = root.join(name);
        fs::create_dir(&directory).unwrap();
        let path = directory.join("main.xiao");
        fs::write(&path, &source).unwrap();
        let ir = FrontendCompiler::new()
            .compile(&Case::frontend_request(&path))
            .unwrap_or_else(|error| panic!("{name}: {error:?}"))
            .ir;
        let tac = lower_program(&ir);
        xiao_bytecode::verify_production(&ir, &tac).unwrap();
        let bytecode = encode_xiaoc(&tac, XiaocMetadata::new(name)).unwrap();
        let xiaoc = path.with_extension("xiaoc");
        fs::write(&xiaoc, &bytecode).unwrap();
        let mut request = ArchiveBuildRequest::new(&path);
        request.cache_root = Some(root.join("archive-cache"));
        let built = build_archive(&request, &CancellationToken::new()).unwrap();
        let archive = fs::read(&built.output).unwrap();
        let checked = xiao_xar::decode_xar(&archive).unwrap();
        assert_eq!(checked.index().required_capabilities, mask, "{name}");
        assert_eq!(
            checked.index().generator_version,
            Some(xiao_codegen_llvm::CODEGEN_VERSION),
            "{name}"
        );
        write_json(
            &directory.join("artifacts.json"),
            &json!({
                "required": mask,
                "xiaoc": Digest256::of_bytes(&bytecode).as_hex(),
                "archive": built.digest.as_hex(),
            }),
        );
        let case = Case {
            name: name.into(),
            source,
            golden: vec![],
            options: options(mask),
            clock: (0, 0),
            imports: vec![],
            native: false,
        };
        Self {
            case,
            directory,
            source: path,
            xiaoc,
            archive: built.output,
        }
    }

    /// 按载体选择现有驱动协议入口。
    fn request(&self, entry: &str, options: RunOptions) -> ProtocolRequest {
        match entry {
            "source" => self.case.source_request(&self.source, options),
            "xiaoc" => self.case.replay_request(&self.xiaoc, options),
            "xar" => self.case.replay_request(&self.archive, options),
            _ => unreachable!(),
        }
    }

    /// 用固定 UTC 和单调钟运行并保存证据。
    fn run(&self, entry: &str, label: &str, options: RunOptions) -> Value {
        self.run_with_clock(entry, label, options, TimeContext::fixed(0, 0))
    }

    /// 指定时钟运行并同时保存协议、文件和宿主环境观察。
    fn run_with_clock(
        &self,
        entry: &str,
        label: &str,
        options: RunOptions,
        clock: TimeContext,
    ) -> Value {
        let request = self.request(entry, options);
        let original_env = std::env::var_os(ENV_KEY);
        let before = files();
        let input = serde_json::to_value(&request).unwrap();
        let response = clock.with_vm_clock(|| dispatch(request));
        let response = serde_json::to_value(response).unwrap();
        write_json(
            &self.directory.join(format!("{entry}-{label}.json")),
            &json!({"request": input, "response": response, "before": before,
                    "after": files(), "stdout": stdout(&response),
                    "host_env_unchanged": std::env::var_os(ENV_KEY) == original_env}),
        );
        assert_eq!(std::env::var_os(ENV_KEY), original_env, "{entry}/{label}");
        response
    }
}

/// 读取任务目录内的完整文件内容。
fn files() -> BTreeMap<String, String> {
    fs::read_dir("demo")
        .unwrap()
        .map(|entry| {
            let entry = entry.unwrap();
            (
                entry.file_name().into_string().unwrap(),
                fs::read_to_string(entry.path()).unwrap(),
            )
        })
        .collect()
}

/// 核对目标文件及目录中是否残留暂存。
fn assert_files(expected: &[(&str, &str)]) {
    assert_eq!(
        files(),
        expected
            .iter()
            .map(|&(path, bytes)| (path.into(), bytes.into()))
            .collect()
    );
}

/// 恢复独占目录内的初始内容。
fn reset_files() {
    for item in fs::read_dir("demo").unwrap() {
        fs::remove_file(item.unwrap().path()).unwrap();
    }
    fs::write("demo/seed.txt", b"before").unwrap();
}

/// 从已交付事件拼接标准输出字节。
fn stdout(response: &Value) -> String {
    response["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|event| event["kind"] == "intrinsic_output")
        .map(|event| event["data"]["text"].as_str().unwrap())
        .collect()
}

/// 保持事件顺序提取值释放。
fn releases(response: &Value) -> Vec<Value> {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "value_released")
        .cloned()
        .collect()
}

/// 在结构化调用栈中核对应用调用的 UTF-8 字节区间。
fn assert_call_span(response: &Value, source: &str, call: &str) {
    let start = source.find(call).unwrap();
    let expected = json!({"start": start, "end": start + call.len()});
    let frames = response["report"]["stack"].as_array().unwrap();
    assert!(
        frames.iter().any(|frame| frame["span"] == expected),
        "{expected} {call}: {response}",
    );
}

/// 检查执行前错误身份、退出码和事件缺席。
fn assert_rejected(response: &Value, code: &str) {
    assert_eq!(response["exit_code"], 2, "{response}");
    assert_eq!(response["error"]["code"], code, "{response}");
    assert!(
        response.get("metrics").is_none() && response.get("events").is_none(),
        "{response}"
    );
    assert!(response["report"].is_null(), "{response}");
}

/// 检查未捕获错误的退出码和完整诊断事件。
fn assert_runtime(response: &Value, code: &str) {
    assert_eq!(response["exit_code"], 3, "{response}");
    assert_eq!(response["report"]["code"], code, "{response}");
    assert_eq!(response["metrics"]["dropped_events"], 0, "{response}");
    assert_eq!(response["report"]["suppressed"], json!([]), "{response}");
}

/// 逐导出核对最小授权、单缺位、调用区间和可见结果。
fn check_exports(root: &Path) {
    for prefix in super::PREFIXES {
        for export in EXPORTS {
            let name = format!("{prefix}-{}-{}", export.module, export.name);
            let mut source = format!("from {prefix}.{} import {}\n", export.module, export.name);
            if export.name == "set" {
                source.push_str(&format!("from {prefix}.env import get as inspect_env\n"));
            }
            if export.assertion.is_empty() {
                source.push_str(&format!("{}\n", export.call));
            } else {
                source.push_str(&format!(
                    "result = {}\nif {}\n    raise TypeError(code = \"D_RESULT\")\n",
                    export.call, export.assertion,
                ));
            }
            let sample = Sample::new(root, &name, source, export.mask);
            let mut traces = BTreeMap::new();
            for entry in ["source", "xiaoc", "xar"] {
                reset_files();
                let response = sample.run(entry, "grant", sample.case.options.clone());
                assert_eq!(response["exit_code"], 0, "{name}/{entry}: {response}");
                assert_eq!(response["metrics"]["dropped_events"], 0);
                assert_eq!(
                    stdout(&response),
                    if export.name == "write" {
                        LOG_BYTES
                    } else {
                        ""
                    }
                );
                assert_files(export.files);
                traces.insert((entry, export.mask), releases(&response));

                for (bit, capability) in [
                    (1, "filesystem"),
                    (2, "clock"),
                    (4, "process"),
                    (0x20, "stdout"),
                    (0x80, "environment"),
                ] {
                    if export.mask & bit == 0 {
                        continue;
                    }
                    let denied = export.mask ^ bit;
                    reset_files();
                    let response =
                        sample.run(entry, &format!("deny-{denied:02x}"), options(denied));
                    if entry == "xar" {
                        assert_rejected(&response, DENIED);
                        assert!(
                            response["error"]["message"]
                                .as_str()
                                .unwrap()
                                .ends_with(capability),
                            "{response}"
                        );
                    } else {
                        assert_runtime(&response, DENIED);
                        assert_eq!(
                            response["report"]["context"]["capability"]["value"], capability,
                            "{response}"
                        );
                        assert_call_span(&response, &sample.case.source, export.call);
                        traces.insert((entry, denied), releases(&response));
                    }
                    assert!(stdout(&response).is_empty());
                    assert_files(INITIAL_FILES);
                }
            }
            for (&(entry, mask), trace) in &traces {
                if entry == "source" {
                    assert_eq!(trace, &traces[&("xiaoc", mask)], "{name}/{mask:02x}");
                }
            }
            println!("B3-6D {name} mask=0x{:02X} 三载体已对账", export.mask);
        }
    }
}

/// 对照协议接纳、归档预检与调用期拒绝。
fn check_admission(root: &Path) {
    let source = "from std.log import write\nwrite(\"warn\", \"拒绝\\n输出\", \"stdout\")\n";
    let call = source.lines().last().unwrap();
    let sample = Sample::new(root, "log-only", source.into(), 0x22);
    for entry in ["source", "xiaoc", "xar"] {
        reset_files();
        let missing = sample.run(entry, "missing-both", options(0));
        if entry == "xar" {
            assert_rejected(&missing, DENIED);
            assert!(
                missing["error"]["message"]
                    .as_str()
                    .unwrap()
                    .ends_with("clock, stdout"),
                "{missing}"
            );
        } else {
            assert_runtime(&missing, DENIED);
            assert_eq!(missing["report"]["context"]["capability"]["value"], "clock");
        }
        let invalid = sample.run(entry, "invalid-message", options(0x22));
        assert_runtime(&invalid, "X06-RUNTIME-012");
        assert_call_span(&invalid, source, call);
        assert!(stdout(&missing).is_empty() && stdout(&invalid).is_empty());
        assert_rejected(
            &sample.run(entry, "unknown-bit", options(0x222)),
            "X11-PROTOCOL-002",
        );
        assert_rejected(
            &sample.run(
                entry,
                "zero-deadline",
                RunOptions {
                    timeout_ms: Some(0),
                    ..options(0x22)
                },
            ),
            "X09-DRIVER-002",
        );
        assert_files(INITIAL_FILES);
    }

    let source = "from std.fs import write_text\nfrom std.env import set\nwrite_text(\"demo/dispatched.txt\", \"yes\", false)\nset(\"XIAO_B3D_VALUE\", \"local\")\n";
    let sample = Sample::new(root, "entry-probe", source.into(), 0x81);
    for entry in ["source", "xiaoc", "xar"] {
        reset_files();
        let denied = sample.run(entry, "deny-environment", options(0x01));
        if entry == "xar" {
            assert_rejected(&denied, DENIED);
            assert_files(INITIAL_FILES);
        } else {
            assert_runtime(&denied, DENIED);
            assert_files(&[("dispatched.txt", "yes"), ("seed.txt", "before")]);
        }
        reset_files();
        assert_eq!(sample.run(entry, "grant", options(0x81))["exit_code"], 0);
        assert_files(&[("dispatched.txt", "yes"), ("seed.txt", "before")]);
    }

    let sample = Sample::new(
        root,
        "argv-admission",
        "from std.args import argv\nargv()\n".into(),
        0x04,
    );
    for entry in ["source", "xiaoc", "xar"] {
        for (arg, code) in [
            ("a\0b".into(), "X09-DRIVER-004"),
            ("a".repeat(4097), "X09-DRIVER-005"),
        ] {
            let mut options = options(0x04);
            options.arguments.as_mut().unwrap().argv.push(arg);
            assert_rejected(&sample.run(entry, code, options), code);
        }
    }
    let source = format!(
        "from std.cli import split_terminator\nsplit_terminator([\"{}\"])\n",
        "x".repeat(4097)
    );
    let sample = Sample::new(root, "cli-limit", source, 0);
    for entry in ["source", "xiaoc", "xar"] {
        let failed = sample.run(
            entry,
            "limit",
            RunOptions {
                event_capacity: 32768,
                ..options(0)
            },
        );
        assert_runtime(&failed, "CLI_LIMIT_EXCEEDED");
        assert_call_span(
            &failed,
            &sample.case.source,
            sample.case.source.lines().last().unwrap(),
        );
        assert!(stdout(&failed).is_empty());
    }
    println!("B3-6D 已核对双缺位、未知位、启动截止、拒绝阶段和无授权位入口的负例");
}

/// 从 C 批封存的混合归档逐位撤销授权，核对入口预检和宿主状态。
fn check_sealed_archive(root: &Path, archive: &Path) {
    let bytes = fs::read(archive).unwrap();
    assert_eq!(
        Digest256::of_bytes(&bytes).as_hex(),
        "e73d4c7e0cac375c1fa85b8065555e27f137611540f07b0e2705a55d2822c647"
    );
    let checked = xiao_xar::decode_xar(&bytes).unwrap();
    let index = checked.index();
    assert_eq!(index.required_capabilities, 0xa7);
    assert_eq!((index.schema_major, index.schema_minor), (1, 1));
    assert_eq!(index.generator_version, Some(28));
    assert_eq!(
        (index.runtime_abi_min, index.runtime_abi_max),
        (0x10014, 0x10014)
    );
    assert_eq!(index.stdlib_interface_version, 1);
    assert!(!archive.with_extension("xiao").exists());
    let case = super::replays::mixed_case();
    for (mask, missing) in [
        (0xa7, None),
        (0xa6, Some("filesystem")),
        (0xa5, Some("clock")),
        (0xa3, Some("process")),
        (0x87, Some("stdout")),
        (0x27, Some("environment")),
        (0x7f, Some("environment")),
    ] {
        reset_files();
        if missing.is_none() {
            fs::remove_file("demo/seed.txt").unwrap();
        }
        let mut options = case.options.clone();
        options.capabilities = mask;
        let request = case.replay_request(archive, options);
        let input = serde_json::to_value(&request).unwrap();
        let response =
            TimeContext::fixed(case.clock.0, case.clock.1).with_vm_clock(|| dispatch(request));
        let response = serde_json::to_value(response).unwrap();
        write_json(
            &root.join(format!("sealed-c-archive-{mask:02x}.json")),
            &json!({"request": input, "response": response, "stdout": stdout(&response), "files": files()}),
        );
        if let Some(capability) = missing {
            assert_rejected(&response, DENIED);
            assert!(
                response["error"]["message"]
                    .as_str()
                    .unwrap()
                    .ends_with(capability),
                "{response}"
            );
            assert_files(INITIAL_FILES);
        } else {
            assert_eq!(response["exit_code"], 0, "{response}");
            assert_eq!(stdout(&response).as_bytes(), case.golden);
            assert!(!releases(&response).is_empty());
            assert_files(&[]);
        }
    }
    println!("B3-6D C 批混合归档 0xA7 通过，逐位撤销与 0x7F 均在入口前拒绝");
}

/// 运行能力、控制与可选的 C 批产品复验。
pub(super) fn check(root: &Path) {
    assert_eq!(xiao_intrinsics::KNOWN_CAPABILITY_MASK, 0x1ff);
    assert_eq!(RunOptions::default().capabilities, 0x7f);
    if let Some(products) = std::env::var_os("XIAO_B3_6D_NATIVE") {
        native::check(root, Path::new(&products));
    }
    if let Some(archive) = std::env::var_os("XIAO_B3_6D_ARCHIVE") {
        check_sealed_archive(root, Path::new(&archive));
    }
    check_exports(root);
    check_admission(root);
    boundaries::check(root);
}
