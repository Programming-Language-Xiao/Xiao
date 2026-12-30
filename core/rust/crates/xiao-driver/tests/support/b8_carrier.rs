//! B8-3B 归档和受控原生载体回归，复用 B8-3A 冻结回环对端。

use super::*;
use std::path::PathBuf;
use std::process::Output;
use xiao_codegen_llvm::{
    ArtifactVerification, CodegenOptions, NativeRuntimeSupport, TargetDescription, Toolchain,
};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendNativeDriver, NativeBuildRequest, RunControl,
    build_archive,
};
use xiao_intrinsics::{CAPABILITY_CLOCK as CLOCK, CAPABILITY_CRYPTO as CRYPTO};

/// 当前精确入口的产物目录。
struct Artifacts(PathBuf, bool);

impl Artifacts {
    /// 为显式回执或独立临时测试建立目录。
    fn new(name: &str) -> Self {
        let (path, temporary) = std::env::var_os("XIAO_B8_3B_EVIDENCE").map_or_else(
            || {
                (
                    std::env::temp_dir().join(format!("xiao-b8-3b-{}-{name}", std::process::id())),
                    true,
                )
            },
            |value| (PathBuf::from(value).join(name), false),
        );
        fs::create_dir_all(&path).unwrap();
        Self(path, temporary)
    }
}

impl Drop for Artifacts {
    /// 只清理测试自己的临时目录。
    fn drop(&mut self) {
        if self.1 {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
}

/// 保存已生成产物的实际字节和摘要。
fn identity(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap();
    serde_json::json!({"path": path, "bytes": bytes.len(), "sha256": Digest256::of_bytes(&bytes).as_hex()})
}

/// 保留结构化测试回执。
fn record(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}

/// 沿正式协议打开已物化载体。
fn replay(path: &Path, operation: &str, mask: u64) -> Value {
    let request = serde_json::json!({
        "type": operation, "request_id": "b8-3b-replay", "path": path,
        "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
        "options": RunOptions { capabilities: mask, ..Default::default() },
    });
    serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
}

/// 确认缺位预检的统一错误和零用户事件。
fn denied(value: &Value) {
    assert_eq!(value["exit_code"], 2, "{value}");
    assert_eq!(value["error"]["code"], "X06-RUNTIME-026", "{value}");
    assert!(value["events"].as_array().is_none_or(Vec::is_empty));
}

#[test]
/// 双导入、冻结符号、能力闭包、原生元数据和删源归档回放。
fn b8_3b_carriers() {
    let root = Artifacts::new("carriers");
    for alias in ["std", "stdlib"] {
        for (name, body, mask) in [
            ("pure", "c = http.client_open()\n", 0),
            (
                "plain",
                "c = http.client_open()\nhttp.client_close(c)\n",
                NET,
            ),
            (
                "tls",
                "c = http.client_open()\ntry\n    http.request_tls(c, \"GET\", \"\", [], [], 1)\ncatch e as Error\n    print(error_code(e))\nfinally\n    http.client_close(c)\n",
                NET | CLOCK | CRYPTO | STDOUT,
            ),
        ] {
            let directory = root.0.join(format!("{alias}-{name}"));
            fs::create_dir_all(&directory).unwrap();
            let path = directory.join("main.xiao");
            // TLS 使用空 URL，只执行能力和本地参数校验。
            let source = format!("import {alias}.http as http\n{body}");
            fs::write(&path, &source).unwrap();
            let mut request = ArchiveBuildRequest::new(&path);
            request.cache_root = Some(directory.join("cache"));
            let cancellation = CancellationToken::new();
            let cold = build_archive(&request, &cancellation).unwrap();
            let hot = build_archive(&request, &cancellation).unwrap();
            assert_eq!(cold.digest, hot.digest);
            assert!(cold.modules.iter().all(|module| !module.hit));
            assert!(hot.modules.iter().all(|module| module.hit));
            assert_eq!(hot.index.required_capabilities, mask);
            assert_eq!(hot.index.stdlib_modules, ["stdlib.http"]);
            let archive = xiao_xar::decode_xar(&fs::read(&hot.output).unwrap()).unwrap();
            let entry = hot
                .index
                .entries
                .iter()
                .find(|entry| entry.logical_path == hot.index.entry)
                .unwrap();
            let bytes = archive
                .read_object(entry.object_kind, entry.digest)
                .unwrap();
            let file = xiao_bytecode::decode_xiaoc(&bytes).unwrap();
            assert_eq!(file.metadata.required_capabilities().unwrap(), Some(mask));
            let mut incomplete = file.metadata.clone();
            incomplete
                .dependencies
                .retain(|item| !item.starts_with("required_capabilities:"));
            assert!(xiao_bytecode::encode_xiaoc(&file.program, incomplete).is_err());
            let bytecode = directory.join("entry.xiaoc");
            let object = xiao_xar::XarObject::from_bytes(entry.object_kind, bytes.clone());
            let mut wrong = hot.index.clone();
            wrong.required_capabilities ^= NET;
            assert!(xiao_xar::encode_xar(&wrong, &[object]).is_err());
            fs::write(&bytecode, bytes).unwrap();
            fs::remove_file(&path).unwrap();
            for (path, op) in [(&bytecode, "run_xiaoc"), (&hot.output, "run_archive")] {
                for bit in [NET, CLOCK, CRYPTO]
                    .into_iter()
                    .filter(|bit| mask & bit != 0)
                {
                    denied(&replay(path, op, mask & !bit));
                }
                let result = replay(path, op, mask);
                assert_eq!(result["exit_code"], 0, "{result}");
            }

            let target = TargetDescription::host();
            let frontend = FrontendCompiler::new()
                .compile(&FrontendRequest::from_text(source))
                .unwrap();
            let module = xiao_codegen_llvm::lower_program(
                frontend.ir(),
                &CodegenOptions::for_target(target.clone())
                    .with_capabilities(mask)
                    .unwrap(),
            )
            .unwrap();
            assert!(module.runtime_components.iter().any(|c| c == "http"));
            assert!(module.text.contains("@xiao_runtime_http_client_open(ptr"));
            assert!(module.text.contains("i32 8, label %http.error"));
            let native_mask = mask & (NET | CLOCK | CRYPTO);
            for bit in [NET, CLOCK, CRYPTO]
                .into_iter()
                .filter(|bit| mask & bit != 0)
            {
                let error = xiao_codegen_llvm::lower_program(
                    frontend.ir(),
                    &CodegenOptions::for_target(target.clone())
                        .with_capabilities(mask & !bit)
                        .unwrap(),
                )
                .unwrap_err();
                assert!(error.to_string().contains("X06-RUNTIME-026"));
            }
            record(
                &directory.join("archive.json"),
                &serde_json::json!({
                    "mask": mask, "native_mask": native_mask, "xiaoc": identity(&bytecode),
                    "xar": identity(&hot.output), "cold_hot": true
                }),
            );
            println!("B8-3B {alias} {name} archive={mask:#x} native={native_mask:#x} replay=0");
        }
    }
}

/// 加载明确指定的 Runtime 和本机 LLVM 工具。
fn toolchain(runtime: &Path) -> Toolchain {
    let path = |name| PathBuf::from(std::env::var_os(name).expect(name));
    let target = TargetDescription::host();
    assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
    Toolchain::new(path("XIAO_CLANG"))
        .with_llvm_as(path("XIAO_LLVM_AS"))
        .with_llc(path("XIAO_LLC"))
        .with_runtime_library(runtime)
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap()
}

/// 以实际前端构建核对组件选择，包含能力位为零的 HTTP 操作。
fn verify_archive_selection(root: &Path, target: &TargetDescription, product: &Toolchain) {
    let absent = root.join("missing-http-archive");
    assert!(!absent.exists());
    let core_only = product.clone().with_runtime_http_library(absent);
    let driver = FrontendNativeDriver::new();
    for (id, source, needs_http) in [
        (
            "core",
            "value = \" = call i32 @xiao_runtime_http_client_open\"\n",
            false,
        ),
        (
            "unused-http",
            "import std.http as http\ndef unused()\n    c = http.client_open()\nvalue = \"core\"\n",
            false,
        ),
        (
            "local-http",
            "import std.http as http\nc = http.client_open()\n",
            true,
        ),
    ] {
        let output = root.join(format!("{id}{}", std::env::consts::EXE_SUFFIX));
        let request = NativeBuildRequest::new(
            FrontendRequest::from_text(source),
            target.clone(),
            core_only.clone(),
            &output,
        );
        if needs_http {
            let error = driver.build(&request).unwrap_err();
            assert!(
                error.to_string().contains("缺少 HTTP Runtime 静态库"),
                "{error}"
            );
            assert!(!output.exists());
        }
        let request = NativeBuildRequest::new(
            FrontendRequest::from_text(source),
            target.clone(),
            if needs_http {
                product.clone()
            } else {
                core_only.clone()
            },
            &output,
        );
        let artifact = driver.build(&request).unwrap().native;
        assert_eq!(
            artifact
                .artifact_runtime
                .declared_components
                .iter()
                .any(|name| name == "http"),
            needs_http,
        );
        assert_eq!(
            artifact
                .artifact_runtime
                .runtime_symbols
                .iter()
                .any(|symbol| symbol.starts_with("xiao_runtime_http_")),
            needs_http,
        );
        if !needs_http {
            assert!(!artifact.artifact_runtime.dependencies.iter().any(|dep| {
                dep.eq_ignore_ascii_case("WS2_32.dll") || dep.eq_ignore_ascii_case("IPHLPAPI.dll")
            }));
        } else {
            assert_eq!(
                artifact
                    .native_metadata
                    .as_ref()
                    .unwrap()
                    .required_capabilities,
                0
            );
        }
        record(
            &root.join(format!("{id}.json")),
            &serde_json::json!({
                "binary": identity(&output), "components": artifact.artifact_runtime.declared_components,
                "symbols": artifact.artifact_runtime.runtime_symbols, "dependencies": artifact.artifact_runtime.dependencies,
                "verification": artifact.artifact_runtime.verification.as_str()
            }),
        );
    }
}

/// 在产品程序调用同一实际回环对端时读取固定黄金输出。
fn run_native(id: &str, mut command: Command, directory: &Path) -> Output {
    if id == "server" {
        let port_file = directory.join("port.txt");
        command.env("XIAO_B8_TEST_LISTEN_PORT_FILE", &port_file);
        let child = command.spawn().unwrap();
        let until = Instant::now() + WAIT;
        let port = loop {
            if let Ok(port) = fs::read_to_string(&port_file)
                && let Ok(port) = port.parse::<u16>()
            {
                break port;
            }
            assert!(Instant::now() < until, "监听端口确认超时");
            thread::sleep(Duration::from_millis(5));
        };
        let mut stream =
            TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), WAIT).unwrap();
        stream.set_read_timeout(Some(WAIT)).unwrap();
        stream.write_all(GET).unwrap();
        let mut response = Vec::new();
        stream.read_to_end(&mut response).unwrap();
        assert!(response.starts_with(b"HTTP/1.1 200 OK\r\n"));
        assert!(response.ends_with(b"\r\n\r\nok"));
        return child.wait_with_output().unwrap();
    }
    let tls = id == "client-tls";
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let host = if tls {
        "https://server.xiao.test"
    } else {
        "http://127.0.0.1"
    };
    command.arg(format!("{host}:{port}/hello"));
    if tls {
        command.env("XIAO_B8_TEST_LOOPBACK_TLS", "1");
    }
    thread::scope(|scope| {
        let peer = scope.spawn(move || {
            let mut stream = peer_accept(&listener);
            let request = if tls {
                serve_tls(stream, TLS_RESPONSE).unwrap()
            } else {
                let request = read_head(&stream);
                stream.write_all(RESPONSE).unwrap();
                request
            };
            assert!(request.starts_with(b"GET /hello HTTP/1.1\r\n"));
        });
        let output = command.output().unwrap();
        assert!(
            output.status.success(),
            "原生执行失败，stderr={}",
            String::from_utf8_lossy(&output.stderr)
        );
        peer.join().unwrap();
        output
    })
}

#[test]
#[ignore = "需要本机 LLVM、发布 Runtime 和隔离测试 Runtime"]
/// 冻结三例的双导入和 O0/O3 原生黄金、本机映像及 COFF map。
fn b8_3b_native_tutorials() {
    let artifacts = Artifacts::new("tutorials");
    let manifest = frozen("tutorials/fixtures.json");
    let target = TargetDescription::host();
    let core = PathBuf::from(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap());
    let fixture_http = PathBuf::from(std::env::var_os("XIAO_B8_FIXTURE_LIBRARY").unwrap());
    let fixture_core = fixture_http
        .parent()
        .and_then(Path::parent)
        .unwrap()
        .join(core.file_name().unwrap());
    let http = core
        .with_file_name("http")
        .join(fixture_http.file_name().unwrap());
    let product = toolchain(&core);
    let fixture_runtime = toolchain(&fixture_core).with_runtime_http_library(&fixture_http);
    verify_archive_selection(&artifacts.0, &target, &product);
    for row in manifest["examples"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let directory = root().join("tests/fixtures/docs/http");
        let source = fixture(&directory.join(format!("{id}.xiao.txt")));
        let golden = fixture(&directory.join(format!("{id}.stdout")));
        let mask = row["capabilities"].as_u64().unwrap();
        let required = mask & (NET | CLOCK | CRYPTO);
        for alias in ["std", "stdlib"] {
            let source = if alias == "std" {
                source.clone()
            } else {
                source
                    .replace("import std.", "import stdlib.")
                    .replace("from std.", "from stdlib.")
            };
            assert_digest(source.as_bytes(), &row[format!("source_{alias}_sha256")]);
            assert_digest(golden.as_bytes(), &row["expected_stdout_sha256"]);
            for level in [0, 3] {
                let directory = artifacts.0.join(format!("{id}-{alias}-o{level}"));
                fs::create_dir_all(&directory).unwrap();
                let executable = directory.join(format!("program{}", std::env::consts::EXE_SUFFIX));
                let llvm = directory.join("program.ll");
                fs::write(directory.join("program.xiao"), &source).unwrap();
                let build = |tools: Toolchain, output: &Path| {
                    NativeBuildRequest::new(
                        FrontendRequest::from_text(&source),
                        target.clone(),
                        tools,
                        output,
                    )
                    .with_codegen_options(
                        CodegenOptions::for_target(target.clone())
                            .with_capabilities(mask)
                            .unwrap()
                            .with_optimization_level(level)
                            .unwrap(),
                    )
                    .with_llvm_ir_output(&llvm)
                };
                let driver = FrontendNativeDriver::new();
                let request = build(product.clone(), &executable);
                for bit in [NET, CLOCK, CRYPTO]
                    .into_iter()
                    .filter(|bit| mask & bit != 0)
                {
                    let result = driver
                        .run_application_with_control(
                            &request,
                            &RunOptions {
                                capabilities: mask & !bit,
                                ..Default::default()
                            },
                            [] as [&str; 0],
                            &RunControl::new().with_timeout(WAIT),
                        )
                        .unwrap();
                    assert_eq!(result.status, Some(2));
                    assert!(result.stdout.is_empty());
                    assert!(result.stderr.starts_with("X06-RUNTIME-026"));
                    assert!(!executable.exists());
                }
                let result = driver.build(&request).unwrap();
                let native = &result.native;
                assert_eq!(
                    native.artifact_runtime.verification,
                    ArtifactVerification::Complete
                );
                assert_eq!(
                    native.artifact_runtime.declared_components,
                    native.artifact_runtime.observed_components
                );
                assert!(
                    native
                        .artifact_runtime
                        .unclassified_runtime_symbols
                        .is_empty()
                );
                assert!(
                    native
                        .artifact_runtime
                        .declared_components
                        .iter()
                        .any(|c| c == "http")
                );
                assert!(
                    native
                        .artifact_runtime
                        .runtime_symbols
                        .iter()
                        .any(|s| s.starts_with("xiao_runtime_http_"))
                );
                if cfg!(windows) {
                    for dll in ["WS2_32.dll", "IPHLPAPI.dll"] {
                        assert!(
                            native
                                .artifact_runtime
                                .dependencies
                                .iter()
                                .any(|dep| dep.eq_ignore_ascii_case(dll)),
                            "{dll}"
                        );
                    }
                }
                let metadata = native.native_metadata.as_ref().unwrap();
                assert_eq!(metadata.required_capabilities, required);
                assert_eq!(
                    metadata.runtime_abi_min,
                    xiao_runtime_abi::ABI_ENCODED_VERSION
                );
                let old = NativeRuntimeSupport {
                    runtime_abi: 65_560,
                    generator_version: 32,
                    ..Default::default()
                };
                assert_eq!(
                    metadata.validate(&target, &old, 0).unwrap_err().code,
                    "X17-XAR-007"
                );
                let binding = native
                    .artifact_runtime
                    .coff_link_identity
                    .as_ref()
                    .map(|binding| {
                        assert_eq!(identity(&executable)["sha256"], binding.artifact_sha256);
                        assert_eq!(identity(&binding.map_path)["sha256"], binding.map_sha256);
                        identity(&binding.map_path)
                    });
                if cfg!(windows) {
                    assert!(binding.is_some());
                }
                record(
                    &directory.join("artifact.json"),
                    &serde_json::json!({
                        "binary": identity(&executable), "llvm": identity(&llvm), "map": binding,
                        "metadata": metadata, "components": native.artifact_runtime.declared_components,
                        "symbols": native.artifact_runtime.runtime_symbols, "dependencies": native.artifact_runtime.dependencies,
                        "verification": native.artifact_runtime.verification.as_str(),
                        "runtime": identity(&core), "runtime_http": identity(&http)
                    }),
                );
                let executable = if id == "client" {
                    executable
                } else {
                    let path = directory.join(format!("fixture{}", std::env::consts::EXE_SUFFIX));
                    let fixture_request = build(fixture_runtime.clone(), &path);
                    let result = driver.build(&fixture_request).unwrap();
                    assert_eq!(
                        result.native.artifact_runtime.verification,
                        ArtifactVerification::Complete
                    );
                    let map = if let Some(binding) =
                        result.native.artifact_runtime.coff_link_identity.as_ref()
                    {
                        assert_eq!(identity(&path)["sha256"], binding.artifact_sha256);
                        assert_eq!(identity(&binding.map_path)["sha256"], binding.map_sha256);
                        Some(identity(&binding.map_path))
                    } else {
                        None
                    };
                    record(
                        &directory.join("fixture-artifact.json"),
                        &serde_json::json!({
                            "binary": identity(&path), "map": map,
                            "runtime": identity(&fixture_core), "runtime_http": identity(&fixture_http)
                        }),
                    );
                    path
                };
                let mut command = Command::new(&executable);
                command
                    .current_dir(&directory)
                    .env_clear()
                    .stdout(std::process::Stdio::piped())
                    .stderr(std::process::Stdio::piped());
                if let Some(root) = std::env::var_os("SystemRoot") {
                    command.env("SystemRoot", root);
                }
                let output = run_native(id, command, &directory);
                assert_eq!(output.status.code(), Some(0));
                assert!(output.stderr.is_empty());
                assert_eq!(output.stdout, golden.as_bytes());
                fs::write(directory.join("stdout.bin"), &output.stdout).unwrap();
                fs::write(directory.join("stderr.bin"), &output.stderr).unwrap();
                record(
                    &directory.join("run.json"),
                    &serde_json::json!({
                        "binary": identity(&executable), "exit":0, "stdout": identity(&directory.join("stdout.bin")),
                        "stderr": identity(&directory.join("stderr.bin"))
                    }),
                );
                println!(
                    "B8-3B {id} {alias} O{level} exit=0 stdout={} stderr=0",
                    output.stdout.len()
                );
            }
        }
    }
}
