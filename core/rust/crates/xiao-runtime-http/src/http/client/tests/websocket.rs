//! WebSocket v1: 使用限时回环对端，所有用例共用 HTTP 的进程资源锁。

use super::*;
use crate::http::{BodyInput, WsAction};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::digest::{SHA1_FOR_LEGACY_USE_ONLY, digest};
use rustls::{ServerConnection, StreamOwned};
use xiao_runtime::RuntimeCancellation;

#[path = "websocket_properties.rs"]
mod properties;
#[path = "websocket_wss.rs"]
mod wss;

const WS: u64 = NET | CAPABILITY_CRYPTO;
const WSS: u64 = NET | CAPABILITY_CLOCK | CAPABILITY_CRYPTO;

fn upgrade(stream: &mut TcpStream, first: &[u8]) {
    upgrade_at(
        stream,
        first,
        &stream.local_addr().unwrap().to_string(),
        "/echo?q=1",
    );
}

fn upgrade_at(stream: &mut TcpStream, first: &[u8], host: &str, target: &str) {
    let mut response = upgrade_head(stream, host, target).into_bytes();
    response.extend_from_slice(b"\r\n");
    response.extend_from_slice(first);
    stream.write_all(&response).unwrap();
}

/// 核对线上请求并生成未附结束空行的 101 头，供边界夹具增补字段。
fn upgrade_head(stream: &mut TcpStream, host: &str, target: &str) -> String {
    let head = String::from_utf8(request_head(stream)).unwrap();
    assert!(head.starts_with(&format!("GET {target} HTTP/1.1\r\nHost: {host}\r\n")));
    assert_eq!(head.lines().count(), 7);
    for field in [
        "Upgrade: websocket",
        "Connection: Upgrade",
        "Sec-WebSocket-Version: 13",
    ] {
        assert_eq!(head.lines().filter(|&line| line == field).count(), 1);
    }
    let key = head
        .lines()
        .find_map(|line| line.strip_prefix("Sec-WebSocket-Key: "))
        .unwrap();
    assert_eq!(STANDARD.decode(key).unwrap().len(), 16);
    let input = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let accept = STANDARD.encode(digest(&SHA1_FOR_LEGACY_USE_ONLY, input.as_bytes()));
    format!(
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: WebSocket\r\nConnection: keep-alive, Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n"
    )
}

fn masked(stream: &mut TcpStream, expected: u8, bytes: &[u8]) {
    let mut header = [0; 2];
    stream.read_exact(&mut header).unwrap();
    let size = match bytes.len() {
        n @ 0..=125 => n as u8,
        126..=65535 => 126,
        _ => 127,
    };
    assert_eq!(header, [expected, 0x80 | size]);
    if size >= 126 {
        let mut length = [0; 8];
        let start = if size == 126 { 6 } else { 0 };
        stream.read_exact(&mut length[start..]).unwrap();
        assert_eq!(u64::from_be_bytes(length), bytes.len() as u64);
    }
    let mut key = [0; 4];
    stream.read_exact(&mut key).unwrap();
    let mut payload = vec![0; bytes.len()];
    stream.read_exact(&mut payload).unwrap();
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte ^= key[index % 4];
    }
    assert_eq!(payload, bytes);
}

fn call(rt: &HttpRuntime, client: HttpClient, action: WsAction<'_>) -> Outcome<RuntimeValue> {
    call_with_mask(rt, client, action, WS)
}

fn call_with_mask(
    rt: &HttpRuntime,
    client: HttpClient,
    action: WsAction<'_>,
    mask: u64,
) -> Outcome<RuntimeValue> {
    rt.ws_call(client, action, 3_000, mask, run(&mut || Ok(())))
}

fn event(rt: &HttpRuntime, client: HttpClient, expected: &[u8]) {
    event_with_mask(rt, client, expected, WS);
}

fn event_with_mask(rt: &HttpRuntime, client: HttpClient, expected: &[u8], mask: u64) {
    let RuntimeValue::Array(array) = call_with_mask(rt, client, WsAction::Receive, mask).unwrap()
    else {
        panic!("expected [int]")
    };
    array
        .with_elements(|values| {
            assert_eq!(values.len(), expected.len());
            for (value, &byte) in values.iter().zip(expected) {
                assert!(matches!(value, RuntimeValue::Int(n) if *n == i64::from(byte)));
            }
        })
        .unwrap();
}

fn connected(peer: impl FnOnce(TcpStream) + Send, test: impl FnOnce(&HttpRuntime, HttpClient)) {
    let before = limits::snapshot();
    with_peer(peer, |url| {
        let rt = runtime();
        let url = format!("{}/echo?q=1", url.replacen("http:", "ws:", 1));
        let client = rt.ws_connect(&url, 3_000, WS, run(&mut || Ok(()))).unwrap();
        let mut open = before;
        open[0] += 1;
        open[4] += 1;
        open[5] += WORK_BYTES;
        assert_eq!(
            limits::snapshot(),
            open,
            "空闲时只持有 client、TCP 和工作内存"
        );
        test(&rt, client);
        call(&rt, client, WsAction::Close).unwrap();
        code(call(&rt, client, WsAction::Receive), "X06-RUNTIME-025");
        assert_eq!(limits::snapshot(), before);
    });
}

/// 读取客户端掩码帧，供 TLS 回环夹具复用 RFC 6455 方向检查。
fn tls_masked<R: Read>(stream: &mut R) -> (u8, Vec<u8>) {
    let mut header = [0; 2];
    stream.read_exact(&mut header).unwrap();
    assert_eq!(header[1] & 0x80, 0x80);
    let length = match header[1] & 0x7f {
        n @ 0..=125 => u64::from(n),
        126 => {
            let mut bytes = [0; 2];
            stream.read_exact(&mut bytes).unwrap();
            u64::from(u16::from_be_bytes(bytes))
        }
        127 => {
            let mut bytes = [0; 8];
            stream.read_exact(&mut bytes).unwrap();
            u64::from_be_bytes(bytes)
        }
        _ => unreachable!("掩码帧长度标志只有 0 到 127"),
    };
    let mut key = [0; 4];
    stream.read_exact(&mut key).unwrap();
    let mut payload = vec![0; usize::try_from(length).unwrap()];
    stream.read_exact(&mut payload).unwrap();
    for (index, byte) in payload.iter_mut().enumerate() {
        *byte ^= key[index % 4];
    }
    (header[0] & 0x0f, payload)
}

/// 写入服务端非掩码帧，随后由客户端按同一帧状态机接收。
fn tls_server_frame<W: Write>(stream: &mut W, opcode: u8, payload: &[u8]) {
    assert!(payload.len() <= 125);
    stream
        .write_all(&[0x80 | opcode, payload.len() as u8])
        .unwrap();
    stream.write_all(payload).unwrap();
    stream.flush().unwrap();
}

/// 在 TLS 回环流上读取 Upgrade 并回复 101，供对端主动关闭场景复用。
fn tls_upgrade<S: Read + Write>(stream: &mut S) {
    let request = String::from_utf8(request_head(stream)).unwrap();
    let key = request
        .lines()
        .find_map(|line| line.strip_prefix("Sec-WebSocket-Key: "))
        .unwrap();
    let input = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let accept = STANDARD.encode(digest(&SHA1_FOR_LEGACY_USE_ONLY, input.as_bytes()));
    write!(
        stream,
        "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
    )
    .unwrap();
    stream.flush().unwrap();
}

#[test]
fn websocket_wss_roundtrip_and_tls_close_notify() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    let server = listener();
    let resolver = resolver::socket();
    let port = server.local_addr().unwrap().port();
    let mut rt = HttpRuntime::new(
        Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
        Arc::default(),
    );
    rt.resolver_server = Some(resolver.local_addr().unwrap());
    rt.tls_roots = Some(tls_peer::roots());
    thread::scope(|scope| {
        let peer = scope.spawn(|| {
            let socket = checked_accept(&server);
            let config = tls_peer::configuration(false, protocol::ALPN.as_bytes());
            let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
            let request = String::from_utf8(request_head(&mut stream)).unwrap();
            assert_eq!(stream.conn.server_name(), Some(tls_peer::NAME));
            assert_eq!(
                stream.conn.alpn_protocol(),
                Some(protocol::ALPN.as_bytes())
            );
            assert_eq!(
                stream.conn.protocol_version(),
                Some(rustls::ProtocolVersion::TLSv1_3)
            );
            assert!(request.starts_with(&format!("GET /echo?q=1 HTTP/1.1\r\nHost: {}:{port}\r\n", tls_peer::NAME)));
            let key = request
                .lines()
                .find_map(|line| line.strip_prefix("Sec-WebSocket-Key: "))
                .unwrap();
            let input = format!("{key}258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
            let accept = STANDARD.encode(digest(&SHA1_FOR_LEGACY_USE_ONLY, input.as_bytes()));
            write!(
                stream,
                "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: {accept}\r\n\r\n"
            )
            .unwrap();
            stream.flush().unwrap();
            assert_eq!(tls_masked(&mut stream), (1, b"hello".to_vec()));
            tls_server_frame(&mut stream, 1, b"world");
            assert_eq!(tls_masked(&mut stream), (2, vec![0, 255]));
            tls_server_frame(&mut stream, 2, &[255, 0]);
            assert_eq!(tls_masked(&mut stream), (9, vec![42]));
            tls_server_frame(&mut stream, 10, &[42]);
            stream.write_all(&[0x01, 4]).unwrap();
            stream.write_all(b"frag").unwrap();
            stream.write_all(&[0x80, 6]).unwrap();
            stream.write_all(b"mented").unwrap();
            stream.flush().unwrap();
            assert_eq!(tls_masked(&mut stream), (8, 1000u16.to_be_bytes().to_vec()));
            tls_server_frame(&mut stream, 8, &1000u16.to_be_bytes());
            stream.conn.send_close_notify();
            stream.flush().unwrap();
            assert_eq!(stream.read(&mut [0]).unwrap(), 0);
        });
        let dns = scope
            .spawn(|| resolver::answer(&resolver, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()]));
        let url = format!("wss://{}:{port}/echo?q=1", tls_peer::NAME);
        let client = rt
            .ws_connect(&url, 3_000, WSS, run(&mut || Ok(())))
            .unwrap();
        // 已建立的 WSS 句柄同样要求 clock；缺位不发送任何帧，也不关闭连接。
        code(call_with_mask(&rt, client, WsAction::Close, WS), CAPABILITY);
        code(
            call_with_mask(&rt, client, WsAction::Text("x"), NET | CAPABILITY_CLOCK),
            CAPABILITY,
        );
        call_with_mask(&rt, client, WsAction::Text("hello"), WSS).unwrap();
        event_with_mask(&rt, client, b"\x01world", WSS);
        call_with_mask(
            &rt,
            client,
            WsAction::Binary(BodyInput::Bytes(&[0, 255])),
            WSS,
        )
        .unwrap();
        event_with_mask(&rt, client, b"\x02\xff\0", WSS);
        call_with_mask(&rt, client, WsAction::Ping(BodyInput::Bytes(&[42])), WSS).unwrap();
        event_with_mask(&rt, client, b"\x0a*", WSS);
        event_with_mask(&rt, client, b"\x01fragmented", WSS);
        call_with_mask(&rt, client, WsAction::Close, WSS).unwrap();
        peer.join().unwrap();
        dns.join().unwrap();
    });
    assert_eq!(limits::snapshot(), before);
}

#[test]
fn websocket_wss_rejects_wrong_name_and_alpn() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    let http = protocol::ALPN.as_bytes();
    let ready = tls_peer::READY_MS;
    for (host, alpn, trusted, old, wall) in [
        ("wrong.xiao.test", http, true, false, ready),
        (tls_peer::NAME, b"h2".as_slice(), true, false, ready),
        (tls_peer::NAME, b"".as_slice(), true, false, ready),
        (tls_peer::NAME, http, false, false, ready),
        (tls_peer::NAME, http, true, true, ready),
        (tls_peer::NAME, http, true, false, tls_peer::EXPIRED_MS),
    ] {
        let server = listener();
        let resolver = resolver::socket();
        let port = server.local_addr().unwrap().port();
        let mut rt = HttpRuntime::new(
            Arc::new(TimeContext::host_with_test_wall(wall)),
            Arc::default(),
        );
        rt.resolver_server = Some(resolver.local_addr().unwrap());
        rt.tls_roots = trusted.then(tls_peer::roots);
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let socket = checked_accept(&server);
                let config = tls_peer::configuration(old, alpn);
                let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
                let _ = stream.read(&mut [0; 1]);
            });
            let dns =
                scope.spawn(|| resolver::answer(&resolver, host, &[Ipv4Addr::LOCALHOST.into()]));
            let url = format!("wss://{host}:{port}/");
            code(
                rt.ws_connect(&url, 3_000, WSS, run(&mut || Ok(()))),
                "HTTP_TLS_FAILED",
            );
            peer.join().unwrap();
            dns.join().unwrap();
        });
        assert_eq!(limits::snapshot(), before);
    }
}

#[test]
fn websocket_wss_peer_close_drains_tls_and_rejects_truncated_notify() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();

    // 对端先发 Close：客户端应答并交付一次，随后完成双向 close_notify。
    {
        let before = limits::snapshot();
        let server = listener();
        let resolver = resolver::socket();
        let port = server.local_addr().unwrap().port();
        let mut rt = HttpRuntime::new(
            Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
            Arc::default(),
        );
        rt.resolver_server = Some(resolver.local_addr().unwrap());
        rt.tls_roots = Some(tls_peer::roots());
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let socket = checked_accept(&server);
                let config = tls_peer::configuration(false, protocol::ALPN.as_bytes());
                let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
                tls_upgrade(&mut stream);
                tls_server_frame(&mut stream, 8, &[0x03, 0xe8, b'b', b'y', b'e']);
                assert_eq!(
                    tls_masked(&mut stream),
                    (8, vec![0x03, 0xe8, b'b', b'y', b'e'])
                );
                stream.conn.send_close_notify();
                stream.flush().unwrap();
                assert_eq!(stream.read(&mut [0]).unwrap(), 0);
            });
            let dns = scope.spawn(|| {
                resolver::answer(&resolver, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()])
            });
            let url = format!("wss://{}:{port}/echo", tls_peer::NAME);
            let client = rt
                .ws_connect(&url, 3_000, WSS, run(&mut || Ok(())))
                .unwrap();
            event_with_mask(&rt, client, b"\x08\x03\xe8bye", WSS);
            code(
                call_with_mask(&rt, client, WsAction::Receive, WSS),
                "X06-RUNTIME-025",
            );
            peer.join().unwrap();
            dns.join().unwrap();
        });
        assert_eq!(limits::snapshot(), before);
    }

    // 对端只发 Close 并半关闭 TCP，不给 close_notify：交付失败并清退。
    {
        let before = limits::snapshot();
        let server = listener();
        let resolver = resolver::socket();
        let port = server.local_addr().unwrap().port();
        let mut rt = HttpRuntime::new(
            Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
            Arc::default(),
        );
        rt.resolver_server = Some(resolver.local_addr().unwrap());
        rt.tls_roots = Some(tls_peer::roots());
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let socket = checked_accept(&server);
                let config = tls_peer::configuration(false, protocol::ALPN.as_bytes());
                let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
                tls_upgrade(&mut stream);
                tls_server_frame(&mut stream, 8, &1000u16.to_be_bytes());
                assert_eq!(tls_masked(&mut stream), (8, 1000u16.to_be_bytes().to_vec()));
                stream.sock.shutdown(std::net::Shutdown::Write).unwrap();
                let _ = stream.read(&mut [0; 64]);
            });
            let dns = scope.spawn(|| {
                resolver::answer(&resolver, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()])
            });
            let url = format!("wss://{}:{port}/echo", tls_peer::NAME);
            let client = rt
                .ws_connect(&url, 3_000, WSS, run(&mut || Ok(())))
                .unwrap();
            code(
                call_with_mask(&rt, client, WsAction::Receive, WSS),
                "HTTP_TLS_FAILED",
            );
            peer.join().unwrap();
            dns.join().unwrap();
        });
        assert_eq!(limits::snapshot(), before);
    }
}

#[test]
fn websocket_wss_timeout_cancel_and_no_plaintext_downgrade() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();

    // 明文 101 不能被当作 WSS 响应，也不能触发 ws:// 重试。
    {
        let server = listener();
        let resolver = resolver::socket();
        let port = server.local_addr().unwrap().port();
        let mut rt = HttpRuntime::new(
            Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
            Arc::default(),
        );
        rt.resolver_server = Some(resolver.local_addr().unwrap());
        rt.tls_roots = Some(tls_peer::roots());
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let mut stream = checked_accept(&server);
                stream
                    .write_all(
                        b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n\r\n",
                    )
                    .unwrap();
                let mut wire = Vec::new();
                let result = stream.read_to_end(&mut wire);
                assert!(result.is_ok() || result.is_err_and(|error| host::disconnected(&error)));
                assert_eq!(wire.first(), Some(&22));
                assert!(!wire.windows(4).any(|window| window == b"GET "));
                assert_eq!(server.accept().unwrap_err().kind(), io::ErrorKind::WouldBlock);
            });
            let dns = scope.spawn(|| {
                resolver::answer(&resolver, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()])
            });
            let url = format!("wss://{}:{port}/", tls_peer::NAME);
            code(
                rt.ws_connect(&url, 3_000, WSS, run(&mut || Ok(()))),
                "HTTP_TLS_FAILED",
            );
            peer.join().unwrap();
            dns.join().unwrap();
        });
    }

    // TLS 握手无进度受同一个总期限约束。
    {
        let server = listener();
        let resolver = resolver::socket();
        let port = server.local_addr().unwrap().port();
        let mut rt = HttpRuntime::new(
            Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
            Arc::default(),
        );
        rt.resolver_server = Some(resolver.local_addr().unwrap());
        rt.tls_roots = Some(tls_peer::roots());
        thread::scope(|scope| {
            let peer = scope.spawn(|| {
                let _stream = checked_accept(&server);
                thread::sleep(Duration::from_millis(300));
            });
            let dns = scope.spawn(|| {
                resolver::answer(&resolver, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()])
            });
            let url = format!("wss://{}:{port}/", tls_peer::NAME);
            code(
                rt.ws_connect(&url, 100, WSS, run(&mut || Ok(()))),
                "HTTP_TIMEOUT",
            );
            peer.join().unwrap();
            dns.join().unwrap();
        });
    }

    // 真实取消通过 Wait 唤醒 TLS 读取，不启动迟到的 Upgrade。
    {
        let server = listener();
        let resolver = resolver::socket();
        let port = server.local_addr().unwrap().port();
        let mut rt = HttpRuntime::new(
            Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
            Arc::default(),
        );
        rt.resolver_server = Some(resolver.local_addr().unwrap());
        rt.tls_roots = Some(tls_peer::roots());
        let token = RuntimeCancellation::default();
        let accepted = Arc::new(std::sync::atomic::AtomicBool::new(false));
        thread::scope(|scope| {
            let accepted_by_peer = Arc::clone(&accepted);
            let peer = scope.spawn(move || {
                let _stream = checked_accept(&server);
                accepted_by_peer.store(true, std::sync::atomic::Ordering::Release);
                thread::sleep(Duration::from_millis(300));
            });
            let dns = scope.spawn(|| {
                resolver::answer(&resolver, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()])
            });
            let accepted_by_cancel = Arc::clone(&accepted);
            let token_for_cancel = &token;
            let cancel = scope.spawn(move || {
                while !accepted_by_cancel.load(std::sync::atomic::Ordering::Acquire) {
                    thread::sleep(Duration::from_millis(2));
                }
                thread::sleep(Duration::from_millis(20));
                token_for_cancel.cancel();
            });
            let mut checkpoint = || {
                if token.is_cancelled() {
                    Err("WSS_CANCEL")
                } else {
                    Ok(())
                }
            };
            let url = format!("wss://{}:{port}/", tls_peer::NAME);
            let run = Run {
                checkpoint: &mut checkpoint,
                deadline: None,
                wake: Some(&token),
                prepare: None,
                handlers: None,
            };
            code(rt.ws_connect(&url, 3_000, WSS, run), "WSS_CANCEL");
            cancel.join().unwrap();
            peer.join().unwrap();
            dns.join().unwrap();
        });
    }
}

#[test]
fn websocket_fragmentation_control_mask_and_close() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    connected(
        |mut stream| {
            upgrade(
                &mut stream,
                b"\x01\x01\xe4\x89\x01?\x80\x02\xb8\xad\x82\x02\x00\xff\x8a\x00",
            );
            masked(&mut stream, 0x8a, b"?");
            masked(&mut stream, 0x81, b"client");
            masked(&mut stream, 0x82, &[255; 126]);
            masked(&mut stream, 0x02, &vec![10; 65536]);
            masked(&mut stream, 0x80, &[10]);
            masked(&mut stream, 0x89, b"ping");
            masked(&mut stream, 0x88, &[3, 232]);
            stream.write_all(b"\x88\x02\x03\xe8").unwrap();
            peer_closed(&mut stream);
        },
        |rt, client| {
            event(rt, client, &[9, b'?']);
            event(rt, client, &[1, 0xe4, 0xb8, 0xad]);
            event(rt, client, &[2, 0, 255]);
            event(rt, client, &[10]);
            code(
                call(rt, client, WsAction::Ping(BodyInput::Bytes(&[0; 126]))),
                LIMIT,
            );
            code(
                call(
                    rt,
                    client,
                    WsAction::Binary(BodyInput::Values(&[RuntimeValue::Int(256)])),
                ),
                INVALID,
            );
            code(
                call(
                    rt,
                    client,
                    WsAction::Binary(BodyInput::Bytes(&vec![0; 131073])),
                ),
                LIMIT,
            );
            code(
                rt.ws_call(client, WsAction::Close, 1000, NET, run(&mut || Ok(()))),
                CAPABILITY,
            );
            code(
                runtime().ws_call(client, WsAction::Close, 1000, WS, run(&mut || Ok(()))),
                "X06-RUNTIME-025",
            );
            call(rt, client, WsAction::Text("client")).unwrap();
            call(rt, client, WsAction::Binary(BodyInput::Bytes(&[255; 126]))).unwrap();
            call(
                rt,
                client,
                WsAction::Binary(BodyInput::Bytes(&vec![10; 65537])),
            )
            .unwrap();
            call(rt, client, WsAction::Ping(BodyInput::Bytes(b"ping"))).unwrap();
            call(rt, client, WsAction::Close).unwrap();
        },
    );
    connected(
        |mut stream| {
            upgrade(&mut stream, b"\x88\x04\x03\xe8ok");
            masked(&mut stream, 0x88, b"\x03\xe8ok");
            peer_closed(&mut stream);
        },
        |rt, client| event(rt, client, b"\x08\x03\xe8ok"),
    );
}

#[test]
fn websocket_preflight_bad_accept() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let resolver = resolver::socket();
    let mut rt = runtime();
    rt.resolver_server = Some(resolver.local_addr().unwrap());
    let before = limits::snapshot();
    let observed = EVENTS.get();
    for mask in [0, NET, CAPABILITY_CRYPTO, 0xff] {
        code(
            rt.ws_connect("ws://example.invalid/", 1_000, mask, run(&mut || Ok(()))),
            CAPABILITY,
        );
    }
    for mask in [0, NET, NET | CAPABILITY_CRYPTO, 0xff] {
        code(
            rt.ws_connect("wss://server.xiao.test/", 1_000, mask, run(&mut || Ok(()))),
            CAPABILITY,
        );
    }
    for (url, expected) in [
        ("wss://127.0.0.1/", INVALID),
        ("wss://[::1]/", INVALID),
        ("wss://name:secret@server.xiao.test/", INVALID),
        ("wss://server.xiao.test:0443/", INVALID),
        ("WsS://127.0.0.1/", INVALID),
        ("WSS://server.xiao.test/", INVALID),
        ("ws://name:secret@host/", INVALID),
        ("ws://host/#fragment", INVALID),
        ("ws://0.0.0.0/", "HTTP_TARGET_DENIED"),
    ] {
        let mask = if url.to_ascii_lowercase().starts_with("wss://") {
            WSS
        } else {
            WS
        };
        code(
            rt.ws_connect(url, 1_000, mask, run(&mut || Ok(()))),
            expected,
        );
    }
    assert_eq!(EVENTS.get(), observed);
    with_peer(
        |mut stream| {
            request_head(&mut stream);
            stream.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: invalid\r\n\r\n").unwrap();
            peer_closed(&mut stream);
        },
        |url| {
            code(
                rt.ws_connect(&url.replace("http:", "ws:"), 3_000, WS, run(&mut || Ok(()))),
                PROTOCOL,
            );
        },
    );
    assert_eq!(limits::snapshot(), before);
}

#[test]
fn websocket_empty_query_resource_name() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    for (url_suffix, target) in [("?", "/"), ("/echo?", "/echo"), ("??", "/??")] {
        with_peer(
            |mut stream| {
                let host = stream.local_addr().unwrap().to_string();
                upgrade_at(&mut stream, b"\x88\x00", &host, target);
                masked(&mut stream, 0x88, b"");
                peer_closed(&mut stream);
            },
            |url| {
                let rt = runtime();
                let url = format!("{}{url_suffix}", url.replacen("http:", "ws:", 1));
                let ws = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(()))).unwrap();
                event(&rt, ws, &[8]);
            },
        );
    }
    assert_eq!(limits::snapshot(), before);
}

#[test]
fn websocket_invalid_frames_and_lengths() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    for wire in [
        &[0x81, 0x80][..],
        &[0xc1, 0],
        &[0x80, 0],
        &[0x89, 126],
        &[0x09, 0],
        &[0x83, 0],
        &[0x81, 1, 0xff],
        &[0x88, 1],
        &[0x88, 2, 3, 237],
        &[0x88, 2, 3, 242],
        &[0x88, 3, 3, 232, 255],
        &[0x82, 126, 0, 1],
        &[0x82, 127, 128, 0, 0, 0, 0, 0, 0, 0],
        &[0x01, 0, 0x82, 0],
    ] {
        connected(
            |mut stream| {
                upgrade(&mut stream, wire);
                let status: u16 = if matches!(wire, [0x81, 1, 255] | [0x88, 3, 3, 232, 255]) {
                    1007
                } else {
                    1002
                };
                masked(&mut stream, 0x88, &status.to_be_bytes());
                peer_closed(&mut stream);
            },
            |rt, client| {
                code(call(rt, client, WsAction::Receive), PROTOCOL);
            },
        );
    }
    for accumulated in [false, true] {
        connected(
            |mut stream| {
                upgrade(&mut stream, &[]);
                if accumulated {
                    let payload = vec![0; 65536];
                    for last in [0x80, 0] {
                        for first in [2, last] {
                            stream
                                .write_all(&[first, 127, 0, 0, 0, 0, 0, 1, 0, 0])
                                .unwrap();
                            stream.write_all(&payload).unwrap();
                        }
                    }
                    stream.write_all(&[0x80, 1]).unwrap();
                } else {
                    stream
                        .write_all(&[0x82, 127, 0, 0, 0, 0, 0, 1, 0, 1])
                        .unwrap();
                }
                masked(&mut stream, 0x88, &1009u16.to_be_bytes());
                peer_closed(&mut stream);
            },
            |rt, client| {
                if accumulated {
                    let mut expected = vec![0; 131073];
                    expected[0] = 2;
                    event(rt, client, &expected);
                }
                code(call(rt, client, WsAction::Receive), LIMIT);
            },
        );
    }
}

#[test]
fn websocket_partial_frame_timeout_and_cancel() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    for wire in [b"\x82".as_slice(), b"\x82\x02a", b"\x02\x01a"] {
        connected(
            |mut stream| {
                upgrade(&mut stream, wire);
                stream.shutdown(std::net::Shutdown::Write).unwrap();
                peer_closed(&mut stream);
            },
            |rt, client| code(call(rt, client, WsAction::Receive), "HTTP_IO_FAILED"),
        );
    }
    for cancel in [false, true] {
        connected(
            |mut stream| {
                upgrade(&mut stream, b"\x82\x02a");
                peer_closed(&mut stream);
            },
            |rt, client| {
                if cancel {
                    let token = RuntimeCancellation::default();
                    thread::scope(|scope| {
                        scope.spawn(|| {
                            thread::sleep(Duration::from_millis(25));
                            token.cancel();
                        });
                        let mut check = || {
                            if token.is_cancelled() {
                                Err(ROOT_CANCEL)
                            } else {
                                Ok(())
                            }
                        };
                        let mut control = run(&mut check);
                        control.wake = Some(&token);
                        code(
                            rt.ws_call(client, WsAction::Receive, 1_000, WS, control),
                            ROOT_CANCEL,
                        );
                    });
                } else {
                    code(
                        rt.ws_call(client, WsAction::Receive, 35, WS, run(&mut || Ok(()))),
                        TIMEOUT,
                    );
                }
            },
        );
    }
}

#[test]
/// 检查取消等待、域名与数值别名共用预约，以及预约释放后的接入。
fn websocket_local_dns_and_handshake_serialization() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    let resolver = resolver::socket();
    let mut rt = runtime();
    rt.resolver_server = Some(resolver.local_addr().unwrap());
    let other_listener = listener();
    let other_addr = other_listener.local_addr().unwrap();
    let listener = listener();
    let addr = listener.local_addr().unwrap();
    let name = format!("ws.xiao.test:{}", addr.port());
    let url = format!("ws://{name}/echo?q=1");
    let (sent, received) = std::sync::mpsc::channel();
    let (resume_tx, resume_rx) = std::sync::mpsc::channel();
    thread::scope(|scope| {
        scope.spawn(|| resolver::answer(&resolver, "ws.xiao.test", &[Ipv4Addr::LOCALHOST.into()]));
        let server = &listener;
        scope.spawn(move || {
            let mut stream = checked_accept(server);
            sent.send(()).unwrap();
            resume_rx.recv_timeout(Duration::from_secs(2)).unwrap();
            assert_eq!(
                server.accept().unwrap_err().kind(),
                io::ErrorKind::WouldBlock
            );
            upgrade_at(&mut stream, b"\x88\x00", &name, "/echo?q=1");
            masked(&mut stream, 0x88, b"");
        });
        let second = scope.spawn(move || {
            received.recv_timeout(Duration::from_secs(3)).unwrap();
            for peer in [addr, other_addr] {
                code(
                    runtime().ws_connect(&format!("ws://{peer}/"), 60, WS, run(&mut || Ok(()))),
                    TIMEOUT,
                );
            }
            let polls = count(Event::Poll);
            let mut checkpoint = || {
                if count(Event::Poll) > polls {
                    Err(CHILD_CANCEL)
                } else {
                    Ok(())
                }
            };
            let rt = runtime();
            code(
                rt.ws_connect(
                    &format!("ws://{other_addr}/"),
                    1000,
                    WS,
                    run(&mut checkpoint),
                ),
                CHILD_CANCEL,
            );
            assert_eq!(count(Event::Dial), 0);
            resume_tx.send(()).unwrap();
            let client = rt
                .ws_connect(
                    &format!("ws://{other_addr}/echo?q=1"),
                    2000,
                    WS,
                    run(&mut || Ok(())),
                )
                .unwrap();
            event(&rt, client, &[8]);
            assert_eq!(count(Event::Dial), 1);
        });
        scope.spawn(|| {
            let mut stream = checked_accept(&other_listener);
            upgrade(&mut stream, b"\x88\x00");
            masked(&mut stream, 0x88, b"");
            peer_closed(&mut stream);
        });
        let client = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(()))).unwrap();
        event(&rt, client, &[8]);
        second.join().unwrap();
    });
    assert_eq!(limits::snapshot(), before);
}

#[test]
/// 在外层提交检查点取消接收，并核对预约及同槽位的新代际。
fn websocket_receive_reservation_and_generation() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    let rt = runtime();
    let stale = with_peer(
        |mut stream| {
            upgrade(&mut stream, b"\x82\x01a");
            peer_closed(&mut stream);
        },
        |url| {
            let url = format!("{}/echo?q=1", url.replacen("http:", "ws:", 1));
            let client = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(()))).unwrap();
            let open = limits::snapshot()[5];
            let mut staged = false;
            let mut checkpoint = || {
                let counts = limits::snapshot();
                if staged && counts[2] == before[2] {
                    assert!(counts[5] > open, "待交付的结果应保持内存预约");
                    return Err(CHILD_CANCEL);
                }
                staged |= counts[5] > open;
                Ok(())
            };
            code(
                rt.ws_call(client, WsAction::Receive, 3000, WS, run(&mut checkpoint)),
                CHILD_CANCEL,
            );
            assert_eq!(limits::snapshot(), before);
            client
        },
    );
    with_peer(
        |mut stream| {
            upgrade(&mut stream, b"\x88\x00");
            masked(&mut stream, 0x88, b"");
            peer_closed(&mut stream);
        },
        |url| {
            let url = format!("{}/echo?q=1", url.replacen("http:", "ws:", 1));
            let next = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(()))).unwrap();
            assert_eq!(stale.0.index, next.0.index);
            assert_ne!(stale.0.generation, next.0.generation);
            call(&rt, stale, WsAction::Close).unwrap();
            rt.release_client(stale);
            code(call(&rt, stale, WsAction::Receive), "X06-RUNTIME-025");
            event(&rt, next, &[8]);
        },
    );
    assert_eq!(limits::snapshot(), before);
}

#[test]
fn websocket_exclusive_calls_and_drain() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    connected(
        |mut stream| {
            upgrade(&mut stream, b"\x82\x00");
            peer_closed(&mut stream);
        },
        |rt, client| {
            let mut checked_entry = false;
            let mut checked_io = false;
            let mut checkpoint = || {
                if !checked_entry {
                    checked_entry = true;
                    code(call(rt, client, WsAction::Receive), "HTTP_STATE");
                    code(call(rt, client, WsAction::Close), "HTTP_STATE");
                    code(
                        rt.ws_call(
                            client,
                            WsAction::Close,
                            3000,
                            WS,
                            run(&mut || Err(ROOT_CANCEL)),
                        ),
                        "HTTP_STATE",
                    );
                } else if !checked_io && limits::snapshot()[2] == 1 {
                    checked_io = true;
                    code(call(rt, client, WsAction::Close), "HTTP_STATE");
                    code(call(rt, client, WsAction::Receive), "HTTP_STATE");
                }
                Ok(())
            };
            rt.ws_call(client, WsAction::Receive, 3000, WS, run(&mut checkpoint))
                .unwrap();
            assert!(checked_entry && checked_io);
            rt.drain.start();
            code(call(rt, client, WsAction::Text("")), "HTTP_STATE");
            call(rt, client, WsAction::Close).unwrap();
        },
    );
    connected(
        |mut stream| {
            upgrade(&mut stream, &[]);
            masked(&mut stream, 0x88, &1000u16.to_be_bytes());
            peer_closed(&mut stream);
        },
        |rt, client| {
            code(
                rt.ws_call(client, WsAction::Close, 150, WS, run(&mut || Ok(()))),
                TIMEOUT,
            );
        },
    );
}

#[test]
fn websocket_reaps_expired_http_pool() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    let rt = runtime();
    let http = open(&rt);
    with_peer(
        |mut stream| {
            request_head(&mut stream);
            stream.write_all(CLEAN).unwrap();
            stream
                .set_read_timeout(Some(Duration::from_secs(15)))
                .unwrap();
            peer_closed(&mut stream);
        },
        |url| {
            clear(
                &rt,
                rt.request(http, get(url), NET, run(&mut || Ok(())))
                    .unwrap(),
            );
            assert_eq!(pool::count(rt.owner.request), 1);
            thread::sleep(Duration::from_millis(5100));
            with_peer(
                |mut stream| {
                    upgrade(&mut stream, b"\x88\x00");
                    masked(&mut stream, 0x88, b"");
                    peer_closed(&mut stream);
                },
                |url| {
                    let url = format!("{}/echo?q=1", url.replacen("http:", "ws:", 1));
                    let ws = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(()))).unwrap();
                    event(&rt, ws, &[8]);
                    assert_eq!(pool::count(rt.owner.request), 0);
                },
            );
        },
    );
    rt.release_client(http);
    assert_eq!(limits::snapshot(), before);
}
