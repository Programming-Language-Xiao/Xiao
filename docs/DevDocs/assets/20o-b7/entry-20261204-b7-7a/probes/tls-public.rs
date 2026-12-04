//! 用候选发布 Runtime 的公开入口建立 TLS 1.3 会话。只报告状态、计数和耗时。

use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};

use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CryptoOperation::*};
use xiao_runtime::crypto_intrinsics::{CryptoRequest, Failure};
use xiao_runtime::{ArrayHandle, RuntimeValue, time::TimeContext};

const HOST: &str = "www.mozilla.org";
const MASK: u64 = CAPABILITY_CLOCK | CAPABILITY_CRYPTO;

fn text(value: &str) -> RuntimeValue {
    RuntimeValue::new_string(value).ok().expect("分配参数")
}

fn input(bytes: &[u8]) -> RuntimeValue {
    let values = bytes.iter().map(|&byte| RuntimeValue::Int(i64::from(byte)));
    RuntimeValue::Array(ArrayHandle::new(values.collect()).ok().expect("分配记录"))
}

fn output(value: &RuntimeValue) -> Vec<u8> {
    let RuntimeValue::Array(array) = value else {
        panic!("预期字节数组");
    };
    array
        .with_elements(|values| {
            values
                .iter()
                .map(|item| match item {
                    RuntimeValue::Int(byte) => u8::try_from(*byte).expect("字节范围"),
                    _ => panic!("预期整数"),
                })
                .collect()
        })
        .ok()
        .expect("借读字节数组")
}

fn main() {
    assert!(!xiao_runtime::test_failpoints_enabled());
    let address: SocketAddr = std::env::args().nth(1).expect("地址").parse().expect("套接字地址");
    assert_eq!(address.port(), 443);
    let timeout = Duration::from_secs(8);
    let start = Instant::now();
    let mut stream = TcpStream::connect_timeout(&address, timeout).expect("TCP 连接");
    let connect_ns = start.elapsed().as_nanos();
    stream.set_read_timeout(Some(timeout)).expect("TCP 读期限");
    stream.set_write_timeout(Some(timeout)).expect("TCP 写期限");

    let clock = Arc::new(TimeContext::default());
    let request = CryptoRequest::default();
    let call = |operation, inputs: &[&RuntimeValue]| {
        match request.execute(operation, inputs, MASK, Arc::clone(&clock), || Ok::<_, ()>(())) {
            Ok(value) => value,
            Err(Failure::Runtime(error)) => panic!("{operation:?} {}", error.code()),
            Err(Failure::Interrupted(())) => panic!("运行中断"),
        }
    };
    let start = Instant::now();
    let session = call(TlsClient, &[&text(HOST), &text("http/1.1"), &RuntimeValue::Int(20_000)]);
    let client_ns = start.elapsed().as_nanos();
    let mut wire = [0; 4096];
    let mut read_max_ns = 0;
    let mut feed_max_ns = 0;
    let mut received = 0;

    for _ in 0..64 {
        loop {
            let part = output(&call(TlsTakeOutput, &[&session, &RuntimeValue::Int(4096)]));
            if part.is_empty() {
                break;
            }
            stream.write_all(&part).expect("交付待发记录");
        }
        let RuntimeValue::Str(state) = call(TlsState, &[&session]) else {
            panic!("状态类型");
        };
        if state.with_str(|name| name == "open").expect("读取状态") {
            call(TlsDestroy, &[&session]);
            println!("host={HOST} endpoint={address} phase=open alpn=http/1.1");
            println!("feed_bytes={received} feed_max_ns={feed_max_ns} client_ns={client_ns} tcp_connect_ns={connect_ns} socket_read_max_ns={read_max_ns}");
            return;
        }
        let start = Instant::now();
        let size = stream.read(&mut wire).expect("接收记录");
        read_max_ns = read_max_ns.max(start.elapsed().as_nanos());
        assert!(size > 0, "完成握手前 EOF");
        received += size;
        let part = input(&wire[..size]);
        let start = Instant::now();
        call(TlsFeed, &[&session, &part]);
        feed_max_ns = feed_max_ns.max(start.elapsed().as_nanos());
    }
    panic!("未在片数上限内完成握手");
}
