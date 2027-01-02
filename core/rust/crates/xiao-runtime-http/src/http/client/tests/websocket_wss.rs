//! WSS 绝对寿命、密文记录边界及并发清退的本地证据。

use std::net::Shutdown;
use std::sync::atomic::Ordering;
use std::sync::mpsc;

use xiao_runtime::b7_evidence::{self, BudgetUsage};

use super::properties::{bytes, frame, sample};
use super::*;

/// WSS 密文分段、截断位置和帧载荷的固定测试种子。
const SEED: u32 = 0xbb67_ae85;
/// TLS 认证、密文完整性和关闭通知的统一错误身份。
const TLS_FAILED: &str = "HTTP_TLS_FAILED";
/// 本代句柄已清退的既有错误身份。
const CLOSED: &str = "X06-RUNTIME-025";
/// 运行在限时回环套接字上的测试对端。
type Peer = StreamOwned<ServerConnection, TcpStream>;

/// 为当前测试独立选择 DNS 和信任根。
fn test_runtime(dns: &UdpSocket) -> HttpRuntime {
    let mut rt = HttpRuntime::new(
        Arc::new(TimeContext::host_with_test_wall(tls_peer::READY_MS)),
        Arc::default(),
    );
    rt.resolver_server = Some(dns.local_addr().unwrap());
    rt.tls_roots = Some(tls_peer::roots());
    rt
}

/// 同时读取 HTTP 和 B7 的进程账本。
fn usage() -> ([usize; 6], BudgetUsage) {
    (limits::snapshot(), b7_evidence::budget_usage())
}

/// 在真实升级连接上运行一例，并检查其清退和别名状态。
fn connected_wss(
    life: Option<Duration>,
    connect_ms: i64,
    peer: impl FnOnce(&mut Peer) + Send,
    test: impl FnOnce(&HttpRuntime, HttpClient),
) {
    let before = usage();
    let server = listener();
    let dns = resolver::socket();
    let port = server.local_addr().unwrap().port();
    let mut rt = test_runtime(&dns);
    rt.websocket_life = life;
    thread::scope(|scope| {
        scope.spawn(|| resolver::answer(&dns, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()]));
        scope.spawn(move || {
            let socket = checked_accept(&server);
            socket.set_nodelay(true).unwrap();
            let config = tls_peer::configuration(false, protocol::ALPN.as_bytes());
            let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
            tls_upgrade(&mut stream);
            peer(&mut stream);
        });
        let client = rt
            .ws_connect(
                &format!("wss://{}:{port}/echo", tls_peer::NAME),
                connect_ms,
                WSS,
                run(&mut || Ok(())),
            )
            .unwrap();
        assert_eq!(usage().1.tls_sessions, before.1.tls_sessions + 1);
        test(&rt, client);
        code(call_with_mask(&rt, client, WsAction::Receive, WSS), CLOSED);
        call_with_mask(&rt, client, WsAction::Close, WSS).unwrap();
        assert_eq!(rt.allocated.load(Ordering::Relaxed), 0);
        assert_eq!(usage(), before);
        let host = protocol::Host::new(tls_peer::NAME);
        let _slots: [_; limits::HOST_CONNECTION_LIMIT] =
            std::array::from_fn(|_| limits::ConnectionSlot::reserve(host).unwrap());
    });
}

/// 建连调用先到期，后续帧可交付，但在连接截止时中断未完成的消息。
#[test]
fn websocket_wss_absolute_deadline_limits_calls_and_frames() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let life = Duration::from_millis(1_800);
    connected_wss(
        Some(life),
        650,
        |stream| {
            assert_eq!(tls_masked(stream), (1, b"still open".to_vec()));
            stream.write_all(b"\x02\x01a\x89\x01p").unwrap();
            assert_eq!(tls_masked(stream), (10, b"p".to_vec()));
            // 第二次接收已推进续帧；最后一个字节一直不发。
            stream.write_all(b"\x00\x01b\x80\x02c").unwrap();
            peer_closed(&mut stream.sock);
        },
        |rt, client| {
            let connected = Instant::now();
            thread::sleep(Duration::from_millis(900));
            call_with_mask(rt, client, WsAction::Text("still open"), WSS).unwrap();
            event_with_mask(rt, client, b"\x09p", WSS);
            let reads = count(Event::Read);
            let guard = connected + life + Duration::from_millis(450);
            let mut checkpoint = || {
                if Instant::now() >= guard {
                    Err(ROOT_DEADLINE)
                } else {
                    Ok(())
                }
            };
            code(
                rt.ws_call(client, WsAction::Receive, 30_000, WSS, run(&mut checkpoint)),
                TIMEOUT,
            );
            assert!(count(Event::Read) > reads);
        },
    );
}

/// 到期后即使 TCP 已有完整消息，首次调用也不能消费它。
#[test]
fn websocket_wss_idle_expiry_rejects_buffered_frame_and_reclaims() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let life = Duration::from_millis(650);
    let (sent, queued) = mpsc::channel();
    connected_wss(
        Some(life),
        3_000,
        |stream| {
            tls_server_frame(stream, 2, b"queued");
            sent.send(()).unwrap();
            peer_closed(&mut stream.sock);
        },
        |rt, client| {
            queued.recv_timeout(Duration::from_secs(1)).unwrap();
            thread::sleep(life);
            let before = EVENTS.get();
            code(call_with_mask(rt, client, WsAction::Receive, WSS), TIMEOUT);
            code(
                call_with_mask(rt, client, WsAction::Text("late"), WSS),
                CLOSED,
            );
            assert_eq!(EVENTS.get(), before);
        },
    );
}

/// 返回对端生成的完整 TLS 应用记录，测试负责安排 TCP 分段。
fn record(stream: &mut Peer, plain: &[u8]) -> Vec<u8> {
    assert!(!stream.conn.wants_write());
    stream.conn.writer().write_all(plain).unwrap();
    let mut wire = Vec::new();
    while stream.conn.wants_write() {
        assert_ne!(stream.conn.write_tls(&mut wire).unwrap(), 0);
    }
    wire
}

/// 在与 WebSocket 帧无关的位置切分 TLS 明文，并分两次写出各记录。
fn write_records(stream: &mut Peer, mut plain: &[u8], mut state: u32) {
    while !plain.is_empty() {
        let count = (1 + sample(&mut state) as usize % 512).min(plain.len());
        let (chunk, rest) = plain.split_at(count);
        let wire = record(stream, chunk);
        stream.sock.write_all(&wire[..2]).unwrap();
        stream.sock.write_all(&wire[2..]).unwrap();
        plain = rest;
    }
}

/// 穿插控制帧，比较第 1024 和 1025 个分片的交付边界。
#[test]
fn websocket_wss_seeded_fragments_across_tls_records() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    for count in [1_024, 1_025] {
        let mut state = SEED;
        let payload = bytes(&mut state, protocol::IO_STEP - 4);
        let mut large = Vec::new();
        frame(&mut large, 0x82, &payload);
        let mut plain = Vec::new();
        let mut message = vec![2];
        for index in 0..count - 1 {
            let len = 1 + sample(&mut state) as usize % 19;
            let payload = bytes(&mut state, len);
            frame(&mut plain, if index == 0 { 0x02 } else { 0 }, &payload);
            message.extend_from_slice(&payload);
            if index == 511 {
                frame(&mut plain, 0x89, b"p");
            }
        }
        message.push(b'z');
        connected_wss(
            None,
            3_000,
            |stream| {
                let wire = record(stream, &large);
                // 单条记录大于宿主读取上限，TCP 合包时仍必须跨读重组。
                assert_eq!(
                    wire.len(),
                    5 + usize::from(u16::from_be_bytes([wire[3], wire[4]]))
                );
                assert!(wire.len() > protocol::IO_STEP);
                stream.sock.write_all(&wire).unwrap();
                write_records(stream, &plain, state);
                stream.write_all(b"\x80\x01z").unwrap();
                assert_eq!(tls_masked(stream), (10, b"p".to_vec()));
                if count == 1_024 {
                    tls_server_frame(stream, 8, &1000u16.to_be_bytes());
                    assert_eq!(tls_masked(stream), (8, 1000u16.to_be_bytes().to_vec()));
                    stream.conn.send_close_notify();
                    stream.flush().unwrap();
                    assert_eq!(stream.read(&mut [0]).unwrap(), 0);
                } else {
                    assert_eq!(tls_masked(stream), (8, 1009u16.to_be_bytes().to_vec()));
                    peer_closed(&mut stream.sock);
                }
            },
            |rt, client| {
                let mut first = vec![2];
                first.extend_from_slice(&payload);
                event_with_mask(rt, client, &first, WSS);
                event_with_mask(rt, client, b"\x09p", WSS);
                if count == 1_024 {
                    event_with_mask(rt, client, &message, WSS);
                    event_with_mask(rt, client, b"\x08\x03\xe8", WSS);
                } else {
                    code(call_with_mask(rt, client, WsAction::Receive, WSS), LIMIT);
                }
            },
        );
    }
}

/// 逐连接截断真实应用记录或关闭通知，核对拒绝和配额归还。
#[test]
fn websocket_wss_seeded_truncated_records_and_close_notify() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let mut state = SEED;
    let payload = bytes(&mut state, 56);
    let mut plain = Vec::new();
    frame(&mut plain, 0x82, &payload);
    let body_cut = 6 + sample(&mut state) as usize % payload.len();
    for cut in [1, 4, 5, body_cut] {
        connected_wss(
            None,
            3_000,
            |stream| {
                let wire = record(stream, &plain);
                stream.sock.write_all(&wire[..cut]).unwrap();
                stream.sock.shutdown(Shutdown::Write).unwrap();
                // B7 可先回自己的通知，再报告密文不完整。
                let result = io::copy(&mut stream.sock, &mut io::sink());
                assert!(result.is_ok() || result.is_err_and(|error| host::disconnected(&error)));
            },
            |rt, client| {
                code(
                    call_with_mask(rt, client, WsAction::Receive, WSS),
                    TLS_FAILED,
                )
            },
        );
    }
    connected_wss(
        None,
        3_000,
        |stream| {
            tls_server_frame(stream, 8, &1000u16.to_be_bytes());
            assert_eq!(tls_masked(stream), (8, 1000u16.to_be_bytes().to_vec()));
            stream.conn.send_close_notify();
            let mut notify = Vec::new();
            stream.conn.write_tls(&mut notify).unwrap();
            let (prefix, _) = notify.split_at(notify.len() - 1);
            stream.sock.write_all(prefix).unwrap();
            stream.sock.shutdown(Shutdown::Write).unwrap();
            let result = io::copy(&mut stream.sock, &mut io::sink());
            assert!(result.is_ok() || result.is_err_and(|error| host::disconnected(&error)));
        },
        |rt, client| {
            code(
                call_with_mask(rt, client, WsAction::Receive, WSS),
                TLS_FAILED,
            )
        },
    );
}

/// WSS 经过认证后仍拒绝畸形 WebSocket 帧。
#[test]
fn websocket_wss_seeded_frame_rejection() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let mut state = SEED;
    for index in 0..16 {
        let len = sample(&mut state) as usize % 126;
        let mut payload = bytes(&mut state, len);
        let (first, status) = match index % 4 {
            0 => (0x82 | (0x10 << (sample(&mut state) % 3)), 1002u16),
            1 => (0x80, 1002),
            2 => {
                payload.insert(0, 0xff);
                (0x81, 1007)
            }
            _ => (0x09, 1002),
        };
        let mut plain = Vec::new();
        frame(&mut plain, first, &payload);
        connected_wss(
            None,
            3_000,
            |stream| {
                let wire = record(stream, &plain);
                stream.sock.write_all(&wire).unwrap();
                assert_eq!(tls_masked(stream), (8, status.to_be_bytes().to_vec()));
                peer_closed(&mut stream.sock);
            },
            |rt, client| code(call_with_mask(rt, client, WsAction::Receive, WSS), PROTOCOL),
        );
    }
}

/// 核对能力检查的宿主顺序及认证 Upgrade 拒绝时的诊断边界。
#[test]
fn websocket_wss_preflight_and_error_redaction() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = usage();
    let server = listener();
    let dns = resolver::socket();
    let rt = test_runtime(&dns);
    let url = format!(
        "wss://{}:{}/echo?q=query-proof",
        tls_peer::NAME,
        server.local_addr().unwrap().port()
    );
    let host_events = EVENTS.get();
    b7_evidence::with_observer(
        |event| panic!("能力拒绝触达 B7 {event:?}"),
        || {
            for missing in [NET, CAPABILITY_CLOCK, CAPABILITY_CRYPTO] {
                code(
                    rt.ws_connect(&url, 3_000, WSS & !missing, run(&mut || Ok(()))),
                    CAPABILITY,
                );
            }
        },
    );
    assert_eq!(EVENTS.get(), host_events);
    assert_eq!(usage(), before);
    thread::scope(|scope| {
        scope.spawn(|| resolver::answer(&dns, tls_peer::NAME, &[Ipv4Addr::LOCALHOST.into()]));
        let peer = scope.spawn(|| {
            let socket = checked_accept(&server);
            let config = tls_peer::configuration(false, protocol::ALPN.as_bytes());
            let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
            let head = String::from_utf8(request_head(&mut stream)).unwrap();
            assert!(head.starts_with("GET /echo?q=query-proof HTTP/1.1\r\n"));
            let key = head.lines().find_map(|line| line.strip_prefix("Sec-WebSocket-Key: ")).unwrap();
            stream.write_all(b"HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: accept-proof\r\nX-Peer: header-proof\r\n\r\n").unwrap();
            peer_closed(&mut stream.sock);
            key.to_owned()
        });
        let result = rt.ws_connect(&url, 3_000, WSS, run(&mut || Ok(())));
        let key = peer.join().unwrap();
        let report = format!("{result:?}");
        for marker in [
            &key,
            "query-proof",
            "accept-proof",
            "header-proof",
            tls_peer::NAME,
        ] {
            assert!(!report.contains(marker));
        }
        code(result, PROTOCOL);
    });
    assert_eq!(usage(), before);
}

/// 真实 ClientHello 保持在途，同时取消等待同 IP 的 12 条握手。
#[test]
fn websocket_wss_concurrent_handshakes_cancel_and_retry() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = usage();
    for _ in 0..3 {
        let server = listener();
        let port = server.local_addr().unwrap().port();
        let in_flight = RuntimeCancellation::default();
        let waiting = RuntimeCancellation::default();
        let (accepted, live) = mpsc::channel();
        thread::scope(|scope| {
            let server = &server;
            scope.spawn(move || {
                let mut socket = checked_accept(server);
                let mut header = [0; 5];
                socket.read_exact(&mut header).unwrap();
                assert_eq!(header[0], 22);
                let length = usize::from(u16::from_be_bytes([header[3], header[4]]));
                socket.read_exact(&mut vec![0; length]).unwrap();
                accepted.send(()).unwrap();
                peer_closed(&mut socket);
                assert_eq!(
                    server.accept().unwrap_err().kind(),
                    io::ErrorKind::WouldBlock
                );
            });
            let leader = scope.spawn(|| connect_cancelled(tls_peer::NAME, port, &in_flight, None));
            live.recv_timeout(Duration::from_secs(3)).unwrap();
            let mut workers = Vec::new();
            for index in 0..12 {
                let (ready, entered) = mpsc::channel();
                let waiting = &waiting;
                workers.push(scope.spawn(move || {
                    let name = format!("queued-{index}.xiao.test");
                    connect_cancelled(&name, port, waiting, Some(ready));
                }));
                // 控制 DNS 并发，所有在途调用同时卡在数值 IP 预约。
                entered.recv_timeout(Duration::from_secs(1)).unwrap();
            }
            let active = usage();
            assert_eq!(active.0[0], before.0[0] + 13);
            assert_eq!(active.0[2], before.0[2] + 13);
            assert_eq!(active.0[3], before.0[3]);
            assert_eq!(active.1.tls_sessions, before.1.tls_sessions + 1);
            waiting.cancel();
            for worker in workers {
                worker.join().unwrap();
            }
            in_flight.cancel();
            leader.join().unwrap();
        });
        assert_eq!(usage(), before);
    }
    connected_wss(
        None,
        3_000,
        |stream| {
            assert_eq!(tls_masked(stream), (8, 1000u16.to_be_bytes().to_vec()));
            tls_server_frame(stream, 8, &1000u16.to_be_bytes());
            stream.conn.send_close_notify();
            stream.flush().unwrap();
            assert_eq!(stream.read(&mut [0]).unwrap(), 0);
        },
        |rt, client| {
            call_with_mask(rt, client, WsAction::Close, WSS).unwrap();
        },
    );
}

/// 在 TLS 读取或 IP 预约等待点观察取消，验证拨号次数。
fn connect_cancelled(
    name: &str,
    port: u16,
    token: &RuntimeCancellation,
    mut ready: Option<mpsc::Sender<()>>,
) {
    let dns = resolver::socket();
    let rt = test_runtime(&dns);
    let dials = usize::from(ready.is_none());
    thread::scope(|scope| {
        scope.spawn(|| resolver::answer(&dns, name, &[Ipv4Addr::LOCALHOST.into()]));
        let mut checkpoint = || {
            if count(Event::OpeningWait) != 0
                && let Some(tx) = ready.take()
            {
                tx.send(()).unwrap();
            }
            if token.is_cancelled() {
                Err(CHILD_CANCEL)
            } else {
                Ok(())
            }
        };
        let mut control = run(&mut checkpoint);
        control.wake = Some(token);
        code(
            rt.ws_connect(&format!("wss://{name}:{port}/"), 3_000, WSS, control),
            CHILD_CANCEL,
        );
        assert_eq!(count(Event::Dial), dials);
        assert_eq!(rt.allocated.load(Ordering::Relaxed), 0);
    });
}
