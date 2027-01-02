//! 有界的回环 WebSocket 属性测试。只随机化测试数据，协议取熵仍走真实宿主。

use super::*;

/// 给线上测试数据复用的固定种子。
const SEED: u32 = 0x7f4a_7c15;

/// 生成可重放的测试样本，保持协议自身的取熵独立。
pub(super) fn sample(state: &mut u32) -> u32 {
    *state ^= *state << 13;
    *state ^= *state >> 17;
    *state ^= *state << 5;
    *state
}

/// 生成指定长度的二进制载荷。
pub(super) fn bytes(state: &mut u32, length: usize) -> Vec<u8> {
    (0..length).map(|_| sample(state) as u8).collect()
}

/// 按三档最短长度编码追加一个无掩码服务端帧。
pub(super) fn frame(wire: &mut Vec<u8>, first: u8, payload: &[u8]) {
    wire.push(first);
    match payload.len() {
        n @ 0..=125 => wire.push(n as u8),
        n @ 126..=65_535 => {
            wire.push(126);
            wire.extend_from_slice(&(n as u16).to_be_bytes());
        }
        n => {
            wire.push(127);
            wire.extend_from_slice(&(n as u64).to_be_bytes());
        }
    }
    wire.extend_from_slice(payload);
}

/// 按 Xiao API 的操作码前缀记录预期交付。
fn received(events: &mut Vec<Vec<u8>>, op: u8, payload: &[u8]) {
    let mut event = vec![op];
    event.extend_from_slice(payload);
    events.push(event);
}

#[test]
/// 随机切分文本和二进制消息，穿插 Ping 并校验每个自动 Pong。
fn websocket_seeded_fragmented_messages() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let mut state = SEED;
    let mut wire = Vec::new();
    let mut expected = Vec::new();
    let mut pings = Vec::new();
    for len in [0, 1, 125, 126, 65_535, 65_536] {
        let payload = bytes(&mut state, len);
        frame(&mut wire, 0x82, &payload);
        received(&mut expected, 2, &payload);
    }
    for index in 0..64 {
        let (op, payload) = if index % 2 == 0 {
            let len = (sample(&mut state) % 512) as usize;
            (2, bytes(&mut state, len))
        } else {
            let count = (sample(&mut state) % 32 + 1) as usize;
            (1, "é中🙂".repeat(count).into_bytes())
        };
        let cut = sample(&mut state) as usize % (payload.len() + 1);
        frame(&mut wire, op, &payload[..cut]);
        let len = (sample(&mut state) % 126) as usize;
        let ping = bytes(&mut state, len);
        frame(&mut wire, 0x89, &ping);
        received(&mut expected, 9, &ping);
        pings.push(ping);
        frame(&mut wire, 0x00, b"");
        frame(&mut wire, 0x80, &payload[cut..]);
        received(&mut expected, op, &payload);
    }
    let close = b"\x0f\xa1\xe4\xb8\xad";
    frame(&mut wire, 0x88, close);
    received(&mut expected, 8, close);
    connected(
        |mut stream| {
            upgrade(&mut stream, &[]);
            stream.write_all(&wire).unwrap();
            for ping in pings {
                masked(&mut stream, 0x8a, &ping);
            }
            masked(&mut stream, 0x88, close);
            peer_closed(&mut stream);
        },
        |rt, client| {
            for message in expected {
                event(rt, client, &message);
            }
        },
    );
}

#[test]
/// 逐连接比较畸形帧的错误身份、关闭码与资源回收。
fn websocket_seeded_frame_rejection() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let mut state = SEED;
    for index in 0..24 {
        let value = sample(&mut state);
        // 仅提供判定所需的头或几字节载荷，超长输入不发送正文。
        let (wire, status, expected): (Vec<u8>, u16, &str) = match index % 8 {
            0 => (vec![0x82 | (0x10 << (value % 3)), 0], 1002, PROTOCOL),
            1 => (vec![0x82, 0x80, 1, 2, 3, 4], 1002, PROTOCOL),
            2 => {
                let reserved = [3, 4, 5, 6, 7, 11, 12, 13, 14, 15];
                (
                    vec![0x80 | reserved[value as usize % 10], 0],
                    1002,
                    PROTOCOL,
                )
            }
            3 => (vec![0x82, 126, 0, (value % 126) as u8], 1002, PROTOCOL),
            4 => {
                let mut wire = vec![0x82, 127];
                wire.extend_from_slice(&(65_537 + u64::from(value)).to_be_bytes());
                (wire, 1009, LIMIT)
            }
            5 => (vec![9 + (value % 2) as u8, 0], 1002, PROTOCOL),
            6 => {
                let second = 0xa0 | (value as u8 & 0x1f);
                let third = 0x80 | ((value >> 8) as u8 & 0x3f);
                (vec![0x01, 1, 0xed, 0x80, 2, second, third], 1007, PROTOCOL)
            }
            _ => {
                let bad_codes = [1004u16, 1005, 1006, 1010, 1015, 2000, 2999, 5000];
                let mut wire = Vec::new();
                frame(
                    &mut wire,
                    0x88,
                    &bad_codes[value as usize % 8].to_be_bytes(),
                );
                (wire, 1002, PROTOCOL)
            }
        };
        connected(
            |mut stream| {
                upgrade(&mut stream, &wire);
                masked(&mut stream, 0x88, &status.to_be_bytes());
                peer_closed(&mut stream);
            },
            |rt, client| code(call(rt, client, WsAction::Receive), expected),
        );
    }
}

#[test]
/// 校验第 1024、1025 个数据帧及不计入限额的中途控制帧。
fn websocket_fragment_count_boundary() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let ping = [42; 125];
    let mut wire = vec![0x02, 0];
    wire.extend_from_slice(&[0x00, 0].repeat(1022));
    frame(&mut wire, 0x89, &ping);
    frame(&mut wire, 0x80, b"");
    frame(&mut wire, 0x02, b"");
    wire.extend_from_slice(&[0x00, 0].repeat(1023));
    frame(&mut wire, 0x80, b"");
    connected(
        |mut stream| {
            upgrade(&mut stream, &wire);
            masked(&mut stream, 0x8a, &ping);
            masked(&mut stream, 0x88, &1009u16.to_be_bytes());
            peer_closed(&mut stream);
        },
        |rt, client| {
            event(rt, client, &[&[9], ping.as_slice()].concat());
            event(rt, client, &[2]);
            code(call(rt, client, WsAction::Receive), LIMIT);
        },
    );
}

#[test]
/// 在接收阶段定点拒绝额外消息大缓冲，确认小事件与分片仍可交付。
fn websocket_control_and_message_reuse() {
    use crate::abi_http::tests::heap_observation::HeapCallScope;

    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    connected(
        |mut stream| {
            upgrade(&mut stream, b"\x01\x01a\x89\x01b\x80\x01c\x88\x00");
            masked(&mut stream, 0x8a, b"b");
            masked(&mut stream, 0x88, b"");
            peer_closed(&mut stream);
        },
        |rt, client| {
            let heap = HeapCallScope::new();
            // 原 receive 为每个事件再申请一整个消息容量。
            heap.fail_once_at_size(128 * 1024 + 1);
            event(rt, client, &[9, b'b']);
            event(rt, client, &[1, b'a', b'c']);
            event(rt, client, &[8]);
            assert!(!heap.injected_failure());
        },
    );
}

#[test]
/// 在真实握手中测试原因、字段行、字段数和头部总字节的相邻边界。
fn websocket_upgrade_header_boundaries() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    for excess in [0, 1] {
        for boundary in ["reason", "field", "count", "total"] {
            with_peer(
                |mut stream| {
                    let host = stream.local_addr().unwrap().to_string();
                    let mut head = upgrade_head(&mut stream, &host, "/echo");
                    match boundary {
                        "reason" => {
                            head = head.replace("Switching Protocols", &"a".repeat(1024 + excess))
                        }
                        "field" => {
                            head.push_str(&format!("X-Pad: {}\r\n", "a".repeat(4096 - 9 + excess)))
                        }
                        "count" => head.push_str(&"X-Pad: a\r\n".repeat(64 - 3 + excess)),
                        "total" => {
                            let extra = (16_384 + excess) - head.len() - 2;
                            for index in 0..4 {
                                let line = extra / 4 + usize::from(index < extra % 4);
                                head.push_str(&format!("X-Pad: {}\r\n", "a".repeat(line - 9)));
                            }
                            assert_eq!(head.len() + 2, 16_384 + excess);
                        }
                        _ => unreachable!(),
                    }
                    head.push_str("\r\n");
                    let mut wire = head.into_bytes();
                    if excess == 0 {
                        frame(&mut wire, 0x88, b"");
                    }
                    stream.write_all(&wire).unwrap();
                    if excess == 0 {
                        masked(&mut stream, 0x88, b"");
                    }
                    peer_closed(&mut stream);
                },
                |url| {
                    let rt = runtime();
                    let url = format!("{}/echo", url.replacen("http:", "ws:", 1));
                    let result = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(())));
                    if excess == 0 {
                        event(&rt, result.unwrap(), &[8]);
                    } else {
                        code(result, LIMIT);
                    }
                },
            );
            assert_eq!(limits::snapshot(), before);
        }
    }
}

/// 生成包含原始转义和第二个查询问号的 4096 字节 URL 的资源部分。
fn resource_at_url_limit(host: &str) -> String {
    let suffix = "%E4%B8%AD?x=%20?b";
    let pad = 4096 - "ws://".len() - host.len() - 1 - suffix.len();
    format!("/{}{suffix}", "a".repeat(pad))
}

#[test]
/// 变异 authority、路径和查询，核对无宿主 I/O 的拒绝及有效长 URL 的写入。
fn websocket_url_injection_and_length() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    let before = limits::snapshot();
    let resolver = resolver::socket();
    let mut rt = runtime();
    rt.resolver_server = Some(resolver.local_addr().unwrap());
    let observed = EVENTS.get();
    let mut state = SEED;
    for part in ["a.example.test", "/path", "?query=value"] {
        for invalid in [
            "\r", "\n", "\0", "\t", "\x7f", "%0d", "%0A", "%00", "%gg", "#",
        ] {
            let mut mutated = part.to_owned();
            let index = 1 + sample(&mut state) as usize % (part.len() - 1);
            mutated.insert_str(index, invalid);
            let url = format!(
                "ws://{}",
                "a.example.test/path?query=value".replace(part, &mutated)
            );
            code(rt.ws_connect(&url, 150, WS, run(&mut || Ok(()))), INVALID);
        }
    }
    assert_eq!(EVENTS.get(), observed);
    with_peer(
        |mut stream| {
            let host = stream.local_addr().unwrap().to_string();
            upgrade_at(
                &mut stream,
                b"\x88\x00",
                &host,
                &resource_at_url_limit(&host),
            );
            masked(&mut stream, 0x88, b"");
            peer_closed(&mut stream);
        },
        |url| {
            let host = url.strip_prefix("http://").unwrap();
            let url = format!("ws://{host}{}", resource_at_url_limit(host));
            assert_eq!(url.len(), 4096);
            code(
                rt.ws_connect(&format!("{url}x"), 3000, WS, run(&mut || Ok(()))),
                LIMIT,
            );
            assert_eq!(EVENTS.get(), observed);
            let client = rt.ws_connect(&url, 3000, WS, run(&mut || Ok(()))).unwrap();
            event(&rt, client, &[8]);
        },
    );
    assert_eq!(limits::snapshot(), before);
}

#[test]
/// 交付后的复用消息缓冲不接纳孤立续帧，控制帧后仍可开启下一条消息。
fn websocket_reused_message_buffer_boundaries() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    limits::reset_client_rate();
    connected(
        |mut stream| {
            upgrade(&mut stream, b"\x82\x01a\x89\x01b\x80\x00");
            masked(&mut stream, 0x8a, b"b");
            masked(&mut stream, 0x88, &1002u16.to_be_bytes());
            peer_closed(&mut stream);
        },
        |rt, client| {
            event(rt, client, &[2, b'a']);
            event(rt, client, &[9, b'b']);
            code(call(rt, client, WsAction::Receive), PROTOCOL);
        },
    );
    connected(
        |mut stream| {
            upgrade(&mut stream, b"\x82\x01a\x82\x01b\x88\x00");
            masked(&mut stream, 0x88, b"");
            peer_closed(&mut stream);
        },
        |rt, client| {
            event(rt, client, &[2, b'a']);
            event(rt, client, &[2, b'b']);
            event(rt, client, &[8]);
        },
    );
}
