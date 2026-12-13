//! 固定信任、协议参数和证书验证时钟。

use std::sync::Arc;
use std::time::Duration;

use rustls::client::Resumption;
use rustls::crypto::{CryptoProvider, ring};
use rustls::pki_types::{DnsName, ServerName, UnixTime};
use rustls::time_provider::TimeProvider;
use rustls::{ClientConfig, ClientConnection, NoKeyLog, RootCertStore, version};

use super::{Abort, invalid_option};
use crate::RuntimeResult;
use crate::crypto::reserve;
use crate::time::{TimeContext, TimeUnit};

/// ASCII 点分域名的总长度上限。
const MAX_HOST_BYTES: usize = 253;
/// 单一 ALPN 值的最大字节数。
const MAX_ALPN_BYTES: usize = 32;
/// 参数分配失败的固定诊断文本。
const OPTION_ALLOCATION: &str = "无法分配 TLS 客户端参数";

/// 在不分配内存的情况下验证名称，供同一 DNS SAN 和 SNI 使用。
pub fn validate_hostname(raw: &str) -> RuntimeResult<()> {
    if raw.len() > MAX_HOST_BYTES {
        return Err(invalid_option());
    }
    let Some((_, last)) = raw.rsplit_once('.') else {
        return Err(invalid_option());
    };
    if !last.bytes().all(|byte| byte.is_ascii_alphabetic()) {
        return Err(invalid_option());
    }
    for label in raw.split('.') {
        let bytes = label.as_bytes();
        if !(1..=63).contains(&bytes.len())
            || !bytes[0].is_ascii_alphanumeric()
            || !bytes[bytes.len() - 1].is_ascii_alphanumeric()
            || !bytes
                .iter()
                .all(|byte| byte.is_ascii_alphanumeric() || *byte == b'-')
            || bytes
                .get(..4)
                .is_some_and(|prefix| prefix.eq_ignore_ascii_case(b"xn--"))
        {
            return Err(invalid_option());
        }
    }
    Ok(())
}

/// 单个 ALPN 值的固定大小副本，空值对应未提供扩展。
pub(super) struct Alpn {
    bytes: [u8; MAX_ALPN_BYTES],
    len: usize,
}

impl Alpn {
    /// 检查冻结字符集后复制到栈内缓冲。
    pub(super) fn parse(raw: &str) -> RuntimeResult<Self> {
        if raw.len() > MAX_ALPN_BYTES
            || !raw
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || b"._/-".contains(&byte))
        {
            return Err(invalid_option());
        }
        let mut bytes = [0; MAX_ALPN_BYTES];
        bytes[..raw.len()].copy_from_slice(raw.as_bytes());
        Ok(Self {
            bytes,
            len: raw.len(),
        })
    }

    /// 借读应当协商的字节，空配置表示省略扩展。
    pub(super) fn expected(&self) -> Option<&[u8]> {
        (self.len != 0).then_some(&self.bytes[..self.len])
    }
}

/// 预分配所有由调用参数决定的堆空间。
pub(super) fn options(raw: &str, alpn: &Alpn) -> RuntimeResult<(String, Vec<Vec<u8>>)> {
    let mut name = reserve(raw.len(), OPTION_ALLOCATION)?;
    name.extend(raw.bytes().map(|byte| byte.to_ascii_lowercase()));
    let name = String::from_utf8(name).map_err(|_| invalid_option())?;
    let mut protocols = Vec::new();
    if let Some(alpn) = alpn.expected() {
        let mut bytes = reserve(alpn.len(), OPTION_ALLOCATION)?;
        bytes.extend_from_slice(alpn);
        protocols = reserve(1, OPTION_ALLOCATION)?;
        protocols.push(bytes);
    }
    Ok((name, protocols))
}

/// 固定套件与密钥交换组的顺序，继承 ring 的签名算法和随机源。
#[allow(deprecated, reason = "B7-0 冻结 ring 与两个经典密钥交换组")]
pub(super) fn provider() -> CryptoProvider {
    use ring::{cipher_suite, kx_group};

    CryptoProvider {
        cipher_suites: vec![
            cipher_suite::TLS13_AES_128_GCM_SHA256,
            cipher_suite::TLS13_AES_256_GCM_SHA384,
            cipher_suite::TLS13_CHACHA20_POLY1305_SHA256,
        ],
        kx_groups: vec![kx_group::X25519, kx_group::SECP256R1],
        ..ring::default_provider()
    }
}

/// 证书验证按运行时墙钟读取，纪元前与读取失败均拒绝。
#[derive(Debug)]
struct WallClock(Arc<TimeContext>);

impl TimeProvider for WallClock {
    /// 由 Runtime 交付 UTC，交给 WebPKI 前折为 Unix 秒。
    fn current_time(&self) -> Option<UnixTime> {
        let millis = u64::try_from(self.0.utc_now(TimeUnit::Milliseconds).ok()?).ok()?;
        Some(UnixTime::since_unix_epoch(Duration::from_millis(millis)))
    }
}

/// 发布构建的唯一信任源为冻结的 Mozilla 快照。
pub(super) fn mozilla_roots() -> RootCertStore {
    RootCertStore::from_iter(webpki_roots::TLS_SERVER_ROOTS.iter().cloned())
}

/// 安装默认证书验证器并启动仅支持 TLS 1.3 的客户端引擎。
pub(super) fn start(
    name: String,
    protocols: Vec<Vec<u8>>,
    clock: Arc<TimeContext>,
    #[cfg(any(test, feature = "tls-test-support"))] test_roots: Option<RootCertStore>,
) -> Result<ClientConnection, Abort> {
    #[cfg(any(test, feature = "tls-test-support"))]
    let roots = test_roots.unwrap_or_else(mozilla_roots);
    #[cfg(not(any(test, feature = "tls-test-support")))]
    let roots = mozilla_roots();

    let mut config =
        ClientConfig::builder_with_details(Arc::new(provider()), Arc::new(WallClock(clock)))
            .with_protocol_versions(&[&version::TLS13])
            .map_err(|_| Abort::Engine)?
            .with_root_certificates(roots)
            .with_no_client_auth();
    config.alpn_protocols = protocols;
    config.resumption = Resumption::disabled();
    config.enable_early_data = false;
    config.enable_secret_extraction = false;
    config.key_log = Arc::new(NoKeyLog);
    let name = DnsName::try_from(name).map_err(|_| Abort::Engine)?;
    ClientConnection::new(Arc::new(config), ServerName::DnsName(name)).map_err(|_| Abort::Engine)
}
