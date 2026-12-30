//! Synchronous, explicitly authorized MySQL Classic Protocol subset.
pub use xiao_runtime_db::{DbContext, Error, Result, Value};

/// Absolute operation deadline for the host's pinned-peer connector.
pub type Budget<'a> = xiao_runtime_db::Budget<'a, Error>;

type Rows = xiao_runtime_db::RowSet<Column>;

fn timed_budget<'a>(
    ms: i64,
    max: i64,
    check: &'a mut dyn FnMut() -> Result<()>,
) -> Result<Budget<'a>> {
    check()?;
    let mut budget = Budget::new(check);
    budget.start(ms, max, Error::InvalidOption)?;
    Ok(budget)
}

/// Result metadata in ordinal order, retaining duplicate names.
#[derive(PartialEq)]
pub struct Column {
    /// UTF-8 label.
    pub name: String,
    /// Backend field code.
    pub kind: u8,
    /// Backend flags.
    pub flags: u16,
    /// Backend collation id.
    pub charset: u16,
}

/// Successful write response, excluding free-form OK info.
#[derive(PartialEq, Eq)]
pub struct Stats {
    /// Changed rows, not matched rows.
    pub rows_affected: u64,
    /// Server insert id, zero when absent.
    pub insert_id: u64,
    /// Warning count only; messages are never fetched.
    pub warning_count: u16,
}

mod abi;
mod auth;
mod codec;
mod context;
pub use context::MysqlContext;
mod profile;
mod session;
mod sql;
mod wire;
pub use profile::{Profile, with_profile};
#[cfg(any(test, feature = "mysql-evidence"))]
#[doc(hidden)]
pub mod fixture;
#[cfg(test)]
mod tests;
