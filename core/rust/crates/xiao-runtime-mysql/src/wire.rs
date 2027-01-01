//! Socket ownership and B7 TLS upgrade. No plaintext application transport.
use crate::codec::{MAX_PACKET, MAX_RESULT};
use crate::{Budget, DbRequest, Error, Profile, Result, codec::debit};
use std::io::{self, Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::ops::{Deref, DerefMut};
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
use xiao_runtime_db::{CHECK_BYTES, CHECK_ITEMS, Driver, MAX_REQUEST_BYTES, Memory, Stage};
use zeroize::Zeroizing;

/// A zeroizing wire buffer whose capacity stays charged through its destruction.
pub(crate) struct Packet {
    bytes: Zeroizing<Vec<u8>>,
    _memory: Memory,
}

impl Packet {
    /// Reserve a packet's capacity and any framing bytes before storage is allocated.
    pub fn new(request: &DbRequest, capacity: usize, overhead: usize) -> Result<Self> {
        let mut memory = request.memory(Driver::Mysql);
        memory.grow(overhead)?;
        let mut bytes = Zeroizing::new(Vec::new());
        memory.reserve_vec(&mut bytes, capacity)?;
        Ok(Self {
            bytes,
            _memory: memory,
        })
    }
}

impl Deref for Packet {
    type Target = Vec<u8>;

    /// Borrow the charged packet buffer.
    fn deref(&self) -> &Self::Target {
        &self.bytes
    }
}

impl DerefMut for Packet {
    /// Fill the charged packet buffer within its reserved capacity.
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.bytes
    }
}

/// Pinned TCP transport with TLS state and packet sequencing for one MySQL session.
pub(crate) struct Wire {
    tcp: TcpStream,
    session: Option<tls::TlsSession>,
    mask: u64,
    seq: u8,
    incoming: usize,
    encrypted: [usize; 2],
    auth: bool,
    sent: bool,
    /// Request whose memory ledger owns MySQL frames and transport conversions.
    pub request: DbRequest,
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
fn send(tcp: &mut TcpStream, mut bytes: &[u8], sent: &mut bool, b: &mut Budget<'_>) -> Result<()> {
    while !bytes.is_empty() {
        let n = progress(b, || {
            let n = tcp.write(bytes)?;
            *sent |= n != 0;
            Ok(n)
        })?;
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
    request: &DbRequest,
) -> Result<usize> {
    let len = out.len().min(CHECK_ITEMS);
    let mut memory = request.memory(Driver::Mysql);
    memory.grow_items(len, size_of::<RuntimeValue>())?;
    let max = RuntimeValue::Int(len as i64);
    let mut values = tls_result(tls::take_in(
        session,
        &max,
        mask,
        plain,
        || b.check(),
        || Ok(()),
    ))?;
    if values.len() > out.len() {
        values.fill(RuntimeValue::None);
        return Err(Error::Limit);
    }
    for (byte, v) in out.iter_mut().zip(&mut values) {
        *byte = byte_value(v).map_err(|_| Error::Tls)?;
        *v = RuntimeValue::None;
    }
    Ok(values.len())
}

impl Wire {
    /// Dial the profile through its host connector and verify the resulting numeric peer before use.
    pub fn open(
        profile: &Profile,
        request: &DbRequest,
        mask: u64,
        b: &mut Budget<'_>,
    ) -> Result<Self> {
        b.start_stage(Stage::Tcp, Some(Duration::from_secs(2)));
        b.check()?;
        let result = (profile.dial)(profile.target.peer, b);
        b.check()?;
        b.clear_stage();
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
            sent: false,
            request: request.clone(),
        })
    }

    /// Check the physical TCP peer and any already observable hangup before idle reuse.
    pub fn validate_peer(&self, peer: SocketAddr) -> Result<()> {
        if self.tcp.peer_addr().ok() != Some(peer) {
            return Err(Error::TargetDenied);
        }
        match self.tcp.peek(&mut [0]) {
            Ok(0) => Err(Error::Disconnected),
            Ok(_) => Ok(()),
            Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(()),
            Err(_) => Err(Error::Disconnected),
        }
    }

    /// Whether this exchange has written bytes on the socket, including a partial send.
    pub fn dispatched(&self) -> bool {
        self.sent
    }

    /// Keep a margin within the B7 wire budget for protocol and TLS control traffic.
    pub fn reusable(&self) -> bool {
        self.encrypted.iter().all(|&n| n < 10 * 1024 * 1024)
    }

    /// Complete and verify the TLS handshake for the profile host within the operation budget.
    pub fn upgrade(&mut self, profile: &Profile, until: Instant, b: &mut Budget<'_>) -> Result<()> {
        b.check()?;
        let mut memory = self.request.memory(Driver::Mysql);
        memory.grow(profile.target.host.len())?;
        let text = |s: &str| {
            StringHandle::new(s)
                .map(RuntimeValue::Str)
                .map_err(|_| Error::Allocation)
        };
        let name = text(&profile.target.host)?;
        let alpn = text("")?;
        let ms =
            RuntimeValue::Int(until.saturating_duration_since(Instant::now()).as_millis() as i64);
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
                Arc::new(
                    profile
                        .test_wall_ms
                        .map_or_else(TimeContext::host, TimeContext::host_with_test_wall),
                ),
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
        let mut buf = [0; CHECK_BYTES];
        loop {
            let n = take(session, self.mask, false, &mut buf, b, &self.request)?;
            if n == 0 {
                return Ok(());
            }
            debit(&mut self.encrypted[0], n, 16 * 1024 * 1024)?;
            send(&mut self.tcp, &buf[..n], &mut self.sent, b)?;
        }
    }

    /// Read ciphertext from the socket and feed it to the TLS session.
    fn feed(&mut self, b: &mut Budget<'_>) -> Result<()> {
        let mut buf = [0; CHECK_BYTES];
        let session = self.session.as_mut().ok_or(Error::Tls)?;
        let n = match progress(b, || self.tcp.read(&mut buf)) {
            Err(Error::Disconnected) => {
                let _ = tls::eof(session, self.mask, || b.check());
                return Err(Error::Disconnected);
            }
            result => result?,
        };
        debit(&mut self.encrypted[1], n, 16 * 1024 * 1024)?;
        let mut memory = self.request.memory(Driver::Mysql);
        let mut values = Vec::new();
        memory.reserve_vec(&mut values, n)?;
        for chunk in buf[..n].chunks(CHECK_ITEMS) {
            b.check()?;
            values.extend(chunk.iter().map(|&v| RuntimeValue::Int(v.into())));
        }
        let result = tls_result(tls::feed_in(
            session,
            &values,
            self.mask,
            || b.check(),
            || Ok(()),
        ));
        values.fill(RuntimeValue::None);
        result?;
        self.flush(b)
    }

    /// Read available decrypted bytes, or raw bytes before the TLS upgrade.
    fn read_chunk(&mut self, dest: &mut [u8], b: &mut Budget<'_>) -> Result<usize> {
        while let Some(session) = &mut self.session {
            let n = take(session, self.mask, true, dest, b, &self.request)?;
            if n != 0 {
                return Ok(n);
            }
            self.feed(b)?;
        }
        let len = dest.len().min(CHECK_BYTES);
        progress(b, || self.tcp.read(&mut dest[..len]))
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
    pub fn receive(&mut self, b: &mut Budget<'_>) -> Result<Packet> {
        let mut header_memory = self.request.memory(Driver::Mysql);
        header_memory.grow(4)?;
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
        let mut data = Packet::new(&self.request, len, 0)?;
        // Initialize and fill in bounded slices so large frames remain interruptible.
        for size in (0..len)
            .step_by(CHECK_BYTES)
            .map(|offset| len.min(offset + CHECK_BYTES))
        {
            b.check()?;
            let offset = data.len();
            data.resize(size, 0);
            self.read(&mut data[offset..], true, b)?;
        }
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
        send(&mut self.tcp, &[32, 0, 0, 1], &mut self.sent, b)?;
        send(&mut self.tcp, data, &mut self.sent, b)
    }

    /// Send a bounded packet over TLS and advance the exchange sequence.
    pub fn packet(&mut self, data: &[u8], b: &mut Budget<'_>) -> Result<()> {
        let mut header = (data.len() as u32).to_le_bytes();
        header[3] = self.seq;
        self.frame(data.len())?;
        let mut memory = self.request.memory(Driver::Mysql);
        memory.grow(header.len())?;
        let mut values = Vec::new();
        let first_chunk = data.len().min(CHECK_ITEMS);
        memory.reserve_vec(
            &mut values,
            header.len().checked_add(first_chunk).ok_or(Error::Limit)?,
        )?;
        for chunk in std::iter::once(header.as_slice()).chain(data.chunks(CHECK_ITEMS)) {
            b.check()?;
            values.extend(chunk.iter().map(|&v| RuntimeValue::Int(v.into())));
            let result = tls::write(
                self.session.as_mut().ok_or(Error::Tls)?,
                &values,
                self.mask,
                || b.check(),
            );
            values.fill(RuntimeValue::None);
            values.clear();
            if tls_result(result)? != chunk.len() {
                return Err(Error::Tls);
            }
            self.flush(b)?;
        }
        Ok(())
    }

    /// Check the prior TLS boundary, reset exchange counters and send the command packet.
    pub fn command(&mut self, data: &[u8], b: &mut Budget<'_>) -> Result<()> {
        self.sent = false;
        self.boundary(b)?;
        if !self.reusable()
            || data
                .len()
                .checked_add(4)
                .is_none_or(|n| n > MAX_REQUEST_BYTES)
        {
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
        if take(session, self.mask, true, &mut [0], b, &self.request)? != 0 {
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
