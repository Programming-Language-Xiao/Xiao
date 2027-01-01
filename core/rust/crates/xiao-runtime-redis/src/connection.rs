//! Physical session lifetime and single outstanding RESP2 exchange.

use std::time::{Duration, Instant};

use xiao_runtime::RuntimeCancellation;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime_db::{Budget, DbRequest, Driver, Error, Stage, write_outcome};
use zeroize::Zeroizing;

use crate::net::{self, Wait};
use crate::profile::{Destination, MAX_PASSWORD};
use crate::resp::{self, Command, Reply, Response};
use crate::transport::Transport;

/// Redis retires the physical session after either limit, regardless of the owning lease.
const LIFETIME: Duration = Duration::from_secs(30);
const MAX_CALLS: usize = 128;
const MAX_STARTUP_REPLY: usize = 1024;

/// An exclusive, verified DB0 connection. A failed operation may consume the transport.
pub(crate) struct Connection {
    transport: Option<Transport>,
    destination: Destination,
    expires: Instant,
    calls: usize,
    request: DbRequest,
}

/// Retain the host interruption type and report whether it masked a possible write.
pub(crate) struct ExchangeFailure<C> {
    pub(crate) failure: Failure<C>,
    pub(crate) unknown: bool,
}

impl Connection {
    /// Connect once, then verify TLS if required, authenticate, and require a RESP2 PONG in DB0.
    pub(crate) fn open<C>(
        destination: &Destination,
        request: &DbRequest,
        mask: u64,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> Result<Self, C> {
        let wait = Wait::new(wake, destination.profile());
        let expires = Instant::now() + LIFETIME;
        budget.start_stage(Stage::Tcp, None);
        let socket = net::connect(destination.peer(), budget, &wait)?;
        let mut transport = Transport::new(socket);
        if let Some(profile) = destination.profile() {
            budget.start_stage(Stage::Tls, None);
            net::progress(budget);
            transport.handshake(profile, request, expires, mask, budget, &wait)?;
        }
        budget.clear_stage();
        budget.start_stage(Stage::Startup, Some(Duration::from_secs(3)));
        net::progress(budget);
        let mut connection = Self {
            transport: Some(transport),
            destination: destination.clone(),
            expires,
            calls: 0,
            request: request.clone(),
        };
        if let Some(profile) = destination.profile() {
            wait.check(budget)?;
            let mut memory = request.memory(Driver::Redis);
            memory.grow(MAX_PASSWORD)?;
            let mut password = Zeroizing::new([0; MAX_PASSWORD]);
            let credential = profile.credential(&mut *password);
            wait.check(budget)?;
            if let Some(credential) = credential? {
                let command = Command::auth(profile.user(), credential, request, budget)?;
                drop(password);
                drop(memory);
                connection
                    .exchange(command, true, budget, wake)
                    .map_err(|error| error.failure)?;
            }
        }
        let ping = Command::new("PING", &[], request, budget)?;
        connection
            .exchange(ping, true, budget, wake)
            .map_err(|error| error.failure)?;
        if !connection.is_open() {
            return Err(Error::Io.into());
        }
        wait.check(budget)?;
        budget.clear_stage();
        Ok(connection)
    }

    /// Check readiness before preparing a command. An expired or revoked socket must be discarded.
    pub(crate) fn check(&self) -> xiao_runtime_db::Result<()> {
        if self.transport.is_none() || Instant::now() >= self.expires || self.calls >= MAX_CALLS {
            return Err(Error::Closed);
        }
        if let Some(profile) = self.destination.profile() {
            profile.check()?;
        }
        Ok(())
    }

    /// Whether this session still owns a TCP socket after an exchange.
    pub(crate) fn is_open(&self) -> bool {
        self.transport.is_some()
    }

    /// Verify peer, authority and an empty transport boundary on borrow or return.
    pub(crate) fn reusable<C>(
        &mut self,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> Result<bool, C> {
        budget.check()?;
        match self.check() {
            Ok(()) => {}
            Err(Error::Closed) => return Ok(false),
            Err(error) => return Err(error.into()),
        }
        let wait = Wait::new(wake, self.destination.profile());
        let transport = self.transport.as_mut().expect("checked Redis transport");
        let peer = transport.verify_peer(self.destination.peer());
        wait.check(budget)?;
        match peer {
            Ok(()) => {}
            Err(Error::Io) => return Ok(false),
            Err(error) => return Err(error.into()),
        }
        match transport.quiet(budget, &wait) {
            Err(Failure::Runtime(error))
                if matches!(error.code(), "DB_IO" | "DB_TLS" | "DB_PROTOCOL") =>
            {
                Ok(false)
            }
            status => status,
        }
    }

    /// Execute exactly one validated exchange and retire any physically unsafe session.
    pub(crate) fn exchange<C>(
        &mut self,
        command: Command,
        startup: bool,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> std::result::Result<Response, ExchangeFailure<C>> {
        let wait = Wait::new(wake, self.destination.profile());
        let mut sent_before = None;
        let mut confirmed = false;
        if !startup {
            budget.shorten(self.expires);
            budget.stage(5000);
            net::progress(budget);
        }
        let wire = self.transport.as_mut().expect("ready Redis exchange");
        let exchanged = (|| {
            if !wire.quiet(budget, &wait)? {
                return Err(Error::Io.into());
            }
            let before = wire.sent();
            sent_before = Some(before);
            let written = wire.write(&command.frame, budget, &wait);
            if wire.sent() != before && !startup {
                self.calls += 1;
            }
            written?;
            let limit = if startup {
                MAX_STARTUP_REPLY
            } else {
                resp::MAX_RESPONSE
            };
            if !startup {
                budget.stage(10_000);
            }
            let reply = resp::decode(command.shape, limit, &self.request, |output| {
                wire.read(output, budget, &wait)
            })?;
            let reusable = wire.quiet(budget, &wait)?;
            confirmed = true;
            wait.check(budget)?;
            Ok((reply, reusable))
        })();
        let unknown = write_outcome(
            command.writes && sent_before.is_some_and(|before| wire.sent() != before),
            confirmed,
            Error::Io,
        ) == Error::OutcomeUnknown;
        match exchanged {
            Ok((Reply::Items(items), reusable)) => {
                if !reusable || self.calls >= MAX_CALLS {
                    self.transport.take();
                }
                Ok(items)
            }
            Ok((Reply::Rejected(error), reusable)) => {
                if !reusable || self.calls >= MAX_CALLS || error != Error::WrongType {
                    self.transport.take();
                }
                Err(ExchangeFailure {
                    failure: error.into(),
                    unknown: false,
                })
            }
            Err(mut failure) => {
                self.transport.take();
                if unknown && let Failure::Runtime(error) = &mut failure {
                    if xiao_runtime_abi::native_control::Interruption::has_code(error.code())
                        || error.code() == Error::Cancelled.code()
                    {
                        error.push_suppressed(Error::OutcomeUnknown.into());
                    } else {
                        let diagnostic = std::mem::replace(error, Error::OutcomeUnknown.into());
                        error.push_suppressed(diagnostic);
                    }
                }
                Err(ExchangeFailure { failure, unknown })
            }
        }
    }

    /// Complete a bounded explicit close and always destroy the transport with the owning session.
    pub(crate) fn close<C>(
        &mut self,
        budget: &mut Budget<'_, Failure<C>>,
        wake: Option<&RuntimeCancellation>,
    ) -> Result<(), C> {
        let Some(mut transport) = self.transport.take() else {
            return Ok(());
        };
        transport.finish(budget, &Wait::new(wake, None))
    }
}
