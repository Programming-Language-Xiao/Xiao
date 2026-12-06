//! B7 整块 SHA-2 摘要内核，接收已核对外层类型的借读值。

use std::panic::{UnwindSafe, catch_unwind};

use ring::digest::{self as ring_digest, Algorithm, Digest};

use crate::crypto::{MAX_INPUT_BYTES, Reservation, SensitiveBytes, reserve, validate_bytes};
use crate::operation_control::{CheckpointResult, Control, Result};
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

/// 冻结向量、验证顺序与失败回收。
#[cfg(test)]
mod tests;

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
        /// 十六进制编码中按半字节索引的小写字符表。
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
    let data = validate_bytes(data, &mut control)?;

    let output_slots = digest_len * output_slots_per_byte;
    let requested = output_slots
        .checked_mul(size_of::<T>())
        .and_then(|output_bytes| output_bytes.checked_add(data.len()))
        .ok_or_else(limit_error)?;
    let _reservation = Reservation::acquire(requested).ok_or_else(limit_error)?;
    let (mut input, output) = control.host(|| {
        /// 摘要输入暂存和结果槽共用的分配失败消息。
        const MESSAGE: &str = "无法分配摘要暂存或结果缓冲区";
        Ok::<_, RuntimeError>((
            SensitiveBytes::reserve(data.len(), MESSAGE)?,
            reserve::<T>(output_slots, MESSAGE)?,
        ))
    })??;
    input.extend_from_values(data, &mut control)?;

    let digest = checked_backend(algorithm, digest_len, &mut control, || {
        #[cfg(test)]
        crate::crypto::tests::fail_backend_if_requested();
        ring_digest::digest(algorithm, input.as_slice())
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
