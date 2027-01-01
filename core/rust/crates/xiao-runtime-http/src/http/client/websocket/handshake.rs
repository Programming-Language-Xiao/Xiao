//! 严格的 HTTP/1.1 Upgrade。握手之后同包到达的字节直接交给帧读取器。

use std::io::Write;
use std::net::IpAddr;

use base64::{Engine, engine::general_purpose::STANDARD};
use ring::digest::{Context, SHA1_FOR_LEGACY_USE_ONLY};
use xiao_runtime::component_support::values::Result;

use super::super::{RESPONSE_HEAD_TIME, WRITE_TIME};
use super::{Budget, Error, Socket, Target, Wait, allocate, protocol, random};

/// SHA-1 只用于 RFC 6455 §4.2.2 指定的公开挑战响应，不提供认证或通用摘要入口。
pub(super) fn accept(key: &[u8]) -> [u8; 28] {
    let mut sha = Context::new(&SHA1_FOR_LEGACY_USE_ONLY);
    sha.update(key);
    sha.update(b"258EAFA5-E914-47DA-95CA-C5AB0DC85B11");
    let mut expected = [0; 28];
    STANDARD
        .encode_slice(sha.finish().as_ref(), &mut expected)
        .expect("20 bytes");
    expected
}

impl Socket {
    /// 写入固定 Upgrade 请求，校验 101 并保留首帧的预读字节。
    pub(super) fn upgrade<C>(
        &mut self,
        target: &Target<'_>,
        mask: u64,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let mut key = [0; 24];
        STANDARD
            .encode_slice(random::<16, _>(mask, budget)?, &mut key)
            .expect("16 bytes");
        let mut request = allocate(protocol::HEAD)?;
        let slash = if target.prefix_slash { "/" } else { "" };
        let resource = match target.raw.split_once('?') {
            Some((path, "")) => path,
            _ => target.raw,
        };
        let (left, right) = if matches!(target.literal, Some(IpAddr::V6(_))) {
            ("[", "]")
        } else {
            ("", "")
        };
        write!(
            request,
            "GET {slash}{resource} HTTP/1.1\r\nHost: {left}{}{right}",
            target.origin.host.as_str()
        )
        .map_err(|_| Error::Internal)?;
        let default_port = if target.origin.scheme.tls() { 443 } else { 80 };
        if target.origin.port != default_port {
            write!(request, ":{}", target.origin.port).map_err(|_| Error::Internal)?;
        }
        request.extend_from_slice(b"\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Version: 13\r\nSec-WebSocket-Key: ");
        request.extend_from_slice(&key);
        request.extend_from_slice(b"\r\n\r\n");
        budget.phase(WRITE_TIME, true)?;
        self.stream.write(&request, &[], wait, budget)?;
        budget.phase(RESPONSE_HEAD_TIME, true)?;
        self.pending.resize(protocol::HEAD, 0);
        let mut used = 0;
        while used < protocol::HEAD {
            let count = self.stream.read(&mut self.pending[used..], wait, budget)?;
            if count == 0 {
                return Err(Error::Io.into());
            }
            let from = used.saturating_sub(3);
            used += count;
            if let Some(end) = self.pending[from..used]
                .windows(4)
                .position(|w| w == b"\r\n\r\n")
            {
                self.pos = from + end + 4;
                self.pending.truncate(used);
                verify(&self.pending[..self.pos], &accept(&key))?;
                return Ok(());
            }
        }
        Err(Error::Limit.into())
    }
}

/// 校验严格的 CRLF、行长、字段数及唯一的握手字段。
fn verify(head: &[u8], expected: &[u8]) -> std::result::Result<(), Error> {
    let mut lines = head.split_inclusive(|&b| b == b'\n');
    let start = lines.next().ok_or(Error::Protocol)?;
    if !start.starts_with(b"HTTP/1.1 101 ")
        || !start.ends_with(b"\r\n")
        || !start[13..start.len() - 2]
            .iter()
            .copied()
            .all(protocol::field_byte)
    {
        return Err(Error::Protocol);
    }
    if start.len() > 13 + 1024 + 2 {
        return Err(Error::Limit);
    }
    for line in lines {
        if line.len() > protocol::FIELD_LINE {
            return Err(Error::Limit);
        }
        if !line.ends_with(b"\r\n")
            || line.starts_with(b" ")
            || line.starts_with(b"\t")
            || !line[..line.len() - 2]
                .iter()
                .copied()
                .all(protocol::field_byte)
        {
            return Err(Error::Protocol);
        }
    }
    let mut fields = [httparse::EMPTY_HEADER; protocol::FIELDS];
    let mut response = httparse::Response::new(&mut fields);
    match response.parse(head) {
        Ok(httparse::Status::Complete(n))
            if n == head.len() && response.version == Some(1) && response.code == Some(101) => {}
        Err(httparse::Error::TooManyHeaders) => return Err(Error::Limit),
        _ => return Err(Error::Protocol),
    }
    let mut upgrade = false;
    let mut connection = false;
    let mut accepted = false;
    for header in response.headers.iter() {
        let name = header.name;
        let value = protocol::ows(header.value);
        if name.eq_ignore_ascii_case("Upgrade") {
            if upgrade || !value.eq_ignore_ascii_case(b"websocket") {
                return Err(Error::Protocol);
            }
            upgrade = true;
        } else if name.eq_ignore_ascii_case("Connection") {
            if connection {
                return Err(Error::Protocol);
            }
            for token in value.split(|&b| b == b',').map(protocol::ows) {
                if token.eq_ignore_ascii_case(b"upgrade") && !connection {
                    connection = true;
                } else if !token.eq_ignore_ascii_case(b"keep-alive") {
                    return Err(Error::Protocol);
                }
            }
            if !connection {
                return Err(Error::Protocol);
            }
        } else if name.eq_ignore_ascii_case("Sec-WebSocket-Accept") {
            if accepted || value != expected {
                return Err(Error::Protocol);
            }
            accepted = true;
        } else if protocol::matches_name(
            &[
                "content-length",
                "transfer-encoding",
                "trailer",
                "sec-websocket-protocol",
                "sec-websocket-extensions",
                "sec-websocket-key",
                "sec-websocket-version",
            ],
            name,
        ) {
            return Err(Error::Protocol);
        }
    }
    if !(upgrade && connection && accepted) {
        return Err(Error::Protocol);
    }
    Ok(())
}

#[test]
/// 对照 RFC 挑战向量，逐位变异 Accept 并拒绝歧义字段。
fn websocket_rfc6455_challenge_and_strict_headers() {
    let answer = accept(b"dGhlIHNhbXBsZSBub25jZQ==");
    assert_eq!(&answer, b"s3pPLMBiTxaQ9kYGzzhZRbK+xOo=");
    let head = "HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=\r\n\r\n";
    assert!(verify(head.as_bytes(), &answer).is_ok());
    for (from, to) in [
        ("101", "200"),
        ("HTTP/1.1", "HTTP/1.0"),
        ("websocket", "h2c"),
        ("Upgrade\r", "not-upgrade\r"),
        ("\r\n", "\n"),
        ("Connection:", " Connection:"),
        ("Connection:", "Connection :"),
        ("Upgrade\r\nSec-", "Upgrade\r\n\tSec-"),
        ("Switching Protocols", "Switching\x00Protocols"),
    ] {
        assert!(verify(head.replace(from, to).as_bytes(), &answer).is_err());
    }
    for extra in [
        "Sec-WebSocket-Accept: duplicate",
        "Sec-WebSocket-Accept: s3pPLMBiTxaQ9kYGzzhZRbK+xOo=",
        "Upgrade: websocket",
        "Connection: Upgrade",
        "Content-Length: 0",
        "Transfer-Encoding: chunked",
        "Sec-WebSocket-Extensions: permessage-deflate",
        "Sec-WebSocket-Protocol: chat",
    ] {
        let invalid = head.replace("\r\n\r\n", &format!("\r\n{extra}\r\n\r\n"));
        assert!(verify(invalid.as_bytes(), &answer).is_err());
    }
    let start = head.find(std::str::from_utf8(&answer).unwrap()).unwrap();
    for offset in start..start + answer.len() {
        for bit in 0..8 {
            let mut mutated = head.as_bytes().to_vec();
            mutated[offset] ^= 1 << bit;
            assert!(matches!(verify(&mutated, &answer), Err(Error::Protocol)));
        }
    }
}
