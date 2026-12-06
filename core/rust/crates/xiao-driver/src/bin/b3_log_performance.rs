//! B3-5E 发布档日志性能采样。

#[path = "../../examples/numeric_perf/calibration.rs"]
mod calibration;
#[path = "../../examples/numeric_perf/memory.rs"]
mod memory;
#[path = "env_perf/modules.rs"]
mod modules;
#[path = "env_perf/process.rs"]
mod process;

use std::collections::BTreeMap;
use std::ffi::OsString;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

use serde_json::{Value, json};
use xiao_artifacts::{ARCHIVE_INDEX_SCHEMA_MINOR, Digest256, INDEX_SCHEMA_MAJOR};
use xiao_codegen_llvm::{
    ArtifactVerification, BuildRequest, CodegenOptions, NativeBuild, ObjectFormat,
    TargetDescription, Toolchain,
};
use xiao_driver::{FrontendCompiler, FrontendRequest};
use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_STDOUT};
use xiao_vm::{RunResult, VmEvent, VmOptions};

const CAPABILITIES: u64 = CAPABILITY_CLOCK | CAPABILITY_STDOUT;
const SIZES: [usize; 3] = [256, 512, 1024];
const BATCHES: usize = 5;
const MEMORY_LIMIT: u64 = 64 * 1024 * 1024;
/// 1,024 次调用的日志、指令及释放事件均须留在 VM 捕获端。
const VM_EVENT_CAPACITY: usize = 16_384;
const MESSAGE: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";
const RECORD_BYTES: usize = 24 + 1 + 4 + 1 + MESSAGE.len() + 1;
const HELP: &str = "b3_log_performance --output-dir DIR [--probe]\n\
    由 tools/gates/b3-log-performance.py 构建普通 release 并写入身份。";

/// 拒绝调试档和启用了 test-failpoints 的 VM。
fn main() {
    assert!(
        !xiao_runtime::test_failpoints_enabled(),
        "日志采样要求关闭 test-failpoints"
    );
    if cfg!(debug_assertions) {
        panic!("日志采样必须使用 release");
    }
    let mut args = std::env::args_os().skip(1);
    match args.next().as_deref() {
        Some(flag) if flag == "--help" || flag == "-h" => println!("{HELP}"),
        Some(flag) if flag == "--worker-vm" => {
            vm_worker(Path::new(&args.next().expect("缺少字节码")));
        }
        Some(flag) if flag == "--output-dir" => {
            let root = std::path::absolute(args.next().expect("缺少输出目录")).unwrap();
            let probe = args.next().is_some_and(|flag| {
                assert_eq!(flag, "--probe");
                true
            });
            assert!(args.next().is_none(), "{HELP}");
            if !run(&root, probe) {
                std::process::exit(1);
            }
        }
        _ => panic!("{HELP}"),
    }
}

/// 读取采样身份和原生工具链提供的必填环境值。
fn required(name: &str) -> PathBuf {
    std::env::var_os(name)
        .unwrap_or_else(|| panic!("缺少 {name}"))
        .into()
}

/// 生成可随归档移动的文件路径和 SHA-256 收据。
fn file_info(root: &Path, path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{} {error}", path.display()));
    let relative = path
        .strip_prefix(root)
        .unwrap()
        .to_str()
        .unwrap()
        .replace('\\', "/");
    json!({"path": relative, "bytes": bytes.len(), "sha256": Digest256::of_bytes(&bytes).as_hex()})
}

/// 以独占方式写入 JSON，分别保留首轮与重跑。
fn write_json(path: &Path, value: &Value) {
    let mut file = fs::File::create_new(path).unwrap();
    serde_json::to_writer_pretty(&mut file, value).unwrap();
    writeln!(file).unwrap();
}

/// 编译原生控制进程对象，保留编译命令和原始输出。
fn build_worker(root: &Path, target: &TargetDescription, tools: &Toolchain) -> PathBuf {
    let directory = root.join("artifacts");
    let source = directory.join("worker.c");
    fs::write(
        directory.join("worker.h"),
        include_bytes!("env_perf/worker.h"),
    )
    .unwrap();
    fs::write(&source, include_bytes!("b3_log_worker.c")).unwrap();
    let object = directory.join("worker.o");
    let mut command = Command::new(&tools.clang);
    command
        .current_dir(root)
        .args(["-target", &target.triple, "-std=c11", "-O2", "-c"])
        .arg(&source)
        .arg("-o")
        .arg(&object);
    let output = command.output().unwrap();
    let stdout = directory.join("worker.stdout.log");
    let stderr = directory.join("worker.stderr.log");
    fs::write(&stdout, output.stdout).unwrap();
    fs::write(&stderr, output.stderr).unwrap();
    write_json(
        &directory.join("worker.json"),
        &json!({
            "program": command.get_program(), "argv": command.get_args().collect::<Vec<_>>(),
            "cwd": root, "exit": output.status.code(), "source": file_info(root, &source),
            "header": file_info(root, &directory.join("worker.h")),
            "stdout": file_info(root, &stdout), "stderr": file_info(root, &stderr),
        }),
    );
    assert!(output.status.success(), "{}", stderr.display());
    object
}

/// 生成同源字节码和原生 O0/O3，使用产品链接器验证最终可执行文件。
fn build_programs(
    root: &Path,
    target: &TargetDescription,
    runtime: &Path,
) -> BTreeMap<usize, PathBuf> {
    let mut tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(runtime)
        .probe_native_static_libraries(required("RUSTC"), target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let worker = build_worker(root, target, &tools);
    tools
        .native_static_libraries
        .push(worker.to_str().unwrap().to_owned());
    if cfg!(windows) {
        tools.native_static_libraries.push("-lpsapi".into());
    }
    let mut bytecode_paths = BTreeMap::new();
    for count in SIZES {
        let dir = root.join("artifacts").join(count.to_string());
        fs::create_dir(&dir).unwrap();
        let source_path = dir.join("workload.xiao");
        let source = format!(
            "from std.log import write\nint count = 0\nwhile count < {count}\n    write(\"info\", \"{MESSAGE}\", \"stdout\")\n    count = count + 1\n"
        );
        fs::write(&source_path, &source).unwrap();
        let artifact = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text_at(source, &source_path))
            .unwrap();
        let bytecode = xiao_bytecode::encode_xiaoc(
            &xiao_bytecode::lower_program(&artifact.ir),
            xiao_bytecode::XiaocMetadata::new("b3-log-performance"),
        )
        .unwrap();
        let portable = dir.join("workload.xiaoc");
        fs::write(&portable, bytecode).unwrap();
        bytecode_paths.insert(count, portable.clone());
        write_json(
            &dir.join("workload.json"),
            &json!({
                "records": count, "message_bytes": MESSAGE.len(), "record_bytes": RECORD_BYTES,
                "source": file_info(root, &source_path), "bytecode": file_info(root, &portable),
            }),
        );

        for level in [0, 3] {
            let name = format!("log-o{level}");
            let binary = dir.join(format!("{name}{}", std::env::consts::EXE_SUFFIX));
            let ir = dir.join(format!("{name}.ll"));
            let map = dir.join(format!("{name}{}.map", std::env::consts::EXE_SUFFIX));
            let mut tools = tools.clone();
            if target.object_format != ObjectFormat::Coff {
                let flag = if target.object_format == ObjectFormat::Elf {
                    "-Map"
                } else {
                    "-map"
                };
                tools.native_static_libraries.extend([
                    "-Xlinker".into(),
                    flag.into(),
                    "-Xlinker".into(),
                    map.to_str().unwrap().into(),
                ]);
            }
            let options = CodegenOptions::for_target(target.clone())
                .with_optimization_level(level)
                .unwrap()
                .with_capabilities(CAPABILITIES)
                .unwrap();
            let mut request = BuildRequest::new(artifact.ir.clone(), target.clone(), tools, binary);
            request.options = options;
            request.llvm_ir_output = Some(ir.clone());
            let native = NativeBuild::new().build_for_log_sampling(&request).unwrap();
            let evidence = &native.artifact_runtime;
            let metadata = native.native_metadata.as_ref().unwrap();
            let binary = file_info(root, &native.executable);
            let map_info = file_info(root, &map);
            if target.object_format == ObjectFormat::Coff {
                let coff = evidence.coff_link_identity.as_ref().unwrap();
                assert_eq!(coff.map_path, map);
                assert_eq!(coff.map_sha256, map_info["sha256"]);
                assert_eq!(coff.artifact_sha256, binary["sha256"]);
            }
            assert_eq!(evidence.verification, ArtifactVerification::Complete);
            assert_eq!(evidence.declared_components, evidence.observed_components);
            assert!(evidence.unclassified_runtime_symbols.is_empty());
            assert!(
                evidence
                    .runtime_symbols
                    .iter()
                    .any(|symbol| symbol == "xiao_runtime_log_write")
            );
            write_json(
                &dir.join(format!("{name}.verification.json")),
                &json!({
                    "target": metadata.target, "optimization": native.optimization_level,
                    "capabilities": request.options.capabilities,
                    "codegen": metadata.generator_version, "abi": metadata.runtime_abi_min,
                    "stdlib_interface": metadata.stdlib.stdlib_interface_version,
                    "fingerprint": native.module.codegen_fingerprint,
                    "toolchain_fingerprint": native.toolchain_fingerprint.to_string(),
                    "object_format": evidence.object_format.as_str(),
                    "verification": evidence.verification.as_str(), "declared": evidence.declared_components,
                    "observed": evidence.observed_components, "unclassified": evidence.unclassified_runtime_symbols,
                    "symbols": evidence.runtime_symbols, "binary": binary,
                    "ir": file_info(root, &ir), "map": map_info, "runtime": file_info(root, runtime),
                    "worker_object": file_info(root, &worker),
                }),
            );
        }
    }
    bytecode_paths
}

/// 在每次重复中运行生产 VM，并将同步捕获的记录逐条交给独占 stdout。
fn vm_worker(bytecode: &Path) {
    let mut protocol = io::stderr().lock();
    let mut records = io::stdout().lock();
    let baseline =
        json!({"event": "baseline", "pid": std::process::id(), "memory": memory::resident().ok()});
    writeln!(protocol, "{baseline}").unwrap();
    protocol.flush().unwrap();
    let bytecode = fs::read(bytecode).unwrap();
    let loader = modules::VmModules::prepare(["stdlib.log"]);
    for line in io::stdin().lock().lines() {
        let repeats: usize = line.unwrap().parse().unwrap();
        if repeats == 0 {
            break;
        }
        let start = Instant::now();
        for _ in 0..repeats {
            let outcome = xiao_vm::run_xiaoc_production_with_loader(
                &bytecode,
                VmOptions::default(),
                VM_EVENT_CAPACITY,
                None,
                CAPABILITIES,
                Some(&loader),
            )
            .unwrap();
            assert!(
                matches!(outcome.result, RunResult::Success),
                "{:?}",
                outcome.result
            );
            assert_eq!(outcome.dropped_events, 0, "VM 采样事件丢失");
            for event in outcome.events {
                if let VmEvent::IntrinsicOutput { text } = event {
                    records.write_all(text.as_bytes()).unwrap();
                    records.flush().unwrap();
                }
            }
        }
        let seconds = start.elapsed().as_secs_f64();
        let sample = json!({"event": "sample", "repeats": repeats, "seconds": seconds, "memory": memory::resident().ok()});
        writeln!(protocol, "{sample}").unwrap();
        protocol.flush().unwrap();
    }
}

/// 独立运行九个组合，保留每批原始文件及从原始协议计算的汇总。
fn run(root: &Path, probe: bool) -> bool {
    let target = TargetDescription::host();
    assert_eq!(target.triple, std::env::var("XIAO_TARGET_TRIPLE").unwrap());
    let identity_path = root.join("identity.json");
    let identity: Value = serde_json::from_slice(&fs::read(&identity_path).unwrap()).unwrap();
    let identity_file = file_info(root, &identity_path);
    let runtime = root.join(
        identity["runtime"]["native"]["file"]["path"]
            .as_str()
            .unwrap(),
    );
    let runtime_info = file_info(root, &runtime);
    assert_eq!(identity["runtime"]["native"]["file"], runtime_info);
    assert_eq!(identity["runtime"]["native"]["features"], json!([]));
    assert_eq!(identity["runtime"]["vm"]["features"], json!([]));
    assert_eq!(identity["target"], target.triple);
    let vm = root.join(identity["vm"]["path"].as_str().unwrap());
    assert_eq!(identity["vm"], file_info(root, &vm));
    assert_eq!(
        std::env::current_exe().unwrap().canonicalize().unwrap(),
        vm.canonicalize().unwrap()
    );
    fs::create_dir(root.join("artifacts")).unwrap();
    fs::create_dir(root.join("batches")).unwrap();
    let programs = build_programs(root, &target, &runtime);

    let mut rows = Vec::new();
    let mut passed = true;
    for (backend, level, limit) in [
        ("vm", None, 10.0f64),
        ("native-o0", Some(0), 2.0),
        ("native-o3", Some(3), 2.0),
    ] {
        let mut previous = None;
        for (count, bytecode) in &programs {
            let combination = format!("{backend}-{count}");
            let (executable, args) = if let Some(level) = level {
                (
                    bytecode
                        .with_file_name(format!("log-o{level}{}", std::env::consts::EXE_SUFFIX)),
                    Vec::new(),
                )
            } else {
                (
                    vm.clone(),
                    vec![
                        OsString::from("--worker-vm"),
                        bytecode.as_os_str().to_owned(),
                    ],
                )
            };
            let executable_info = file_info(root, &executable);
            let combination_dir = root.join("batches").join(&combination);
            fs::create_dir(&combination_dir).unwrap();
            let mut trials = Vec::new();
            let mut times = Vec::new();
            let mut peaks = Vec::new();
            let mut valid = true;
            for index in 1..=if probe { 1 } else { BATCHES } {
                let cwd = combination_dir.join(index.to_string());
                fs::create_dir(&cwd).unwrap();
                let protocol = cwd.join("stderr.jsonl");
                let records = cwd.join("stdout.log");
                let raw =
                    process::measure(&executable, &args, &cwd, &protocol, &records, probe, true);
                let expected_records = raw
                    .warmup
                    .iter()
                    .chain(&raw.calibration)
                    .map(|round| round.repeats as u64 * *count as u64)
                    .sum::<u64>();
                valid &= raw.error.is_none()
                    && expected_records > 0
                    && fs::metadata(&records).unwrap().len()
                        == expected_records * RECORD_BYTES as u64;
                if let Some(sample) = raw.sample().filter(|sample| sample.seconds >= 0.05) {
                    times.push(sample.seconds / sample.repeats as f64);
                }
                if let Some(peak) = raw.peak_increment() {
                    peaks.push(peak);
                }
                let sample_path = cwd.join("sample.json");
                write_json(
                    &sample_path,
                    &json!({
                        "backend": backend, "optimization": level, "records_per_workload": count,
                        "batch": index, "identity_sha256": identity_file["sha256"],
                        "executable": executable_info, "argv": args, "cwd": cwd,
                        "stdout": file_info(root, &records), "stderr": file_info(root, &protocol),
                        "process": raw,
                    }),
                );
                trials.push(file_info(root, &sample_path));
            }
            let mut sorted = times.clone();
            sorted.sort_by(f64::total_cmp);
            let median = (sorted.len() == BATCHES).then(|| sorted[BATCHES / 2]);
            let ratio = median.zip(previous).map(|(value, before)| value / before);
            previous = median;
            let peak = peaks.iter().copied().max();
            valid &= probe
                || (median.is_some_and(|time| time <= limit)
                    && peaks.len() == BATCHES
                    && peak.is_some_and(|bytes| bytes <= MEMORY_LIMIT)
                    && (*count == SIZES[0] || ratio.is_some_and(|value| value <= 3.0)));
            passed &= valid;
            println!("{combination} valid={valid} median={median:?} peak={peak:?} ratio={ratio:?}");
            rows.push(json!({
                "backend": backend, "optimization": level, "records_per_workload": count,
                "batches": trials, "seconds_per_workload": times, "median_seconds": median,
                "resident_increment_upper_bytes": peak, "doubling_ratio": ratio, "passed": valid,
            }));
        }
    }
    let runtime_unchanged = runtime_info == file_info(root, &runtime);
    passed &= runtime_unchanged;
    write_json(
        &root.join("performance.json"),
        &json!({
            "schema": 1, "probe": probe, "passed": passed, "target": target.triple,
            "identity": identity_file, "capabilities": CAPABILITIES,
            "codegen": xiao_codegen_llvm::CODEGEN_VERSION,
            "archive_index": [INDEX_SCHEMA_MAJOR, ARCHIVE_INDEX_SCHEMA_MINOR],
            "abi": xiao_runtime_abi::ABI_ENCODED_VERSION,
            "stdlib_interface": xiao_standard_library::STDLIB_INTERFACE_VERSION,
            "protocol": {"batches": if probe { 1 } else { BATCHES }, "warmup": 1,
                "minimum_seconds": 0.05, "target_seconds": 0.1, "maximum_growth": 16,
                "maximum_repeats": calibration::MAX_REPEAT},
            "runtime_unchanged": runtime_unchanged, "rows": rows,
        }),
    );
    passed
}
