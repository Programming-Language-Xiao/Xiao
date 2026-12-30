//! Xiao Rust 字节码虚拟机。
//!
//! 09R 冻结的解释循环已经转为生产路径；`research` 子模块只保留兼容重导出，
//! 让研究期共享向量和三机型复现继续使用原路径。

/// 语义核与值载体之间的窄接口。
pub mod carrier;
/// 调用帧与运行时作用域栈。
pub mod frame;
/// 候选机型的载体实现；生产入口仍固定走栈式。
pub mod machine;
/// 环境包与本地模块的统一延迟编译回调。
pub mod modules;
/// 值运算的薄包装，语义核经它调用 Runtime 算子表。
pub mod ops;
/// 运行入口、结构化结果与运行指标。
pub mod run;
/// 机型无关的三地址语义核。
pub mod semantics;
/// 调试事件接收器。
pub mod sink;

/// Whether the VM has compiled in the named database driver.
#[must_use]
pub fn database_component_enabled(name: &str) -> bool {
    const ENABLED: &[&str] = &[
        #[cfg(feature = "db-sqlite")]
        "sqlite",
        #[cfg(feature = "db-postgres")]
        "postgres",
        #[cfg(feature = "db-mysql")]
        "mysql",
        #[cfg(feature = "db-redis")]
        "redis",
    ];
    ENABLED.contains(&name)
}

/// 重导出载体接口、构造上下文、映射点与指标。
pub use carrier::{Carrier, CarrierContext, CarrierMetrics, MapPoint, empty_register_error};
/// 重导出调用帧类型。
pub use frame::Frame;
/// 重导出混合式窗口/求值栈载体。
pub use machine::hybrid::{
    HYBRID_WINDOW_CAPACITY, HybridCarrier, HybridLocation, WindowStackCarrier,
};
/// 重导出分类型寄存器载体与物理位置。
pub use machine::register::{RegisterCarrier, RegisterLocation, TypedRegisterCarrier};
/// 重导出栈式载体。
pub use machine::stack::StackCarrier;
/// VM 按需请求文件模块的公开边界。
pub use modules::{
    CompiledModule, ExecutableModule, ModuleLoader, STANDARD_LIBRARY_NAMESPACE,
    STANDARD_LIBRARY_PREFIX,
};
/// 重导出运行入口、结果与指标。
pub use run::{
    CancellationSource, CancellationToken, DEFAULT_CHECKPOINT_INTERVAL, DEFAULT_MAX_CALL_DEPTH,
    MAX_MAX_CALL_DEPTH, RunOutcome, RunRequest, RunRequestError, RunResult, VM_OPTIONS_CODE,
    VM_REQUEST_CODE, VmMetrics, VmOptions, VmOptionsError, XiaocLoadError, load_xiaoc, run,
    run_checked, run_hybrid, run_production, run_register, run_request,
    run_request_with_environment, run_request_with_session, run_with, run_with_machine_seed,
    run_with_seed, run_with_values, run_xiaoc, run_xiaoc_production,
    run_xiaoc_production_with_arguments, run_xiaoc_production_with_capabilities,
    run_xiaoc_production_with_environment, run_xiaoc_production_with_features,
    run_xiaoc_production_with_loader, run_xiaoc_with_runtime_features,
};
/// 重导出语义核与终止原因。
pub use semantics::{Fault, Vm, VmSession};
/// 重导出调试事件与接收器。
pub use sink::{
    BoundedSink, DEFAULT_EVENT_CAPACITY, MAX_EVENT_CAPACITY, NullSink, RecordingSink, VmEvent,
    VmEventSink,
};
/// 重导出跨运行入口共享的已接纳参数。
pub use xiao_runtime::arguments::ArgumentsSnapshot;
/// 重导出归一次执行所有的环境快照。
pub use xiao_runtime::environment::EnvironmentSnapshot;

/// 09R 冻结产物的兼容重导出层；沿革见 09R2D，冻结依据见 09R3。
pub mod research;
