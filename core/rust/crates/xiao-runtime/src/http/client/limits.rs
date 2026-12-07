//! 进程共享的量额和固定窗口，预约在宿主工作或分配前取得。

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Instant;

use crate::RuntimeResult;
use crate::csprng::Slot;

use super::Error;
use super::protocol::Host;

/// 进程 client 句柄和同期开启交换的上限。
pub(super) const CLIENT_LIMIT: usize = 16;
/// 单 Runtime 请求保留响应的最大数量。
pub(super) const RESPONSE_LIMIT: usize = 8;
/// 进程可归还空闲池的连接数量。
pub(super) const IDLE_LIMIT: usize = 8;
/// 所有 client 按规范主机共享的空闲连接上限。
pub(super) const HOST_IDLE_LIMIT: usize = 2;
/// 进程 socket 预约的总上限，包含 resolver 和唤醒端。
pub(super) const SOCKET_LIMIT: usize = 64;
/// 同一规范主机可占用的连接数。
pub(super) const HOST_CONNECTION_LIMIT: usize = 4;
/// 单连接允许完成的最大交换次数。
pub(super) const EXCHANGES_LIMIT: u8 = 16;
/// 覆盖双向在途缓冲、c-ares 暂存和 TLS 字节桥接并存的预约。
pub(super) const WORK_BYTES: usize = 768 * 1024;
/// 覆盖完整物化正文、头字符串及索引的保守预约。
pub(super) const RESPONSE_BYTES: usize = 288 * 1024;
/// 单 Runtime 请求的 HTTP 私有和暂存总额度。
const REQUEST_BYTES: usize = 16 * 1024 * 1024;
/// 整个进程的 HTTP 私有和暂存总额度。
const PROCESS_BYTES: usize = 128 * 1024 * 1024;
/// 一个固定窗口内可登记的规范主机数量。
const RATE_KEYS: usize = 128;

/// 进程已预约的 client 数。
static CLIENTS: AtomicUsize = AtomicUsize::new(0);
/// 已保留和在建的完整响应数。
static RESPONSES: AtomicUsize = AtomicUsize::new(0);
/// 已入场但尚未结束的 HTTP 客户端交换数。
static ACTIVE: AtomicUsize = AtomicUsize::new(0);
/// 正在解析且尚未完成清退的 channel 数。
static DNS: AtomicUsize = AtomicUsize::new(0);
/// 已创建或已预约即将创建的宿主套接字数。
static SOCKETS: AtomicUsize = AtomicUsize::new(0);
/// 进程已为 HTTP 私有分配预约的字节数。
static MEMORY: AtomicUsize = AtomicUsize::new(0);
/// 规范主机的在建和已建 TCP 连接表。
static CONNECTIONS: Mutex<[Option<HostCount>; SOCKET_LIMIT]> = Mutex::new([None; SOCKET_LIMIT]);

/// 在创建 client 前预约进程槽。
pub(super) fn client_slot() -> RuntimeResult<Slot> {
    Slot::acquire(&CLIENTS, CLIENT_LIMIT).ok_or_else(|| Error::Limit.into())
}

/// 在进入交换前预约进程活跃槽。
pub(super) fn active_slot() -> RuntimeResult<Slot> {
    Slot::acquire(&ACTIVE, CLIENT_LIMIT).ok_or_else(|| Error::Limit.into())
}

/// 在发起传输前预约进程响应槽。
pub(super) fn response_slot() -> RuntimeResult<Slot> {
    Slot::acquire(&RESPONSES, 32).ok_or_else(|| Error::Limit.into())
}

/// 在创建 channel 前预约进程 DNS 槽。
pub(super) fn dns_slot() -> RuntimeResult<Slot> {
    Slot::acquire(&DNS, 4).ok_or_else(|| Error::Limit.into())
}

/// 以一次原子更新检查并扣入指定的额度。
fn reserve(counter: &AtomicUsize, size: usize, limit: usize) -> RuntimeResult<()> {
    counter
        .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
            used.checked_add(size).filter(|&total| total <= limit)
        })
        .map(|_| ())
        .map_err(|_| Error::Limit.into())
}

/// 在对应描述符关闭以后归还套接字配额。
pub(super) struct Sockets(usize);

impl Sockets {
    /// 以一次原子更新检查并扣入指定的额度。
    pub(super) fn reserve(count: usize) -> RuntimeResult<Self> {
        reserve(&SOCKETS, count, SOCKET_LIMIT)?;
        Ok(Self(count))
    }

    /// 读取本守卫的套接字预约数。
    pub(super) fn count(&self) -> usize {
        self.0
    }
}

impl Drop for Sockets {
    /// 在宿主描述符已经关闭后退还进程套接字额度。
    fn drop(&mut self) {
        SOCKETS.fetch_sub(self.0, Ordering::Relaxed);
    }
}

/// HTTP 私有缓冲的请求和进程双重预约。
pub(super) struct Memory {
    request: Arc<AtomicUsize>,
    bytes: usize,
}

impl Memory {
    /// 以一次原子更新检查并扣入指定的额度。
    pub(super) fn reserve(request: &Arc<AtomicUsize>, bytes: usize) -> RuntimeResult<Self> {
        reserve(request, bytes, REQUEST_BYTES)?;
        if let Err(error) = reserve(&MEMORY, bytes, PROCESS_BYTES) {
            request.fetch_sub(bytes, Ordering::Relaxed);
            return Err(error);
        }
        Ok(Self {
            request: Arc::clone(request),
            bytes,
        })
    }
}

impl Drop for Memory {
    /// 归还请求及全进程两个内存账本中的同一预约。
    fn drop(&mut self) {
        MEMORY.fetch_sub(self.bytes, Ordering::Relaxed);
        self.request.fetch_sub(self.bytes, Ordering::Relaxed);
    }
}

/// 将状态计数绑定到无端口的规范主机。
#[derive(Clone, Copy)]
struct HostCount {
    host: Host,
    count: usize,
}

/// 连接在拨号前取得并在 socket 销毁后释放的主机槽。
pub(super) struct ConnectionSlot(usize);

impl ConnectionSlot {
    /// 规范主机共享额度跨 client、端口和 scheme。
    pub(super) fn reserve(host: Host) -> RuntimeResult<Self> {
        let mut slots = CONNECTIONS.lock().expect("HTTP 连接额度表");
        if let Some((index, count)) = slots.iter_mut().enumerate().find_map(|(i, item)| {
            item.as_mut()
                .filter(|item| item.host == host)
                .map(|item| (i, item))
        }) {
            if count.count == HOST_CONNECTION_LIMIT {
                return Err(Error::Limit.into());
            }
            count.count += 1;
            return Ok(Self(index));
        }
        let index = slots.iter().position(Option::is_none).ok_or(Error::Limit)?;
        slots[index] = Some(HostCount { host, count: 1 });
        Ok(Self(index))
    }
}

impl Drop for ConnectionSlot {
    /// 归还主机连接数，并回收无连接的主机表项。
    fn drop(&mut self) {
        let mut slots = CONNECTIONS.lock().expect("HTTP 连接额度表");
        let count = slots[self.0].as_mut().expect("持有的连接预约");
        count.count -= 1;
        if count.count == 0 {
            slots[self.0] = None;
        }
    }
}

/// 固定进程单调窗口的计数快照。
struct Window {
    second: u64,
    total: usize,
    keys: [Option<HostCount>; RATE_KEYS],
}

/// 首次初始化 HTTP 请求资源时记录进程共享单调原点。
static ORIGIN: OnceLock<Instant> = OnceLock::new();
/// 明文和 TLS 共同使用的进程客户端速率窗口。
static RATE: Mutex<Window> = Mutex::new(Window {
    second: 0,
    total: 0,
    keys: [None; RATE_KEYS],
});

/// 在创建首个 HTTP 请求所有者时记录固定窗口原点。
pub(super) fn initialize_clock() {
    ORIGIN.get_or_init(Instant::now);
}

/// 为规范主机在当前固定窗口记入一次入场。
pub(super) fn admit(host: Host) -> RuntimeResult<()> {
    let seconds = ORIGIN.get_or_init(Instant::now).elapsed().as_secs();
    RATE.lock().expect("HTTP 速率表").admit(host, seconds)
}

impl Window {
    /// 为规范主机在当前固定窗口记入一次入场。
    fn admit(&mut self, host: Host, seconds: u64) -> RuntimeResult<()> {
        let window = self;
        // 获取锁的先后次序可与采样顺序不同，不回拨固定窗口。
        if seconds > window.second {
            window.second = seconds;
            window.total = 0;
            window.keys.fill(None);
        }
        if window.total == 128 {
            return Err(Error::Rate.into());
        }
        let index = window
            .keys
            .iter()
            .position(|item| item.is_some_and(|item| item.host == host))
            .or_else(|| window.keys.iter().position(Option::is_none))
            .ok_or(Error::Rate)?;
        let count = window.keys[index].get_or_insert(HostCount { host, count: 0 });
        if count.count == 32 {
            return Err(Error::Rate.into());
        }
        count.count += 1;
        window.total += 1;
        Ok(())
    }
}

/// 检验同主机上限、全局上限和固定窗口切换。
#[cfg(test)]
pub(super) fn verify_rate() {
    let mut window = Window {
        second: 0,
        total: 0,
        keys: [None; RATE_KEYS],
    };
    let host = Host::new("fixed-window.test");
    for _ in 0..32 {
        window.admit(host, 0).unwrap();
    }
    assert_eq!(
        window.admit(host, 0).unwrap_err().code(),
        "HTTP_RATE_LIMITED"
    );
    window.admit(host, 1).unwrap();
    for index in 1..128 {
        window
            .admit(Host::new(&format!("host-{index}.test")), 1)
            .unwrap();
    }
    assert_eq!(
        window
            .admit(Host::new("overflow.test"), 1)
            .unwrap_err()
            .code(),
        "HTTP_RATE_LIMITED"
    );
    assert_eq!(
        window.admit(host, 0).unwrap_err().code(),
        "HTTP_RATE_LIMITED"
    );
    window.admit(host, 2).unwrap();
}

/// 供回环测试核对进程槽和内存归零。
#[cfg(test)]
pub(super) fn snapshot() -> [usize; 6] {
    [&CLIENTS, &RESPONSES, &ACTIVE, &DNS, &SOCKETS, &MEMORY]
        .map(|value| value.load(Ordering::Relaxed))
}
