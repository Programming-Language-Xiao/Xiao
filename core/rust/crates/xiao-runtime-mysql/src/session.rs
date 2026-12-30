//! One exclusive connection, one statement and at most one transaction.
use crate::{
    Budget, Column, Error, Profile, Result, Rows, Stats, Value, auth, codec,
    sql::{self, Kind},
    wire::Wire,
};
use std::time::{Duration, Instant};
use xiao_runtime_db::{MAX_BIND_BYTES, Permit, Quota};
use zeroize::Zeroizing;

/// Commit the current transaction and leave the session outside a transaction.
const COMMIT: &[u8] = b"\x03COMMIT AND NO CHAIN NO RELEASE";
/// Roll back the current transaction and retain the session.
const ROLLBACK: &[u8] = b"\x03ROLLBACK AND NO CHAIN NO RELEASE";

// A conservative process-wide ceiling also bounds every target and peer.
/// Process-wide MySQL connection quota, including handshakes in progress.
static CONNECTIONS: Quota<8> = Quota::new();

/// Materialized query rows or write statistics returned by a completed statement.
pub(crate) enum Data {
    Query(Rows),
    Write(Stats),
}

/// One server-side prepared statement with staged, single-use bindings.
pub(crate) struct Statement {
    /// Request-local generation recorded by the statement handle.
    pub token: u64,
    id: u32,
    cols: usize,
    /// Zero-based parameter slots, with an empty slot indicating a missing binding.
    pub slots: Vec<Option<Value>>,
    bound: usize,
}

impl Statement {
    /// Drop all staged parameter values and reset the aggregate binding byte count.
    pub fn clear(&mut self) {
        self.slots.fill_with(|| None);
        self.bound = 0;
    }
    /// Fill one zero-based parameter slot after checking its state and the per-value and aggregate limits.
    pub fn bind(&mut self, index: usize, value: Value) -> Result<()> {
        let slot = self.slots.get_mut(index).ok_or(Error::Bind)?;
        if slot.is_some() {
            return Err(Error::Bind);
        }
        let size = match &value {
            Value::Text(t) => t.len(),
            Value::Bytes(b) => b.len(),
            Value::Bool(_) => 1,
            Value::Null => 0,
            Value::Float(f) if !f.is_finite() => return Err(Error::Bind),
            _ => 8,
        };
        if size > codec::MAX_FIELD {
            return Err(Error::Limit);
        }
        codec::debit(&mut self.bound, size, MAX_BIND_BYTES)?;
        *slot = Some(value);
        Ok(())
    }
    /// Consume bindings and encode the command after checking the expected statement result kind.
    fn encode(&mut self, query: bool) -> Result<Zeroizing<Vec<u8>>> {
        let values: Option<Vec<_>> = self.slots.iter_mut().map(Option::take).collect();
        self.clear();
        if query != (self.cols != 0) {
            return Err(Error::State);
        }
        codec::execute(self.id, &values.ok_or(Error::Bind)?)
    }
}

/// One SQL session with a lifetime limit, active transaction state and at most one prepared statement.
pub(crate) struct Session {
    wire: Option<Wire>,
    _permit: Permit,
    until: Instant,
    /// Request-local generation recorded by the connection handle.
    pub token: u64,
    /// Generation of the active transaction, when present.
    pub tx: Option<u64>,
    rollback_only: bool,
    tx_end: Option<Instant>,
    /// The prepared statement currently owned by this connection.
    pub stmt: Option<Statement>,
}

/// Read the next packet and classify server errors and unsupported local file requests.
fn reply(wire: &mut Wire, b: &mut Budget<'_>) -> Result<Zeroizing<Vec<u8>>> {
    let packet = wire.receive(b)?;
    match packet[0] {
        0xff => Err(codec::server_error(&packet)),
        0xfb => Err(Error::Unsupported), // No LOCAL INFILE response, even an empty one.
        _ => Ok(packet),
    }
}

/// Read the announced parameter or column definitions and check their terminating status.
fn definitions(
    wire: &mut Wire,
    b: &mut Budget<'_>,
    n: usize,
    param: bool,
    in_tx: bool,
    decoded: &mut usize,
) -> Result<Vec<Column>> {
    let mut out = Vec::new();
    out.try_reserve_exact(n).map_err(|_| Error::Allocation)?;
    for _ in 0..n {
        let packet = reply(wire, b)?;
        out.push(codec::column(&packet, decoded, param)?);
    }
    if n != 0 {
        codec::eof(&reply(wire, b)?, in_tx)?;
    }
    Ok(out)
}

/// Validate the execute response and materialize its write statistics or bounded row snapshot.
fn result(wire: &mut Wire, b: &mut Budget<'_>, expected: usize, in_tx: bool) -> Result<Data> {
    let first = reply(wire, b)?;
    if expected == 0 {
        return codec::ok(&first, in_tx).map(Data::Write);
    }
    if codec::count(&first)? != expected {
        return Err(Error::Protocol);
    }
    let mut decoded = size_of::<Rows>();
    let columns = definitions(wire, b, expected, false, in_tx, &mut decoded)?;
    let mut rows = Vec::new();
    loop {
        let packet = reply(wire, b)?;
        if packet[0] == 0xfe {
            codec::eof(&packet, in_tx)?;
            return Ok(Data::Query(Rows { columns, rows }));
        }
        if rows.len() >= codec::MAX_ROWS || (rows.len() + 1) * expected > 100_000 {
            return Err(Error::Limit);
        }
        rows.try_reserve_exact(1).map_err(|_| Error::Allocation)?;
        rows.push(codec::row(&packet, &columns, &mut decoded)?);
    }
}

impl Session {
    /// Reserve a connection, log in to the pinned peer and establish the required SQL session settings.
    pub fn connect(token: u64, profile: Profile, mask: u64, b: &mut Budget<'_>) -> Result<Self> {
        let permit = CONNECTIONS.reserve().ok_or(Error::Limit)?;
        let until = Instant::now() + Duration::from_secs(90);
        let mut wire = Wire::open(&profile, mask, b)?;
        auth::login(&mut wire, profile, b)?;
        let mut session = Self {
            wire: Some(wire),
            _permit: permit,
            until,
            token,
            tx: None,
            rollback_only: false,
            tx_end: None,
            stmt: None,
        };
        for cmd in [
            b"\x03SET autocommit = 1".as_slice(),
            b"\x03SET NAMES utf8mb4",
            b"\x03SET time_zone = '+00:00'",
            b"\x03SET sql_mode = 'STRICT_ALL_TABLES,NO_BACKSLASH_ESCAPES'",
        ] {
            session.control(cmd, false, b)?;
        }
        Ok(session)
    }

    /// Report whether the session still owns a usable wire.
    pub fn live(&self) -> bool {
        self.wire.is_some()
    }

    // Take ownership before any I/O. Only a complete response, including a
    // well-formed server error, can return the wire to the same generation.
    /// Borrow the wire for an exchange and retain it only after reaching a valid response boundary.
    fn exchange<T>(
        &mut self,
        b: &mut Budget<'_>,
        write: bool,
        op: impl FnOnce(&mut Wire, &mut Budget<'_>) -> Result<T>,
    ) -> Result<T> {
        let mut wire = self.wire.take().ok_or(Error::Closed)?;
        b.shorten(self.tx_end.unwrap_or(self.until).min(self.until));
        b.check()?;
        let answer = op(&mut wire, b);
        b.check()?;
        match &answer {
            Ok(_) => (),
            Err(
                Error::Constraint
                | Error::Server
                | Error::Permission
                | Error::Syntax
                | Error::NotFound
                | Error::LockTimeout
                | Error::Interrupted
                | Error::ServerTimeout,
            ) => {
                self.rollback_only = self.tx.is_some();
            }
            Err(Error::Disconnected | Error::Truncated | Error::Tls) if write => {
                return Err(Error::OutcomeUnknown);
            }
            Err(_) => return answer,
        }
        wire.boundary(b)?;
        self.wire = Some(wire);
        answer
    }

    /// Send a fixed control command and verify the resulting transaction status.
    fn control(
        &mut self,
        command: &'static [u8],
        expect_tx: bool,
        b: &mut Budget<'_>,
    ) -> Result<()> {
        self.exchange(b, command == COMMIT, |w, b| {
            w.command(command, b)?;
            codec::ok(&reply(w, b)?, expect_tx).map(drop)
        })
    }

    /// Probe an idle session with a protocol ping outside a transaction.
    pub fn ping(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() {
            return Err(Error::State);
        }
        self.control(&[14], false, b)
    }

    /// Begin a transaction on an idle session and record its generation and deadline.
    pub fn begin(&mut self, token: u64, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() || self.stmt.is_some() {
            return Err(Error::State);
        }
        self.control(b"\x03START TRANSACTION", true, b)?;
        self.tx = Some(token);
        self.tx_end = Some(Instant::now() + Duration::from_secs(30));
        Ok(())
    }

    /// Commit or roll back an active transaction without an open statement, retiring the wire on failure.
    pub fn end(&mut self, commit: bool, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_none() || self.stmt.is_some() || commit && self.rollback_only {
            return Err(Error::State);
        }
        let result = self.control(if commit { COMMIT } else { ROLLBACK }, false, b);
        self.tx = None;
        self.tx_end = None;
        self.rollback_only = false;
        if result.is_err() {
            self.wire = None;
        }
        result
    }

    /// Validate SQL and the server definition counts before installing a new prepared statement.
    pub fn prepare(
        &mut self,
        token: u64,
        sql: &str,
        transactional: bool,
        b: &mut Budget<'_>,
    ) -> Result<()> {
        if self.tx.is_some() != transactional || self.stmt.is_some() || self.rollback_only {
            return Err(Error::State);
        }
        let (kind, count) = sql::validate(sql)?;
        let mut data = Zeroizing::new(Vec::new());
        data.try_reserve_exact(sql.len() + 1)
            .map_err(|_| Error::Allocation)?;
        data.push(0x16);
        data.extend_from_slice(sql.as_bytes());
        let stmt = self.exchange(b, false, |w, b| {
            w.command(&data, b)?;
            let (id, params, cols) = codec::prepare_ok(&reply(w, b)?)?;
            if params != count || (cols > 0) != (kind == Kind::Select) {
                return Err(Error::Protocol);
            }
            let mut decoded = 0;
            definitions(w, b, params, true, transactional, &mut decoded)?;
            definitions(w, b, cols, false, transactional, &mut decoded)?;
            Ok(Statement {
                token,
                id,
                cols,
                slots: (0..params).map(|_| None).collect(),
                bound: 0,
            })
        })?;
        self.stmt = Some(stmt);
        Ok(())
    }

    /// Consume prepared bindings and execute within the session and transaction budgets.
    pub fn execute(&mut self, query: bool, b: &mut Budget<'_>) -> Result<Data> {
        let stmt = self.stmt.as_mut().ok_or(Error::Closed)?;
        if self.rollback_only {
            stmt.clear();
            return Err(Error::State);
        }
        let data = stmt.encode(query)?;
        let cols = stmt.cols;
        let in_tx = self.tx.is_some();
        self.exchange(b, !query, |w, b| {
            w.command(&data, b)?;
            result(w, b, cols, in_tx)
        })
    }

    /// Remove the prepared statement and send its server-side close command.
    pub fn statement_close(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if let Some(stmt) = self.stmt.take() {
            let mut payload = [0x19; 5];
            payload[1..].copy_from_slice(&stmt.id.to_le_bytes());
            self.exchange(b, false, |w, b| w.command(&payload, b))?;
        }
        Ok(())
    }

    /// Close the active statement and roll back the current transaction if present.
    pub fn transaction_close(&mut self, b: &mut Budget<'_>) -> Result<()> {
        self.statement_close(b)?;
        if self.tx.is_some() {
            self.end(false, b)?;
        }
        Ok(())
    }

    /// Consume the session, clean up transaction state and finish the wire when it is still live.
    pub fn close(mut self, b: &mut Budget<'_>) -> Result<()> {
        self.transaction_close(b)?;
        if let Some(mut wire) = self.wire.take() {
            wire.finish(b)?;
        }
        Ok(())
    }
}
