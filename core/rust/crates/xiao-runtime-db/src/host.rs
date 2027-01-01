//! Shared accounting for the process and its DB requests.

use std::any::Any;
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, MutexGuard, Weak};

use xiao_intrinsics::Capability;

use crate::{DbContext, Error, Result};

/// Common controlled DB memory ceilings, in bytes.
pub const REQUEST_MEMORY: usize = 32 * 1024 * 1024;
/// Shared process-wide ceiling across all DB drivers.
pub const PROCESS_MEMORY: usize = 128 * 1024 * 1024;

/// Backend identity used to partition per-driver quotas.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Driver {
    /// SQLite file or private memory database.
    Sqlite,
    /// PostgreSQL.
    Postgres,
    /// Redis.
    Redis,
    /// MySQL.
    Mysql,
}

/// A canonical endpoint. Its hostname also participates in the cross-port limit.
#[derive(Clone, Eq, Hash, PartialEq)]
pub struct Endpoint {
    host: Arc<str>,
    port: u16,
}

impl Endpoint {
    /// Length of the canonical host retained by a network pool key, in bytes.
    pub(super) fn host_len(&self) -> usize {
        self.host.len()
    }

    /// Normalize an ASCII DNS name or numeric test address and validate its port.
    /// The backend still enforces its TLS name and peer policy.
    pub fn new(host: &str, port: u16) -> Result<Self> {
        if port == 0 || host.is_empty() || host.len() > 253 {
            return Err(Error::InvalidOption);
        }
        let host = if let Ok(ip) = host.parse::<IpAddr>() {
            ip.to_canonical().to_string()
        } else {
            if !host.split('.').all(|label| {
                (1..=63).contains(&label.len())
                    && !label.starts_with('-')
                    && !label.ends_with('-')
                    && label
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b == b'-')
            }) {
                return Err(Error::InvalidOption);
            }
            host.to_ascii_lowercase()
        };
        Ok(Self {
            host: host.into(),
            port,
        })
    }

    /// Length of the retained canonical DNS name or numeric test address.
    pub(super) fn host_bytes(&self) -> usize {
        self.host.len()
    }
}

/// Stable filesystem identity used for SQLite accounting across path aliases and open modes.
#[derive(Clone, Copy, Eq, Hash, PartialEq)]
pub struct FileIdentity {
    /// Filesystem or volume identifier.
    pub volume: u64,
    /// Inode or platform file identifier within the volume.
    pub file: u128,
}

/// Canonical accounting unit for an external target.
#[derive(Clone, Eq, Hash, PartialEq)]
pub enum Target {
    /// Canonical host and port, independent of the database, login or credential generation.
    Network(Endpoint),
    /// File identity, independent of its path or open mode.
    SqliteFile(FileIdentity),
}

/// Public resource reservation classes.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum Resource {
    /// Registered pool including one being drained.
    Pool,
    /// Enqueued acquire ticket.
    Waiter,
    /// A same-request pool attachment.
    Proxy,
    /// A parameter handle.
    Parameter,
    /// An in-construction or detached materialized result.
    Result,
    /// An in-flight PostgreSQL business operation.
    PostgresOperation,
    /// A PostgreSQL socket, including resolver and wakeup sockets.
    PostgresSocket,
    /// A concurrent DB resolver operation.
    Dns,
}

#[derive(Clone, Copy, Eq, PartialEq)]
/// Ledger bucket used for counts and driver-specific ceilings.
enum Charge {
    Resource(Resource),
    Connection,
    Memory,
}

impl Charge {
    /// Find the fixed-size counter shared by request and process totals.
    fn index(self) -> usize {
        match self {
            Self::Resource(resource) => resource as usize,
            Self::Connection => 8,
            Self::Memory => 9,
        }
    }

    // (request total, process total, per-driver request, per-driver process).
    /// Return the public and driver caps in request/process order.
    fn limits(self, driver: Driver) -> (usize, usize, usize, usize) {
        use Resource::*;
        let unlimited = usize::MAX;
        match self {
            Self::Resource(Pool) => (
                4,
                16,
                unlimited,
                if driver == Driver::Postgres { 8 } else { 16 },
            ),
            Self::Resource(Waiter) => (unlimited, 32, unlimited, unlimited),
            Self::Resource(Proxy) => (32, unlimited, unlimited, unlimited),
            Self::Resource(Parameter) => (16, unlimited, unlimited, unlimited),
            Self::Resource(Result) => (
                8,
                32,
                match driver {
                    Driver::Postgres => 4,
                    Driver::Mysql => 2,
                    _ => 8,
                },
                unlimited,
            ),
            Self::Resource(PostgresOperation) => (unlimited, 8, unlimited, unlimited),
            Self::Resource(PostgresSocket) => (unlimited, 64, unlimited, unlimited),
            Self::Resource(Dns) => (unlimited, 4, unlimited, unlimited),
            // The shared contract allows eight PostgreSQL physical connections per
            // request.  The old vertical slice used four here, which made the
            // driver-specific quota stricter than the approved host ledger and
            // meant a PG request could never exercise the common N-1/N/N+1
            // boundary.
            Self::Connection => (8, 32, 8, if driver == Driver::Mysql { 8 } else { 16 }),
            Self::Memory => (
                REQUEST_MEMORY,
                PROCESS_MEMORY,
                if matches!(driver, Driver::Postgres | Driver::Redis) {
                    16 * 1024 * 1024
                } else {
                    REQUEST_MEMORY
                },
                PROCESS_MEMORY,
            ),
        }
    }
}

#[derive(Default)]
/// Counts for one request or the entire process, including physical phases.
struct Counts {
    total: [usize; 10],
    driver: [[usize; 10]; 4],
    connection: [usize; 6],
}

impl Counts {
    /// Test both the total bucket and the driver bucket before making a change.
    fn fits(
        &self,
        kind: Charge,
        driver: Driver,
        additional: usize,
        total: usize,
        per_driver: usize,
    ) -> bool {
        let index = kind.index();
        fits(self.total[index], additional, total)
            && fits(self.driver[driver as usize][index], additional, per_driver)
    }

    /// Apply a charge after both counters have been checked.
    fn add(&mut self, kind: Charge, driver: Driver, amount: usize) {
        self.total[kind.index()] += amount;
        self.driver[driver as usize][kind.index()] += amount;
    }

    /// Return a previously admitted charge without touching any other bucket.
    fn subtract(&mut self, kind: Charge, driver: Driver, amount: usize) {
        self.total[kind.index()] -= amount;
        self.driver[driver as usize][kind.index()] -= amount;
    }
}

/// Check that the requested addition fits the inclusive cap without wrapping.
fn fits(used: usize, additional: usize, limit: usize) -> bool {
    used.checked_add(additional).is_some_and(|sum| sum <= limit)
}

#[derive(Default)]
/// Combined DB resource state protected by a single admission lock.
struct Ledger {
    process: Counts,
    requests: HashMap<u64, Counts>,
    targets: HashMap<Target, usize>,
    hosts: HashMap<Arc<str>, usize>,
}

impl Ledger {
    /// Reserve a resource atomically against global, per-request and driver limits.
    fn add(&mut self, id: u64, driver: Driver, kind: Charge, amount: usize) -> Result<()> {
        let (request_total, process_total, driver_request, driver_process) = kind.limits(driver);
        if !fits(0, amount, request_total.min(driver_request))
            || !self
                .process
                .fits(kind, driver, amount, process_total, driver_process)
            || self
                .requests
                .get(&id)
                .is_some_and(|r| !r.fits(kind, driver, amount, request_total, driver_request))
        {
            return Err(Error::Limit);
        }
        if !self.requests.contains_key(&id) {
            self.requests
                .try_reserve(1)
                .map_err(|_| Error::Allocation)?;
        }
        self.requests
            .entry(id)
            .or_default()
            .add(kind, driver, amount);
        self.process.add(kind, driver, amount);
        Ok(())
    }

    /// Release both the request and process charges and erase an empty request record.
    fn subtract(&mut self, id: u64, driver: Driver, kind: Charge, amount: usize) {
        let request = self
            .requests
            .get_mut(&id)
            .expect("live reservation has a request");
        request.subtract(kind, driver, amount);
        if request.total.iter().all(|&count| count == 0) {
            self.requests.remove(&id);
        }
        self.process.subtract(kind, driver, amount);
    }

    /// Charge a canonical endpoint or file and the enclosing host when applicable.
    fn pin(&mut self, target: &Target) -> Result<()> {
        let max = match target {
            Target::Network(_) => 8,
            Target::SqliteFile(_) => 4,
        };
        if self.targets.get(target).copied().unwrap_or(0) >= max {
            return Err(Error::Limit);
        }
        if !self.targets.contains_key(target) {
            self.targets.try_reserve(1).map_err(|_| Error::Allocation)?;
        }
        if let Target::Network(e) = target {
            if !self.hosts.contains_key(&e.host) {
                self.hosts.try_reserve(1).map_err(|_| Error::Allocation)?;
            }
            let count = self.hosts.entry(e.host.clone()).or_default();
            if *count >= 4 {
                return Err(Error::Limit);
            }
            *count += 1;
        }
        *self.targets.entry(target.clone()).or_default() += 1;
        Ok(())
    }

    /// Move a physical reservation between buckets, checking the global idle cap.
    fn change_phase(
        &mut self,
        id: u64,
        old: Option<ConnectionPhase>,
        new: Option<ConnectionPhase>,
    ) -> Result<()> {
        if old == new {
            return Ok(());
        }
        if new == Some(ConnectionPhase::Idle)
            && self.process.connection[ConnectionPhase::Idle as usize] >= 8
        {
            return Err(Error::Limit);
        }
        let request = self
            .requests
            .get_mut(&id)
            .expect("physical reservation has a request");
        for counts in [&mut self.process.connection, &mut request.connection] {
            if let Some(old) = old {
                counts[old as usize] -= 1;
            }
            if let Some(new) = new {
                counts[new as usize] += 1;
            }
        }
        Ok(())
    }
}

/// Release a target or host count and remove its key at zero.
fn unpin<K: Eq + std::hash::Hash>(map: &mut HashMap<K, usize>, key: &K) {
    let count = map.get_mut(key).expect("charged target");
    *count -= 1;
    if *count == 0 {
        map.remove(key);
    }
}

/// Read or clean up DB state even when a prior caller unwound with the mutex held.
pub(super) fn lock<T>(mutex: &Mutex<T>) -> MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Shared DB admission state. Production drivers use the same process instance.
pub struct DbHost {
    ledger: Mutex<Ledger>,
    next_request: AtomicU64,
}

impl DbHost {
    /// Initialize zeroed accounting and a source of unique request identities.
    fn new() -> Self {
        Self {
            ledger: Mutex::new(Ledger::default()),
            next_request: AtomicU64::new(1),
        }
    }

    /// Get the common process ledger.
    pub fn global() -> &'static Self {
        /// The one process-wide DB ledger used by linked components.
        static HOST: LazyLock<DbHost> = LazyLock::new(DbHost::new);
        &HOST
    }

    /// Register a request with its immutable host grant. Clone its accounting identity for same-request proxies.
    pub fn request(&'static self, granted: u64) -> Result<DbRequest> {
        let context = DbContext::new(granted)?;
        let id = self
            .next_request
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |id| id.checked_add(1))
            .map_err(|_| Error::Limit)?;
        Ok(DbRequest(Arc::new(Request {
            host: self,
            id,
            context,
            pools: Mutex::default(),
        })))
    }

    #[cfg(test)]
    /// Give each boundary test its own ledger for exact counts.
    pub(super) fn isolated() -> &'static Self {
        Box::leak(Box::new(Self::new()))
    }
}

/// Request-local names have weak references to their live pool generation.
pub(super) type Registry = HashMap<Arc<str>, PoolRegistration>;

/// Keep a weak reference to a pool and its active registry token.
pub(super) struct PoolRegistration {
    pub(super) pool: Weak<dyn Any + Send + Sync>,
    pub(super) live: Weak<()>,
}

/// Request identity, immutable authorization and names owned by the host.
struct Request {
    host: &'static DbHost,
    id: u64,
    context: DbContext,
    pools: Mutex<Registry>,
}

/// Request identity, authorization ceiling and charging scope for all of its backends.
#[derive(Clone)]
pub struct DbRequest(Arc<Request>);

impl DbRequest {
    /// Test whether two handles refer to the same host request.
    pub fn same_request(&self, other: &Self) -> bool {
        Arc::ptr_eq(&self.0, &other.0)
    }
    /// Check a call mask against the immutable request grant in the required capability order.
    pub fn authorize(&self, mask: u64, capability: Capability) -> Result<u64> {
        self.0.context.check(mask, capability)
    }

    /// Lock the names of pools within this request.
    pub(super) fn pools(&self) -> MutexGuard<'_, Registry> {
        lock(&self.0.pools)
    }

    /// Reserve one handle or an ancillary operation slot before using the resource.
    pub fn reserve(&self, driver: Driver, resource: Resource) -> Result<Reservation> {
        let mut reservation = Reservation::new(self, driver, Charge::Resource(resource));
        reservation.add(1)?;
        Ok(reservation)
    }

    /// Create a DB-owned byte accounting scope, initially empty.
    pub fn memory(&self, driver: Driver) -> Memory {
        Memory(Reservation::new(self, driver, Charge::Memory))
    }

    /// Reserve physical capacity before open, including optional known target admission.
    /// A driver that must resolve a file identity can pin it before opening the database.
    pub fn connection(&self, driver: Driver, target: Option<Target>) -> Result<ConnectionPermit> {
        let mut reservation = Reservation::new(self, driver, Charge::Connection);
        {
            let mut ledger = lock(&self.0.host.ledger);
            ledger.add(self.0.id, driver, Charge::Connection, 1)?;
            if let Some(target) = &target {
                if let Err(error) = ledger.pin(target) {
                    ledger.subtract(self.0.id, driver, Charge::Connection, 1);
                    return Err(error);
                }
            }
            ledger.change_phase(self.0.id, None, Some(ConnectionPhase::Opening))?;
            reservation.amount = 1;
        }
        Ok(ConnectionPermit {
            reservation,
            target,
            phase: PhaseTracker(
                self.clone(),
                Arc::new(Mutex::new(Some(ConnectionPhase::Opening))),
            ),
        })
    }
}

/// An accounted resource. Drop only after the underlying resource has been released.
#[must_use]
pub struct Reservation {
    request: DbRequest,
    driver: Driver,
    kind: Charge,
    amount: usize,
}

impl Reservation {
    /// Construct an empty resource permit before attempting admission.
    fn new(request: &DbRequest, driver: Driver, kind: Charge) -> Self {
        Self {
            request: request.clone(),
            driver,
            kind,
            amount: 0,
        }
    }

    /// Apply an admitted increment to the permit, retaining its count on failure.
    fn add(&mut self, amount: usize) -> Result<()> {
        if amount != 0 {
            let request = &self.request.0;
            lock(&request.host.ledger).add(request.id, self.driver, self.kind, amount)?;
            self.amount += amount;
        }
        Ok(())
    }

    /// Return charges only after the owner has freed the resource.
    fn release(&mut self, amount: usize) {
        if amount != 0 {
            assert!(amount <= self.amount);
            let request = &self.request.0;
            lock(&request.host.ledger).subtract(request.id, self.driver, self.kind, amount);
            self.amount -= amount;
        }
    }
}

impl Drop for Reservation {
    /// Return the remainder of an incomplete or completed reservation.
    fn drop(&mut self) {
        self.release(self.amount);
    }
}

/// Private bytes reserved for a driver. Keep through all copies and drop after destruction or transfer to Xiao.
#[must_use]
pub struct Memory(Reservation);

impl Memory {
    /// Charge bytes before an allocation or copy, preserving the old charge on error.
    pub fn grow(&mut self, bytes: usize) -> Result<()> {
        self.0.add(bytes)
    }

    /// Check the allocation size without wrapping, then reserve it.
    pub fn grow_items(&mut self, count: usize, size: usize) -> Result<()> {
        self.grow(count.checked_mul(size).ok_or(Error::Limit)?)
    }

    /// Release part of an existing reservation after discarding that storage.
    pub fn shrink(&mut self, bytes: usize) {
        self.0.release(bytes);
    }

    /// Merge two reservations from the same request and backend after transferring ownership.
    pub fn absorb(&mut self, mut other: Self) {
        assert!(self.0.request.same_request(&other.0.request) && self.0.driver == other.0.driver);
        self.0.amount += std::mem::take(&mut other.0.amount);
    }

    /// Grow a vector already charged here (or initially empty), keeping both buffers charged during reallocation.
    pub fn reserve_vec<T>(&mut self, vec: &mut Vec<T>, capacity: usize) -> Result<()> {
        let old = vec.capacity();
        if capacity <= old {
            return Ok(());
        }
        let size = size_of::<T>();
        let old_bytes = old.checked_mul(size).ok_or(Error::Limit)?;
        let new_bytes = capacity.checked_mul(size).ok_or(Error::Limit)?;
        if old_bytes > self.0.amount {
            return Err(Error::Internal);
        }
        self.grow(new_bytes)?;
        if vec.try_reserve_exact(capacity - vec.len()).is_err() {
            self.shrink(new_bytes);
            return Err(Error::Allocation);
        }
        self.shrink(old_bytes);
        Ok(())
    }
}

/// Distinct physical capacity charges during a connection's lifetime.
#[derive(Clone, Copy, Eq, PartialEq)]
pub enum ConnectionPhase {
    /// Reserved or being opened.
    Opening,
    /// Exclusively leased or directly connected.
    Leased,
    /// Eligible for reuse without further allocation.
    Idle,
    /// In reset or physical close.
    Closing,
    /// Revoked while an in-flight backend still owns the physical resource.
    Isolated,
    /// A separately authorized control connection.
    Control,
}

/// One physical connection slot, including time spent opening, idle or in cleanup.
#[must_use]
pub struct ConnectionPermit {
    reservation: Reservation,
    target: Option<Target>,
    phase: PhaseTracker,
}

#[derive(Clone)]
/// Shared physical phase control used by the pool when revoking an in-flight slot.
pub(super) struct PhaseTracker(DbRequest, Arc<Mutex<Option<ConnectionPhase>>>);

impl PhaseTracker {
    /// Move a live permit to its next accounting phase, keeping isolation sticky.
    pub(super) fn transition(&self, next: ConnectionPhase) -> Result<()> {
        let mut phase = lock(&self.1);
        let Some(old) = *phase else { return Ok(()) };
        if old == ConnectionPhase::Isolated && next != old {
            return Err(Error::PoolClosed);
        }
        let request = &self.0.0;
        lock(&request.host.ledger).change_phase(request.id, Some(old), Some(next))?;
        *phase = Some(next);
        Ok(())
    }
}

impl ConnectionPermit {
    /// Create a driver-owned byte scope sharing this connection's request ledger.
    pub fn memory(&self, driver: Driver) -> Memory {
        self.reservation.request.memory(driver)
    }

    /// The identity currently charged for the connection.
    pub fn target(&self) -> Option<&Target> {
        self.target.as_ref()
    }
    /// Charge the resolved target before opening it, or confirm that the target has not changed.
    pub fn pin(&mut self, target: Target) -> Result<()> {
        if let Some(pinned) = &self.target {
            return if *pinned == target {
                Ok(())
            } else {
                Err(Error::TargetDenied)
            };
        }
        lock(&self.reservation.request.0.host.ledger).pin(&target)?;
        self.target = Some(target);
        Ok(())
    }

    /// Reclassify the slot without allowing another connection to take its place.
    pub fn transition(&mut self, phase: ConnectionPhase) -> Result<()> {
        self.phase.transition(phase)
    }

    /// Borrow an accounting handle that can mark this connection isolated during drain.
    pub(super) fn tracker(&self) -> PhaseTracker {
        self.phase.clone()
    }
}

impl Drop for ConnectionPermit {
    /// Release connection identity and phase counts before its total reservation drops.
    fn drop(&mut self) {
        let mut phase = lock(&self.phase.1);
        let request = &self.reservation.request.0;
        let mut ledger = lock(&request.host.ledger);
        if let Some(target) = &self.target {
            if let Target::Network(endpoint) = target {
                unpin(&mut ledger.hosts, &endpoint.host);
            }
            unpin(&mut ledger.targets, target);
        }
        ledger
            .change_phase(request.id, phase.take(), None)
            .expect("leaving a phase cannot exhaust capacity");
    }
}

#[cfg(test)]
/// Exercise the exact request, driver, target and process admission boundaries.
mod tests {
    use super::*;

    #[test]
    /// Test cross-driver totals, overflow rejection and release after cancellation/cleanup.
    fn memory_reservations_combine_driver_and_process_limits() {
        let host = DbHost::isolated();
        let request = host.request(0).unwrap();
        let mut vector_memory = request.memory(Driver::Mysql);
        let mut values = Vec::<u64>::new();
        assert_eq!(
            vector_memory.reserve_vec(&mut values, usize::MAX),
            Err(Error::Limit)
        );
        vector_memory.grow(1).unwrap();
        drop(vector_memory);

        let mut pg = request.memory(Driver::Postgres);
        assert_eq!(pg.grow_items(usize::MAX, 2), Err(Error::Limit));
        pg.grow(REQUEST_MEMORY / 2).unwrap();
        assert_eq!(pg.grow(1), Err(Error::Limit));
        let mut sqlite = request.memory(Driver::Sqlite);
        sqlite.grow(REQUEST_MEMORY / 2).unwrap();
        assert_eq!(sqlite.grow(1), Err(Error::Limit));

        let others: Vec<_> = (0..3)
            .map(|_| {
                let mut memory = host.request(0).unwrap().memory(Driver::Mysql);
                memory.grow(REQUEST_MEMORY).unwrap();
                memory
            })
            .collect();
        let mut other = host.request(0).unwrap().memory(Driver::Redis);
        assert_eq!(other.grow(1), Err(Error::Limit));
        drop(others);
        other.grow(1).unwrap();
        drop(pg);
        sqlite.grow(1).unwrap();
    }

    #[test]
    /// Count opening, idle and isolated connections against the same physical target and totals.
    fn opening_and_isolated_slots_remain_charged() {
        let host = DbHost::isolated();
        let request = host.request(0).unwrap();
        let target = Target::SqliteFile(FileIdentity { volume: 5, file: 8 });
        let mut slots: Vec<_> = (0..4)
            .map(|_| {
                request
                    .connection(Driver::Sqlite, Some(target.clone()))
                    .unwrap()
            })
            .collect();
        slots[0].transition(ConnectionPhase::Isolated).unwrap();
        slots[1].transition(ConnectionPhase::Idle).unwrap();
        assert_eq!(
            request
                .connection(Driver::Sqlite, Some(target.clone()))
                .err(),
            Some(Error::Limit)
        );
        {
            let ledger = lock(&host.ledger);
            assert_eq!(ledger.process.connection, [2, 0, 1, 0, 1, 0]);
        }
        drop(slots.remove(0));
        drop(request.connection(Driver::Sqlite, Some(target)).unwrap());
        drop(slots);
        assert!(lock(&host.ledger).requests.is_empty());
    }

    #[test]
    /// Fold canonical host names across ports and enforce the independent handle caps.
    fn target_aliases_and_results_share_their_caps() {
        let host = DbHost::isolated();
        let request = host.request(0).unwrap();
        let connections: Vec<_> = (5432..5436)
            .map(|port| {
                let target = Target::Network(Endpoint::new("DB.Example", port).unwrap());
                request.connection(Driver::Postgres, Some(target)).unwrap()
            })
            .collect();
        let target = Target::Network(Endpoint::new("db.example", 4321).unwrap());
        assert_eq!(
            request
                .connection(Driver::Mysql, Some(target.clone()))
                .err(),
            Some(Error::Limit)
        );
        drop(connections);
        drop(request.connection(Driver::Mysql, Some(target)).unwrap());

        let pg: Vec<_> = (0..4)
            .map(|_| request.reserve(Driver::Postgres, Resource::Result).unwrap())
            .collect();
        assert_eq!(
            request.reserve(Driver::Postgres, Resource::Result).err(),
            Some(Error::Limit)
        );
        let mysql: Vec<_> = (0..2)
            .map(|_| request.reserve(Driver::Mysql, Resource::Result).unwrap())
            .collect();
        assert_eq!(
            request.reserve(Driver::Mysql, Resource::Result).err(),
            Some(Error::Limit)
        );
        let redis: Vec<_> = (0..2)
            .map(|_| request.reserve(Driver::Redis, Resource::Result).unwrap())
            .collect();
        assert_eq!(
            request.reserve(Driver::Redis, Resource::Result).err(),
            Some(Error::Limit)
        );
        drop((pg, mysql, redis));
        drop(request.reserve(Driver::Redis, Resource::Result).unwrap());
    }

    #[test]
    /// PostgreSQL uses the common eight-connection request boundary and its
    /// shared in-flight operation/socket buckets.
    fn postgres_request_and_operation_boundaries() {
        let host = DbHost::isolated();
        let request = host.request(0).unwrap();
        let targets: Vec<_> = (0..8)
            .map(|port| Target::Network(Endpoint::new(&format!("pg{port}.example"), 5432).unwrap()))
            .collect();
        let connections: Vec<_> = targets
            .iter()
            .map(|target| {
                request
                    .connection(Driver::Postgres, Some(target.clone()))
                    .unwrap()
            })
            .collect();
        assert_eq!(
            request
                .connection(Driver::Postgres, Some(targets[0].clone()))
                .err(),
            Some(Error::Limit)
        );
        let operations: Vec<_> = (0..8)
            .map(|_| {
                request
                    .reserve(Driver::Postgres, Resource::PostgresOperation)
                    .unwrap()
            })
            .collect();
        assert_eq!(
            request
                .reserve(Driver::Postgres, Resource::PostgresOperation)
                .err(),
            Some(Error::Limit)
        );
        let sockets: Vec<_> = (0..64)
            .map(|_| {
                request
                    .reserve(Driver::Postgres, Resource::PostgresSocket)
                    .unwrap()
            })
            .collect();
        assert_eq!(
            request
                .reserve(Driver::Postgres, Resource::PostgresSocket)
                .err(),
            Some(Error::Limit)
        );
        drop((connections, operations, sockets));
        assert!(
            request
                .connection(Driver::Postgres, Some(targets[0].clone()))
                .is_ok()
        );
    }
}
