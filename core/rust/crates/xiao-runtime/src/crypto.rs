//! B7 整块密码运算共用的有界输入和保护内存。

use std::sync::atomic::{AtomicUsize, Ordering};

use crate::operation_control::{Control, Result};
use crate::{ALLOCATION_CODE, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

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
#[cfg(test)]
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

/// 按索引检查元素类型和值域，每 1,024 项检查运行控制。
pub(crate) fn validate_bytes<C>(
    values: &[RuntimeValue],
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    for value in values {
        byte_value(value)?;
        control.node()?;
    }
    Ok(())
}

/// 将已校验的整数槽复制到预分配的紧凑字节缓冲。
pub(crate) fn copy_bytes<C>(
    values: &[RuntimeValue],
    buffer: &mut Vec<u8>,
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    for value in values {
        buffer.push(byte_value(value)?);
        control.node()?;
    }
    Ok(())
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
