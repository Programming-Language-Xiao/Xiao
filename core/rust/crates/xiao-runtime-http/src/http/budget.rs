//! 调用、阶段、进度及停机期限统一由同一调用线程检查。

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use xiao_runtime::component_support::values::{Failure, Result};

use super::{Error, Run, checkpoint};

/// 读写阶段连续无实际传输进度的最长时间。
pub(super) const NO_PROGRESS: Duration = Duration::from_secs(1);
/// 有序停机和单次关闭共享的最长清退预算。
pub(super) const DRAIN: Duration = Duration::from_secs(2);
/// 与 B3 宿主等待一致的最长安全点间隔。
pub(super) const CHECK_INTERVAL: Duration = Duration::from_millis(5);

/// 为一次交换保留运行控制及逐层收紧的绝对期限。
pub(super) struct Budget<'a, C> {
    run: Run<'a, C>,
    drain: Option<&'a OnceLock<Instant>>,
    live: &'a dyn Fn() -> bool,
    absolute: Instant,
    phase: Instant,
    connection: Option<Instant>,
    progress: Option<Instant>,
}

impl<'a, C> Budget<'a, C> {
    /// 从调用入口建立唯一的绝对期限。
    pub(super) fn new<'run: 'a>(
        run: Run<'run, C>,
        start: Instant,
        total: Duration,
        drain: Option<&'a OnceLock<Instant>>,
        live: &'a dyn Fn() -> bool,
    ) -> Self {
        Self::until(run, start + total, drain, live)
    }

    /// 为已接入交换保留原拉取阶段确定的绝对期限。
    pub(super) fn until<'run: 'a>(
        run: Run<'run, C>,
        absolute: Instant,
        drain: Option<&'a OnceLock<Instant>>,
        live: &'a dyn Fn() -> bool,
    ) -> Self {
        let Run {
            checkpoint,
            deadline,
            wake,
            prepare,
            handlers,
        } = run;
        Self {
            run: Run {
                checkpoint,
                deadline,
                wake,
                prepare,
                handlers,
            },
            drain,
            live,
            absolute,
            phase: absolute,
            connection: None,
            progress: None,
        }
    }

    /// 只推进阶段，原总期限不变。
    pub(super) fn phase(&mut self, limit: Duration, io: bool) -> Result<(), C> {
        self.check()?;
        let now = Instant::now();
        self.phase = now + limit;
        self.progress = io.then_some(now + NO_PROGRESS);
        Ok(())
    }

    /// TCP 与 TLS 的剩余寿命截断后续阶段。
    pub(super) fn connection(&mut self, end: Option<Instant>) {
        self.connection = end;
    }

    /// 传给 B7 的连接寿命。握手仍由 check 检查本次调用的全部期限。
    pub(super) fn connection_deadline(&self) -> Instant {
        self.connection
            .unwrap_or_else(|| self.session_deadline_without_connection())
    }

    /// 清退可以收紧当前阶段而不能延长期限。
    pub(super) fn shorten(&mut self, limit: Duration) {
        self.phase = self.phase.min(Instant::now() + limit);
    }

    /// 有实际传输进度时只更新空转窗。
    pub(super) fn progressed(&mut self) {
        if self.progress.is_some() {
            self.progress = Some(Instant::now() + NO_PROGRESS);
        }
    }

    /// 使用根控制检查保留原中断身份。
    pub(super) fn check(&mut self) -> Result<(), C> {
        checkpoint(&mut self.run)?;
        if let Some(handlers) = self.run.handlers {
            handlers()?;
        }
        if Instant::now() >= self.deadline() {
            return Err(Error::Timeout.into());
        }
        if !(self.live)() {
            return Err(Error::State.into());
        }
        Ok(())
    }

    /// 在调用期限内完成结果槽预分配。
    pub(super) fn prepare(&mut self) -> Result<(), C> {
        self.check()?;
        let prepared = self.run.prepare();
        self.result(prepared.map_err(Into::into))
    }

    /// 在核对根控制与期限后交付宿主或解析结果。
    pub(super) fn result<T>(&mut self, value: Result<T, C>) -> Result<T, C> {
        if matches!(value, Err(Failure::Interrupted(_))) {
            return value;
        }
        self.check()?;
        value
    }

    /// 为 B7 选取绝对预算，保留根、总期限及池寿命。
    pub(super) fn session_deadline(&self) -> Instant {
        self.connection
            .map_or(self.session_deadline_without_connection(), |connection| {
                connection.min(self.session_deadline_without_connection())
            })
    }

    /// 根、总期限和停机期限，供读取完成后保留而阶段期限不再适用。
    pub(super) fn session_deadline_without_connection(&self) -> Instant {
        [
            self.run.deadline,
            self.drain.and_then(|value| value.get().copied()),
        ]
        .into_iter()
        .flatten()
        .fold(self.absolute, Instant::min)
    }

    /// 计算当前阶段和连续无进度窗口的共同截止。
    pub(super) fn deadline(&self) -> Instant {
        let end = self.session_deadline().min(self.phase);
        self.progress.map_or(end, |progress| end.min(progress))
    }

    /// 即使只有检查点回调，也在 B3 的 5 ms 间隔回到调用线程。
    pub(super) fn wait(&mut self, maximum: Duration) -> Result<Duration, C> {
        self.check()?;
        Ok(self
            .deadline()
            .saturating_duration_since(Instant::now())
            .min(maximum)
            .min(CHECK_INTERVAL))
    }

    /// 借出调用方提供的既有可通知取消令牌。
    pub(super) fn wake(&self) -> Option<&'a xiao_runtime::RuntimeCancellation> {
        self.run.wake
    }
}
