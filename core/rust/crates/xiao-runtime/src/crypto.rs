//! B7 整块密码运算共用的有界输入和保护内存。

use std::sync::atomic::{AtomicUsize, Ordering};

use zeroize::Zeroize;

use crate::operation_control::{Control, Result};
use crate::{ALLOCATION_CODE, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

/// 共用的敏感缓冲观测与 hash、HMAC 的消息擦除回归。
#[cfg(test)]
#[path = "crypto_tests.rs"]
pub(crate) mod tests;

/// 整块 SHA-2 输入的字节上限，按整数元素计数。
pub(crate) const MAX_INPUT_BYTES: usize = 65_536;
/// 每次操作的私有暂存上限。
pub(crate) const MAX_OPERATION_BYTES: usize = 8 * 1024 * 1024;
/// 进程内同时预约的保护内存总上限。
pub(crate) const MAX_PROTECTED_BYTES: usize = 128 * 1024 * 1024;
/// 进程中各密码运算共同持有的暂存字节数。
static PROTECTED_BYTES: AtomicUsize = AtomicUsize::new(0);

/// 只串行化会填满进程额度的契约测试。
#[cfg(test)]
pub(crate) static BUDGET_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// 读取测试期间已预约的字节数。
#[cfg(any(
    test,
    all(
        feature = "b7-evidence",
        any(
            all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
            all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
            all(target_os = "macos", target_arch = "aarch64"),
        ),
    ),
))]
pub(crate) fn protected_bytes() -> usize {
    PROTECTED_BYTES.load(Ordering::Relaxed)
}

/// 调用独占的字节预约，离开作用域时归还。
#[derive(Debug)]
pub(crate) struct Reservation(usize);

impl Reservation {
    /// 先核对单次上限，再原子预约进程内额度。
    pub(crate) fn acquire(bytes: usize) -> Option<Self> {
        if bytes > MAX_OPERATION_BYTES {
            return None;
        }
        PROTECTED_BYTES
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                used.checked_add(bytes)
                    .filter(|&total| total <= MAX_PROTECTED_BYTES)
            })
            .ok()?;
        Some(Self(bytes))
    }
}

impl Drop for Reservation {
    /// 归还该调用预扣的全部暂存字节。
    fn drop(&mut self) {
        PROTECTED_BYTES.fetch_sub(self.0, Ordering::Relaxed);
    }
}

/// 独占持有密钥材料或操作暂存，释放前擦除全部已写入字节。
pub(crate) struct SensitiveBytes(Vec<u8>);

impl SensitiveBytes {
    /// 一次预留所需空间，从分配成功起负责擦除。
    pub(crate) fn reserve(capacity: usize, message: &'static str) -> RuntimeResult<Self> {
        reserve(capacity, message).map(Self)
    }

    /// 借读已经初始化的字节。
    pub(crate) fn as_slice(&self) -> &[u8] {
        self.0.as_slice()
    }

    /// 借写已经初始化的字节，保留缓冲所有权。
    pub(crate) fn as_mut_slice(&mut self) -> &mut [u8] {
        self.0.as_mut_slice()
    }

    /// 在预留空间中追加连续字节。
    pub(crate) fn extend_from_slice(&mut self, bytes: &[u8]) {
        debug_assert!(bytes.len() <= self.0.capacity() - self.0.len());
        self.0.extend_from_slice(bytes);
    }

    /// 在预留空间中将未用区间初始化为零，保留已初始化字节。
    pub(crate) fn resize_zeroed(&mut self, len: usize) {
        debug_assert!((self.0.len()..=self.0.capacity()).contains(&len));
        self.0.resize(len, 0);
    }

    /// 逐项追加输入，复制中断时仍持有已经写入的前缀。
    pub(crate) fn extend_from_values<C>(
        &mut self,
        values: ValidatedBytes<'_>,
        control: &mut Control<'_, C>,
    ) -> Result<(), C> {
        values.copy_to(&mut self.0, control)
    }
}

impl Drop for SensitiveBytes {
    /// 先将已初始化的字节置零，再由字段的析构释放内存。
    fn drop(&mut self) {
        self.0.as_mut_slice().zeroize();
        #[cfg(test)]
        tests::observe_bytes(&self.0);
    }
}

/// 已完成类型和值域校验的不可变借读切片。
pub(crate) struct ValidatedBytes<'a>(&'a [RuntimeValue]);

impl ValidatedBytes<'_> {
    /// 返回原始输入的字节数。
    pub(crate) fn len(&self) -> usize {
        self.0.len()
    }

    /// 复制到预分配缓冲，保留每个检查点前已写入的前缀。
    pub(crate) fn copy_to<C>(
        self,
        buffer: &mut Vec<u8>,
        control: &mut Control<'_, C>,
    ) -> Result<(), C> {
        debug_assert!(self.len() <= buffer.capacity() - buffer.len());
        control.node_chunks(self.0, |chunk| {
            buffer.extend(chunk.iter().map(|value| {
                let RuntimeValue::Int(value) = value else {
                    unreachable!("已校验的字节切片只含 int");
                };
                *value as u8
            }));
            Ok(())
        })
    }
}

/// 按索引检查元素类型和值域，每 1,024 项检查运行控制。
pub(crate) fn validate_bytes<'a, C>(
    values: &'a [RuntimeValue],
    control: &mut Control<'_, C>,
) -> Result<ValidatedBytes<'a>, C> {
    control.node_chunks(values, |chunk| {
        for value in chunk {
            byte_value(value)?;
        }
        Ok(())
    })?;
    Ok(ValidatedBytes(values))
}

/// 逐项区分错误的 Runtime 类型和越界整数。
pub(crate) fn byte_value(value: &RuntimeValue) -> RuntimeResult<u8> {
    let RuntimeValue::Int(value) = value else {
        return Err(RuntimeError::type_mismatch("int", value.type_name()));
    };
    u8::try_from(*value).map_err(|_| {
        RuntimeError::new(
            RuntimeErrorKind::Other,
            "CRYPTO_INVALID_BYTE",
            "runtime.crypto_invalid_byte",
            "字节值必须在 0～255",
        )
    })
}

/// 一次申请所需缓冲，沿用 Runtime 的受控分配错误。
pub(crate) fn reserve<T>(capacity: usize, message: &'static str) -> RuntimeResult<Vec<T>> {
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(capacity).map_err(|_| {
        RuntimeError::new(
            RuntimeErrorKind::Resource,
            ALLOCATION_CODE,
            "runtime.allocation",
            message,
        )
    })?;
    Ok(buffer)
}
