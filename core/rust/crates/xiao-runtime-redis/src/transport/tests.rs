//! Verify Redis replies at authenticated TLS record boundaries.

use std::io::{BufReader, ErrorKind, Read, Write};
use std::net::{SocketAddr, TcpListener};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Receiver;
use std::thread;
use std::time::Duration;

use rustls::pki_types::{CertificateDer, PrivatePkcs8KeyDer};
use rustls::{RootCertStore, ServerConfig, ServerConnection, StreamOwned};
use xiao_intrinsics::RedisOperation as Op;
use xiao_runtime::component_support::tls;
use xiao_runtime::{RuntimeCancellation, RuntimeValue as V, StringHandle};

use crate::dispatch::tests::{AUTHORIZED, accept, byte_args, read_command};
use crate::{Failure, RedisContext, RedisProfile, with_profiles};

/// Fixed test trust anchor accepted only by the isolated TLS client fixture.
const ROOT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/root.der"
));
/// Leaf certificate matching the synthetic TLS fixture hostname.
const CERT: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server.der"
));
/// Private key for the synthetic TLS fixture server.
const KEY: &[u8] = include_bytes!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server-key.pk8"
));
/// Bound for each fixture exchange, in milliseconds.
const TIMEOUT: V = V::Int(2000);

/// The offline CA uses a fixed wall clock. Transport deadlines still use the host's monotonic clock.
fn fixture(address: SocketAddr) -> (RedisProfile, ServerConnection) {
    let mut profile = RedisProfile::new("server.xiao.test", address).unwrap();
    let mut roots = RootCertStore::empty();
    roots.add(CertificateDer::from(ROOT)).unwrap();
    profile.test_roots = Some(roots);
    profile.test_wall_ms = Some(1_796_428_800_000);
    let mut config = ServerConfig::builder_with_provider(Arc::new(tls::test_provider()))
        .with_protocol_versions(&[&rustls::version::TLS13])
        .unwrap()
        .with_no_client_auth()
        .with_single_cert(
            vec![CertificateDer::from(CERT)],
            PrivatePkcs8KeyDer::from(KEY).into(),
        )
        .unwrap();
    config.send_tls13_tickets = 0;
    (profile, ServerConnection::new(Arc::new(config)).unwrap())
}

/// Send a complete reply followed by the first four bytes of another TLS record in the same write.
fn fragmented_boundary(
    listener: TcpListener,
    server: ServerConnection,
    extra_reply: bool,
    cancel: Option<RuntimeCancellation>,
    partial_sent: Arc<AtomicBool>,
    entered_boundary: Receiver<()>,
) {
    let socket = accept(&listener).into_inner();
    socket.set_nodelay(true).unwrap();
    let mut stream = BufReader::new(StreamOwned::new(server, socket));
    assert_eq!(read_command(&mut stream), [b"PING".to_vec()]);
    stream.get_mut().write_all(b"+PONG\r\n").unwrap();
    assert_eq!(
        read_command(&mut stream),
        [b"GET".to_vec(), b"key".to_vec()]
    );

    let StreamOwned { conn, sock } = stream.get_mut();
    let mut flight = Vec::new();
    conn.writer().write_all(b"$-1\r\n").unwrap();
    conn.write_tls(&mut flight).unwrap();
    let split = flight.len() + 4;
    if extra_reply {
        conn.writer().write_all(b"+PONG\r\n").unwrap();
    } else {
        conn.refresh_traffic_keys().unwrap();
    }
    conn.write_tls(&mut flight).unwrap();
    sock.write_all(&flight[..split]).unwrap();
    partial_sent.store(true, Ordering::Release);
    entered_boundary
        .recv_timeout(Duration::from_secs(5))
        .expect("client did not enter the incomplete TLS record boundary");
    if let Some(token) = &cancel {
        token.cancel();
    } else {
        sock.write_all(&flight[split..]).unwrap();
    }

    if !extra_reply && cancel.is_none() {
        assert_eq!(read_command(&mut stream), [b"PING".to_vec()]);
        stream.get_mut().write_all(b"+PONG\r\n").unwrap();
        assert_eq!(stream.read(&mut [0]).unwrap(), 0);
    } else {
        match stream.read(&mut [0]) {
            Ok(0) => {}
            Err(error)
                if matches!(
                    error.kind(),
                    ErrorKind::ConnectionReset | ErrorKind::UnexpectedEof
                ) => {}
            result => panic!("retired TLS session stayed open: {result:?}"),
        }
    }
}

#[test]
/// A split TLS control record can precede reuse. Extra RESP and cancellation both retire the socket.
fn fragmented_tls_boundaries_preserve_resp_and_cancel_cleanup() {
    for (extra_reply, cancel) in [(false, false), (true, false), (false, true)] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let (profile, server) = fixture(listener.local_addr().unwrap());
        let token = RuntimeCancellation::default();
        let peer_token = cancel.then(|| token.clone());
        let partial_sent = Arc::new(AtomicBool::new(false));
        let (entered_boundary, boundary) = std::sync::mpsc::channel();
        let peer_partial_sent = partial_sent.clone();
        let peer = thread::spawn(move || {
            fragmented_boundary(
                listener,
                server,
                extra_reply,
                peer_token,
                peer_partial_sent,
                boundary,
            )
        });
        let context = RedisContext::default();
        let string = |text: &str| V::Str(StringHandle::new(text).unwrap());
        let invoke =
            |op, args: &[&V]| context.execute(op, args, AUTHORIZED, None, || Ok::<_, ()>(()));
        let boundary_notified = AtomicBool::new(false);
        let conn = with_profiles(
            move |name| (name == "fixture").then(|| profile.clone()),
            || invoke(Op::RedisConnect, &[&string("fixture"), &TIMEOUT]),
        )
        .unwrap();
        let result = context.execute(
            Op::RedisCommand,
            &[&conn, &string("GET"), &byte_args(&[b"key"]), &TIMEOUT],
            AUTHORIZED,
            Some(&token),
            || {
                if partial_sent.load(Ordering::Acquire)
                    && !boundary_notified.swap(true, Ordering::AcqRel)
                {
                    entered_boundary.send(()).unwrap();
                }
                if token.is_cancelled() {
                    Err(73)
                } else {
                    Ok(())
                }
            },
        );
        match (extra_reply, cancel) {
            (false, false) => {
                let result = result.unwrap();
                let kind = invoke(Op::RedisKind, &[&result, &V::Int(0)]).unwrap();
                assert!(matches!(kind, V::Str(value) if value.with_str(|s| s == "nil").unwrap()));
                let pong = invoke(Op::RedisPing, &[&conn, &TIMEOUT]);
                assert!(matches!(pong, Ok(V::Bool(true))), "{pong:?}");
                invoke(Op::RedisResultClose, &[&result]).unwrap();
                invoke(Op::RedisClose, &[&conn]).unwrap();
            }
            (true, false) => assert!(
                matches!(result, Err(Failure::Runtime(error)) if error.code() == "DB_PROTOCOL")
            ),
            (_, true) => assert!(matches!(result, Err(Failure::Interrupted(73)))),
        }
        assert!(matches!(
            invoke(Op::RedisPing, &[&conn, &TIMEOUT]),
            Err(Failure::Runtime(error)) if error.code() == "X06-RUNTIME-025"
        ));
        peer.join().unwrap();
    }
}
