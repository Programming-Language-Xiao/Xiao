//! 监听器、接入槽及宿主停机共享的套接字所有权。

use std::io;
use std::net::{IpAddr, TcpListener, TcpStream};
use std::sync::atomic::AtomicUsize;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock, Weak};
use std::time::{Duration, Instant};

use xiao_runtime::component_support::host::CancelHookRegistration;
use xiao_runtime::component_support::host::Slot;
use xiao_runtime::{RuntimeCancellation, RuntimeError, RuntimeResult};

use super::super::Error;
use super::super::budget::CHECK_INTERVAL;
use super::super::host::{self, Interest, Wait};
use super::super::limits::{
    self, ConnectionSlot, LISTENER_CONNECTION_LIMIT, LISTENER_LIMIT, Memory, Sockets,
};
use super::receive::{Complete, Pending};

/// 一个接入槽的最大私有缓冲预约，含头索引、解析暂存和物化值。
const RECEIVE_BYTES: usize = 384 * 1024;

/// 监听描述符和对应的两类额度。
pub(super) struct Listener {
    pub(super) socket: TcpListener,
    pub(super) _socket: Sockets,
    pub(super) _slot: Slot,
}

/// 套接字关闭后才归还进程和 peer 额度。
struct Connection {
    socket: TcpStream,
    pending: Option<Pending>,
    _socket: Sockets,
    _slot: Slot,
    _peer: ConnectionSlot<IpAddr>,
}

/// 保持已交付请求的取消通知，直到消费或清退。
type CancelHook = (Option<CancelHookRegistration>, Arc<dyn Fn() + Send + Sync>);

/// 唯一已交付请求。写入开始时标记为 in-flight，直至连接销毁。
struct Active {
    generation: u64,
    index: usize,
    reading: Arc<Complete>,
    writing: bool,
    _cancel: Option<CancelHook>,
}

/// 一次轮询的接入与读取就绪结果。
pub(super) struct Ready {
    pub(super) accept: bool,
    pub(super) read: [bool; LISTENER_CONNECTION_LIMIT],
}

/// 单步读取后脱离锁推进解析和检查点。
pub(super) struct Read {
    pub(super) pending: Pending,
    pub(super) count: usize,
    pub(super) at: Instant,
}

/// 宿主可以同步关闭套接字，只有所属运行线程推进请求。
pub(super) struct Shared {
    state: Mutex<State>,
    _memory: Memory,
}

/// 空监听器与剩余活动槽分别表示 draining 和 closed。
struct State {
    listener: Option<Listener>,
    connections: [Option<Connection>; LISTENER_CONNECTION_LIMIT],
    active: Option<Active>,
    expired: Option<u64>,
    pulling: bool,
}

impl Shared {
    /// 监听前预约固定接入表及共享登记所需的内存。
    pub(super) fn reserve(allocated: &Arc<AtomicUsize>) -> RuntimeResult<Memory> {
        Memory::reserve(allocated, size_of::<Self>() + 2 * size_of::<usize>())
    }

    /// 在已预约内存中建立监听器及固定接入槽。
    pub(super) fn new(listener: Listener, memory: Memory) -> Arc<Self> {
        Arc::new(Self {
            state: Mutex::new(State {
                listener: Some(listener),
                connections: [const { None }; LISTENER_CONNECTION_LIMIT],
                active: None,
                expired: None,
                pulling: false,
            }),
            _memory: memory,
        })
    }

    /// 临界区只执行有界宿主步骤和状态变换。
    fn lock(&self) -> MutexGuard<'_, State> {
        self.state.lock().expect("HTTP 服务端状态")
    }

    /// 查询监听描述符是否可用于接入。
    pub(super) fn open(&self) -> bool {
        self.lock().listener.is_some()
    }

    /// 阻止同一监听器重入拉取或同时交付两次。
    pub(super) fn enter(&self) -> RuntimeResult<Pull<'_>> {
        let mut state = self.lock();
        if state.listener.is_none() || state.pulling || state.active.is_some() {
            return Err(Error::State.into());
        }
        state.pulling = true;
        Ok(Pull(self))
    }

    /// 直接关闭监听器以及未交付的连接，保留唯一运行中的交换。
    fn stop(&self) {
        let mut state = self.lock();
        state.listener = None;
        let active = state.active.as_ref().map(|request| request.index);
        for (index, connection) in state.connections.iter_mut().enumerate() {
            if active != Some(index) {
                *connection = None;
            }
        }
    }

    /// 立即关闭全部连接并销毁暂存及回复权。
    pub(super) fn cancel(&self) {
        self.lock().cancel();
    }

    /// 清退仍有部分读入的过期连接。
    pub(super) fn expire_pending(&self) -> bool {
        let now = Instant::now();
        let mut state = self.lock();
        let mut expired = false;
        for connection in &mut state.connections {
            if connection
                .as_ref()
                .and_then(|entry| entry.pending.as_ref())
                .is_some_and(|pending| now >= pending.deadline())
            {
                *connection = None;
                expired = true;
            }
        }
        expired
    }

    /// 在原交换或停机截止时关闭活动套接字，并返回尚有余量的期限。
    pub(super) fn expire_active(&self, drain: Option<Instant>) -> Option<Instant> {
        self.lock().check_active(drain).ok().flatten()
    }

    /// 清退过期交换并向 VM 检查点报告是否超时。
    pub(super) fn check_active(&self, drain: Option<Instant>) -> RuntimeResult<()> {
        self.lock().check_active(drain).map(|_| ())
    }

    /// 短轮询固定集合，临界区内持有对应描述符。
    pub(super) fn ready(&self, wait: &Wait, timeout: Duration) -> RuntimeResult<Ready> {
        let state = self.lock();
        let listener = state.listener.as_ref().ok_or(Error::State)?;
        let mut interests = [Interest::EMPTY; LISTENER_CONNECTION_LIMIT + 1];
        let mut indices = [None; LISTENER_CONNECTION_LIMIT];
        let mut count = 0;
        for (index, connection) in state.connections.iter().enumerate() {
            if let Some(connection) = connection {
                interests[count] = Interest::stream(&connection.socket, false);
                indices[count] = Some(index);
                count += 1;
            }
        }
        let accept = count < LISTENER_CONNECTION_LIMIT;
        if accept {
            interests[count] = Interest::listener(&listener.socket);
        }
        wait.poll_once(&mut interests[..count + usize::from(accept)], timeout)?;
        let mut read = [false; LISTENER_CONNECTION_LIMIT];
        for (entry, index) in interests[..count].iter().zip(indices.into_iter().flatten()) {
            read[index] = entry.readiness().0;
        }
        Ok(Ready {
            accept: accept && interests[count].readiness().0,
            read,
        })
    }

    /// 在接入前获得 socket、并发和内存额度，在得到 peer 后核对独立上限。
    pub(super) fn accept(
        &self,
        allocated: &Arc<AtomicUsize>,
        until: Instant,
        drain: &OnceLock<Instant>,
    ) -> RuntimeResult<()> {
        let mut state = self.lock();
        admission(until, drain)?;
        let listener = state.listener.as_ref().ok_or(Error::State)?;
        let index = state
            .connections
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Limit)?;
        let slot = limits::server_connection_slot()?;
        let socket = Sockets::reserve(1)?;
        let memory = Memory::reserve(allocated, RECEIVE_BYTES)?;
        let Some((stream, peer)) = limits::accept_connection(|| host::accept(&listener.socket))?
        else {
            return Ok(());
        };
        let at = Instant::now();
        let peer = ConnectionSlot::peer(peer.ip())?;
        let connection = Connection {
            socket: stream,
            pending: Some(Pending::new(at, until, memory)),
            _socket: socket,
            _slot: slot,
            _peer: peer,
        };
        host::configure_accepted(&connection.socket).map_err(|_| Error::Io)?;
        #[cfg(test)]
        super::tests::record_buffers(
            host::buffer_bytes(&connection.socket).expect("读取服务端缓冲"),
            "accepted",
        );
        state.connections[index] = Some(connection);
        Ok(())
    }

    /// 收取已就绪连接的一段原始字节，EOF 在完整发布前视为截断。
    pub(super) fn read(
        &self,
        index: usize,
        output: &mut [u8],
        until: Instant,
        drain: &OnceLock<Instant>,
    ) -> RuntimeResult<Option<Read>> {
        let mut state = self.lock();
        let connection = state.connections[index].as_mut().ok_or(Error::State)?;
        let local = connection
            .pending
            .as_ref()
            .ok_or(Error::Internal)?
            .deadline();
        admission(until.min(local), drain)?;
        match host::read_once(&connection.socket, output) {
            Ok(0) => Err(Error::Protocol.into()),
            Ok(count) => Ok(Some(Read {
                count,
                at: Instant::now(),
                pending: connection.pending.take().ok_or(Error::Internal)?,
            })),
            Err(error) if would_retry(&error) => Ok(None),
            Err(_) => Err(Error::Io.into()),
        }
    }

    /// 解析后只在监听器仍可接入时存回部分请求。
    pub(super) fn keep(
        &self,
        index: usize,
        pending: Pending,
        drain: &OnceLock<Instant>,
    ) -> RuntimeResult<()> {
        let mut state = self.lock();
        admission(pending.deadline(), drain)?;
        state.connections[index]
            .as_mut()
            .ok_or(Error::State)?
            .pending = Some(pending);
        Ok(())
    }

    /// 整次解析结束后原子转移到唯一回复槽。
    pub(super) fn publish(
        self: &Arc<Self>,
        index: usize,
        generation: u64,
        complete: Complete,
        drain: &OnceLock<Instant>,
        cancel: Option<&RuntimeCancellation>,
    ) -> RuntimeResult<()> {
        let cancellation = cancel.map(|token| {
            let server = Arc::downgrade(self);
            let hook: Arc<dyn Fn() + Send + Sync> = Arc::new(move || {
                if let Some(server) = server.upgrade() {
                    let mut state = server.lock();
                    if state
                        .active
                        .as_ref()
                        .is_some_and(|active| active.generation == generation)
                    {
                        state.cancel();
                    }
                }
            });
            (token.register_cancel_hook(&hook), hook)
        });
        let mut state = self.lock();
        admission(complete.until, drain)?;
        if state.active.is_some()
            || state.connections[index].is_none()
            || cancel.is_some_and(RuntimeCancellation::is_cancelled)
        {
            return Err(Error::State.into());
        }
        state.expired = None;
        state.active = Some(Active {
            generation,
            index,
            reading: Arc::new(complete),
            writing: false,
            _cancel: cancellation,
        });
        Ok(())
    }

    /// 错误交换和已发布请求使用同一连接销毁入口。
    pub(super) fn remove(&self, index: usize) {
        let mut state = self.lock();
        if state
            .active
            .as_ref()
            .is_some_and(|active| active.index == index)
        {
            state.active = None;
        }
        state.connections[index] = None;
    }

    /// 在锁外保留物化值的短期借用，供访问器通过检查点复制。
    pub(super) fn request(&self, generation: u64) -> RuntimeResult<Arc<Complete>> {
        let state = self.lock();
        let active = state.request(generation)?;
        if active.writing {
            return Err(Error::State.into());
        }
        Ok(Arc::clone(&active.reading))
    }

    /// 恢复期间核对活跃代次。
    pub(super) fn live(&self, generation: u64) -> bool {
        self.lock()
            .active
            .as_ref()
            .is_some_and(|active| active.generation == generation)
    }

    /// 同所属上下文重复清理只会清除同一请求代次。
    pub(super) fn discard(&self, generation: u64) {
        let mut state = self.lock();
        if let Some(active) = &state.active
            && active.generation == generation
        {
            let index = active.index;
            state.connections[index] = None;
            state.active = None;
        }
        if state.expired == Some(generation) {
            state.expired = None;
        }
    }

    /// 预检成功后领取一次性写入权。
    pub(super) fn begin_write(
        &self,
        generation: u64,
        until: Instant,
    ) -> RuntimeResult<Writing<'_>> {
        let mut state = self.lock();
        let active = state.request(generation)?;
        if active.writing {
            return Err(Error::State.into());
        }
        check_time(until)?;
        let index = active.index;
        state.active.as_mut().ok_or(Error::Internal)?.writing = true;
        Ok(Writing {
            server: self,
            index,
            generation,
        })
    }
}

impl State {
    /// 读取原期限，并在超时时一次性撤销回复权。
    fn check_active(&mut self, drain: Option<Instant>) -> RuntimeResult<Option<Instant>> {
        let Some(active) = self.active.as_ref() else {
            return Ok(None);
        };
        let until = active.reading.until;
        let end = drain.map_or(until, |drain| drain.min(until));
        if Instant::now() < end {
            return Ok(Some(end));
        }
        self.expired = Some(active.generation);
        self.connections[active.index] = None;
        self.active = None;
        Err(Error::Timeout.into())
    }

    /// 即时关闭监听和所有连接，再撤销已交付的回复权。
    fn cancel(&mut self) {
        self.listener = None;
        self.connections.fill_with(|| None);
        self.active = None;
    }

    /// 区分已经按期限清退和消费过的代次。
    fn request(&self, generation: u64) -> RuntimeResult<&Active> {
        if self.expired == Some(generation) {
            return Err(Error::Timeout.into());
        }
        self.active
            .as_ref()
            .filter(|active| active.generation == generation)
            .ok_or_else(RuntimeError::resource_closed)
    }
}

/// 在套接字效果前执行已捕获的本地绝对期限。
fn check_time(until: Instant) -> RuntimeResult<()> {
    if Instant::now() >= until {
        return Err(Error::Timeout.into());
    }
    Ok(())
}

/// 接入和读入在 drain 开始后立刻停止。
fn admission(until: Instant, drain: &OnceLock<Instant>) -> RuntimeResult<()> {
    check_time(until)?;
    if drain.get().is_some() {
        return Err(Error::State.into());
    }
    Ok(())
}

/// 非阻塞步骤可以在重新等待就绪后重试。
fn would_retry(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::WouldBlock | io::ErrorKind::Interrupted
    )
}

/// 保持拉取状态直到调用线程离开入口。
pub(super) struct Pull<'a>(&'a Shared);

impl Drop for Pull<'_> {
    /// 离开拉取入口后允许下一次调用。
    fn drop(&mut self) {
        self.0.lock().pulling = false;
    }
}

/// 开始写入后，退出路径统一消费请求并关闭连接。
pub(super) struct Writing<'a> {
    server: &'a Shared,
    index: usize,
    generation: u64,
}

impl Writing<'_> {
    /// 在同一固定期限内写一个片段，未就绪时等待可写。
    pub(super) fn step(
        &self,
        bytes: &[u8],
        wait: &Wait,
        sleep: Duration,
        until: Instant,
        drain: &OnceLock<Instant>,
    ) -> RuntimeResult<usize> {
        let state = self.server.lock();
        check_time(drain.get().map_or(until, |end| until.min(*end)))?;
        state.request(self.generation)?;
        let connection = state.connections[self.index]
            .as_ref()
            .ok_or(Error::Internal)?;
        match host::write_once(&connection.socket, bytes) {
            Ok(0) => Err(Error::Io.into()),
            Ok(count) => Ok(count),
            Err(error) if would_retry(&error) => {
                let mut interests = [Interest::stream(&connection.socket, true)];
                wait.poll_once(&mut interests, sleep)?;
                Ok(0)
            }
            Err(_) => Err(Error::Io.into()),
        }
    }
}

impl Drop for Writing<'_> {
    /// 归还写入结束或失败的请求槽。
    fn drop(&mut self) {
        self.server.discard(self.generation);
    }
}

/// 受控宿主持有的有界监听器登记，保持弱引用以便请求退出清理。
#[derive(Default)]
pub(in crate::http) struct DrainServers(Mutex<[Option<Weak<Shared>>; LISTENER_LIMIT]>);

impl DrainServers {
    /// 与停机开始互斥登记，确保监听器一定进入清退范围。
    pub(super) fn register(
        &self,
        server: &Arc<Shared>,
        drain: &OnceLock<Instant>,
    ) -> RuntimeResult<()> {
        let mut network = self.0.lock().expect("HTTP 停机登记");
        if drain.get().is_some() {
            return Err(Error::State.into());
        }
        let slot = network
            .iter_mut()
            .find(|slot| slot.as_ref().is_none_or(|weak| weak.strong_count() == 0))
            .ok_or(Error::Limit)?;
        *slot = Some(Arc::downgrade(server));
        Ok(())
    }

    /// 取得当下仍存活的监听器，调用方无需持有登记锁。
    fn servers(&self) -> [Option<Arc<Shared>>; LISTENER_LIMIT] {
        self.0
            .lock()
            .expect("HTTP 停机登记")
            .each_ref()
            .map(|slot| slot.as_ref().and_then(Weak::upgrade))
    }

    /// 停止全部接入并收回未开始请求。
    pub(in crate::http) fn stop(&self) {
        for server in self.servers().into_iter().flatten() {
            server.stop();
        }
    }

    /// 由宿主调用线程等待余量并关闭逾期连接。
    pub(in crate::http) fn finish(&self, end: Instant) {
        let servers = self.servers();
        while let Some(until) = servers
            .iter()
            .flatten()
            .filter_map(|server| server.expire_active(Some(end)))
            .min()
        {
            std::thread::sleep(
                until
                    .saturating_duration_since(Instant::now())
                    .min(CHECK_INTERVAL),
            );
        }
    }
}
