//! B7 整块 AEAD 内核。调用方负责外层槽和句柄归属检查。

use std::fmt;
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::atomic::AtomicUsize;

use ring::aead::{self as ring_aead, Aad, LessSafeKey, Nonce, UnboundKey};
use xiao_intrinsics::Capability;
use zeroize::{Zeroize, Zeroizing};

use crate::crypto::{Reservation, byte_value, copy_bytes, reserve, validate_bytes};
#[cfg(test)]
use crate::csprng::TestEntropy;
use crate::csprng::{Slot, fill_entropy, reserve_entropy};
use crate::operation_control::{CheckpointResult, Control, Failure, Result};
use crate::resources::require_capability;
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue};

#[cfg(test)]
mod tests;

const KEY_BYTES: usize = 32;
const PREFIX_BYTES: usize = 8;
const NONCE_BYTES: usize = 12;
const TAG_BYTES: usize = 16;
const FRAME_OVERHEAD: usize = NONCE_BYTES + TAG_BYTES;
const MAX_PLAINTEXT_BYTES: usize = 65_536;
const MAX_AD_BYTES: usize = 16_384;
const MAX_FRAME_BYTES: usize = MAX_PLAINTEXT_BYTES + FRAME_OVERHEAD;
const MAX_ATTEMPTS: u64 = 1 << 20;
const MAX_PAYLOAD_AND_AD_BYTES: u64 = 1 << 32;
const MAX_PROCESS_KEYS: usize = 256;
static LIVE_KEYS: AtomicUsize = AtomicUsize::new(0);

/// 密钥状态由 Runtime 独占，销毁后保留可识别的失活状态。
pub(crate) struct AeadKeyState {
    live: Option<LiveKey>,
}

impl AeadKeyState {
    /// 读取存活密钥的长度元数据。
    pub(crate) fn len(&self) -> RuntimeResult<usize> {
        Ok(self.raw()?.len())
    }

    /// 借读存活密钥的 32 字节材料，供 crate 内部调用。
    pub(crate) fn raw(&self) -> RuntimeResult<&[u8]> {
        let live = self
            .live
            .as_ref()
            .ok_or_else(RuntimeError::resource_closed)?;
        Ok(live.raw())
    }

    fn live_mut(&mut self) -> RuntimeResult<&mut LiveKey> {
        self.live.as_mut().ok_or_else(RuntimeError::resource_closed)
    }
}

impl fmt::Debug for AeadKeyState {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("AeadKeyState")
    }
}

struct LiveKey {
    // auto 前缀紧跟钥材，熵源直接填充两段，释放时一起擦除。
    material: SensitiveBytes,
    nonces: NonceState,
    sealing: Usage,
    opening: Usage,
    _slot: Slot,
    _protected: Reservation,
}

impl LiveKey {
    fn raw(&self) -> &[u8] {
        &self.material.0[..KEY_BYTES]
    }
}

impl Drop for LiveKey {
    fn drop(&mut self) {
        match &mut self.nonces {
            NonceState::Auto(next) => next.zeroize(),
            NonceState::Caller(frontier) => frontier.zeroize(),
        }
        self.sealing.clear();
        self.opening.clear();
    }
}

enum NonceState {
    // 比 u32 宽一位以上，使末枚 nonce 用过后仍能表示耗尽。
    Auto(u64),
    Caller(Option<[u8; NONCE_BYTES]>),
}

#[derive(Default)]
struct Usage {
    attempts: u64,
    bytes: u64,
}

impl Usage {
    fn checked_next(&self, payload: usize, ad: usize) -> RuntimeResult<Self> {
        let attempts = self
            .attempts
            .checked_add(1)
            .filter(|&attempts| attempts <= MAX_ATTEMPTS)
            .ok_or_else(key_limit_error)?;
        let bytes = payload
            .checked_add(ad)
            .and_then(|bytes| u64::try_from(bytes).ok())
            .and_then(|bytes| self.bytes.checked_add(bytes))
            .filter(|&total| total <= MAX_PAYLOAD_AND_AD_BYTES)
            .ok_or_else(key_limit_error)?;
        Ok(Self { attempts, bytes })
    }

    fn clear(&mut self) {
        self.attempts.zeroize();
        self.bytes.zeroize();
    }
}

/// 在检查参数类型、能力和运行控制后创建模式固定的密钥。
pub(crate) fn new_key<C>(
    mode: &RuntimeValue,
    granted_capabilities: u64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<AeadKeyState, C> {
    new_key_inner(
        mode,
        granted_capabilities,
        checkpoint,
        #[cfg(test)]
        None,
    )
}

fn new_key_inner<C>(
    mode: &RuntimeValue,
    granted_capabilities: u64,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    #[cfg(test)] test_entropy: Option<&mut TestEntropy<'_>>,
) -> Result<AeadKeyState, C> {
    let RuntimeValue::Str(mode) = mode else {
        return Err(RuntimeError::type_mismatch("str", mode.type_name()).into());
    };
    require_capability(granted_capabilities, Capability::Crypto)?;
    let mut control = Control::begin(&mut checkpoint)?;
    let (nonces, material_len) = mode.with_str(|mode| match mode {
        "auto" => Ok((NonceState::Auto(0), KEY_BYTES + PREFIX_BYTES)),
        "caller" => Ok((NonceState::Caller(None), KEY_BYTES)),
        _ => Err(invalid_mode_error()),
    })??;

    let slot = Slot::acquire(&LIVE_KEYS, MAX_PROCESS_KEYS).ok_or_else(limit_error)?;
    let _entropy_slot = reserve_entropy().ok_or_else(limit_error)?;
    let protected = Reservation::acquire(material_len).ok_or_else(limit_error)?;
    let mut live = control.host(|| {
        let mut material = reserve(material_len, "无法分配 AEAD 密钥缓冲区")?;
        material.resize(material_len, 0);
        Ok::<_, RuntimeError>(LiveKey {
            material: SensitiveBytes(material),
            nonces,
            sealing: Usage::default(),
            opening: Usage::default(),
            _slot: slot,
            _protected: protected,
        })
    })??;
    fill_entropy(
        &mut live.material.0,
        &mut control,
        #[cfg(test)]
        test_entropy,
    )?;
    control.finish(AeadKeyState { live: Some(live) })
}

/// 先销毁钥材与计数，再交付运行中断。对同一状态重复销毁是幂等的。
pub(crate) fn destroy<C>(
    key: &mut AeadKeyState,
    checkpoint: impl FnOnce() -> CheckpointResult<C>,
) -> Result<(), C> {
    key.live = None;
    checkpoint().map_err(Failure::Interrupted)
}

/// 使用密钥内置计数器生成 nonce，并封装完整帧。
pub(crate) fn seal<C>(
    key: &mut AeadKeyState,
    plaintext: &[RuntimeValue],
    ad: &[RuntimeValue],
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    seal_inner(key, None, plaintext, ad, checkpoint)
}

/// 接收调用方提供的 nonce，核对其严格大于此前预约的最大值。
pub(crate) fn seal_with_nonce<C>(
    key: &mut AeadKeyState,
    nonce: &[RuntimeValue],
    plaintext: &[RuntimeValue],
    ad: &[RuntimeValue],
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    seal_inner(key, Some(nonce), plaintext, ad, checkpoint)
}

fn seal_inner<C>(
    key: &mut AeadKeyState,
    caller_nonce: Option<&[RuntimeValue]>,
    plaintext: &[RuntimeValue],
    ad: &[RuntimeValue],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let key = key.live_mut()?;
    match (&key.nonces, caller_nonce) {
        (NonceState::Auto(_), None) => (),
        (NonceState::Caller(_), Some(nonce)) if nonce.len() == NONCE_BYTES => (),
        (NonceState::Caller(_), Some(_)) => return Err(nonce_length_error().into()),
        _ => return Err(invalid_mode_error().into()),
    }
    if plaintext.len() > MAX_PLAINTEXT_BYTES || ad.len() > MAX_AD_BYTES {
        return Err(limit_error().into());
    }

    let mut nonce = Zeroizing::new([0; NONCE_BYTES]);
    if let Some(values) = caller_nonce {
        for (destination, value) in nonce.iter_mut().zip(values) {
            *destination = byte_value(value)?;
            control.node()?;
        }
    }
    validate_bytes(plaintext, &mut control)?;
    validate_bytes(ad, &mut control)?;

    match &key.nonces {
        NonceState::Auto(next) => {
            let counter = u32::try_from(*next).map_err(|_| key_limit_error())?;
            nonce[..PREFIX_BYTES].copy_from_slice(&key.material.0[KEY_BYTES..]);
            nonce[PREFIX_BYTES..].copy_from_slice(&counter.to_be_bytes());
        }
        NonceState::Caller(frontier) => {
            if frontier.is_some_and(|previous| *nonce <= previous) {
                return Err(nonce_order_error().into());
            }
        }
    }
    let usage = key.sealing.checked_next(plaintext.len(), ad.len())?;
    let ciphertext_end = NONCE_BYTES + plaintext.len();
    let frame_len = ciphertext_end + TAG_BYTES;
    let mut buffers = Buffers::allocate(frame_len, ad.len(), frame_len, &mut control)?;
    let scratch = &mut buffers.scratch.0;
    scratch.extend_from_slice(nonce.as_ref());
    copy_bytes(plaintext, scratch, &mut control)?;
    scratch.resize(frame_len, 0);
    copy_bytes(ad, scratch, &mut control)?;

    control.host(|| {
        // 检查点通过后预约，后端失败和此后的中断均保留用量与前沿。
        key.sealing = usage;
        match &mut key.nonces {
            NonceState::Auto(next) => *next += 1,
            NonceState::Caller(frontier) => *frontier = Some(*nonce),
        }
        let (frame, ad) = scratch.split_at_mut(frame_len);
        let tag = run_backend(|| {
            backend_key(key.raw())?
                .seal_in_place_separate_tag(
                    Nonce::assume_unique_for_key(*nonce),
                    Aad::from(&*ad),
                    &mut frame[NONCE_BYTES..ciphertext_end],
                )
                .map_err(|_| internal_error())
        })?;
        if tag.as_ref().len() != TAG_BYTES {
            return Err(internal_error());
        }
        frame[ciphertext_end..].copy_from_slice(tag.as_ref());
        Ok(())
    })??;

    buffers.publish(0..frame_len, &mut control)
}

/// 使用帧内 nonce 完整认证，成功后才写入待发布的明文槽。
pub(crate) fn open<C>(
    key: &mut AeadKeyState,
    frame: &[RuntimeValue],
    ad: &[RuntimeValue],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<Vec<RuntimeValue>, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let key = key.live_mut()?;
    if frame.len() > MAX_FRAME_BYTES || ad.len() > MAX_AD_BYTES {
        return Err(limit_error().into());
    }
    validate_bytes(frame, &mut control)?;
    validate_bytes(ad, &mut control)?;
    let payload_len = frame
        .len()
        .checked_sub(FRAME_OVERHEAD)
        .ok_or_else(auth_error)?;
    let usage = key.opening.checked_next(payload_len, ad.len())?;
    let mut buffers = Buffers::allocate(frame.len(), ad.len(), payload_len, &mut control)?;
    let scratch = &mut buffers.scratch.0;
    copy_bytes(frame, scratch, &mut control)?;
    copy_bytes(ad, scratch, &mut control)?;

    control.host(|| {
        key.opening = usage;
        let (frame, ad) = scratch.split_at_mut(frame.len());
        let (nonce, body) = frame.split_at_mut(NONCE_BYTES);
        let plaintext_len = run_backend(|| {
            let nonce = Nonce::try_assume_unique_for_key(nonce).map_err(|_| internal_error())?;
            // ring 可能先就地解密再比较标签。暂存在认证失败时随缓冲擦除。
            backend_key(key.raw())?
                .open_in_place(nonce, Aad::from(&*ad), body)
                .map(|plaintext| plaintext.len())
                .map_err(|_| auth_error())
        })?;
        if plaintext_len != payload_len {
            return Err(internal_error());
        }
        Ok(())
    })??;

    buffers.publish(NONCE_BYTES..NONCE_BYTES + payload_len, &mut control)
}

struct SensitiveBytes(Vec<u8>);

impl Drop for SensitiveBytes {
    fn drop(&mut self) {
        self.0.as_mut_slice().zeroize();
        #[cfg(test)]
        tests::observe_bytes(&self.0);
    }
}

struct PendingOutput(Vec<RuntimeValue>);

impl Drop for PendingOutput {
    fn drop(&mut self) {
        for value in &mut self.0 {
            if let RuntimeValue::Int(byte) = value {
                byte.zeroize();
            }
        }
        #[cfg(test)]
        tests::observe_output(&self.0);
    }
}

struct Buffers {
    scratch: SensitiveBytes,
    output: PendingOutput,
    _protected: Reservation,
}

impl Buffers {
    fn allocate<C>(
        frame_len: usize,
        ad_len: usize,
        output_len: usize,
        control: &mut Control<'_, C>,
    ) -> Result<Self, C> {
        let scratch_len = frame_len.checked_add(ad_len).ok_or_else(limit_error)?;
        let requested = output_len
            .checked_mul(size_of::<RuntimeValue>())
            .and_then(|output_bytes| output_bytes.checked_add(scratch_len))
            .ok_or_else(limit_error)?;
        let protected = Reservation::acquire(requested).ok_or_else(limit_error)?;
        Ok(control.host(|| {
            const MESSAGE: &str = "无法分配 AEAD 暂存或结果缓冲区";
            Ok::<_, RuntimeError>(Self {
                scratch: SensitiveBytes(reserve(scratch_len, MESSAGE)?),
                output: PendingOutput(reserve(output_len, MESSAGE)?),
                _protected: protected,
            })
        })??)
    }

    fn publish<C>(
        mut self,
        range: Range<usize>,
        control: &mut Control<'_, C>,
    ) -> Result<Vec<RuntimeValue>, C> {
        for &byte in &self.scratch.0[range] {
            self.output.0.push(RuntimeValue::Int(i64::from(byte)));
            control.node()?;
        }
        control.check()?;
        Ok(std::mem::take(&mut self.output.0))
    }
}

fn backend_key(raw: &[u8]) -> RuntimeResult<LessSafeKey> {
    #[cfg(test)]
    let raw = if tests::reject_backend_key() {
        &[]
    } else {
        raw
    };
    UnboundKey::new(&ring_aead::CHACHA20_POLY1305, raw)
        .map(LessSafeKey::new)
        .map_err(|_| internal_error())
}

fn run_backend<T>(operation: impl FnOnce() -> RuntimeResult<T>) -> RuntimeResult<T> {
    // 后端只读钥材并修改独占的暂存，异常时暂存不会被发布。
    catch_unwind(AssertUnwindSafe(operation)).map_err(|_| internal_error())?
}

fn invalid_mode_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "AEAD_INVALID_MODE",
        "runtime.aead_invalid_mode",
        "AEAD 密钥模式无效或与封装入口不符",
    )
}

fn nonce_length_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "AEAD_NONCE_LENGTH",
        "runtime.aead_nonce_length",
        "AEAD nonce 必须为 12 字节",
    )
}

fn nonce_order_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "AEAD_NONCE_ORDER",
        "runtime.aead_nonce_order",
        "AEAD nonce 必须严格递增",
    )
}

fn key_limit_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "AEAD_KEY_LIMIT",
        "runtime.aead_key_limit",
        "AEAD 密钥的本方向额度已耗尽",
    )
}

fn limit_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "CRYPTO_LIMIT_EXCEEDED",
        "runtime.crypto_limit_exceeded",
        "AEAD 操作超出资源限额",
    )
}

fn auth_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "AEAD_AUTH_FAILED",
        "runtime.aead_auth_failed",
        "AEAD 认证失败",
    )
}

fn internal_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "CRYPTO_INTERNAL",
        "runtime.crypto_internal",
        "AEAD 运算内部失败",
    )
}
