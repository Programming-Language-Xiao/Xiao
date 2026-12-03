//! B7 整块 SHA-2 摘要内核，接收已核对外层类型的借读值。

use std::panic::{UnwindSafe, catch_unwind};
use std::sync::atomic::{AtomicUsize, Ordering};

use ring::digest::{self as ring_digest, Algorithm, Digest};

use crate::operation_control::{CheckpointResult, Control, Result};
use crate::{ALLOCATION_CODE, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

/// 冻结向量、验证顺序与失败回收。
#[cfg(test)]
mod tests;

/// 单块输入的字节上限，按整数元素计数。
const MAX_INPUT_BYTES: usize = 65_536;
/// 每次操作的私有暂存上限。
const MAX_OPERATION_BYTES: usize = 8 * 1024 * 1024;
/// 进程内同时预约的保护内存总上限。
const MAX_PROTECTED_BYTES: usize = 128 * 1024 * 1024;
/// 已预约、仍由摘要调用持有的暂存字节数。
static PROTECTED_BYTES: AtomicUsize = AtomicUsize::new(0);

/// 计算完整摘要，交付独立拥有的整数槽。
pub(crate) fn digest<C>(
    algorithm: &str,
    data: &[RuntimeValue],
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    execute(algorithm, data, checkpoint, 1, |mut output, digest| {
        output.extend(
            digest
                .iter()
                .map(|&byte| RuntimeValue::Int(i64::from(byte))),
        );
        Ok(output)
    })
}

/// 计算完整摘要，在预留缓冲区直接编码为小写 ASCII 十六进制。
pub(crate) fn hex_digest<C>(
    algorithm: &str,
    data: &[RuntimeValue],
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<String, C> {
    execute(algorithm, data, checkpoint, 2, |mut output, digest| {
        const HEX: &[u8; 16] = b"0123456789abcdef";
        for &byte in digest {
            output.push(HEX[usize::from(byte >> 4)]);
            output.push(HEX[usize::from(byte & 0x0f)]);
        }
        String::from_utf8(output).map_err(|_| internal_error())
    })
}

/// 按冻结顺序验证，预先分配输入与结果，再计算并原子交付。
fn execute<T, R, C>(
    algorithm: &str,
    data: &[RuntimeValue],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    output_slots_per_byte: usize,
    encode: impl FnOnce(Vec<T>, &[u8]) -> RuntimeResult<R>,
) -> Result<R, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let (algorithm, digest_len) = algorithm_spec(algorithm)?;
    if data.len() > MAX_INPUT_BYTES {
        return Err(limit_error().into());
    }
    for value in data {
        byte_value(value)?;
        control.node()?;
    }

    let output_slots = digest_len * output_slots_per_byte;
    let requested = output_slots
        .checked_mul(size_of::<T>())
        .and_then(|output_bytes| output_bytes.checked_add(data.len()))
        .ok_or_else(limit_error)?;
    let _reservation = Reservation::acquire(requested)?;
    let (mut input, output) = control.host(|| {
        Ok::<_, RuntimeError>((reserve::<u8>(data.len())?, reserve::<T>(output_slots)?))
    })??;
    for value in data {
        input.push(byte_value(value)?);
        control.node()?;
    }

    let digest = checked_backend(algorithm, digest_len, &mut control, || {
        ring_digest::digest(algorithm, &input)
    })?;
    let result = encode(output, digest.as_ref())?;
    control.finish(result)
}

/// 将精确小写算法名映射到后端常量和冻结输出宽度。
fn algorithm_spec(name: &str) -> RuntimeResult<(&'static Algorithm, usize)> {
    match name {
        "sha256" => Ok((&ring_digest::SHA256, 32)),
        "sha384" => Ok((&ring_digest::SHA384, 48)),
        "sha512" => Ok((&ring_digest::SHA512, 64)),
        _ => Err(RuntimeError::new(
            RuntimeErrorKind::Other,
            "CRYPTO_UNSUPPORTED_ALGORITHM",
            "runtime.crypto_unsupported_algorithm",
            "不支持的摘要算法",
        )),
    }
}

/// 逐项区分错误的 Runtime 类型和越界整数。
fn byte_value(value: &RuntimeValue) -> RuntimeResult<u8> {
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

/// 在引擎调用前后检查运行控制，核对完整摘要的算法和宽度。
fn checked_backend<C>(
    algorithm: &'static Algorithm,
    digest_len: usize,
    control: &mut Control<'_, C>,
    compute: impl FnOnce() -> Digest + UnwindSafe,
) -> Result<Digest, C> {
    let digest = control
        .host(|| catch_unwind(compute))?
        .map_err(|_| internal_error())?;
    if !std::ptr::eq(digest.algorithm(), algorithm) || digest.as_ref().len() != digest_len {
        return Err(internal_error().into());
    }
    Ok(digest)
}

/// 在处理数据前一次申请缓冲，沿用 Runtime 的受控分配错误。
fn reserve<T>(capacity: usize) -> RuntimeResult<Vec<T>> {
    let mut buffer = Vec::new();
    buffer.try_reserve_exact(capacity).map_err(|_| {
        RuntimeError::new(
            RuntimeErrorKind::Resource,
            ALLOCATION_CODE,
            "runtime.allocation",
            "无法分配摘要暂存或结果缓冲区",
        )
    })?;
    Ok(buffer)
}

/// 调用独占的字节预约，离开作用域时归还。
#[derive(Debug)]
struct Reservation(usize);

impl Reservation {
    /// 先核对单次上限，再原子预约进程内额度。
    fn acquire(bytes: usize) -> RuntimeResult<Self> {
        if bytes > MAX_OPERATION_BYTES {
            return Err(limit_error());
        }
        PROTECTED_BYTES
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                used.checked_add(bytes)
                    .filter(|&total| total <= MAX_PROTECTED_BYTES)
            })
            .map_err(|_| limit_error())?;
        Ok(Self(bytes))
    }
}

impl Drop for Reservation {
    /// 归还该调用预扣的全部暂存字节。
    fn drop(&mut self) {
        PROTECTED_BYTES.fetch_sub(self.0, Ordering::Relaxed);
    }
}

/// 输入或暂存超出冻结资源上限。
fn limit_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "CRYPTO_LIMIT_EXCEEDED",
        "runtime.crypto_limit_exceeded",
        "摘要操作超出资源限额",
    )
}

/// 后端违背摘要约定或内部运算失败。
fn internal_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "CRYPTO_INTERNAL",
        "runtime.crypto_internal",
        "摘要运算内部失败",
    )
}
