//! 隔离的 A / AAAA 对端、解析快照及实际取消清退。

use c_ares::{
    DnsCls, DnsFlags, DnsOpcode, DnsParseFlags, DnsRcode, DnsRecord, DnsRecordType, DnsRrKey,
    DnsSection,
};

use super::*;

/// 准备只有本地 DNS 测试可访问的 UDP 端口。
pub(super) fn socket() -> UdpSocket {
    let socket = UdpSocket::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    socket
}

/// 按收到的地址读取一条本地 DNS 查询。
fn query(socket: &UdpSocket) -> (DnsRecord, SocketAddr) {
    let mut bytes = [0; 4_096];
    let (length, peer) = socket.recv_from(&mut bytes).unwrap();
    assert!(peer.ip().is_loopback());
    (
        DnsRecord::parse(&bytes[..length], DnsParseFlags::empty()).unwrap(),
        peer,
    )
}

/// 用与前置探针相同的依赖 API 生成本地响应。
pub(super) fn answer(socket: &UdpSocket, expected: &str, addresses: &[IpAddr]) {
    let mut checked = [false; 2];
    for _ in 0..2 {
        let (wire, peer) = query(socket);
        let (name, kind, class) = wire.query_get(0).unwrap();
        assert_eq!(name.trim_end_matches('.'), expected);
        assert_eq!(class, DnsCls::IN);
        let index = match kind {
            DnsRecordType::A => 0,
            DnsRecordType::AAAA => 1,
            _ => panic!("出现非 A / AAAA 查询"),
        };
        assert!(!std::mem::replace(&mut checked[index], true));
        let mut result = DnsRecord::new(
            wire.id(),
            DnsFlags::QR | DnsFlags::AA | DnsFlags::RD | DnsFlags::RA,
            DnsOpcode::Query,
            DnsRcode::NoError,
        )
        .unwrap();
        result.query_add(name, kind, class).unwrap();
        for ip in addresses {
            match ip {
                IpAddr::V4(ip) if index == 0 => {
                    result
                        .rr_add(DnsSection::Answer, name, kind, class, 0)
                        .unwrap()
                        .set_addr(DnsRrKey::A_ADDR, *ip)
                        .unwrap();
                }
                IpAddr::V6(ip) if index == 1 => {
                    result
                        .rr_add(DnsSection::Answer, name, kind, class, 0)
                        .unwrap()
                        .set_addr6(DnsRrKey::AAAA_ADDR, *ip)
                        .unwrap();
                }
                _ => {}
            }
        }
        socket.send_to(&result.write().unwrap(), peer).unwrap();
    }
}

/// 验收实际 c-ares 版本、失败映射及地址策略。
pub(super) fn verify() {
    assert_eq!(c_ares::version().0, "1.34.9");
    let resolver = socket();
    let mut runtime = runtime();
    runtime.resolver_server = Some(resolver.local_addr().unwrap());
    let client = open(&runtime);
    let url = "http://fixture.xiao.test:1/";
    for (ips, expected) in [
        (
            vec![Ipv4Addr::LOCALHOST.into(), Ipv4Addr::UNSPECIFIED.into()],
            "HTTP_TARGET_DENIED",
        ),
        (
            vec!["::ffff:224.0.0.1".parse::<IpAddr>().unwrap()],
            "HTTP_TARGET_DENIED",
        ),
        (
            (1..=17)
                .map(|n| Ipv4Addr::new(127, 0, 0, n).into())
                .collect(),
            LIMIT,
        ),
        (Vec::new(), "HTTP_DNS_FAILED"),
    ] {
        let dials = count(Event::Dial);
        thread::scope(|scope| {
            let peer = scope.spawn(|| answer(&resolver, "fixture.xiao.test", &ips));
            code(
                runtime.request(client, get(url), NET, run(&mut || Ok(()))),
                expected,
            );
            peer.join().unwrap();
        });
        assert_eq!(count(Event::Dial), dials);
    }
    cancel_and_timeout(&mut runtime, client);
    revalidate_pool(&mut runtime, client);
}

/// 使实际查询挂起，验证不同期限和真实取消。
fn cancel_and_timeout(runtime: &mut HttpRuntime, client: HttpClient) {
    for (name, signal, timeout_ms, expected) in [
        ("cancel.xiao.test", true, 3_000, ROOT_CANCEL),
        ("deadline.xiao.test", false, 150, TIMEOUT),
        ("root.xiao.test", false, 3_000, ROOT_DEADLINE),
        ("dns-stage.xiao.test", false, 4_000, TIMEOUT),
    ] {
        let resolver = socket();
        runtime.resolver_server = Some(resolver.local_addr().unwrap());
        let token = xiao_runtime::RuntimeCancellation::default();
        let before = limits::snapshot();
        let dials = count(Event::Dial);
        let cancelled = count(Event::DnsCancelled);
        let wakes = count(Event::Wake);
        let polls = count(Event::Poll);
        RESOLVER_SOCKET.set(None);
        let signal_at = Arc::new(OnceLock::new());
        let root = (expected == ROOT_DEADLINE).then(|| Instant::now() + Duration::from_millis(150));
        thread::scope(|scope| {
            let ready = scope.spawn(|| {
                let first = query(&resolver);
                let second = query(&resolver);
                assert_eq!(first.0.query_get(0).unwrap().0.trim_end_matches('.'), name);
                assert_eq!(first.1, second.1);
                if signal {
                    thread::sleep(Duration::from_millis(20));
                    signal_at.set(Instant::now()).unwrap();
                    token.cancel();
                }
                first.1
            });
            let mut check = || {
                if token.is_cancelled() {
                    Err(ROOT_CANCEL)
                } else if root.is_some_and(|end| Instant::now() >= end) {
                    Err(ROOT_DEADLINE)
                } else {
                    Ok(())
                }
            };
            let run = Run {
                checkpoint: &mut check,
                deadline: root,
                wake: signal.then_some(&token),
                prepare: None,
                handlers: None,
            };
            let url = format!("http://{name}");
            let start = Instant::now();
            let outcome = runtime.request(
                client,
                Request {
                    timeout_ms,
                    ..get(&url)
                },
                NET,
                run,
            );
            let end = Instant::now();
            code(outcome, expected);
            let address = ready.join().unwrap();
            // 原调用已经结束，尝试向旧地址发送回包只用于验证不存在迟到拨号。
            let _ = resolver.send_to(&[0; 16], address);
            if let Some(signalled) = signal_at.get() {
                let elapsed = end.duration_since(*signalled);
                assert!(elapsed < Duration::from_secs(1));
                println!(
                    "dns-cancel-cleanup-ms={:.3}",
                    elapsed.as_secs_f64() * 1_000.0
                );
            }
            if name == "dns-stage.xiao.test" {
                assert!(end.duration_since(start) >= Duration::from_millis(1_900));
                assert!(end.duration_since(start) < Duration::from_secs(3));
            }
        });
        assert!(count(Event::Poll) > polls);
        if signal {
            // macOS 上 c-ares 可能以 poll/EINTR 结束等待，不经过 Runtime 的
            // wake socketpair；取消清退证据由下方的平台断言覆盖。
            #[cfg(not(target_os = "macos"))]
            assert!(count(Event::Wake) > wakes);
            #[cfg(target_os = "macos")]
            assert!(count(Event::Wake) > wakes || count(Event::Poll) > polls);
        }
        let cancelled = count(Event::DnsCancelled) - cancelled;
        let closed = closed_fd(RESOLVER_SOCKET.get().unwrap());
        #[cfg(not(target_os = "macos"))]
        assert_eq!(cancelled, 1);
        // macOS 的 poll/EINTR 路径不保证回调交付 ECANCELLED；只有实际
        // 经过 poll 且原描述符已关闭，才接受没有该回调的清退证据。
        #[cfg(target_os = "macos")]
        {
            let polls = count(Event::Poll) - polls;
            assert!(
                cancelled == 1 || (cancelled == 0 && polls > 0 && closed),
                "dns-cleanup name={name} DnsCancelled={cancelled} Poll={polls} closed_fd={closed} platform=macos"
            );
            println!(
                "dns-cleanup name={name} DnsCancelled={cancelled} Poll={polls} closed_fd={closed} platform=macos"
            );
        }
        assert!(closed);
        assert_eq!(count(Event::Dial), dials);
        assert_eq!(limits::snapshot(), before);
    }
}

/// 确认原 resolver 描述符已经从宿主移除。
#[cfg(unix)]
fn closed_fd(socket: host::Socket) -> bool {
    // SAFETY: F_GETFD 只查询描述符槽。已关闭的槽返回 EBADF。
    let result = unsafe { libc::fcntl(socket, libc::F_GETFD) };
    result == -1 && io::Error::last_os_error().raw_os_error() == Some(libc::EBADF)
}

/// 确认原 resolver 描述符已经从宿主移除。
#[cfg(windows)]
fn closed_fd(socket: host::Socket) -> bool {
    use windows_sys::Win32::Networking::WinSock::{
        SO_TYPE, SOL_SOCKET, WSAENOTSOCK, WSAGetLastError, getsockopt,
    };
    let mut value = 0;
    let mut len = size_of::<i32>() as i32;
    // SAFETY: 查询有效的输出地址。已关闭的套接字返回 WSAENOTSOCK。
    unsafe {
        getsockopt(
            socket as _,
            SOL_SOCKET,
            SO_TYPE,
            (&raw mut value).cast(),
            &mut len,
        ) == -1
            && WSAGetLastError() == WSAENOTSOCK
    }
}

/// 改变 DNS 快照，核对原连接关闭和新地址拨号。
fn revalidate_pool(runtime: &mut HttpRuntime, client: HttpClient) {
    let v4 = listener();
    let port = v4.local_addr().unwrap().port();
    let v6 = TcpListener::bind((Ipv6Addr::LOCALHOST, port)).unwrap();
    let url = format!("http://Snapshot.Xiao.Test:{port}/");
    let resolver = socket();
    runtime.resolver_server = Some(resolver.local_addr().unwrap());
    let resolves = count(Event::Resolver);
    let dials = count(Event::Dial);
    thread::scope(|scope| {
        let dns = scope.spawn(|| {
            for ip in [
                Ipv4Addr::LOCALHOST.into(),
                Ipv4Addr::LOCALHOST.into(),
                Ipv6Addr::LOCALHOST.into(),
            ] {
                answer(&resolver, "snapshot.xiao.test", &[ip]);
            }
        });
        let first = scope.spawn(|| {
            let mut stream = checked_accept(&v4);
            for _ in 0..2 {
                let head = request_head(&mut stream);
                assert!(
                    std::str::from_utf8(&head)
                        .unwrap()
                        .contains(&format!("Host: snapshot.xiao.test:{port}\r\n"))
                );
                stream.write_all(CLEAN).unwrap();
            }
            peer_closed(&mut stream);
        });
        let second = scope.spawn(|| {
            let mut stream = checked_accept(&v6);
            request_head(&mut stream);
            stream.write_all(CLEAN).unwrap();
            peer_closed(&mut stream);
        });
        for _ in 0..3 {
            let response = runtime
                .request(client, get(&url), NET, run(&mut || Ok(())))
                .unwrap();
            clear(runtime, response);
        }
        runtime
            .client_close(client, NET, run(&mut || Ok(())))
            .unwrap();
        dns.join().unwrap();
        first.join().unwrap();
        second.join().unwrap();
    });
    assert_eq!(count(Event::Resolver) - resolves, 3);
    assert_eq!(count(Event::Dial) - dials, 2);
}
