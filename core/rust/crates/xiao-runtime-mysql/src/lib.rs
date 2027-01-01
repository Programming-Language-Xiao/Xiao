//! Synchronous, explicitly authorized MySQL Classic Protocol subset.
/// Shared database authorization context, classified errors, operation results and owned scalar values.
pub use xiao_runtime_db::{DbContext, DbHost, DbRequest, Error, Result, Value};

/// Absolute operation deadline for the host's pinned-peer connector.
pub type Budget<'a> = xiao_runtime_db::Budget<'a, Error>;

/// Detached row set with MySQL column metadata kept in ordinal order.
type Rows = xiao_runtime_db::RowSet<Column>;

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

/// Native ABI entry points and owned result publication.
mod abi;
/// Server greeting validation and TLS-backed login.
mod auth;
/// Packet fields, result decoding and prepared parameter encoding.
mod codec;
/// Request-scoped runtime resource ownership and dispatch.
mod context;
/// Request-scoped MySQL context shared by VM and native intrinsic callers.
pub use context::MysqlContext;
/// Rust host adapters for named MySQL pools and same-request attachments.
mod pool;
/// Thread-local handles for named pool creators and same-request attachments.
pub use pool::{MysqlPool, MysqlPoolProxy};
/// Host profile validation and request-thread credential handoff.
mod profile;
/// Connection, transaction and prepared-statement lifetimes.
mod session;
/// Validation of the supported SQL grammar before preparing commands.
mod sql;
/// Pinned-peer transport, TLS and packet sequencing.
mod wire;
/// Trusted peer profiles and the calling-thread scope that supplies one to a connection.
pub use profile::{Profile, with_profile};
#[cfg(any(test, feature = "mysql-evidence"))]
#[doc(hidden)]
/// Loopback MySQL and TLS fixtures used by unit tests and driver evidence builds.
pub mod fixture;
#[cfg(test)]
/// Checks for request authorization, session lifecycle, protocol handling and ABI slots.
mod tests;
