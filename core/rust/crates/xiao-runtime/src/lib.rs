//! Xiao 执行时值、内存和错误运行库的 crate 入口。
//!
//! 本阶段提供不透明对象头、单线程引用计数、字符串和静态签名表对象。
//! 字节码 VM、LLVM 后端、CLI 与并发调度器只应通过这里的稳定句柄接口接入，
//! 不得复制一套生命周期语义。

/// 稳定 C ABI 的 Runtime 符号实现；公开布局来自 `xiao-runtime-abi`。
mod abi;

/// 返回本次链接的 Runtime 是否编入测试故障点。
#[doc(hidden)]
pub fn test_failpoints_enabled() -> bool {
    cfg!(feature = "test-failpoints")
}

/// 仅测试构建启用的线程局部分配失败注入；没有环境变量或 C ABI 入口。
#[cfg(any(test, feature = "test-failpoints"))]
pub mod allocation_testing;
/// 每次运行接纳且只读共享的程序参数。
pub mod arguments;
/// 22C 共享句柄、32B 共享头和 Runtime ID 注册表。
pub mod concurrency;
/// 平台级未处理异常的最小机器报告入口。
mod crash;
/// 在 Runtime 值与共享 JSON/TOML 操作之间借读适配。
pub mod data_intrinsics;
/// 单次运行共享的环境快照及局部读写。
pub mod environment;
/// 22C Runtime/线程/任务池生命周期骨架。
pub mod scheduler;
/// 22A 冻结的 XCON v1 长度前缀序列化。
pub mod serialization;
/// VM 使用的不透明 Runtime/Thread/Task/Pool 句柄适配。
mod vm_concurrency;

/// B7 整块 ChaCha20-Poly1305 与密钥配额内核。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod aead;
/// B7 运行控制证据所用的线程局部观测和预算快照。
#[cfg(all(
    feature = "b7-evidence",
    any(
        all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
        all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
        all(target_os = "macos", target_arch = "aarch64"),
    ),
))]
#[doc(hidden)]
pub mod b7_evidence;
/// gzip 与 zlib 的整块压缩和解压。
pub mod compression;
/// 数组、元组、字典表、字典列和集合的运行对象。
pub mod containers;
/// B7 整块密码运算的共用字节检查和保护内存预约。
mod crypto;
/// B7 密码 VM 操作、请求归属和句柄生命周期。
pub mod crypto_intrinsics;
/// B7 三平台系统熵与私有秘密缓冲内核。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod csprng;
/// 稳定 Runtime 错误、原因链和结构化参数。
pub mod errors;
/// 由 VM 和 C ABI 共用的文件系统路径操作。
pub mod filesystem;
/// Unicode 标量宽度的文本、整数和定点浮点格式化。
pub mod fmt;
/// B7 整块 SHA-2 摘要内核。
mod hash;
/// B7 整块 SHA-2 HMAC 内核。
mod hmac;
/// B8 HTTP 内核及请求归属。
mod http;
/// HTTP 的 VM 值槽与请求上下文。
pub mod http_intrinsics {
    /// 执行上下文、共享句柄和原始故障通道。
    pub use crate::http::vm::{Failure, HttpContext, HttpHandle};
}
/// B8 精确 VM 验收的回环注入。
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
    /// 测试线程的固定信任环境和回环 TLS 对端。
    pub use crate::http::fixture::{serve_tls, with_loopback};
}
/// JSON 与 TOML 共用的不可变值，以及两种格式的 Rust 文本入口。
pub mod json_value;
/// 单次运行的日志配额与串行输出。
pub mod log;
/// 不透明对象头、强/弱句柄和引用计数策略。
pub mod memory;
/// decimal 与 fraction 的单线程不可变值及显式运算。
pub mod numeric_values;
/// 共享值运算的安全点和错误通道。
mod operation_control;
/// Unicode 正则程序与共享 PikeVM 运算。
pub mod regex;
/// VM 与 Runtime ABI 共用的资源操作与能力检查。
pub mod resources;
/// 由 05-C 签名驱动的表对象和状态机。
pub mod tables;
/// 仅供规格测试使用的释放计划驱动器。
pub mod testing;
/// UTC、运行内单调钟和可中断等待。
pub mod time;
/// B7 三平台 TLS 1.3 客户端与有界字节传输内核。
#[cfg(any(
    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
    all(target_os = "macos", target_arch = "aarch64"),
))]
mod tls;
/// 标量、字符串和统一 Runtime 值。
pub mod value;

/// 重导出 22C 共享句柄和 Runtime 身份基础。
pub use concurrency::{
    LockCancellation, RuntimeRegistry, SHARED_LOCKED, SHARED_WAITERS, SharedGuard, SharedHandle,
    SharedHandleError, SharedHeader, SharedLockError, SharedTag, SharedWeakHandle,
    global_runtime_registry,
};
/// 重导出容器句柄、字典形态和可哈希判定。
pub use containers::{ArrayHandle, DictHandle, DictKind, SetHandle, TupleHandle, is_hashable};
/// 重导出 Runtime 错误身份和结果别名。
pub use errors::{
    ALLOCATION_CODE, BackendLocation, CONCURRENCY_CANCELLED_CODE,
    CONCURRENCY_DETACHED_FAILURE_CODE, CONCURRENCY_POOL_ARGUMENT_CODE,
    CONCURRENCY_POOL_CLOSED_CODE, CONCURRENCY_RUNTIME_CLOSED_CODE, CONCURRENCY_SERIALIZATION_CODE,
    CONTAINER_HASHABILITY_CODE, CONTAINER_INDEX_CODE, CONTAINER_KEY_CODE, CROSS_THREAD_CODE,
    DIVISION_BY_ZERO_CODE, DiagnosticParam, ErrorAccumulator, FATAL_CORRUPT_ARTIFACT_CODE,
    FATAL_HARDWARE_CODE, FATAL_INTERNAL_CODE, FATAL_OUT_OF_MEMORY_CODE,
    FATAL_RUNTIME_INVARIANT_CODE, FATAL_STACK_OVERFLOW_CODE, FatalError, FatalKind, FrameKind,
    INVALID_HANDLE_CODE, INVALID_VALUE_CODE, ITERABLE_CODE, MessageRenderer,
    NON_TERMINATING_DIVISION_CODE, NUMERIC_LIMIT_CODE, NUMERIC_OVERFLOW_CODE, PreviewRenderer,
    RANDOM_COUNT_CODE, RANDOM_SEED_CODE, REFCOUNT_INVARIANT_CODE, RESOURCE_CLOSED_CODE,
    ReportClass, ReportRecord, RuntimeError, RuntimeErrorKind, RuntimeResult, SELECTOR_BOUNDS_CODE,
    SELECTOR_STEP_CODE, SET_COMPARISON_CODE, SET_MEMBERSHIP_CODE, SET_OPERATION_CODE, StackFrame,
    TABLE_DROP_CODE, TABLE_INIT_CODE, TABLE_STATE_CODE, TYPE_MISMATCH_CODE, USE_AFTER_RELEASE_CODE,
    WEAK_UPGRADE_CODE, XiaoError, XiaoErrorKind, XiaoResult,
};
/// 重导出对象头和强/弱句柄类型。
pub use memory::{
    CounterStrategyKind, MemoryMeasurement, NonAtomicRefCount, ObjectLayout, RefCountStrategy,
    ReleaseAction, ReleaseEvent, ReleaseTraceGuard, RuntimeTypeTag, StrongHandle, WeakHandle,
    flush_release_trace, start_memory_measurement, start_release_trace,
    start_release_trace_from_env, take_release_events,
};
/// 重导出 22C Runtime/线程/任务池 API。
pub use scheduler::{
    RuntimeCancellation, RuntimeExecError, RuntimeHandle, TaskHandle, TaskPool, ThreadHandle,
    cancellation_safe_point, current_cancellation_token, detached_reaper_queue_depth,
    record_detached_error, spawn, take_detached_errors,
};
/// 重导出 XCON v1 编解码和边界常量。
pub use serialization::{
    XCON_MAGIC, XCON_MAX_DEPTH, XCON_MAX_FRAME_BYTES, XCON_MAX_NODES, XCON_MAX_VALUE_BYTES,
    XCON_VERSION, XconError, XconValue, decode_xcon, encode_xcon,
};
/// 重导出表定义、钩子和生命周期状态。
pub use tables::{
    TableDefinition, TableDropHook, TableDropView, TableHooks, TableInitHook, TableInstance,
    TableObject, TableState,
};
/// 重导出释放计划测试驱动器和展开结果。
pub use testing::{CatchRoute, ReleaseExecution, RuntimeBinding, RuntimeDriver, UnwindExecution};
/// 重导出 Runtime 标量和字符串值。
pub use value::{
    ExternalResourceHandle, ExternalResourceKind, RuntimeValue, StringHandle, lfloat_divide,
};
/// 重导出 VM 并发句柄适配。
pub use vm_concurrency::{
    VM_DETACHED_ERROR_CAPACITY, VmConcurrencyValue, VmDetachedCompletionTracker, VmDetachedError,
    VmExecutionError, VmExecutionResult, VmTransferValue, execution_error,
    restore_vm_detached_error, take_vm_detached_error_drops, take_vm_detached_errors,
    take_vm_detached_errors_for, transfer_error,
};

/// VM/后端内部 sqrt 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_sqrt(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::sqrt(value)
}

/// VM/后端内部 floor 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_floor(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::floor(value)
}

/// VM/后端内部 ceil 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_ceil(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::ceil(value)
}

/// VM/后端内部最近偶数 round 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_round(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::round(value)
}

/// VM/后端内部 trunc 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_trunc(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::trunc(value)
}

/// VM/后端内部 abs 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_abs(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::abs(value)
}

/// VM/后端内部 min 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_min(left: f64, right: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::min(left, right)
}

/// VM/后端内部 max 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_max(left: f64, right: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::max(left, right)
}

/// VM/后端内部 pow 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_pow(base: f64, exponent: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::pow(base, exponent)
}

/// VM/后端内部弧度 sin 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_sin(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::sin(value)
}

/// VM/后端内部弧度 cos 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_cos(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::cos(value)
}

/// VM/后端内部弧度 tan 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_tan(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::tan(value)
}

/// VM/后端内部 exp 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_exp(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::exp(value)
}

/// VM/后端内部 ln 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_ln(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::ln(value)
}

/// VM/后端内部 log10 门面；非语言公开 API，不承诺 semver，不访问 ABI 挂起槽。
pub fn cmath_log10(value: f64) -> RuntimeResult<f64> {
    value::arithmetic::cmath::log10(value)
}

#[cfg(test)]
mod cmath_facade_tests;

/// 安装当前平台的最小未处理异常报告器。
///
/// 原生 ABI 入口会自动调用此初始化；宿主集成测试和嵌入式启动器也可以显式提前安装，
/// 但平台异常仍然只会生成 Fatal 机器报告，不会进入 Xiao `catch`。
pub fn install_platform_failure_reporter() {
    crash::install_platform_failure_reporter();
}
