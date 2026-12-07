use c_ares::{AddrInfoFlags, AddrInfoHints, AddressFamily, Channel, Error, Flags, Options};
use std::collections::HashSet;
use std::net::{Ipv4Addr, SocketAddr, TcpListener, TcpStream, UdpSocket};
use std::sync::{
    Arc, Mutex,
    atomic::{AtomicUsize, Ordering},
    mpsc,
};
use std::thread;
use std::time::{Duration, Instant};

type Observation = Arc<Mutex<HashSet<c_ares::Socket>>>;
type AddressResult = Result<Vec<SocketAddr>, Error>;

fn capability(capabilities: u64, tls: bool) -> Result<(), &'static str> {
    for (bit, name) in [(0x008, "network"), (0x002, "clock"), (0x100, "crypto")] {
        if bit != 0x008 && !tls {
            break;
        }
        if capabilities & bit == 0 {
            return Err(name);
        }
    }
    Ok(())
}

fn resolver(
    capabilities: u64,
    tls: bool,
    server: SocketAddr,
    calls: &AtomicUsize,
    sockets: Observation,
) -> Result<Channel, &'static str> {
    capability(capabilities, tls)?;
    assert!(server.ip().is_loopback());
    calls.fetch_add(1, Ordering::SeqCst);
    let mut options = Options::new();
    options
        .set_flags(Flags::NOSEARCH | Flags::NOALIASES)
        .set_timeout(Duration::from_millis(2000))
        .set_tries(1)
        .set_query_cache_max_ttl(0);
    options.set_lookups("b").unwrap();
    options.set_socket_state_callback(move |fd, read, write| {
        let mut open = sockets.lock().unwrap();
        if read || write {
            open.insert(fd);
        } else {
            open.remove(&fd);
        }
    });
    let mut channel = Channel::with_options(options).unwrap();
    // All queries in this executable go to a fixture on numeric loopback.
    channel.set_servers([server.to_string()]).unwrap();
    Ok(channel)
}

fn begin(channel: &mut Channel) -> mpsc::Receiver<AddressResult> {
    let (send, receive) = mpsc::sync_channel(1);
    let hints = AddrInfoHints {
        family: Some(AddressFamily::INET),
        flags: AddrInfoFlags::NOSORT | AddrInfoFlags::NUMERICSERV,
        ..Default::default()
    };
    let owner = thread::current().id();
    channel.get_addrinfo("fixture.test.", Some("80"), &hints, move |result| {
        assert_eq!(thread::current().id(), owner);
        let result = result.map(|items| {
            items
                .nodes()
                .take(17)
                .filter_map(|node| node.socket_addr())
                .collect()
        });
        send.send(result).unwrap();
    });
    receive
}

fn receive_query(fixture: &UdpSocket) -> (Vec<u8>, SocketAddr) {
    let mut buffer = [0; 4096];
    let (count, peer) = fixture.recv_from(&mut buffer).unwrap();
    assert!(peer.ip().is_loopback());
    (buffer[..count].to_vec(), peer)
}

fn answer_query(fixture: &UdpSocket, addresses: &[Ipv4Addr]) {
    use c_ares::{
        DnsCls, DnsFlags, DnsOpcode, DnsParseFlags, DnsRcode, DnsRecord, DnsRecordType, DnsRrKey,
        DnsSection,
    };
    let (wire, peer) = receive_query(fixture);
    let query = DnsRecord::parse(&wire, DnsParseFlags::empty()).unwrap();
    let (name, kind, class) = query.query_get(0).unwrap();
    assert_eq!(name.trim_end_matches('.'), "fixture.test");
    assert_eq!(kind, DnsRecordType::A);
    assert_eq!(class, DnsCls::IN);
    let mut answer = DnsRecord::new(
        query.id(),
        DnsFlags::QR | DnsFlags::AA | DnsFlags::RD | DnsFlags::RA,
        DnsOpcode::Query,
        DnsRcode::NoError,
    )
    .unwrap();
    answer.query_add(name, kind, class).unwrap();
    for address in addresses {
        answer
            .rr_add(DnsSection::Answer, name, kind, class, 0)
            .unwrap()
            .set_addr(DnsRrKey::A_ADDR, *address)
            .unwrap();
    }
    fixture.send_to(&answer.write().unwrap(), peer).unwrap();
}

fn resolve_fixture(
    fixture: &UdpSocket,
    calls: &AtomicUsize,
    addresses: &[Ipv4Addr],
) -> Vec<SocketAddr> {
    let sockets = Observation::default();
    let mut channel = resolver(
        0x008,
        false,
        fixture.local_addr().unwrap(),
        calls,
        sockets.clone(),
    )
    .unwrap();
    let result = begin(&mut channel);
    answer_query(fixture, addresses);
    let deadline = Instant::now() + Duration::from_secs(1);
    let resolved = loop {
        let ready: Vec<_> = channel
            .sockets()
            .iter()
            .filter(|(_, read, _)| *read)
            .map(|(fd, _, _)| fd)
            .collect();
        for fd in ready {
            channel.process_fd(Some(fd), None);
        }
        if let Ok(addresses) = result.try_recv() {
            break addresses.unwrap();
        }
        assert!(Instant::now() < deadline);
        thread::sleep(Duration::from_millis(1));
    };
    drop(channel);
    assert!(sockets.lock().unwrap().is_empty());
    resolved
}

fn cancel_wait(fixture: &UdpSocket, calls: &AtomicUsize, timeout: bool) -> u128 {
    let sockets = Observation::default();
    let mut channel = resolver(
        0x008,
        false,
        fixture.local_addr().unwrap(),
        calls,
        sockets.clone(),
    )
    .unwrap();
    let result = begin(&mut channel);
    let (_wire, _peer) = receive_query(fixture);
    assert!(!sockets.lock().unwrap().is_empty());
    assert!(matches!(result.try_recv(), Err(mpsc::TryRecvError::Empty)));

    // A silent loopback fixture makes the underlying resolver wait observable.
    // Timeout is an outer absolute deadline, independent of the DNS retry timer.
    let deadline = Instant::now() + Duration::from_millis(50);
    let cancelled = thread::scope(|scope| {
        let (signal, wake) = mpsc::sync_channel(1);
        let (enter, entered) = mpsc::sync_channel(0);
        if !timeout {
            scope.spawn(move || {
                entered.recv().unwrap();
                thread::sleep(Duration::from_millis(5));
                signal.send(Instant::now()).unwrap();
            });
            enter.send(()).unwrap();
        }
        if timeout {
            assert_eq!(
                wake.recv_timeout(deadline.saturating_duration_since(Instant::now())),
                Err(mpsc::RecvTimeoutError::Timeout)
            );
            deadline
        } else {
            wake.recv_timeout(Duration::from_secs(1)).unwrap()
        }
    });
    channel.cancel();
    assert_eq!(
        result.recv_timeout(Duration::from_millis(100)).unwrap(),
        Err(Error::ECANCELLED)
    );
    // The reservation can return only after channel destruction and socket cleanup.
    drop(channel);
    assert!(sockets.lock().unwrap().is_empty());
    assert!(matches!(
        result.try_recv(),
        Err(mpsc::TryRecvError::Disconnected)
    ));
    let micros = cancelled.elapsed().as_micros();
    println!(
        "{}: datagram_observed=true cancelled_callback=true no_late_result=true cleanup_us={micros}",
        if timeout { "deadline" } else { "cancel" }
    );
    micros
}

fn main() {
    let calls = AtomicUsize::new(0);
    let sockets = Observation::default();
    let placeholder = SocketAddr::from((Ipv4Addr::LOCALHOST, 1));
    for (mask, tls, denied) in [
        (0, false, "network"),
        (0, true, "network"),
        (0x008, true, "clock"),
        (0x00a, true, "crypto"),
    ] {
        assert_eq!(
            resolver(mask, tls, placeholder, &calls, sockets.clone()).err(),
            Some(denied)
        );
    }
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    assert!(sockets.lock().unwrap().is_empty());
    assert_eq!(capability(0x10a, true), Ok(()));
    println!("N11: denied=4 channel_creations=0 socket_events=0 full_tls_mask=authorized");
    if std::env::args().any(|arg| arg == "--denied-only") {
        return;
    }

    let fixture = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    fixture
        .set_read_timeout(Some(Duration::from_secs(1)))
        .unwrap();
    println!("native_c_ares_version={}", c_ares::version().0);
    let loopback = SocketAddr::from((Ipv4Addr::LOCALHOST, 80));
    assert_eq!(
        resolve_fixture(&fixture, &calls, &[Ipv4Addr::LOCALHOST]),
        vec![loopback]
    );
    println!("ordinary DNS answer=1 same_owner_callback=true released=true");

    let addresses: Vec<_> = (1..=17)
        .map(|octet| Ipv4Addr::new(127, 0, 0, octet))
        .collect();
    assert_eq!(
        resolve_fixture(&fixture, &calls, &addresses[..16]).len(),
        16
    );
    assert_eq!(resolve_fixture(&fixture, &calls, &addresses).len(), 17);
    println!("DNS address record boundary: 16 usable, 17 overflow sentinel before deduplication");

    let mixed = resolve_fixture(
        &fixture,
        &calls,
        &[Ipv4Addr::LOCALHOST, Ipv4Addr::UNSPECIFIED],
    );
    assert!(mixed.contains(&loopback));
    assert!(mixed.iter().any(|address| address.ip().is_unspecified()));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let expected = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let stream = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
    assert_ne!(stream.peer_addr().unwrap(), expected.local_addr().unwrap());
    drop((stream, listener, expected));
    println!("N10: mixed result visible, numeric loopback peer mismatch detectable");

    let mut samples = Vec::new();
    for _ in 0..5 {
        samples.push(cancel_wait(&fixture, &calls, false));
    }
    for _ in 0..5 {
        samples.push(cancel_wait(&fixture, &calls, true));
    }
    samples.sort_unstable();
    println!(
        "cleanup_samples=10 median_us={} max_us={} channel_creations={}",
        (samples[4] + samples[5]) / 2,
        samples[9],
        calls.load(Ordering::SeqCst)
    );
    assert!(samples[9] <= 1_000_000);
    assert!((samples[4] + samples[5]) / 2 <= 100_000);
}
