//! httparse 提供语法及偏移。唯一 framing 判定在原始证据校验之后执行。

use std::time::Duration;

use crate::operation_control::{CHECKPOINT_BYTES, Result};

use super::budget::Budget;
use super::protocol::{
    BODY, CHUNKS, CONTROLLED, ENCODED, FIELD_LINE, FIELDS, FORBIDDEN, HEAD, SINGLE_APP, START_LINE,
    field_byte, matches_name, ows,
};
use super::{Error, allocate, allocation_error};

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
    pub(super) headers: Vec<(String, String)>,
    pub(super) body: Vec<u8>,
    pub(super) close: bool,
}

/// 语法和 framing 校验后可暂存的响应头。
struct Head {
    status: u16,
    state: State,
    headers: Vec<(String, String)>,
    close: bool,
}

/// 在提交前持有原始头边界、解码状态与完整正文。
pub(super) struct Frame {
    head_request: bool,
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
    pub(super) fn new(head_request: bool) -> crate::RuntimeResult<Self> {
        Ok(Self {
            head_request,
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

    /// 判断是否已抵达唯一响应边界。
    pub(super) fn complete(&self) -> bool {
        matches!(self.state, State::Done)
    }

    /// 判断对端头字段是否声明关闭。
    pub(super) fn closes(&self) -> bool {
        self.head.as_ref().is_some_and(|head| head.close)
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
    pub(super) fn finish(self) -> crate::RuntimeResult<Message> {
        if !self.complete() {
            return Err(Error::Protocol.into());
        }
        let head = self.head.ok_or(Error::Internal)?;
        Ok(Message {
            status: head.status,
            headers: head.headers,
            body: self.body,
            close: head.close,
        })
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
                self.head_request,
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
                self.head_request,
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
        if !self.complete() {
            budget.phase(BODY_TIME, true)?;
        }
        Ok(())
    }

    /// 独立计入编码后正文的尺寸、数据和分隔字节。
    fn meter(&mut self, count: usize) -> crate::RuntimeResult<()> {
        if count > ENCODED - self.encoded {
            return Err(Error::Limit.into());
        }
        self.encoded += count;
        Ok(())
    }

    /// 验证当前分隔字节后才推进状态。
    fn delimiter(&mut self, byte: u8, expected: u8, next: State) -> crate::RuntimeResult<()> {
        if byte != expected {
            return Err(Error::Protocol.into());
        }
        self.meter(1)?;
        self.state = next;
        Ok(())
    }

    /// 检查原始块尺寸行并由 httparse 取得对应数值。
    fn size_byte(&mut self, byte: u8) -> crate::RuntimeResult<()> {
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
    head_request: bool,
    over: bool,
    budget: &mut Budget<'_, C>,
) -> Result<Head, C> {
    if start < 13 || raw[8] != b' ' || !raw[9..12].iter().all(u8::is_ascii_digit) || raw[12] != b' '
    {
        return Err(Error::Protocol.into());
    }
    let mut response = httparse::Response::new(headers);
    let parsed = response.parse(raw);
    budget.check()?;
    if !matches!(parsed, Ok(httparse::Status::Complete(end)) if end == raw.len()) {
        return Err(Error::Protocol.into());
    }
    let status = response.code.ok_or(Error::Protocol)?;
    decide(
        status,
        response.version == Some(1),
        head_request,
        over || start - 13 > REASON,
        response.headers,
        budget,
    )
}

/// 先查歧义及语义，再判定定界和资源上限。
fn decide<C>(
    status: u16,
    http11: bool,
    head_request: bool,
    over: bool,
    fields: &[httparse::Header<'_>],
    budget: &mut Budget<'_, C>,
) -> Result<Head, C> {
    let mut length = None;
    let mut chunked = false;
    let mut connection = None;
    let mut keep_alive = false;
    let mut unsupported = !http11 || !(200..=599).contains(&status);
    let mut seen = [false; SINGLE_APP.len()];
    for field in fields {
        budget.check()?;
        let name = field.name;
        let value = ows(field.value);
        if name.eq_ignore_ascii_case("host") || name.eq_ignore_ascii_case("trailer") {
            return Err(Error::Protocol.into());
        }
        if name.eq_ignore_ascii_case("content-length") {
            if length.is_some() || chunked {
                return Err(Error::Protocol.into());
            }
            length = Some(content_length(value)?);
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
    let empty = head_request || matches!(status, 204 | 205 | 304);
    if (empty && chunked)
        || (status == 204 && length.is_some())
        || (status == 205 && length.unwrap_or(0) != 0)
    {
        return Err(Error::Protocol.into());
    }
    if unsupported {
        return Err(Error::Unsupported.into());
    }
    let state = match (empty, chunked, length) {
        (true, _, _) | (_, _, Some(0)) => State::Done,
        (_, true, _) => State::Size,
        (_, _, Some(length)) => State::Fixed(length),
        _ => return Err(Error::Protocol.into()),
    };
    if over || length.is_some_and(|value| value > BODY) {
        return Err(Error::Limit.into());
    }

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
        status,
        state,
        headers: sorted,
        close: connection == Some(true),
    })
}

/// 饱和在上限加一，保持未超限值和语法合法超限值的区别。
fn content_length(value: &[u8]) -> crate::RuntimeResult<usize> {
    if value.is_empty() || (value.len() > 1 && value[0] == b'0') {
        return Err(Error::Protocol.into());
    }
    let mut length = 0;
    for &byte in value {
        if !byte.is_ascii_digit() {
            return Err(Error::Protocol.into());
        }
        length = (length * 10 + usize::from(byte - b'0')).min(BODY + 1);
    }
    Ok(length)
}

/// 用可失败的分配复制已校验的 ASCII 字段。
fn copy_ascii(bytes: impl ExactSizeIterator<Item = u8>) -> crate::RuntimeResult<String> {
    let mut output = String::new();
    output
        .try_reserve_exact(bytes.len())
        .map_err(|_| allocation_error())?;
    output.extend(bytes.map(char::from));
    Ok(output)
}
