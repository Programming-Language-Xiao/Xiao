//! Named SQLite pools for Rust hosts, using the existing SQLite connection handle.

use std::sync::Arc;
use std::time::Instant;

use xiao_runtime_abi::native_control::Interruption;
use xiao_runtime_db::{
    Budget as Deadline, ConnectionPermit, Driver, Lease, Pool, PoolConfig, PoolProxy, PoolStatus,
    PoolTarget, Timeout,
};

use super::{
    Budget, Capability, Error, Failure, RuntimeCancellation, RuntimeError, RuntimeResult,
    SqliteContext, Tag, V,
    backend::{Database, check_control},
    path,
};

/// Owner of a named SQLite pool. Dropping it starts immediate drain.
pub struct SqlitePool(Pool<Database>);

impl SqlitePool {
    /// Inspect pool state without accessing the database.
    pub fn status(&self) -> PoolStatus {
        self.0.status()
    }
}

/// Thread-local attachment to a SQLite pool in the same request.
pub struct SqlitePoolProxy(PoolProxy<Database>);

impl SqliteContext {
    /// Register a file pool in ro, rw or create mode, or a single-slot private :memory: pool.
    /// Filesystem checks and creation are deferred to acquisition.
    pub fn pool_open(
        &self,
        name: &str,
        path: &str,
        mode: &str,
        capacity: Option<usize>,
        mask: u64,
    ) -> RuntimeResult<SqlitePool> {
        let request = self.request()?;
        let target = if path == ":memory:" {
            request.authorize(mask, Capability::Database)?;
            if !matches!(mode, "memory" | "create" | "rwc") {
                return Err(Error::Invalid.into());
            }
            PoolTarget::SqliteMemory
        } else {
            request.authorize(mask, Capability::DatabaseAndFilesystem)?;
            path::validate(path)?;
            PoolTarget::SqliteFile {
                path: Arc::from(path),
                mode: Database::mode(mode)?,
                identity: None,
                policy: 1,
            }
        };
        let config = PoolConfig::new(name, Driver::Sqlite, target, capacity)?;
        Ok(SqlitePool(Pool::open(&request, config, mask)?))
    }

    /// Attach on the current thread with the request identity used at registration.
    pub fn pool_attach(&self, name: &str, mask: u64) -> RuntimeResult<SqlitePoolProxy> {
        Ok(SqlitePoolProxy(Pool::attach(&self.request()?, name, mask)?))
    }

    /// Take an exclusive connection for existing SQLite operations. Close it to return it to the pool.
    pub fn acquire(
        &self,
        pool: &SqlitePool,
        ms: Option<i64>,
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
    ) -> RuntimeResult<V> {
        let start = Instant::now();
        if !pool.0.belongs_to(&self.request()?) {
            return Err(Error::Closed.into());
        }
        pool.0.authorize(mask)?;
        check_control(root, cancel.as_ref())?;
        if pool.status() != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        let mut check = || check_control(root, cancel.as_ref());
        let mut budget = Deadline::new(&mut check);
        set_budget(&mut budget, start, Timeout::PoolWait, ms, root)?;
        self.acquire_lease(pool.0.target().is_sqlite_file(), || {
            pool.0.acquire(
                mask,
                &mut budget,
                |target, permit, budget| open(target, permit, budget, root, &cancel),
                validate,
            )
        })
    }

    /// Public host spelling for an exclusive pool borrow.
    pub fn pool_borrow(
        &self,
        pool: &SqlitePool,
        ms: Option<i64>,
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
    ) -> RuntimeResult<V> {
        self.acquire(pool, ms, mask, root, cancel)
    }

    /// Take an exclusive lease through a same-request attachment.
    pub fn acquire_proxy(
        &self,
        proxy: &SqlitePoolProxy,
        ms: Option<i64>,
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
    ) -> RuntimeResult<V> {
        let start = Instant::now();
        if !proxy.0.belongs_to(&self.request()?) {
            return Err(Error::Closed.into());
        }
        proxy.0.authorize(mask)?;
        check_control(root, cancel.as_ref())?;
        if proxy.0.status() != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        let mut check = || check_control(root, cancel.as_ref());
        let mut budget = Deadline::new(&mut check);
        set_budget(&mut budget, start, Timeout::PoolWait, ms, root)?;
        self.acquire_lease(proxy.0.is_sqlite_file(), || {
            proxy.0.acquire(
                mask,
                &mut budget,
                |target, permit, budget| open(target, permit, budget, root, &cancel),
                validate,
            )
        })
    }

    /// Public host spelling for a borrow through a same-request pool attachment.
    pub fn pool_borrow_proxy(
        &self,
        proxy: &SqlitePoolProxy,
        ms: Option<i64>,
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
    ) -> RuntimeResult<V> {
        self.acquire_proxy(proxy, ms, mask, root, cancel)
    }

    /// Return a borrowed connection through the normal close path, which rolls back and resets it.
    pub fn pool_return(
        &self,
        conn: &V,
        ms: Option<i64>,
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
    ) -> RuntimeResult<()> {
        let timeout = V::Int(ms.unwrap_or(500));
        let args = [conn, &timeout];
        let checkpoint_cancel = cancel.clone();
        self.execute_with_output(
            xiao_intrinsics::SqliteOperation::Close,
            &args,
            mask,
            root,
            cancel,
            || check_control(root, checkpoint_cancel.as_ref()),
            || Ok(()),
            true,
        )
        .map(|_| ())
        .map_err(|failure| match failure {
            Failure::Runtime(error) => error,
            Failure::Interrupted(error) => error,
        })
    }

    /// Reserve the handle before opening a database and register it only after successful acquisition.
    fn acquire_lease(
        &self,
        file: bool,
        acquire: impl FnOnce() -> RuntimeResult<Lease<Database>>,
    ) -> RuntimeResult<V> {
        let (key, value) = self.output_handle(Tag::SqliteConn, file)?;
        self.0
            .try_borrow_mut()
            .map_err(|_| Error::State)?
            .reserve_session()?;
        let lease = acquire()?;
        self.0
            .try_borrow_mut()
            .map_err(|_| Error::State)?
            .insert_lease(key, lease);
        Ok(value)
    }

    /// Drain the creating pool, reclaiming leases in this context before waiting for its attachments.
    pub fn pool_close(
        &self,
        pool: &SqlitePool,
        ms: Option<i64>,
        mask: u64,
        root: Option<Instant>,
        cancel: Option<RuntimeCancellation>,
    ) -> RuntimeResult<()> {
        let start = Instant::now();
        if !pool.0.belongs_to(&self.request()?) {
            return Err(Error::Closed.into());
        }
        pool.0.authorize(mask)?;
        if pool.status() == PoolStatus::Closed {
            return check_control(root, cancel.as_ref());
        }
        let mut check = || check_control(root, cancel.as_ref());
        let mut budget = Deadline::new(&mut check);
        let begun = set_budget(&mut budget, start, Timeout::Cleanup, ms, root)
            .and_then(|()| pool.0.begin_close(mask, &mut budget));
        let interrupted = match begun {
            Err(error) if is_interruption(&error) => Some(pool.0.close(mask, &mut budget)),
            Err(error) => return Err(error),
            Ok(()) => None,
        };
        let cleanup = Budget {
            deadline: budget.deadline().unwrap_or(start),
            root,
            cancel: cancel.clone(),
            lease: None,
        };
        let local = self
            .0
            .try_borrow_mut()
            .map_err(|_| Error::State.into())
            .and_then(|mut resources| resources.reclaim_pool(&pool.0, &cleanup));
        let closing = interrupted.unwrap_or_else(|| pool.0.close(mask, &mut budget));
        match (local, closing) {
            (Err(cleanup), Err(mut primary)) if is_interruption(&primary) => {
                if primary.code() != cleanup.code() {
                    primary.push_suppressed(cleanup);
                }
                Err(primary)
            }
            (Err(mut primary), Err(cleanup)) => {
                primary.push_suppressed(cleanup);
                Err(primary)
            }
            (Err(error), _) | (_, Err(error)) => Err(error),
            _ => budget
                .remaining_as(Instant::now(), Error::CloseTimeout)
                .map(drop),
        }
    }
}

/// Start a pool call at its entry instant and include the host's enclosing cutoff.
fn set_budget(
    budget: &mut Deadline<'_>,
    start: Instant,
    kind: Timeout,
    ms: Option<i64>,
    root: Option<Instant>,
) -> RuntimeResult<()> {
    budget.check_host()?;
    budget.start_at(start, kind, ms, None)?;
    if let Some(root) = root {
        budget.shorten(root);
    }
    Ok(())
}

/// Identify control failures that start immediate physical retirement on close.
fn is_interruption(error: &RuntimeError) -> bool {
    Interruption::has_code(error.code()) || error.code() == Error::Cancelled.code()
}

/// Share the single pool deadline with SQLite's synchronous callbacks.
fn backend_budget(
    budget: &Deadline<'_>,
    root: Option<Instant>,
    cancel: &Option<RuntimeCancellation>,
) -> Budget {
    Budget {
        deadline: budget.deadline().expect("timed SQLite pool operation"),
        root,
        cancel: cancel.clone(),
        lease: budget.lease_control(),
    }
}

/// Open the registered target, charging the actual file identity before opening SQLite.
fn open(
    target: &PoolTarget,
    permit: &mut ConnectionPermit,
    budget: &mut Deadline<'_>,
    root: Option<Instant>,
    cancel: &Option<RuntimeCancellation>,
) -> RuntimeResult<Database> {
    let budget = backend_budget(budget, root, cancel);
    match target {
        PoolTarget::SqliteMemory => {
            Database::open_memory_accounted(&budget, permit.memory(Driver::Sqlite))
        }
        PoolTarget::SqliteFile { path, mode, .. } => {
            let memory = permit.memory(Driver::Sqlite);
            Database::open_file_accounted(path, *mode, permit, memory, &budget)
        }
        PoolTarget::Network { .. } => Err(Error::Internal.into()),
    }
}

/// Revalidate the leased path even when the connection came from the idle list.
fn validate(db: &Database, budget: &mut Deadline<'_, RuntimeError>) -> RuntimeResult<()> {
    budget.check()?;
    db.validate()?;
    budget.check()
}
