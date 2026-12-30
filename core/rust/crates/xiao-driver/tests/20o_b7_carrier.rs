//! B7 归档、原生元数据和受控产品预检。

use std::{
    fs,
    path::{Path, PathBuf},
    time::Duration,
};

use xiao_bytecode::{decode_xiaoc, lower_program, verify_production};
use xiao_codegen_llvm::{CodegenOptions, NativeRuntimeSupport, TargetDescription, Toolchain};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, FrontendCompiler, FrontendNativeDriver,
    FrontendRequest, NativeBuildRequest, PROTOCOL_VERSION, RunControl, RunOptions, build_archive,
    dispatch,
};
use xiao_intrinsics::{
    CAPABILITY_CLOCK as CLOCK, CAPABILITY_CRYPTO as CRYPTO, CAPABILITY_STDOUT as STDOUT,
};
use xiao_xar::decode_xar;

/// 各入口只清理自己生成的临时材料，回执环境下保留产物。
struct Output(PathBuf, bool);

impl Output {
    /// 为当前精确入口建立独立源码及产物目录。
    fn new(name: &str) -> Self {
        let (base, temporary) = std::env::var_os("XIAO_B7_CARRIER_EVIDENCE").map_or_else(
            || {
                (
                    std::env::temp_dir().join(format!("xiao-b7b-{}-{name}", std::process::id())),
                    true,
                )
            },
            |value| (PathBuf::from(value).join(name), false),
        );
        fs::create_dir_all(&base).unwrap();
        Self(base, temporary)
    }
}

impl Drop for Output {
    /// 只清理当前精确入口的临时目录。
    fn drop(&mut self) {
        if self.1 {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

/// 从产品协议读取载体，使用实际的官方标准库加载器。
fn replay(path: &Path, operation: &str, capabilities: u64) -> serde_json::Value {
    let request = serde_json::json!({
        "type": operation, "request_id": "b7b-replay", "path": path,
        "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
        "options": RunOptions { capabilities, ..Default::default() },
    });
    serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
}

#[test]
/// 可达闭包按函数声明能力，双导入的归档无源可重放、缺能力时零用户事件。
fn b7b_archive_required_capabilities() {
    let root = Output::new("archive");
    for (module, expression, mask) in [
        ("hash", "print(api.hex_digest(\"sha256\", []))", STDOUT),
        (
            "hmac",
            "secret = entropy.read(32)\nprint(len(api.sign(\"sha256\", secret, [])))\nentropy.destroy(secret)",
            STDOUT | CRYPTO,
        ),
        (
            "csprng",
            "secret = api.read(32)\nprint(api.size(secret))\napi.destroy(secret)",
            STDOUT | CRYPTO,
        ),
        (
            "aead",
            "key = api.new_key(\"auto\")\nprint(len(api.seal(key, [], [])))\napi.destroy(key)",
            STDOUT | CRYPTO,
        ),
        (
            "tls",
            "session = api.client(\"example.com\", \"\", 5000)\nprint(api.state(session))\napi.destroy(session)",
            STDOUT | CLOCK | CRYPTO,
        ),
    ] {
        for alias in ["std", "stdlib"] {
            let dir = root.0.join(format!("{module}-{alias}"));
            fs::create_dir_all(&dir).unwrap();
            let source = dir.join("main.xiao");
            let extra = if module == "hmac" {
                format!("import {alias}.csprng as entropy\n")
            } else {
                String::new()
            };
            fs::write(
                &source,
                format!("import {alias}.{module} as api\n{extra}{expression}\n"),
            )
            .unwrap();
            let mut request = ArchiveBuildRequest::new(&source);
            request.cache_root = Some(dir.join("cache"));
            let cancel = CancellationToken::new();
            let cold = build_archive(&request, &cancel).unwrap();
            let hot = build_archive(&request, &cancel).unwrap();
            assert!(cold.modules.iter().all(|entry| !entry.hit));
            assert!(hot.modules.iter().all(|entry| entry.hit));
            assert_eq!(cold.digest, hot.digest);
            assert_eq!(hot.index.required_capabilities, mask, "{module} {alias}");
            let mut expected = vec![format!("stdlib.{module}")];
            if module == "hmac" {
                expected.insert(0, "stdlib.csprng".to_owned());
            }
            assert_eq!(hot.index.stdlib_modules, expected);
            fs::remove_file(&source).unwrap();

            let bytes = fs::read(&hot.output).unwrap();
            let archive = decode_xar(&bytes).unwrap();
            let entry = archive.read_entry().unwrap();
            let bytecode = dir.join("entry.xiaoc");
            fs::write(&bytecode, &entry).unwrap();
            let object = decode_xiaoc(&entry).unwrap();
            assert!(
                object
                    .metadata
                    .dependencies
                    .iter()
                    .any(|name| name.starts_with(&format!("stdlib.{module}:sha256=")))
            );
            for bit in [CLOCK, CRYPTO].into_iter().filter(|&bit| mask & bit != 0) {
                let rejected = replay(&hot.output, "run_archive", mask & !bit);
                assert_eq!(rejected["exit_code"], 2, "{rejected}");
                assert_eq!(rejected["error"]["code"], "X06-RUNTIME-026", "{rejected}");
                assert!(rejected["events"].as_array().is_none_or(Vec::is_empty));
                fs::write(
                    dir.join(format!("missing-{bit}.json")),
                    serde_json::to_vec_pretty(&rejected).unwrap(),
                )
                .unwrap();
            }
            for (path, operation) in [(&bytecode, "run_xiaoc"), (&hot.output, "run_archive")] {
                let outcome = replay(path, operation, mask);
                assert_eq!(outcome["exit_code"], 0, "{module} {alias}: {outcome}");
                fs::write(
                    dir.join(format!("{operation}.json")),
                    serde_json::to_vec_pretty(&outcome).unwrap(),
                )
                .unwrap();
            }
            println!(
                "{module} {alias} cache=cold/hot caps={mask:#x} sha256={}",
                hot.digest.as_hex()
            );
        }
    }
}

#[test]
/// 检查三种句柄经静态函数传递，LLVM 借读调用和经过验证的 TAC 使用同一签名。
fn b7b_types_ir_tac_native() {
    let source = "import std.csprng as entropy\nimport stdlib.aead as aead\nimport std.tls as tls\n\
        def secret_identity(Secret value) -> Secret\n    return value\n\
        def key_identity(AeadKey value) -> AeadKey\n    return value\n\
        def session_identity(TlsSession value) -> TlsSession\n    return value\n\
        secret = secret_identity(entropy.read(count=32))\n\
        key = key_identity(aead.new_key(mode=\"auto\"))\n\
        session = session_identity(tls.client(timeout_ms=5000, server_name=\"example.com\", alpn=\"\"))\n\
        entropy.destroy(secret)\naead.destroy(key)\ntls.destroy(session)\n";
    let frontend = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap();
    let tac = lower_program(frontend.ir());
    verify_production(frontend.ir(), &tac).unwrap();
    assert_eq!(
        [
            xiao_runtime_abi::XiaoValueTag::Secret.raw(),
            xiao_runtime_abi::XiaoValueTag::AeadKey.raw(),
            xiao_runtime_abi::XiaoValueTag::TlsSession.raw()
        ],
        [24, 25, 26]
    );
    let target = TargetDescription::host();
    let llvm = xiao_codegen_llvm::lower_program(
        frontend.ir(),
        &CodegenOptions::for_target(target)
            .with_capabilities(CLOCK | CRYPTO)
            .unwrap(),
    )
    .unwrap();
    for symbol in [
        "csprng_read",
        "aead_new_key",
        "tls_client",
        "csprng_destroy",
        "aead_destroy",
        "tls_destroy",
    ] {
        assert!(
            llvm.text
                .contains(&format!("call i32 @xiao_runtime_{symbol}("))
        );
    }
    let rejected = xiao_codegen_llvm::lower_program(
        frontend.ir(),
        &CodegenOptions::for_target(TargetDescription::windows_aarch64())
            .with_capabilities(CLOCK | CRYPTO)
            .unwrap(),
    )
    .unwrap_err();
    assert!(
        rejected
            .to_string()
            .starts_with("CRYPTO_UNSUPPORTED_PLATFORM")
    );
}

#[test]
/// 验证产品入口的能力/目标预检、原生实际执行和 ABI 区间。
#[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
fn b7b_native_product_preflight_and_metadata() {
    let root = Output::new("native");
    let target = TargetDescription::host();
    assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
    let required = |key: &str| PathBuf::from(std::env::var_os(key).expect(key));
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let path = root.0.join("b7.xiao");
    let source = "import std.tls as tls\nprint(\"before\")\nsession = tls.client(\"example.com\", \"\", 5000)\nprint(tls.state(session))\ntls.destroy(session)\n";
    fs::write(&path, source).unwrap();
    let executable = path.with_extension(if cfg!(windows) { "exe" } else { "native" });
    let driver = FrontendNativeDriver::new();
    let request = NativeBuildRequest::new(
        FrontendRequest::from_text(source),
        target.clone(),
        tools,
        &executable,
    )
    .with_llvm_ir_output(path.with_extension("ll"));
    let run = |capabilities| {
        driver
            .run_application_with_control(
                &request,
                &RunOptions {
                    capabilities,
                    ..RunOptions::default()
                },
                [] as [&str; 0],
                &RunControl::new().with_timeout(Duration::from_secs(60)),
            )
            .unwrap()
    };
    for (granted, missing) in [
        (STDOUT, "clock"),
        (STDOUT | CRYPTO, "clock"),
        (STDOUT | CLOCK, "crypto"),
    ] {
        let result = run(granted);
        assert_eq!(result.status, Some(2));
        assert!(result.stdout.is_empty());
        assert!(result.stderr.starts_with("X06-RUNTIME-026"));
        assert!(result.stderr.contains(missing));
        assert!(!Path::new(&executable).exists());
        println!("missing={missing} exit=2 events=0");
    }
    let result = run(STDOUT | CLOCK | CRYPTO);
    assert_eq!(result.status, Some(0), "{result:?}");
    assert_eq!(result.stdout, "before\nhandshaking\n");
    assert!(result.stderr.is_empty());
    let metadata = xiao_codegen_llvm::read_native_metadata(&executable, &target)
        .unwrap()
        .unwrap();
    assert_eq!(metadata.required_capabilities, CLOCK | CRYPTO);
    let current_abi = xiao_runtime_abi::ABI_ENCODED_VERSION;
    assert_eq!(
        (metadata.runtime_abi_min, metadata.runtime_abi_max),
        (current_abi, current_abi)
    );
    for runtime_abi in [current_abi - 1, current_abi + 1] {
        let old = NativeRuntimeSupport {
            runtime_abi,
            generator_version: xiao_codegen_llvm::CODEGEN_VERSION,
            ..Default::default()
        };
        assert_eq!(
            metadata.validate(&target, &old, 0).unwrap_err().code,
            "X17-XAR-007"
        );
    }
    metadata
        .validate(&target, &NativeRuntimeSupport::default(), 0)
        .unwrap();
    println!("native metadata={metadata:?}");
}
