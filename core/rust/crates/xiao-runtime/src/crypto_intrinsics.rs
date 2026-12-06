//! VM 的密码值槽和每请求句柄所有权。

use std::sync::Arc;

use xiao_intrinsics::CryptoOperation;

use crate::{RuntimeError, RuntimeErrorKind, RuntimeValue, time::TimeContext};

/// 密码入口保留 Runtime 错误与调用方中断。
pub use crate::operation_control::Failure;

/// 冻结契约接纳 B7 的目标。
pub const PLATFORM_SUPPORTED: bool = cfg!(any(
    all(
        target_os = "windows",
        target_arch = "x86_64",
        target_env = "msvc"
    ),
    all(
        target_os = "linux",
        target_arch = "x86_64",
        target_env = "gnu"
    ),
    all(target_os = "macos", target_arch = "aarch64"),
));

/// 目标缺少冻结的密码内核时使用的运行预检错误。
pub fn unsupported_platform() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "CRYPTO_UNSUPPORTED_PLATFORM",
        "runtime.crypto_unsupported_platform",
        "当前目标不支持密码标准库",
    )
}

#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
#[path = "crypto_vm.rs"]
/// 受支持目标上的秘密值与内核分派。
mod platform;

#[cfg(not(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
)))]
/// 缺少冻结宿主内核的目标。
mod platform {
    use super::*;

    /// 不支持目标上的不可构造句柄类型。
    #[derive(Clone, Debug)]
    pub struct CryptoHandle(std::convert::Infallible);

    impl CryptoHandle {
        /// 当前目标没有可供 ABI 转入的密码句柄。
        pub(crate) fn from_strong_handle(_: crate::memory::StrongHandle) -> Self {
            unreachable!("不支持的目标无法创建密码句柄")
        }

        /// 当前目标没有可供 ABI 转出的密码句柄。
        pub(crate) fn into_strong_handle(self) -> crate::memory::StrongHandle {
            match self.0 {}
        }
    }

    /// 不支持目标的运行上下文。
    #[derive(Default)]
    pub struct CryptoRequest;

    impl CryptoRequest {
        /// 在不支持目标上请求密码操作时返回平台错误。
        pub fn execute<C>(
            &self,
            _: CryptoOperation,
            _: &[&RuntimeValue],
            _: u64,
            _: Arc<TimeContext>,
            _: impl FnMut() -> Result<(), C>,
        ) -> Result<RuntimeValue, Failure<C>> {
            Err(unsupported_platform().into())
        }

        /// 原生借读槽使用相同的平台拒绝路径。
        pub(crate) fn execute_with_output<C>(
            &self,
            _: CryptoOperation,
            _: &[&RuntimeValue],
            _: u64,
            _: impl Fn() -> Arc<TimeContext>,
            _: impl FnMut() -> Result<(), C>,
            _: impl FnMut() -> crate::RuntimeResult<()>,
        ) -> Result<RuntimeValue, Failure<C>> {
            Err(unsupported_platform().into())
        }
    }
}

/// VM 值使用的不透明请求句柄与请求所有权。
pub use platform::{CryptoHandle, CryptoRequest};
