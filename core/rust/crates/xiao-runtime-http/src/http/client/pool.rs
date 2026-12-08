//! 请求与 client 独占的空闲连接，进程共享空闲计数与过期回收。

use std::net::{IpAddr, SocketAddr};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use super::HttpDrain;
use super::limits::{ConnectionSlot, EXCHANGES_LIMIT, HOST_IDLE_LIMIT, IDLE_LIMIT, Sockets};
use super::protocol::Origin;
use super::transport::Flow;

/// 连接自归还起可再次借出的最长空闲时间。
const IDLE_TIME: Duration = Duration::from_secs(5);
/// 未被 TLS 或根预算收紧的 TCP 总寿命。
pub(super) const CONNECTION_LIFE: Duration = Duration::from_secs(30);

/// 按同一请求中的 client 代际区分池条目。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct ClientId {
    pub(super) request: u64,
    pub(super) generation: u64,
}

/// 唯一持有已核准 peer、传输和连接配额。
pub(super) struct Connection {
    pub(super) flow: Flow,
    pub(super) peer: SocketAddr,
    pub(super) until: Instant,
    pub(super) exchanges: u8,
    pub(super) _socket: Sockets,
    pub(super) _host: ConnectionSlot,
}

/// 池的条目将连接绑定到运行请求、client 和 origin。
struct Idle {
    owner: ClientId,
    origin: Origin,
    drain: Arc<HttpDrain>,
    expires: Instant,
    connection: Connection,
}

/// 固定大小的进程级空闲存储，各条目仍由同代 client 使用。
static POOL: Mutex<[Option<Idle>; IDLE_LIMIT]> = Mutex::new([const { None }; IDLE_LIMIT]);

/// 惰性处理所有已过期连接。预约释放和实际 socket drop 同步。
pub(super) fn reap() {
    let now = Instant::now();
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    for slot in pool.iter_mut() {
        if slot
            .as_ref()
            .is_some_and(|idle| now >= idle.expires || idle.drain.started())
        {
            *slot = None;
        }
    }
}

/// 只借出与此次 DNS 快照同源同址的既有连接。
pub(super) fn checkout(owner: ClientId, origin: Origin, approved: &[IpAddr]) -> Option<Connection> {
    let now = Instant::now();
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    let mut selected = None;
    for slot in pool.iter_mut() {
        let Some(idle) = slot else { continue };
        if now >= idle.expires || idle.drain.started() {
            *slot = None;
        } else if idle.owner == owner && idle.origin == origin {
            if !approved.contains(&idle.connection.peer.ip()) {
                *slot = None;
            } else if selected.is_none() {
                selected = slot.take().map(|idle| idle.connection);
            }
        }
    }
    selected
}

/// 仅在寿命及主机和进程空闲额度内归还连接。
pub(super) fn checkin(
    owner: ClientId,
    origin: Origin,
    connection: Connection,
    drain: &Arc<HttpDrain>,
) {
    if connection.exchanges >= EXCHANGES_LIMIT {
        return;
    }
    reap();
    let expires = connection.until.min(Instant::now() + IDLE_TIME);
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    if drain.started() || Instant::now() >= expires {
        return;
    }
    if pool
        .iter()
        .flatten()
        .filter(|idle| idle.origin.host == origin.host)
        .count()
        >= HOST_IDLE_LIMIT
    {
        return;
    }
    if let Some(slot) = pool.iter_mut().find(|slot| slot.is_none()) {
        *slot = Some(Idle {
            owner,
            origin,
            drain: Arc::clone(drain),
            expires,
            connection,
        });
    }
}

/// 有序停机信号停止借出并立即收回关联运行的既有空闲连接。
pub(super) fn discard_draining(drain: &HttpDrain) {
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    for slot in pool.iter_mut() {
        if slot
            .as_ref()
            .is_some_and(|idle| std::ptr::eq(Arc::as_ptr(&idle.drain), drain))
        {
            *slot = None;
        }
    }
}

/// 收回指定 client 与 origin 的空闲条目。
pub(super) fn discard_origin(owner: ClientId, origin: Origin) {
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    for slot in pool.iter_mut() {
        if slot
            .as_ref()
            .is_some_and(|idle| idle.owner == owner && idle.origin == origin)
        {
            *slot = None;
        }
    }
}

/// 将同代 client 的空闲连接移交显式关闭。
pub(super) fn take_client(owner: ClientId) -> [Option<Connection>; IDLE_LIMIT] {
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    std::array::from_fn(|index| {
        let slot = &mut pool[index];
        if slot.as_ref().is_some_and(|idle| idle.owner == owner) {
            slot.take().map(|idle| idle.connection)
        } else {
            None
        }
    })
}

/// Runtime 请求退出时强制回收它的空闲连接。
pub(super) fn discard_request(request: u64) {
    let mut pool = POOL.lock().expect("HTTP 空闲池");
    for slot in pool.iter_mut() {
        if slot
            .as_ref()
            .is_some_and(|idle| idle.owner.request == request)
        {
            *slot = None;
        }
    }
}

/// 为回环断言计数当前请求的空闲连接。
#[cfg(test)]
pub(super) fn count(request: u64) -> usize {
    POOL.lock()
        .unwrap()
        .iter()
        .flatten()
        .filter(|idle| idle.owner.request == request)
        .count()
}
