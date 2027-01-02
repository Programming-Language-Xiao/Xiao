//! Per-request, thread-local ownership and explicit transaction state.

use std::time::Instant;

use xiao_runtime::StringHandle;
use xiao_runtime::component_support::values::{Control, Failure};
use xiao_runtime::containers::ArrayHandle;
use xiao_runtime_db::{
    Bindings, Budget as Deadline, CHECK_ITEMS, ConnectionPermit, ConnectionPhase, DbRequest,
    Driver, Lease, MAX_SQL, Memory, Output, Pool, Reservation, Resource, TRANSACTION_LIFETIME,
    Timeout, Value,
};

use super::{
    Budget, Error, Op, RuntimeError, RuntimeResult, Tag, V,
    backend::{Database, SavepointKind, copy_text, savepoint_action},
    int,
};

/// Maximum number of user savepoints retained by one SQLite transaction.
const MAX_SAVEPOINTS: usize = 8;

/// Inline savepoint name, bounded by the backend's identifier limit.
#[derive(Clone, Copy, Eq, PartialEq)]
struct SavepointName {
    bytes: [u8; 64],
    len: u8,
}

impl SavepointName {
    /// Copy a validated ASCII identifier without allocating.
    fn new(name: &str) -> Self {
        let mut bytes = [0; 64];
        bytes[..name.len()].copy_from_slice(name.as_bytes());
        Self {
            bytes,
            len: name.len() as u8,
        }
    }
}

/// Names and private byte charges for the user savepoint stack.
struct Savepoints {
    names: [Option<SavepointName>; MAX_SAVEPOINTS],
    memory: Memory,
}

impl Savepoints {
    /// Create an empty fixed-capacity savepoint stack in the request ledger.
    fn new(request: &DbRequest) -> Self {
        Self {
            names: std::array::from_fn(|_| None),
            memory: request.memory(Driver::Sqlite),
        }
    }

    /// Number of active savepoints.
    fn len(&self) -> usize {
        self.names.iter().take_while(|name| name.is_some()).count()
    }

    /// Whether the transaction has any active user savepoints.
    fn is_empty(&self) -> bool {
        self.names[0].is_none()
    }

    /// Check the top name without exposing the owned string.
    fn top_is(&self, name: SavepointName) -> bool {
        self.len()
            .checked_sub(1)
            .and_then(|index| self.names[index])
            .is_some_and(|top| top == name)
    }

    /// Push a new name after reserving its bytes and using a fixed slot.
    fn push(&mut self, name: SavepointName) -> RuntimeResult<()> {
        let index = self.len();
        if index >= MAX_SAVEPOINTS {
            return Err(Error::Limit.into());
        }
        self.memory.grow(name.len as usize)?;
        self.names[index] = Some(name);
        Ok(())
    }

    /// Pop the top name and release its private bytes.
    fn pop(&mut self) {
        let Some(index) = self.len().checked_sub(1) else {
            return;
        };
        if let Some(name) = self.names[index].take() {
            self.memory.shrink(name.len as usize);
        }
    }

    /// Clear all names when the enclosing transaction ends.
    fn clear(&mut self) {
        while !self.is_empty() {
            self.pop();
        }
    }
}

/// Own a connection and quota permit together with its current transaction state.
struct Session {
    connection: SessionConnection,
    tx: Option<(u64, Instant)>,
    rollback_only: bool,
    savepoints: Savepoints,
}

/// Both direct and pooled connections use the same existing statement/result dispatch.
enum SessionConnection {
    Direct(Database, ConnectionPermit),
    Pooled(Lease<Database>),
}

impl Session {
    /// Admit one operation and apply any transaction deadline and live lease control.
    fn operation(&mut self, budget: &Budget, mask: u64) -> RuntimeResult<(&Database, Budget)> {
        let mut budget = self
            .tx
            .map_or_else(|| budget.clone(), |(_, end)| budget.shortened(end));
        let db = match &mut self.connection {
            SessionConnection::Direct(db, _) => db,
            SessionConnection::Pooled(lease) => {
                budget.lease = Some(lease.control());
                lease.operation(mask)?
            }
        };
        budget.check()?;
        Ok((db, budget))
    }

    /// Rollback can still clean up an expired transaction. A revoked pooled connection is evicted by the caller.
    fn rollback(&mut self, budget: &Budget, mask: u64) -> RuntimeResult<()> {
        let mut budget = budget.clone();
        let db = match &mut self.connection {
            SessionConnection::Direct(db, _) => db,
            SessionConnection::Pooled(lease) => {
                budget.lease = Some(lease.control());
                lease.operation(mask)?
            }
        };
        db.start(&budget)?;
        db.rollback()?;
        budget.check()
    }

    /// Test pool instance identity to reclaim creator-held leases before waiting for drain.
    fn belongs_to(&self, pool: &Pool<Database>) -> bool {
        matches!(&self.connection, SessionConnection::Pooled(lease) if pool.owns(lease))
    }

    /// Close a direct connection or return a verified clean pooled session to the pool.
    fn close(self, budget: &Budget) -> RuntimeResult<()> {
        match self.connection {
            SessionConnection::Direct(db, mut permit) => {
                let cleanup = (|| {
                    permit.transition(ConnectionPhase::Closing)?;
                    if !db.is_autocommit() {
                        db.start(budget)?;
                        db.rollback()?;
                    }
                    Ok(())
                })();
                drop(db);
                drop(permit);
                cleanup
            }
            SessionConnection::Pooled(lease) => {
                let mut check = || budget.check_control();
                let mut deadline = Deadline::new(&mut check);
                deadline.set_deadline(budget.deadline);
                lease.reclaim(&mut deadline, |db, deadline| {
                    let mut budget =
                        budget.shortened(deadline.deadline().expect("bounded SQLite reset"));
                    budget.lease = deadline.lease_control();
                    db.reset(&budget)
                })
            }
        }
    }
}

/// Store a validated SQL template and its staged bindings for one connection or transaction.
struct Prepared {
    conn: u64,
    tx: Option<u64>,
    sql: String,
    bindings: Bindings,
    staged: Memory,
    _permit: Reservation,
    _memory: Memory,
}

/// Snapshot contents and the memory/handle reservations that outlive the source connection.
struct ResultEntry {
    output: Output,
    _permit: Reservation,
    _memory: Memory,
}

/// Live keyed values in a small registry, including the charged spare capacity.
struct Entries<T> {
    values: Vec<(u64, T)>,
    memory: Memory,
}

impl<T> Entries<T> {
    /// Account this registry to the same request as its contents.
    fn new(request: &DbRequest) -> Self {
        Self {
            values: Vec::new(),
            memory: request.memory(Driver::Sqlite),
        }
    }

    /// Make room for a handle before its backend operation starts.
    fn reserve(&mut self) -> RuntimeResult<()> {
        let capacity = self.values.len().checked_add(1).ok_or(Error::Limit)?;
        self.memory.reserve_vec(&mut self.values, capacity)?;
        Ok(())
    }

    /// Iterate only live entries.
    fn iter(&self) -> impl Iterator<Item = (&u64, &T)> {
        self.values.iter().map(|(key, value)| (key, value))
    }

    /// Iterate the values to find the resources owned by a connection.
    fn values(&self) -> impl Iterator<Item = &T> {
        self.values.iter().map(|(_, value)| value)
    }

    /// Borrow a live value with its generation key.
    fn get(&self, key: &u64) -> Option<&T> {
        self.iter()
            .find_map(|(id, value)| (id == key).then_some(value))
    }

    /// Borrow a live value mutably with its generation key.
    fn get_mut(&mut self, key: &u64) -> Option<&mut T> {
        self.values
            .iter_mut()
            .find_map(|(id, value)| (id == key).then_some(value))
    }

    /// Insert the newly issued generation using the preallocated slot.
    fn insert(&mut self, key: u64, value: T) {
        self.values.push((key, value));
    }

    /// Invalidate a generation and return its contents for retirement.
    fn remove(&mut self, key: &u64) -> Option<T> {
        let at = self.values.iter().position(|(id, _)| id == key);
        let value = at.map(|at| self.values.swap_remove(at).1);
        self.release_empty();
        value
    }

    /// Retire matching descendants of a connection or transaction.
    fn retain(&mut self, mut keep: impl FnMut(&T) -> bool) {
        self.values.retain(|(_, value)| keep(value));
        self.release_empty();
    }

    /// Free unused registry storage when the last record leaves it.
    fn release_empty(&mut self) {
        if self.values.is_empty() {
            let values = std::mem::take(&mut self.values);
            let bytes = values.capacity() * size_of::<(u64, T)>();
            drop(values);
            self.memory.shrink(bytes);
        }
    }
}

/// Registry of connections, statements and detached results owned by one request.
pub(super) struct Resources {
    /// The shared immutable grant and request accounting identity.
    pub request: DbRequest,
    next: u64,
    sessions: Entries<Session>,
    statements: Entries<Prepared>,
    results: Entries<ResultEntry>,
}

impl Resources {
    /// Create an empty SQLite registry inside an existing DB host request.
    pub fn new(request: DbRequest) -> Self {
        Self {
            sessions: Entries::new(&request),
            statements: Entries::new(&request),
            results: Entries::new(&request),
            request,
            next: 0,
        }
    }

    /// Reserve the local slot before acquiring or opening a connection.
    pub fn reserve_session(&mut self) -> RuntimeResult<()> {
        self.sessions.reserve()
    }

    /// Publish a pooled physical connection under the newly reserved handle key.
    pub fn insert_lease(&mut self, key: u64, lease: Lease<Database>) {
        self.insert_session(key, SessionConnection::Pooled(lease));
    }

    /// Transfer the connection into the preallocated registry.
    fn insert_session(&mut self, key: u64, connection: SessionConnection) {
        self.sessions.insert(
            key,
            Session {
                connection,
                tx: None,
                rollback_only: false,
                savepoints: Savepoints::new(&self.request),
            },
        );
    }

    /// Remove creator-context leases before waiting for other pool attachments.
    pub fn reclaim_pool(&mut self, pool: &Pool<Database>, budget: &Budget) -> RuntimeResult<()> {
        let mut failure: Option<RuntimeError> = None;
        loop {
            let next = self
                .sessions
                .iter()
                .find_map(|(&key, session)| session.belongs_to(pool).then_some(key));
            let Some(key) = next else { break };
            if let Err(error) = self.close_with_budget(
                Tag::SqliteConn,
                key,
                budget,
                xiao_intrinsics::KNOWN_CAPABILITY_MASK,
            ) {
                if let Some(first) = &mut failure {
                    first.push_suppressed(error);
                } else {
                    failure = Some(error);
                }
            }
        }
        failure.map_or(Ok(()), Err)
    }

    /// Invalidate a failed connection and destroy its backend without attempting reuse.
    fn evict(&mut self, key: u64) {
        self.statements.retain(|stmt| stmt.conn != key);
        self.sessions.remove(&key);
    }

    /// Retire the physical session after a write or commit loses terminal confirmation.
    pub fn evict_operation(&mut self, op: Op, key: u64) {
        if let Some(conn) = self.business_connection(op, key) {
            self.evict(conn);
        }
    }

    /// Allocate a monotonically increasing handle key, with failure on exhaustion.
    pub fn next_key(&mut self) -> RuntimeResult<u64> {
        self.next = self.next.checked_add(1).ok_or(Error::Limit)?;
        Ok(self.next)
    }

    /// Find the connection whose active transaction has the specified handle key.
    fn tx_owner(&self, key: u64) -> Option<u64> {
        self.sessions
            .iter()
            .find_map(|(&id, s)| (s.tx.map(|tx| tx.0) == Some(key)).then_some(id))
    }

    /// Find the connection used by a business call, leaving rollback and close available for cleanup.
    fn business_connection(&self, op: Op, key: u64) -> Option<u64> {
        use Op::*;
        match op {
            Ping | Begin | Prepare => Some(key),
            Commit | TxPrepare => self.tx_owner(key),
            BindNull | BindInt | BindBool | BindFloat | BindText | BindBytes | Exec | Query => {
                self.statements.get(&key).map(|stmt| stmt.conn)
            }
            _ => None,
        }
    }

    /// Lazily retire a session if its pool revoked it or its active transaction expired.
    fn retire_if_expired(&mut self, conn: u64) -> RuntimeResult<()> {
        let session = self
            .sessions
            .get(&conn)
            .ok_or_else(RuntimeError::resource_closed)?;
        let pool_result = match &session.connection {
            SessionConnection::Pooled(lease) => lease.check(),
            SessionConnection::Direct(..) => Ok(()),
        };
        let expiry = pool_result.err().or_else(|| {
            session
                .tx
                .is_some_and(|(_, end)| end <= Instant::now())
                .then_some(Error::Timeout)
        });
        if let Some(error) = expiry {
            self.evict(conn);
            return Err(error.into());
        }
        Ok(())
    }

    /// Release the tagged resource and unwind any transaction and statements it owns.
    pub fn close(&mut self, tag: Tag, key: u64) -> RuntimeResult<()> {
        let budget = Budget {
            deadline: Instant::now() + Timeout::Cleanup.duration(None, None)?,
            root: None,
            cancel: None,
            lease: None,
        };
        self.close_with_budget(tag, key, &budget, xiao_intrinsics::KNOWN_CAPABILITY_MASK)
    }

    /// Remove the current generation before clearing or returning its SQLite resources.
    fn close_with_budget(
        &mut self,
        tag: Tag,
        key: u64,
        budget: &Budget,
        mask: u64,
    ) -> RuntimeResult<()> {
        match tag {
            Tag::SqliteConn => {
                self.statements.retain(|s| s.conn != key);
                if let Some(session) = self.sessions.remove(&key) {
                    session.close(budget)?;
                }
            }
            Tag::SqliteTx => {
                if let Some(conn) = self.tx_owner(key) {
                    self.statements.retain(|s| s.tx != Some(key));
                    let session = self.sessions.get_mut(&conn).ok_or(Error::Internal)?;
                    if let Err(error) = session.rollback(budget, mask) {
                        self.evict(conn);
                        return Err(error);
                    }
                    session.tx = None;
                    session.rollback_only = false;
                    session.savepoints.clear();
                }
            }
            Tag::SqliteStmt => {
                self.statements.remove(&key);
            }
            Tag::SqliteResult => {
                self.results.remove(&key);
            }
            _ => return Err(Error::Internal.into()),
        }
        Ok(())
    }

    /// Return only a pooled connection through the dedicated host pool surface.
    pub fn pool_return(&mut self, key: u64, budget: &Budget, mask: u64) -> RuntimeResult<()> {
        let pooled = self
            .sessions
            .get(&key)
            .ok_or_else(RuntimeError::resource_closed)
            .map(|session| matches!(session.connection, SessionConnection::Pooled(_)))?;
        if !pooled {
            return Err(Error::State.into());
        }
        self.close_with_budget(Tag::SqliteConn, key, budget, mask)
    }

    /// Run an authorized intrinsic against live registry entries and place any new resource at the reserved key.
    #[allow(clippy::too_many_arguments)]
    pub fn dispatch(
        &mut self,
        op: Op,
        args: &[&V],
        key: u64,
        out: u64,
        budget: &Budget,
        mask: u64,
        pool_return: bool,
    ) -> RuntimeResult<V> {
        use Op::*;
        if let Some(conn) = self.business_connection(op, key) {
            self.retire_if_expired(conn)?;
        }
        match op {
            Connect | OpenMemory => {
                let mut permit = self.request.connection(Driver::Sqlite, None)?;
                self.reserve_session()?;
                let db = if op == OpenMemory {
                    Database::open_memory_accounted(budget, self.request.memory(Driver::Sqlite))?
                } else {
                    let mut scratch = self.request.memory(Driver::Sqlite);
                    let path = copy_arg(args[0], 4096, budget, &mut scratch)?;
                    let mode = copy_arg(args[1], 16, budget, &mut scratch)?;
                    Database::open_accounted(
                        &path,
                        &mode,
                        &mut permit,
                        self.request.memory(Driver::Sqlite),
                        budget,
                    )?
                };
                permit.transition(ConnectionPhase::Leased)?;
                self.insert_session(out, SessionConnection::Direct(db, permit));
            }
            Close if pool_return => self.pool_return(key, budget, mask)?,
            Close => self.close_with_budget(Tag::SqliteConn, key, budget, mask)?,
            StmtClose => self.close_with_budget(Tag::SqliteStmt, key, budget, mask)?,
            ResultClose => self.close_with_budget(Tag::SqliteResult, key, budget, mask)?,
            TxClose | Rollback => {
                if op == Rollback && self.tx_owner(key).is_none() {
                    return Err(Error::State.into());
                }
                self.close_with_budget(Tag::SqliteTx, key, budget, mask)?;
            }
            Ping | Begin => {
                let session = self
                    .sessions
                    .get_mut(&key)
                    .ok_or_else(RuntimeError::resource_closed)?;
                if session.tx.is_some() {
                    return Err(Error::State.into());
                }
                if op == Begin && self.statements.values().any(|s| s.conn == key) {
                    return Err(Error::State.into());
                }
                let (db, budget) = session.operation(budget, mask)?;
                db.start(&budget)?;
                if op == Ping {
                    let result = db.ping();
                    if result.as_ref().is_err_and(unclean) || budget.check_lease().is_err() {
                        self.evict(key);
                    }
                    budget.check()?;
                    result?;
                    return Ok(V::Bool(true));
                }
                if let Err(error) = db.internal("BEGIN DEFERRED") {
                    if unclean(&error) {
                        self.evict(key);
                    }
                    return Err(error);
                }
                session.tx = Some((out, Instant::now() + TRANSACTION_LIFETIME));
                if let Err(error) = budget.check_lease() {
                    self.evict(key);
                    return Err(error);
                }
            }
            Commit => {
                let conn = self.tx_owner(key).ok_or(Error::State)?;
                let session = self.sessions.get_mut(&conn).ok_or(Error::Internal)?;
                if session.rollback_only
                    || !session.savepoints.is_empty()
                    || self.statements.values().any(|s| s.tx == Some(key))
                {
                    return Err(Error::State.into());
                }
                let (db, budget) = session.operation(budget, mask)?;
                db.start(&budget)?;
                let committed = db.commit(&budget);
                if committed.as_ref().is_err_and(unclean) {
                    self.evict(conn);
                    return committed.map(|()| V::None);
                }
                if let Err(error) = budget.check_lease() {
                    self.evict(conn);
                    return Err(error);
                }
                if let Err(error) = committed {
                    if db.is_autocommit() {
                        session.tx = None;
                    } else if error.code() != "DB_BUSY" {
                        session.rollback_only = true;
                    }
                    budget.check()?;
                    return Err(error);
                }
                session.tx = None;
                if let Err(error) = budget.check() {
                    self.evict(conn);
                    let mut unknown = RuntimeError::from(xiao_runtime_db::write_outcome(
                        true,
                        false,
                        Error::Timeout,
                    ));
                    unknown.push_suppressed(error);
                    return Err(unknown);
                }
            }
            Prepare | TxPrepare => {
                let tx = (op == TxPrepare).then_some(key);
                let conn = if tx.is_some() {
                    self.tx_owner(key).ok_or(Error::State)?
                } else {
                    key
                };
                let session = self
                    .sessions
                    .get_mut(&conn)
                    .ok_or_else(RuntimeError::resource_closed)?;
                if session.tx.map(|tx| tx.0) != tx || session.rollback_only {
                    return Err(Error::State.into());
                }
                if self.statements.values().filter(|s| s.conn == conn).count() >= 8 {
                    return Err(Error::Limit.into());
                }
                let permit = self.request.reserve(Driver::Sqlite, Resource::Parameter)?;
                let mut memory = self.request.memory(Driver::Sqlite);
                self.statements.reserve()?;
                let (db, budget) = session.operation(budget, mask)?;
                let sql = copy_arg(args[1], MAX_SQL, &budget, &mut memory)?;
                if tx.is_none() && savepoint_action(&sql).is_some() {
                    return Err(Error::State.into());
                }
                db.start(&budget)?;
                let bindings = db.user(&sql, |stmt, _| {
                    Bindings::accounted(stmt.parameter_count(), self.request.memory(Driver::Sqlite))
                });
                if bindings.as_ref().is_err_and(unclean) || budget.check_lease().is_err() {
                    self.evict(conn);
                }
                budget.check()?;
                let bindings = bindings?;
                self.statements.insert(
                    out,
                    Prepared {
                        conn,
                        tx,
                        sql,
                        bindings,
                        staged: self.request.memory(Driver::Sqlite),
                        _permit: permit,
                        _memory: memory,
                    },
                );
            }
            BindNull | BindInt | BindBool | BindFloat | BindText | BindBytes | Query | Exec => {
                let stmt = self
                    .statements
                    .get_mut(&key)
                    .ok_or_else(RuntimeError::resource_closed)?;
                let session = self
                    .sessions
                    .get_mut(&stmt.conn)
                    .ok_or_else(RuntimeError::resource_closed)?;
                if session.tx.map(|tx| tx.0) != stmt.tx || session.rollback_only {
                    return Err(Error::State.into());
                }
                let savepoint = savepoint_action(&stmt.sql)
                    .map(|(kind, name)| (kind, SavepointName::new(name)));
                if let Some((kind, name)) = savepoint {
                    if stmt.tx.is_none() || session.tx.is_none() {
                        return Err(Error::State.into());
                    }
                    match kind {
                        SavepointKind::Begin => {
                            if session.savepoints.len() >= MAX_SAVEPOINTS {
                                return Err(Error::Limit.into());
                            }
                        }
                        SavepointKind::Rollback | SavepointKind::Release => {
                            if !session.savepoints.top_is(name) {
                                return Err(Error::State.into());
                            }
                        }
                    }
                }
                if !matches!(op, Query | Exec) {
                    let (_, budget) = session.operation(budget, mask)?;
                    let position = int(args[1]);
                    let mut pending = self.request.memory(Driver::Sqlite);
                    let value = binding(
                        &stmt.bindings,
                        position,
                        args.get(2).copied(),
                        &budget,
                        &mut pending,
                    )?;
                    stmt.bindings.bind(position, value)?;
                    stmt.staged.absorb(pending);
                    return Ok(V::None);
                }
                let conn = stmt.conn;
                let values = stmt.bindings.take_accounted(std::mem::replace(
                    &mut stmt.staged,
                    self.request.memory(Driver::Sqlite),
                ))?;
                let permit = self.request.reserve(Driver::Sqlite, Resource::Result)?;
                let mut memory = self.request.memory(Driver::Sqlite);
                self.results.reserve()?;
                let (db, budget) = session.operation(budget, mask)?;
                db.start(&budget)?;
                let executed = db.execute(
                    &stmt.sql,
                    values.as_ref(),
                    op == Query,
                    &budget,
                    &mut memory,
                );
                if executed.as_ref().is_err_and(unclean) {
                    self.evict(conn);
                    return executed.map(|_| V::None);
                }
                if let Err(error) = budget.check_lease() {
                    self.evict(conn);
                    return Err(error);
                }
                match executed {
                    Ok(result) => {
                        if let Some((kind, name)) = savepoint {
                            let update = match kind {
                                SavepointKind::Begin => session.savepoints.push(name),
                                SavepointKind::Rollback => Ok(()),
                                SavepointKind::Release => {
                                    session.savepoints.pop();
                                    Ok(())
                                }
                            };
                            if let Err(error) = update {
                                self.evict(conn);
                                let mut unknown = RuntimeError::from(Error::OutcomeUnknown);
                                unknown.push_suppressed(error);
                                return Err(unknown);
                            }
                        }
                        budget.check()?;
                        self.results.insert(
                            out,
                            ResultEntry {
                                output: result,
                                _permit: permit,
                                _memory: memory,
                            },
                        );
                    }
                    Err(mut error) => {
                        if db.is_autocommit() {
                            if let Some((tx, _)) = session.tx.take() {
                                self.statements.retain(|s| s.tx != Some(tx));
                            }
                            session.rollback_only = false;
                            session.savepoints.clear();
                        } else if session.tx.is_some() {
                            session.rollback_only = true;
                        } else {
                            if let Err(cleanup) =
                                self.close_with_budget(Tag::SqliteConn, conn, &budget, mask)
                            {
                                error.push_suppressed(cleanup);
                            }
                        }
                        budget.check()?;
                        return Err(error);
                    }
                }
            }
            _ => {
                let result = self
                    .results
                    .get_mut(&key)
                    .ok_or_else(RuntimeError::resource_closed)?;
                let mut memory = self.request.memory(Driver::Sqlite);
                return read(&mut result.output, op, args, budget, &mut memory);
            }
        }
        Ok(V::None)
    }
}

/// Classify the errors that make subsequent lease reuse unsafe.
fn unclean(error: &RuntimeError) -> bool {
    matches!(
        error.code(),
        "DB_IO" | "DB_CORRUPT" | "DB_INTERNAL" | "DB_OUTCOME_UNKNOWN" | "DB_POOL_CLOSED"
    ) || !error.suppressed().is_empty()
}

/// Copy a checked string from the runtime into private DB-owned storage.
fn copy_arg(
    value: &V,
    limit: usize,
    budget: &Budget,
    memory: &mut Memory,
) -> RuntimeResult<String> {
    let V::Str(value) = value else {
        return Err(Error::Type.into());
    };
    value.with_str(|text| {
        if text.len() > limit {
            return Err(Error::Limit.into());
        }
        copy_text(text.as_bytes(), budget, memory)
    })?
}

/// Reserve the binding before copying it, retaining the old statement on failure.
fn binding(
    bindings: &Bindings,
    position: i64,
    input: Option<&V>,
    budget: &Budget,
    memory: &mut Memory,
) -> RuntimeResult<Value> {
    bindings.check_slot(position, 0)?;
    Ok(match input {
        None => Value::Null,
        Some(V::Int(i)) => Value::Int(*i),
        Some(V::Bool(b)) => Value::Int(i64::from(*b)),
        Some(V::Float(f)) => Value::Float(*f),
        Some(V::Str(value)) => value.with_str(|text| -> RuntimeResult<_> {
            bindings.check_slot(position, text.len())?;
            Ok(Value::Text(copy_text(text.as_bytes(), budget, memory)?))
        })??,
        Some(V::Array(array)) => array.with_elements(|values| -> RuntimeResult<_> {
            bindings.check_slot(position, values.len())?;
            let mut bytes = Vec::new();
            memory.reserve_vec(&mut bytes, values.len())?;
            for chunk in values.chunks(CHECK_ITEMS) {
                budget.check()?;
                for value in chunk {
                    let V::Int(i) = value else {
                        return Err(Error::Type.into());
                    };
                    bytes.push(u8::try_from(*i).map_err(|_| Error::Type)?);
                }
            }
            Ok(Value::Bytes(bytes))
        })??,
        _ => return Err(Error::Type.into()),
    })
}

/// Read affected rows or advance and access a detached query result according to the requested operation.
fn read(
    result: &mut Output,
    op: Op,
    args: &[&V],
    budget: &Budget,
    memory: &mut Memory,
) -> RuntimeResult<V> {
    use Op::*;
    let rows = match (result, op) {
        (Output::Affected(count), RowsAffected) => return Ok(V::Int(*count)),
        (Output::Affected(_), _) | (_, RowsAffected) => return Err(Error::State.into()),
        (Output::Query(rows), _) => rows,
    };
    if op == Step {
        return Ok(V::Bool(rows.step()));
    }
    if op == ColumnCount {
        return Ok(V::Int(rows.column_count() as i64));
    }
    let index = int(args[1]);
    if op == ColumnName {
        return owned_text(rows.name(index)?, budget, memory);
    }
    match (op, rows.cell(index)?) {
        (Kind, v) => V::new_string(v.kind()),
        (IsNull, v) => Ok(V::Bool(matches!(v, Value::Null))),
        (FetchInt, Value::Int(i)) => Ok(V::Int(*i)),
        (FetchBool, Value::Int(i @ (0 | 1))) => Ok(V::Bool(*i == 1)),
        (FetchFloat, Value::Float(f)) => Ok(V::Float(*f)),
        (FetchText, Value::Text(s)) => owned_text(s, budget, memory),
        (FetchBytes, Value::Bytes(b)) => {
            let mut values = Vec::new();
            memory.reserve_vec(&mut values, b.len())?;
            for chunk in b.chunks(CHECK_ITEMS) {
                budget.check()?;
                values.extend(chunk.iter().map(|v| V::Int(i64::from(*v))));
            }
            ArrayHandle::try_new(values).map(V::Array)
        }
        _ => Err(Error::Type.into()),
    }
}

/// Charge copied text and its prospective scalar index until it belongs to the Xiao value.
fn owned_text(source: &str, budget: &Budget, memory: &mut Memory) -> RuntimeResult<V> {
    if !source.is_ascii() {
        // The runtime grows its scalar offsets geometrically. Keep the old and new
        // arrays charged together until the result transfers to the Xiao value.
        memory.grow_items(source.len().max(4), 3 * size_of::<usize>())?;
    }
    let owned = copy_text(source.as_bytes(), budget, memory)?;
    let mut check = || budget.check();
    let handle = Control::begin(&mut check)
        .and_then(|mut control| StringHandle::try_new_controlled(owned, &mut control));
    handle.map(V::Str).map_err(|failure| match failure {
        Failure::Runtime(error) | Failure::Interrupted(error) => error,
    })
}
