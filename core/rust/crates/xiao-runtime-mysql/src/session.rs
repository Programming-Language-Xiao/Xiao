//! Exclusive connections, prepared statements and explicit transactions.

#[cfg(test)]
use crate::codec::Cursor;
use crate::{
    Budget, Column, DbRequest, Error, Profile, Result, Rows, Stats, Value, auth, codec,
    sql::{self, Kind},
    wire::{Packet, Wire},
};
use std::net::SocketAddr;
use std::time::{Duration, Instant};
use xiao_runtime_db::{
    CHECK_BYTES, ConnectionPermit, ConnectionPhase, Driver, Lease, MAX_BIND_BYTES, Memory,
    RESULT_CELLS, Reservation, Resource, TRANSACTION_LIFETIME, Target, write_outcome,
};

/// Commit and explicitly leave the session outside a transaction.
const COMMIT: &[u8] = b"\x03COMMIT AND NO CHAIN NO RELEASE";
/// Roll back and explicitly leave the session outside a transaction.
const ROLLBACK: &[u8] = b"\x03ROLLBACK AND NO CHAIN NO RELEASE";

/// Materialized query rows or write statistics returned by a completed statement.
pub(crate) enum Data {
    Query(Rows),
    Write(Stats),
}

/// Command dispatch and confirmation are tracked until the caller publishes its result.
#[derive(Default)]
pub(crate) struct Outcome {
    dispatched: bool,
    confirmed: bool,
}

impl Outcome {
    /// Identify an operation that may have produced side effects without a verified terminal reply.
    pub fn unknown(&self) -> bool {
        write_outcome(self.dispatched, self.confirmed, Error::Internal) == Error::OutcomeUnknown
    }
}

#[cfg(test)]
/// Convert a test-only binary-protocol connection identifier to the public integer range.
fn fixture_connection_id(value: &[u8]) -> Result<i64> {
    let value = std::str::from_utf8(value).map_err(|_| Error::Encoding)?;
    let connection_id = value.parse().map_err(|_| Error::Protocol)?;
    (connection_id > 0)
        .then_some(connection_id)
        .ok_or(Error::Protocol)
}

#[cfg(test)]
/// Read one nullable length-encoded column from a text-protocol row.
fn fixture_text_field<'a>(row: &mut Cursor<'a>) -> Result<Option<&'a [u8]>> {
    if row.0.first() == Some(&0xfb) {
        row.byte()?;
        Ok(None)
    } else {
        row.field().map(Some)
    }
}

#[cfg(test)]
/// Add a synthetic stage label to bounded service fixture diagnostics.
fn fixture_stage<T>(stage: &'static str, result: Result<T>) -> Result<T> {
    result.inspect_err(|error| {
        eprintln!(
            "MySQL reset fixture stage {stage} failed with {}",
            error.code()
        );
    })
}

#[cfg(test)]
/// Decode reset probe metadata with a static column index on failures.
fn fixture_session_columns(
    wire: &mut Wire,
    budget: &mut Budget<'_>,
    decoded: &mut usize,
    memory: &mut Memory,
) -> Result<Vec<Column>> {
    let mut columns = Vec::new();
    memory.reserve_vec(&mut columns, 7)?;
    for index in 0..7 {
        let packet = fixture_stage(
            "session column definition packet",
            continuation(wire, budget),
        )?;
        let column =
            codec::column(&packet, decoded, false, memory, budget).inspect_err(|error| {
                eprintln!(
                    "MySQL reset fixture column {index} metadata failed with {}",
                    error.code()
                );
            })?;
        columns.push(column);
    }
    codec::eof(&continuation(wire, budget)?, false)?;
    Ok(columns)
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
    staged: Memory,
    _slots: Memory,
    _permit: Reservation,
}

impl Statement {
    /// Drop all staged parameter values and return their storage charge.
    pub fn clear(&mut self, request: &DbRequest) {
        self.slots.fill_with(|| None);
        self.staged = request.memory(Driver::Mysql);
        self.bound = 0;
    }

    /// Validate the slot and the prospective byte total before copying a binding.
    pub fn check_bind(&self, index: usize, size: usize) -> Result<()> {
        if self.slots.get(index).ok_or(Error::Bind)?.is_some() {
            return Err(Error::Bind);
        }
        if size > codec::MAX_FIELD {
            return Err(Error::Limit);
        }
        let mut total = self.bound;
        codec::debit(&mut total, size, MAX_BIND_BYTES)
    }

    /// Install a checked binding, keeping all owned bytes charged until clear or close.
    pub fn bind(&mut self, index: usize, (value, memory): (Value, Memory)) -> Result<()> {
        let size = match &value {
            Value::Text(t) => t.len(),
            Value::Bytes(b) => b.len(),
            Value::Bool(_) => 1,
            Value::Null => 0,
            Value::Float(f) if !f.is_finite() => return Err(Error::Bind),
            _ => 8,
        };
        self.check_bind(index, size)?;
        self.bound += size;
        self.slots[index] = Some(value);
        self.staged.absorb(memory);
        Ok(())
    }
}

/// An active transaction's handle, lifetime and commit eligibility.
struct Transaction {
    token: u64,
    end: Instant,
    rollback_only: bool,
}

#[derive(Default)]
/// Statement and transaction ownership belong to the lease, not the idle session.
pub(crate) struct Handles {
    /// The one prepared statement owned by this connection generation.
    pub stmt: Option<Statement>,
    tx: Option<Transaction>,
}

/// Physical session whose synchronized state can move between host threads after reset.
pub(crate) struct Session {
    wire: Wire,
    clean: bool,
    until: Instant,
    database: String,
    _memory: Memory,
}

/// Distinguish a validated first response from a protocol, transport or control failure.
fn response<T>(
    wire: &mut Wire,
    b: &mut Budget<'_>,
    decode: impl FnOnce(Packet, &mut Wire, &mut Budget<'_>) -> Result<T>,
) -> Result<Result<T>> {
    let packet = wire.receive(b)?;
    match packet[0] {
        0xff => match codec::server_error(&packet) {
            Error::Protocol => Err(Error::Protocol),
            error => Ok(Err(error)),
        },
        0xfb => Err(Error::Unsupported), // Never send a LOCAL INFILE reply.
        _ => decode(packet, wire, b).map(Ok),
    }
}

/// Read a definition or row and retire the exchange on any unexpected response.
fn continuation(wire: &mut Wire, b: &mut Budget<'_>) -> Result<Packet> {
    response(wire, b, |packet, _, _| Ok(packet))?
}

/// Read exactly the announced definitions and verify their terminating status.
fn definitions(
    wire: &mut Wire,
    b: &mut Budget<'_>,
    n: usize,
    param: bool,
    in_tx: bool,
    decoded: &mut usize,
    memory: &mut Memory,
) -> Result<Vec<Column>> {
    let mut out = Vec::new();
    memory.reserve_vec(&mut out, n)?;
    for _ in 0..n {
        let packet = continuation(wire, b)?;
        out.push(codec::column(&packet, decoded, param, memory, b)?);
    }
    if n != 0 {
        codec::eof(&continuation(wire, b)?, in_tx)?;
    }
    Ok(out)
}

/// Materialize a complete bounded binary result or validate a single write OK.
fn result(
    first: Packet,
    wire: &mut Wire,
    b: &mut Budget<'_>,
    expected: usize,
    in_tx: bool,
    memory: &mut Memory,
) -> Result<Data> {
    if expected == 0 {
        return codec::ok(&first, in_tx).map(Data::Write);
    }
    if codec::count(&first)? != expected {
        return Err(Error::Protocol);
    }
    drop(first);
    let mut decoded = size_of::<Rows>();
    let columns = definitions(wire, b, expected, false, in_tx, &mut decoded, memory)?;
    let mut rows = Vec::new();
    loop {
        let packet = continuation(wire, b)?;
        if packet[0] == 0xfe {
            codec::eof(&packet, in_tx)?;
            return Ok(Data::Query(Rows { columns, rows }));
        }
        if rows.len() >= codec::MAX_ROWS || (rows.len() + 1) * expected > RESULT_CELLS {
            return Err(Error::Limit);
        }
        if rows.len() == rows.capacity() {
            let capacity = (rows.capacity() * 2).clamp(1, codec::MAX_ROWS);
            memory.reserve_vec(&mut rows, capacity)?;
        }
        rows.push(codec::row(&packet, &columns, &mut decoded, memory, b)?);
    }
}

impl Session {
    /// Open on the pinned peer after its physical slot has been reserved.
    pub fn connect(
        profile: Profile,
        request: &DbRequest,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        let until = Instant::now() + Duration::from_secs(90);
        let mut memory = request.memory(Driver::Mysql);
        let database = codec::copy_text(profile.target.database.as_bytes(), &mut memory, b)?;
        let mut wire = Wire::open(&profile, request, mask, b)?;
        auth::login(&mut wire, profile, until, b)?;
        let mut session = Self {
            wire,
            clean: true,
            until,
            database,
            _memory: memory,
        };
        session.initialize(b)?;
        b.check()?;
        Ok(session)
    }

    /// Verify the actual peer before reissuing an idle session.
    pub fn validate(&self, peer: SocketAddr, b: &mut Budget<'_>) -> Result<()> {
        b.check()?;
        if !self.clean || !self.wire.reusable() || Instant::now() >= self.until {
            return Err(Error::Closed);
        }
        self.wire.validate_peer(peer)?;
        b.check()
    }

    /// Fix the session defaults and verify autocommit and transaction state on each acknowledgment.
    fn initialize(&mut self, b: &mut Budget<'_>) -> Result<()> {
        for cmd in [
            b"\x03SET autocommit = 1".as_slice(),
            b"\x03SET NAMES utf8mb4",
            b"\x03SET time_zone = '+00:00'",
            b"\x03SET sql_mode = 'STRICT_ALL_TABLES,NO_BACKSLASH_ESCAPES'",
        ] {
            self.control(cmd, false, &mut Outcome::default(), b)?;
        }
        Ok(())
    }

    /// Keep a session reusable only after a fully decoded terminal reply and boundary check.
    fn exchange<T>(
        &mut self,
        b: &mut Budget<'_>,
        command: &[u8],
        outcome: &mut Outcome,
        decode: impl FnOnce(&mut Wire, &mut Budget<'_>) -> Result<Result<T>>,
    ) -> Result<T> {
        if !self.clean {
            return Err(Error::Closed);
        }
        b.shorten(self.until);
        b.check()?;
        self.clean = false;
        let terminal = (|| {
            self.wire.command(command, b)?;
            let terminal = decode(&mut self.wire, b)?;
            self.wire.boundary(b)?;
            Ok(terminal)
        })();
        outcome.dispatched = self.wire.dispatched();
        outcome.confirmed = terminal.is_ok();
        b.check()?;
        let answer = terminal?;
        self.clean = !matches!(
            answer,
            Err(Error::Deadlock | Error::Auth | Error::AuthUnsupported)
        );
        answer
    }

    /// Send a fixed control command and verify the resulting transaction status.
    fn control(
        &mut self,
        command: &[u8],
        in_tx: bool,
        outcome: &mut Outcome,
        b: &mut Budget<'_>,
    ) -> Result<()> {
        self.exchange(b, command, outcome, |w, b| {
            response(w, b, |packet, _, _| codec::ok(&packet, in_tx).map(drop))
        })
    }

    /// Prove the previous lease's statements and transaction are gone before changing borrowers.
    fn cleanup(&mut self, mut handles: Handles, reset: bool, b: &mut Budget<'_>) -> Result<()> {
        if !self.clean {
            return Err(Error::Closed);
        }
        b.shorten(self.until);
        b.check()?;
        self.statement_close(&mut handles, b)?;
        if handles.tx.is_some() {
            self.control(ROLLBACK, false, &mut Outcome::default(), b)?;
        }
        if !reset {
            return self.wire.finish(b);
        }
        // A reset may restore a server default of autocommit=0.
        self.exchange(b, &[0x1f], &mut Outcome::default(), |w, b| {
            response(w, b, |packet, _, _| codec::auth_ok(&packet))
        })?;
        self.initialize(b)?;
        let mut database = [0; 65];
        database[0] = 0x02; // COM_INIT_DB
        let len = self.database.len() + 1;
        database[1..len].copy_from_slice(self.database.as_bytes());
        self.control(&database[..len], false, &mut Outcome::default(), b)?;
        if !self.wire.reusable() {
            return Err(Error::Limit);
        }
        Ok(())
    }

    /// Probe an idle session.
    pub fn ping(&mut self, handles: &Handles, b: &mut Budget<'_>) -> Result<()> {
        if handles.tx.is_some() {
            return Err(Error::State);
        }
        self.control(&[14], false, &mut Outcome::default(), b)
    }

    /// Begin a transaction and install its generation after the server acknowledges it.
    pub fn begin(&mut self, handles: &mut Handles, token: u64, b: &mut Budget<'_>) -> Result<()> {
        if handles.tx.is_some() || handles.stmt.is_some() {
            return Err(Error::State);
        }
        self.control(b"\x03START TRANSACTION", true, &mut Outcome::default(), b)?;
        handles.tx = Some(Transaction {
            token,
            end: Instant::now() + TRANSACTION_LIFETIME,
            rollback_only: false,
        });
        Ok(())
    }

    /// Retire the transaction generation and any session whose terminal state cannot be proved.
    pub fn end(
        &mut self,
        handles: &mut Handles,
        commit: bool,
        outcome: &mut Outcome,
        b: &mut Budget<'_>,
    ) -> Result<()> {
        let tx = handles.tx.as_ref().ok_or(Error::State)?;
        if handles.stmt.is_some() || commit && tx.rollback_only {
            return Err(Error::State);
        }
        handles.tx = None;
        let result = if commit {
            self.control(COMMIT, false, outcome, b)
        } else {
            self.control(ROLLBACK, false, &mut Outcome::default(), b)
        };
        self.clean &= result.is_ok();
        result
    }

    /// Prepare a validated template and install the parameter handle only after the metadata is complete.
    pub fn prepare(
        &mut self,
        handles: &mut Handles,
        token: u64,
        sql: &str,
        transactional: bool,
        b: &mut Budget<'_>,
    ) -> Result<()> {
        if handles.tx.is_some() != transactional
            || handles.stmt.is_some()
            || handles.tx.as_ref().is_some_and(|tx| tx.rollback_only)
        {
            return Err(Error::State);
        }
        let (kind, count) = sql::validate_checked(sql, b)?;
        b.check()?;
        let request = self.wire.request.clone();
        let permit = request.reserve(Driver::Mysql, Resource::Parameter)?;
        let mut slots = Vec::new();
        let mut slots_memory = request.memory(Driver::Mysql);
        slots_memory.reserve_vec(&mut slots, count)?;
        slots.resize_with(count, || None);
        let mut data = Packet::new(&request, sql.len() + 1, 0)?;
        data.push(0x16);
        for chunk in sql.as_bytes().chunks(CHECK_BYTES) {
            b.check()?;
            data.extend_from_slice(chunk);
        }
        let mut outcome = Outcome::default();
        let response = self.exchange(b, &data, &mut outcome, |w, b| {
            response(w, b, |packet, w, b| {
                let (id, params, cols) = codec::prepare_ok(&packet)?;
                if params != count || (cols > 0) != (kind == Kind::Select) {
                    return Err(Error::Protocol);
                }
                let mut decoded = 0;
                for (n, param) in [(params, true), (cols, false)] {
                    let mut metadata = request.memory(Driver::Mysql);
                    definitions(w, b, n, param, transactional, &mut decoded, &mut metadata)?;
                }
                Ok((id, cols))
            })
        });
        handles.server_failure(&outcome, &response);
        let (id, cols) = response?;
        handles.stmt = Some(Statement {
            token,
            id,
            cols,
            slots,
            bound: 0,
            staged: request.memory(Driver::Mysql),
            _slots: slots_memory,
            _permit: permit,
        });
        Ok(())
    }

    /// Execute within the current lease and discard all staged parameter values.
    pub fn execute(
        &mut self,
        handles: &mut Handles,
        query: bool,
        memory: &mut Memory,
        outcome: &mut Outcome,
        b: &mut Budget<'_>,
    ) -> Result<Data> {
        let stmt = handles.stmt.as_mut().ok_or(Error::Closed)?;
        let cols = stmt.cols;
        if query != (cols != 0) || handles.tx.as_ref().is_some_and(|tx| tx.rollback_only) {
            return Err(Error::State);
        }
        let data = codec::execute(stmt.id, &stmt.slots, &self.wire.request, b)?;
        stmt.clear(&self.wire.request);
        let in_tx = handles.tx.is_some();
        let mut read_outcome = Outcome::default();
        let tracked = if query { &mut read_outcome } else { outcome };
        let answer = self.exchange(b, &data, tracked, |w, b| {
            response(w, b, |first, w, b| result(first, w, b, cols, in_tx, memory))
        });
        handles.server_failure(tracked, &answer);
        answer
    }

    /// Invalidate a statement generation before sending its server-side close command.
    pub fn statement_close(&mut self, handles: &mut Handles, b: &mut Budget<'_>) -> Result<()> {
        if let Some(stmt) = handles.stmt.take() {
            let mut payload = [0x19; 5];
            payload[1..].copy_from_slice(&stmt.id.to_le_bytes());
            drop(stmt);
            let result = self.exchange(b, &payload, &mut Outcome::default(), |_, _| Ok(Ok(())));
            self.clean &= result.is_ok();
            result?;
        }
        Ok(())
    }

    /// Clear the statement and roll back using only the cleanup budget and connection lifetime.
    pub fn transaction_close(&mut self, handles: &mut Handles, b: &mut Budget<'_>) -> Result<()> {
        self.statement_close(handles, b)?;
        if handles.tx.is_some() {
            self.end(handles, false, &mut Outcome::default(), b)?;
        }
        Ok(())
    }

    #[cfg(test)]
    /// Seed session-local state through a fixed fixture command outside the public SQL grammar.
    pub fn fixture_temp_table(&mut self, b: &mut Budget<'_>) -> Result<()> {
        self.control(
            b"\x03CREATE TEMPORARY TABLE mysql_reset_probe (id INT)",
            false,
            &mut Outcome::default(),
            b,
        )
    }

    #[cfg(test)]
    /// Set a real service fixture connection's lock timeout to a deterministic one second.
    pub fn fixture_lock_wait_timeout(&mut self, b: &mut Budget<'_>) -> Result<()> {
        self.control(
            b"\x03SET SESSION innodb_lock_wait_timeout = 1",
            false,
            &mut Outcome::default(),
            b,
        )
    }

    #[cfg(test)]
    /// Seed session state that a reset must clear, including one held named lock.
    pub fn fixture_session_state(&mut self, b: &mut Budget<'_>) -> Result<i64> {
        fixture_stage("create temporary table", self.fixture_temp_table(b))?;
        fixture_stage(
            "set user variable",
            self.control(
                b"\x03SET @xiao_mysql_reset_probe = 'synthetic-session-value'",
                false,
                &mut Outcome::default(),
                b,
            ),
        )?;
        fixture_stage(
            "acquire named lock",
            self.control(
                b"\x03DO GET_LOCK('xiao_mysql_reset_probe', 0)",
                false,
                &mut Outcome::default(),
                b,
            ),
        )?;
        fixture_stage(
            "read seeded session state",
            self.fixture_session_state_check(None, b),
        )
    }

    #[cfg(test)]
    /// Confirm a pooled lease reuses the same server session after COM_RESET_CONNECTION.
    pub fn fixture_session_reset_check(
        &mut self,
        expected_connection_id: i64,
        b: &mut Budget<'_>,
    ) -> Result<()> {
        self.fixture_session_state_check(Some(expected_connection_id), b)
            .map(drop)
    }

    #[cfg(test)]
    /// Verify cleared session-local state and reapplied defaults on a pooled physical session.
    fn fixture_session_state_check(
        &mut self,
        expected_reset_connection_id: Option<i64>,
        b: &mut Budget<'_>,
    ) -> Result<i64> {
        let sql = b"\x03SELECT @xiao_mysql_reset_probe IS NULL,CAST(COALESCE(IS_USED_LOCK('xiao_mysql_reset_probe'),0) AS SIGNED),@@autocommit,@@character_set_connection,@@time_zone,@@sql_mode,CONNECTION_ID()";
        self.exchange(b, sql, &mut Outcome::default(), |wire, b| {
            response(wire, b, |first, wire, b| {
                if fixture_stage("column count", codec::count(&first))? != 7 {
                    return Err(Error::Protocol);
                }
                drop(first);
                let mut memory = wire.request.memory(Driver::Mysql);
                let mut decoded = size_of::<Rows>();
                let columns = fixture_stage(
                    "column definitions",
                    fixture_session_columns(wire, b, &mut decoded, &mut memory),
                )?;
                let values = fixture_stage("row packet", continuation(wire, b))?;
                if columns.len() != 7 {
                    return Err(Error::Protocol);
                }
                let mut row = Cursor(&values);
                let variable = fixture_stage("user variable field", fixture_text_field(&mut row))?;
                let lock_owner = fixture_stage("named lock field", fixture_text_field(&mut row))?;
                let autocommit = fixture_stage("autocommit field", fixture_text_field(&mut row))?;
                let charset = fixture_stage("charset field", fixture_text_field(&mut row))?;
                let time_zone = fixture_stage("time zone field", fixture_text_field(&mut row))?;
                let sql_mode = fixture_stage("SQL mode field", fixture_text_field(&mut row))?;
                let connection_id = fixture_stage(
                    "server session ID",
                    fixture_text_field(&mut row).and_then(|value| {
                        value.ok_or(Error::Protocol).and_then(fixture_connection_id)
                    }),
                )?;
                row.end()?;
                match expected_reset_connection_id {
                    None => {
                        let lock_id = fixture_stage(
                            "named lock owner",
                            lock_owner
                                .ok_or(Error::Protocol)
                                .and_then(fixture_connection_id),
                        )?;
                        if variable != Some(b"0") || lock_id != connection_id {
                            eprintln!("MySQL reset fixture seed state mismatch");
                            return Err(Error::Protocol);
                        }
                    }
                    Some(expected) => {
                        if !(variable == Some(b"1")
                            && lock_owner == Some(b"0")
                            && autocommit == Some(b"1")
                            && charset == Some(b"utf8mb4")
                            && time_zone == Some(b"+00:00")
                            && sql_mode.is_some_and(|value| {
                                value
                                    .windows(b"STRICT_ALL_TABLES".len())
                                    .any(|part| part == b"STRICT_ALL_TABLES")
                            })
                            && connection_id == expected)
                        {
                            eprintln!("MySQL reset fixture return state mismatch");
                            return Err(Error::Protocol);
                        }
                    }
                }
                codec::eof(&continuation(wire, b)?, false)?;
                Ok(connection_id)
            })
        })
    }
}

impl Handles {
    /// Check the current transaction handle without accessing the physical wire.
    pub fn transaction(&self) -> Option<u64> {
        self.tx.as_ref().map(|tx| tx.token)
    }

    /// Require rollback after a terminal server error in an active transaction.
    fn server_failure<T>(&mut self, outcome: &Outcome, answer: &Result<T>) {
        if outcome.confirmed
            && answer.is_err()
            && let Some(tx) = &mut self.tx
        {
            tx.rollback_only = true;
        }
    }
}

/// Physical ownership for both existing direct connections and shared pool leases.
enum Backend {
    Direct(Direct),
    Pooled(Lease<Session>),
}

/// A direct socket and its shared physical reservation, released in that order.
struct Direct {
    session: Session,
    permit: ConnectionPermit,
}

impl Drop for Direct {
    /// Keep the reservation in the closing phase until the socket has dropped.
    fn drop(&mut self) {
        let _ = self.permit.transition(ConnectionPhase::Closing);
    }
}

/// A thread-local connection generation with its dependent statement and transaction handles.
pub(crate) struct Connection {
    backend: Backend,
    /// Child handles owned by this connection generation.
    pub handles: Handles,
    /// The registry must evict this connection before any subsequent call.
    pub retired: bool,
}

impl Connection {
    /// Reserve shared physical capacity before dialing a direct connection.
    pub fn direct(
        profile: Profile,
        request: &DbRequest,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        let mut permit =
            request.connection(Driver::Mysql, Some(Target::Network(profile.endpoint()?)))?;
        let session = Session::connect(profile, request, mask, b)?;
        b.check()?;
        permit.transition(ConnectionPhase::Leased)?;
        Ok(Self {
            backend: Backend::Direct(Direct { session, permit }),
            handles: Handles::default(),
            retired: false,
        })
    }

    /// Install a new lease generation with no active statements or transaction.
    pub fn pooled(lease: Lease<Session>) -> Self {
        Self {
            backend: Backend::Pooled(lease),
            handles: Handles::default(),
            retired: false,
        }
    }

    /// Preserve the existing single direct connection per context.
    pub fn is_direct(&self) -> bool {
        matches!(self.backend, Backend::Direct(..))
    }

    /// Determine whether this connection should be reclaimed by the closing pool creator.
    pub fn belongs_to(&self, pool: &xiao_runtime_db::Pool<Session>) -> bool {
        matches!(&self.backend, Backend::Pooled(lease) if pool.owns(lease))
    }

    /// Detect idle revocation or expiry before touching a lease's local handles or wire.
    pub fn check(&self, transaction: bool) -> Result<()> {
        match &self.backend {
            Backend::Direct(direct) if Instant::now() >= direct.session.until => {
                return Err(Error::Closed);
            }
            Backend::Direct(direct) if !direct.session.clean => return Err(Error::Closed),
            Backend::Direct(..) => (),
            Backend::Pooled(lease) => lease.check()?,
        }
        if transaction
            && self
                .handles
                .tx
                .as_ref()
                .is_some_and(|tx| Instant::now() >= tx.end)
        {
            return Err(Error::Timeout);
        }
        Ok(())
    }

    /// Keep a borrowed connection and active transaction in budget during local binding work.
    pub fn local<T>(
        &mut self,
        b: &mut Budget<'_>,
        op: impl FnOnce(&mut Handles, &mut Budget<'_>) -> Result<T>,
    ) -> Result<T> {
        if let Some(tx) = &self.handles.tx {
            b.shorten(tx.end);
        }
        match &self.backend {
            Backend::Direct(direct) => {
                b.shorten(direct.session.until);
                op(&mut self.handles, b)
            }
            Backend::Pooled(lease) => op(&mut self.handles, &mut b.during_lease(lease.control())),
        }
    }

    /// Run one command, using live pool control and the transaction's remaining lifetime.
    pub fn operation<T>(
        &mut self,
        mask: u64,
        business: bool,
        b: &mut Budget<'_>,
        op: impl FnOnce(&mut Session, &mut Handles, &mut Budget<'_>) -> Result<T>,
    ) -> Result<T> {
        // A host checkpoint can unwind through an in-progress exchange.
        self.retired = true;
        if let Some(tx) = self.handles.tx.as_ref().filter(|_| business) {
            b.shorten(tx.end);
        }
        let (answer, reusable) = match &mut self.backend {
            Backend::Direct(direct) => {
                let session = &mut direct.session;
                let answer = op(session, &mut self.handles, b);
                (answer, session.clean && session.wire.reusable())
            }
            Backend::Pooled(lease) => {
                let mut b = b.during_lease(lease.control());
                let session = lease.operation(mask)?;
                let answer = op(session, &mut self.handles, &mut b);
                (
                    answer,
                    session.clean && session.wire.reusable() && lease.check().is_ok(),
                )
            }
        };
        self.retired = !reusable;
        answer
    }

    /// Destroy or reset the session after the context removes its connection and child generations.
    pub fn close(self, b: &mut Budget<'_>) -> Result<()> {
        match self.backend {
            Backend::Direct(mut direct) => {
                direct.permit.transition(ConnectionPhase::Closing)?;
                direct.session.cleanup(self.handles, false, b)
            }
            Backend::Pooled(lease) => {
                lease.reclaim(b, |session, b| session.cleanup(self.handles, true, b))
            }
        }
    }
}
