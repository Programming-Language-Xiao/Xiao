//! The only boundary that sees SQLite messages, borrowed statements or database paths.

use std::cell::RefCell;
use std::ffi::{CStr, c_char, c_int, c_void};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use rusqlite::config::DbConfig::*;
use rusqlite::ffi;
use rusqlite::limits::Limit::*;
use rusqlite::types::ValueRef;
use rusqlite::{Connection, ErrorCode, OpenFlags, PrepFlags, Statement};
use xiao_runtime::{RuntimeCancellation, RuntimeError, RuntimeErrorKind, RuntimeResult};
use xiao_runtime_abi::native_control::Interruption;
use xiao_runtime_db::{
    CHECK_BYTES, Checkpoints, ConnectionPermit, Driver, Error, FileIdentity, FileMode,
    LeaseControl, MAX_COLUMNS, MAX_PARAMS, MAX_RESULT, MAX_ROWS, MAX_SQL, MAX_VALUE, Memory,
    Output, ResultLimits, Rows, Target, Value, write_outcome,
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
    /// Host cutoff, which retains its own diagnostic even when a local deadline also elapsed.
    pub root: Option<Instant>,
    /// Optional runtime cancellation token consulted by budget checks.
    pub cancel: Option<RuntimeCancellation>,
    /// Pool drain cutoff, observable by callbacks on an already checked-out connection.
    pub lease: Option<LeaseControl>,
}

impl Budget {
    /// Check cancellation before comparing the current time with the deadline.
    pub fn check(&self) -> RuntimeResult<()> {
        self.check_control()?;
        self.check_lease()?;
        if Instant::now() >= self.deadline {
            return Err(Error::Timeout.into());
        }
        Ok(())
    }

    /// Check whether the pool still admits this operation's lease.
    pub fn check_lease(&self) -> RuntimeResult<()> {
        if let Some(lease) = &self.lease {
            lease.check()?;
        }
        Ok(())
    }

    /// Preserve cancellation independently of the local operation deadline.
    pub fn check_control(&self) -> RuntimeResult<()> {
        check_control(self.root, self.cancel.as_ref())
    }

    /// Apply an enclosing deadline without extending the operation.
    pub fn shortened(&self, deadline: Instant) -> Self {
        Self {
            deadline: self.deadline.min(deadline),
            ..self.clone()
        }
    }
}

/// Preserve the root deadline before task cancellation and local deadlines.
pub(super) fn check_control(
    root: Option<Instant>,
    cancel: Option<&RuntimeCancellation>,
) -> RuntimeResult<()> {
    if root.is_some_and(|root| Instant::now() >= root) {
        let reason = Interruption::Deadline;
        return Err(RuntimeError::new(
            RuntimeErrorKind::Resource,
            reason.code(),
            "x11.driver.rejected",
            reason.message(),
        ));
    }
    if cancel.is_some_and(RuntimeCancellation::is_cancelled) {
        return Err(Error::Cancelled.into());
    }
    Ok(())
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
    busy: Box<RefCell<Option<Busy>>>,
    accounting: RefCell<CAccounting>,
    readonly: bool,
    file: Option<(PathBuf, FileIdentity)>,
}

/// SQLite-owned heap, cache, statement and journal storage sampled at operation boundaries.
struct CAccounting {
    memory: Option<Memory>,
    baseline: usize,
    charged: usize,
}

impl CAccounting {
    /// Start from the process-wide SQLite heap watermark before this connection's allocations.
    fn new(memory: Option<Memory>, baseline: usize) -> Self {
        Self {
            memory,
            baseline,
            charged: 0,
        }
    }

    /// Renew the charge from live counters before publishing work.
    fn refresh(&mut self, conn: &Connection, file: Option<&Path>) -> RuntimeResult<()> {
        let heap = sqlite_heap_used().saturating_sub(self.baseline);
        let cache = db_status(conn, ffi::SQLITE_DBSTATUS_CACHE_USED)?;
        let statements = db_status(conn, ffi::SQLITE_DBSTATUS_STMT_USED)?;
        let journal = file.map_or(Ok(0), journal_bytes)?;
        // Heap status includes cache and statement allocations. Use the larger observed
        // component total, then add sidecar bytes which are outside SQLite's heap.
        let components = cache.checked_add(statements).ok_or(Error::Limit)?;
        let total = heap
            .max(components)
            .checked_add(journal)
            .ok_or(Error::Limit)?;
        if let Some(memory) = &mut self.memory {
            if total > self.charged {
                memory.grow(total - self.charged)?;
            } else {
                memory.shrink(self.charged - total);
            }
        }
        self.charged = total;
        Ok(())
    }
}

/// Read SQLite's process-wide heap counter without changing the high-water mark.
fn sqlite_heap_used() -> usize {
    let mut current = 0_i64;
    let mut highwater = 0_i64;
    // SAFETY: SQLite writes two scalar counters to valid local pointers.
    let rc = unsafe {
        ffi::sqlite3_status64(
            ffi::SQLITE_STATUS_MEMORY_USED,
            &raw mut current,
            &raw mut highwater,
            0,
        )
    };
    (rc == ffi::SQLITE_OK)
        .then_some(current)
        .and_then(|value| usize::try_from(value).ok())
        .unwrap_or(0)
}

/// Read one per-connection SQLite status counter.
fn db_status(conn: &Connection, status: i32) -> RuntimeResult<usize> {
    let mut current = 0_i32;
    let mut highwater = 0_i32;
    // SAFETY: the live connection and local output pointers are valid for this call.
    let rc = unsafe {
        ffi::sqlite3_db_status(
            conn.handle(),
            status,
            &raw mut current,
            &raw mut highwater,
            0,
        )
    };
    if rc != ffi::SQLITE_OK {
        return Err(Error::Internal.into());
    }
    usize::try_from(current).map_err(|_| Error::Internal.into())
}

/// Sum rollback journal sidecars without following a path outside the trusted parent.
fn journal_bytes(path: &Path) -> RuntimeResult<usize> {
    let mut total = 0usize;
    for suffix in ["-journal", "-wal", "-shm"] {
        let mut sidecar = path.as_os_str().to_os_string();
        sidecar.push(suffix);
        let size = match std::fs::symlink_metadata(PathBuf::from(sidecar)) {
            Ok(metadata) => {
                #[cfg(windows)]
                {
                    use std::os::windows::fs::MetadataExt;
                    if metadata.file_attributes() & 0x400 != 0 {
                        return Err(Error::Denied.into());
                    }
                }
                if metadata.file_type().is_symlink() {
                    return Err(Error::Denied.into());
                }
                if !metadata.is_file() {
                    return Err(Error::Unsupported.into());
                }
                usize::try_from(metadata.len()).map_err(|_| Error::Limit)?
            }
            Err(error) if error.kind() == ErrorKind::NotFound => 0,
            Err(_) => return Err(Error::Io.into()),
        };
        total = total.checked_add(size).ok_or(Error::Limit)?;
    }
    Ok(total)
}

/// Per-operation lock wait allowance, shared by all SQLite busy callback invocations.
struct Busy {
    budget: Budget,
    left: Duration,
}

#[cfg(test)]
thread_local! {
    /// Notify the lock-contention fixture once the worker actually enters a SQLite lock wait.
    pub(super) static BUSY_ENTERED: RefCell<Option<std::sync::mpsc::Sender<()>>> = const { RefCell::new(None) };
}

/// Allow SQLite to retry a lock probe in short, cancellable intervals.
unsafe extern "C" fn wait_for_lock(context: *mut std::ffi::c_void, _: i32) -> i32 {
    // SAFETY: the callback receives a pointer to the stable, boxed RefCell in Database.
    // SQLite calls it synchronously on the connection's current exclusive thread.
    let state = unsafe { &*context.cast::<RefCell<Option<Busy>>>() };
    let Ok(mut state) = state.try_borrow_mut() else {
        return 0;
    };
    let Some(busy) = state.as_mut() else {
        return 0;
    };
    if busy.budget.check().is_err() || busy.left.is_zero() {
        return 0;
    }
    #[cfg(test)]
    BUSY_ENTERED.with_borrow_mut(|entered| {
        if let Some(entered) = entered.take() {
            let _ = entered.send(());
        }
    });
    let now = Instant::now();
    let wait = busy
        .left
        .min(busy.budget.deadline.saturating_duration_since(now));
    std::thread::sleep(wait.min(Duration::from_millis(5)));
    busy.left = busy.left.saturating_sub(now.elapsed());
    i32::from(busy.budget.check().is_ok() && !busy.left.is_zero())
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
    /// Parse the canonical SQLite file mode, accepting the existing create alias.
    pub fn mode(mode: &str) -> RuntimeResult<FileMode> {
        match mode {
            "ro" => Ok(FileMode::ReadOnly),
            "rw" => Ok(FileMode::ReadWrite),
            "create" | "rwc" => Ok(FileMode::Create),
            _ => Err(Error::Invalid.into()),
        }
    }

    /// Open a private in-memory or preflighted file database and configure defensive limits before use.
    #[allow(dead_code)]
    pub fn open(
        path: &str,
        mode: &str,
        permit: &mut ConnectionPermit,
        budget: &Budget,
    ) -> RuntimeResult<Self> {
        let memory = permit.memory(Driver::Sqlite);
        Self::open_accounted(path, mode, permit, memory, budget)
    }

    /// Open a connection with an explicit request-scoped SQLite C-memory ledger.
    pub fn open_accounted(
        path: &str,
        mode: &str,
        permit: &mut ConnectionPermit,
        memory: Memory,
        budget: &Budget,
    ) -> RuntimeResult<Self> {
        if path == ":memory:" {
            if !matches!(mode, "memory" | "create" | "rwc") {
                return Err(Error::Invalid.into());
            }
            Self::open_memory_accounted(budget, memory)
        } else {
            Self::open_file_accounted(path, Self::mode(mode)?, permit, memory, budget)
        }
    }

    /// Open a private SQLite database that exists only for this physical session.
    #[allow(dead_code)]
    pub fn open_memory(budget: &Budget) -> RuntimeResult<Self> {
        Self::open_memory_inner(budget, None)
    }

    /// Open an in-memory database with request-scoped C allocation accounting.
    pub fn open_memory_accounted(budget: &Budget, memory: Memory) -> RuntimeResult<Self> {
        Self::open_memory_inner(budget, Some(memory))
    }

    fn open_memory_inner(budget: &Budget, memory: Option<Memory>) -> RuntimeResult<Self> {
        budget.check()?;
        let baseline = sqlite_heap_used();
        let flags = OpenFlags::SQLITE_OPEN_PRIVATE_CACHE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_READ_WRITE
            | OpenFlags::SQLITE_OPEN_CREATE;
        let conn = Connection::open_in_memory_with_flags(flags).map_err(classify)?;
        Self::configure(conn, false, None, memory, baseline, budget)
    }

    /// Pin the file identity before SQLite opens it and confirm that it still matches after open.
    #[allow(dead_code)]
    pub fn open_file(
        path: &str,
        mode: FileMode,
        permit: &mut ConnectionPermit,
        budget: &Budget,
    ) -> RuntimeResult<Self> {
        let memory = permit.memory(Driver::Sqlite);
        Self::open_file_accounted(path, mode, permit, memory, budget)
    }

    /// Open a file database with request-scoped C allocation accounting.
    pub fn open_file_accounted(
        path: &str,
        mode: FileMode,
        permit: &mut ConnectionPermit,
        memory: Memory,
        budget: &Budget,
    ) -> RuntimeResult<Self> {
        budget.check()?;
        let readonly = mode == FileMode::ReadOnly;
        let opened = super::path::file(
            path,
            mode == FileMode::Create && permit.target().is_none(),
            readonly,
        )?;
        let path = opened.path;
        let identity = super::path::identity(&path)?;
        if let Err(error) = permit.pin(Target::SqliteFile(identity)) {
            if opened.created {
                let _ = std::fs::remove_file(&path);
            }
            return Err(error.into());
        }
        budget.check()?;
        let access = if readonly {
            OpenFlags::SQLITE_OPEN_READ_ONLY
        } else {
            OpenFlags::SQLITE_OPEN_READ_WRITE
        };
        let flags = access
            | OpenFlags::SQLITE_OPEN_PRIVATE_CACHE
            | OpenFlags::SQLITE_OPEN_NO_MUTEX
            | OpenFlags::SQLITE_OPEN_NOFOLLOW;
        let baseline = sqlite_heap_used();
        #[cfg(not(test))]
        let conn = Connection::open_with_flags(&path, flags).map_err(classify)?;
        #[cfg(test)]
        let conn = super::test_vfs::open_connection(&path, flags).map_err(classify)?;
        if opened_identity(&conn, &path)? != identity {
            return Err(Error::TargetDenied.into());
        }
        check_header(&conn)?;
        Self::configure(
            conn,
            readonly,
            Some((path, identity)),
            Some(memory),
            baseline,
            budget,
        )
    }

    /// Set and read back the native limits before preparing application SQL.
    fn configure(
        conn: Connection,
        readonly: bool,
        file: Option<(PathBuf, FileIdentity)>,
        memory: Option<Memory>,
        baseline: usize,
        budget: &Budget,
    ) -> RuntimeResult<Self> {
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
            if conn.limit(setting).map_err(classify)? != value {
                return Err(Error::Unsupported.into());
            }
        }
        let db = Self {
            conn,
            busy: Box::new(RefCell::new(None)),
            accounting: RefCell::new(CAccounting::new(memory, baseline)),
            readonly,
            file,
        };
        // SAFETY: the boxed callback context is stable, SQLite owns no references to the Rust
        // value, and the connection is destroyed before the callback context.
        let rc = unsafe {
            ffi::sqlite3_busy_handler(
                db.conn.handle(),
                Some(wait_for_lock),
                db.busy.as_ref() as *const RefCell<Option<Busy>> as *mut std::ffi::c_void,
            )
        };
        if rc != ffi::SQLITE_OK {
            return Err(Error::Internal.into());
        }
        db.refresh_accounting()?;
        db.start(budget)?;
        db.internal("PRAGMA temp_store=MEMORY; PRAGMA mmap_size=0; PRAGMA cache_size=-2048;")?;
        if readonly {
            db.internal("PRAGMA query_only=ON")?;
        }
        if db.file.is_none() {
            let page: i64 = db
                .conn
                .pragma_query_value(None, "page_size", |r| r.get(0))
                .map_err(classify)?;
            let max = (32 * 1024 * 1024_i64)
                .checked_div(page)
                .filter(|&count| count > 0)
                .ok_or(Error::Internal)?
                .min(4096);
            db.conn
                .pragma_update(None, "max_page_count", max)
                .map_err(classify)?;
            if db
                .conn
                .pragma_query_value(None, "max_page_count", |r| r.get::<_, i64>(0))
                .map_err(classify)?
                != max
            {
                return Err(Error::Unsupported.into());
            }
        }
        let ping = db.ping();
        budget.check()?;
        ping?;
        db.refresh_accounting()?;
        Ok(db)
    }

    /// Check the operation budget, cap lock waits and install its cancellation and deadline hook.
    pub fn start(&self, budget: &Budget) -> RuntimeResult<()> {
        budget.check()?;
        self.refresh_accounting()?;
        self.busy.replace(Some(Busy {
            budget: budget.clone(),
            left: Duration::from_millis(250),
        }));
        let budget = budget.clone();
        self.conn
            .progress_handler(1000, Some(move || budget.check().is_err()))
            .map_err(classify)
    }

    /// Refresh request-scoped charges after a SQLite operation or before a new one starts.
    pub fn refresh_accounting(&self) -> RuntimeResult<()> {
        let file = self.file.as_ref().map(|(path, _)| path.as_path());
        self.accounting.borrow_mut().refresh(&self.conn, file)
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

    /// Verify that the trusted path still resolves to the file admitted on the original open.
    pub fn validate(&self) -> RuntimeResult<()> {
        if let Some((path, identity)) = &self.file {
            let path =
                super::path::file(path.to_str().ok_or(Error::Internal)?, false, self.readonly)?
                    .path;
            if super::path::identity(&path)? != *identity {
                return Err(Error::TargetDenied.into());
            }
        }
        Ok(())
    }

    /// Clean a session after the statement and transaction handles have been removed.
    pub fn reset(&self, budget: &Budget) -> RuntimeResult<()> {
        self.start(budget)?;
        self.rollback()?;
        if !self.is_autocommit() {
            return Err(Error::State.into());
        }
        self.validate()?;
        self.busy.replace(None);
        self.conn
            .progress_handler(0, None::<fn() -> bool>)
            .map_err(classify)?;
        budget.check()
    }

    /// Run fixed driver-owned commands for connection setup or transaction management.
    pub fn internal(&self, sql: &'static str) -> RuntimeResult<()> {
        self.conn.execute_batch(sql).map_err(classify)
    }

    /// Commit once and classify failures that do not confirm the transaction's outcome.
    pub fn commit(&self, budget: &Budget) -> RuntimeResult<()> {
        budget.check()?;
        self.internal("COMMIT").map_err(|error| {
            if matches!(
                error.code(),
                "DB_IO" | "DB_INTERRUPTED" | "DB_CORRUPT" | "DB_INTERNAL"
            ) {
                let mut unknown = RuntimeError::from(write_outcome(true, false, Error::Io));
                unknown.push_suppressed(error);
                unknown
            } else {
                error
            }
        })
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
        let savepoint = savepoint_statement(sql);
        if !ddl
            && !query
            && !["insert", "update", "delete"]
                .iter()
                .any(|word| keyword.eq_ignore_ascii_case(word))
            && !savepoint
        {
            return Err(Error::Unsupported.into());
        }
        if self.readonly && !query {
            return Err(Error::ReadOnly.into());
        }
        let _authorizer = UserAuthorizer::install(&self.conn, ddl, savepoint)?;
        {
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
            self.refresh_accounting()?;
            run(&mut stmt, ddl).and_then(|result| {
                self.refresh_accounting()?;
                Ok(result)
            })
        }
    }

    /// Bind validated values and return a bounded snapshot or affected-row count, rolling back a failed write.
    pub fn execute(
        &self,
        sql: &str,
        params: &[Value],
        query: bool,
        budget: &Budget,
        memory: &mut Memory,
    ) -> RuntimeResult<Output> {
        let user_savepoint = !query && savepoint_statement(sql);
        let own_tx = !query && !user_savepoint && self.is_autocommit();
        if !query && !user_savepoint {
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
                self.refresh_accounting()?;
                if query {
                    return materialize(&self.conn, stmt, budget, memory);
                }
                let changed = stmt.raw_execute().map_err(classify)?;
                Ok(Output::Affected(if ddl { 0 } else { changed as i64 }))
            })
            .and_then(|out| {
                self.refresh_accounting()?;
                budget.check()?;
                if !query && !user_savepoint {
                    if own_tx {
                        self.commit(budget)?;
                    } else {
                        self.internal("RELEASE xiao_statement")?;
                    }
                }
                Ok(out)
            });
        let result = match result {
            Err(mut error) if !query && !user_savepoint && !self.is_autocommit() => {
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
        };
        let accounting = self.refresh_accounting();
        match (result, accounting) {
            (Err(mut primary), Err(accounting)) => {
                if primary.code() != accounting.code() {
                    primary.push_suppressed(accounting);
                }
                Err(primary)
            }
            (Ok(_), Err(accounting)) if own_tx => {
                let mut unknown = RuntimeError::from(Error::OutcomeUnknown);
                unknown.push_suppressed(accounting);
                Err(unknown)
            }
            (Ok(_), Err(accounting)) => Err(accounting),
            (result, Ok(())) => result,
        }
    }
}

/// Ask SQLite for its live kernel handle instead of inspecting another open of the path.
#[cfg(windows)]
fn opened_identity(conn: &Connection, _: &Path) -> RuntimeResult<FileIdentity> {
    let mut handle = std::ptr::null_mut::<std::ffi::c_void>();
    // SAFETY: SQLite writes the Win32 handle for main into the supplied slot. We borrow it
    // while the SQLite connection keeps it alive, with no competing use.
    let rc = unsafe {
        ffi::sqlite3_file_control(
            conn.handle(),
            c"main".as_ptr(),
            ffi::SQLITE_FCNTL_WIN32_GET_HANDLE,
            (&raw mut handle).cast(),
        )
    };
    if rc != ffi::SQLITE_OK || handle.is_null() {
        return Err(Error::Open.into());
    }
    Ok(super::path::opened_identity(handle)?)
}

/// Recheck the trusted Unix path after the NOFOLLOW open without closing another file descriptor.
#[cfg(not(windows))]
fn opened_identity(_: &Connection, path: &Path) -> RuntimeResult<FileIdentity> {
    Ok(super::path::identity(path)?)
}

/// Keep the byte-based SQLite authorizer installed from prepare through step.
struct UserAuthorizer<'a>(&'a Connection);

impl<'a> UserAuthorizer<'a> {
    /// Use an opaque flag so SQLite does not borrow Rust data between callbacks.
    fn install(connection: &'a Connection, ddl: bool, savepoint: bool) -> RuntimeResult<Self> {
        let flag = std::ptr::without_provenance_mut::<c_void>(
            usize::from(ddl) | (usize::from(savepoint) << 1),
        );
        // SAFETY: the connection is live and exclusively used by this call. SQLite
        // passes the opaque flag back without dereferencing it.
        let code =
            unsafe { ffi::sqlite3_set_authorizer(connection.handle(), Some(authorize), flag) };
        if code != ffi::SQLITE_OK {
            return Err(Error::Internal.into());
        }
        Ok(Self(connection))
    }
}

impl Drop for UserAuthorizer<'_> {
    /// Remove the hook after user statements have been finalized.
    fn drop(&mut self) {
        // SAFETY: the borrowed connection remains live and SQLite accepts NULL to clear its hook.
        unsafe { ffi::sqlite3_set_authorizer(self.0.handle(), None, std::ptr::null_mut()) };
    }
}

/// Check allowed SQLite actions as bytes because an existing database can contain non-UTF-8 names.
unsafe extern "C" fn authorize(
    flag: *mut c_void,
    action: c_int,
    first: *const c_char,
    second: *const c_char,
    database: *const c_char,
    accessor: *const c_char,
) -> c_int {
    // SAFETY: SQLite supplies NUL-terminated argument strings or NULL for this callback.
    let bytes = |arg| unsafe { CStr::from_ptr(arg) }.to_bytes();
    let flags = flag.addr();
    let ddl = flags & 1 != 0;
    let savepoint = flags & 2 != 0;
    let allow = accessor.is_null()
        && (database.is_null() || bytes(database) == b"main")
        && match action {
            ffi::SQLITE_SELECT
            | ffi::SQLITE_READ
            | ffi::SQLITE_INSERT
            | ffi::SQLITE_UPDATE
            | ffi::SQLITE_DELETE => true,
            ffi::SQLITE_CREATE_TABLE => ddl,
            ffi::SQLITE_CREATE_INDEX => {
                ddl && !first.is_null() && bytes(first).starts_with(b"sqlite_autoindex_")
            }
            ffi::SQLITE_FUNCTION => {
                const FUNCTIONS: &[&[u8]] = &[
                    b"count",
                    b"sum",
                    b"min",
                    b"max",
                    b"avg",
                    b"length",
                    b"coalesce",
                    b"abs",
                    b"lower",
                    b"upper",
                    b"typeof",
                    b"like",
                ];
                !second.is_null()
                    && FUNCTIONS
                        .iter()
                        .any(|name| bytes(second).eq_ignore_ascii_case(name))
            }
            ffi::SQLITE_TRANSACTION | ffi::SQLITE_SAVEPOINT => savepoint,
            _ => false,
        };
    if allow {
        ffi::SQLITE_OK
    } else {
        ffi::SQLITE_DENY
    }
}

/// Classify the small, identifier-only savepoint language exposed by the standard library.
#[derive(Clone, Copy)]
pub(super) enum SavepointKind {
    /// Create a nested savepoint.
    Begin,
    /// Roll back to the top savepoint while retaining it.
    Rollback,
    /// Release the top savepoint.
    Release,
}

/// Recognize one savepoint operation and borrow its validated identifier.
/// Quoted names, comments, and trailing statements remain rejected by the single-statement path.
pub(super) fn savepoint_action(sql: &str) -> Option<(SavepointKind, &str)> {
    let mut tokens = [None; 4];
    let mut count = 0;
    for token in sql.split_ascii_whitespace() {
        if count == tokens.len() {
            return None;
        }
        tokens[count] = Some(token);
        count += 1;
    }
    let action = match (count, tokens) {
        (2, [Some(keyword), Some(name), None, None])
            if keyword.eq_ignore_ascii_case("savepoint") =>
        {
            Some((SavepointKind::Begin, name))
        }
        (2, [Some(keyword), Some(name), None, None]) if keyword.eq_ignore_ascii_case("release") => {
            Some((SavepointKind::Release, name))
        }
        (3, [Some(keyword), Some(savepoint), Some(name), None])
            if keyword.eq_ignore_ascii_case("release")
                && savepoint.eq_ignore_ascii_case("savepoint") =>
        {
            Some((SavepointKind::Release, name))
        }
        (3, [Some(keyword), Some(to), Some(name), None])
            if keyword.eq_ignore_ascii_case("rollback") && to.eq_ignore_ascii_case("to") =>
        {
            Some((SavepointKind::Rollback, name))
        }
        (4, [Some(keyword), Some(to), Some(savepoint), Some(name)])
            if keyword.eq_ignore_ascii_case("rollback")
                && to.eq_ignore_ascii_case("to")
                && savepoint.eq_ignore_ascii_case("savepoint") =>
        {
            Some((SavepointKind::Rollback, name))
        }
        _ => None,
    };
    action.filter(|(_, name)| valid_savepoint_name(name))
}

/// Recognize a savepoint statement without exposing its operation to the SQL authorizer.
fn savepoint_statement(sql: &str) -> bool {
    savepoint_action(sql).is_some()
}

/// Keep savepoint names deterministic and separate from SQL expression syntax.
fn valid_savepoint_name(name: &str) -> bool {
    (1..=64).contains(&name.len())
        && name
            .bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
        && name
            .as_bytes()
            .first()
            .is_some_and(|byte| byte.is_ascii_alphabetic() || *byte == b'_')
}

/// Copy rows and column labels into a detached snapshot within the runtime and result budgets.
fn materialize(
    connection: &Connection,
    stmt: &mut Statement<'_>,
    budget: &Budget,
    memory: &mut Memory,
) -> RuntimeResult<Output> {
    // SAFETY: the user statement is the only prepared statement on this exclusive
    // connection. Keep the rusqlite statement alive while borrowing its raw metadata.
    let raw = unsafe {
        let db = connection.handle();
        let raw = ffi::sqlite3_next_stmt(db, std::ptr::null_mut());
        if raw.is_null() || !ffi::sqlite3_next_stmt(db, raw).is_null() {
            return Err(Error::Internal.into());
        }
        raw
    };
    let mut rows = stmt.raw_query();
    let mut row = rows.next().map_err(classify)?;
    budget.check()?;
    // SAFETY: raw is still live. Reading after step accounts for SQLite's automatic reprepare.
    let count = unsafe { ffi::sqlite3_column_count(raw) } as usize;
    if count > MAX_COLUMNS {
        return Err(Error::Limit.into());
    }
    let mut limits = ResultLimits::new(count, MAX_RESULT)?;
    let mut names = Vec::new();
    memory.reserve_vec(&mut names, count)?;
    for i in 0..count {
        // SAFETY: i is a valid result column and the name is read before the next step.
        let name = unsafe { ffi::sqlite3_column_name(raw, i as c_int) };
        if name.is_null() {
            return Err(Error::Allocation.into());
        }
        // SAFETY: SQLite owns this NUL-terminated name for the current statement.
        let name = unsafe { CStr::from_ptr(name) }.to_bytes();
        limits.metadata(name.len(), 4)?;
        names.push(copy_text(name, budget, memory)?);
    }
    let mut result = Rows::new(names)?;
    while let Some(current) = row {
        budget.check()?;
        if result.row_count() == MAX_ROWS {
            return Err(Error::Limit.into());
        }
        limits.row(current.as_ref().column_count(), 4)?;
        result.reserve_row(memory)?;
        let mut left = result.remaining();
        let mut values = Vec::new();
        memory.reserve_vec(&mut values, count)?;
        for i in 0..count {
            let raw = current.get_ref(i).map_err(classify)?;
            let (payload, framing) = match raw {
                ValueRef::Null => (0, 1),
                ValueRef::Integer(_) | ValueRef::Real(_) => (8, 1),
                ValueRef::Text(bytes) | ValueRef::Blob(bytes) => (bytes.len(), 5),
            };
            limits.cell(payload, framing)?;
            left = left
                .checked_sub(payload + size_of::<Value>())
                .ok_or(Error::Limit)?;
            let value = match raw {
                ValueRef::Null => Value::Null,
                ValueRef::Integer(v) => Value::Int(v),
                ValueRef::Real(v) => Value::Float(v),
                ValueRef::Text(b) => Value::Text(copy_text(b, budget, memory)?),
                ValueRef::Blob(b) => Value::Bytes(copy_bytes(b, budget, memory)?),
            };
            values.push(value);
        }
        result.push(values)?;
        row = rows.next().map_err(classify)?;
    }
    Ok(Output::Query(result))
}

/// Copy DB-owned text with the same byte checkpoints used for binary data.
pub(super) fn copy_text(
    bytes: &[u8],
    budget: &Budget,
    memory: &mut Memory,
) -> RuntimeResult<String> {
    let bytes = copy_bytes(bytes, budget, memory)?;
    let text = String::from_utf8(bytes).map_err(|_| Error::Encoding)?;
    budget.check()?;
    Ok(text)
}

/// Reserve the complete buffer before copying and check during the copy.
fn copy_bytes(bytes: &[u8], budget: &Budget, memory: &mut Memory) -> RuntimeResult<Vec<u8>> {
    if bytes.len() > MAX_VALUE {
        return Err(Error::Limit.into());
    }
    let mut copy = Vec::new();
    memory.reserve_vec(&mut copy, bytes.len())?;
    let mut checkpoints = Checkpoints::default();
    budget.check()?;
    for chunk in bytes.chunks(CHECK_BYTES) {
        copy.extend_from_slice(chunk);
        checkpoints.advance(chunk.len(), 0, || budget.check())?;
    }
    budget.check()?;
    Ok(copy)
}

#[cfg(test)]
mod tests {
    use super::*;
    use xiao_runtime_db::{DbHost, Driver};

    #[test]
    /// Report an invalid column name from an existing SQLite schema as an encoding error.
    fn invalid_column_encoding_cannot_unwind_result_materialization() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            root: None,
            cancel: None,
            lease: None,
        };
        let db = Database::open_memory(&budget).unwrap();
        // SAFETY: use the private test connection and a static, NUL-terminated fixture.
        let code = unsafe {
            ffi::sqlite3_exec(
                db.conn.handle(),
                c"CREATE TABLE test (\"\xff\" INTEGER); INSERT INTO test VALUES (7)".as_ptr(),
                None,
                std::ptr::null_mut(),
                std::ptr::null_mut(),
            )
        };
        assert_eq!(code, ffi::SQLITE_OK);
        let request = DbHost::global().request(0).unwrap();
        let mut memory = request.memory(Driver::Sqlite);
        let result = db.execute("SELECT * FROM test", &[], true, &budget, &mut memory);
        assert!(matches!(result, Err(error) if error.code() == "DB_ENCODING"));
        let mut memory = request.memory(Driver::Sqlite);
        assert!(
            db.execute("SELECT 1", &[], true, &budget, &mut memory)
                .is_ok()
        );
    }

    #[test]
    /// Charge observable SQLite-owned heap and connection status before the request publishes work.
    fn c_memory_accounting_tracks_sqlite_status() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let budget = Budget {
            deadline: Instant::now() + Duration::from_secs(2),
            root: None,
            cancel: None,
            lease: None,
        };
        let request = DbHost::global().request(0).unwrap();
        let db = Database::open_memory_accounted(&budget, request.memory(Driver::Sqlite)).unwrap();
        assert!(db.accounting.borrow().charged > 0);
        // Measure the connection-only floor independently of other tests' process-wide heap use.
        db.accounting.borrow_mut().baseline = usize::MAX;
        db.internal("CREATE TABLE t(value TEXT)").unwrap();
        db.refresh_accounting().unwrap();
        let before = db.accounting.borrow().charged;
        assert!(before > 0);
        db.user("SELECT value FROM t", |stmt, _| {
            let statements = db_status(&db.conn, ffi::SQLITE_DBSTATUS_STMT_USED)?;
            let cache = db_status(&db.conn, ffi::SQLITE_DBSTATUS_CACHE_USED)?;
            assert!(statements > 0);
            assert_eq!(db.accounting.borrow().charged, cache + statements);
            assert_eq!(stmt.column_count(), 1);
            Ok(())
        })
        .unwrap();
        assert!(db.accounting.borrow().charged > before);
        db.refresh_accounting().unwrap();
        assert_eq!(db.accounting.borrow().charged, before);
    }

    #[test]
    /// Keep journal, WAL and shared-memory bytes accountable as their sidecars change.
    fn journal_accounting_reports_existing_sidecar_bytes() {
        let _lock = crate::TEST_LOCK.lock().unwrap();
        let dir = std::env::temp_dir().join(format!(
            "xiao-sqlite-accounting-sidecars-{}",
            std::process::id()
        ));
        std::fs::create_dir(&dir).unwrap();
        let file = dir.join("database.sqlite");
        assert_eq!(journal_bytes(&file).unwrap(), 0);
        std::fs::write(dir.join("database.sqlite-journal"), [7; 19]).unwrap();
        assert_eq!(journal_bytes(&file).unwrap(), 19);

        std::fs::remove_file(dir.join("database.sqlite-journal")).unwrap();
        std::fs::create_dir(dir.join("database.sqlite-shm")).unwrap();
        assert_eq!(
            journal_bytes(&file).unwrap_err().code(),
            Error::Unsupported.code()
        );
        std::fs::remove_dir(dir.join("database.sqlite-shm")).unwrap();

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink("missing", dir.join("database.sqlite-wal")).unwrap();
            assert_eq!(
                journal_bytes(&file).unwrap_err().code(),
                Error::Denied.code()
            );
        }

        std::fs::remove_dir_all(dir).unwrap();
    }
}
