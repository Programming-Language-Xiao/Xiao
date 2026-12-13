//! 单连接接入、请求分阶段期限和字节进度。

use std::time::{Duration, Instant};

use xiao_runtime::component_support::values::Result;

use super::super::Error;
use super::super::budget::{Budget, NO_PROGRESS};
use super::super::framing::{Frame, RequestMessage};
use super::super::limits::Memory;

/// 接入后等待首字节的期限。
const FIRST_BYTE: Duration = Duration::from_secs(2);
/// 从首字节到回复完成的绝对上限。
const EXCHANGE: Duration = Duration::from_secs(10);
/// 从首字节到头块完成的阶段上限。
const HEAD_TIME: Duration = Duration::from_secs(3);
/// 从头块完成到收到完整正文的阶段上限。
const BODY_TIME: Duration = Duration::from_secs(5);

/// 单一读取阶段的空转期限和最低字节进度。
struct Progress {
    idle: Instant,
    window: Instant,
    bytes: usize,
    minimum: usize,
}

impl Progress {
    /// 从进入阶段的时刻开始首个固定进度窗口。
    fn new(start: Instant, minimum: usize) -> Self {
        Self {
            idle: start + NO_PROGRESS,
            window: start + NO_PROGRESS,
            bytes: 0,
            minimum,
        }
    }

    /// 下一处空转或进度约束的截止。
    fn deadline(&self) -> Instant {
        let window = if self.bytes >= self.minimum {
            self.window + NO_PROGRESS
        } else {
            self.window
        };
        self.idle.min(window)
    }

    /// 只把本次读到的字节计入所在窗口。
    fn received(&mut self, now: Instant, bytes: usize) {
        if now >= self.window {
            self.window += NO_PROGRESS;
            self.bytes = 0;
        }
        self.idle = now + NO_PROGRESS;
        self.bytes += bytes;
    }
}

/// 从 accept 到完整请求的暂存，不含就绪队列。
pub(super) struct Pending {
    frame: Option<Frame>,
    absolute: Instant,
    phase: Instant,
    progress: Option<Progress>,
    memory: Memory,
}

/// 完整入站请求和从原调用继承的绝对期限。
pub(super) struct Complete {
    pub(super) message: RequestMessage,
    pub(super) until: Instant,
    pub(super) _memory: Memory,
}

/// 当前收帧结果只可能继续占用接入槽或直接交给调用线程。
pub(super) enum Received {
    Pending(Pending),
    Complete(Complete),
}

impl Pending {
    /// 在接入时记录首字节、原调用及根期限。
    pub(super) fn new(at: Instant, absolute: Instant, memory: Memory) -> Self {
        Self {
            frame: None,
            absolute,
            phase: at + FIRST_BYTE,
            progress: None,
            memory,
        }
    }

    /// 每条连接独立使用旧总预算及当前阶段、进度预算。
    pub(super) fn deadline(&self) -> Instant {
        let end = self.absolute.min(self.phase);
        self.progress
            .as_ref()
            .map_or(end, |pace| end.min(pace.deadline()))
    }

    /// 推进一个宿主片段，跨阶段时分别计算头和物化正文的进度。
    pub(super) fn advance<C>(
        mut self,
        bytes: &[u8],
        at: Instant,
        budget: &mut Budget<'_, C>,
    ) -> Result<Received, C> {
        if at >= self.deadline() {
            return Err(Error::Timeout.into());
        }
        if self.frame.is_none() {
            self.absolute = self.absolute.min(at + EXCHANGE);
            self.phase = at + HEAD_TIME;
            self.progress = Some(Progress::new(at, 256));
            budget.connection(Some(self.deadline()));
            budget.check()?;
            self.frame = Some(budget.result(Frame::request().map_err(Into::into))?);
        }
        budget.connection(Some(self.deadline()));
        let frame = self.frame.as_mut().ok_or(Error::Internal)?;
        let (old_head, old_body) = frame.progress();
        frame.feed(bytes, budget)?;
        let (head, body) = frame.progress();
        if frame.complete() {
            let frame = self.frame.take().ok_or(Error::Internal)?;
            let message = budget.result(frame.finish_request().map_err(Into::into))?;
            return Ok(Received::Complete(Complete {
                message,
                until: self
                    .absolute
                    .min(budget.session_deadline_without_connection()),
                _memory: self.memory,
            }));
        }
        if old_head.is_some() && head.is_none() {
            self.phase = at + BODY_TIME;
            self.progress = Some(Progress::new(at, 1_024));
        }
        let count = head.map_or(body - old_body, |head| head - old_head.unwrap_or(0));
        self.progress
            .as_mut()
            .ok_or(Error::Internal)?
            .received(at, count);
        Ok(Received::Pending(self))
    }
}
