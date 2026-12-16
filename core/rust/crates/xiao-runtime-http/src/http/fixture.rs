//! VM 教程独占的本地证书、名称和监听确认。

use std::cell::RefCell;
use std::io::{self, BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::rc::Rc;
use std::sync::Arc;

use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};

use xiao_runtime::time::TimeContext;

/// 冻结教程的 TLS 名称。
const NAME: &str = "server.xiao.test";
/// 固定证书校验墙钟毫秒。
const WALL_MS: i64 = 1_796_428_800_000;
/// 隔离信任锚。
const ROOT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/root.der"
));
/// 回环服务端叶证书。
const CERT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server.der"
));
/// 隔离回环服务端私钥。
const KEY: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server-key.pk8"
));

/// 当前测试线程的回环配置。
struct Fixture {
    tls: bool,
    tls_alias: Option<String>,
    listening: Rc<dyn Fn(u16)>,
}

thread_local! {
    static LOOPBACK: RefCell<Option<Fixture>> = const { RefCell::new(None) };
}

/// 仅测试 Runtime 的原生子进程使用固定根和端口确认通道。
pub(crate) fn with_native_loopback<T>(run: impl FnOnce() -> T) -> T {
    let tls = std::env::var_os("XIAO_B8_TEST_LOOPBACK_TLS").is_some_and(|value| value == "1");
    let port_path = std::env::var_os("XIAO_B8_TEST_LISTEN_PORT_FILE");
    if !tls && port_path.is_none() {
        return run();
    }
    let tls_alias = if tls {
        std::env::var_os("XIAO_B8_TEST_TLS_HOST")
            .and_then(|value| value.into_string().ok())
            .filter(|value| !value.is_empty())
    } else {
        None
    };
    with_loopback_config(
        tls,
        tls_alias,
        move |port| {
            if let Some(path) = &port_path {
                std::fs::write(path, port.to_string()).expect("回环监听端口确认");
            }
        },
        run,
    )
}

/// 只在当前测试线程与回调范围内启用固定的回环环境。
pub fn with_loopback<T>(
    tls: bool,
    listening: impl Fn(u16) + 'static,
    run: impl FnOnce() -> T,
) -> T {
    with_loopback_config(tls, None, listening, run)
}

/// 安装固定的回环环境及可选的额外测试名称映射。
fn with_loopback_config<T>(
    tls: bool,
    tls_alias: Option<String>,
    listening: impl Fn(u16) + 'static,
    run: impl FnOnce() -> T,
) -> T {
    /// 测试退出时恢复外层配置。
    struct Restore(Option<Fixture>);
    impl Drop for Restore {
        /// 恢复外层测试的信任环境和监听回调。
        fn drop(&mut self) {
            LOOPBACK.replace(self.0.take());
        }
    }
    let _restore = Restore(LOOPBACK.replace(Some(Fixture {
        tls,
        tls_alias,
        listening: Rc::new(listening),
    })));
    run()
}

/// 在端口确认后通知测试对端。
pub(super) fn listening(port: u16) {
    let callback =
        LOOPBACK.with_borrow(|current| current.as_ref().map(|fixture| fixture.listening.clone()));
    if let Some(callback) = callback {
        callback(port);
    }
}

/// 只接受冻结名称及显式测试别名映射到回环。
pub(super) fn local_name(name: &str) -> bool {
    LOOPBACK.with_borrow(|current| {
        current.as_ref().is_some_and(|fixture| {
            fixture.tls && (name == NAME || fixture.tls_alias.as_deref() == Some(name))
        })
    })
}

/// 当前测试配置是否启用了隔离的 TLS 回环环境。
fn tls_active() -> bool {
    LOOPBACK.with_borrow(|current| current.as_ref().is_some_and(|fixture| fixture.tls))
}

/// 在当前测试范围为客户端加载固定根和墙钟。
pub(super) fn tls_client(clock: Arc<TimeContext>) -> (Arc<TimeContext>, Option<RootCertStore>) {
    if !tls_active() {
        return (clock, None);
    }
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from(ROOT)).expect("冻结根证书");
    (
        Arc::new(TimeContext::host_with_test_wall(WALL_MS)),
        Some(roots),
    )
}

/// 在已接受的回环连接上完成一条冻结的 TLS 1.3 交换。
pub fn serve_tls(socket: TcpStream, response: &[u8]) -> io::Result<Vec<u8>> {
    assert!(socket.peer_addr()?.ip().is_loopback());
    let mut config = ServerConfig::builder_with_provider(Arc::new(
        xiao_runtime::component_support::tls::test_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])
    .expect("固定 TLS 版本")
    .with_no_client_auth()
    .with_single_cert(
        vec![CertificateDer::from(CERT)],
        PrivatePkcs8KeyDer::from(KEY).into(),
    )
    .expect("固定测试证书");
    config.alpn_protocols = vec![b"http/1.1".to_vec()];
    config.send_tls13_tickets = 0;
    let server = ServerConnection::new(Arc::new(config)).expect("测试对端配置");
    let mut stream = StreamOwned::new(server, socket);
    let mut request = Vec::new();
    let mut reader = BufReader::new(&mut stream);
    while reader.read_until(b'\n', &mut request)? != 0 {
        if request.ends_with(b"\r\n\r\n") {
            break;
        }
    }
    drop(reader);
    assert_eq!(stream.conn.alpn_protocol(), Some(b"http/1.1".as_slice()));
    stream.write_all(response)?;
    stream.conn.send_close_notify();
    stream.flush()?;
    // 等到客户端的关闭通知，再释放底层 TCP 连接。
    assert_eq!(stream.read(&mut [0])?, 0);
    Ok(request)
}
