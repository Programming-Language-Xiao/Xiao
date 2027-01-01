//! Named statements, binary scalar bindings and bounded, detached rows.
use super::*;
use wire::{Bytes, Reader, Wire, frame};
use xiao_runtime_db::{DbRequest, Driver, Memory, Reservation, Resource};

/// Byte budget for a detached result, including row and column storage.
const MAX_RESULT: usize = 2 * 1024 * 1024;
/// Report missing, duplicate or invalid prepared-statement bindings.
pub(crate) fn binding() -> RuntimeError {
    error("DB_BIND")
}
/// Report a parameter or result type outside the supported PostgreSQL type set.
fn unsupported() -> RuntimeError {
    error("DB_UNSUPPORTED_TYPE")
}
/// Report a column position outside the result metadata.
fn index() -> RuntimeError {
    error("DB_INDEX")
}

/// Restricted trusted templates only: no quoted literals, comments, quoted identifiers, function
/// calls or dollar-quoted bodies. Parse remains the authority for SQL syntax and inference.
pub(crate) fn template(sql: &str, b: &mut Budget<'_>) -> Result<(&'static str, usize)> {
    if sql.len() > MAX_SQL {
        return Err(limit());
    }
    let mut src = sql
        .trim_start_matches(|c: char| c.is_ascii_whitespace())
        .as_bytes();
    let verb = ["SELECT", "INSERT", "UPDATE", "DELETE"]
        .into_iter()
        .find(|s| {
            src.get(..s.len())
                .is_some_and(|p| p.eq_ignore_ascii_case(s.as_bytes()))
                && src.get(s.len()).is_some_and(u8::is_ascii_whitespace)
        })
        .ok_or_else(invalid)?;
    let mut slots = [false; MAX_PARAMS];
    let mut max = 0;
    let mut depth = 0;
    let mut previous = &b""[..];
    let mut tokens = 0;
    while let Some(&c) = src.first() {
        if tokens % 1024 == 0 {
            b.check()?;
        }
        tokens += 1;
        if c.is_ascii_whitespace() {
            src = &src[1..];
            continue;
        }
        if c.is_ascii_alphabetic() || c == b'_' {
            let n = src
                .iter()
                .take_while(|x| x.is_ascii_alphanumeric() || **x == b'_')
                .count();
            if n > 63 {
                return Err(invalid());
            }
            previous = &src[..n];
            if [
                "with",
                "copy",
                "returning",
                "union",
                "intersect",
                "except",
                "call",
                "set_config",
                "execute",
                "listen",
                "notify",
                "prepare",
                "declare",
                "create",
                "drop",
                "alter",
                "truncate",
                "begin",
                "commit",
                "rollback",
            ]
            .iter()
            .any(|s| previous.eq_ignore_ascii_case(s.as_bytes()))
                || (previous.eq_ignore_ascii_case(b"into") && verb != "INSERT")
                || (previous.eq_ignore_ascii_case(b"select") && verb != "SELECT")
            {
                return Err(invalid());
            }
            src = &src[n..];
            continue;
        }
        if c == b'$' {
            src = &src[1..];
            let n = src.iter().take_while(|x| x.is_ascii_digit()).count();
            if !(1..=3).contains(&n) || src[0] == b'0' {
                return Err(binding());
            }
            let pos = src[..n]
                .iter()
                .fold(0usize, |acc, v| acc * 10 + (v - b'0') as usize);
            if pos > MAX_PARAMS {
                return Err(limit());
            }
            slots[pos - 1] = true;
            max = max.max(pos);
            src = &src[n..];
            previous = b"";
            continue;
        }
        if c == b'(' {
            let keyword = ["values", "where", "and", "or", "in", "select"]
                .iter()
                .any(|s| previous.eq_ignore_ascii_case(s.as_bytes()));
            let insert_columns = verb == "INSERT" && depth == 0 && max == 0;
            if !(previous.is_empty() || keyword || insert_columns) {
                return Err(invalid());
            }
            depth += 1;
            if depth > 32 {
                return Err(limit());
            }
        } else if c == b')' {
            if depth == 0 {
                return Err(invalid());
            }
            depth -= 1;
        } else if !c.is_ascii_digit() && !b".,:=<>".contains(&c) {
            return Err(invalid());
        }
        src = &src[1..];
        previous = b"";
    }
    if depth != 0 {
        return Err(invalid());
    }
    if slots[..max].contains(&false) {
        return Err(binding());
    }
    Ok((verb, max))
}

#[derive(PartialEq)]
/// Validated column label and wire metadata used to check the described portal.
pub(crate) struct Column {
    /// UTF-8 label at this column position, preserving duplicate labels.
    pub name: String,
    oid: i32,
    metadata: [u8; 16],
}

/// Require a type OID supported by the binary parameter and row codec.
fn supported(oid: i32) -> Result<()> {
    match oid {
        16 | 17 | 20 | 21 | 23 | 25 | 700 | 701 | 1043 => Ok(()),
        _ => Err(unsupported()),
    }
}

/// Decode a RowDescription or NoData reply and require the expected field format.
fn description(
    tag: u8,
    data: &[u8],
    format: i16,
    memory: &mut Memory,
    b: &mut Budget<'_>,
) -> Result<Vec<Column>> {
    if tag == b'n' && data.is_empty() {
        return Ok(Vec::new());
    }
    if tag != b'T' {
        return Err(protocol());
    }
    let mut r = Reader(data);
    let count = r.count(MAX_COLUMNS)?;
    if count == 0 {
        return Err(protocol());
    }
    memory
        .grow_items(count, size_of::<Column>())
        .map_err(admission_error)?;
    let mut columns = buffer(count)?;
    for _ in 0..count {
        b.check()?;
        let name = r.cstr()?;
        if name.len() > 63 {
            return Err(limit());
        }
        memory.grow(name.len()).map_err(admission_error)?;
        let name = copy_text(std::str::from_utf8(name).map_err(|_| protocol())?)?;
        let metadata: [u8; 16] = r.take(16)?.try_into().unwrap();
        let oid = Reader(&metadata[6..]).int()?;
        supported(oid)?;
        if r.short()? != format {
            return Err(protocol());
        }
        columns.push(Column {
            name,
            oid,
            metadata,
        });
    }
    r.end()?;
    Ok(columns)
}

pub(crate) use xiao_runtime_db::Value as Cell;
use xiao_runtime_db::{RowCursor, RowSet};

/// Copy text into owned storage with a recoverable allocation error.
pub(crate) fn copy_text(value: &str) -> Result<String> {
    let mut text = String::new();
    text.try_reserve_exact(value.len())
        .map_err(|_| allocation())?;
    text.push_str(value);
    Ok(text)
}

/// Copy a potentially large UTF-8 value under the current cancellation checkpoint.
pub(crate) fn copy_text_checked(value: &str, b: &mut Budget<'_>) -> Result<String> {
    let mut bytes = copy_bytes_checked(value.as_bytes(), b)?;
    String::from_utf8(std::mem::take(&mut *bytes)).map_err(|_| protocol())
}

/// Copy a binary value with bounded chunks and erase partial output on interruption.
fn copy_bytes_checked(value: &[u8], b: &mut Budget<'_>) -> Result<Bytes> {
    let mut data = Bytes::new(buffer(value.len())?);
    for chunk in value.chunks(4096) {
        b.check()?;
        data.extend_from_slice(chunk);
    }
    Ok(data)
}

/// Copy binary field data into fallibly allocated storage.
fn copy_bytes(value: &[u8]) -> Result<Vec<u8>> {
    let mut data = buffer(value.len())?;
    data.extend_from_slice(value);
    Ok(data)
}

/// Encode an owned parameter in the binary format for its server type OID, preserving SQL NULL.
fn encode(mut cell: Cell, oid: i32) -> Result<Option<Bytes>> {
    let value = match (&mut cell, oid) {
        (Cell::Null, _) => return Ok(None),
        (Cell::Bool(v), 16) => copy_bytes(&[u8::from(*v)])?,
        (Cell::Int(v), 20) => copy_bytes(&v.to_be_bytes())?,
        (Cell::Int(v), 21) => copy_bytes(&i16::try_from(*v).map_err(|_| binding())?.to_be_bytes())?,
        (Cell::Int(v), 23) => copy_bytes(&i32::try_from(*v).map_err(|_| binding())?.to_be_bytes())?,
        (Cell::Float(v), 701) if v.is_finite() => copy_bytes(&v.to_be_bytes())?,
        (Cell::Float(v), 700) if v.is_finite() && f64::from(*v as f32) == *v => {
            copy_bytes(&(*v as f32).to_be_bytes())?
        }
        (Cell::Text(v), 25 | 1043) if !v.as_bytes().contains(&0) => std::mem::take(v).into_bytes(),
        (Cell::Bytes(v), 17) => std::mem::take(v),
        _ => return Err(binding()),
    };
    Ok(Some(Bytes::new(value)))
}

/// Decode a binary result cell with the width and range required by its server type.
fn decode(oid: i32, bytes: &[u8], b: &mut Budget<'_>) -> Result<Cell> {
    macro_rules! number {
        ($ty:ty) => {
            <$ty>::from_be_bytes(bytes.try_into().map_err(|_| protocol())?)
        };
    }
    let cell = match oid {
        16 => match bytes {
            [0] => Cell::Bool(false),
            [1] => Cell::Bool(true),
            _ => return Err(protocol()),
        },
        20 => Cell::Int(number!(i64)),
        21 => Cell::Int(number!(i16).into()),
        23 => Cell::Int(number!(i32).into()),
        700 => Cell::Float(number!(f32).into()),
        701 => Cell::Float(number!(f64)),
        25 | 1043 if !bytes.contains(&0) => Cell::Text(copy_text_checked(
            std::str::from_utf8(bytes).map_err(|_| protocol())?,
            b,
        )?),
        17 => Cell::Bytes(std::mem::take(&mut *copy_bytes_checked(bytes, b)?)),
        _ => return Err(protocol()),
    };
    if matches!(cell,Cell::Float(v) if !v.is_finite()) {
        return Err(error("DB_DATA"));
    }
    Ok(cell)
}

/// Detached row and column snapshot with a cursor and a process-wide result permit.
pub(crate) struct Rows {
    /// Owned cells and metadata in server order, independent of the connection.
    pub data: RowSet<Column>,
    /// Count from CommandComplete, with `-1` for a SELECT with verified row count.
    pub affected: i64,
    cursor: RowCursor,
    remaining: usize,
    /// Shared request/process result-handle reservation.
    _permit: Reservation,
    /// Detached result storage charged until the result handle is released.
    _memory: Memory,
}

impl Rows {
    /// Reserve a result slot and charge storage for the statement metadata and row capacity.
    fn new(request: &DbRequest, columns: &[Column]) -> Result<Self> {
        let permit = request
            .reserve(Driver::Postgres, Resource::Result)
            .map_err(admission_error)?;
        let mut memory = request.memory(Driver::Postgres);
        let mut remaining = MAX_RESULT;
        let base = std::mem::size_of::<Self>() + MAX_ROWS * std::mem::size_of::<Vec<Cell>>();
        charge(&mut remaining, base)?;
        memory.grow(base).map_err(admission_error)?;
        for col in columns {
            let cost = std::mem::size_of::<Column>() + col.name.len();
            charge(&mut remaining, cost)?;
            memory.grow(cost).map_err(admission_error)?;
        }
        let mut column_snapshot = buffer(columns.len())?;
        for col in columns {
            column_snapshot.push(Column {
                name: copy_text(&col.name)?,
                oid: col.oid,
                metadata: col.metadata,
            });
        }
        Ok(Self {
            data: RowSet {
                columns: column_snapshot,
                rows: buffer(MAX_ROWS)?,
            },
            affected: -1,
            cursor: RowCursor::default(),
            remaining,
            _permit: permit,
            _memory: memory,
        })
    }
    /// Advance to the next row and report whether it exists, staying exhausted after the last row.
    pub fn step(&mut self) -> bool {
        self.cursor.step(self.data.rows.len())
    }
    /// Borrow column metadata by zero-based position independent of the cursor.
    pub fn column(&self, n: i64) -> Result<&Column> {
        self.data.columns.get(n as usize).ok_or_else(index)
    }
    /// Borrow a cell at a zero-based column of the current row.
    pub fn cell(&self, n: i64) -> Result<&Cell> {
        self.cursor
            .current(&self.data.rows)
            .ok_or_else(state)?
            .get(n as usize)
            .ok_or_else(index)
    }
    /// Validate and decode a DataRow, charging its storage to the snapshot before adding it.
    fn push(&mut self, data: &[u8], b: &mut Budget<'_>) -> Result<()> {
        if self.data.rows.len() >= MAX_ROWS {
            return Err(limit());
        }
        let mut r = Reader(data);
        if self.data.columns.is_empty() || r.count(MAX_COLUMNS)? != self.data.columns.len() {
            return Err(protocol());
        }
        let cells_cost = self.data.columns.len() * std::mem::size_of::<Cell>();
        charge(&mut self.remaining, cells_cost)?;
        self._memory.grow(cells_cost).map_err(admission_error)?;
        let mut row = buffer(self.data.columns.len())?;
        for col in &self.data.columns {
            b.check()?;
            let n = r.int()?;
            if n == -1 {
                row.push(Cell::Null);
                continue;
            }
            let n = usize::try_from(n).map_err(|_| protocol())?;
            if n > MAX_VALUE {
                return Err(limit());
            }
            charge(&mut self.remaining, n)?;
            self._memory.grow(n).map_err(admission_error)?;
            row.push(decode(col.oid, r.take(n)?, b)?);
        }
        r.end()?;
        self.data.rows.push(row);
        Ok(())
    }
}

/// Validate CommandComplete against the expected verb and row count or return the write count.
fn command(data: &[u8], verb: &str, rows: usize) -> Result<i64> {
    let mut r = Reader(data);
    let label = std::str::from_utf8(r.cstr()?).map_err(|_| protocol())?;
    r.end()?;
    let mut words = label.split(' ');
    if words.next() != Some(verb) || (verb == "INSERT" && words.next() != Some("0")) {
        return Err(protocol());
    }
    let count = words.next().ok_or_else(protocol)?;
    if words.next().is_some() || !count.bytes().all(|b| b.is_ascii_digit()) {
        return Err(protocol());
    }
    let n = count.parse::<i64>().map_err(|_| protocol())?;
    if verb == "SELECT" {
        if n != rows as i64 {
            return Err(protocol());
        }
        Ok(-1)
    } else {
        Ok(n)
    }
}

/// Parameter type and optional encoded binding, with an explicit representation for SQL NULL.
struct Param {
    oid: i32,
    value: Option<Bound>,
}

/// A value staged for Bind, including an explicit SQL NULL.
struct Bound {
    bytes: Option<Bytes>,
    _memory: Memory,
}
/// Named server statement with validated metadata and a bounded set of staged parameters.
pub(crate) struct Statement {
    /// Request-local identifier of the statement handle.
    pub id: u64,
    /// Validated SQL verb expected in the server command-completion tag.
    pub verb: &'static str,
    name: String,
    columns: Vec<Column>,
    params: Vec<Param>,
    remaining: usize,
    _parameter: Option<Reservation>,
    _metadata: Memory,
}

impl Statement {
    /// Validate SQL, prepare a named statement and check its parameter and result descriptions.
    pub fn prepare(w: &mut Wire, sql: &str, id: u64, b: &mut Budget<'_>) -> Result<Self> {
        let (verb, count) = template(sql, b)?;
        let parameter = (count != 0)
            .then(|| w.request.reserve(Driver::Postgres, Resource::Parameter))
            .transpose()
            .map_err(admission_error)?;
        let name = format!("s{id}\0");
        {
            let mut memory = w.request.memory(Driver::Postgres);
            memory.grow(sql.len() + 128).map_err(admission_error)?;
            let mut pkt = Bytes::new(buffer(sql.len() + 128)?);
            frame(
                &mut pkt,
                b'P',
                &[name.as_bytes(), sql.as_bytes(), b"\0\0\0"],
                b,
            )?;
            frame(&mut pkt, b'D', &[b"S", name.as_bytes()], b)?;
            frame(&mut pkt, b'S', &[], b)?;
            w.send(&pkt, w.ready, b)?;
        }
        w.empty(b'1', b)?;
        let result = (|| {
            let data = w.expect(b't', b)?;
            let mut r = Reader(&data);
            if r.count(MAX_PARAMS)? != count {
                return Err(binding());
            }
            let mut metadata = w.request.memory(Driver::Postgres);
            metadata.grow(name.capacity()).map_err(admission_error)?;
            metadata
                .grow_items(count, size_of::<Param>())
                .map_err(admission_error)?;
            let mut params = buffer(count)?;
            for _ in 0..count {
                let oid = r.int()?;
                supported(oid)?;
                params.push(Param { oid, value: None });
            }
            r.end()?;
            let (tag, desc) = w.next(b)?;
            let columns = description(tag, &desc, 0, &mut metadata, b)?;
            w.synced(b)?;
            Ok(Self {
                id,
                verb,
                name,
                columns,
                params,
                remaining: MAX_BIND_BYTES,
                _parameter: parameter,
                _metadata: metadata,
            })
        })();
        if result.is_err() {
            // The server created a named statement that the caller did not receive.
            w.ready = 0;
        }
        result
    }

    /// Encode a one-based parameter against the server type OID and charge it to the remaining binding budget.
    pub fn bind(
        &mut self,
        request: &DbRequest,
        pos: i64,
        cell: impl FnOnce(usize, &mut Memory) -> Result<Cell>,
    ) -> Result<()> {
        let p = self
            .params
            .get_mut(usize::try_from(pos).map_err(|_| binding())?.wrapping_sub(1))
            .ok_or_else(binding)?;
        if p.value.is_some() {
            return Err(binding());
        }
        let mut memory = request.memory(Driver::Postgres);
        let cell = cell(self.remaining.min(MAX_VALUE), &mut memory)?;
        let scalar_bytes = match (&cell, p.oid) {
            (Cell::Bool(_), 16) => 1,
            (Cell::Int(_), 21) => 2,
            (Cell::Int(_), 23) | (Cell::Float(_), 700) => 4,
            (Cell::Int(_), 20) | (Cell::Float(_), 701) => 8,
            _ => 0,
        };
        if scalar_bytes > self.remaining {
            return Err(limit());
        }
        memory.grow(scalar_bytes).map_err(admission_error)?;
        let bytes = encode(cell, p.oid)?;
        let n = bytes.as_ref().map_or(0, |v| v.len());
        charge(&mut self.remaining, n)?;
        p.value = Some(Bound {
            bytes,
            _memory: memory,
        });
        Ok(())
    }

    /// Release staged values and restore the full binding byte budget.
    pub fn clear(&mut self) {
        for p in &mut self.params {
            p.value = None;
        }
        self.remaining = MAX_BIND_BYTES;
    }

    /// Bind and describe a binary portal, validate its shape and fully materialize the bounded result.
    pub fn execute(
        &self,
        request: &DbRequest,
        w: &mut Wire,
        query: bool,
        b: &mut Budget<'_>,
    ) -> Result<Rows> {
        if query == self.columns.is_empty() {
            return Err(error("DB_RESULT_SHAPE"));
        }
        let mut rows = Rows::new(request, &self.columns)?;
        {
            let args_size = MAX_BIND_BYTES - self.remaining + 4 * self.params.len() + 2;
            let mut memory = request.memory(Driver::Postgres);
            memory
                .grow(args_size + args_size + 128)
                .map_err(admission_error)?;
            let mut args = Bytes::new(buffer(args_size)?);
            args.extend_from_slice(&(self.params.len() as i16).to_be_bytes());
            for p in &self.params {
                let data = &p.value.as_ref().ok_or_else(binding)?.bytes;
                args.extend_from_slice(&data.as_ref().map_or(-1, |v| v.len() as i32).to_be_bytes());
                if let Some(v) = data {
                    for chunk in v.chunks(4096) {
                        b.check()?;
                        args.extend_from_slice(chunk);
                    }
                }
            }
            let mut pkt = Bytes::new(buffer(args.len() + 128)?);
            let binary = b"\0\x01\0\x01";
            frame(
                &mut pkt,
                b'B',
                &[b"\0", self.name.as_bytes(), binary, &args, binary],
                b,
            )?;
            frame(&mut pkt, b'D', &[b"P\0"], b)?;
            frame(&mut pkt, b'H', &[], b)?;
            w.send_flush(&pkt, b)?;
        }
        w.empty(b'2', b)?;
        {
            let (tag, desc) = w.next(b)?;
            let mut memory = request.memory(Driver::Postgres);
            if description(tag, &desc, 1, &mut memory, b)? != self.columns {
                return Err(protocol());
            }
        }
        w.socket.boundary(b)?;

        let mut pkt = Vec::new();
        frame(
            &mut pkt,
            b'E',
            &[b"\0", &(MAX_ROWS as i32 + 1).to_be_bytes()],
            b,
        )?;
        frame(&mut pkt, b'S', &[], b)?;
        w.send_execute(&pkt, self.verb != "SELECT", b)?;
        loop {
            let (tag, data) = w.next(b)?;
            match tag {
                b'D' => rows.push(&data, b)?,
                b'C' => {
                    rows.affected = command(&data, self.verb, rows.data.rows.len())?;
                    break;
                }
                b's' => return Err(limit()),
                _ => return Err(protocol()),
            }
        }
        w.synced(b)?;
        Ok(rows)
    }

    /// Close the named statement on the server and verify the resulting synchronization point.
    pub fn close(&self, w: &mut Wire, b: &mut Budget<'_>) -> Result<()> {
        let mut pkt = Vec::new();
        frame(&mut pkt, b'C', &[b"S", self.name.as_bytes()], b)?;
        frame(&mut pkt, b'S', &[], b)?;
        w.send(&pkt, w.ready, b)?;
        w.empty(b'3', b)?;
        w.synced(b)
    }
}
