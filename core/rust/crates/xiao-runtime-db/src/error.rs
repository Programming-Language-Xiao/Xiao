//! Database diagnostics carry static classifications, independent of backend messages.

use xiao_runtime::component_support::values::Failure;
use xiao_runtime::{RuntimeError, RuntimeErrorKind, RuntimeResult};

/// Result of a bounded database operation with a classified failure.
pub type Result<T> = std::result::Result<T, Error>;

macro_rules! codes {
    ($($variant:ident => $code:literal;)+) => {
        /// Static error categories shared by database drivers.
        #[derive(Clone, Copy, Debug, Eq, PartialEq)]
        pub enum Error {
            /// First missing intrinsic capability.
            Capability(&'static str),
            $(#[doc = $code] $variant,)+
        }

        impl Error {
            /// Stable identity returned to callers.
            pub const fn code(self) -> &'static str {
                match self {
                    Self::Capability(_) => "X06-RUNTIME-026",
                    $(Self::$variant => $code,)+
                }
            }
        }
    };
}

codes! {
    Invalid => "DB_INVALID_INPUT";
    Unsupported => "DB_UNSUPPORTED";
    Denied => "DB_DENIED";
    ReadOnly => "DB_READ_ONLY";
    Open => "DB_OPEN";
    Sql => "DB_SQL";
    Bind => "DB_BIND";
    Index => "DB_INDEX";
    Type => "DB_TYPE";
    Encoding => "DB_ENCODING";
    State => "DB_STATE";
    Schema => "DB_SCHEMA";
    Constraint => "DB_CONSTRAINT";
    Busy => "DB_BUSY";
    Timeout => "DB_TIMEOUT";
    PoolBusy => "DB_POOL_BUSY";
    PoolTimeout => "DB_POOL_TIMEOUT";
    PoolClosed => "DB_POOL_CLOSED";
    CloseTimeout => "DB_CLOSE_TIMEOUT";
    Interrupted => "DB_INTERRUPTED";
    Limit => "DB_LIMIT";
    Io => "DB_IO";
    Full => "DB_FULL";
    Corrupt => "DB_CORRUPT";
    Internal => "DB_INTERNAL";
    Allocation => "X06-RUNTIME-011";
    Protocol => "DB_PROTOCOL";
    Truncated => "DB_PROTOCOL";
    Range => "DB_RANGE";
    Server => "DB_SERVER";
    Auth => "DB_AUTH";
    AuthUnsupported => "DB_AUTH_UNSUPPORTED";
    Permission => "DB_PERMISSION";
    Deadlock => "DB_DEADLOCK";
    LockTimeout => "DB_LOCK_TIMEOUT";
    Syntax => "DB_SYNTAX";
    NotFound => "DB_NOT_FOUND";
    Disconnected => "DB_DISCONNECTED";
    OutcomeUnknown => "DB_OUTCOME_UNKNOWN";
    Cancelled => "X06-RUNTIME-027";
    Closed => "X06-RUNTIME-025";
    InvalidOption => "DB_INVALID_OPTION";
    Config => "DB_CONFIG";
    Context => "DB_CONTEXT";
    Tls => "DB_TLS";
    ServerTimeout => "DB_SERVER_TIMEOUT";
    TargetDenied => "DB_TARGET_DENIED";
    Connect => "DB_CONNECT";
    AccessDenied => "DB_ACCESS_DENIED";
    WrongType => "DB_WRONGTYPE";
    Redirect => "DB_REDIRECT";
    LimitExceeded => "DB_LIMIT_EXCEEDED";
}

impl From<Error> for RuntimeError {
    /// Map capability and closed-handle failures to runtime diagnostics and retain static codes for database failures.
    fn from(value: Error) -> Self {
        match value {
            Error::Capability(name) => Self::capability_unavailable(name),
            Error::Closed => Self::resource_closed(),
            _ => error(value.code()),
        }
    }
}

impl<C> From<Error> for Failure<C> {
    /// Forward backend errors through the runtime failure channel of an interruptible operation.
    fn from(value: Error) -> Self {
        Self::Runtime(value.into())
    }
}

/// Report a static database diagnostic without backend text.
pub fn error(code: &'static str) -> RuntimeError {
    let kind = match code {
        "DB_BUSY"
        | "DB_POOL_BUSY"
        | "DB_POOL_TIMEOUT"
        | "DB_POOL_CLOSED"
        | "DB_CLOSE_TIMEOUT"
        | "DB_LIMIT"
        | "DB_LIMIT_EXCEEDED"
        | "DB_TIMEOUT"
        | "DB_OPEN"
        | "DB_IO"
        | "DB_FULL"
        | "DB_CONNECT"
        | "DB_CONNECT_FAILED"
        | "DB_IO_FAILED"
        | "DB_CONNECTION_LOST"
        | "DB_SERVER_RESOURCE"
        | "DB_OUTCOME_UNKNOWN"
        | "DB_UNSUPPORTED_PLATFORM"
        | xiao_runtime::ALLOCATION_CODE => RuntimeErrorKind::Resource,
        _ => RuntimeErrorKind::Other,
    };
    let message = match code {
        "DB_INVALID_INPUT" => "Invalid database input",
        "DB_UNSUPPORTED" => "Unsupported database operation",
        "DB_DENIED" => "Database access denied",
        "DB_READ_ONLY" => "Read-only database",
        "DB_OPEN" => "Cannot open database",
        "DB_SQL" => "SQL statement rejected",
        "DB_BIND" => "Invalid or incomplete parameter binding",
        "DB_INDEX" => "Column index out of range",
        "DB_TYPE" => "Unexpected database value type",
        "DB_ENCODING" => "Invalid database text encoding",
        "DB_STATE" => "Invalid database operation state",
        "DB_SCHEMA" => "Database schema changed",
        "DB_CONSTRAINT" => "Database constraint failed",
        "DB_BUSY" => "Database is busy",
        "DB_TIMEOUT" => "Database deadline elapsed",
        "DB_POOL_BUSY" => "Database pool is held by the caller",
        "DB_POOL_TIMEOUT" => "Database pool wait deadline elapsed",
        "DB_POOL_CLOSED" => "Database pool is draining or closed",
        "DB_CLOSE_TIMEOUT" => "Database cleanup deadline elapsed",
        "DB_INTERRUPTED" => "Database operation interrupted",
        "DB_LIMIT" => "Database limit exceeded",
        "DB_IO" => "Database I/O failed",
        "DB_FULL" => "Database storage full",
        "DB_CORRUPT" => "Invalid database file",
        "DB_INTERNAL" => "Database internal error",
        "X06-RUNTIME-011" => "Database allocation failed",
        _ => code,
    };
    RuntimeError::new(kind, code, "runtime.database", message)
}

/// Reject a cost before allocating or copying data.
pub fn charge(remaining: &mut usize, cost: usize) -> RuntimeResult<()> {
    *remaining = remaining.checked_sub(cost).ok_or_else(limit)?;
    Ok(())
}

/// Report that the operation exceeds its fixed limit.
pub fn limit() -> RuntimeError {
    Error::LimitExceeded.into()
}
