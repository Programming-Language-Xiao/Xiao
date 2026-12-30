//! A single session never replays commands or reconnects after losing synchronization.
use super::*;
use query::{Rows, Statement};
use std::sync::Arc;
use std::time::{Duration, Instant};
use transport::Transport;
use wire::{Wire, frame};
use xiao_runtime::time::TimeContext;

/// Process-wide quota for live and opening PostgreSQL sessions.
static CONNECTIONS: Quota<4> = Quota::new();

/// One synchronized connection with its transaction, statement and operation budgets.
pub(crate) struct Session {
    /// Request-local identifier of this connection.
    pub id: u64,
    /// Request-local identifier of the active transaction, when present.
    pub tx: Option<u64>,
    /// The prepared statement currently owned by this session.
    pub stmt: Option<Statement>,
    wire: Wire,
    idle: Instant,
    tx_end: Option<Instant>,
    calls: usize,
    _permit: Permit,
}

impl Session {
    /// Reserve a session, resolve its authorized profile and complete TLS startup within the budget.
    pub fn connect(
        id: u64,
        alias: &str,
        clock: Arc<TimeContext>,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        let permit = CONNECTIONS.reserve().ok_or_else(limit)?;
        b.check()?;
        let p = profile(alias)?;
        b.check()?;
        let mut wire = Wire::new(Transport::open(&p, clock, mask, b)?);
        auth::startup(&mut wire, p, b)?;
        Ok(Self {
            id,
            tx: None,
            stmt: None,
            wire,
            idle: Instant::now(),
            tx_end: None,
            calls: 0,
            _permit: permit,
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
        frame(&mut packet, b'Q', &[command])?;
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
    pub fn execute(&mut self, query: bool, b: &mut Budget<'_>) -> Result<Rows> {
        self.active()?;
        let stmt = self.stmt.as_mut().ok_or_else(state)?;
        let outcome = stmt.execute(&mut self.wire, query, b);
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
}
