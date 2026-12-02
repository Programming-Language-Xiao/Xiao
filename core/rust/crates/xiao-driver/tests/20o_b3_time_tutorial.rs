//! B3-1 的正式 time 教程入口。

use xiao_driver::{DriverRequest, FrontendCompiler, FrontendRequest, FrontendVmDriver};
use xiao_runtime::time::TimeContext;
use xiao_vm::VmEvent;

#[path = "support/b3_tutorial.rs"]
mod tutorial;

#[cfg(feature = "time-native-test")]
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;

#[test]
/// 真实驱动器运行两个导入变体并逐字核对黄金。
fn time_tutorial_matches_vm_golden() {
    let examples = tutorial::Tutorial::load("time");
    for (prefix, source) in examples.sources() {
        examples.run_vm(prefix, source);
        println!("B3-1-TUTORIAL backend=vm alias={prefix} exact=true");
    }
}

#[test]
/// 子任务等待推进同一个时钟，运行失败保留冻结错误编号。
fn time_vm_errors_and_child_clock_follow_the_frozen_contract() {
    let source = r#"from std.time import utc_now, monotonic, format_utc, sleep
from std.concurrent import current_runtime, spawn, join
def elapsed() -> int
    sleep(1, "ns")
    return monotonic("ns")
sleep(1, "ns")
t = spawn(current_runtime(), elapsed)
print(join(t))
print(monotonic("ns"))
try
    sleep(60001, "ms")
catch err as ResourceError
    print(error_code(err))
try
    format_utc(253402300800000, "ms")
catch err as TypeError
    print(error_code(err))
print(utc_now("ms"))
"#;
    let request = DriverRequest::new(FrontendRequest::from_text(source));
    let result = TimeContext::fixed(946_684_800_000, 7)
        .with_vm_clock(|| FrontendVmDriver::new().run(&request));
    assert!(result.is_success(), "{result:?}");
    assert_eq!(
        vm_stdout(&result),
        "9\n9\nTIME_SLEEP_LIMIT_EXCEEDED\nX06-RUNTIME-012\n946684800000\n"
    );
    for (call, code) in [
        ("utc_now(\"MS\")", Some("X06-RUNTIME-026")),
        ("monotonic(\"ms\")", Some("X06-RUNTIME-026")),
        ("sleep(0, \"ns\")", Some("X06-RUNTIME-026")),
        ("format_utc(0, \"ms\")", None),
    ] {
        let source =
            format!("from stdlib.time import utc_now, monotonic, format_utc, sleep\n{call}\n");
        let request = DriverRequest::new(FrontendRequest::from_text(source))
            .with_capabilities(0)
            .unwrap();
        let result = FrontendVmDriver::new().run(&request);
        assert_eq!(result.code(), code, "{call}: {result:?}");
        assert_eq!(result.is_success(), code.is_none(), "{call}");
    }
}

#[test]
/// 生产驱动器的截止能中断 60 秒等待。
fn time_driver_control_interrupts_a_long_sleep() {
    use std::time::{Duration, Instant};

    let source = "value = os_time_monotonic(\"ns\")\nos_time_sleep(60000, \"ms\")\n";
    let request = FrontendRequest::from_text(source);
    let artifact = FrontendCompiler::new().compile(&request).unwrap();
    let deadline = Duration::from_millis(250);
    let start = Instant::now();
    let result = FrontendVmDriver::new().run_artifact(
        &artifact,
        &DriverRequest::new(request).with_timeout(deadline),
    );
    assert_eq!(
        result.code(),
        Some(xiao_driver::DRIVER_TIMEOUT_CODE),
        "{result:?}"
    );
    assert!(start.elapsed() < Duration::from_secs(2));
}

#[test]
/// 未知签名在生产 TAC 与编码准入点拒绝。
fn unknown_intrinsic_id_fails_before_execution() {
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text("os_time_monotonic(\"ns\")\n"))
        .unwrap();
    let tac = xiao_bytecode::lower_program(&artifact.ir);
    assert!(
        tac.signatures
            .iter()
            .any(|sig| sig.intrinsic_id() == Some(50))
    );
    for id in [126, 100, u32::MAX] {
        let mut invalid = tac.clone();
        let mut signatures = xiao_bytecode::sig::CallSigTable::new();
        for signature in tac.signatures.iter() {
            signatures.intern(if signature.intrinsic_id() == Some(50) {
                xiao_bytecode::sig::CallSig::intrinsic(id)
            } else {
                signature.clone()
            });
        }
        invalid.signatures = signatures;
        assert!(xiao_bytecode::encode_xiaoc(&invalid, Default::default()).is_err());
        let result = xiao_vm::run_request(&xiao_vm::RunRequest::new(&artifact.ir, &invalid));
        assert!(!result.result.is_success(), "inactive {id}");
        assert!(
            result.events.iter().all(|event| !matches!(
                event,
                VmEvent::ModuleLoaded { .. } | VmEvent::IntrinsicOutput { .. }
            )),
            "inactive {id} reached the application: {result:?}"
        );
    }
}

/// 从驱动器事件恢复应用输出。
fn vm_stdout(result: &xiao_driver::DriverOutcome) -> String {
    result
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| match event {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
#[cfg(feature = "time-native-test")]
#[ignore = "需要当前任务 Runtime 和指定 LLVM 工具链"]
/// 使用受控 Runtime 构建并执行两条导入路径的 O0 和 O3 产物。
fn time_tutorial_matches_native_golden() {
    use std::fs;
    use std::path::{Path, PathBuf};
    use tutorial_artifact::{check_output, record_artifact};
    use xiao_codegen_llvm::{CodegenOptions, TargetDescription, Toolchain};
    use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};
    use xiao_intrinsics::CAPABILITY_STDOUT;

    let examples = tutorial::Tutorial::load("time");
    let required =
        |name: &str| PathBuf::from(std::env::var_os(name).unwrap_or_else(|| panic!("缺少 {name}")));
    let target = TargetDescription::host();
    assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap();
    let root = std::env::temp_dir().join(format!("xiao-b3-1-tutorial-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let (wall, mono) = examples.clock();
    let build_and_run =
        |source: &str, executable: &Path, level, capabilities, alias, expected: &[u8]| {
            fs::write(executable.with_extension("xiao"), source).unwrap();
            let request = FrontendRequest::from_text(source);
            let options = CodegenOptions::for_target(target.clone())
                .with_optimization_level(level)
                .unwrap()
                .with_capabilities(capabilities)
                .unwrap();
            let build = NativeBuildRequest::new(request, target.clone(), tools.clone(), executable)
                .with_codegen_options(options)
                .with_llvm_ir_output(executable.with_extension("ll"));
            let result = FrontendNativeDriver::new().build(&build).unwrap();
            record_artifact("time", alias, &build, &result);
            if let Some(link) = &result.native.artifact_runtime.coff_link_identity {
                println!(
                    "B3-1-COFF artifact={} sha256={} map={} map_sha256={}",
                    executable.display(),
                    link.artifact_sha256,
                    link.map_path.display(),
                    link.map_sha256
                );
            }
            let (launch, output) = run(executable, executable.parent().unwrap(), wall, mono);
            check_output(executable, "", launch, &output, expected);
        };
    let clock_source = r#"from std.time import utc_now, monotonic, sleep, format_utc
print(utc_now("ms"))
sleep(1, "ns")
print(monotonic("ns"))
try
    sleep(60000000001, "ns")
catch err as ResourceError
    print(error_code(err))
try
    format_utc(253402300800000, "ms")
catch err as TypeError
    print(error_code(err))
finally
    print("cleaned")
"#;
    let denied_source = r#"from stdlib.time import utc_now, monotonic, sleep, format_utc
try
    utc_now("MS")
catch err as ResourceError
    print(error_code(err))
try
    monotonic("ms")
catch err as ResourceError
    print(error_code(err))
try
    sleep(0, "ns")
catch err as ResourceError
    print(error_code(err))
print(format_utc(0, "ms"))
"#;
    for (label, source, capabilities, expected) in [
        (
            "clock",
            clock_source,
            examples.capabilities,
            format!(
                "{wall}\n{}\nTIME_SLEEP_LIMIT_EXCEEDED\ncleaned\nX06-RUNTIME-012\n",
                mono + 1
            ),
        ),
        (
            "denied",
            denied_source,
            CAPABILITY_STDOUT,
            "X06-RUNTIME-026\nX06-RUNTIME-026\nX06-RUNTIME-026\n1970-01-01T00:00:00.000Z\n"
                .to_owned(),
        ),
    ] {
        let executable = root.join(format!("{label}{}", std::env::consts::EXE_SUFFIX));
        build_and_run(
            source,
            &executable,
            0,
            capabilities,
            None,
            expected.as_bytes(),
        );
        println!(
            "B3-1-BOUNDARY case={label} verification=complete exact=true artifact={}",
            executable.display()
        );
    }
    for (prefix, source) in examples.sources() {
        for level in [0, 3] {
            let directory = root.join(format!("{prefix}-o{level}"));
            std::fs::create_dir(&directory).unwrap();
            let executable = directory.join(format!("tutorial{}", std::env::consts::EXE_SUFFIX));
            build_and_run(
                source,
                &executable,
                level,
                examples.capabilities,
                Some(prefix),
                &examples.golden,
            );
            println!(
                "B3-1-TUTORIAL backend=native alias={prefix} opt={level} verification=complete exact=true artifact={}",
                executable.display()
            );
        }
    }
}

#[cfg(feature = "time-native-test")]
/// 注入本轮时钟并有界等待原生产物的结果。
fn run(
    executable: &std::path::Path,
    directory: &std::path::Path,
    wall: i64,
    monotonic: u64,
) -> (serde_json::Value, std::process::Output) {
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};
    let mut command = Command::new(executable);
    command
        .current_dir(directory)
        .env_clear()
        .env("XIAO_TEST_TIME_WALL_CLOCK_UNIX_MS", wall.to_string())
        .env("XIAO_TEST_TIME_MONOTONIC_NS", monotonic.to_string())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .stdin(Stdio::null());
    let launch = tutorial_artifact::invocation(&command);
    let mut child = command.spawn().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    while child.try_wait().unwrap().is_none() {
        if Instant::now() >= deadline {
            child.kill().unwrap();
            let output = child.wait_with_output().unwrap();
            panic!("time 程序未在测试截止前完成：{output:?}");
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    (launch, child.wait_with_output().unwrap())
}
