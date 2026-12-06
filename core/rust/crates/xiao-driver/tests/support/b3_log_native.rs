//! 日志教程和原生专项共用的构建、输出捕获与产物验证。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

use xiao_artifacts::Digest256;
use xiao_codegen_llvm::{
    ArtifactVerification, CODEGEN_VERSION, CodegenOptions, NativeArtifact, ObjectFormat,
    TargetDescription, Toolchain,
};
use xiao_driver::{FrontendRequest, NativeBuildRequest};
use xiao_runtime_abi::ABI_ENCODED_VERSION;

/// 将各专项的产物写到独立目录，可供验收脚本逐件核对。
pub(super) fn case_dir(name: &str) -> PathBuf {
    let base =
        std::env::var_os("XIAO_B3_LOG_TEST_ROOT").map_or_else(std::env::temp_dir, PathBuf::from);
    let base = std::path::absolute(base).unwrap();
    fs::create_dir_all(&base).unwrap();
    let path = base.join(format!("xiao-b3-log-{}-{name}", std::process::id()));
    fs::create_dir(&path).unwrap();
    path
}

/// 以显式工具、目标、能力和优化档构建。
pub(super) fn request(
    root: &Path,
    name: &str,
    source: &str,
    mask: u64,
    level: u8,
    fixed_clock: bool,
) -> NativeBuildRequest {
    let target = TargetDescription::host();
    assert_eq!(target.triple, std::env::var("XIAO_TARGET_TRIPLE").unwrap());
    let required = |name| PathBuf::from(std::env::var_os(name).expect(name));
    let runtime = if fixed_clock {
        std::env::var_os("XIAO_FIXED_RUNTIME_LIBRARY")
            .map_or_else(|| required("XIAO_RUNTIME_LIBRARY"), PathBuf::from)
    } else {
        required("XIAO_RUNTIME_LIBRARY")
    };
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(runtime)
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let options = CodegenOptions::for_target(target.clone())
        .with_optimization_level(level)
        .unwrap()
        .with_capabilities(mask)
        .unwrap();
    let source_path = root.join(format!("{name}.xiao"));
    fs::write(source_path, source).unwrap();
    NativeBuildRequest::new(
        FrontendRequest::from_text(source),
        target,
        tools,
        root.join(format!("{name}{}", std::env::consts::EXE_SUFFIX)),
    )
    .with_codegen_options(options)
    .with_llvm_ir_output(root.join(format!("{name}.ll")))
}

/// 独立捕获子进程的 stdout 和 stderr，固定墙钟由调用方指定。
pub(super) fn run_captured(
    artifact: &NativeArtifact,
    trace: &Path,
    label: &str,
    wall: Option<i64>,
    timezone: &str,
) -> (Command, Output) {
    let executable = &artifact.executable;
    let mut command = Command::new(executable);
    command
        .current_dir(executable.parent().unwrap())
        .env_clear()
        .env("TZ", timezone)
        .env("XIAO_RUNTIME_RELEASE_TRACE_PATH", trace);
    if let Some(wall) = wall {
        command
            .env("XIAO_TEST_TIME_WALL_CLOCK_UNIX_MS", wall.to_string())
            .env("XIAO_TEST_TIME_MONOTONIC_NS", "0");
    }
    let output = command.output().unwrap();
    fs::write(
        executable.with_extension(format!("{label}stdout")),
        &output.stdout,
    )
    .unwrap();
    fs::write(
        executable.with_extension(format!("{label}stderr")),
        &output.stderr,
    )
    .unwrap();
    (command, output)
}

/// 原生产物身份和实际链接观察绑定到磁盘原件。
pub(super) fn record(build: &NativeBuildRequest, artifact: &NativeArtifact, exit: Option<i32>) {
    let digest = |path: &Path| Digest256::of_bytes(&fs::read(path).unwrap()).as_hex();
    let exe = &artifact.executable;
    let ll = build.llvm_ir_output.as_ref().unwrap();
    let evidence = &artifact.artifact_runtime;
    let metadata = artifact.native_metadata.as_ref().unwrap();
    let runtime = build.toolchain.runtime_library.as_ref().unwrap();
    let source = exe.with_extension("xiao");
    let hash = digest(exe);
    assert_eq!(evidence.verification, ArtifactVerification::Complete);
    assert_eq!(evidence.object_format, build.target.object_format);
    assert_eq!(metadata.target, build.target.triple);
    assert_eq!(metadata.runtime_abi_min, ABI_ENCODED_VERSION);
    assert_eq!(metadata.runtime_abi_max, ABI_ENCODED_VERSION);
    assert_eq!(metadata.generator_version, CODEGEN_VERSION);
    assert_eq!(metadata.stdlib.stdlib_interface_version, 1);
    assert_eq!(
        artifact.optimization_level,
        build.codegen_options.optimization_level
    );
    if evidence.object_format == ObjectFormat::Coff {
        assert!(evidence.coff_link_identity.is_some(), "{exe:?}");
    }
    let map = evidence.coff_link_identity.as_ref().map(|map| {
        assert_eq!(hash, map.artifact_sha256);
        assert_eq!(digest(&map.map_path), map.map_sha256);
        serde_json::json!({"path": map.map_path, "sha256": map.map_sha256})
    });
    let verification = exe.with_extension("verification.json");
    fs::write(
        &verification,
        serde_json::to_vec_pretty(&serde_json::json!({
            "binary": {"path": exe, "sha256": hash},
            "ir": {"path": ll, "sha256": digest(ll)},
            "source": {"path": source, "sha256": digest(&source)},
            "map": map,
            "runtime": {"path": runtime, "sha256": digest(runtime)},
            "object_format": evidence.object_format.as_str(),
            "target": metadata.target,
            "abi": metadata.runtime_abi_min,
            "generator": metadata.generator_version,
            "stdlib_interface": metadata.stdlib.stdlib_interface_version,
            "capabilities": build.codegen_options.capabilities,
            "optimization": artifact.optimization_level,
            "codegen": artifact.module.codegen_fingerprint,
            "toolchain": artifact.toolchain_fingerprint.to_string(),
            "verification": evidence.verification.as_str(),
            "declared": evidence.declared_components,
            "observed": evidence.observed_components,
            "unclassified": evidence.unclassified_runtime_symbols,
            "symbols": evidence.runtime_symbols,
            "exit": exit,
        }))
        .unwrap(),
    )
    .unwrap();
    assert!(
        evidence
            .runtime_symbols
            .iter()
            .any(|symbol| symbol == "xiao_runtime_log_write")
    );
    assert_eq!(evidence.declared_components, evidence.observed_components);
    assert!(evidence.unclassified_runtime_symbols.is_empty());
    println!(
        "验证 {verification:?} SHA-256 {} 退出 {exit:?}",
        digest(&verification)
    );
}

/// 每个被追踪的拥有对象恰好销毁一次，轨迹连续。
pub(super) fn assert_released(path: &Path) {
    let mut live = std::collections::BTreeMap::<u64, usize>::new();
    for (sequence, row) in fs::read_to_string(path).unwrap().lines().enumerate() {
        let mut fields = row.split('\t');
        assert_eq!(fields.next().unwrap().parse::<usize>().unwrap(), sequence);
        let object = fields.next().unwrap().parse().unwrap();
        if matches!(fields.next().unwrap(), "strong_release" | "destroy") {
            let destroyed = live.entry(object).or_default();
            assert_eq!(*destroyed, 0);
            *destroyed += usize::from(row.ends_with("\tdestroy"));
        }
    }
    assert!(!live.is_empty());
    assert!(live.values().all(|&destroyed| destroyed == 1), "{path:?}");
    println!("释放 {path:?} 的 {} 个对象各销毁一次", live.len());
}
