//! B8-2 的单条合并验收，所有 TCP 对端均使用回环。

use std::cell::Cell;
use std::io::{Read, Write};
use std::net::{Ipv6Addr, Shutdown, TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

use crate::http::client::tests::{Event, count};
use xiao_runtime::RuntimeCancellation;
use xiao_runtime::time::TimeContext;

use super::*;

/// 只授予明文网络位。
const NET: u64 = 0x008;
/// 最小合法回环请求。
const GET: &[u8] = b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\n\r\n";
/// 固定本地超时身份。
const TIMEOUT: &str = "HTTP_TIMEOUT";
/// 稳定根取消身份。
const CANCELLED: &str = "X09-DRIVER-001";
/// 合并入口使用的原控制身份类型。
type Outcome<T> = Result<T, &'static str>;

thread_local! {
    /// 分别记录 listener 和 accepted 的真实服务端缓冲上界。
    static PEAK_SOCKET_BYTES: Cell<[usize; 2]> = const { Cell::new([0; 2]) };
}

/// 记录实际 socket 选项；只有已连接 socket 参与冻结预算断言。
pub(super) fn record_buffers(buffers: host::BufferBytes, role: &str) {
    let bytes = buffers.rcvbuf + buffers.sndbuf;
    if role == "accepted" {
        assert!(
            bytes <= 512 * 1024,
            "bytes={bytes} SO_RCVBUF={} SO_SNDBUF={} platform={}-{} socket={role}",
            buffers.rcvbuf,
            buffers.sndbuf,
            std::env::consts::OS,
            std::env::consts::ARCH
        );
    }
    let mut peaks = PEAK_SOCKET_BYTES.get();
    let peak = &mut peaks[usize::from(role == "accepted")];
    if bytes > *peak {
        println!(
            "server-socket-buffer bytes={bytes} SO_RCVBUF={} SO_SNDBUF={} platform={}-{} socket={role}",
            buffers.rcvbuf,
            buffers.sndbuf,
            std::env::consts::OS,
            std::env::consts::ARCH
        );
    }
    *peak = (*peak).max(bytes);
    PEAK_SOCKET_BYTES.set(peaks);
}

/// 生成实际宿主时钟和隔离停机入口。
fn runtime() -> HttpRuntime {
    HttpRuntime::new(Arc::new(TimeContext::host()), Arc::default())
}

/// 安全点可注入独立中断，不替换 HTTP 错误。
fn run(check: &mut dyn FnMut() -> std::result::Result<(), &'static str>) -> Run<'_, &'static str> {
    Run {
        checkpoint: check,
        deadline: None,
        wake: None,
        prepare: None,
        handlers: None,
    }
}

/// 比较固定错误身份。请求及其数据不进入断言诊断。
#[track_caller]
fn code<T>(outcome: Outcome<T>, expected: &str) {
    match outcome {
        Err(Failure::Runtime(error)) => assert_eq!(error.code(), expected),
        Err(Failure::Interrupted(error)) => assert_eq!(error, expected),
        Ok(_) => panic!("预期错误 {expected}"),
    }
}

/// 监听端口零并通过纯访问器取得实际端口。
fn listen(runtime: &HttpRuntime, ip: &str) -> (HttpServer, u16) {
    let server = runtime
        .server_listen(ip, 0, NET, run(&mut || Ok(())))
        .unwrap();
    let port = runtime.server_port(server, run(&mut || Ok(()))).unwrap();
    assert_ne!(port, 0);
    (server, port)
}

/// 通过本地回环发送一个有限夹具。
fn send(port: u16, bytes: &[u8]) -> TcpStream {
    let socket = TcpStream::connect((Ipv4Addr::LOCALHOST, port)).unwrap();
    send_on(socket, bytes)
}

/// 按同一超时约束配置两个地址族的对端。
fn send_on(mut socket: TcpStream, bytes: &[u8]) -> TcpStream {
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    socket
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    socket.set_nodelay(true).unwrap();
    socket.write_all(bytes).unwrap();
    socket
}

/// 验证 EOF 或复位前的线上响应，永远只接收有界数据。
fn receive_response(socket: TcpStream) -> Vec<u8> {
    let mut bytes = Vec::new();
    let outcome = socket
        .take((super::super::protocol::BODY + HEAD + 1) as u64)
        .read_to_end(&mut bytes);
    if let Err(error) = outcome {
        assert!(host::disconnected(&error), "回环连接尚未关闭");
    }
    bytes
}

/// 按默认控制运行拉取。
fn next(runtime: &HttpRuntime, server: HttpServer, milliseconds: i64) -> Outcome<HttpRequest> {
    runtime.server_next(server, milliseconds, NET, run(&mut || Ok(())))
}

/// 合并运行服务端合同矩阵并核对最终资源归零。
#[test]
fn b8_2_http_server() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    for verify in [
        binding_and_capabilities,
        valid_messages,
        rejected_messages,
        deadlines_and_queue,
        cancellation_and_drain,
    ] {
        limits::reset_server_rate();
        verify();
        assert_eq!(limits::server_snapshot(), [0; 2]);
        assert_eq!(limits::snapshot(), [0; 6]);
    }
    println!("server-socket-buffer-peak={}", PEAK_SOCKET_BYTES.get()[1]);
}

/// N11、端口零、IPv4 与 IPv6 回环、独占绑定和监听器额度。
fn binding_and_capabilities() {
    let runtime = runtime();
    let foreign = self::runtime();
    thread::spawn(move || {
        code(
            foreign.server_listen("", 0, 0, run(&mut || Err(CANCELLED))),
            "X06-RUNTIME-010",
        );
    })
    .join()
    .unwrap();
    let available = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = available.local_addr().unwrap().port();
    drop(available);
    let socket = count(Event::Socket);
    let bind = count(Event::Bind);
    code(
        runtime.server_listen("", i64::from(port), 0, run(&mut || Err(CANCELLED))),
        "X06-RUNTIME-026",
    );
    code(
        runtime.server_listen("0.0.0.0", i64::from(port), 0, run(&mut || Ok(()))),
        "X06-RUNTIME-026",
    );
    assert_eq!(count(Event::Socket), socket);
    assert_eq!(count(Event::Bind), bind);
    drop(TcpListener::bind((Ipv4Addr::LOCALHOST, port)).unwrap());
    code(
        runtime.server_listen("localhost", 0, NET, run(&mut || Ok(()))),
        "HTTP_INVALID_INPUT",
    );
    code(
        runtime.server_listen("", 65_536, NET, run(&mut || Ok(()))),
        "HTTP_INVALID_INPUT",
    );
    for mask in [NET, 0x00a, 0x10a] {
        let server = runtime
            .server_listen("", 0, mask, run(&mut || Ok(())))
            .unwrap();
        let port = runtime.server_port(server, run(&mut || Ok(()))).unwrap();
        code(
            runtime.server_listen("127.0.0.1", i64::from(port), NET, run(&mut || Ok(()))),
            "HTTP_ADDRESS_IN_USE",
        );
        runtime
            .server_close(server, NET, run(&mut || Ok(())))
            .unwrap();
        runtime
            .server_close(server, NET, run(&mut || Ok(())))
            .unwrap();
    }

    let (server, port) = listen(&runtime, "");
    let different_owner = self::runtime();
    code(
        different_owner.server_next(server, 0, 0, run(&mut || Err(CANCELLED))),
        "X06-RUNTIME-025",
    );
    let peer = send(port, GET);
    let counts = [Event::Socket, Event::Accept, Event::Poll, Event::Read].map(count);
    code(
        runtime.server_next(server, -1, 0, run(&mut || Err(CANCELLED))),
        "X06-RUNTIME-026",
    );
    assert_eq!(
        [Event::Socket, Event::Accept, Event::Poll, Event::Read].map(count),
        counts
    );
    let request = next(&runtime, server, 1_000).unwrap();
    let written = count(Event::Write);
    code(
        runtime.server_reply(request, 100, &[], &[], 0, run(&mut || Err(CANCELLED))),
        "X06-RUNTIME-026",
    );
    code(
        runtime.server_discard(request, 0, run(&mut || Ok(()))),
        "X06-RUNTIME-026",
    );
    code(
        runtime.server_close(server, 0, run(&mut || Ok(()))),
        "X06-RUNTIME-026",
    );
    assert_eq!(count(Event::Write), written);
    runtime
        .server_discard(request, NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(peer).is_empty());

    let (ipv6, port) = listen(&runtime, "::1");
    code(
        runtime.server_listen("::1", i64::from(port), NET, run(&mut || Ok(()))),
        "HTTP_ADDRESS_IN_USE",
    );
    let ipv4 = runtime
        .server_listen("", i64::from(port), NET, run(&mut || Ok(())))
        .unwrap();
    runtime
        .server_close(ipv4, NET, run(&mut || Ok(())))
        .unwrap();
    let peer = send_on(
        TcpStream::connect((Ipv6Addr::LOCALHOST, port)).unwrap(),
        b"GET / HTTP/1.1\r\nHost: [::1]\r\n\r\n",
    );
    let request = next(&runtime, ipv6, 1_000).unwrap();
    runtime
        .server_reply(request, 200, &[], &[], NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(peer).ends_with(b"Content-Length: 0\r\n\r\n"));

    let others: Vec<_> = (2..LISTENER_LIMIT)
        .map(|_| listen(&runtime, "").0)
        .collect();
    assert_eq!(limits::server_snapshot()[0], LISTENER_LIMIT);
    code(
        different_owner.server_listen("", 0, NET, run(&mut || Ok(()))),
        "HTTP_LIMIT_EXCEEDED",
    );
    for server in others.into_iter().chain([server, ipv6]) {
        runtime
            .server_close(server, NET, run(&mut || Ok(())))
            .unwrap();
    }
}

/// 完整请求、字节和头复制、B8-1 互操作及回复定界。
fn valid_messages() {
    let runtime = runtime();
    let (server, port) = listen(&runtime, "");
    let mut peer = send(port, b"POST /%E4%B8%AD//?token=x+y HTTP/1.1\r\nHost: valid.test:123\r\nX-B: second\r\nX-A: \tfirst \r\nX-B: third\r\nCookie: fixture\r\nAuthorization: fixture\r\nConnection: keep-alive\r\nKeep-Alive: timeout=5\r\nContent-Length: 3\r\n\r\nA\0Z");
    let request = next(&runtime, server, 2_000).unwrap();
    assert_eq!(format!("{request:?} {server:?}"), "HttpRequest HttpServer");
    assert_eq!(
        runtime
            .request_method(request, run(&mut || Ok(())))
            .unwrap(),
        "POST"
    );
    assert_eq!(
        runtime
            .request_target(request, run(&mut || Ok(())))
            .unwrap(),
        "/%E4%B8%AD//?token=x+y"
    );
    assert_eq!(
        runtime.request_path(request, run(&mut || Ok(()))).unwrap(),
        "/中//"
    );
    assert_eq!(
        runtime.request_body(request, run(&mut || Ok(()))).unwrap(),
        b"A\0Z"
    );
    assert_eq!(
        runtime
            .request_headers(request, run(&mut || Ok(())))
            .unwrap(),
        [
            ("authorization".into(), "fixture".into()),
            ("cookie".into(), "fixture".into()),
            ("x-a".into(), "first".into()),
            ("x-b".into(), "second".into()),
            ("x-b".into(), "third".into()),
        ]
    );
    code(next(&runtime, server, 1_000), "HTTP_STATE");
    let writes = count(Event::Write);
    for fields in [
        &[("x-test", "fixture\r\nx-hidden: fixture")][..],
        &[("Content-Length", "0")],
        &[("Transfer-Encoding", "chunked")],
        &[("Connection", "keep-alive")],
        &[("x\r\na", "fixture")],
    ] {
        code(
            runtime.server_reply(request, 200, fields, &[], NET, run(&mut || Ok(()))),
            "HTTP_INVALID_INPUT",
        );
    }
    code(
        runtime.server_reply(request, 100, &[], &[], NET, run(&mut || Ok(()))),
        "HTTP_INVALID_INPUT",
    );
    assert_eq!(count(Event::Write), writes);
    peer.set_nonblocking(true).unwrap();
    assert_eq!(
        peer.read(&mut [0]).unwrap_err().kind(),
        std::io::ErrorKind::WouldBlock
    );
    peer.set_nonblocking(false).unwrap();
    runtime
        .server_reply(
            request,
            200,
            &[("X-Reply", " ok\t")],
            b"yes",
            NET,
            run(&mut || Ok(())),
        )
        .unwrap();
    assert_eq!(
        receive_response(peer),
        b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 3\r\nX-Reply: ok\r\n\r\nyes"
    );
    code(
        runtime.request_body(request, run(&mut || Ok(()))),
        "X06-RUNTIME-025",
    );
    runtime
        .server_discard(request, NET, run(&mut || Ok(())))
        .unwrap();

    for (request, status, suffix) in [
        (
            &b"HEAD / HTTP/1.1\r\nHost: valid.test\r\n\r\n"[..],
            200,
            &b"Connection: close\r\n\r\n"[..],
        ),
        (GET, 204, &b"Connection: close\r\n\r\n"[..]),
        (GET, 205, &b"Content-Length: 0\r\n\r\n"[..]),
        (GET, 304, &b"Connection: close\r\n\r\n"[..]),
        (
            &b"GET / HTTP/1.1\r\nHost: valid.test\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n\r\n"[..],
            200,
            &b"Content-Length: 0\r\n\r\n"[..],
        ),
    ] {
        let peer = send(port, request);
        let request = next(&runtime, server, 1_000).unwrap();
        runtime
            .server_reply(request, status, &[], &[], NET, run(&mut || Ok(())))
            .unwrap();
        assert!(receive_response(peer).ends_with(suffix));
    }
    let peer = send(port, b"POST / HTTP/1.1\r\nHost: valid.test\r\nTransfer-Encoding: Chunked\r\n\r\n2\r\nab\r\n1\r\nc\r\n0\r\n\r\n");
    let request = next(&runtime, server, 1_000).unwrap();
    assert_eq!(
        runtime.request_body(request, run(&mut || Ok(()))).unwrap(),
        b"abc"
    );
    runtime
        .server_discard(request, NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(peer).is_empty());

    thread::scope(|scope| {
        let peer = scope.spawn(move || {
            let client_runtime = self::runtime();
            let client = client_runtime.client_open(run(&mut || Ok(()))).unwrap();
            let url = format!("http://127.0.0.1:{port}/");
            let bytes = vec![b'p'; super::super::protocol::BODY];
            let input = super::super::Request {
                method: "POST",
                url: &url,
                headers: crate::http::HeaderInput::Pairs(&[]),
                body: crate::http::BodyInput::Bytes(&bytes),
                timeout_ms: 5_000,
            };
            let response = client_runtime
                .request(client, input, NET, run(&mut || Ok(())))
                .unwrap();
            assert_eq!(
                client_runtime
                    .response_body(response, run(&mut || Ok(())))
                    .unwrap(),
                bytes
            );
        });
        let request = next(&runtime, server, 5_000).unwrap();
        let bytes = runtime.request_body(request, run(&mut || Ok(()))).unwrap();
        assert_eq!(bytes.len(), super::super::protocol::BODY);
        runtime
            .server_reply(request, 200, &[], &bytes, NET, run(&mut || Ok(())))
            .unwrap();
        peer.join().unwrap();
    });
}

/// 验证一个拒绝交换的错误、零响应及下一次可接入。
fn reject(runtime: &HttpRuntime, server: HttpServer, port: u16, input: &[u8], error: &str) {
    let peer = send(port, input);
    peer.shutdown(Shutdown::Write).unwrap();
    let writes = count(Event::Write);
    code(next(runtime, server, 1_500), error);
    assert_eq!(count(Event::Write), writes);
    assert!(receive_response(peer).is_empty());
}

/// N01–N07 服务端入站矩阵。N08 在 valid_messages，N11 在 binding_and_capabilities。
fn rejected_messages() {
    let runtime = runtime();
    let (server, port) = listen(&runtime, "");
    let protocol = "HTTP_PROTOCOL";
    let unsupported = "HTTP_UNSUPPORTED";
    let limit = "HTTP_LIMIT_EXCEEDED";
    for group in [
        &[
            (&b"GET / HTTP/1.1\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nHost: b.test\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: me@a.test\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test:080\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 0\r\nContent-Length: 0\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 0\r\nContent-Length: 1\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 0, 0\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 0\r\nTransfer-Encoding: chunked\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nTransfer-Encoding: chunked\r\nContent-Length: 0\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: +1\r\n\r\n"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 01\r\n\r\n"[..], protocol),
        ][..],
        &[
            (&b"GET / HTTP/1.1\nHost: a.test\n\n"[..], protocol),
            (&b"GET / HTTP/1.1\rHost: a.test\r\n\r\n"[..], protocol),
            (&b"\r\nGET / HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], protocol),
            (&b"GET  / HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], protocol),
            (&b"GET /  HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost : a.test\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\n x\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nx@: y\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nx: \x00\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nCookie: a\r\ncookie: b\r\n\r\n"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nConnection: close, x\r\n\r\n"[..], protocol),
        ][..],
        &[
            (&b"GET / HTTP/1.0\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"TRACE / HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"CONNECT a.test:80 HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nUpgrade: sample\r\n\r\n"[..], unsupported),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nExpect: 100-continue\r\n\r\n"[..], unsupported),
            (&b"GET http://a.test/ HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"OPTIONS * HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"GET /%2e%2e/a HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"GET /a%2fb HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], unsupported),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 1\r\n\r\nx"[..], unsupported),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\nExpect: 100-continue\r\nContent-Length: 0, 0\r\n\r\n"[..], protocol),
        ][..],
        &[
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 262145\r\n\r\n"[..], limit),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 999999999999999999999999999\r\n\r\n"[..], limit),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 3\r\n\r\nab"[..], protocol),
            (&b"POST / HTTP/1.1\r\nHost: a.test\r\n\r\nabc"[..], protocol),
            (&b"GET / HTTP/1.1\r\nHost: a.test\r\n\r\nGET /other HTTP/1.1\r\nHost: a.test\r\n\r\n"[..], protocol),
        ][..],
    ] {
        limits::reset_server_rate();
        for &(input, error) in group {
            reject(&runtime, server, port, input, error);
        }
    }
    const CHUNKED: &[u8] = b"POST / HTTP/1.1\r\nHost: a.test\r\nTransfer-Encoding: chunked\r\n";
    limits::reset_server_rate();
    for (body, error) in [
        (&b"\r\nG\r\n"[..], protocol),
        (&b"\r\n1;fixture=x\r\na\r\n0\r\n\r\n"[..], protocol),
        (&b"\r\n2\r\na"[..], protocol),
        (&b"\r\n1\r\na\n0\r\n\r\n"[..], protocol),
        (&b"\r\n1\r\na\r\n"[..], protocol),
        (&b"\r\n00\r\n\r\n"[..], protocol),
        (&b"\r\n0\r\nX-Trailer: fixture\r\n\r\n"[..], protocol),
        (&b"Trailer: X-Trailer\r\n\r\n0\r\n\r\n"[..], protocol),
        (&b"\r\n100000000\r\n"[..], limit),
        (&b"\r\n40001\r\n"[..], limit),
    ] {
        reject(&runtime, server, port, &[CHUNKED, body].concat(), error);
    }
    let mut chunks = [CHUNKED, &b"\r\n"[..]].concat();
    chunks.extend(b"1\r\nx\r\n".repeat(1_025));
    reject(&runtime, server, port, &chunks, limit);
    let fields = format!(
        "GET / HTTP/1.1\r\nHost: a.test\r\n{}\r\n",
        "x: y\r\n".repeat(64)
    );
    reject(&runtime, server, port, fields.as_bytes(), limit);
    let field = format!(
        "GET / HTTP/1.1\r\nHost: a.test\r\nx: {}\r\n\r\n",
        "a".repeat(4092)
    );
    reject(&runtime, server, port, field.as_bytes(), limit);
    let target = format!("GET /{} HTTP/1.1\r\nHost: a.test\r\n\r\n", "a".repeat(4096));
    reject(&runtime, server, port, target.as_bytes(), limit);
    let huge_head = format!(
        "GET / HTTP/1.1\r\nHost: a.test\r\n{}\r\n",
        format!("x: {}\r\n", "h".repeat(4_080)).repeat(5)
    );
    reject(&runtime, server, port, huge_head.as_bytes(), limit);
    let peer = send(port, GET);
    let request = next(&runtime, server, 1_000).unwrap();
    runtime
        .server_discard(request, NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(peer).is_empty());
}

/// 低速头、低速正文、同 peer 并发、零就绪队列和旧期限。
fn deadlines_and_queue() {
    limits::verify_server_rate();
    let runtime = runtime();
    let (server, port) = listen(&runtime, "");
    code(next(&runtime, server, 35), TIMEOUT);
    let silent = send(port, b"");
    let start = Instant::now();
    code(next(&runtime, server, 4_000), TIMEOUT);
    assert!(start.elapsed() >= Duration::from_millis(1_900));
    assert!(receive_response(silent).is_empty());
    for prefix in [
        &b"G"[..],
        &b"POST / HTTP/1.1\r\nHost: a.test\r\nContent-Length: 2048\r\n\r\nx"[..],
    ] {
        let peer = send(port, prefix);
        let mut writer = peer.try_clone().unwrap();
        thread::scope(|scope| {
            scope.spawn(move || {
                for _ in 0..9 {
                    thread::sleep(Duration::from_millis(125));
                    if writer.write_all(b"x").is_err() {
                        break;
                    }
                }
            });
            let start = Instant::now();
            code(next(&runtime, server, 4_000), TIMEOUT);
            assert!(start.elapsed() < Duration::from_millis(2_000));
            assert!(receive_response(peer).is_empty());
        });
    }

    let idle: Vec<_> = (0..4).map(|_| send(port, b"G")).collect();
    let overflow = send(port, b"G");
    code(next(&runtime, server, 2_000), "HTTP_LIMIT_EXCEEDED");
    assert_eq!(limits::server_snapshot(), [1, 4]);
    assert!(receive_response(overflow).is_empty());
    runtime
        .server_close(server, NET, run(&mut || Ok(())))
        .unwrap();
    for peer in idle {
        assert!(receive_response(peer).is_empty());
    }
    let slots: Vec<_> = (0..32)
        .map(|_| limits::server_connection_slot().unwrap())
        .collect();
    code(
        limits::server_connection_slot().map_err(Into::into),
        "HTTP_LIMIT_EXCEEDED",
    );
    drop(slots);

    let (server, port) = listen(&runtime, "");
    let partial = send(port, b"GET /old");
    let first = send(port, GET);
    let request = next(&runtime, server, 220).unwrap();
    let queued = send(port, GET);
    let accept = count(Event::Accept);
    code(next(&runtime, server, 200), "HTTP_STATE");
    assert_eq!(count(Event::Accept), accept);
    runtime
        .server_discard(request, NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(first).is_empty());
    thread::sleep(Duration::from_millis(240));
    code(next(&runtime, server, 1_000), TIMEOUT);
    assert!(receive_response(partial).is_empty());
    let request = next(&runtime, server, 1_000).unwrap();
    runtime
        .server_discard(request, NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(queued).is_empty());
}

/// 根中断、主动关闭及跨线程有序停机的真实连接观测。
fn cancellation_and_drain() {
    let runtime = runtime();
    let (server, port) = listen(&runtime, "");
    let peer = send(port, b"GET /");
    let signal = RuntimeCancellation::default();
    let waiting = AtomicBool::new(false);
    thread::scope(|scope| {
        scope.spawn(|| {
            let stop = Instant::now() + Duration::from_secs(2);
            while !waiting.load(Ordering::Acquire) && Instant::now() < stop {
                thread::sleep(Duration::from_millis(1));
            }
            signal.cancel();
        });
        let read = count(Event::Read);
        let mut check = || {
            if signal.is_cancelled() {
                return Err(CANCELLED);
            }
            if count(Event::Read) > read {
                waiting.store(true, Ordering::Release);
            }
            Ok(())
        };
        code(
            runtime.server_next(
                server,
                4_000,
                NET,
                Run {
                    wake: Some(&signal),
                    prepare: None,
                    handlers: None,
                    ..run(&mut check)
                },
            ),
            CANCELLED,
        );
    });
    assert!(receive_response(peer).is_empty());
    assert_eq!(limits::server_snapshot(), [0, 0]);
    runtime
        .server_close(server, NET, run(&mut || Err(CANCELLED)))
        .unwrap_err();

    let (server, port) = listen(&runtime, "");
    let peer = send(port, GET);
    let signal = RuntimeCancellation::default();
    let request = runtime
        .server_next(
            server,
            2_000,
            NET,
            Run {
                wake: Some(&signal),
                prepare: None,
                handlers: None,
                ..run(&mut || Ok(()))
            },
        )
        .unwrap();
    signal.cancel();
    assert!(receive_response(peer).is_empty());
    code(
        runtime.server_checkpoint(request, run(&mut || Err(CANCELLED))),
        CANCELLED,
    );

    let runtime = self::runtime();
    let (server, port) = listen(&runtime, "");
    let partial = send(port, b"GET /half");
    let peer = send(port, GET);
    let request = next(&runtime, server, 2_000).unwrap();
    let shutdown = Arc::clone(&runtime.drain);
    thread::spawn(move || shutdown.start()).join().unwrap();
    assert!(receive_response(partial).is_empty());
    assert_eq!(limits::server_snapshot(), [0, 1]);
    code(next(&runtime, server, 500), "HTTP_STATE");
    runtime
        .server_checkpoint(request, run(&mut || Ok(())))
        .unwrap();
    runtime
        .server_reply(request, 200, &[], b"drained", NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(peer).ends_with(b"drained"));
    runtime.drain.finish();

    for timeout in [220, 5_000] {
        let runtime = self::runtime();
        let (server, port) = listen(&runtime, "");
        let peer = send(port, GET);
        let request = next(&runtime, server, timeout).unwrap();
        let drain = Arc::clone(&runtime.drain);
        let start = Instant::now();
        thread::spawn(move || drain.finish()).join().unwrap();
        assert!(
            start.elapsed() < Duration::from_millis(if timeout == 220 { 1_000 } else { 2_750 })
        );
        assert_eq!(limits::server_snapshot(), [0, 0]);
        assert!(receive_response(peer).is_empty());
        code(
            runtime.server_checkpoint(request, run(&mut || Ok(()))),
            TIMEOUT,
        );
        code(
            runtime.server_reply(request, 200, &[], &[], NET, run(&mut || Ok(()))),
            TIMEOUT,
        );
    }

    let runtime = self::runtime();
    let (server, port) = listen(&runtime, "");
    let peer = send(port, GET);
    let request = next(&runtime, server, 2_000).unwrap();
    runtime
        .server_close(server, NET, run(&mut || Ok(())))
        .unwrap();
    assert!(receive_response(peer).is_empty());
    code(
        runtime.request_method(request, run(&mut || Ok(()))),
        "X06-RUNTIME-025",
    );

    let (server, port) = listen(&runtime, "");
    let peer = send(port, GET);
    let request = next(&runtime, server, 2_000).unwrap();
    let writes = count(Event::Write);
    let mut control = || {
        if count(Event::Write) == writes {
            Ok(())
        } else {
            Err("X06-RUNTIME-027")
        }
    };
    code(
        runtime.server_reply(
            request,
            200,
            &[],
            b"not-yet-written",
            NET,
            run(&mut control),
        ),
        "X06-RUNTIME-027",
    );
    assert_eq!(count(Event::Write), writes + 1);
    assert_eq!(
        receive_response(peer),
        b"HTTP/1.1 200 OK\r\nConnection: close\r\nContent-Length: 15\r\n\r\n"
    );

    let (server, port) = listen(&runtime, "");
    let peer = send(port, b"GET /");
    let end = Instant::now() + Duration::from_millis(100);
    let mut control = || {
        if Instant::now() >= end {
            Err("X09-DRIVER-002")
        } else {
            Ok(())
        }
    };
    code(
        runtime.server_next(
            server,
            2_000,
            NET,
            Run {
                deadline: Some(end),
                ..run(&mut control)
            },
        ),
        "X09-DRIVER-002",
    );
    assert!(receive_response(peer).is_empty());
}
