//! Per-request, thread-local ownership and explicit transaction state.

use std::collections::HashMap;

use xiao_runtime::component_support::values::reserve;
use xiao_runtime::containers::ArrayHandle;
use xiao_runtime_db::{Bindings, MAX_SQL, MAX_VALUE, Output, Permit, Quota, Value};

use super::{Budget, Error, Op, RuntimeError, RuntimeResult, Tag, V, backend::Database, int, text};

/// Process-wide cap on live SQLite connections, including those still opening.
static CONNECTIONS: Quota<32> = Quota::new();

/// Own a connection and quota permit together with its current transaction state.
struct Session {
    db: Database,
    _permit: Permit,
    tx: Option<u64>,
    rollback_only: bool,
}

/// Store a validated SQL template and its staged bindings for one connection or transaction.
struct Prepared {
    conn: u64,
    tx: Option<u64>,
    sql: String,
    bindings: Bindings,
}

#[derive(Default)]
/// Registry of connections, statements and detached results owned by one request.
pub(super) struct Resources {
    next: u64,
    sessions: HashMap<u64, Session>,
    statements: HashMap<u64, Prepared>,
    results: HashMap<u64, Output>,
}

impl Resources {
    /// Allocate a monotonically increasing handle key, with failure on exhaustion.
    pub fn next_key(&mut self) -> RuntimeResult<u64> {
        self.next = self.next.checked_add(1).ok_or(Error::Limit)?;
        Ok(self.next)
    }

    /// Find the connection whose active transaction has the specified handle key.
    fn tx_owner(&self, key: u64) -> Option<u64> {
        self.sessions
            .iter()
            .find_map(|(&id, s)| (s.tx == Some(key)).then_some(id))
    }

    /// Release the tagged resource and unwind any transaction and statements it owns.
    pub fn close(&mut self, tag: Tag, key: u64) -> RuntimeResult<()> {
        match tag {
            Tag::SqliteConn => {
                self.statements.retain(|_, s| s.conn != key);
                if let Some(session) = self.sessions.remove(&key) {
                    session.db.rollback()?;
                }
            }
            Tag::SqliteTx => {
                if let Some(conn) = self.tx_owner(key) {
                    self.statements.retain(|_, s| s.tx != Some(key));
                    let session = self.sessions.get_mut(&conn).ok_or(Error::Internal)?;
                    if let Err(error) = session.db.rollback() {
                        self.sessions.remove(&conn);
                        return Err(error);
                    }
                    session.tx = None;
                    session.rollback_only = false;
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

    /// Run an authorized intrinsic against live registry entries and place any new resource at the reserved key.
    pub fn dispatch(
        &mut self,
        op: Op,
        args: &[&V],
        key: u64,
        out: u64,
        budget: &Budget,
    ) -> RuntimeResult<V> {
        use Op::*;
        match op {
            Connect | OpenMemory => {
                if self.sessions.len() >= 8 {
                    return Err(Error::Limit.into());
                }
                let permit = CONNECTIONS.reserve().ok_or(Error::Limit)?;
                let db = if op == OpenMemory {
                    Database::open(":memory:", "memory", budget)?
                } else {
                    Database::open(&text(args[0], 4096)?, &text(args[1], 16)?, budget)?
                };
                self.sessions.insert(
                    out,
                    Session {
                        db,
                        _permit: permit,
                        tx: None,
                        rollback_only: false,
                    },
                );
            }
            Close => self.close(Tag::SqliteConn, key)?,
            StmtClose => self.close(Tag::SqliteStmt, key)?,
            ResultClose => self.close(Tag::SqliteResult, key)?,
            TxClose | Rollback => {
                if op == Rollback && self.tx_owner(key).is_none() {
                    return Err(Error::State.into());
                }
                self.close(Tag::SqliteTx, key)?;
            }
            Ping | Begin => {
                let session = self
                    .sessions
                    .get_mut(&key)
                    .ok_or_else(RuntimeError::resource_closed)?;
                if session.tx.is_some() {
                    return Err(Error::State.into());
                }
                session.db.start(budget)?;
                if op == Ping {
                    session.db.ping()?;
                    return Ok(V::Bool(true));
                }
                if self.statements.values().any(|s| s.conn == key) {
                    return Err(Error::State.into());
                }
                session.db.internal("BEGIN DEFERRED")?;
                session.tx = Some(out);
            }
            Commit => {
                let conn = self.tx_owner(key).ok_or(Error::State)?;
                let session = self.sessions.get_mut(&conn).ok_or(Error::Internal)?;
                if session.rollback_only || self.statements.values().any(|s| s.tx == Some(key)) {
                    return Err(Error::State.into());
                }
                session.db.start(budget)?;
                if let Err(error) = session.db.internal("COMMIT") {
                    if session.db.is_autocommit() {
                        session.tx = None;
                    } else if error.code() != "DB_BUSY" {
                        session.rollback_only = true;
                    }
                    return Err(error);
                }
                session.tx = None;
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
                    .get(&conn)
                    .ok_or_else(RuntimeError::resource_closed)?;
                if session.tx != tx || session.rollback_only {
                    return Err(Error::State.into());
                }
                if self.statements.values().filter(|s| s.conn == conn).count() >= 8 {
                    return Err(Error::Limit.into());
                }
                let sql = text(args[1], MAX_SQL)?;
                session.db.start(budget)?;
                let bindings = session
                    .db
                    .user(&sql, |stmt, _| Bindings::new(stmt.parameter_count()))?;
                self.statements.insert(
                    out,
                    Prepared {
                        conn,
                        tx,
                        sql,
                        bindings,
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
                if session.tx != stmt.tx || session.rollback_only {
                    return Err(Error::State.into());
                }
                if !matches!(op, Query | Exec) {
                    let value = binding(args.get(2).copied(), budget)?;
                    stmt.bindings.bind(int(args[1]), value)?;
                    return Ok(V::None);
                }
                let values = stmt.bindings.take()?;
                if self.results.len() >= 8 {
                    return Err(Error::Limit.into());
                }
                session.db.start(budget)?;
                match session.db.execute(&stmt.sql, &values, op == Query, budget) {
                    Ok(result) => {
                        self.results.insert(out, result);
                    }
                    Err(mut error) => {
                        if session.db.is_autocommit() {
                            if let Some(tx) = session.tx.take() {
                                self.statements.retain(|_, s| s.tx != Some(tx));
                            }
                        } else if session.tx.is_some() {
                            session.rollback_only = true;
                        } else {
                            let key = stmt.conn;
                            if let Err(cleanup) = self.close(Tag::SqliteConn, key) {
                                error.push_suppressed(cleanup);
                            }
                        }
                        return Err(error);
                    }
                }
            }
            _ => {
                let result = self
                    .results
                    .get_mut(&key)
                    .ok_or_else(RuntimeError::resource_closed)?;
                return read(result, op, args, budget);
            }
        }
        Ok(V::None)
    }
}

/// Copy a validated binding into an owned scalar, checking the byte budget during array conversion.
fn binding(input: Option<&V>, budget: &Budget) -> RuntimeResult<Value> {
    Ok(match input {
        None => Value::Null,
        Some(V::Int(i)) => Value::Int(*i),
        Some(V::Bool(b)) => Value::Int(i64::from(*b)),
        Some(V::Float(f)) => Value::Float(*f),
        Some(v @ V::Str(_)) => Value::Text(text(v, MAX_VALUE)?),
        Some(V::Array(array)) => array.with_elements(|values| -> RuntimeResult<_> {
            if values.len() > MAX_VALUE {
                return Err(Error::Limit.into());
            }
            let mut bytes = reserve(values.len(), "SQLite bytes")?;
            for chunk in values.chunks(1024) {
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
fn read(result: &mut Output, op: Op, args: &[&V], budget: &Budget) -> RuntimeResult<V> {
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
        return V::new_string(rows.name(index)?);
    }
    match (op, rows.cell(index)?) {
        (Kind, v) => V::new_string(v.kind()),
        (IsNull, v) => Ok(V::Bool(matches!(v, Value::Null))),
        (FetchInt, Value::Int(i)) => Ok(V::Int(*i)),
        (FetchBool, Value::Int(i @ (0 | 1))) => Ok(V::Bool(*i == 1)),
        (FetchFloat, Value::Float(f)) => Ok(V::Float(*f)),
        (FetchText, Value::Text(s)) => V::new_string(s),
        (FetchBytes, Value::Bytes(b)) => {
            let mut values = reserve(b.len(), "SQLite byte array")?;
            for chunk in b.chunks(1024) {
                budget.check()?;
                values.extend(chunk.iter().map(|v| V::Int(i64::from(*v))));
            }
            ArrayHandle::try_new(values).map(V::Array)
        }
        _ => Err(Error::Type.into()),
    }
}
