//! WebSocket v1: 使用限时回环对端，所有用例共用 HTTP 的进程资源锁。

use super::*;
use crate::http::{BodyInput, WsAction};
use base64::{Engine, engine::general_purpose::STANDARD};
use ring::digest::{SHA1_FOR_LEGACY_USE_ONLY, digest};
use xiao_runtime::RuntimeCancellation;

#[path = "websocket_properties.rs"]
mod properties;

const WS: u64 = NET | CAPABILITY_CRYPTO;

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
    rt.ws_call(client, action, 3_000, WS, run(&mut || Ok(())))
}

fn event(rt: &HttpRuntime, client: HttpClient, expected: &[u8]) {
    let RuntimeValue::Array(array) = call(rt, client, WsAction::Receive).unwrap() else {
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
    for (url, expected) in [
        ("wss://example.invalid/", UNSUPPORTED),
        ("WsS://example.invalid/", UNSUPPORTED),
        ("ws://name:secret@host/", INVALID),
        ("ws://host/#fragment", INVALID),
        ("ws://0.0.0.0/", "HTTP_TARGET_DENIED"),
    ] {
        code(rt.ws_connect(url, 1_000, WS, run(&mut || Ok(()))), expected);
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
