//! Xiao 编译、运行和构建请求编排接口的 crate 入口。
//!
//! 当前提供 08-U0 统一前端和 09-B0-C 内部运行驱动器：源码只经过一次解析、模块分析、
//! 类型检查和生命周期分析，成功后交给 `xiao-ir` 验证，再由生产字节码和 VM 接口执行。
//! 用户可见的 CLI 接线仍留给 11/X0。

/// 已验证归档的构建及缓存编排。
mod archive;
/// 入口函数与模块的精确归档闭包。
mod archive_closure;
/// 归档输出与源码、资源和缓存的路径隔离。
mod archive_output;
/// 归档执行时的固定官方加载器接线。
mod archive_run;
/// 便携产物中的数据模块工具及源码身份。
mod data_dependencies;
/// 统一前端请求、上下文、结果和编排器。
mod frontend;
/// 统一前端向 VM 提供按需模块编译的接线。
mod module_loader;

/// 为使用自定义 VM 事件接收器的宿主提供当前任务的官方模块加载器。
pub fn standard_library_module_loader() -> impl xiao_vm::ModuleLoader {
    module_loader::DriverModuleLoader::new(None, None)
}

/// `-debug` 独立诊断进程与终端启动编排。
pub mod diagnostics;

/// 19B 由当前格式和 ABI 常量生成的兼容矩阵。
mod compatibility;
/// 前端到 LLVM 原生后端的内部构建驱动器。
mod native;
/// 环境包源码及其只读静态接口。
mod packages;
/// X0-A 子进程协议、帧编解码和 Rust 核心入口。
pub mod protocol;
/// 前端产物到生产 VM 的内部运行驱动器。
mod run;

/// 重导出兼容矩阵、当前版本清单和标准库身份。
pub use compatibility::{
    CompatibilityAction, CompatibilityAxis, CompatibilityCell, CompatibilityEvidence,
    CompatibilityStatus, CompatibilityVersions, STDLIB_INTERFACE_VERSION, StandardLibraryIdentity,
    TargetSupportCell, TargetSupportStatus, compatibility_matrix, concurrency_compatibility_matrix,
    current_compatibility_versions, current_standard_library_identity, target_support_matrix,
};

/// 重导出统一前端公共接口。
pub use frontend::{
    ExternalModuleGraph, FRONTEND_VERSION, FrontendArtifact, FrontendCompiler, FrontendContext,
    FrontendError, FrontendIoError, FrontendRequest, compile, empty_type_results,
};

/// 重导出前端到 VM 的结构化运行接口。
pub use run::{
    CancellationToken, DRIVER_CANCELLED_CODE, DRIVER_CONTROL_CODE, DRIVER_TIMEOUT_CODE,
    DRIVER_VERSION, DriverError, DriverExecution, DriverOutcome, DriverPhase, DriverRequest,
    ExitCode, FrontendVmDriver, RunControl, run, run_request,
};

/// 归档构建请求、结果和稳定错误。
pub use archive::{
    ArchiveBuildError, ArchiveBuildRequest, ArchiveBuildResult, ArchiveModuleObservation,
    build_archive,
};
/// 带固定官方加载器及取消控制的归档执行入口。
pub use archive_run::{run_archive, run_archive_with_control, run_archive_with_environment};
/// 重导出前端到 LLVM 原生程序的结构化构建接口。
pub use native::{FrontendNativeDriver, NativeBuildRequest, NativeBuildResult, NativeDriverError};
/// 可注入的环境包映射及其具体文件模块。
pub use packages::{PackageModule, PackageRegistry};

/// 重导出 X0-A 协议契约和标准输入/输出服务。
pub use protocol::{
    BUILD_ERROR_CODE, CANCELLED_ERROR_CODE, CORE_CRASH_CODE, CORE_VERSION, CoreVersions,
    DiagnosticConfig, DiagnosticFocusConfig, FRAME_ERROR_CODE, FRAME_LENGTH_BYTES, FrameError,
    MAX_FRAME_BYTES, OptimizationConfig, PROTOCOL_VERSION, ProtocolArtifact,
    ProtocolBackendLocation, ProtocolDiagnostic, ProtocolDiagnosticActivation, ProtocolError,
    ProtocolErrorBody, ProtocolEvent, ProtocolMetrics, ProtocolParam, ProtocolReport,
    ProtocolRequest, ProtocolResponse, ProtocolRuntimeConfig, ProtocolSpan, ProtocolStackFrame,
    ProtocolTarget, ProtocolValue, REQUEST_ERROR_CODE, RunEnvironment, RunOptions, SourceIdentity,
    ToolchainSpec, ToolchainVersionsSpec, UNSUPPORTED_OPERATION_CODE, VERSION_MISMATCH_CODE,
    core_crash_response, decode_frame, dispatch, encode_frame, read_frame, read_request, serve,
    serve_stdio, write_frame,
};

/// 已验证官方库的无引用导入消除。
mod official_imports;
