//! Independent, test-only protocol peer. No production packet encoders or decoders.
use crate::{Profile, with_profile};
use rustls::{
    ServerConfig, ServerConnection, StreamOwned,
    pki_types::{CertificateDer, PrivatePkcs8KeyDer},
};
use std::{
    io::{Read, Write},
    net::{TcpListener, TcpStream},
    sync::Arc,
    thread,
    time::{Duration, Instant},
};

/// Server-side TLS stream used by the local protocol fixture.
type Stream = StreamOwned<ServerConnection, TcpStream>;
/// DER leaf certificate for the fixture server identity.
const CERT: &[u8] = include_bytes!(
    "../../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server.der"
);
/// PKCS#8 private key paired with the fixture certificate.
const KEY: &[u8] = include_bytes!(
    "../../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures/server-key.pk8"
);

#[derive(Clone, Copy, PartialEq, Eq)]
#[allow(dead_code)] // The driver evidence feature only uses Fast.
/// Scripted server behaviors used to exercise login, framing and session error handling.
pub(crate) enum Mode {
    Fast,
    Full,
    Native,
    UnexpectedNative,
    NoAutocommit,
    Switch,
    NoSsl,
    RejectLogin,
    BadSequence,
    TruncatedHeader,
    TruncatedBody,
    LocalFile,
    More,
    Reject,
    LoseCommit,
    TruncatedCommit,
    MalformedWrite,
    Stall,
    Oversize,
    Rows,
    UnknownRoot,
    WrongName,
}

/// Read a fixture packet and assert the expected MySQL sequence number.
fn read(s: &mut impl Read, seq: u8) -> Vec<u8> {
    let mut header = [0; 4];
    s.read_exact(&mut header).unwrap();
    assert_eq!(header[3], seq);
    header[3] = 0;
    let len = u32::from_le_bytes(header) as usize;
    assert!(len <= 65536);
    let mut buf = vec![0; len];
    s.read_exact(&mut buf).unwrap();
    buf
}

/// Write and flush a fixture packet with the given sequence number.
fn send(s: &mut impl Write, seq: u8, p: &[u8]) {
    let mut h = (p.len() as u32).to_le_bytes();
    h[3] = seq;
    s.write_all(&h[..2]).unwrap();
    s.write_all(&h[2..]).unwrap();
    s.write_all(p).unwrap();
    s.flush().unwrap();
}

/// Send a minimal OK reply with the supplied session status.
fn ok(s: &mut Stream, seq: u8, status: u8) {
    send(s, seq, &[0, 0, 0, status, 0, 0, 0]);
}

/// Run the scripted server greeting and TLS login for the selected fixture mode.
fn login(mut tcp: TcpStream, mode: Mode) -> Option<Stream> {
    tcp.set_nonblocking(false).unwrap();
    tcp.set_nodelay(true).unwrap();
    tcp.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
    tcp.set_write_timeout(Some(Duration::from_secs(5))).unwrap();
    let mut g = b"\x0a8.4.0\x00\x07\0\0\0".to_vec();
    g.extend_from_slice(b"12345678\0");
    g.extend_from_slice(&[
        255,
        if mode == Mode::NoSsl { 247 } else { 255 },
        45,
        2,
        0,
        255,
        255,
        21,
    ]);
    g.extend_from_slice(&[0; 10]);
    g.extend_from_slice(b"abcdefghijkl\0");
    let plugin = if matches!(mode, Mode::Native | Mode::UnexpectedNative) {
        b"mysql_native_password\0".as_slice()
    } else {
        b"caching_sha2_password\0"
    };
    g.extend_from_slice(plugin);
    send(&mut tcp, 0, &g);
    if matches!(mode, Mode::NoSsl | Mode::UnexpectedNative) {
        assert!(!matches!(tcp.read(&mut [0]), Ok(1)));
        return None;
    }
    let ssl = read(&mut tcp, 1);
    assert!(
        ssl.len() == 32
            && ssl[..9] == [13, 170, 8, 0, 0, 0, 32, 0, 45]
            && ssl[9..].iter().all(|v| *v == 0)
    );
    let mut cfg = ServerConfig::builder_with_provider(Arc::new(
        xiao_runtime::component_support::tls::test_provider(),
    ))
    .with_protocol_versions(&[&rustls::version::TLS13])
    .unwrap()
    .with_no_client_auth()
    .with_single_cert(
        vec![CertificateDer::from(CERT)],
        PrivatePkcs8KeyDer::from(KEY).into(),
    )
    .unwrap();
    cfg.send_tls13_tickets = 0;
    let mut s = StreamOwned::new(ServerConnection::new(Arc::new(cfg)).unwrap(), tcp);
    if matches!(mode, Mode::UnknownRoot | Mode::WrongName) {
        assert!(!matches!(s.read(&mut [0]), Ok(1)));
        return None;
    }
    let p = read(&mut s, 2);
    assert!(p.starts_with(&ssl) && p[32..39] == *b"tester\0" && p.ends_with(plugin));
    assert!(s.conn.alpn_protocol().is_none());
    let expected: &[u8] = if mode == Mode::Native {
        &[
            214, 127, 253, 155, 169, 205, 42, 48, 169, 46, 158, 3, 8, 145, 53, 25, 197, 239, 103,
            17,
        ]
    } else {
        &[
            18, 125, 48, 56, 149, 239, 6, 99, 61, 134, 212, 55, 244, 199, 40, 147, 72, 100, 169,
            182, 31, 88, 158, 178, 169, 150, 31, 98, 38, 183, 242, 5,
        ]
    };
    assert!(usize::from(p[39]) == expected.len() && &p[40..40 + expected.len()] == expected);
    assert!(&p[40 + expected.len()..p.len() - plugin.len()] == b"fixture\0");
    match mode {
        Mode::Switch => {
            send(&mut s, 3, b"\xfemysql_native_password\0");
            return None;
        }
        Mode::Native => ok(&mut s, 3, 2),
        Mode::Full | Mode::RejectLogin => {
            send(&mut s, 3, &[1, 4]);
            assert!(read(&mut s, 4) == b"fixture-only-secret\0");
            if mode == Mode::RejectLogin {
                send(&mut s, 5, b"\xff\x15\x04#28000private-auth-sentinel");
                return None;
            }
            ok(&mut s, 5, 2);
        }
        _ => {
            send(&mut s, 3, &[1, 3]);
            ok(&mut s, 4, if mode == Mode::NoAutocommit { 0 } else { 2 });
        }
    }
    for expected in [
        "SET autocommit = 1",
        "SET NAMES utf8mb4",
        "SET time_zone = '+00:00'",
        "SET sql_mode = 'STRICT_ALL_TABLES,NO_BACKSLASH_ESCAPES'",
    ] {
        let p = read(&mut s, 0);
        assert!(p[0] == 3 && p[1..] == *expected.as_bytes());
        ok(&mut s, 1, 2);
    }
    Some(s)
}

/// Send the fixture column definition used for metadata decoding.
fn col(s: &mut Stream, seq: u8) {
    send(
        s,
        seq,
        &[
            3, b'd', b'e', b'f', 0, 0, 0, 1, b'v', 0, 12, 63, 0, 8, 0, 0, 0, 8, 0, 0, 0, 0, 0,
        ],
    );
}

/// Send an incomplete OK packet to exercise a partially received reply.
fn truncated_ok(s: &mut Stream) {
    s.write_all(&[7, 0, 0, 1, 0, 0]).unwrap();
    s.flush().unwrap();
}

/// Serve the configured sequence of prepared-statement and transaction replies.
fn serve(tcp: TcpStream, mode: Mode) {
    let Some(mut s) = login(tcp, mode) else {
        return;
    };
    let mut status = 2;
    let mut statement = None;
    loop {
        let packet = read(&mut s, 0);
        match packet.as_slice() {
            [1] => {
                assert!(statement.is_none() && status == 2);
                break;
            }
            [14] => {
                match mode {
                    Mode::Stall => thread::sleep(Duration::from_millis(160)),
                    Mode::BadSequence => ok(&mut s, 2, status),
                    Mode::TruncatedHeader => {
                        s.write_all(&[7, 0]).unwrap();
                        s.flush().unwrap();
                        return;
                    }
                    Mode::TruncatedBody => {
                        truncated_ok(&mut s);
                        return;
                    }
                    Mode::Oversize => s.write_all(&[1, 0, 32, 1]).unwrap(),
                    Mode::LocalFile => send(&mut s, 1, b"\xfbforbidden"),
                    Mode::More => ok(&mut s, 1, 10),
                    _ => {
                        ok(&mut s, 1, status);
                        continue;
                    }
                }
                assert!(!matches!(s.read(&mut [0]), Ok(1)));
                break;
            }
            b"\x03START TRANSACTION" => {
                assert_eq!(status, 2);
                status = 3;
                ok(&mut s, 1, status);
            }
            b"\x03COMMIT AND NO CHAIN NO RELEASE" | b"\x03ROLLBACK AND NO CHAIN NO RELEASE" => {
                assert!(status == 3 && statement.is_none());
                if matches!(mode, Mode::LoseCommit | Mode::TruncatedCommit) {
                    assert!(packet == b"\x03COMMIT AND NO CHAIN NO RELEASE");
                    if mode == Mode::TruncatedCommit {
                        truncated_ok(&mut s);
                    }
                    return;
                }
                status = 2;
                ok(&mut s, 1, status);
            }
            [22, sql @ ..] => {
                assert!(statement.is_none());
                let query = sql == b"SELECT ?"
                    || mode == Mode::Reject && sql == b"SELECT ? AS review_sql_sentinel";
                assert!(query || sql == b"INSERT INTO items (v) VALUES (?)");
                statement = Some(query);
                send(&mut s, 1, &[0, 7, 0, 0, 0, query as u8, 0, 1, 0, 0, 0, 0]);
                col(&mut s, 2);
                send(&mut s, 3, &[254, 0, 0, status, 0]);
                if query {
                    col(&mut s, 4);
                    send(&mut s, 5, &[254, 0, 0, status, 0]);
                }
            }
            [23, ..] if mode == Mode::Reject => {
                assert!(statement == Some(true));
                assert!(packet[10..] == *b"\0\x01\xfd\0\x15review_bound_sentinel");
                send(&mut s, 1, b"\xff\x26\x04#23000private-err-sentinel");
            }
            [
                23,
                7,
                0,
                0,
                0,
                0,
                1,
                0,
                0,
                0,
                0,
                1,
                8,
                0,
                1,
                0,
                0,
                0,
                0,
                0,
                0,
                0,
            ] => {
                if statement.unwrap() {
                    send(&mut s, 1, &[1]);
                    col(&mut s, 2);
                    send(&mut s, 3, &[254, 0, 0, status, 0]);
                    let count = if mode == Mode::Rows { 1025 } else { 1 };
                    for n in 0..count {
                        send(&mut s, (4 + n) as u8, &[0, 0, 1, 0, 0, 0, 0, 0, 0, 0]);
                    }
                    if mode == Mode::Rows {
                        return;
                    }
                    send(&mut s, 5, &[254, 0, 0, status, 0]);
                } else {
                    if mode == Mode::MalformedWrite {
                        // The execute packet arrived, but the reply cannot confirm its terminal state.
                        send(&mut s, 1, &[0, 1, 42, 0, 0, 0, 0]);
                        assert!(!matches!(s.read(&mut [0]), Ok(1)));
                        return;
                    }
                    send(&mut s, 1, &[0, 1, 42, status, 0, 0, 0]);
                }
            }
            [25, 7, 0, 0, 0] => {
                assert!(statement.take().is_some());
            }
            _ => panic!("unexpected protocol command"),
        }
    }
}

/// Run a client test against a loopback fixture with a matching host profile.
pub(crate) fn run<T>(mode: Mode, body: impl FnOnce() -> T) -> T {
    let listener = TcpListener::bind((std::net::Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let mut p = Profile::fixture(listener.local_addr().unwrap());
    p.legacy = mode == Mode::Native;
    if mode == Mode::UnknownRoot {
        p.test_root = None;
    } else if mode == Mode::WrongName {
        p.target.host = "wrong.xiao.test".into();
    }
    let credential_reads = std::rc::Rc::new(std::cell::Cell::new(0));
    let reads = credential_reads.clone();
    let password = p.target.password;
    p.target.password = Box::new(move || {
        reads.set(reads.get() + 1);
        password()
    });
    let thread = thread::spawn(move || {
        let end = Instant::now() + Duration::from_secs(6);
        loop {
            match listener.accept() {
                Ok((tcp, _)) => return serve(tcp, mode),
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock && Instant::now() < end => {
                    thread::sleep(Duration::from_millis(2))
                }
                _ => panic!("no test client"),
            }
        }
    });
    let output = with_profile("example", p, body).unwrap();
    thread.join().unwrap();
    assert_eq!(
        credential_reads.get(),
        usize::from(!matches!(
            mode,
            Mode::NoSsl | Mode::UnknownRoot | Mode::WrongName | Mode::UnexpectedNative
        ))
    );
    output
}

/// Run one test client against a local, authenticated TLS 1.3 peer.
pub fn with_loopback<T>(body: impl FnOnce() -> T) -> T {
    run(Mode::Fast, body)
}
