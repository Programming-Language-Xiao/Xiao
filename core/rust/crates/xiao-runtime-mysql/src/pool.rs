//! Named MySQL pools for Rust hosts, using the existing connection and child handles.

use std::time::Instant;
use xiao_intrinsics::Capability;
use xiao_runtime::{RuntimeError, RuntimeResult, RuntimeValue};
use xiao_runtime_abi::native_control::Interruption;
use xiao_runtime_db::{
    Budget as Deadline, Driver, Pool, PoolConfig, PoolProxy, PoolStatus, Timeout,
};

use crate::{Budget, Error, MysqlContext, Profile, Result, context::close_error, session::Session};

/// Creator of a named MySQL pool. Dropping the creator revokes the pool generation.
pub struct MysqlPool(Pool<Session>);

impl MysqlPool {
    /// Inspect pool state without accessing the server.
    pub fn status(&self) -> PoolStatus {
        self.0.status()
    }
}

/// Thread-local attachment to the same named pool generation in a shared request.
pub struct MysqlPoolProxy(PoolProxy<Session>);

impl MysqlPoolProxy {
    /// Inspect the attached generation without accessing the server.
    pub fn status(&self) -> PoolStatus {
        self.0.status()
    }
}

impl MysqlContext {
    /// Register a named pool without dialing or consuming the profile's credential supplier.
    pub fn pool_open(
        &self,
        name: &str,
        profile: &Profile,
        capacity: Option<usize>,
        mask: u64,
        budget: &mut Deadline<'_>,
    ) -> RuntimeResult<MysqlPool> {
        let request = self.request()?;
        request.authorize(mask, Capability::DatabaseNetworkClockAndCrypto)?;
        budget.check_host()?;
        let config = PoolConfig::new(name, Driver::Mysql, profile.pool_target()?, capacity)?
            .with_auth_policy(profile.auth_policy());
        budget.check()?;
        Ok(MysqlPool(Pool::open(&request, config, mask)?))
    }

    /// Attach to the current generation on this thread under the same request authorization.
    pub fn pool_attach(
        &self,
        name: &str,
        mask: u64,
        budget: &mut Deadline<'_>,
    ) -> RuntimeResult<MysqlPoolProxy> {
        let request = self.request()?;
        request.authorize(mask, Capability::DatabaseNetworkClockAndCrypto)?;
        budget.check()?;
        Ok(MysqlPoolProxy(Pool::attach(&request, name, mask)?))
    }

    /// Acquire using the host's current profile. A new login consumes its one-shot supplier.
    pub fn acquire(
        &self,
        pool: &MysqlPool,
        profile: Profile,
        ms: Option<i64>,
        mask: u64,
        budget: &mut Deadline<'_>,
    ) -> RuntimeResult<RuntimeValue> {
        let request = self.request()?;
        if !pool.0.belongs_to(&request) {
            return Err(Error::Closed.into());
        }
        let grant = pool.0.authorize(mask)?;
        let start = Instant::now();
        budget.check_host()?;
        if pool.status() != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        pool.0
            .check_target(&profile.pool_target()?, profile.auth_policy())?;
        acquire_budget(budget, start, ms)?;
        let peer = profile.target.peer;
        self.acquire_handle(|| {
            pool.0.acquire(
                mask,
                budget,
                |_, _, b| driver_budget(b, |b| Session::connect(profile, &request, grant, b)),
                |session, b| driver_budget(b, |b| session.validate(peer, b)),
            )
        })
    }

    /// Acquire through the current thread's attachment and revalidate the host's current profile.
    pub fn acquire_proxy(
        &self,
        proxy: &MysqlPoolProxy,
        profile: Profile,
        ms: Option<i64>,
        mask: u64,
        budget: &mut Deadline<'_>,
    ) -> RuntimeResult<RuntimeValue> {
        let request = self.request()?;
        if !proxy.0.belongs_to(&request) {
            return Err(Error::Closed.into());
        }
        let grant = proxy.0.authorize(mask)?;
        let start = Instant::now();
        budget.check_host()?;
        if proxy.status() != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        proxy
            .0
            .check_target(&profile.pool_target()?, profile.auth_policy())?;
        acquire_budget(budget, start, ms)?;
        let peer = profile.target.peer;
        self.acquire_handle(|| {
            proxy.0.acquire(
                mask,
                budget,
                |_, _, b| driver_budget(b, |b| Session::connect(profile, &request, grant, b)),
                |session, b| driver_budget(b, |b| session.validate(peer, b)),
            )
        })
    }

    /// Start drain, reclaim creator-context leases, and wait within the single cleanup deadline.
    pub fn pool_close(
        &self,
        pool: &MysqlPool,
        ms: Option<i64>,
        mask: u64,
        budget: &mut Deadline<'_>,
    ) -> RuntimeResult<()> {
        if !pool.0.belongs_to(&self.request()?) {
            return Err(Error::Closed.into());
        }
        pool.0.authorize(mask)?;
        if pool.status() == PoolStatus::Closed {
            return budget.check_host();
        }
        let start = Instant::now();
        let interrupted = budget.check_host().err();
        let begun = if let Some(error) = interrupted {
            Err(error)
        } else {
            budget.set_deadline(
                start
                    + Timeout::Cleanup
                        .duration(ms, None)
                        .map_err(|_| Error::InvalidOption)?,
            );
            pool.0.begin_close(mask, budget)
        };
        if let Err(mut error) = begun {
            let mut check = || Err(error.clone());
            let _ = pool.0.close(mask, &mut Deadline::new(&mut check));
            let cleanup = self
                .0
                .try_borrow_mut()
                .map_err(|_| Error::State.into())
                .and_then(|mut state| state.reclaim_pool(&pool.0, |_| Ok(())));
            if let Err(cleanup) = cleanup {
                error.push_suppressed(cleanup);
            }
            return Err(error);
        }
        let local = self
            .0
            .try_borrow_mut()
            .map_err(|_| Error::State.into())
            .and_then(|mut state| {
                state.reclaim_pool(&pool.0, |conn| {
                    driver_budget(budget, |b| conn.close(b).map_err(close_error))
                })
            });
        let closed = pool.0.close(mask, budget);
        match (local, closed) {
            (Err(cleanup), Err(mut error))
                if Interruption::has_code(error.code())
                    || error.code() == Error::Cancelled.code() =>
            {
                if error.code() != cleanup.code() {
                    error.push_suppressed(cleanup);
                }
                Err(error)
            }
            (Err(mut primary), Err(cleanup)) => {
                if primary.code() != cleanup.code() {
                    primary.push_suppressed(cleanup);
                }
                Err(primary)
            }
            (Err(error), _) | (_, Err(error)) => Err(error),
            _ => budget
                .remaining_as(Instant::now(), Error::CloseTimeout)
                .map(drop),
        }
    }
}

/// Apply the total acquire cap before joining the shared FIFO.
fn acquire_budget(budget: &mut Deadline<'_>, start: Instant, ms: Option<i64>) -> RuntimeResult<()> {
    let ms = Timeout::PoolWait
        .duration(ms, Some(5000))
        .map_err(|_| Error::InvalidOption)?;
    budget.set_deadline(start + ms);
    Ok(())
}

/// Pass the live pool cutoff to the wire while preserving the original host control error.
fn driver_budget<T>(
    budget: &mut Deadline<'_>,
    run: impl FnOnce(&mut Budget<'_>) -> Result<T>,
) -> RuntimeResult<T> {
    let deadline = budget.deadline();
    let lease = budget.lease_control();
    let mut interrupted = None;
    let mut check = || {
        if interrupted.is_some() {
            return Err(Error::Cancelled);
        }
        budget.check_host().map_err(|error| {
            interrupted = Some(error);
            Error::Cancelled
        })
    };
    let mut b = Budget::new(&mut check);
    if let Some(end) = deadline {
        b.set_deadline(end);
    }
    let result = if let Some(lease) = lease {
        run(&mut b.during_lease(lease))
    } else {
        run(&mut b)
    };
    interrupted.map_or_else(|| result.map_err(RuntimeError::from), Err)
}
