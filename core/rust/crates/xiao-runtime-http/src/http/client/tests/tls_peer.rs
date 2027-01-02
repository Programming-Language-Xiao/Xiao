//! 使用 B7 固定测试材料的回环 TLS 交付及关闭。

use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};

use super::*;

/// B7 回环证书的 DNS SAN。
pub(super) const NAME: &str = "server.xiao.test";
/// B7 叶证书有效期内的固定 UTC 毫秒。
pub(super) const READY_MS: i64 = 1_796_428_800_000;
/// B7 叶证书已过期的固定 UTC 毫秒。
pub(super) const EXPIRED_MS: i64 = 1_803_859_200_000;
/// TLS 协议或认证错误映射至统一身份。
const TLS_FAILED: &str = "HTTP_TLS_FAILED";
/// 本地单测独立信任锚。
const ROOT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/root.der"
));
/// 本地测试服务端叶证书。
const CERT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server.der"
));
/// 仅测试使用的固定服务端私钥。
const KEY: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server-key.pk8"
));

/// 本地 TLS 回环对端的认证和清退情形。
#[derive(Clone, Copy)]
enum Mode {
    Reuse,
    AuthenticatedClose,
    Truncated,
    CompleteWithoutNotify,
    WrongName,
    UnknownRoot,
    Expired,
    WrongAlpn,
    OldTls,
}

/// 逐项运行证书、协议和关闭边界的回环测试。
pub(super) fn verify() {
    for mode in [
        Mode::Reuse,
        Mode::AuthenticatedClose,
        Mode::Truncated,
        Mode::CompleteWithoutNotify,
        Mode::WrongName,
        Mode::UnknownRoot,
        Mode::Expired,
        Mode::WrongAlpn,
        Mode::OldTls,
    ] {
        case(mode);
    }
}

/// 为当前证书和关闭场景建立隔离 TCP 与 DNS 对端。
fn case(mode: Mode) {
    let name = if matches!(mode, Mode::WrongName) {
        "wrong.xiao.test"
    } else {
        NAME
    };
    let time = if matches!(mode, Mode::Expired) {
        EXPIRED_MS
    } else {
        READY_MS
    };
    let old = matches!(mode, Mode::OldTls);
    let alpn = if matches!(mode, Mode::WrongAlpn) {
        &b"h2"[..]
    } else {
        protocol::ALPN.as_bytes()
    };
    let tls = configuration(old, alpn);
    let server = listener();
    let resolver = resolver::socket();
    let mut runtime = HttpRuntime::new(
        Arc::new(TimeContext::host_with_test_wall(time)),
        Arc::default(),
    );
    runtime.resolver_server = Some(resolver.local_addr().unwrap());
    if !matches!(mode, Mode::UnknownRoot) {
        let mut roots = RootCertStore::empty();
        roots.add(CertificateDer::from(ROOT)).unwrap();
        runtime.tls_roots = Some(roots);
    }
    let client = open(&runtime);
    let url = format!("https://{name}:{}/", server.local_addr().unwrap().port());
    let dials = count(Event::Dial);
    thread::scope(|scope| {
        let peer = scope.spawn(|| serve(checked_accept(&server), tls, mode));
        let dns = scope.spawn(|| {
            resolver::answer(&resolver, name, &[Ipv4Addr::LOCALHOST.into()]);
            if matches!(mode, Mode::Reuse) {
                resolver::answer(&resolver, name, &[Ipv4Addr::LOCALHOST.into()]);
            }
        });
        let request = || runtime.request_tls(client, get(&url), TLS, run(&mut || Ok(())));
        match mode {
            Mode::AuthenticatedClose => {
                let response = request().unwrap();
                assert_eq!(
                    runtime
                        .response_status(response, run(&mut || Ok(())))
                        .unwrap(),
                    200
                );
                clear(&runtime, response);
            }
            Mode::Reuse => {
                for _ in 0..2 {
                    let response = request().unwrap();
                    assert_eq!(
                        runtime
                            .response_body(response, run(&mut || Ok(())))
                            .unwrap(),
                        b"xiao"
                    );
                    clear(&runtime, response);
                }
                assert_eq!(pool::count(runtime.owner.request), 1);
                runtime
                    .client_close(client, NET, run(&mut || Ok(())))
                    .unwrap();
            }
            _ => code(request(), TLS_FAILED),
        }
        peer.join().unwrap();
        dns.join().unwrap();
    });
    assert_eq!(count(Event::Dial) - dials, 1);
    assert_eq!(pool::count(runtime.owner.request), 0);
    assert!(runtime.responses.borrow().iter().all(Option::is_none));
}

/// 建立测试专用 TLS 服务端和协商协议。
pub(super) fn configuration(old: bool, alpn: &[u8]) -> Arc<ServerConfig> {
    let versions = if old {
        [&rustls::version::TLS12]
    } else {
        [&rustls::version::TLS13]
    };
    let mut provider = xiao_runtime::component_support::tls::test_provider();
    if old {
        provider.cipher_suites =
            vec![rustls::crypto::ring::cipher_suite::TLS_ECDHE_ECDSA_WITH_AES_128_GCM_SHA256];
    }
    let mut config = ServerConfig::builder_with_provider(Arc::new(provider))
        .with_protocol_versions(&versions)
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(CERT)],
            PrivatePkcs8KeyDer::from(KEY).into(),
        )
        .unwrap();
    if !alpn.is_empty() {
        config.alpn_protocols.push(alpn.to_vec());
    }
    config.send_tls13_tickets = 0;
    Arc::new(config)
}

/// 为 WSS 回环夹具交付同一份测试专用根，不进入发布信任源。
pub(super) fn roots() -> RootCertStore {
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from(ROOT)).unwrap();
    roots
}

/// 通过连接发送指定的认证响应或观察拒绝。
fn serve(socket: TcpStream, config: Arc<ServerConfig>, mode: Mode) {
    let mut stream = StreamOwned::new(ServerConnection::new(config).unwrap(), socket);
    match mode {
        Mode::Reuse => {
            for _ in 0..2 {
                request_head(&mut stream);
                stream
                    .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 4\r\n\r\nxiao")
                    .unwrap();
                stream.flush().unwrap();
            }
            assert_eq!(stream.read(&mut [0]).unwrap(), 0);
            stream.conn.send_close_notify();
            stream.flush().unwrap();
        }
        Mode::AuthenticatedClose => {
            request_head(&mut stream);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
            stream.conn.send_close_notify();
            stream.flush().unwrap();
            assert_eq!(stream.read(&mut [0]).unwrap(), 0);
        }
        Mode::Truncated => {
            request_head(&mut stream);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 6\r\n\r\nshort")
                .unwrap();
            stream.flush().unwrap();
        }
        Mode::CompleteWithoutNotify => {
            request_head(&mut stream);
            stream
                .write_all(b"HTTP/1.1 200 OK\r\nContent-Length: 0\r\nConnection: close\r\n\r\n")
                .unwrap();
            stream.flush().unwrap();
            stream.sock.shutdown(std::net::Shutdown::Write).unwrap();
            let _ = stream.read(&mut [0]);
        }
        _ => {
            // 验证失败可以产生 TLS 告警或 EOF，始终不接受到 HTTP 明文。
            assert!(!matches!(stream.read(&mut [0]), Ok(count) if count > 0));
        }
    }
}
