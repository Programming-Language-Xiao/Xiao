//! Explicit named pools with synchronous FIFO admission and no background work.

use std::any::Any;
use std::collections::VecDeque;
use std::marker::PhantomData;
use std::net::SocketAddr;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Condvar, Mutex, Weak};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use xiao_intrinsics::Capability;

use crate::host::{PhaseTracker, PoolRegistration, lock};
use crate::{
    Budget, ConnectionPermit, ConnectionPhase, DbRequest, Driver, Endpoint, Error, FileIdentity,
    Memory, Reservation, Resource, Result, Target, Timeout,
};

/// Maximum length of a request-local pool name in UTF-8 bytes.
const MAX_NAME: usize = 64;
/// Maximum number of clean physical connections retained per pool.
const MAX_IDLE: usize = 2;
/// Maximum number of outstanding FIFO tickets per pool.
const MAX_WAITERS: usize = 8;
/// Maximum sleep between host checkpoints while waiting.
const POLL: Duration = Duration::from_millis(5);

/// Normalized SQLite file mode, included in the reuse key but excluded from file accounting identity.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum FileMode {
    /// Existing read-only file.
    ReadOnly,
    /// Existing writable file.
    ReadWrite,
    /// Writable file, with creation if absent.
    Create,
}

/// Nonsecret, backend-specific pool identity. This type deliberately has no Debug representation.
#[derive(Clone, Eq, PartialEq)]
pub enum PoolTarget {
    /// Each such pool owns a single private in-memory database.
    SqliteMemory,
    /// File pool registered before its first authorized filesystem lookup.
    /// The first acquire pins the file identity for subsequent opens and reuse.
    SqliteFile {
        /// Path spelling registered by the owner and resolved by the driver at acquire.
        path: Arc<str>,
        /// Access mode.
        mode: FileMode,
        /// Optional already verified file identity.
        identity: Option<FileIdentity>,
        /// Host policy or VFS generation.
        policy: u64,
    },
    /// Network identity supplied by the host. Credential references and secrets belong to the backend.
    Network {
        /// Normalized DNS name and port.
        endpoint: Endpoint,
        /// Database or Redis logical database identity.
        database: Arc<str>,
        /// Login identity.
        user: Arc<str>,
        /// Non-reusable credential generation.
        credential_generation: u64,
        /// TLS trust and policy generation.
        tls_policy: u64,
        /// Pinned network peer, verified by the backend on each acquire.
        peer: SocketAddr,
    },
}

impl PoolTarget {
    /// Whether explicit operations on this pool require the filesystem capability.
    pub fn is_sqlite_file(&self) -> bool {
        matches!(self, Self::SqliteFile { .. })
    }
    /// Identify the capabilities required for this target kind.
    fn capability(&self) -> Capability {
        match self {
            Self::SqliteMemory => Capability::Database,
            Self::SqliteFile { .. } => Capability::DatabaseAndFilesystem,
            Self::Network { .. } => Capability::DatabaseNetworkClockAndCrypto,
        }
    }

    /// Estimate the retained identity string storage before registering the pool.
    fn storage_bytes(&self) -> usize {
        match self {
            Self::SqliteMemory => 0,
            Self::SqliteFile { path, .. } => path.len(),
            Self::Network {
                endpoint,
                database,
                user,
                ..
            } => endpoint
                .host_bytes()
                .saturating_add(database.len())
                .saturating_add(user.len()),
        }
    }

    /// Return the accounting identity known before acquisition.
    fn target(&self) -> Option<Target> {
        match self {
            Self::SqliteMemory => None,
            Self::SqliteFile { identity, .. } => identity.map(Target::SqliteFile),
            Self::Network { endpoint, .. } => Some(Target::Network(endpoint.clone())),
        }
    }
}

/// Pool key and capacity. The request and creating thread are added at registration.
pub struct PoolConfig {
    name: Arc<str>,
    driver: Driver,
    target: PoolTarget,
    capacity: usize,
    auth_policy: u8,
    backend: Option<Arc<dyn Any + Send + Sync>>,
}

impl PoolConfig {
    /// Validate a pool name, driver/target combination and capacity. Private SQLite memory uses one slot.
    pub fn new(
        name: &str,
        driver: Driver,
        target: PoolTarget,
        capacity: Option<usize>,
    ) -> Result<Self> {
        let memory = matches!(target, PoolTarget::SqliteMemory);
        let capacity = capacity.unwrap_or(if memory { 1 } else { 2 });
        if name.is_empty()
            || name.len() > MAX_NAME
            || name.contains('\0')
            || !(1..=4).contains(&capacity)
            || (memory && capacity != 1)
            || ((driver == Driver::Sqlite) == matches!(target, PoolTarget::Network { .. }))
        {
            return Err(Error::Invalid);
        }
        Ok(Self {
            name: name.into(),
            driver,
            target,
            capacity,
            auth_policy: 0,
            backend: None,
        })
    }

    /// Include the driver's authentication mode in its immutable reuse identity.
    pub fn with_auth_policy(mut self, auth_policy: u8) -> Self {
        self.auth_policy = auth_policy;
        self
    }

    /// Compare a current host-approved profile with the registered identity.
    fn check_target(&self, target: &PoolTarget, auth_policy: u8) -> Result<()> {
        if self.target != *target || self.auth_policy != auth_policy {
            return Err(Error::TargetDenied);
        }
        Ok(())
    }

    /// Keep a driver-owned configuration reference with this exact pool generation.
    /// The driver accounts for its storage and revalidates it before using the backend.
    pub fn with_backend(mut self, backend: Arc<dyn Any + Send + Sync>) -> Self {
        self.backend = Some(backend);
        self
    }
}

#[derive(Clone, Copy)]
/// Reuse caps for idle time, physical age and completed business calls.
struct Lifetime {
    idle: Duration,
    physical: Option<Duration>,
    calls: Option<usize>,
}

impl Lifetime {
    /// Look up the approved reuse caps for a backend.
    fn for_driver(driver: Driver) -> Self {
        let (idle, physical, calls) = match driver {
            Driver::Sqlite => (30, None, None),
            Driver::Postgres => (5, Some(60), Some(32)),
            Driver::Redis => (5, Some(30), Some(128)),
            Driver::Mysql => (10, Some(90), None),
        };
        Self {
            idle: Duration::from_secs(idle),
            physical: physical.map(Duration::from_secs),
            calls,
        }
    }
}

/// Logical pool state. A timed-out drain stays in Draining until the underlying resources are gone.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum PoolStatus {
    /// New work may acquire leases.
    Open,
    /// New acquisitions are rejected while existing work releases its physical slots.
    Draining,
    /// All pool-owned resources and tickets have been retired.
    Closed,
}

/// The backend drops before its physical reservation returns capacity.
struct Physical<T> {
    value: T,
    permit: ConnectionPermit,
    expires: Option<Instant>,
    calls: usize,
}

impl<T> Physical<T> {
    /// Check both reuse-age limits while holding the idle slot lock.
    fn idle_expired(&self, now: Instant, since: Instant, limit: Duration) -> bool {
        now.duration_since(since) >= limit || self.expires.is_some_and(|end| now >= end)
    }
}

/// An occupied slot holds idle data or tracks an opening, leased or retiring connection.
struct Slot<T> {
    // Only the thread that owns the value can reset or destroy it.
    idle: Option<(Physical<T>, Instant)>,
    holder: Option<ThreadId>,
    control: Option<PhaseTracker>,
}

/// Serialized admission, FIFO tickets and accounting for one pool generation.
struct State<T> {
    slots: [Option<Slot<T>>; 4],
    queue: VecDeque<u64>,
    next_ticket: u64,
    status: PoolStatus,
    drain_end: Option<Instant>,
    revoked: bool,
    target: Option<Target>,
    registration: Option<(Reservation, Arc<()>)>,
}

/// Pool state shared by the creating thread and its authorized attachments.
struct Inner<T> {
    request: DbRequest,
    config: PoolConfig,
    lifetime: Lifetime,
    state: Mutex<State<T>>,
    changed: Condvar,
    cutoff: Arc<Mutex<Option<Instant>>>,
    _memory: Memory,
}

impl<T> Inner<T> {
    /// Stop a pool generation immediately when its backend policy changes.
    fn retire(&self) {
        self.begin_drain(Instant::now());
        self.revoke();
        self.evict(true);
    }

    /// Observe the live drain cutoff during opening or cleanup.
    fn drain_control(&self) -> LeaseControl {
        LeaseControl {
            drain: self.cutoff.clone(),
            physical: None,
            active: None,
        }
    }

    /// Complete drain only when all physical slots and waiting tickets are gone.
    fn finish(&self, state: &mut State<T>) {
        if state.status == PoolStatus::Draining
            && state.queue.is_empty()
            && state.slots.iter().all(Option::is_none)
        {
            state.status = PoolStatus::Closed;
            state.registration.take();
        }
        self.changed.notify_all();
    }

    /// Stop new admission and shorten the pool lifetime without touching any backend.
    fn begin_drain(&self, end: Instant) {
        let mut state = lock(&self.state);
        if state.status == PoolStatus::Open {
            state.status = PoolStatus::Draining;
            state.drain_end = Some(end);
        } else if let Some(previous) = state.drain_end {
            state.drain_end = Some(previous.min(end));
        }
        let mut cutoff = lock(&self.cutoff);
        *cutoff = (*cutoff).into_iter().chain(state.drain_end).min();
        self.finish(&mut state);
    }

    /// Mark all remaining physical slots isolated and wake waiters.
    fn revoke(&self) {
        let mut state = lock(&self.state);
        state.revoked = true;
        let mut cutoff = lock(&self.cutoff);
        let now = Instant::now();
        *cutoff = Some(cutoff.map_or(now, |end| end.min(now)));
        drop(cutoff);
        for slot in state.slots.iter().flatten() {
            if let Some(phase) = &slot.control {
                let _ = phase.transition(ConnectionPhase::Isolated);
            }
        }
        self.changed.notify_all();
    }

    /// Remove expired or draining idle sessions and close them outside the state lock.
    fn evict(&self, draining: bool) {
        // Leave each physical slot occupied until its destructor returns.
        loop {
            let mut state = lock(&self.state);
            let now = Instant::now();
            let retired = state
                .slots
                .iter_mut()
                .enumerate()
                .find_map(|(index, slot)| {
                    let slot = slot.as_mut()?;
                    let (physical, since) = slot.idle.as_ref()?;
                    (draining || physical.idle_expired(now, *since, self.lifetime.idle)).then(
                        || {
                            slot.holder = Some(thread::current().id());
                            (index, slot.idle.take().expect("selected idle entry").0)
                        },
                    )
                });
            drop(state);
            let Some((index, mut physical)) = retired else {
                break;
            };
            let _slot = RetiringSlot { pool: self, index };
            let _ = physical.permit.transition(ConnectionPhase::Closing);
            drop(physical);
        }
    }

    /// Return a completed slot after its physical destructor has finished.
    fn free(&self, index: usize) {
        let mut state = lock(&self.state);
        state.slots[index] = None;
        self.finish(&mut state);
    }
}

/// Complete physical slot retirement when the backend destructor returns or unwinds.
struct RetiringSlot<'a, T> {
    pool: &'a Inner<T>,
    index: usize,
}

impl<T> Drop for RetiringSlot<'_, T> {
    /// Make the slot available after the destructor releases its connection permit.
    fn drop(&mut self) {
        self.pool.free(self.index);
    }
}

/// Thread-local pool creator. Use same-request attachment to obtain a proxy on a different thread.
pub struct Pool<T> {
    inner: Arc<Inner<T>>,
    owner: ThreadId,
    _local: PhantomData<Rc<()>>,
}

/// A thread-local attachment. Dropping it disconnects the proxy without draining the pool.
pub struct PoolProxy<T> {
    inner: Weak<Inner<T>>,
    request: DbRequest,
    capability: Capability,
    _permit: Reservation,
    _memory: Memory,
    _local: PhantomData<Rc<()>>,
}

impl<T: Send + 'static> Pool<T> {
    /// Register a named pool without running any backend initialization or I/O.
    pub fn open(request: &DbRequest, config: PoolConfig, mask: u64) -> Result<Self> {
        request.authorize(mask, config.target.capability())?;
        let mut registry = request.pools();
        registry.retain(|_, entry| entry.live.strong_count() != 0);
        if registry.contains_key(&config.name) {
            return Err(Error::State);
        }
        let permit = request.reserve(config.driver, Resource::Pool)?;
        let mut memory = request.memory(config.driver);
        memory.grow(size_of::<Inner<T>>())?;
        memory.grow_items(MAX_WAITERS, size_of::<u64>())?;
        memory.grow(config.name.len())?;
        memory.grow(config.target.storage_bytes())?;
        registry.try_reserve(1).map_err(|_| Error::Allocation)?;
        let mut queue = VecDeque::new();
        queue
            .try_reserve_exact(MAX_WAITERS)
            .map_err(|_| Error::Allocation)?;
        let live = Arc::new(());
        let target = config.target.target();
        let inner = Arc::new(Inner {
            request: request.clone(),
            lifetime: Lifetime::for_driver(config.driver),
            config,
            state: Mutex::new(State {
                slots: std::array::from_fn(|_| None),
                queue,
                next_ticket: 0,
                status: PoolStatus::Open,
                drain_end: None,
                revoked: false,
                target,
                registration: Some((permit, live.clone())),
            }),
            changed: Condvar::new(),
            cutoff: Arc::new(Mutex::new(None)),
            _memory: memory,
        });
        let erased: Arc<dyn std::any::Any + Send + Sync> = inner.clone();
        registry.insert(
            inner.config.name.clone(),
            PoolRegistration {
                pool: Arc::downgrade(&erased),
                live: Arc::downgrade(&live),
            },
        );
        Ok(Self {
            inner,
            owner: thread::current().id(),
            _local: PhantomData,
        })
    }

    /// Attach by request-local name on the current thread, with a fresh authorization check.
    pub fn attach(request: &DbRequest, name: &str, mask: u64) -> Result<PoolProxy<T>> {
        request.authorize(mask, Capability::Database)?;
        if name.is_empty() || name.len() > MAX_NAME || name.contains('\0') {
            return Err(Error::Invalid);
        }
        let pool = request
            .pools()
            .get(name)
            .and_then(|entry| entry.pool.upgrade())
            .ok_or(Error::PoolClosed)?;
        let inner = pool.downcast::<Inner<T>>().map_err(|_| Error::State)?;
        let capability = inner.config.target.capability();
        request.authorize(mask, capability)?;
        let state = lock(&inner.state);
        if state.status != PoolStatus::Open {
            return Err(Error::PoolClosed);
        }
        let permit = request.reserve(inner.config.driver, Resource::Proxy)?;
        let mut memory = request.memory(inner.config.driver);
        memory.grow(size_of::<PoolProxy<T>>())?;
        Ok(PoolProxy {
            inner: Arc::downgrade(&inner),
            request: request.clone(),
            capability,
            _permit: permit,
            _memory: memory,
            _local: PhantomData,
        })
    }

    /// Acquire on the creator thread. The open and validation callbacks run outside the pool lock.
    pub fn acquire<E: From<Error>>(
        &self,
        mask: u64,
        budget: &mut Budget<'_, E>,
        open: impl FnOnce(
            &PoolTarget,
            &mut ConnectionPermit,
            &mut Budget<'_, E>,
        ) -> std::result::Result<T, E>,
        validate: impl FnOnce(&T, &mut Budget<'_, E>) -> std::result::Result<(), E>,
    ) -> std::result::Result<Lease<T>, E> {
        self.acquire_replacing(mask, budget, open, |value, budget| {
            validate(value, budget).map(|()| true)
        })
    }

    /// Preserve the admitted slot while replacing an idle backend found stale before any command.
    pub fn acquire_replacing<E: From<Error>>(
        &self,
        mask: u64,
        budget: &mut Budget<'_, E>,
        open: impl FnOnce(
            &PoolTarget,
            &mut ConnectionPermit,
            &mut Budget<'_, E>,
        ) -> std::result::Result<T, E>,
        validate: impl FnOnce(&mut T, &mut Budget<'_, E>) -> std::result::Result<bool, E>,
    ) -> std::result::Result<Lease<T>, E> {
        acquire(&self.inner, mask, budget, open, validate)
    }
}

impl<T> Pool<T> {
    /// Registered nonsecret target identity.
    pub fn target(&self) -> &PoolTarget {
        &self.inner.config.target
    }
    /// Check the current host-approved target and authentication mode against the registered pool.
    pub fn check_target(&self, target: &PoolTarget, auth_policy: u8) -> Result<()> {
        self.inner.config.check_target(target, auth_policy)
    }
    /// Check whether this pool belongs to the supplied request.
    pub fn belongs_to(&self, request: &DbRequest) -> bool {
        self.inner.request.same_request(request)
    }

    /// Check the full pool capability for an operation on the creator's handle.
    pub fn authorize(&self, mask: u64) -> Result<u64> {
        self.inner
            .request
            .authorize(mask, self.inner.config.target.capability())
    }

    /// Check identity against a lease issued by this particular pool instance.
    pub fn owns(&self, lease: &Lease<T>) -> bool {
        Arc::ptr_eq(&self.inner, &lease.pool)
    }

    /// Inspect open, draining or closed state without touching the backend.
    pub fn status(&self) -> PoolStatus {
        lock(&self.inner.state).status
    }

    /// Retire this generation immediately after the trusted backend revokes its target policy.
    pub fn revoke(&self) {
        self.inner.begin_drain(Instant::now());
        self.inner.revoke();
        self.inner.evict(true);
    }

    /// Revoke this generation and retire its idle connections after a target policy change.
    pub fn retire(&self, mask: u64) -> Result<()> {
        self.authorize(mask)?;
        self.inner.retire();
        Ok(())
    }

    /// Start rejecting acquisitions. The caller can now retire its own leases before closing the pool.
    pub fn begin_close<E: From<Error>>(
        &self,
        mask: u64,
        budget: &mut Budget<'_, E>,
    ) -> std::result::Result<(), E> {
        self.authorize(mask)?;
        budget.check_host()?;
        budget.bound(Timeout::Cleanup, None)?;
        let end = budget.deadline().expect("bounded cleanup");
        self.inner.begin_drain(end);
        Ok(())
    }

    /// Drain an authorized pool synchronously. A deadline revokes remaining leases and retains the physical charges.
    pub fn close<E: From<Error>>(
        &self,
        mask: u64,
        budget: &mut Budget<'_, E>,
    ) -> std::result::Result<(), E> {
        self.authorize(mask)?;
        if let Err(error) = budget.check_host() {
            self.inner.begin_drain(Instant::now());
            self.inner.revoke();
            self.inner.evict(true);
            return Err(error);
        }
        budget.bound(Timeout::Cleanup, None)?;
        if self.status() == PoolStatus::Closed {
            return Ok(());
        }
        self.inner
            .begin_drain(budget.deadline().expect("bounded cleanup"));
        self.inner.evict(true);
        loop {
            if let Err(error) = budget.check_host() {
                self.inner.revoke();
                return Err(error);
            }
            let state = lock(&self.inner.state);
            let now = Instant::now();
            let end = state.drain_end.expect("drain has a deadline");
            if state.status == PoolStatus::Closed {
                return Ok(());
            }
            let self_held = state
                .slots
                .iter()
                .flatten()
                .any(|slot| slot.holder == Some(self.owner));
            if state.revoked || self_held || now >= end {
                drop(state);
                self.inner.revoke();
                return Err(Error::CloseTimeout.into());
            }
            let _ = self
                .inner
                .changed
                .wait_timeout(state, (end - now).min(POLL));
        }
    }
}

impl<T> Drop for Pool<T> {
    /// Revoke the creator generation and retire idle sessions on owner drop.
    fn drop(&mut self) {
        self.revoke();
    }
}

impl<T> PoolProxy<T> {
    /// Check the current host-approved target against this attachment's immutable identity.
    pub fn check_target(&self, target: &PoolTarget, auth_policy: u8) -> Result<()> {
        let pool = self.inner.upgrade().ok_or(Error::PoolClosed)?;
        pool.config.check_target(target, auth_policy)
    }

    /// Retire the attached generation when the backend observes a revoked target policy.
    pub fn revoke(&self) {
        if let Some(inner) = self.inner.upgrade() {
            inner.begin_drain(Instant::now());
            inner.revoke();
            inner.evict(true);
        }
    }
    /// Get the authorized attachment's driver configuration, without looking up the pool name again.
    pub fn backend<B: Any + Send + Sync>(&self) -> Result<Arc<B>> {
        self.inner
            .upgrade()
            .ok_or(Error::PoolClosed)?
            .config
            .backend
            .as_ref()
            .and_then(|backend| backend.clone().downcast::<B>().ok())
            .ok_or(Error::Internal)
    }

    /// Inspect the state of the attached generation without borrowing its backend.
    pub fn status(&self) -> PoolStatus {
        self.inner
            .upgrade()
            .map_or(PoolStatus::Closed, |pool| lock(&pool.state).status)
    }

    /// Whether this proxy shares the supplied request's authorization and quota origin.
    pub fn belongs_to(&self, request: &DbRequest) -> bool {
        self.request.same_request(request)
    }

    /// Whether this proxy refers to a SQLite file.
    pub fn is_sqlite_file(&self) -> bool {
        self.capability == Capability::DatabaseAndFilesystem
    }
    /// Check the full capability for this proxy's registered target.
    pub fn authorize(&self, mask: u64) -> Result<u64> {
        self.request.authorize(mask, self.capability)
    }

    /// Revoke the attached generation after discovering a target policy change.
    pub fn retire(&self, mask: u64) -> Result<()> {
        self.authorize(mask)?;
        if let Some(pool) = self.inner.upgrade() {
            pool.retire();
        }
        Ok(())
    }

    /// Acquire from an attached thread after rechecking request and call authority.
    pub fn acquire<E: From<Error>>(
        &self,
        mask: u64,
        budget: &mut Budget<'_, E>,
        open: impl FnOnce(
            &PoolTarget,
            &mut ConnectionPermit,
            &mut Budget<'_, E>,
        ) -> std::result::Result<T, E>,
        validate: impl FnOnce(&T, &mut Budget<'_, E>) -> std::result::Result<(), E>,
    ) -> std::result::Result<Lease<T>, E> {
        self.acquire_replacing(mask, budget, open, |value, budget| {
            validate(value, budget).map(|()| true)
        })
    }

    /// Replace a stale idle backend within the admitted slot of this attachment.
    pub fn acquire_replacing<E: From<Error>>(
        &self,
        mask: u64,
        budget: &mut Budget<'_, E>,
        open: impl FnOnce(
            &PoolTarget,
            &mut ConnectionPermit,
            &mut Budget<'_, E>,
        ) -> std::result::Result<T, E>,
        validate: impl FnOnce(&mut T, &mut Budget<'_, E>) -> std::result::Result<bool, E>,
    ) -> std::result::Result<Lease<T>, E> {
        self.authorize(mask)?;
        budget.check_host()?;
        let inner = self.inner.upgrade().ok_or(Error::PoolClosed)?;
        acquire(&inner, mask, budget, open, validate)
    }
}

/// RAII wait registration that removes itself on every unsuccessful exit.
struct Ticket<'a, T> {
    pool: &'a Inner<T>,
    queued: Option<(u64, Reservation)>,
}

impl<T> Ticket<'_, T> {
    /// Remove the ticket under the pool lock before any other borrower can proceed.
    fn remove(&mut self, state: &mut State<T>) {
        if let Some((id, permit)) = self.queued.take() {
            state.queue.retain(|&queued| queued != id);
            drop(permit);
            self.pool.finish(state);
        }
    }
}

impl<T> Drop for Ticket<'_, T> {
    /// Cancel a still-enqueued acquisition when control exits the waiting scope.
    fn drop(&mut self) {
        if self.queued.is_some() {
            self.remove(&mut lock(&self.pool.state));
        }
    }
}

/// Admit the FIFO head and perform backend open or validation after releasing the pool lock.
fn acquire<T, E: From<Error>>(
    pool: &Arc<Inner<T>>,
    mask: u64,
    budget: &mut Budget<'_, E>,
    open: impl FnOnce(
        &PoolTarget,
        &mut ConnectionPermit,
        &mut Budget<'_, E>,
    ) -> std::result::Result<T, E>,
    validate: impl FnOnce(&mut T, &mut Budget<'_, E>) -> std::result::Result<bool, E>,
) -> std::result::Result<Lease<T>, E> {
    pool.request
        .authorize(mask, pool.config.target.capability())?;
    budget.check_host()?;
    budget.bound(
        Timeout::PoolWait,
        (pool.config.driver == Driver::Mysql).then_some(5000),
    )?;
    let mut ticket = Ticket { pool, queued: None };
    let owner = thread::current().id();
    let (mut lease, target) = loop {
        budget.check_host()?;
        let expires = if ticket.queued.is_some() {
            Error::PoolTimeout
        } else {
            Error::Timeout
        };
        {
            let state = lock(&pool.state);
            if state.status != PoolStatus::Open {
                return Err(Error::PoolClosed.into());
            }
            if holds_admission(pool, &state, owner) {
                return Err(Error::PoolBusy.into());
            }
            budget.remaining_as(Instant::now(), expires)?;
        }
        pool.evict(false);
        budget.check_host()?;
        let mut state = lock(&pool.state);
        if state.status != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        if holds_admission(pool, &state, owner) {
            return Err(Error::PoolBusy.into());
        }
        let left = budget.remaining_as(Instant::now(), expires)?;
        let at_front = state.queue.front().copied() == ticket.queued.as_ref().map(|(id, _)| *id);
        if at_front {
            let pinning = needs_file_identity(pool, &state);
            let slots = &mut state.slots[..pool.config.capacity];
            let available = slots
                .iter()
                .position(|slot| slot.as_ref().is_some_and(|s| s.idle.is_some()))
                .or_else(|| {
                    if pinning && slots.iter().any(Option::is_some) {
                        return None;
                    }
                    slots.iter().position(Option::is_none)
                });
            if let Some(index) = available {
                let slot = slots[index].get_or_insert(Slot {
                    idle: None,
                    holder: None,
                    control: None,
                });
                if slot.idle.as_ref().is_some_and(|(physical, since)| {
                    physical.idle_expired(Instant::now(), *since, pool.lifetime.idle)
                }) {
                    drop(state);
                    continue;
                }
                slot.holder = Some(owner);
                let physical = slot.idle.take().map(|(physical, _)| physical);
                ticket.remove(&mut state);
                break (
                    Lease {
                        pool: pool.clone(),
                        index: Some(index),
                        physical,
                        active: Arc::new(AtomicBool::new(true)),
                        _local: PhantomData,
                    },
                    state.target.clone(),
                );
            }
        }
        if ticket.queued.is_none() {
            if state.queue.len() >= MAX_WAITERS {
                return Err(Error::Limit.into());
            }
            let permit = pool.request.reserve(pool.config.driver, Resource::Waiter)?;
            state.next_ticket = state.next_ticket.checked_add(1).ok_or(Error::Limit)?;
            let id = state.next_ticket;
            state.queue.push_back(id);
            ticket.queued = Some((id, permit));
        }
        let _ = pool.changed.wait_timeout(state, left.min(POLL));
    };
    let mut budget = budget.during_lease(lease.control());
    if let Some(physical) = &mut lease.physical {
        physical.permit.transition(ConnectionPhase::Leased)?;
        budget.check()?;
        let validated = validate(&mut physical.value, &mut budget);
        budget.check_host()?;
        if lock(&pool.state).status != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        budget.check()?;
        if !validated? {
            let mut stale = lease.physical.take().expect("validated idle slot");
            let _ = stale.permit.transition(ConnectionPhase::Closing);
            drop(stale);
            budget.watch_lease(lease.control());
        }
    }
    if lease.physical.is_none() {
        let mut permit = pool.request.connection(pool.config.driver, target)?;
        let started = Instant::now();
        budget.shorten(started + Timeout::Connect.duration(None, None)?);
        {
            let mut state = lock(&pool.state);
            if state.status != PoolStatus::Open {
                return Err(Error::PoolClosed.into());
            }
            state.slots[lease.index.expect("reserved index")]
                .as_mut()
                .expect("reserved slot")
                .control = Some(permit.tracker());
        }
        budget.check()?;
        let opened = open(&pool.config.target, &mut permit, &mut budget);
        budget.check_host()?;
        if lock(&pool.state).status != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        budget.check()?;
        let value = opened?;
        permit.transition(ConnectionPhase::Leased)?;
        lease.physical = Some(Physical {
            value,
            permit,
            expires: pool.lifetime.physical.map(|age| started + age),
            calls: 0,
        });
    }
    budget.check_host()?;
    {
        let mut state = lock(&pool.state);
        if state.status != PoolStatus::Open {
            return Err(Error::PoolClosed.into());
        }
        budget.remaining_as(Instant::now(), Error::Timeout)?;
        let physical = lease.physical.as_ref().ok_or(Error::Internal)?;
        if physical.expires.is_some_and(|end| Instant::now() >= end) {
            return Err(Error::Closed.into());
        }
        let actual = physical.permit.target();
        if let Some(expected) = &state.target {
            if actual != Some(expected) {
                return Err(Error::TargetDenied.into());
            }
        } else if needs_file_identity(pool, &state) {
            state.target = Some(
                actual
                    .filter(|target| matches!(target, Target::SqliteFile(_)))
                    .cloned()
                    .ok_or(Error::TargetDenied)?,
            );
            pool.changed.notify_all();
        }
    }
    Ok(lease)
}

/// Allow just one opening until the first admitted SQLite file identity is fixed.
fn needs_file_identity<T>(pool: &Inner<T>, state: &State<T>) -> bool {
    pool.config.target.is_sqlite_file() && state.target.is_none()
}

/// Detect a wait whose slots, or whose first file open, are all held by this thread.
fn holds_admission<T>(pool: &Inner<T>, state: &State<T>, owner: ThreadId) -> bool {
    let slots = &state.slots[..pool.config.capacity];
    let owned = |slot: &Option<Slot<T>>| slot.as_ref().is_some_and(|s| s.holder == Some(owner));
    slots.iter().all(owned) || (needs_file_identity(pool, state) && slots.iter().any(owned))
}

/// An exclusive, thread-local lease. Dropping it directly evicts its connection.
pub struct Lease<T> {
    pool: Arc<Inner<T>>,
    index: Option<usize>,
    physical: Option<Physical<T>>,
    active: Arc<AtomicBool>,
    _local: PhantomData<Rc<()>>,
}

impl<T> Lease<T> {
    /// Inspect backend ownership metadata without starting an operation.
    pub fn value(&self) -> Option<&T> {
        self.physical.as_ref().map(|physical| &physical.value)
    }

    /// Access local state, such as bindings, under the database grant and lease cutoff.
    pub fn local_operation(&mut self, mask: u64) -> Result<&mut T> {
        self.pool.request.authorize(mask, Capability::Database)?;
        self.check()?;
        Ok(&mut self.physical.as_mut().ok_or(Error::Closed)?.value)
    }

    /// Obtain a checkpoint that can be used by a driver callback during the current operation.
    pub fn control(&self) -> LeaseControl {
        LeaseControl {
            physical: self.physical.as_ref().and_then(|physical| physical.expires),
            active: Some(self.active.clone()),
            ..self.pool.drain_control()
        }
    }
    /// Return the authorized backend and count one business call against its physical lifetime.
    pub fn operation(&mut self, mask: u64) -> Result<&mut T> {
        self.pool
            .request
            .authorize(mask, self.pool.config.target.capability())?;
        self.check()?;
        let physical = self.physical.as_mut().ok_or(Error::Closed)?;
        if let Some(max) = self.pool.lifetime.calls {
            if physical.calls >= max {
                return Err(Error::Closed);
            }
            physical.calls += 1;
        }
        Ok(&mut physical.value)
    }

    /// Check revocation and enclosing physical/drain deadlines without incrementing the call count.
    pub fn check(&self) -> Result<()> {
        let state = lock(&self.pool.state);
        let physical = self.physical.as_ref().ok_or(Error::Closed)?;
        if state.revoked || state.drain_end.is_some_and(|end| Instant::now() >= end) {
            return Err(Error::PoolClosed);
        }
        if physical.expires.is_some_and(|end| Instant::now() >= end) {
            return Err(Error::Closed);
        }
        Ok(())
    }

    /// Obtain the earlier of the drain and physical lifetime cutoffs, when present.
    pub fn deadline(&self) -> Option<Instant> {
        lock(&self.pool.state)
            .drain_end
            .into_iter()
            .chain(self.physical.as_ref().and_then(|physical| physical.expires))
            .min()
    }

    /// Return a clean connection after the caller invalidates dependent handles and resets the session.
    /// Dropping during reset, an error or an expired deadline evicts instead.
    pub fn release<E: From<Error>>(
        &mut self,
        mask: u64,
        budget: &mut Budget<'_, E>,
        reset: impl FnOnce(&mut T, &mut Budget<'_, E>) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        self.pool
            .request
            .authorize(mask, self.pool.config.target.capability())?;
        let returning = Returning(self);
        let result = returning.0.release_inner(budget, reset);
        drop(returning);
        result
    }

    /// Reclaim a lease on behalf of the request that created it, using the creation grant.
    pub fn reclaim<E: From<Error>>(
        mut self,
        budget: &mut Budget<'_, E>,
        reset: impl FnOnce(&mut T, &mut Budget<'_, E>) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        let result = self.release_inner(budget, reset);
        drop(self);
        result
    }

    /// Reset under the cleanup cutoff and publish an idle session only on clean completion.
    fn release_inner<E: From<Error>>(
        &mut self,
        budget: &mut Budget<'_, E>,
        reset: impl FnOnce(&mut T, &mut Budget<'_, E>) -> std::result::Result<(), E>,
    ) -> std::result::Result<(), E> {
        budget.check_host()?;
        budget.bound(Timeout::Cleanup, None)?;
        if let Some(end) = lock(&self.pool.state).drain_end {
            budget.shorten(end);
        }
        budget.remaining_as(Instant::now(), Error::CloseTimeout)?;
        self.active.store(false, Ordering::Release);
        let physical = self.physical.as_mut().ok_or(Error::Closed)?;
        physical.permit.transition(ConnectionPhase::Closing)?;
        let mut budget = budget.during_lease(self.pool.drain_control());
        if let Some(expires) = physical.expires {
            budget.shorten(expires);
        }
        let reset_result = reset(&mut physical.value, &mut budget);
        budget.check_host()?;
        budget.remaining_as(Instant::now(), Error::CloseTimeout)?;
        reset_result?;
        self.pool.evict(false);
        budget.check_host()?;
        budget.remaining_as(Instant::now(), Error::CloseTimeout)?;
        let mut state = lock(&self.pool.state);
        let now = Instant::now();
        budget.remaining_as(now, Error::CloseTimeout)?;
        let idle = state
            .slots
            .iter()
            .flatten()
            .filter(|slot| slot.idle.is_some())
            .count();
        let reusable = state.status == PoolStatus::Open
            && idle < MAX_IDLE
            && physical.expires.is_none_or(|end| now < end)
            && self
                .pool
                .lifetime
                .calls
                .is_none_or(|max| physical.calls < max);
        if reusable && physical.permit.transition(ConnectionPhase::Idle).is_ok() {
            let slot = state.slots[self.index.take().expect("held index")]
                .as_mut()
                .expect("held slot");
            slot.idle = Some((self.physical.take().expect("clean connection"), now));
            slot.holder = None;
            self.pool.changed.notify_all();
        }
        Ok(())
    }
    /// Invalidate the lease and drop the backend before releasing its pool slot.
    fn retire(&mut self) {
        self.active.store(false, Ordering::Release);
        let Some(index) = self.index.take() else {
            return;
        };
        let _slot = RetiringSlot {
            pool: &self.pool,
            index,
        };
        if let Some(mut physical) = self.physical.take() {
            let _ = physical.permit.transition(ConnectionPhase::Closing);
            drop(physical);
        }
    }
}

/// Retire a borrowed lease when explicit return fails or unwinds.
struct Returning<'a, T>(&'a mut Lease<T>);

impl<T> Drop for Returning<'_, T> {
    /// Evict unless release successfully transferred ownership to the idle slot.
    fn drop(&mut self) {
        self.0.retire();
    }
}

impl<T> Drop for Lease<T> {
    /// Evict an abandoned lease and release its physical and pool charges.
    fn drop(&mut self) {
        self.retire();
    }
}

/// Deadline and revocation signal that can be consulted without retaining the backend or its lease.
#[derive(Clone)]
pub struct LeaseControl {
    drain: Arc<Mutex<Option<Instant>>>,
    physical: Option<Instant>,
    active: Option<Arc<AtomicBool>>,
}

impl LeaseControl {
    /// Read the earliest physical or live drain cutoff.
    pub(crate) fn deadline(&self) -> Option<Instant> {
        (*lock(&self.drain)).into_iter().chain(self.physical).min()
    }

    /// Reject operations that have passed the drain cutoff or the physical lifetime.
    pub fn check(&self) -> Result<()> {
        let now = Instant::now();
        if self
            .active
            .as_ref()
            .is_some_and(|active| !active.load(Ordering::Acquire))
        {
            return Err(Error::Closed);
        }
        if lock(&self.drain).is_some_and(|end| now >= end) {
            return Err(Error::PoolClosed);
        }
        if self.physical.is_some_and(|end| now >= end) {
            return Err(Error::Closed);
        }
        Ok(())
    }
}

#[cfg(test)]
/// Lifecycle and concurrency tests with an isolated request ledger.
mod tests {
    use super::*;
    use crate::{Budget, DbHost, Driver, Error, PoolConfig, PoolTarget};
    use xiao_intrinsics::CAPABILITY_DATABASE;

    /// Obtain an operation budget whose host checkpoint always permits progress.
    fn budget<T>(test: impl FnOnce(&mut Budget<'_, Error>) -> T) -> T {
        test(&mut Budget::new(&mut || Ok(())))
    }

    #[test]
    /// Verify immediate self-wait rejection and capacity recovery after eviction.
    fn bounded_pool_rejects_self_wait_and_reuses_after_drop() {
        let host = DbHost::isolated();
        let request = host.request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, Some(1)).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let mut lease = budget(|budget| {
            pool.acquire(
                CAPABILITY_DATABASE,
                budget,
                |_target, _permit, _budget| Ok::<_, Error>(7_u32),
                |_value, _budget| Ok::<_, Error>(()),
            )
        })
        .unwrap();
        let error = match budget(|budget| {
            pool.acquire(
                CAPABILITY_DATABASE,
                budget,
                |_target, _permit, _budget| Ok::<_, Error>(8_u32),
                |_value, _budget| Ok::<_, Error>(()),
            )
        }) {
            Ok(_) => panic!("self-held pool acquisition unexpectedly succeeded"),
            Err(error) => error,
        };
        assert_eq!(error, Error::PoolBusy);
        assert_eq!(*lease.operation(CAPABILITY_DATABASE).unwrap(), 7);
        drop(lease);
        let mut lease = budget(|budget| {
            pool.acquire(
                CAPABILITY_DATABASE,
                budget,
                |_target, _permit, _budget| Ok::<_, Error>(9_u32),
                |_value, _budget| Ok::<_, Error>(()),
            )
        })
        .unwrap();
        assert_eq!(*lease.operation(CAPABILITY_DATABASE).unwrap(), 9);
        drop(lease);
    }

    #[test]
    /// Check that drain rejects new work and reaches Closed after the leases retire.
    fn drain_rejects_new_work_and_close_finishes_without_a_worker() {
        let host = DbHost::isolated();
        let request = host.request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let lease = budget(|budget| {
            pool.acquire(
                CAPABILITY_DATABASE,
                budget,
                |_target, _permit, _budget| Ok::<_, Error>(1_u8),
                |_value, _budget| Ok::<_, Error>(()),
            )
        })
        .unwrap();
        assert_eq!(
            budget(|budget| pool.begin_close(CAPABILITY_DATABASE, budget)),
            Ok(())
        );
        assert_eq!(pool.status(), PoolStatus::Draining);
        let error = match budget(|budget| {
            pool.acquire(
                CAPABILITY_DATABASE,
                budget,
                |_target, _permit, _budget| Ok::<_, Error>(2_u8),
                |_value, _budget| Ok::<_, Error>(()),
            )
        }) {
            Ok(_) => panic!("acquire succeeded after drain"),
            Err(error) => error,
        };
        assert_eq!(error, Error::PoolClosed);
        drop(lease);
        assert_eq!(pool.status(), PoolStatus::Closed);
        assert_eq!(
            budget(|budget| pool.close(CAPABILITY_DATABASE, budget)),
            Ok(())
        );
        assert_eq!(
            budget(|budget| pool.close(CAPABILITY_DATABASE, budget)),
            Ok(())
        );
        assert_eq!(pool.status(), PoolStatus::Closed);
    }

    #[test]
    /// Check public naming and nonsecret network identity inputs.
    fn key_and_target_validation_never_store_credentials() {
        assert!(PoolConfig::new("x\0", Driver::Sqlite, PoolTarget::SqliteMemory, None).is_err());
        assert!(
            PoolConfig::new(
                "net",
                Driver::Postgres,
                PoolTarget::Network {
                    endpoint: Endpoint::new("db.example", 5432).unwrap(),
                    database: "app".into(),
                    user: "xiao".into(),
                    credential_generation: 4,
                    tls_policy: 2,
                    peer: "127.0.0.1:5432".parse().unwrap(),
                },
                Some(4),
            )
            .is_ok()
        );
        assert!(Endpoint::new("bad name", 5432).is_err());
    }

    #[test]
    /// Check capacity limits and the four live registration slots on a request.
    fn capacity_and_registration_limits_are_recoverable() {
        let file = PoolTarget::SqliteFile {
            path: "main.db".into(),
            mode: FileMode::ReadWrite,
            identity: None,
            policy: 1,
        };
        for capacity in [1, 3, 4] {
            assert!(PoolConfig::new("file", Driver::Sqlite, file.clone(), Some(capacity)).is_ok());
        }
        for capacity in [0, 5, usize::MAX] {
            assert_eq!(
                PoolConfig::new("file", Driver::Sqlite, file.clone(), Some(capacity)).err(),
                Some(Error::Invalid)
            );
        }
        let request = DbHost::isolated().request(CAPABILITY_DATABASE).unwrap();
        let open = |name| {
            Pool::<()>::open(
                &request,
                PoolConfig::new(name, Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
                CAPABILITY_DATABASE,
            )
        };
        let mut held: Vec<_> = ["a", "b", "c", "d"]
            .into_iter()
            .map(|name| open(name).unwrap())
            .collect();
        assert_eq!(open("e").err(), Some(Error::Limit));
        drop(held.pop());
        assert!(open("e").is_ok());
    }

    /// Wait for a deterministic queue insertion before letting the next worker start.
    fn wait_for_queue<T>(pool: &Pool<T>, expected: usize) {
        let end = Instant::now() + Duration::from_secs(3);
        while lock(&pool.inner.state).queue.len() != expected {
            assert!(Instant::now() < end, "waiter did not reach the pool queue");
            thread::sleep(Duration::from_millis(1));
        }
    }

    #[test]
    /// Cancel the head ticket and verify that surviving same-request proxies acquire in order.
    fn cancelling_the_head_preserves_fifo_and_releases_the_ticket() {
        let request = DbHost::isolated().request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let held = budget(|budget| {
            pool.acquire(CAPABILITY_DATABASE, budget, |_, _, _| Ok(()), |_, _| Ok(()))
        })
        .unwrap();
        let head_cancel = Arc::new(AtomicBool::new(false));
        let (tx, rx) = std::sync::mpsc::channel();
        thread::scope(|scope| {
            for id in 0..3 {
                let tx = tx.clone();
                let request = request.clone();
                let cancel = head_cancel.clone();
                scope.spawn(move || {
                    let proxy =
                        Pool::<()>::attach(&request, "sqlite", CAPABILITY_DATABASE).unwrap();
                    let mut check = || {
                        if id == 0 && cancel.load(Ordering::Acquire) {
                            Err(Error::Cancelled)
                        } else {
                            Ok(())
                        }
                    };
                    let mut budget = Budget::new(&mut check);
                    budget.start(5000, 10_000, Error::Invalid).unwrap();
                    let lease = proxy.acquire(
                        CAPABILITY_DATABASE,
                        &mut budget,
                        |_, _, _| Ok(()),
                        |_, _| Ok(()),
                    );
                    tx.send((id, lease.as_ref().map(|_| ()).map_err(|&error| error)))
                        .unwrap();
                });
                wait_for_queue(&pool, id + 1);
            }
            head_cancel.store(true, Ordering::Release);
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(3)).unwrap(),
                (0, Err(Error::Cancelled))
            );
            assert_eq!(lock(&pool.inner.state).queue.len(), 2);
            drop(held);
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(3)).unwrap(),
                (1, Ok(()))
            );
            assert_eq!(
                rx.recv_timeout(Duration::from_secs(3)).unwrap(),
                (2, Ok(()))
            );
        });
        assert!(lock(&pool.inner.state).queue.is_empty());
    }

    #[test]
    /// Check reuse after reset, expiry on next acquire, and eviction on a failed reset.
    fn a_failed_reset_or_old_idle_session_cannot_be_reused() {
        let request = DbHost::isolated().request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let acquire = |value| {
            budget(|budget| {
                pool.acquire(
                    CAPABILITY_DATABASE,
                    budget,
                    |_, _, _| Ok(value),
                    |_, _| Ok(()),
                )
            })
            .unwrap()
        };
        let mut lease = acquire(1);
        let control = lease.control();
        budget(|budget| {
            lease.release(CAPABILITY_DATABASE, budget, |value, _| {
                *value = 2;
                Ok(())
            })
        })
        .unwrap();
        assert_eq!(control.check(), Err(Error::Closed));

        let mut lease = acquire(3);
        assert_eq!(*lease.operation(CAPABILITY_DATABASE).unwrap(), 2);
        assert_eq!(
            budget(|budget| lease.release(CAPABILITY_DATABASE, budget, |_, _| Err(Error::Io))),
            Err(Error::Io)
        );
        let mut lease = acquire(4);
        assert_eq!(*lease.operation(CAPABILITY_DATABASE).unwrap(), 4);
        budget(|budget| lease.release(CAPABILITY_DATABASE, budget, |_, _| Ok(()))).unwrap();
        {
            let mut state = lock(&pool.inner.state);
            let (_, since) = state.slots[0].as_mut().unwrap().idle.as_mut().unwrap();
            *since = Instant::now() - pool.inner.lifetime.idle;
        }
        let mut lease = acquire(5);
        assert_eq!(*lease.operation(CAPABILITY_DATABASE).unwrap(), 5);
    }

    #[test]
    /// Test that a creator-held lease gets revoked rather than blocking the thread that must return it.
    fn self_held_close_leaves_the_slot_charged_until_release() {
        let request = DbHost::isolated().request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let mut lease = budget(|budget| {
            pool.acquire(CAPABILITY_DATABASE, budget, |_, _, _| Ok(()), |_, _| Ok(()))
        })
        .unwrap();
        let control = lease.control();
        assert_eq!(
            budget(|budget| pool.close(CAPABILITY_DATABASE, budget)),
            Err(Error::CloseTimeout)
        );
        assert_eq!(pool.status(), PoolStatus::Draining);
        assert_eq!(lease.operation(CAPABILITY_DATABASE), Err(Error::PoolClosed));
        budget(|budget| pool.begin_close(CAPABILITY_DATABASE, budget)).unwrap();
        assert_eq!(control.check(), Err(Error::PoolClosed));
        let others: Vec<_> = (0..7)
            .map(|_| request.connection(Driver::Sqlite, None).unwrap())
            .collect();
        assert_eq!(
            request.connection(Driver::Sqlite, None).err(),
            Some(Error::Limit)
        );
        drop(lease);
        assert_eq!(pool.status(), PoolStatus::Closed);
        drop(request.connection(Driver::Sqlite, None).unwrap());
        drop(others);
    }

    #[test]
    /// A returning lease cannot expose a backend after its reset callback unwinds.
    fn a_panicking_reset_retires_the_lease() {
        let request = DbHost::isolated().request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let acquire = |value| {
            budget(|b| pool.acquire(CAPABILITY_DATABASE, b, |_, _, _| Ok(value), |_, _| Ok(())))
                .unwrap()
        };
        let mut lease = acquire(1);
        let reset = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            budget(|b| lease.release(CAPABILITY_DATABASE, b, |_, _| panic!("reset failure")))
        }));
        assert!(reset.is_err());
        assert_eq!(lease.operation(CAPABILITY_DATABASE), Err(Error::Closed));
        let mut lease = acquire(2);
        assert_eq!(*lease.operation(CAPABILITY_DATABASE).unwrap(), 2);
    }

    #[test]
    /// A drain cutoff reaches an opening backend and its slot stays charged through destruction.
    fn drain_interrupts_an_opening_backend_and_keeps_its_charge() {
        use std::sync::mpsc::{Receiver, Sender, channel};

        struct Backend(Sender<()>, Receiver<()>);
        impl Drop for Backend {
            /// Hold the destructor until the test checks the physical quota.
            fn drop(&mut self) {
                self.0.send(()).unwrap();
                self.1.recv_timeout(Duration::from_secs(3)).unwrap();
            }
        }

        let request = DbHost::isolated().request(CAPABILITY_DATABASE).unwrap();
        let pool = Pool::<Backend>::open(
            &request,
            PoolConfig::new("sqlite", Driver::Sqlite, PoolTarget::SqliteMemory, None).unwrap(),
            CAPABILITY_DATABASE,
        )
        .unwrap();
        let (opening, opened) = channel();
        let (inspect, inspect_now) = channel();
        let (checked, check_result) = channel();
        let (destroying, destroying_now) = channel();
        let (destroy, destroy_now) = channel();
        thread::scope(|scope| {
            let worker_request = request.clone();
            let worker = scope.spawn(move || {
                let proxy = Pool::<Backend>::attach(&worker_request, "sqlite", CAPABILITY_DATABASE)
                    .unwrap();
                budget(|budget| {
                    proxy.acquire(
                        CAPABILITY_DATABASE,
                        budget,
                        |_, _, budget| {
                            opening.send(()).unwrap();
                            inspect_now.recv_timeout(Duration::from_secs(3)).unwrap();
                            checked.send(budget.check()).unwrap();
                            Ok(Backend(destroying, destroy_now))
                        },
                        |_, _| Ok(()),
                    )
                })
                .err()
            });
            opened.recv_timeout(Duration::from_secs(3)).unwrap();
            assert_eq!(
                budget(|budget| {
                    budget.start(10, 2000, Error::Invalid)?;
                    pool.close(CAPABILITY_DATABASE, budget)
                }),
                Err(Error::CloseTimeout)
            );
            inspect.send(()).unwrap();
            let control = check_result.recv_timeout(Duration::from_secs(3)).unwrap();
            destroying_now.recv_timeout(Duration::from_secs(3)).unwrap();
            let slots: Vec<_> = (0..7)
                .map(|_| request.connection(Driver::Sqlite, None).unwrap())
                .collect();
            assert_eq!(
                request.connection(Driver::Sqlite, None).err(),
                Some(Error::Limit)
            );
            destroy.send(()).unwrap();
            assert_eq!(worker.join().unwrap(), Some(Error::PoolClosed));
            assert_eq!(control, Err(Error::PoolClosed));
            assert_eq!(pool.status(), PoolStatus::Closed);
            assert!(request.connection(Driver::Sqlite, None).is_ok());
            drop(slots);
        });
    }
}
