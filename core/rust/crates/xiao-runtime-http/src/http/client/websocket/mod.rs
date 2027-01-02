//! WebSocket v1: 独占 TCP 连接，单线程调用，每次操作共享一个绝对期限。

mod frames;
mod handshake;

use std::net::{IpAddr, SocketAddr};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use xiao_intrinsics::Capability;
use xiao_runtime::component_support::host::websocket_key;
use xiao_runtime::component_support::values::{Failure, Result, require_capability};
use xiao_runtime::{RuntimeError, RuntimeValue};

use super::pool::CONNECTION_LIFE;
use super::transport::Flow;
use super::{Active, CONNECT_TIME, HttpClient, HttpRuntime, dns, pool};
use crate::http::budget::{Budget, DRAIN};
use crate::http::host::{self, Wait};
use crate::http::limits::{
    self, ConnectionSlot, Memory, Sockets, WORK_BYTES, active_slot, client_slot,
};
use crate::http::protocol::{self, Target};
use crate::http::{Error, Run, WsAction, allocate, checkpoint, output};

/// RFC 6455 §4.1：同一解析后 IP 的握手串行，域名别名与端口共用预约。
static OPENING: Mutex<[Option<IpAddr>; limits::CLIENT_LIMIT]> =
    Mutex::new([None; limits::CLIENT_LIMIT]);

/// 持有某个数值 IP 的在途握手预约。
struct Opening(usize);

impl Opening {
    /// 在连接阶段期限内等待同 IP 的上一条握手退出。
    fn acquire<C>(ip: IpAddr, wait: &Wait, budget: &mut Budget<'_, C>) -> Result<Self, C> {
        loop {
            budget.check()?;
            {
                let mut slots = OPENING.lock().expect("WebSocket 握手表");
                if !slots.contains(&Some(ip)) {
                    let index = slots.iter().position(Option::is_none).ok_or(Error::Limit)?;
                    slots[index] = Some(ip);
                    return Ok(Self(index));
                }
            }
            #[cfg(test)]
            super::tests::observe(super::tests::Event::OpeningWait);
            wait.poll(&mut [], Duration::MAX, budget)?;
        }
    }
}

impl Drop for Opening {
    /// 成功、失败或取消都允许同 IP 再次握手。
    fn drop(&mut self) {
        OPENING.lock().expect("WebSocket 握手表")[self.0] = None;
    }
}

/// 连接持有全部预约。先析构流，再归还内存、描述符和主机额度。
pub(super) struct Socket {
    stream: Flow,
    pending: Vec<u8>,
    pos: usize,
    message: Vec<u8>,
    fragments: usize,
    until: Option<Instant>,
    _memory: Memory,
    _socket: Sockets,
    _host: ConnectionSlot,
}

/// 让 B7 在取熵前后检查同一调用的中断、期限和句柄状态。
fn random<const N: usize, C>(mask: u64, budget: &mut Budget<'_, C>) -> Result<[u8; N], C> {
    websocket_key(mask, || budget.check()).map_err(|error| match error {
        Failure::Runtime(e) => Failure::Runtime(e),
        Failure::Interrupted(e) => e,
    })
}

/// 校验调用方的本地总期限。
fn timeout(ms: i64) -> xiao_runtime::RuntimeResult<Duration> {
    if !(1..=30_000).contains(&ms) {
        return Err(Error::InvalidInput.into());
    }
    Ok(Duration::from_millis(ms as u64))
}

/// 明文沿用 WebSocket 的 network|crypto，WSS 追加 B7 所需的时钟能力。
fn require_websocket_capability(mask: u64, tls: bool) -> xiao_runtime::RuntimeResult<()> {
    let required = if tls {
        Capability::NetworkClockAndCrypto
    } else {
        Capability::NetworkAndCrypto
    };
    require_capability(mask, required)
}

impl HttpRuntime {
    /// 通过授权和资源预检后，在数值地址上完成握手并发布句柄。
    pub(crate) fn ws_connect<C>(
        &self,
        url: &str,
        ms: i64,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<HttpClient, C> {
        let start = Instant::now();
        self.check_owner(self.owner)?;
        require_websocket_capability(mask, url.strip_prefix("wss://").is_some())?;
        checkpoint(&mut run)?;
        let live = || !self.drain.started();
        let mut budget = Budget::new(run, start, timeout(ms)?, Some(&self.drain.deadline), &live);
        budget.check()?;
        let target = Target::websocket(url, &mut budget);
        let target = budget.result(target)?;
        let numeric = target.literal.map(dns::Addresses::literal).transpose();
        let numeric = budget.result(numeric.map_err(Into::into))?;
        budget.result(limits::admit(target.origin.host).map_err(Into::into))?;
        let slot = budget.result(client_slot().map_err(Into::into))?;
        let _active = budget.result(active_slot().map_err(Into::into))?;
        let memory =
            budget.result(Memory::reserve(&self.allocated, WORK_BYTES).map_err(Into::into))?;
        budget.prepare()?;
        pool::reap();
        let wait = Wait::new(&mut budget)?;
        let addresses = match numeric {
            Some(addresses) => addresses,
            None => dns::resolve(
                &target,
                &wait,
                &mut budget,
                #[cfg(test)]
                self.resolver_server,
            )?,
        };
        budget.phase(CONNECT_TIME, false)?;
        let host = ConnectionSlot::reserve(target.origin.host)?;
        let socket = Sockets::reserve(1)?;
        for &ip in addresses.as_slice().iter().take(2) {
            let peer = SocketAddr::new(ip, target.origin.port);
            let _opening = Opening::acquire(ip, &wait, &mut budget)?;
            #[cfg(test)]
            super::tests::observe(super::tests::Event::Dial);
            let stream = match host::dial(peer, &wait, &mut budget) {
                Ok(stream) => stream,
                Err(Failure::Runtime(error)) if error.code() == "HTTP_CONNECT_FAILED" => continue,
                Err(error) => return Err(error),
            };
            let life = CONNECTION_LIFE;
            #[cfg(test)]
            let life = self.websocket_life.unwrap_or(life);
            let tls = target.origin.scheme.tls();
            let until = tls.then(|| Instant::now() + life);
            budget.connection(until);
            let mut flow = Flow::new(stream);
            if tls {
                budget.phase(super::TLS_TIME, true)?;
                flow.handshake(
                    target.origin,
                    &self.clock,
                    mask,
                    &wait,
                    &mut budget,
                    #[cfg(any(test, feature = "b8-evidence"))]
                    self.tls_roots.as_ref(),
                )?;
            }
            let mut ws = Socket {
                stream: flow,
                pending: allocate(protocol::HEAD)?,
                pos: 0,
                message: allocate(frames::MESSAGE + 1)?,
                fragments: 0,
                until,
                _memory: memory,
                _socket: socket,
                _host: host,
            };
            let result = ws.upgrade(&target, mask, &wait, &mut budget);
            budget.result(result)?;
            return Ok(self.register_client(slot, Some(ws))?);
        }
        Err(Error::Connect.into())
    }

    /// 独占同代句柄，提交完整操作或释放已无法复用的连接。
    pub(crate) fn ws_call<C>(
        &self,
        client: HttpClient,
        action: WsAction<'_>,
        ms: i64,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<RuntimeValue, C> {
        let start = Instant::now();
        let id = client.0;
        self.check_owner(id.owner)?;
        let tls = self.clients.borrow()[id.index]
            .as_ref()
            .filter(|client| client.generation == id.generation)
            .and_then(|client| client.websocket.as_ref())
            .is_some_and(|socket| socket.stream.encrypted());
        require_websocket_capability(mask, tls)?;
        let close = matches!(action, WsAction::Close);
        let _active = {
            // 检查点可重入，必须在首次回调前占用本代句柄。
            let mut clients = self.clients.borrow_mut();
            match clients[id.index]
                .as_mut()
                .filter(|c| c.generation == id.generation)
            {
                Some(c) if c.active => return Err(Error::State.into()),
                Some(c) => {
                    c.active = true;
                    Some(Active { runtime: self, id })
                }
                None => None,
            }
        };
        let live = || {
            self.clients.borrow()[id.index]
                .as_ref()
                .is_some_and(|c| c.generation == id.generation)
        };
        if let Err(error) = checkpoint(&mut run) {
            self.take_client(id);
            return Err(error);
        }
        if !live() {
            return if close {
                Ok(RuntimeValue::None)
            } else {
                Err(RuntimeError::resource_closed().into())
            };
        }
        // 排空不再接纳交换；显式关闭仍可直接回收空闲的独占连接。
        if self.drain.started() {
            if close {
                self.take_client(id);
                return Ok(RuntimeValue::None);
            }
            return Err(Error::State.into());
        }
        let total = timeout(ms)?;
        let mut budget = Budget::new(run, start, total, Some(&self.drain.deadline), &live);
        // WebSocket 独占连接沿用 B7 的绝对会话寿命，不能由每次调用续期。
        if let Some(socket) = self.clients.borrow()[id.index]
            .as_ref()
            .filter(|c| c.generation == id.generation)
            .and_then(|c| c.websocket.as_ref())
        {
            budget.connection(socket.until);
        }
        // 先验应用参数；校验失败不消耗连接，控制中断则清退。
        let valid = match action {
            WsAction::Text(s) if s.len() > frames::MESSAGE => Err(Error::Limit.into()),
            WsAction::Binary(data) if data.len() > frames::MESSAGE => Err(Error::Limit.into()),
            WsAction::Ping(data) if data.len() > frames::CONTROL => Err(Error::Limit.into()),
            WsAction::Binary(data) | WsAction::Ping(data) => data.validate(&mut budget),
            _ => Ok(()),
        };
        if let Err(error) = budget.result(valid) {
            if !matches!(&error, Failure::Runtime(e) if matches!(e.code(), "HTTP_INVALID_INPUT" | "HTTP_LIMIT_EXCEEDED" | "X06-RUNTIME-002"))
            {
                self.take_client(id);
            }
            return Err(error);
        }
        // 调用检查点或等待时不持有 RefCell 借用。部分读写不能回滚，失败即销毁本代。
        let mut ws = self.clients.borrow_mut()[id.index]
            .as_mut()
            .filter(|c| c.generation == id.generation)
            .and_then(|c| c.websocket.take())
            .ok_or(Error::State)?;
        let result = ws.perform(self, action, mask, &mut budget);
        match budget.result(result) {
            Ok((value, false, _memory)) => {
                let mut clients = self.clients.borrow_mut();
                let entry = clients[id.index]
                    .as_mut()
                    .filter(|c| c.generation == id.generation)
                    .ok_or(Error::State)?;
                entry.websocket = Some(ws);
                Ok(value)
            }
            result => {
                drop(ws);
                self.take_client(id);
                result.map(|(value, _, _memory)| value)
            }
        }
    }
}

impl Socket {
    /// 驱动一次收发，并将结果、关闭状态及暂存预约一起交给提交路径。
    fn perform<C>(
        &mut self,
        runtime: &HttpRuntime,
        action: WsAction<'_>,
        mask: u64,
        budget: &mut Budget<'_, C>,
    ) -> Result<(RuntimeValue, bool, Option<Memory>), C> {
        let _active = active_slot()?;
        if matches!(action, WsAction::Receive) {
            budget.prepare()?;
        }
        let wait = Wait::new(budget)?;
        match action {
            WsAction::Text(text) => self.send(1, text.as_bytes(), mask, &wait, budget)?,
            WsAction::Binary(data) | WsAction::Ping(data) => {
                let op = if matches!(action, WsAction::Ping(_)) {
                    9
                } else {
                    2
                };
                let (bytes, _memory) = data.prepare(&runtime.allocated, budget)?;
                self.send(op, &bytes, mask, &wait, budget)?;
            }
            WsAction::Receive => {
                let mut control = [0; frames::CONTROL + 1];
                let (value, memory, closed) = {
                    let event = self.receive(&mut control, false, mask, &wait, budget)?;
                    let closed = event[0] == 8;
                    let (value, memory) =
                        output::body(event, &runtime.allocated, || budget.check())?;
                    (value, memory, closed)
                };
                if closed {
                    budget.shorten(DRAIN);
                    self.stream.drain(&wait, budget)?;
                }
                budget.check()?;
                // 结果在外层提交检查点之后才移交给调用方。
                return Ok((value, closed, memory));
            }
            WsAction::Close => {
                budget.shorten(DRAIN);
                self.send(8, &1000u16.to_be_bytes(), mask, &wait, budget)?;
                let mut control = [0; frames::CONTROL + 1];
                self.receive(&mut control, true, mask, &wait, budget)?;
                self.stream.drain(&wait, budget)?;
                return Ok((RuntimeValue::None, true, None));
            }
        }
        Ok((RuntimeValue::None, false, None))
    }
}
