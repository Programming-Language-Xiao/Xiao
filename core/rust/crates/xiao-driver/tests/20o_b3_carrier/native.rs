//! B3-6C 原生构建、同源 VM 对照与产品验证回执。

use super::replays::{Case, cases, observed, write_json};
use serde_json::json;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::time::Instant;
use xiao_artifacts::Digest256;
use xiao_bytecode::{XiaocMetadata, encode_xiaoc, lower_program, verify_production};
use xiao_codegen_llvm::{
    ArtifactVerification, CodegenOptions, NativeArtifact, ObjectFormat, TargetDescription,
    Toolchain,
};
use xiao_driver::{FrontendCompiler, FrontendNativeDriver, NativeBuildRequest};
use xiao_intrinsics::{IntrinsicId, by_id};

/// 必须显式指定产品构建所用的工具和静态库。
fn required(name: &str) -> PathBuf {
    std::env::var_os(name).expect(name).into()
}

/// 获取一份原件的完整内容摘要。
fn digest(file: &Path) -> String {
    Digest256::of_bytes(&fs::read(file).unwrap()).as_hex()
}

/// 用真实子进程取证，固定时钟和环境变量仅注入该子进程。
fn run(case: &Case, artifact: &NativeArtifact, fixed: bool, fail: bool) -> Output {
    let exe = &artifact.executable;
    let directory = exe.parent().unwrap();
    let mut command = Command::new(exe);
    command.current_dir(directory).env_clear();
    if let Some(arguments) = &case.options.arguments {
        let mut argv = arguments.argv.clone();
        if fail {
            argv[0] = "error".into();
        }
        command.args(argv);
    }
    if let Some(environment) = &case.options.environment {
        command.envs(environment.0.iter().map(|(key, value)| (key, value)));
    }
    if fixed {
        command
            .env(
                "XIAO_TEST_TIME_WALL_CLOCK_UNIX_MS",
                case.clock.0.to_string(),
            )
            .env("XIAO_TEST_TIME_MONOTONIC_NS", case.clock.1.to_string());
    }
    assert!(
        fs::read_dir(directory.join("demo"))
            .unwrap()
            .next()
            .is_none()
    );
    let start = Instant::now();
    let output = command.output().unwrap();
    let label = if fail { "runtime-error" } else { "success" };
    fs::write(directory.join(format!("{label}.stdout")), &output.stdout).unwrap();
    fs::write(directory.join(format!("{label}.stderr")), &output.stderr).unwrap();
    write_json(
        &directory.join(format!("{label}.json")),
        &json!({
            "executable": exe, "argv": command.get_args().collect::<Vec<_>>(),
            "environment": command.get_envs().collect::<Vec<_>>(), "cwd": directory,
            "exit": output.status.code(), "elapsed_ns": start.elapsed().as_nanos(),
        }),
    );
    assert!(
        fs::read_dir(directory.join("demo"))
            .unwrap()
            .next()
            .is_none()
    );
    output
}

/// 普通发布库使用真实墙钟。逐行保留时间戳，余下字节仍按冻结黄金校验。
fn with_live_clock(golden: &str, output: &[u8]) -> String {
    let output = std::str::from_utf8(output).unwrap();
    let first = output.lines().next().unwrap();
    let last = output.lines().last().unwrap().split(' ').next().unwrap();
    for stamp in [first, last] {
        assert_eq!(stamp.len(), 24, "{stamp}");
        for (index, byte) in stamp.bytes().enumerate() {
            match b"0000-00-00T00:00:00.000Z"[index] {
                b'0' => assert!(byte.is_ascii_digit(), "{stamp}"),
                separator => assert_eq!(byte, separator, "{stamp}"),
            }
        }
    }
    golden
        .replacen("2000-01-01T00:00:00.000Z", first, 1)
        .replacen("2000-01-01T00:00:00.000Z INFO", &format!("{last} INFO"), 1)
}

/// 从生产构建结果验证组件，并把验证结果绑定到映像、LLVM 和静态库原件。
fn receipt(build: &NativeBuildRequest, artifact: &NativeArtifact, source: &Path) {
    let exe = &artifact.executable;
    let evidence = &artifact.artifact_runtime;
    let metadata = artifact.native_metadata.as_ref().unwrap();
    let runtime = build.toolchain.runtime_library.as_ref().unwrap();
    let binary_hash = digest(exe);
    assert_eq!(evidence.verification, ArtifactVerification::Complete);
    assert_eq!(evidence.object_format, build.target.object_format);
    assert_eq!(evidence.declared_components, evidence.observed_components);
    assert!(evidence.unclassified_runtime_symbols.is_empty());
    assert_eq!(metadata.target, build.target.triple);
    assert_eq!(
        metadata.runtime_abi_min,
        xiao_runtime_abi::ABI_ENCODED_VERSION
    );
    assert_eq!(metadata.runtime_abi_max, metadata.runtime_abi_min);
    assert_eq!(
        metadata.generator_version,
        xiao_codegen_llvm::CODEGEN_VERSION
    );
    assert_eq!(
        metadata.stdlib.stdlib_interface_version,
        xiao_standard_library::STDLIB_INTERFACE_VERSION
    );
    assert_eq!(
        artifact.optimization_level,
        build.codegen_options.optimization_level
    );
    let map = evidence.coff_link_identity.as_ref().map(|binding| {
        assert_eq!(binding.artifact_sha256, binary_hash);
        assert_eq!(binding.map_sha256, digest(&binding.map_path));
        json!({"path": binding.map_path, "sha256": binding.map_sha256, "artifact_sha256": binding.artifact_sha256})
    });
    if evidence.object_format == ObjectFormat::Coff {
        assert!(map.is_some(), "{exe:?}");
    }
    let ll = build.llvm_ir_output.as_ref().unwrap();
    let directory = exe.parent().unwrap();
    let record = directory.join("verification.json");
    write_json(
        &record,
        &json!({
            "verification": evidence.verification.as_str(), "object_format": evidence.object_format.as_str(),
            "binary": {"path": exe, "sha256": binary_hash},
            "llvm": {"path": ll, "sha256": digest(ll)},
            "frontend_ir": {"path": directory.parent().unwrap().join("frontend.json"),
                "sha256": digest(&directory.parent().unwrap().join("frontend.json"))},
            "source": {"path": source, "sha256": digest(source)},
            "runtime": {"path": runtime, "sha256": digest(runtime)},
            "map": map, "declared": evidence.declared_components, "observed": evidence.observed_components,
            "unclassified": evidence.unclassified_runtime_symbols, "runtime_symbols": evidence.runtime_symbols,
            "target": metadata.target, "generator": metadata.generator_version, "runtime_abi": metadata.runtime_abi_min,
            "stdlib_interface": metadata.stdlib.stdlib_interface_version, "optimization": artifact.optimization_level,
            "capabilities": build.codegen_options.capabilities, "codegen_fingerprint": artifact.module.codegen_fingerprint,
            "toolchain_fingerprint": artifact.toolchain_fingerprint.to_string(),
        }),
    );
    println!(
        "B3-6C 原生验证 {} SHA-256 {}",
        record.display(),
        digest(&record)
    );
}

/// 对账冻结的 C ABI 槽数、运行掩码和输入在调用后的释放。
fn check_intrinsic_calls(module: &str) {
    let slots = [2, 2, 3, 2, 1, 1, 3, 2, 1, 3, 2, 2, 2, 2, 3];
    let inputs = [1, 1, 2, 2, 0, 0, 3, 1, 1, 3, 1, 1, 2, 1, 3];
    for ((id, pointer_count), input_count) in (49..=63).zip(slots).zip(inputs) {
        let binding = by_id(IntrinsicId::new(id).unwrap()).unwrap().abi_binding;
        let symbol = binding
            .time_symbol()
            .or(binding.args_symbol())
            .or(binding.fs_symbol())
            .or(binding.env_symbol())
            .or(binding.log_symbol())
            .unwrap();
        let signature = format!(
            "declare i32 @{symbol}({}i64)",
            "ptr, ".repeat(pointer_count)
        );
        assert!(
            module.lines().any(|line| line == signature),
            "{id} {symbol}"
        );
        let prefix = format!("call i32 @{symbol}(");
        let mut lines = module.lines();
        let call = lines.find_map(|line| line.split_once(&prefix)).unwrap().1;
        let operands = call.trim_end_matches(')').split(", ").collect::<Vec<_>>();
        assert_eq!(operands.len(), pointer_count + 1, "{symbol}: {call}");
        assert_eq!(operands[pointer_count], "i64 167");
        assert!(
            operands[..pointer_count]
                .iter()
                .all(|operand| operand.starts_with("ptr %")),
            "{symbol}: {call}"
        );
        for input in operands[..input_count].iter().rev() {
            assert_eq!(
                lines.next().unwrap().trim(),
                format!("call void @xiao_runtime_value_release_strong({input})")
            );
        }
        assert!(
            lines.next().unwrap().trim_start().starts_with("switch i32"),
            "{symbol}"
        );
    }
    assert!(module.contains(
        "call i32 @xiao_runtime_env_run_native(ptr @xiao_application_main, i64 167, i32 1)"
    ));
    assert!(module.contains("call i32 @xiao_runtime_array_new("));
}

/// 从同一 IR 物化 VM 对照，并用两档 Clang 及产品验证器生成可执行文件。
fn check_case(
    root: &Path,
    case: &Case,
    target: &TargetDescription,
    release: &Toolchain,
    fixed: &Toolchain,
) {
    let path = root.join(&case.name);
    fs::create_dir(&path).unwrap();
    let source = path.join("main.xiao");
    fs::write(&source, &case.source).unwrap();
    let request = Case::frontend_request(&source);
    let frontend = FrontendCompiler::new().compile(&request).unwrap();
    let ir = frontend.ir.to_json().unwrap();
    fs::write(path.join("frontend.json"), &ir).unwrap();
    let program = lower_program(&frontend.ir);
    verify_production(&frontend.ir, &program).unwrap();
    let mixed = case.name == "mixed";
    if mixed {
        super::types_ir_tac::round_trip(&case.name, &case.source, &frontend.ir, &program);
    }
    let xiaoc = source.with_extension("xiaoc");
    fs::write(
        &xiaoc,
        encode_xiaoc(&program, XiaocMetadata::new("main")).unwrap(),
    )
    .unwrap();
    let vm = case.run(
        &path,
        "vm",
        case.replay_request(&xiaoc, case.options.clone()),
    );
    observed(case, &vm, &case.golden, None);

    let fixed_clock = mixed || case.name.starts_with("log-") || case.name.starts_with("time-");
    let runtime_modes = if mixed {
        vec![true, false]
    } else {
        vec![fixed_clock]
    };
    // 优化档和 Runtime 内容分别参与实际工具链指纹。
    let mut fingerprints = Vec::new();
    for fixed_clock in runtime_modes {
        for optimization in [0, 3] {
            let kind = if fixed_clock { "fixed" } else { "release" };
            let directory = path.join(format!("{kind}-o{optimization}"));
            fs::create_dir_all(directory.join("demo")).unwrap();
            let options = CodegenOptions::for_target(target.clone())
                .with_optimization_level(optimization)
                .unwrap()
                .with_capabilities(case.options.capabilities)
                .unwrap();
            let build = NativeBuildRequest::new(
                request.clone(),
                target.clone(),
                if fixed_clock {
                    fixed.clone()
                } else {
                    release.clone()
                },
                directory.join(format!("carrier{}", std::env::consts::EXE_SUFFIX)),
            )
            .with_codegen_options(options)
            .with_llvm_ir_output(directory.join("carrier.ll"));
            let result = FrontendNativeDriver::new()
                .build(&build)
                .unwrap_or_else(|error| panic!("{} {kind} O{optimization}: {error:?}", case.name));
            assert_eq!(result.frontend.ir.to_json().unwrap(), ir);
            let artifact = result.native;
            if mixed {
                check_intrinsic_calls(&artifact.module.text);
            }
            receipt(&build, &artifact, &source);
            let output = run(case, &artifact, fixed_clock, false);
            assert_eq!(
                output.status.code(),
                Some(0),
                "{} {kind} O{optimization}: {:?}",
                case.name,
                output
            );
            assert!(output.stderr.is_empty(), "{output:?}");
            let mut golden = std::str::from_utf8(&case.golden).unwrap().to_owned();
            if case.name.starts_with("args-") {
                let program_name = &case.options.arguments.as_ref().unwrap().program_name;
                golden = golden.replacen(program_name, artifact.executable.to_str().unwrap(), 1);
            }
            if mixed && !fixed_clock {
                golden = with_live_clock(&golden, &output.stdout);
            }
            assert_eq!(
                std::str::from_utf8(&output.stdout).unwrap(),
                golden,
                "{} {kind} O{optimization}",
                case.name
            );
            if mixed && fixed_clock {
                let output = run(case, &artifact, true, true);
                assert_eq!(output.status.code(), Some(3), "{output:?}");
                assert!(String::from_utf8_lossy(&output.stderr).contains("code=X06-RUNTIME-012"));
                assert_eq!(
                    output.stdout,
                    golden.replacen("[first]", "[error]", 1).as_bytes()
                );
            }
            fingerprints.push(artifact.toolchain_fingerprint.to_string());
        }
    }
    fingerprints.sort();
    fingerprints.dedup();
    assert_eq!(fingerprints.len(), if mixed { 4 } else { 2 });
}

/// 两份 Runtime 各自探测静态链接需要的系统库，再执行同一组样本。
pub(super) fn check(root: &Path) {
    let target = TargetDescription::host();
    assert_eq!(target.triple, std::env::var("XIAO_TARGET_TRIPLE").unwrap());
    let toolchain = |runtime| {
        Toolchain::new(required("XIAO_CLANG"))
            .with_llvm_as(required("XIAO_LLVM_AS"))
            .with_llc(required("XIAO_LLC"))
            .with_runtime_library(required(runtime))
            .probe_native_static_libraries("rustc", &target)
            .unwrap()
            .probe_versions()
            .unwrap()
    };
    let release = toolchain("XIAO_RUNTIME_LIBRARY");
    let fixed = toolchain("XIAO_FIXED_RUNTIME_LIBRARY");
    let mut skipped = Vec::new();
    for case in cases() {
        if !case.native {
            skipped.push(case.name.clone());
            continue;
        }
        check_case(root, &case, &target, &release, &fixed);
    }
    fs::write(
        root.join("native-skipped.json"),
        serde_json::to_vec_pretty(&json!({ "skipped": skipped })).unwrap(),
    )
    .unwrap();
}
