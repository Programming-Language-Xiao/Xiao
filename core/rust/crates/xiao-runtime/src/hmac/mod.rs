//! B7 整块 HMAC 内核，借读密钥和已核对外层类型的整数槽。

use std::panic::{UnwindSafe, catch_unwind};

use ring::hmac::{self as ring_hmac, Algorithm, Tag};

use crate::crypto::{MAX_INPUT_BYTES, Reservation, SensitiveBytes, reserve, validate_bytes};
use crate::operation_control::{CheckpointResult, Control, Result};
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

/// 冻结向量、比较路径和失败回收。
#[cfg(test)]
mod tests;

/// 生成完整标签，由调用方在根检查点之后检查句柄存活并借出密钥。
pub(crate) fn sign<C>(
    algorithm: &str,
    key: &[u8],
    data: &[RuntimeValue],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let (algorithm, tag_len) = validate_lengths(algorithm, key, data)?;
    let data = validate_bytes(data, &mut control)?;

    let (_reservation, mut input, mut output) = buffers(data.len(), tag_len, &mut control)?;
    input.extend_from_values(data, &mut control)?;
    let tag = call_backend(&mut control, || {
        compute_tag(algorithm, key, input.as_slice())
    })?;
    let tag = tag.as_ref();
    if tag.len() != tag_len {
        return Err(internal_error().into());
    }
    output.extend(tag.iter().map(|&byte| RuntimeValue::Int(i64::from(byte))));
    control.finish(output)
}

/// 验证完整标签，由调用方在根检查点之后检查句柄存活并借出密钥。
pub(crate) fn verify<C>(
    algorithm: &str,
    key: &[u8],
    data: &[RuntimeValue],
    tag: &[RuntimeValue],
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<bool, C> {
    verify_with_backend(algorithm, key, data, tag, checkpoint, compute_tag)
}

/// 固定两边长度后调用冻结的比较原语，最后检查运行控制再交付布尔值。
fn verify_with_backend<C>(
    algorithm: &str,
    key: &[u8],
    data: &[RuntimeValue],
    tag: &[RuntimeValue],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    compute: impl FnOnce(Algorithm, &[u8], &[u8]) -> Tag + UnwindSafe,
) -> Result<bool, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let (algorithm, tag_len) = validate_lengths(algorithm, key, data)?;
    if tag.len() != tag_len {
        return Err(RuntimeError::new(
            RuntimeErrorKind::Other,
            "HMAC_TAG_LENGTH",
            "runtime.hmac_tag_length",
            "标签长度必须与摘要长度一致",
        )
        .into());
    }
    let data = validate_bytes(data, &mut control)?;
    let tag = validate_bytes(tag, &mut control)?;

    let (_reservation, mut input, mut received) = buffers(data.len(), tag_len, &mut control)?;
    input.extend_from_values(data, &mut control)?;
    tag.copy_to(&mut received, &mut control)?;
    let computed = call_backend(&mut control, || compute(algorithm, key, input.as_slice()))?;
    let computed = computed.as_ref();
    if computed.len() != tag_len || received.len() != tag_len {
        return Err(internal_error().into());
    }
    control.check()?;
    let equal = bool::from(subtle::ConstantTimeEq::ct_eq(computed, received.as_slice()));
    control.finish(equal)
}

/// 依次核对算法、密钥长度和数据长度。
fn validate_lengths(
    name: &str,
    key: &[u8],
    data: &[RuntimeValue],
) -> RuntimeResult<(Algorithm, usize)> {
    let (algorithm, tag_len) = match name {
        "sha256" => (ring_hmac::HMAC_SHA256, 32),
        "sha384" => (ring_hmac::HMAC_SHA384, 48),
        "sha512" => (ring_hmac::HMAC_SHA512, 64),
        _ => {
            return Err(RuntimeError::new(
                RuntimeErrorKind::Other,
                "CRYPTO_UNSUPPORTED_ALGORITHM",
                "runtime.crypto_unsupported_algorithm",
                "不支持的 HMAC 算法",
            ));
        }
    };
    if key.len() != tag_len {
        return Err(RuntimeError::new(
            RuntimeErrorKind::Other,
            "HMAC_KEY_LENGTH",
            "runtime.hmac_key_length",
            "密钥长度必须与摘要长度一致",
        ));
    }
    if data.len() > MAX_INPUT_BYTES {
        return Err(limit_error());
    }
    Ok((algorithm, tag_len))
}

/// 预约紧凑数据与输出槽或来端标签，在复制前完成两次受控申请。
fn buffers<T, C>(
    input_len: usize,
    other_len: usize,
    control: &mut Control<'_, C>,
) -> Result<(Reservation, SensitiveBytes, Vec<T>), C> {
    let requested = other_len
        .checked_mul(size_of::<T>())
        .and_then(|bytes| bytes.checked_add(input_len))
        .ok_or_else(limit_error)?;
    let reservation = Reservation::acquire(requested).ok_or_else(limit_error)?;
    let (input, other) = control.host(|| {
        /// 紧凑输入与标签缓冲共用的分配失败消息。
        const MESSAGE: &str = "无法分配 HMAC 暂存或结果缓冲区";
        Ok::<_, RuntimeError>((
            SensitiveBytes::reserve(input_len, MESSAGE)?,
            reserve(other_len, MESSAGE)?,
        ))
    })??;
    Ok((reservation, input, other))
}

/// 使用唯一的后端计算完整标签。密钥字节只借给 ring。
fn compute_tag(algorithm: Algorithm, key: &[u8], data: &[u8]) -> Tag {
    #[cfg(test)]
    crate::crypto::tests::fail_backend_if_requested();
    ring_hmac::sign(&ring_hmac::Key::new(algorithm, key), data)
}

/// 在有界依赖调用前后检查控制，隔离可展开的后端异常。
fn call_backend<C>(
    control: &mut Control<'_, C>,
    compute: impl FnOnce() -> Tag + UnwindSafe,
) -> Result<Tag, C> {
    control
        .host(|| catch_unwind(compute))?
        .map_err(|_| internal_error().into())
}

/// 输入或暂存超出冻结资源上限。
fn limit_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "CRYPTO_LIMIT_EXCEEDED",
        "runtime.crypto_limit_exceeded",
        "HMAC 操作超出资源限额",
    )
}

/// 后端违背标签长度约定或内部运算失败。
fn internal_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "CRYPTO_INTERNAL",
        "runtime.crypto_internal",
        "HMAC 运算内部失败",
    )
}
