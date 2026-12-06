//! 借读适配和密码请求句柄表。

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::fmt;
use std::sync::atomic::{AtomicU64, Ordering};
use std::thread::{self, ThreadId};

use xiao_intrinsics::ValueType;

use super::*;
use crate::aead::{self, AeadKeyState};
use crate::containers::ArrayHandle;
use crate::csprng::{self, SecretBytes};
use crate::memory::{
    ObjectLayout, ObjectPayload, RuntimeTypeTag, StrongHandle, WeakHandle, try_allocate_payload,
};
use crate::operation_control::{CheckpointResult, Control, Result};
use crate::resources::require_capability;
use crate::tls::{self, TlsSession};
use crate::{RuntimeResult, StringHandle, hash, hmac};

#[cfg(test)]
#[path = "crypto_vm_tests.rs"]
/// 请求归属、配额、清理和可恢复结果分配回归。
mod tests;

/// 为进程内的每次请求分配独立身份。
static NEXT_REQUEST: AtomicU64 = AtomicU64::new(1);

/// 绑定创建者的进程、执行线程和请求身份。
#[derive(Clone, Copy, PartialEq, Eq)]
struct Owner {
    request: u64,
    process: u32,
    thread: ThreadId,
}

/// 各自持有独立配额的秘密对象种类。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Secret,
    AeadKey,
    TlsSession,
}

impl Kind {
    /// 从内存对象头还原已验证的密码种类。
    fn from_tag(tag: RuntimeTypeTag) -> Self {
        match tag {
            RuntimeTypeTag::Secret => Self::Secret,
            RuntimeTypeTag::AeadKey => Self::AeadKey,
            RuntimeTypeTag::TlsSession => Self::TlsSession,
            _ => unreachable!("密码对象由 Runtime 发放"),
        }
    }

    /// 返回内部对象标签。
    const fn tag(self) -> RuntimeTypeTag {
        match self {
            Self::Secret => RuntimeTypeTag::Secret,
            Self::AeadKey => RuntimeTypeTag::AeadKey,
            Self::TlsSession => RuntimeTypeTag::TlsSession,
        }
    }

    /// 返回本请求同时持有此类对象的上限。
    const fn limit(self) -> usize {
        match self {
            Self::Secret | Self::AeadKey => 64,
            Self::TlsSession => 8,
        }
    }

    /// 返回用于类型检查和调试的固定名称。
    const fn name(self) -> &'static str {
        match self {
            Self::Secret => "Secret",
            Self::AeadKey => "AeadKey",
            Self::TlsSession => "TlsSession",
        }
    }

    /// 按创建入口返回相应的配额错误。
    fn limit_error(self) -> RuntimeError {
        let (code, message_id) = match self {
            Self::Secret | Self::AeadKey => {
                ("CRYPTO_LIMIT_EXCEEDED", "runtime.crypto_limit_exceeded")
            }
            Self::TlsSession => ("TLS_LIMIT_EXCEEDED", "runtime.tls_limit_exceeded"),
        };
        RuntimeError::new(
            RuntimeErrorKind::Resource,
            code,
            message_id,
            "密码句柄超出请求配额",
        )
    }
}

/// 只有 Runtime 可以发放的句柄。克隆只保留同一所有权，载荷由原线程独占。
///
/// ```compile_fail
/// use xiao_runtime::crypto_intrinsics::CryptoHandle;
/// fn check_send<T: Send>() {}
/// check_send::<CryptoHandle>();
/// ```
#[derive(Clone)]
pub struct CryptoHandle(StrongHandle);

/// 句柄的归属信息和槽位代际，与材料共用一个对象头。
#[derive(Clone, Copy)]
struct Identity {
    owner: Owner,
    kind: Kind,
    slot: usize,
    generation: u64,
}

impl fmt::Debug for CryptoHandle {
    /// 仅输出固定的语言类型名。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0.type_tag().as_str())
    }
}

impl CryptoHandle {
    /// 接收原生借读槽保留的一份同种句柄。
    pub(crate) fn from_strong_handle(handle: StrongHandle) -> Self {
        Self(handle)
    }

    /// 把一次拥有引用移交给原生结果槽。
    pub(crate) fn into_strong_handle(self) -> StrongHandle {
        self.0
    }

    /// 在借出材料前读取固定大小的身份信息。
    fn identity(&self) -> RuntimeResult<Identity> {
        match Kind::from_tag(self.0.type_tag()) {
            Kind::Secret => self.identity_of::<SecretBytes>(),
            Kind::AeadKey => self.identity_of::<AeadKeyState>(),
            Kind::TlsSession => self.identity_of::<TlsSession>(),
        }
    }

    /// 核对对象种类并读取其身份。
    fn identity_of<T: 'static>(&self) -> RuntimeResult<Identity> {
        self.0
            .with_payload(self.0.type_tag(), |material: &Material<T>| {
                material.identity
            })
    }
}

/// 单个对象拥有的载荷，销毁时在所有别名仍存活的情况下取走。
struct Material<T> {
    identity: Identity,
    value: Option<T>,
}

impl<T: 'static> ObjectPayload for Material<T> {
    /// 内部内存对象统一使用 VM 专用标签。
    fn type_tag(&self) -> RuntimeTypeTag {
        self.identity.kind.tag()
    }

    /// 返回引用计数对象的内存布局。
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.type_tag())
    }

    /// 最后一个强引用释放时清理内核载荷。
    fn on_drop(&mut self) -> RuntimeResult<()> {
        self.value = None;
        Ok(())
    }

    /// 让通用对象头核对实际载荷类型。
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// 在实际类型匹配后借出可更新载荷。
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 弱登记允许最后一个语言引用正常触发释放。
struct Entry {
    generation: u64,
    handle: WeakHandle,
}

/// 一个请求中同类句柄的当前代际表。
#[derive(Default)]
struct Slots {
    entries: RefCell<Vec<Option<Entry>>>,
}

impl Slots {
    /// 先预留空载荷头，内核成功后再发布。
    fn prepare<T: 'static>(
        &self,
        owner: Owner,
        kind: Kind,
        generation: u64,
    ) -> RuntimeResult<CryptoHandle> {
        let mut entries = self.entries.borrow_mut();
        let slot = entries
            .iter()
            .position(|entry| entry.as_ref().is_none_or(|entry| !entry.handle.is_alive()))
            .unwrap_or(entries.len());
        if slot == kind.limit() {
            return Err(kind.limit_error());
        }
        if slot == entries.len() {
            entries.try_reserve(1).map_err(|_| {
                RuntimeError::new(
                    RuntimeErrorKind::Resource,
                    crate::ALLOCATION_CODE,
                    "runtime.allocation",
                    "无法预留密码句柄槽",
                )
            })?;
            entries.push(None);
        }
        let inner = try_allocate_payload(Material::<T> {
            identity: Identity {
                owner,
                kind,
                slot,
                generation,
            },
            value: None,
        })?;
        entries[slot] = Some(Entry {
            generation,
            handle: inner.downgrade(),
        });
        Ok(CryptoHandle(inner))
    }

    /// 只按槽位和代际查登记，不比较句柄对象或材料。
    fn contains(&self, handle: Identity) -> bool {
        self.entries
            .borrow()
            .get(handle.slot)
            .and_then(Option::as_ref)
            .is_some_and(|entry| entry.generation == handle.generation)
    }

    /// 同一合法别名只能移除自己的代际。
    fn remove(&self, handle: Identity) -> bool {
        if !self.contains(handle) {
            return false;
        }
        self.entries.borrow_mut()[handle.slot] = None;
        true
    }

    /// 清退仍被 VM 帧持有的所有载荷。
    fn clear<T: 'static>(&mut self) {
        for entry in self.entries.get_mut().drain(..).flatten() {
            if let Ok(handle) = entry.handle.upgrade() {
                let _ = handle.with_payload_mut(handle.type_tag(), |slot: &mut Material<T>| {
                    slot.value = None;
                });
            }
        }
    }
}

/// 密码请求的线程局部所有权。清退时使残留别名失活并擦除载荷。
pub struct CryptoRequest {
    owner: Owner,
    next_generation: Cell<u64>,
    secret: Slots,
    aead: Slots,
    tls: Slots,
}

impl Default for CryptoRequest {
    /// 为当前进程和线程创建独立的请求所有权。
    fn default() -> Self {
        Self {
            owner: Owner {
                request: NEXT_REQUEST
                    .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| n.checked_add(1))
                    .expect("密码请求身份已耗尽"),
                process: std::process::id(),
                thread: thread::current().id(),
            },
            next_generation: Cell::new(1),
            secret: Slots::default(),
            aead: Slots::default(),
            tls: Slots::default(),
        }
    }
}

impl Drop for CryptoRequest {
    /// 先移除登记，再释放槽内载荷。
    fn drop(&mut self) {
        self.tls.clear::<TlsSession>();
        self.aead.clear::<AeadKeyState>();
        self.secret.clear::<SecretBytes>();
    }
}

impl CryptoRequest {
    /// 校验外层槽、归属和能力后借读输入，按内核的检查点交付结果。
    pub fn execute<C>(
        &self,
        operation: CryptoOperation,
        values: &[&RuntimeValue],
        capabilities: u64,
        clock: Arc<TimeContext>,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<RuntimeValue, C> {
        self.execute_with_output(
            operation,
            values,
            capabilities,
            || clock.clone(),
            checkpoint,
            || Ok(()),
        )
    }

    /// 在内核现有的结果预留点同步预留原生 ABI 盒子。
    pub(crate) fn execute_with_output<C>(
        &self,
        operation: CryptoOperation,
        values: &[&RuntimeValue],
        capabilities: u64,
        clock: impl Fn() -> Arc<TimeContext>,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
        mut prepare_output: impl FnMut() -> RuntimeResult<()>,
    ) -> Result<RuntimeValue, C> {
        let parameters = operation.parameters();
        if values.len() != parameters.len() {
            return Err(RuntimeError::type_mismatch("密码操作的必填参数", "调用形态").into());
        }
        for (&value, &(_, expected)) in values.iter().zip(parameters) {
            check_argument(value, expected)?;
        }
        self.check_owner(self.owner)?;
        for &value in values {
            if let Some(handle) = handle(value) {
                self.check_owner(handle.identity()?.owner)?;
            }
        }
        require_capability(capabilities, operation.capability())?;
        borrow_arrays(values, &[], &mut |args| {
            self.dispatch(
                operation,
                args,
                capabilities,
                &clock,
                &mut checkpoint,
                &mut prepare_output,
            )
        })
    }

    /// 在能力与材料访问前确认句柄来源。
    fn check_owner(&self, owner: Owner) -> RuntimeResult<()> {
        if owner.process != std::process::id() {
            return Err(RuntimeError::resource_closed());
        }
        if owner.thread != thread::current().id() || owner != self.owner {
            return Err(RuntimeError::cross_thread());
        }
        Ok(())
    }

    /// 按操作选择对应的配额表。
    fn slots(&self, kind: Kind) -> &Slots {
        match kind {
            Kind::Secret => &self.secret,
            Kind::AeadKey => &self.aead,
            Kind::TlsSession => &self.tls,
        }
    }

    /// 让内核在确定额度后预留代际，成功时移交唯一材料。
    fn create<T: 'static, C>(
        &self,
        kind: Kind,
        prepare_output: &mut dyn FnMut() -> RuntimeResult<()>,
        initialize: impl FnOnce(&mut dyn FnMut() -> RuntimeResult<()>) -> Result<T, C>,
    ) -> Result<CryptoHandle, C> {
        let mut reserved = None;
        let material = initialize(&mut || {
            let generation = self.next_generation.get();
            self.next_generation.set(
                generation
                    .checked_add(1)
                    .ok_or_else(|| kind.limit_error())?,
            );
            reserved = Some(
                self.slots(kind)
                    .prepare::<T>(self.owner, kind, generation)?,
            );
            prepare_output()
        })?;
        let handle = reserved.expect("内核在启动前预留句柄");
        handle
            .0
            .with_payload_mut(kind.tag(), |slot: &mut Material<T>| {
                slot.value = Some(material);
            })?;
        #[cfg(feature = "b7-evidence")]
        match kind {
            Kind::Secret => crate::b7_evidence::observe(crate::b7_evidence::Event::SecretPublished),
            Kind::TlsSession => {
                crate::b7_evidence::observe(crate::b7_evidence::Event::TlsSessionPublished);
            }
            Kind::AeadKey => {}
        }
        Ok(handle)
    }

    /// 限定借用只在操作内存活，失活路径仍先交付根中断。
    fn borrow<T: 'static, R, C>(
        &self,
        handle: &CryptoHandle,
        checkpoint: &mut dyn FnMut() -> CheckpointResult<C>,
        operation: impl FnOnce(&mut T, &mut dyn FnMut() -> CheckpointResult<C>) -> Result<R, C>,
    ) -> Result<R, C> {
        let identity = handle.identity()?;
        if !self.slots(identity.kind).contains(identity) {
            checkpoint().map_err(Failure::Interrupted)?;
            return Err(RuntimeError::resource_closed().into());
        }
        handle
            .0
            .with_payload_mut(identity.kind.tag(), |slot: &mut Material<T>| {
                let material = slot
                    .value
                    .as_mut()
                    .ok_or_else(RuntimeError::resource_closed)?;
                operation(material, checkpoint)
            })?
    }

    /// 作废身份并释放内核载荷，再报告取消或截止。
    fn destroy<T: 'static, C>(
        &self,
        handle: &CryptoHandle,
        checkpoint: &mut dyn FnMut() -> CheckpointResult<C>,
        cleanup: impl FnOnce(&mut T) -> Result<(), C>,
    ) -> Result<RuntimeValue, C> {
        let identity = handle.identity()?;
        if self.slots(identity.kind).remove(identity) {
            let material = handle
                .0
                .with_payload_mut(identity.kind.tag(), |slot: &mut Material<T>| {
                    slot.value.take()
                })?;
            if let Some(mut material) = material {
                cleanup(&mut material)?;
            }
        }
        checkpoint().map_err(Failure::Interrupted)?;
        Ok(RuntimeValue::None)
    }

    /// 将声明过的值槽交给各冻结内核。
    fn dispatch<C>(
        &self,
        operation: CryptoOperation,
        args: &[Argument<'_>],
        capabilities: u64,
        clock: &dyn Fn() -> Arc<TimeContext>,
        checkpoint: &mut dyn FnMut() -> CheckpointResult<C>,
        prepare_output: &mut dyn FnMut() -> RuntimeResult<()>,
    ) -> Result<RuntimeValue, C> {
        use Argument::{Array, Handle, Value};
        use CryptoOperation::*;
        use RuntimeValue::{AeadKey, Bool, Int, None as Unit, Secret, Str, TlsSession as Session};
        match (operation, args) {
            (HashDigest, [Value(Str(algorithm)), Array(data)]) => {
                let bytes =
                    algorithm.with_str(|name| hash::digest(name, data, &mut *checkpoint))??;
                array(bytes, checkpoint, prepare_output)
            }
            (HashHexDigest, [Value(Str(algorithm)), Array(data)]) => {
                let text =
                    algorithm.with_str(|name| hash::hex_digest(name, data, &mut *checkpoint))??;
                string(text, checkpoint, prepare_output)
            }
            (HmacSign, [Value(Str(algorithm)), Handle(key), Array(data)]) => {
                let bytes = self.borrow(key, checkpoint, |secret: &mut SecretBytes, check| {
                    check().map_err(Failure::Interrupted)?;
                    algorithm.with_str(|name| hmac::sign(name, secret.as_bytes(), data, check))?
                })?;
                array(bytes, checkpoint, prepare_output)
            }
            (HmacVerify, [Value(Str(algorithm)), Handle(key), Array(data), Array(tag)]) => self
                .borrow(key, checkpoint, |secret: &mut SecretBytes, check| {
                    check().map_err(Failure::Interrupted)?;
                    algorithm
                        .with_str(|name| hmac::verify(name, secret.as_bytes(), data, tag, check))?
                        .map(Bool)
                }),
            (CsprngRead, [Value(count)]) => self
                .create(Kind::Secret, prepare_output, |prepare| {
                    csprng::read_in(count, capabilities, checkpoint, prepare)
                })
                .map(Secret),
            (CsprngSize, [Handle(secret)]) => {
                self.borrow(secret, checkpoint, |secret: &mut SecretBytes, check| {
                    let mut control = Control::begin(check)?;
                    control.finish(Int(secret.len() as i64))
                })
            }
            (CsprngDestroy, [Handle(secret)]) => {
                self.destroy::<SecretBytes, _>(secret, checkpoint, |_| Ok(()))
            }
            (AeadNewKey, [Value(mode)]) => self
                .create(Kind::AeadKey, prepare_output, |prepare| {
                    aead::new_key_in(mode, capabilities, checkpoint, prepare)
                })
                .map(AeadKey),
            (AeadSeal, [Handle(key), Array(plaintext), Array(ad)]) => {
                self.borrow(key, checkpoint, |key, check| {
                    staged_array(prepare_output, |prepare| {
                        aead::seal_in(key, None, plaintext, ad, check, prepare)
                    })
                })
            }
            (AeadSealWithNonce, [Handle(key), Array(nonce), Array(plaintext), Array(ad)]) => self
                .borrow(key, checkpoint, |key, check| {
                    staged_array(prepare_output, |prepare| {
                        aead::seal_in(key, Some(nonce), plaintext, ad, check, prepare)
                    })
                }),
            (AeadOpen, [Handle(key), Array(frame), Array(ad)]) => {
                self.borrow(key, checkpoint, |key, check| {
                    staged_array(prepare_output, |prepare| {
                        aead::open_in(key, frame, ad, check, prepare)
                    })
                })
            }
            (AeadDestroy, [Handle(key)]) => {
                self.destroy(key, checkpoint, |key| aead::destroy(key, || Ok(())))
            }
            (TlsClient, [Value(name), Value(alpn), Value(timeout)]) => self
                .create(Kind::TlsSession, prepare_output, |prepare| {
                    tls::client_in(
                        name,
                        alpn,
                        timeout,
                        clock(),
                        capabilities,
                        checkpoint,
                        prepare,
                    )
                })
                .map(Session),
            (TlsFeed, [Handle(session), Array(wire)]) => {
                self.borrow(session, checkpoint, |session, check| {
                    let mut output = None;
                    let phase = tls::feed_in(session, wire, capabilities, &mut *check, || {
                        output = Some(StringHandle::try_ascii_slot("handshaking".len())?);
                        prepare_output()
                    })?;
                    let output = output.expect("内核在更新前预留阶段字符串");
                    output.write_ascii(phase)?;
                    Ok(Str(output))
                })
            }
            (TlsTakeOutput | TlsRead, [Handle(session), Value(max)]) => {
                self.borrow(session, checkpoint, |session, check| {
                    staged_array(prepare_output, |prepare| {
                        tls::take_in(
                            session,
                            max,
                            capabilities,
                            operation == TlsRead,
                            check,
                            prepare,
                        )
                    })
                })
            }
            (TlsWrite, [Handle(session), Array(data)]) => {
                self.borrow(session, checkpoint, |session, check| {
                    tls::write(session, data, capabilities, check).map(|n| Int(n as i64))
                })
            }
            (TlsEof, [Handle(session)]) => self.borrow(session, checkpoint, |session, check| {
                tls::eof(session, capabilities, check).map(|()| Unit)
            }),
            (TlsFinish, [Handle(session)]) => self.borrow(session, checkpoint, |session, check| {
                tls::finish(session, capabilities, check).map(|()| Unit)
            }),
            (TlsRemainingMs, [Handle(session)]) => {
                self.borrow(session, checkpoint, |session, check| {
                    tls::remaining_ms(session, capabilities, check).map(|n| Int(n as i64))
                })
            }
            (TlsState, [Handle(session)]) => {
                let phase = self.borrow(session, checkpoint, |session, check| {
                    tls::state(session, check)
                })?;
                string(phase.to_owned(), checkpoint, prepare_output)
            }
            (TlsDestroy, [Handle(session)]) => self.destroy(session, checkpoint, |session| {
                tls::destroy(session, || Ok(()))
            }),
            _ => unreachable!("已按声明校验密码形参"),
        }
    }
}

/// 从已分类型的运行值借读内部引用。
fn handle(value: &RuntimeValue) -> Option<&CryptoHandle> {
    match value {
        RuntimeValue::Secret(handle)
        | RuntimeValue::AeadKey(handle)
        | RuntimeValue::TlsSession(handle) => Some(handle),
        _ => None,
    }
}

/// 只接受精确外层类型，字节元素留给内核按顺序检查。
fn check_argument(value: &RuntimeValue, expected: ValueType) -> RuntimeResult<()> {
    use RuntimeValue::*;
    let expected = match (value, expected) {
        (Str(_), ValueType::Str) | (Int(_), ValueType::Int) | (Array(_), ValueType::IntArray) => {
            return Ok(());
        }
        (Secret(h), ValueType::Secret) if h.0.type_tag() == Kind::Secret.tag() => return Ok(()),
        (AeadKey(h), ValueType::AeadKey) if h.0.type_tag() == Kind::AeadKey.tag() => return Ok(()),
        (TlsSession(h), ValueType::TlsSession) if h.0.type_tag() == Kind::TlsSession.tag() => {
            return Ok(());
        }
        (_, ValueType::Str) => "str",
        (_, ValueType::Int) => "int",
        (_, ValueType::IntArray) => "int[]",
        (_, ValueType::Secret) => Kind::Secret.name(),
        (_, ValueType::AeadKey) => Kind::AeadKey.name(),
        (_, ValueType::TlsSession) => Kind::TlsSession.name(),
        _ => unreachable!("已冻结的密码参数类型"),
    };
    Err(RuntimeError::type_mismatch(expected, "实参槽"))
}

/// 单次调用的只读形参视图。
#[derive(Clone, Copy)]
enum Argument<'a> {
    Value(&'a RuntimeValue),
    Array(&'a [RuntimeValue]),
    Handle(&'a CryptoHandle),
}

/// 嵌套数组借用，不复制输入也不让切片逃出调用。
fn borrow_arrays<R, C>(
    values: &[&RuntimeValue],
    bound: &[Argument<'_>],
    operation: &mut impl FnMut(&[Argument<'_>]) -> Result<R, C>,
) -> Result<R, C> {
    let Some((value, rest)) = values.split_first() else {
        return operation(bound);
    };
    match value {
        RuntimeValue::Array(array) => array.with_elements(|slice| {
            borrow_argument(Argument::Array(slice), rest, bound, operation)
        })?,
        value => borrow_argument(
            handle(value).map_or(Argument::Value(value), Argument::Handle),
            rest,
            bound,
            operation,
        ),
    }
}

/// 把当前借入值写入固定宽度栈槽。
fn borrow_argument<R, C>(
    argument: Argument<'_>,
    rest: &[&RuntimeValue],
    bound: &[Argument<'_>],
    operation: &mut impl FnMut(&[Argument<'_>]) -> Result<R, C>,
) -> Result<R, C> {
    let mut args = [argument; 4];
    args[..bound.len()].copy_from_slice(bound);
    borrow_arrays(rest, &args[..=bound.len()], operation)
}

/// 为无状态操作构造独立结果数组，并通过最终检查点。
fn array<C>(
    bytes: Vec<RuntimeValue>,
    checkpoint: &mut dyn FnMut() -> CheckpointResult<C>,
    prepare_output: &mut dyn FnMut() -> RuntimeResult<()>,
) -> Result<RuntimeValue, C> {
    let mut control = Control::begin(checkpoint)?;
    let output = ArrayHandle::try_new(bytes)?;
    prepare_output()?;
    control.finish(RuntimeValue::Array(output))
}

/// 在可观察状态改变前预分配数组对象头。
fn staged_array<C>(
    prepare_output: &mut dyn FnMut() -> RuntimeResult<()>,
    execute: impl FnOnce(&mut dyn FnMut() -> RuntimeResult<()>) -> Result<Vec<RuntimeValue>, C>,
) -> Result<RuntimeValue, C> {
    let mut output = None;
    let values = execute(&mut || {
        output = Some(ArrayHandle::try_new(Vec::new())?);
        prepare_output()
    })?;
    let output = output.expect("内核在更新前预留数组对象");
    output.with_elements_mut(|storage| *storage = values)?;
    Ok(RuntimeValue::Array(output))
}

/// 以受控分配发布完整字符串。
fn string<C>(
    text: String,
    checkpoint: &mut dyn FnMut() -> CheckpointResult<C>,
    prepare_output: &mut dyn FnMut() -> RuntimeResult<()>,
) -> Result<RuntimeValue, C> {
    let mut control = Control::begin(checkpoint)?;
    let output = StringHandle::try_new_controlled(text, &mut control)?;
    prepare_output()?;
    control.finish(RuntimeValue::Str(output))
}
