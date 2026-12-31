//! Xiao N0-A LLVM 原生后端。
//!
//! 后端只消费已经由 `xiao-driver` 生成并验证的 [`xiao_ir::IrProgram`]，把 N0-A 支持的
//! 静态标量和控制流写成 LLVM IR 文本。LLVM 开发库不是 Rust 编译期依赖；验证、目标文件
//! 生成和链接都通过调用方显式注入的外部工具链完成。

/// 固定位置/命名实参的共享绑定计划。
mod arguments;
/// 链接后原生产物的对象格式、符号和 Runtime 组成检查。
mod artifact;
/// 15B 固定条件性能基线与噪声阈值。
mod baseline;
/// 原生产物构建请求和运行观察适配。
mod build;
/// cmath 的冻结形参绑定；静态与动态路径共同消费。
mod cmath;
/// 动态值、容器、表和正常释放计划的 Runtime ABI 降低。
mod dynamic;
/// 后端结构化错误定义。
mod error;
/// 类型化 IR 到 LLVM 文本的降低实现。
mod ir;
/// 同源 IR 的原生并发调用计划与 fail-closed 校验。
mod native_concurrency;
/// 22E 自描述原生元数据与不执行入口的校验器。
mod native_metadata;
/// 原生并发产物的正式元数据 codec、读取和验收接口。
pub use native_metadata::{
    NATIVE_METADATA_VERSION, NativeMetadata, NativeMetadataError, NativeRuntimeSupport,
    read_native_metadata, read_native_metadata_bytes, validate_native_metadata_file,
};
/// 15A LLVM Pass 映射、开关和 Runtime 裁剪报告。
mod optimization;
/// 15B 可复现构建比较与差异白名单。
mod reproducible;
/// 规范化目标描述和固定宽度约束。
mod target;
/// LLVM 文本转义和构建指纹的共用纯函数。
mod text;
/// 外部 LLVM 工具链调用和指纹。
mod toolchain;

/// 产物层符号、依赖和 Runtime 组成验证接口。
pub use artifact::{
    ArtifactAcceptanceMode, ArtifactInspection, ArtifactModeReport, ArtifactRuntimeComposition,
    ArtifactVerification, CoffLinkIdentity, SymbolTableComparison, SymbolTableReport,
    SymbolTableStatus, compare_symbol_table_reports, inspect_artifact, inspect_symbol_table,
    verify_artifact, verify_artifact_mode,
};
/// 性能基线模型。
pub use baseline::{
    BaselineCondition, BaselineError, PerformanceBaseline, PerformanceSample, PerformanceSpread,
    measure_baseline,
};
/// 构建请求、原生产物和运行观察接口。
pub use build::{BuildRequest, NativeArtifact, NativeBuild, NativeRun, NativeRunResult};
/// 后端失败类型和统一结果别名。
pub use error::{CodegenError, Result};
/// LLVM 文本降低选项、入口观察策略和降低入口。
pub use ir::{
    BASELINE_OPTIMIZATION_LEVEL, CodegenOptions, EntryObservation, LlvmModule, NativeInlineFrame,
    NativeSourceMapEntry, NativeStartup, validate_program,
};
/// LLVM 并发 lowering 消费的同源 IR 计划。
pub use native_concurrency::{
    NATIVE_CONCURRENCY_OPERATIONS, NativeConcurrencyCall, NativeConcurrencyPlan,
    native_concurrency_plan,
};
/// LLVM Pass 计划和可证明 Runtime 裁剪报告。
pub use optimization::{
    LlvmOptimizationPlan, LlvmOptimizationReport, LlvmPassKind, LlvmPassSwitches,
};
/// 可复现构建比较模型。
pub use reproducible::{
    ArtifactReproducibilityReport, ReproducibilityReport, ReproducibleDifference,
    ReproducibleDifferenceKind, compare_artifact_bytes, compare_reproducible_builds,
    normalize_llvm_text,
};
/// 目标字节序、对象格式和规范化目标描述。
pub use target::{Endian, ObjectFormat, TargetDescription};
/// 计算跨模块复用的稳定 FNV-1a 文本哈希。
pub use text::stable_hash;
/// 外部 LLVM 工具链描述、版本和构建指纹。
pub use toolchain::{
    Toolchain, ToolchainFingerprint, ToolchainVersions, parse_native_static_libraries,
    query_native_static_libraries,
};
/// 共享优化器的稳定报告类型。
pub use xiao_optimizer::OptimizationReport;

/// 后端接口版本；参与原生产物指纹。
///
/// 版本 4 接通 ABI 1.8 表生命周期与返回帧；版本 3 只生成回调并保留构造拒绝。
/// 保留版本 2 的 COFF `sret`/间接参数约定。
/// 版本 11 分离入口 checkpoint 重置；版本 12 增加 native 栈帧和边界复制源槽释放。
/// 版本 13 对齐边界复制源/stack tuple 清理，并把固定 ABI scratch 分配移到函数入口。
/// 版本 14 接入公开并发元数据与最小位集，收紧动态数量分配的移动规则。
/// 版本 15 接入 intrinsic 32 的只读错误字节视图与 ABI 1.18。
/// 版本 16 统一 std 别名与规范模块的初始化身份及原生函数绑定。
/// 版本 17 接通固定参数命名调用，保持源码求值顺序并隔离新绑定指纹。
/// 版本 21 接通 B4-3 cmath C ABI 调用及 Float ** 共享pow；Runtime ABI仍为1.18。
/// 版本 22 使静态 Float/Sfloat 相等与不等在数值提升后按位比较，保留异号零语义。
/// 版本 23 接通 ABI 1.20 的 time。版本 24 接通 args 原生快照和 CLI 数组入口检查。
/// 版本 25 接通 fs，并为其 Windows 产物验证完整 COFF 组件。
/// 版本 26 让原生并发调用的取消和求值错误归还已经拥有的实参。
/// 版本 27 接通 env 借读原语与授权后的原生快照入口。
/// 版本 28 接通日志借读原语与共享原生运行入口。
/// 版本 30 接通 ABI 1.22 的数值句柄、借读原语与安全点。
/// 版本 31 接通 ABI 1.23 的正则程序句柄与正则、压缩、格式化借读入口。
/// 当前版本进入工具链/产物指纹。
/// 版本 32 接通 ABI 1.24 的密码入口及三种 TAC 句柄类型。
/// 版本 33 登记 ABI 1.25、HTTP intrinsic 与 TAC 类型。
/// 版本 34 登记 ABI 1.26、四个数据库组件及其 TAC 类型，并纳入 WebSocket v1。
/// 版本 35 登记 stdlib.archive 的六个借读入口和原生组件，沿用 ABI 1.26。
pub const CODEGEN_VERSION: u32 = xiao_intrinsics::ARCHIVE_GENERATOR_VERSION;

/// 绑定归档载体的 Runtime 静态依赖及 Unicode 16 路径数据。
pub fn archive_dependency_fingerprint() -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    hash.update(runtime_dependency_fingerprint("archive", &[]));
    hash.update(include_bytes!(
        "../../xiao-runtime/src/archive/unicode16.bin"
    ));
    format!("archive-dependencies:sha256={:x}", hash.finalize())
}

/// 归档载荷必须携带可核对的依赖身份，历史载荷保持原有规则。
pub fn archive_dependencies_match(required: bool, dependencies: &[String]) -> bool {
    /// 此前缀只表示归档组件的锁定依赖与数据身份。
    const PREFIX: &str = "archive-dependencies:";
    dependencies.iter().any(|entry| entry.starts_with(PREFIX)) == required
        && dependency_fingerprint_matches(dependencies, PREFIX, archive_dependency_fingerprint)
}

/// 便携载体共用的密码依赖身份，锁文件的包摘要覆盖随构建固定的根数据。
#[must_use]
pub fn crypto_dependency_fingerprint() -> String {
    runtime_dependency_fingerprint("crypto", &[])
}

/// 绑定 HTTP 载体的冻结声明和 Runtime 静态依赖。
#[must_use]
pub fn http_dependency_fingerprint() -> String {
    runtime_dependency_fingerprint(
        "http",
        &[include_str!("../../xiao-runtime-http/Cargo.toml")],
    )
}

/// Check whether this build includes native support for the named database component.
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

/// Bind a database component to the reviewed dependencies and shared contract.
#[must_use]
pub fn database_dependency_fingerprint(component: xiao_intrinsics::DatabaseComponent) -> String {
    let manifest = match component.name {
        "sqlite" => include_str!("../../xiao-runtime-sqlite/Cargo.toml"),
        "postgres" => include_str!("../../xiao-runtime-postgres/Cargo.toml"),
        "mysql" => include_str!("../../xiao-runtime-mysql/Cargo.toml"),
        "redis" => include_str!("../../xiao-runtime-redis/Cargo.toml"),
        _ => unreachable!("unknown database component"),
    };
    runtime_dependency_fingerprint(
        component.name,
        &[include_str!("../../xiao-runtime-db/Cargo.toml"), manifest],
    )
}

/// Reject missing, disabled, duplicated or mismatched database dependencies.
#[must_use]
pub fn database_dependencies_match(
    component: xiao_intrinsics::DatabaseComponent,
    dependencies: &[String],
) -> bool {
    if !component.has_fingerprint(dependencies) {
        return !component.has_module_fingerprint(dependencies);
    }
    database_component_enabled(component.name)
        && dependency_fingerprint_matches(dependencies, component.fingerprint_prefix, || {
            database_dependency_fingerprint(component)
        })
}

/// 绑定共同的锁定依赖和组件自己的清单。
fn runtime_dependency_fingerprint(component: &str, manifests: &[&str]) -> String {
    use sha2::{Digest, Sha256};
    let mut hash = Sha256::new();
    for input in [
        xiao_intrinsics::DECLARATION_SOURCE,
        include_str!("../../../Cargo.lock"),
        include_str!("../../xiao-runtime/Cargo.toml"),
    ]
    .into_iter()
    .chain(manifests.iter().copied())
    {
        let normalized = input.replace("\r\n", "\n");
        hash.update((normalized.len() as u64).to_le_bytes());
        hash.update(normalized.as_bytes());
    }
    format!("{component}-dependencies:sha256={:x}", hash.finalize())
}

/// 兼容无此指纹的历史载体，对携带指纹的对象核对密码依赖身份。
#[must_use]
pub fn crypto_dependencies_match(dependencies: &[String]) -> bool {
    dependency_fingerprint_matches(
        dependencies,
        "crypto-dependencies:",
        crypto_dependency_fingerprint,
    )
}

/// 对带有 HTTP 依赖指纹的载体核对当前静态依赖身份。
#[must_use]
pub fn http_dependencies_match(dependencies: &[String]) -> bool {
    dependency_fingerprint_matches(
        dependencies,
        "http-dependencies:",
        http_dependency_fingerprint,
    )
}

/// 无该组件身份的历史载体继续按原规则读取。
fn dependency_fingerprint_matches(
    dependencies: &[String],
    prefix: &str,
    fingerprint: impl FnOnce() -> String,
) -> bool {
    let mut digests = dependencies
        .iter()
        .filter(|entry| entry.starts_with(prefix));
    digests
        .next()
        .is_none_or(|digest| digest == &fingerprint() && digests.next().is_none())
}

/// 两种降低器用同一个启动适配器安装原生运行上下文。
const NATIVE_ENV_ENTRY_DECLARATION: &str =
    "declare i32 @xiao_runtime_env_run_native(ptr, i64, i32)";

fn native_env_main(capabilities: u64, capture_arguments: bool) -> String {
    let capture_arguments = u32::from(capture_arguments);
    format!(
        "\ndefine i32 @main() {{\nentry:\n  %status = call i32 @xiao_runtime_env_run_native(ptr @xiao_application_main, i64 {capabilities}, i32 {capture_arguments})\n  ret i32 %status\n}}\n"
    )
}

/// B3 宿主库原生产物需要版本元数据及 Windows COFF 完整性证据。
fn requires_b3_native_evidence(module: &LlvmModule) -> bool {
    module.runtime_components.iter().any(|component| {
        matches!(
            component.as_str(),
            "time" | "args" | "fs" | "env" | "log" | "crypto" | "http" | "archive"
        ) || database_component(component).is_some()
    })
}

/// 检查入口及其导入模块是否引用官方 HTTP 模块。
#[must_use]
pub fn program_imports_http(program: &xiao_ir::IrProgram) -> bool {
    let modules = dynamic::reachable_modules(program);
    modules.contains("stdlib.http") || modules.contains("stdlib.websocket")
}

/// Whether the entry or its imports reference a fingerprinted Runtime component.
#[must_use]
pub fn program_imports_runtime_component(program: &xiao_ir::IrProgram) -> bool {
    let modules = dynamic::reachable_modules(program);
    (modules.contains("stdlib.http")
        || modules.contains("stdlib.websocket")
        || modules.contains("stdlib.archive"))
        || xiao_intrinsics::DATABASE_COMPONENTS
            .iter()
            .any(|component| modules.contains(component.module))
        || program.modules.iter().any(|module| {
            (modules.contains("stdlib") && module.name == "stdlib.archive")
                || ((modules.contains("stdlib") || modules.contains("stdlib.db"))
                    && module.name.starts_with("stdlib.db."))
        })
}

fn database_component(name: &str) -> Option<xiao_intrinsics::DatabaseComponent> {
    xiao_intrinsics::DATABASE_COMPONENTS
        .iter()
        .copied()
        .find(|component| component.name == name)
}

/// 将同一份类型化 IR 降低为静态标量或 Runtime ABI LLVM 模块。
pub fn lower_program(program: &xiao_ir::IrProgram, options: &CodegenOptions) -> Result<LlvmModule> {
    // 并发入口必须先从同一份类型化 IR 建立唯一计划。这样即使后端尚未支持某个
    // 新入口，也会在 lowering 前以结构化错误停止，而不会退化成普通函数调用。
    let concurrency_plan = NativeConcurrencyPlan::from_program(program)?;
    for call in concurrency_plan.calls() {
        concurrency_plan.require_known_operation(call)?;
    }
    let required_features = xiao_ir::required_concurrency_features(program)
        .map_err(|message| CodegenError::InvalidIr { message })?;
    let requires_metadata = !concurrency_plan.is_empty() || required_features != 0;
    if requires_metadata && options.target.pointer_width != 64 {
        return Err(CodegenError::NativeMetadata {
            code: "X20-TARGET-001".to_owned(),
            message: "并发原生目标必须为 64 位".to_owned(),
        });
    }
    xiao_intrinsics::validate_capability_mask(options.capabilities).map_err(|error| {
        CodegenError::InvalidIr {
            message: format!("能力上下文无效：{error}"),
        }
    })?;
    let level = xiao_optimizer::OptimizationLevel::try_from(options.optimization_level).map_err(
        |error| CodegenError::Unsupported {
            feature: error.to_string(),
            span: None,
        },
    )?;
    let mut config =
        xiao_optimizer::OptimizationConfig::baseline(options.target.fingerprint_fields())
            .with_level(level);
    config.debug_info = options.debug_startup.is_some();
    config.diagnostic_events = options.debug_startup.is_some();
    let native_config = config.clone();
    let pipeline = xiao_optimizer::OptimizationPipeline::new(config).map_err(|error| {
        CodegenError::InvalidIr {
            message: error.to_string(),
        }
    })?;
    let optimized = pipeline
        .run(program)
        .map_err(|error| CodegenError::InvalidIr {
            message: error.to_string(),
        })?;
    let mut module = if dynamic::program_uses_runtime(&optimized.program) {
        dynamic::lower_program_with_concurrency(
            &optimized.program,
            options,
            &NativeConcurrencyPlan::from_program(&optimized.program)?,
        )?
    } else {
        ir::lower_static_program(&optimized.program, options)?
    };
    if !program.hooks.is_empty()
        || !program.hook_reads.is_empty()
        || program
            .modules
            .iter()
            .any(|module| !module.hooks.is_empty())
    {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        hash.update(module.codegen_fingerprint.as_bytes());
        hash.update(module.text.as_bytes());
        module.codegen_fingerprint =
            format!("xiao-codegen-{CODEGEN_VERSION}-{:x}", hash.finalize());
    }
    module.optimization_report = optimized.report;
    let plan = LlvmOptimizationPlan::from_config(&native_config, &options.target, "unknown")
        .map_err(|message| CodegenError::InvalidIr { message })?;
    module.native_optimization_report =
        LlvmOptimizationReport::from_plan(plan, &module.runtime_components);
    if requires_metadata || requires_b3_native_evidence(&module) {
        let mut metadata =
            NativeMetadata::for_program(program, &options.target).map_err(|error| {
                CodegenError::NativeMetadata {
                    code: error.code.to_owned(),
                    message: error.message,
                }
            })?;
        let http = module
            .runtime_components
            .iter()
            .any(|component| component == "http");
        let database = module
            .runtime_components
            .iter()
            .filter_map(|name| database_component(name))
            .collect::<Vec<_>>();
        for component in &database {
            if !database_component_enabled(component.name) {
                return Err(CodegenError::NativeMetadata {
                    code: "DB_UNSUPPORTED".to_owned(),
                    message: format!("当前构建未启用 {} 组件", component.name),
                });
            }
        }
        let crypto = module
            .runtime_components
            .iter()
            .any(|component| component == "crypto");
        let archive = module
            .runtime_components
            .iter()
            .any(|component| component == "archive");
        if archive || !database.is_empty() || http || crypto {
            if !matches!(
                options.target.triple.as_str(),
                "x86_64-pc-windows-msvc" | "x86_64-unknown-linux-gnu" | "aarch64-apple-darwin"
            ) {
                return Err(CodegenError::NativeMetadata {
                    code: if archive {
                        "ARCHIVE_UNSUPPORTED"
                    } else if database.iter().any(|component| component.name == "mysql") {
                        "MYSQL_UNSUPPORTED_PLATFORM"
                    } else if !database.is_empty() {
                        "DB_UNSUPPORTED_PLATFORM"
                    } else if http {
                        "HTTP_UNSUPPORTED_PLATFORM"
                    } else {
                        "CRYPTO_UNSUPPORTED_PLATFORM"
                    }
                    .to_owned(),
                    message: if archive {
                        "当前目标不支持归档静态组件"
                    } else if !database.is_empty() {
                        "当前目标不支持所需的数据库组件"
                    } else if http {
                        "当前目标不支持 HTTP 标准库"
                    } else {
                        "当前目标不支持密码标准库"
                    }
                    .to_owned(),
                });
            }
            metadata.required_capabilities = artifact::required_native_capabilities(&module.text);
            use sha2::{Digest, Sha256};
            let mut hash = Sha256::new();
            hash.update(module.codegen_fingerprint.as_bytes());
            for component in database {
                hash.update(database_dependency_fingerprint(component).as_bytes());
            }
            if archive {
                hash.update(archive_dependency_fingerprint().as_bytes());
            }
            if http {
                hash.update(http_dependency_fingerprint().as_bytes());
            } else if module
                .runtime_components
                .iter()
                .any(|component| component == "crypto")
            {
                hash.update(crypto_dependency_fingerprint().as_bytes());
            }
            hash.update(module.text.as_bytes());
            for component in &module.runtime_components {
                hash.update(component.as_bytes());
                hash.update([0]);
            }
            module.codegen_fingerprint =
                format!("xiao-codegen-{CODEGEN_VERSION}-{:x}", hash.finalize());
        }
        metadata
            .validate_capabilities(options.capabilities)
            .map_err(|error| CodegenError::NativeMetadata {
                code: error.code.to_owned(),
                message: error.message,
            })?;
        module.text.push_str(
            &native_metadata::emit(&metadata, options.target.object_format).map_err(|error| {
                CodegenError::NativeMetadata {
                    code: error.code.to_owned(),
                    message: error.message,
                }
            })?,
        );
    }
    if !program.hooks.is_empty()
        || program
            .modules
            .iter()
            .any(|module| !module.hooks.is_empty())
    {
        const WEAK: &str = "ptr @xiao_runtime_value_release_weak";
        let used = "@llvm.used = appending global [1 x ptr] [ptr @xiao_native_metadata], section \"llvm.metadata\"";
        if module.text.contains(used) {
            module.text = module.text.replace(used, "@llvm.used = appending global [2 x ptr] [ptr @xiao_native_metadata, ptr @xiao_runtime_value_release_weak], section \"llvm.metadata\"");
        } else {
            module.text.push_str(&format!(
                "\n@llvm.used = appending global [1 x ptr] [{WEAK}], section \"llvm.metadata\"\n"
            ));
        }
    }
    if !program.import_fingerprints.is_empty() {
        use sha2::{Digest, Sha256};
        let mut hash = Sha256::new();
        hash.update(module.codegen_fingerprint.as_bytes());
        for identity in &program.import_fingerprints {
            hash.update(identity.as_bytes());
            hash.update([0]);
        }
        module.codegen_fingerprint =
            format!("xiao-codegen-{CODEGEN_VERSION}-{:x}", hash.finalize());
    }
    Ok(module)
}

/// Native function label atomic lowering.
mod hooks;
