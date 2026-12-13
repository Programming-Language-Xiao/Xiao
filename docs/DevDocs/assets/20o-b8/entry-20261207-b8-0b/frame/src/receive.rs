use crate::{Code, Failure, Phase, protocol::*};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Request,
    Response { head_request: bool },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Framing {
    Empty,
    Fixed(usize),
    Chunked,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Live,
    Eof,
    TlsTruncated,
}

#[derive(Debug)]
pub struct Message {
    pub framing: Framing,
    pub fields: Vec<(String, String)>,
    pub body: Vec<u8>,
    pub path: Option<String>,
    pub close_after_exchange: bool,
}

struct Head {
    framing: Framing,
    fields: Vec<(String, String)>,
    path: Option<String>,
    close: bool,
    body_allowed: bool,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum State {
    Head,
    Fixed(usize),
    ChunkSize,
    ChunkData(usize),
    ChunkDataCr,
    ChunkDataLf,
    LastCr,
    LastLf,
    Ready,
    Published,
}

struct Exchange {
    role: Role,
    state: State,
    raw_head: Vec<u8>,
    head_line_start: usize,
    head_line_over: bool,
    head: Option<Head>,
    body: Vec<u8>,
    chunk_line: Vec<u8>,
    encoded: usize,
    chunks: usize,
    authority_entries: usize,
    failure: Option<Failure>,
}

pub struct Connection<T> {
    exchange: Exchange,
    transport: Option<T>,
}

impl<T> Connection<T> {
    pub fn new(role: Role, transport: T) -> Self {
        Self {
            exchange: Exchange::new(role),
            transport: Some(transport),
        }
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Result<(), Failure> {
        let result = self.exchange.feed(bytes);
        if result.is_err() {
            self.transport.take();
        }
        result
    }

    pub fn publish(&mut self, end: End) -> Result<Option<Message>, Failure> {
        let result = self.exchange.publish(end);
        if result.is_err() {
            self.transport.take();
        }
        result
    }

    pub fn is_closed(&self) -> bool {
        self.transport.is_none()
    }

    pub fn authority_entries(&self) -> usize {
        self.exchange.authority_entries()
    }

    pub fn staged_bytes(&self) -> usize {
        self.exchange.staged_bytes()
    }
}

impl Exchange {
    pub fn new(role: Role) -> Self {
        Self {
            role,
            state: State::Head,
            raw_head: Vec::new(),
            head_line_start: 0,
            head_line_over: false,
            head: None,
            body: Vec::new(),
            chunk_line: Vec::with_capacity(10),
            encoded: 0,
            chunks: 0,
            authority_entries: 0,
            failure: None,
        }
    }

    pub fn authority_entries(&self) -> usize {
        self.authority_entries
    }

    pub fn staged_bytes(&self) -> usize {
        self.raw_head.len() + self.body.len() + self.chunk_line.len()
    }

    pub fn feed(&mut self, bytes: &[u8]) -> Result<(), Failure> {
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        let result = self.advance(bytes);
        result.map_err(|failure| self.reject(failure))
    }

    pub fn publish(&mut self, transport: End) -> Result<Option<Message>, Failure> {
        if let Some(failure) = self.failure {
            return Err(failure);
        }
        if self.state == State::Published {
            return Ok(None);
        }
        if transport == End::TlsTruncated {
            return Err(self.reject(Failure::new(Phase::Transport, Code::TlsFailed)));
        }
        if self.state != State::Ready {
            return if transport == End::Live {
                Ok(None)
            } else {
                Err(self.reject(Failure::new(self.phase(), Code::Protocol)))
            };
        }
        let head = self.head.take().unwrap();
        self.state = State::Published;
        Ok(Some(Message {
            framing: head.framing,
            fields: head.fields,
            body: std::mem::take(&mut self.body),
            path: head.path,
            close_after_exchange: head.close || transport == End::Eof,
        }))
    }

    fn reject(&mut self, failure: Failure) -> Failure {
        self.failure = Some(failure);
        self.raw_head = Vec::new();
        self.body = Vec::new();
        self.chunk_line = Vec::new();
        self.head = None;
        failure
    }

    fn phase(&self) -> Phase {
        match self.state {
            State::Head => Phase::HeadBytes,
            State::ChunkSize => Phase::ChunkSize,
            State::ChunkData(_) | State::ChunkDataCr | State::ChunkDataLf => Phase::ChunkData,
            State::LastCr | State::LastLf => Phase::ChunkEnd,
            _ => Phase::Boundary,
        }
    }

    fn advance(&mut self, mut bytes: &[u8]) -> Result<(), Failure> {
        if bytes.len() > IO_STEP {
            return Err(Failure::new(self.phase(), Code::Limit));
        }
        while let Some(&byte) = bytes.first() {
            if let State::Fixed(left) | State::ChunkData(left) = self.state {
                let count = left.min(bytes.len());
                if matches!(self.state, State::ChunkData(_)) {
                    self.add_encoded(count)?;
                }
                self.body.extend_from_slice(&bytes[..count]);
                self.state = match self.state {
                    State::Fixed(_) if count == left => State::Ready,
                    State::Fixed(_) => State::Fixed(left - count),
                    _ if count == left => State::ChunkDataCr,
                    _ => State::ChunkData(left - count),
                };
                bytes = &bytes[count..];
                continue;
            }
            match self.state {
                State::Head => self.head_byte(byte)?,
                State::ChunkSize => self.chunk_size_byte(byte)?,
                State::ChunkDataCr => self.delimiter(byte, b'\r', State::ChunkDataLf)?,
                State::ChunkDataLf => self.delimiter(byte, b'\n', State::ChunkSize)?,
                State::LastCr => self.delimiter(byte, b'\r', State::LastLf)?,
                State::LastLf => self.delimiter(byte, b'\n', State::Ready)?,
                State::Ready | State::Published => {
                    return Err(Failure::new(Phase::Boundary, Code::Protocol));
                }
                State::Fixed(_) | State::ChunkData(_) => unreachable!(),
            }
            bytes = &bytes[1..];
        }
        Ok(())
    }

    fn head_byte(&mut self, byte: u8) -> Result<(), Failure> {
        let after_cr = self.raw_head.last() == Some(&b'\r');
        if after_cr != (byte == b'\n') || (!matches!(byte, b'\r' | b'\n') && !field_byte(byte)) {
            return Err(Failure::new(Phase::HeadBytes, Code::Protocol));
        }
        if self.raw_head.len() == HEAD {
            return Err(Failure::new(Phase::HeadBytes, Code::Limit));
        }
        self.raw_head.push(byte);
        if byte != b'\n' {
            return Ok(());
        }
        let line_len = self.raw_head.len() - self.head_line_start;
        if self.head_line_start == 0 && line_len == 2 {
            return Err(Failure::new(Phase::HeadBytes, Code::Protocol));
        }
        let line_limit = if self.head_line_start == 0 {
            START_LINE
        } else {
            FIELD_LINE
        };
        self.head_line_over |= line_len > line_limit;
        self.head_line_start = self.raw_head.len();
        if line_len != 2 {
            return Ok(());
        }

        let head = parse_head(
            self.role,
            &self.raw_head,
            self.head_line_over,
            &mut self.authority_entries,
        )?;
        if let Framing::Fixed(length) = head.framing {
            self.body.reserve_exact(length);
        }
        self.state = match head.framing {
            Framing::Empty | Framing::Fixed(0) => State::Ready,
            Framing::Fixed(length) => State::Fixed(length),
            Framing::Chunked => State::ChunkSize,
        };
        self.raw_head = Vec::new();
        self.head = Some(head);
        Ok(())
    }

    fn add_encoded(&mut self, count: usize) -> Result<(), Failure> {
        if count > ENCODED - self.encoded {
            return Err(Failure::new(self.phase(), Code::Limit));
        }
        self.encoded += count;
        Ok(())
    }

    fn delimiter(&mut self, byte: u8, expected: u8, next: State) -> Result<(), Failure> {
        if byte != expected {
            return Err(Failure::new(self.phase(), Code::Protocol));
        }
        self.add_encoded(1)?;
        self.state = next;
        Ok(())
    }

    fn chunk_size_byte(&mut self, byte: u8) -> Result<(), Failure> {
        let after_cr = self.chunk_line.last() == Some(&b'\r');
        if after_cr != (byte == b'\n')
            || (!after_cr && byte != b'\r' && !byte.is_ascii_hexdigit())
            || (byte == b'\r' && self.chunk_line.is_empty())
        {
            return Err(Failure::new(Phase::ChunkSize, Code::Protocol));
        }
        if byte.is_ascii_hexdigit() && self.chunk_line.len() == 8 {
            return Err(Failure::new(Phase::ChunkSize, Code::Limit));
        }
        self.add_encoded(1)?;
        self.chunk_line.push(byte);
        if byte != b'\n' {
            return Ok(());
        }
        let Ok(httparse::Status::Complete((consumed, length))) =
            httparse::parse_chunk_size(&self.chunk_line)
        else {
            return Err(Failure::new(Phase::ChunkSize, Code::Protocol));
        };
        if consumed != self.chunk_line.len() || (length == 0 && self.chunk_line != b"0\r\n") {
            return Err(Failure::new(Phase::ChunkSize, Code::Protocol));
        }
        self.chunk_line.clear();
        if length == 0 {
            self.state = State::LastCr;
            return Ok(());
        }
        if !self.head.as_ref().unwrap().body_allowed {
            return Err(Failure::new(Phase::ChunkSize, Code::Unsupported));
        }
        if length > (BODY - self.body.len()) as u64 || self.chunks == CHUNKS {
            return Err(Failure::new(Phase::ChunkSize, Code::Limit));
        }
        let needed = self.body.len() + length as usize;
        if needed > self.body.capacity() {
            self.body
                .reserve_exact(needed.next_power_of_two() - self.body.len());
        }
        self.chunks += 1;
        self.state = State::ChunkData(length as usize);
        Ok(())
    }
}

fn complete(parsed: httparse::Result<usize>, input: &[u8]) -> Result<(), Failure> {
    match parsed {
        Ok(httparse::Status::Complete(end)) if end == input.len() => Ok(()),
        Err(httparse::Error::TooManyHeaders) => Err(Failure::new(Phase::Grammar, Code::Limit)),
        _ => Err(Failure::new(Phase::Grammar, Code::Protocol)),
    }
}

enum Start<'a> {
    Request {
        method: &'a str,
        target: &'a str,
    },
    Response {
        status: u16,
        head_request: bool,
        reason_over: bool,
    },
}

fn parse_head(
    role: Role,
    raw: &[u8],
    line_over: bool,
    authority_entries: &mut usize,
) -> Result<Head, Failure> {
    let config = httparse::ParserConfig::default();
    let mut headers = [httparse::EMPTY_HEADER; FIELDS];
    let start_end = raw.windows(2).position(|pair| pair == b"\r\n").unwrap();
    let (version, start, fields) = match role {
        Role::Request => {
            let mut request = httparse::Request::new(&mut headers);
            complete(config.parse_request(&mut request, raw), raw)?;
            let method = request.method.unwrap();
            let target = request.path.unwrap();
            let version_offset = method.len() + 1 + target.len() + 1;
            if raw.get(method.len()) != Some(&b' ')
                || raw.get(method.len() + 1..version_offset - 1) != Some(target.as_bytes())
                || raw.get(version_offset - 1) != Some(&b' ')
                || version_offset + 8 != start_end
            {
                return Err(Failure::new(Phase::Grammar, Code::Protocol));
            }
            (
                request.version.unwrap(),
                Start::Request { method, target },
                request.headers,
            )
        }
        Role::Response { head_request } => {
            let mut response = httparse::Response::new(&mut headers);
            complete(config.parse_response(&mut response, raw), raw)?;
            if start_end < 13
                || raw[8] != b' '
                || !raw[9..12].iter().all(u8::is_ascii_digit)
                || raw[12] != b' '
            {
                return Err(Failure::new(Phase::Grammar, Code::Protocol));
            }
            let start = Start::Response {
                status: response.code.unwrap(),
                head_request,
                reason_over: start_end - 13 > REASON,
            };
            (response.version.unwrap(), start, response.headers)
        }
    };
    *authority_entries += 1;
    decide(version, start, fields, line_over)
}

fn decide(
    version: u8,
    start: Start<'_>,
    fields: &[httparse::Header<'_>],
    mut over: bool,
) -> Result<Head, Failure> {
    let protocol = Failure::new(Phase::Framing, Code::Protocol);
    let unsupported = Failure::new(Phase::Framing, Code::Unsupported);
    let mut host = false;
    let mut length = None;
    let mut chunked = false;
    let mut connection = None;
    let mut keep_alive = false;
    let mut forbidden = false;
    let mut single_app = [false; SINGLE_APP.len()];
    let mut app = Vec::with_capacity(fields.len());
    for field in fields {
        let name = field.name.to_ascii_lowercase();
        let value = trim_ows(field.value);
        match name.as_str() {
            "host" => {
                if host || !matches!(start, Start::Request { .. }) || !authority(value) {
                    return Err(protocol);
                }
                host = true;
            }
            "content-length" => {
                if length.is_some() || chunked {
                    return Err(protocol);
                }
                length = Some(content_length(value)?);
            }
            "transfer-encoding" => {
                if chunked || length.is_some() || !value.eq_ignore_ascii_case(b"chunked") {
                    return Err(protocol);
                }
                chunked = true;
            }
            "connection" => {
                let close = value.eq_ignore_ascii_case(b"close");
                if connection.is_some() || !(close || value.eq_ignore_ascii_case(b"keep-alive")) {
                    return Err(protocol);
                }
                connection = Some(close);
            }
            "keep-alive" => {
                if keep_alive {
                    return Err(protocol);
                }
                keep_alive = true;
            }
            "trailer" => return Err(protocol),
            _ if named(FORBIDDEN, &name) => forbidden = true,
            _ => {
                if let Some(i) = SINGLE_APP.iter().position(|&single| single == name)
                    && std::mem::replace(&mut single_app[i], true)
                {
                    return Err(protocol);
                }
                app.push((name, value));
            }
        }
    }

    if matches!(start, Start::Request { .. }) && !host {
        return Err(protocol);
    }
    let path;
    let empty_response;
    let body_allowed;
    match start {
        Start::Request { method, target } => {
            path = origin_path(target);
            body_allowed = request_body_allowed(method);
            empty_response = false;
            forbidden |= !method_allowed(method)
                || path.is_none()
                || (!body_allowed && length.unwrap_or(0) != 0);
            over |= target.len() > TARGET;
        }
        Start::Response {
            status,
            head_request,
            reason_over,
        } => {
            path = None;
            empty_response = response_empty(status, head_request);
            body_allowed = !empty_response;
            if (empty_response && chunked)
                || (status == 204 && length.is_some())
                || (status == 205 && length.unwrap_or(0) != 0)
            {
                return Err(protocol);
            }
            forbidden |= !(200..=599).contains(&status);
            over |= reason_over;
        }
    }
    let framing = if empty_response {
        Framing::Empty
    } else if chunked {
        Framing::Chunked
    } else if let Some(length) = length {
        Framing::Fixed(length)
    } else if matches!(start, Start::Request { .. }) {
        Framing::Empty
    } else if version == 1 && !forbidden {
        return Err(protocol);
    } else {
        return Err(unsupported);
    };
    if version != 1 || forbidden {
        return Err(unsupported);
    }
    if over || length.is_some_and(|length| length > BODY) {
        return Err(Failure::new(Phase::Framing, Code::Limit));
    }

    app.sort_by(|a, b| a.0.cmp(&b.0));
    let fields = app
        .into_iter()
        .map(|(name, value)| (name, std::str::from_utf8(value).unwrap().to_owned()))
        .collect();
    Ok(Head {
        framing,
        fields,
        path,
        close: host || connection == Some(true),
        body_allowed,
    })
}
