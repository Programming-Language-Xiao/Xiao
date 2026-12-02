//! B4C 原生发布档和产品 COFF 回执。

use serde_json::json;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use xiao_artifacts::Digest256;
use xiao_codegen_llvm::{
    ArtifactVerification, CodegenOptions, ObjectFormat, TargetDescription, Toolchain,
};
use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};
use xiao_runtime_abi::native_control::{CANCEL_ENV, CONTROL_PREFIX, DEADLINE_ENV};

/// 使用同一个候选源对比 VM 与两优化档。
pub(super) fn check(root: &Path) {
    let required = |name| PathBuf::from(std::env::var_os(name).expect(name));
    let runtime = required("XIAO_RUNTIME_LIBRARY");
    let target = TargetDescription::host();
    let toolchain = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(&runtime)
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let nonce = "0123456789abcdef0123456789abcdef";
    let cancel = root.join("cancel");
    fs::write(&cancel, "cancel").unwrap();
    for (label, text) in super::sources() {
        let case = root.join(label);
        fs::create_dir(&case).unwrap();
        let path = case.join("main.xiao");
        fs::write(&path, &text).unwrap();
        let source = super::request(&path);
        let vm = super::run_source(&text, Some(&path), super::options(0));
        super::assert_execution(&vm, &["stdlib.json", "stdlib.toml"], "");
        super::write_json(&case.join("vm.json"), &vm);
        for level in [0, 3] {
            let output = case.join(format!("o{level}.exe"));
            let ll = case.join(format!("o{level}.ll"));
            let options = CodegenOptions::for_target(target.clone())
                .with_capabilities(0)
                .unwrap()
                .with_optimization_level(level)
                .unwrap();
            let request =
                NativeBuildRequest::new(source.clone(), target.clone(), toolchain.clone(), &output)
                    .with_llvm_ir_output(&ll)
                    .with_codegen_options(options);
            let result = FrontendNativeDriver::new().build(&request).unwrap();
            let artifact = result.native;
            let verify = &artifact.artifact_runtime;
            assert_eq!(verify.verification, ArtifactVerification::Complete);
            assert_eq!(verify.declared_components, verify.observed_components);
            assert!(verify.unclassified_runtime_symbols.is_empty());
            assert!(verify.observed_components.iter().any(|name| name == "json"));
            assert!(verify.observed_components.iter().any(|name| name == "toml"));
            assert_eq!(
                artifact.native_metadata.as_ref().unwrap().generator_version,
                xiao_codegen_llvm::CODEGEN_VERSION
            );
            let map = verify.coff_link_identity.as_ref().map(|evidence| {
                assert_eq!(evidence.artifact_sha256, digest(&output));
                assert_eq!(evidence.map_sha256, digest(&evidence.map_path));
                json!({"path":evidence.map_path, "sha256":evidence.map_sha256})
            });
            if target.object_format == ObjectFormat::Coff {
                assert!(map.is_some());
            }
            let mut runs = Vec::new();
            for (name, code, expected) in [
                ("success", None, 0),
                ("deadline", Some("X09-DRIVER-002"), 2),
                ("cancel", Some("X09-DRIVER-001"), 2),
            ] {
                let mut command = Command::new(&output);
                if code.is_some() {
                    command
                        .arg(format!("{CONTROL_PREFIX}{nonce}"))
                        .env(xiao_runtime_abi::NATIVE_ENVIRONMENT_NONCE_ENV, nonce)
                        .env(DEADLINE_ENV, "0");
                    if name == "cancel" {
                        command.env(CANCEL_ENV, &cancel);
                    }
                }
                let run = command.output().unwrap();
                assert_eq!(run.status.code(), Some(expected), "{run:?}");
                assert!(run.stdout.is_empty(), "{run:?}");
                if let Some(code) = code {
                    assert!(
                        String::from_utf8_lossy(&run.stderr).contains(code),
                        "{run:?}"
                    );
                } else {
                    assert!(run.stderr.is_empty(), "{run:?}");
                }
                fs::write(case.join(format!("o{level}-{name}.stdout")), &run.stdout).unwrap();
                fs::write(case.join(format!("o{level}-{name}.stderr")), &run.stderr).unwrap();
                runs.push(json!({"case":name,"exit":run.status.code(),"control":code}));
            }
            let receipt = case.join(format!("o{level}-verification.json"));
            super::write_json(
                &receipt,
                &json!({
                    "verification":verify.verification.as_str(),"object_format":verify.object_format.as_str(),
                    "image":{"path":output,"sha256":digest(&output)},
                    "llvm":{"path":ll,"sha256":digest(&ll)},
                    "source":{"path":path,"sha256":digest(&path)},
                    "runtime":{"path":runtime,"sha256":digest(&runtime)},
                    "map":map,"declared":verify.declared_components,"observed":verify.observed_components,
                    "unclassified":verify.unclassified_runtime_symbols,"symbols":verify.runtime_symbols,
                    "runtime_abi":artifact.native_metadata.as_ref().unwrap().runtime_abi_min,
                    "generator":xiao_codegen_llvm::CODEGEN_VERSION,"capabilities":0,"optimization":level,
                    "codegen_fingerprint":artifact.module.codegen_fingerprint,
                    "toolchain_fingerprint":artifact.toolchain_fingerprint.to_string(),
                    "runs":runs,
                }),
            );
            println!(
                "B4C {label} O{level} {} {}",
                verify.verification.as_str(),
                digest(&output)
            );
        }
    }
}

/// 计算映像与原件的内容身份。
fn digest(path: &Path) -> String {
    Digest256::of_bytes(&fs::read(path).unwrap()).as_hex()
}
