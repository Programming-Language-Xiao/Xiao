//! 两种导入拼写的缓存、独立回放、原生构建与产品校验。

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

use serde_json::{Value, json};
use xiao_artifacts::{ArtifactStore, Digest256, ObjectKind};
use xiao_bytecode::{decode_xiaoc, lower_program, verify_production};
use xiao_codegen_llvm::{
    ArtifactVerification, CODEGEN_VERSION, CodegenOptions, ObjectFormat, TargetDescription,
    Toolchain,
};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendNativeDriver,
    NativeBuildRequest, ProtocolTarget, build_archive,
};
use xiao_package::CacheLayout;
use xiao_runtime_abi::{
    ABI_ENCODED_VERSION, NATIVE_ENVIRONMENT_NONCE_ENV,
    native_control::{CANCEL_ENV, CONTROL_PREFIX, DEADLINE_ENV},
};

/// 保存可携带产物并在源码移出后回放。
pub(super) fn replay(root: &Path) {
    for (label, text) in super::sources() {
        let case = root.join(label);
        fs::create_dir(&case).unwrap();
        let path = case.join("main.xiao");
        fs::write(&path, &text).unwrap();
        let cold = super::run_source(&text, Some(&path), 0);
        let warm = super::run_source(&text, Some(&path), 0);
        super::assert_execution(&cold, &super::MODULES);
        super::assert_execution(&warm, &super::MODULES);
        assert_eq!(cold["cache"]["status"], "written", "{cold}");
        assert_eq!(warm["cache"]["status"], "hit", "{warm}");
        assert_eq!(cold["cache"]["digest"], warm["cache"]["digest"]);
        let digest = Digest256::parse(warm["cache"]["digest"].as_str().unwrap()).unwrap();
        let cache = CacheLayout::from_environment().unwrap();
        let store = ArtifactStore::open(cache.cache_root()).unwrap();
        let bytes = store.read_checked(ObjectKind::Xiaoc, digest, None).unwrap();
        let xiaoc = path.with_extension("xiaoc");
        fs::write(&xiaoc, &bytes).unwrap();
        let decoded = decode_xiaoc(&bytes).unwrap();
        let frontend = FrontendCompiler::new()
            .compile(&super::request(&path))
            .unwrap();
        let mut program = lower_program(&frontend.ir);
        verify_production(&frontend.ir, &program).unwrap();
        program.abi.target = ProtocolTarget::host().triple;
        assert_eq!(decoded.program, program);
        assert_eq!(
            (
                u64::from(decoded.header.runtime_abi_min),
                u64::from(decoded.header.runtime_abi_max)
            ),
            (ABI_ENCODED_VERSION, ABI_ENCODED_VERSION)
        );
        let deps = &decoded.metadata.dependencies;
        assert!(
            deps.contains(&format!("generator:{CODEGEN_VERSION}"))
                && deps.contains(&"stdlib-interface:1".to_owned()),
            "{deps:?}"
        );
        for module in super::MODULES.into_iter().chain(["intrinsics"]) {
            assert!(
                deps.iter()
                    .any(|dependency| dependency.starts_with(&format!("{module}:sha256="))),
                "{deps:?}"
            );
        }
        let mut archive = ArchiveBuildRequest::new(&path);
        archive.cache_root = Some(case.join("archive-cache"));
        let build = || build_archive(&archive, &CancellationToken::new()).unwrap();
        let first = build();
        let second = build();
        assert!(first.modules.iter().all(|module| !module.hit));
        assert!(second.modules.iter().all(|module| module.hit));
        assert_eq!(first.digest, second.digest);
        let index = &second.index;
        assert_eq!(
            (
                index.schema_major,
                index.schema_minor,
                index.generator_version
            ),
            (1, 1, Some(CODEGEN_VERSION))
        );
        assert_eq!(
            (index.runtime_abi_min, index.runtime_abi_max),
            (ABI_ENCODED_VERSION, ABI_ENCODED_VERSION)
        );
        let mut modules = super::MODULES;
        modules.sort_unstable();
        assert_eq!(index.stdlib_modules, modules);
        assert_eq!(index.stdlib_interface_version, 1);
        assert_eq!(index.required_capabilities, 0);
        let archive_bytes = fs::read(&second.output).unwrap();
        let archive = xiao_xar::decode_xar(&archive_bytes).unwrap();
        let entry = decode_xiaoc(&archive.read_entry().unwrap()).unwrap();
        assert_eq!(&entry.metadata.dependencies, deps);
        super::write_json(
            &case.join("archive-index.json"),
            &json!({
                "schema": [index.schema_major,index.schema_minor],
                "generator":index.generator_version,"runtime_abi":[index.runtime_abi_min,index.runtime_abi_max],
                "stdlib_modules":index.stdlib_modules,"stdlib_interface":index.stdlib_interface_version,
                "required_capabilities":index.required_capabilities,"dependencies":deps,
            }),
        );
        fs::rename(&path, case.join("source.txt")).unwrap();
        for (name, result) in [
            ("vm-cold", cold),
            ("vm-warm", warm),
            ("xiaoc", super::run_artifact(&xiaoc, "run_xiaoc")),
            ("xar", super::run_artifact(&second.output, "run_archive")),
        ] {
            super::assert_execution(&result, &super::MODULES);
            super::write_json(&case.join(format!("{name}.json")), &result);
        }
        println!(
            "{} {label} 索引 1.1 与删源回放 xiaoc={digest} xar={}",
            super::BATCH,
            second.digest
        );
    }
}

/// 构建并直接运行两个优化档。链接验证与驱动协议校验均保存原件。
pub(super) fn native(root: &Path) {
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
    let cancel = root.join("cancel");
    fs::write(&cancel, "cancel").unwrap();
    for (label, source) in super::sources() {
        let case = root.join(label);
        fs::create_dir(&case).unwrap();
        let path = case.join("main.xiao");
        fs::write(&path, &source).unwrap();
        let vm = super::run_source(&source, Some(&path), 0);
        super::assert_execution(&vm, &super::MODULES);
        super::write_json(&case.join("vm.json"), &vm);
        for level in [0, 3] {
            let output = case.join(format!("o{level}.exe"));
            let ll = case.join(format!("o{level}.ll"));
            let options = CodegenOptions::for_target(target.clone())
                .with_capabilities(0)
                .unwrap()
                .with_optimization_level(level)
                .unwrap();
            let request = NativeBuildRequest::new(
                super::request(&path),
                target.clone(),
                toolchain.clone(),
                &output,
            )
            .with_llvm_ir_output(&ll)
            .with_codegen_options(options);
            let artifact = FrontendNativeDriver::new().build(&request).unwrap().native;
            let metadata = artifact.native_metadata.unwrap();
            assert_eq!(metadata.generator_version, CODEGEN_VERSION);
            assert_eq!(
                (metadata.runtime_abi_min, metadata.runtime_abi_max),
                (ABI_ENCODED_VERSION, ABI_ENCODED_VERSION)
            );
            let verify = artifact.artifact_runtime;
            assert_eq!(verify.verification, ArtifactVerification::Complete);
            assert_eq!(verify.declared_components, verify.observed_components);
            assert!(verify.unclassified_runtime_symbols.is_empty());
            for module in super::MODULES {
                let component = module.strip_prefix("stdlib.").unwrap();
                assert!(
                    verify
                        .observed_components
                        .iter()
                        .any(|name| name == component),
                    "{verify:?}"
                );
            }
            let map = verify.coff_link_identity.as_ref().map(|evidence| {
                assert_eq!(evidence.artifact_sha256, digest(&output));
                assert_eq!(evidence.map_sha256, digest(&evidence.map_path));
                json!({"path":evidence.map_path,"sha256":evidence.map_sha256})
            });
            if target.object_format == ObjectFormat::Coff {
                assert!(map.is_some());
            }
            let product = super::run_artifact(&output, "verify");
            assert_eq!(product["exit_code"], 0, "{product}");
            let report: Value =
                serde_json::from_str(product["value"]["value"].as_str().unwrap()).unwrap();
            assert_eq!(report["release_report"]["artifact_sha256"], digest(&output));
            super::write_json(&case.join(format!("o{level}-product.json")), &product);
            let runs = run_native_cases(&output, &case, level, &cancel);
            super::write_json(
                &case.join(format!("o{level}-verification.json")),
                &json!({
                    "verification":verify.verification.as_str(),"object_format":verify.object_format.as_str(),
                    "image":{"path":output,"sha256":digest(&output)},
                    "llvm":{"path":ll,"sha256":digest(&ll)},
                    "runtime":{"path":runtime,"sha256":digest(&runtime)},
                    "map":map,"declared":verify.declared_components,"observed":verify.observed_components,
                    "unclassified":verify.unclassified_runtime_symbols,"symbols":verify.runtime_symbols,
                    "metadata":metadata,"optimization":level,"capabilities":0,"runs":runs,
                    "codegen_fingerprint":artifact.module.codegen_fingerprint,
                    "toolchain_fingerprint":artifact.toolchain_fingerprint.to_string(),
                }),
            );
            println!(
                "{} {label} O{level} {} {}",
                super::BATCH,
                verify.verification.as_str(),
                digest(&output)
            );
        }
    }
}

/// 执行成功、截止及同时取消三种进程条件。
fn run_native_cases(image: &Path, case: &Path, level: u8, cancel: &Path) -> Vec<Value> {
    let nonce = "0123456789abcdef0123456789abcdef";
    [
        ("success", None, 0),
        ("deadline", Some("X09-DRIVER-002"), 2),
        ("cancel", Some("X09-DRIVER-001"), 2),
    ]
    .into_iter()
    .map(|(name, code, exit)| {
        let mut command = Command::new(image);
        if code.is_some() {
            command
                .arg(format!("{CONTROL_PREFIX}{nonce}"))
                .env(NATIVE_ENVIRONMENT_NONCE_ENV, nonce)
                .env(DEADLINE_ENV, "0");
            if name == "cancel" {
                command.env(CANCEL_ENV, cancel);
            }
        }
        let run = command.output().unwrap();
        fs::write(case.join(format!("o{level}-{name}.stdout")), &run.stdout).unwrap();
        fs::write(case.join(format!("o{level}-{name}.stderr")), &run.stderr).unwrap();
        assert_eq!(run.status.code(), Some(exit), "{run:?}");
        assert!(run.stdout.is_empty(), "{run:?}");
        if let Some(code) = code {
            assert!(
                String::from_utf8_lossy(&run.stderr).contains(code),
                "{run:?}"
            );
        } else {
            assert!(run.stderr.is_empty(), "{run:?}");
        }
        json!({"case":name,"exit":exit,"control":code})
    })
    .collect()
}

/// 原始产物的稳定内容摘要。
fn digest(path: &Path) -> String {
    Digest256::of_bytes(&fs::read(path).unwrap()).as_hex()
}
