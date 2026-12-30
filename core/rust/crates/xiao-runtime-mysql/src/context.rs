//! VM and C ABI share request-local resource ownership and publication rules.
use crate::{
    DbContext, Error, Result, Value,
    codec::MAX_FIELD,
    profile,
    session::{Data, Session},
    timed_budget,
};
use std::{
    any::Any,
    cell::RefCell,
    rc::{Rc, Weak},
};
use xiao_intrinsics::{MysqlOperation as Op, MysqlOperation::*, ValueType as Ty};
use xiao_runtime::{
    ArrayHandle, ObjectLayout, RuntimeError, RuntimeErrorKind, RuntimeResult,
    RuntimeTypeTag as Tag, RuntimeValue as V, StringHandle,
    component_support::{
        ComponentHandle, ObjectPayload,
        values::{Failure, byte_value, require_capability},
    },
};
use zeroize::Zeroizing;

#[derive(Default)]
/// Request ownership of the live session, detached results and monotonically allocated generations.
struct State {
    generation: u64,
    connection: Option<Session>,
    results: Vec<(u64, Data)>,
}

impl State {
    /// Check whether the requested resource tag and generation identify a live request resource.
    fn matches(&self, tag: Tag, token: u64) -> bool {
        if tag == Tag::MysqlResult {
            return self.results.iter().any(|(id, _)| *id == token);
        }
        let Some(c) = &self.connection else {
            return false;
        };
        match tag {
            Tag::MysqlConn => c.token == token,
            Tag::MysqlStmt => c.stmt.as_ref().is_some_and(|s| s.token == token),
            Tag::MysqlTx => c.tx == Some(token),
            _ => false,
        }
    }
    /// Drop a detached result or retire the session when a live connection or child handle is lost.
    fn release(&mut self, tag: Tag, token: u64) {
        if tag == Tag::MysqlResult {
            self.results.retain(|(id, _)| *id != token);
        } else if self.matches(tag, token) {
            // Drop cannot issue commands. A leaked live child poisons its connection.
            self.connection = None;
        }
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
#[derive(Default, Clone)]
pub struct MysqlContext(Rc<RefCell<State>>);

/// Convert a classified driver error to a runtime diagnostic with a stable identity.
fn runtime(error: Error) -> RuntimeError {
    match error {
        Error::Capability(name) => RuntimeError::capability_unavailable(name),
        Error::Closed => RuntimeError::resource_closed(),
        _ => RuntimeError::new(
            if matches!(error, Error::Limit | Error::Timeout | Error::Allocation) {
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
fn text(s: &str) -> Result<V> {
    StringHandle::new(s)
        .map(V::Str)
        .map_err(|_| Error::Allocation)
}

/// Check a runtime string argument and copy it within the specified byte limit.
fn input(v: &V, limit: usize) -> Result<String> {
    let V::Str(s) = v else {
        return Err(Error::Type);
    };
    s.with_str(|s| {
        if s.len() > limit {
            Err(Error::Limit)
        } else {
            Ok(s.to_owned())
        }
    })
    .map_err(|_| Error::Type)?
}

/// Convert a runtime argument into an owned parameter value, checking host progress while copying bytes.
fn bound(v: &V, check: &mut dyn FnMut() -> Result<()>) -> Result<Value> {
    Ok(match v {
        V::Int(i) => Value::Int(*i),
        V::Float(f) => Value::Float(*f),
        V::Bool(x) => Value::Bool(*x),
        V::Str(_) => Value::Text(input(v, MAX_FIELD)?),
        V::Array(a) => a
            .with_elements(|values| {
                if values.len() > MAX_FIELD {
                    return Err(Error::Limit);
                }
                let mut bytes = Zeroizing::new(Vec::new());
                bytes
                    .try_reserve_exact(values.len())
                    .map_err(|_| Error::Allocation)?;
                for chunk in values.chunks(1024) {
                    check()?;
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

/// Read typed write statistics or query cells from a detached result.
fn getter(data: &Data, op: Op, args: &[&V], check: &mut dyn FnMut() -> Result<()>) -> Result<V> {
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
                return text(&col.name);
            }
            text(match col.kind {
                1 | 2 | 3 | 8 | 9 if col.flags & 32 != 0 => "uint",
                1 | 2 | 3 | 8 | 9 => "int",
                4 | 5 => "float",
                6 => "null",
                _ if col.charset == 63 => "bytes",
                _ => "text",
            })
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
                (MysqlGetText, Value::Text(s)) => text(s),
                (MysqlGetBytes, Value::Bytes(bytes)) => {
                    let mut values = Vec::new();
                    values
                        .try_reserve_exact(bytes.len())
                        .map_err(|_| Error::Allocation)?;
                    for chunk in bytes.chunks(1024) {
                        check()?;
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
    /// Execute a private operation with the active request's actual capabilities.
    pub fn execute<C>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> std::result::Result<V, Failure<C>> {
        self.execute_with_output(op, args, mask, checkpoint, || Ok(()))
            .map(|(_, value)| value)
    }

    /// Authorize, validate and reserve storage for an intrinsic result before executing the operation.
    pub(crate) fn execute_with_output<C, O>(
        &self,
        op: Op,
        args: &[&V],
        mask: u64,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
        reserve_output: impl FnOnce() -> RuntimeResult<O>,
    ) -> std::result::Result<(O, V), Failure<C>> {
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
        require_capability(mask, op.capability())?;
        checkpoint().map_err(Failure::Interrupted)?;
        let mut interruption = None;
        let mut check = || {
            checkpoint().map_err(|reason| {
                interruption = Some(reason);
                Error::Cancelled
            })
        };
        // During unwind, release the state borrow before dropping the reserved handle.
        let prepared;
        let mut state = self.0.try_borrow_mut().map_err(|_| runtime(Error::State))?;
        if let Some((tag, id)) = token {
            if !state.matches(tag, id) {
                if matches!(
                    op,
                    MysqlClose | MysqlStatementClose | MysqlTransactionClose | MysqlResultClose
                ) {
                    return Ok((reserve_output()?, V::None));
                }
                return Err(RuntimeError::resource_closed().into());
            }
        }
        let output = reserve_output()?;
        state.generation = state
            .generation
            .checked_add(1)
            .ok_or_else(|| runtime(Error::Limit))?;
        let next = state.generation;
        let tag = match op {
            MysqlConnect => Some(Tag::MysqlConn),
            MysqlPrepare | MysqlTxPrepare => Some(Tag::MysqlStmt),
            MysqlBegin => Some(Tag::MysqlTx),
            MysqlExec | MysqlQuery => Some(Tag::MysqlResult),
            _ => None,
        };
        prepared = tag
            .map(|tag| {
                ComponentHandle::try_new(Slot {
                    owner: Rc::downgrade(&self.0),
                    token: next,
                    tag,
                })
            })
            .transpose()?;
        let id = token.map_or(0, |(_, id)| id);
        let answer = state.dispatch(op, args, mask, id, &mut check);
        if state.connection.as_ref().is_some_and(|c| !c.live()) {
            state.connection = None;
        }
        if interruption.is_none() {
            if let Err(reason) = checkpoint() {
                interruption = Some(reason);
            }
        }
        if interruption.is_some() {
            state.connection = None;
        }
        drop(state);
        if let Some(reason) = interruption {
            return Err(Failure::Interrupted(reason));
        }
        let result = answer.map_err(runtime)?;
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

impl State {
    /// Dispatch a validated action against the request-owned session or result.
    fn dispatch(
        &mut self,
        op: Op,
        args: &[&V],
        mask: u64,
        id: u64,
        check: &mut dyn FnMut() -> Result<()>,
    ) -> Result<V> {
        let next = self.generation;
        if let Some((_, data)) = self.results.iter().find(|(k, _)| *k == id) {
            if op == MysqlResultClose {
                self.release(Tag::MysqlResult, id);
                return Ok(V::None);
            }
            return getter(data, op, args, check);
        }
        if op == MysqlConnect {
            if self.connection.is_some() {
                return Err(Error::State);
            }
            let grant = DbContext::new(mask)?.network(mask)?;
            let mut b = timed_budget(number(args[1])?, 5000, check)?;
            let profile = profile::take(&input(args[0], 64)?)?;
            self.connection = Some(Session::connect(next, profile, grant, &mut b)?);
            return Ok(V::None);
        }
        if op == MysqlClose {
            let session = self.connection.take().ok_or(Error::Closed)?;
            session.close(&mut timed_budget(2000, 2000, check)?)?;
            return Ok(V::None);
        }
        let c = self.connection.as_mut().ok_or(Error::Closed)?;
        match op {
            MysqlPing => c.ping(&mut timed_budget(number(args[1])?, 2000, check)?)?,
            MysqlBegin => c.begin(next, &mut timed_budget(number(args[1])?, 30000, check)?)?,
            MysqlCommit | MysqlRollback => c.end(
                op == MysqlCommit,
                &mut timed_budget(number(args[1])?, 30000, check)?,
            )?,
            MysqlTransactionClose => c.transaction_close(&mut timed_budget(2000, 2000, check)?)?,
            MysqlPrepare | MysqlTxPrepare => {
                let mut b = timed_budget(number(args[2])?, 30000, check)?;
                let V::Str(sql) = args[1] else {
                    return Err(Error::Type);
                };
                sql.with_str(|sql| c.prepare(next, sql, op == MysqlTxPrepare, &mut b))
                    .map_err(|_| Error::Type)??;
            }
            MysqlStatementClose => c.statement_close(&mut timed_budget(2000, 2000, check)?)?,
            MysqlExec | MysqlQuery => {
                let result = (|| {
                    let mut b = timed_budget(number(args[1])?, 30000, check)?;
                    if self.results.len() >= 2 {
                        return Err(Error::Limit);
                    }
                    self.results
                        .try_reserve_exact(1)
                        .map_err(|_| Error::Allocation)?;
                    c.execute(op == MysqlQuery, &mut b)
                })();
                if let Some(s) = &mut c.stmt {
                    s.clear();
                }
                self.results.push((next, result?));
            }
            _ => {
                let stmt = c.stmt.as_mut().ok_or(Error::Closed)?;
                match op {
                    MysqlParamCount => return Ok(V::Int(stmt.slots.len() as i64)),
                    MysqlClear => stmt.clear(),
                    MysqlBindNull => stmt.bind(index(args[1])?, Value::Null)?,
                    _ if args.len() == 3 => stmt.bind(index(args[1])?, bound(args[2], check)?)?,
                    _ => return Err(Error::Type),
                }
            }
        }
        Ok(V::None)
    }
}
