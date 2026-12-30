//! A single session never replays commands or reconnects after losing synchronization.
use super::*;
use query::{Rows, Statement};
use std::sync::Arc;
use std::time::{Duration, Instant};
use transport::Transport;
use wire::{Wire, frame};
use xiao_runtime::time::TimeContext;

static CONNECTIONS: Quota<4> = Quota::new();

pub(crate) struct Session {
    pub id: u64,
    pub tx: Option<u64>,
    pub stmt: Option<Statement>,
    wire: Wire,
    idle: Instant,
    tx_end: Option<Instant>,
    calls: usize,
    _permit: Permit,
}

impl Session {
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

    pub fn owns(&self, id: u64) -> bool {
        self.id == id || self.tx == Some(id) || self.stmt.as_ref().is_some_and(|s| s.id == id)
    }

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

    pub fn active(&self) -> Result<()> {
        if self.wire.ready == b'E' {
            Err(error("DB_TX_ABORTED"))
        } else {
            Ok(())
        }
    }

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

    pub fn ping(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() {
            return Err(state());
        }
        self.wire.send(b"S\0\0\0\x04", b'I', b)?;
        self.wire.synced(b)
    }

    pub fn begin(&mut self, id: u64, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() || self.stmt.is_some() {
            return Err(state());
        }
        self.control(b"BEGIN\0", b'T', b)?;
        self.tx = Some(id);
        self.tx_end = Some(Instant::now() + Duration::from_secs(30));
        Ok(())
    }

    pub fn prepare(&mut self, parent: u64, id: u64, sql: &str, b: &mut Budget<'_>) -> Result<()> {
        self.active()?;
        if self.tx.unwrap_or(self.id) != parent || self.stmt.is_some() {
            return Err(state());
        }
        self.stmt = Some(Statement::prepare(&mut self.wire, sql, id, b)?);
        Ok(())
    }

    pub fn execute(&mut self, query: bool, b: &mut Budget<'_>) -> Result<Rows> {
        self.active()?;
        let stmt = self.stmt.as_mut().ok_or_else(state)?;
        let outcome = stmt.execute(&mut self.wire, query, b);
        stmt.clear();
        outcome
    }

    pub fn outcome_error(&self, err: RuntimeError) -> RuntimeError {
        self.wire.outcome_error(err)
    }

    pub fn server_rejected(&self) -> bool {
        self.wire.server_rejected
    }

    pub fn close_statement(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if let Some(stmt) = self.stmt.take() {
            if let Err(e) = stmt.close(&mut self.wire, b) {
                self.wire.ready = 0;
                return Err(e);
            }
        }
        Ok(())
    }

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

    pub fn close(&mut self, b: &mut Budget<'_>) -> Result<()> {
        if self.tx.is_some() {
            self.end(false, b)?;
        }
        self.wire.send(b"X\0\0\0\x04", 0, b)?;
        self.wire.socket.finish(b)
    }
}
