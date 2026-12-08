//! httparse 提供双向语法及偏移，冻结规则统一判定消息边界。

use std::time::Duration;

use xiao_runtime::component_support::values::{CHECKPOINT_BYTES, Result};

use super::budget::Budget;
use super::protocol::{
    BODY, CHUNKS, CONTROLLED, ENCODED, FIELD_LINE, FIELDS, FORBIDDEN, HEAD, SINGLE_APP, START_LINE,
    URI_LIMIT, body_allowed, decoded_path, field_byte, matches_name, method, ows, response_empty,
    valid_host,
};
use super::{Error, Headers, allocate, allocation_error, copy_string};

/// 收齐头部后给正文独立的阶段预算。
const BODY_TIME: Duration = Duration::from_secs(10);
/// 状态行原因短语的字节上限，预检后丢弃。
const REASON: usize = 1_024;

/// 唯一传输定界状态，固定长度和分块共享完成点。
enum State {
    Head,
    Fixed(usize),
    Size,
    Data(usize),
    DataCr,
    DataLf,
    LastCr,
    LastLf,
    Done,
}

/// 只有完整响应才可移交给请求所有者。
pub(super) struct Message {
    pub(super) status: u16,
    pub(super) headers: Headers,
    pub(super) body: Vec<u8>,
    pub(super) close: bool,
}

/// 完整入站请求及其已验证的应用字段。
pub(super) struct RequestMessage {
    pub(super) method: String,
    pub(super) target: String,
    pub(super) path: String,
    pub(super) headers: Headers,
    pub(super) body: Vec<u8>,
}

/// 收帧角色决定语法入口及无体约束。
#[derive(Clone, Copy)]
enum Role {
    Request,
    Response { head_request: bool },
}

/// httparse 借出的起始行字段。
enum Start<'a> {
    Request { method: &'a str, target: &'a str },
    Response { status: u16, head_request: bool },
}

/// 校验后保存起始行对应的元数据。
enum Metadata {
    Request {
        method: String,
        target: String,
        path: String,
    },
    Response {
        status: u16,
        close: bool,
    },
}

/// 语法和 framing 校验后可暂存的头。
struct Head {
    metadata: Metadata,
    state: State,
    headers: Headers,
    body_allowed: bool,
}

/// 在提交前持有原始头边界、解码状态与完整正文。
pub(super) struct Frame {
    role: Role,
    state: State,
    head: Option<Head>,
    raw: Vec<u8>,
    start_end: usize,
    line: usize,
    lines: usize,
    line_over: bool,
    body: Vec<u8>,
    size: [u8; 10],
    size_len: usize,
    encoded: usize,
    chunks: usize,
}

impl Frame {
    /// 预留单方向在途头的最大容量。
    pub(super) fn new(head_request: bool) -> xiao_runtime::RuntimeResult<Self> {
        Self::for_role(Role::Response { head_request })
    }

    /// 创建共享定界器的入站请求角色。
    pub(super) fn request() -> xiao_runtime::RuntimeResult<Self> {
        Self::for_role(Role::Request)
    }

    /// 预留单方向原始头容量。
    fn for_role(role: Role) -> xiao_runtime::RuntimeResult<Self> {
        Ok(Self {
            role,
            state: State::Head,
            head: None,
            raw: allocate(HEAD)?,
            start_end: 0,
            line: 0,
            lines: 0,
            line_over: false,
            body: Vec::new(),
            size: [0; 10],
            size_len: 0,
            encoded: 0,
            chunks: 0,
        })
    }

    /// 判断是否已抵达唯一消息边界。
    pub(super) fn complete(&self) -> bool {
        matches!(self.state, State::Done)
    }

    /// 判断对端头字段是否声明关闭。
    pub(super) fn closes(&self) -> bool {
        self.head
            .as_ref()
            .is_some_and(|head| matches!(head.metadata, Metadata::Response { close: true, .. }))
    }

    /// 返回未完成头的原始字节及已物化正文的累计字节。
    pub(super) fn progress(&self) -> (Option<usize>, usize) {
        (
            matches!(self.state, State::Head).then_some(self.raw.len()),
            self.body.len(),
        )
    }

    /// 按真实读取片段推进，完整边界同批次剩余的明文全部视为异常。
    pub(super) fn feed<C>(&mut self, input: &[u8], budget: &mut Budget<'_, C>) -> Result<(), C> {
        for bytes in input.chunks(CHECKPOINT_BYTES) {
            budget.check()?;
            let outcome = self.advance(bytes, budget);
            budget.result(outcome)?;
        }
        Ok(())
    }

    /// 只在确认头与正文结束后转移原有缓冲。
    pub(super) fn finish(self) -> xiao_runtime::RuntimeResult<Message> {
        let (head, body) = self.into_complete()?;
        let Metadata::Response { status, close } = head.metadata else {
            return Err(Error::Internal.into());
        };
        Ok(Message {
            status,
            headers: head.headers,
            body,
            close,
        })
    }

    /// 只在入站请求完整后转移原有缓冲。
    pub(super) fn finish_request(self) -> xiao_runtime::RuntimeResult<RequestMessage> {
        let (head, body) = self.into_complete()?;
        let Metadata::Request {
            method,
            target,
            path,
        } = head.metadata
        else {
            return Err(Error::Internal.into());
        };
        Ok(RequestMessage {
            method,
            target,
            path,
            headers: head.headers,
            body,
        })
    }

    /// 两个方向共用完整边界。
    fn into_complete(self) -> xiao_runtime::RuntimeResult<(Head, Vec<u8>)> {
        if !self.complete() {
            return Err(Error::Protocol.into());
        }
        Ok((self.head.ok_or(Error::Internal)?, self.body))
    }

    /// 消耗一个安全点间隔内的明文，逐步推进当前状态。
    fn advance<C>(&mut self, mut bytes: &[u8], budget: &mut Budget<'_, C>) -> Result<(), C> {
        while let Some(&byte) = bytes.first() {
            if let State::Data(left) | State::Fixed(left) = self.state {
                let count = left.min(bytes.len());
                let chunked = matches!(self.state, State::Data(_));
                self.meter(count)?;
                self.body.extend_from_slice(&bytes[..count]);
                self.state = match (chunked, left - count) {
                    (false, 0) => State::Done,
                    (false, rest) => State::Fixed(rest),
                    (true, 0) => State::DataCr,
                    (true, rest) => State::Data(rest),
                };
                bytes = &bytes[count..];
                continue;
            }
            match self.state {
                State::Head => self.head_byte(byte, budget)?,
                State::Size => self.size_byte(byte)?,
                State::DataCr => self.delimiter(byte, b'\r', State::DataLf)?,
                State::DataLf => self.delimiter(byte, b'\n', State::Size)?,
                State::LastCr => self.delimiter(byte, b'\r', State::LastLf)?,
                State::LastLf => self.delimiter(byte, b'\n', State::Done)?,
                State::Done => return Err(Error::Protocol.into()),
                State::Data(_) | State::Fixed(_) => unreachable!(),
            }
            bytes = &bytes[1..];
        }
        Ok(())
    }

    /// 保留原始 CRLF、行长及总量证据，收齐后调用语法依赖。
    fn head_byte<C>(&mut self, byte: u8, budget: &mut Budget<'_, C>) -> Result<(), C> {
        if self.raw.len() == HEAD {
            return Err(Error::Limit.into());
        }
        let after_cr = self.raw.last() == Some(&b'\r');
        if after_cr != (byte == b'\n') || (!matches!(byte, b'\r' | b'\n') && !field_byte(byte)) {
            return Err(Error::Protocol.into());
        }
        self.raw.push(byte);
        if byte == b'\n' {
            let len = self.raw.len() - self.line;
            let first = self.lines == 0;
            if len == 2 {
                if first {
                    return Err(Error::Protocol.into());
                }
                return self.read_head(budget);
            }
            if first {
                self.start_end = len - 2;
            }
            self.line_over |= len > if first { START_LINE } else { FIELD_LINE };
            self.line = self.raw.len();
            self.lines += 1;
        }
        if self.raw.len() == HEAD {
            return Err(Error::Limit.into());
        }
        Ok(())
    }

    /// 只在完整头上解析一次并开始正文预算。
    fn read_head<C>(&mut self, budget: &mut Budget<'_, C>) -> Result<(), C> {
        budget.check()?;
        let mut slots = [httparse::EMPTY_HEADER; FIELDS];
        let count = self.lines - 1;
        let head = if count <= FIELDS {
            parse(
                &self.raw,
                self.start_end,
                &mut slots,
                self.role,
                self.line_over,
                budget,
            )?
        } else {
            // 头块已经有界。保留可见的语法错误优先级，即使字段数量超限。
            let mut extra = allocate(count)?;
            extra.resize(count, httparse::EMPTY_HEADER);
            parse(
                &self.raw,
                self.start_end,
                &mut extra,
                self.role,
                true,
                budget,
            )?
        };
        self.raw = Vec::new();
        self.state = match head.state {
            State::Fixed(length) => {
                self.body = allocate(length)?;
                State::Fixed(length)
            }
            State::Size => State::Size,
            State::Done => State::Done,
            _ => return Err(Error::Internal.into()),
        };
        self.head = Some(head);
        if matches!(self.role, Role::Response { .. }) && !self.complete() {
            budget.phase(BODY_TIME, true)?;
        }
        Ok(())
    }

    /// 独立计入编码后正文的尺寸、数据和分隔字节。
    fn meter(&mut self, count: usize) -> xiao_runtime::RuntimeResult<()> {
        if count > ENCODED - self.encoded {
            return Err(Error::Limit.into());
        }
        self.encoded += count;
        Ok(())
    }

    /// 验证当前分隔字节后才推进状态。
    fn delimiter(
        &mut self,
        byte: u8,
        expected: u8,
        next: State,
    ) -> xiao_runtime::RuntimeResult<()> {
        if byte != expected {
            return Err(Error::Protocol.into());
        }
        self.meter(1)?;
        self.state = next;
        Ok(())
    }

    /// 检查原始块尺寸行并由 httparse 取得对应数值。
    fn size_byte(&mut self, byte: u8) -> xiao_runtime::RuntimeResult<()> {
        let after_cr = self.size_len > 0 && self.size[self.size_len - 1] == b'\r';
        if after_cr != (byte == b'\n')
            || (!after_cr && byte != b'\r' && !byte.is_ascii_hexdigit())
            || (byte == b'\r' && self.size_len == 0)
        {
            return Err(Error::Protocol.into());
        }
        if byte.is_ascii_hexdigit() && self.size_len == 8 {
            return Err(Error::Limit.into());
        }
        self.meter(1)?;
        self.size[self.size_len] = byte;
        self.size_len += 1;
        if byte != b'\n' {
            return Ok(());
        }
        let line = &self.size[..self.size_len];
        let Ok(httparse::Status::Complete((consumed, size))) = httparse::parse_chunk_size(line)
        else {
            return Err(Error::Protocol.into());
        };
        if consumed != line.len() || (size == 0 && line != b"0\r\n") {
            return Err(Error::Protocol.into());
        }
        self.size_len = 0;
        if size == 0 {
            self.state = State::LastCr;
        } else {
            if !self.head.as_ref().ok_or(Error::Internal)?.body_allowed {
                return Err(Error::Unsupported.into());
            }
            if size > (BODY - self.body.len()) as u64 || self.chunks == CHUNKS {
                return Err(Error::Limit.into());
            }
            let needed = self.body.len() + size as usize;
            if needed > self.body.capacity() {
                self.body
                    .try_reserve_exact(needed.next_power_of_two() - self.body.len())
                    .map_err(|_| allocation_error())?;
            }
            self.chunks += 1;
            self.state = State::Data(size as usize);
        }
        Ok(())
    }
}

/// 保留唯一的语法调用，精确线结束及起始行约束由上层补足。
fn parse<'a, C>(
    raw: &'a [u8],
    start: usize,
    headers: &mut [httparse::Header<'a>],
    role: Role,
    over: bool,
    budget: &mut Budget<'_, C>,
) -> Result<Head, C> {
    match role {
        Role::Request => {
            let mut request = httparse::Request::new(headers);
            let parsed = request.parse(raw);
            budget.check()?;
            complete_head(parsed, raw)?;
            let method = request.method.ok_or(Error::Protocol)?;
            let target = request.path.ok_or(Error::Protocol)?;
            let offset = method.len() + 1;
            let version = offset + target.len() + 1;
            if raw.get(method.len()) != Some(&b' ')
                || raw.get(offset..version - 1) != Some(target.as_bytes())
                || raw.get(version - 1) != Some(&b' ')
                || version + 8 != start
            {
                return Err(Error::Protocol.into());
            }
            decide(
                Start::Request { method, target },
                request.version == Some(1),
                over || target.len() > URI_LIMIT,
                request.headers,
                budget,
            )
        }
        Role::Response { head_request } => {
            if start < 13
                || raw[8] != b' '
                || !raw[9..12].iter().all(u8::is_ascii_digit)
                || raw[12] != b' '
            {
                return Err(Error::Protocol.into());
            }
            let mut response = httparse::Response::new(headers);
            let parsed = response.parse(raw);
            budget.check()?;
            complete_head(parsed, raw)?;
            decide(
                Start::Response {
                    status: response.code.ok_or(Error::Protocol)?,
                    head_request,
                },
                response.version == Some(1),
                over || start - 13 > REASON,
                response.headers,
                budget,
            )
        }
    }
}

/// 语法依赖须恰好耗尽暂存的头块。
fn complete_head(parsed: httparse::Result<usize>, raw: &[u8]) -> xiao_runtime::RuntimeResult<()> {
    if matches!(parsed, Ok(httparse::Status::Complete(end)) if end == raw.len()) {
        Ok(())
    } else {
        Err(Error::Protocol.into())
    }
}

/// 先查歧义及语义，再判定定界和资源上限。
fn decide<C>(
    start: Start<'_>,
    http11: bool,
    over: bool,
    fields: &[httparse::Header<'_>],
    budget: &mut Budget<'_, C>,
) -> Result<Head, C> {
    let mut length = None;
    let mut chunked = false;
    let mut connection = None;
    let mut keep_alive = false;
    let mut unsupported = !http11;
    let mut host = false;
    let is_request = matches!(start, Start::Request { .. });
    let mut seen = [false; SINGLE_APP.len()];
    for field in fields {
        budget.check()?;
        let name = field.name;
        let value = ows(field.value);
        if name.eq_ignore_ascii_case("trailer") {
            return Err(Error::Protocol.into());
        }
        if name.eq_ignore_ascii_case("host") {
            if !is_request || host || !valid_host(value) {
                return Err(Error::Protocol.into());
            }
            host = true;
        } else if name.eq_ignore_ascii_case("content-length") {
            if length.is_some() || chunked {
                return Err(Error::Protocol.into());
            }
            length = Some(content_length(value, budget)?);
        } else if name.eq_ignore_ascii_case("transfer-encoding") {
            if chunked || length.is_some() || !value.eq_ignore_ascii_case(b"chunked") {
                return Err(Error::Protocol.into());
            }
            chunked = true;
        } else if name.eq_ignore_ascii_case("connection") {
            let close = value.eq_ignore_ascii_case(b"close");
            if connection.is_some() || !(close || value.eq_ignore_ascii_case(b"keep-alive")) {
                return Err(Error::Protocol.into());
            }
            connection = Some(close);
        } else if name.eq_ignore_ascii_case("keep-alive") {
            if std::mem::replace(&mut keep_alive, true) {
                return Err(Error::Protocol.into());
            }
        } else if matches_name(FORBIDDEN, name) {
            unsupported = true;
        } else if let Some(index) = SINGLE_APP
            .iter()
            .position(|item| name.eq_ignore_ascii_case(item))
            && std::mem::replace(&mut seen[index], true)
        {
            return Err(Error::Protocol.into());
        }
    }
    if is_request && !host && http11 {
        return Err(Error::Protocol.into());
    }
    let mut decoded = [0; HEAD];
    let mut path = None;
    let (empty_response, body_allowed) = match start {
        Start::Request {
            method: name,
            target,
        } => {
            let allowed = body_allowed(name);
            if target.starts_with('/') {
                path = decoded_path(target, &mut decoded, budget)?;
            }
            unsupported |=
                !method(name) || path.is_none() || (!allowed && length.unwrap_or(0) != 0);
            (false, allowed)
        }
        Start::Response {
            status,
            head_request,
        } => {
            let empty = response_empty(status, head_request);
            if (empty && chunked)
                || (status == 204 && length.is_some())
                || (status == 205 && length.unwrap_or(0) != 0)
            {
                return Err(Error::Protocol.into());
            }
            unsupported |= !(200..=599).contains(&status);
            (empty, !empty)
        }
    };
    if unsupported {
        return Err(Error::Unsupported.into());
    }
    let state = match (empty_response, chunked, length) {
        (true, _, _) | (_, _, Some(0)) => State::Done,
        (_, true, _) => State::Size,
        (_, _, Some(length)) => State::Fixed(length),
        _ if is_request => State::Done,
        _ => return Err(Error::Protocol.into()),
    };
    if over || length.is_some_and(|value| value > BODY) {
        return Err(Error::Limit.into());
    }

    let metadata = match start {
        Start::Request { method, target } => Metadata::Request {
            method: copy_string(method, || budget.check())?,
            target: copy_string(target, || budget.check())?,
            path: copy_string(path.ok_or(Error::Internal)?, || budget.check())?,
        },
        Start::Response { status, .. } => Metadata::Response {
            status,
            close: connection == Some(true),
        },
    };
    let mut headers = allocate(fields.len())?;
    for (position, field) in fields.iter().enumerate() {
        budget.check()?;
        if !matches_name(CONTROLLED, field.name) {
            let name = copy_ascii(field.name.bytes().map(|byte| byte.to_ascii_lowercase()))?;
            let value = copy_ascii(ows(field.value).iter().copied())?;
            headers.push((name, value, position));
        }
    }
    headers.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(a.2.cmp(&b.2)));
    let mut sorted = allocate(headers.len())?;
    sorted.extend(headers.into_iter().map(|(name, value, _)| (name, value)));
    Ok(Head {
        metadata,
        state,
        headers: sorted,
        body_allowed,
    })
}

/// 饱和在上限加一，保持未超限值和语法合法超限值的区别。
fn content_length<C>(value: &[u8], budget: &mut Budget<'_, C>) -> Result<usize, C> {
    if value.is_empty() || (value.len() > 1 && value[0] == b'0') {
        return Err(Error::Protocol.into());
    }
    let mut length = 0;
    for bytes in value.chunks(CHECKPOINT_BYTES) {
        budget.check()?;
        for &byte in bytes {
            if !byte.is_ascii_digit() {
                return Err(Error::Protocol.into());
            }
            length = (length * 10 + usize::from(byte - b'0')).min(BODY + 1);
        }
    }
    Ok(length)
}

/// 用可失败的分配复制已校验的 ASCII 字段。
fn copy_ascii(bytes: impl ExactSizeIterator<Item = u8>) -> xiao_runtime::RuntimeResult<String> {
    let mut output = String::new();
    output
        .try_reserve_exact(bytes.len())
        .map_err(|_| allocation_error())?;
    output.extend(bytes.map(char::from));
    Ok(output)
}
