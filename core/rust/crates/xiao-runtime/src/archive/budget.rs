//! 单次归档调用的控制点、字节与私有容量计账。

use std::cell::Cell;
use std::mem::size_of;
use std::ops::{Deref, DerefMut};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, Instant};

use super::{Error, Result};
use crate::operation_control::{CHECKPOINT_BYTES, Control};
use crate::{ALLOCATION_CODE, RuntimeError, RuntimeErrorKind, RuntimeResult};

/// MiB 使用二进制字节数。
pub(super) const MIB: usize = 1_048_576;
/// 每次调用接纳的显式条目上限。
pub(super) const MAX_ENTRIES: usize = 4_096;
/// 宿主、复制和 codec 共用的最大输入或输出片。
pub(super) const CHUNK: usize = CHECKPOINT_BYTES;
/// 文件操作从首个根检查点起算的最长墙钟时间。
const FILE_TIMEOUT: Duration = Duration::from_secs(10);
/// 所有并发归档调用的私有字节上限。
const PROCESS_PRIVATE: usize = 256 * MIB;
/// 调用间共享的预留总量，随预留对象释放。
static PRIVATE_BYTES: AtomicUsize = AtomicUsize::new(0);

#[derive(Clone, Copy)]
/// 同一模式下的固定资源边界。
pub(super) struct Limits {
    /// 归档结构与负载合计的输入或输出上限。
    pub archive: usize,
    /// 单成员展开或提取上限。
    pub member: usize,
    /// 全包普通文件展开之和上限。
    pub expanded: usize,
    work: usize,
    /// 调用期间新增私有容量上限。
    pub private: usize,
}

impl Limits {
    /// 内存载体的资源预算，含语言数组交付。
    pub const MEMORY: Self = Self {
        archive: MIB,
        member: MIB,
        expanded: MIB,
        work: 8 * MIB,
        private: 128 * MIB,
    };
    /// 文件载体的资源预算，文件负载由分块缓冲承载。
    pub const FILE: Self = Self {
        archive: 128 * MIB,
        member: 64 * MIB,
        expanded: 256 * MIB,
        work: 512 * MIB,
        private: 16 * MIB,
    };

    #[cfg(test)]
    /// 缩小工作量额度以验证构造样本的精确边界。
    pub(super) const fn with_work_limit(self, work: usize) -> Self {
        Self { work, ..self }
    }

    #[cfg(test)]
    /// 访问实际配置以验证两种模式的工作量边界。
    pub(super) const fn work_limit(self) -> usize {
        self.work
    }
}

#[cfg(test)]
/// 读取进程级归档私有内存上限供预算测试核对。
pub(super) const fn process_private_limit() -> usize {
    PROCESS_PRIVATE
}

/// 单次调用的工作量、展开额度和根控制。
pub(super) struct Call<'c, 'm, C> {
    root: Control<'c, C>,
    start: Option<Instant>,
    work: usize,
    expanded: usize,
    /// 当前载体选定的资源边界。
    pub limits: Limits,
    /// 跟踪临时值与结果容量的预留器。
    pub memory: &'m Memory,
}

impl<'c, 'm, C> Call<'c, 'm, C> {
    /// 首个检查点先观察根控制，再检查本地文件期限。
    pub fn new(
        root: &'c mut dyn FnMut() -> std::result::Result<(), C>,
        start: Option<Instant>,
        limits: Limits,
        memory: &'m Memory,
    ) -> Result<Self, C> {
        let call = Self {
            root: Control::begin(root)?,
            start,
            work: 0,
            expanded: 0,
            limits,
            memory,
        };
        call.check_timeout()?;
        Ok(call)
    }

    /// 按根取消、根截止、文件期限的顺序观察中断。
    pub fn check(&mut self) -> Result<(), C> {
        self.root.check()?;
        self.check_timeout()
    }

    /// 只读取本地文件期限，调用方已观察根中断。
    fn check_timeout(&self) -> Result<(), C> {
        if self
            .start
            .is_some_and(|start| start.elapsed() >= FILE_TIMEOUT)
        {
            return Err(Error::Timeout.into());
        }
        Ok(())
    }

    /// 在单次有界原语前后观察控制信号。
    pub fn host<T>(&mut self, operation: impl FnOnce() -> T) -> Result<T, C> {
        self.check()?;
        let result = operation();
        self.check()?;
        Ok(result)
    }

    /// 累计输入、输出或重复处理的字节并跨过对应检查点。
    pub fn work(&mut self, mut bytes: usize) -> Result<(), C> {
        self.work = add(self.work, bytes, self.limits.work, "累计字节工作量")?;
        while bytes != 0 {
            let count = bytes.min(self.root.remaining_bytes());
            self.root.bytes(count)?;
            bytes -= count;
            if self.root.remaining_bytes() == CHUNK {
                self.check_timeout()?;
            }
        }
        Ok(())
    }

    /// 累计一项循环工作，超出本地期限时先复查根控制。
    pub fn node(&mut self) -> Result<(), C> {
        self.root.node()?;
        if self
            .start
            .is_some_and(|start| start.elapsed() >= FILE_TIMEOUT)
        {
            self.check()?;
        }
        Ok(())
    }

    /// 在读取、解码或写入成员前接纳它的声明长度。
    pub fn declared(&mut self, size: usize) -> Result<(), C> {
        bound(size, self.limits.member, "单文件展开字节")?;
        self.expanded = add(self.expanded, size, self.limits.expanded, "整包展开字节")?;
        Ok(())
    }

    /// 用其他成员已声明的大小限定选中成员实产空间。
    pub fn output_limit(&self, declared: usize) -> usize {
        self.limits
            .member
            .min(self.limits.expanded - (self.expanded - declared))
    }
}

/// 额度包含上限。
pub(super) fn bound(value: usize, limit: usize, label: &'static str) -> RuntimeResult<()> {
    if value > limit {
        return Err(Error::Limit(label).into());
    }
    Ok(())
}

/// 在资源累计前核对溢出和额度。
pub(super) fn add(a: usize, b: usize, limit: usize, label: &'static str) -> RuntimeResult<usize> {
    a.checked_add(b)
        .filter(|sum| *sum <= limit)
        .ok_or_else(|| Error::Limit(label).into())
}

/// 把预算内的受控分配失败送入现有资源错误通道。
pub(super) fn allocation_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        ALLOCATION_CODE,
        "runtime.allocation",
        "无法分配归档暂存或值槽",
    )
}

/// 调用私有容量按实际持有的缓冲和额度预留累加。
pub(super) struct Memory {
    used: Cell<usize>,
    limit: usize,
}

impl Memory {
    /// 创建一个与进程总额联动的调用预算。
    pub fn new(limit: usize) -> Self {
        Self {
            used: Cell::new(0),
            limit,
        }
    }

    /// 申请前同时预留调用和进程额度。
    pub fn reserve(&self, bytes: usize) -> RuntimeResult<Reservation<'_>> {
        let mut reservation = Reservation {
            memory: self,
            bytes: 0,
        };
        reservation.grow(bytes)?;
        Ok(reservation)
    }
}

/// 预算凭据与实际持有的分配同步转移和释放。
pub(super) struct Reservation<'m> {
    memory: &'m Memory,
    bytes: usize,
}

impl Reservation<'_> {
    /// 在分配或库存复核期间追加预留。
    pub fn grow(&mut self, bytes: usize) -> RuntimeResult<()> {
        if bytes != 0 {
            let used = add(
                self.memory.used.get(),
                bytes,
                self.memory.limit,
                "归档私有内存",
            )?;
            PRIVATE_BYTES
                .fetch_update(Ordering::AcqRel, Ordering::Acquire, |used| {
                    used.checked_add(bytes)
                        .filter(|total| *total <= PROCESS_PRIVATE)
                })
                .map_err(|_| Error::Limit("进程归档私有内存"))?;
            self.memory.used.set(used);
            self.bytes += bytes;
        }
        Ok(())
    }

    /// 归还已释放的私有容量。
    fn shrink(&mut self, bytes: usize) {
        self.memory.used.set(self.memory.used.get() - bytes);
        if bytes != 0 {
            PRIVATE_BYTES.fetch_sub(bytes, Ordering::AcqRel);
        }
        self.bytes -= bytes;
    }
}

impl Drop for Reservation<'_> {
    /// 凭据退出作用域时归还进程和调用两级计数。
    fn drop(&mut self) {
        self.shrink(self.bytes);
    }
}

/// 容量申请包含旧缓冲与扩容申请的重叠期，随后按实际容量保留预算。
pub(super) struct Buffer<'m, T> {
    data: Vec<T>,
    reserved: Reservation<'m>,
}

impl<'m, T> Buffer<'m, T> {
    /// 创建空缓冲，尚未申请元素槽。
    pub fn new(memory: &'m Memory) -> Self {
        Self {
            data: Vec::new(),
            reserved: Reservation { memory, bytes: 0 },
        }
    }

    /// 在额度内一次申请指定数量的槽。
    pub fn with_capacity(memory: &'m Memory, capacity: usize) -> RuntimeResult<Self> {
        let mut buffer = Self::new(memory);
        buffer.reserve(capacity)?;
        Ok(buffer)
    }

    /// 预留新旧容量并存的预算，分配后依据实际容量结算。
    pub fn reserve(&mut self, capacity: usize) -> RuntimeResult<()> {
        if capacity <= self.data.capacity() {
            return Ok(());
        }
        let bytes = capacity
            .checked_mul(size_of::<T>())
            .ok_or(Error::Limit("归档私有内存"))?;
        let mut reserved = self.reserved.memory.reserve(bytes)?;
        self.data
            .try_reserve_exact(capacity - self.data.len())
            .map_err(|_| allocation_error())?;
        let actual = self.data.capacity() * size_of::<T>();
        // Vec::try_reserve_exact 允许分配器返回更大的容量。
        if let Err(error) = reserved.grow(actual - bytes) {
            self.data = Vec::new();
            self.reserved.shrink(self.reserved.bytes);
            return Err(error);
        }
        self.reserved = reserved;
        Ok(())
    }

    /// 按有界增长策略追加一个已验证的项目。
    pub fn push(&mut self, value: T) -> RuntimeResult<()> {
        if self.data.len() == self.data.capacity() {
            self.reserve(self.data.capacity().saturating_mul(2).max(4))?;
        }
        self.data.push(value);
        Ok(())
    }

    /// 按指定长度分配或缩短，同步预算容量。
    pub fn resize(&mut self, len: usize, value: T) -> RuntimeResult<()>
    where
        T: Clone,
    {
        self.reserve(len)?;
        self.data.resize(len, value);
        Ok(())
    }

    /// 在指定输出上限内追加一片已生成的结果。
    pub fn extend(&mut self, values: &[T], limit: usize) -> RuntimeResult<()>
    where
        T: Copy,
    {
        let required = add(self.len(), values.len(), limit, "归档输出字节")?;
        if required > self.data.capacity() {
            self.reserve(required.max(self.data.capacity().saturating_mul(2).min(limit)))?;
        }
        self.data.extend_from_slice(values);
        Ok(())
    }

    /// 将容量凭据与数据同时交给下一层值构造。
    pub fn into_parts(self) -> (Vec<T>, Reservation<'m>) {
        (self.data, self.reserved)
    }
}

impl<T> Deref for Buffer<'_, T> {
    type Target = [T];

    /// 借读已初始化的元素。
    fn deref(&self) -> &[T] {
        &self.data
    }
}

impl<T> DerefMut for Buffer<'_, T> {
    /// 允许修改已有元素，各写入者仍须遵守长度限制。
    fn deref_mut(&mut self) -> &mut [T] {
        &mut self.data
    }
}
