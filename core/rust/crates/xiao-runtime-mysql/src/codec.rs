//! Protocol 4.1 payloads. Packet framing and state transitions live in wire/session.
use crate::{Budget, Column, DbRequest, Error, Result, Stats, Value, wire::Packet};
use zeroize::Zeroizing;

use xiao_runtime_db::{CHECK_BYTES, MAX_BIND_BYTES, MAX_PARAMS, MAX_REQUEST_BYTES, Memory};
pub(crate) use xiao_runtime_db::{MAX_COLUMNS, MAX_RESULT, MAX_ROWS, MAX_VALUE as MAX_FIELD};
/// Maximum payload bytes in a single MySQL packet.
pub(crate) const MAX_PACKET: usize = 2 * 1024 * 1024;

/// Copy a binary field while keeping the source and destination charged in their own scopes.
pub(crate) fn copy_bytes(field: &[u8], memory: &mut Memory, b: &mut Budget<'_>) -> Result<Vec<u8>> {
    b.check()?;
    let mut out = Zeroizing::new(Vec::new());
    memory.reserve_vec(&mut out, field.len())?;
    for chunk in field.chunks(CHECK_BYTES) {
        out.extend_from_slice(chunk);
        b.check()?;
    }
    Ok(std::mem::take(&mut *out))
}

/// Validate and copy UTF-8 in bounded chunks without allocating a second copy.
pub(crate) fn copy_text(field: &[u8], memory: &mut Memory, b: &mut Budget<'_>) -> Result<String> {
    b.check()?;
    let mut out = Zeroizing::new(String::new());
    memory.grow(field.len())?;
    out.try_reserve_exact(field.len())
        .map_err(|_| Error::Allocation)?;
    let mut start = 0;
    while start < field.len() {
        let mut end = field.len().min(start + CHECK_BYTES);
        // A UTF-8 scalar may begin just before a chunk boundary.
        while end > start && field.get(end).is_some_and(|byte| byte & 0xc0 == 0x80) {
            end -= 1;
        }
        if end == start {
            return Err(Error::Encoding);
        }
        out.push_str(std::str::from_utf8(&field[start..end]).map_err(|_| Error::Encoding)?);
        start = end;
        b.check()?;
    }
    Ok(std::mem::take(&mut *out))
}

/// Charge a byte count and preserve the prior total on overflow or limit failure.
pub(crate) fn debit(total: &mut usize, add: usize, limit: usize) -> Result<()> {
    *total = total
        .checked_add(add)
        .filter(|&v| v <= limit)
        .ok_or(Error::Limit)?;
    Ok(())
}

/// Borrowed cursor over the unconsumed bytes of a packet.
pub(crate) struct Cursor<'a>(pub &'a [u8]);

impl<'a> Cursor<'a> {
    /// Advance by exactly `n` bytes and return that borrowed prefix, or report a truncated packet.
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (bytes, rest) = self.0.split_at_checked(n).ok_or(Error::Protocol)?;
        self.0 = rest;
        Ok(bytes)
    }
    /// Consume a NUL-terminated field and return the bytes before its terminator.
    pub fn nul(&mut self, budget: &mut Budget<'_>) -> Result<&'a [u8]> {
        for (index, chunk) in self.0.chunks(CHECK_BYTES).enumerate() {
            budget.check()?;
            if let Some(at) = chunk.iter().position(|&b| b == 0) {
                let len = index * CHECK_BYTES + at;
                return Ok(&self.take(len + 1)?[..len]);
            }
        }
        Err(Error::Protocol)
    }
    /// Consume a fixed-width field and return its bytes by value.
    pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| Error::Protocol)
    }
    /// Consume one byte from the remaining packet.
    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.fixed::<1>()?[0])
    }
    /// Consume a little-endian 16-bit unsigned field.
    pub fn short(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.fixed()?))
    }
    /// Read an unsigned MySQL length-encoded integer from its discriminator and payload.
    fn length(&mut self) -> Result<u64> {
        match self.byte()? {
            n @ 0..=250 => Ok(n.into()),
            252 => Ok(self.short()?.into()),
            253 => {
                let [a, b, c] = self.fixed()?;
                Ok(u32::from_le_bytes([a, b, c, 0]).into())
            }
            254 => Ok(u64::from_le_bytes(self.fixed()?)),
            _ => Err(Error::Protocol),
        }
    }
    /// Read a length-encoded byte field within the per-field limit.
    pub(crate) fn field(&mut self) -> Result<&'a [u8]> {
        let n = usize::try_from(self.length()?).map_err(|_| Error::Limit)?;
        if n > MAX_FIELD {
            return Err(Error::Limit);
        }
        self.take(n)
    }
    /// Require that the packet contains exactly the fields already consumed.
    pub fn end(self) -> Result<()> {
        self.0.is_empty().then_some(()).ok_or(Error::Protocol)
    }
}

/// Classify an error packet by its validated header and server code.
pub(crate) fn server_error(bytes: &[u8]) -> Error {
    let [0xff, a, b, b'#', state @ ..] = bytes else {
        return Error::Protocol;
    };
    let Some(state) = state.get(..5) else {
        return Error::Protocol;
    };
    if !state
        .iter()
        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
    {
        return Error::Protocol;
    }
    match (u16::from_le_bytes([*a, *b]), state) {
        (1045, b"28000") => Error::Auth,
        (1044 | 1142, b"42000") => Error::Permission,
        (1062 | 1451 | 1452, b"23000") => Error::Constraint,
        (1064, b"42000") => Error::Syntax,
        (1049, b"42000") | (1146, b"42S02") => Error::NotFound,
        (1213, b"40001") => Error::Deadlock,
        (1205, b"HY000") => Error::LockTimeout,
        (1317, b"70100") => Error::Interrupted,
        (3024, b"HY000") => Error::ServerTimeout,
        _ => Error::Server,
    }
}

/// Verify transaction and autocommit status and reject unsupported result or cursor flags.
pub(crate) fn status(bits: u16, in_tx: bool) -> Result<()> {
    // AUTOCOMMIT remains set during an explicit transaction. No next result or cursor.
    if bits & (0x0008 | 0x0040 | 0x0080 | 0x1000) != 0 {
        return Err(Error::Unsupported);
    }
    if bits & 3 != 2 + u16::from(in_tx) {
        return Err(Error::Protocol);
    }
    Ok(())
}

/// Decode write statistics and check the reported status against the expected transaction state.
pub(crate) fn ok(packet: &[u8], in_tx: bool) -> Result<Stats> {
    let (stats, bits) = ok_fields(packet)?;
    status(bits, in_tx)?;
    Ok(stats)
}

/// Validate login success while allowing the server default autocommit setting.
pub(crate) fn auth_ok(packet: &[u8]) -> Result<()> {
    let (_, bits) = ok_fields(packet)?;
    // The global default may leave autocommit disabled until we initialize it.
    status(bits | 2, false)
}

/// Decode bounded numeric fields and status from an OK packet.
fn ok_fields(packet: &[u8]) -> Result<(Stats, u16)> {
    let mut p = Cursor(packet);
    if p.byte()? != 0 {
        return Err(Error::Protocol);
    }
    let rows_affected = p.length()?;
    let insert_id = p.length()?;
    let bits = p.short()?;
    let warning_count = p.short()?;
    // Without CLIENT_SESSION_TRACK the remainder is a single opaque info string.
    Ok((
        Stats {
            rows_affected,
            insert_id,
            warning_count,
        },
        bits,
    ))
}

/// Validate the EOF packet and its status bits at a result boundary.
pub(crate) fn eof(packet: &[u8], in_tx: bool) -> Result<()> {
    let [0xfe, _, _, lo, hi] = packet else {
        return Err(Error::Protocol);
    };
    status(u16::from_le_bytes([*lo, *hi]), in_tx)
}

/// Decode the statement identifier and column and parameter counts from a prepare reply.
pub(crate) fn prepare_ok(packet: &[u8]) -> Result<(u32, usize, usize)> {
    let mut p = Cursor(packet);
    if p.byte()? != 0 {
        return Err(Error::Protocol);
    }
    let id = u32::from_le_bytes(p.fixed()?);
    let cols = usize::from(p.short()?);
    let params = usize::from(p.short()?);
    if cols > MAX_COLUMNS || params > MAX_PARAMS {
        return Err(Error::Limit);
    }
    if p.byte()? != 0 {
        return Err(Error::Protocol);
    }
    p.short()?;
    p.end()?;
    Ok((id, params, cols))
}

/// Read a nonzero result column count within the column limit.
pub(crate) fn count(packet: &[u8]) -> Result<usize> {
    let mut p = Cursor(packet);
    let n = p.length()?;
    p.end()?;
    if n == 0 {
        return Err(Error::Protocol);
    }
    if n > MAX_COLUMNS as u64 {
        return Err(Error::Limit);
    }
    Ok(n as usize)
}

/// Decode a column or parameter definition and charge its metadata to the result budget.
pub(crate) fn column(
    packet: &[u8],
    decoded: &mut usize,
    param: bool,
    memory: &mut Memory,
    b: &mut Budget<'_>,
) -> Result<Column> {
    let mut p = Cursor(packet);
    if p.field()? != b"def" {
        return Err(Error::Protocol);
    }
    for _ in 0..3 {
        p.field()?;
    }
    let name = p.field()?;
    p.field()?;
    if p.byte()? != 12 {
        return Err(Error::Protocol);
    }
    let charset = p.short()?;
    p.take(4)?;
    let kind = p.byte()?;
    let flags = p.short()?;
    p.take(3)?;
    p.end()?;
    if !param {
        match kind {
            1..=6 | 8 | 9 => (),
            15 | 249..=254 if matches!(charset, 33 | 45 | 46 | 63 | 83 | 224 | 255) => (),
            _ => return Err(Error::Unsupported),
        }
    }
    debit(decoded, size_of::<Column>() + name.len(), MAX_RESULT)?;
    let name = copy_text(name, memory, b)?;
    Ok(Column {
        name,
        kind,
        flags,
        charset,
    })
}

/// Wrap a finite floating-point result or report an out-of-range value.
fn finite(value: f64) -> Result<Value> {
    if value.is_finite() {
        Ok(Value::Float(value))
    } else {
        Err(Error::Range)
    }
}

/// Decode a binary row using column metadata and charge decoded data against the result budget.
pub(crate) fn row(
    packet: &[u8],
    cols: &[Column],
    decoded: &mut usize,
    memory: &mut Memory,
    b: &mut Budget<'_>,
) -> Result<Vec<Value>> {
    let mut p = Cursor(packet);
    if p.byte()? != 0 {
        return Err(Error::Protocol);
    }
    let bitmap = p.take((cols.len() + 2).div_ceil(8))?;
    if bitmap[0] & 3 != 0 {
        return Err(Error::Protocol);
    }
    debit(
        decoded,
        size_of::<Vec<Value>>() + size_of::<Value>() * cols.len(),
        MAX_RESULT,
    )?;
    let mut row = Vec::new();
    memory.reserve_vec(&mut row, cols.len())?;
    for (i, col) in cols.iter().enumerate() {
        let bit = i + 2;
        if bitmap[bit / 8] & (1 << (bit % 8)) != 0 {
            row.push(Value::Null);
            continue;
        }
        let unsigned = col.flags & 32 != 0;
        macro_rules! integer {
            ($signed:ty,$unsigned:ty) => {
                if unsigned {
                    Value::UInt(<$unsigned>::from_le_bytes(p.fixed()?).into())
                } else {
                    Value::Int(<$signed>::from_le_bytes(p.fixed()?).into())
                }
            };
        }
        row.push(match col.kind {
            1 => integer!(i8, u8),
            2 => integer!(i16, u16),
            3 | 9 => integer!(i32, u32),
            8 => integer!(i64, u64),
            4 => finite(f32::from_le_bytes(p.fixed()?).into())?,
            5 => finite(f64::from_le_bytes(p.fixed()?))?,
            15 | 249..=254 => {
                let field = p.field()?;
                debit(decoded, field.len(), MAX_RESULT)?;
                if col.charset == 63 {
                    Value::Bytes(copy_bytes(field, memory, b)?)
                } else {
                    Value::Text(copy_text(field, memory, b)?)
                }
            }
            _ => return Err(Error::Protocol),
        });
    }
    p.end()?;
    Ok(row)
}

/// Encode a validated byte field with its MySQL length prefix.
fn put_field(out: &mut Vec<u8>, field: &[u8], b: &mut Budget<'_>) -> Result<()> {
    let len = field.len();
    match len {
        0..=250 => out.push(len as u8),
        251..=65535 => {
            out.push(252);
            out.extend_from_slice(&(len as u16).to_le_bytes());
        }
        _ => {
            out.push(253);
            out.extend_from_slice(&(len as u32).to_le_bytes()[..3]);
        }
    }
    b.check()?;
    for chunk in field.chunks(CHECK_BYTES) {
        out.extend_from_slice(chunk);
        b.check()?;
    }
    Ok(())
}

/// Serialize a bounded prepared-statement execution request into a zeroizing buffer.
pub(crate) fn execute(
    id: u32,
    params: &[Option<Value>],
    request: &DbRequest,
    b: &mut Budget<'_>,
) -> Result<Packet> {
    if params.len() > MAX_PARAMS {
        return Err(Error::Limit);
    }
    let mut total = 0;
    for value in params {
        let n = match value.as_ref().ok_or(Error::Bind)? {
            Value::Null => 0,
            Value::Bool(_) => 1,
            Value::Text(v) => v.len(),
            Value::Bytes(v) => v.len(),
            Value::Float(f) if !f.is_finite() => return Err(Error::Bind),
            _ => 8,
        };
        if n > MAX_FIELD {
            return Err(Error::Limit);
        }
        debit(&mut total, n, MAX_BIND_BYTES)?;
    }
    debit(
        &mut total,
        11 + params.len().div_ceil(8) + params.len() * 6,
        MAX_REQUEST_BYTES - 4,
    )?;
    b.check()?;
    let mut out = Packet::new(request, total, 0)?;
    out.push(0x17);
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&[0, 1, 0, 0, 0]);
    if !params.is_empty() {
        out.resize(10 + params.len().div_ceil(8), 0);
        out.push(1);
        for (i, v) in params.iter().enumerate() {
            let pair = match v.as_ref().ok_or(Error::Bind)? {
                Value::Null => {
                    out[10 + i / 8] |= 1 << (i % 8);
                    [6, 0]
                }
                Value::Bool(_) => [1, 0],
                Value::Float(_) => [5, 0],
                Value::Int(_) => [8, 0],
                Value::UInt(_) => [8, 128],
                Value::Text(_) => [253, 0],
                Value::Bytes(_) => [252, 0],
            };
            out.extend_from_slice(&pair);
        }
        for v in params {
            match v.as_ref().ok_or(Error::Bind)? {
                Value::Null => (),
                Value::Bool(b) => out.push((*b).into()),
                Value::Float(f) => out.extend_from_slice(&f.to_le_bytes()),
                Value::Int(n) => out.extend_from_slice(&n.to_le_bytes()),
                Value::UInt(n) => out.extend_from_slice(&n.to_le_bytes()),
                Value::Text(s) => put_field(&mut out, s.as_bytes(), b)?,
                Value::Bytes(bytes) => put_field(&mut out, bytes, b)?,
            }
        }
    }
    Ok(out)
}
