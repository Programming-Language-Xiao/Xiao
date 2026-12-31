//! B8-3A 的冻结教程、能力、类型和 HTTP 值槽生命周期。

#![cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]

use std::fs;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::{Ipv4Addr, TcpListener, TcpStream};
use std::path::Path;
use std::process::Command;
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::Value;
use xiao_artifacts::Digest256;
use xiao_driver::protocol::RunArguments;
use xiao_driver::{
    CORE_VERSION, FrontendCompiler, FrontendRequest, PROTOCOL_VERSION, ProtocolRequest,
    ProtocolTarget, RunOptions, SourceIdentity, dispatch,
};
use xiao_intrinsics::{CAPABILITY_NETWORK, HttpOperation, IntrinsicId, VmBinding, active_by_id};
use xiao_runtime::{RuntimeValue, VmTransferValue};
use xiao_runtime_http::b8_evidence::{serve_tls, with_loopback};
use xiao_runtime_http::{Failure, HttpContext};

#[path = "support/b8_carrier.rs"]
mod carrier;

const EXACT: &str = "b8_3a_http_vm";
const SUBPROCESS: &str = "XIAO_B8_3A_VM_TEST";
const WAIT: Duration = Duration::from_secs(8);
const NET: u64 = CAPABILITY_NETWORK;
const STDOUT: u64 = xiao_intrinsics::CAPABILITY_STDOUT;
const GET: &[u8] = b"GET /hello HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
const RESPONSE: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 2\r\nConnection: close\r\n\r\nok";
const TLS_RESPONSE: &[u8] =
    b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\nConnection: close\r\n\r\nsecure";
const DUPLICATE_LENGTH: &[u8] =
    b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";

/// 执行完整矩阵。子进程使驱动测试能够核对实际 stderr。
#[test]
fn b8_3a_http_vm() {
    if std::env::var_os(SUBPROCESS).is_some() {
        declaration_and_types();
        tutorials();
        capability_and_type_rejections();
        package_isolation();
        lifetime();
        handler_deadline();
        timeout_preserves_other_listener();
        return;
    }
    let result = Command::new(std::env::current_exe().unwrap())
        .args(["--exact", EXACT, "--nocapture"])
        .env(SUBPROCESS, "1")
        .env("XIAO_STDLIB_ROOT", root().join("stdlib"))
        .env_remove("XIAO_ACTIVE_ENV")
        .output()
        .unwrap();
    assert!(
        result.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&result.stdout),
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.stderr.is_empty(), "{:?}", result.stderr);
    for line in std::str::from_utf8(&result.stdout)
        .unwrap()
        .lines()
        .filter(|line| line.starts_with("B8-3A "))
    {
        println!("{line}");
    }
}

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
}

fn frozen(file: &str) -> Value {
    serde_json::from_slice(
        &fs::read(
            root()
                .join("docs/DevDocs/assets/20o-b8/entry-20261207-b8-0")
                .join(file),
        )
        .unwrap(),
    )
    .unwrap()
}

fn run(source: &str, capabilities: u64, url: Option<String>) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: EXACT.into(),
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
                program_name: EXACT.into(),
                argv: vec![url],
            }),
            ..RunOptions::default()
        },
    }))
    .unwrap()
}

fn stdout(result: &Value) -> String {
    result["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|event| event["kind"] == "intrinsic_output")
        .map(|event| event["data"]["text"].as_str().unwrap())
        .collect()
}

fn assert_result(result: &Value, exit: i32, output: &str, error: Option<&str>) {
    assert_eq!(result["exit_code"], exit, "{result}");
    assert_eq!(stdout(result).as_bytes(), output.as_bytes(), "{result}");
    assert_eq!(result["report"]["code"].as_str(), error, "{result}");
}

fn declaration_and_types() {
    use xiao_intrinsics::{AbiBinding, DeclarationStatus, ValueType, by_id};

    let freeze = frozen("freeze.json");
    assert_eq!(xiao_runtime_abi::ABI_ENCODED_VERSION, 65_562);
    assert_eq!(xiao_codegen_llvm::CODEGEN_VERSION, 35);
    assert_eq!(
        by_id(IntrinsicId::new(100).unwrap()).unwrap().status,
        DeclarationStatus::Tombstone
    );
    assert!(active_by_id(IntrinsicId::new(252).unwrap()).is_none());

    fn type_name(ty: ValueType) -> &'static str {
        match ty {
            ValueType::None => "none",
            ValueType::Int => "int",
            ValueType::Str => "str",
            ValueType::IntArray => "[int]",
            ValueType::StrArrayArray => "[[str]]",
            ValueType::HttpClient => "HttpClient",
            ValueType::HttpResponse => "HttpResponse",
            ValueType::HttpServer => "HttpServer",
            ValueType::HttpRequest => "HttpRequest",
            other => panic!("HTTP 签名含意外类型 {other:?}"),
        }
    }

    for (id, entry) in (160..=178).zip(freeze["api"].as_array().unwrap()) {
        assert_eq!(entry["id"], id);
        let declaration = active_by_id(IntrinsicId::new(id).unwrap()).unwrap();
        let VmBinding::Http(operation) = declaration.vm_binding else {
            panic!("HTTP VM 绑定缺失");
        };
        assert_eq!(declaration.abi_binding, AbiBinding::None);
        assert_eq!(operation.module(), "stdlib.http");
        assert_eq!(operation.symbol(), entry["abi_symbol"]);
        assert_eq!(
            operation.capability().bit().unwrap_or_default(),
            entry["capability_mask"]
        );
        assert_eq!(
            type_name(declaration.signature.return_type),
            entry["returns"]
        );
        assert_eq!(
            serde_json::to_value(operation.effects()).unwrap(),
            entry["effects"]
        );
        let parameters = entry["parameters"].as_array().unwrap();
        assert_eq!(operation.parameters().len(), parameters.len());
        for (&(name, ty), entry) in operation.parameters().iter().zip(parameters) {
            assert_eq!(name, entry["name"]);
            assert_eq!(type_name(ty), entry["type"]);
        }
    }

    let source = r#"import std.http as http
def client(HttpClient value) -> HttpClient
    return value
def response(HttpResponse value) -> HttpResponse
    return value
def server(HttpServer value) -> HttpServer
    return value
def request(HttpRequest value) -> HttpRequest
    return value
client(http.client_open())
"#;
    let checked = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap();
    let tac = xiao_bytecode::lower_program(checked.ir());
    xiao_bytecode::verify_production(checked.ir(), &tac).unwrap();
    for width in [
        xiao_bytecode::OperandWidth::Leb128,
        xiao_bytecode::OperandWidth::FixedU16,
    ] {
        let bytes = xiao_bytecode::encode_with_width(&tac, width).unwrap();
        let restored = bytes.decode().unwrap();
        for ty in [
            xiao_ir::IrType::HttpClient,
            xiao_ir::IrType::HttpResponse,
            xiao_ir::IrType::HttpServer,
            xiao_ir::IrType::HttpRequest,
        ] {
            assert!(
                restored
                    .signatures
                    .iter()
                    .any(|signature| signature.return_type == ty
                        && signature.parameter_types == [ty.clone()])
            );
        }
    }
    println!(
        "B8-3A 160–178 冻结签名、ABI 1.26、生成器 {}、TAC 四类签名双宽度",
        xiao_codegen_llvm::CODEGEN_VERSION
    );
}

fn fixture(path: &Path) -> String {
    fs::read_to_string(path).unwrap().replace("\r\n", "\n")
}

fn assert_digest(bytes: &[u8], expected: &Value) {
    assert_eq!(
        Digest256::of_bytes(bytes).as_hex(),
        expected.as_str().unwrap()
    );
}

fn tutorials() {
    let manifest = frozen("tutorials/fixtures.json");
    let directory = root().join("tests/fixtures/docs/http");
    for row in manifest["examples"].as_array().unwrap() {
        let id = row["id"].as_str().unwrap();
        let source = fixture(&directory.join(format!("{id}.xiao.txt")));
        let golden = fixture(&directory.join(format!("{id}.stdout")));
        assert_digest(golden.as_bytes(), &row["expected_stdout_sha256"]);
        assert_eq!(row["expected_stderr_utf8"], "");
        assert_eq!(row["expected_exit"], 0);
        if let Some(files) = row["case"]["tls"]["certificate_files"].as_array() {
            for file in files {
                let cert = fs::read(root().join(file["repo_path"].as_str().unwrap())).unwrap();
                assert_digest(&cert, &file["sha256"]);
            }
        }
        let mask = row["capabilities"].as_u64().unwrap();
        for alias in ["std", "stdlib"] {
            let source = if alias == "std" {
                source.clone()
            } else {
                source
                    .replace("import std.", "import stdlib.")
                    .replace("from std.", "from stdlib.")
            };
            assert_digest(source.as_bytes(), &row[format!("source_{alias}_sha256")]);
            let result = match id {
                "server" => server_case(&source, mask, GET, |wire, result| {
                    assert!(wire.starts_with(b"HTTP/1.1 200 OK\r\n"), "{result}");
                    assert!(wire.ends_with(b"\r\n\r\nok"));
                }),
                "client-tls" => client_case(&source, mask, true, TLS_RESPONSE),
                "client" => client_case(&source, mask, false, RESPONSE),
                _ => panic!("未知冻结夹具 {id}"),
            };
            assert_result(&result, 0, &golden, None);
            let count = result["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|event| {
                    event["kind"] == "module_loaded" && event["data"]["module"] == "stdlib.http"
                })
                .count();
            assert_eq!(count, 1, "{result}");
            println!(
                "B8-3A {id} {alias} VM exit=0 stdout={} stderr=0",
                golden.len()
            );
        }
    }
}

fn peer_accept(listener: &TcpListener) -> TcpStream {
    let until = Instant::now() + WAIT;
    loop {
        match listener.accept() {
            Ok((stream, addr)) => {
                assert!(addr.ip().is_loopback());
                stream.set_nonblocking(false).unwrap();
                stream.set_read_timeout(Some(WAIT)).unwrap();
                stream.set_write_timeout(Some(WAIT)).unwrap();
                return stream;
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < until => {
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) => panic!("回环对端未收到连接 {error}"),
        }
    }
}

fn read_head(stream: &TcpStream) -> Vec<u8> {
    let mut reader = BufReader::new(stream);
    let mut head = Vec::new();
    while reader.read_until(b'\n', &mut head).unwrap() != 0 {
        if head.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    head
}

fn client_case(source: &str, mask: u64, tls: bool, response: &[u8]) -> Value {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let host = if tls {
        "https://server.xiao.test"
    } else {
        "http://127.0.0.1"
    };
    let uri = format!("{host}:{}/hello", listener.local_addr().unwrap().port());
    thread::scope(|scope| {
        let peer = scope.spawn(move || {
            let mut stream = peer_accept(&listener);
            let request = if tls {
                serve_tls(stream, response).unwrap()
            } else {
                let request = read_head(&stream);
                stream.write_all(response).unwrap();
                request
            };
            assert!(request.starts_with(b"GET /hello HTTP/1.1\r\n"));
        });
        let result = with_loopback(tls, |_| {}, || run(source, mask, Some(uri)));
        if result["exit_code"] == 1 {
            panic!("教程源码进入 VM 前失败 {result}");
        }
        peer.join().unwrap();
        result
    })
}

fn server_case(
    source: &str,
    mask: u64,
    request: &[u8],
    check: impl FnOnce(&[u8], &Value),
) -> Value {
    let (send, ready) = mpsc::channel();
    let first = std::cell::Cell::new(true);
    thread::scope(|scope| {
        let peer = scope.spawn(move || {
            let port = ready.recv_timeout(WAIT).unwrap();
            let mut stream =
                TcpStream::connect_timeout(&(Ipv4Addr::LOCALHOST, port).into(), WAIT).unwrap();
            stream.set_read_timeout(Some(WAIT)).unwrap();
            stream.set_write_timeout(Some(WAIT)).unwrap();
            stream.write_all(request).unwrap();
            let mut wire = Vec::new();
            stream.read_to_end(&mut wire).unwrap();
            wire
        });
        let result = with_loopback(
            false,
            move |port| {
                if first.replace(false) {
                    send.send(port).unwrap();
                }
            },
            || run(source, mask, None),
        );
        if result["exit_code"] == 1 {
            panic!("教程源码进入 VM 前失败 {result}");
        }
        check(&peer.join().unwrap(), &result);
        result
    })
}

fn capability_and_type_rejections() {
    let denied = "import std.http as http\nhttp.server_listen(\"\", 0)\n";
    let denied_result = with_loopback(
        false,
        |_| panic!("缺 network 的调用建立了监听"),
        || run(denied, 0, None),
    );
    assert_result(&denied_result, 3, "", Some("X06-RUNTIME-026"));
    for (mask, missing) in [
        (0, "network"),
        (0x008, "clock"),
        (0x00a, "crypto"),
        (0x10a, ""),
    ] {
        let source = "import std.http as http\nclient = http.client_open()\nhttp.request_tls(client, \"INVALID\", \"\", [], [], 0)\n";
        let result = run(source, mask, None);
        if missing.is_empty() {
            assert_result(&result, 3, "", Some("HTTP_INVALID_INPUT"));
        } else {
            assert_result(&result, 3, "", Some("X06-RUNTIME-026"));
            assert!(
                result["report"]["context"]["capability"]
                    .to_string()
                    .contains(missing),
                "{result}"
            );
        }
    }
    let source = "import stdlib.http as http\nhttp.client_open()\n";
    assert_result(&run(source, 0, None), 0, "", None);

    for (kind, initializer) in [
        ("HttpClient", "http.client_open()"),
        (
            "HttpResponse",
            "http.request(http.client_open(), \"GET\", \"\", [], [], 1)",
        ),
        ("HttpServer", "http.server_listen(\"\", 0)"),
        (
            "HttpRequest",
            "http.server_next(http.server_listen(\"\", 0), 1)",
        ),
    ] {
        let prefix = format!(
            "import std.http as http\nimport std.log as log\nfrom std.concurrent import runtime_create, spawn\nvalue = {initializer}\n"
        );
        for body in [
            "items = [value]\n".to_owned(),
            "items = (value, 0)\n".to_owned(),
            "items = {key = value}\n".to_owned(),
            "items = {value}\n".to_owned(),
            "same = value == value\n".to_owned(),
            "print(value)\n".to_owned(),
            "log.write(\"info\", value, \"\")\n".to_owned(),
            "def use(*values) -> none\n    return\nuse(value)\n".to_owned(),
            format!("const {kind} frozen = {initializer}\n"),
            format!("def read_outer() -> {kind}\n    return value\n"),
            format!(
                "def use({kind} input) -> int\n    return 1\nrt = runtime_create()\nthread = spawn(rt, use, value)\n"
            ),
        ] {
            let result = run(&format!("{prefix}{body}"), 0, None);
            assert_eq!(result["exit_code"], 1, "{kind} {body} {result}");
        }
    }
    let direct = run("http_client_open()\n", 0, None);
    assert_eq!(direct["exit_code"], 1, "{direct}");

    let source = "import std.http as http\nfrom std.args import argv\nclient = http.client_open()\nresponse = http.request(client, \"GET\", argv()[0], [], [], 5000)\nprint(http.response_status(response))\n";
    assert_result(
        &client_case(source, NET | STDOUT | 4, false, DUPLICATE_LENGTH),
        3,
        "",
        Some("HTTP_PROTOCOL"),
    );
    println!("B8-3A 容器、常量、比较、日志、跨线程、缺位和重复长度拒绝");
}

fn direct(
    context: &HttpContext,
    op: HttpOperation,
    args: &[&RuntimeValue],
    mask: u64,
) -> Result<RuntimeValue, Failure<()>> {
    context.execute(op, args, mask, None, None, || Ok(()))
}

fn assert_error(result: Result<RuntimeValue, Failure<()>>, code: &str) {
    assert!(
        matches!(&result, Err(Failure::Runtime(error)) if error.code() == code),
        "{result:?}"
    );
}

fn lifetime() {
    use xiao_intrinsics::HttpOperation::*;
    let context = HttpContext::new(xiao_runtime::time::TimeContext::for_vm_run());
    let elsewhere = HttpContext::new(xiao_runtime::time::TimeContext::for_vm_run());
    let client = direct(&context, HttpClientOpen, &[], 0).unwrap();
    let alias = client.clone();
    assert_error(
        direct(&elsewhere, HttpClientClose, &[&client], 0),
        "X06-RUNTIME-025",
    );
    assert_error(
        direct(&context, HttpServerPort, &[&client], 0),
        "X06-RUNTIME-002",
    );
    assert_error(
        direct(&context, HttpClientClose, &[&client], 0),
        "X06-RUNTIME-026",
    );
    assert_eq!(
        VmTransferValue::encode(&client, 1).unwrap_err().code(),
        "X06-RUNTIME-010"
    );
    assert_eq!(client.display_text().unwrap_err().code(), "X06-RUNTIME-002");
    direct(&context, HttpClientClose, &[&client], NET).unwrap();
    let clients = (0..16)
        .map(|_| direct(&context, HttpClientOpen, &[], 0).unwrap())
        .collect::<Vec<_>>();
    direct(&context, HttpClientClose, &[&alias], NET).unwrap();
    assert_error(
        direct(&context, HttpClientOpen, &[], 0),
        "HTTP_LIMIT_EXCEEDED",
    );
    drop(clients);
    for _ in 0..17 {
        drop(direct(&context, HttpClientOpen, &[], 0).unwrap());
    }

    let source = r#"import std.http as http
from std.args import argv
def pass_response(HttpResponse value) -> HttpResponse
    return value
client = http.client_open()
response = http.request(client, "GET", argv()[0], [], [], 5000)
alias = pass_response(response)
http.client_close(client)
print(http.response_status(alias))
print(len(http.response_headers(alias)))
bytes = http.response_body(alias)
bytes[0] = 0
print(http.response_body(response)[0])
http.response_close(response)
http.response_close(alias)
try
    http.response_status(alias)
catch failure as Error
    print(error_code(failure))
"#;
    let result = client_case(source, NET | STDOUT | 4, false, RESPONSE);
    assert_result(&result, 0, "200\n0\n111\nX06-RUNTIME-025\n", None);
    let source = r#"import stdlib.http as http
def pass_request(HttpRequest value) -> HttpRequest
    return value
server = http.server_listen("", 0)
print(http.server_port(server) > 0)
request = pass_request(http.server_next(server, 5000))
print(http.request_target(request))
print(http.request_method(request))
print(len(http.request_headers(request)))
print(len(http.request_body(request)))
try
    http.server_reply(request, 200, [["short"]], [])
catch failure as Error
    print(error_code(failure))
http.server_reply(request, 200, [], [111, 107])
http.server_discard(request)
try
    http.request_path(request)
catch failure as Error
    print(error_code(failure))
alias = server
http.server_close(server)
http.server_close(alias)
try
    http.server_port(alias)
catch failure as Error
    print(error_code(failure))
"#;
    let result = server_case(source, NET | STDOUT, GET, |wire, result| {
        let reply = std::str::from_utf8(wire).unwrap();
        let (headers, body) = reply
            .split_once("\r\n\r\n")
            .unwrap_or_else(|| panic!("{result}"));
        assert!(headers.starts_with("HTTP/1.1 200 OK\r\n"), "{result}");
        assert_eq!(
            headers
                .lines()
                .filter(|&line| line == "Content-Length: 2")
                .count(),
            1
        );
        assert_eq!(
            headers
                .lines()
                .filter(|&line| line == "Connection: close")
                .count(),
            1
        );
        assert_eq!(body, "ok");
    });
    assert_result(
        &result,
        0,
        "true\n/hello\nGET\n0\n0\nHTTP_INVALID_INPUT\nX06-RUNTIME-025\nX06-RUNTIME-025\n",
        None,
    );

    let address = RuntimeValue::Str(xiao_runtime::StringHandle::new("").unwrap());
    let port = RuntimeValue::Int(0);
    let server = direct(&context, HttpServerListen, &[&address, &port], NET).unwrap();
    let RuntimeValue::Int(port) = direct(&context, HttpServerPort, &[&server], 0).unwrap() else {
        panic!("监听端口类型");
    };
    assert_error(
        direct(&elsewhere, HttpServerPort, &[&server], 0),
        "X06-RUNTIME-025",
    );
    drop(context);
    let check = TcpListener::bind((Ipv4Addr::LOCALHOST, port as u16));
    assert!(check.is_ok(), "退出后端口未释放 {:?}", check.err());
    assert_error(
        direct(&elsewhere, HttpServerPort, &[&server], 0),
        "X06-RUNTIME-025",
    );
    println!("B8-3A 四类句柄传递，别名与代际，独立副本，跨请求和请求退出清退");
}

/// 使用注入的包接口运行同名普通模块，验证官方身份的隔离。
fn package_isolation() {
    use xiao_driver::{
        DriverRequest, FrontendContext, FrontendVmDriver, PackageModule, PackageRegistry,
    };

    let dir = std::env::temp_dir().join(format!("xiao-b8-3a-package-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let package_source = dir.join("http.xiao");
    fs::write(&package_source, "def client_open() -> int\n    return 99\n").unwrap();
    let mut registry = PackageRegistry::default();
    registry
        .namespaces
        .members
        .insert("sample".into(), ["http".to_owned()].into());
    registry
        .namespaces
        .members
        .insert("sample.http".into(), ["client_open".to_owned()].into());
    registry.modules.insert(
        "sample.http".into(),
        PackageModule {
            package: "sample".into(),
            environment: dir.clone(),
            source: package_source.clone(),
            project_root: dir.clone(),
            exports: ["client_open".to_owned()].into(),
        },
    );
    let context = FrontendContext {
        package_registry: Some(registry),
        ..FrontendContext::host()
    };
    let source = r#"import std.http as a
from stdlib import http as b
def pass_client(HttpClient value) -> HttpClient
    return value
first = pass_client(a.client_open())
second = pass_client(b.client_open())
print(sample.http.client_open())
"#;
    let request =
        DriverRequest::new(FrontendRequest::from_text(source).with_context(context.clone()));
    let outcome = FrontendVmDriver::new().run(&request);
    assert_eq!(outcome.exit_code().as_process_code(), 0, "{outcome:?}");
    let events = &outcome.as_executed().unwrap().run_outcome().events;
    let mut official = 0;
    let mut package = 0;
    let mut output = String::new();
    for event in events {
        match event {
            xiao_vm::VmEvent::ModuleLoaded { module } if module == "stdlib.http" => official += 1,
            xiao_vm::VmEvent::ModuleLoaded { module } if module == "package:sample.http" => {
                package += 1
            }
            xiao_vm::VmEvent::IntrinsicOutput { text } => output.push_str(text),
            _ => {}
        }
    }
    assert_eq!((official, package, output.as_str()), (1, 1, "99\n"));
    fs::write(
        &package_source,
        "def client_open() -> HttpClient\n    return http_client_open()\n",
    )
    .unwrap();
    let rejected = DriverRequest::new(
        FrontendRequest::from_text("sample.http.client_open()\n").with_context(context),
    );
    let outcome = FrontendVmDriver::new().run(&rejected);
    assert_eq!(outcome.exit_code().as_process_code(), 3, "{outcome:?}");
    let report = outcome.report().unwrap();
    assert_eq!(report.code, "X06-RUNTIME-012");
    assert!(report.message.contains("X02-TYPE-001"), "{report:?}");
    fs::remove_file(package_source).unwrap();
    fs::remove_dir(dir).unwrap();
    println!("B8-3A 官方模块归一，普通同名包与私有 intrinsic 隔离");
}

/// 在处理器的宿主安全点清退过期的回复权。
fn handler_deadline() {
    let source = r#"import std.http as http
import std.time as time
server = http.server_listen("", 0)
request = http.server_next(server, 1200)
time.sleep(3000, "ms")
http.server_reply(request, 200, [], [])
print("late")
"#;
    let result = server_case(
        source,
        NET | STDOUT | xiao_intrinsics::CAPABILITY_CLOCK,
        GET,
        |wire, result| {
            assert!(wire.is_empty(), "{result}");
        },
    );
    assert_result(&result, 3, "", Some("HTTP_TIMEOUT"));
    assert!(
        result["report"]["stack"]
            .as_array()
            .unwrap()
            .iter()
            .any(|frame| frame["function"] == "sleep"),
        "{result}"
    );
    println!("B8-3A 处理器安全点清退逾期回复权，零输出及回复字节");
}

/// 从另一个监听器拉取时仍观察原交换的期限，超时不得关闭其他监听器。
fn timeout_preserves_other_listener() {
    let source = r#"import std.http as http
first = http.server_listen("", 0)
second = http.server_listen("", 0)
request = http.server_next(first, 1200)
try
    http.server_next(second, 5000)
catch failure as ResourceError
    print(error_code(failure))
print(http.server_port(second) > 0)
"#;
    let result = server_case(source, NET | STDOUT, GET, |wire, result| {
        assert!(wire.is_empty(), "{result}");
    });
    assert_result(&result, 0, "HTTP_TIMEOUT\ntrue\n", None);
    println!("B8-3A 另一监听器等待时处理器过期，保留监听和原超时身份");
}
