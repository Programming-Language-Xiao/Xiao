//! B7 系统熵内核与 Runtime 独占的秘密缓冲。

use std::fmt;
use std::sync::atomic::{AtomicUsize, Ordering};

use ring::rand::{SecureRandom, SystemRandom};
use xiao_intrinsics::Capability;
use zeroize::Zeroize;

use crate::crypto::{Reservation, reserve};
use crate::operation_control::{CHECKPOINT_BYTES, CheckpointResult, Control, Result};
use crate::resources::require_capability;
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

/// 冻结的熵源、校验顺序、并发额度和失败清理测试。
#[cfg(test)]
mod tests;

/// 单次读取可交付的最大秘密字节数。
const MAX_READ_BYTES: usize = 65_536;
/// 进程内允许同时存活的秘密缓冲数量上限。
const MAX_PROCESS_SECRETS: usize = 256;
/// CSPRNG 与 AEAD 共用的进程取熵并发数上限。
const MAX_ENTROPY_OPERATIONS: usize = 64;
/// 进程内已预约的秘密槽数。
static LIVE_SECRETS: AtomicUsize = AtomicUsize::new(0);
/// 进程内已预约的取熵槽数。
static ENTROPY_OPERATIONS: AtomicUsize = AtomicUsize::new(0);

/// 读取证据运行中实际预约的秘密槽与取熵槽。
#[cfg(feature = "b7-evidence")]
pub(crate) fn slots_used() -> (usize, usize) {
    (
        LIVE_SECRETS.load(Ordering::Relaxed),
        ENTROPY_OPERATIONS.load(Ordering::Relaxed),
    )
}

/// 持有进程级秘密槽和保护预算。所拥有的缓冲在释放前擦除。
pub(crate) struct SecretBytes {
    bytes: Vec<u8>,
    _slot: Slot,
    _protected: Reservation,
}

impl SecretBytes {
    /// 读取公开的字节长度。
    pub(crate) fn len(&self) -> usize {
        self.bytes.len()
    }

    /// 供同 crate 内的密码内核借读。
    pub(crate) fn as_bytes(&self) -> &[u8] {
        &self.bytes
    }
}

impl fmt::Debug for SecretBytes {
    /// 输出固定类型名称，避免调试信息泄露秘密字节。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretBytes")
    }
}

impl Drop for SecretBytes {
    /// 在释放秘密缓冲前擦除内容，再由持有的预约归还额度。
    fn drop(&mut self) {
        self.bytes.as_mut_slice().zeroize();
        #[cfg(test)]
        tests::observe_cleanup(&self.bytes);
    }
}

/// 预约进程内的一个密码资源槽，离开作用域时归还。
pub(crate) struct Slot(&'static AtomicUsize);

impl Slot {
    /// 按指定资源的进程上限预约一个槽。
    pub(crate) fn acquire(counter: &'static AtomicUsize, limit: usize) -> Option<Self> {
        counter
            .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |used| {
                (used < limit).then_some(used + 1)
            })
            .ok()?;
        Some(Self(counter))
    }
}

impl Drop for Slot {
    /// 离开作用域时原子归还一个已预约的资源槽。
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// 预约 CSPRNG 与 AEAD 共用的进程取熵槽。
pub(crate) fn reserve_entropy() -> Option<Slot> {
    Slot::acquire(&ENTROPY_OPERATIONS, MAX_ENTROPY_OPERATIONS)
}

/// 读取完整的秘密缓冲。调用方传入一个整数槽及当前请求的运行控制。
#[cfg(test)]
pub(crate) fn read<C>(
    count: &RuntimeValue,
    granted_capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<SecretBytes, C> {
    read_in(count, granted_capabilities, checkpoint, || Ok(()))
}

/// 交付前先调用请求的句柄预留。
pub(crate) fn read_in<C>(
    count: &RuntimeValue,
    granted_capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
    prepare: impl FnOnce() -> RuntimeResult<()>,
) -> Result<SecretBytes, C> {
    read_inner(
        count,
        granted_capabilities,
        checkpoint,
        prepare,
        #[cfg(test)]
        None,
    )
}

/// 测试夹具报告本次写入的长度，`None` 表示源失败。
#[cfg(test)]
pub(crate) type TestEntropy<'a> = dyn FnMut(&mut [u8]) -> Option<usize> + 'a;

/// 按类型、能力、控制和长度顺序校验，预约额度并交付完整秘密缓冲。
fn read_inner<C>(
    count: &RuntimeValue,
    granted_capabilities: u64,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    prepare: impl FnOnce() -> RuntimeResult<()>,
    #[cfg(test)] test_entropy: Option<&mut TestEntropy<'_>>,
) -> Result<SecretBytes, C> {
    let RuntimeValue::Int(count) = count else {
        return Err(RuntimeError::type_mismatch("int", count.type_name()).into());
    };
    require_capability(granted_capabilities, Capability::Crypto)?;
    let mut control = Control::begin(&mut checkpoint)?;
    let count = usize::try_from(*count)
        .ok()
        .filter(|count| (1..=MAX_READ_BYTES).contains(count))
        .ok_or_else(length_error)?;

    let slot = Slot::acquire(&LIVE_SECRETS, MAX_PROCESS_SECRETS).ok_or_else(limit_error)?;
    let _entropy_slot = reserve_entropy().ok_or_else(limit_error)?;
    let protected = Reservation::acquire(count).ok_or_else(limit_error)?;
    let mut secret = control.host(|| {
        prepare()?;
        let mut bytes = reserve(count, "无法分配秘密缓冲区")?;
        bytes.resize(count, 0);
        Ok::<_, RuntimeError>(SecretBytes {
            bytes,
            _slot: slot,
            _protected: protected,
        })
    })??;

    fill_entropy(
        &mut secret.bytes,
        &mut control,
        #[cfg(test)]
        test_entropy,
    )?;
    control.finish(secret)
}

/// 通过同一系统源原地填满缓冲。调用方持有取熵槽并负责擦除失败缓冲。
pub(crate) fn fill_entropy<C>(
    bytes: &mut [u8],
    control: &mut Control<'_, C>,
    #[cfg(test)] mut test_entropy: Option<&mut TestEntropy<'_>>,
) -> Result<(), C> {
    let source = SystemRandom::new();
    for mut remaining in bytes.chunks_mut(CHECKPOINT_BYTES) {
        while !remaining.is_empty() {
            let written = control.host(|| {
                #[cfg(test)]
                if let Some(test_entropy) = test_entropy.as_deref_mut() {
                    return test_entropy(remaining).ok_or_else(entropy_error);
                }
                #[cfg(feature = "b7-evidence")]
                crate::b7_evidence::observe(crate::b7_evidence::Event::EntropyWaiting);
                // ring 的成功表示整片写完，短读在锁定的系统源内补齐。
                let filled = source.fill(remaining);
                #[cfg(feature = "b7-evidence")]
                crate::b7_evidence::observe(crate::b7_evidence::Event::EntropyReturned {
                    filled: filled.is_ok(),
                });
                filled.map_err(|_| entropy_error())?;
                Ok::<_, RuntimeError>(remaining.len())
            });
            #[cfg(feature = "b7-evidence")]
            crate::b7_evidence::observe(crate::b7_evidence::Event::EntropyPostCheck {
                interrupted: matches!(
                    &written,
                    Err(crate::operation_control::Failure::Interrupted(_))
                ),
            });
            let written = written??;
            if written == 0 || written > remaining.len() {
                return Err(entropy_error().into());
            }
            remaining = &mut remaining[written..];
        }
    }
    Ok(())
}

/// 请求长度超出允许范围时的冻结错误。
fn length_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "CSPRNG_INVALID_LENGTH",
        "runtime.csprng_invalid_length",
        "随机字节数量必须在 1～65,536",
    )
}

/// 秘密槽、取熵槽或保护内存额度耗尽时的资源错误。
fn limit_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "CRYPTO_LIMIT_EXCEEDED",
        "runtime.crypto_limit_exceeded",
        "取熵操作超出资源限额",
    )
}

/// 熵源失败或报告无效写入长度时的统一错误。
fn entropy_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "CSPRNG_ENTROPY_FAILED",
        "runtime.csprng_entropy_failed",
        "系统熵源未能完整填充秘密缓冲区",
    )
}
