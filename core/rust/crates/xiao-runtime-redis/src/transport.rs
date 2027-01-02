//! Redis byte transport. B7 owns TLS authentication, record boundaries and protected memory.

use std::net::{SocketAddr, TcpStream};
use std::sync::Arc;
use std::time::Instant;

use xiao_runtime::component_support::tls;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime::time::TimeContext;
use xiao_runtime::{RuntimeValue, StringHandle};
use xiao_runtime_db::{Budget, CHECK_BYTES, CHECK_ITEMS, DbRequest, Driver, Error, Memory};
use zeroize::Zeroize;

use crate::RedisProfile;
use crate::net::{Wait, Wire};

#[cfg(test)]
/// Offline tests for TLS fragmentation, extra replies, and cancellation.
mod tests;

/// A checked DNS name shared by the TLS verifier and the network ledger.
pub(crate) fn tls_name(host: &str) -> xiao_runtime_db::Result<String> {
    tls::validate_hostname(host).map_err(|_| Error::Config)?;
    Ok(host.to_ascii_lowercase())
}

/// A plain loopback or B7-verified socket, with the same RESP exchange on both paths.
pub(crate) struct Transport {
    wire: Wire,
    tls: Option<Secure>,
}

impl Transport {
    /// Take ownership of a socket whose numeric peer has been verified.
    pub(crate) fn new(socket: TcpStream) -> Self {
        Self {
            wire: Wire::new(socket),
            tls: None,
        }
    }

    /// Run the B7 TLS 1.3 client handshake before any Redis application bytes.
    pub(crate) fn handshake<C>(
        &mut self,
        profile: &RedisProfile,
        request: &DbRequest,
        expires: Instant,
        mask: u64,
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<(), C> {
        wait.check(budget)?;
        let host = RuntimeValue::Str(StringHandle::new(profile.host())?);
        let alpn = RuntimeValue::Str(StringHandle::new("")?);
        let ms = expires
            .saturating_duration_since(Instant::now())
            .as_nanos()
            .div_ceil(1_000_000);
        let timeout = RuntimeValue::Int(ms.max(1) as i64);
        let clock = Arc::new(TimeContext::host());
        #[cfg(test)]
        let clock = profile
            .test_wall_ms
            .map(|ms| Arc::new(TimeContext::host_with_test_wall(ms)))
            .unwrap_or(clock);
        let production = |budget: &mut Budget<'_, Failure<C>>| {
            tls::client_in(
                &host,
                &alpn,
                &timeout,
                clock.clone(),
                mask,
                || wait.check(budget),
                || Ok(()),
            )
        };
        #[cfg(not(test))]
        let session = checked(production(budget))?;
        #[cfg(test)]
        let session = if let Some(roots) = &profile.test_roots {
            checked(tls::client_with_test_roots(
                &host,
                &alpn,
                &timeout,
                clock.clone(),
                mask,
                || wait.check(budget),
                roots.clone(),
            ))?
        } else {
            checked(production(budget))?
        };
        let secure = self.tls.insert(Secure {
            session,
            mask,
            request: request.clone(),
        });
        let mut input = [0; CHECK_BYTES];
        loop {
            secure.flush(&mut self.wire, budget, wait)?;
            match checked(tls::state(&mut secure.session, || wait.check(budget)))? {
                "open" => return Ok(()),
                "handshaking" => {}
                _ => return Err(Error::Tls.into()),
            }
            let count = self.wire.read(&mut input, budget, wait)?;
            if count == 0 {
                return Err(Error::Tls.into());
            }
            secure.feed(&input[..count], budget, wait)?;
        }
    }

    /// The kernel's actual send count, including ciphertext, survives post-write interruptions.
    pub(crate) fn sent(&self) -> usize {
        self.wire.sent
    }

    /// Verify the actual peer again before borrowing an idle connection.
    pub(crate) fn verify_peer(&self, peer: SocketAddr) -> xiao_runtime_db::Result<()> {
        self.wire.verify_peer(peer)
    }

    /// Check for unsolicited application data, EOF or incomplete TLS records at an exchange boundary.
    pub(crate) fn quiet<C>(
        &mut self,
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<bool, C> {
        let Some(secure) = self.tls.as_mut() else {
            return match self.wire.peek(budget, wait)? {
                None => Ok(true),
                Some(0) => Ok(false),
                Some(_) => Err(Error::Protocol.into()),
            };
        };
        let mut input = [0; CHECK_BYTES];
        loop {
            if secure.take(&mut input[..1], true, budget, wait)? != 0 {
                input[0].zeroize();
                return Err(Error::Protocol.into());
            }
            let (closed, partial) = secure.session.transport_boundary();
            if closed {
                checked(tls::eof(&mut secure.session, secure.mask, || {
                    wait.check(budget)
                }))?;
                return Ok(false);
            }
            // Once a record has started, finish checking it within the current I/O budget.
            let count = if partial {
                self.wire.read(&mut input, budget, wait)?
            } else if let Some(count) = self.wire.try_read(&mut input, budget, wait)? {
                count
            } else {
                return Ok(true);
            };
            if count == 0 {
                checked(tls::eof(&mut secure.session, secure.mask, || {
                    wait.check(budget)
                }))?;
                return Ok(false);
            }
            secure.feed(&input[..count], budget, wait)?;
            secure.flush(&mut self.wire, budget, wait)?;
        }
    }

    /// Write the frame in bounded chunks and flush the B7 ciphertext before reading a reply.
    pub(crate) fn write<C>(
        &mut self,
        input: &[u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<(), C> {
        let Some(secure) = self.tls.as_mut() else {
            return self.wire.write(input, budget, wait);
        };
        for chunk in input.chunks(CHECK_BYTES) {
            let values = TlsValues::from_bytes(&secure.request, chunk, budget, wait)?;
            let written = checked(tls::write(
                &mut secure.session,
                &values.values,
                secure.mask,
                || wait.check(budget),
            ))?;
            if written != chunk.len() {
                return Err(Error::Tls.into());
            }
            secure.flush(&mut self.wire, budget, wait)?;
        }
        Ok(())
    }

    /// Read at most one plaintext segment, consuming TLS records only when necessary.
    pub(crate) fn read<C>(
        &mut self,
        output: &mut [u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<usize, C> {
        let Some(secure) = self.tls.as_mut() else {
            return self.wire.read(output, budget, wait);
        };
        let mut input = [0; CHECK_BYTES];
        loop {
            let count = secure.take(output, true, budget, wait)?;
            if count != 0 || secure.session.transport_boundary().0 {
                return Ok(count);
            }
            let count = self.wire.read(&mut input, budget, wait)?;
            if count == 0 {
                return Err(Error::Io.into());
            }
            secure.feed(&input[..count], budget, wait)?;
            secure.flush(&mut self.wire, budget, wait)?;
        }
    }

    /// For explicit close, send a bounded TLS closure alert before destroying the socket.
    pub(crate) fn finish<C>(
        &mut self,
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<(), C> {
        if let Some(secure) = self.tls.as_mut() {
            checked(tls::finish(&mut secure.session, secure.mask, || {
                wait.check(budget)
            }))?;
            secure.flush(&mut self.wire, budget, wait)?;
        }
        Ok(())
    }
}

/// B7 session and the request used to charge conversion buffers outside B7.
struct Secure {
    session: tls::TlsSession,
    mask: u64,
    request: DbRequest,
}

impl Secure {
    /// Feed one verified-size ciphertext chunk through B7.
    fn feed<C>(
        &mut self,
        bytes: &[u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<(), C> {
        let values = TlsValues::from_bytes(&self.request, bytes, budget, wait)?;
        checked(tls::feed_in(
            &mut self.session,
            &values.values,
            self.mask,
            || wait.check(budget),
            || Ok(()),
        ))?;
        Ok(())
    }

    /// Drain all queued ciphertext, allowing short writes only under the same deadline.
    fn flush<C>(
        &mut self,
        wire: &mut Wire,
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<(), C> {
        let mut output = [0; CHECK_BYTES];
        loop {
            let count = self.take(&mut output, false, budget, wait)?;
            if count == 0 {
                return Ok(());
            }
            wire.write(&output[..count], budget, wait)?;
        }
    }

    /// Copy at most one segment out of a B7 queue with both representations accounted.
    fn take<C>(
        &mut self,
        output: &mut [u8],
        plain: bool,
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<usize, C> {
        let count = output.len().min(CHECK_BYTES);
        let mut memory = self.request.memory(Driver::Redis);
        memory.grow_items(count, size_of::<RuntimeValue>())?;
        let values = TlsValues {
            values: checked(tls::take_in(
                &mut self.session,
                &RuntimeValue::Int(count as i64),
                self.mask,
                plain,
                || wait.check(budget),
                || Ok(()),
            ))?,
            _memory: memory,
        };
        for (destination, source) in output
            .chunks_mut(CHECK_ITEMS)
            .zip(values.values.chunks(CHECK_ITEMS))
        {
            wait.check(budget)?;
            for (byte, value) in destination.iter_mut().zip(source) {
                *byte = xiao_runtime::component_support::values::byte_value(value)
                    .map_err(|_| Error::Internal)?;
            }
        }
        Ok(values.values.len())
    }
}

/// The byte representation required by B7. In particular, AUTH scratch never outlives the I/O call.
struct TlsValues {
    values: Vec<RuntimeValue>,
    _memory: Memory,
}

impl TlsValues {
    /// Charge the actual element layout before allocating or copying.
    fn from_bytes<C>(
        request: &DbRequest,
        bytes: &[u8],
        budget: &mut Budget<'_, Failure<C>>,
        wait: &Wait<'_>,
    ) -> Result<Self, C> {
        let mut buffer = Self {
            values: Vec::new(),
            _memory: request.memory(Driver::Redis),
        };
        buffer
            ._memory
            .reserve_vec(&mut buffer.values, bytes.len())?;
        for chunk in bytes.chunks(CHECK_ITEMS) {
            wait.check(budget)?;
            buffer
                .values
                .extend(chunk.iter().map(|&byte| RuntimeValue::Int(i64::from(byte))));
        }
        Ok(buffer)
    }
}

impl Drop for TlsValues {
    fn drop(&mut self) {
        for value in &mut self.values {
            if let RuntimeValue::Int(byte) = value {
                byte.zeroize();
            }
        }
    }
}

/// Preserve host and lease failures crossing the B7 checkpoint, and redact TLS diagnostics.
fn checked<T, C>(result: Result<T, Failure<C>>) -> Result<T, C> {
    match result {
        Ok(value) => Ok(value),
        Err(Failure::Interrupted(failure)) => Err(failure),
        Err(Failure::Runtime(error)) => Err(match error.code() {
            xiao_runtime::ALLOCATION_CODE => Error::Allocation.into(),
            "TLS_TIMEOUT" => Error::Timeout.into(),
            "TLS_LIMIT_EXCEEDED" | "CRYPTO_LIMIT_EXCEEDED" => Error::LimitExceeded.into(),
            _ => Error::Tls.into(),
        }),
    }
}
