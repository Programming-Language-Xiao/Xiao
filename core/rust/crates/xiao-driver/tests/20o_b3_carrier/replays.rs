//! B3-6C 生产 VM、可移植产物、归档和运行快照的差分入口。

use super::{EVENT_CAPACITY, MODULES, PREFIXES, Tutorial, repository};
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use xiao_artifacts::{ArtifactStore, Digest256, IndexStore, ObjectKind};
use xiao_bytecode::{decode_xiaoc, encode_xiaoc, lower_program, verify_production};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, FrontendCompiler, FrontendRequest,
    PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunEnvironment, RunOptions, SourceIdentity,
    build_archive, dispatch, protocol::RunArguments,
};
use xiao_package::CacheLayout;
use xiao_runtime::time::TimeContext;
use xiao_standard_library::STANDARD_LIBRARY_ROOT_ENV;
use xiao_xar::{XAR_INDEX_PATH, XarObject, decode_xar, encode_xar};

/// 子进程以此路径隔离缓存、cwd 和官方源码查找。
const TASK_ENV: &str = "XIAO_B3_6C_TASK";
/// 五项能力的组合样本沿用 B 批已校验的公开函数签名。
const MIXED: &str = r#"from std.time import utc_now, monotonic, format_utc, sleep
from stdlib.args import program_name, argv
from std.cli import split_terminator
from stdlib.fs import write_text, list_dir, remove as remove_entry, rename, metadata
from std.env import get as get_env, set as set_env, unset as unset_env
from stdlib.log import write as write_log

print(format_utc(unix_time = utc_now("ms"), unit = "ms"))
before = monotonic("ns")
sleep(0, "ns")
print(monotonic("ns") >= before)
print(program_name() != "")
values = argv()
for group in split_terminator(values = values)
    print("group")
    for value in group
        print("[" + value + "]")

write_text("demo/new.txt", "carrier", overwrite = false)
rename("demo/new.txt", "demo/final.txt", overwrite = false)
for name in list_dir("demo")
    print(name)
info = metadata("demo/final.txt")
print(info["size"])
remove_entry("demo/final.txt")

key = "XIAO_B3_CARRIER_VALUE"
for value in get_env(key)
    print("env=[" + value + "]")
set_env(name = key, value = "local")
for value in get_env(key)
    print("env=[" + value + "]")
print(unset_env(key))

write_log(target = "stdout", message = "六模块", level = "info")
if values[0] == "error"
    sleep(-1, "ms")
"#;
/// 六模块值经 `spawn`/`join` 往返后由 VM、O0 与 O3 共同对照。
const MIXED_CONCURRENCY: &str = r#"from std.time import format_utc
from std.concurrent import current_runtime, spawn, join

def stamp(int unix_time) -> str
    return format_utc(unix_time, "ms")

def run() -> str
    rt = current_runtime()
    worker = spawn(rt, stamp, 0)
    return join(worker)

print(run())
"#;
/// 混合归档的冻结能力要求。
const MIXED_MASK: u64 = 0xA7;
/// 混合样本带入的环境键。
const MIXED_ENV: &str = "XIAO_B3_CARRIER_VALUE";

/// 统一组织冻结教程和混合程序的输入与黄金。
pub(super) struct Case {
    /// 证据目录所用的样本名。
    pub(super) name: String,
    /// 统一前端读取的 UTF-8/LF 文本。
    pub(super) source: String,
    /// 冻结的用户输出字节。
    pub(super) golden: Vec<u8>,
    /// VM 与原生对照所用的合成启动输入。
    pub(super) options: RunOptions,
    /// 固定墙钟毫秒和起始单调纳秒。
    pub(super) clock: (i64, u64),
    /// 规范模块加载顺序。
    pub(super) imports: Vec<String>,
    /// 是否进入原生 O0/O3 对照；原生后端拒绝含并发调用的程序。
    pub(super) native: bool,
}

impl Case {
    /// 源码协议把文件所在目录和显式宿主目标传给统一前端。
    pub(super) fn frontend_request(source: &Path) -> FrontendRequest {
        let mut request = FrontendRequest::from_file(source).unwrap();
        request.context.project_root = Some(source.parent().unwrap().to_path_buf());
        request.context.target = ProtocolTarget::host().triple;
        request
    }

    /// 从新的固定时钟、空白文件状态执行一个协议请求，逐次留存原始响应。
    pub(super) fn run(&self, path: &Path, phase: &str, request: ProtocolRequest) -> Value {
        assert!(fs::read_dir("demo").unwrap().next().is_none(), "{phase}");
        let result =
            TimeContext::fixed(self.clock.0, self.clock.1).with_vm_clock(|| dispatch(request));
        let result = serde_json::to_value(result).unwrap();
        write_json(&path.join(format!("{phase}.json")), &result);
        assert!(fs::read_dir("demo").unwrap().next().is_none(), "{phase}");
        result
    }

    /// 用实际文件路径激活生产驱动的源码物化入口。
    pub(super) fn source_request(&self, source: &Path, options: RunOptions) -> ProtocolRequest {
        ProtocolRequest::Run {
            request_id: self.name.clone(),
            protocol_version: PROTOCOL_VERSION,
            core_version: CORE_VERSION,
            language_version: "0.1.0".into(),
            runtime_version: "0.1.0".into(),
            locale: Some("zh-CN".to_owned()),
            target: ProtocolTarget::host(),
            optimization: Default::default(),
            source: SourceIdentity {
                module: "main".into(),
                path: Some(source.display().to_string()),
                text: self.source.clone(),
            },
            options,
        }
    }

    /// 用同一运行快照请求可移植字节码或归档。
    pub(super) fn replay_request(&self, file: &Path, options: RunOptions) -> ProtocolRequest {
        let request_id = self.name.clone();
        let path = file.display().to_string();
        let locale = Some("zh-CN".to_owned());
        if file.extension().unwrap() == "xiaoc" {
            ProtocolRequest::RunXiaoc {
                request_id,
                protocol_version: PROTOCOL_VERSION,
                core_version: CORE_VERSION,
                locale,
                path,
                options,
                diagnostics: None,
                debug: false,
            }
        } else {
            ProtocolRequest::RunArchive {
                request_id,
                protocol_version: PROTOCOL_VERSION,
                core_version: CORE_VERSION,
                locale,
                path,
                options,
                diagnostics: None,
                debug: false,
            }
        }
    }
}

/// 明确给出三个运行输入各自的黄金输出，产物源码相同。
fn mixed_inputs(argument: &str, environment: &str) -> (RunOptions, Vec<u8>) {
    let options = RunOptions {
        capabilities: MIXED_MASK,
        arguments: Some(RunArguments {
            program_name: "carrier.xiao".into(),
            argv: vec![argument.into(), "--".into(), "尾项".into()],
        }),
        environment: Some(RunEnvironment(vec![(MIXED_ENV.into(), environment.into())])),
        event_capacity: EVENT_CAPACITY,
        timeout_ms: Some(30_000),
        ..Default::default()
    };
    let golden = format!(
        "2000-01-01T00:00:00.000Z\ntrue\ntrue\ngroup\n[{argument}]\ngroup\n[尾项]\nfinal.txt\n7\nenv=[{environment}]\nenv=[local]\ntrue\n2000-01-01T00:00:00.000Z INFO 六模块\n"
    );
    (options, golden.into_bytes())
}

/// 六模块结果值经并发边界往返的同源夹具。
pub(super) fn mixed_concurrency_case() -> Case {
    let (mut options, _) = mixed_inputs("first", "外部");
    // 该程序只用到 stdout；归档静态需求必须与请求掩码一致。
    options.capabilities = 0x20;
    Case {
        name: "mixed-concurrency".into(),
        source: MIXED_CONCURRENCY.into(),
        golden: b"1970-01-01T00:00:00.000Z
"
        .to_vec(),
        options,
        clock: (0, 0),
        // 子 VM 再次加载 time 模块，加载序列因此出现两次。
        imports: vec!["stdlib.time".into(), "stdlib.time".into()],
        // 原生后端目前拒绝含并发调用的程序，组合样本只在 VM 侧验证。
        native: false,
    }
}

/// 混合应用的同源夹具。
pub(super) fn mixed_case() -> Case {
    let (options, golden) = mixed_inputs("first", "外部");
    Case {
        name: "mixed".into(),
        source: MIXED.into(),
        golden,
        options,
        clock: (946_684_800_000, 0),
        imports: MODULES
            .iter()
            .map(|(name, _)| format!("stdlib.{name}"))
            .collect(),
        native: true,
    }
}

/// 冻结教程各有两种导入，混合程序额外检查跨模块闭包。
pub(super) fn cases() -> Vec<Case> {
    let manifest: Value = serde_json::from_str(include_str!(
        "../../../../../../docs/DevDocs/assets/20o-b3/entry-20261124-b3-0e/tutorials.json"
    ))
    .unwrap();
    let mut cases = vec![mixed_case(), mixed_concurrency_case()];
    for &(module, _) in MODULES {
        let tutorial = Tutorial::load(&manifest["cases"][module], module);
        let mut imports = vec![format!("stdlib.{module}")];
        match module {
            "time" => imports.push("stdlib.text".into()),
            "fs" => imports.push("stdlib.os".into()),
            _ => {}
        }
        for (prefix, source) in PREFIXES.into_iter().zip(tutorial.source) {
            cases.push(Case {
                name: format!("{module}-{prefix}"),
                source,
                golden: tutorial.golden.clone(),
                options: tutorial.options.clone(),
                clock: tutorial.clock,
                imports: imports.clone(),
                native: true,
            });
        }
    }
    cases
}

/// 将跨入口证据写入独立文件。
pub(super) fn write_json(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

/// 保留完整测试失败。指定证据目录时也保留每次成功的原件。
pub(super) fn isolated(name: &str, check: impl FnOnce(&Path)) {
    isolated_with_evidence(name, "B3-6C", "XIAO_B3_6C_EVIDENCE", check);
}

/// 通过独立 cwd 和缓存目录运行一个承载测试。
pub(super) fn isolated_with_evidence(
    name: &str,
    stage: &str,
    evidence_variable: &str,
    check: impl FnOnce(&Path),
) {
    if let Some(task) = std::env::var_os(TASK_ENV) {
        check(Path::new(&task));
        return;
    }
    let evidence = std::env::var_os(evidence_variable);
    let base = evidence
        .as_ref()
        .map_or_else(std::env::temp_dir, Into::into);
    let timestamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let task = std::path::absolute(base).unwrap().join(format!(
        "xiao-{}-{}-{timestamp}",
        stage.to_ascii_lowercase(),
        std::process::id()
    ));
    fs::create_dir_all(task.join("demo")).unwrap();
    fs::create_dir(task.join("home")).unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--include-ignored", "--nocapture"])
        .env(TASK_ENV, &task)
        .env(STANDARD_LIBRARY_ROOT_ENV, repository().join("stdlib"))
        .env("XIAO_HOME", task.join("home"))
        .env_remove("XIAO_ACTIVE_ENV")
        .current_dir(&task)
        .output()
        .unwrap();
    let stdout = String::from_utf8(output.stdout).unwrap();
    println!("{stage} 任务目录 {}", task.display());
    for line in stdout
        .lines()
        .filter(|line| line.starts_with(stage) || line.starts_with("B3-6B "))
    {
        println!("{line}");
    }
    assert!(
        output.status.success()
            && output.stderr.is_empty()
            && stdout.contains(&format!("test {name} ... ok")),
        "隔离子进程退出 {:?}\n{stdout}\n{}",
        output.status.code(),
        String::from_utf8_lossy(&output.stderr),
    );
    if evidence.is_none() {
        fs::remove_dir_all(task).unwrap();
    }
}

/// 混合样本比较完整事件序列，教程对照加载、用户输出和错误事件。
pub(super) fn observed(
    case: &Case,
    response: &Value,
    golden: &[u8],
    error: Option<&str>,
) -> Vec<Value> {
    assert_eq!(
        response["exit_code"],
        if error.is_some() { 3 } else { 0 },
        "{}: {response}",
        case.name
    );
    assert_eq!(response["metrics"]["dropped_events"], 0);
    assert_eq!(
        response["report"]["code"].as_str(),
        error,
        "{}: {response}",
        case.name
    );
    let (entry, events) = response["events"]
        .as_array()
        .unwrap()
        .split_first()
        .unwrap();
    assert_eq!(entry["kind"], "module_loaded");
    let output: String = events
        .iter()
        .filter(|event| event["kind"] == "intrinsic_output")
        .map(|event| event["data"]["text"].as_str().unwrap())
        .collect();
    assert_eq!(output.as_bytes(), golden, "{}: {output}", case.name);
    let loaded: Vec<_> = events
        .iter()
        .filter(|event| event["kind"] == "module_loaded")
        .map(|event| event["data"]["module"].as_str().unwrap())
        .collect();
    assert_eq!(loaded, case.imports, "{}", case.name);
    if case.name == "mixed" {
        return events.to_vec();
    }
    events
        .iter()
        .filter(|event| {
            matches!(
                event["kind"].as_str().unwrap(),
                "module_loaded" | "intrinsic_output" | "error_raised" | "fatal_raised"
            )
        })
        .cloned()
        .collect()
}

/// 先让实际缓存目录创建失败，再对同一身份观察正常物化、命中和回放。
fn check_case(root: &Path, case: Case) {
    let path = root.join(&case.name);
    fs::create_dir(&path).unwrap();
    let source = path.join("main.xiao");
    let xiaoc = source.with_extension("xiaoc");
    fs::write(&source, &case.source).unwrap();
    fs::write(path.join("source.txt"), &case.source).unwrap();
    let frontend = FrontendCompiler::new()
        .compile(&Case::frontend_request(&source))
        .unwrap();
    let ir = frontend.ir.to_json().unwrap();
    fs::write(path.join("frontend.json"), &ir).unwrap();
    let program = lower_program(&frontend.ir);
    verify_production(&frontend.ir, &program).unwrap();
    let mixed = case.name == "mixed";
    if mixed {
        super::types_ir_tac::round_trip(&case.name, &case.source, &frontend.ir, &program);
    }
    write_json(
        &path.join("input.json"),
        &json!({"options": case.options, "clock": case.clock}),
    );
    fs::write(path.join("golden.stdout"), &case.golden).unwrap();
    let run_source = |phase, options| case.run(&path, phase, case.source_request(&source, options));
    let cache_root = CacheLayout::from_environment().unwrap().cache_root();
    let fallback = mixed.then(|| {
        fs::write(&cache_root, "blocked cache").unwrap();
        let response = run_source("vm-fallback", case.options.clone());
        fs::remove_file(&cache_root).unwrap();
        assert_eq!(response["cache"]["status"], "fallback");
        assert_eq!(response["cache"]["recompile_reason"], "cache_unavailable");
        assert_eq!(response["cache"]["verified"], false);
        response
    });
    let miss = run_source("vm-miss", case.options.clone());
    let hit = run_source("vm-hit", case.options.clone());
    assert_eq!(miss["cache"]["status"], "written");
    assert_eq!(miss["cache"]["recompile_reason"], "cache_miss");
    assert_eq!(hit["cache"]["status"], "hit");
    assert_eq!(hit["cache"]["reason"], "cache_hit_verified");
    assert_eq!(hit["cache"]["recompiled"], false);
    assert_eq!(hit["cache"]["verified"], true);
    let expected = observed(&case, &miss, &case.golden, None);
    assert_eq!(observed(&case, &hit, &case.golden, None), expected);
    if let Some(fallback) = fallback {
        assert_eq!(fallback["cache"]["digest"], hit["cache"]["digest"]);
        assert_eq!(observed(&case, &fallback, &case.golden, None), expected);
    }
    let digest = Digest256::parse(hit["cache"]["digest"].as_str().unwrap()).unwrap();
    let store = ArtifactStore::open(&cache_root).unwrap();
    let bytes = store.read_checked(ObjectKind::Xiaoc, digest, None).unwrap();
    let decoded = decode_xiaoc(&bytes).unwrap();
    assert!(
        decoded.program == program,
        "{} 的缓存 TAC 与同源降低不同",
        case.name
    );
    assert_eq!(encode_xiaoc(&program, decoded.metadata).unwrap(), bytes);
    fs::write(&xiaoc, &bytes).unwrap();
    let (archive, archive_digest) = build(&path, &source, &case);
    if mixed {
        let mut portable = program;
        portable.abi.target = "portable".into();
        let entry = decode_xiaoc(&archive.read_entry().unwrap()).unwrap();
        assert!(entry.program == portable, "混合归档 TAC 与同源降低不同");
    }
    let mut runs = vec![(case.options.clone(), case.golden.clone(), None, expected)];
    if mixed {
        for (name, argument, environment, error) in [
            ("alternate", "second", "", None),
            ("error", "error", "外部", Some("X06-RUNTIME-012")),
        ] {
            let (options, golden) = mixed_inputs(argument, environment);
            let response = run_source(name, options.clone());
            assert_eq!(response["cache"]["status"], "hit");
            assert_eq!(response["cache"]["digest"], hit["cache"]["digest"]);
            let expected = observed(&case, &response, &golden, error);
            runs.push((options, golden, error, expected));
        }
    }
    fs::remove_file(&source).unwrap();
    assert!(!source.exists());
    let xar_path = source.with_extension("xar");
    for (number, (options, golden, error, expected)) in runs.into_iter().enumerate() {
        for (kind, file) in [("xiaoc", &xiaoc), ("xar", &xar_path)] {
            let phase = format!("{kind}-{number}");
            let replay = case.run(&path, &phase, case.replay_request(file, options.clone()));
            assert_eq!(
                observed(&case, &replay, &golden, error),
                expected,
                "{phase}"
            );
            if kind == "xiaoc" {
                assert_eq!(replay["cache"]["digest"], hit["cache"]["digest"]);
                assert_eq!(replay["cache"]["reason"], "artifact_verified");
            }
        }
    }
    if mixed {
        let mut denied = case.options.clone();
        denied.capabilities = 0x7F;
        let response = case.run(&path, "xar-denied", case.replay_request(&xar_path, denied));
        assert_rejected(&response, "X06-RUNTIME-026");
        assert!(
            response["error"]["message"]
                .as_str()
                .unwrap()
                .contains("environment")
        );

        let mut index = archive.index().clone();
        index.generator_version = Some(index.generator_version.unwrap() + 1);
        let object = &index.entries[0];
        let object = XarObject::from_bytes(object.object_kind, archive.read_entry().unwrap());
        let error = xiao_xar::XarRunError::from(encode_xar(&index, &[object]).unwrap_err());
        assert_eq!(error.code(), "X17-XAR-007");
        write_json(
            &path.join("future-index-writer.json"),
            &json!({
                "generator": index.generator_version, "code": error.code(), "message": error.to_string(),
            }),
        );
    }
    assert_eq!(fs::read(&xiaoc).unwrap(), bytes);
    assert_eq!(
        Digest256::of_bytes(&fs::read(&xar_path).unwrap()),
        archive_digest
    );
    println!(
        "B3-6C 样本={} 缓存=miss,hit{} 源码={} IR={} xiaoc={digest} xar={archive_digest} 删除源码后回放通过",
        case.name,
        if mixed { ",fallback" } else { "" },
        Digest256::of_bytes(case.source.as_bytes()),
        Digest256::of_bytes(ir.as_bytes()),
    );
}

/// 归档在进入 VM 前返回协议拒绝，没有用户输出或运行事件。
fn assert_rejected(response: &Value, code: &str) {
    assert_eq!(response["exit_code"], 2, "{response}");
    assert_eq!(response["error"]["code"], code, "{response}");
    assert!(response.get("events").is_none());
    assert!(response.get("metrics").is_none());
}

/// 对账缓存记录、物理成员及规范依赖。官方函数体由宿主加载。
fn build(path: &Path, source: &Path, case: &Case) -> (xiao_xar::XarArchive, Digest256) {
    let mut request = ArchiveBuildRequest::new(source);
    let root = path.join("archive-cache");
    request.cache_root = Some(root.clone());
    let token = CancellationToken::new();
    let miss = build_archive(&request, &token).unwrap();
    let hit = build_archive(&request, &token).unwrap();
    assert_eq!(miss.digest, hit.digest);
    for (expect, built) in [(false, &miss), (true, &hit)] {
        assert_eq!(built.modules.len(), 1);
        let module = &built.modules[0];
        assert_eq!(module.module, "entry");
        assert_eq!(module.hit, expect);
        write_json(
            &path.join(if expect {
                "archive-hit.json"
            } else {
                "archive-miss.json"
            }),
            &json!({
                "hit": module.hit, "module": module.module, "object": module.digest.as_hex(), "archive": built.digest.as_hex(),
            }),
        );
    }
    let bytes = fs::read(&hit.output).unwrap();
    assert_eq!(Digest256::of_bytes(&bytes), hit.digest);
    let archive = decode_xar(&bytes).unwrap();
    let index = archive.index();
    assert_eq!((index.schema_major, index.schema_minor), (1, 1));
    assert_eq!(
        index.generator_version,
        Some(xiao_codegen_llvm::CODEGEN_VERSION)
    );
    assert_eq!(
        index.required_capabilities, case.options.capabilities,
        "{}",
        case.name
    );
    assert_eq!(index.platform, "portable");
    assert_eq!(
        index.stdlib_interface_version,
        xiao_standard_library::STDLIB_INTERFACE_VERSION
    );
    assert_eq!(index.runtime_abi_min, xiao_runtime_abi::ABI_ENCODED_VERSION);
    assert_eq!(index.runtime_abi_max, index.runtime_abi_min);
    let mut imports = case.imports.clone();
    imports.sort();
    // 归档索引记录模块集合；子 VM 的重复加载不计入。
    imports.dedup();
    assert_eq!(index.stdlib_modules, imports);
    assert_eq!(index.entry, "entry.xiaoc");
    assert_eq!(index.entries.len(), 1);
    assert_eq!(archive.members().len(), 2);
    assert_eq!(index.entries[0].object_kind, ObjectKind::Xiaoc);
    assert_eq!(
        index.entries[0].digest,
        Digest256::of_bytes(&archive.read_entry().unwrap())
    );
    fs::write(
        path.join("index.pb"),
        archive.read_member(XAR_INDEX_PATH).unwrap(),
    )
    .unwrap();
    let records = IndexStore::open(&root)
        .unwrap()
        .read_global()
        .unwrap()
        .records;
    assert_eq!(records.len(), 1);
    assert_eq!(records[0].digest, hit.modules[0].digest);
    write_json(
        &path.join("index.json"),
        &json!({
            "schema_major": index.schema_major, "schema_minor": index.schema_minor,
            "generator": index.generator_version, "entry": index.entry, "members":
                archive.members().iter().map(|member| &member.path).collect::<Vec<_>>(),
            "stdlib": index.stdlib_modules, "interface": index.stdlib_interface_version,
            "runtime_abi_min": index.runtime_abi_min, "runtime_abi_max": index.runtime_abi_max,
            "required_capabilities": index.required_capabilities, "required_features": index.required_features,
            "platform": index.platform, "archive_sha256": hit.digest.as_hex(),
            "entry_sha256": index.entries[0].digest.as_hex(), "request_key": records[0].request_key,
        }),
    );
    if case.name == "mixed" {
        request.optimization_level = xiao_optimizer::OptimizationLevel::O3;
        request.output = Some(path.join("main-o3.xar"));
        let o3 = build_archive(&request, &token).unwrap();
        let reused = build_archive(&request, &token).unwrap();
        assert!(!o3.modules[0].hit && reused.modules[0].hit);
        assert_ne!(o3.digest, hit.digest);
        assert_eq!(o3.digest, reused.digest);
        let records = IndexStore::open(&root)
            .unwrap()
            .read_global()
            .unwrap()
            .records;
        assert_eq!(records.len(), 2);
        write_json(
            &path.join("archive-o3.json"),
            &json!({
                "miss": o3.modules[0].hit, "repeat_hit": reused.modules[0].hit,
                "archive": o3.digest.as_hex(),
                "records": records.iter().map(|record| json!({
                    "optimization": record.optimization_level, "request_key": record.request_key,
                    "object": record.digest.as_hex(), "generator": record.codegen_version,
                })).collect::<Vec<_>>(),
            }),
        );
    }
    (archive, hit.digest)
}

/// 执行完整的双导入和混合场景。
pub(super) fn check(root: &Path) {
    for case in cases() {
        check_case(root, case);
    }
}
