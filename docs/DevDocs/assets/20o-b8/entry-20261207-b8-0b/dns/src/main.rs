mod fixture;
mod host;

use c_ares::{
    AddrInfoFlags, AddrInfoHints, AddressFamily, Channel, DnsRecordType, Error, FdEventFlags,
    FdEvents, Flags, Options, ProcessFlags, Socket,
};
use host::Interest;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr, TcpListener, TcpStream};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

const NETWORK: u64 = 0x008;
const CLOCK: u64 = 0x002;
const CRYPTO: u64 = 0x100;
const CAP: &str = "X06-RUNTIME-026";
const CANCEL: &str = "X09-DRIVER-001";
const ROOT_DEADLINE: &str = "X09-DRIVER-002";
const TIMEOUT: &str = "HTTP_TIMEOUT";
const LIMIT: &str = "HTTP_LIMIT_EXCEEDED";
const TARGET: &str = "HTTP_TARGET_DENIED";
const HOST_FAILED: &str = "HTTP_DNS_FAILED";
const STAGE: Duration = Duration::from_millis(2000);
const ADDRESS_LIMIT: usize = 16;
const SLOT_LIMIT: usize = 4;

fn capability(mask: u64, tls: bool) -> Result<(), &'static str> {
    let required = [(NETWORK, "network"), (CLOCK, "clock"), (CRYPTO, "crypto")];
    for &(bit, name) in &required[..if tls { 3 } else { 1 }] {
        if mask & bit == 0 {
            return Err(name);
        }
    }
    Ok(())
}

#[derive(Default)]
struct Probe {
    active: Cell<usize>,
    channel_calls: Cell<usize>,
    wake_sockets: Cell<usize>,
    fixture_sockets: Cell<usize>,
}

struct Reservation<'a>(&'a Cell<usize>);

impl Drop for Reservation<'_> {
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

impl Probe {
    fn reserve(&self) -> Result<Reservation<'_>, &'static str> {
        if self.active.get() == SLOT_LIMIT {
            return Err(LIMIT);
        }
        self.active.set(self.active.get() + 1);
        Ok(Reservation(&self.active))
    }
}

#[derive(Clone, Copy)]
enum Mode<'a> {
    Answer(&'a [IpAddr]),
    Cancel,
    Deadline,
    RootDeadline,
    NativeTimeout,
}

impl Mode<'_> {
    fn name(self) -> &'static str {
        match self {
            Self::Answer(_) => "resolve",
            Self::Cancel => "cancel",
            Self::Deadline => "deadline",
            Self::RootDeadline => "root_deadline",
            Self::NativeTimeout => "native_timeout",
        }
    }
}

struct Wait {
    elapsed: Duration,
    returned_at: Instant,
    calls: usize,
    resolver_ready: usize,
    wake_ready: bool,
}

type Addresses = Result<Vec<SocketAddr>, Error>;
type Callback = (thread::ThreadId, Addresses);

fn drive(
    channel: &mut Channel,
    sockets: &Mutex<Sockets>,
    result: &mpsc::Receiver<Callback>,
    wake: Socket,
    deadline: Instant,
    timeout_code: &'static str,
) -> (Result<Addresses, &'static str>, Wait) {
    let start = Instant::now();
    let mut calls = 0;
    let mut resolver_ready = 0;
    let mut wake_ready = false;
    let outcome = loop {
        // Readiness may race with a deadline or a wakeup. Check those before processing c-ares.
        if Instant::now() >= deadline {
            break Err(timeout_code);
        }
        match result.try_recv() {
            Ok((owner, answer)) => {
                assert_eq!(owner, thread::current().id());
                break Ok(answer);
            }
            Err(mpsc::TryRecvError::Disconnected) => break Err(HOST_FAILED),
            Err(mpsc::TryRecvError::Empty) => {}
        }
        let mut interests = vec![Interest {
            socket: wake,
            read: true,
            write: false,
        }];
        interests.extend(sockets.lock().unwrap().interests.iter().map(
            |(&socket, &(read, write))| Interest {
                socket,
                read,
                write,
            },
        ));
        let remaining = deadline.saturating_duration_since(Instant::now());
        let wait = channel.timeout(Some(remaining)).unwrap_or(remaining);
        calls += 1;
        let ready = match host::wait(&interests, wait) {
            Ok(ready) => ready,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => panic!("host wait: {error}"),
        };
        if ready.iter().any(|event| event.socket == wake) {
            wake_ready = true;
            break Err(CANCEL);
        }
        if Instant::now() >= deadline {
            break Err(timeout_code);
        }
        resolver_ready += ready.len();
        let events: Vec<_> = ready
            .into_iter()
            .map(|event| {
                let mut flags = FdEventFlags::empty();
                flags.set(FdEventFlags::READ, event.read);
                flags.set(FdEventFlags::WRITE, event.write);
                FdEvents::new(event.socket, flags)
            })
            .collect();
        channel.process_fds(&events, ProcessFlags::empty()).unwrap();
    };
    let returned_at = Instant::now();
    (
        outcome,
        Wait {
            elapsed: returned_at.duration_since(start),
            returned_at,
            calls,
            resolver_ready,
            wake_ready,
        },
    )
}

#[derive(Default)]
struct Sockets {
    interests: HashMap<Socket, (bool, bool)>,
    seen: HashSet<Socket>,
}

fn resolve(
    probe: &Probe,
    mask: u64,
    tls: bool,
    ipv6: bool,
    mode: Mode<'_>,
) -> Result<Vec<SocketAddr>, &'static str> {
    capability(mask, tls).map_err(|_| CAP)?;
    let reservation = probe.reserve()?;
    let start = Instant::now();
    let stage_deadline = start + STAGE;
    let budget_deadline = match mode {
        Mode::Deadline | Mode::RootDeadline => start + Duration::from_millis(150),
        _ => stage_deadline,
    };
    let deadline = stage_deadline.min(budget_deadline);
    let timeout_code = if matches!(mode, Mode::RootDeadline) {
        ROOT_DEADLINE
    } else {
        TIMEOUT
    };
    let fixture = fixture::bind();
    let server = fixture.local_addr().unwrap();
    probe.fixture_sockets.set(probe.fixture_sockets.get() + 1);
    assert!(server.ip().is_loopback());
    let sockets = Arc::new(Mutex::new(Sockets::default()));
    let mut options = Options::new();
    options
        .set_flags(Flags::NOSEARCH | Flags::NOALIASES)
        .set_timeout(if matches!(mode, Mode::NativeTimeout) {
            Duration::from_millis(250)
        } else {
            STAGE
        })
        .set_tries(1)
        .set_query_cache_max_ttl(0);
    options.set_lookups("b").unwrap();
    let observed = Arc::clone(&sockets);
    options.set_socket_state_callback(move |fd, read, write| {
        let mut observed = observed.lock().unwrap();
        if read || write {
            observed.interests.insert(fd, (read, write));
            observed.seen.insert(fd);
        } else {
            observed.interests.remove(&fd);
        }
    });
    probe.channel_calls.set(probe.channel_calls.get() + 1);
    let mut channel = Channel::with_options(options).unwrap();
    channel.set_servers([server.to_string()]).unwrap();
    let wake = fixture::bind();
    let signal = fixture::bind();
    probe.wake_sockets.set(probe.wake_sockets.get() + 2);
    let hints = AddrInfoHints {
        family: Some(if ipv6 {
            AddressFamily::INET6
        } else {
            AddressFamily::INET
        }),
        flags: AddrInfoFlags::NOSORT | AddrInfoFlags::NUMERICSERV,
        ..Default::default()
    };
    let (sender, result) = mpsc::sync_channel(1);
    channel.get_addrinfo("fixture.test.", Some("80"), &hints, move |answer| {
        let callback_thread = thread::current().id();
        let _ = sender.send((
            callback_thread,
            answer.map(|items| {
                items
                    .nodes()
                    .take(ADDRESS_LIMIT + 1)
                    .map(|node| node.socket_addr().expect("INET/INET6 query result"))
                    .collect()
            }),
        ));
    });
    let query = fixture::Query::read(
        &fixture,
        if ipv6 {
            DnsRecordType::AAAA
        } else {
            DnsRecordType::A
        },
    );
    assert!(!sockets.lock().unwrap().interests.is_empty());
    assert!(matches!(result.try_recv(), Err(mpsc::TryRecvError::Empty)));
    if let Mode::Answer(addresses) = mode {
        query.answer(&fixture, addresses);
    }
    let (outcome, wait, cleanup_at) = if matches!(mode, Mode::Cancel) {
        thread::scope(|scope| {
            let dst = wake.local_addr().unwrap();
            let sender = &signal;
            let signaler = scope.spawn(move || {
                thread::sleep(Duration::from_millis(15));
                let at = Instant::now();
                sender.send_to(&[1], dst).unwrap();
                at
            });
            let (outcome, wait) = drive(
                &mut channel,
                &sockets,
                &result,
                host::socket_handle(&wake),
                deadline,
                timeout_code,
            );
            let cleanup_at = signaler.join().unwrap();
            (outcome, wait, cleanup_at)
        })
    } else {
        let (outcome, wait) = drive(
            &mut channel,
            &sockets,
            &result,
            host::socket_handle(&wake),
            deadline,
            timeout_code,
        );
        let cleanup_at = if outcome.as_ref().err() == Some(&timeout_code) {
            deadline
        } else {
            Instant::now()
        };
        (outcome, wait, cleanup_at)
    };

    let callback;
    let outcome = match outcome {
        Ok(Ok(addrs)) => {
            callback = "success";
            if addrs.len() > ADDRESS_LIMIT {
                Err(LIMIT)
            } else {
                check_addresses(addrs)
            }
        }
        Ok(Err(error)) => {
            assert!(matches!(mode, Mode::NativeTimeout));
            assert_eq!(error, Error::ETIMEOUT);
            callback = "ETIMEOUT";
            Err(TIMEOUT)
        }
        Err(code) => {
            channel.cancel();
            let (owner, answer) = result.recv_timeout(Duration::from_millis(100)).unwrap();
            assert_eq!(owner, thread::current().id());
            assert_eq!(answer, Err(Error::ECANCELLED));
            callback = "ECANCELLED";
            Err(code)
        }
    };
    drop(channel);
    let sockets = sockets.lock().unwrap();
    assert!(sockets.interests.is_empty());
    assert!(!sockets.seen.is_empty());
    assert!(sockets.seen.iter().copied().all(host::is_closed));
    if matches!(mode, Mode::Cancel | Mode::Deadline | Mode::RootDeadline) {
        query.answer(&fixture, &[Ipv4Addr::LOCALHOST.into()]);
    }
    assert!(matches!(
        result.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
    drop((fixture, wake, signal));
    drop(reservation);
    assert_eq!(probe.active.get(), 0);
    let micros = cleanup_at.elapsed().as_micros();
    assert!(micros <= 1_000_000);
    let elapsed = start.elapsed();
    assert!(elapsed <= STAGE + Duration::from_secs(1));
    assert!(wait.calls > 0);
    if matches!(mode, Mode::Cancel) {
        assert!(wait.wake_ready && wait.resolver_ready == 0);
        println!(
            "wake_latency_us={}",
            wait.returned_at.duration_since(cleanup_at).as_micros()
        );
    }
    if matches!(mode, Mode::Answer(_)) {
        assert!(wait.resolver_ready > 0);
    }
    println!(
        "dns|{}|{}|wait_us={}|elapsed_us={}|poll_calls={}|resolver_ready={}|wake_ready={}|callback={callback}|closed_sockets={}|slots=0|late_results=0|dials=0|cleanup_us={micros}",
        mode.name(),
        outcome.as_ref().map_or_else(|code| *code, |_| "ok"),
        wait.elapsed.as_micros(),
        elapsed.as_micros(),
        wait.calls,
        wait.resolver_ready,
        wait.wake_ready,
        sockets.seen.len(),
    );
    outcome
}

fn check_addresses(addresses: Vec<SocketAddr>) -> Result<Vec<SocketAddr>, &'static str> {
    let mut unique = Vec::with_capacity(addresses.len());
    for address in addresses {
        let ip = address.ip().to_canonical();
        if ip.is_unspecified()
            || ip.is_multicast()
            || matches!(ip, IpAddr::V4(ip) if ip.is_broadcast())
            || matches!(ip, IpAddr::V6(ip) if ip.is_unicast_link_local())
        {
            return Err(TARGET);
        }
        let address = SocketAddr::new(ip, address.port());
        if !unique.contains(&address) {
            unique.push(address);
        }
    }
    Ok(unique)
}

fn checked_peer(stream: TcpStream, expected: SocketAddr) -> Result<TcpStream, &'static str> {
    let peer = stream.peer_addr().map_err(|_| HOST_FAILED)?;
    if peer.port() != expected.port() || peer.ip().to_canonical() != expected.ip().to_canonical() {
        return Err(TARGET);
    }
    Ok(stream)
}

fn denied(probe: &Probe) {
    let before = host::resources();
    for (mask, tls, missing) in [
        (0, false, "network"),
        (0, true, "network"),
        (0x008, true, "clock"),
        (0x00a, true, "crypto"),
    ] {
        assert_eq!(capability(mask, tls), Err(missing));
        let result = resolve(probe, mask, tls, false, Mode::Cancel);
        assert_eq!(result, Err(CAP));
        assert_eq!(
            (
                probe.channel_calls.get(),
                probe.wake_sockets.get(),
                probe.fixture_sockets.get(),
                probe.active.get()
            ),
            (0, 0, 0, 0)
        );
        println!(
            "case|N11|mask={mask:#05x} tls={tls} missing={missing}|Capability|{CAP}|channels=0|socket_calls=0|delivered=0|slots=0"
        );
    }
    assert!(capability(0x10a, true).is_ok());
    assert_eq!(host::resources(), before);
}

fn main() {
    let probe = Probe::default();
    denied(&probe);
    if std::env::args().any(|arg| arg == "--denied-only") {
        println!("dns-denied=ok");
        return;
    }
    let run = |mode, ipv6| resolve(&probe, NETWORK, false, ipv6, mode);
    assert_eq!(c_ares::version().0, "1.34.9");
    println!("native_c_ares={}", c_ares::version().0);

    let v4 = [Ipv4Addr::LOCALHOST.into()];
    let v6 = [Ipv6Addr::LOCALHOST.into()];
    assert_eq!(
        run(Mode::Answer(&v4), false),
        Ok(vec![(Ipv4Addr::LOCALHOST, 80).into()])
    );
    assert_eq!(
        run(Mode::Answer(&v6), true),
        Ok(vec![(Ipv6Addr::LOCALHOST, 80).into()])
    );
    let steady = host::resources();
    let addresses: Vec<_> = (1..=17)
        .map(|n| Ipv4Addr::new(127, 0, 0, n).into())
        .collect();
    let check = |answer, expected| {
        assert_eq!(run(Mode::Answer(answer), false).map(|a| a.len()), expected);
        assert_eq!(host::resources(), steady);
    };
    check(&addresses[..16], Ok(16));
    check(&addresses, Err(LIMIT));
    let mixed = [Ipv4Addr::LOCALHOST.into(), Ipv4Addr::UNSPECIFIED.into()];
    check(&mixed, Err(TARGET));
    println!(
        "case|N10|127.0.0.1 and 0.0.0.0|AddressSet|{TARGET}|dials=0|delivered=0|resolver_closed=1"
    );
    let mapped = "::ffff:0.0.0.0".parse::<IpAddr>().unwrap();
    assert_eq!(check_addresses(vec![(mapped, 80).into()]), Err(TARGET));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let expected = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    let (peer, _) = listener.accept().unwrap();
    peer.set_read_timeout(Some(Duration::from_secs(1))).unwrap();
    assert!(matches!(
        checked_peer(stream, expected.local_addr().unwrap()),
        Err(TARGET)
    ));
    assert_eq!(std::io::Read::read(&mut &peer, &mut [0]).unwrap(), 0);
    drop((listener, expected, peer));
    println!(
        "case|N10|loopback peer with different port|ConnectedPeer|{TARGET}|delivered=0|closed=1|peer_eof=1"
    );

    let slots: Vec<_> = (0..SLOT_LIMIT).map(|_| probe.reserve().unwrap()).collect();
    let effects = (
        probe.channel_calls.get(),
        probe.wake_sockets.get(),
        probe.fixture_sockets.get(),
    );
    assert_eq!(run(Mode::Cancel, false), Err(LIMIT));
    assert_eq!(
        (
            probe.channel_calls.get(),
            probe.wake_sockets.get(),
            probe.fixture_sockets.get()
        ),
        effects
    );
    drop(slots);
    assert_eq!(probe.active.get(), 0);
    println!("quota|max=4|fifth_rejected=1|queued=0|extra_channels=0|extra_sockets=0|final=0");

    for (mode, expected, count) in [
        (Mode::Cancel, CANCEL, 5),
        (Mode::Deadline, TIMEOUT, 5),
        (Mode::RootDeadline, ROOT_DEADLINE, 1),
        (Mode::NativeTimeout, TIMEOUT, 1),
    ] {
        for _ in 0..count {
            assert_eq!(run(mode, false), Err(expected));
            assert_eq!(host::resources(), steady);
        }
    }
    assert_eq!(run(Mode::Answer(&v4), false).unwrap().len(), 1);
    assert_eq!(host::resources(), steady);
    let remaining = host::resources();
    assert_eq!(remaining, steady);
    println!(
        "resources|steady_handles={}|steady_threads={}|final_handles={}|final_threads={}|fixture_signal_threads=5|resolver_background_threads_observed=0",
        steady.handles, steady.threads, remaining.handles, remaining.threads
    );
    println!("dns-smoke=ok");
}
