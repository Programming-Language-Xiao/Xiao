use crate::{Code, Failure, Phase};
use std::net::{Ipv4Addr, Ipv6Addr};

pub const START_LINE: usize = 8192;
pub const TARGET: usize = 4096;
pub const REASON: usize = 1024;
pub const HEAD: usize = 16384;
pub const FIELD_LINE: usize = 4096;
pub const FIELDS: usize = 64;
pub const BODY: usize = 262144;
pub const ENCODED: usize = 294912;
pub const CHUNKS: usize = 1024;
pub const IO_STEP: usize = 16384;

pub const RESERVED: &[&str] = &[
    "host",
    "connection",
    "keep-alive",
    "content-length",
    "transfer-encoding",
];
pub const SINGLE_APP: &[&str] = &["content-type", "authorization", "cookie"];
pub const FORBIDDEN: &[&str] = &[
    "te",
    "trailer",
    "upgrade",
    "proxy-connection",
    "proxy-authenticate",
    "proxy-authorization",
    "expect",
];

pub fn named(names: &[&str], input: &str) -> bool {
    names.iter().any(|name| input.eq_ignore_ascii_case(name))
}

pub fn method_allowed(method: &str) -> bool {
    matches!(
        method,
        "GET" | "HEAD" | "POST" | "PUT" | "PATCH" | "DELETE" | "OPTIONS"
    )
}

pub fn request_body_allowed(method: &str) -> bool {
    matches!(method, "POST" | "PUT" | "PATCH")
}

pub fn response_empty(status: u16, head_request: bool) -> bool {
    head_request || matches!(status, 204 | 205 | 304)
}

pub fn field_byte(byte: u8) -> bool {
    byte == b'\t' || (b' '..=b'~').contains(&byte)
}

pub fn token_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == 0x60 || b"!#$%&'*+-.^_|~".contains(&byte)
}

pub fn trim_ows(value: &[u8]) -> &[u8] {
    let start = value.iter().position(|b| !matches!(b, b' ' | b'\t'));
    start.map_or(&[], |start| {
        let end = value
            .iter()
            .rposition(|b| !matches!(b, b' ' | b'\t'))
            .unwrap();
        &value[start..=end]
    })
}

fn valid_port(port: &str) -> bool {
    !port.starts_with('0')
        && port.bytes().all(|b| b.is_ascii_digit())
        && port.parse::<u16>().is_ok_and(|port| port != 0)
}

fn dns_name(host: &str) -> bool {
    let Some((_, last)) = host.rsplit_once('.') else {
        return false;
    };
    host.len() <= 253
        && last.bytes().all(|b| b.is_ascii_alphabetic())
        && host.split('.').all(|label| {
            !label.is_empty()
                && label.len() <= 63
                && label.as_bytes()[0].is_ascii_alphanumeric()
                && label.as_bytes()[label.len() - 1].is_ascii_alphanumeric()
                && !label
                    .get(..4)
                    .is_some_and(|p| p.eq_ignore_ascii_case("xn--"))
                && label
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b == b'-')
        })
}

pub fn authority(input: &[u8]) -> bool {
    let Ok(input) = std::str::from_utf8(input) else {
        return false;
    };
    if let Some(literal) = input.strip_prefix('[') {
        let Some((ip, suffix)) = literal.split_once(']') else {
            return false;
        };
        return ip
            .parse::<Ipv6Addr>()
            .is_ok_and(|ip| ip.to_ipv4_mapped().is_none())
            && (suffix.is_empty() || suffix.strip_prefix(':').is_some_and(valid_port));
    }
    let (host, port) = input
        .split_once(':')
        .map_or((input, None), |(h, p)| (h, Some(p)));
    port.is_none_or(valid_port) && (host.parse::<Ipv4Addr>().is_ok() || dns_name(host))
}

fn uri_byte(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || b"-._~!$&'()*+,;=:@/".contains(&byte)
}

fn target_bytes(raw: &[u8], path: bool, mut decoded: impl FnMut(u8)) -> bool {
    let mut at = 0;
    while let Some(&byte) = raw.get(at) {
        at += 1;
        let byte = if byte == b'%' {
            let Some(hex) = raw.get(at..at + 2) else {
                return false;
            };
            let Some(hi) = char::from(hex[0]).to_digit(16) else {
                return false;
            };
            let Some(lo) = char::from(hex[1]).to_digit(16) else {
                return false;
            };
            at += 2;
            let value = ((hi << 4) | lo) as u8;
            if value.is_ascii_control() || (path && b"/\\%".contains(&value)) {
                return false;
            }
            value
        } else if uri_byte(byte) || (!path && byte == b'?') {
            byte
        } else {
            return false;
        };
        decoded(byte);
    }
    true
}

pub fn origin_path(input: &str) -> Option<String> {
    let (path, query) = input.split_once('?').unwrap_or((input, ""));
    if !path.starts_with('/') || !target_bytes(query.as_bytes(), false, |_| {}) {
        return None;
    }
    let mut decoded = Vec::with_capacity(path.len());
    if !target_bytes(path.as_bytes(), true, |byte| decoded.push(byte)) {
        return None;
    }
    let path = String::from_utf8(decoded).ok()?;
    (!path.split('/').any(|part| matches!(part, "." | ".."))).then_some(path)
}

pub fn content_length(value: &[u8]) -> Result<usize, Failure> {
    if value.is_empty()
        || (value.len() > 1 && value[0] == b'0')
        || !value.iter().all(u8::is_ascii_digit)
    {
        return Err(Failure::new(Phase::Framing, Code::Protocol));
    }
    // BODY + 1 is sufficient to preserve a valid but over-limit decimal.
    let length = value
        .iter()
        .fold(0, |n, b| (n * 10 + usize::from(b - b'0')).min(BODY + 1));
    Ok(length)
}
