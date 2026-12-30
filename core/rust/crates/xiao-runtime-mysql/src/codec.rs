//! Protocol 4.1 payloads. Packet framing and state transitions live in wire/session.
use crate::{Column, Error, Result, Stats, Value};
use zeroize::Zeroizing;

use xiao_runtime_db::{MAX_BIND_BYTES, MAX_PARAMS};
pub(crate) use xiao_runtime_db::{MAX_COLUMNS, MAX_RESULT, MAX_ROWS, MAX_VALUE as MAX_FIELD};
pub(crate) const MAX_PACKET: usize = 2 * 1024 * 1024;

pub(crate) fn debit(total: &mut usize, add: usize, limit: usize) -> Result<()> {
    *total = total
        .checked_add(add)
        .filter(|&v| v <= limit)
        .ok_or(Error::Limit)?;
    Ok(())
}

pub(crate) struct Cursor<'a>(pub &'a [u8]);

impl<'a> Cursor<'a> {
    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let (bytes, rest) = self.0.split_at_checked(n).ok_or(Error::Protocol)?;
        self.0 = rest;
        Ok(bytes)
    }
    pub fn nul(&mut self) -> Result<&'a [u8]> {
        let n = self.0.iter().position(|&b| b == 0).ok_or(Error::Protocol)?;
        Ok(&self.take(n + 1)?[..n])
    }
    pub fn fixed<const N: usize>(&mut self) -> Result<[u8; N]> {
        self.take(N)?.try_into().map_err(|_| Error::Protocol)
    }
    pub fn byte(&mut self) -> Result<u8> {
        Ok(self.fixed::<1>()?[0])
    }
    pub fn short(&mut self) -> Result<u16> {
        Ok(u16::from_le_bytes(self.fixed()?))
    }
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
    fn field(&mut self) -> Result<&'a [u8]> {
        let n = usize::try_from(self.length()?).map_err(|_| Error::Limit)?;
        if n > MAX_FIELD {
            return Err(Error::Limit);
        }
        self.take(n)
    }
    pub fn end(self) -> Result<()> {
        self.0.is_empty().then_some(()).ok_or(Error::Protocol)
    }
}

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
        (1146, b"42S02") => Error::NotFound,
        (1213, b"40001") => Error::Deadlock,
        (1205, b"HY000") => Error::LockTimeout,
        (1317, b"70100") => Error::Interrupted,
        (3024, b"HY000") => Error::ServerTimeout,
        _ => Error::Server,
    }
}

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

pub(crate) fn ok(packet: &[u8], in_tx: bool) -> Result<Stats> {
    let (stats, bits) = ok_fields(packet)?;
    status(bits, in_tx)?;
    Ok(stats)
}

pub(crate) fn auth_ok(packet: &[u8]) -> Result<()> {
    let (_, bits) = ok_fields(packet)?;
    // The global default may leave autocommit disabled until we initialize it.
    status(bits | 2, false)
}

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

pub(crate) fn eof(packet: &[u8], in_tx: bool) -> Result<()> {
    let [0xfe, _, _, lo, hi] = packet else {
        return Err(Error::Protocol);
    };
    status(u16::from_le_bytes([*lo, *hi]), in_tx)
}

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

pub(crate) fn column(packet: &[u8], decoded: &mut usize, param: bool) -> Result<Column> {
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
    let name = std::str::from_utf8(name)
        .map_err(|_| Error::Encoding)?
        .to_owned();
    Ok(Column {
        name,
        kind,
        flags,
        charset,
    })
}

fn finite(value: f64) -> Result<Value> {
    if value.is_finite() {
        Ok(Value::Float(value))
    } else {
        Err(Error::Range)
    }
}

pub(crate) fn row(packet: &[u8], cols: &[Column], decoded: &mut usize) -> Result<Vec<Value>> {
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
    row.try_reserve_exact(cols.len())
        .map_err(|_| Error::Allocation)?;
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
                    Value::Bytes(field.to_owned())
                } else {
                    Value::Text(
                        std::str::from_utf8(field)
                            .map_err(|_| Error::Encoding)?
                            .to_owned(),
                    )
                }
            }
            _ => return Err(Error::Protocol),
        });
    }
    p.end()?;
    Ok(row)
}

fn put_field(out: &mut Vec<u8>, field: &[u8]) {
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
    out.extend_from_slice(field);
}

pub(crate) fn execute(id: u32, params: &[Value]) -> Result<Zeroizing<Vec<u8>>> {
    if params.len() > MAX_PARAMS {
        return Err(Error::Limit);
    }
    let mut total = 0;
    for value in params {
        let n = match value {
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
    let mut out = Zeroizing::new(Vec::new());
    debit(
        &mut total,
        11 + params.len().div_ceil(8) + params.len() * 6,
        MAX_PACKET,
    )?;
    out.try_reserve_exact(total)
        .map_err(|_| Error::Allocation)?;
    out.push(0x17);
    out.extend_from_slice(&id.to_le_bytes());
    out.extend_from_slice(&[0, 1, 0, 0, 0]);
    if !params.is_empty() {
        out.resize(10 + params.len().div_ceil(8), 0);
        out.push(1);
        for (i, v) in params.iter().enumerate() {
            let pair = match v {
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
            match v {
                Value::Null => (),
                Value::Bool(b) => out.push((*b).into()),
                Value::Float(f) => out.extend_from_slice(&f.to_le_bytes()),
                Value::Int(n) => out.extend_from_slice(&n.to_le_bytes()),
                Value::UInt(n) => out.extend_from_slice(&n.to_le_bytes()),
                Value::Text(s) => put_field(&mut out, s.as_bytes()),
                Value::Bytes(b) => put_field(&mut out, b),
            }
        }
    }
    Ok(out)
}
