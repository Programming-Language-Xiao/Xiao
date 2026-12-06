// 仅追加到 8ca9d195 的独立快照 tls/tests.rs，复用私有测试信任配置。
#[test]
fn b7_7a_openssl_interop() {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};
    use std::time::Instant;

    let address: SocketAddr = std::env::var("XIAO_B7_OPENSSL_PEER").unwrap().parse().unwrap();
    assert!(address.ip().is_loopback());
    let timeout = Duration::from_secs(8);
    let deadline = Instant::now() + timeout;
    let mut stream = loop {
        match TcpStream::connect_timeout(&address, timeout) {
            Ok(stream) => break stream,
            Err(error) if error.kind() == std::io::ErrorKind::ConnectionRefused
                && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(50));
            }
            Err(error) => panic!("回环对端连接失败 {:?}", error.kind()),
        }
    };
    stream.set_read_timeout(Some(timeout)).unwrap();
    stream.set_write_timeout(Some(timeout)).unwrap();

    let start = Instant::now();
    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let client_ns = start.elapsed().as_nanos();
    let outgoing = b"b7-7a\n";
    let expected = b"a7-7b\n";
    let mut plaintext = Vec::new();
    let mut wire = [0; 257];
    let mut sent = false;
    let mut finished = false;
    let mut feed_count = 0;
    let mut max_feed_ns = 0;
    let mut max_read_ns = 0;
    assert_eq!(roots().len(), 1);

    for _ in 0..128 {
        let phase = state(&mut session, ready).unwrap();
        if phase == "open" && !sent {
            assert_eq!(session.live_mut().engine().protocol_version(), Some(ProtocolVersion::TLSv1_3));
            assert_eq!(session.live_mut().engine().alpn_protocol(), Some(ALPN));
            assert_eq!(write(&mut session, &values(outgoing), CLOCK, ready).unwrap(), outgoing.len());
            sent = true;
        }
        if sent && plaintext.len() == expected.len() && !finished {
            assert!(plaintext == expected, "回显对账失败");
            finish(&mut session, CLOCK, ready).unwrap();
            finished = true;
        }
        stream.write_all(&drain_output(&mut session)).unwrap();
        if state(&mut session, ready).unwrap() == "closed" {
            eof(&mut session, CLOCK, ready).unwrap();
            destroy(&mut session, ready).unwrap();
            assert!(finished);
            println!("protocol=TLS1.3 alpn=xiao-test/1.0 phase=closed echo_bytes={} feed_count={feed_count}", expected.len());
            println!("fixed_utc_ms={READY_MS} test_roots=1 client_ns={client_ns} feed_max_ns={max_feed_ns} socket_read_max_ns={max_read_ns}");
            return;
        }
        let start = Instant::now();
        let received = stream.read(&mut wire).unwrap();
        max_read_ns = max_read_ns.max(start.elapsed().as_nanos());
        assert!(received > 0, "经认证关闭前 EOF");
        let part = values(&wire[..received]);
        let start = Instant::now();
        feed(&mut session, &part, BOTH, ready).unwrap();
        max_feed_ns = max_feed_ns.max(start.elapsed().as_nanos());
        feed_count += 1;
        if sent {
            plaintext.extend(read_bytes(&mut session, 32));
            assert!(plaintext.len() <= expected.len());
        }
    }
    panic!("未在片数上限内完成 TLS 互操作");
}

// 同一产品验证路径以默认根建立连接，从当前会话读取实际收到的公开证书摘要。
#[test]
fn b7_7a_public_chain() {
    use std::io::Write;
    use std::net::{SocketAddr, TcpStream};

    const HOST: &str = "www.mozilla.org";
    let address: SocketAddr = std::env::var("XIAO_B7_PUBLIC_PEER").unwrap().parse().unwrap();
    assert_eq!(address.port(), 443);
    let timeout = Duration::from_secs(8);
    let mut stream = TcpStream::connect_timeout(&address, timeout).unwrap();
    stream.set_read_timeout(Some(timeout)).unwrap();
    stream.set_write_timeout(Some(timeout)).unwrap();
    let mut session = client(
        &text(HOST),
        &text("http/1.1"),
        &RuntimeValue::Int(20_000),
        Arc::new(TimeContext::default()),
        BOTH,
        ready,
    )
    .unwrap();
    let mut wire = [0; 4096];
    for _ in 0..64 {
        stream.write_all(&drain_output(&mut session)).unwrap();
        if state(&mut session, ready).unwrap() == "open" {
            let engine = session.live_mut().engine();
            assert_eq!(engine.protocol_version(), Some(ProtocolVersion::TLSv1_3));
            assert_eq!(engine.alpn_protocol(), Some(b"http/1.1".as_slice()));
            let chain = engine.peer_certificates().expect("已认证的证书链");
            assert!(!chain.is_empty());
            for (position, cert) in chain.iter().enumerate() {
                let fingerprint = ring::digest::digest(&ring::digest::SHA256, cert.as_ref())
                    .as_ref()
                    .iter()
                    .map(|byte| format!("{byte:02x}"))
                    .collect::<String>();
                println!("chain[{position}] der_bytes={} sha256={fingerprint}", cert.len());
            }
            destroy(&mut session, ready).unwrap();
            println!("host={HOST} endpoint={address} protocol=TLS1.3 alpn=http/1.1 phase=open roots=mozilla");
            return;
        }
        let size = stream.read(&mut wire).unwrap();
        assert!(size > 0, "完成握手前 EOF");
        feed(&mut session, &values(&wire[..size]), BOTH, ready).unwrap();
    }
    panic!("未在片数上限内完成公网链握手");
}
