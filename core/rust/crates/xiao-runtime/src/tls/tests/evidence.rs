//! B7 冻结补测。所有 TLS 记录经 Runtime，传输留在进程内。

use std::sync::mpsc;
use std::thread;
use std::time::Instant;

use rustls::pki_types::pem::PemObject;
use rustls::server::{ClientHello, ResolvesServerCert};
use rustls::sign::CertifiedKey;
use xiao_intrinsics::{CryptoOperation, CryptoOperation::*};

use super::*;
use crate::ArrayHandle;
use crate::crypto::tests::{Corpus, hex};
use crate::crypto_intrinsics::CryptoRequest;

/// 从随证据归档的公开测试夹具读取固定字节。
macro_rules! fixture_bytes {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../docs/DevDocs/assets/20o-b7/entry-20261205-b7-7c-evidence/fixtures/",
            $name
        ))
    };
}

/// 锁定的 WebPKI 允许六级中间 CA。
const DEPTH: usize = 6;
/// 已签名的 TLS 1.3 Certificate 消息体大小。
const SMALL_CERTIFICATE_BODY: usize = 60_000;
const LARGE_CERTIFICATE_BODY: usize = 70_000;

/// 从测试根与逐级签发的中间证书构造 TLS 证书列表。
fn signed_chain(depth: usize) -> (RootCertStore, Vec<CertificateDer<'static>>) {
    assert!((DEPTH..=DEPTH + 1).contains(&depth));
    let mut certificates = CertificateDer::pem_slice_iter(fixture_bytes!("chain.pem"))
        .collect::<std::result::Result<Vec<_>, _>>()
        .unwrap();
    assert_eq!(certificates.len(), 10);
    let mut roots = RootCertStore::empty();
    roots.add(certificates[0].clone()).unwrap();
    let leaf = certificates.swap_remove(depth + 2);
    let chain = std::iter::once(leaf)
        .chain(certificates[1..=depth].iter().rev().cloned())
        .collect();
    (roots, chain)
}

/// 创建测试根签发的长消息。填充是叶证书的非关键扩展。
fn sized_chain(oversized: bool) -> (RootCertStore, Vec<CertificateDer<'static>>) {
    let (roots, mut chain) = signed_chain(DEPTH);
    let (compressed, size): (&[u8], usize) = if oversized {
        (fixture_bytes!("leaf-70000.der.gz"), LARGE_CERTIFICATE_BODY)
    } else {
        (fixture_bytes!("leaf-60000.der.gz"), SMALL_CERTIFICATE_BODY)
    };
    let mut der = Vec::new();
    flate2::read::GzDecoder::new(compressed)
        .take(size as u64)
        .read_to_end(&mut der)
        .unwrap();
    chain[0] = CertificateDer::from(der);
    assert_eq!(
        4 + chain.iter().map(|cert| 5 + cert.len()).sum::<usize>(),
        size
    );
    (roots, chain)
}

/// 发出指定已签名证书链的首轮服务器握手。
fn signed_flight(session: &mut TlsSession, chain: Vec<CertificateDer<'static>>) -> Vec<u8> {
    let mut server = peer_with_chain(
        ALPN,
        config::provider(),
        &rustls::version::TLS13,
        chain,
        fixture_bytes!("leaf.pk8"),
    );
    assert!(accept_peer(&mut server, &drain_output(session)));
    from_peer(&mut server)
}

/// 为进程内的证书消息大小用例提供已签名的测试身份。
#[derive(Debug)]
struct SizedCertResolver(Arc<CertifiedKey>);

impl ResolvesServerCert for SizedCertResolver {
    fn resolve(&self, hello: ClientHello<'_>) -> Option<Arc<CertifiedKey>> {
        assert_eq!(hello.server_name(), Some(NAME));
        Some(Arc::clone(&self.0))
    }
}

/// 比较两个证书消息体经同一 TLS 1.3 记录路径到达客户端的结果。
#[test]
fn b7_tls_certificate_message_size() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let max = RuntimeValue::Int(1);
    for (oversized, body) in [
        (false, SMALL_CERTIFICATE_BODY),
        (true, LARGE_CERTIFICATE_BODY),
    ] {
        let (roots, chain) = sized_chain(oversized);
        let provider = Arc::new(config::provider());
        let key = provider
            .key_provider
            .load_private_key(PrivatePkcs8KeyDer::from(fixture_bytes!("leaf.pk8").to_vec()).into())
            .unwrap();
        let identity = Arc::new(CertifiedKey::new(chain, key));
        let mut server_config = ServerConfig::builder_with_provider(provider)
            .with_protocol_versions(&[&rustls::version::TLS13])
            .unwrap()
            .with_no_client_auth()
            .with_cert_resolver(Arc::new(SizedCertResolver(Arc::clone(&identity))));
        server_config.alpn_protocols = vec![ALPN.to_vec()];
        server_config.send_tls13_tickets = 0;
        let mut server = ServerConnection::new(Arc::new(server_config)).unwrap();
        let mut session =
            fixture_with_roots(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS, roots);
        assert!(accept_peer(&mut server, &drain_output(&mut session)));
        assert!(server.is_handshaking());
        let wire = from_peer(&mut server);
        assert!((body + 4..HANDSHAKE_BYTES).contains(&wire.len()));
        assert_eq!(protected_bytes(), SESSION_PEAK_BYTES);

        let (prefix, tail) = wire.split_at(wire.len() - 1);
        let result = prefix
            .chunks(CHUNK_BYTES - 1)
            .try_for_each(|part| {
                assert_eq!(
                    feed(&mut session, &values(part), BOTH, ready)?,
                    "handshaking"
                );
                assert_eq!(session.live_mut().plaintext.len(), 0);
                assert_error(read(&mut session, &max, CLOCK, ready), "TLS_STATE");
                Ok(())
            })
            .and_then(|()| feed(&mut session, &values(tail), BOTH, ready));
        let received = session.inbound.wire;
        let outcome = match result {
            Ok(phase) => {
                assert_eq!(phase, "open");
                assert_eq!(received, wire.len());
                let engine = session.live_mut().engine();
                assert_eq!(engine.protocol_version(), Some(ProtocolVersion::TLSv1_3));
                assert_eq!(engine.alpn_protocol(), Some(ALPN));
                assert_eq!(engine.peer_certificates(), Some(identity.cert.as_slice()));
                assert!(accept_peer(&mut server, &drain_output(&mut session)));
                assert!(!server.is_handshaking());
                assert!(read_bytes(&mut session, CHUNK_BYTES).is_empty());
                send_bytes(&mut session, &peer_data(&mut server, b"B7"), 1);
                assert_eq!(read_bytes(&mut session, CHUNK_BYTES), b"B7");
                destroy(&mut session, ready).unwrap();
                "open"
            }
            Err(failure) => {
                assert!(oversized, "60,000 字节对照身份未完成握手: {failure:?}");
                assert_error::<()>(Err(failure), "TLS_FAILED");
                assert_eq!(state(&mut session, ready).unwrap(), "failed");
                assert!(session.live.is_none());
                assert_error(read(&mut session, &max, CLOCK, ready), "TLS_STATE");
                assert_error(take_output(&mut session, &max, CLOCK, ready), "TLS_STATE");
                "TLS_FAILED"
            }
        };
        assert_eq!(protected_bytes(), 0);
        println!(
            "B7-TLS-MESSAGE body={body} flight={} feed_wire={received} result={outcome} partial_plaintext=0 protected_bytes=0",
            wire.len(),
        );
    }
}

/// 按固定参数流切分线上字节，保留原始片段顺序和失败身份。
fn feed_plan(session: &mut TlsSession, wire: &[u8], plan: &[usize]) -> Result<(), &'static str> {
    let mut rest = wire;
    for &size in plan.iter().cycle() {
        if rest.is_empty() {
            break;
        }
        let (part, remaining) = rest.split_at(size.min(rest.len()));
        feed(session, &values(part), BOTH, ready)?;
        rest = remaining;
    }
    Ok(())
}

/// 运行有界随机切分、完整认证、关闭和固定证书变体。
#[test]
fn b7_tls_corpus() {
    const SEED: u64 = 0x7c0e_7151_6c13_0001;
    const RECORD_CASES: usize = 24;
    const CERT_CASES: usize = 8;
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let mut corpus = Corpus::new(SEED);
    for case in 0..RECORD_CASES {
        let plan = [
            1,
            1 + corpus.below(CHUNK_BYTES),
            1 + corpus.below(CHUNK_BYTES),
            CHUNK_BYTES,
        ];
        let marker = corpus.below(256) as u8;
        match case % 4 {
            0 => handshake_app_close(&plan, marker),
            1 => partial_application(marker),
            2 => {
                let (mut session, mut server) = open_pair();
                let mut wire = peer_data(&mut server, &[marker; 47]);
                server.send_close_notify();
                let close = from_peer(&mut server);
                let cut = 1 + corpus.below(close.len() - 1);
                wire.extend_from_slice(&close[..cut]);
                feed_plan(&mut session, &wire, &plan).unwrap();
                assert_error(eof(&mut session, CLOCK, ready), "TLS_FAILED");
                assert!(session.phase == Some(Phase::Failed(Abort::Truncated)));
                assert!(session.live.is_none());
            }
            _ => {
                let (mut session, mut server) = open_pair();
                let mut wire = peer_data(&mut server, &[marker; 47]);
                let mut bad = peer_data(&mut server, &[marker; 29]);
                let tag_index = bad.len() - 1 - corpus.below(16);
                bad[tag_index] ^= 1;
                wire.extend_from_slice(&bad);
                assert_error(feed_plan(&mut session, &wire, &plan), "TLS_FAILED");
                assert!(session.phase == Some(Phase::Failed(Abort::Protocol)));
                assert!(session.live.is_none());
                assert_error(
                    read(&mut session, &RuntimeValue::Int(1), CLOCK, ready),
                    "TLS_STATE",
                );
            }
        }
        assert_eq!(protected_bytes(), 0, "case={case}");
    }
    for case in 0..CERT_CASES {
        let depth = DEPTH + case % 2;
        let (roots, mut chain) = signed_chain(depth);
        let index = 1 + corpus.below(depth);
        let plan = [1, 1 + corpus.below(CHUNK_BYTES), CHUNK_BYTES];
        match case % 4 {
            2 => {
                chain.remove(index);
            }
            3 => {
                let mut cert = chain[index].to_vec();
                *cert.last_mut().unwrap() ^= 1;
                chain[index] = CertificateDer::from(cert);
            }
            _ => {}
        }
        let mut session =
            fixture_with_roots(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS, roots);
        let wire = signed_flight(&mut session, chain);
        let result = feed_plan(&mut session, &wire, &plan);
        if case % 4 == 0 {
            result.unwrap();
            assert!(session.phase == Some(Phase::Open));
        } else {
            assert_error(result, "TLS_FAILED");
            assert!(session.phase == Some(Phase::Failed(Abort::Certificate)));
            assert!(session.live.is_none());
        }
    }
    assert_eq!(protected_bytes(), 0);
    corpus.report("tls", RECORD_CASES + CERT_CASES);
}

/// 让最后一片同时完成握手和应用数据认证，再处理认证关闭。
fn handshake_app_close(plan: &[usize], marker: u8) {
    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let mut server = peer(ALPN, false, false, 0);
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    let mut wire = from_peer(&mut server);
    wire.extend_from_slice(&peer_data(&mut server, &[marker; 37]));
    server.send_close_notify();
    wire.extend_from_slice(&from_peer(&mut server));
    assert_eq!(
        feed(&mut session, &values(&wire[..1]), BOTH, ready).unwrap(),
        "handshaking"
    );
    assert_error(
        read(&mut session, &RuntimeValue::Int(1), CLOCK, ready),
        "TLS_STATE",
    );
    feed_plan(&mut session, &wire[1..], &plan[1..]).unwrap();
    assert!(session.phase == Some(Phase::Closing));
    assert_eq!(read_bytes(&mut session, CHUNK_BYTES), [marker; 37]);
    finish(&mut session, CLOCK, ready).unwrap();
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    assert!(!server.is_handshaking());
    assert!(session.phase == Some(Phase::Closed));
    eof(&mut session, CLOCK, ready).unwrap();
}

/// 强制提交 1 与 16,384 字节片段，缺最后字节时无法读到明文。
fn partial_application(marker: u8) {
    let (mut session, mut server) = open_pair();
    let data = vec![marker; CHUNK_BYTES];
    let wire = peer_data(&mut server, &data);
    assert_eq!(wire.len(), CHUNK_BYTES + RECORD_OVERHEAD);
    for part in [
        &wire[..1],
        &wire[1..CHUNK_BYTES + 1],
        &wire[CHUNK_BYTES + 1..wire.len() - 1],
    ] {
        assert_eq!(
            feed(&mut session, &values(part), BOTH, ready).unwrap(),
            "open"
        );
        assert!(read_bytes(&mut session, CHUNK_BYTES).is_empty());
    }
    assert_eq!(
        feed(&mut session, &values(&wire[wire.len() - 1..]), BOTH, ready).unwrap(),
        "open"
    );
    assert_eq!(read_bytes(&mut session, CHUNK_BYTES), data);
}

/// 核对冻结的两条公开消息，并实测固定转录无法驱动当前客户端完成握手。
#[test]
fn b7_rfc8448_messages() {
    use ring::digest::{SHA256, digest};
    use rustls::internal::msgs::base::Payload;
    use rustls::internal::msgs::message::{Message, PlainMessage};
    use rustls::{ContentType, HandshakeType};

    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let client = fixture_bytes!("rfc8448-client.bin");
    let server = fixture_bytes!("rfc8448-server.bin");
    for (record, version, kind, expected, random) in [
        (
            client.as_slice(),
            ProtocolVersion::TLSv1_0,
            HandshakeType::ClientHello,
            "4db255f30da09a407c841720be831a06a5aa9b3662a5f44267d37706b73c2b8c",
            "cb34ecb1e78163ba1c38c6dacb196a6dffa21a8d9912ec18a2ef6283024dece7",
        ),
        (
            &server[..95],
            ProtocolVersion::TLSv1_2,
            HandshakeType::ServerHello,
            "ed88d69f6adbcad682d3ba8cb92bf5692f0f2e9fb9279bce54673bbd0b08d5f9",
            "a6af06a4121860dc5e6e60249cd34c95930c8ac5cb1434dac155772ed3e26928",
        ),
    ] {
        let payload = &record[5..];
        assert_eq!(record[0], u8::from(ContentType::Handshake));
        assert_eq!(
            usize::from(u16::from_be_bytes([record[3], record[4]])),
            payload.len()
        );
        assert_eq!(hex(digest(&SHA256, payload).as_ref()), expected);
        assert_eq!(hex(&payload[6..38]), random);
        let message = Message::try_from(PlainMessage {
            typ: ContentType::Handshake,
            version,
            payload: Payload::new(payload.to_vec()),
        })
        .unwrap();
        assert!(message.is_handshake_type(kind));
    }
    // ServerHello 之后紧跟 674 字节 TLSCiphertext，类型字段为 application_data。
    let encrypted = &server[95..];
    assert_eq!(&encrypted[..5], &[23, 3, 3, 2, 162]);
    assert_eq!(encrypted[5..].len(), 674);
    assert_eq!(
        hex(digest(&SHA256, encrypted).as_ref()),
        "a073d654259fa22ebda69c8b1207c06498a2619e8176e09575ff769dbe779f1e",
    );

    let mut session = fixture(NAME, b"", fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let live_hello = drain_output(&mut session);
    // 5 字节记录头、4 字节握手头、2 字节版本及 32 字节 random。
    const SESSION_ID_LEN_OFFSET: usize = 43;
    assert_eq!(client[SESSION_ID_LEN_OFFSET], 0);
    assert_eq!(server[SESSION_ID_LEN_OFFSET], 0);
    assert_eq!(live_hello[SESSION_ID_LEN_OFFSET], 32);
    assert_ne!(
        live_hello[11..SESSION_ID_LEN_OFFSET],
        client[11..SESSION_ID_LEN_OFFSET]
    );
    // 客户端单独接收 ServerHello，再接收随后的固定加密记录。
    assert_eq!(
        feed(&mut session, &values(&server[..95]), BOTH, ready).unwrap(),
        "handshaking"
    );
    assert_error(
        feed_plan(&mut session, encrypted, &[1, 90, CHUNK_BYTES]),
        "TLS_FAILED",
    );
    assert!(session.phase == Some(Phase::Failed(Abort::Protocol)));
    assert!(session.live.is_none());
    assert_eq!(protected_bytes(), 0);
    println!(
        "B7-RFC8448 hello_bytes=196,90 randoms=matched sequence=client_hello,server_hello,encrypted_record encrypted_bytes=674 fixture_session_id=0 live_session_id=32 fixed_server_flight=TLS_FAILED replay=unavailable"
    );
}

/// 检查签发深度、消息体极限、私有内存与同一握手片的期限和取消顺序。
#[test]
fn b7_tls_worst_case() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    {
        let (roots, chain) = sized_chain(false);
        let start_heap = HeapCallScope::new();
        let mut session =
            fixture_with_roots(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS, roots);
        let start_peak = start_heap.peak_live_bytes();
        drop(start_heap);
        let wire = signed_flight(&mut session, chain);
        let parts = wire.chunks(CHUNK_BYTES - 1).map(values).collect::<Vec<_>>();
        let feed_heap = HeapCallScope::new();
        let start = Instant::now();
        let result = parts
            .iter()
            .try_for_each(|part| feed(&mut session, part, BOTH, ready).map(drop));
        let elapsed = start.elapsed();
        let peak = start_peak + feed_heap.peak_live_bytes();
        drop(feed_heap);
        assert!(peak <= SESSION_PEAK_BYTES, "private_peak={peak}");
        result.unwrap();
        assert!(session.phase == Some(Phase::Open));
        assert_eq!(session.inbound.handshake, wire.len());
        println!(
            "B7-TLS-CERT body={SMALL_CERTIFICATE_BODY} depth={DEPTH} flight={} accepted=true peak_bytes={peak} feed_us={}",
            wire.len(),
            elapsed.as_micros(),
        );
    }

    for cancel_first in [true, false] {
        let clock = fixed_clock(READY_MS);
        let (roots, chain) = signed_chain(DEPTH);
        let mut session = fixture_with_roots(NAME, ALPN, Arc::clone(&clock), 1, roots);
        let wire = signed_flight(&mut session, chain);
        let split = wire.len() - 1;
        send_bytes(&mut session, &wire[..split], CHUNK_BYTES - 1);
        assert!(session.phase == Some(Phase::Handshaking));
        let tail = values(&wire[split..]);
        advance(&clock, Duration::from_millis(1));
        let cancel = || Err("X09-DRIVER-001");
        let before = session.inbound.wire;
        if cancel_first {
            interrupted(feed(&mut session, &tail, BOTH, cancel), "X09-DRIVER-001");
            assert!(session.phase == Some(Phase::Failed(Abort::Interrupted)));
        } else {
            assert_error(feed(&mut session, &tail, BOTH, ready), "TLS_TIMEOUT");
            interrupted(feed(&mut session, &tail, BOTH, cancel), "X09-DRIVER-001");
            assert!(session.phase == Some(Phase::Failed(Abort::Timeout)));
        }
        assert_eq!(session.inbound.wire, before);
        assert!(session.live.is_none());
        assert_eq!(remaining_ms(&mut session, CLOCK, ready).unwrap(), 0);
        assert_eq!(protected_bytes(), 0);
    }
    println!(
        "B7-TLS-DEADLINE order=cancel-first,timeout-first tail_published=false reclaimed=true"
    );
}

/// 用真实分派压满两个方向的队列，留下可用于事务断言的计费值。
fn fill_queues(session: &mut TlsSession, server: &mut ServerConnection) {
    let incoming = vec![0x53; CHUNK_BYTES];
    let outgoing = vec![RuntimeValue::Int(0x71); CHUNK_BYTES];
    for _ in 0..8 {
        send_bytes(session, &peer_data(server, &incoming), CHUNK_BYTES);
    }
    for _ in 0..7 {
        assert_eq!(
            write(session, &outgoing, CLOCK, ready).unwrap(),
            CHUNK_BYTES
        );
    }
    let last = &outgoing[..CHUNK_BYTES - 8 * RECORD_OVERHEAD];
    assert_eq!(write(session, last, CLOCK, ready).unwrap(), last.len());
    assert_eq!(session.live_mut().plaintext.len(), QUEUE_BYTES);
    assert_eq!(session.live_mut().ciphertext.len(), QUEUE_BYTES);
    let sent = session.outbound.wire;
    assert_error(write(session, &outgoing, CLOCK, ready), "TLS_BACKPRESSURE");
    assert_eq!(session.outbound.wire, sent);
}

/// 从真实请求发放或使用句柄。
fn request_call(
    request: &CryptoRequest,
    operation: CryptoOperation,
    arguments: &[&RuntimeValue],
) -> Result<RuntimeValue, &'static str> {
    request.execute(operation, arguments, BOTH, fixed_clock(READY_MS), ready)
}

/// 保持多个真实 AEAD 操作、Secret 和会话的预约，检查进程满载和释放重试。
#[test]
fn b7_protected_budget() {
    const PAYLOAD: usize = 65_536;
    const AD: usize = 16_384;
    const FRAME: usize = PAYLOAD + 12 + 16;
    const WORKER_BYTES: usize = 40 + FRAME * (1 + size_of::<RuntimeValue>()) + AD;
    const SYNC_TIMEOUT: Duration = Duration::from_secs(30);
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let (mut first, mut first_peer) = open_pair();
    let (mut second, mut second_peer) = open_pair();
    fill_queues(&mut first, &mut first_peer);
    fill_queues(&mut second, &mut second_peer);

    let (roots, chain) = sized_chain(false);
    let mut receiving =
        fixture_with_roots(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS, roots);
    let wire = signed_flight(&mut receiving, chain);
    let split = wire.len() - 1;
    let mut tail_slice = wire[split..].to_vec();
    *tail_slice.last_mut().unwrap() ^= 1;
    send_bytes(&mut receiving, &wire[..split], CHUNK_BYTES - 1);
    assert!(receiving.phase == Some(Phase::Handshaking));

    let owners: Vec<_> = (0..4).map(|_| CryptoRequest::default()).collect();
    let args = [&text(NAME), &text(""), &RuntimeValue::Int(MAX_TIMEOUT_MS)];
    let sessions: Vec<_> = (0..MAX_SESSIONS - 3)
        .map(|index| request_call(&owners[index % owners.len()], TlsClient, &args).unwrap())
        .collect();
    assert_error(
        request_call(owners.last().unwrap(), TlsClient, &args),
        "TLS_LIMIT_EXCEEDED",
    );
    let tls_bytes = MAX_SESSIONS * SESSION_PEAK_BYTES;
    assert_eq!(protected_bytes(), tls_bytes);

    let workers = (MAX_PROTECTED_BYTES - tls_bytes) / WORKER_BYTES;
    assert!(workers >= 2);
    let tail_bytes = MAX_PROTECTED_BYTES - tls_bytes - workers * WORKER_BYTES;
    let secret_owner = CryptoRequest::default();
    let tail = values(&tail_slice);
    thread::scope(|scope| {
        let (waiting, arrived) = mpsc::channel();
        let mut active = Vec::with_capacity(workers);
        for _ in 0..workers {
            let (release, resume) = mpsc::channel();
            let waiting = waiting.clone();
            let worker = scope.spawn(move || {
                let request = CryptoRequest::default();
                let key = request_call(&request, AeadNewKey, &[&text("auto")]).unwrap();
                let data = RuntimeValue::Array(
                    ArrayHandle::new(vec![RuntimeValue::Int(0x42); PAYLOAD]).unwrap(),
                );
                let ad = RuntimeValue::Array(
                    ArrayHandle::new(vec![RuntimeValue::Int(0x59); AD]).unwrap(),
                );
                let frame = request
                    .execute_with_output(
                        AeadSeal,
                        &[&key, &data, &ad],
                        BOTH,
                        || fixed_clock(READY_MS),
                        ready,
                        || {
                            waiting.send(()).unwrap();
                            resume.recv_timeout(SYNC_TIMEOUT).unwrap();
                            Ok(())
                        },
                    )
                    .unwrap();
                let RuntimeValue::Array(frame) = frame else {
                    panic!("AEAD 应发布完整帧");
                };
                assert_eq!(frame.len(), FRAME);
            });
            active.push((release, worker));
        }
        drop(waiting);
        for _ in 0..workers {
            arrived.recv_timeout(SYNC_TIMEOUT).unwrap();
        }
        assert_eq!(protected_bytes(), tls_bytes + workers * WORKER_BYTES);
        let read_secret = |bytes| {
            request_call(
                &secret_owner,
                CsprngRead,
                &[&RuntimeValue::Int(bytes as i64)],
            )
        };
        let secrets: Vec<_> = (0..tail_bytes.div_ceil(PAYLOAD))
            .map(|index| read_secret((tail_bytes - index * PAYLOAD).min(PAYLOAD)).unwrap())
            .collect();
        assert_eq!(protected_bytes(), 128 * 1024 * 1024);

        assert_error(read_secret(1), "CRYPTO_LIMIT_EXCEEDED");
        assert_error(
            crate::hash::digest("sha256", &[], ready),
            "CRYPTO_LIMIT_EXCEEDED",
        );
        assert_error(
            read(&mut first, &RuntimeValue::Int(1), CLOCK, ready),
            "CRYPTO_LIMIT_EXCEEDED",
        );
        assert_error(
            take_output(&mut second, &RuntimeValue::Int(1), CLOCK, ready),
            "CRYPTO_LIMIT_EXCEEDED",
        );
        assert_error(
            feed(&mut receiving, &tail, BOTH, ready),
            "CRYPTO_LIMIT_EXCEEDED",
        );
        assert_eq!(receiving.inbound.wire, split);
        assert_eq!(first.live_mut().plaintext.len(), QUEUE_BYTES);
        assert_eq!(second.live_mut().ciphertext.len(), QUEUE_BYTES);

        let (release, worker) = active.pop().unwrap();
        release.send(()).unwrap();
        worker.join().unwrap();
        let remaining = MAX_PROTECTED_BYTES - WORKER_BYTES;
        assert_eq!(protected_bytes(), remaining);
        assert_eq!(read_bytes(&mut first, 1), [0x53]);
        assert_eq!(output(&mut second, CHUNK_BYTES).len(), CHUNK_BYTES);
        assert_eq!(write(&mut second, &values(b"x"), CLOCK, ready).unwrap(), 1);
        assert!(crate::hash::digest("sha256", &[], ready).is_ok());
        drop(read_secret(1).unwrap());
        assert_error(feed(&mut receiving, &tail, BOTH, ready), "TLS_FAILED");
        assert!(receiving.phase == Some(Phase::Failed(Abort::Protocol)));
        assert_eq!(receiving.inbound.wire, wire.len());
        assert!(receiving.live.is_none());
        assert_eq!(protected_bytes(), remaining - SESSION_PEAK_BYTES);
        destroy(&mut receiving, ready).unwrap();
        let replacement = request_call(owners.last().unwrap(), TlsClient, &args).unwrap();
        assert_eq!(protected_bytes(), remaining);
        drop(replacement);
        println!(
            "B7-PRESSURE reserved={} tls={} full_duplex=2 queue_bytes={QUEUE_BYTES} aead={workers} secrets={} handshake_in={split} rejected=CRYPTO_LIMIT_EXCEEDED tls_failed=TLS_FAILED reclaimed={SESSION_PEAK_BYTES} retry=true",
            MAX_PROTECTED_BYTES,
            sessions.len() + 3,
            secrets.len(),
        );
        for (release, _) in &active {
            release.send(()).unwrap();
        }
        for (_, worker) in active {
            worker.join().unwrap();
        }
        drop(secrets);
    });
    drop((first, second, sessions));
    assert_eq!(LIVE_SESSIONS.load(Ordering::Relaxed), 0);
    assert_eq!(protected_bytes(), 0);
}
