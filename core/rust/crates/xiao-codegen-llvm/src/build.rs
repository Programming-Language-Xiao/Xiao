//! LLVM 文本验证、编译、链接和运行的内部构建驱动器。

use std::borrow::Cow;
use std::fs::{self, OpenOptions};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitStatus, Stdio};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{Duration, Instant};

use xiao_ir::IrProgram;
use xiao_runtime_abi::native_control::{
    CANCEL_ENV, CONTROL_PREFIX, DEADLINE_ENV, INTERRUPTED_EXIT, Interruption, monotonic_ns,
};
use xiao_runtime_abi::{NATIVE_ENVIRONMENT_NONCE_ENV, NATIVE_ENVIRONMENT_STDIN_PREFIX};

use crate::CODEGEN_VERSION;
use crate::artifact::{ArtifactRuntimeComposition, verify_artifact_with_link_evidence};
use crate::error::{CodegenError, Result};
use crate::ir::{CodegenOptions, LlvmModule};
use crate::lower_program;
use crate::target::TargetDescription;
use crate::toolchain::{Toolchain, ToolchainFingerprint};

/// 一次原生构建请求。
#[derive(Clone, Debug)]
pub struct BuildRequest {
    /// 已通过前端验证的类型化 IR。
    pub program: IrProgram,
    /// 代码生成选项。
    pub options: CodegenOptions,
    /// 外部 LLVM 工具链。
    pub toolchain: Toolchain,
    /// 原生可执行文件输出路径。
    pub output: PathBuf,
    /// 是否把生成的 LLVM 文本同时落盘。
    pub llvm_ir_output: Option<PathBuf>,
}

impl BuildRequest {
    /// 创建一个只指定 IR、目标、工具链和输出路径的请求。
    #[must_use]
    pub fn new(
        program: IrProgram,
        target: TargetDescription,
        toolchain: Toolchain,
        output: impl Into<PathBuf>,
    ) -> Self {
        Self {
            program,
            options: CodegenOptions::for_target(target),
            toolchain,
            output: output.into(),
            llvm_ir_output: None,
        }
    }

    /// 设置代码生成选项。
    #[must_use]
    pub fn with_options(mut self, options: CodegenOptions) -> Self {
        self.options = options;
        self
    }

    /// 设置 LLVM 文本输出路径。
    #[must_use]
    pub fn with_llvm_ir_output(mut self, path: impl Into<PathBuf>) -> Self {
        self.llvm_ir_output = Some(path.into());
        self
    }
}

/// 已完成的原生构建产物。
#[derive(Clone, Debug)]
pub struct NativeArtifact {
    /// Independent build identity captured before atomic publication; no Runtime ABI fields.
    pub obfuscation_identity: Option<serde_json::Value>,
    /// Whether this obfuscated build reused a fully verified immutable executable.
    pub obfuscation_cache_hit: bool,
    /// 链接后从专用节读取并校验的原生并发要求；旧的非并发产物为 None。
    pub native_metadata: Option<crate::NativeMetadata>,
    /// 生成的 LLVM 模块。
    pub module: LlvmModule,
    /// 可执行文件路径。
    pub executable: PathBuf,
    /// LLVM 工具链与目标组成的指纹。
    pub toolchain_fingerprint: ToolchainFingerprint,
    /// 链接后产物的 Runtime 组成、依赖和调试符号证据。
    pub artifact_runtime: ArtifactRuntimeComposition,
    /// 产物使用的优化级别；N0-D 基线固定为 `0`。
    pub optimization_level: u8,
    /// LLVM Pass 映射与 Runtime 裁剪的可解释报告。
    pub native_optimization_report: crate::optimization::LlvmOptimizationReport,
}

/// 原生构建驱动器；它不解析命令行，也不发现工具链。
#[derive(Clone, Copy, Debug, Default)]
pub struct NativeBuild;

impl NativeBuild {
    /// 创建一个无状态构建驱动器。
    #[must_use]
    pub const fn new() -> Self {
        Self
    }

    /// 只生成 LLVM 文本并验证输入，不调用外部工具链。
    pub fn lower(&self, program: &IrProgram, options: &CodegenOptions) -> Result<LlvmModule> {
        lower_program(program, options)
    }

    /// 执行 LLVM 文本验证、编译和链接。
    pub fn build(&self, request: &BuildRequest) -> Result<NativeArtifact> {
        let module = lower_program(&request.program, &request.options)?;
        self.link_module(request, module)
    }

    /// 供性能工具重复调用普通生成入口。采样对象从工具链参数链接并提供进程 `main`。
    pub fn build_for_log_sampling(&self, request: &BuildRequest) -> Result<NativeArtifact> {
        let mut module = lower_program(&request.program, &request.options)?;
        const ENTRY: &str = "define i32 @main()";
        if !module.runtime_components.iter().any(|name| name == "log")
            || !module.text.contains(ENTRY)
        {
            return Err(CodegenError::ToolchainUnavailable {
                tool: "log-performance".to_owned(),
                message: "采样负载缺少原生日志运行入口".to_owned(),
            });
        }
        module.text = module
            .text
            .replacen(ENTRY, "define i32 @xiao_b3_log_run_once()", 1);
        self.link_module(request, module)
    }

    /// 使用同一链接器和产物验证流程完成普通构建及采样构建。
    pub(crate) fn link_module(
        &self,
        request: &BuildRequest,
        module: LlvmModule,
    ) -> Result<NativeArtifact> {
        if request.toolchain.obfuscation.is_some() {
            return crate::obfuscation::build(self, request, module);
        }
        if module.uses_runtime && request.toolchain.runtime_library.is_none() {
            return Err(CodegenError::ToolchainUnavailable {
                tool: "xiao-runtime".to_owned(),
                message: "动态模块需要调用方通过 Toolchain::with_runtime_library 注入静态库"
                    .to_owned(),
            });
        }
        let requires_b3_evidence = crate::requires_b3_native_evidence(&module);
        let require_coff = request.options.target.object_format == crate::ObjectFormat::Coff
            && requires_b3_evidence;
        let link_text = native_link_text(&module);
        let mut link_evidence = None;
        let executable = if let Some((cached, map)) = &request.toolchain.cached_obfuscated {
            fs::copy(cached, &request.output)?;
            if require_coff {
                let map = map
                    .as_ref()
                    .ok_or_else(|| crate::obfuscation::failure(10, "cache-map"))?;
                let output_map = request.output.with_extension("exe.map");
                link_evidence = Some(crate::artifact::CoffLinkEvidence::read(
                    &request.output,
                    map,
                    &output_map,
                )?);
            }
            request.output.clone()
        } else if require_coff {
            let (path, evidence) = request.toolchain.compile_with_coff_link_evidence(
                &link_text,
                &module,
                &request.options,
                &request.output,
            )?;
            link_evidence = Some(evidence);
            path
        } else if let Some(startup) = &request.options.debug_startup {
            if startup.diagnostics_path.trim().is_empty() {
                return Err(CodegenError::ToolchainUnavailable {
                    tool: "xiao-diagnostics".to_owned(),
                    message: "调试构建缺少独立诊断进程路径".to_owned(),
                });
            }
            request
                .toolchain
                .compile_with_startup_shim_components_at_level(
                    &link_text,
                    &request.options.target,
                    &request.output,
                    module
                        .uses_runtime
                        .then_some(request.toolchain.runtime_library.as_deref())
                        .flatten(),
                    startup,
                    &module.runtime_components,
                    request.options.optimization_level,
                )?
        } else if module.uses_runtime {
            request.toolchain.compile_with_runtime_components_at_level(
                &link_text,
                &request.options.target,
                &request.output,
                None,
                &module.runtime_components,
                request.options.optimization_level,
            )?
        } else {
            request.toolchain.compile_without_runtime_at_level(
                &link_text,
                &request.options.target,
                &request.output,
                request.options.optimization_level,
            )?
        };
        let artifact_runtime = match verify_artifact_with_link_evidence(
            &executable,
            &request.options.target,
            &module.runtime_components,
            request.options.debug_startup.is_some(),
            link_evidence.as_ref(),
        ) {
            Ok(evidence) => evidence,
            Err(error) => {
                let _ = fs::remove_file(&executable);
                return Err(error);
            }
        };
        let native_metadata =
            match crate::read_native_metadata(&executable, &request.options.target).and_then(
                |metadata| {
                    let required = xiao_ir::required_concurrency_features(&request.program)
                        .map_err(|message| crate::NativeMetadataError {
                            code: "X17-XAR-007",
                            message,
                        })?;
                    if let Some(metadata) = &metadata {
                        metadata.validate(
                            &request.options.target,
                            &crate::NativeRuntimeSupport::default(),
                            required,
                        )?;
                        metadata.validate_capabilities(request.options.capabilities)?;
                        if metadata.required_capabilities
                            != crate::artifact::required_native_capabilities(&module.text)
                        {
                            return Err(crate::NativeMetadataError {
                                code: "X17-XAR-007",
                                message: "原生元数据能力要求与可达 Runtime 入口不一致".to_owned(),
                            });
                        }
                    } else if required != 0
                        || !request.program.concurrency_calls.is_empty()
                        || requires_b3_evidence
                    {
                        return Err(crate::NativeMetadataError {
                            code: "X17-XAR-007",
                            message: "原生产物缺少必需的元数据节".to_owned(),
                        });
                    }
                    Ok(metadata)
                },
            ) {
                Ok(metadata) => metadata,
                Err(error) => {
                    let _ = fs::remove_file(&executable);
                    return Err(CodegenError::NativeMetadata {
                        code: error.code.to_owned(),
                        message: error.message,
                    });
                }
            };
        if let Some(path) = &request.llvm_ir_output
            && let Err(error) = write_llvm_artifact(path, &module.text)
        {
            let _ = fs::remove_file(&executable);
            return Err(error);
        }
        if let Some(link) = &link_evidence
            && let Err(error) = link.save_map()
        {
            let _ = fs::remove_file(&executable);
            return Err(error);
        }
        let llvm_version = if request.toolchain.versions.clang.trim().is_empty() {
            "unknown"
        } else {
            request.toolchain.versions.clang.as_str()
        };
        let native_optimization_report = module
            .native_optimization_report
            .clone()
            .with_llvm_version(llvm_version);
        let fingerprint = request.toolchain.fingerprint_with_components(
            &request.options.target,
            CODEGEN_VERSION,
            request.options.optimization_level,
            &native_optimization_report.plan.fingerprint,
            &module.runtime_components,
        );
        Ok(NativeArtifact {
            obfuscation_identity: None,
            obfuscation_cache_hit: false,
            native_metadata,
            module,
            executable,
            toolchain_fingerprint: fingerprint,
            artifact_runtime,
            optimization_level: request.options.optimization_level,
            native_optimization_report,
        })
    }

    /// 只验证 LLVM 文本，不生成目标文件。
    pub fn validate_llvm(
        &self,
        text: &str,
        target: &TargetDescription,
        toolchain: &Toolchain,
    ) -> Result<()> {
        toolchain.validate_llvm_ir(text, target)
    }
}

/// MSVC 在 O0 裁剪前解析引用。没有可达 HTTP 操作时，仅在链接输入中消去死调用。
pub(crate) fn native_link_text(module: &LlvmModule) -> Cow<'_, str> {
    const HTTP: &str = "@xiao_runtime_http_";
    if !module.text.contains(HTTP)
        || module
            .runtime_components
            .iter()
            .any(|component| component == "http")
    {
        return Cow::Borrowed(&module.text);
    }
    let mut text = String::with_capacity(module.text.len());
    for line in module.text.split_inclusive('\n') {
        if line.starts_with("declare i32 @xiao_runtime_http_") {
            continue;
        }
        if line.starts_with("  %")
            && let Some((result, _)) = line.split_once(" = call i32 @xiao_runtime_http_")
        {
            // 保留 SSA 定义与 CFG，未进入的基本块仍符合 LLVM 值和跳转规则。
            text.push_str(result);
            text.push_str(" = freeze i32 poison\n");
        } else {
            text.push_str(line);
        }
    }
    Cow::Owned(text)
}

/// 在原生链接成功后原子提交可选 LLVM 文本，避免失败构建留下半成品。
fn write_llvm_artifact(path: &Path, text: &str) -> Result<()> {
    write_llvm_artifact_bytes(path, text.as_bytes())
}

/// 将完整的 LLVM 文本或链接清单通过相邻临时文件提交。
pub(crate) fn write_llvm_artifact_bytes(path: &Path, bytes: &[u8]) -> Result<()> {
    if let Some(parent) = path
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
    {
        fs::create_dir_all(parent).map_err(|error| CodegenError::Io {
            path: parent.to_path_buf(),
            message: error.to_string(),
        })?;
    }
    static SEQUENCE: AtomicU64 = AtomicU64::new(0);
    let mut temporary = path.as_os_str().to_owned();
    temporary.push(format!(
        ".tmp-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    let temporary = PathBuf::from(temporary);
    let mut output = OpenOptions::new()
        .create_new(true)
        .write(true)
        .open(&temporary)
        .map_err(|error| CodegenError::Io {
            path: temporary.clone(),
            message: error.to_string(),
        })?;
    let written = output.write_all(bytes);
    drop(output);
    if let Err(error) = written.and_then(|()| fs::rename(&temporary, path)) {
        let _ = fs::remove_file(&temporary);
        return Err(CodegenError::Io {
            path: path.to_path_buf(),
            message: error.to_string(),
        });
    }
    Ok(())
}

/// 一次原生可执行文件的运行结果。
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct NativeRunResult {
    /// 宿主进程退出码。
    pub status: Option<i32>,
    /// 标准输出。
    pub stdout: String,
    /// 标准错误。
    pub stderr: String,
}

/// 原生程序运行器；只负责观察进程，不改变语言语义。
#[derive(Clone, Debug)]
pub struct NativeRun {
    /// 要运行的可执行文件路径。
    pub executable: PathBuf,
}

impl NativeRun {
    /// 从构建产物创建运行器。
    #[must_use]
    pub fn new(artifact: &NativeArtifact) -> Self {
        Self {
            executable: artifact.executable.clone(),
        }
    }

    /// 使用无参数启动程序并捕获输出。
    pub fn run(&self) -> Result<NativeRunResult> {
        self.run_with_args(std::iter::empty::<&std::ffi::OsStr>())
    }

    /// 使用指定参数启动程序并捕获输出。
    pub fn run_with_args<I, S>(&self, args: I) -> Result<NativeRunResult>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        self.run_with_environment(args, None)
    }

    /// 原生驱动透传已接纳的 UTF-8 JSON 载荷，省略时由独立入口接纳宿主环境。
    #[doc(hidden)]
    pub fn run_with_environment<I, S>(
        &self,
        args: I,
        environment: Option<&[u8]>,
    ) -> Result<NativeRunResult>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        self.run_with_control(args, environment, None, None, true)
    }

    /// 用驱动器的截止时间和可选取消查询监视原生子进程。
    #[doc(hidden)]
    pub fn run_with_control<I, S>(
        &self,
        args: I,
        environment: Option<&[u8]>,
        deadline: Option<Instant>,
        cancelled: Option<&dyn Fn() -> bool>,
        control_entry: bool,
    ) -> Result<NativeRunResult>
    where
        I: IntoIterator<Item = S>,
        S: AsRef<std::ffi::OsStr>,
    {
        let io_error = |error: std::io::Error| CodegenError::ToolchainUnavailable {
            tool: self.executable.display().to_string(),
            message: error.to_string(),
        };
        let controlled = cancelled.is_some() || deadline.is_some();
        let interruption = || {
            if cancelled.is_some_and(|check| check()) {
                Some(Interruption::Cancelled)
            } else if deadline.is_some_and(|at| Instant::now() >= at) {
                Some(Interruption::Deadline)
            } else {
                None
            }
        };
        let mut command = Command::new(&self.executable);
        let nonce = if controlled || environment.is_some() {
            let mut bytes = [0; 16];
            getrandom::getrandom(&mut bytes).map_err(|error| CodegenError::Io {
                path: self.executable.clone(),
                message: format!("无法生成原生环境注入随机数：{error}"),
            })?;
            Some(format!("{:032x}", u128::from_be_bytes(bytes)))
        } else {
            None
        };
        let files = if controlled {
            Some(RunFiles::new(nonce.as_deref().unwrap()).map_err(io_error)?)
        } else {
            None
        };
        let mut signal = None;
        if environment.is_some() || (controlled && control_entry) {
            let nonce = nonce.as_deref().unwrap();
            let prefix = if environment.is_some() {
                NATIVE_ENVIRONMENT_STDIN_PREFIX
            } else {
                CONTROL_PREFIX
            };
            command
                .arg(format!("{prefix}{nonce}"))
                .env(NATIVE_ENVIRONMENT_NONCE_ENV, nonce)
                .env_remove(DEADLINE_ENV)
                .env_remove(CANCEL_ENV);
            if let Some(deadline) = deadline {
                let now_ns = monotonic_ns().map_err(io_error)?;
                let remaining_ns = deadline
                    .saturating_duration_since(Instant::now())
                    .as_nanos();
                command.env(DEADLINE_ENV, (now_ns + remaining_ns).to_string());
            }
            if cancelled.is_some() {
                let path = files.as_ref().unwrap().directory.join("cancel");
                command.env(CANCEL_ENV, &path);
                signal = Some(path);
            }
        }
        command.args(args).stdin(if environment.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        });
        if let Some(files) = &files {
            // 孙进程可以继承输出句柄。落盘后，驱动器无需等到所有继承者关闭句柄。
            command
                .stdout(files.output("stdout").map_err(io_error)?)
                .stderr(files.output("stderr").map_err(io_error)?);
        } else {
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        // 参数迭代、私有握手和管道准备结束后，紧邻 spawn 再采样一次。
        if let Some(reason) = interruption() {
            return Ok(interrupted_result(reason, String::new(), String::new()));
        }
        let mut child = command.spawn().map_err(io_error)?;
        drop(command);
        let (status, stdout, stderr, interrupted) = if let Some(files) = &files {
            let (status, interrupted) =
                wait_controlled(&mut child, environment, &interruption, signal.as_deref())
                    .map_err(io_error)?;
            (
                status,
                files.capture("stdout").map_err(io_error)?,
                files.capture("stderr").map_err(io_error)?,
                interrupted,
            )
        } else {
            let written = child
                .stdin
                .take()
                .zip(environment)
                .map(|(mut stdin, data)| {
                    // 启动适配器在执行用户代码前读取完整载荷。
                    stdin.write_all(data)
                });
            let output = child.wait_with_output().map_err(io_error)?;
            if output.status.success() {
                written.transpose().map_err(io_error)?;
            }
            (output.status, output.stdout, output.stderr, None)
        };
        let stdout = String::from_utf8_lossy(&stdout).into_owned();
        let stderr = String::from_utf8_lossy(&stderr).into_owned();
        if let Some(reason) = interrupted {
            let pre_entry = format!("{}:", reason.code());
            let in_entry = format!("xiao-error class=fatal code={} ", reason.code());
            if status.code() != Some(INTERRUPTED_EXIT)
                || !stderr
                    .lines()
                    .any(|line| line.starts_with(&pre_entry) || line.starts_with(&in_entry))
            {
                return Ok(interrupted_result(reason, stdout, stderr));
            }
        }
        Ok(NativeRunResult {
            status: status.code(),
            stdout,
            stderr,
        })
    }
}

fn interrupted_result(reason: Interruption, stdout: String, mut stderr: String) -> NativeRunResult {
    if !stderr.is_empty() && !stderr.ends_with('\n') {
        stderr.push('\n');
    }
    stderr.push_str(&format!("{}: {}\n", reason.code(), reason.message()));
    NativeRunResult {
        status: Some(INTERRUPTED_EXIT),
        stdout,
        stderr,
    }
}

struct RunFiles {
    directory: PathBuf,
}

impl RunFiles {
    fn new(nonce: &str) -> io::Result<Self> {
        let directory =
            std::path::absolute(std::env::temp_dir())?.join(format!("xiao-run-{nonce}"));
        #[cfg(unix)]
        {
            use std::os::unix::fs::DirBuilderExt;
            fs::DirBuilder::new().mode(0o700).create(&directory)?;
        }
        #[cfg(not(unix))]
        fs::create_dir(&directory)?;
        Ok(Self { directory })
    }

    fn output(&self, name: &str) -> io::Result<Stdio> {
        fs::File::create_new(self.directory.join(name)).map(Stdio::from)
    }

    fn capture(&self, name: &str) -> io::Result<Vec<u8>> {
        let file = fs::File::open(self.directory.join(name))?;
        let len = file.metadata()?.len();
        let mut data = Vec::new();
        file.take(len).read_to_end(&mut data)?;
        Ok(data)
    }
}

impl Drop for RunFiles {
    fn drop(&mut self) {
        for file in ["stdout", "stderr", "cancel"] {
            let _ = fs::remove_file(self.directory.join(file));
        }
        let _ = fs::remove_dir(&self.directory);
    }
}

fn wait_controlled(
    child: &mut Child,
    environment: Option<&[u8]>,
    interruption: &dyn Fn() -> Option<Interruption>,
    signal: Option<&Path>,
) -> io::Result<(ExitStatus, Option<Interruption>)> {
    const POLL: Duration = Duration::from_millis(5);
    const GRACE: Duration = Duration::from_millis(250);

    std::thread::scope(|scope| {
        let stdin = child
            .stdin
            .take()
            .zip(environment)
            .map(|(mut pipe, data)| scope.spawn(move || pipe.write_all(data)));
        let mut interrupted = None;
        let mut stopped_at = None;
        let status = loop {
            if let Some(reason) = interruption() {
                if matches!(reason, Interruption::Cancelled)
                    && !matches!(interrupted, Some(Interruption::Cancelled))
                    && let Some(signal) = signal
                {
                    // 通知写入失败时，父进程仍会终止直接子进程。
                    let _ = fs::write(signal, b"1");
                }
                interrupted = Some(reason);
                stopped_at.get_or_insert_with(Instant::now);
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Err(error) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(error);
                }
                Ok(None) => {}
            }
            if stopped_at.is_some_and(|at| at.elapsed() >= GRACE) {
                break match child.kill() {
                    Ok(()) => child.wait(),
                    Err(error) => child.try_wait().and_then(|status| status.ok_or(error)),
                };
            }
            std::thread::sleep(POLL);
        }?;
        if let Some(stdin) = stdin {
            let written = stdin.join().expect("原生输入线程发生内部故障");
            if status.success() && interrupted.is_none() {
                written?;
            }
        }
        Ok((status, interrupted))
    })
}
