//! Shared contracts for the built-in database drivers.
#![forbid(unsafe_code)]

/// Capability checks, deadline admission and process-wide reservations.
mod admission;
/// Stable database error identities, runtime mappings and budget accounting.
mod error;

use xiao_runtime::RuntimeResult;
use zeroize::Zeroize;

/// Shared capability checks, request grants, operation deadlines and resource reservations.
pub use admission::{Budget, DbContext, Permit, Quota, authorize};
/// Shared classified database errors and helpers for accounting against resource limits.
pub use error::{Error, Result, charge, error, limit};

/// Maximum size of a UTF-8 template.
pub const MAX_SQL: usize = 64 * 1024;
/// Number of positional parameters in one template.
pub const MAX_PARAMS: usize = 256;
/// Aggregate payload size of bindings on one statement.
pub const MAX_BIND_BYTES: usize = 1024 * 1024;
/// Maximum size of a single text or binary value.
pub const MAX_VALUE: usize = 256 * 1024;
/// Maximum column count, including duplicate names.
pub const MAX_COLUMNS: usize = 64;
/// Maximum row count before publishing a result.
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
        })
    }

    /// Never overwrite a slot, even one containing NULL.
    pub fn bind(&mut self, position: i64, value: Value) -> RuntimeResult<()> {
        let slot = usize::try_from(position)
            .ok()
            .and_then(|p| p.checked_sub(1))
            .and_then(|p| self.slots.get_mut(p))
            .filter(|slot| slot.is_none())
            .ok_or(Error::Bind)?;
        let total = self.bytes + value.bytes()?;
        if total > MAX_BIND_BYTES {
            return Err(Error::Limit.into());
        }
        self.bytes = total;
        *slot = Some(value);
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
