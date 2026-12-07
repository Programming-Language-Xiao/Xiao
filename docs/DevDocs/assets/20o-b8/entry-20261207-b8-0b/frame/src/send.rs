use crate::{Code, Failure, Phase, protocol::*};
use std::io::Write;

#[derive(Clone, Copy, Debug)]
pub enum Start<'a> {
    Request {
        method: &'a str,
        target: &'a str,
        host: &'a str,
    },
    Response {
        status: u16,
        head_request: bool,
    },
}

pub struct Prepared<'a> {
    head: Vec<u8>,
    body: &'a [u8],
}

impl Prepared<'_> {
    pub fn head(&self) -> &[u8] {
        &self.head
    }

    pub fn wire_len(&self) -> usize {
        self.head.len() + self.body.len()
    }

    pub fn write_to(self, writer: &mut impl Write) -> Result<(), Failure> {
        writer
            .write_all(&self.head)
            .and_then(|()| writer.write_all(self.body))
            .map_err(|_| Failure::new(Phase::Write, Code::IoFailed))
    }
}

const CLOSE: &str = "Connection: close\r\n";
const CL: &str = "Content-Length: ";
const HOST: &str = "Host: ";
const CRLF: &str = "\r\n";

fn phrase(status: u16) -> &'static str {
    match status {
        200 => "OK",
        204 => "No Content",
        205 => "Reset Content",
        304 => "Not Modified",
        404 => "Not Found",
        500 => "Internal Server Error",
        _ => "Status",
    }
}

fn within(ok: bool) -> Result<(), Failure> {
    ok.then_some(())
        .ok_or(Failure::new(Phase::Preflight, Code::Limit))
}

pub fn prepare<'a>(
    start: Start<'_>,
    fields: &[(&str, &str)],
    body: &'a [u8],
) -> Result<Prepared<'a>, Failure> {
    let invalid = Failure::new(Phase::Preflight, Code::InvalidInput);
    let (start_len, host, close, content_length) = match start {
        Start::Request {
            method,
            target,
            host,
        } => {
            if !method_allowed(method)
                || !authority(host.as_bytes())
                || (!request_body_allowed(method) && !body.is_empty())
            {
                return Err(invalid);
            }
            within(target.len() <= TARGET)?;
            if origin_path(target).is_none() {
                return Err(invalid);
            }
            let len = method.len() + 1 + target.len() + " HTTP/1.1\r\n".len();
            (len, Some(host), false, request_body_allowed(method))
        }
        Start::Response {
            status,
            head_request,
        } => {
            let empty = response_empty(status, head_request);
            if !(200..=599).contains(&status) || (empty && !body.is_empty()) {
                return Err(invalid);
            }
            let len = "HTTP/1.1 000 ".len() + phrase(status).len() + CRLF.len();
            (len, None, true, !empty || status == 205)
        }
    };
    within(start_len <= START_LINE && body.len() <= BODY)?;
    let auto_fields =
        usize::from(host.is_some()) + usize::from(close) + usize::from(content_length);
    within(fields.len() <= FIELDS - auto_fields)?;

    let digits = if content_length {
        body.len().checked_ilog10().unwrap_or(0) as usize + 1
    } else {
        0
    };
    let mut head_len = start_len + CRLF.len();
    if let Some(host) = host {
        let len = HOST.len() + host.len() + CRLF.len();
        within(len <= FIELD_LINE)?;
        head_len += len;
    }
    if close {
        head_len += CLOSE.len();
    }
    if content_length {
        head_len += CL.len() + digits + CRLF.len();
    }

    let mut seen = [false; SINGLE_APP.len()];
    for &(name, value) in fields {
        if name.is_empty()
            || !name.bytes().all(token_byte)
            || !value.bytes().all(field_byte)
            || named(RESERVED, name)
            || named(FORBIDDEN, name)
        {
            return Err(invalid);
        }
        if let Some(index) = SINGLE_APP
            .iter()
            .position(|&single| name.eq_ignore_ascii_case(single))
            && std::mem::replace(&mut seen[index], true)
        {
            return Err(invalid);
        }
        let value = normalized_value(value);
        within(name.len() <= FIELD_LINE && value.len() <= FIELD_LINE)?;
        let len = name.len() + 2 + value.len() + CRLF.len();
        within(len <= FIELD_LINE && len <= HEAD - head_len)?;
        head_len += len;
    }
    within(head_len <= HEAD)?;

    let mut head = Vec::with_capacity(head_len);
    match start {
        Start::Request { method, target, .. } => {
            write!(head, "{method} {target} HTTP/1.1\r\n").unwrap();
        }
        Start::Response { status, .. } => {
            write!(head, "HTTP/1.1 {status} {}\r\n", phrase(status)).unwrap();
        }
    }
    if let Some(host) = host {
        write!(head, "{HOST}{host}{CRLF}").unwrap();
    }
    if close {
        head.extend_from_slice(CLOSE.as_bytes());
    }
    if content_length {
        write!(head, "{CL}{}{CRLF}", body.len()).unwrap();
    }
    for &(name, value) in fields {
        write!(head, "{name}: {}{CRLF}", normalized_value(value)).unwrap();
    }
    head.extend_from_slice(CRLF.as_bytes());
    assert_eq!(head.len(), head_len);
    Ok(Prepared { head, body })
}

fn normalized_value(value: &str) -> &str {
    // Validate the original bytes before trimming OWS.
    std::str::from_utf8(trim_ows(value.as_bytes())).unwrap()
}

pub fn send(
    writer: &mut impl Write,
    start: Start<'_>,
    fields: &[(&str, &str)],
    body: &[u8],
) -> Result<(), Failure> {
    prepare(start, fields, body)?.write_to(writer)
}
