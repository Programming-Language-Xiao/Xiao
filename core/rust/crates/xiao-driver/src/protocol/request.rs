//! 请求配置、请求消息和协议层内部错误。

use std::fmt::{self, Display, Formatter};

use serde::{Deserialize, Serialize};
use xiao_codegen_llvm::{Endian, ObjectFormat, TargetDescription};
use xiao_runtime::arguments::{ArgumentsError, ArgumentsSnapshot};
use xiao_runtime::environment::{EnvironmentSnapshot, SnapshotError};
use xiao_vm::VmOptions;

/// 请求字段或 JSON 形状非法。
pub const REQUEST_ERROR_CODE: &str = "X11-PROTOCOL-002";
/// 协议版本或统一核心版本不兼容。
pub const VERSION_MISMATCH_CODE: &str = "X11-PROTOCOL-004";
/// 原生构建驱动器错误的协议包装编号。
pub const BUILD_ERROR_CODE: &str = "X11-PROTOCOL-007";
/// 核心处理请求时发生 panic。
pub const CORE_CRASH_CODE: &str = "X11-PROTOCOL-003";
/// 协议请求主动取消。
pub const CANCELLED_ERROR_CODE: &str = "X11-PROTOCOL-005";
/// X0-A 尚未支持的协议操作或配置。
pub const UNSUPPORTED_OPERATION_CODE: &str = "X11-PROTOCOL-006";

/// 目标条件；运行请求会把 `triple` 传给前端上下文，构建请求还会转换成 LLVM 目标。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct ProtocolTarget {
    /// LLVM target triple 或 `host`。
    pub triple: String,
    /// 目标指针宽度。
    pub pointer_width: u16,
    /// `little` 或 `big`。
    pub endian: String,
    /// `coff`、`elf` 或 `macho`。
    pub object_format: String,
}

impl ProtocolTarget {
    /// 返回当前宿主的规范化目标。
    #[must_use]
    pub fn host() -> Self {
        Self::from_target(TargetDescription::host())
    }

    /// 从 LLVM 目标描述建立协议目标。
    #[must_use]
    pub fn from_target(target: TargetDescription) -> Self {
        Self {
            triple: target.triple,
            pointer_width: target.pointer_width,
            endian: match target.endian {
                Endian::Little => "little".to_owned(),
                Endian::Big => "big".to_owned(),
            },
            object_format: match target.object_format {
                ObjectFormat::Coff => "coff".to_owned(),
                ObjectFormat::Elf => "elf".to_owned(),
                ObjectFormat::MachO => "macho".to_owned(),
            },
        }
    }

    /// 将协议目标校验并转换为 LLVM 目标描述。
    pub fn to_target(&self) -> Result<TargetDescription, ProtocolError> {
        let endian = match self.endian.as_str() {
            "little" => Endian::Little,
            "big" => Endian::Big,
            _ => {
                return Err(ProtocolError::request(
                    "target.endian",
                    "必须是 little 或 big",
                ));
            }
        };
        let object_format = match self.object_format.as_str() {
            "coff" => ObjectFormat::Coff,
            "elf" => ObjectFormat::Elf,
            "macho" => ObjectFormat::MachO,
            _ => {
                return Err(ProtocolError::request(
                    "target.object_format",
                    "必须是 coff、elf 或 macho",
                ));
            }
        };
        TargetDescription::new(
            self.triple.clone(),
            self.pointer_width,
            endian,
            object_format,
        )
        .map_err(|error| ProtocolError::request("target", error.to_string()))
    }
}

/// 优化与调试配置。优化级别在 X0-A 只接受 `0`，字段先进入稳定协议。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct OptimizationConfig {
    /// 优化级别，X0-A 仅支持零。
    pub level: u8,
    /// 是否请求调试元数据；诊断窗口留给 X0-D。
    pub debug: bool,
    /// 可选的诊断等级和输出配置；未提供时使用 Runtime 默认值。
    #[serde(default)]
    pub diagnostics: Option<DiagnosticConfig>,
}

/// `-debug` 诊断参数的窄协议镜像。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DiagnosticConfig {
    /// 终端等级。
    pub terminal_level: Option<String>,
    /// 文件等级。
    pub file_level: Option<String>,
    /// 日志目录。
    pub log_dir: Option<String>,
    /// 总日志文件。
    pub log_file: Option<String>,
    /// 堆栈详细程度。
    pub stacktrace: Option<String>,
    /// 模块/源码聚焦规则。
    #[serde(default)]
    pub focus: Vec<DiagnosticFocusConfig>,
}

/// 一个诊断聚焦规则。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct DiagnosticFocusConfig {
    /// 模块匹配项。
    pub module: Option<String>,
    /// 源码匹配项。
    pub source: Option<String>,
    /// 输出文件。
    pub output: String,
    /// 文件等级。
    pub level: Option<String>,
    /// 是否镜像到总日志。
    #[serde(default)]
    pub mirror: bool,
}

/// 源码与模块身份；协议传递真实 Xiao 源码，不接受手写 TAC。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SourceIdentity {
    /// 逻辑模块名。
    pub module: String,
    /// 可选的源文件路径。
    pub path: Option<String>,
    /// UTF-8 Xiao 源码文本。
    pub text: String,
}

/// 输入来自宿主的运行快照。调试输出只记录条目数。
#[derive(Clone, Deserialize, Eq, PartialEq, Serialize)]
pub struct RunArguments {
    /// 程序的调用名称。
    pub program_name: String,
    /// 由宿主拆分的有序参数。
    pub argv: Vec<String>,
}

impl fmt::Debug for RunArguments {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RunArguments")
            .field("argument_count", &self.argv.len())
            .finish_non_exhaustive()
    }
}

impl TryFrom<RunArguments> for ArgumentsSnapshot {
    type Error = ArgumentsError;

    fn try_from(value: RunArguments) -> Result<Self, Self::Error> {
        Self::new(value.program_name, value.argv)
    }
}

/// 输入方提供的有序环境名值对，JSON 形状为 `[[name, value]]`。
#[derive(Clone, Default, Deserialize, Eq, PartialEq, Serialize)]
#[serde(transparent)]
pub struct RunEnvironment(
    /// 显式提供的名值对，保留输入顺序及重复项以供接纳检查。
    pub Vec<(String, String)>,
);

impl fmt::Debug for RunEnvironment {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("RunEnvironment")
            .field("pair_count", &self.0.len())
            .finish_non_exhaustive()
    }
}

/// 区分省略字段与显式空数组，并在该字段出现时要求数组形状。
fn deserialize_environment<'de, D>(deserializer: D) -> Result<Option<RunEnvironment>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    RunEnvironment::deserialize(deserializer).map(Some)
}

/// VM 请求参数。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct RunOptions {
    /// 本次运行的可选参数快照。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arguments: Option<RunArguments>,
    /// 本次运行的显式环境快照；省略时由启动入口选择来源。
    #[serde(
        default,
        deserialize_with = "deserialize_environment",
        skip_serializing_if = "Option::is_none"
    )]
    pub environment: Option<RunEnvironment>,
    /// 本次运行允许的能力位；省略时使用旧请求的 `0x7F`。
    #[serde(
        default = "default_capabilities",
        skip_serializing_if = "is_default_capabilities"
    )]
    pub capabilities: u64,
    /// 最大调用深度。
    pub max_call_depth: usize,
    /// 事件接收器容量。
    pub event_capacity: usize,
    /// 可选的驱动器边界超时（毫秒）。
    pub timeout_ms: Option<u64>,
    /// 是否在 VM 热循环中启用取消检查点。
    #[serde(default = "default_checkpoints_enabled")]
    pub checkpoints_enabled: bool,
    /// 两次取消检查点之间执行的指令数。
    #[serde(default = "default_checkpoint_interval")]
    pub checkpoint_interval: usize,
}

/// 返回请求反序列化时检查点开关的默认值。
fn default_checkpoints_enabled() -> bool {
    true
}

/// 返回运行请求默认的冻结能力集合。
fn default_capabilities() -> u64 {
    xiao_intrinsics::DEFAULT_CAPABILITY_MASK
}

/// 旧请求默认值不增加序列化字段。
fn is_default_capabilities(value: &u64) -> bool {
    *value == default_capabilities()
}

/// 返回请求反序列化时采用的默认检查点间隔。
fn default_checkpoint_interval() -> usize {
    xiao_vm::DEFAULT_CHECKPOINT_INTERVAL
}

impl Default for RunOptions {
    /// 返回与生产 VM 一致的默认调用深度和事件容量。
    fn default() -> Self {
        Self {
            arguments: None,
            environment: None,
            max_call_depth: VmOptions::default().max_call_depth,
            capabilities: default_capabilities(),
            event_capacity: xiao_vm::DEFAULT_EVENT_CAPACITY,
            timeout_ms: None,
            checkpoints_enabled: true,
            checkpoint_interval: xiao_vm::DEFAULT_CHECKPOINT_INTERVAL,
        }
    }
}

impl RunOptions {
    /// 接纳显式快照，或为嵌入和原生注入入口生成独立的空视图。
    pub fn environment_snapshot(&self) -> Result<EnvironmentSnapshot, ProtocolError> {
        xiao_intrinsics::validate_capability_mask(self.capabilities)
            .map_err(|error| ProtocolError::request("options.capabilities", error.to_string()))?;
        let Some(environment) = &self.environment else {
            return Ok(EnvironmentSnapshot::default());
        };
        EnvironmentSnapshot::from_pairs(&environment.0).map_err(ProtocolError::environment)
    }
}

/// LLVM 工具链描述；工具路径由调用方注入，核心不会自行搜索 PATH。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ToolchainSpec {
    /// 23B 显式 opt 覆盖；不读取核心环境。
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub obfuscation_opt: Option<String>,
    /// clang 可执行文件路径。
    pub clang: String,
    /// 可选 llvm-as 路径。
    pub llvm_as: Option<String>,
    /// 可选 llc 路径。
    pub llc: Option<String>,
    /// 可选 Runtime 静态库路径。
    pub runtime_library: Option<String>,
    /// 链接所需的原生库参数。
    pub native_static_libraries: Vec<String>,
    /// Rust 编译器路径；动态 Runtime 构建时用于查询 native-static-libs。
    #[serde(default)]
    pub rustc: Option<String>,
    /// 调试原生产物启动 shim 使用的诊断进程路径。
    #[serde(default)]
    pub diagnostics_path: Option<String>,
    /// 已探测的工具版本文本。
    pub versions: ToolchainVersionsSpec,
}

/// 工具链版本文本，不参与核心协议兼容判断。
#[derive(Clone, Debug, Default, Deserialize, Eq, PartialEq, Serialize)]
pub struct ToolchainVersionsSpec {
    /// clang 版本首行。
    pub clang: String,
    /// llvm-as 版本首行。
    pub llvm_as: Option<String>,
    /// llc 版本首行。
    pub llc: Option<String>,
    /// rustc 版本首行。
    #[serde(default)]
    pub rustc: Option<String>,
}

/// Preserve explicit null so the core rejects it rather than silently disabling obfuscation.
fn deserialize_obfuscation<'de, D: serde::Deserializer<'de>>(
    d: D,
) -> Result<Option<serde_json::Value>, D::Error> {
    serde_json::Value::deserialize(d).map(Some)
}

/// Rust/TypeScript 共享的请求消息。
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case", deny_unknown_fields)]
#[allow(clippy::large_enum_variant)]
pub enum ProtocolRequest {
    /// 通过统一前端构建完整验证的归档；无需 LLVM 工具链。
    BuildArchive {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 核心版本。
        core_version: u32,
        /// 有效语言。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// `.xiao` 或 `config.xiao` 输入。
        path: String,
        /// 缺省为输入同目录 `<stem>.xar`。
        output: Option<String>,
        /// 已归一化优化/调试参数。
        optimization: OptimizationConfig,
    },
    /// 首条消息必须用于版本协商。
    Hello {
        /// 客户端请求编号。
        request_id: String,
        /// 客户端支持的协议版本。
        protocol_version: u16,
        /// 客户端要求的统一核心版本。
        core_version: u32,
    },
    /// 使用真实源码调用 `FrontendVmDriver`。
    Run {
        /// 请求编号，用于取消和响应关联。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 语言版本上下文。
        language_version: String,
        /// Runtime 版本提示。
        runtime_version: String,
        /// 生效语言；旧客户端省略时保持现有默认文本。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// 目标条件。
        target: ProtocolTarget,
        /// 优化/调试配置。
        optimization: OptimizationConfig,
        /// 源码与模块身份。
        source: SourceIdentity,
        /// VM 参数。
        options: RunOptions,
    },
    /// 打开唯一 `.xar` 归档、完成全部校验后运行索引入口。
    RunArchive {
        /// 请求编号，用于取消和响应关联。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 生效语言；旧客户端省略时使用默认语言。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// `.xar` 文件路径；由核心直接读取并验证。
        path: String,
        /// VM 参数。
        options: RunOptions,
        /// `[debug]` 诊断输出配置；不单独激活窗口。
        #[serde(default)]
        diagnostics: Option<DiagnosticConfig>,
        /// 是否显式请求诊断会话；归档索引的激活位不会被该字段关闭。
        #[serde(default)]
        debug: bool,
    },
    /// 打开唯一 `.xiaoc` 文件，完成格式与指令验证后运行入口。
    RunXiaoc {
        /// 请求编号，用于取消和响应关联。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 生效语言；旧客户端省略时使用默认语言。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// `.xiaoc` 文件路径；由核心直接读取并验证。
        path: String,
        /// VM 参数。
        options: RunOptions,
        /// `[debug]` 诊断输出配置；不单独激活窗口。
        #[serde(default)]
        diagnostics: Option<DiagnosticConfig>,
        /// 是否显式请求诊断会话。
        #[serde(default)]
        debug: bool,
    },
    /// 只验证一份 `.xiaoc` 或 `.xar`，不创建 VM、不执行用户代码。
    Verify {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 待验证的文件路径。
        path: String,
        /// 是否返回更详细的成员/索引摘要。
        #[serde(default)]
        detail: bool,
    },
    /// 通过 16B 两阶段 API 查询或维护缓存。
    Cache {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// `list`、`verify`、`rebuild` 或 `clean`。
        action: String,
        /// `clean` 是否执行已经生成的计划。
        #[serde(default)]
        apply: bool,
        /// 项目目录或 `xiao.lock.json` 路径；缺省表示没有项目来源。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        project_path: Option<String>,
        /// `.xar` 归档路径列表；引用由驱动层先解出索引。
        #[serde(default)]
        archive_paths: Vec<String>,
        /// 显式 SHA-256 摘要列表；摘要跨所有对象命名空间保守保护。
        #[serde(default)]
        references: Vec<String>,
    },
    /// 使用真实源码顺序执行项目测试用例。
    Test {
        /// 请求编号，用于取消和响应关联。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 语言版本上下文。
        language_version: String,
        /// Runtime 版本提示。
        runtime_version: String,
        /// 生效语言；旧客户端省略时保持现有默认文本。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// 目标条件。
        target: ProtocolTarget,
        /// 优化/调试配置。
        optimization: OptimizationConfig,
        /// 已按项目相对路径排序的测试源码。
        cases: Vec<SourceIdentity>,
        /// 每个测试用例复用的 VM 参数。
        options: RunOptions,
    },
    /// 使用真实源码调用 `FrontendNativeDriver`。
    Build {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 语言版本上下文。
        language_version: String,
        /// Runtime 版本提示。
        runtime_version: String,
        /// 生效语言；旧客户端省略时保持现有默认文本。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// 目标条件。
        target: ProtocolTarget,
        /// 优化/调试配置。
        optimization: OptimizationConfig,
        /// 可选混淆对象；在核心边界无损校验。
        #[serde(
            default,
            deserialize_with = "deserialize_obfuscation",
            skip_serializing_if = "Option::is_none"
        )]
        obfuscation: Option<serde_json::Value>,
        /// 原生产物启动时允许的能力位；旧请求省略时使用 `0x7F`。
        #[serde(
            default = "default_capabilities",
            skip_serializing_if = "is_default_capabilities"
        )]
        capabilities: u64,
        /// 源码与模块身份。
        source: SourceIdentity,
        /// 产物输出路径。
        output: String,
        /// 可选 LLVM 文本输出路径。
        llvm_ir_output: Option<String>,
        /// 外部工具链描述。
        toolchain: ToolchainSpec,
        /// 可选的原始 config.xiao；由 Rust 配置解析器验证并固化。
        #[serde(default)]
        config_text: Option<String>,
    },
    /// 基于已规范化配置和工具链描述生成环境指纹元数据。
    Environment {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 项目根目录；只作为环境布局来源，不进入指纹。
        project_root: String,
        /// 可选逻辑环境名称；省略时使用 `venv`。
        logical_name: Option<String>,
        /// 可选项目配置源码；仅解析为静态配置树。
        config_text: Option<String>,
        /// 生效语言；旧客户端省略时保持现有默认文本。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// 目标平台描述。
        target: ProtocolTarget,
        /// 工具链路径与版本描述。
        toolchain: ToolchainSpec,
    },
    /// 枚举当前 REPL 环境的包根；可选地只读查询一个模块的接口。
    ReplPackages {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 生效语言；旧客户端省略时保持现有默认文本。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// 已激活环境的绝对路径；省略时只查看全局环境。
        #[serde(default)]
        active_environment: Option<String>,
        /// 可选的 `包根.模块路径`；省略时不读取任何包源码。
        #[serde(default)]
        module_path: Option<String>,
    },
    /// 本地包操作；目标环境由 Rust 唯一选择。
    Package {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 核心版本。
        core_version: u32,
        /// 生效语言；旧客户端省略时保持现有默认文本。
        #[serde(default, skip_serializing_if = "Option::is_none")]
        locale: Option<String>,
        /// sync 或 install。
        operation: String,
        /// 项目根绝对路径。
        project_root: String,
        /// 已激活环境的绝对路径。
        active_environment: Option<String>,
        /// 静态配置原文。
        config_text: String,
        /// 是否保留多余映射。
        keep_extra: bool,
        /// 锁文件必须为最新。
        locked: bool,
        /// 只读现有锁文件。
        frozen: bool,
        /// add/remove 的包名，其余操作不得设置。
        #[serde(default)]
        package_name: Option<String>,
        /// add 的本地相对路径。
        #[serde(default)]
        package_path: Option<String>,
        /// add 的可选版本约束。
        #[serde(default)]
        package_version: Option<String>,
        /// 是否编辑开发依赖表。
        #[serde(default)]
        development: bool,
        /// 平台目标。
        target: ProtocolTarget,
        /// 已发现的工具链。
        toolchain: ToolchainSpec,
    },
    /// 请求取消另一个正在执行的请求。
    Cancel {
        /// 取消消息自身的编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
        /// 要取消的运行/构建请求编号。
        target_request_id: String,
    },
    /// 请求核心优雅结束。
    Shutdown {
        /// 请求编号。
        request_id: String,
        /// 协议版本。
        protocol_version: u16,
        /// 统一核心版本。
        core_version: u32,
    },
}

/// 协议层验证错误。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ProtocolError {
    code: &'static str,
    field: Option<String>,
    message: String,
}

impl ProtocolError {
    /// 报告环境快照接纳失败，省略原始环境内容。
    pub(super) fn environment(error: SnapshotError) -> Self {
        Self {
            code: error.code(),
            field: Some("options.environment".to_owned()),
            message: error.to_string(),
        }
    }

    /// 报告快照接纳失败，省略实际参数文本。
    pub(super) fn arguments(error: ArgumentsError) -> Self {
        Self {
            code: error.code(),
            field: Some("options.arguments".to_owned()),
            message: error.to_string(),
        }
    }

    /// 创建请求字段错误。
    pub(super) fn request(field: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            code: REQUEST_ERROR_CODE,
            field: Some(field.into()),
            message: message.into(),
        }
    }

    /// 创建版本不兼容错误。
    pub(super) fn version(message: impl Into<String>) -> Self {
        Self {
            code: VERSION_MISMATCH_CODE,
            field: None,
            message: message.into(),
        }
    }

    /// 创建构建阶段错误。
    pub(super) fn build(message: impl Into<String>) -> Self {
        Self {
            code: BUILD_ERROR_CODE,
            field: None,
            message: message.into(),
        }
    }

    /// 返回稳定错误码。
    #[must_use]
    pub const fn code(&self) -> &'static str {
        self.code
    }

    /// 返回出错字段。
    #[must_use]
    pub fn field(&self) -> Option<&str> {
        self.field.as_deref()
    }

    /// 返回开发者原因。
    #[must_use]
    pub fn message(&self) -> &str {
        &self.message
    }
}

impl Display for ProtocolError {
    /// 将协议错误渲染为日志摘要。
    fn fmt(&self, formatter: &mut Formatter<'_>) -> fmt::Result {
        if let Some(field) = &self.field {
            write!(formatter, "{}: {} ({})", self.code, field, self.message)
        } else {
            write!(formatter, "{}: {}", self.code, self.message)
        }
    }
}

impl std::error::Error for ProtocolError {}
