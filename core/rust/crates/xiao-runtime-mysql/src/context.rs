//! VM and C ABI share request-local resource ownership and publication rules.
use crate::session::{Connection, Data, Outcome, Session};
use crate::{Budget, DbHost, DbRequest, Error, Result, Value, codec, profile};
use std::{
    any::Any,
    cell::RefCell,
    rc::{Rc, Weak},
    time::Instant,
};
use xiao_intrinsics::{
    KNOWN_CAPABILITY_MASK, MysqlOperation as Op, MysqlOperation::*, ValueType as Ty,
};
use xiao_runtime::{
    ArrayHandle, ObjectLayout, RuntimeError, RuntimeErrorKind, RuntimeResult,
    RuntimeTypeTag as Tag, RuntimeValue as V, StringHandle,
    component_support::{
        ComponentHandle, ObjectPayload,
        values::{Control, ExecutionFailure, Failure, byte_value},
    },
};
use xiao_runtime_db::{CHECK_ITEMS, Driver, Lease, Memory, Pool, Reservation, Resource, Timeout};
use zeroize::Zeroizing;

/// A detached snapshot with both the result slot and its contents still charged.
struct Snapshot {
    data: Data,
    _permit: Reservation,
    _memory: Memory,
}

/// Thread-local ownership of the live connections, detached results and handle generations.
pub(super) struct State {
    request: DbRequest,
    generation: u64,
    connections: Vec<(u64, Connection)>,
    results: Vec<(u64, Snapshot)>,
    connection_slots: Memory,
    result_slots: Memory,
}

impl State {
    /// Check whether the requested resource tag and generation identify a live request resource.
    fn connection(&self, tag: Tag, token: u64) -> Option<usize> {
        self.connections.iter().position(|(id, c)| match tag {
            Tag::MysqlConn => *id == token,
            Tag::MysqlStmt => c.handles.stmt.as_ref().is_some_and(|s| s.token == token),
            Tag::MysqlTx => c.handles.transaction() == Some(token),
            _ => false,
        })
    }
    /// Drop a detached result or retire the session when a live connection or child handle is lost.
    fn release(&mut self, tag: Tag, token: u64) {
        if tag == Tag::MysqlResult {
            self.results.retain(|(id, _)| *id != token);
        } else if let Some(at) = self.connection(tag, token) {
            // Drop cannot issue commands. A leaked live child poisons its connection.
            self.connections.swap_remove(at);
        }
        self.compact();
    }

    /// Return empty registry storage without reallocating around still-live handles.
    fn compact(&mut self) {
        if self.connections.is_empty() {
            let slots = std::mem::take(&mut self.connections);
            let bytes = slots.capacity() * size_of::<(u64, Connection)>();
            drop(slots);
            self.connection_slots.shrink(bytes);
        }
        if self.results.is_empty() {
            let slots = std::mem::take(&mut self.results);
            let bytes = slots.capacity() * size_of::<(u64, Snapshot)>();
            drop(slots);
            self.result_slots.shrink(bytes);
        }
    }

    /// Reserve a registry entry before allocating a new connection or lease.
    fn reserve_connection(&mut self) -> Result<()> {
        let capacity = self.connections.len() + 1;
        self.connection_slots
            .reserve_vec(&mut self.connections, capacity)
    }

    /// Allocate a new lifetime generation within this context.
    fn next(&mut self) -> Result<u64> {
        self.generation = self.generation.checked_add(1).ok_or(Error::Limit)?;
        Ok(self.generation)
    }
}

/// Runtime handle payload holding a resource generation and a weak request reference.
struct Slot {
    owner: Weak<RefCell<State>>,
    token: u64,
    tag: Tag,
}

impl ObjectPayload for Slot {
    /// Report the handle tag of the MySQL resource.
    fn type_tag(&self) -> Tag {
        self.tag
    }
    /// Describe the layout of the payload for its runtime type tag.
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.tag)
    }
    /// Release the registered resource if the owning request still exists.
    fn on_drop(&mut self) -> RuntimeResult<()> {
        if let Some(owner) = self.owner.upgrade() {
            owner.borrow_mut().release(self.tag, self.token);
        }
        Ok(())
    }
    /// Expose the payload for checked immutable downcasting by the runtime.
    fn as_any(&self) -> &dyn Any {
        self
    }
    /// Expose the payload for checked mutable downcasting by the runtime.
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Shared within one VM execution or native entry, never across threads.
#[derive(Clone)]
pub struct MysqlContext(pub(super) Rc<RefCell<State>>);

impl Default for MysqlContext {
    /// Retain the standalone Rust caller interface, using its explicit masks for each call.
    fn default() -> Self {
        Self::for_request(
            DbHost::global()
                .request(KNOWN_CAPABILITY_MASK)
                .expect("valid DB host grant"),
        )
    }
}

/// Convert a classified driver error to a runtime diagnostic with a stable identity.
fn runtime(error: Error) -> RuntimeError {
    match error {
        Error::Capability(name) => RuntimeError::capability_unavailable(name),
        Error::Closed => RuntimeError::resource_closed(),
        _ => RuntimeError::new(
            if matches!(
                error,
                Error::Limit
                    | Error::Timeout
                    | Error::Allocation
                    | Error::PoolBusy
                    | Error::PoolTimeout
                    | Error::PoolClosed
                    | Error::CloseTimeout
                    | Error::OutcomeUnknown
            ) {
                RuntimeErrorKind::Resource
            } else {
                RuntimeErrorKind::Other
            },
            error.code(),
            "runtime.mysql",
            error.code(),
        ),
    }
}

/// Report an argument slot incompatible with the MySQL intrinsic signature.
fn mismatch() -> RuntimeError {
    RuntimeError::type_mismatch("MySQL argument", "value slot")
}

/// Extract a signed integer argument from a runtime value.
fn number(v: &V) -> Result<i64> {
    if let V::Int(n) = v {
        Ok(*n)
    } else {
        Err(Error::Type)
    }
}
/// Convert an integer index to a nonnegative host-sized index.
fn index(v: &V) -> Result<usize> {
    number(v)?.try_into().map_err(|_| Error::Range)
}
/// Convert an unsigned result to the signed runtime integer range.
fn integer(n: u64) -> Result<V> {
    Ok(V::Int(n.try_into().map_err(|_| Error::Range)?))
}
/// Allocate an owned runtime string for a text result.
fn text(s: &str, memory: &mut Memory, b: &mut Budget<'_>) -> Result<V> {
    let mut ascii = true;
    for chunk in s.as_bytes().chunks(xiao_runtime_db::CHECK_BYTES) {
        b.check()?;
        ascii &= chunk.is_ascii();
    }
    if !ascii {
        // Keep both scalar-index vectors charged during growth in the Runtime constructor.
        memory.grow_items(s.len().max(4), 3 * size_of::<usize>())?;
    }
    let owned = codec::copy_text(s.as_bytes(), memory, b)?;
    let mut check = || b.check();
    Control::begin(&mut check)
        .and_then(|mut control| StringHandle::try_new_controlled(owned, &mut control))
        .map(V::Str)
        .map_err(|failure| match failure {
            Failure::Interrupted(error) => error,
            Failure::Runtime(_) => Error::Allocation,
        })
}

/// Reserve and copy an individual binding only after checking its slot and aggregate admission.
fn bound(
    v: &V,
    memory: &mut Memory,
    b: &mut Budget<'_>,
    check_slot: impl Fn(usize) -> Result<()>,
) -> Result<Value> {
    Ok(match v {
        V::Int(i) => Value::Int(*i),
        V::Float(f) => Value::Float(*f),
        V::Bool(x) => Value::Bool(*x),
        V::Str(s) => s
            .with_str(|s| {
                check_slot(s.len())?;
                codec::copy_text(s.as_bytes(), memory, b).map(Value::Text)
            })
            .map_err(|_| Error::Type)??,
        V::Array(a) => a
            .with_elements(|values| {
                check_slot(values.len())?;
                let mut bytes = Zeroizing::new(Vec::new());
                memory.reserve_vec(&mut bytes, values.len())?;
                for chunk in values.chunks(CHECK_ITEMS) {
                    b.check()?;
                    for item in chunk {
                        bytes.push(byte_value(item).map_err(|_| Error::Bind)?);
                    }
                }
                Ok(Value::Bytes(std::mem::take(&mut *bytes)))
            })
            .map_err(|_| Error::Bind)??,
        _ => return Err(Error::Type),
    })
}

/// Convert an operation error, retaining the control or timeout identity when a write was not confirmed.
fn diagnostic(error: Error, outcome: &Outcome) -> RuntimeError {
    if outcome.unknown() {
        if matches!(error, Error::Timeout | Error::PoolClosed | Error::Closed) {
            let mut primary = runtime(error);
            primary.push_suppressed(runtime(Error::OutcomeUnknown));
            return primary;
        }
        return runtime(Error::OutcomeUnknown);
    }
    runtime(error)
}

/// Read typed write statistics or query cells from a detached result.
fn getter(data: &Data, op: Op, args: &[&V], memory: &mut Memory, b: &mut Budget<'_>) -> Result<V> {
    let result = match data {
        Data::Write(stats) => {
            return match op {
                MysqlRowsAffected => integer(stats.rows_affected),
                MysqlInsertId => integer(stats.insert_id),
                MysqlWarningCount => Ok(V::Int(stats.warning_count.into())),
                _ => Err(Error::Type),
            };
        }
        Data::Query(rows) => rows,
    };
    match op {
        MysqlRowCount => Ok(V::Int(result.rows.len() as i64)),
        MysqlColumnCount => Ok(V::Int(result.columns.len() as i64)),
        MysqlColumnName | MysqlColumnKind => {
            let col = result.columns.get(index(args[1])?).ok_or(Error::Range)?;
            if op == MysqlColumnName {
                return text(&col.name, memory, b);
            }
            text(
                match col.kind {
                    1 | 2 | 3 | 8 | 9 if col.flags & 32 != 0 => "uint",
                    1 | 2 | 3 | 8 | 9 => "int",
                    4 | 5 => "float",
                    6 => "null",
                    _ if col.charset == 63 => "bytes",
                    _ => "text",
                },
                memory,
                b,
            )
        }
        _ if args.len() == 3 => {
            let cell = result
                .rows
                .get(index(args[1])?)
                .ok_or(Error::Range)?
                .get(index(args[2])?)
                .ok_or(Error::Range)?;
            match (op, cell) {
                (MysqlIsNull, v) => Ok(V::Bool(matches!(v, Value::Null))),
                (MysqlGetInt, Value::Int(i)) => Ok(V::Int(*i)),
                (MysqlGetInt, Value::UInt(i)) => integer(*i),
                (MysqlGetBool, Value::Int(i @ (0 | 1))) => Ok(V::Bool(*i == 1)),
                (MysqlGetBool, Value::UInt(i @ (0 | 1))) => Ok(V::Bool(*i == 1)),
                (MysqlGetFloat, Value::Float(f)) => Ok(V::Float(*f)),
                (MysqlGetText, Value::Text(s)) => text(s, memory, b),
                (MysqlGetBytes, Value::Bytes(bytes)) => {
                    let mut values = Vec::new();
                    memory.reserve_vec(&mut values, bytes.len())?;
                    for chunk in bytes.chunks(CHECK_ITEMS) {
                        b.check()?;
                        values.extend(chunk.iter().map(|&b| V::Int(b.into())));
                    }
                    ArrayHandle::try_new(values)
                        .map(V::Array)
                        .map_err(|_| Error::Allocation)
                }
                _ => Err(Error::Type),
            }
        }
        _ => Err(Error::Type),
    }
}

impl MysqlContext {
    /// Use the same immutable grant and ledger as other DB contexts in this host request.
    pub fn for_request(request: DbRequest) -> Self {
        Self(Rc::new(RefCell::new(State {
            connection_slots: request.memory(Driver::Mysql),
            result_slots: request.memory(Driver::Mysql),
            request,
            generation: 0,
            connections: Vec::new(),
            results: Vec::new(),
        })))
    }

    /// Capture the immutable request authorization for a standalone host.
    pub fn with_grant(grant: u64) -> RuntimeResult<Self> {
        Ok(Self::for_request(DbHost::global().request(grant)?))
    }

    #[cfg(test)]
    /// Seed session state and record the physical session ID before pool return.
    pub(crate) fn fixture_session_state(&self) -> i64 {
        let mut state = self.0.borrow_mut();
        let mut checkpoint = || Ok(());
        let mut budget = Budget::new(&mut checkpoint);
        budget.start(2000, 2000, Error::InvalidOption).unwrap();
        state.connections[0]
            .1
            .operation(
                KNOWN_CAPABILITY_MASK,
                true,
                &mut budget,
                |session, _, budget| session.fixture_session_state(budget),
            )
            .unwrap()
    }

    #[cfg(test)]
    /// Verify RESET clears state while preserving and reinitializing the pooled session.
    pub(crate) fn fixture_session_reset_check(&self, expected_connection_id: i64) {
        let mut state = self.0.borrow_mut();
        let mut checkpoint = || Ok(());
        let mut budget = Budget::new(&mut checkpoint);
        budget.start(2000, 2000, Error::InvalidOption).unwrap();
        state.connections[0]
            .1
            .operation(
                KNOWN_CAPABILITY_MASK,
                true,
                &mut budget,
                |session, _, budget| {
                    session.fixture_session_reset_check(expected_connection_id, budget)
                },
            )
            .unwrap();
    }

    #[cfg(test)]
    /// Set a deterministic short lock wait on the most recently acquired fixture lease.
    pub(crate) fn fixture_lock_wait_timeout(&self) {
        let mut state = self.0.borrow_mut();
        let mut checkpoint = || Ok(());
        let mut budget = Budget::new(&mut checkpoint);
        budget.start(2000, 2000, Error::InvalidOption).unwrap();
        let (_, connection) = state.connections.last_mut().expect("fixture lease exists");
        connection
            .operation(
                KNOWN_CAPABILITY_MASK,
                true,
                &mut budget,
                |session, _, budget| session.fixture_lock_wait_timeout(budget),
            )
            .unwrap();
    }

    /// Clone this context's request identity for pool operations.
    pub(super) fn request(&self) -> RuntimeResult<DbRequest> {
        Ok(self
            .0
            .try_borrow()
            .map_err(|_| Error::State)?
            .request
            .clone())
    }

    /// Construct a handle which can only access the specified generation on this thread.
    fn handle(&self, tag: Tag, token: u64) -> RuntimeResult<ComponentHandle> {
        ComponentHandle::try_new(Slot {
            owner: Rc::downgrade(&self.0),
            token,
            tag,
        })
    }

    /// Reserve a connection handle before acquisition and install only a published lease.
    pub(super) fn acquire_handle(
        &self,
        acquire: impl FnOnce() -> RuntimeResult<Lease<Session>>,
    ) -> RuntimeResult<V> {
        let handle;
        let mut state = self.0.try_borrow_mut().map_err(|_| Error::State)?;
        let token = state.next()?;
        state.reserve_connection()?;
        handle = self.handle(Tag::MysqlConn, token)?;
        let lease = acquire()?;
        state.connections.push((token, Connection::pooled(lease)));
        Ok(V::MysqlConn(handle))
    }

    /// Execute a private operation with the active request's actual capabilities.
    pub fn execute<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> std::result::Result<V, Failure<C>> {
        self.execute_controlled(op, args, mask, None, checkpoint)
            .map_err(|failure| match failure {
                ExecutionFailure::Runtime(error) => Failure::Runtime(error),
                ExecutionFailure::Interrupted(reason)
                | ExecutionFailure::InterruptedWithCleanup(reason, _) => {
                    Failure::Interrupted(reason)
                }
                ExecutionFailure::Fatal(_) => {
                    unreachable!("MySQL operations return classified failures")
                }
            })
    }

    /// Execute with a host deadline and a diagnostic channel for interrupted writes.
    pub fn execute_controlled<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        root: Option<Instant>,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> std::result::Result<V, ExecutionFailure<C>> {
        self.execute_with_output(op, args, mask, root, checkpoint, || Ok(()))
            .map(|(_, value)| value)
    }

    /// Authorize, validate and reserve storage for an intrinsic result before executing the operation.
    pub(crate) fn execute_with_output<C, O>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        root: Option<Instant>,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
        reserve_output: impl FnOnce() -> RuntimeResult<O>,
    ) -> std::result::Result<(O, V), ExecutionFailure<C>> {
        let mut token = None;
        if args.len() != op.parameters().len() {
            return Err(mismatch().into());
        }
        for (v, (_, ty)) in args.iter().zip(op.parameters()) {
            let (handle, tag) = match (v, ty) {
                (V::MysqlConn(h), Ty::MysqlConn) => (h, Tag::MysqlConn),
                (V::MysqlStmt(h), Ty::MysqlStmt) => (h, Tag::MysqlStmt),
                (V::MysqlTx(h), Ty::MysqlTx) => (h, Tag::MysqlTx),
                (V::MysqlResult(h), Ty::MysqlResult) => (h, Tag::MysqlResult),
                (V::Int(_), Ty::Int)
                | (V::Float(_), Ty::Float)
                | (V::Str(_), Ty::Str)
                | (V::Array(_), Ty::IntArray)
                | (V::Bool(_), Ty::Bool) => continue,
                _ => return Err(mismatch().into()),
            };
            let id = handle
                .with_payload(tag, |s: &Slot| {
                    s.owner.ptr_eq(&Rc::downgrade(&self.0)).then_some(s.token)
                })?
                .ok_or_else(RuntimeError::resource_closed)?;
            token = Some((tag, id));
        }
        let grant = self
            .request()?
            .authorize(mask, op.capability())
            .map_err(runtime)?;
        let start = Instant::now();
        if let Err(reason) = checkpoint() {
            if let Ok(mut state) = self.0.try_borrow_mut() {
                state.connections.clear();
                state.compact();
            }
            return Err(ExecutionFailure::Interrupted(reason));
        }

        // Drop the reserved handle after releasing the state borrow on every exit.
        let prepared;
        let mut state = self.0.try_borrow_mut().map_err(|_| runtime(Error::State))?;
        let at = token.and_then(|(tag, id)| state.connection(tag, id));
        let conn_id = at.map(|at| state.connections[at].0);
        if let Some((tag, id)) = token {
            let present = if tag == Tag::MysqlResult {
                state.results.iter().any(|(key, _)| *key == id)
            } else {
                at.is_some()
            };
            if !present {
                if matches!(
                    op,
                    MysqlClose | MysqlStatementClose | MysqlTransactionClose | MysqlResultClose
                ) {
                    return Ok((reserve_output()?, V::None));
                }
                return Err(RuntimeError::resource_closed().into());
            }
        }

        let mut outcome = Outcome::default();
        let mut interruption = None;
        let output = reserve_output()?;
        let tag = match op {
            MysqlConnect => Some(Tag::MysqlConn),
            MysqlPrepare | MysqlTxPrepare => Some(Tag::MysqlStmt),
            MysqlBegin => Some(Tag::MysqlTx),
            MysqlExec | MysqlQuery => Some(Tag::MysqlResult),
            _ => None,
        };
        let next = if tag.is_some() {
            state.next().map_err(runtime)?
        } else {
            0
        };
        prepared = tag.map(|tag| self.handle(tag, next)).transpose()?;
        let call = Call {
            op,
            args,
            grant,
            start,
            id: token.map_or(0, |(_, id)| id),
            next,
        };
        let (answer, deadline) = {
            let mut check = || {
                if interruption.is_some() {
                    return Err(Error::Cancelled);
                }
                checkpoint().map_err(|reason| {
                    interruption = Some(reason);
                    Error::Cancelled
                })
            };
            let mut budget = Budget::new(&mut check);
            if let Some(root) = root {
                budget.shorten(root);
            }
            let answer = state.dispatch(call, at, &mut budget, &mut outcome);
            (answer, budget.deadline())
        };
        if interruption.is_none() {
            interruption = checkpoint().err();
        }
        if let Some(reason) = interruption {
            state.connections.clear();
            state.compact();
            drop(state);
            return Err(if outcome.unknown() {
                ExecutionFailure::InterruptedWithCleanup(reason, runtime(Error::OutcomeUnknown))
            } else {
                ExecutionFailure::Interrupted(reason)
            });
        }
        let answer = answer.and_then(|value| {
            // The final host checkpoint may itself cross the drain or operation cutoff.
            let conn_id = if op == MysqlConnect {
                Some(next)
            } else {
                conn_id
            };
            if let Some(at) = conn_id.and_then(|id| state.connection(Tag::MysqlConn, id)) {
                let expiry = state.connections[at].1.check(false);
                if expiry.is_err() {
                    state.connections.swap_remove(at);
                }
                expiry?;
            }
            if deadline.is_some_and(|end| Instant::now() >= end) {
                return Err(
                    if matches!(op, MysqlClose | MysqlStatementClose | MysqlTransactionClose) {
                        Error::CloseTimeout
                    } else {
                        Error::Timeout
                    },
                );
            }
            Ok(value)
        });
        state.compact();
        drop(state);
        let result = answer.map_err(|error| diagnostic(error, &outcome))?;
        let value = match (tag, prepared) {
            (Some(Tag::MysqlConn), Some(h)) => V::MysqlConn(h),
            (Some(Tag::MysqlTx), Some(h)) => V::MysqlTx(h),
            (Some(Tag::MysqlStmt), Some(h)) => V::MysqlStmt(h),
            (Some(Tag::MysqlResult), Some(h)) => V::MysqlResult(h),
            _ => result,
        };
        Ok((output, value))
    }
}

/// Validated input slots and entry timestamp for one invocation.
struct Call<'a> {
    op: Op,
    args: &'a [&'a V],
    grant: u64,
    start: Instant,
    id: u64,
    next: u64,
}

impl Call<'_> {
    /// Apply the operation's public limit and preserve MySQL's explicit timeout identity.
    fn time(
        &self,
        b: &mut Budget<'_>,
        kind: Timeout,
        arg: Option<usize>,
        max: Option<i64>,
    ) -> Result<()> {
        let requested = arg.map(|index| number(self.args[index])).transpose()?;
        let duration = kind
            .duration(requested, max)
            .map_err(|_| Error::InvalidOption)?;
        b.set_deadline(self.start + duration);
        Ok(())
    }
}

impl State {
    /// Remove all locally owned leases of the closing pool before its creator waits for other threads.
    pub(super) fn reclaim_pool(
        &mut self,
        pool: &Pool<Session>,
        mut cleanup: impl FnMut(Connection) -> RuntimeResult<()>,
    ) -> RuntimeResult<()> {
        let mut failure: Option<RuntimeError> = None;
        while let Some(at) = self
            .connections
            .iter()
            .position(|(_, c)| c.belongs_to(pool))
        {
            let (_, connection) = self.connections.swap_remove(at);
            if let Err(error) = cleanup(connection) {
                if let Some(primary) = &mut failure {
                    primary.push_suppressed(error);
                } else {
                    failure = Some(error);
                }
            }
        }
        self.compact();
        failure.map_or(Ok(()), Err)
    }

    /// Dispatch an admitted invocation against the existing result or connection registry.
    fn dispatch(
        &mut self,
        call: Call<'_>,
        at: Option<usize>,
        b: &mut Budget<'_>,
        outcome: &mut Outcome,
    ) -> Result<V> {
        let Call {
            op,
            args,
            id,
            grant,
            next,
            ..
        } = call;
        if let Some((_, entry)) = self.results.iter().find(|(key, _)| *key == id) {
            if op == MysqlResultClose {
                self.release(Tag::MysqlResult, id);
                return Ok(V::None);
            }
            let mut memory = self.request.memory(Driver::Mysql);
            return getter(&entry.data, op, args, &mut memory, b);
        }
        if op == MysqlConnect {
            if self.connections.iter().any(|(_, c)| c.is_direct()) {
                return Err(Error::State);
            }
            let V::Str(alias) = args[0] else {
                return Err(Error::Type);
            };
            alias
                .with_str(|alias| {
                    if alias.len() > 64 {
                        return Err(Error::Limit);
                    }
                    call.time(b, Timeout::Connect, Some(1), Some(5000))?;
                    b.check()?;
                    let profile = profile::take(alias)?;
                    self.reserve_connection()?;
                    let conn = Connection::direct(profile, &self.request, grant, b)?;
                    self.connections.push((next, conn));
                    Ok(V::None)
                })
                .map_err(|_| Error::Type)?
        } else {
            self.dispatch_connection(call, at.ok_or(Error::Closed)?, b, outcome)
        }
    }

    /// Run one operation on an exclusive connection and evict it on revocation or loss of synchronization.
    fn dispatch_connection(
        &mut self,
        call: Call<'_>,
        at: usize,
        b: &mut Budget<'_>,
        outcome: &mut Outcome,
    ) -> Result<V> {
        let Call {
            op,
            args,
            next,
            grant,
            ..
        } = call;
        let cleanup = matches!(op, MysqlClose | MysqlTransactionClose | MysqlStatementClose);
        let current = &self.connections[at].1;
        let lease = if current.retired {
            Err(Error::Closed)
        } else {
            current.check(!cleanup)
        };
        if let Err(error) = lease {
            self.connections.swap_remove(at);
            return if op == MysqlClose && error == Error::Closed {
                Ok(V::None)
            } else {
                Err(error)
            };
        }
        if op == MysqlClose {
            call.time(b, Timeout::Cleanup, None, None)?;
            let (_, session) = self.connections.swap_remove(at);
            return session.close(b).map(|()| V::None).map_err(close_error);
        }
        let c = &mut self.connections[at].1;
        let answer = match op {
            MysqlExec | MysqlQuery => {
                let result = (|| {
                    call.time(b, Timeout::Operation, Some(1), None)?;
                    b.check()?;
                    let permit = self.request.reserve(Driver::Mysql, Resource::Result)?;
                    let capacity = self.results.len() + 1;
                    self.result_slots.reserve_vec(&mut self.results, capacity)?;
                    let mut memory = self.request.memory(Driver::Mysql);
                    let data = c.operation(grant, true, b, |s, handles, b| {
                        s.execute(handles, op == MysqlQuery, &mut memory, outcome, b)
                    })?;
                    b.check()?;
                    c.check(true)?;
                    self.results.push((
                        next,
                        Snapshot {
                            data,
                            _permit: permit,
                            _memory: memory,
                        },
                    ));
                    Ok(V::None)
                })();
                if let Some(stmt) = &mut c.handles.stmt {
                    stmt.clear(&self.request);
                }
                result
            }
            MysqlParamCount | MysqlClear | MysqlBindNull | MysqlBindInt | MysqlBindFloat
            | MysqlBindBool | MysqlBindText | MysqlBindBytes => c.local(b, |handles, b| {
                let stmt = handles.stmt.as_mut().ok_or(Error::Closed)?;
                match op {
                    MysqlParamCount => Ok(V::Int(stmt.slots.len() as i64)),
                    MysqlClear => {
                        stmt.clear(&self.request);
                        Ok(V::None)
                    }
                    _ => {
                        let position = index(args[1])?;
                        stmt.check_bind(position, 0)?;
                        let mut memory = self.request.memory(Driver::Mysql);
                        let value = if op == MysqlBindNull {
                            Value::Null
                        } else {
                            bound(args[2], &mut memory, b, |size| {
                                stmt.check_bind(position, size)
                            })?
                        };
                        b.check()?;
                        stmt.bind(position, (value, memory)).map(|()| V::None)
                    }
                }
            }),
            _ => connection_command(c, call, cleanup, outcome, b).map(|()| V::None),
        };
        let still_owned = c.check(!cleanup);
        if c.retired || still_owned.is_err() {
            self.connections.swap_remove(at);
        }
        let value = answer?;
        still_owned?;
        b.check()?;
        Ok(value)
    }
}

/// Run a non-execute network operation after arming its absolute deadline.
fn connection_command(
    c: &mut Connection,
    call: Call<'_>,
    cleanup: bool,
    outcome: &mut Outcome,
    b: &mut Budget<'_>,
) -> Result<()> {
    let Call {
        op,
        args,
        next,
        grant,
        ..
    } = call;
    if matches!(op, MysqlStatementClose | MysqlTransactionClose) {
        call.time(b, Timeout::Cleanup, None, None)?;
    } else if op == MysqlPing {
        call.time(b, Timeout::Ping, Some(1), None)?;
    } else {
        let arg = if matches!(op, MysqlPrepare | MysqlTxPrepare) {
            2
        } else {
            1
        };
        call.time(b, Timeout::Operation, Some(arg), None)?;
    }
    let result = c.operation(grant, !cleanup, b, |s, handles, b| match op {
        MysqlPing => s.ping(handles, b),
        MysqlBegin => s.begin(handles, next, b),
        MysqlPrepare | MysqlTxPrepare => {
            let V::Str(sql) = args[1] else {
                return Err(Error::Type);
            };
            sql.with_str(|sql| s.prepare(handles, next, sql, op == MysqlTxPrepare, b))
                .map_err(|_| Error::Type)?
        }
        MysqlCommit | MysqlRollback => s.end(handles, op == MysqlCommit, outcome, b),
        MysqlStatementClose => s.statement_close(handles, b),
        MysqlTransactionClose => s.transaction_close(handles, b),
        _ => Err(Error::Internal),
    });
    if matches!(op, MysqlStatementClose | MysqlTransactionClose) {
        result.map_err(close_error)
    } else {
        result
    }
}

/// Keep cleanup deadline failures distinct from ordinary database operation timeouts.
pub(super) fn close_error(error: Error) -> Error {
    if error == Error::Timeout {
        Error::CloseTimeout
    } else {
        error
    }
}
