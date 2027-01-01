//! 产品 VM、原生及可携带产物中的归档 API 回归。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use xiao_codegen_llvm::{
    ArtifactVerification, CodegenOptions, NativeRuntimeSupport, TargetDescription, Toolchain,
};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, DriverRequest, FrontendCompiler,
    FrontendNativeDriver, FrontendRequest, FrontendVmDriver, NativeBuildRequest, PROTOCOL_VERSION,
    ProtocolRequest, ProtocolResponse, RunOptions, build_archive, dispatch, run_archive,
};
use xiao_intrinsics::{CAPABILITY_FILESYSTEM, CAPABILITY_STDOUT};
use xiao_vm::{RunResult, VmEvent};

/// 双后端教程和文件用例的授权集合。
const VM_CAPS: u64 = CAPABILITY_STDOUT | CAPABILITY_FILESYSTEM;
/// 从 UseDocs 核对的完整内存归档例子。
const SOURCE: &str = include_str!("../../../../../tests/fixtures/docs/archive/tutorial.xiao");
/// 示例 stdout 的 UTF-8/LF 黄金。
const STDOUT: &str = include_str!("../../../../../tests/fixtures/docs/archive/tutorial.stdout");
/// 带描述符的 Python ZIP 文件输入。
const PYTHON_ZIP: &[u8] = include_bytes!("../../../../../tests/fixtures/docs/archive/python.zip");
/// 文件接口成功后追加的可观察输出。
const FILE_STDOUT: &str = "3\necho.bin\n";

/// 驱动与原生用例独立的临时文件根。
struct Scratch(PathBuf);

impl Scratch {
    /// 排他创建本次运行的临时目录。
    fn new() -> Self {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root =
            std::env::temp_dir().join(format!("xiao-27-archive-{}-{stamp}", std::process::id()));
        fs::create_dir(&root).unwrap();
        Self(root)
    }
}

impl Drop for Scratch {
    /// 回收本用例生成的源、载体和产物。
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// 逐字检查 VM 事件中的标准输出。
fn assert_output(events: &[VmEvent], expected: &str) {
    let actual: String = events
        .iter()
        .filter_map(|event| match event {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(actual, expected);
}

/// 走生产前端和 VM，并检查退出状态与输出。
fn vm(source: &str, capabilities: u64, stdout: &str) {
    let request = DriverRequest::new(FrontendRequest::from_text(source))
        .with_capabilities(capabilities)
        .unwrap();
    let outcome = FrontendVmDriver::new().run(&request);
    assert_eq!(outcome.exit_code().as_process_code(), 0, "{outcome:?}");
    assert!(outcome.report().is_none(), "{outcome:?}");
    assert_output(outcome.as_executed().unwrap().events(), stdout);
}

/// 将宿主测试路径编码成可移植的 Xiao 字面量。
fn literal(path: &Path) -> String {
    serde_json::to_string(&path.to_str().unwrap().replace('\\', "/")).unwrap()
}

/// 由三个调用方宿主路径生成文件接口回归用例。
fn file_source(input: &str, extracted: &str, produced: &str) -> String {
    format!(
        "\nprint(len(archive.list_file(archive_path={input}, format=\"zip\")))\n\
        archive.extract_file(format=\"zip\", archive_path={input}, destination={extracted}, name=\"é.bin\")\n\
        archive.write_file(\"zip\", {{\"echo.bin\" = {extracted}}}, \"deflate\", {produced})\n\
        print(archive.list_file(\"zip\", {produced})[0])\n"
    )
}

#[test]
/// 核对 UseDocs 与夹具，跑双导入内存和文件调用。
fn archive_tutorial_dual_import_and_file_vm() {
    let page = include_str!("../../../../../docs/UseDocs/library/archive.md");
    let fence = "\x60\x60\x60";
    for (language, expected) in [("xiao", SOURCE), ("text", STDOUT)] {
        let prefix = format!("{fence}{language}\n");
        assert_eq!(
            page.split_once(&prefix)
                .unwrap()
                .1
                .split_once(fence)
                .unwrap()
                .0,
            expected
        );
    }
    let scratch = Scratch::new();
    let input = scratch.0.join("reference.zip");
    fs::write(&input, PYTHON_ZIP).unwrap();
    for alias in ["std", "stdlib"] {
        let source = SOURCE.replace("import std.", &format!("import {alias}."));
        vm(&source, CAPABILITY_STDOUT, STDOUT);
        let extracted = scratch.0.join(format!("{alias}.bin"));
        let output = scratch.0.join(format!("{alias}.zip"));
        let file = file_source(&literal(&input), &literal(&extracted), &literal(&output));
        vm(
            &format!("{source}{file}"),
            VM_CAPS,
            &format!("{STDOUT}{FILE_STDOUT}"),
        );
        assert_eq!(fs::read(extracted).unwrap(), [65, 0, 255]);
        assert!(output.is_file());
    }
}

#[test]
/// 检查授权前置、结构化错误和私有原语隔离。
fn archive_vm_rejects_missing_capability_and_catches_archive_error() {
    vm(
        r#"import std.archive as archive
try
    archive.list_file("zip", "absent.zip")
catch failure as Error
    print(error_code(failure))
try
    archive.write_bytes("zip", {"../outside" = [1]}, "store")
catch failure as Error
    print(error_code(failure))
"#,
        CAPABILITY_STDOUT,
        "X06-RUNTIME-026\nARCHIVE_INVALID_PATH\n",
    );
    let error = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(
            "archive_list_bytes(\"zip\", [])\n",
        ))
        .expect_err("private intrinsic");
    assert!(
        error
            .diagnostics()
            .iter()
            .any(|diagnostic| diagnostic.code() == "X02-TYPE-001")
    );
}

#[test]
/// 验证便携缓存、两种删源回放、文件能力和归档依赖预检。
fn archive_carriers_replay_without_source_and_preflight_requirements() {
    let scratch = Scratch::new();
    let source = scratch.0.join("main.xiao");
    let fixture = scratch.0.join("fixture.zip");
    fs::write(&fixture, PYTHON_ZIP).unwrap();
    fs::write(
        &source,
        format!(
            "{SOURCE}\nprint(len(archive.list_file(\"zip\", {})))\n",
            literal(&fixture)
        ),
    )
    .unwrap();
    let mut request = ArchiveBuildRequest::new(&source);
    request.cache_root = Some(scratch.0.join("cache"));
    let first = build_archive(&request, &CancellationToken::new()).unwrap();
    let second = build_archive(&request, &CancellationToken::new()).unwrap();
    assert!(first.modules.iter().all(|module| !module.hit));
    assert!(second.modules.iter().all(|module| module.hit));
    assert_eq!(first.digest, second.digest);
    assert_eq!(second.index.stdlib_modules, ["stdlib.archive"]);
    assert_eq!(second.index.generator_version, Some(35));
    assert_eq!(
        second.index.runtime_abi_min,
        xiao_runtime_abi::ABI_ENCODED_VERSION
    );
    assert_eq!(second.index.required_capabilities, VM_CAPS);
    let payload = fs::read(&second.output).unwrap();
    fs::remove_file(source).unwrap();
    let options = xiao_xar::XarRunOptions {
        capabilities: CAPABILITY_STDOUT,
        ..Default::default()
    };
    assert_eq!(
        run_archive(&payload, options).unwrap_err().code(),
        "X06-RUNTIME-026"
    );
    let options = xiao_xar::XarRunOptions {
        capabilities: VM_CAPS,
        ..Default::default()
    };
    let result = run_archive(&payload, options).unwrap();
    assert!(matches!(result.result, RunResult::Success), "{result:?}");
    assert_output(&result.events, &format!("{STDOUT}3\n"));

    let archive = xiao_xar::decode_xar(&payload).unwrap();
    let entry = archive.read_entry().unwrap();
    let xiaoc = scratch.0.join("main.xiaoc");
    fs::write(&xiaoc, &entry).unwrap();
    let run_xiaoc = || {
        dispatch(ProtocolRequest::RunXiaoc {
            request_id: "archive-xiaoc".to_owned(),
            protocol_version: PROTOCOL_VERSION,
            core_version: CORE_VERSION,
            locale: None,
            path: xiaoc.to_str().unwrap().to_owned(),
            options: RunOptions {
                capabilities: VM_CAPS,
                ..Default::default()
            },
            diagnostics: None,
            debug: false,
        })
    };
    let response = run_xiaoc();
    let ProtocolResponse::Result {
        exit_code: 0,
        events,
        ..
    } = response
    else {
        panic!("独立回放失败：{response:?}");
    };
    let stdout: String = events
        .iter()
        .filter(|event| event.kind == "intrinsic_output")
        .filter_map(|event| event.data.get("text").and_then(serde_json::Value::as_str))
        .collect();
    assert_eq!(stdout, format!("{STDOUT}3\n"));

    let mut file = xiao_bytecode::decode_xiaoc(&entry).unwrap();
    let mut missing = file.metadata.clone();
    missing.dependencies.retain(|dependency| {
        !dependency.starts_with("stdlib.archive:")
            && !dependency.starts_with("archive-dependencies:")
    });
    assert!(matches!(
        xiao_bytecode::encode_xiaoc(&file.program, missing),
        Err(xiao_bytecode::XiaocError::InvalidMetadata(_))
    ));
    let original = xiao_codegen_llvm::archive_dependency_fingerprint();
    let fingerprint = file
        .metadata
        .dependencies
        .iter_mut()
        .find(|dependency| **dependency == original)
        .unwrap();
    *fingerprint = format!("archive-dependencies:sha256={}", "0".repeat(64));
    fs::write(
        &xiaoc,
        xiao_bytecode::encode_xiaoc(&file.program, file.metadata).unwrap(),
    )
    .unwrap();
    assert!(
        matches!(run_xiaoc(), ProtocolResponse::Error { exit_code: 2, error, .. } if error.code == "X11-XIAOC-001")
    );

    // 归档载体缺少能力声明或在正确指纹外混入另一条归档指纹均在启动前拒绝。
    let mut no_capabilities = xiao_bytecode::decode_xiaoc(&entry).unwrap();
    no_capabilities
        .metadata
        .dependencies
        .retain(|dependency| !dependency.starts_with("required_capabilities:"));
    assert!(matches!(
        xiao_bytecode::encode_xiaoc(&no_capabilities.program, no_capabilities.metadata),
        Err(xiao_bytecode::XiaocError::InvalidMetadata(_))
    ));
    let mut duplicate = xiao_bytecode::decode_xiaoc(&entry).unwrap();
    duplicate
        .metadata
        .dependencies
        .push(format!("archive-dependencies:sha256={}", "0".repeat(64)));
    fs::write(
        &xiaoc,
        xiao_bytecode::encode_xiaoc(&duplicate.program, duplicate.metadata).unwrap(),
    )
    .unwrap();
    assert!(matches!(
        run_xiaoc(),
        ProtocolResponse::Error { exit_code: 2, error, .. } if error.code == "X11-XIAOC-001"
    ));
    assert!(!xiao_codegen_llvm::archive_dependencies_match(true, &[]));
    assert!(!xiao_codegen_llvm::archive_dependencies_match(
        false,
        std::slice::from_ref(&original)
    ));
    assert!(xiao_codegen_llvm::archive_dependencies_match(
        true,
        std::slice::from_ref(&original)
    ));
}

#[test]
/// 归档原生元数据要求生成器 35 与 ABI 1.26，缺少文件系统能力则在启动前拒绝。
fn archive_native_metadata_generator_and_abi_gate() {
    use xiao_codegen_llvm::{NATIVE_METADATA_VERSION, NativeMetadata};
    let target = TargetDescription::host();
    let support = NativeRuntimeSupport::default();
    let metadata = NativeMetadata {
        version: NATIVE_METADATA_VERSION,
        runtime_abi_min: xiao_runtime_abi::ABI_ENCODED_VERSION,
        runtime_abi_max: xiao_runtime_abi::ABI_ENCODED_VERSION,
        required_features: 0,
        required_capabilities: CAPABILITY_FILESYSTEM,
        generator_version: 35,
        target: target.triple.clone(),
        pointer_width: 64,
        stdlib: xiao_standard_library::current_standard_library_identity(),
    };
    metadata.validate(&target, &support, 0).unwrap();
    assert_eq!(
        metadata
            .validate_capabilities(CAPABILITY_STDOUT)
            .unwrap_err()
            .code,
        "X06-RUNTIME-026"
    );
    metadata
        .validate_capabilities(CAPABILITY_FILESYSTEM)
        .unwrap();
    let mut old_generator = metadata.clone();
    old_generator.generator_version = 34;
    assert_eq!(
        old_generator
            .validate(&target, &support, 0)
            .unwrap_err()
            .code,
        "X17-XAR-007"
    );
    let mut old_abi = metadata.clone();
    old_abi.runtime_abi_min = xiao_runtime_abi::encoded_abi_version(1, 25);
    old_abi.runtime_abi_max = xiao_runtime_abi::encoded_abi_version(1, 25);
    assert_eq!(
        old_abi.validate(&target, &support, 0).unwrap_err().code,
        "X17-XAR-007"
    );
    // 不带文件系统入口的普通载体仍接受生成器 34 与同一 ABI。
    let mut plain = metadata;
    plain.required_capabilities = 0;
    plain.generator_version = 34;
    plain.validate(&target, &support, 0).unwrap();
    assert!(
        plain
            .validate(
                &target,
                &NativeRuntimeSupport {
                    generator_version: 34,
                    ..support
                },
                0
            )
            .is_ok()
    );
}

#[test]
/// Only a function reached from the entry contributes an archive dependency.
fn archive_carrier_tracks_reachable_static_calls() {
    let scratch = Scratch::new();
    let function = r#"def probe() -> int
    import std.archive as archive
    return len(archive.list_bytes("zip", archive.write_bytes("zip", {"x" = [1]}, "store")))
"#;
    for (file, entry, expected, uses_archive) in [
        ("unused.xiao", "print(19)", "19\n", false),
        ("used.xiao", "print(probe())", "1\n", true),
    ] {
        let input = scratch.0.join(file);
        fs::write(&input, format!("{function}{entry}\n")).unwrap();
        let mut request = ArchiveBuildRequest::new(&input);
        request.cache_root = Some(scratch.0.join("cache"));
        let archive = build_archive(&request, &CancellationToken::new()).unwrap();
        assert_eq!(
            archive
                .index
                .stdlib_modules
                .iter()
                .any(|name| name == "stdlib.archive"),
            uses_archive
        );
        let payload = fs::read(&archive.output).unwrap();
        let result = run_archive(&payload, Default::default()).unwrap();
        assert!(result.result.is_success(), "{result:?}");
        assert_output(&result.events, expected);
        if uses_archive {
            let entry = xiao_xar::decode_xar(&payload)
                .unwrap()
                .read_entry()
                .unwrap();
            let mut entry = xiao_bytecode::decode_xiaoc(&entry).unwrap();
            entry.metadata.dependencies.clear();
            assert!(matches!(
                xiao_bytecode::encode_xiaoc(&entry.program, entry.metadata),
                Err(xiao_bytecode::XiaocError::InvalidMetadata(_))
            ));
        }
    }
}

#[test]
#[ignore = "requires explicit LLVM tools and this worktree's release Runtime"]
/// 链接并运行双导入 O0/O3，核对六个可达静态符号及元数据。
fn archive_native_o0_o3() {
    let required = |key| std::env::var_os(key).expect(key);
    let target = TargetDescription::host();
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let scratch = Scratch::new();
    for alias in ["std", "stdlib"] {
        for level in [0, 3] {
            let case = scratch.0.join(format!("{alias}-o{level}"));
            fs::create_dir(&case).unwrap();
            fs::write(case.join("reference.zip"), PYTHON_ZIP).unwrap();
            let executable = case.join(format!("archive{}", std::env::consts::EXE_SUFFIX));
            let source = SOURCE.replace("import std.", &format!("import {alias}."));
            let file = file_source("\"reference.zip\"", "\"extracted.bin\"", "\"created.zip\"");
            let source = format!("{source}{file}");
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(&source),
                target.clone(),
                tools.clone(),
                &executable,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(VM_CAPS)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            );
            let built = FrontendNativeDriver::new().build(&request).unwrap();
            let composition = &built.native.artifact_runtime;
            assert_eq!(composition.verification, ArtifactVerification::Complete);
            assert!(
                composition
                    .observed_components
                    .iter()
                    .any(|component| component == "archive")
            );
            assert!(composition.unclassified_runtime_symbols.is_empty());
            let symbols = [
                "list_bytes",
                "read_bytes",
                "write_bytes",
                "list_file",
                "extract_file",
                "write_file",
            ];
            for symbol in symbols {
                assert!(
                    composition
                        .runtime_symbols
                        .contains(&format!("xiao_runtime_archive_{symbol}")),
                    "{composition:?}"
                );
            }
            let metadata = built.native.native_metadata.unwrap();
            assert_eq!(metadata.required_capabilities, CAPABILITY_FILESYSTEM);
            assert_eq!(metadata.generator_version, 35);
            let previous = NativeRuntimeSupport {
                generator_version: 34,
                ..Default::default()
            };
            assert_eq!(
                metadata.validate(&target, &previous, 0).unwrap_err().code,
                "X17-XAR-007"
            );
            let run = Command::new(executable)
                .current_dir(&case)
                .output()
                .unwrap();
            assert!(run.status.success(), "{alias} O{level}: {run:?}");
            assert!(run.stderr.is_empty(), "{alias} O{level}: {run:?}");
            assert_eq!(run.stdout, format!("{STDOUT}{FILE_STDOUT}").as_bytes());
            assert_eq!(fs::read(case.join("extracted.bin")).unwrap(), [65, 0, 255]);
            assert!(case.join("created.zip").is_file());
        }
    }
}
