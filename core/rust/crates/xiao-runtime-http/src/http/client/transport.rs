//! B7 与同步 socket 的调用线程适配，TLS 认证与记录边界仍由 B7 所有。

use std::io::{self, Read};
use std::net::TcpStream;
use std::sync::Arc;
use std::time::Instant;

use xiao_runtime::component_support::tls;
use xiao_runtime::component_support::values::{
    CHECKPOINT_BYTES, CHECKPOINT_NODES, Failure, Result,
};
use xiao_runtime::time::TimeContext;
use xiao_runtime::{ALLOCATION_CODE, RuntimeValue, StringHandle};

use super::host::{self, Wait};
use super::protocol::{ALPN, IO_STEP, Origin};
use super::{Error, allocate};
use crate::http::budget::{Budget, DRAIN};
use crate::http::framing::Frame;

/// B7 会话及其已经获得的不可变授权。
struct Tls {
    session: tls::TlsSession,
    mask: u64,
}

/// 独占一条数值 TCP 连接和可选的 B7 会话。
pub(super) struct Flow {
    socket: TcpStream,
    tls: Option<Tls>,
}

impl Flow {
    /// 接管已经校验 peer 的 TCP 所有权。
    pub(super) fn new(socket: TcpStream) -> Self {
        Self { socket, tls: None }
    }

    /// 使用同一预算和 B7 固定校验策略推进客户端握手。
    pub(super) fn handshake<C>(
        &mut self,
        origin: Origin,
        clock: &Arc<TimeContext>,
        mask: u64,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
        #[cfg(any(test, feature = "b8-evidence"))] test_roots: Option<&rustls::RootCertStore>,
    ) -> Result<(), C> {
        budget.check()?;
        #[cfg(test)]
        super::tests::observe(super::tests::Event::Tls);
        let remaining = budget
            .connection_deadline()
            .saturating_duration_since(Instant::now());
        let timeout = RuntimeValue::Int(remaining.as_nanos().div_ceil(1_000_000).max(1) as i64);
        let host = RuntimeValue::Str(StringHandle::new(origin.host.as_str())?);
        let alpn = RuntimeValue::Str(StringHandle::new(ALPN)?);
        #[cfg(any(test, feature = "b8-evidence"))]
        let session = if let Some(roots) = test_roots {
            tls::client_with_test_roots(
                &host,
                &alpn,
                &timeout,
                Arc::clone(clock),
                mask,
                || budget.check(),
                roots.clone(),
            )
        } else {
            tls::client_in(
                &host,
                &alpn,
                &timeout,
                Arc::clone(clock),
                mask,
                || budget.check(),
                || Ok(()),
            )
        };
        #[cfg(not(any(test, feature = "b8-evidence")))]
        let session = tls::client_in(
            &host,
            &alpn,
            &timeout,
            Arc::clone(clock),
            mask,
            || budget.check(),
            || Ok(()),
        );
        let session = unwrap_tls(session)?;
        self.tls = Some(Tls { session, mask });
        let wire = self.tls.as_mut().ok_or(Error::Internal)?;
        let mut input = [0; IO_STEP];
        loop {
            wire.flush(&self.socket, wait, budget)?;
            match wire.state(budget)? {
                "open" => {
                    // 握手阶段已经接纳的认证应用字节不能归到还未写出的请求。
                    if wire.plaintext(&mut input[..1], budget)? != 0 {
                        return Err(Error::Protocol.into());
                    }
                    return Ok(());
                }
                "handshaking" => {}
                _ => return Err(Error::Tls.into()),
            }
            let count = host::read(&self.socket, &mut input, wait, budget, true)?;
            if count == 0 {
                return wire.eof(budget).and(Err(Error::Tls.into()));
            }
            wire.feed(&input[..count], budget)?;
        }
    }

    /// 空闲管道仅在原 peer 仍匹配且未观察到数据或关闭时借出。
    pub(super) fn quiet<C>(
        &self,
        address: std::net::SocketAddr,
        budget: &mut Budget<'_, C>,
    ) -> Result<bool, C> {
        budget.check()?;
        let actual = self.socket.peer_addr();
        budget.check()?;
        let Ok(actual) = actual else { return Ok(false) };
        #[cfg(test)]
        let actual = super::tests::reported_peer(actual);
        if actual.port() != address.port() || actual.ip().to_canonical() != address.ip() {
            return Err(Error::TargetDenied.into());
        }
        let state = self.socket.peek(&mut [0]);
        budget.check()?;
        Ok(matches!(state, Err(error) if error.kind() == io::ErrorKind::WouldBlock))
    }

    /// 按方向期限送出头和正文，TLS 只经由 B7。
    pub(super) fn write<C>(
        &mut self,
        head: &[u8],
        body: &[u8],
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        match self.tls.as_mut() {
            Some(tls) => {
                let mut values = allocate(CHECKPOINT_BYTES.min(head.len().max(body.len())))?;
                for bytes in [head, body]
                    .into_iter()
                    .flat_map(|slice| slice.chunks(CHECKPOINT_BYTES))
                {
                    fill_values(&mut values, bytes, budget)?;
                    let accepted =
                        unwrap_tls(tls::write(&mut tls.session, &values, tls.mask, || {
                            budget.check()
                        }))?;
                    if accepted != bytes.len() {
                        return Err(Error::Internal.into());
                    }
                    tls.flush(&self.socket, wait, budget)?;
                }
            }
            None => {
                host::write(&self.socket, head, wait, budget)?;
                host::write(&self.socket, body, wait, budget)?;
            }
        }
        Ok(())
    }

    /// 读取一段已通过 B7 验证的应用明文，或读取明文 TCP 字节。
    pub(super) fn read<C>(
        &mut self,
        output: &mut [u8],
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<usize, C> {
        debug_assert!(output.len() <= IO_STEP);
        let mut input = [0; IO_STEP];
        match self.tls.as_mut() {
            None => host::read(&self.socket, output, wait, budget, false),
            Some(tls) => loop {
                let count = tls.plaintext(output, budget)?;
                if count != 0 {
                    return Ok(count);
                }
                let (peer_closed, _) = tls.session.transport_boundary();
                if peer_closed {
                    tls.close_observed(&self.socket, wait, budget)?;
                    return Ok(0);
                }
                let count = host::read(&self.socket, &mut input, wait, budget, true)?;
                if count == 0 {
                    tls.close_observed(&self.socket, wait, budget)?;
                    return Ok(0);
                }
                tls.feed(&input[..count], budget)?;
                tls.flush(&self.socket, wait, budget)?;
            },
        }
    }

    /// 按阶段读取认证明文或普通字节，完整边界检查后才返回。
    pub(super) fn response<C>(
        &mut self,
        frame: &mut Frame,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<bool, C> {
        let mut input = [0; IO_STEP];
        match self.tls.as_mut() {
            None => {
                while !frame.complete() {
                    let count = host::read(&self.socket, &mut input, wait, budget, false)?;
                    if count == 0 {
                        return Err(Error::Protocol.into());
                    }
                    frame.feed(&input[..count], budget)?;
                }
                budget.check()?;
                let status = self.socket.peek(&mut [0]);
                budget.check()?;
                match status {
                    Ok(0) => Ok(false),
                    Ok(_) => Err(Error::Protocol.into()),
                    Err(error) if error.kind() == io::ErrorKind::WouldBlock => Ok(!frame.closes()),
                    Err(_) => Err(Error::Io.into()),
                }
            }
            Some(tls) => {
                let mut waiting_close = false;
                loop {
                    let count = tls.plaintext(&mut input[..CHECKPOINT_BYTES], budget)?;
                    frame.feed(&input[..count], budget)?;
                    if count == CHECKPOINT_BYTES {
                        continue;
                    }
                    let (peer_closed, partial) = tls.session.transport_boundary();
                    if peer_closed {
                        tls.close_observed(&self.socket, wait, budget)?;
                        return if frame.complete() {
                            Ok(false)
                        } else {
                            Err(Error::Protocol.into())
                        };
                    }
                    if frame.complete() && frame.closes() && !waiting_close {
                        budget.shorten(DRAIN);
                        tls.finish(&self.socket, wait, budget)?;
                        waiting_close = true;
                    }
                    let count = if frame.complete() && !waiting_close && !partial {
                        // 消费当前已就绪的 TLS 记录，以便判定关闭通知和已读额外明文。
                        budget.check()?;
                        let read = (&self.socket).read(&mut input);
                        budget.check()?;
                        match read {
                            Ok(count) => count,
                            Err(error) if error.kind() == io::ErrorKind::Interrupted => continue,
                            Err(error) if error.kind() == io::ErrorKind::WouldBlock => {
                                return Ok(true);
                            }
                            Err(error) if host::disconnected(&error) => 0,
                            Err(_) => return Err(Error::Io.into()),
                        }
                    } else {
                        host::read(&self.socket, &mut input, wait, budget, true)?
                    };
                    if count == 0 {
                        tls.close_observed(&self.socket, wait, budget)?;
                        return if frame.complete() {
                            Ok(false)
                        } else {
                            Err(Error::Protocol.into())
                        };
                    }
                    tls.feed(&input[..count], budget)?;
                    tls.flush(&self.socket, wait, budget)?;
                }
            }
        }
    }

    /// 有序关闭仅作用于既有会话。到期或中断时由 Drop 收回传输。
    pub(super) fn drain<C>(&mut self, wait: &Wait, budget: &mut Budget<'_, C>) -> Result<(), C> {
        let Some(tls) = self.tls.as_mut() else {
            return budget.check();
        };
        tls.finish(&self.socket, wait, budget)?;
        let mut input = [0; IO_STEP];
        loop {
            if tls.plaintext(&mut input[..CHECKPOINT_BYTES], budget)? != 0 {
                return Err(Error::Protocol.into());
            }
            if tls.state(budget)? == "closed" {
                return tls.eof(budget);
            }
            let count = host::read(&self.socket, &mut input, wait, budget, true)?;
            if count == 0 {
                return tls.eof(budget);
            }
            tls.feed(&input[..count], budget)?;
            tls.flush(&self.socket, wait, budget)?;
        }
    }

    /// 标记既有连接清退时是否需要关闭通知。
    pub(super) fn encrypted(&self) -> bool {
        self.tls.is_some()
    }
}

impl Drop for Flow {
    /// 销毁仍持有的 TLS 会话并释放底层套接字。
    fn drop(&mut self) {
        if let Some(tls) = self.tls.as_mut() {
            let _ = tls::destroy::<()>(&mut tls.session, || Ok(()));
        }
    }
}

impl Tls {
    /// 读取 B7 已提交阶段，保留原运行控制错误。
    fn state<C>(&mut self, budget: &mut Budget<'_, C>) -> Result<&'static str, C> {
        unwrap_tls(tls::state(&mut self.session, || budget.check()))
    }

    /// 顺序送入完全接纳的有界密文片段。
    fn feed<C>(&mut self, input: &[u8], budget: &mut Budget<'_, C>) -> Result<(), C> {
        let mut values = allocate(input.len().min(CHECKPOINT_BYTES))?;
        for chunk in input.chunks(CHECKPOINT_BYTES) {
            fill_values(&mut values, chunk, budget)?;
            unwrap_tls(tls::feed_in(
                &mut self.session,
                &values,
                self.mask,
                || budget.check(),
                || Ok(()),
            ))?;
        }
        Ok(())
    }

    /// 将 B7 验证后的应用明文移出到暂存区。
    fn plaintext<C>(&mut self, output: &mut [u8], budget: &mut Budget<'_, C>) -> Result<usize, C> {
        let max = RuntimeValue::Int(output.len() as i64);
        let values = unwrap_tls(tls::take_in(
            &mut self.session,
            &max,
            self.mask,
            true,
            || budget.check(),
            || Ok(()),
        ))?;
        for (destination, source) in output
            .chunks_mut(CHECKPOINT_NODES)
            .zip(values.chunks(CHECKPOINT_NODES))
        {
            budget.check()?;
            for (byte, value) in destination.iter_mut().zip(source) {
                *byte = xiao_runtime::component_support::values::byte_value(value)
                    .map_err(|_| Error::Internal)?;
            }
        }
        budget.check()?;
        Ok(values.len())
    }

    /// 完整发出 B7 的待发送队列，短写继续剩余后缀。
    fn flush<C>(
        &mut self,
        socket: &TcpStream,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let max = RuntimeValue::Int(CHECKPOINT_BYTES as i64);
        let mut bytes = [0; CHECKPOINT_BYTES];
        loop {
            let values = unwrap_tls(tls::take_in(
                &mut self.session,
                &max,
                self.mask,
                false,
                || budget.check(),
                || Ok(()),
            ))?;
            if values.is_empty() {
                return Ok(());
            }
            for (destination, source) in bytes
                .chunks_mut(CHECKPOINT_NODES)
                .zip(values.chunks(CHECKPOINT_NODES))
            {
                budget.check()?;
                for (byte, value) in destination.iter_mut().zip(source) {
                    *byte = xiao_runtime::component_support::values::byte_value(value)
                        .map_err(|_| Error::Internal)?;
                }
            }
            host::write(socket, &bytes[..values.len()], wait, budget)?;
        }
    }

    /// 排队一次 B7 关闭通知并推进待写密文。
    fn finish<C>(
        &mut self,
        socket: &TcpStream,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        unwrap_tls(tls::finish(&mut self.session, self.mask, || budget.check()))?;
        self.flush(socket, wait, budget)
    }

    /// 用 B7 验证对端的通知与 TLS 记录完整性。
    fn eof<C>(&mut self, budget: &mut Budget<'_, C>) -> Result<(), C> {
        unwrap_tls(tls::eof(&mut self.session, self.mask, || budget.check()))
    }

    /// 已知关闭时，验证对端通知和最后一条记录的完整性。
    fn close_observed<C>(
        &mut self,
        socket: &TcpStream,
        wait: &Wait,
        budget: &mut Budget<'_, C>,
    ) -> Result<(), C> {
        let closed = self.finish(socket, wait, budget);
        if matches!(closed, Err(Failure::Interrupted(_))) {
            return closed;
        }
        self.eof(budget)?;
        closed
    }
}

/// 按数组检查点生成既有 B7 入口所需的字节表示。
fn fill_values<C>(
    values: &mut Vec<RuntimeValue>,
    bytes: &[u8],
    budget: &mut Budget<'_, C>,
) -> Result<(), C> {
    values.clear();
    for bytes in bytes.chunks(CHECKPOINT_NODES) {
        budget.check()?;
        values.extend(bytes.iter().map(|&byte| RuntimeValue::Int(i64::from(byte))));
    }
    Ok(())
}

/// B7 中断仍以 B3 的通道返回。依赖的固定错误折为 HTTP 的冻结身份。
fn unwrap_tls<T, C>(result: Result<T, Failure<C>>) -> Result<T, C> {
    match result {
        Ok(value) => Ok(value),
        Err(Failure::Interrupted(interruption)) => Err(interruption),
        Err(Failure::Runtime(error)) => Err(match error.code() {
            ALLOCATION_CODE => error.into(),
            "TLS_TIMEOUT" => Error::Timeout.into(),
            "TLS_LIMIT_EXCEEDED" | "CRYPTO_LIMIT_EXCEEDED" => Error::Limit.into(),
            _ => Error::Tls.into(),
        }),
    }
}
