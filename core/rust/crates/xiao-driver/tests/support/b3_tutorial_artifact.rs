//! 六份受控原生教程共用的产品验证与进程回执。

use std::fs;
use std::path::Path;
use std::process::{Command, Output};

use serde_json::{Value, json};
use xiao_codegen_llvm::{ArtifactVerification, ObjectFormat};
use xiao_driver::{NativeBuildRequest, NativeBuildResult};

use crate::tutorial::{evidence_root, file_identity, write_json};

/// 按产品验证结果核对组件，并绑定同一次链接的映像、LLVM 和 map。
pub(crate) fn record_artifact(
    module: &str,
    alias: Option<&str>,
    build: &NativeBuildRequest,
    result: &NativeBuildResult,
) {
    let artifact = &result.native;
    let executable = &artifact.executable;
    let evidence = &artifact.artifact_runtime;
    let metadata = artifact.native_metadata.as_ref().unwrap();
    assert_eq!(
        evidence.verification,
        ArtifactVerification::Complete,
        "{executable:?}"
    );
    assert_eq!(evidence.declared_components, evidence.observed_components);
    assert!(evidence.unclassified_runtime_symbols.is_empty());
    assert_eq!(evidence.object_format, build.target.object_format);
    assert_eq!(metadata.target, build.target.triple);
    assert_eq!(
        metadata.generator_version,
        xiao_codegen_llvm::CODEGEN_VERSION
    );
    assert_eq!(
        metadata.runtime_abi_min,
        xiao_runtime_abi::ABI_ENCODED_VERSION
    );
    assert_eq!(metadata.runtime_abi_min, metadata.runtime_abi_max);
    assert_eq!(
        metadata.stdlib.stdlib_interface_version,
        xiao_standard_library::STDLIB_INTERFACE_VERSION
    );
    assert_eq!(
        artifact.optimization_level,
        build.codegen_options.optimization_level
    );
    let canonical = format!("stdlib.{module}");
    assert!(
        result
            .frontend
            .ir()
            .modules
            .iter()
            .any(|module| module.name == canonical),
        "{canonical} {executable:?}"
    );
    let binary = file_identity(executable);
    let map = evidence.coff_link_identity.as_ref().map(|binding| {
        let identity = file_identity(&binding.map_path);
        assert_eq!(binary["sha256"], binding.artifact_sha256);
        assert_eq!(identity["sha256"], binding.map_sha256);
        json!({"file": identity, "artifact_sha256": binding.artifact_sha256})
    });
    if evidence.object_format == ObjectFormat::Coff {
        assert!(map.is_some(), "{executable:?}");
    }
    if evidence_root().is_some() {
        write_json(
            &executable.with_extension("tutorial-artifact.json"),
            &json!({
                "module": canonical, "alias": alias,
                "verifier": "verify_artifact_with_link_evidence",
                "verification": evidence.verification.as_str(),
                "object_format": evidence.object_format.as_str(),
                "target": metadata.target, "optimization": artifact.optimization_level,
                "capabilities": build.codegen_options.capabilities,
                "generator": metadata.generator_version, "runtime_abi": metadata.runtime_abi_min,
                "stdlib_interface": metadata.stdlib.stdlib_interface_version,
                "declared": evidence.declared_components, "observed": evidence.observed_components,
                "unclassified": evidence.unclassified_runtime_symbols,
                "runtime_symbols": evidence.runtime_symbols, "dependencies": evidence.dependencies,
                "binary": binary, "map": map,
                "llvm": file_identity(build.llvm_ir_output.as_ref().unwrap()),
                "source": file_identity(&executable.with_extension("xiao")),
                "runtime": file_identity(build.toolchain.runtime_library.as_ref().unwrap()),
                "toolchain_fingerprint": artifact.toolchain_fingerprint.to_string(),
                "codegen_fingerprint": artifact.module.codegen_fingerprint,
            }),
        );
    }
}

/// 记录受控子进程使用的实际程序、参数、目录与显式环境。
pub(crate) fn invocation(command: &Command) -> Value {
    let utf8 = |value: &std::ffi::OsStr| value.to_str().unwrap().to_owned();
    json!({
        "program": utf8(command.get_program()),
        "argv": command.get_args().map(utf8).collect::<Vec<_>>(),
        "cwd": command.get_current_dir().unwrap(),
        "environment": command.get_envs().map(|(name, value)| (utf8(name), value.map(utf8)))
            .collect::<std::collections::BTreeMap<_, _>>(),
    })
}

/// 在断言前保存输出和退出码，保留字节失配时的原件。
pub(crate) fn check_output(
    executable: &Path,
    label: &str,
    launch: Value,
    output: &Output,
    expected: &[u8],
) {
    let exit = output.status.code();
    if evidence_root().is_some() {
        let stdout = executable.with_extension(format!("{label}actual.stdout"));
        let stderr = executable.with_extension(format!("{label}actual.stderr"));
        let golden = executable.with_extension(format!("{label}expected.stdout"));
        fs::write(&stdout, &output.stdout).unwrap();
        fs::write(&stderr, &output.stderr).unwrap();
        fs::write(&golden, expected).unwrap();
        write_json(
            &executable.with_extension(format!("{label}tutorial-run.json")),
            &json!({"launch": launch, "exit": exit,
                    "expected_stdout": file_identity(&golden),
                    "stdout": file_identity(&stdout), "stderr": file_identity(&stderr)}),
        );
    }
    assert_eq!(exit, Some(0), "{executable:?} {output:?}");
    assert!(output.stderr.is_empty(), "{executable:?} {output:?}");
    assert_eq!(output.stdout, expected, "{executable:?} {output:?}");
}
