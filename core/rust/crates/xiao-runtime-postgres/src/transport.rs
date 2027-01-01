//! B7 TLS over one nonblocking, host-pinned TCP connection. No DNS or retries.

use super::*;
use socket2::{Domain, Socket, Type};
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, TcpStream};
use std::sync::Arc;
use std::time::{Duration, Instant};
use xiao_runtime::{RuntimeValue as V, StringHandle, component_support::tls, time::TimeContext};
use zeroize::Zeroize;

/// Maximum bytes passed through the runtime TLS interface in one I/O step.
const STEP: usize = 4096;
/// At most one runtime-value transfer buffer is live at a time outside B7.
pub(crate) const STAGING_BYTES: usize = STEP * size_of::<V>();
/// PostgreSQL startup packet requesting permission to begin TLS.
pub(crate) const SSL_REQUEST: [u8; 8] = [0, 0, 0, 8, 4, 210, 22, 47];
/// Report an interrupted or lost transport connection.
fn lost() -> RuntimeError {
    error("DB_CONNECTION_LOST")
}
/// Report a classified TLS failure.
fn tls_failed() -> RuntimeError {
    error("DB_TLS_FAILED")
}

/// Preserve host interruptions and map TLS runtime failures to stable database diagnostics.
fn checked<T>(result: std::result::Result<T, Failure<RuntimeError>>) -> Result<T> {
    result.map_err(|failure| match failure {
        Failure::Interrupted(e) => e,
        Failure::Runtime(e) => match e.code() {
            xiao_runtime::ALLOCATION_CODE => allocation(),
            "TLS_TIMEOUT" => error("DB_TIMEOUT"),
            "TLS_LIMIT_EXCEEDED" | "CRYPTO_LIMIT_EXCEEDED" => limit(),
            _ => tls_failed(),
        },
    })
}

/// Back off briefly between nonblocking I/O attempts, with checkpoints bracketing the wait.
fn wait(b: &mut Budget<'_>) -> Result<()> {
    b.check()?;
    std::thread::sleep(Duration::from_millis(2));
    b.check()
}

/// Admit a DNS TLS name and a pinned, usable numeric peer without I/O.
pub(crate) fn validate_target(profile: &Profile) -> Result<()> {
    let addr = profile.peer;
    let ip = addr.ip().to_canonical();
    if addr.port() == 0
        || ip.is_unspecified()
        || ip.is_multicast()
        || ip == Ipv4Addr::BROADCAST
        || matches!(ip, IpAddr::V6(ip) if ip.is_unicast_link_local())
        || tls::validate_hostname(&profile.host).is_err()
    {
        return Err(error("DB_TARGET_DENIED"));
    }
    Ok(())
}

/// Compare addresses after normalizing IPv4-mapped IPv6 addresses.
fn same_peer(actual: std::net::SocketAddr, expected: std::net::SocketAddr) -> bool {
    actual.ip().to_canonical() == expected.ip().to_canonical() && actual.port() == expected.port()
}

/// Open a budgeted TCP connection and verify its peer against the trusted numeric target.
fn tcp(profile: &Profile, b: &mut Budget<'_>) -> Result<TcpStream> {
    let addr = profile.peer;
    b.stage(3000);
    b.check()?;
    let fail = |_| error("DB_CONNECT_FAILED");
    let socket = Socket::new(Domain::for_address(addr), Type::STREAM, None).map_err(fail)?;
    socket.set_nonblocking(true).map_err(fail)?;
    if let Err(e) = socket.connect(&addr.into()) {
        // EINPROGRESS on Linux/Darwin, WSAEWOULDBLOCK on Windows.
        if e.kind() != io::ErrorKind::WouldBlock && !matches!(e.raw_os_error(), Some(115 | 36)) {
            return Err(fail(e));
        }
    }
    let stream = TcpStream::from(socket);
    loop {
        b.check()?;
        if let Some(e) = stream.take_error().map_err(fail)? {
            return Err(fail(e));
        }
        if let Ok(peer) = stream.peer_addr() {
            if !same_peer(peer, addr) {
                return Err(error("DB_TARGET_DENIED"));
            }
            stream.set_nodelay(true).map_err(fail)?;
            return Ok(stream);
        }
        wait(b)?;
    }
}

/// Retry nonblocking socket I/O while respecting the operation and optional idle deadlines.
fn socket_io(
    b: &mut Budget<'_>,
    until: Option<Instant>,
    mut op: impl FnMut() -> io::Result<usize>,
) -> Result<usize> {
    loop {
        b.check()?;
        if until.is_some_and(|end| Instant::now() >= end) {
            return Err(error("DB_TIMEOUT"));
        }
        match op() {
            Ok(0) => return Err(lost()),
            Ok(n) => {
                b.check()?;
                return Ok(n);
            }
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => wait(b)?,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(lost()),
        }
    }
}

/// Send an entire buffer through the socket within the applicable deadline.
fn send(
    socket: &mut TcpStream,
    mut src: &[u8],
    until: Option<Instant>,
    b: &mut Budget<'_>,
) -> Result<()> {
    while !src.is_empty() {
        let n = socket_io(b, until, || socket.write(src))?;
        src = &src[n..];
    }
    Ok(())
}

/// Represent bytes as runtime integer values for the TLS component.
fn values(data: &[u8]) -> Result<Vec<V>> {
    let mut v = buffer(data.len())?;
    v.extend(data.iter().map(|&byte| V::Int(i64::from(byte))));
    Ok(v)
}

/// Verified TCP and TLS session with an idle read deadline and a connection expiry.
pub(crate) struct Transport {
    socket: TcpStream,
    session: tls::TlsSession,
    mask: u64,
    read_idle: Option<Instant>,
    pub(crate) expires: Instant,
}

impl Transport {
    /// Recheck the pinned numeric peer before reusing a session.
    pub(crate) fn peer_matches(&self, expected: std::net::SocketAddr) -> Result<()> {
        let actual = self
            .socket
            .peer_addr()
            .map_err(|_| error("DB_CONNECTION_LOST"))?;
        same_peer(actual, expected)
            .then_some(())
            .ok_or_else(|| error("DB_TARGET_DENIED"))
    }

    /// Open the pinned peer, negotiate the SSLRequest and verify TLS for the profile host.
    pub(crate) fn open(
        p: &Profile,
        clock: Arc<TimeContext>,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        let mut socket = tcp(p, b)?;
        let expires = Instant::now() + Duration::from_secs(60);
        b.stage(5000);
        send(&mut socket, &SSL_REQUEST, None, b)?;
        let mut reply = [0];
        socket_io(b, None, || socket.read(&mut reply))?;
        if reply != [b'S']
            || !matches!(socket.peek(&mut [0]), Err(e) if e.kind() == io::ErrorKind::WouldBlock)
        {
            return Err(tls_failed());
        }
        let host = V::Str(StringHandle::new(p.host.to_ascii_lowercase())?);
        let alpn = V::Str(StringHandle::new("")?);
        let ms = V::Int(
            expires
                .saturating_duration_since(Instant::now())
                .as_millis() as i64,
        );
        let production = |clock, b: &mut Budget<'_>| {
            tls::client_in(&host, &alpn, &ms, clock, mask, || b.check(), || Ok(()))
        };
        #[cfg(not(any(test, feature = "pg-evidence")))]
        let session = checked(production(clock, b))?;
        #[cfg(any(test, feature = "pg-evidence"))]
        let session = if let Some(roots) = crate::fixture::service_roots(p) {
            checked(tls::client_with_test_roots(
                &host,
                &alpn,
                &ms,
                clock,
                mask,
                || b.check(),
                roots,
            ))?
        } else if p.peer.ip().is_loopback() && p.host.eq_ignore_ascii_case(crate::fixture::NAME) {
            let clock = Arc::new(TimeContext::host_with_test_wall(1_796_428_800_000));
            checked(tls::client_with_test_roots(
                &host,
                &alpn,
                &ms,
                clock,
                mask,
                || b.check(),
                crate::fixture::roots(),
            ))?
        } else {
            checked(production(clock, b))?
        };
        let mut stream = Self {
            socket,
            session,
            mask,
            read_idle: None,
            expires,
        };
        loop {
            stream.flush(None, b)?;
            match checked(tls::state(&mut stream.session, || b.check()))? {
                "open" => {
                    stream.boundary(b)?;
                    return Ok(stream);
                }
                "handshaking" => stream.feed(b)?,
                _ => return Err(tls_failed()),
            }
        }
    }

    /// Copy available plaintext or ciphertext from the TLS session into a bounded buffer.
    fn take(&mut self, bytes: &mut [u8], plain: bool, b: &mut Budget<'_>) -> Result<usize> {
        let max = V::Int(bytes.len().min(STEP) as i64);
        let mut out = checked(tls::take_in(
            &mut self.session,
            &max,
            self.mask,
            plain,
            || b.check(),
            || Ok(()),
        ))?;
        for (byte, v) in bytes.iter_mut().zip(&mut out) {
            let value = xiao_runtime::component_support::values::byte_value(v);
            if plain && let V::Int(n) = v {
                n.zeroize();
            }
            *byte = value?;
        }
        Ok(out.len())
    }

    /// Drain pending ciphertext to the socket within the write budget.
    fn flush(&mut self, until: Option<Instant>, b: &mut Budget<'_>) -> Result<()> {
        let mut bytes = [0; STEP];
        loop {
            let n = self.take(&mut bytes, false, b)?;
            if n == 0 {
                return Ok(());
            }
            send(&mut self.socket, &bytes[..n], until, b)?;
        }
    }

    /// Feed ciphertext from the socket to TLS and refresh the read idle deadline.
    fn feed(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let mut bytes = [0; STEP];
        let n = socket_io(b, self.read_idle, || self.socket.read(&mut bytes))?;
        self.read_idle = Some(Instant::now() + Duration::from_secs(1));
        checked(tls::feed_in(
            &mut self.session,
            &values(&bytes[..n])?,
            self.mask,
            || b.check(),
            || Ok(()),
        ))?;
        self.flush(self.read_idle, b)
    }

    /// Submit all plaintext to TLS in bounded chunks and flush the resulting ciphertext.
    pub(crate) fn write(&mut self, mut src: &[u8], b: &mut Budget<'_>) -> Result<()> {
        let end = Instant::now() + Duration::from_secs(5);
        self.read_idle = None;
        while !src.is_empty() {
            b.check()?;
            if Instant::now() >= end {
                return Err(error("DB_TIMEOUT"));
            }
            let mut chunk = values(&src[..src.len().min(STEP)])?;
            let n = checked(tls::write(&mut self.session, &chunk, self.mask, || {
                b.check()
            }));
            for value in &mut chunk {
                if let V::Int(n) = value {
                    n.zeroize();
                }
            }
            let n = n?;
            if n == 0 {
                return Err(tls_failed());
            }
            src = &src[n..];
            self.flush(Some(end), b)?;
        }
        Ok(())
    }

    /// Fill the destination with decrypted data, checking for closure and honoring the read budget.
    pub(crate) fn read(&mut self, mut dest: &mut [u8], b: &mut Budget<'_>) -> Result<()> {
        while !dest.is_empty() {
            let n = self.take(dest, true, b)?;
            if n == 0 {
                if self.session.transport_boundary().0 {
                    return Err(lost());
                }
                self.feed(b)?;
            }
            dest = &mut dest[n..];
        }
        Ok(())
    }

    /// Confirm that TLS has no unexpected plaintext or shutdown state at a protocol boundary.
    pub(crate) fn boundary(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let mut extra = Zeroizing::new([0]);
        if self.take(&mut *extra, true, b)? != 0
            || self.session.transport_boundary() != (false, false)
        {
            return Err(protocol());
        }
        b.check()
    }

    /// Reject queued transport data or EOF before handing a session to another borrower.
    pub(crate) fn idle_boundary(&self, b: &mut Budget<'_>) -> Result<()> {
        // The prior ReadyForQuery check drained plaintext. An idle socket has
        // not fed any further records into TLS.
        b.check()?;
        match self.socket.peek(&mut [0]) {
            Err(e) if e.kind() == io::ErrorKind::WouldBlock => b.check(),
            Ok(0) => Err(lost()),
            _ => Err(protocol()),
        }
    }

    /// Exchange TLS close notifications and verify the terminal transport state.
    pub(crate) fn finish(&mut self, b: &mut Budget<'_>) -> Result<()> {
        checked(tls::finish(&mut self.session, self.mask, || b.check()))?;
        self.flush(None, b)?;
        while !self.session.transport_boundary().0 {
            self.feed(b)?;
            if self.take(&mut *Zeroizing::new([0]), true, b)? != 0 {
                return Err(protocol());
            }
        }
        checked(tls::eof(&mut self.session, self.mask, || b.check()))
    }
}

impl Drop for Transport {
    /// Release the runtime TLS session when the transport is dropped.
    fn drop(&mut self) {
        let _ = tls::destroy::<()>(&mut self.session, || Ok(()));
    }
}
