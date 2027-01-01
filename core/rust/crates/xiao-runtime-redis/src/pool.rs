//! Named Redis pools using the common FIFO and physical reservation ledger.

use std::sync::Arc;
use std::time::Instant;

use xiao_intrinsics::Capability;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime::{RuntimeError, RuntimeResult, RuntimeValue};
use xiao_runtime_db::{
    Budget, Driver, Error, Lease, Memory, Pool, PoolConfig, PoolProxy, PoolStatus, Timeout,
};

use crate::connection::Connection;
use crate::profile::Destination;
use crate::request::{Session, verify_slot, with_slot};
use crate::{RedisContext, RedisControl, RedisProfile};

/// Shared, charged config for a single pool generation. The pool key contains only the destination identity.
struct Binding {
    destination: Destination,
    _memory: Memory,
}

impl Binding {
    /// Check that the host still authorizes the profile captured at registration.
    fn check(&self) -> xiao_runtime_db::Result<()> {
        self.destination
            .profile()
            .map_or(Ok(()), RedisProfile::check)
    }
}

/// Creator of a named Redis pool. Dropping it revokes outstanding leases and closes idle sockets.
pub struct RedisPool {
    pool: Pool<Connection>,
    binding: Arc<Binding>,
}

impl RedisPool {
    /// Inspect drain state without touching a Redis socket.
    pub fn status(&self) -> PoolStatus {
        self.pool.status()
    }
}

/// Thread-local attachment to an exact Redis pool generation in the same DB request.
pub struct RedisPoolProxy(PoolProxy<Connection>);

impl RedisPoolProxy {
    /// Inspect the attached pool's state without looking up its name again.
    pub fn status(&self) -> PoolStatus {
        self.0.status()
    }
}

impl RedisContext {
    /// Register a TLS DB0 pool with a trusted profile, deferring credential retrieval and I/O to acquisition.
    pub fn pool_open(
        &self,
        name: &str,
        profile: &RedisProfile,
        capacity: Option<usize>,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<RedisPool> {
        self.authorize_network(mask)?;
        control.check()?;
        profile.check()?;
        self.register_pool(name, Destination::Tls(profile.clone()), capacity, mask)
    }

    /// Register a DB0 pool for an explicit numeric loopback fixture, without dialing.
    pub fn pool_open_local(
        &self,
        name: &str,
        host: &str,
        port: i64,
        capacity: Option<usize>,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<RedisPool> {
        self.authorize_network(mask)?;
        control.check()?;
        let destination = Destination::local(host, port, 0)?;
        self.register_pool(name, destination, capacity, mask)
    }

    /// Register the common key and share only this generation's approved backend config.
    fn register_pool(
        &self,
        name: &str,
        destination: Destination,
        capacity: Option<usize>,
        mask: u64,
    ) -> RuntimeResult<RedisPool> {
        let config = PoolConfig::new(name, Driver::Redis, destination.target(), capacity)?;
        let mut memory = self.0.db.memory(Driver::Redis);
        memory.grow(size_of::<Binding>())?;
        let binding = Arc::new(Binding {
            destination,
            _memory: memory,
        });
        let pool = Pool::open(&self.0.db, config.with_backend(binding.clone()), mask)?;
        Ok(RedisPool { pool, binding })
    }

    /// Attach to a named pool on the current thread. Dropping the proxy only detaches.
    pub fn pool_attach(
        &self,
        name: &str,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<RedisPoolProxy> {
        self.authorize_network(mask)?;
        control.check()?;
        let proxy = Pool::attach(&self.0.db, name, mask)?;
        if let Err(error) = proxy.backend::<Binding>()?.check() {
            proxy.revoke();
            return Err(error.into());
        }
        Ok(RedisPoolProxy(proxy))
    }

    /// Borrow an exclusive connection for the existing Redis operations.
    pub fn acquire(
        &self,
        pool: &RedisPool,
        ms: Option<i64>,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<RuntimeValue> {
        if !pool.pool.belongs_to(&self.0.db) {
            return Err(Error::Closed.into());
        }
        let mask = pool.pool.authorize(mask)?;
        control.check()?;
        let value = self.acquire_from(&pool.binding, ms, mask, control, |take, budget| {
            pool.pool.acquire_replacing(
                mask,
                budget,
                |_, _, budget| take.open(budget),
                |connection, budget| connection.reusable(budget, control.wake),
            )
        });
        if pool.binding.check().is_err() {
            pool.pool.revoke();
        }
        value
    }

    /// Borrow through the attached generation without transferring the proxy or lease to another thread.
    pub fn acquire_proxy(
        &self,
        proxy: &RedisPoolProxy,
        ms: Option<i64>,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<RuntimeValue> {
        if !proxy.0.belongs_to(&self.0.db) {
            return Err(Error::Closed.into());
        }
        let mask = proxy.0.authorize(mask)?;
        control.check()?;
        let binding = proxy.0.backend::<Binding>()?;
        let value = self.acquire_from(&binding, ms, mask, control, |take, budget| {
            proxy.0.acquire_replacing(
                mask,
                budget,
                |_, _, budget| take.open(budget),
                |connection, budget| connection.reusable(budget, control.wake),
            )
        });
        if binding.check().is_err() {
            proxy.0.revoke();
        }
        value
    }

    /// Put both the FIFO wait and any new physical open under the same acquire deadline.
    fn acquire_from(
        &self,
        binding: &Binding,
        ms: Option<i64>,
        mask: u64,
        control: RedisControl<'_>,
        acquire: impl FnOnce(
            &Open<'_>,
            &mut Budget<'_, Failure<RuntimeError>>,
        ) -> Result<Lease<Connection>, RuntimeError>,
    ) -> RuntimeResult<RuntimeValue> {
        let start = Instant::now();
        let mut check = || {
            control.check()?;
            binding.check()?;
            Ok(())
        };
        let mut budget = Budget::new(&mut check);
        let request = &self.0;
        let value = (|| {
            control.start(&mut budget, start, Timeout::PoolWait, ms)?;
            let take = Open {
                context: self,
                binding,
                mask,
                control,
            };
            let lease = acquire(&take, &mut budget)?;
            let handle = request.connections.reserve(request)?;
            budget.check()?;
            lease.check()?;
            with_slot::<Session, _>(&handle, |mut state| {
                state.value = Some(Session::Pooled(lease))
            })?;
            Ok(RuntimeValue::RedisConnection(handle))
        })();
        value.map_err(flatten)
    }

    /// Invalidate the handle and return a clean DB0 session to its pool.
    pub fn release(
        &self,
        value: &RuntimeValue,
        ms: Option<i64>,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<()> {
        let RuntimeValue::RedisConnection(handle) = value else {
            return Err(Error::Type.into());
        };
        verify_slot::<Session>(&self.0, handle)?;
        let mask = self.authorize_network(mask)?;
        control.check()?;
        let mut check = || control.check().map_err(Failure::Runtime);
        let mut budget = Budget::new(&mut check);
        control
            .start(&mut budget, Instant::now(), Timeout::Cleanup, ms)
            .map_err(flatten)?;
        with_slot::<Session, _>(handle, |mut state| {
            if matches!(state.value, Some(Session::Direct(_))) {
                return Err(Error::State.into());
            }
            let Some(Session::Pooled(mut lease)) = state.take() else {
                return Ok(());
            };
            lease
                .release(mask, &mut budget, |connection, budget| {
                    // The whitelist has no session mutations. An empty verified boundary proves DB0 remains clean.
                    if connection.reusable(budget, control.wake)? {
                        Ok(())
                    } else {
                        Err(Error::Io.into())
                    }
                })
                .map_err(flatten)
        })?
    }

    /// Drain the creator generation, reclaim local leases, and wait within one cutoff for attached holders.
    pub fn pool_close(
        &self,
        pool: &RedisPool,
        ms: Option<i64>,
        mask: u64,
        control: RedisControl<'_>,
    ) -> RuntimeResult<()> {
        if !pool.pool.belongs_to(&self.0.db) {
            return Err(Error::Closed.into());
        }
        let mask = pool.pool.authorize(mask)?;
        if pool.status() == PoolStatus::Closed {
            return control.check();
        }
        let mut check = || control.check().map_err(Failure::Runtime);
        let mut budget = Budget::new(&mut check);
        if let Err(mut primary) = control.check() {
            pool.pool.revoke();
            if let Err(cleanup) = self.0.connections.reclaim(&pool.pool) {
                primary.push_suppressed(cleanup);
            }
            return Err(primary);
        }
        control
            .start(&mut budget, Instant::now(), Timeout::Cleanup, ms)
            .map_err(flatten)?;
        if let Err(error) = pool.pool.begin_close(mask, &mut budget) {
            pool.pool.revoke();
            let mut primary = flatten(error);
            if let Err(cleanup) = self.0.connections.reclaim(&pool.pool) {
                primary.push_suppressed(cleanup);
            }
            return Err(primary);
        }
        let local = self.0.connections.reclaim(&pool.pool);
        let closing = pool.pool.close(mask, &mut budget).map_err(flatten);
        match (local, closing) {
            (Err(cleanup), Err(mut primary)) => {
                primary.push_suppressed(cleanup);
                Err(primary)
            }
            (Err(error), _) | (_, Err(error)) => Err(error),
            _ => {
                budget.check_host().map_err(flatten)?;
                budget
                    .remaining_as(Instant::now(), Error::CloseTimeout)
                    .map(drop)
                    .map_err(flatten)
            }
        }
    }

    /// Check the full network grant ahead of target parsing, attachment lookup and pool admission.
    fn authorize_network(&self, mask: u64) -> RuntimeResult<u64> {
        Ok(self
            .0
            .db
            .authorize(mask, Capability::DatabaseNetworkClockAndCrypto)?)
    }
}

/// Open callback shared by a creator and its attached threads.
struct Open<'a> {
    context: &'a RedisContext,
    binding: &'a Binding,
    mask: u64,
    control: RedisControl<'a>,
}

impl Open<'_> {
    /// Dial strictly within the shared pool's opening reservation.
    fn open(
        &self,
        budget: &mut Budget<'_, Failure<RuntimeError>>,
    ) -> Result<Connection, RuntimeError> {
        Connection::open(
            &self.binding.destination,
            &self.context.0.db,
            self.mask,
            budget,
            self.control.wake,
        )
    }
}

/// The Rust pool API uses RuntimeError as both the host and driver error carrier.
fn flatten(failure: Failure<RuntimeError>) -> RuntimeError {
    match failure {
        Failure::Runtime(error) | Failure::Interrupted(error) => error,
    }
}
