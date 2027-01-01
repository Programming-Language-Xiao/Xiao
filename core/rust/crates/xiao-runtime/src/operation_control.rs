//! 共享不可变值运算的运行控制和错误通道。

use crate::{FatalError, FatalKind, RuntimeError};

/// 在 Fatal 错误链中保留清理诊断的身份与参数。
pub(crate) fn fatal_cleanup(error: &RuntimeError) -> FatalError {
    let mut cleanup = FatalError::new(
        FatalKind::Internal,
        error.code(),
        error.message_id(),
        error.message(),
    );
    for (name, value) in error.params() {
        cleanup = cleanup.with_param(name.clone(), value.clone());
    }
    cleanup
}

/// 两次安全点之间累计处理的字节上限。
pub const CHECKPOINT_BYTES: usize = 4_096;
/// 两次安全点之间累计处理的节点或项数上限。
pub const CHECKPOINT_NODES: usize = 1_024;

/// 值错误和调用方提供的运行控制错误沿各自通道返回。
#[derive(Debug)]
pub enum Failure<C> {
    /// 可恢复的 Runtime 错误。
    Runtime(RuntimeError),
    /// 调用方原有的运行中断。
    Interrupted(C),
}

impl<C> From<RuntimeError> for Failure<C> {
    /// 将 Runtime 错误装入值操作结果的 Runtime 错误通道。
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

/// 值操作的结果，保留 VM 或原生入口的运行中断类型。
pub type Result<T, C> = std::result::Result<T, Failure<C>>;

/// 错误通道可额外交付不可恢复的宿主故障，保留已识别的根中断。
#[derive(Debug)]
pub enum ExecutionFailure<C> {
    /// 可由 Xiao 捕获的值或资源错误。
    Runtime(RuntimeError),
    /// 已识别但无法恢复的内部故障。
    Fatal(FatalError),
    /// 调用方提供的运行中断。
    Interrupted(C),
    /// 运行中断后的暂存清理故障，主错误仍为原中断。
    InterruptedWithCleanup(C, RuntimeError),
}

impl<C> From<Failure<C>> for ExecutionFailure<C> {
    /// 保留原有的中断或 Runtime 错误。
    fn from(failure: Failure<C>) -> Self {
        match failure {
            Failure::Runtime(error) => Self::Runtime(error),
            Failure::Interrupted(reason) => Self::Interrupted(reason),
        }
    }
}

impl<C> From<RuntimeError> for ExecutionFailure<C> {
    /// 将 Runtime 错误送入可恢复通道。
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

/// 运行控制回调的结果，错误类型由调用方提供。
pub type CheckpointResult<C> = std::result::Result<(), C>;

/// 持有运行控制回调并累计安全点之间处理的字节和节点。
pub struct Control<'a, C> {
    checkpoint: &'a mut dyn FnMut() -> CheckpointResult<C>,
    bytes: usize,
    nodes: usize,
}

impl<'a, C> Control<'a, C> {
    /// 初始化计数并通过入口安全点。
    pub fn begin(checkpoint: &'a mut dyn FnMut() -> CheckpointResult<C>) -> Result<Self, C> {
        let mut control = Self {
            checkpoint,
            bytes: 0,
            nodes: 0,
        };
        control.check()?;
        Ok(control)
    }

    /// 执行运行控制回调，通过后清零字节和节点计数。
    pub(crate) fn check(&mut self) -> Result<(), C> {
        (self.checkpoint)().map_err(Failure::Interrupted)?;
        self.bytes = 0;
        self.nodes = 0;
        Ok(())
    }

    /// 返回到下一次字节安全点前可处理的字节数。
    pub(crate) fn remaining_bytes(&self) -> usize {
        CHECKPOINT_BYTES - self.bytes
    }

    /// 累计处理字节，在本批次跨过或恰好达到累计上限时执行安全点。
    pub(crate) fn bytes(&mut self, count: usize) -> Result<(), C> {
        debug_assert!(count <= CHECKPOINT_BYTES);
        if count > self.remaining_bytes() {
            self.check()?;
        }
        self.bytes += count;
        if self.bytes == CHECKPOINT_BYTES {
            self.check()?;
        }
        Ok(())
    }

    /// 累计一个已访问的节点，在达到节点间隔时执行安全点。
    pub(crate) fn node(&mut self) -> Result<(), C> {
        self.add_nodes(1)
    }

    /// 累计已处理的节点，调用方保证这一批没有跨过下一个安全点。
    fn add_nodes(&mut self, count: usize) -> Result<(), C> {
        self.nodes += count;
        if self.nodes == CHECKPOINT_NODES {
            self.check()?;
        }
        Ok(())
    }

    /// 按当前节点计数切片，前一段写完才检查中断。
    pub(crate) fn node_chunks<T>(
        &mut self,
        mut values: &[T],
        mut visit: impl FnMut(&[T]) -> crate::RuntimeResult<()>,
    ) -> Result<(), C> {
        while !values.is_empty() {
            let count = values.len().min(CHECKPOINT_NODES - self.nodes);
            let (chunk, rest) = values.split_at(count);
            visit(chunk)?;
            self.add_nodes(count)?;
            values = rest;
        }
        Ok(())
    }

    /// 在单次有界的宿主原语前后执行安全点。
    pub(crate) fn host<T>(&mut self, operation: impl FnOnce() -> T) -> Result<T, C> {
        self.check()?;
        self.finish(operation())
    }

    /// 通过最终安全点后交付暂存的结果。
    pub(crate) fn finish<T>(&mut self, result: T) -> Result<T, C> {
        self.check()?;
        Ok(result)
    }
}
