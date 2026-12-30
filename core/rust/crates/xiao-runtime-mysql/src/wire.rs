//! Socket ownership and B7 TLS upgrade. No plaintext application transport.
use crate::{
    Budget, Error, Profile, Result,
    codec::{MAX_PACKET, MAX_RESULT, debit},
    timed_budget,
};
use std::io::{self, Read, Write};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::{Duration, Instant};
use xiao_runtime::{
    RuntimeValue, StringHandle,
    component_support::{
        tls,
        values::{Failure, byte_value},
    },
    time::TimeContext,
};
use zeroize::Zeroizing;

/// Pinned TCP transport with TLS state and packet sequencing for one MySQL session.
pub(crate) struct Wire {
    tcp: TcpStream,
    session: Option<tls::TlsSession>,
    mask: u64,
    seq: u8,
    incoming: usize,
    encrypted: [usize; 2],
    auth: bool,
}

/// Preserve host interruptions and classify runtime TLS failures as driver errors.
fn tls_result<T>(result: std::result::Result<T, Failure<Error>>) -> Result<T> {
    result.map_err(|e| match e {
        Failure::Interrupted(error) => error,
        Failure::Runtime(error) => match error.code() {
            "TLS_TIMEOUT" => Error::Timeout,
            "TLS_LIMIT_EXCEEDED" | "CRYPTO_LIMIT_EXCEEDED" => Error::Limit,
            "X06-RUNTIME-011" => Error::Allocation,
            _ => Error::Tls,
        },
    })
}

/// Retry nonblocking I/O while respecting both the operation and idle deadlines.
fn progress(b: &mut Budget<'_>, mut io: impl FnMut() -> io::Result<usize>) -> Result<usize> {
    let idle = Instant::now() + Duration::from_secs(1);
    loop {
        b.check()?;
        if Instant::now() >= idle {
            return Err(Error::Timeout);
        }
        match io() {
            Ok(0) => return Err(Error::Disconnected),
            Ok(n) => {
                b.check()?;
                return Ok(n);
            }
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => {
                std::thread::sleep(b.remaining()?.min(Duration::from_millis(2)));
            }
            Err(_) => return Err(Error::Disconnected),
        }
    }
}

/// Send the entire byte slice through the socket within the current budget.
fn send(tcp: &mut TcpStream, mut bytes: &[u8], b: &mut Budget<'_>) -> Result<()> {
    while !bytes.is_empty() {
        let n = progress(b, || tcp.write(bytes))?;
        bytes = &bytes[n..];
    }
    Ok(())
}

/// Copy available plaintext or ciphertext from the TLS session into a bounded buffer.
fn take(
    session: &mut tls::TlsSession,
    mask: u64,
    plain: bool,
    out: &mut [u8],
    b: &mut Budget<'_>,
) -> Result<usize> {
    let max = RuntimeValue::Int(out.len().min(4096) as i64);
    let mut values = tls_result(tls::take_in(
        session,
        &max,
        mask,
        plain,
        || b.check(),
        || Ok(()),
    ))?;
    for (byte, v) in out.iter_mut().zip(&mut values) {
        *byte = byte_value(v).map_err(|_| Error::Tls)?;
        *v = RuntimeValue::None;
    }
    Ok(values.len())
}

impl Wire {
    /// Dial the profile through its host connector and verify the resulting numeric peer before use.
    pub fn open(profile: &Profile, mask: u64, b: &mut Budget<'_>) -> Result<Self> {
        let tcp_ms = b.remaining()?.as_millis().clamp(1, 2000) as i64;
        let mut check = || b.check();
        let mut tcp_budget = timed_budget(tcp_ms, 2000, &mut check)?;
        let result = (profile.dial)(profile.target.peer, &mut tcp_budget);
        tcp_budget.check()?;
        let tcp = result.map_err(|err| match err {
            Error::Timeout => Error::Timeout,
            _ => Error::Connect,
        })?;
        if tcp.peer_addr().ok() != Some(profile.target.peer) {
            return Err(Error::Connect);
        }
        tcp.set_nonblocking(true).map_err(|_| Error::Connect)?;
        tcp.set_nodelay(true).map_err(|_| Error::Connect)?;
        Ok(Self {
            tcp,
            session: None,
            mask,
            seq: 0,
            incoming: 0,
            encrypted: [0; 2],
            auth: true,
        })
    }

    /// Complete and verify the TLS handshake for the profile host within the operation budget.
    pub fn upgrade(&mut self, profile: &Profile, b: &mut Budget<'_>) -> Result<()> {
        b.check()?;
        let text = |s: &str| {
            StringHandle::new(s)
                .map(RuntimeValue::Str)
                .map_err(|_| Error::Allocation)
        };
        let name = text(&profile.target.host)?;
        let alpn = text("")?;
        let ms = RuntimeValue::Int(90_000);
        let normal = |b: &mut Budget<'_>| {
            tls::client_in(
                &name,
                &alpn,
                &ms,
                Arc::new(TimeContext::host()),
                self.mask,
                || b.check(),
                || Ok(()),
            )
        };
        #[cfg(any(test, feature = "mysql-evidence"))]
        let result = match &profile.test_root {
            Some(roots) => tls::client_with_test_roots(
                &name,
                &alpn,
                &ms,
                Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000)),
                self.mask,
                || b.check(),
                roots.clone(),
            ),
            None => normal(b),
        };
        #[cfg(not(any(test, feature = "mysql-evidence")))]
        let result = normal(b);
        self.session = Some(tls_result(result)?);
        loop {
            self.flush(b)?;
            let session = self.session.as_mut().ok_or(Error::Tls)?;
            match tls_result(tls::state(session, || b.check()))? {
                "open" => return self.boundary(b),
                "handshaking" => self.feed(b)?,
                _ => return Err(Error::Tls),
            }
        }
    }

    /// Drain pending TLS ciphertext to the pinned socket.
    fn flush(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let session = self.session.as_mut().ok_or(Error::Tls)?;
        let mut buf = [0; 4096];
        loop {
            let n = take(session, self.mask, false, &mut buf, b)?;
            if n == 0 {
                return Ok(());
            }
            debit(&mut self.encrypted[0], n, 16 * 1024 * 1024)?;
            send(&mut self.tcp, &buf[..n], b)?;
        }
    }

    /// Read ciphertext from the socket and feed it to the TLS session.
    fn feed(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let mut buf = [0; 4096];
        let session = self.session.as_mut().ok_or(Error::Tls)?;
        let n = match progress(b, || self.tcp.read(&mut buf)) {
            Err(Error::Disconnected) => {
                let _ = tls::eof(session, self.mask, || b.check());
                return Err(Error::Disconnected);
            }
            result => result?,
        };
        debit(&mut self.encrypted[1], n, 16 * 1024 * 1024)?;
        let values: Vec<_> = buf[..n]
            .iter()
            .map(|&v| RuntimeValue::Int(v.into()))
            .collect();
        tls_result(tls::feed_in(
            session,
            &values,
            self.mask,
            || b.check(),
            || Ok(()),
        ))?;
        self.flush(b)
    }

    /// Read available decrypted bytes, or raw bytes before the TLS upgrade.
    fn read_chunk(&mut self, dest: &mut [u8], b: &mut Budget<'_>) -> Result<usize> {
        while let Some(session) = &mut self.session {
            let n = take(session, self.mask, true, dest, b)?;
            if n != 0 {
                return Ok(n);
            }
            self.feed(b)?;
        }
        progress(b, || self.tcp.read(dest))
    }

    /// Fill a frame buffer and distinguish a lost connection from a partial frame.
    fn read(&mut self, mut dest: &mut [u8], mut started: bool, b: &mut Budget<'_>) -> Result<()> {
        while !dest.is_empty() {
            let n = match self.read_chunk(dest, b) {
                Err(Error::Disconnected) if started => return Err(Error::Truncated),
                result => result?,
            };
            dest = &mut dest[n..];
            started = true;
        }
        Ok(())
    }

    /// Read one complete sequence-checked packet into a zeroizing buffer within the receive limits.
    pub fn receive(&mut self, b: &mut Budget<'_>) -> Result<Zeroizing<Vec<u8>>> {
        let mut header = [0; 4];
        self.read(&mut header, false, b)?;
        if header[3] != self.seq {
            return Err(Error::Protocol);
        }
        header[3] = 0;
        let len = u32::from_le_bytes(header) as usize;
        self.frame(len)?;
        debit(&mut self.incoming, len + 4, MAX_RESULT)?;
        b.check()?;
        let mut data = Zeroizing::new(Vec::new());
        data.try_reserve_exact(len).map_err(|_| Error::Allocation)?;
        data.resize(len, 0);
        self.read(&mut data, true, b)?;
        b.check()?;
        Ok(data)
    }

    /// Validate frame length and apply stricter size and sequence bounds during login.
    fn frame(&mut self, len: usize) -> Result<()> {
        if len == 0 {
            return Err(Error::Protocol);
        }
        if len > MAX_PACKET || self.auth && (len > 16384 || self.seq >= 8) {
            return Err(Error::Limit);
        }
        self.seq = self.seq.wrapping_add(1);
        Ok(())
    }

    /// Send the fixed-size SSLRequest at the expected sequence before upgrading to TLS.
    pub fn ssl_request(&mut self, data: &[u8; 32], b: &mut Budget<'_>) -> Result<()> {
        if self.seq != 1 || self.session.is_some() {
            return Err(Error::Protocol);
        }
        self.frame(32)?;
        send(&mut self.tcp, &[32, 0, 0, 1], b)?;
        send(&mut self.tcp, data, b)
    }

    /// Send a bounded packet over TLS and advance the exchange sequence.
    pub fn packet(&mut self, data: &[u8], b: &mut Budget<'_>) -> Result<()> {
        let mut header = (data.len() as u32).to_le_bytes();
        header[3] = self.seq;
        self.frame(data.len())?;
        for chunk in std::iter::once(header.as_slice()).chain(data.chunks(4096)) {
            b.check()?;
            let mut values: Vec<_> = chunk.iter().map(|&v| RuntimeValue::Int(v.into())).collect();
            let result = tls::write(
                self.session.as_mut().ok_or(Error::Tls)?,
                &values,
                self.mask,
                || b.check(),
            );
            values.fill(RuntimeValue::None);
            if tls_result(result)? != chunk.len() {
                return Err(Error::Tls);
            }
            self.flush(b)?;
        }
        Ok(())
    }

    /// Check the prior TLS boundary, reset exchange counters and send the command packet.
    pub fn command(&mut self, data: &[u8], b: &mut Budget<'_>) -> Result<()> {
        self.boundary(b)?;
        if self.encrypted.iter().any(|&n| n >= 10 * 1024 * 1024) {
            return Err(Error::Limit);
        }
        self.auth = false;
        self.seq = 0;
        self.incoming = 0;
        self.packet(data, b)
    }

    /// Require an empty pending plaintext buffer at a command boundary and check the budget.
    pub fn boundary(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let session = self.session.as_mut().ok_or(Error::Tls)?;
        if take(session, self.mask, true, &mut [0], b)? != 0 {
            return Err(Error::Protocol);
        }
        b.check()
    }

    /// Send the quit command and flush the TLS close notification.
    pub fn finish(&mut self, b: &mut Budget<'_>) -> Result<()> {
        self.command(&[1], b)?;
        tls_result(tls::finish(
            self.session.as_mut().ok_or(Error::Tls)?,
            self.mask,
            || b.check(),
        ))?;
        self.flush(b)
    }
}

impl Drop for Wire {
    /// Destroy the TLS session when the wire leaves its owning scope.
    fn drop(&mut self) {
        if let Some(session) = &mut self.session {
            let _ = tls::destroy::<()>(session, || Ok(()));
        }
    }
}
