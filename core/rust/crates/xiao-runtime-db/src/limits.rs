//! Frozen public input, time and result bounds.

use std::time::Duration;

use crate::{Error, MAX_BIND_BYTES, MAX_PARAMS, MAX_RESULT, MAX_VALUE, Result};

/// Maximum encoded outbound operation, including protocol overhead.
pub const MAX_REQUEST_BYTES: usize = 2 * 1024 * 1024;
/// Maximum number of rows in a single materialized result.
pub const RESULT_ROWS: usize = 10_000;
/// Maximum number of columns, including duplicates.
pub const RESULT_COLUMNS: usize = 128;
/// Maximum number of materialized cells per result.
pub const RESULT_CELLS: usize = 100_000;
/// Check a byte-processing loop at least this often.
pub const CHECK_BYTES: usize = 4096;
/// Check a collection-processing loop at least this often.
pub const CHECK_ITEMS: usize = 1024;
/// Common upper bound for an independent transaction.
pub const TRANSACTION_LIFETIME: Duration = Duration::from_secs(30);
/// Maximum simultaneous operations on one physical connection.
pub const CONNECTION_OPERATIONS: usize = 1;
/// Maximum named statements on one physical connection.
pub const CONNECTION_STATEMENTS: usize = 16;
/// Maximum transactions on one physical connection.
pub const CONNECTION_TRANSACTIONS: usize = 1;

/// Validated call timeouts. A driver may lower the allowed maximum for its phase.
#[derive(Clone, Copy)]
pub enum Timeout {
    /// Physical connection setup.
    Connect,
    /// Total pool acquire including its queue and any physical open.
    PoolWait,
    /// SQL, a command or a transaction operation.
    Operation,
    /// Connection health check.
    Ping,
    /// Return, close or drain.
    Cleanup,
}

impl Timeout {
    /// Default and upper bound in milliseconds, both inclusive. The minimum is one millisecond.
    pub const fn bounds(self) -> (i64, i64) {
        match self {
            Self::Connect => (3000, 10_000),
            Self::PoolWait => (1000, 10_000),
            Self::Operation => (5000, 30_000),
            Self::Ping => (2000, 2000),
            Self::Cleanup => (500, 2000),
        }
    }

    /// Resolve the default or explicit value against the public range and an optional tighter driver cap.
    pub fn duration(self, requested: Option<i64>, driver_max_ms: Option<i64>) -> Result<Duration> {
        let (default, max) = self.bounds();
        let max = max.min(driver_max_ms.unwrap_or(max));
        let value = requested.unwrap_or(default.min(max));
        if !(1..=max).contains(&value) {
            return Err(Error::Invalid);
        }
        Ok(Duration::from_millis(value as u64))
    }
}

/// Individual blocking phase ceilings, independent of the absolute operation deadline.
#[derive(Clone, Copy)]
pub enum Stage {
    /// Name resolution.
    Dns,
    /// TCP setup, across all attempts combined.
    Tcp,
    /// TLS handshake.
    Tls,
    /// Database startup and authentication.
    Startup,
    /// Continuous time without progress.
    NoProgress,
}

impl Stage {
    /// Public cap for this phase.
    pub const fn cap(self) -> Duration {
        Duration::from_millis(match self {
            Self::Dns | Self::NoProgress => 2000,
            Self::Tcp => 3000,
            Self::Tls | Self::Startup => 5000,
        })
    }
}

/// Check the public binding count, individual encoded values, aggregate and outbound size before allocating.
pub fn check_request(sizes: &[usize], outbound: usize) -> Result<()> {
    if sizes.len() > MAX_PARAMS || outbound > MAX_REQUEST_BYTES {
        return Err(Error::Limit);
    }
    let mut remaining = MAX_BIND_BYTES;
    for &size in sizes {
        if size > MAX_VALUE {
            return Err(Error::Limit);
        }
        remaining = remaining.checked_sub(size).ok_or(Error::Limit)?;
    }
    Ok(())
}

/// Counts work across chunks. A caller checks before work and splits an individual chunk at the caps.
#[derive(Default)]
pub struct Checkpoints {
    bytes: usize,
    items: usize,
}

impl Checkpoints {
    /// Run the supplied checkpoint when either accumulated threshold is reached.
    pub fn advance<E>(
        &mut self,
        bytes: usize,
        items: usize,
        check: impl FnOnce() -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        self.bytes = self.bytes.saturating_add(bytes);
        self.items = self.items.saturating_add(items);
        if self.bytes >= CHECK_BYTES || self.items >= CHECK_ITEMS {
            *self = Self::default();
            check()?;
        }
        Ok(())
    }
}

/// Logical result dimensions and total encoded/materialized cost prior to allocation.
/// Callers determine the cost of row storage separately for the private memory ledger.
pub struct ResultLimits {
    column_count: usize,
    rows: usize,
    cells: usize,
    bytes: usize,
    max_bytes: usize,
}

impl ResultLimits {
    /// Validate the declared column count and clamp any narrower driver byte allowance.
    pub fn new(columns: usize, max_bytes: usize) -> Result<Self> {
        if columns > RESULT_COLUMNS {
            return Err(Error::Limit);
        }
        Ok(Self {
            column_count: columns,
            rows: 0,
            cells: 0,
            bytes: 0,
            max_bytes: max_bytes.min(MAX_RESULT),
        })
    }

    /// Count metadata before copying it.
    pub fn metadata(&mut self, payload: usize, overhead: usize) -> Result<()> {
        if payload > MAX_VALUE {
            return Err(Error::Limit);
        }
        self.bytes = self.within_bytes(payload.checked_add(overhead).ok_or(Error::Limit)?)?;
        Ok(())
    }

    /// Validate a row shape and reserve its logical dimensions and base overhead.
    pub fn row(&mut self, cells: usize, overhead: usize) -> Result<()> {
        if cells != self.column_count {
            return Err(Error::Schema);
        }
        let rows = self
            .rows
            .checked_add(1)
            .filter(|&n| n <= RESULT_ROWS)
            .ok_or(Error::Limit)?;
        let cells = self
            .cells
            .checked_add(cells)
            .filter(|&n| n <= RESULT_CELLS)
            .ok_or(Error::Limit)?;
        let bytes = self.within_bytes(overhead)?;
        self.rows = rows;
        self.cells = cells;
        self.bytes = bytes;
        Ok(())
    }

    /// Count a cell payload and its framing before copying it. Call once per field in the admitted row.
    pub fn cell(&mut self, payload: usize, overhead: usize) -> Result<()> {
        self.metadata(payload, overhead)
    }

    /// Compute the next logical result size without changing the current charge.
    fn within_bytes(&self, added: usize) -> Result<usize> {
        self.bytes
            .checked_add(added)
            .filter(|&n| n <= self.max_bytes)
            .ok_or(Error::Limit)
    }
}

/// Classify lost confirmation after a write could have executed.
/// Callers discard the session whenever a dispatched write has no terminal acknowledgement.
pub fn write_outcome(dispatched: bool, confirmed: bool, failure: Error) -> Error {
    if dispatched && !confirmed {
        Error::OutcomeUnknown
    } else {
        failure
    }
}
