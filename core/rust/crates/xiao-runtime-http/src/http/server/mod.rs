//! 所属运行线程上的 HTTP/1.1 拉取、访问、回复与关闭。

/// 单连接的收帧和读取期限。
mod receive;
/// 套接字所有权和停机登记。
mod socket;

/// 回环综合验收。
#[cfg(test)]
mod tests;

use std::cell::RefCell;
use std::fmt;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::Arc;
use std::time::{Duration, Instant};

use xiao_intrinsics::HttpOperation;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime::{RuntimeError, RuntimeResult, RuntimeValue};

use super::budget::Budget;
use super::client::Identity;
use super::framing::RequestMessage;
use super::host::{self, Wait};
use super::limits::{self, LISTENER_LIMIT, Memory, Sockets};
use super::protocol::{HEAD, IO_STEP, SendHead};
use super::{BodyInput, Error, HeaderInput, HttpRuntime, Run, capability, checkpoint, output};
use receive::Received;
pub(super) use socket::DrainServers;
use socket::{Listener, Shared};

/// 单次 bind/listen 的总预算。
const BIND_TIME: Duration = Duration::from_secs(1);
/// 回复写入阶段的独立上限。
const WRITE_TIME: Duration = Duration::from_secs(5);

/// 线程局部的监听器句柄。
#[derive(Clone, Copy)]
pub(crate) struct HttpServer(Identity);

impl fmt::Debug for HttpServer {
    /// 诊断仅公开固定句柄类型。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HttpServer")
    }
}

/// 一次已物化请求及同一连接的回复权。
#[derive(Clone, Copy)]
pub(crate) struct HttpRequest {
    server: HttpServer,
    generation: u64,
}

impl fmt::Debug for HttpRequest {
    /// 请求目标、头和正文不进入诊断。
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("HttpRequest")
    }
}

/// Runtime 请求所持的该代监听器及本地端口。
struct Entry {
    generation: u64,
    port: u16,
    shared: Arc<Shared>,
}

/// 固定大小的监听器所有权表。
#[derive(Default)]
pub(super) struct Servers(RefCell<[Option<Entry>; LISTENER_LIMIT]>);

impl Servers {
    /// 借出同一代次的监听器，锁外执行运行检查点。
    fn get(&self, server: HttpServer) -> RuntimeResult<(u16, Arc<Shared>)> {
        let table = self.0.borrow();
        let entry = table[server.0.index]
            .as_ref()
            .filter(|entry| entry.generation == server.0.generation)
            .ok_or_else(RuntimeError::resource_closed)?;
        Ok((entry.port, Arc::clone(&entry.shared)))
    }

    /// 幂等地消费同一监听器代次。
    fn remove(&self, server: HttpServer) -> Option<Entry> {
        let mut table = self.0.borrow_mut();
        let slot = &mut table[server.0.index];
        if slot
            .as_ref()
            .is_some_and(|entry| entry.generation == server.0.generation)
        {
            slot.take()
        } else {
            None
        }
    }
}

impl Drop for Servers {
    /// 运行请求退出立即清理，宿主停机调用可能仍持有共享登记。
    fn drop(&mut self) {
        for entry in self.0.get_mut().iter().flatten() {
            entry.shared.cancel();
        }
    }
}

impl HttpRuntime {
    /// 显式数值地址或默认 IPv4 回环，端口零使用宿主分配。
    pub(crate) fn server_listen<C>(
        &self,
        address: &str,
        port: i64,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<HttpServer, C> {
        let start = Instant::now();
        self.check_owner(self.owner)?;
        capability(mask, false)?;
        checkpoint(&mut run)?;
        let port = u16::try_from(port).map_err(|_| Error::InvalidInput)?;
        let ip = if address.is_empty() {
            IpAddr::V4(Ipv4Addr::LOCALHOST)
        } else {
            address.parse::<IpAddr>().map_err(|_| Error::InvalidInput)?
        };
        if ip != ip.to_canonical() {
            return Err(Error::InvalidInput.into());
        }
        let live = || !self.drain.started();
        let mut budget = Budget::new(run, start, BIND_TIME, None, &live);
        budget.check()?;
        if self.servers.0.borrow().iter().all(Option::is_some) {
            return Err(Error::Limit.into());
        }
        let lease = budget.result(limits::listener_slot().map_err(Into::into))?;
        let socket = budget.result(Sockets::reserve(1).map_err(Into::into))?;
        let memory = budget.result(Shared::reserve(&self.allocated).map_err(Into::into))?;
        budget.prepare()?;
        let listener = host::listen(SocketAddr::new(ip, port), &mut budget)?;
        #[cfg(test)]
        tests::record_buffers(
            host::buffer_bytes(&listener).expect("读取监听缓冲"),
            "listener",
        );
        let actual = budget.result(listener.local_addr().map_err(|_| Error::Io.into()))?;
        let shared = Shared::new(
            Listener {
                socket: listener,
                _socket: socket,
                _slot: lease,
            },
            memory,
        );
        let registered = self.drain.servers.register(&shared, &self.drain.deadline);
        budget.result(registered.map_err(Into::into))?;
        let mut table = self.servers.0.borrow_mut();
        let index = table.iter().position(Option::is_none).ok_or(Error::Limit)?;
        let id = self.identity(index)?;
        table[index] = Some(Entry {
            generation: id.generation,
            port: actual.port(),
            shared,
        });
        #[cfg(feature = "b8-evidence")]
        super::fixture::listening(actual.port());
        Ok(HttpServer(id))
    }

    /// 读已保存的端口，不访问宿主。
    pub(crate) fn server_port<C>(&self, server: HttpServer, mut run: Run<'_, C>) -> Result<u16, C> {
        self.check_owner(server.0.owner)?;
        self.server_check(server, &mut run)?;
        let (port, shared) = self.servers.get(server)?;
        if !shared.open() {
            return Err(RuntimeError::resource_closed().into());
        }
        Ok(port)
    }

    /// 在调用线程等到一个完整请求，同一监听器只借出一个回复权。
    pub(crate) fn server_next<C>(
        &self,
        server: HttpServer,
        timeout_ms: i64,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<HttpRequest, C> {
        let start = Instant::now();
        self.check_owner(server.0.owner)?;
        capability(mask, false)?;
        self.server_check(server, &mut run)?;
        let (_, shared) = self.servers.get(server)?;
        if !(1..=30_000).contains(&timeout_ms) {
            return Err(Error::InvalidInput.into());
        }
        shared.expire_active(self.drain.deadline.get().copied());
        let live = || !self.drain.started() && shared.open();
        let mut budget = Budget::new(
            run,
            start,
            Duration::from_millis(timeout_ms as u64),
            None,
            &live,
        );
        budget.check()?;
        let _pull = shared.enter()?;
        budget.prepare()?;
        let outcome = self.pull(server, &shared, &mut budget);
        shared.expire_pending();
        self.settle(&shared, outcome)
    }

    /// 先推进就绪连接，再接入新连接。每轮每条连接最多一次宿主读取。
    fn pull<C>(
        &self,
        server: HttpServer,
        shared: &Arc<Shared>,
        budget: &mut Budget<'_, C>,
    ) -> Result<HttpRequest, C> {
        let mut bytes = [0; IO_STEP];
        let wait = Wait::new(budget)?;
        loop {
            let duration = budget.wait(Duration::MAX)?;
            if shared.expire_pending() {
                return budget.result(Err(Error::Timeout.into()));
            }
            let ready = budget.result(shared.ready(&wait, duration).map_err(Into::into))?;
            for (index, is_ready) in ready.read.into_iter().enumerate() {
                if is_ready {
                    match self.read_request(server, shared, index, &mut bytes, budget) {
                        Ok(Some(request)) => return Ok(request),
                        Ok(None) => {}
                        Err(error) => {
                            shared.remove(index);
                            return Err(error);
                        }
                    }
                }
            }
            if ready.accept {
                budget.check()?;
                let accepted = shared.accept(
                    &self.allocated,
                    budget.session_deadline(),
                    &self.drain.deadline,
                );
                budget.result(accepted.map_err(Into::into))?;
            }
        }
    }

    /// 取得一个非阻塞读片段，完整时才分配请求代次并交付。
    fn read_request<C>(
        &self,
        server: HttpServer,
        shared: &Arc<Shared>,
        index: usize,
        bytes: &mut [u8],
        budget: &mut Budget<'_, C>,
    ) -> Result<Option<HttpRequest>, C> {
        budget.check()?;
        let read = shared.read(
            index,
            bytes,
            budget.session_deadline(),
            &self.drain.deadline,
        );
        let Some(read) = budget.result(read.map_err(Into::into))? else {
            return Ok(None);
        };
        let received = read.pending.advance(&bytes[..read.count], read.at, budget);
        budget.connection(None);
        match budget.result(received)? {
            Received::Pending(pending) => {
                budget.result(
                    shared
                        .keep(index, pending, &self.drain.deadline)
                        .map_err(Into::into),
                )?;
                Ok(None)
            }
            Received::Complete(complete) => {
                let generation = self.identity(server.0.index)?.generation;
                let pending = shared.publish(
                    index,
                    generation,
                    complete,
                    &self.drain.deadline,
                    budget.wake(),
                );
                budget.result(pending.map_err(Into::into))?;
                Ok(Some(HttpRequest { server, generation }))
            }
        }
    }

    /// 在原有 Runtime 安全点观察运行中 handler 的根和交换截止。
    #[cfg(test)]
    pub(crate) fn server_checkpoint<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        self.with_request(request, run, |_, _| Ok(((), None)))
    }

    /// 请求字段在同一交换的期限内完成复制和最终检查。
    pub(super) fn request_value<C>(
        &self,
        request: HttpRequest,
        op: HttpOperation,
        run: Run<'_, C>,
    ) -> Result<RuntimeValue, C> {
        use xiao_intrinsics::HttpOperation::*;
        self.with_request(request, run, |message, budget| {
            budget.prepare()?;
            let check = || budget.check();
            match op {
                HttpRequestMethod => output::text(&message.method, &self.allocated, check),
                HttpRequestTarget => output::text(&message.target, &self.allocated, check),
                HttpRequestPath => output::text(&message.path, &self.allocated, check),
                HttpRequestHeaders => output::headers(&message.headers, &self.allocated, check),
                HttpRequestBody => output::body(&message.body, &self.allocated, check),
                _ => unreachable!("请求字段由值槽分派"),
            }
        })
    }

    /// 复制白名单方法。
    #[cfg(test)]
    pub(crate) fn request_method<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
    ) -> Result<String, C> {
        self.request_text(request, run, |message| &message.method)
    }

    /// 复制原始 target，包含原始查询。
    #[cfg(test)]
    pub(crate) fn request_target<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
    ) -> Result<String, C> {
        self.request_text(request, run, |message| &message.target)
    }

    /// 复制一次解码的路径。
    #[cfg(test)]
    pub(crate) fn request_path<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
    ) -> Result<String, C> {
        self.request_text(request, run, |message| &message.path)
    }

    /// 按字段的实际字节数预约字符串副本。
    #[cfg(test)]
    fn request_text<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
        field: fn(&RequestMessage) -> &str,
    ) -> Result<String, C> {
        self.with_request(request, run, |message, budget| {
            let source = field(message);
            let copy = Memory::reserve(&self.allocated, source.len())?;
            Ok((super::copy_string(source, || budget.check())?, Some(copy)))
        })
    }

    /// 复制排序后的业务字段，保留同名字段原序。
    #[cfg(test)]
    pub(crate) fn request_headers<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
    ) -> Result<super::Headers, C> {
        self.with_request(request, run, |message, budget| {
            let bytes = HEAD + message.headers.len() * size_of::<(String, String)>();
            let copy = Memory::reserve(&self.allocated, bytes)?;
            Ok((
                super::copy_headers(&message.headers, || budget.check())?,
                Some(copy),
            ))
        })
    }

    /// 复制完整物化正文。
    #[cfg(test)]
    pub(crate) fn request_body<C>(
        &self,
        request: HttpRequest,
        run: Run<'_, C>,
    ) -> Result<Vec<u8>, C> {
        self.with_request(request, run, |message, budget| {
            let copy = Memory::reserve(&self.allocated, message.body.len())?;
            Ok((
                super::copy_body(&message.body, || budget.check())?,
                Some(copy),
            ))
        })
    }

    /// 请求读取共享所有权和发布检查点。
    fn with_request<T, C>(
        &self,
        request: HttpRequest,
        mut run: Run<'_, C>,
        read: impl FnOnce(&RequestMessage, &mut Budget<'_, C>) -> Result<(T, Option<Memory>), C>,
    ) -> Result<T, C> {
        self.check_owner(request.server.0.owner)?;
        self.server_check(request.server, &mut run)?;
        let (_, shared) = self.servers.get(request.server)?;
        let data = shared.request(request.generation)?;
        let live = || shared.live(request.generation);
        let mut budget = Budget::until(run, data.until, Some(&self.drain.deadline), &live);
        let outcome = budget
            .check()
            .and_then(|()| read(&data.message, &mut budget));
        let outcome = budget.result(outcome).map(|(value, _copy)| value);
        drop(data);
        self.settle(&shared, outcome)
    }

    /// 内核验收借读已定型的头和正文字节。
    #[cfg(test)]
    pub(crate) fn server_reply<C>(
        &self,
        request: HttpRequest,
        status: i64,
        headers: &[(&str, &str)],
        body: &[u8],
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        self.reply(
            request,
            status,
            HeaderInput::Pairs(headers),
            BodyInput::Bytes(body),
            mask,
            run,
        )
    }

    /// 预检错误允许更正。开始写入后，所有退出路径关闭并消费请求。
    pub(crate) fn reply<C>(
        &self,
        request: HttpRequest,
        status: i64,
        headers: HeaderInput<'_>,
        body: BodyInput<'_>,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<(), C> {
        self.check_owner(request.server.0.owner)?;
        capability(mask, false)?;
        self.server_check(request.server, &mut run)?;
        let (_, shared) = self.servers.get(request.server)?;
        let data = shared.request(request.generation)?;
        let until = data.until;
        let head_request = data.message.method == "HEAD";
        drop(data);
        let live = || shared.live(request.generation);
        let mut budget = Budget::until(run, until, Some(&self.drain.deadline), &live);
        let outcome = (|| {
            let status = u16::try_from(status)
                .ok()
                .filter(|status| (200..=599).contains(status))
                .ok_or(Error::InvalidInput)?;
            budget.check()?;
            let prepared =
                SendHead::validate_reply(status, head_request, headers, body, &mut budget);
            let prepared = budget.result(prepared)?;
            let memory = Memory::reserve(&self.allocated, HEAD);
            let _memory = budget.result(memory.map_err(Into::into))?;
            let encoded = prepared.encode(headers, &mut budget);
            let head = budget.result(encoded)?;
            let (body, _body_memory) = body.prepare(&self.allocated, &mut budget)?;
            let wait = Wait::new(&mut budget)?;
            budget.phase(WRITE_TIME, true)?;
            let writing = shared.begin_write(request.generation, budget.deadline())?;
            for mut bytes in [&head[..], &body] {
                while !bytes.is_empty() {
                    let delay = budget.wait(Duration::MAX)?;
                    let step =
                        writing.step(bytes, &wait, delay, budget.deadline(), &self.drain.deadline);
                    let count = budget.result(step.map_err(Into::into))?;
                    if count > 0 {
                        bytes = &bytes[count..];
                        budget.progressed();
                    }
                }
            }
            budget.check()
        })();
        self.settle(&shared, outcome)
    }

    /// 丢弃请求并关闭连接，清理先于原控制错误。
    pub(crate) fn server_discard<C>(
        &self,
        request: HttpRequest,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<(), C> {
        self.check_owner(request.server.0.owner)?;
        capability(mask, false)?;
        self.release_request(request);
        self.server_check(request.server, &mut run)
    }

    /// 所属线程关闭监听及未回复请求，释放后送出检查点结果。
    pub(crate) fn server_close<C>(
        &self,
        server: HttpServer,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<(), C> {
        self.check_owner(server.0.owner)?;
        capability(mask, false)?;
        self.release_server(server);
        checkpoint(&mut run)
    }

    /// 最后一个请求别名释放时作废该代的回复权。
    pub(super) fn release_request(&self, request: HttpRequest) {
        if self.check_owner(request.server.0.owner).is_ok()
            && let Ok((_, server)) = self.servers.get(request.server)
        {
            server.discard(request.generation);
        }
    }

    /// 最后一个监听器别名释放时清退持有的连接。
    pub(super) fn release_server(&self, server: HttpServer) {
        if self.check_owner(server.0.owner).is_ok()
            && let Some(entry) = self.servers.remove(server)
        {
            entry.shared.cancel();
        }
    }

    /// 在 VM 安全点先清退已交付请求的过期交换，再报告超时。
    pub(crate) fn check_handlers(&self) -> RuntimeResult<()> {
        let deadline = self.drain.deadline.get().copied();
        let table = self.servers.0.borrow();
        let mut expired = false;
        for entry in table.iter().flatten() {
            expired |= entry.shared.check_active(deadline).is_err();
        }
        if expired {
            return Err(Error::Timeout.into());
        }
        Ok(())
    }

    /// 保留原中断身份，并在交付前回收已有服务端传输。
    fn server_check<C>(&self, server: HttpServer, run: &mut Run<'_, C>) -> Result<(), C> {
        let control = checkpoint(run);
        if control.is_err()
            && let Ok((_, shared)) = self.servers.get(server)
        {
            shared.cancel();
        }
        control
    }

    /// 控制中断清退全部入站资源，本地超时清退逾期交换。
    fn settle<T, C>(&self, shared: &Shared, outcome: Result<T, C>) -> Result<T, C> {
        if matches!(outcome, Err(Failure::Interrupted(_))) {
            shared.cancel();
        } else if outcome.is_err() {
            shared.expire_active(self.drain.deadline.get().copied());
        }
        outcome
    }
}
