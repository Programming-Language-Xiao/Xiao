//! Rust-host PostgreSQL pools backed by the common database ledger.

use std::sync::Arc;
use std::time::Instant;

use xiao_intrinsics::{Capability, PostgresOperation};
use xiao_runtime::{RuntimeError, RuntimeErrorKind, RuntimeValue as V};
use xiao_runtime_abi::native_control::Interruption;
use xiao_runtime_db::{
    DbRequest, Driver, Endpoint, Error, Memory, Pool, PoolConfig, PoolProxy, PoolStatus,
    PoolTarget, Timeout,
};

use crate::session::Session;
use crate::{Budget, PgContext, Profile, Result, error, profile, valid_identifier};

/// Grant required for explicit PostgreSQL pool operations.
const NETWORK: Capability = Capability::DatabaseNetworkClockAndCrypto;

/// A named PostgreSQL pool created by a Rust host on the current thread.
pub struct PostgresPool {
    pool: Pool<Session>,
    alias: Arc<str>,
    _alias_memory: Memory,
}

impl PostgresPool {
    /// Inspect pool state without touching the network.
    pub fn status(&self) -> PoolStatus {
        self.pool.status()
    }
}

/// The current thread's attachment to one pool generation in its request.
pub struct PostgresPoolProxy {
    pool: PoolProxy<Session>,
    alias: Arc<str>,
    _alias_memory: Memory,
}

impl PostgresPoolProxy {
    /// Inspect the attached generation without touching the network.
    pub fn status(&self) -> PoolStatus {
        self.pool.status()
    }
}

impl PgContext {
    /// Register a named pool using a versioned host profile. Dialing is deferred to acquisition.
    pub fn pool_open(
        &self,
        name: &str,
        alias: &str,
        capacity: Option<usize>,
        mask: u64,
        root: Option<Instant>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<PostgresPool> {
        let request = self.shared_db()?;
        request.authorize(mask, NETWORK)?;
        check_control(root, &mut check)?;
        let (_, target) = resolve(alias)?;
        check_control(root, &mut check)?;
        let config = PoolConfig::new(name, Driver::Postgres, target, capacity)?;
        let mut memory = request.memory(Driver::Postgres);
        memory.grow(alias.len())?;
        let pool = PostgresPool {
            pool: Pool::open(&request, config, mask)?,
            alias: alias.into(),
            _alias_memory: memory,
        };
        check_control(root, &mut check)?;
        Ok(pool)
    }

    /// Attach to a pool by name. The local profile alias must resolve to the same target and generations at acquire.
    pub fn pool_attach(
        &self,
        name: &str,
        alias: &str,
        mask: u64,
        root: Option<Instant>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<PostgresPoolProxy> {
        let request = self.shared_db()?;
        request.authorize(mask, NETWORK)?;
        check_control(root, &mut check)?;
        if !valid_identifier(alias, 64, true) {
            return Err(error("DB_CONFIG"));
        }
        let mut memory = request.memory(Driver::Postgres);
        memory.grow(alias.len())?;
        let proxy = PostgresPoolProxy {
            pool: Pool::attach(&request, name, mask)?,
            alias: alias.into(),
            _alias_memory: memory,
        };
        check_control(root, &mut check)?;
        Ok(proxy)
    }

    /// Acquire an exclusive connection for the existing PostgreSQL operations.
    pub fn acquire(
        &self,
        pool: &PostgresPool,
        mask: u64,
        ms: Option<i64>,
        root: Option<Instant>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<V> {
        let start = Instant::now();
        let request = self.shared_db()?;
        if !pool.pool.belongs_to(&request) {
            return Err(Error::Closed.into());
        }
        let mask = pool.pool.authorize(mask)?;
        let mut check = || check_control(root, &mut check);
        let mut budget = Budget::new(&mut check);
        acquire_budget(&mut budget, start, ms, pool.status())?;
        self.publish_lease(mask, |clock| {
            let lease = pool.pool.acquire(
                mask,
                &mut budget,
                |target, _, b| open_session(&request, &pool.alias, target, clock, mask, b),
                |session, b| validate_session(session, &pool.alias, b),
            );
            if target_changed(&lease) {
                pool.pool.retire(mask)?;
            }
            lease
        })
    }

    /// Acquire through a thread-local attachment under the same request grant.
    pub fn acquire_proxy(
        &self,
        proxy: &PostgresPoolProxy,
        mask: u64,
        ms: Option<i64>,
        root: Option<Instant>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<V> {
        let start = Instant::now();
        let request = self.shared_db()?;
        if !proxy.pool.belongs_to(&request) {
            return Err(Error::Closed.into());
        }
        let mask = proxy.pool.authorize(mask)?;
        let mut check = || check_control(root, &mut check);
        let mut budget = Budget::new(&mut check);
        acquire_budget(&mut budget, start, ms, proxy.status())?;
        self.publish_lease(mask, |clock| {
            let lease = proxy.pool.acquire(
                mask,
                &mut budget,
                |target, _, b| open_session(&request, &proxy.alias, target, clock, mask, b),
                |session, b| validate_session(session, &proxy.alias, b),
            );
            if target_changed(&lease) {
                proxy.pool.retire(mask)?;
            }
            lease
        })
    }

    /// Consume the lease and its dependent handles before rolling back and resetting the session.
    pub fn release(
        &self,
        conn: &V,
        mask: u64,
        ms: Option<i64>,
        root: Option<Instant>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let start = Instant::now();
        let id = self.validate(PostgresOperation::DbPostgresAbort, &[conn])?;
        let mask = self.shared_db()?.authorize(mask, NETWORK)?;
        let mut check = || check_control(root, &mut check);
        let mut budget = Budget::new(&mut check);
        budget.check_host()?;
        budget.start_at(start, Timeout::Cleanup, ms, None)?;
        self.take_lease(id)?
            .release(mask, &mut budget, Session::reset_for_pool)
    }

    /// Drain the creating pool after reclaiming this context's local lease.
    pub fn pool_close(
        &self,
        pool: &PostgresPool,
        mask: u64,
        ms: Option<i64>,
        root: Option<Instant>,
        mut check: impl FnMut() -> Result<()>,
    ) -> Result<()> {
        let start = Instant::now();
        if !pool.pool.belongs_to(&self.shared_db()?) {
            return Err(Error::Closed.into());
        }
        let mask = pool.pool.authorize(mask)?;
        let mut check = || check_control(root, &mut check);
        let mut budget = Budget::new(&mut check);
        if let Err(error) = budget.check_host() {
            return self.retire_pool(pool, mask, error);
        }
        if pool.status() == PoolStatus::Closed {
            return Ok(());
        }
        budget.start_at(start, Timeout::Cleanup, ms, None)?;
        // A checkpoint can change while entering drain. Use the same retirement path on interruption.
        if let Err(error) = pool.pool.begin_close(mask, &mut budget) {
            return self.retire_pool(pool, mask, error);
        }
        let local = self.take_pool_lease(&pool.pool).and_then(|lease| {
            lease.map_or(Ok(()), |lease| {
                lease.reclaim(&mut budget, Session::reset_for_pool)
            })
        });
        let closed = pool.pool.close(mask, &mut budget);
        match (closed, local) {
            (Err(mut primary), Err(cleanup)) if primary.code() != cleanup.code() => {
                primary.push_suppressed(cleanup);
                Err(primary)
            }
            (Err(error), _) | (_, Err(error)) => Err(error),
            _ => Ok(()),
        }
    }

    /// Preserve the interrupted call's identity while forcibly retiring the local lease.
    fn retire_pool(&self, pool: &PostgresPool, mask: u64, mut error: RuntimeError) -> Result<()> {
        pool.pool.retire(mask)?;
        if let Err(cleanup) = self.take_pool_lease(&pool.pool) {
            error.push_suppressed(cleanup);
        }
        Err(error)
    }
}

/// Apply the acquire deadline after checking host control and pool state.
fn acquire_budget(
    b: &mut Budget<'_>,
    start: Instant,
    ms: Option<i64>,
    status: PoolStatus,
) -> Result<()> {
    b.check_host()?;
    if status != PoolStatus::Open {
        return Err(Error::PoolClosed.into());
    }
    b.start_at(start, Timeout::PoolWait, ms, None)
}

/// Preserve root cancellation, root deadline and task cancellation in precedence order.
fn check_control(root: Option<Instant>, check: &mut impl FnMut() -> Result<()>) -> Result<()> {
    let control = check();
    if control
        .as_ref()
        .is_err_and(|error| error.code() == Interruption::Cancelled.code())
    {
        return control;
    }
    if root.is_some_and(|end| Instant::now() >= end) {
        let reason = Interruption::Deadline;
        return Err(xiao_runtime::RuntimeError::new(
            RuntimeErrorKind::Resource,
            reason.code(),
            "x11.driver.rejected",
            reason.message(),
        ));
    }
    control
}

/// Resolve a profile and construct its non-secret target and policy identity.
fn resolve(alias: &str) -> Result<(Profile, PoolTarget)> {
    let (profile, generations) = profile(alias)?;
    let (credential_generation, tls_policy) = generations.ok_or_else(|| error("DB_CONFIG"))?;
    if credential_generation == 0 || tls_policy == 0 {
        return Err(error("DB_CONFIG"));
    }
    let target = PoolTarget::Network {
        endpoint: Endpoint::new(&profile.host, profile.peer.port())?,
        database: profile.database.as_str().into(),
        user: profile.user.as_str().into(),
        credential_generation,
        tls_policy,
        peer: profile.peer,
    };
    Ok((profile, target))
}

/// Dial a new session only if the current profile matches the registered target.
fn open_session(
    request: &DbRequest,
    alias: &str,
    target: &PoolTarget,
    clock: Arc<xiao_runtime::time::TimeContext>,
    mask: u64,
    b: &mut Budget<'_>,
) -> Result<Session> {
    let (profile, current) = resolve(alias)?;
    b.check()?;
    if &current != target {
        return Err(Error::TargetDenied.into());
    }
    Session::connect_pooled(request, profile, target.clone(), clock, mask, b)
}

/// Recheck the profile and the transport before delivering an idle session.
fn validate_session(session: &Session, alias: &str, b: &mut Budget<'_>) -> Result<()> {
    let (_, current) = resolve(alias)?;
    b.check()?;
    session.validate_profile(&current, b)
}

/// Identify rejection of a pool's target policy so the generation can be retired.
fn target_changed<T>(result: &Result<T>) -> bool {
    result
        .as_ref()
        .is_err_and(|error| error.code() == Error::TargetDenied.code())
}
