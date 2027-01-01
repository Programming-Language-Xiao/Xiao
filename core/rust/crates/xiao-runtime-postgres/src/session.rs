//! A single session never replays commands or reconnects after losing synchronization.
use super::*;
use query::{Rows, Statement};
use std::sync::Arc;
use std::time::{Duration, Instant};
use transport::Transport;
use wire::{Wire, frame};
use xiao_runtime::time::TimeContext;
use xiao_runtime_db::{
    ConnectionPermit, ConnectionPhase, DbRequest, Driver, Endpoint, Memory, PoolTarget,
    Reservation, Resource, Target,
};

/// One synchronized connection with its transaction, statement and operation budgets.
pub(crate) struct Session {
    /// Request-local identifier of this connection.
    pub id: u64,
    /// Request-local identifier of the active transaction, when present.
    pub tx: Option<u64>,
    /// The prepared statement currently owned by this session.
    pub stmt: Option<Statement>,
    pool_target: Option<PoolTarget>,
    wire: Wire,
    idle: Instant,
    tx_end: Option<Instant>,
    calls: usize,
    /// Shared physical connection accounting, retained until the transport is dropped.
    _connection: Option<ConnectionPermit>,
    /// Socket accounting includes the resolver/wakeup phase and the live socket.
    _socket: Reservation,
    /// Bounded driver-owned session bookkeeping and TLS staging bytes.
    _memory: Memory,
}

impl Session {
    /// Reserve a session, resolve its authorized profile and complete TLS startup within the budget.
    pub fn connect(
        request: &DbRequest,
        id: u64,
        alias: &str,
        clock: Arc<TimeContext>,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        b.check()?;
        let (p, _) = profile(alias)?;
        b.check()?;
        let endpoint = Endpoint::new(&p.host, p.peer.port())?;
        let connection = request
            .connection(Driver::Postgres, Some(Target::Network(endpoint)))
            .map_err(admission_error)?;
        Self::from_profile(request, id, p, clock, mask, b, Some(connection))
    }

    /// Open a session for the generic shared pool.  The pool owns the physical
    /// connection permit, so this value retains only the socket reservation.
    pub(crate) fn connect_pooled(
        request: &DbRequest,
        profile: Profile,
        target: PoolTarget,
        clock: Arc<TimeContext>,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        let mut session = Self::from_profile(request, 0, profile, clock, mask, b, None)?;
        session.pool_target = Some(target);
        Ok(session)
    }

    /// Open transport and authenticate while the caller's physical slot stays charged.
    #[allow(
        clippy::too_many_arguments,
        reason = "direct and pooled constructors share one bounded transport setup"
    )]
    fn from_profile(
        request: &DbRequest,
        id: u64,
        p: Profile,
        clock: Arc<TimeContext>,
        mask: u64,
        b: &mut Budget<'_>,
        mut connection: Option<ConnectionPermit>,
    ) -> Result<Self> {
        let socket = request
            .reserve(Driver::Postgres, Resource::PostgresSocket)
            .map_err(admission_error)?;
        let mut memory = request.memory(Driver::Postgres);
        // B7 accounts for its own TLS state. This reservation covers the driver
        // transfer buffer and bounded startup/control working storage.
        memory
            .grow(size_of::<Self>() + transport::STAGING_BYTES + 16 * 1024)
            .map_err(admission_error)?;
        let mut wire = Wire::new(Transport::open(&p, clock, mask, b)?, request.clone());
        wire.socket.peer_matches(p.peer)?;
        auth::startup(&mut wire, p, b)?;
        b.check()?;
        if let Some(connection) = connection.as_mut() {
            connection.transition(ConnectionPhase::Leased)?;
        }
        Ok(Self {
            id,
            tx: None,
            stmt: None,
            pool_target: None,
            wire,
            idle: Instant::now(),
            tx_end: None,
            calls: 0,
            _connection: connection,
            _socket: socket,
            _memory: memory,
        })
    }

    /// Check whether an identifier belongs to the connection, transaction or prepared statement.
    pub fn owns(&self, id: u64) -> bool {
        self.id == id || self.tx == Some(id) || self.stmt.as_ref().is_some_and(|s| s.id == id)
    }

    /// Apply session and transaction deadlines, enforce idle and call limits and reset wire budgets.
    pub fn start(&mut self, b: &mut Budget<'_>, closing: bool) -> Result<()> {
        b.shorten(self.wire.socket.expires);
        if let Some(end) = self.tx_end {
            b.shorten(end);
        }
        if self.idle.elapsed() >= Duration::from_secs(5) {
            return Err(error("DB_TIMEOUT"));
        }
        if !closing {
            if self.calls >= 32 {
                return Err(limit());
            }
            self.calls += 1;
        }
        self.wire.reset();
        b.check()
    }

    /// Validate the profile and pinned peer before a pooled session is reused.
    pub(crate) fn validate_profile(&self, target: &PoolTarget, b: &mut Budget<'_>) -> Result<()> {
        if self.pool_target.as_ref() != Some(target) {
            return Err(error("DB_TARGET_DENIED"));
        }
        let PoolTarget::Network { peer, .. } = target else {
            return Err(error("DB_TARGET_DENIED"));
        };
        self.wire.socket.peer_matches(*peer)?;
        if self.wire.ready != b'I' || self.tx.is_some() || self.stmt.is_some() {
            return Err(protocol());
        }
        if Instant::now() >= self.wire.socket.expires {
            return Err(RuntimeError::resource_closed());
        }
        self.wire.socket.idle_boundary(b)
    }

    /// Only synchronized states can be put back in the request. A failed transaction
    /// keeps its owner solely for rollback; the server may have invalidated its portal.
    pub fn reusable(&mut self) -> bool {
        self.idle = Instant::now();
        matches!(
            (self.tx, self.wire.ready),
            (None, b'I') | (Some(_), b'T' | b'E')
        )
    }

    /// Reject operations that require an active session when the transaction is aborted.
    pub fn active(&self) -> Result<()> {
        if self.wire.ready == b'E' {
            Err(error("DB_TX_ABORTED"))
        } else {
            Ok(())
        }
    }

    /// Send a fixed control query and verify its command tag and final ready state.
    fn control(&mut self, command: &'static [u8], wanted: u8, b: &mut Budget<'_>) -> Result<()> {
        let mut packet = Vec::new();
        frame(&mut packet, b'Q', &[command], b)?;
        b.check()?;
        self.wire.write_submitted = command == b"COMMIT\0";
        self.wire.send(&packet, wanted, b)?;
        if &self.wire.expect(b'C', b)?[..] != command {
            return Err(protocol());
        }
        self.wire.synced(b)
    }

    /// Probe a session outside a transaction with Sync and require the idle ready state.
    pub fn ping(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() {
            return Err(state());
        }
        self.wire.send(b"S\0\0\0\x04", b'I', b)?;
        self.wire.synced(b)
    }

    /// Start a transaction on an idle session and record its handle and deadline.
    pub fn begin(&mut self, id: u64, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() || self.stmt.is_some() {
            return Err(state());
        }
        self.control(b"BEGIN\0", b'T', b)?;
        self.tx = Some(id);
        self.tx_end = Some(Instant::now() + Duration::from_secs(30));
        Ok(())
    }

    /// Prepare a statement on the active owning connection or transaction.
    pub fn prepare(&mut self, parent: u64, id: u64, sql: &str, b: &mut Budget<'_>) -> Result<()> {
        self.active()?;
        if self.tx.unwrap_or(self.id) != parent || self.stmt.is_some() {
            return Err(state());
        }
        self.stmt = Some(Statement::prepare(&mut self.wire, sql, id, b)?);
        Ok(())
    }

    /// Execute the prepared statement and clear staged parameter values after the attempt.
    pub fn execute(
        &mut self,
        request: &DbRequest,
        query: bool,
        b: &mut Budget<'_>,
    ) -> Result<Rows> {
        self.active()?;
        let stmt = self.stmt.as_mut().ok_or_else(state)?;
        let outcome = stmt.execute(request, &mut self.wire, query, b);
        stmt.clear();
        outcome
    }

    /// Annotate a failure when the server outcome of a submitted write is unconfirmed.
    pub fn outcome_error(&self, err: RuntimeError) -> RuntimeError {
        self.wire.outcome_error(err)
    }

    /// Report whether the latest exchange received a classified server rejection.
    pub fn server_rejected(&self) -> bool {
        self.wire.server_rejected
    }

    /// Close the active statement and mark the wire unsynchronized if server cleanup fails.
    pub fn close_statement(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if let Some(stmt) = self.stmt.take() {
            if let Err(e) = stmt.close(&mut self.wire, b) {
                self.wire.ready = 0;
                return Err(e);
            }
        }
        Ok(())
    }

    /// Commit a usable transaction with no open statement or close its statement and roll back.
    pub fn end(&mut self, commit: bool, b: &mut Budget<'_>) -> Result<()> {
        if commit {
            self.active()?;
            if self.stmt.is_some() {
                return Err(state());
            }
        } else {
            self.close_statement(b)?;
        }
        let result = self.control(if commit { b"COMMIT\0" } else { b"ROLLBACK\0" }, b'I', b);
        self.tx = None;
        self.tx_end = None;
        result
    }

    /// Roll back any open transaction, send Terminate and finish TLS shutdown.
    pub fn close(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() {
            self.end(false, b)?;
        }
        self.wire.send(b"X\0\0\0\x04", 0, b)?;
        self.wire.socket.finish(b)
    }

    /// Restore a pooled session to PostgreSQL's idle baseline before making it
    /// visible to another borrower.  `DISCARD ALL` also removes named
    /// statements and session-local settings that a failed caller could have
    /// left behind.
    pub fn reset_for_pool(&mut self, b: &mut Budget<'_>) -> Result<()> {
        b.shorten(self.wire.socket.expires);
        b.check()?;
        self.wire.reset();
        self.stmt = None;
        match (self.tx, self.wire.ready) {
            (Some(_), b'T' | b'E') => self.end(false, b)?,
            (None, b'I') => (),
            _ => return Err(protocol()),
        }
        self.control(b"DISCARD ALL\0", b'I', b)?;
        self.wire.socket.idle_boundary(b)?;
        self.idle = Instant::now();
        Ok(())
    }
}
