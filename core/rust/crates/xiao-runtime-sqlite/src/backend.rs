//! The only boundary that sees SQLite messages, borrowed statements or database paths.

use std::time::{Duration, Instant};

use rusqlite::config::DbConfig::*;
use rusqlite::ffi;
use rusqlite::hooks::{AuthAction, AuthContext, Authorization};
use rusqlite::limits::Limit::*;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, ErrorCode, OpenFlags, PrepFlags, Statement};
use xiao_runtime::{RuntimeCancellation, RuntimeError, RuntimeResult};
use xiao_runtime_db::{
    Error, MAX_COLUMNS, MAX_PARAMS, MAX_ROWS, MAX_SQL, MAX_VALUE, Output, Rows, Value,
};

/// Disable virtual tables for caller-supplied SQL preparation.
const USER_PREPARE_FLAGS: PrepFlags = PrepFlags::SQLITE_PREPARE_NO_VTAB;

/// Convert extended SQLite failures to static database diagnostics.
fn classify(error: rusqlite::Error) -> RuntimeError {
    use ErrorCode::*;
    match error.sqlite_error_code() {
        Some(DatabaseBusy | DatabaseLocked) => Error::Busy,
        Some(ReadOnly) => Error::ReadOnly,
        Some(CannotOpen) => Error::Open,
        Some(ConstraintViolation) => Error::Constraint,
        Some(SchemaChanged) => Error::Schema,
        Some(PermissionDenied) => Error::Denied,
        Some(AuthorizationForStatementDenied) => Error::Unsupported,
        Some(DatabaseCorrupt | NotADatabase) => Error::Corrupt,
        Some(SystemIoFailure | FileLockingProtocolFailed) => Error::Io,
        Some(DiskFull) => Error::Full,
        Some(TooBig) => Error::Limit,
        Some(OutOfMemory) => Error::Allocation,
        Some(TypeMismatch) => Error::Type,
        Some(ParameterOutOfRange) => Error::Bind,
        Some(OperationInterrupted | OperationAborted) => Error::Interrupted,
        Some(InternalMalfunction | ApiMisuse) => Error::Internal,
        _ if matches!(error, rusqlite::Error::MultipleStatement) => Error::Unsupported,
        _ => Error::Sql,
    }
    .into()
}

#[derive(Clone)]
/// Deadline and cancellation state shared by SQLite waits and the progress hook.
pub(super) struct Budget {
    /// Absolute cutoff for the operation, including time spent waiting on locks.
    pub deadline: Instant,
    /// Optional runtime cancellation token consulted by budget checks.
    pub cancel: Option<RuntimeCancellation>,
}

impl Budget {
    /// Check cancellation before comparing the current time with the deadline.
    pub fn check(&self) -> RuntimeResult<()> {
        if self
            .cancel
            .as_ref()
            .is_some_and(RuntimeCancellation::is_cancelled)
        {
            return Err(Error::Interrupted.into());
        }
        if Instant::now() >= self.deadline {
            return Err(Error::Timeout.into());
        }
        Ok(())
    }
}

/// Use SQLite to isolate a single executable statement and require a whitespace-only tail.
fn single_statement<'sql>(conn: &Connection, sql: &'sql str) -> RuntimeResult<&'sql str> {
    let start = sql.as_ptr().cast();
    let mut statement = std::ptr::null_mut();
    let mut tail = std::ptr::null();
    // SAFETY: SQL is validated and bounded by the caller. SQLite reads its
    // supplied byte range and writes two live output pointers. We finalize
    // the unstepped statement before returning and retain no SQLite pointers.
    unsafe {
        let rc = ffi::sqlite3_prepare_v3(
            conn.handle(),
            start,
            sql.len() as i32,
            USER_PREPARE_FLAGS.bits(),
            &raw mut statement,
            &raw mut tail,
        );
        if rc != ffi::SQLITE_OK {
            return Err(classify(rusqlite::Error::SqliteFailure(
                ffi::Error::new(rc),
                None,
            )));
        }
        if statement.is_null() {
            return Err(Error::Invalid.into());
        }
        let rc = ffi::sqlite3_finalize(statement);
        if rc != ffi::SQLITE_OK {
            return Err(classify(rusqlite::Error::SqliteFailure(
                ffi::Error::new(rc),
                None,
            )));
        }
    }
    let (prefix, suffix) = tail
        .addr()
        .checked_sub(start.addr())
        .and_then(|offset| sql.split_at_checked(offset))
        .ok_or(Error::Internal)?;
    if !suffix.bytes().all(|b| b.is_ascii_whitespace()) {
        return Err(Error::Unsupported.into());
    }
    Ok(prefix)
}

/// Private SQLite connection with the requested read-only policy applied to caller SQL.
pub(super) struct Database {
    conn: Connection,
    readonly: bool,
}

// Use SQLite's own open descriptor: closing a second descriptor on Unix may
// release another connection's process-wide locks. Do this before reading the schema.
/// Accept an empty file or a rollback-journal SQLite header using the active VFS descriptor.
fn check_header(conn: &Connection) -> RuntimeResult<()> {
    let mut file = std::ptr::null_mut::<ffi::sqlite3_file>();
    let mut header = [0u8; 20];
    // SAFETY: the private, idle connection owns the default VFS file and its
    // method table for this whole call. No pointer escapes or is closed here.
    unsafe {
        let rc = ffi::sqlite3_file_control(
            conn.handle(),
            c"main".as_ptr(),
            ffi::SQLITE_FCNTL_FILE_POINTER,
            (&raw mut file).cast(),
        );
        if rc != ffi::SQLITE_OK || file.is_null() {
            return Err(Error::Open.into());
        }
        let io = (*file).pMethods.as_ref().ok_or(Error::Open)?;
        let mut size = 0;
        if io.xFileSize.ok_or(Error::Open)?(file, &mut size) != ffi::SQLITE_OK {
            return Err(Error::Io.into());
        }
        if size == 0 {
            return Ok(());
        }
        if io.xRead.ok_or(Error::Open)?(file, header.as_mut_ptr().cast(), header.len() as i32, 0)
            != ffi::SQLITE_OK
        {
            return Err(Error::Io.into());
        }
    }
    if &header[..16] != b"SQLite format 3\0" {
        return Err(Error::Corrupt.into());
    }
    if header[18..] != [1, 1] {
        return Err(Error::Unsupported.into());
    }
    Ok(())
}

impl Database {
    /// Open a private in-memory or preflighted file database and configure defensive limits before use.
    pub fn open(path: &str, mode: &str, budget: &Budget) -> RuntimeResult<Self> {
        let readonly = mode == "ro";
        let flags = OpenFlags::SQLITE_OPEN_PRIVATE_CACHE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
        let conn = if path == ":memory:" {
            if !matches!(mode, "memory" | "create" | "rwc") {
                return Err(Error::Invalid.into());
            }
            Connection::open_in_memory_with_flags(
                flags | OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_CREATE,
            )
        } else {
            if !matches!(mode, "ro" | "rw" | "create" | "rwc") {
                return Err(Error::Invalid.into());
            }
            let file = super::path::file(path, matches!(mode, "create" | "rwc"), readonly)?;
            budget.check()?;
            let access = if readonly {
                OpenFlags::SQLITE_OPEN_READ_ONLY
            } else {
                OpenFlags::SQLITE_OPEN_READ_WRITE
            };
            Connection::open_with_flags(file, flags | access | OpenFlags::SQLITE_OPEN_NOFOLLOW)
        }
        .map_err(classify)?;
        if path != ":memory:" {
            check_header(&conn)?;
        }
        if conn.is_readonly("main").map_err(classify)? != readonly {
            return Err(Error::ReadOnly.into());
        }
        for (setting, value) in [
            (SQLITE_DBCONFIG_DEFENSIVE, true),
            (SQLITE_DBCONFIG_ENABLE_FKEY, true),
            (SQLITE_DBCONFIG_TRUSTED_SCHEMA, false),
            (SQLITE_DBCONFIG_ENABLE_TRIGGER, false),
            (SQLITE_DBCONFIG_ENABLE_VIEW, false),
            (SQLITE_DBCONFIG_ENABLE_COMMENTS, false),
            (SQLITE_DBCONFIG_ENABLE_ATTACH_CREATE, false),
            (SQLITE_DBCONFIG_ENABLE_ATTACH_WRITE, false),
            (SQLITE_DBCONFIG_DQS_DML, false),
            (SQLITE_DBCONFIG_DQS_DDL, false),
        ] {
            if conn.set_db_config(setting, value).map_err(classify)? != value {
                return Err(Error::Unsupported.into());
            }
        }
        for (setting, value) in [
            (SQLITE_LIMIT_ATTACHED, 0),
            (SQLITE_LIMIT_WORKER_THREADS, 0),
            (SQLITE_LIMIT_COLUMN, MAX_COLUMNS as i32),
            (SQLITE_LIMIT_SQL_LENGTH, MAX_SQL as i32),
            (SQLITE_LIMIT_VARIABLE_NUMBER, MAX_PARAMS as i32),
            (SQLITE_LIMIT_EXPR_DEPTH, 32),
            (SQLITE_LIMIT_LENGTH, 2 * 1024 * 1024),
            (SQLITE_LIMIT_COMPOUND_SELECT, 16),
            (SQLITE_LIMIT_VDBE_OP, 100_000),
            (SQLITE_LIMIT_LIKE_PATTERN_LENGTH, 4096),
        ] {
            conn.set_limit(setting, value).map_err(classify)?;
        }
        let db = Self { conn, readonly };
        db.start(budget)?;
        db.internal("PRAGMA temp_store=MEMORY; PRAGMA mmap_size=0; PRAGMA cache_size=-2048;")?;
        if readonly {
            db.internal("PRAGMA query_only=ON")?;
        }
        if path == ":memory:" {
            db.internal("PRAGMA max_page_count=4096")?;
        }
        db.ping()?;
        Ok(db)
    }

    /// Check the operation budget, cap lock waits and install its cancellation and deadline hook.
    pub fn start(&self, budget: &Budget) -> RuntimeResult<()> {
        budget.check()?;
        let left = budget.deadline.saturating_duration_since(Instant::now());
        self.conn
            .busy_timeout(left.min(Duration::from_millis(250)))
            .map_err(classify)?;
        let budget = budget.clone();
        self.conn
            .progress_handler(1000, Some(move || budget.check().is_err()))
            .map_err(classify)
    }

    /// Probe the main schema with a driver-owned read to verify the database is usable.
    pub fn ping(&self) -> RuntimeResult<()> {
        self.conn
            .query_row("SELECT count(*) FROM main.sqlite_schema", [], |_| Ok(()))
            .map_err(classify)
    }

    /// Report whether SQLite is currently outside an explicit transaction.
    pub fn is_autocommit(&self) -> bool {
        self.conn.is_autocommit()
    }

    /// Run fixed driver-owned commands for connection setup or transaction management.
    pub fn internal(&self, sql: &'static str) -> RuntimeResult<()> {
        self.conn.execute_batch(sql).map_err(classify)
    }

    /// Roll back any open transaction, bypassing the progress hook for cleanup.
    pub fn rollback(&self) -> RuntimeResult<()> {
        if !self.is_autocommit() {
            self.undo("ROLLBACK")?;
        }
        Ok(())
    }

    /// Disable the operation progress hook so expired operations can still roll back.
    fn undo(&self, sql: &'static str) -> RuntimeResult<()> {
        self.conn
            .progress_handler(0, None::<fn() -> bool>)
            .map_err(classify)?;
        self.internal(sql)
    }

    // The callback remains installed through step, including SQLite's automatic reprepare.
    // Only driver-owned commands run outside this scope.
    /// Prepare a single permitted statement with positional parameters and enforce authorization through the callback.
    pub fn user<T>(
        &self,
        sql: &str,
        run: impl FnOnce(&mut Statement<'_>, bool) -> RuntimeResult<T>,
    ) -> RuntimeResult<T> {
        if sql.is_empty() || sql.contains('\0') {
            return Err(Error::Invalid.into());
        }
        if sql.len() > MAX_SQL {
            return Err(Error::Limit.into());
        }
        let keyword = sql
            .trim_start()
            .split(|c: char| !c.is_ascii_alphabetic())
            .next()
            .unwrap_or("");
        let ddl = keyword.eq_ignore_ascii_case("create");
        let query = keyword.eq_ignore_ascii_case("select");
        if !ddl
            && !query
            && !["insert", "update", "delete"]
                .iter()
                .any(|word| keyword.eq_ignore_ascii_case(word))
        {
            return Err(Error::Unsupported.into());
        }
        if self.readonly && !query {
            return Err(Error::ReadOnly.into());
        }
        self.conn
            .authorizer(Some(move |ctx: AuthContext<'_>| authorize(ctx, ddl)))
            .map_err(classify)?;
        let result = (|| {
            // The wrapper would prepare a nonempty tail with different flags.
            let sql = single_statement(&self.conn, sql)?;
            let mut stmt = self
                .conn
                .prepare_with_flags(sql, USER_PREPARE_FLAGS)
                .map_err(classify)?;
            if stmt.is_explain() != 0
                || query != (stmt.column_count() != 0)
                || (query && !stmt.readonly())
            {
                return Err(Error::Unsupported.into());
            }
            if (1..=stmt.parameter_count()).any(|i| stmt.parameter_name(i).is_some()) {
                return Err(Error::Bind.into());
            }
            run(&mut stmt, ddl)
        })();
        self.conn
            .authorizer(None::<fn(AuthContext<'_>) -> Authorization>)
            .map_err(classify)?;
        result
    }

    /// Bind validated values and return a bounded snapshot or affected-row count, rolling back a failed write.
    pub fn execute(
        &self,
        sql: &str,
        params: &[Value],
        query: bool,
        budget: &Budget,
    ) -> RuntimeResult<Output> {
        let own_tx = !query && self.is_autocommit();
        if !query {
            self.internal(if own_tx {
                "BEGIN DEFERRED"
            } else {
                "SAVEPOINT xiao_statement"
            })?;
        }
        let result = self
            .user(sql, |stmt, ddl| {
                if (stmt.column_count() != 0) != query {
                    return Err(Error::State.into());
                }
                if stmt.parameter_count() != params.len() {
                    return Err(Error::Schema.into());
                }
                for (i, v) in params.iter().enumerate() {
                    let value: &dyn rusqlite::ToSql = match v {
                        Value::Null => &rusqlite::types::Null,
                        Value::Int(v) => v,
                        Value::Float(v) => v,
                        Value::Text(s) => s,
                        Value::Bytes(b) => b,
                        Value::UInt(_) | Value::Bool(_) => return Err(Error::Type.into()),
                    };
                    stmt.raw_bind_parameter(i + 1, value).map_err(classify)?;
                }
                budget.check()?;
                if query {
                    return materialize(stmt, budget);
                }
                let changed = stmt.raw_execute().map_err(classify)?;
                Ok(Output::Affected(if ddl { 0 } else { changed as i64 }))
            })
            .and_then(|out| {
                budget.check()?;
                if !query {
                    self.internal(if own_tx {
                        "COMMIT"
                    } else {
                        "RELEASE xiao_statement"
                    })?;
                }
                Ok(out)
            });
        match result {
            Err(mut error) if !query && !self.is_autocommit() => {
                if let Err(cleanup) = self.undo(if own_tx {
                    "ROLLBACK"
                } else {
                    "ROLLBACK TO xiao_statement; RELEASE xiao_statement"
                }) {
                    error.push_suppressed(cleanup);
                }
                Err(error)
            }
            result => result,
        }
    }
}

/// Admit the supported main-schema actions and allow only the approved built-in functions.
fn authorize(ctx: AuthContext<'_>, ddl: bool) -> Authorization {
    use AuthAction::*;
    let allow = ctx.accessor.is_none()
        && ctx.database_name.is_none_or(|name| name == "main")
        && match ctx.action {
            Select | Read { .. } | Insert { .. } | Update { .. } | Delete { .. } => true,
            CreateTable { .. } => ddl,
            CreateIndex { index_name, .. } => ddl && index_name.starts_with("sqlite_autoindex_"),
            Function { function_name } => matches!(
                function_name.to_ascii_lowercase().as_str(),
                "count"
                    | "sum"
                    | "min"
                    | "max"
                    | "avg"
                    | "length"
                    | "coalesce"
                    | "abs"
                    | "lower"
                    | "upper"
                    | "typeof"
                    | "like"
            ),
            _ => false,
        };
    if allow {
        Authorization::Allow
    } else {
        Authorization::Deny
    }
}

/// Copy rows and column labels into a detached snapshot within the runtime and result budgets.
fn materialize(stmt: &mut Statement<'_>, budget: &Budget) -> RuntimeResult<Output> {
    let count = stmt.column_count();
    let names = (0..count)
        .map(|i| stmt.column_name(i).map(str::to_owned).map_err(classify))
        .collect::<RuntimeResult<_>>()?;
    let mut result = Rows::new(names)?;
    let mut rows = stmt.raw_query();
    while let Some(row) = rows.next().map_err(classify)? {
        budget.check()?;
        if result.row_count() == MAX_ROWS {
            return Err(Error::Limit.into());
        }
        if row.as_ref().column_count() != count {
            return Err(Error::Schema.into());
        }
        let mut left = result.remaining();
        let mut values = Vec::with_capacity(count);
        for i in 0..count {
            let v = match row.get_ref(i).map_err(classify)? {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(v) => Value::Int(v),
                ValueRef::Real(v) => Value::Float(v),
                ValueRef::Text(b) | ValueRef::Blob(b) if b.len() > left.min(MAX_VALUE) => {
                    return Err(Error::Limit.into());
                }
                ValueRef::Text(b) => Value::Text(
                    std::str::from_utf8(b)
                        .map_err(|_| Error::Encoding)?
                        .to_owned(),
                ),
                ValueRef::Blob(b) => Value::Bytes(b.to_vec()),
            };
            left = left
                .checked_sub(v.bytes()? + size_of::<Value>())
                .ok_or(Error::Limit)?;
            values.push(v);
        }
        result.push(values)?;
    }
    Ok(Output::Query(result))
}
