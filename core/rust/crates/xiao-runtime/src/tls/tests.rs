//! 通过同一字节入口验证冻结契约。夹具仅用于本模块的进程内对端。

use std::cell::Cell;

#[cfg(feature = "b7-evidence")]
mod evidence;
use std::io::Read;
use std::sync::atomic::Ordering;
use std::time::Duration;

use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::{HandshakeKind, ProtocolVersion, RootCertStore, ServerConfig, ServerConnection};
use xiao_diagnostics::CAPABILITY_UNAVAILABLE_CODE;
use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_CRYPTO};

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::crypto::{BUDGET_TEST_LOCK, MAX_OPERATION_BYTES, MAX_PROTECTED_BYTES, protected_bytes};
use crate::operation_control::CHECKPOINT_NODES;
use crate::{
    ALLOCATION_CODE, CONCURRENCY_CANCELLED_CODE, RESOURCE_CLOSED_CODE, TYPE_MISMATCH_CODE,
};

/// 只允许取时的入口能力掩码。
const CLOCK: u64 = CAPABILITY_CLOCK;
/// 客户端启动和接收入口需要的能力掩码。
const BOTH: u64 = CLOCK | CAPABILITY_CRYPTO;
/// 固定为叶证书有效期内的 UTC 毫秒。
const READY_MS: i64 = 1_796_428_800_000;
/// 固定为叶证书过期后的 UTC 毫秒。
const EXPIRED_MS: i64 = 1_803_859_200_000;
/// 测试服务器证书的 DNS SAN。
const NAME: &str = "server.xiao.test";
/// 进程内对端协商的单个应用协议。
const ALPN: &[u8] = b"xiao-test/1.0";
/// 只为证书路径正例加载的测试信任锚。
const ROOT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/root.der"
));
/// 以测试信任锚签发的服务端叶证书。
const CERT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server.der"
));
/// 仅供进程内测试服务端加载的私钥。
const KEY: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server-key.pk8"
));

thread_local! {
    static WIPED_BYTES: Cell<(usize, bool)> = const { Cell::new((0, true)) };
    static WIPED_OUTPUT: Cell<(usize, bool)> = const { Cell::new((0, true)) };
}

/// 记录擦除过的区域长度和清零结果。
pub(super) fn observe_wipe(bytes: &[u8]) {
    let (total, zeroed) = WIPED_BYTES.get();
    WIPED_BYTES.set((
        total + bytes.len(),
        zeroed && bytes.iter().all(|&byte| byte == 0),
    ));
}

/// 记录未发布整数槽的擦除结果，避免保留原始值。
pub(super) fn observe_output_wipe(values: &[RuntimeValue]) {
    let (total, zeroed) = WIPED_OUTPUT.get();
    WIPED_OUTPUT.set((
        total + values.len(),
        zeroed
            && values
                .iter()
                .all(|value| matches!(value, RuntimeValue::Int(0))),
    ));
}

/// 串行验证会话契约，避免共享保护额度用例互相占用预算。
#[test]
fn frozen_contract() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    options_and_capabilities();
    verification_and_negotiation();
    transport_and_close();
    queue_limits();
    wire_and_shared_limits();
    deadlines_and_fail_closed();
    allocation_and_interruption();
    private_peak();
    assert_eq!(LIVE_SESSIONS.load(Ordering::Relaxed), 0);
    assert_eq!(protected_bytes(), 0);
}

/// 继续执行当前调用。
fn ready() -> CheckpointResult<&'static str> {
    Ok(())
}

/// 核对稳定错误码及通用失败诊断的脱敏边界。
fn assert_error<T>(result: Result<T, &str>, code: &str) {
    let Err(Failure::Runtime(error)) = result else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code);
    if code == "TLS_FAILED" {
        assert!(error.params().is_empty());
        assert_eq!(error.kind(), RuntimeErrorKind::Other);
    }
}

/// 核对原始中断沿独立错误通道返回。
fn interrupted<T>(result: Result<T, &str>, reason: &str) {
    assert!(matches!(result, Err(Failure::Interrupted(actual)) if actual == reason));
}

/// 在指定检查点注入一次子任务取消。
fn stop_at(nth: usize) -> impl FnMut() -> CheckpointResult<&'static str> {
    let mut count = 0;
    move || {
        count += 1;
        if count == nth {
            Err(CONCURRENCY_CANCELLED_CODE)
        } else {
            Ok(())
        }
    }
}

/// 固定证书墙钟，单调时间由测试显式推进。
fn fixed_clock(wall_ms: i64) -> Arc<TimeContext> {
    Arc::new(TimeContext::fixed(wall_ms, 0))
}

/// 通过 Runtime 的固定时钟路径推进时间。
fn advance(clock: &TimeContext, duration: Duration) {
    assert!(clock.sleep(duration, || None::<()>).unwrap().is_none());
}

/// 构造内核参数使用的 Runtime 字符串槽。
fn text(raw: &str) -> RuntimeValue {
    RuntimeValue::new_string(raw).unwrap()
}

/// 将对端记录或应用数据装入冻结的整数片段表示。
fn values(bytes: &[u8]) -> Vec<RuntimeValue> {
    bytes
        .iter()
        .map(|&byte| RuntimeValue::Int(i64::from(byte)))
        .collect()
}

/// 解出结果槽以检查字节顺序和内容。
fn bytes(values: &[RuntimeValue]) -> Vec<u8> {
    values
        .iter()
        .map(|value| crate::crypto::byte_value(value).unwrap())
        .collect()
}

/// 加载唯一的本地测试根，仍由默认 WebPKI 验证。
fn roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    assert!(roots.add(CertificateDer::from(ROOT)).is_ok());
    roots
}

/// 以测试根启动使用产品配置的客户端。
fn fixture(name: &str, alpn: &[u8], clock: Arc<TimeContext>, timeout: i64) -> TlsSession {
    fixture_with_roots(name, alpn, clock, timeout, roots())
}

/// 使用指定测试根，沿冻结验证路径启动客户端。
fn fixture_with_roots(
    name: &str,
    alpn: &[u8],
    clock: Arc<TimeContext>,
    timeout: i64,
    roots: RootCertStore,
) -> TlsSession {
    client_inner(
        &text(name),
        &text(std::str::from_utf8(alpn).unwrap()),
        &RuntimeValue::Int(timeout),
        clock,
        BOTH,
        ready,
        || Ok(()),
        Some(roots),
    )
    .unwrap()
}

/// 创建内存对端，按用例选协议、组及证书消息长度。
fn peer(alpn: &[u8], tls12: bool, retry_group: bool, chain_len: usize) -> ServerConnection {
    use rustls::crypto::ring::{cipher_suite, kx_group};

    let mut provider = config::provider();
    let version = if tls12 {
        provider.cipher_suites = vec![cipher_suite::TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256];
        &rustls::version::TLS12
    } else {
        &rustls::version::TLS13
    };
    if retry_group {
        provider.kx_groups = vec![kx_group::SECP256R1];
    }
    let mut chain = vec![CertificateDer::from(CERT)];
    chain.extend(std::iter::repeat_n(CertificateDer::from(ROOT), chain_len));
    peer_with_chain(alpn, provider, version, chain, KEY)
}

/// 用内存对端发送指定证书链，不改变客户端的验证配置。
fn peer_with_chain(
    alpn: &[u8],
    provider: rustls::crypto::CryptoProvider,
    version: &'static rustls::SupportedProtocolVersion,
    chain: Vec<CertificateDer<'static>>,
    key: &[u8],
) -> ServerConnection {
    let mut config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&[version])
        .unwrap_or_else(|_| panic!("测试对端协议配置失败"))
        .with_no_client_auth()
        .with_single_cert(chain, PrivatePkcs8KeyDer::from(key.to_vec()).into())
        .unwrap_or_else(|_| panic!("测试对端身份加载失败"));
    config.send_tls13_tickets = 0;
    config.send_half_rtt_data = version.version == ProtocolVersion::TLSv1_3;
    if !alpn.is_empty() {
        config.alpn_protocols = vec![alpn.to_vec()];
    }
    ServerConnection::new(Arc::new(config)).unwrap_or_else(|_| panic!("测试对端创建失败"))
}

/// 让对端依次读客户端片段并处理记录。
fn accept_peer(server: &mut ServerConnection, mut wire: &[u8]) -> bool {
    while !wire.is_empty() {
        assert!(server.read_tls(&mut wire).is_ok_and(|length| length != 0));
        if server.process_new_packets().is_err() {
            return false;
        }
    }
    true
}

/// 收集对端当前可交付的全部线上字节。
fn from_peer(server: &mut ServerConnection) -> Vec<u8> {
    let mut wire = Vec::new();
    while server.wants_write() {
        assert!(server.write_tls(&mut wire).is_ok_and(|length| length != 0));
    }
    wire
}

/// 用对端引擎生成包含指定应用数据的加密记录。
fn peer_data(server: &mut ServerConnection, plaintext: &[u8]) -> Vec<u8> {
    assert!(server.writer().write_all(plaintext).is_ok());
    from_peer(server)
}

/// 从客户端一次取出至多指定长度的待发字节。
fn output(session: &mut TlsSession, max: usize) -> Vec<u8> {
    bytes(&take_output(session, &RuntimeValue::Int(max as i64), CLOCK, ready).unwrap())
}

/// 按入口片段限制逐次取出所有待发密文。
fn drain_output(session: &mut TlsSession) -> Vec<u8> {
    let mut all = Vec::new();
    loop {
        let part = output(session, CHUNK_BYTES);
        if part.is_empty() {
            return all;
        }
        all.extend_from_slice(&part);
    }
}

/// 从客户端取出至多指定长度的已认证明文。
fn read_bytes(session: &mut TlsSession, max: usize) -> Vec<u8> {
    bytes(&read(session, &RuntimeValue::Int(max as i64), CLOCK, ready).unwrap())
}

/// 按给定分片粒度将对端字节交给客户端入口。
fn send_bytes(session: &mut TlsSession, wire: &[u8], chunk: usize) {
    for part in wire.chunks(chunk) {
        if let Err(error) = feed(session, &values(part), BOTH, ready) {
            panic!("测试对端记录未被接纳: {error:?}");
        }
    }
}

/// 完成普通或带 HelloRetryRequest 的双向握手。
fn handshake(session: &mut TlsSession, server: &mut ServerConnection, chunk: usize) {
    for _ in 0..3 {
        let wire = drain_output(session);
        assert!(!wire.is_empty() && accept_peer(server, &wire));
        send_bytes(session, &from_peer(server), chunk);
        if state(session, ready).unwrap() == "open" {
            assert!(accept_peer(server, &drain_output(session)));
            assert!(!server.is_handshaking());
            return;
        }
    }
    panic!("握手未完成");
}

/// 为应用读写和关闭测试构造已认证的连接两端。
fn open_pair() -> (TlsSession, ServerConnection) {
    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let mut server = peer(ALPN, false, false, 0);
    handshake(&mut session, &mut server, CHUNK_BYTES);
    (session, server)
}

/// 核对选项边界、密码配置和能力拒绝顺序。
fn options_and_capabilities() {
    let checkpoint =
        || -> CheckpointResult<&str> { panic!("未授权调用进入了运行控制") };
    /// 让各用例以自己的根控制启动产品信任配置。
    fn start(
        name: &RuntimeValue,
        alpn: &RuntimeValue,
        timeout: &RuntimeValue,
        granted: u64,
        checkpoint: impl FnMut() -> CheckpointResult<&'static str>,
    ) -> Result<TlsSession, &'static str> {
        client(
            name,
            alpn,
            timeout,
            fixed_clock(READY_MS),
            granted,
            checkpoint,
        )
    }
    let invalid = RuntimeValue::Int(0);
    let name = text(NAME);
    let empty = text("");
    assert_error(
        start(&invalid, &empty, &invalid, 0, ready),
        TYPE_MISMATCH_CODE,
    );
    for (granted, missing) in [
        (0, "clock"),
        (CAPABILITY_CRYPTO, "clock"),
        (CLOCK, "crypto"),
    ] {
        let Err(Failure::Runtime(error)) = client(
            &name,
            &empty,
            &invalid,
            fixed_clock(READY_MS),
            granted,
            checkpoint,
        ) else {
            panic!("预期能力拒绝")
        };
        assert_eq!(error.code(), CAPABILITY_UNAVAILABLE_CODE);
        assert!(matches!(
            error.context().get("capability"),
            Some(crate::DiagnosticParam::Text(actual)) if actual == missing
        ));
    }
    interrupted(
        start(&name, &empty, &invalid, BOTH, || Err("X09-DRIVER-001")),
        "X09-DRIVER-001",
    );
    for raw in [
        "",
        "local",
        ".test",
        "server..test",
        "server.test.",
        "-a.test",
        "a-.test",
        "*.test",
        "a_b.test",
        "127.0.0.1",
        "[::1]",
        "é.test",
        "a.xn--b.test",
        "XN--a.test",
        "a.t3st",
    ] {
        assert_error(
            start(&text(raw), &empty, &RuntimeValue::Int(1), BOTH, ready),
            "TLS_INVALID_OPTION",
        );
    }
    let label = "z".repeat(63);
    let max = format!("{label}.{label}.{label}.{}", "a".repeat(61));
    assert_eq!(max.len(), 253);
    assert!(config::validate_hostname(&max).is_ok());
    assert!(config::validate_hostname(&format!("{max}a")).is_err());
    assert!(config::validate_hostname(&format!("a{label}.test")).is_err());
    for raw in [
        "a b".to_owned(),
        "a,b".into(),
        "a\0b".into(),
        "π".into(),
        "a".repeat(33),
    ] {
        assert_error(
            start(&name, &text(&raw), &RuntimeValue::Int(1), BOTH, ready),
            "TLS_INVALID_OPTION",
        );
    }
    assert!(Alpn::parse(&"A._/9-".repeat(6)[..32]).is_ok());
    for timeout in [-1, 0, MAX_TIMEOUT_MS + 1, i64::MAX] {
        assert_error(
            start(&name, &empty, &RuntimeValue::Int(timeout), BOTH, ready),
            "TLS_INVALID_OPTION",
        );
    }

    let provider = config::provider();
    let suites = provider
        .cipher_suites
        .iter()
        .map(|suite| suite.suite())
        .collect::<Vec<_>>();
    assert_eq!(
        suites,
        [
            rustls::CipherSuite::TLS13_AES_128_GCM_SHA256,
            rustls::CipherSuite::TLS13_AES_256_GCM_SHA384,
            rustls::CipherSuite::TLS13_CHACHA20_POLY1305_SHA256,
        ]
    );
    let groups = provider
        .kx_groups
        .iter()
        .map(|group| group.name())
        .collect::<Vec<_>>();
    assert_eq!(
        groups,
        [rustls::NamedGroup::X25519, rustls::NamedGroup::secp256r1]
    );
    assert_eq!(
        config::mozilla_roots().len(),
        webpki_roots::TLS_SERVER_ROOTS.len()
    );
    let mut session = start(&name, &empty, &RuntimeValue::Int(1), BOTH, ready).unwrap();
    assert_eq!(remaining_ms(&mut session, CLOCK, ready).unwrap(), 1);
    assert_eq!(format!("{session:?}"), "TlsSession");
    assert_error(
        feed(&mut session, &[], CLOCK, checkpoint),
        CAPABILITY_UNAVAILABLE_CODE,
    );
    assert_error(
        write(&mut session, &[], 0, checkpoint),
        CAPABILITY_UNAVAILABLE_CODE,
    );
    assert_error(
        read(&mut session, &invalid, 0, checkpoint),
        CAPABILITY_UNAVAILABLE_CODE,
    );
    assert_error(
        take_output(&mut session, &empty, 0, checkpoint),
        TYPE_MISMATCH_CODE,
    );
}

/// 通过真实握手验证名称、证书、协议、ALPN 和半往返数据。
fn verification_and_negotiation() {
    let mut session = fixture(
        "SeRvEr.XiAo.TeSt",
        ALPN,
        fixed_clock(READY_MS),
        MAX_TIMEOUT_MS,
    );
    let mut server = peer(ALPN, false, true, 0);
    handshake(&mut session, &mut server, 7);
    assert_eq!(server.server_name(), Some(NAME));
    assert!(server.alpn_protocol() == Some(ALPN));
    assert_eq!(server.protocol_version(), Some(ProtocolVersion::TLSv1_3));
    assert_eq!(
        server.handshake_kind(),
        Some(HandshakeKind::FullWithHelloRetryRequest)
    );

    let mut session = fixture(NAME, b"", fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let mut server = peer(b"", false, false, 0);
    handshake(&mut session, &mut server, CHUNK_BYTES);
    assert!(server.alpn_protocol().is_none());

    // 同一片同时承载握手结尾和应用记录，只有完整认证和协商通过才可发布。
    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let mut server = peer(ALPN, false, false, 0);
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    let mut wire = from_peer(&mut server);
    wire.extend_from_slice(&peer_data(&mut server, b"alongside finished"));
    assert_eq!(
        feed(&mut session, &values(&wire), BOTH, ready).unwrap(),
        "open"
    );
    assert!(read_bytes(&mut session, CHUNK_BYTES) == b"alongside finished");

    for (name, wall, trust, peer_alpn, tls12, reason) in [
        (
            "wrong.xiao.test",
            READY_MS,
            true,
            ALPN,
            false,
            Abort::Certificate,
        ),
        (NAME, EXPIRED_MS, true, ALPN, false, Abort::Certificate),
        (NAME, READY_MS, false, ALPN, false, Abort::Certificate),
        (NAME, -1, true, ALPN, false, Abort::Clock),
        (NAME, READY_MS, true, b"", false, Abort::Alpn),
        (NAME, READY_MS, true, b"Xiao-test/1.0", false, Abort::Alpn),
        (NAME, READY_MS, true, ALPN, true, Abort::Protocol),
    ] {
        let mut session = client_inner(
            &text(name),
            &text(std::str::from_utf8(ALPN).unwrap()),
            &RuntimeValue::Int(MAX_TIMEOUT_MS),
            fixed_clock(wall),
            BOTH,
            ready,
            || Ok(()),
            trust.then(roots),
        )
        .unwrap();
        let mut server = peer(peer_alpn, tls12, false, 0);
        let accepted = accept_peer(&mut server, &drain_output(&mut session));
        assert_eq!(
            accepted,
            !tls12 && (peer_alpn == ALPN || peer_alpn.is_empty())
        );
        let mut wire = from_peer(&mut server);
        if peer_alpn.is_empty() {
            wire.extend_from_slice(&peer_data(&mut server, b"never publish"));
        }
        assert!(!wire.is_empty());
        assert_error(
            feed(&mut session, &values(&wire), BOTH, ready),
            "TLS_FAILED",
        );
        assert!(session.phase == Some(Phase::Failed(reason)));
        assert!(session.live.is_none());
        assert_error(
            read(&mut session, &RuntimeValue::Int(1), CLOCK, ready),
            "TLS_STATE",
        );
        assert_error(
            take_output(&mut session, &RuntimeValue::Int(1), CLOCK, ready),
            "TLS_STATE",
        );
    }
}

/// 检查记录收发、密钥更新和双向关闭的交付边界。
fn transport_and_close() {
    let mut initial = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let one = RuntimeValue::Int(1);
    assert_eq!(feed(&mut initial, &[], BOTH, ready).unwrap(), "handshaking");
    assert_error(read(&mut initial, &one, CLOCK, ready), "TLS_STATE");
    assert_error(
        write(&mut initial, &values(b"x"), CLOCK, ready),
        "TLS_STATE",
    );
    assert_error(finish(&mut initial, CLOCK, ready), "TLS_STATE");

    let (mut session, mut server) = open_pair();
    assert!(read_bytes(&mut session, 1).is_empty());
    assert_eq!(
        write(&mut session, &values(b"xiao"), CLOCK, ready).unwrap(),
        4
    );
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    let mut plaintext = [0; 4];
    assert!(server.reader().read_exact(&mut plaintext).is_ok() && plaintext == *b"xiao");

    let first = peer_data(&mut server, b"012");
    let second = peer_data(&mut server, b"345");
    let joined = [first, second].concat();
    send_bytes(&mut session, &joined, 3);
    assert!(read_bytes(&mut session, 5) == b"01234");
    assert!(read_bytes(&mut session, 5) == b"5");

    assert!(server.refresh_traffic_keys().is_ok());
    send_bytes(&mut session, &from_peer(&mut server), CHUNK_BYTES);
    let key_update = drain_output(&mut session);
    assert_eq!(key_update.len(), KEY_UPDATE_BYTES);
    assert!(accept_peer(&mut server, &key_update));
    assert_eq!(write(&mut session, &values(b"x"), CLOCK, ready).unwrap(), 1);
    assert!(accept_peer(&mut server, &drain_output(&mut session)));

    finish(&mut session, CLOCK, ready).unwrap();
    finish(&mut session, CLOCK, ready).unwrap();
    assert_eq!(state(&mut session, ready).unwrap(), "closing");
    assert_error(
        write(&mut session, &values(b"x"), CLOCK, ready),
        "TLS_STATE",
    );
    send_bytes(&mut session, &peer_data(&mut server, b"last"), 3);
    server.send_close_notify();
    send_bytes(&mut session, &from_peer(&mut server), 3);
    eof(&mut session, CLOCK, ready).unwrap();
    eof(&mut session, CLOCK, ready).unwrap();
    assert_eq!(state(&mut session, ready).unwrap(), "closing");
    let close = output(&mut session, CLOSE_BYTES - 1);
    assert_eq!(close.len(), CLOSE_BYTES - 1);
    assert_eq!(state(&mut session, ready).unwrap(), "closing");
    let last = output(&mut session, 1);
    assert!(accept_peer(&mut server, &[close, last].concat()));
    assert_eq!(state(&mut session, ready).unwrap(), "closed");
    assert!(
        session
            .live
            .as_ref()
            .is_some_and(|live| live.engine.is_none())
    );
    assert!(read_bytes(&mut session, CHUNK_BYTES) == b"last");
    assert!(session.live.is_none());
    assert!(read_bytes(&mut session, 1).is_empty());
    assert!(output(&mut session, 1).is_empty());
    assert_eq!(remaining_ms(&mut session, CLOCK, ready).unwrap(), 0);
    finish(&mut session, CLOCK, ready).unwrap();
    eof(&mut session, CLOCK, ready).unwrap();
    assert_error(feed(&mut session, &[], BOTH, ready), "TLS_STATE");
    assert_error(
        write(&mut session, &values(b"x"), CLOCK, ready),
        "TLS_STATE",
    );

    let (mut session, mut server) = open_pair();
    server.send_close_notify();
    send_bytes(&mut session, &from_peer(&mut server), CHUNK_BYTES);
    assert_eq!(state(&mut session, ready).unwrap(), "closing");
    assert!(output(&mut session, CHUNK_BYTES).is_empty());
    finish(&mut session, CLOCK, ready).unwrap();
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    assert_eq!(state(&mut session, ready).unwrap(), "closed");
}

/// 核对片段、出站密文队列、入站明文队列及重试边界。
fn queue_limits() {
    let (mut session, mut server) = open_pair();
    let oversize = vec![RuntimeValue::None; CHUNK_BYTES + 1];
    for length in [-1, 0, (CHUNK_BYTES + 1) as i64] {
        let maximum = RuntimeValue::Int(length);
        assert_error(
            read(&mut session, &maximum, CLOCK, ready),
            "TLS_INVALID_LENGTH",
        );
        assert_error(
            take_output(&mut session, &maximum, CLOCK, ready),
            "TLS_INVALID_LENGTH",
        );
    }
    assert_error(write(&mut session, &[], CLOCK, ready), "TLS_INVALID_LENGTH");
    assert_error(
        write(&mut session, &oversize, CLOCK, ready),
        "TLS_INVALID_LENGTH",
    );
    assert_error(
        feed(&mut session, &oversize, BOTH, ready),
        "TLS_INVALID_LENGTH",
    );
    assert_error(
        feed(&mut session, &[RuntimeValue::Bool(false)], BOTH, ready),
        TYPE_MISMATCH_CODE,
    );
    assert_error(
        write(&mut session, &[RuntimeValue::Int(256)], CLOCK, ready),
        "CRYPTO_INVALID_BYTE",
    );

    let block = vec![RuntimeValue::Int(12); CHUNK_BYTES];
    let tail = vec![RuntimeValue::Int(13); CHUNK_BYTES - 8 * RECORD_OVERHEAD];
    for _ in 0..7 {
        assert_eq!(
            write(&mut session, &block, CLOCK, ready).unwrap(),
            CHUNK_BYTES
        );
    }
    write(&mut session, &tail, CLOCK, ready).unwrap();
    assert_eq!(session.live_mut().ciphertext.len(), QUEUE_BYTES);
    let sent = session.outbound.wire;
    assert_error(
        write(&mut session, &block, CLOCK, ready),
        "TLS_BACKPRESSURE",
    );
    assert_error(finish(&mut session, CLOCK, ready), "TLS_BACKPRESSURE");
    assert_eq!(session.outbound.wire, sent);
    assert_eq!(state(&mut session, ready).unwrap(), "open");
    let mut received = 0;
    while session.live_mut().ciphertext.len() != 0 {
        let wire = output(&mut session, CHUNK_BYTES);
        assert!(accept_peer(&mut server, &wire));
        let mut plaintext = Vec::new();
        let outcome = server.reader().read_to_end(&mut plaintext);
        assert!(
            outcome.is_ok()
                || outcome.is_err_and(|error| error.kind() == io::ErrorKind::WouldBlock)
        );
        assert!(plaintext.iter().enumerate().all(|(index, &byte)| {
            byte == if received + index < 7 * CHUNK_BYTES {
                12
            } else {
                13
            }
        }));
        received += plaintext.len();
    }
    assert_eq!(received, QUEUE_BYTES - 8 * RECORD_OVERHEAD);
    write(&mut session, &block, CLOCK, ready).unwrap();
    finish(&mut session, CLOCK, ready).unwrap();

    let (mut session, mut server) = open_pair();
    for marker in 1..=8 {
        let wire = peer_data(&mut server, &vec![marker; CHUNK_BYTES]);
        send_bytes(&mut session, &wire, CHUNK_BYTES);
    }
    assert_eq!(session.live_mut().plaintext.len(), QUEUE_BYTES);
    let wire = peer_data(&mut server, b"x");
    send_bytes(&mut session, &wire[..wire.len() - 1], CHUNK_BYTES);
    let received = session.inbound.wire;
    let last = values(&wire[wire.len() - 1..]);
    assert_error(feed(&mut session, &last, BOTH, ready), "TLS_BACKPRESSURE");
    assert_eq!(session.inbound.wire, received);
    assert_eq!(session.live_mut().record.bytes().len(), wire.len() - 1);
    assert!(read_bytes(&mut session, 1) == [1]);
    assert_eq!(feed(&mut session, &last, BOTH, ready).unwrap(), "open");
    assert_eq!(session.live_mut().plaintext.len(), QUEUE_BYTES);
    let mut drained = Vec::new();
    for _ in 0..8 {
        drained.extend_from_slice(&read_bytes(&mut session, CHUNK_BYTES));
    }
    assert!(
        drained
            .iter()
            .take(QUEUE_BYTES - 1)
            .enumerate()
            .all(|(index, &byte)| usize::from(byte) == 1 + (index + 1) / CHUNK_BYTES)
    );
    assert!(drained.last() == Some(&b'x'));
}

/// 核对方向计费、握手跨记录边界和进程预约归还。
fn wire_and_shared_limits() {
    let (mut session, mut server) = open_pair();
    let wire = peer_data(&mut server, b"x");
    session.inbound.wire = SESSION_BYTES - wire.len();
    let content = values(&wire);
    assert_error(
        feed(
            &mut session,
            &values(&[wire.as_slice(), b"x"].concat()),
            BOTH,
            ready,
        ),
        "TLS_LIMIT_EXCEEDED",
    );
    assert_eq!(feed(&mut session, &content, BOTH, ready).unwrap(), "open");
    assert_eq!(session.inbound.wire, SESSION_BYTES);
    assert_error(
        feed(&mut session, &values(b"x"), BOTH, ready),
        "TLS_LIMIT_EXCEEDED",
    );
    assert_eq!(feed(&mut session, &[], BOTH, ready).unwrap(), "open");
    assert!(read_bytes(&mut session, 1) == b"x");

    session.outbound.wire = SESSION_BYTES - (RECORD_OVERHEAD + 1);
    assert_error(
        write(&mut session, &values(b"xy"), CLOCK, ready),
        "TLS_LIMIT_EXCEEDED",
    );
    write(&mut session, &values(b"x"), CLOCK, ready).unwrap();
    assert_eq!(session.outbound.wire, SESSION_BYTES);
    assert_error(
        write(&mut session, &values(b"x"), CLOCK, ready),
        "TLS_LIMIT_EXCEEDED",
    );
    assert_eq!(drain_output(&mut session).len(), RECORD_OVERHEAD + 1);
    assert_error(finish(&mut session, CLOCK, ready), "TLS_FAILED");
    assert_eq!(state(&mut session, ready).unwrap(), "failed");
    drop(session);

    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    session.inbound.handshake = HANDSHAKE_BYTES - 4;
    assert_error(
        feed(&mut session, &values(&[22, 3, 3, 0, 4]), BOTH, ready),
        "TLS_LIMIT_EXCEEDED",
    );
    assert_eq!(
        feed(&mut session, &values(&[22, 3, 3, 0]), BOTH, ready).unwrap(),
        "handshaking"
    );
    assert_eq!(session.inbound.handshake, HANDSHAKE_BYTES);
    assert_error(
        feed(&mut session, &values(&[4]), BOTH, ready),
        "TLS_LIMIT_EXCEEDED",
    );
    drop(session);

    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let mut server = peer(ALPN, false, true, 0);
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    let retry = from_peer(&mut server);
    session.outbound.handshake = HANDSHAKE_BYTES;
    assert_error(
        feed(&mut session, &values(&retry), BOTH, ready),
        "TLS_LIMIT_EXCEEDED",
    );
    assert_eq!(state(&mut session, ready).unwrap(), "failed");
    drop(session);

    let mut session = fixture(NAME, ALPN, fixed_clock(READY_MS), MAX_TIMEOUT_MS);
    let mut server = peer(ALPN, false, false, 0);
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    let handshake_wire = from_peer(&mut server);
    let mut wire = handshake_wire.clone();
    wire.extend_from_slice(&peer_data(&mut server, b"at boundary"));
    session.inbound.handshake = HANDSHAKE_BYTES - handshake_wire.len();
    assert_eq!(
        feed(&mut session, &values(&wire), BOTH, ready).unwrap(),
        "open"
    );
    assert_eq!(session.inbound.handshake, HANDSHAKE_BYTES);
    assert_eq!(session.inbound.wire, wire.len());
    assert!(read_bytes(&mut session, CHUNK_BYTES) == b"at boundary");
    drop(session);

    let start = || {
        client(
            &text(NAME),
            &text(""),
            &RuntimeValue::Int(1),
            fixed_clock(READY_MS),
            BOTH,
            ready,
        )
    };
    let sessions = (0..MAX_SESSIONS)
        .map(|_| start().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(LIVE_SESSIONS.load(Ordering::Relaxed), MAX_SESSIONS);
    assert_eq!(protected_bytes(), MAX_SESSIONS * SESSION_PEAK_BYTES);
    assert_error(start(), "TLS_LIMIT_EXCEEDED");
    drop(sessions);
    let entropy = std::iter::from_fn(reserve_entropy)
        .take(65)
        .collect::<Vec<_>>();
    assert_eq!(entropy.len(), 64);
    assert_error(start(), "TLS_LIMIT_EXCEEDED");
    drop(entropy);
    let reservations = (0..MAX_PROTECTED_BYTES / MAX_OPERATION_BYTES)
        .map(|_| Reservation::acquire(MAX_OPERATION_BYTES).unwrap())
        .collect::<Vec<_>>();
    assert_error(start(), "TLS_LIMIT_EXCEEDED");
    assert_eq!(LIVE_SESSIONS.load(Ordering::Relaxed), 0);
    drop(reservations);

    let (mut session, mut server) = open_pair();
    let incoming = values(&peer_data(&mut server, b"x"));
    let received = session.inbound.wire;
    let full = std::iter::repeat_n(MAX_OPERATION_BYTES, 15)
        .chain([MAX_OPERATION_BYTES - SESSION_PEAK_BYTES])
        .map(|bytes| Reservation::acquire(bytes).unwrap())
        .collect::<Vec<_>>();
    assert_eq!(protected_bytes(), MAX_PROTECTED_BYTES);
    assert_error(
        feed(&mut session, &incoming, BOTH, ready),
        "CRYPTO_LIMIT_EXCEEDED",
    );
    assert_eq!(state(&mut session, ready).unwrap(), "open");
    assert_eq!(session.inbound.wire, received);
    drop(full);
    assert_eq!(feed(&mut session, &incoming, BOTH, ready).unwrap(), "open");
}

/// 验证绝对期限、根中断优先级及认证关闭前的截断。
fn deadlines_and_fail_closed() {
    let clock = fixed_clock(READY_MS);
    let mut session = fixture(NAME, ALPN, Arc::clone(&clock), 2);
    advance(&clock, Duration::from_micros(1_001));
    assert_eq!(remaining_ms(&mut session, CLOCK, ready).unwrap(), 1);
    let observer = HeapCallScope::new();
    assert_eq!(remaining_ms(&mut session, CLOCK, ready).unwrap(), 1);
    assert_eq!(state(&mut session, ready).unwrap(), "handshaking");
    assert_eq!(observer.counts(), (0, 0));
    drop(observer);
    advance(&clock, Duration::from_micros(999));
    assert_eq!(state(&mut session, ready).unwrap(), "handshaking");
    assert_error(write(&mut session, &[], CLOCK, ready), "TLS_INVALID_LENGTH");
    assert_error(
        write(&mut session, &[RuntimeValue::Int(-1)], CLOCK, ready),
        "CRYPTO_INVALID_BYTE",
    );
    assert_error(
        write(&mut session, &values(b"x"), CLOCK, ready),
        "TLS_TIMEOUT",
    );
    assert_eq!(state(&mut session, ready).unwrap(), "failed");
    assert_eq!(remaining_ms(&mut session, CLOCK, ready).unwrap(), 0);
    assert_error(eof(&mut session, CLOCK, ready), "TLS_STATE");
    assert_error(finish(&mut session, CLOCK, ready), "TLS_STATE");

    let clock = fixed_clock(READY_MS);
    let mut session = fixture(NAME, ALPN, Arc::clone(&clock), 1);
    advance(&clock, Duration::from_millis(1));
    let root = "X09-DRIVER-001";
    interrupted(feed(&mut session, &[], BOTH, || Err(root)), root);
    assert!(session.phase == Some(Phase::Failed(Abort::Interrupted)));
    assert!(session.live.is_none());

    let clock = fixed_clock(READY_MS);
    let mut session = fixture(NAME, ALPN, Arc::clone(&clock), 1);
    assert_eq!(
        feed(&mut session, &values(b"x"), BOTH, ready).unwrap(),
        "handshaking"
    );
    advance(&clock, Duration::from_millis(1));
    assert_error(remaining_ms(&mut session, CLOCK, ready), "TLS_TIMEOUT");

    let clock = fixed_clock(READY_MS);
    let mut session = fixture(NAME, ALPN, Arc::clone(&clock), 1);
    let mut server = peer(ALPN, false, false, 0);
    assert!(accept_peer(&mut server, &drain_output(&mut session)));
    let content = values(&from_peer(&mut server));
    let mut calls = 0;
    let expire_after_record = || {
        calls += 1;
        if calls == 5 {
            advance(&clock, Duration::from_millis(1));
        }
        Ok::<_, &str>(())
    };
    assert_error(
        feed(&mut session, &content, BOTH, expire_after_record),
        "TLS_TIMEOUT",
    );
    assert_eq!(session.inbound.wire, content.len());
    assert!(session.live.is_none());

    let (mut session, mut server) = open_pair();
    send_bytes(&mut session, &peer_data(&mut server, b"unread"), 3);
    server.send_close_notify();
    let close = from_peer(&mut server);
    send_bytes(&mut session, &close[..close.len() - 1], CHUNK_BYTES);
    assert_error(eof(&mut session, CLOCK, ready), "TLS_FAILED");
    assert!(session.phase == Some(Phase::Failed(Abort::Truncated)));
    assert!(session.live.is_none());

    let (mut session, mut server) = open_pair();
    let received = session.inbound.wire;
    let mut wire = peer_data(&mut server, b"not delivered");
    let mut bad = peer_data(&mut server, b"corrupted");
    *bad.last_mut().unwrap() ^= 1;
    wire.extend_from_slice(&bad);
    assert_error(
        feed(&mut session, &values(&wire), BOTH, ready),
        "TLS_FAILED",
    );
    assert_eq!(session.inbound.wire, received + wire.len());
    assert_error(
        read(&mut session, &RuntimeValue::Int(1), CLOCK, ready),
        "TLS_STATE",
    );
}

/// 在真实分配和检查点注入失败，并观察需要擦除的所有自有区域。
fn allocation_and_interruption() {
    let name = text(NAME);
    let alpn = text("");
    let timeout = RuntimeValue::Int(MAX_TIMEOUT_MS);
    let clock = fixed_clock(READY_MS);
    for size in [NAME.len(), buffer::RECORD_BYTES, QUEUE_BYTES] {
        let observer = HeapCallScope::new();
        observer.fail_once_at_size(size);
        assert_error(
            client(&name, &alpn, &timeout, Arc::clone(&clock), BOTH, ready),
            ALLOCATION_CODE,
        );
        assert!(observer.injected_failure());
        assert_eq!(LIVE_SESSIONS.load(Ordering::Relaxed), 0);
        assert_eq!(protected_bytes(), 0);
    }
    interrupted(
        client(&name, &alpn, &timeout, Arc::clone(&clock), BOTH, stop_at(5)),
        CONCURRENCY_CANCELLED_CODE,
    );
    assert_eq!(LIVE_SESSIONS.load(Ordering::Relaxed), 0);
    assert_eq!(protected_bytes(), 0);

    let (mut session, mut server) = open_pair();
    let incoming = values(&peer_data(&mut server, b"input"));
    let data = values(b"output");
    let received = session.inbound.wire;
    let sent = session.outbound.wire;
    let observer = HeapCallScope::new();
    observer.fail_once_at_size(incoming.len());
    assert_error(feed(&mut session, &incoming, BOTH, ready), ALLOCATION_CODE);
    assert!(observer.injected_failure());
    assert_eq!(session.inbound.wire, received);
    observer.fail_once_at_size(data.len());
    assert_error(write(&mut session, &data, CLOCK, ready), ALLOCATION_CODE);
    assert!(observer.injected_failure());
    assert_eq!(session.outbound.wire, sent);
    feed(&mut session, &incoming, BOTH, ready).unwrap();
    write(&mut session, &data, CLOCK, ready).unwrap();
    let one = RuntimeValue::Int(1);
    observer.fail_once_at_size(size_of::<RuntimeValue>());
    assert_error(read(&mut session, &one, CLOCK, ready), ALLOCATION_CODE);
    assert!(observer.injected_failure());
    observer.fail_once_at_size(size_of::<RuntimeValue>());
    assert_error(
        take_output(&mut session, &one, CLOCK, ready),
        ALLOCATION_CODE,
    );
    assert!(observer.injected_failure());
    observer.fail_once_at_size(CLOSE_BYTES);
    assert_error(finish(&mut session, CLOCK, ready), ALLOCATION_CODE);
    assert!(observer.injected_failure());
    drop(observer);
    assert_eq!(state(&mut session, ready).unwrap(), "open");
    assert!(read_bytes(&mut session, CHUNK_BYTES) == b"input");
    assert_eq!(
        drain_output(&mut session).len(),
        data.len() + RECORD_OVERHEAD
    );
    finish(&mut session, CLOCK, ready).unwrap();

    for (point, must_consume) in [(4, false), (6, true)] {
        let (mut session, _) = open_pair();
        let block = vec![RuntimeValue::Int(255); CHECKPOINT_NODES];
        let sent = session.outbound.wire;
        WIPED_BYTES.set((0, true));
        interrupted(
            write(&mut session, &block, CLOCK, stop_at(point)),
            CONCURRENCY_CANCELLED_CODE,
        );
        assert_eq!(session.outbound.wire > sent, must_consume);
        assert!(session.live.is_none());
        let (count, zeroed) = WIPED_BYTES.get();
        assert!(count >= CHECKPOINT_NODES && zeroed);
    }

    let (mut session, mut server) = open_pair();
    let data = vec![17; CHECKPOINT_NODES + 1];
    send_bytes(&mut session, &peer_data(&mut server, &data), CHUNK_BYTES);
    WIPED_OUTPUT.set((0, true));
    interrupted(
        read(
            &mut session,
            &RuntimeValue::Int(CHUNK_BYTES as i64),
            CLOCK,
            stop_at(5),
        ),
        CONCURRENCY_CANCELLED_CODE,
    );
    assert_eq!(WIPED_OUTPUT.get(), (data.len(), true));
    assert!(session.live.is_none());

    for explicit in [true, false] {
        let (mut session, mut server) = open_pair();
        send_bytes(
            &mut session,
            &peer_data(&mut server, b"retained"),
            CHUNK_BYTES,
        );
        write(&mut session, &values(b"queued"), CLOCK, ready).unwrap();
        let partial = peer_data(&mut server, b"partial");
        send_bytes(&mut session, &partial[..6], CHUNK_BYTES);
        WIPED_BYTES.set((0, true));
        if explicit {
            let root = "X09-DRIVER-002";
            interrupted(destroy(&mut session, || Err(root)), root);
            assert_error(state(&mut session, ready), RESOURCE_CLOSED_CODE);
            destroy(&mut session, ready).unwrap();
        }
        drop(session);
        assert_eq!(WIPED_BYTES.get(), (8 + (6 + RECORD_OVERHEAD) + 6, true));
    }
}

/// 观察 rustls 解析大证书消息时与 Runtime 缓冲并存的峰值。
fn private_peak() {
    let mut server = peer(ALPN, false, false, 140);
    let clock = fixed_clock(READY_MS);
    let name = text(NAME);
    let alpn = text(std::str::from_utf8(ALPN).unwrap());
    let timeout = RuntimeValue::Int(MAX_TIMEOUT_MS);
    let roots = roots();
    let heap = HeapCallScope::new();
    let mut session = client_inner(
        &name,
        &alpn,
        &timeout,
        clock,
        BOTH,
        ready,
        || Ok(()),
        Some(roots),
    )
    .unwrap();
    let wire = drain_output(&mut session);
    drop(heap);
    assert!(accept_peer(&mut server, &wire));
    let wire = from_peer(&mut server);
    assert!(wire.len() > 60_000);
    let chunks = wire.chunks(CHUNK_BYTES).map(values).collect::<Vec<_>>();
    let baseline = HeapCallScope::new();
    for part in &chunks {
        let result = feed(&mut session, part, BOTH, ready);
        if result.is_err() {
            assert_error(result, "TLS_FAILED");
            break;
        }
    }
    let incremental = baseline.peak_live_bytes();
    let private_bytes = 2 * QUEUE_BYTES + buffer::RECORD_BYTES + incremental;
    assert!(
        private_bytes < SESSION_PEAK_BYTES,
        "证书路径私有内存峰值 {private_bytes}"
    );
}
