//! Test build only. A single ephemeral loopback listener, B7 fixtures and generated secret.
use super::*;
use base64::prelude::{BASE64_STANDARD as BASE64, Engine as _};
use ring::{
    digest, hmac, pbkdf2,
    rand::{SecureRandom, SystemRandom},
};
use rustls::{
    RootCertStore, ServerConfig, ServerConnection, StreamOwned,
    pki_types::{CertificateDer, PrivatePkcs8KeyDer},
};
use std::{
    io::{Read, Write},
    net::{SocketAddr, TcpListener, TcpStream},
    sync::Arc,
    sync::mpsc::{self, Receiver, SyncSender},
    time::{Duration, Instant},
};

/// TLS server name shared by the fixture certificate and the trusted profile.
pub(crate) const NAME: &str = "server.xiao.test";
macro_rules! der {
    ($name:literal) => {
        include_bytes!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/",
            $name
        ))
    };
}
/// Build a trust store containing the local fixture root certificate.
pub(crate) fn roots() -> RootCertStore {
    let mut store = RootCertStore::empty();
    store
        .add(CertificateDer::from(&der!("root.der")[..]))
        .unwrap();
    store
}

/// Scoped test trust for a single explicit service name and loopback peer.
struct ServiceTrust {
    host: String,
    peer: SocketAddr,
    roots: RootCertStore,
}

thread_local! {
    static SERVICE_TRUST: RefCell<Option<ServiceTrust>> = const { RefCell::new(None) };
}

/// Verify a real loopback fixture using its isolated CA and the normal TLS name check.
pub fn with_service_roots<T>(
    host: String,
    peer: SocketAddr,
    roots: RootCertStore,
    run: impl FnOnce() -> T,
) -> T {
    /// Restore the enclosing fixture trust scope across ordinary returns and unwinding.
    struct Restore(Option<ServiceTrust>);
    impl Drop for Restore {
        /// End this fixture's trust override on the current thread.
        fn drop(&mut self) {
            SERVICE_TRUST.replace(self.0.take());
        }
    }
    let _restore = Restore(SERVICE_TRUST.replace(Some(ServiceTrust { host, peer, roots })));
    run()
}

/// Select test roots only for the configured service name and numeric loopback peer.
pub(crate) fn service_roots(profile: &Profile) -> Option<RootCertStore> {
    SERVICE_TRUST.with_borrow(|trust| {
        trust
            .as_ref()
            .filter(|trust| {
                profile.peer.ip().to_canonical().is_loopback()
                    && trust.peer == profile.peer
                    && trust.host.eq_ignore_ascii_case(&profile.host)
            })
            .map(|trust| trust.roots.clone())
    })
}

/// Server-side TLS stream used by the PostgreSQL loopback fixture.
pub(crate) type Peer = StreamOwned<ServerConnection, TcpStream>;
/// Read one frontend fixture frame and verify its tag when the message has one.
pub(crate) fn receive(peer: &mut Peer, tag: u8) -> Vec<u8> {
    if tag != 0 {
        let mut byte = [0];
        peer.read_exact(&mut byte).unwrap();
        assert_eq!(byte[0], tag);
    }
    let mut size = [0; 4];
    peer.read_exact(&mut size).unwrap();
    let n = u32::from_be_bytes(size) as usize;
    assert!((4..=2 * 1024 * 1024).contains(&n));
    let mut data = vec![0; n - 4];
    peer.read_exact(&mut data).unwrap();
    data
}

/// Send and flush a framed backend response with the requested tag.
pub(crate) fn send(peer: &mut Peer, tag: u8, data: &[u8]) {
    let mut frame = vec![tag];
    frame.extend_from_slice(&(data.len() as u32 + 4).to_be_bytes());
    frame.extend_from_slice(data);
    peer.write_all(&frame).unwrap();
    peer.flush().unwrap();
}

/// Run the fixture SCRAM exchange and select a valid or invalid server verifier.
pub(crate) fn authenticate(peer: &mut Peer, password: &[u8], valid_verifier: bool) {
    let startup = receive(peer, 0);
    assert!(
        startup.starts_with(b"\0\x03\0\0user\0") && startup.ends_with(b"client_encoding\0UTF8\0\0")
    );
    send(
        peer,
        b'R',
        b"\0\0\0\x0aSCRAM-SHA-256-PLUS\0SCRAM-SHA-256\0\0",
    );
    let initial = receive(peer, b'p');
    let first = initial.strip_prefix(b"SCRAM-SHA-256\0").unwrap();
    let bare = std::str::from_utf8(first[4..].strip_prefix(b"n,,").unwrap()).unwrap();
    let nonce = bare.strip_prefix("n=,r=").unwrap();
    let salt = b"test-salt";
    let challenge = format!("r={nonce}server,s={},i=4096", BASE64.encode(salt));
    send(
        peer,
        b'R',
        &[&11i32.to_be_bytes()[..], challenge.as_bytes()].concat(),
    );
    let response = receive(peer, b'p');
    let (last, proof) = std::str::from_utf8(&response)
        .unwrap()
        .split_once(",p=")
        .unwrap();
    assert!(last == format!("c=biws,r={nonce}server"));
    let transcript = format!("{bare},{challenge},{last}");
    let mut salted = Zeroizing::new([0u8; 32]);
    pbkdf2::derive(
        pbkdf2::PBKDF2_HMAC_SHA256,
        4096.try_into().unwrap(),
        salt,
        password,
        &mut salted[..],
    );
    let key = hmac::Key::new(hmac::HMAC_SHA256, &salted[..]);
    let client = hmac::sign(&key, b"Client Key");
    let stored = digest::digest(&digest::SHA256, client.as_ref());
    let mut signature = BASE64.decode(proof).unwrap();
    for (byte, k) in signature.iter_mut().zip(client.as_ref()) {
        *byte ^= *k;
    }
    hmac::verify(
        &hmac::Key::new(hmac::HMAC_SHA256, stored.as_ref()),
        transcript.as_bytes(),
        &signature,
    )
    .unwrap();
    let server = hmac::sign(&key, b"Server Key");
    let signature = hmac::sign(
        &hmac::Key::new(hmac::HMAC_SHA256, server.as_ref()),
        transcript.as_bytes(),
    );
    let verifier = if valid_verifier {
        BASE64.encode(signature.as_ref())
    } else {
        BASE64.encode([0; 32])
    };
    send(
        peer,
        b'R',
        &[&12i32.to_be_bytes()[..], b"v=", verifier.as_bytes()].concat(),
    );
    if !valid_verifier {
        return;
    }
    send(peer, b'R', &[0; 4]);
    send(peer, b'S', b"client_encoding\0UTF8\0");
    send(peer, b'K', &[0; 8]);
    send(peer, b'Z', b"I");
}

/// Run a client test against a loopback server with the standard authenticated startup.
pub(crate) fn serve<T>(
    script: impl FnOnce(&mut Peer) + Send + 'static,
    run: impl FnOnce() -> T,
) -> T {
    serve_with_auth(
        |peer, password| authenticate(peer, password, true),
        script,
        run,
    )
}

/// Run the loopback server with a supplied authentication exchange and protocol script.
pub(crate) fn serve_with_auth<T>(
    auth: impl FnOnce(&mut Peer, &[u8]) + Send + 'static,
    script: impl FnOnce(&mut Peer) + Send + 'static,
    run: impl FnOnce() -> T,
) -> T {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = server.local_addr().unwrap();
    server.set_nonblocking(true).unwrap();
    let mut random = [0; 24];
    SystemRandom::new().fill(&mut random).unwrap();
    let secret = Zeroizing::new(BASE64.encode(random).into_bytes());
    let password = secret.clone();
    let thread = std::thread::spawn(move || {
        let start = Instant::now();
        let mut tcp = loop {
            if let Ok((tcp, _)) = server.accept() {
                break tcp;
            }
            if start.elapsed() > Duration::from_secs(6) {
                panic!("no loopback client");
            }
            std::thread::sleep(Duration::from_millis(2));
        };
        tcp.set_nonblocking(false).unwrap();
        tcp.set_nodelay(true).unwrap();
        tcp.set_read_timeout(Some(Duration::from_secs(4))).unwrap();
        tcp.set_write_timeout(Some(Duration::from_secs(4))).unwrap();
        let mut ssl = [0; 8];
        tcp.read_exact(&mut ssl).unwrap();
        assert_eq!(ssl, transport::SSL_REQUEST);
        tcp.write_all(b"S").unwrap();
        let mut config = ServerConfig::builder_with_provider(Arc::new(
            xiao_runtime::component_support::tls::test_provider(),
        ))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(&der!("server.der")[..])],
            PrivatePkcs8KeyDer::from(&der!("server-key.pk8")[..]).into(),
        )
        .unwrap();
        config.send_tls13_tickets = 0;
        let mut peer = Peer::new(ServerConnection::new(Arc::new(config)).unwrap(), tcp);
        auth(&mut peer, &secret);
        assert_eq!(peer.conn.server_name(), Some(NAME));
        assert_eq!(peer.conn.alpn_protocol(), None);
        script(&mut peer);
        assert!(server.accept().is_err());
    });
    let result = with_versioned_profiles(
        move |alias| {
            (alias == "tutorial").then(|| VersionedProfile {
                profile: Profile {
                    host: NAME.into(),
                    peer,
                    user: "fixture".into(),
                    database: "fixture".into(),
                    password: password.clone(),
                },
                credential_generation: 1,
                tls_policy: 1,
            })
        },
        run,
    );
    thread.join().unwrap();
    result
}

/// Assert receipt of the control query and reply with command completion and the requested ready state.
pub(crate) fn command(p: &mut Peer, cmd: &[u8], state: u8) {
    assert!(receive(p, b'Q') == cmd);
    send(p, b'C', cmd);
    send(p, b'Z', &[state]);
}
/// Verify the Terminate message and the orderly close of the TLS stream.
pub(crate) fn terminate(p: &mut Peer) {
    assert!(receive(p, b'X').is_empty());
    p.conn.send_close_notify();
    p.flush().unwrap();
    assert_eq!(p.read(&mut [0]).unwrap(), 0);
}

/// Execute the same server script for the Rust, native ABI and Xiao tutorial clients.
pub fn tutorial<T>(run: impl FnOnce() -> T) -> T {
    serve(
        |p| {
            receive(p, b'S');
            send(p, b'Z', b"I");
            command(p, b"BEGIN\0", b'T');
            let parse = receive(p, b'P');
            assert!(parse.ends_with(b"\0SELECT $1::int8\0\0\0"));
            assert!(receive(p, b'D').starts_with(b"S"));
            receive(p, b'S');
            send(p, b'1', &[]);
            send(p, b't', b"\0\x01\0\0\0\x14");
            let mut desc =
                b"\0\x01answer\0\0\0\0\0\0\0\0\0\0\x14\0\x08\xff\xff\xff\xff\0\0".to_vec();
            send(p, b'T', &desc);
            send(p, b'Z', b"T");
            let bind = receive(p, b'B');
            assert!(bind.ends_with(b"\0\x01\0\0\0\x08\0\0\0\0\0\0\0\x2a\0\x01\0\x01"));
            assert_eq!(receive(p, b'D'), b"P\0");
            receive(p, b'H');
            send(p, b'2', &[]);
            *desc.last_mut().unwrap() = 1;
            send(p, b'T', &desc);
            assert_eq!(receive(p, b'E'), b"\0\0\0\x04\x01");
            receive(p, b'S');
            send(p, b'D', b"\0\x01\0\0\0\x08\0\0\0\0\0\0\0\x2a");
            send(p, b'C', b"SELECT 1\0");
            send(p, b'Z', b"T");
            receive(p, b'C');
            receive(p, b'S');
            send(p, b'3', &[]);
            send(p, b'Z', b"T");
            command(p, b"ROLLBACK\0", b'I');
            terminate(p);
        },
        run,
    )
}

/// Coordinate root cancellation immediately after an unconfirmed COMMIT reaches the peer.
#[doc(hidden)]
pub fn with_unconfirmed_commit<T>(run: impl FnOnce(Receiver<()>, SyncSender<()>) -> T) -> T {
    let (commit_tx, commit_rx) = mpsc::sync_channel(1);
    let (disconnect_tx, disconnect_rx) = mpsc::sync_channel(1);
    serve(
        move |peer| {
            command(peer, b"BEGIN\0", b'T');
            assert_eq!(receive(peer, b'Q'), b"COMMIT\0");
            commit_tx.send(()).unwrap();
            disconnect_rx
                .recv_timeout(Duration::from_secs(15))
                .expect("root cancellation disconnects the committed session");
            // A zero-length read never consumes TLS plaintext; use a one-byte
            // buffer so an actual replay or trailing payload is detected.
            let mut byte = [0u8; 1];
            assert!(
                !matches!(peer.read(&mut byte), Ok(1)),
                "unexpected replay or payload"
            );
        },
        || run(commit_rx, disconnect_tx),
    )
}
