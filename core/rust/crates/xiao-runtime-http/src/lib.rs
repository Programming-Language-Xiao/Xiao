//! Xiao 的 HTTP 内核、VM 适配与原生 C ABI 实现。

/// 串行运行共用进程额度的 HTTP 契约测试。
#[cfg(test)]
pub(crate) static TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

/// HTTP C ABI 的借读输入、运行控制和结果交付。
mod abi_http;
/// 由 VM 和 C ABI 共用的 HTTP 内核。
mod http;

/// VM 请求上下文及其保留调用方中断的错误通道。
pub use http::vm::{Failure, HttpContext};

/// B8 教程验收的固定信任环境和回环 TLS 对端。
#[cfg(all(
    feature = "b8-evidence",
    any(
        all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
        all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
        all(target_os = "macos", target_arch = "aarch64"),
    )
))]
#[doc(hidden)]
pub mod b8_evidence {
    /// 在测试作用域安装固定根和监听确认，并运行回环 TLS 对端。
    pub use crate::http::fixture::{serve_tls, with_loopback};
}
