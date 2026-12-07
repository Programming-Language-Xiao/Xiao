//! B8 HTTP/1.1 客户端和服务端的 Runtime 私有入口。

use std::time::Instant;

use crate::operation_control::{CHECKPOINT_BYTES, CheckpointResult, Failure, Result};
use crate::{ALLOCATION_CODE, RuntimeCancellation, RuntimeError, RuntimeErrorKind, RuntimeResult};

/// 小写名称和原序同名值组成的独立头列表。
type Headers = Vec<(String, String)>;

/// 运行控制沿 B3 原有错误通道交付。令牌可直接唤醒宿主轮询。
pub(crate) struct Run<'a, C> {
    pub(crate) checkpoint: &'a mut dyn FnMut() -> CheckpointResult<C>,
    pub(crate) deadline: Option<Instant>,
    pub(crate) wake: Option<&'a RuntimeCancellation>,
}

/// HTTP 单次调用借读的已定型参数。
pub(crate) struct Request<'a> {
    pub(crate) method: &'a str,
    pub(crate) url: &'a str,
    pub(crate) headers: &'a [(&'a str, &'a str)],
    pub(crate) body: &'a [u8],
    pub(crate) timeout_ms: i64,
}

/// HTTP 错误与诊断只保留冻结身份。
#[derive(Clone, Copy)]
enum Error {
    InvalidInput,
    State,
    Protocol,
    Unsupported,
    TargetDenied,
    AddressInUse,
    Dns,
    Connect,
    Io,
    Tls,
    Timeout,
    Limit,
    Rate,
    Platform,
    Internal,
}

impl From<Error> for RuntimeError {
    /// 使用 Runtime 的固定错误身份和错误通道。
    fn from(error: Error) -> Self {
        let other = RuntimeErrorKind::Other;
        let resource = RuntimeErrorKind::Resource;
        let (code, key, message, kind) = match error {
            Error::InvalidInput => (
                "HTTP_INVALID_INPUT",
                "runtime.http_invalid_input",
                "HTTP 输入无效",
                other,
            ),
            Error::State => (
                "HTTP_STATE",
                "runtime.http_state",
                "当前 HTTP 状态不接纳操作",
                other,
            ),
            Error::Protocol => (
                "HTTP_PROTOCOL",
                "runtime.http_protocol",
                "HTTP 消息语法或边界无效",
                other,
            ),
            Error::Unsupported => (
                "HTTP_UNSUPPORTED",
                "runtime.http_unsupported",
                "HTTP 消息超出支持的协议子集",
                other,
            ),
            Error::TargetDenied => (
                "HTTP_TARGET_DENIED",
                "runtime.http_target_denied",
                "HTTP 目的地址被拒绝",
                other,
            ),
            Error::AddressInUse => (
                "HTTP_ADDRESS_IN_USE",
                "runtime.http_address_in_use",
                "HTTP 监听地址已占用",
                resource,
            ),
            Error::Dns => (
                "HTTP_DNS_FAILED",
                "runtime.http_dns_failed",
                "HTTP 名称解析失败",
                resource,
            ),
            Error::Connect => (
                "HTTP_CONNECT_FAILED",
                "runtime.http_connect_failed",
                "HTTP 建连失败",
                resource,
            ),
            Error::Io => (
                "HTTP_IO_FAILED",
                "runtime.http_io_failed",
                "HTTP 传输失败",
                resource,
            ),
            Error::Tls => (
                "HTTP_TLS_FAILED",
                "runtime.http_tls_failed",
                "HTTP 的 TLS 传输失败",
                other,
            ),
            Error::Timeout => (
                "HTTP_TIMEOUT",
                "runtime.http_timeout",
                "HTTP 操作期限已到",
                resource,
            ),
            Error::Limit => (
                "HTTP_LIMIT_EXCEEDED",
                "runtime.http_limit_exceeded",
                "HTTP 操作超出资源限额",
                resource,
            ),
            Error::Rate => (
                "HTTP_RATE_LIMITED",
                "runtime.http_rate_limited",
                "HTTP 入场超出速率限额",
                resource,
            ),
            Error::Platform => (
                "HTTP_UNSUPPORTED_PLATFORM",
                "runtime.http_unsupported_platform",
                "当前构建目标缺少 HTTP 宿主接线",
                resource,
            ),
            Error::Internal => (
                "HTTP_INTERNAL",
                "runtime.http_internal",
                "HTTP 内核状态异常",
                other,
            ),
        };
        Self::new(kind, code, key, message)
    }
}

impl<C> From<Error> for crate::operation_control::Failure<C> {
    /// 使用 Runtime 的固定错误身份和错误通道。
    fn from(error: Error) -> Self {
        Self::Runtime(error.into())
    }
}

/// 校验既有掩码，顺序为网络、时钟、取熵。
fn capability(mask: u64, tls: bool) -> RuntimeResult<()> {
    use crate::resources::require_capability;
    use xiao_intrinsics::{CAPABILITY_NETWORK, Capability};

    require_capability(mask, Capability::None)?;
    if mask & CAPABILITY_NETWORK == 0 {
        return Err(RuntimeError::capability_unavailable("network"));
    }
    if tls {
        require_capability(mask, Capability::Clock)?;
        require_capability(mask, Capability::Crypto)?;
    }
    Ok(())
}

/// 保留 B3 检查点的原始中断身份。
fn checkpoint<C>(run: &mut Run<'_, C>) -> Result<(), C> {
    (run.checkpoint)().map_err(Failure::Interrupted)
}

/// 以既有 Runtime 分配错误报告 HTTP 缓冲失败。
fn allocation_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        ALLOCATION_CODE,
        "runtime.allocation",
        "无法分配 HTTP 缓冲",
    )
}

/// 在既有内存预约内申请具体缓冲容量。
fn allocate<T>(count: usize) -> RuntimeResult<Vec<T>> {
    crate::crypto::reserve(count, "无法分配 HTTP 缓冲")
}

/// 在调用方的预约内复制字符串，逐段观察运行控制。
fn copy_string<C>(source: &str, mut check: impl FnMut() -> Result<(), C>) -> Result<String, C> {
    String::from_utf8(copy_body(source.as_bytes(), &mut check)?).map_err(|_| Error::Internal.into())
}

/// 在调用方的预约内复制物化正文。
fn copy_body<C>(source: &[u8], mut check: impl FnMut() -> Result<(), C>) -> Result<Vec<u8>, C> {
    let mut result = allocate(source.len())?;
    for bytes in source.chunks(CHECKPOINT_BYTES) {
        check()?;
        result.extend_from_slice(bytes);
    }
    Ok(result)
}

/// 在调用方的预约内按原序复制头字段。
fn copy_headers<C>(
    source: &Headers,
    mut check: impl FnMut() -> Result<(), C>,
) -> Result<Headers, C> {
    let mut result = allocate(source.len())?;
    for (name, value) in source {
        result.push((
            copy_string(name, &mut check)?,
            copy_string(value, &mut check)?,
        ));
    }
    Ok(result)
}

/// 共用的 HTTP 操作期限及检查点。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod budget;

/// 调用线程上的客户端交换。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod client;

/// 严格收帧与完整物化。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod framing;

/// 平台 socket 原语与取消唤醒。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod host;

/// 进程额度、内存预约和速率窗。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod limits;

/// 冻结的目标、方法和发送预检。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod protocol;

/// 调用线程上的服务端接入、回复与关闭。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod server;

/// 其他目标保留能力和所有权顺序，并在访问宿主前报告平台错误。
#[cfg(not(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
)))]
#[path = "unsupported.rs"]
mod client;

#[allow(unused_imports, reason = "由后续承载批次使用")]
pub(crate) use client::{HttpClient, HttpDrain, HttpResponse, HttpRuntime};

/// 缺宿主接线的目标也保留服务端的私有签名。
#[cfg(not(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
)))]
#[allow(unused_imports, reason = "由后续承载批次使用")]
pub(crate) use client::{HttpRequest, HttpServer};

/// 三个目标上的服务端句柄由同一私有内核交付。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
#[allow(unused_imports, reason = "由后续承载批次使用")]
pub(crate) use server::{HttpRequest, HttpServer};
