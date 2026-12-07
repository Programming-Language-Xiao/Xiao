//! B7 私有 TLS 客户端。外层负责请求槽、归属、别名与代际。

/// 有界记录缓冲与擦除队列。
mod buffer;
/// TLS 配置、信任锚与握手选项。
mod config;
/// 使用进程内对端验证冻结契约。
#[cfg(test)]
mod tests;

use std::fmt;
use std::io::{self, BufRead, Write};
use std::sync::Arc;
use std::sync::atomic::AtomicUsize;

use rustls::{ClientConnection, IoState};
use xiao_intrinsics::Capability;
use zeroize::Zeroize;

use crate::crypto::{Reservation, ValidatedBytes, reserve, validate_bytes};
use crate::csprng::{Slot, reserve_entropy};
use crate::operation_control::{CheckpointResult, Control, Failure, Result};
use crate::resources::require_capability;
use crate::time::{TimeContext, TimeUnit, int_argument, unit_argument};
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

use self::buffer::{PendingOutput, Queue, RECORD_OVERHEAD, Record};
use self::config::Alpn;
pub(crate) use self::config::validate_hostname;

/// 每次接纳或交付的字节片段上限。
const CHUNK_BYTES: usize = 16_384;
/// 每类待交付队列的单向上限。
const QUEUE_BYTES: usize = 131_072;
/// 握手期间的单方向线上字节上限。
const HANDSHAKE_BYTES: usize = 262_144;
/// 整个会话的单方向线上字节上限。
const SESSION_BYTES: usize = 16_777_216;
/// 为一个活动引擎在共享账本中预留的峰值预算。
const SESSION_PEAK_BYTES: usize = 2_097_152;
/// 全进程同时存活的会话句柄上限。
const MAX_SESSIONS: usize = 32;
/// 单次创建可配置的绝对期限上限。
const MAX_TIMEOUT_MS: i64 = 120_000;
/// 剩余时间从纳秒向上换算为毫秒的单位。
const NS_PER_MS: u64 = 1_000_000;
/// 本端关闭通知的完整加密记录长度。
const CLOSE_BYTES: usize = RECORD_OVERHEAD + 2;
/// 一条 KeyUpdate 消息的完整加密记录长度。
const KEY_UPDATE_BYTES: usize = RECORD_OVERHEAD + 5;
/// 客户端握手消息的保守出站余量，覆盖重试 ClientHello 和 Finished。
const HANDSHAKE_OUTPUT_ROOM: usize = 4_096;

/// 由会话槽守卫维护的进程级计数。
static LIVE_SESSIONS: AtomicUsize = AtomicUsize::new(0);

/// 读取证据运行中已预约的会话槽数。
#[cfg(feature = "b7-evidence")]
pub(crate) fn sessions_used() -> usize {
    LIVE_SESSIONS.load(std::sync::atomic::Ordering::Relaxed)
}

/// 引擎内部结果，进入诊断前只携带固定失败类别。
type EngineResult<T> = std::result::Result<T, Abort>;

/// TLS 诊断只保留类别。依赖错误和协议负载不离开内核。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Abort {
    Engine,
    Protocol,
    Certificate,
    Alpn,
    Truncated,
    Clock,
    Limit,
    Timeout,
    Interrupted,
}

impl Abort {
    /// 按故障类别丢弃 rustls 原始错误，包括证书错误上下文。
    fn rustls(error: rustls::Error) -> Self {
        match error {
            rustls::Error::InvalidCertificate(_) | rustls::Error::NoCertificatesPresented => {
                Self::Certificate
            }
            rustls::Error::FailedToGetCurrentTime => Self::Clock,
            rustls::Error::FailedToGetRandomBytes => Self::Engine,
            rustls::Error::NoApplicationProtocol
            | rustls::Error::AlertReceived(rustls::AlertDescription::NoApplicationProtocol) => {
                Self::Alpn
            }
            _ => Self::Protocol,
        }
    }

    /// 将内部类别转换成固定、脱敏的 Runtime 诊断。
    fn runtime(self) -> RuntimeError {
        match self {
            Self::Limit => limit_error(),
            Self::Timeout => tls_error(
                "TLS_TIMEOUT",
                "runtime.tls_timeout",
                "TLS 会话期限已到",
                RuntimeErrorKind::Resource,
            ),
            _ => failed_error(),
        }
    }
}

/// 已发布的阶段，失败时只保留内部原因枚举。
#[derive(Clone, Copy, PartialEq, Eq)]
enum Phase {
    Handshaking,
    Open,
    Closing,
    Closed,
    Failed(Abort),
}

impl Phase {
    /// 返回冻结的 ASCII 阶段名。
    fn name(self) -> &'static str {
        match self {
            Self::Handshaking => "handshaking",
            Self::Open => "open",
            Self::Closing => "closing",
            Self::Closed => "closed",
            Self::Failed(_) => "failed",
        }
    }

    /// 判断阶段是否已结束，终态无需再读取期限。
    fn terminal(self) -> bool {
        matches!(self, Self::Closed | Self::Failed(_))
    }
}

/// Runtime 独占的客户端状态。销毁后保留幂等清理所需的失活标记。
pub(crate) struct TlsSession {
    phase: Option<Phase>,
    live: Option<Live>,
    clock: Arc<TimeContext>,
    deadline_ns: i64,
    inbound: Usage,
    outbound: Usage,
    slot: Option<Slot>,
}

impl fmt::Debug for TlsSession {
    /// 只呈现固定类型文本，隐藏引擎、地址与缓冲。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("TlsSession")
    }
}

/// 单方向用量，握手计数为线上字节计数的子集。
#[derive(Default)]
struct Usage {
    wire: usize,
    handshake: usize,
}

impl Usage {
    /// 取线上额度及握手适用额度的较小值。
    fn room(&self, handshaking: bool) -> usize {
        let room = SESSION_BYTES - self.wire;
        if handshaking {
            room.min(HANDSHAKE_BYTES - self.handshake)
        } else {
            room
        }
    }

    /// 记入已接纳输入或已排队输出的字节。
    fn add(&mut self, count: usize, handshaking: bool) {
        self.wire += count;
        self.add_handshake(count, handshaking);
    }

    /// 将已计费线上字节归入握手子额度。
    fn add_handshake(&mut self, count: usize, handshaking: bool) {
        if handshaking {
            self.handshake += count;
        }
    }
}

/// 仍需保留引擎或排空认证数据的资源。
struct Live {
    engine: Option<ClientConnection>,
    record: Record,
    plaintext: Queue,
    ciphertext: Queue,
    alpn: Alpn,
    peer_closed: bool,
    local_finished: bool,
    _protected: Reservation,
}

impl Live {
    /// 预置 Runtime 缓冲，失败时归还全部已分配资源。
    fn allocate(alpn: Alpn, protected: Reservation) -> RuntimeResult<Self> {
        Ok(Self {
            engine: None,
            record: Record::allocate()?,
            plaintext: Queue::allocate()?,
            ciphertext: Queue::allocate()?,
            alpn,
            peer_closed: false,
            local_finished: false,
            _protected: protected,
        })
    }

    /// 借用已启动引擎，调用方先核验活动阶段。
    fn engine(&mut self) -> &mut ClientConnection {
        self.engine.as_mut().expect("运行中的 TLS 引擎")
    }

    /// 每次只处理一条完整记录，及时移出 rustls 的已认证明文。
    fn process_record(&mut self) -> EngineResult<(bool, IoState)> {
        let mut wire = self.record.bytes();
        let engine = self.engine.as_mut().expect("运行中的 TLS 引擎");
        let io = loop {
            if engine.read_tls(&mut wire).map_err(|_| Abort::Protocol)? == 0 {
                return Err(Abort::Protocol);
            }
            let io = engine.process_new_packets().map_err(Abort::rustls)?;
            if wire.is_empty() {
                break io;
            }
        };
        self.record.clear();
        let handshaking = engine.is_handshaking();
        if !handshaking && engine.alpn_protocol() != self.alpn.expected() {
            return Err(Abort::Alpn);
        }
        if handshaking && io.plaintext_bytes_to_read() != 0 {
            return Err(Abort::Engine);
        }
        let mut plaintext = io.plaintext_bytes_to_read();
        let mut reader = engine.reader();
        while plaintext != 0 {
            let bytes = reader.fill_buf().map_err(|_| Abort::Engine)?;
            let count = bytes.len();
            if count == 0 || count > plaintext {
                return Err(Abort::Engine);
            }
            self.plaintext.append(bytes)?;
            reader.consume(count);
            plaintext -= count;
        }
        Ok((handshaking, io))
    }

    /// 按出站额度将待发记录移入 Runtime 密文队列。
    fn collect_output(&mut self, usage: &mut Usage, handshaking: bool) -> EngineResult<()> {
        let engine = self.engine.as_mut().expect("运行中的 TLS 引擎");
        while engine.wants_write() {
            let mut writer = self.ciphertext.writer(usage.room(handshaking));
            let count = engine.write_tls(&mut writer).map_err(|error| {
                if error.kind() == io::ErrorKind::WriteZero {
                    Abort::Limit
                } else {
                    Abort::Engine
                }
            })?;
            if count == 0 {
                return Err(Abort::Engine);
            }
            usage.add(count, handshaking);
        }
        Ok(())
    }
}

impl TlsSession {
    /// 传输层借读边界，分别报告已认证的对端关闭及未完成的密文记录。
    pub(crate) fn transport_boundary(&self) -> (bool, bool) {
        let peer_closed = self.phase == Some(Phase::Closed)
            || self.live.as_ref().is_some_and(|live| live.peer_closed);
        let partial = self
            .live
            .as_ref()
            .is_some_and(|live| !live.record.is_empty());
        (peer_closed, partial)
    }

    /// 读取阶段，已销毁的状态返回失活错误。
    fn phase(&self) -> RuntimeResult<Phase> {
        self.phase.ok_or_else(RuntimeError::resource_closed)
    }

    /// 在允许访问活动资源的阶段借用会话私有缓冲。
    fn live_mut(&mut self) -> &mut Live {
        self.live.as_mut().expect("运行中的 TLS 缓冲")
    }

    /// 擦除所有未交付内容，保留已观察的首个失败原因。
    fn fail(&mut self, reason: Abort) {
        if self
            .phase
            .is_some_and(|phase| !matches!(phase, Phase::Failed(_)))
        {
            self.live = None;
            self.phase = Some(Phase::Failed(reason));
        }
    }

    /// 任一已观察的根中断都终止会话，包括预分配与发布阶段。
    fn controlled<T, C>(
        &mut self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
        operation: impl FnOnce(&mut Self, &mut Control<'_, C>) -> Result<T, C>,
    ) -> Result<T, C> {
        let result =
            Control::begin(&mut checkpoint).and_then(|mut control| operation(self, &mut control));
        if matches!(result, Err(Failure::Interrupted(_))) {
            self.fail(Abort::Interrupted);
        }
        result
    }

    /// 从绝对截止计算安全差值，过期或时钟失效时清理会话。
    fn remaining_ns(&mut self) -> RuntimeResult<u64> {
        if self.phase()?.terminal() {
            return Ok(0);
        }
        let remaining = match self.clock.monotonic(TimeUnit::Nanoseconds) {
            Ok(now) if now < self.deadline_ns => return Ok((self.deadline_ns - now) as u64),
            Ok(_) => Abort::Timeout,
            Err(_) => Abort::Clock,
        };
        self.fail(remaining);
        Err(remaining.runtime())
    }

    /// 根控制先于会话期限，避免遮蔽上层中断。
    fn check<C>(&mut self, control: &mut Control<'_, C>) -> Result<(), C> {
        control.check()?;
        self.remaining_ns()?;
        Ok(())
    }

    /// 在有界引擎操作前后检查控制，失败关闭后才交付错误。
    fn update<T, C>(
        &mut self,
        control: &mut Control<'_, C>,
        operation: impl FnOnce(&mut Self) -> EngineResult<T>,
    ) -> Result<T, C> {
        self.check(control)?;
        let result = operation(self);
        self.check(control)?;
        result.map_err(|reason| {
            self.fail(reason);
            reason.runtime().into()
        })
    }

    /// 按会话的出站账本收集引擎记录。
    fn collect_output(&mut self, handshaking: bool) -> EngineResult<()> {
        self.live
            .as_mut()
            .expect("运行中的 TLS 缓冲")
            .collect_output(&mut self.outbound, handshaking)
    }

    /// 处理一条完整记录，并按开始时的阶段记入握手额度。
    fn ingest_record(&mut self, wire: &mut &[u8]) -> EngineResult<()> {
        let handshaking = self.phase == Some(Phase::Handshaking);
        let live = self.live.as_mut().expect("运行中的 TLS 缓冲");
        if live.peer_closed {
            return Err(Abort::Protocol);
        }
        let before = wire.len();
        let complete = live.record.append(wire)?;
        let consumed = before - wire.len();
        if handshaking && consumed > HANDSHAKE_BYTES - self.inbound.handshake {
            return Err(Abort::Limit);
        }
        self.inbound.add_handshake(consumed, handshaking);
        if complete {
            let (still_handshaking, io) = live.process_record()?;
            live.peer_closed = io.peer_has_closed();
            if !still_handshaking {
                self.phase = Some(if live.peer_closed || live.local_finished {
                    Phase::Closing
                } else {
                    Phase::Open
                });
            }
            self.collect_output(handshaking)?;
        }
        Ok(())
    }

    /// 双方认证通知已齐备且密文交接后立即丢弃流量引擎。
    fn close_if_ready(&mut self) {
        if self.phase != Some(Phase::Closing) {
            return;
        }
        let live = self.live_mut();
        if live.local_finished && live.peer_closed && live.ciphertext.len() == 0 {
            live.engine = None;
            self.phase = Some(Phase::Closed);
            self.release_if_drained();
        }
    }

    /// 终态明文队列排空后归还活动会话的保护预算。
    fn release_if_drained(&mut self) {
        if self.phase == Some(Phase::Closed)
            && self
                .live
                .as_ref()
                .is_some_and(|live| live.plaintext.len() == 0)
        {
            self.live = None;
        }
    }
}

/// 固定 TLS 1.3 配置，预留会话资源并生成首段待发密文。
#[cfg(test)]
pub(crate) fn client<C>(
    server_name: &RuntimeValue,
    alpn: &RuntimeValue,
    timeout_ms: &RuntimeValue,
    clock: Arc<TimeContext>,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<TlsSession, C> {
    client_in(
        server_name,
        alpn,
        timeout_ms,
        clock,
        capabilities,
        checkpoint,
        || Ok(()),
    )
}

/// 在读取时钟与启动引擎前预留请求句柄。
pub(crate) fn client_in<C>(
    server_name: &RuntimeValue,
    alpn: &RuntimeValue,
    timeout_ms: &RuntimeValue,
    clock: Arc<TimeContext>,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
    prepare: impl FnOnce() -> RuntimeResult<()>,
) -> Result<TlsSession, C> {
    client_inner(
        server_name,
        alpn,
        timeout_ms,
        clock,
        capabilities,
        checkpoint,
        prepare,
        #[cfg(any(test, feature = "b8-evidence"))]
        None,
    )
}

/// 按冻结顺序校验并预约，单测可替换信任快照验证证书路径。
#[allow(
    clippy::too_many_arguments,
    reason = "测试专用信任快照和生产入口共用检查路径"
)]
fn client_inner<C>(
    server_name: &RuntimeValue,
    alpn: &RuntimeValue,
    timeout_ms: &RuntimeValue,
    clock: Arc<TimeContext>,
    capabilities: u64,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    prepare: impl FnOnce() -> RuntimeResult<()>,
    #[cfg(any(test, feature = "b8-evidence"))] test_roots: Option<rustls::RootCertStore>,
) -> Result<TlsSession, C> {
    let name = unit_argument(server_name)?;
    let alpn = unit_argument(alpn)?;
    let timeout_ms = int_argument(timeout_ms)?;
    require_clock(capabilities)?;
    require_capability(capabilities, Capability::Crypto)?;
    let mut control = Control::begin(&mut checkpoint)?;
    name.with_str(|raw| {
        config::validate_hostname(raw)?;
        let alpn = alpn.with_str(Alpn::parse)??;
        if !(1..=MAX_TIMEOUT_MS).contains(&timeout_ms) {
            return Err(invalid_option().into());
        }
        let start_ns = clock.monotonic(TimeUnit::Nanoseconds);
        let slot = Slot::acquire(&LIVE_SESSIONS, MAX_SESSIONS).ok_or_else(limit_error)?;
        let _entropy = reserve_entropy().ok_or_else(limit_error)?;
        let protected = Reservation::acquire(SESSION_PEAK_BYTES).ok_or_else(limit_error)?;
        let option_bytes = raw.len()
            + alpn
                .expected()
                .map_or(0, |bytes| bytes.len() + size_of::<Vec<u8>>());
        let _temporary = temporary(option_bytes)?;
        let (mut live, (name, protocols)) = control.host(|| {
            prepare()?;
            let options = config::options(raw, &alpn)?;
            Ok::<_, RuntimeError>((Live::allocate(alpn, protected)?, options))
        })??;
        let deadline_ns = start_ns
            .ok()
            .and_then(|now| now.checked_add(timeout_ms * NS_PER_MS as i64))
            .ok_or_else(|| Abort::Clock.runtime())?;
        let mut outbound = Usage::default();
        control
            .host(|| -> EngineResult<()> {
                let mut engine = config::start(
                    name,
                    protocols,
                    Arc::clone(&clock),
                    #[cfg(any(test, feature = "b8-evidence"))]
                    test_roots,
                )?;
                engine.set_buffer_limit(Some(QUEUE_BYTES));
                live.engine = Some(engine);
                live.collect_output(&mut outbound, true)?;
                #[cfg(feature = "b7-evidence")]
                crate::b7_evidence::observe(crate::b7_evidence::Event::TlsHelloStaged {
                    bytes: outbound.wire,
                });
                Ok(())
            })?
            .map_err(|reason| reason.runtime())?;
        let mut session = TlsSession {
            phase: Some(Phase::Handshaking),
            live: Some(live),
            clock,
            deadline_ns,
            inbound: Usage::default(),
            outbound,
            slot: Some(slot),
        };
        session.check(&mut control)?;
        control.finish(session)
    })?
}

/// 回环互操作用独立信任锚，仍经过 B7 的默认 WebPKI 验证。
#[cfg(any(test, feature = "b8-evidence"))]
pub(crate) fn client_with_test_roots<C>(
    server_name: &RuntimeValue,
    alpn: &RuntimeValue,
    timeout_ms: &RuntimeValue,
    clock: Arc<TimeContext>,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
    roots: rustls::RootCertStore,
) -> Result<TlsSession, C> {
    client_inner(
        server_name,
        alpn,
        timeout_ms,
        clock,
        capabilities,
        checkpoint,
        || Ok(()),
        Some(roots),
    )
}

/// 测试 TLS 对端沿用 B7 的固定密码提供者。
#[cfg(any(test, feature = "b8-evidence"))]
pub(crate) fn test_provider() -> rustls::crypto::CryptoProvider {
    config::provider()
}

/// 接纳一个完整调用片段，认证和协商检查结束后返回已提交阶段。
#[cfg(test)]
pub(crate) fn feed<C>(
    session: &mut TlsSession,
    wire: &[RuntimeValue],
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<&'static str, C> {
    feed_in(session, wire, capabilities, checkpoint, || Ok(()))
}

/// 在引擎接纳输入前完成阶段输出的分配。
pub(crate) fn feed_in<C>(
    session: &mut TlsSession,
    wire: &[RuntimeValue],
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
    prepare: impl FnOnce() -> RuntimeResult<()>,
) -> Result<&'static str, C> {
    require_clock(capabilities)?;
    require_capability(capabilities, Capability::Crypto)?;
    session.controlled(checkpoint, |session, control| {
        let phase = session.phase()?;
        validate_length(wire.len(), 0)?;
        let validated_wire = validate_bytes(wire, control)?;
        session.check(control)?;
        if phase.terminal() || (!wire.is_empty() && session.live_mut().peer_closed) {
            return Err(state_error().into());
        }
        if wire.len() > session.inbound.room(false) {
            return Err(limit_error().into());
        }
        let handshaking = phase == Phase::Handshaking;
        let handshake_room = HANDSHAKE_BYTES - session.inbound.handshake;
        let live = session.live_mut();
        let preview = live.record.preview(wire, control)?;
        if handshaking && preview.first_bytes > handshake_room {
            return Err(limit_error().into());
        }
        let _entropy = if handshaking && preview.complete {
            Some(reserve_entropy().ok_or_else(limit_error)?)
        } else {
            None
        };
        let output_room = if handshaking {
            HANDSHAKE_OUTPUT_ROOM
        } else if !live.local_finished {
            KEY_UPDATE_BYTES
        } else {
            0
        };
        if preview.plaintext > live.plaintext.room()
            || (preview.complete && output_room > live.ciphertext.room())
        {
            return Err(backpressure_error().into());
        }
        let (scratch, _temporary) = stage_input(validated_wire, control)?;
        prepare()?;
        session.check(control)?;
        session.inbound.add(wire.len(), false);
        let mut wire = scratch.0.as_slice();
        while !wire.is_empty() {
            session.update(control, |session| session.ingest_record(&mut wire))?;
        }
        // rustls 暂存至多一条对端 KeyUpdate 的回应。此处转入同一个有界发送队列。
        if preview.complete
            && session.phase != Some(Phase::Handshaking)
            && !session.live_mut().local_finished
        {
            session.update(control, |session| {
                let engine = session.live_mut().engine();
                engine.writer().write(&[]).map_err(|_| Abort::Engine)?;
                session.collect_output(false)
            })?;
        }
        session.check(control)?;
        session.close_if_ready();
        Ok(session.phase()?.name())
    })
}

/// 原子接纳一片应用数据并将密文排队。
pub(crate) fn write<C>(
    session: &mut TlsSession,
    data: &[RuntimeValue],
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<usize, C> {
    require_clock(capabilities)?;
    session.controlled(checkpoint, |session, control| {
        let phase = session.phase()?;
        validate_length(data.len(), 1)?;
        let validated_data = validate_bytes(data, control)?;
        session.check(control)?;
        if phase != Phase::Open {
            return Err(state_error().into());
        }
        let wire_bytes = data.len() + RECORD_OVERHEAD;
        if wire_bytes > session.outbound.room(false) {
            return Err(limit_error().into());
        }
        if wire_bytes > session.live_mut().ciphertext.room() {
            return Err(backpressure_error().into());
        }
        let (scratch, _temporary) = stage_input(validated_data, control)?;
        session.update(control, |session| {
            let sent = session.outbound.wire;
            let count = session
                .live_mut()
                .engine()
                .writer()
                .write(&scratch.0)
                .map_err(|_| Abort::Engine)?;
            if count != data.len() {
                return Err(Abort::Engine);
            }
            session.collect_output(false)?;
            if session.outbound.wire - sent != wire_bytes {
                return Err(Abort::Engine);
            }
            Ok(count)
        })
    })
}

/// 取出供调用方按顺序交付的密文。
#[cfg(test)]
pub(crate) fn take_output<C>(
    session: &mut TlsSession,
    max_bytes: &RuntimeValue,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    take_in(session, max_bytes, capabilities, false, checkpoint, || {
        Ok(())
    })
}

/// 取出已认证的应用明文。
#[cfg(test)]
pub(crate) fn read<C>(
    session: &mut TlsSession,
    max_bytes: &RuntimeValue,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    take_in(
        session,
        max_bytes,
        capabilities,
        true,
        checkpoint,
        || Ok(()),
    )
}

/// 各取出入口可借读的队列方向。
#[derive(Clone, Copy)]
enum Output {
    Plaintext,
    Ciphertext,
}

impl Output {
    /// 选择当前入口有权移出的队列。
    fn queue(self, live: &mut Live) -> &mut Queue {
        match self {
            Self::Plaintext => &mut live.plaintext,
            Self::Ciphertext => &mut live.ciphertext,
        }
    }
}

/// 共用取出顺序，分配失败时保留队列，根中断时禁止交付结果。
pub(crate) fn take_in<C>(
    session: &mut TlsSession,
    max_bytes: &RuntimeValue,
    capabilities: u64,
    plaintext: bool,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
    prepare: impl FnOnce() -> RuntimeResult<()>,
) -> Result<Vec<RuntimeValue>, C> {
    let output = if plaintext {
        Output::Plaintext
    } else {
        Output::Ciphertext
    };
    let max_bytes = int_argument(max_bytes)?;
    require_clock(capabilities)?;
    session.controlled(checkpoint, |session, control| {
        let phase = session.phase()?;
        let max_bytes = usize::try_from(max_bytes).map_err(|_| length_error())?;
        validate_length(max_bytes, 1)?;
        session.check(control)?;
        if matches!(phase, Phase::Failed(_))
            || (phase == Phase::Handshaking && matches!(output, Output::Plaintext))
        {
            return Err(state_error().into());
        }
        let (count, result, _temporary) = match session.live.as_mut() {
            Some(live) => {
                let queue = output.queue(live);
                let count = queue.len().min(max_bytes);
                let temporary = temporary(count * size_of::<RuntimeValue>())?;
                let result = queue.stage(count, control)?;
                (count, Some(result), Some(temporary))
            }
            None => (0, None, None),
        };
        prepare()?;
        session.check(control)?;
        if let Some(live) = session.live.as_mut() {
            output.queue(live).consume(count);
        }
        session.check(control)?;
        session.close_if_ready();
        session.release_if_drained();
        Ok(result.map_or_else(Vec::new, PendingOutput::release))
    })
}

/// 接纳底层传输结束前，确认已通过认证的关闭通知且没有残缺密文。
pub(crate) fn eof<C>(
    session: &mut TlsSession,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<(), C> {
    require_clock(capabilities)?;
    session.controlled(checkpoint, |session, control| {
        let phase = session.phase()?;
        session.check(control)?;
        match phase {
            Phase::Failed(_) => Err(state_error().into()),
            Phase::Closed => control.finish(()),
            _ => session.update(control, |session| {
                let live = session.live_mut();
                if live.peer_closed && live.record.is_empty() {
                    Ok(())
                } else {
                    Err(Abort::Truncated)
                }
            }),
        }
    })
}

/// 只排队一次本端 close_notify，已确认的明文仍可排空。
pub(crate) fn finish<C>(
    session: &mut TlsSession,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<(), C> {
    require_clock(capabilities)?;
    session.controlled(checkpoint, |session, control| {
        let phase = session.phase()?;
        session.check(control)?;
        match phase {
            Phase::Failed(_) | Phase::Handshaking => return Err(state_error().into()),
            Phase::Closed => return control.finish(()),
            _ => {}
        }
        let live = session.live_mut();
        if live.local_finished {
            return control.finish(());
        }
        if CLOSE_BYTES > live.ciphertext.room() {
            return Err(backpressure_error().into());
        }
        let _temporary = temporary(CLOSE_BYTES)?;
        let mut scratch = Scratch(reserve(CLOSE_BYTES, "无法分配 TLS 关闭通知缓冲区")?);
        scratch.0.resize(CLOSE_BYTES, 0);
        session.update(control, |session| {
            if CLOSE_BYTES > session.outbound.room(false) {
                return Err(Abort::Engine);
            }
            let live = session.live_mut();
            let engine = live.engine();
            engine.send_close_notify();
            let mut sink = scratch.0.as_mut_slice();
            let count = engine.write_tls(&mut sink).map_err(|_| Abort::Engine)?;
            if count != CLOSE_BYTES || engine.wants_write() {
                return Err(Abort::Engine);
            }
            live.ciphertext.append(&scratch.0)?;
            live.local_finished = true;
            session.outbound.add(count, false);
            session.phase = Some(Phase::Closing);
            Ok(())
        })
    })
}

/// 读取绝对期限的剩余毫秒，终态返回零。
pub(crate) fn remaining_ms<C>(
    session: &mut TlsSession,
    capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<u64, C> {
    require_clock(capabilities)?;
    session.controlled(checkpoint, |session, control| {
        session.phase()?;
        control.check()?;
        let remaining = session.remaining_ns()?;
        control.finish(remaining.div_ceil(NS_PER_MS))
    })
}

/// 读取已发布阶段，无取时或引擎推进。
pub(crate) fn state<C>(
    session: &mut TlsSession,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<&'static str, C> {
    session.controlled(checkpoint, |session, control| {
        control.finish(session.phase()?.name())
    })
}

/// 清理引擎、未交付队列和会话槽，再交付已观察的根中断。
pub(crate) fn destroy<C>(
    session: &mut TlsSession,
    checkpoint: impl FnOnce() -> CheckpointResult<C>,
) -> Result<(), C> {
    session.live = None;
    session.phase = None;
    session.slot = None;
    checkpoint().map_err(Failure::Interrupted)
}

/// 仅在一次入口调用期间存活的紧凑字节副本。
struct Scratch(Vec<u8>);

impl Drop for Scratch {
    /// 擦除输入副本、待发明文或未交付的关闭记录。
    fn drop(&mut self) {
        self.0.as_mut_slice().zeroize();
        #[cfg(test)]
        tests::observe_wipe(&self.0);
    }
}

/// 在引擎更新前完成保护预算、预分配与受控复制。
fn stage_input<C>(
    values: ValidatedBytes<'_>,
    control: &mut Control<'_, C>,
) -> Result<(Scratch, Reservation), C> {
    let protected = temporary(values.len())?;
    let mut scratch = Scratch(reserve(values.len(), "无法分配 TLS 片段暂存区")?);
    values.copy_to(&mut scratch.0, control)?;
    Ok((scratch, protected))
}

/// 先于所有单调钟和墙钟读取核验授权。
fn require_clock(capabilities: u64) -> RuntimeResult<()> {
    require_capability(capabilities, Capability::Clock)
}

/// 申请共享的操作保护预算，失败时使用通用密码资源诊断。
fn temporary(bytes: usize) -> RuntimeResult<Reservation> {
    Reservation::acquire(bytes).ok_or_else(|| {
        tls_error(
            "CRYPTO_LIMIT_EXCEEDED",
            "runtime.crypto_limit_exceeded",
            "TLS 操作超出临时空间限额",
            RuntimeErrorKind::Resource,
        )
    })
}

/// 在读数组元素或创建结果槽前核对片段长度。
fn validate_length(length: usize, minimum: usize) -> RuntimeResult<()> {
    if (minimum..=CHUNK_BYTES).contains(&length) {
        Ok(())
    } else {
        Err(length_error())
    }
}

/// 只以静态文本构造 TLS 诊断，不附带对端负载。
fn tls_error(
    code: &'static str,
    key: &'static str,
    message: &'static str,
    kind: RuntimeErrorKind,
) -> RuntimeError {
    RuntimeError::new(kind, code, key, message)
}

/// 拒绝超出冻结格式的域名、ALPN 或期限参数。
fn invalid_option() -> RuntimeError {
    tls_error(
        "TLS_INVALID_OPTION",
        "runtime.tls_invalid_option",
        "TLS 域名、ALPN 或期限参数无效",
        RuntimeErrorKind::Other,
    )
}

/// 拒绝超出单次传输范围的调用。
fn length_error() -> RuntimeError {
    tls_error(
        "TLS_INVALID_LENGTH",
        "runtime.tls_invalid_length",
        "TLS 单次片段或取出量超界",
        RuntimeErrorKind::Other,
    )
}

/// 报告握手、方向或进程级资源额度耗尽。
fn limit_error() -> RuntimeError {
    tls_error(
        "TLS_LIMIT_EXCEEDED",
        "runtime.tls_limit_exceeded",
        "TLS 会话超出资源限额",
        RuntimeErrorKind::Resource,
    )
}

/// 报告当前阶段不接纳本次操作。
fn state_error() -> RuntimeError {
    tls_error(
        "TLS_STATE",
        "runtime.tls_state",
        "当前 TLS 阶段不接纳此操作",
        RuntimeErrorKind::Other,
    )
}

/// 通知调用者先排空队列再重试同一片段。
fn backpressure_error() -> RuntimeError {
    tls_error(
        "TLS_BACKPRESSURE",
        "runtime.tls_backpressure",
        "TLS 队列暂满",
        RuntimeErrorKind::Resource,
    )
}

/// 交付引擎、验证和传输截断通用的失败诊断。
fn failed_error() -> RuntimeError {
    tls_error(
        "TLS_FAILED",
        "runtime.tls_failed",
        "TLS 会话失败",
        RuntimeErrorKind::Other,
    )
}
