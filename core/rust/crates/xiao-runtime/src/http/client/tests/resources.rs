//! 资源边界、连接寿命与按需清退的集成检查。

use crate::http::protocol::{BODY, Host};

use super::*;

/// 运行边界额度、重用上限和空闲关闭验收。
pub(super) fn verify() {
    limits::verify_rate();
    reservation_limits();
    max_body();
    exchange_life();
    idle_drain();
}

/// 核对主机、DNS 和 socket 预约满载后的拒绝。
fn reservation_limits() {
    let host = Host::new("limits.xiao.test");
    let host_slots: Vec<_> = (0..limits::HOST_CONNECTION_LIMIT)
        .map(|_| ConnectionSlot::reserve(host).unwrap())
        .collect();
    code::<()>(
        ConnectionSlot::reserve(host)
            .map(|_| ())
            .map_err(Into::into),
        LIMIT,
    );
    let dns_slots: Vec<_> = (0..4).map(|_| limits::dns_slot().unwrap()).collect();
    code::<()>(limits::dns_slot().map(|_| ()).map_err(Into::into), LIMIT);
    let socket_slots = Sockets::reserve(limits::SOCKET_LIMIT).unwrap();
    code::<()>(Sockets::reserve(1).map(|_| ()).map_err(Into::into), LIMIT);
    drop((host_slots, dns_slots, socket_slots));
}

/// 实际传输并发布双向正文上限。
fn max_body() {
    let runtime = runtime();
    let client = open(&runtime);
    with_peer(
        |mut stream| {
            let head = request_head(&mut stream);
            assert!(
                std::str::from_utf8(&head)
                    .unwrap()
                    .contains("Content-Length: 262144\r\n")
            );
            let mut body = vec![0; BODY];
            stream.read_exact(&mut body).unwrap();
            assert!(body.iter().all(|&byte| byte == 99));
            stream
                .write_all(
                    b"HTTP/1.1 200 OK\r\nContent-Length: 262144\r\nConnection: close\r\n\r\n",
                )
                .unwrap();
            stream.write_all(&body).unwrap();
            peer_closed(&mut stream);
        },
        |url| {
            let body = vec![99; BODY];
            let response = runtime
                .request(
                    client,
                    Request {
                        method: "PUT",
                        body: crate::http::BodyInput::Bytes(&body),
                        ..get(url)
                    },
                    NET,
                    run(&mut || Ok(())),
                )
                .unwrap();
            assert_eq!(
                runtime
                    .response_body(response, run(&mut || Ok(())))
                    .unwrap(),
                body
            );
            clear(&runtime, response);
        },
    );
}

/// 复用连接至第十六次交换后换新。
fn exchange_life() {
    let runtime = runtime();
    let client = open(&runtime);
    let endpoint = listener();
    let url = format!("http://{}", endpoint.local_addr().unwrap());
    let dials = count(Event::Dial);
    thread::scope(|scope| {
        let peer = scope.spawn(|| {
            let mut stream = checked_accept(&endpoint);
            for _ in 0..limits::EXCHANGES_LIMIT {
                request_head(&mut stream);
                stream.write_all(CLEAN).unwrap();
            }
            peer_closed(&mut stream);
            let mut stream = checked_accept(&endpoint);
            request_head(&mut stream);
            stream
                .write_all(b"HTTP/1.1 205 Reset Content\r\nContent-Length: 0\r\n\r\n")
                .unwrap();
            peer_closed(&mut stream);
        });
        for index in 0..=limits::EXCHANGES_LIMIT {
            let response = runtime
                .request(client, get(&url), NET, run(&mut || Ok(())))
                .unwrap();
            let status = if index == limits::EXCHANGES_LIMIT {
                205
            } else {
                200
            };
            assert_eq!(
                runtime
                    .response_status(response, run(&mut || Ok(())))
                    .unwrap(),
                status
            );
            clear(&runtime, response);
        }
        runtime
            .client_close(client, NET, run(&mut || Ok(())))
            .unwrap();
        peer.join().unwrap();
    });
    assert_eq!(count(Event::Dial) - dials, 2);
}

/// 检查每主机空闲上限及跨线程停机信号。
fn idle_drain() {
    let runtime = runtime();
    let clients = [open(&runtime), open(&runtime), open(&runtime)];
    let client_count = clients.len();
    let endpoint = listener();
    let url = format!("http://{}", endpoint.local_addr().unwrap());
    thread::scope(|scope| {
        let peer = scope.spawn(|| {
            let mut sockets = Vec::new();
            for index in 0..client_count {
                let mut stream = checked_accept(&endpoint);
                request_head(&mut stream);
                stream.write_all(CLEAN).unwrap();
                if index == 2 {
                    peer_closed(&mut stream);
                } else {
                    sockets.push(stream);
                }
            }
            for mut stream in sockets {
                peer_closed(&mut stream);
            }
        });
        for client in clients {
            let response = runtime
                .request(client, get(&url), NET, run(&mut || Ok(())))
                .unwrap();
            clear(&runtime, response);
        }
        assert_eq!(pool::count(runtime.owner.request), 2);
        let drain = Arc::clone(&runtime.drain);
        thread::spawn(move || drain.start()).join().unwrap();
        assert_eq!(pool::count(runtime.owner.request), 0);
        code(
            runtime.request(clients[0], get(&url), NET, run(&mut || Ok(()))),
            "HTTP_STATE",
        );
        peer.join().unwrap();
    });
}
