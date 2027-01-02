//! Request ownership, validation and publication shared by VM and native callers.
use super::*;
use query::{Cell, Rows};
use session::Session;
use std::{
    any::Any,
    rc::Weak,
    sync::Arc,
    time::{Duration, Instant},
};
use xiao_intrinsics::{Capability, PostgresOperation as Op, PostgresOperation::*, ValueType as Ty};
use xiao_runtime::{
    ObjectLayout, RuntimeTypeTag as Tag, RuntimeValue as V, StringHandle,
    component_support::{ComponentHandle, ObjectPayload},
    containers::ArrayHandle,
    time::TimeContext,
};
use xiao_runtime_db::{DbHost, DbRequest, Driver, Lease, Pool, Resource};

/// A direct connection or the current thread's borrow of a pooled connection.
enum Connection {
    Direct(Session),
    Pooled(Lease<Session>),
}

impl Connection {
    /// Check the current connection, statement and transaction identifiers.
    fn owns(&self, id: u64) -> bool {
        match self {
            Self::Direct(session) => session.owns(id),
            Self::Pooled(lease) => lease.value().is_some_and(|session| session.owns(id)),
        }
    }
}

#[derive(Default)]
/// Own one live session and detached result snapshots within an execution request.
struct Request {
    next: u64,
    /// Shared host ledger identity for every PostgreSQL resource in this request.
    db: Option<DbRequest>,
    session: Option<Connection>,
    results: Vec<(u64, Rows)>,
}

/// Typed resource identifier carrying a weak reference to its request owner.
struct Slot {
    owner: Weak<RefCell<Request>>,
    id: u64,
    tag: Tag,
}

impl ObjectPayload for Slot {
    /// Identify the PostgreSQL handle kind represented by this payload.
    fn type_tag(&self) -> Tag {
        self.tag
    }
    /// Report the handle payload layout for its runtime type tag.
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.tag)
    }
    /// Expose the payload for checked immutable downcasting by the runtime.
    fn as_any(&self) -> &dyn Any {
        self
    }
    /// Expose the payload for checked mutable downcasting by the runtime.
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
    /// Release a detached result or retire the live session when an owned handle is dropped.
    fn on_drop(&mut self) -> Result<()> {
        if let Some(owner) = self.owner.upgrade() {
            if let Ok(mut request) = owner.try_borrow_mut() {
                // Never send a Close or ROLLBACK from a destructor. A lost live child
                // also retires the underlying connection, avoiding orphaned server state.
                if request.session.as_ref().is_some_and(|s| s.owns(self.id)) {
                    request.session = None;
                }
                request.results.retain(|(id, _)| *id != self.id);
            }
        }
        Ok(())
    }
}

/// Report an argument slot incompatible with the PostgreSQL intrinsic signature.
fn mismatch() -> RuntimeError {
    RuntimeError::type_mismatch("PostgreSQL parameter", "value slot")
}
/// Report a handle whose request or resource is no longer live.
fn closed() -> RuntimeError {
    RuntimeError::resource_closed()
}

/// Identify intrinsic operations that return a newly owned resource handle.
fn output_tag(op: Op) -> Option<Tag> {
    match op {
        DbPostgresConnect => Some(Tag::PostgresConn),
        DbPostgresBegin => Some(Tag::PostgresTx),
        DbPostgresPrepare | DbPostgresTxPrepare => Some(Tag::PostgresStmt),
        DbPostgresQuery | DbPostgresExec => Some(Tag::PostgresResult),
        _ => None,
    }
}

/// One VM execution or native host scope. Not Send, not a pool.
#[derive(Clone)]
pub struct PgContext {
    clock: Option<Arc<TimeContext>>,
    request: Rc<RefCell<Request>>,
}

impl PgContext {
    /// Construct without observing time, profile or network state.
    pub fn new(clock: Arc<TimeContext>) -> Self {
        Self {
            clock: Some(clock),
            request: Default::default(),
        }
    }

    /// Construct a VM context that shares the caller's database request ledger.
    pub fn with_request(clock: Arc<TimeContext>, request: DbRequest) -> Self {
        Self {
            clock: Some(clock),
            request: Rc::new(RefCell::new(Request {
                db: Some(request),
                ..Request::default()
            })),
        }
    }

    /// Build a native context around the request shared by the controlled entry.
    pub(crate) fn native_with_request(request: DbRequest) -> Self {
        Self {
            clock: None,
            request: Rc::new(RefCell::new(Request {
                db: Some(request),
                ..Request::default()
            })),
        }
    }

    /// Obtain the immutable shared ledger identity, creating the compatibility
    /// request lazily for VM contexts that predate explicit request injection.
    fn db_request(request: &mut Request) -> Result<DbRequest> {
        if let Some(value) = &request.db {
            return Ok(value.clone());
        }
        let value = DbHost::global()
            .request(xiao_intrinsics::KNOWN_CAPABILITY_MASK)
            .map_err(RuntimeError::from)?;
        request.db = Some(value.clone());
        Ok(value)
    }

    /// Obtain the ledger identity used for both direct connections and pools.
    pub(crate) fn shared_db(&self) -> Result<DbRequest> {
        let mut request = self.request.try_borrow_mut().map_err(|_| state())?;
        Self::db_request(&mut request)
    }

    /// Use the VM clock or borrow the clock from the controlled native entry.
    fn clock(&self) -> Arc<TimeContext> {
        self.clock
            .clone()
            .unwrap_or_else(xiao_runtime::component_support::native::current_clock)
    }

    /// Reserve a new connection handle before pool admission or I/O.
    pub(crate) fn publish_lease(
        &self,
        mask: u64,
        acquire: impl FnOnce(Arc<TimeContext>) -> Result<Lease<Session>>,
    ) -> Result<V> {
        let mut request = self.request.try_borrow_mut().map_err(|_| state())?;
        if request.session.is_some() {
            return Err(state());
        }
        let output = self.output_handle(&mut request, Tag::PostgresConn)?;
        let mut lease = acquire(self.clock())?;
        lease.local_operation(mask)?.id = request.next;
        request.session = Some(Connection::Pooled(lease));
        Ok(output)
    }

    /// Consume this context's pooled connection, invalidating its dependent handles.
    pub(crate) fn take_lease(&self, id: u64) -> Result<Lease<Session>> {
        let mut request = self.request.try_borrow_mut().map_err(|_| state())?;
        if let Some(Connection::Pooled(lease)) = &request.session
            && lease.value().is_some_and(|session| session.id == id)
            && let Some(Connection::Pooled(lease)) = request.session.take()
        {
            return Ok(lease);
        }
        Err(closed())
    }

    /// Consume the local lease, if it belongs to the pool that is draining.
    pub(crate) fn take_pool_lease(&self, pool: &Pool<Session>) -> Result<Option<Lease<Session>>> {
        let mut request = self.request.try_borrow_mut().map_err(|_| state())?;
        if let Some(Connection::Pooled(lease)) = &request.session
            && pool.owns(lease)
            && let Some(Connection::Pooled(lease)) = request.session.take()
        {
            return Ok(Some(lease));
        }
        Ok(None)
    }

    /// Allocate a handle with a fresh identifier before performing the operation.
    fn output_handle(&self, request: &mut Request, tag: Tag) -> Result<V> {
        request.next = request.next.checked_add(1).ok_or_else(limit)?;
        let h = ComponentHandle::try_new(Slot {
            owner: Rc::downgrade(&self.request),
            id: request.next,
            tag,
        })?;
        Ok(match tag {
            Tag::PostgresConn => V::PostgresConn(h),
            Tag::PostgresTx => V::PostgresTx(h),
            Tag::PostgresStmt => V::PostgresStmt(h),
            Tag::PostgresResult => V::PostgresResult(h),
            _ => return Err(mismatch()),
        })
    }

    /// Check the number and kinds of arguments, then resolve any request-scoped handle identifier.
    pub(crate) fn validate(&self, op: Op, args: &[&V]) -> Result<u64> {
        if args.len() != op.parameters().len() {
            return Err(mismatch());
        }
        let mut id = 0;
        for (arg, (_, ty)) in args.iter().zip(op.parameters()) {
            let (handle, tag) = match (arg, ty) {
                (V::PostgresConn(h), Ty::PostgresConn) => (h, Tag::PostgresConn),
                (V::PostgresTx(h), Ty::PostgresTx) => (h, Tag::PostgresTx),
                (V::PostgresStmt(h), Ty::PostgresStmt) => (h, Tag::PostgresStmt),
                (V::PostgresResult(h), Ty::PostgresResult) => (h, Tag::PostgresResult),
                (V::Str(_), Ty::Str)
                | (V::Int(_), Ty::Int)
                | (V::Float(_), Ty::Float)
                | (V::Bool(_), Ty::Bool)
                | (V::Array(_), Ty::IntArray) => continue,
                _ => return Err(mismatch()),
            };
            id = handle
                .with_payload(tag, |s: &Slot| {
                    s.owner
                        .ptr_eq(&Rc::downgrade(&self.request))
                        .then_some(s.id)
                })?
                .ok_or_else(closed)?;
        }
        Ok(id)
    }

    /// Execute one registered operation, preserving the caller's interruption type.
    pub fn execute<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        check: impl FnMut() -> std::result::Result<(), C>,
    ) -> std::result::Result<V, Failure<C>> {
        self.execute_with_diagnostics(op, args, mask, check, |_| {})
    }

    /// Deliver a write-outcome diagnostic alongside the caller's original interruption.
    pub fn execute_with_diagnostics<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        check: impl FnMut() -> std::result::Result<(), C>,
        interrupted_with: impl FnOnce(RuntimeError),
    ) -> std::result::Result<V, Failure<C>> {
        self.execute_with_output(op, args, mask, check, || Ok(()), interrupted_with)
    }

    /// Authorize the operation and reserve output storage before running local or network work.
    pub(crate) fn execute_with_output<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        mut check: impl FnMut() -> std::result::Result<(), C>,
        reserve: impl FnOnce() -> Result<()>,
        interrupted_with: impl FnOnce(RuntimeError),
    ) -> std::result::Result<V, Failure<C>> {
        let started = Instant::now();
        let id = self.validate(op, args)?;
        let mask = match &self.request.try_borrow().map_err(|_| state())?.db {
            Some(request) => request.authorize(mask, op.capability())?,
            None => {
                xiao_runtime_db::authorize(mask, op.capability())?;
                mask
            }
        };
        check().map_err(Failure::Interrupted)?;
        let mut interrupted = None;
        let mut checkpoint = || {
            if interrupted.is_none() {
                interrupted = check().err();
            }
            if interrupted.is_some() {
                Err(error("DB_CANCELLED"))
            } else {
                Ok(())
            }
        };
        let mut b = Budget::new(&mut checkpoint);
        let network = op.capability() == Capability::DatabaseNetworkClockAndCrypto;
        let closing = matches!(
            op,
            DbPostgresClose | DbPostgresStmtClose | DbPostgresTxClose
        );
        if network {
            let Some(V::Int(ms)) = args.last() else {
                return Err(mismatch().into());
            };
            b.start(
                *ms,
                if closing {
                    2000
                } else if op == DbPostgresConnect {
                    10_000
                } else {
                    30_000
                },
                xiao_runtime_db::Error::Invalid,
            )?;
            let ms = if op == DbPostgresPing {
                (*ms).min(2000)
            } else {
                *ms
            };
            b.shorten(started + Duration::from_millis(ms as u64));
        }
        reserve()?;
        let mut req = self.request.try_borrow_mut().map_err(|_| state())?;
        let db_request = Self::db_request(&mut req)?;
        let output = output_tag(op)
            .map(|tag| self.output_handle(&mut req, tag))
            .transpose()?;
        let result = (|| {
            if !network {
                let result = req.local(&db_request, op, args, id, mask, &mut b);
                b.check()?;
                return result;
            }
            let next = req.next;
            if op == DbPostgresConnect {
                if req.session.is_some() {
                    return Err(state());
                }
                let V::Str(alias) = args[0] else {
                    return Err(mismatch());
                };
                let session = alias.with_str(|name| {
                    Session::connect(&db_request, next, name, self.clock(), mask, &mut b)
                })?;
                b.check()?;
                req.session = Some(Connection::Direct(session?));
                return Ok(V::None);
            }
            if !req.session.as_ref().is_some_and(|s| s.owns(id)) {
                return if closing { Ok(V::None) } else { Err(closed()) };
            }
            // Quota denial occurs before consuming the current connection.
            b.check()?;
            let _operation = (op != DbPostgresClose)
                .then(|| db_request.reserve(Driver::Postgres, Resource::PostgresOperation))
                .transpose()
                .map_err(admission_error)?;
            // Take ownership across the exchange. Any early exit before a validated
            // ReadyForQuery (including unwinding) drops the socket and its B7 session.
            let mut connection = req.session.take().ok_or_else(closed)?;
            let s = match &mut connection {
                Connection::Direct(session) => session,
                Connection::Pooled(lease) => {
                    if op == DbPostgresClose {
                        // Explicit close of a borrowed connection retires it. Only release can reuse it.
                        return Ok(V::None);
                    }
                    b.bind_lease(lease.control());
                    lease.operation(mask)?
                }
            };
            let b = &mut b;
            s.start(b, closing)?;
            if op == DbPostgresClose {
                let result = s.close(b);
                b.check()?;
                result?;
                return Ok(V::None);
            }
            let outcome = (|| {
                match op {
                    DbPostgresPing => {
                        s.ping(b)?;
                        return Ok(V::Bool(true));
                    }
                    DbPostgresBegin => s.begin(next, b)?,
                    DbPostgresCommit | DbPostgresRollback | DbPostgresTxClose => {
                        s.end(op == DbPostgresCommit, b)?
                    }
                    DbPostgresStmtClose => s.close_statement(b)?,
                    DbPostgresPrepare | DbPostgresTxPrepare => {
                        let V::Str(sql) = args[1] else {
                            return Err(mismatch());
                        };
                        sql.with_str(|sql| s.prepare(id, next, sql, b))??;
                    }
                    DbPostgresQuery | DbPostgresExec => {
                        if req.results.len() >= 4 {
                            if let Some(stmt) = &mut s.stmt {
                                stmt.clear();
                            }
                            return Err(limit());
                        }
                        req.results.try_reserve(1).map_err(|_| allocation())?;
                        let rows = s.execute(&db_request, op == DbPostgresQuery, b)?;
                        b.check()?;
                        req.results.push((next, rows));
                    }
                    _ => return Err(mismatch()),
                }
                Ok(V::None)
            })();
            if let Err(e) = b.check() {
                // A definite ErrorResponse remains primary if draining ReadyForQuery expires.
                if e.code() == "DB_TIMEOUT" && s.server_rejected() && outcome.is_err() {
                    return outcome;
                }
                return Err(s.outcome_error(e));
            }
            let outcome = outcome.map_err(|e| s.outcome_error(e));
            if s.reusable() {
                req.session = Some(connection);
            }
            outcome
        })();
        if result.is_err() && output.is_some() {
            let next = req.next;
            req.results.retain(|(i, _)| *i != next);
            if req.session.as_ref().is_some_and(|s| s.owns(next)) {
                req.session = None;
            }
        }
        if let Some(reason) = interrupted {
            if network {
                req.session = None;
            }
            if let Err(error) = result
                && let Some(cause) = outcome_unknown_cause(&error)
            {
                interrupted_with(cause.clone());
            }
            return Err(Failure::Interrupted(reason));
        }
        Ok(output.unwrap_or(result?))
    }
}

/// Preserve write-outcome diagnostics whether they are primary, a cause, or suppressed.
fn outcome_unknown_cause(error: &RuntimeError) -> Option<&RuntimeError> {
    if error.code() == "DB_OUTCOME_UNKNOWN" {
        return Some(error);
    }
    error
        .cause()
        .filter(|cause| cause.code() == "DB_OUTCOME_UNKNOWN")
        .or_else(|| {
            error
                .suppressed()
                .iter()
                .find(|cause| cause.code() == "DB_OUTCOME_UNKNOWN")
        })
}

impl Request {
    /// Read, advance or release a detached result within its original request.
    fn local(
        &mut self,
        request: &DbRequest,
        op: Op,
        args: &[&V],
        id: u64,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<V> {
        if op == DbPostgresResultClose {
            self.results.retain(|(i, _)| *i != id);
            return Ok(V::None);
        }
        if op == DbPostgresAbort {
            if self.session.as_ref().is_some_and(|s| s.owns(id)) {
                self.session = None;
            }
            return Ok(V::None);
        }
        let pos = match args.get(1) {
            Some(V::Int(pos)) => *pos,
            _ => 0,
        };
        if matches!(args[0], V::PostgresStmt(_)) {
            let connection = self
                .session
                .as_mut()
                .filter(|s| s.owns(id))
                .ok_or_else(closed)?;
            let s = match connection {
                Connection::Direct(session) => session,
                Connection::Pooled(lease) => {
                    b.bind_lease(lease.control());
                    lease.local_operation(mask)?
                }
            };
            s.active()?;
            let stmt = s.stmt.as_mut().ok_or_else(closed)?;
            stmt.bind(request, pos, |max, memory| {
                let cell = match args.get(2) {
                    None if op == DbPostgresBindNull => Cell::Null,
                    Some(V::Bool(v)) => Cell::Bool(*v),
                    Some(V::Int(v)) => Cell::Int(*v),
                    Some(V::Float(v)) => Cell::Float(*v),
                    Some(V::Str(v)) => Cell::Text(v.with_str(|s| {
                        if s.len() > max {
                            return Err(limit());
                        }
                        memory.grow(s.len()).map_err(admission_error)?;
                        query::copy_text_checked(s, b)
                    })??),
                    Some(V::Array(a)) => Cell::Bytes(a.with_elements(|values| {
                        if values.len() > max {
                            return Err(limit());
                        }
                        memory.grow(values.len()).map_err(admission_error)?;
                        let mut bytes = wire::Bytes::new(buffer(values.len())?);
                        for chunk in values.chunks(1024) {
                            b.check()?;
                            for value in chunk {
                                let V::Int(n) = value else {
                                    return Err(mismatch());
                                };
                                bytes.push(u8::try_from(*n).map_err(|_| query::binding())?);
                            }
                        }
                        Ok(std::mem::take(&mut *bytes))
                    })??),
                    _ => return Err(mismatch()),
                };
                b.check()?;
                Ok(cell)
            })?;
            return Ok(V::None);
        }
        let (_, rows) = self
            .results
            .iter_mut()
            .find(|(i, _)| *i == id)
            .ok_or_else(closed)?;
        Ok(match op {
            DbPostgresColumnCount => V::Int(rows.data.columns.len() as i64),
            DbPostgresColumnName => V::Str(StringHandle::new(rows.column(pos)?.name.as_str())?),
            DbPostgresRowCount => V::Int(rows.data.rows.len() as i64),
            DbPostgresRowsAffected => V::Int(rows.affected),
            DbPostgresStep => V::Bool(rows.step()),
            _ => match (op, rows.cell(pos)?) {
                (DbPostgresKind, c) => V::Str(StringHandle::new(c.kind())?),
                (DbPostgresIsNull, c) => V::Bool(matches!(c, Cell::Null)),
                (_, Cell::Null) => return Err(error("DB_NULL")),
                (DbPostgresFetchBool, Cell::Bool(v)) => V::Bool(*v),
                (DbPostgresFetchInt, Cell::Int(v)) => V::Int(*v),
                (DbPostgresFetchFloat, Cell::Float(v)) => V::Float(*v),
                (DbPostgresFetchText, Cell::Text(v)) => V::Str(StringHandle::new(v.as_str())?),
                (DbPostgresFetchBytes, Cell::Bytes(v)) => {
                    let mut memory = request.memory(Driver::Postgres);
                    memory
                        .grow_items(v.len(), size_of::<V>())
                        .map_err(admission_error)?;
                    let mut values = buffer(v.len())?;
                    for chunk in v.chunks(1024) {
                        b.check()?;
                        values.extend(chunk.iter().map(|&n| V::Int(n.into())));
                    }
                    V::Array(ArrayHandle::new(values)?)
                }
                _ => return Err(error("DB_TYPE")),
            },
        })
    }
}

#[cfg(test)]
mod interruption_diagnostic_tests {
    use super::*;

    #[test]
    fn finds_unknown_write_outcome_on_every_runtime_diagnostic_channel() {
        let outcome = error("DB_OUTCOME_UNKNOWN");
        let unknown = outcome_unknown_cause(&outcome).unwrap();
        assert_eq!(unknown.code(), outcome.code());
        let primary = error("DB_CONNECTION_LOST").with_cause(outcome.clone());
        let caused = outcome_unknown_cause(&primary).unwrap();
        assert_eq!(caused.code(), outcome.code());
        let mut suppressed = error("DB_TIMEOUT");
        suppressed.push_suppressed(outcome.clone());
        let secondary = outcome_unknown_cause(&suppressed).unwrap();
        assert_eq!(secondary.code(), outcome.code());
        assert!(outcome_unknown_cause(&error("DB_CANCELLED")).is_none());
    }
}
