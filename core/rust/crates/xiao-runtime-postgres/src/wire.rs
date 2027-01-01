//! Strict v3 frame boundaries and ordered Sync / ReadyForQuery handling.
use super::*;
use std::ops::Deref;
use transport::Transport;
use xiao_runtime_db::{DbRequest, Driver, Memory};

/// Owned protocol payload that zeroizes its byte buffer on drop.
pub(crate) type Bytes = Zeroizing<Vec<u8>>;
/// Incoming frame payload and the charge that outlives its allocation.
pub(crate) struct Payload {
    bytes: Bytes,
    _memory: Memory,
}

impl Deref for Payload {
    type Target = [u8];

    /// Borrow the bytes while retaining their reservation.
    fn deref(&self) -> &[u8] {
        &self.bytes
    }
}
/// Binary mebibyte used for frame and exchange limits.
const MIB: usize = 1024 * 1024;

/// Borrowed cursor over the unconsumed portion of a message.
pub(crate) struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    /// Consume exactly the requested number of bytes, or fail on a short message.
    pub fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let (part, rest) = self.0.split_at_checked(size).ok_or_else(protocol)?;
        self.0 = rest;
        Ok(part)
    }
    /// Consume a signed big-endian 32-bit protocol field.
    pub fn int(&mut self) -> Result<i32> {
        Ok(i32::from_be_bytes(self.take(4)?.try_into().unwrap()))
    }
    /// Consume a signed big-endian 16-bit protocol field.
    pub fn short(&mut self) -> Result<i16> {
        Ok(i16::from_be_bytes(self.take(2)?.try_into().unwrap()))
    }
    /// Read a nonnegative 16-bit count and enforce its caller-supplied maximum.
    pub fn count(&mut self, max: usize) -> Result<usize> {
        let count = usize::try_from(self.short()?).map_err(|_| protocol())?;
        if count > max {
            return Err(limit());
        }
        Ok(count)
    }
    /// Consume a NUL-terminated field and borrow the bytes preceding the terminator.
    pub fn cstr(&mut self) -> Result<&'a [u8]> {
        let n = self.0.iter().position(|&b| b == 0).ok_or_else(protocol)?;
        Ok(&self.take(n + 1)?[..n])
    }
    /// Require the message to end at the current cursor position.
    pub fn end(self) -> Result<()> {
        if self.0.is_empty() {
            Ok(())
        } else {
            Err(protocol())
        }
    }
}

/// Validate the SQLSTATE format and map its value to a static diagnostic code.
pub(crate) fn sqlstate(code: &[u8]) -> Result<&'static str> {
    if code.len() != 5
        || !code
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit())
    {
        return Err(protocol());
    }
    Ok(match code {
        b"3D000" => "DB_DATABASE_NOT_FOUND",
        b"42501" => "DB_PERMISSION_DENIED",
        b"23505" => "DB_UNIQUE",
        b"23503" => "DB_FOREIGN_KEY",
        b"23502" => "DB_NOT_NULL",
        b"23514" => "DB_CHECK",
        b"42601" => "DB_SYNTAX",
        b"42P01" => "DB_UNDEFINED_TABLE",
        b"42703" => "DB_UNDEFINED_COLUMN",
        b"26000" => "DB_STMT_INVALID",
        b"25P02" => "DB_TX_ABORTED",
        b"40001" => "DB_SERIALIZATION",
        b"40P01" => "DB_DEADLOCK",
        b"57014" => "DB_QUERY_CANCELED",
        b"08007" | b"40003" => "DB_OUTCOME_UNKNOWN",
        b"08P01" => "DB_PROTOCOL",
        b"57P01" => "DB_CONNECTION_LOST",
        _ => match &code[..2] {
            b"28" => "DB_AUTH_FAILED",
            b"23" => "DB_CONSTRAINT",
            b"42" => "DB_SQL",
            b"22" => "DB_DATA",
            b"25" => "DB_TX_STATE",
            b"53" => "DB_SERVER_RESOURCE",
            b"08" => "DB_CONNECTION_LOST",
            b"0A" => "DB_UNSUPPORTED",
            _ => "DB_SERVER_ERROR",
        },
    })
}

/// Decode bounded error fields and return the classified diagnostic and fatality flag.
pub(crate) fn server_error(data: &[u8]) -> Result<(&'static str, bool)> {
    let mut r = Reader(data);
    let mut code = None;
    let mut fatal = false;
    for _ in 0..64 {
        let field = r.take(1)?[0];
        if field == 0 {
            r.end()?;
            return Ok((code.ok_or_else(protocol)?, fatal));
        }
        let value = r.cstr()?;
        if field == b'C' && code.replace(sqlstate(value)?).is_some() {
            return Err(protocol());
        }
        fatal |= matches!(field, b'S' | b'V') && matches!(value, b"FATAL" | b"PANIC");
    }
    Err(limit())
}

/// Validate the message length and charge the complete frame before allocating its payload.
pub(crate) fn payload_size(length: i32, max: usize, left: &mut usize) -> Result<usize> {
    if length < 4 {
        return Err(protocol());
    }
    let total = length as usize + 1;
    if total > max {
        return Err(limit());
    }
    charge(left, total)?;
    Ok(total - 5)
}

/// Append a complete frontend message. All inputs have already passed operation quotas.
pub(crate) fn frame(out: &mut Vec<u8>, tag: u8, parts: &[&[u8]], b: &mut Budget<'_>) -> Result<()> {
    let size = parts
        .iter()
        .try_fold(4usize, |n, part| n.checked_add(part.len()))
        .ok_or_else(limit)?;
    if size >= 2 * MIB || out.len() > 2 * MIB - size - 1 {
        return Err(limit());
    }
    out.try_reserve_exact(size + 1).map_err(|_| allocation())?;
    if tag != 0 {
        out.push(tag);
    }
    out.extend_from_slice(&(size as i32).to_be_bytes());
    for part in parts {
        for chunk in part.chunks(4096) {
            b.check()?;
            out.extend_from_slice(chunk);
        }
    }
    Ok(())
}

/// Framed PostgreSQL connection with exchange budgets and confirmed synchronization state.
pub(crate) struct Wire {
    /// Verified transport for frontend and backend messages.
    pub socket: Transport,
    /// Ledger for protocol allocations and retained statement state.
    pub request: DbRequest,
    /// Zero means no confirmed sync point. A failed operation must discard this socket.
    pub ready: u8,
    /// Whether the current exchange has a classified server rejection eligible for synchronization.
    pub server_rejected: bool,
    /// Whether the current exchange may have submitted a write whose result needs confirmation.
    pub write_submitted: bool,
    incoming: usize,
    outgoing: usize,
    notices: usize,
    startup: bool,
    pending_flush: bool,
    before: u8,
    wanted: u8,
}

impl Wire {
    /// Wrap a verified transport and initialize startup message limits.
    pub fn new(socket: Transport, request: DbRequest) -> Self {
        Self {
            socket,
            request,
            ready: 0,
            server_rejected: false,
            write_submitted: false,
            incoming: 65536,
            outgoing: 65536,
            notices: 32,
            startup: true,
            pending_flush: false,
            before: 0,
            wanted: b'I',
        }
    }
    /// Reset per-exchange byte, notice and outcome tracking after startup.
    pub fn reset(&mut self) {
        self.startup = false;
        self.incoming = 4 * MIB;
        self.outgoing = 2 * MIB;
        self.notices = 32;
        self.server_rejected = false;
        self.write_submitted = false;
        self.pending_flush = false;
    }
    /// Charge and send a frontend message while recording the expected ready state.
    pub fn send(&mut self, packet: &[u8], wanted: u8, b: &mut Budget<'_>) -> Result<()> {
        if self.startup && packet.len() > 8192 {
            return Err(limit());
        }
        charge(&mut self.outgoing, packet.len())?;
        if self.ready != 0 {
            self.before = self.ready;
        }
        self.wanted = wanted;
        self.ready = 0;
        self.socket.write(packet, b)
    }
    /// Send the bind and describe phase and track the need for Sync on rejection.
    pub fn send_flush(&mut self, packet: &[u8], b: &mut Budget<'_>) -> Result<()> {
        self.pending_flush = true;
        self.send(packet, self.ready, b)
    }
    /// Send the execute phase after recording whether the command may change server state.
    pub fn send_execute(&mut self, packet: &[u8], write: bool, b: &mut Budget<'_>) -> Result<()> {
        self.pending_flush = false;
        b.check()?;
        self.write_submitted = write;
        self.send(packet, self.wanted, b)
    }
    /// Attach the indeterminate outcome diagnostic to a failed write with no confirmed server rejection.
    pub fn outcome_error(&self, mut err: RuntimeError) -> RuntimeError {
        if self.write_submitted && !self.server_rejected && err.code() != "DB_OUTCOME_UNKNOWN" {
            if matches!(err.code(), "DB_CONNECTION_LOST" | "DB_TLS_FAILED") {
                return error("DB_OUTCOME_UNKNOWN").with_cause(err);
            }
            err.push_suppressed(error("DB_OUTCOME_UNKNOWN"));
        }
        err
    }
    /// Read the next bounded message body, validating and accounting for intervening notices.
    fn read(&mut self, b: &mut Budget<'_>) -> Result<(u8, Payload)> {
        loop {
            let mut header = [0; 5];
            self.socket.read(&mut header, b)?;
            let tag = header[0];
            let max = if self.startup {
                8192
            } else if tag == b'D' {
                MIB
            } else {
                64 * 1024
            };
            let n = payload_size(
                i32::from_be_bytes(header[1..].try_into().unwrap()),
                max,
                &mut self.incoming,
            )?;
            let mut memory = self.request.memory(Driver::Postgres);
            memory.grow(n).map_err(admission_error)?;
            let mut bytes = Zeroizing::new(buffer(n)?);
            bytes.resize(n, 0);
            self.socket.read(&mut bytes, b)?;
            let body = Payload {
                bytes,
                _memory: memory,
            };
            if tag != b'N' {
                return Ok((tag, body));
            }
            charge(&mut self.notices, 1)?;
            server_error(&body)?;
        }
    }
    /// Read the next response or classify a server error and attempt to restore synchronization.
    pub fn next(&mut self, b: &mut Budget<'_>) -> Result<(u8, Payload)> {
        let (tag, body) = self.read(b)?;
        if tag != b'E' {
            return Ok((tag, body));
        }
        let (code, fatal) = server_error(&body)?;
        let mut primary = error(code);
        if !self.startup
            && !fatal
            && !matches!(
                code,
                "DB_PROTOCOL" | "DB_CONNECTION_LOST" | "DB_OUTCOME_UNKNOWN" | "DB_STMT_INVALID"
            )
        {
            self.server_rejected = true;
            if let Err(cleanup) = self.sync_after_error(b) {
                primary.push_suppressed(cleanup);
            }
        }
        Err(primary)
    }
    /// Send Sync when needed and verify the permissible ReadyForQuery state after rejection.
    fn sync_after_error(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if self.pending_flush {
            self.pending_flush = false;
            self.send(b"S\0\0\0\x04", self.wanted, b)?;
        }
        let (tag, body) = self.read(b)?;
        let valid = match (self.before, self.wanted) {
            (b'I', _) => &body[..] == b"I",
            (b'T' | b'E', b'I') => matches!(&body[..], b"I" | b"E"),
            (b'T' | b'E', _) => &body[..] == b"E",
            _ => false,
        };
        if tag != b'Z' || !valid {
            return Err(protocol());
        }
        self.socket.boundary(b)?;
        self.ready = body[0];
        Ok(())
    }
    /// Read the next response body and require its expected message tag.
    pub fn expect(&mut self, tag: u8, b: &mut Budget<'_>) -> Result<Payload> {
        let (actual, body) = self.next(b)?;
        if actual != tag {
            return Err(if actual == b's' { limit() } else { protocol() });
        }
        Ok(body)
    }
    /// Require an acknowledgement of the expected tag with an empty body.
    pub fn empty(&mut self, tag: u8, b: &mut Budget<'_>) -> Result<()> {
        Reader(&self.expect(tag, b)?).end()
    }
    /// Read ReadyForQuery and confirm the expected state and transport boundary.
    pub fn synced(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let body = self.expect(b'Z', b)?;
        self.accept_ready(&body, b)
    }
    /// Validate a ReadyForQuery body and mark the wire reusable at the confirmed state.
    pub fn accept_ready(&mut self, body: &[u8], b: &mut Budget<'_>) -> Result<()> {
        if body != [self.wanted] {
            return Err(protocol());
        }
        self.socket.boundary(b)?;
        self.ready = self.wanted;
        Ok(())
    }
}
