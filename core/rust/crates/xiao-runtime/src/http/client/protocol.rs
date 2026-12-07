//! 冻结的目标、请求编码及方向共用的字段约束。

use std::fmt::{self, Write};
use std::io::Write as _;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use crate::operation_control::Result;

use super::budget::Budget;
use super::{Error, Request, allocate};

/// 包含起始行及末尾空行的最大头部块。
pub(super) const HEAD: usize = 16_384;
/// 单条起始行的线上字节上限。
pub(super) const START_LINE: usize = 8_192;
/// 单个字段行的线上字节上限。
pub(super) const FIELD_LINE: usize = 4_096;
/// 单次 HTTP 交换每方向的字段数上限。
pub(super) const FIELDS: usize = 64;
/// 物化正文的单方向字节上限。
pub(super) const BODY: usize = 262_144;
/// 包括分块开销的单方向正文字节上限。
pub(super) const ENCODED: usize = 294_912;
/// 宿主读写以及 B7 片段的单步上限。
pub(super) const IO_STEP: usize = 16_384;
/// 单个分块正文的非零块数上限。
pub(super) const CHUNKS: usize = 1_024;
/// 唯一允许的 HTTPS 应用协议。
pub(super) const ALPN: &str = "http/1.1";

/// 由 Runtime 生成或消费的逐跳和定界字段。
pub(super) const CONTROLLED: &[&str] = &[
    "host",
    "connection",
    "keep-alive",
    "content-length",
    "transfer-encoding",
];
/// 冻结协议子集拒绝的字段名。
pub(super) const FORBIDDEN: &[&str] = &[
    "te",
    "trailer",
    "upgrade",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "expect",
];
/// 每条消息至多出现一次的业务字段。
pub(super) const SINGLE_APP: &[&str] = &["content-type", "authorization", "cookie"];

/// 连接键使用的冻结传输和信任策略。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Scheme {
    Http,
    /// B7 固定 Mozilla 快照及 HTTP/1.1 ALPN。
    HttpsB7,
}

impl Scheme {
    /// 判断是否要求 B7 TLS 及其附加能力。
    pub(super) fn tls(self) -> bool {
        self == Self::HttpsB7
    }
}

/// 有界的规范名也可直接用于进程额度表。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Host {
    bytes: [u8; 253],
    len: usize,
}

impl Host {
    /// 将已经验证的主机规范化成定宽的小写 ASCII。
    pub(super) fn new(raw: &str) -> Self {
        let mut host = Self {
            bytes: [0; 253],
            len: raw.len(),
        };
        for (out, byte) in host.bytes.iter_mut().zip(raw.bytes()) {
            *out = byte.to_ascii_lowercase();
        }
        host
    }

    /// 借读供 Host、DNS 和 TLS 使用的规范身份。
    pub(super) fn as_str(&self) -> &str {
        std::str::from_utf8(&self.bytes[..self.len]).expect("已校验的 ASCII 主机")
    }

    /// DNS 根点仅用于查询，Host 和 SNI 保持同一无尾点身份。
    pub(super) fn absolute_name<'a>(&self, bytes: &'a mut [u8; 254]) -> &'a str {
        bytes[..self.len].copy_from_slice(&self.bytes[..self.len]);
        bytes[self.len] = b'.';
        std::str::from_utf8(&bytes[..=self.len]).expect("已校验的 ASCII 主机")
    }
}

/// 冻结池键的传输策略、规范主机及有效端口。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Origin {
    pub(super) scheme: Scheme,
    pub(super) host: Host,
    pub(super) port: u16,
}

/// 已检验的 origin、数值地址及原始 target 借用。
pub(super) struct Target<'a> {
    pub(super) origin: Origin,
    pub(super) literal: Option<IpAddr>,
    raw: &'a str,
    prefix_slash: bool,
}

/// 在写入任何 HTTP 字节前验证方法。
pub(super) fn method(raw: &str) -> bool {
    matches!(
        raw,
        "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS"
    )
}

/// 只允许冻结方法集中的三个方法发送正文。
fn body_allowed(raw: &str) -> bool {
    matches!(raw, "POST" | "PUT" | "PATCH")
}

/// 按 HTTP 字段名规则做 ASCII 大小写不敏感匹配。
pub(super) fn matches_name(names: &[&str], name: &str) -> bool {
    names.iter().any(|item| name.eq_ignore_ascii_case(item))
}

/// 只允许 SP、HTAB 和可见 ASCII 字节。
pub(super) fn field_byte(byte: u8) -> bool {
    byte == b'\t' || (b' '..=b'~').contains(&byte)
}

/// 校验出站字段名的 HTTP token 字节。
fn token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == 0x60 || b"!#$%&'*+-.^_|~".contains(&byte)
}

/// 移除已验证值两端的可选空白。
pub(super) fn ows(value: &[u8]) -> &[u8] {
    value.trim_ascii_start().trim_ascii_end()
}

/// 判断路径和查询共有的 RFC 3986 原始字符。
fn uri_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/".contains(&byte)
}

/// 检查原始查询。路径另外验证单次解码后的 Unicode 和点段。
fn decode_target(raw: &str, path: bool, mut emit: impl FnMut(u8)) -> bool {
    let mut bytes = raw.bytes();
    while let Some(byte) = bytes.next() {
        if byte == b'%' {
            let hex = |byte| char::from(byte).to_digit(16);
            let Some((high, low)) = bytes.next().and_then(hex).zip(bytes.next().and_then(hex))
            else {
                return false;
            };
            let value = ((high << 4) | low) as u8;
            if value.is_ascii_control() || (path && b"/\\%".contains(&value)) {
                return false;
            }
            emit(value);
        } else if uri_byte(byte) || (!path && byte == b'?') {
            emit(byte);
        } else {
            return false;
        }
    }
    true
}

/// 用固定栈缓冲比较 IPv6 的 RFC 5952 输出，拒绝等价的非规范拼写。
fn ipv6(raw: &str) -> Option<Ipv6Addr> {
    /// 将规范 IPv6 文本写入固定栈缓冲。
    struct DisplayBytes([u8; 39], usize);
    impl Write for DisplayBytes {
        /// 追加格式化片段并核对缓冲边界。
        fn write_str(&mut self, value: &str) -> fmt::Result {
            let end = self.1 + value.len();
            self.0
                .get_mut(self.1..end)
                .ok_or(fmt::Error)?
                .copy_from_slice(value.as_bytes());
            self.1 = end;
            Ok(())
        }
    }
    let address = raw.parse::<Ipv6Addr>().ok()?;
    let mut canonical = DisplayBytes([0; 39], 0);
    write!(canonical, "{address}").ok()?;
    (address.to_ipv4_mapped().is_none() && &canonical.0[..canonical.1] == raw.as_bytes())
        .then_some(address)
}

impl<'a> Target<'a> {
    /// 生成独立的 origin 身份，保留原始 origin-form 字节。
    pub(super) fn parse<C>(
        scheme: Scheme,
        url: &'a str,
        budget: &mut Budget<'_, C>,
    ) -> Result<Self, C> {
        /// URL 和 origin-form 各自的字节上限。
        const URI_LIMIT: usize = 4_096;
        let (prefix, default_port) = match scheme {
            Scheme::Http => ("http://", 80),
            Scheme::HttpsB7 => ("https://", 443),
        };
        let raw = url.strip_prefix(prefix).ok_or(Error::InvalidInput)?;
        if url.len() > URI_LIMIT {
            return Err(Error::Limit.into());
        }
        let split = raw.find(['/', '?']).unwrap_or(raw.len());
        let (authority, target) = raw.split_at(split);
        let (host, port, literal) = if let Some(bracketed) = authority.strip_prefix('[') {
            let (host, suffix) = bracketed.split_once(']').ok_or(Error::InvalidInput)?;
            let port = if suffix.is_empty() {
                None
            } else {
                Some(suffix.strip_prefix(':').ok_or(Error::InvalidInput)?)
            };
            (
                host,
                port,
                Some(IpAddr::V6(ipv6(host).ok_or(Error::InvalidInput)?)),
            )
        } else {
            let (host, port) = authority
                .split_once(':')
                .map_or((authority, None), |(host, port)| (host, Some(port)));
            (host, port, host.parse::<Ipv4Addr>().ok().map(IpAddr::V4))
        };
        if literal.is_none() {
            crate::tls::validate_hostname(host).map_err(|_| Error::InvalidInput)?;
        } else if scheme.tls() {
            return Err(Error::InvalidInput.into());
        }
        let port = match port {
            None => default_port,
            Some(port)
                if !port.is_empty()
                    && !port.starts_with('0')
                    && port.bytes().all(|byte| byte.is_ascii_digit()) =>
            {
                port.parse::<u16>().map_err(|_| Error::InvalidInput)?
            }
            Some(_) => return Err(Error::InvalidInput.into()),
        };
        budget.check()?;
        let prefix_slash = !target.starts_with('/');
        if target.len() + usize::from(prefix_slash) > URI_LIMIT {
            return Err(Error::Limit.into());
        }
        let (path, query) = target.split_once('?').unwrap_or((target, ""));
        let mut decoded = [0; URI_LIMIT];
        let mut len = 0;
        if !decode_target(path, true, |byte| {
            decoded[len] = byte;
            len += 1;
        }) {
            return Err(Error::InvalidInput.into());
        }
        budget.check()?;
        let path = std::str::from_utf8(&decoded[..len]).map_err(|_| Error::InvalidInput)?;
        if path.split('/').any(|part| matches!(part, "." | ".."))
            || !decode_target(query, false, |_| {})
        {
            return Err(Error::InvalidInput.into());
        }
        budget.check()?;
        Ok(Self {
            origin: Origin {
                scheme,
                host: Host::new(host),
                port,
            },
            literal,
            raw: target,
            prefix_slash,
        })
    }
}

/// 在所有字段预检完成后才能构造发送头。正文由调用方保持借用。
pub(super) struct SendHead(usize);

impl SendHead {
    /// 校验应用输入和最终生成的头大小。
    pub(super) fn validate<C>(
        input: &Request<'_>,
        target: &Target<'_>,
        budget: &mut Budget<'_, C>,
    ) -> Result<Self, C> {
        let start = input.method.len()
            + 1
            + target.raw.len()
            + usize::from(target.prefix_slash)
            + b" HTTP/1.1\r\n".len();
        let origin = target.origin;
        let default_port = if origin.scheme.tls() { 443 } else { 80 };
        let port_len = if origin.port == default_port {
            0
        } else {
            2 + origin.port.ilog10() as usize
        };
        let brackets = 2 * usize::from(matches!(target.literal, Some(IpAddr::V6(_))));
        let host = b"Host: \r\n".len() + origin.host.len + port_len + brackets;
        let has_length = body_allowed(input.method);
        if start > START_LINE
            || host > FIELD_LINE
            || input.headers.len() > FIELDS - 1 - usize::from(has_length)
        {
            return Err(Error::Limit.into());
        }
        let content_length = if has_length {
            b"Content-Length: \r\n".len()
                + 1
                + input.body.len().checked_ilog10().unwrap_or(0) as usize
        } else {
            0
        };
        let mut generated = start + host + content_length + 2;
        let mut raw = generated;
        let mut seen = [false; SINGLE_APP.len()];
        for &(name, value) in input.headers {
            budget.check()?;
            let line = name.len().saturating_add(value.len()).saturating_add(4);
            if line > FIELD_LINE || line > HEAD - raw {
                return Err(Error::Limit.into());
            }
            if name.is_empty()
                || !name.bytes().all(token_byte)
                || !value.bytes().all(field_byte)
                || matches_name(CONTROLLED, name)
                || matches_name(FORBIDDEN, name)
            {
                return Err(Error::InvalidInput.into());
            }
            if let Some(index) = SINGLE_APP
                .iter()
                .position(|item| name.eq_ignore_ascii_case(item))
                && std::mem::replace(&mut seen[index], true)
            {
                return Err(Error::InvalidInput.into());
            }
            raw += line;
            generated += name.len() + 4 + ows(value.as_bytes()).len();
        }
        if input.body.len() > BODY || input.body.len() > ENCODED {
            return Err(Error::Limit.into());
        }
        if !has_length && !input.body.is_empty() {
            return Err(Error::InvalidInput.into());
        }
        budget.check()?;
        Ok(Self(generated))
    }

    /// 在写入宿主前按已预检布局组装请求头。
    pub(super) fn encode<C>(
        self,
        input: &Request<'_>,
        target: &Target<'_>,
        budget: &mut Budget<'_, C>,
    ) -> Result<Vec<u8>, C> {
        let mut head = allocate(self.0)?;
        let origin = target.origin;
        let host = origin.host.as_str();
        let slash = if target.prefix_slash { "/" } else { "" };
        let (left, right) = if matches!(target.literal, Some(IpAddr::V6(_))) {
            ("[", "]")
        } else {
            ("", "")
        };
        write!(
            head,
            "{} {slash}{} HTTP/1.1\r\nHost: {left}{host}{right}",
            input.method, target.raw
        )
        .map_err(|_| Error::Internal)?;
        if origin.port != if origin.scheme.tls() { 443 } else { 80 } {
            write!(head, ":{}", origin.port).map_err(|_| Error::Internal)?;
        }
        head.extend_from_slice(b"\r\n");
        if body_allowed(input.method) {
            write!(head, "Content-Length: {}\r\n", input.body.len())
                .map_err(|_| Error::Internal)?;
        }
        for &(name, value) in input.headers {
            budget.check()?;
            head.extend_from_slice(name.as_bytes());
            head.extend_from_slice(b": ");
            head.extend_from_slice(ows(value.as_bytes()));
            head.extend_from_slice(b"\r\n");
        }
        head.extend_from_slice(b"\r\n");
        debug_assert_eq!(head.len(), self.0);
        budget.check()?;
        Ok(head)
    }
}
