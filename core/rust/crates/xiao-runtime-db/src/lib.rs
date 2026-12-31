//! Shared contracts for the built-in database drivers.
#![forbid(unsafe_code)]

/// Capability checks, deadline admission and process-wide reservations.
mod admission;
/// Stable database error identities, runtime mappings and budget accounting.
mod error;
/// Shared process and request accounting.
mod host;
/// Checked bounds for input, results and timed stages.
mod limits;
/// Synchronous FIFO admission and lease lifecycle.
mod pool;

use xiao_runtime::RuntimeResult;
use zeroize::Zeroize;

/// Shared capability checks, request grants, operation deadlines and resource reservations.
pub use admission::{Budget, DbContext, Permit, Quota, authorize};
/// Shared classified database errors and helpers for accounting against resource limits.
pub use error::{Error, Result, charge, error, limit};
/// Shared request, connection, handle and private byte accounting.
pub use host::{
    ConnectionPermit, ConnectionPhase, DbHost, DbRequest, Driver, Endpoint, FileIdentity, Memory,
    PROCESS_MEMORY, REQUEST_MEMORY, Reservation, Resource, Target,
};
/// Public input, timing and materialization limits and their checked helpers.
pub use limits::{
    CHECK_BYTES, CHECK_ITEMS, CONNECTION_OPERATIONS, CONNECTION_STATEMENTS,
    CONNECTION_TRANSACTIONS, Checkpoints, MAX_REQUEST_BYTES, RESULT_CELLS, RESULT_COLUMNS,
    RESULT_ROWS, ResultLimits, Stage, TRANSACTION_LIFETIME, Timeout, check_request, write_outcome,
};
/// Named pools, thread-local proxies and exclusive physical leases.
pub use pool::{
    FileMode, Lease, LeaseControl, Pool, PoolConfig, PoolProxy, PoolStatus, PoolTarget,
};

/// Maximum size of a UTF-8 template.
pub const MAX_SQL: usize = 64 * 1024;
/// Number of positional parameters in one template.
pub const MAX_PARAMS: usize = 256;
/// Aggregate payload size of bindings on one statement.
pub const MAX_BIND_BYTES: usize = 1024 * 1024;
/// Maximum size of a single text or binary value.
pub const MAX_VALUE: usize = 256 * 1024;
/// Existing compact row API column limit. New backends can use RESULT_COLUMNS.
pub const MAX_COLUMNS: usize = 64;
/// Existing compact row API row limit. New backends can use RESULT_ROWS.
pub const MAX_ROWS: usize = 1024;
/// Logical result budget including cells and column labels.
pub const MAX_RESULT: usize = 4 * 1024 * 1024;

/// Host-approved network identity and credential ownership for a SQL connection.
/// The driver validates the name, peer and credential using its protocol rules.
pub struct NetworkProfile<Credential> {
    /// TLS name approved by the host.
    pub host: String,
    /// Pinned numeric peer.
    pub peer: std::net::SocketAddr,
    /// Database name.
    pub database: String,
    /// Login identity.
    pub user: String,
    /// Credential or one-shot provider, owned by the profile.
    pub password: Credential,
}

/// SQL identifier or profile alias from a trusted registration.
pub fn valid_identifier(name: &str, max: usize, hyphen: bool) -> bool {
    (1..=max).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || (hyphen && b == b'-'))
}

#[cfg(test)]
/// Boundary vectors for the common result, input and deadline helpers.
mod tests {
    use super::*;

    #[test]
    /// Check row shape and the inclusive public row limit before publication.
    fn public_limits_are_checked_before_result_publication() {
        let mut result = ResultLimits::new(2, MAX_RESULT).unwrap();
        result.metadata(4, 4).unwrap();
        result.row(2, 4).unwrap();
        result.cell(8, 1).unwrap();
        result.cell(0, 1).unwrap();
        assert_eq!(result.row(1, 0).unwrap_err().code(), "DB_SCHEMA");
        let mut cells = ResultLimits::new(1, MAX_RESULT).unwrap();
        for _ in 0..RESULT_ROWS {
            cells.row(1, 1).unwrap();
        }
        assert_eq!(cells.row(1, 1).unwrap_err().code(), "DB_LIMIT");

        assert!(ResultLimits::new(RESULT_COLUMNS - 1, MAX_RESULT).is_ok());
        assert!(ResultLimits::new(RESULT_COLUMNS, MAX_RESULT).is_ok());
        assert_eq!(
            ResultLimits::new(RESULT_COLUMNS + 1, MAX_RESULT).err(),
            Some(Error::Limit)
        );
        let mut cells = ResultLimits::new(100, MAX_RESULT).unwrap();
        for _ in 0..(RESULT_CELLS / 100) {
            cells.row(100, 0).unwrap();
        }
        assert_eq!(cells.row(100, 0), Err(Error::Limit));
        let mut bytes = ResultLimits::new(1, MAX_VALUE + 1).unwrap();
        bytes.row(1, 1).unwrap();
        assert_eq!(bytes.cell(MAX_VALUE + 1, 0), Err(Error::Limit));
        bytes.cell(MAX_VALUE, 0).unwrap();
        assert_eq!(bytes.metadata(1, 0), Err(Error::Limit));
    }

    #[test]
    /// Check encoded binding size, item count, and wire overhead independently.
    fn request_checks_all_input_dimensions() {
        assert_eq!(check_request(&[0; MAX_PARAMS], MAX_REQUEST_BYTES), Ok(()));
        assert_eq!(check_request(&[0; MAX_PARAMS + 1], 0), Err(Error::Limit));
        assert_eq!(
            check_request(&[MAX_VALUE; 4], MAX_REQUEST_BYTES + 1),
            Err(Error::Limit)
        );
        assert_eq!(check_request(&[MAX_VALUE; 4], MAX_BIND_BYTES), Ok(()));
        assert_eq!(
            check_request(&[MAX_VALUE; 5], MAX_BIND_BYTES),
            Err(Error::Limit)
        );
        assert_eq!(
            check_request(&[MAX_VALUE + 1], MAX_BIND_BYTES),
            Err(Error::Limit)
        );
    }

    #[test]
    /// Verify deadline clamping and distinguish known failures from unconfirmed writes.
    fn timeout_and_write_outcome_keep_driver_caps_strict() {
        assert_eq!(
            Timeout::Connect.duration(None, None).unwrap().as_millis(),
            3000
        );
        assert!(Timeout::Operation.duration(Some(30_001), None).is_err());
        assert!(
            Timeout::PoolWait
                .duration(Some(30_000), Some(10_000))
                .is_err()
        );
        assert_eq!(write_outcome(true, false, Error::Io), Error::OutcomeUnknown);
        assert_eq!(write_outcome(true, true, Error::Io), Error::Io);
    }
}

/// Owned scalar data. Deliberately does not implement Debug or Display.
#[derive(PartialEq)]
pub enum Value {
    /// Explicit SQL NULL (distinct from an unbound slot).
    Null,
    /// Signed 64-bit integer.
    Int(i64),
    /// Unsigned 64-bit integer.
    UInt(u64),
    /// Explicit boolean.
    Bool(bool),
    /// Finite binary64.
    Float(f64),
    /// UTF-8 text.
    Text(String),
    /// Opaque binary data.
    Bytes(Vec<u8>),
}

impl Value {
    /// Actual storage class; integer 0/1 is not inferred to be bool.
    pub fn kind(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Int(_) | Self::UInt(_) => "int",
            Self::Bool(_) => "bool",
            Self::Float(_) => "float",
            Self::Text(_) => "text",
            Self::Bytes(_) => "bytes",
        }
    }

    /// Validates the scalar before charging it to a statement or result.
    pub fn bytes(&self) -> RuntimeResult<usize> {
        let size = match self {
            Self::Text(s) if s.contains('\0') => return Err(Error::Encoding.into()),
            Self::Float(v) if !v.is_finite() => return Err(Error::Type.into()),
            Self::Null => 0,
            Self::Int(_) | Self::UInt(_) | Self::Float(_) => 8,
            Self::Bool(_) => 1,
            Self::Text(s) => s.len(),
            Self::Bytes(b) => b.len(),
        };
        if size > MAX_VALUE {
            return Err(Error::Limit.into());
        }
        Ok(size)
    }
}

impl Drop for Value {
    /// Zeroize the contents of owned text, byte buffers and scalar values on release.
    fn drop(&mut self) {
        match self {
            Self::Text(v) => v.zeroize(),
            Self::Bytes(v) => v.zeroize(),
            Self::Int(v) => v.zeroize(),
            Self::UInt(v) => v.zeroize(),
            Self::Float(v) => v.zeroize(),
            Self::Bool(v) => v.zeroize(),
            Self::Null => (),
        }
    }
}

/// Fully materialized cells and ordinal column metadata, including duplicate labels.
pub struct RowSet<C> {
    /// Column metadata in result order.
    pub columns: Vec<C>,
    /// Owned rows, independent of the live session.
    pub rows: Vec<Vec<Value>>,
}

/// Cursor for snapshots whose public interface uses step and current row access.
#[derive(Default)]
pub struct RowCursor(usize);

impl RowCursor {
    /// Moves to the next row, staying at the end after exhaustion.
    pub fn step(&mut self, len: usize) -> bool {
        self.0 = (self.0 + 1).min(len + 1);
        self.0 <= len
    }

    /// Borrows the current row, if positioned on one.
    pub fn current<'a, T>(&self, rows: &'a [T]) -> Option<&'a T> {
        self.0.checked_sub(1).and_then(|index| rows.get(index))
    }
}

/// Single-use, one-based parameter slots, reset together on execution.
pub struct Bindings {
    slots: Vec<Option<Value>>,
    bytes: usize,
    _memory: Option<Memory>,
}

impl Bindings {
    /// Allocate only after checking the backend's parameter count.
    pub fn new(count: usize) -> RuntimeResult<Self> {
        if count > MAX_PARAMS {
            return Err(Error::Limit.into());
        }
        Ok(Self {
            slots: (0..count).map(|_| None).collect(),
            bytes: 0,
            _memory: None,
        })
    }

    /// Allocate the statement's slots only after reserving controlled DB memory.
    pub fn accounted(count: usize, mut memory: Memory) -> RuntimeResult<Self> {
        if count > MAX_PARAMS {
            return Err(Error::Limit.into());
        }
        let mut slots = Vec::new();
        memory.reserve_vec(&mut slots, count)?;
        slots.resize_with(count, || None);
        Ok(Self {
            slots,
            bytes: 0,
            _memory: Some(memory),
        })
    }

    /// Check a binding's slot and encoded size before copying the value.
    pub fn check_slot(&self, position: i64, bytes: usize) -> RuntimeResult<()> {
        if usize::try_from(position)
            .ok()
            .and_then(|p| p.checked_sub(1))
            .and_then(|p| self.slots.get(p))
            .is_none_or(Option::is_some)
        {
            return Err(Error::Bind.into());
        }
        if bytes > MAX_VALUE
            || self
                .bytes
                .checked_add(bytes)
                .is_none_or(|total| total > MAX_BIND_BYTES)
        {
            return Err(Error::Limit.into());
        }
        Ok(())
    }

    /// Never overwrite a slot, even one containing NULL.
    pub fn bind(&mut self, position: i64, value: Value) -> RuntimeResult<()> {
        self.check_slot(position, 0)?;
        let bytes = value.bytes()?;
        self.check_slot(position, bytes)?;
        self.bytes += bytes;
        self.slots[position as usize - 1] = Some(value);
        Ok(())
    }

    /// Move all values out, including on missing-parameter failure.
    pub fn take(&mut self) -> RuntimeResult<Vec<Value>> {
        self.bytes = 0;
        let slots = self.slots.iter_mut().map(Option::take).collect::<Vec<_>>();
        slots
            .into_iter()
            .collect::<Option<Vec<_>>>()
            .ok_or_else(|| Error::Bind.into())
    }

    /// Move the staged bindings into an execution scope that owns their byte reservation.
    pub fn take_accounted(&mut self, mut memory: Memory) -> RuntimeResult<BoundValues> {
        let mut values = Vec::new();
        if self.slots.iter().any(Option::is_none) {
            self.clear();
            return Err(Error::Bind.into());
        }
        if let Err(error) = memory.reserve_vec(&mut values, self.slots.len()) {
            self.clear();
            return Err(error.into());
        }
        values.extend(self.slots.iter_mut().filter_map(Option::take));
        self.bytes = 0;
        Ok(BoundValues {
            values,
            _memory: memory,
        })
    }

    /// Clear staged inputs after any execution attempt that cannot proceed.
    pub fn clear(&mut self) {
        self.bytes = 0;
        self.slots.fill_with(|| None);
    }
}

/// Ordered bound values and their private execution buffer.
pub struct BoundValues {
    values: Vec<Value>,
    _memory: Memory,
}

impl AsRef<[Value]> for BoundValues {
    /// Borrow the ordered values while their private allocation stays charged.
    fn as_ref(&self) -> &[Value] {
        &self.values
    }
}

/// A result is either an update count or a fully detached, bounded snapshot.
pub enum Output {
    /// Directly changed rows, zero for DDL.
    Affected(i64),
    /// Immutable cells and a local cursor.
    Query(Rows),
}

/// Indexed by position so equal column names never overwrite one another.
pub struct Rows {
    data: RowSet<String>,
    bytes: usize,
    cursor: RowCursor,
}

impl Rows {
    /// Keep metadata even for empty results.
    pub fn new(names: Vec<String>) -> RuntimeResult<Self> {
        if names.is_empty() || names.len() > MAX_COLUMNS {
            return Err(Error::Limit.into());
        }
        let mut bytes = 0;
        for name in &names {
            if name.len() > MAX_VALUE || bytes + name.len() > MAX_RESULT {
                return Err(Error::Limit.into());
            }
            bytes += name.len();
        }
        Ok(Self {
            data: RowSet {
                columns: names,
                rows: Vec::new(),
            },
            bytes,
            cursor: RowCursor::default(),
        })
    }

    /// Reject an over-budget row before any of it becomes visible.
    pub fn push(&mut self, row: Vec<Value>) -> RuntimeResult<()> {
        if row.len() != self.data.columns.len() {
            return Err(Error::Schema.into());
        }
        if self.data.rows.len() >= MAX_ROWS {
            return Err(Error::Limit.into());
        }
        let mut total = self.bytes + row.len() * size_of::<Value>();
        for v in &row {
            total += v.bytes()?;
            if total > MAX_RESULT {
                return Err(Error::Limit.into());
            }
        }
        self.bytes = total;
        self.data.rows.push(row);
        Ok(())
    }

    /// Reserve another row header before materialization, charging simultaneous buffers on growth.
    pub fn reserve_row(&mut self, memory: &mut Memory) -> RuntimeResult<()> {
        let rows = &mut self.data.rows;
        if rows.len() == MAX_ROWS {
            return Err(Error::Limit.into());
        }
        if rows.len() == rows.capacity() {
            let capacity = (rows.len() * 2).clamp(1, MAX_ROWS);
            memory.reserve_vec(rows, capacity)?;
        }
        Ok(())
    }

    /// Remaining logical budget, for checking before copying borrowed values.
    pub fn remaining(&self) -> usize {
        MAX_RESULT - self.bytes
    }

    /// Number of materialized rows, for checking before copying the next row.
    pub fn row_count(&self) -> usize {
        self.data.rows.len()
    }

    /// Advance once, staying past the end on subsequent calls.
    pub fn step(&mut self) -> bool {
        self.cursor.step(self.data.rows.len())
    }

    /// Number of columns, independent of cursor position.
    pub fn column_count(&self) -> usize {
        self.data.columns.len()
    }

    /// Fetch a label by zero-based index.
    pub fn name(&self, index: i64) -> RuntimeResult<&str> {
        self.data
            .columns
            .get(index as usize)
            .map(String::as_str)
            .ok_or_else(|| Error::Index.into())
    }

    /// Access a cell only while positioned on a valid row.
    pub fn cell(&self, index: i64) -> RuntimeResult<&Value> {
        let row = self.cursor.current(&self.data.rows).ok_or(Error::State)?;
        row.get(index as usize).ok_or_else(|| Error::Index.into())
    }
}
