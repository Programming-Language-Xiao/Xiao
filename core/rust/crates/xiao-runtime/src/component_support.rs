//! 独立 Runtime 组件使用的内部 Rust 接口。

use std::any::Any;
use std::fmt;

use crate::{RuntimeResult, RuntimeTypeTag, StrongHandle};

/// 原生组件用到的核心调用边界。
pub use crate::abi::abi_component as native;
/// 元数据、借读和最后引用释放所用的载荷协议。
pub use crate::memory::ObjectPayload;

/// 复用核心值构造路径和运行检查点。
pub mod values {
    /// 复用 B7 的字节校验和可恢复缓冲分配。
    pub use crate::crypto::{byte_value, reserve};
    /// 复用操作安全点和调用方中断通道。
    pub use crate::operation_control::{
        CHECKPOINT_BYTES, CHECKPOINT_NODES, CheckpointResult, Control, ExecutionFailure, Failure,
        Result,
    };
    /// 沿用核心的能力拒绝顺序与错误。
    pub use crate::resources::require_capability;
}

/// 复用 B7 固定的 TLS 会话、授权和配额。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
pub mod tls {
    /// 在同一 B7 会话内推进握手、收发和关闭。
    pub use crate::tls::{
        TlsSession, client_in, destroy, eof, feed_in, finish, state, take_in, validate_hostname,
        write,
    };
    /// 固定证书回环测试专用的 TLS 接口。
    #[cfg(feature = "tls-test-support")]
    pub use crate::tls::{client_with_test_roots, test_provider};
}

/// 组件的宿主等待注册及其配额计数。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
pub mod host {
    /// 离开等待范围时撤销取消通知。
    pub use crate::concurrency::CancelHookRegistration;
    /// 用既有原子配额计数跟踪当前资源占用。
    pub use crate::csprng::Slot;

    /// RFC 6455 的公开握手随机数和帧掩码，与 B7 共用授权、取熵槽和失败清理。
    pub fn websocket_key<const N: usize, C>(
        mask: u64,
        checkpoint: impl FnMut() -> super::values::CheckpointResult<C>,
    ) -> super::values::Result<[u8; N], C> {
        const { assert!(N == 4 || N == 16) };
        let bytes = crate::csprng::read_in(
            &crate::RuntimeValue::Int(N as i64),
            mask,
            checkpoint,
            || Ok(()),
        )?;
        Ok(bytes.as_bytes().try_into().expect("固定长度的公开随机数"))
    }
}

/// 独立组件载荷的核心强引用。类型名由既有 Runtime 标签提供。
#[derive(Clone)]
pub struct ComponentHandle(StrongHandle);

impl ComponentHandle {
    /// 以可恢复分配建立组件载荷的首个拥有引用。
    pub fn try_new(payload: impl ObjectPayload) -> RuntimeResult<Self> {
        crate::memory::try_allocate_payload(payload).map(Self)
    }

    /// 接管已由入口验证的强引用。
    pub fn from_strong_handle(handle: StrongHandle) -> Self {
        Self(handle)
    }

    /// 向拥有槽交付强引用。
    pub fn into_strong_handle(self) -> StrongHandle {
        self.0
    }

    /// 在检查种类后借读组件私有载荷。
    pub fn with_payload<T: Any, R>(
        &self,
        tag: RuntimeTypeTag,
        read: impl FnOnce(&T) -> R,
    ) -> RuntimeResult<R> {
        self.0.with_payload(tag, read)
    }

    /// 在检查种类后更新组件私有载荷。
    pub fn with_payload_mut<T: Any, R>(&self, write: impl FnOnce(&mut T) -> R) -> RuntimeResult<R> {
        self.0.with_payload_mut(self.0.type_tag(), write)
    }

    /// Refreshes the measured size after changing an interior-mutable component payload.
    pub fn refresh_memory_usage(&self) {
        self.0.refresh_memory_usage();
    }
}

impl fmt::Debug for ComponentHandle {
    /// 仅输出固定的类型名称。
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0.type_tag().as_str())
    }
}
