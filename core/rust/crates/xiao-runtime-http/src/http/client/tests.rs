//! B8-1 的精确验收入口。所有对端均在回环地址。

use std::cell::Cell;
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, TcpListener, TcpStream, UdpSocket};

use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CAPABILITY_NETWORK};

use super::*;

/// 回环 DNS 对端及解析快照核对。
mod resolver;
/// 容量、速率和物化边界检查。
mod resources;
/// 固定测试证书和真实 TCP TLS 对端。
mod tls_peer;
/// 独占升级连接的 RFC 6455 互操作与拒绝矩阵。
mod websocket;

/// 明文请求所需的最小能力。
const NET: u64 = CAPABILITY_NETWORK;
/// TLS 请求所需的最小能力。
const TLS: u64 = NET | CAPABILITY_CLOCK | CAPABILITY_CRYPTO;
/// 可复用的固定空响应。
const CLEAN: &[u8] = b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n";
/// 入站 framing 或语法错误。
const PROTOCOL: &str = "HTTP_PROTOCOL";
/// 冻结资源限额错误。
const LIMIT: &str = "HTTP_LIMIT_EXCEEDED";
/// 协议子集拒绝错误。
const UNSUPPORTED: &str = "HTTP_UNSUPPORTED";
/// 出站语义拒绝错误。
const INVALID: &str = "HTTP_INVALID_INPUT";
/// HTTP 的本地期限错误。
const TIMEOUT: &str = "HTTP_TIMEOUT";
/// 缺位的既有 Runtime 错误。
const CAPABILITY: &str = "X06-RUNTIME-026";
/// 根显式取消的原始身份。
const ROOT_CANCEL: &str = "X09-DRIVER-001";
/// 根运行期限的原始身份。
const ROOT_DEADLINE: &str = "X09-DRIVER-002";
/// 子任务取消的原始身份。
const CHILD_CANCEL: &str = "X06-RUNTIME-027";

/// 用固定中断身份运行客户端回归。
type Outcome<T> = Result<T, &'static str>;

/// 测试线程内统计的宿主入口及取消事件。
#[derive(Clone, Copy)]
pub(in crate::http) enum Event {
    Resolver,
    DnsCancelled,
    Dial,
    Socket,
    Poll,
    Wake,
    Read,
    Write,
    Tls,
    Bind,
    Accept,
    OpeningWait,
}

thread_local! {
    static EVENTS: Cell<[usize; 12]> = const { Cell::new([0; 12]) };
    static RESOLVER_SOCKET: Cell<Option<host::Socket>> = const { Cell::new(None) };
    static PEAK_SOCKET_BYTES: Cell<usize> = const { Cell::new(0) };
    static MISMATCH_PEER: Cell<bool> = const { Cell::new(false) };
}

/// 仅在当前测试线程模拟下一次宿主 peer 查询返回错误端口。
pub(in crate::http) fn reported_peer(mut actual: SocketAddr) -> SocketAddr {
    if MISMATCH_PEER.replace(false) {
        actual.set_port(0);
    }
    actual
}

/// 观测 c-ares 真实的描述符，供清退后检查。
pub(super) fn remember_resolver_socket(socket: host::Socket) {
    RESOLVER_SOCKET.set(Some(socket));
}

/// 记录客户端真实 socket 选项之和。
pub(super) fn record_buffers(buffers: host::BufferBytes) {
    let bytes = buffers.rcvbuf + buffers.sndbuf;
    PEAK_SOCKET_BYTES.set(PEAK_SOCKET_BYTES.get().max(bytes));
}

/// 按事件累计测试线程的调用量。
pub(in crate::http) fn observe(event: Event) {
    let mut events = EVENTS.get();
    events[event as usize] += 1;
    EVENTS.set(events);
}

/// 读取单个宿主观测事件的计数。
pub(in crate::http) fn count(event: Event) -> usize {
    EVENTS.get()[event as usize]
}

/// 创建使用宿主单调时钟的请求。
fn runtime() -> HttpRuntime {
    HttpRuntime::new(Arc::new(TimeContext::host()), Arc::default())
}

/// 把测试检查点接到真实客户端运行控制。
fn run(
    checkpoint: &mut dyn FnMut() -> std::result::Result<(), &'static str>,
) -> Run<'_, &'static str> {
    Run {
        checkpoint,
        deadline: None,
        wake: None,
        prepare: None,
        handlers: None,
    }
}

/// 使用默认预算生成最小请求。
fn get(url: &str) -> Request<'_> {
    Request {
        method: "GET",
        url,
        headers: crate::http::HeaderInput::Pairs(&[]),
        body: crate::http::BodyInput::Bytes(&[]),
        timeout_ms: 3_000,
    }
}

/// 给夹具取得一个新 client。
fn open(runtime: &HttpRuntime) -> HttpClient {
    runtime.client_open(run(&mut || Ok(()))).unwrap()
}

/// 验收正常响应释放。
fn clear(runtime: &HttpRuntime, response: HttpResponse) {
    runtime
        .response_close(response, run(&mut || Ok(())))
        .unwrap();
}

/// 按 Runtime 错误身份或原中断身份检验结果。
fn code<T>(result: Outcome<T>, expected: &str) {
    match result {
        Err(Failure::Runtime(error)) => assert_eq!(error.code(), expected),
        Err(Failure::Interrupted(error)) => assert_eq!(error, expected),
        Ok(_) => panic!("错误预期为 {expected}，实际成功"),
    }
}

/// 只创建 IPv4 回环明文或 TLS 夹具。
fn listener() -> TcpListener {
    TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap()
}

/// 限时接受回环连接并对夹具设置截止。
fn checked_accept(listener: &TcpListener) -> TcpStream {
    listener.set_nonblocking(true).unwrap();
    let end = Instant::now() + Duration::from_secs(4);
    let stream = loop {
        match listener.accept() {
            Ok((stream, peer)) => {
                assert!(peer.ip().is_loopback());
                break stream;
            }
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                assert!(Instant::now() < end, "回环夹具未接受到连接");
                thread::sleep(Duration::from_millis(2));
            }
            Err(error) => panic!("回环监听失败 {:?}", error.kind()),
        }
    };
    stream.set_nonblocking(false).unwrap();
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
        .set_write_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    stream
}

/// 在有界回环夹具中收完发送头。
fn request_head(reader: &mut impl Read) -> Vec<u8> {
    let mut head = Vec::new();
    while !head.ends_with(b"\r\n\r\n") {
        assert!(head.len() < protocol::HEAD);
        let mut byte = [0];
        reader.read_exact(&mut byte).unwrap();
        head.push(byte[0]);
    }
    head
}

/// 确认对端观察到套接字清退。
fn peer_closed(reader: &mut impl Read) {
    match reader.read(&mut [0]) {
        Ok(0) => {}
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::ConnectionReset | io::ErrorKind::ConnectionAborted
            ) => {}
        _ => panic!("拒绝或关闭之后对端仍可读"),
    }
}

/// 在独立夹具线程上比较真实请求与客户端结果。
fn with_peer<T>(peer: impl FnOnce(TcpStream) + Send, client: impl FnOnce(&str) -> T) -> T {
    let server = listener();
    let url = format!("http://{}", server.local_addr().unwrap());
    thread::scope(|scope| {
        let peer = scope.spawn(|| peer(checked_accept(&server)));
        let result = client(&url);
        peer.join().unwrap();
        result
    })
}

/// 依次运行回环正负例并核对进程资源归零。
#[test]
fn b8_1_http_client() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    preflight();
    positive_and_reuse();
    framing();
    time_and_cancel();
    handles_and_limits();
    resolver::verify();
    mismatched_peer();
    println!("N10 peer-mismatch dial=closed checkout=closed");
    tls_peer::verify();
    resources::verify();
    assert!((1..=512 * 1_024).contains(&PEAK_SOCKET_BYTES.get()));
    println!("socket-buffer-peak={}", PEAK_SOCKET_BYTES.get());
    assert_eq!(limits::snapshot(), before);
}

/// N10：拨号及 checkout 的 peer 不匹配均在写入或发布前关闭。
fn mismatched_peer() {
    for pooled in [false, true] {
        let runtime = runtime();
        let client = open(&runtime);
        with_peer(
            |mut socket| {
                if pooled {
                    request_head(&mut socket);
                    socket.write_all(CLEAN).unwrap();
                }
                peer_closed(&mut socket);
            },
            |url| {
                if pooled {
                    let response = runtime
                        .request(client, get(url), NET, run(&mut || Ok(())))
                        .unwrap();
                    clear(&runtime, response);
                    assert_eq!(pool::count(runtime.owner.request), 1);
                }
                let writes = count(Event::Write);
                let dials = count(Event::Dial);
                MISMATCH_PEER.set(true);
                code(
                    runtime.request(client, get(url), NET, run(&mut || Ok(()))),
                    "HTTP_TARGET_DENIED",
                );
                assert!(!MISMATCH_PEER.get());
                assert_eq!(count(Event::Write), writes);
                assert_eq!(count(Event::Dial) - dials, usize::from(!pooled));
                assert_eq!(pool::count(runtime.owner.request), 0);
                assert_eq!(runtime.pending_responses.get(), 0);
                assert!(runtime.responses.borrow().iter().all(Option::is_none));
            },
        );
    }
}

/// N08、N11 与入口错误优先级。
fn preflight() {
    let runtime = runtime();
    let client = open(&runtime);
    let server = listener();
    server.set_nonblocking(true).unwrap();
    let url = format!("http://{}", server.local_addr().unwrap());
    let events = EVENTS.get();
    for (mask, tls, name) in [
        (0, false, "network"),
        (0, true, "network"),
        (NET, true, "clock"),
        (NET | CAPABILITY_CLOCK, true, "crypto"),
    ] {
        let mut interrupted = || Err(ROOT_CANCEL);
        let result = if tls {
            runtime.request_tls(
                client,
                get("https://fixture.xiao.test"),
                mask,
                run(&mut interrupted),
            )
        } else {
            runtime.request(client, get(&url), mask, run(&mut interrupted))
        };
        let Err(Failure::Runtime(error)) = result else {
            panic!("能力拒绝未优先于取消")
        };
        assert_eq!(error.code(), CAPABILITY);
        assert!(format!("{error:?}").contains(name));
    }
    for url in [
        "HTTP://fixture.xiao.test/",
        "http:///",
        "http://fixture.xiao.test:",
        "http://fixture.xiao.test:080/",
        "http://fixture.xiao.test:0/",
        "http://fixture.xiao.test:65536/",
        "http://fixture.xiao.test:+80/",
        "http://fixture.xiao.test./",
        "http://fixture..test/",
        "http://xn--example.test/",
        "http://例.test/",
        "http://127.00.0.1/",
        "http://[2001:DB8::1]/",
        "http://[2001:db8:0:0:0:0:0:1]/",
        "http://[fe80::1%1]/",
        "http://[::ffff:127.0.0.1]/",
        "http://fixture.xiao.test/%2f",
        "http://fixture.xiao.test/%5C",
        "http://fixture.xiao.test/%25",
        "http://fixture.xiao.test/%2e%2e/",
        "http://fixture.xiao.test/%ff",
        "http://fixture.xiao.test/%7f",
        "http://fixture.xiao.test/?q=%0d",
        "http://fixture.xiao.test/?q=%z0",
        "http://fixture.xiao.test/#x",
        "http://fixture.xiao.test/a\\b",
        "http://fixture%2exiao.test/",
        "http://userinfo-proof@fixture.xiao.test/",
    ] {
        code(
            runtime.request(client, get(url), NET, run(&mut || Ok(()))),
            INVALID,
        );
    }
    code(
        runtime.request_tls(client, get("https://127.0.0.1/"), TLS, run(&mut || Ok(()))),
        INVALID,
    );
    let too_long = "x".repeat(4_096);
    code(
        runtime.request(
            client,
            get(&format!("{url}/{too_long}")),
            NET,
            run(&mut || Ok(())),
        ),
        LIMIT,
    );
    for method in ["CONNECT", "TRACE", "get", "GET ", ""] {
        code(
            runtime.request(
                client,
                Request {
                    method,
                    ..get(&url)
                },
                NET,
                run(&mut || Ok(())),
            ),
            INVALID,
        );
    }
    for timeout_ms in [i64::MIN, 0, 30_001] {
        code(
            runtime.request(
                client,
                Request {
                    timeout_ms,
                    ..get(&url)
                },
                NET,
                run(&mut || Ok(())),
            ),
            INVALID,
        );
    }
    let marker = "sensitive-fixture";
    let bad = [
        vec![
            ("Authorization", marker),
            ("Cookie", marker),
            ("X-Invalid", "\r\n"),
        ],
        vec![("hOsT", marker)],
        vec![("Content-Length", "0")],
        vec![("Transfer-Encoding", "chunked")],
        vec![("Connection", "close")],
        vec![("Keep-Alive", "timeout=1")],
        vec![("Expect", "100-continue")],
        vec![("proxy-authorization", marker)],
        vec![("cookie", marker), ("Cookie", marker)],
    ];
    for headers in bad {
        let failed = runtime.request(
            client,
            Request {
                method: "POST",
                headers: crate::http::HeaderInput::Pairs(&headers),
                body: crate::http::BodyInput::Bytes(marker.as_bytes()),
                ..get(&url)
            },
            NET,
            run(&mut || Ok(())),
        );
        let debug = format!("{failed:?}");
        assert!(!debug.contains(marker));
        code(failed, INVALID);
    }
    let failed = runtime.request(
        client,
        get("http://userinfo-proof@fixture.xiao.test/"),
        NET,
        run(&mut || Ok(())),
    );
    assert!(!format!("{failed:?}").contains("userinfo-proof"));
    code(failed, INVALID);
    code(
        runtime.request(
            client,
            Request {
                body: crate::http::BodyInput::Bytes(b"x"),
                ..get(&url)
            },
            NET,
            run(&mut || Ok(())),
        ),
        INVALID,
    );
    code(
        runtime.request(
            client,
            Request {
                method: "POST",
                body: crate::http::BodyInput::Bytes(&vec![0; protocol::BODY + 1]),
                ..get(&url)
            },
            NET,
            run(&mut || Ok(())),
        ),
        LIMIT,
    );
    let raw_ows = " ".repeat(protocol::FIELD_LINE);
    code(
        runtime.request(
            client,
            Request {
                headers: crate::http::HeaderInput::Pairs(&[("X-A", &raw_ows)]),
                ..get(&url)
            },
            NET,
            run(&mut || Ok(())),
        ),
        LIMIT,
    );
    assert_eq!(EVENTS.get(), events);
    assert!(matches!(server.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));
}

/// 实际请求字节、完整响应、原始 3xx、作用域和同 TCP 复用。
fn positive_and_reuse() {
    let runtime = runtime();
    let client = open(&runtime);
    let dials = count(Event::Dial);
    let materialized = with_peer(
        |mut stream| {
            let head = request_head(&mut stream);
            assert!(head.starts_with(b"POST //x/%E4%B8%AD/?q=+%25 HTTP/1.1\r\nHost: 127.0.0.1:"));
            assert!(
                head.windows(19)
                    .any(|line| line == b"Content-Length: 4\r\n")
            );
            assert!(
                head.windows(22)
                    .any(|line| line == b"Authorization: token\r\n")
            );
            let mut body = [0; 4];
            stream.read_exact(&mut body).unwrap();
            assert_eq!(&body, b"data");
            stream.write_all(b"HTTP/1.1 302 Found\r\nLocation: http://fixture.invalid/\r\nZ: last\r\nSet-Cookie: a=1\r\nset-cookie: b=2\r\nA: first\r\nContent-Encoding: gzip\r\nTransfer-Encoding: Chunked\r\nKeep-Alive: timeout=1\r\n\r\n2\r\nab\r\n").unwrap();
            stream.write_all(b"1\r\nc\r\n0\r\n\r\n").unwrap();
            let head = request_head(&mut stream);
            assert!(head.starts_with(b"HEAD /?next=1 HTTP/1.1\r\n"));
            assert!(!head.windows(13).any(|part| part == b"Authorization"));
            assert!(!head.windows(6).any(|part| part == b"Cookie"));
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 262144\r\n\r\n")
                .unwrap();
            peer_closed(&mut stream);
        },
        |base| {
            let url = format!("{base}//x/%E4%B8%AD/?q=+%25");
            let response = runtime
                .request(
                    client,
                    Request {
                        method: "POST",
                        url: &url,
                        headers: crate::http::HeaderInput::Pairs(&[
                            ("Authorization", " \ttoken\t "),
                            ("Cookie", "c=1"),
                        ]),
                        body: crate::http::BodyInput::Bytes(b"data"),
                        timeout_ms: 3_000,
                    },
                    NET,
                    run(&mut || Ok(())),
                )
                .unwrap();
            assert_eq!(
                runtime
                    .response_status(response, run(&mut || Ok(())))
                    .unwrap(),
                302
            );
            assert_eq!(
                runtime
                    .response_body(response, run(&mut || Ok(())))
                    .unwrap(),
                b"abc"
            );
            let headers = runtime
                .response_headers(response, run(&mut || Ok(())))
                .unwrap();
            assert_eq!(
                headers
                    .iter()
                    .map(|(name, _)| name.as_str())
                    .collect::<Vec<_>>(),
                [
                    "a",
                    "content-encoding",
                    "location",
                    "set-cookie",
                    "set-cookie",
                    "z"
                ]
            );
            assert_eq!((&headers[3].1[..], &headers[4].1[..]), ("a=1", "b=2"));
            let other = runtime
                .request(
                    client,
                    Request {
                        method: "HEAD",
                        ..get(&format!("{base}?next=1"))
                    },
                    NET,
                    run(&mut || Ok(())),
                )
                .unwrap();
            assert!(
                runtime
                    .response_body(other, run(&mut || Ok(())))
                    .unwrap()
                    .is_empty()
            );
            clear(&runtime, other);
            assert_eq!(pool::count(runtime.owner.request), 1);
            runtime
                .client_close(client, NET, run(&mut || Ok(())))
                .unwrap();
            response
        },
    );
    assert_eq!(count(Event::Dial) - dials, 1);
    assert_eq!(pool::count(runtime.owner.request), 0);
    assert_eq!(
        runtime
            .response_status(materialized, run(&mut || Ok(())))
            .unwrap(),
        302
    );
    clear(&runtime, materialized);
    runtime
        .client_close(client, NET, run(&mut || Ok(())))
        .unwrap();
    code(
        runtime.request(client, get("http://127.0.0.1/"), NET, run(&mut || Ok(()))),
        "X06-RUNTIME-025",
    );
}

/// N01–N07 的原始帧、优先级和发布边界。N08/N11 在 preflight，N09 在 tls_peer。
fn framing() {
    let runtime = runtime();
    let client = open(&runtime);
    let mut cases: Vec<(&str, Vec<u8>, &str)> = [
        ("N01", "HTTP/1.1 200 OK\r\nHost: fixture.test\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nContent-Length: 1\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nContent-Length: 0\r\nTransfer-Encoding: chunked\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nContent-Length: 0, 0\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nContent-Length: +1\r\n\r\n", PROTOCOL),
        ("N02", "HTTP/1.1 200 OK\r\nContent-Length: 01\r\n\r\n", PROTOCOL),
        ("N03", "HTTP/1.1 200 OK\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N03", "\r\nHTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N03", "HTTP/1.1 200 OK\r\nX: x\r\n y\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N03", "HTTP/1.1 200 OK\r\nContent-Length : 0\r\n\r\n", PROTOCOL),
        ("N03", "HTTP/1.1 200 OK\r\nX: x\u{0001}\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n1;x=y\r\nA\r\n0\r\n\r\n", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\nX: y\r\n\r\n", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\nTrailer: X\r\n\r\n", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0A ", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n00\r\n\r\n", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n0\r\n", PROTOCOL),
        ("N04", "HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n100000000\r\n", LIMIT),
        ("N05", "HTTP/1.1 200 OK\r\nContent-Length: 99999999999999999999\r\n\r\n", LIMIT),
        ("N06", "HTTP/1.0 200 OK\r\nContent-Length: 0\r\n\r\n", UNSUPPORTED),
        ("N06", "HTTP/1.1 101 Upgrade\r\nUpgrade: x\r\n\r\n", UNSUPPORTED),
        ("N06", "HTTP/1.1 200 OK\r\nExpect: 100-continue\r\nContent-Length: 999999\r\n\r\n", UNSUPPORTED),
        ("N06", "HTTP/1.1 200 OK\r\nExpect: 100-continue\r\nContent-Length: 0\r\nContent-Length: 1\r\n\r\n", PROTOCOL),
        ("N07", "HTTP/1.1 204 No Content\r\nContent-Length: 0\r\n\r\n", PROTOCOL),
        ("N07", "HTTP/1.1 205 Reset\r\nContent-Length: 1\r\n\r\n", PROTOCOL),
        ("N07", "HTTP/1.1 204 No Content\r\n\r\nx", PROTOCOL),
        ("N07", "HTTP/1.1 200 OK\r\n\r\nbody", PROTOCOL),
        ("N07", "HTTP/1.1 200 OK\r\nContent-Length: 2\r\n\r\nx", PROTOCOL),
        ("N07", "HTTP/1.1 200 OK\r\nContent-Length: 0\r\n\r\nx", PROTOCOL),
    ].into_iter().map(|(n, bytes, error)| (n, bytes.as_bytes().to_vec(), error)).collect();
    let over_fields = format!(
        "HTTP/1.1 200 OK\r\n{}Content-Length: 0\r\n\r\n",
        "X: y\r\n".repeat(64)
    );
    cases.push(("N05", over_fields.into_bytes(), LIMIT));
    for (index, (case, bytes, expected)) in cases.into_iter().enumerate() {
        let target = listener();
        let url = format!("http://{}", target.local_addr().unwrap());
        // 同主机的夹具接近速率上限时等下一个固定窗口。
        if index == 24 {
            thread::sleep(Duration::from_secs(1));
        }
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let mut socket = checked_accept(&target);
                request_head(&mut socket);
                socket.write_all(&bytes).unwrap();
                socket.shutdown(std::net::Shutdown::Write).unwrap();
                peer_closed(&mut socket);
            });
            let result = runtime.request(client, get(&url), NET, run(&mut || Ok(())));
            match result {
                Err(Failure::Runtime(error)) => {
                    assert_eq!(error.code(), expected, "{case} {index}")
                }
                _ => panic!("{case} {index} 未以预期的协议错误拒绝"),
            }
            assert_eq!(pool::count(runtime.owner.request), 0);
            assert_eq!(runtime.pending_responses.get(), 0);
            assert!(runtime.responses.borrow().iter().all(Option::is_none));
            peer.join().unwrap();
        });
    }
}

/// 等待读取时的根取消、子任务取消、根截止与阶段进度窗。
fn time_and_cancel() {
    let runtime = runtime();
    let client = open(&runtime);
    for (signal, expected) in [
        (Some(ROOT_CANCEL), ROOT_CANCEL),
        (Some(CHILD_CANCEL), CHILD_CANCEL),
        (None, ROOT_DEADLINE),
    ] {
        let token = xiao_runtime::RuntimeCancellation::default();
        let root = Instant::now() + Duration::from_millis(300);
        with_peer(
            |mut stream| {
                request_head(&mut stream);
                thread::sleep(Duration::from_millis(20));
                if signal.is_some() {
                    token.cancel();
                }
                peer_closed(&mut stream);
            },
            |url| {
                let mut check = || {
                    if let Some(signal) = signal.filter(|_| token.is_cancelled()) {
                        Err(signal)
                    } else if Instant::now() >= root {
                        Err(ROOT_DEADLINE)
                    } else {
                        Ok(())
                    }
                };
                let run = Run {
                    checkpoint: &mut check,
                    deadline: Some(root),
                    wake: signal.map(|_| &token),
                    prepare: None,
                    handlers: None,
                };
                code(runtime.request(client, get(url), NET, run), expected);
            },
        );
        assert_eq!(pool::count(runtime.owner.request), 0);
    }
    for (timeout_ms, partial) in [
        (150, None),
        (
            3_000,
            Some(&b"HTTP/1.1 200 OK\r\nContent-Length: 3\r\n\r\nx"[..]),
        ),
    ] {
        with_peer(
            |mut stream| {
                request_head(&mut stream);
                if let Some(bytes) = partial {
                    stream.write_all(bytes).unwrap();
                }
                peer_closed(&mut stream);
            },
            |url| {
                let begin = Instant::now();
                code(
                    runtime.request(
                        client,
                        Request {
                            timeout_ms,
                            ..get(url)
                        },
                        NET,
                        run(&mut || Ok(())),
                    ),
                    TIMEOUT,
                );
                assert!(begin.elapsed() < Duration::from_secs(2));
            },
        );
    }
    let drain = Arc::clone(&runtime.drain);
    with_peer(
        |mut stream| {
            request_head(&mut stream);
            drain.start();
            stream.write_all(CLEAN).unwrap();
            peer_closed(&mut stream);
        },
        |url| {
            let response = runtime
                .request(client, get(url), NET, run(&mut || Ok(())))
                .unwrap();
            clear(&runtime, response);
            code(
                runtime.request(client, get(url), NET, run(&mut || Ok(()))),
                "HTTP_STATE",
            );
        },
    );
    assert_eq!(pool::count(runtime.owner.request), 0);
}

/// 句柄归属、代次、响应占用上限和零排队。
fn handles_and_limits() {
    let runtime = runtime();
    let client = open(&runtime);
    let other = HttpRuntime::new(Arc::new(TimeContext::host()), Arc::default());
    code(
        other.request(
            client,
            get("http://127.0.0.1/"),
            0,
            run(&mut || Err(ROOT_CANCEL)),
        ),
        "X06-RUNTIME-025",
    );
    let foreign = thread::spawn(|| thread::current().id()).join().unwrap();
    let mut invalid = client;
    invalid.0.owner.thread = foreign;
    code(
        runtime.request(invalid, get("http://127.0.0.1/"), 0, run(&mut || Ok(()))),
        "X06-RUNTIME-010",
    );
    let clients: Vec<_> = (1..CLIENT_LIMIT).map(|_| open(&runtime)).collect();
    code(runtime.client_open(run(&mut || Ok(()))), LIMIT);
    for value in clients {
        runtime
            .client_close(value, NET, run(&mut || Ok(())))
            .unwrap();
    }
    with_peer(
        |mut stream| {
            for _ in 0..=RESPONSE_LIMIT {
                request_head(&mut stream);
                stream.write_all(CLEAN).unwrap();
            }
            peer_closed(&mut stream);
        },
        |url| {
            let nested = Cell::new(false);
            let mut check = || {
                if runtime.clients.borrow()[client.0.index]
                    .as_ref()
                    .is_some_and(|client| client.active)
                    && !nested.replace(true)
                {
                    code(
                        runtime.request(client, get(url), NET, run(&mut || Ok(()))),
                        "HTTP_STATE",
                    );
                }
                Ok(())
            };
            let mut responses: Vec<_> = (0..RESPONSE_LIMIT)
                .map(|_| {
                    runtime
                        .request(client, get(url), NET, run(&mut check))
                        .unwrap()
                })
                .collect();
            assert!(nested.get());
            let writes = count(Event::Write);
            code(
                runtime.request(client, get(url), NET, run(&mut || Ok(()))),
                LIMIT,
            );
            assert_eq!(count(Event::Write), writes);
            let stale = responses.pop().unwrap();
            clear(&runtime, stale);
            let current = runtime
                .request(client, get(url), NET, run(&mut || Ok(())))
                .unwrap();
            code(
                runtime.response_status(stale, run(&mut || Ok(()))),
                "X06-RUNTIME-025",
            );
            clear(&runtime, stale);
            assert_eq!(
                runtime
                    .response_status(current, run(&mut || Ok(())))
                    .unwrap(),
                200
            );
            clear(&runtime, current);
            for response in responses {
                clear(&runtime, response);
            }
            code(
                runtime.client_close(client, NET, run(&mut || Err(ROOT_CANCEL))),
                ROOT_CANCEL,
            );
        },
    );
    assert_eq!(pool::count(runtime.owner.request), 0);
    let current = open(&runtime);
    runtime
        .client_close(client, NET, run(&mut || Ok(())))
        .unwrap();
    code(
        runtime.request(
            current,
            get("http://127.0.0.1/"),
            NET,
            run(&mut || Err(ROOT_CANCEL)),
        ),
        ROOT_CANCEL,
    );
    for host in [
        "0.0.0.0",
        "224.0.0.1",
        "255.255.255.255",
        "[::]",
        "[ff02::1]",
        "[fe80::1]",
    ] {
        let dials = count(Event::Dial);
        code(
            runtime.request(
                current,
                get(&format!("http://{host}")),
                NET,
                run(&mut || Ok(())),
            ),
            "HTTP_TARGET_DENIED",
        );
        assert_eq!(count(Event::Dial), dials);
    }
}
