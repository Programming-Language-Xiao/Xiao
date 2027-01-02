//! WebSocket v1 双导入、黄金输出、能力和本地令牌边界。

#![cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]

use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::process::{Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use base64::{Engine, engine::general_purpose::STANDARD};
use ring::digest::{SHA1_FOR_LEGACY_USE_ONLY, digest};
use serde_json::Value;
use xiao_driver::protocol::RunArguments;
use xiao_driver::{
    CORE_VERSION, PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunOptions, SourceIdentity,
    dispatch,
};
use xiao_intrinsics::{
    CAPABILITY_CLOCK, CAPABILITY_PROCESS, CAPABILITY_STDOUT, HttpOperation, IntrinsicId, VmBinding,
    active_by_id,
};
use xiao_runtime::{RuntimeValue, VmTransferValue};
use xiao_runtime_http::b8_evidence::with_loopback;
use xiao_runtime_http::{Failure, HttpContext};

const CLIENT: &str = include_str!("../../../../../tests/fixtures/docs/websocket/client.xiao.txt");
const GOLDEN: &str = include_str!("../../../../../tests/fixtures/docs/websocket/client.stdout");
const WS: u64 = 0x108;
const CLIENT_CAPABILITIES: u64 = WS | CAPABILITY_PROCESS | CAPABILITY_STDOUT;
const WAIT: Duration = Duration::from_secs(8);

fn run(source: &str, capabilities: u64, url: Option<String>) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: "websocket".into(),
        protocol_version: PROTOCOL_VERSION,
        core_version: CORE_VERSION,
        language_version: "0.1.0".into(),
        runtime_version: "0.1.0".into(),
        locale: None,
        target: ProtocolTarget::host(),
        optimization: Default::default(),
        source: SourceIdentity {
            module: "main".into(),
            path: None,
            text: source.into(),
        },
        options: RunOptions {
            capabilities,
            arguments: url.map(|url| RunArguments {
                program_name: "websocket".into(),
                argv: vec![url],
            }),
            ..RunOptions::default()
        },
    }))
    .unwrap()
}

/// 在总时限内接受一次回环连接，并为后续夹具读写设置时限。
fn accept(listener: TcpListener) -> TcpStream {
    let end = Instant::now() + WAIT;
    let stream = loop {
        match listener.accept() {
            Ok((stream, addr)) if addr.ip().is_loopback() => break stream,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock && Instant::now() < end => {
                thread::sleep(Duration::from_millis(2))
            }
            _ => panic!("未收到回环连接"),
        }
    };
    stream.set_nonblocking(false).unwrap();
    stream.set_read_timeout(Some(WAIT)).unwrap();
    stream.set_write_timeout(Some(WAIT)).unwrap();
    stream
}

/// 读取夹具所验证的客户端 Upgrade 请求头。
fn request_head(stream: &TcpStream) -> String {
    let mut reader = BufReader::new(stream);
    let mut head = String::new();
    while !head.ends_with("\r\n\r\n") {
        assert!(head.len() < 16384 && reader.read_line(&mut head).unwrap() > 0);
    }
    head
}

/// 从回环请求提取握手挑战供对端计算和脱敏断言。
fn request_key(head: &str) -> &str {
    head.lines()
        .find_map(|s| s.strip_prefix("Sec-WebSocket-Key: "))
        .unwrap()
}

/// 计算手写对端的 RFC 6455 Accept 字段。
fn challenge(key: &str) -> String {
    let input = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    STANDARD.encode(digest(&SHA1_FOR_LEGACY_USE_ONLY, input.as_bytes()))
}

fn peer(mut stream: TcpStream, echo: bool) {
    let head = request_head(&stream);
    assert!(head.starts_with("GET /echo HTTP/1.1\r\n"));
    let accept = challenge(request_key(&head));
    write!(stream, "HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: {accept}\r\n\r\n").unwrap();
    if !echo {
        assert_eq!(stream.read(&mut [0]).unwrap(), 0);
        return;
    }
    for (op, payload) in [
        (1, &b"hello"[..]),
        (2, &[0, 255]),
        (9, &[42]),
        (8, &[3, 232]),
    ] {
        let mut header = [0; 6];
        stream.read_exact(&mut header).unwrap();
        assert_eq!(&header[..2], &[0x80 | op, 0x80 | payload.len() as u8]);
        let mut body = vec![0; payload.len()];
        stream.read_exact(&mut body).unwrap();
        for (i, byte) in body.iter_mut().enumerate() {
            *byte ^= header[2 + i % 4];
        }
        assert_eq!(body, payload);
        let reply = if op == 9 { 10 } else { op };
        stream.write_all(&[0x80 | reply, body.len() as u8]).unwrap();
        stream.write_all(&body).unwrap();
    }
}

fn loopback(echo: bool, test: impl FnOnce(String)) {
    with_peer(move |stream| peer(stream, echo), test);
}

/// 用测试线程隔离手写对端，并回收连接及对端观察结果。
fn with_peer<T: Send>(peer: impl FnOnce(TcpStream) -> T + Send, test: impl FnOnce(String)) -> T {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("ws://{}/echo", listener.local_addr().unwrap());
    thread::scope(|scope| {
        let peer = scope.spawn(move || peer(accept(listener)));
        test(url);
        peer.join().unwrap()
    })
}

/// 独立 TLS 实现的限时对端。只在标记为 ignored 的专用门禁运行。
fn with_openssl_peer(test: impl FnOnce(String)) {
    let python = std::env::var_os("XIAO_WEBSOCKET_PYTHON")
        .unwrap_or_else(|| if cfg!(windows) { "python" } else { "python3" }.into());
    let mut peer = Command::new(python)
        .args(["-I", "-B"])
        .arg(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../tools/gates/websocket/tls-peer.py"
        ))
        .stdout(Stdio::piped())
        .spawn()
        .expect("启动 Python/OpenSSL 回环对端");
    let mut output = BufReader::new(peer.stdout.take().unwrap());
    let mut port = String::new();
    output.read_line(&mut port).unwrap();
    let port: u16 = port.trim().parse().expect("WSS 对端监听端口");
    test(format!("wss://server.xiao.test:{port}/echo"));
    assert!(
        peer.wait().unwrap().success(),
        "WSS 对端握手、回显或关闭失败"
    );
    let mut report = String::new();
    output.read_to_string(&mut report).unwrap();
    print!("{report}");
}

/// 按传输所需能力运行教程，并核对黄金输出和模块身份。
fn assert_vm_golden(alias: &str, url: String, tls: bool) {
    let source = CLIENT.replace("std.websocket", &format!("{alias}.websocket"));
    let mask = CLIENT_CAPABILITIES | if tls { CAPABILITY_CLOCK } else { 0 };
    let result = with_loopback(tls, |_| {}, || run(&source, mask, Some(url)));
    assert_eq!(result["exit_code"], 0, "{result}");
    let events = result["events"].as_array().unwrap();
    let actual: String = events
        .iter()
        .filter(|e| e["kind"] == "intrinsic_output")
        .map(|e| e["data"]["text"].as_str().unwrap())
        .collect();
    assert_eq!(actual, GOLDEN.replace("\r\n", "\n"));
    assert_eq!(
        events
            .iter()
            .filter(|e| e["kind"] == "module_loaded" && e["data"]["module"] == "stdlib.websocket")
            .count(),
        1
    );
}

#[test]
fn websocket_vm_golden() {
    let tutorial =
        include_str!("../../../../../docs/UseDocs/library/websocket.md").replace("\r\n", "\n");
    for (language, expected) in [("xiao", CLIENT), ("text", GOLDEN)] {
        let (_, block) = tutorial.split_once(&format!("```{language}\n")).unwrap();
        assert_eq!(
            block.split_once("```").unwrap().0,
            expected.replace("\r\n", "\n")
        );
    }
    for alias in ["std", "stdlib"] {
        loopback(true, |url| assert_vm_golden(alias, url, false));
    }
}

/// 用独立 TLS 对端执行两种导入。
#[test]
#[ignore = "需要支持 TLS 1.3 的 Python/OpenSSL 对端"]
fn websocket_wss_openssl_vm_golden() {
    for alias in ["std", "stdlib"] {
        with_openssl_peer(|url| assert_vm_golden(alias, url, true));
    }
}

#[test]
#[ignore = "需要本机 LLVM 和门禁生成的 Runtime 归档"]
fn websocket_native_golden() {
    native_golden(false);
}

/// 在隔离 TLS 夹具归档上运行原生 WSS 黄金。
#[test]
#[ignore = "需要本机 LLVM、B8 隔离夹具归档和 Python/OpenSSL 对端"]
fn websocket_wss_native_golden() {
    native_golden(true);
}

/// 为双导入分别编译 O0/O3，检查组件声明、能力和运行输出。
fn native_golden(tls: bool) {
    use std::{fs, path::PathBuf};
    use xiao_codegen_llvm::{
        ArtifactVerification, CodegenOptions, NativeRun, TargetDescription, Toolchain,
    };
    use xiao_driver::{FrontendNativeDriver, FrontendRequest, NativeBuildRequest};

    let path = |name| PathBuf::from(std::env::var_os(name).expect(name));
    let target = TargetDescription::host();
    let (core, http) = if tls {
        let http = path("XIAO_B8_FIXTURE_LIBRARY");
        let core = http
            .parent()
            .and_then(std::path::Path::parent)
            .unwrap()
            .join(path("XIAO_RUNTIME_LIBRARY").file_name().unwrap());
        (core, http)
    } else {
        (
            path("XIAO_RUNTIME_LIBRARY"),
            path("XIAO_RUNTIME_HTTP_LIBRARY"),
        )
    };
    let tools = Toolchain::new(path("XIAO_CLANG"))
        .with_llvm_as(path("XIAO_LLVM_AS"))
        .with_llc(path("XIAO_LLC"))
        .with_runtime_library(core)
        .with_runtime_http_library(http)
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let temp = std::env::temp_dir().canonicalize().unwrap();
    let scheme = if tls { "wss" } else { "ws" };
    let directory = temp.join(format!("xiao-{scheme}-native-{}", std::process::id()));
    fs::create_dir(&directory).unwrap();
    let mask = CLIENT_CAPABILITIES | if tls { CAPABILITY_CLOCK } else { 0 };
    for alias in ["std", "stdlib"] {
        let source = CLIENT.replace("std.websocket", &format!("{alias}.websocket"));
        for level in [0, 3] {
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(&source),
                target.clone(),
                tools.clone(),
                directory.join(format!("{alias}-o{level}{}", std::env::consts::EXE_SUFFIX)),
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(mask)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            );
            let artifact = FrontendNativeDriver::new().build(&request).unwrap().native;
            assert_eq!(
                artifact.artifact_runtime.verification,
                ArtifactVerification::Complete
            );
            assert!(
                artifact
                    .artifact_runtime
                    .observed_components
                    .iter()
                    .any(|name| name == "http")
            );
            assert_eq!(
                artifact
                    .native_metadata
                    .as_ref()
                    .unwrap()
                    .required_capabilities,
                WS
            );
            if tls {
                with_openssl_peer(|url| {
                    let result = Command::new(&artifact.executable)
                        .env("XIAO_B8_TEST_LOOPBACK_TLS", "1")
                        .arg(url)
                        .output()
                        .unwrap();
                    assert!(
                        result.status.success(),
                        "{}",
                        String::from_utf8_lossy(&result.stderr)
                    );
                    assert!(result.stderr.is_empty(), "{result:?}");
                    assert_eq!(
                        String::from_utf8(result.stdout)
                            .unwrap()
                            .replace("\r\n", "\n"),
                        GOLDEN.replace("\r\n", "\n")
                    );
                });
            } else {
                loopback(true, |url| {
                    let result = NativeRun::new(&artifact)
                        .run_with_control([url], None, Some(Instant::now() + WAIT), None, true)
                        .unwrap();
                    assert_eq!(result.status, Some(0), "{result:?}");
                    assert_eq!(
                        result.stdout.replace("\r\n", "\n"),
                        GOLDEN.replace("\r\n", "\n")
                    );
                    assert!(result.stderr.is_empty(), "{result:?}");
                });
            }
        }
    }
    assert_eq!(
        directory.canonicalize().unwrap().parent(),
        Some(temp.as_path())
    );
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn websocket_contract_and_denials() {
    for id in 256..=261 {
        let declaration = active_by_id(IntrinsicId::new(id).unwrap()).unwrap();
        let VmBinding::Http(op) = declaration.vm_binding else {
            panic!()
        };
        assert_eq!(op.module(), "stdlib.websocket");
        assert_eq!(op.capability().bit(), Some(WS));
        assert!(op.symbol().starts_with("xiao_runtime_http_websocket_v1_"));
    }
    let code = "import std.websocket as ws\nws.connect(\"wss://127.0.0.1:9/\", 3000)\n";
    for (mask, missing) in [
        (0, "network"),
        (0x100, "network"),
        (RunOptions::default().capabilities, "crypto"),
        (0xff, "crypto"),
        (WS, "clock"),
    ] {
        let result = run(code, mask, None);
        assert_eq!(result["report"]["code"], "X06-RUNTIME-026", "{result}");
        assert!(
            result["report"]["context"]["capability"]
                .to_string()
                .contains(missing)
        );
    }
    assert_eq!(
        run(code, WS | CAPABILITY_CLOCK, None)["report"]["code"],
        "HTTP_INVALID_INPUT"
    );
    let private = "ws://user:secret-pass@127.0.0.1:9/?token=private-value";
    let source =
        "import std.websocket as ws\nfrom std.args import argv\nws.connect(argv()[0], 1000)\n";
    let denied = run(source, WS | 4, Some(private.into()));
    assert_eq!(denied["report"]["code"], "HTTP_INVALID_INPUT");
    for secret in ["secret-pass", "private-value", "127.0.0.1:9"] {
        assert!(!denied.to_string().contains(secret));
    }
    let private_wss = "wss://user:secret-pass@server.xiao.test/?token=private-value";
    let denied = run(source, WS | CAPABILITY_CLOCK | 4, Some(private_wss.into()));
    assert_eq!(denied["report"]["code"], "HTTP_INVALID_INPUT");
    for secret in ["secret-pass", "private-value", "server.xiao.test"] {
        assert!(!denied.to_string().contains(secret));
    }
    assert_eq!(
        run("websocket_connect(\"\", 1)\n", WS, None)["exit_code"],
        1
    );
    let wrong =
        "import std.websocket as ws\nimport std.http as http\nws.close(http.client_open(), 1000)\n";
    assert_eq!(run(wrong, WS, None)["report"]["code"], "X06-RUNTIME-002");
    let capture = "import std.websocket as ws\nclient = ws.connect(\"\", 1)\nvalues = [client]\n";
    assert_eq!(run(capture, WS, None)["exit_code"], 1);
}

#[test]
/// 校验驱动器错误报告不会回显 URL 查询、握手字段、挑战或关闭原因。
fn websocket_protocol_diagnostics_redact_wire_and_url() {
    let source = "import std.websocket as ws\nfrom std.args import argv\nclient = ws.connect(argv()[0], 3000)\nws.receive(client, 3000)\n";
    let query = "private-query-marker";
    let header = "private-header-marker";
    let reason = "private-body-marker";
    for bad_accept in [true, false] {
        let mut result = Value::Null;
        let (key, accept) = with_peer(
            |mut stream| {
                let head = request_head(&stream);
                assert!(head.starts_with(&format!("GET /echo?token={query} HTTP/1.1\r\n")));
                let key = request_key(&head).to_owned();
                let accept = challenge(&key);
                let answer = if bad_accept { header } else { &accept };
                write!(stream, "HTTP/1.1 101 Switching Protocols\r\nConnection: Upgrade\r\nUpgrade: websocket\r\nSec-WebSocket-Accept: {answer}\r\nX-Peer: {header}\r\n\r\n").unwrap();
                if !bad_accept {
                    stream
                        .write_all(&[0x88, (3 + reason.len()) as u8, 3, 232])
                        .unwrap();
                    stream.write_all(reason.as_bytes()).unwrap();
                    stream.write_all(&[0xff]).unwrap();
                }
                let _ = stream.read(&mut [0; 8]);
                (key, accept)
            },
            |url| {
                result = run(
                    source,
                    WS | CAPABILITY_PROCESS,
                    Some(format!("{url}?token={query}")),
                );
            },
        );
        assert_eq!(result["report"]["code"], "HTTP_PROTOCOL");
        let report = result.to_string();
        for private in [query, header, reason, key.as_str(), accept.as_str()] {
            assert!(!report.contains(private));
        }
    }
}

#[test]
fn websocket_local_handle_and_last_drop() {
    loopback(false, |url| {
        let context = HttpContext::new(xiao_runtime::time::TimeContext::for_vm_run());
        let invoke = |op, args: &[&RuntimeValue]| {
            context.execute(op, args, WS, None, None, || Ok::<_, ()>(()))
        };
        let url = RuntimeValue::new_string(&url).unwrap();
        let ws = invoke(
            HttpOperation::WebsocketConnect,
            &[&url, &RuntimeValue::Int(3000)],
        )
        .unwrap();
        let alias = ws.clone();
        drop(ws);
        assert_eq!(
            VmTransferValue::encode(&alias, 1).unwrap_err().code(),
            "X06-RUNTIME-010"
        );
        assert!(
            matches!(invoke(HttpOperation::HttpClientClose, &[&alias]), Err(Failure::Runtime(e)) if e.code() == "X06-RUNTIME-002")
        );
        drop(alias);
    });
}

#[test]
fn websocket_archive_and_llvm_requirements() {
    use std::fs;
    use xiao_codegen_llvm::{CodegenOptions, TargetDescription, lower_program};
    use xiao_driver::{
        ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendRequest, build_archive,
    };

    let source = "import std.websocket as ws\ndef dial() -> none\n    ws.connect(\"wss://127.0.0.1:9/\", 1000)\ntry\n    dial()\ncatch err as Error\n    print(error_code(err))\n";
    let frontend = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap();
    let lower = |mask| {
        lower_program(
            frontend.ir(),
            &CodegenOptions::for_target(TargetDescription::host())
                .with_capabilities(mask)
                .unwrap(),
        )
    };
    let module = lower(WS | 32).unwrap();
    assert!(
        module
            .runtime_components
            .iter()
            .any(|component| component == "http")
    );
    assert!(
        module
            .text
            .contains("@xiao_runtime_http_websocket_v1_connect(ptr")
    );
    for mask in [0x28, 0x120] {
        assert!(
            lower(mask)
                .unwrap_err()
                .to_string()
                .contains("X06-RUNTIME-026")
        );
    }

    let temp = std::env::temp_dir().canonicalize().unwrap();
    let root = temp.join(format!("xiao-ws-test-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let path = root.join("main.xiao");
    fs::write(&path, source).unwrap();
    let mut request = ArchiveBuildRequest::new(&path);
    request.cache_root = Some(root.join("cache"));
    let archive = build_archive(&request, &CancellationToken::new()).unwrap();
    assert_eq!(
        archive.index.runtime_abi_min,
        xiao_runtime_abi::ABI_ENCODED_VERSION
    );
    assert_eq!(
        archive.index.runtime_abi_max,
        xiao_runtime_abi::ABI_ENCODED_VERSION
    );
    assert_eq!(
        archive.index.generator_version,
        Some(xiao_codegen_llvm::CODEGEN_VERSION)
    );
    assert_eq!(archive.index.stdlib_modules, ["stdlib.websocket"]);
    assert_eq!(archive.index.required_capabilities, WS | 32);
    let bundle = xiao_xar::decode_xar(&fs::read(&archive.output).unwrap()).unwrap();
    let entry = archive
        .index
        .entries
        .iter()
        .find(|e| e.logical_path == archive.index.entry)
        .unwrap();
    let bytes = bundle.read_object(entry.object_kind, entry.digest).unwrap();
    assert_eq!(
        xiao_bytecode::decode_xiaoc(&bytes)
            .unwrap()
            .metadata
            .required_capabilities()
            .unwrap(),
        Some(WS | 32)
    );
    let bytecode = root.join("entry.xiaoc");
    fs::write(&bytecode, bytes).unwrap();
    fs::remove_file(&path).unwrap();
    for (path, op) in [(&bytecode, "run_xiaoc"), (&archive.output, "run_archive")] {
        for mask in [0x28, 0x120, WS | 32 | CAPABILITY_CLOCK] {
            let request = serde_json::json!({
                "type": op, "request_id": "ws-replay", "path": path,
                "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
                "options": RunOptions { capabilities: mask, ..Default::default() },
            });
            let result =
                serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap();
            if mask == WS | 32 | CAPABILITY_CLOCK {
                assert_eq!(result["exit_code"], 0, "{result}");
                assert!(
                    result["events"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|e| e["data"]["text"] == "HTTP_INVALID_INPUT\n")
                );
            } else {
                assert_eq!(result["error"]["code"], "X06-RUNTIME-026", "{result}");
                assert!(result["events"].as_array().is_none_or(Vec::is_empty));
            }
        }
    }
    assert_eq!(root.canonicalize().unwrap().parent(), Some(temp.as_path()));
    fs::remove_dir_all(root).unwrap();
}
