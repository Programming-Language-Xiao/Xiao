//! Runtime 请求所有权、入场、同步交换与提交。

/// 调用线程的 DNS 查询和地址快照。
mod dns;
/// 按请求归属维护的空闲连接。
mod pool;
/// 明文和 B7 TLS 传输适配。
mod transport;
/// 独占连接的 RFC 6455 客户端，绝不进入 HTTP 空闲池。
mod websocket;

/// 隔离回环验收。
#[cfg(test)]
pub(super) mod tests;

use std::cell::{Cell, RefCell};
use std::fmt;
use std::marker::PhantomData;
use std::net::SocketAddr;
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, OnceLock};
use std::thread::{self, ThreadId};
use std::time::{Duration, Instant};

use xiao_intrinsics::HttpOperation;
use xiao_runtime::component_support::host::Slot;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime::time::TimeContext;
use xiao_runtime::{RuntimeError, RuntimeResult, RuntimeValue};

use self::pool::{CONNECTION_LIFE, ClientId, Connection};
use self::transport::Flow;
use super::budget::{Budget, DRAIN};
use super::framing::{Frame, Message};
use super::host::{self, Wait};
use super::limits::{
    self, CLIENT_LIMIT, ConnectionSlot, IDLE_LIMIT, Memory, RESPONSE_BYTES, RESPONSE_LIMIT,
    Sockets, WORK_BYTES, active_slot, client_slot, response_slot,
};
use super::protocol::{self, Scheme, SendHead, Target};
use super::server::{DrainServers, Servers};
use super::{Error, Request, Run, allocate, allocation_error, capability, checkpoint, output};

/// 全部数值 TCP 尝试共享的连接阶段预算。
const CONNECT_TIME: Duration = Duration::from_secs(3);
/// TLS 握手阶段的最长预算。
const TLS_TIME: Duration = Duration::from_secs(5);
/// 请求首尾写入的最长阶段预算。
const WRITE_TIME: Duration = Duration::from_secs(5);
/// 响应起始行及头块的最长阶段预算。
const RESPONSE_HEAD_TIME: Duration = Duration::from_secs(3);

/// 分配进程内互不重叠的请求身份。
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

/// 绑定进程、线程和运行请求的所有权。
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Owner {
    process: u32,
    thread: ThreadId,
    request: u64,
}

/// 带代际的线程局部槽身份。
#[derive(Clone, Copy)]
pub(super) struct Identity {
    pub(super) owner: Owner,
    pub(super) index: usize,
    pub(super) generation: u64,
    _thread_local: PhantomData<Rc<()>>,
}

/// 只在所属 Runtime 请求内使用的 client 令牌。
#[derive(Clone, Copy)]
pub(crate) struct HttpClient(Identity);

impl fmt::Debug for HttpClient {
    /// 只公开固定句柄类型文字。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("HttpClient")
    }
}

/// 完整物化响应的线程局部令牌，数据由所属 Runtime 独占。
#[derive(Clone, Copy)]
pub(crate) struct HttpResponse(Identity);

impl fmt::Debug for HttpResponse {
    /// 只公开固定句柄类型文字。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("HttpResponse")
    }
}

/// 受控宿主可在任何线程开始有序停机，已有请求至多用完两秒。
#[derive(Default)]
pub(crate) struct HttpDrain {
    pub(super) deadline: OnceLock<Instant>,
    pub(super) servers: DrainServers,
}

impl HttpDrain {
    /// 停止入场并立即回收关联的空闲资源。
    #[allow(dead_code, reason = "受控宿主的有序排空在承载批次接入")]
    pub(crate) fn start(&self) {
        self.deadline.get_or_init(|| Instant::now() + DRAIN);
        pool::discard_draining(self);
        self.servers.stop();
    }

    /// 受控宿主线程完成有序停机并关闭仍占用的服务端套接字。
    #[allow(dead_code, reason = "受控宿主的有序排空在承载批次接入")]
    pub(crate) fn finish(&self) {
        self.start();
        self.servers
            .finish(*self.deadline.get().expect("已开始排空"));
    }

    /// 查询请求是否已开始有序停机。
    pub(super) fn started(&self) -> bool {
        self.deadline.get().is_some()
    }
}

/// 单一代际的活跃交换和进程槽。
struct Client {
    generation: u64,
    active: bool,
    websocket: Option<websocket::Socket>,
    _slot: Slot,
}

/// 保留完整响应及其预算至退出或显式关闭。
struct Response {
    generation: u64,
    message: Message,
    _memory: Memory,
    _slot: Slot,
}

/// 单次 Runtime 请求的 HTTP 所有权和物化额度。
pub(crate) struct HttpRuntime {
    pub(super) owner: Owner,
    clock: Arc<TimeContext>,
    pub(super) drain: Arc<HttpDrain>,
    pub(super) allocated: Arc<AtomicUsize>,
    pub(super) servers: Servers,
    next_generation: Cell<u64>,
    clients: RefCell<[Option<Client>; CLIENT_LIMIT]>,
    responses: RefCell<[Option<Response>; RESPONSE_LIMIT]>,
    pending_responses: Cell<usize>,
    #[cfg(test)]
    resolver_server: Option<SocketAddr>,
    #[cfg(any(test, feature = "b8-evidence"))]
    tls_roots: Option<rustls::RootCertStore>,
}

impl HttpRuntime {
    /// 为当前 Runtime 所属线程建立空的 HTTP 资源表。
    pub(crate) fn new(clock: Arc<TimeContext>, drain: Arc<HttpDrain>) -> Self {
        limits::initialize_clock();
        #[cfg(feature = "b8-evidence")]
        let (clock, tls_roots) = super::fixture::tls_client(clock);
        Self {
            owner: Owner {
                process: std::process::id(),
                thread: thread::current().id(),
                request: NEXT_REQUEST
                    .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                    .expect("HTTP 请求身份已耗尽"),
            },
            clock,
            drain,
            allocated: Arc::new(AtomicUsize::new(0)),
            servers: Servers::default(),
            next_generation: Cell::new(1),
            clients: RefCell::new([const { None }; CLIENT_LIMIT]),
            responses: RefCell::new([const { None }; RESPONSE_LIMIT]),
            pending_responses: Cell::new(0),
            #[cfg(test)]
            resolver_server: None,
            #[cfg(all(test, not(feature = "b8-evidence")))]
            tls_roots: None,
            #[cfg(feature = "b8-evidence")]
            tls_roots,
        }
    }

    /// 建立空池，只有进程 client 额度和请求内存参与。
    pub(crate) fn client_open<C>(&self, mut run: Run<'_, C>) -> Result<HttpClient, C> {
        self.check_owner(self.owner)?;
        checkpoint(&mut run)?;
        if self.drain.started() {
            return Err(Error::State.into());
        }
        let slot = client_slot()?;
        let prepared = run.prepare();
        checkpoint(&mut run)?;
        prepared?;
        Ok(self.register_client(slot, None)?)
    }

    /// 仅在所有预检、宿主操作和输出预留成功后发布一个代际。
    fn register_client(
        &self,
        slot: Slot,
        websocket: Option<websocket::Socket>,
    ) -> RuntimeResult<HttpClient> {
        if self.drain.started() {
            return Err(Error::State.into());
        }
        let mut clients = self.clients.borrow_mut();
        let index = clients
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Limit)?;
        let id = self.identity(index)?;
        clients[index] = Some(Client {
            generation: id.generation,
            active: false,
            websocket,
            _slot: slot,
        });
        Ok(HttpClient(id))
    }

    /// 发起并物化一次明文 HTTP 交换。
    pub(crate) fn request<C>(
        &self,
        client: HttpClient,
        input: Request<'_>,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<HttpResponse, C> {
        self.exchange(client, input, mask, run, Scheme::Http)
    }

    /// 发起并物化一次经过 B7 验证的 HTTPS 交换。
    pub(crate) fn request_tls<C>(
        &self,
        client: HttpClient,
        input: Request<'_>,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<HttpResponse, C> {
        self.exchange(client, input, mask, run, Scheme::HttpsB7)
    }

    /// 按冻结顺序入场并原子登记完整响应。
    fn exchange<C>(
        &self,
        client: HttpClient,
        input: Request<'_>,
        mask: u64,
        mut run: Run<'_, C>,
        scheme: Scheme,
    ) -> Result<HttpResponse, C> {
        let start = Instant::now();
        let id = client.0;
        self.check_owner(id.owner)?;
        capability(mask, scheme.tls())?;
        checkpoint(&mut run)?;
        let owner = self.client_id(id);
        {
            let clients = self.clients.borrow();
            let client = clients[id.index]
                .as_ref()
                .filter(|client| client.generation == id.generation)
                .ok_or_else(RuntimeError::resource_closed)?;
            if client.active || self.drain.started() {
                return Err(Error::State.into());
            }
        }
        if !(1..=30_000).contains(&input.timeout_ms) || !protocol::method(input.method) {
            return Err(Error::InvalidInput.into());
        }
        let live = || {
            self.clients.borrow()[id.index]
                .as_ref()
                .is_some_and(|client| client.generation == id.generation)
        };
        let mut budget = Budget::new(
            run,
            start,
            Duration::from_millis(input.timeout_ms as u64),
            Some(&self.drain.deadline),
            &live,
        );
        budget.check()?;
        let _active = self.activate(id)?;
        let outcome = Target::parse(scheme, input.url, &mut budget);
        let target = budget.result(outcome)?;
        let valid = SendHead::validate(&input, &target, &mut budget);
        let send = budget.result(valid)?;
        let numeric = target.literal.map(dns::Addresses::literal).transpose();
        let numeric = budget.result(numeric.map_err(Into::into))?;
        let entry = limits::admit(target.origin.host);
        budget.result(entry.map_err(Into::into))?;
        let active = active_slot();
        let _active_slot = budget.result(active.map_err(Into::into))?;
        let work = Memory::reserve(&self.allocated, WORK_BYTES);
        let _work = budget.result(work.map_err(Into::into))?;
        let response = self.reserve_response();
        let (response_slot, memory, _pending) = budget.result(response.map_err(Into::into))?;
        let (body, _body_memory) = input.body.prepare(&self.allocated, &mut budget)?;
        budget.prepare()?;
        let sent = send.encode(&input, &target, &mut budget);
        let head = budget.result(sent)?;
        let mut frame = budget.result(Frame::new(input.method == "HEAD").map_err(Into::into))?;

        let exchanged = self.io(
            owner,
            &target,
            numeric,
            (&head, &body),
            mask,
            &mut frame,
            &mut budget,
        );
        let exchanged = budget.result(exchanged);
        let (connection, reusable) = match exchanged {
            Ok(value) => value,
            Err(error) => {
                pool::discard_origin(owner, target.origin);
                return Err(error);
            }
        };
        let message = budget.result(frame.finish().map_err(Into::into))?;
        if reusable && !message.close && !self.drain.started() {
            budget.check()?;
            pool::checkin(owner, target.origin, connection, &self.drain);
        } else {
            drop(connection);
        }
        if let Err(error) = budget.check() {
            pool::discard_origin(owner, target.origin);
            return Err(error);
        }
        let mut responses = self.responses.borrow_mut();
        let index = responses
            .iter()
            .position(Option::is_none)
            .ok_or(Error::Internal)?;
        let id = self.identity(index)?;
        responses[index] = Some(Response {
            generation: id.generation,
            message,
            _memory: memory,
            _slot: response_slot,
        });
        Ok(HttpResponse(id))
    }

    /// 解析一次目的地，接续传输及本次交换。
    #[allow(clippy::too_many_arguments, reason = "交换借用同一预算、帧和发送缓冲")]
    fn io<C>(
        &self,
        owner: ClientId,
        target: &Target<'_>,
        numeric: Option<dns::Addresses>,
        outgoing: (&[u8], &[u8]),
        mask: u64,
        frame: &mut Frame,
        budget: &mut Budget<'_, C>,
    ) -> Result<(Connection, bool), C> {
        pool::reap();
        let wait = Wait::new(budget)?;
        #[cfg(feature = "b8-evidence")]
        let numeric = match numeric {
            None if super::fixture::local_name(target.origin.host.as_str()) => Some(
                dns::Addresses::literal(std::net::Ipv4Addr::LOCALHOST.into())?,
            ),
            numeric => numeric,
        };
        let addresses = match numeric {
            Some(addresses) => addresses,
            None => dns::resolve(
                target,
                &wait,
                budget,
                #[cfg(test)]
                self.resolver_server,
            )?,
        };
        budget.phase(CONNECT_TIME, false)?;
        let mut connection =
            self.connection(owner, target, addresses.as_slice(), mask, &wait, budget)?;
        budget.connection(Some(connection.until));
        budget.phase(WRITE_TIME, true)?;
        connection
            .flow
            .write(outgoing.0, outgoing.1, &wait, budget)?;
        budget.phase(RESPONSE_HEAD_TIME, true)?;
        let reuse = connection.flow.response(frame, &wait, budget)?;
        connection.exchanges += 1;
        Ok((connection, reuse))
    }

    /// 以同一地址快照选择复用或新建连接。
    fn connection<C>(
        &self,
        owner: ClientId,
        target: &Target<'_>,
        addresses: &[std::net::IpAddr],
        mask: u64,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<Connection, C> {
        let origin = target.origin;
        while let Some(connection) = pool::checkout(owner, origin, addresses) {
            if connection.flow.quiet(connection.peer, budget)? {
                return Ok(connection);
            }
        }
        let host = budget.result(ConnectionSlot::reserve(origin.host).map_err(Into::into))?;
        let socket = budget.result(Sockets::reserve(1).map_err(Into::into))?;
        for &ip in addresses.iter().take(2) {
            let peer = SocketAddr::new(ip, origin.port);
            #[cfg(test)]
            tests::observe(tests::Event::Dial);
            let stream = match host::dial(peer, wait, budget) {
                Ok(stream) => stream,
                Err(Failure::Runtime(error)) if error.code() == "HTTP_CONNECT_FAILED" => continue,
                Err(error) => return Err(error),
            };
            #[cfg(test)]
            tests::record_buffers(host::buffer_bytes(&stream).expect("读取回环客户端套接字缓冲"));
            let mut until = Instant::now() + CONNECTION_LIFE;
            budget.connection(Some(until));
            let mut flow = Flow::new(stream);
            if origin.scheme.tls() {
                budget.phase(TLS_TIME, true)?;
                until = budget.session_deadline();
                budget.connection(Some(until));
                flow.handshake(
                    origin,
                    &self.clock,
                    mask,
                    wait,
                    budget,
                    #[cfg(any(test, feature = "b8-evidence"))]
                    self.tls_roots.as_ref(),
                )?;
            }
            return Ok(Connection {
                flow,
                peer,
                until,
                exchanges: 0,
                _socket: socket,
                _host: host,
            });
        }
        Err(Error::Connect.into())
    }

    /// 消费本代 client，清退既有套接字后再交付原控制错误。
    pub(crate) fn client_close<C>(
        &self,
        client: HttpClient,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        self.check_owner(client.0.owner)?;
        capability(mask, false)?;
        let id = client.0;
        let closed = self.take_client(id);
        let connections = if closed.is_some() {
            pool::take_client(self.client_id(id))
        } else {
            [const { None }; IDLE_LIMIT]
        };
        let mut budget = Budget::new(
            run,
            Instant::now(),
            DRAIN,
            Some(&self.drain.deadline),
            &|| true,
        );
        let result = close(connections, &mut budget);
        drop(closed);
        budget.result(result)
    }

    /// 借读已发布响应的状态码。
    pub(crate) fn response_status<C>(
        &self,
        response: HttpResponse,
        mut run: Run<'_, C>,
    ) -> Result<u16, C> {
        self.response(response, &mut run, |message, _| Ok((message.status, None)))
    }

    /// 头和正文副本在响应最终检查前完成构造。
    pub(super) fn response_value<C>(
        &self,
        response: HttpResponse,
        op: HttpOperation,
        mut run: Run<'_, C>,
    ) -> Result<RuntimeValue, C> {
        self.response(response, &mut run, |message, run| {
            run.prepare()?;
            match op {
                HttpOperation::HttpResponseHeaders => {
                    output::headers(&message.headers, &self.allocated, || checkpoint(run))
                }
                HttpOperation::HttpResponseBody => {
                    output::body(&message.body, &self.allocated, || checkpoint(run))
                }
                _ => unreachable!("响应值操作由值槽分派"),
            }
        })
    }

    /// 返回保序的独立头字段副本。
    #[cfg(test)]
    pub(crate) fn response_headers<C>(
        &self,
        response: HttpResponse,
        mut run: Run<'_, C>,
    ) -> Result<Vec<(String, String)>, C> {
        self.response(response, &mut run, |message, run| {
            let copy = Memory::reserve(&self.allocated, RESPONSE_BYTES)?;
            Ok((
                super::copy_headers(&message.headers, || checkpoint(run))?,
                Some(copy),
            ))
        })
    }

    /// 返回有界的独立正文副本。
    #[cfg(test)]
    pub(crate) fn response_body<C>(
        &self,
        response: HttpResponse,
        mut run: Run<'_, C>,
    ) -> Result<Vec<u8>, C> {
        self.response(response, &mut run, |message, run| {
            let copy = Memory::reserve(&self.allocated, message.body.len())?;
            Ok((
                super::copy_body(&message.body, || checkpoint(run))?,
                Some(copy),
            ))
        })
    }

    /// 消费当前代际并归还物化额度。
    pub(crate) fn response_close<C>(
        &self,
        response: HttpResponse,
        mut run: Run<'_, C>,
    ) -> Result<(), C> {
        self.check_owner(response.0.owner)?;
        self.release_response(response)?;
        checkpoint(&mut run)
    }

    /// 当最后一个别名释放时，仅回收早已取得的连接。
    pub(super) fn release_client(&self, client: HttpClient) {
        if self.check_owner(client.0.owner).is_ok()
            && let Some(_closed) = self.take_client(client.0)
        {
            drop(pool::take_client(self.client_id(client.0)));
        }
    }

    /// 只消费指定代际的 client 槽。
    fn take_client(&self, id: Identity) -> Option<Client> {
        let mut clients = self.clients.borrow_mut();
        let slot = &mut clients[id.index];
        if slot
            .as_ref()
            .is_some_and(|client| client.generation == id.generation)
        {
            slot.take()
        } else {
            None
        }
    }

    /// 关闭响应或在最后一个引用释放时归还物化配额。
    pub(super) fn release_response(&self, response: HttpResponse) -> RuntimeResult<()> {
        let id = response.0;
        self.check_owner(id.owner)?;
        let mut responses = self.responses.try_borrow_mut().map_err(|_| Error::State)?;
        if responses[id.index]
            .as_ref()
            .is_some_and(|entry| entry.generation == id.generation)
        {
            responses[id.index] = None;
        }
        Ok(())
    }

    /// 核对响应所有者并让回调读已物化的数据。
    fn response<T, C>(
        &self,
        response: HttpResponse,
        run: &mut Run<'_, C>,
        read: impl FnOnce(&Message, &mut Run<'_, C>) -> Result<(T, Option<Memory>), C>,
    ) -> Result<T, C> {
        let id = response.0;
        self.check_owner(id.owner)?;
        checkpoint(run)?;
        let responses = self.responses.borrow();
        let response = responses[id.index]
            .as_ref()
            .filter(|entry| entry.generation == id.generation)
            .ok_or_else(RuntimeError::resource_closed)?;
        let value = read(&response.message, run);
        drop(responses);
        checkpoint(run)?;
        Ok(value?.0)
    }

    /// 同时预留请求、进程响应槽及物化内存。
    fn reserve_response(&self) -> RuntimeResult<(Slot, Memory, Pending<'_>)> {
        let used = self.responses.borrow().iter().flatten().count() + self.pending_responses.get();
        if used >= RESPONSE_LIMIT {
            return Err(Error::Limit.into());
        }
        let slot = response_slot()?;
        let memory = Memory::reserve(&self.allocated, RESPONSE_BYTES)?;
        self.pending_responses.set(self.pending_responses.get() + 1);
        Ok((slot, memory, Pending(&self.pending_responses)))
    }

    /// 在能力和材料访问前验证运行所有权。
    pub(super) fn check_owner(&self, owner: Owner) -> RuntimeResult<()> {
        if owner.process != std::process::id() || self.owner.process != owner.process {
            return Err(RuntimeError::resource_closed());
        }
        if owner.thread != thread::current().id() || self.owner.thread != owner.thread {
            return Err(RuntimeError::cross_thread());
        }
        if owner != self.owner {
            return Err(RuntimeError::resource_closed());
        }
        Ok(())
    }

    /// 取得指定槽唯一的下一代身份。
    pub(super) fn identity(&self, index: usize) -> RuntimeResult<Identity> {
        let generation = self.next_generation.get();
        self.next_generation
            .set(generation.checked_add(1).ok_or(Error::Internal)?);
        Ok(Identity {
            owner: self.owner,
            index,
            generation,
            _thread_local: PhantomData,
        })
    }

    /// 用所属请求及代次区分连接池条目。
    fn client_id(&self, id: Identity) -> ClientId {
        ClientId {
            request: self.owner.request,
            generation: id.generation,
        }
    }

    /// 复查回调期间可能变化的代际和在途状态。
    fn activate(&self, id: Identity) -> RuntimeResult<Active<'_>> {
        let mut clients = self.clients.borrow_mut();
        let client = clients[id.index]
            .as_mut()
            .filter(|client| client.generation == id.generation)
            .ok_or_else(RuntimeError::resource_closed)?;
        if client.active || self.drain.started() {
            return Err(Error::State.into());
        }
        client.active = true;
        Ok(Active { runtime: self, id })
    }

    /// 仅清除同一代次仍存在的活跃标志。
    fn release_active(&self, id: Identity) {
        if let Some(client) = self.clients.borrow_mut()[id.index].as_mut()
            && client.generation == id.generation
        {
            client.active = false;
        }
    }
}

impl Drop for HttpRuntime {
    /// 请求析构时回收全部尚在池中的传输。
    fn drop(&mut self) {
        pool::discard_request(self.owner.request);
    }
}

/// 持有一次交换的线程局部活跃标志。
struct Active<'a> {
    runtime: &'a HttpRuntime,
    id: Identity,
}

impl Drop for Active<'_> {
    /// 归还该代请求的活跃状态。
    fn drop(&mut self) {
        self.runtime.release_active(self.id);
    }
}

/// 跟随尚未提交的响应预约。
struct Pending<'a>(&'a Cell<usize>);

impl Drop for Pending<'_> {
    /// 结束本次响应槽的在建占用。
    fn drop(&mut self) {
        self.0.set(self.0.get() - 1);
    }
}

/// 在同一个 drain 预算内依次清退既有连接。
fn close<C>(
    connections: [Option<Connection>; IDLE_LIMIT],
    budget: &mut Budget<'_, C>,
) -> Result<(), C> {
    budget.check()?;
    let mut wait = None;
    let mut outcome = Ok(());
    for mut connection in connections.into_iter().flatten() {
        budget.check()?;
        if !connection.flow.encrypted() || Instant::now() >= connection.until {
            continue;
        }
        if wait.is_none() {
            wait = Some(Wait::new(budget)?);
        }
        budget.connection(Some(connection.until));
        let drained = budget.phase(DRAIN, true).and_then(|()| {
            connection
                .flow
                .drain(wait.as_ref().expect("排空等待器"), budget)
        });
        budget.connection(None);
        if outcome.is_ok() {
            outcome = drained;
        }
    }
    outcome
}
