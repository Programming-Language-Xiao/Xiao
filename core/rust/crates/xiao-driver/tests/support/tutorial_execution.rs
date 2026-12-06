//! 数据与数值教程共用的产品 VM 和受控原生执行。

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use serde_json::{Value, json};
use xiao_artifacts::Digest256;
use xiao_codegen_llvm::{CodegenOptions, TargetDescription, Toolchain};
use xiao_driver::{
    DriverRequest, FrontendNativeDriver, FrontendRequest, FrontendVmDriver, NativeBuildRequest,
};
use xiao_vm::VmEvent;

use crate::tutorial::evidence_root;
use crate::tutorial_artifact::{check_output, invocation, record_artifact};

/// 为产物回执记录原件路径、字节数和摘要。
pub(super) fn file_identity(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{path:?}: {error}"));
    json!({"path": path, "bytes": bytes.len(), "sha256": Digest256::of_bytes(&bytes).as_hex()})
}

/// 将结构化回执与原件一起保存。
pub(super) fn write_json(path: &Path, value: &Value) {
    let mut bytes = serde_json::to_vec_pretty(value).unwrap();
    bytes.push(b'\n');
    fs::write(path, bytes).unwrap();
}

/// 含两种导入拼写、独立标准输出和最小执行能力的完整示例。
pub(super) struct Tutorial {
    /// 原页源码及仅交换 import 行拼写后的源码。
    pub(super) sources: [(&'static str, String); 2],
    /// 运行应加载的规范模块。
    pub(super) modules: Vec<String>,
    /// 冻结的 UTF-8/LF 标准输出。
    pub(super) golden: Vec<u8>,
    /// 打印所需的能力，模块自身需要的能力为零。
    pub(super) capabilities: u64,
}

impl Tutorial {
    /// 执行两个源码变体，在断言前留存原始用户输出和诊断。
    pub(super) fn check_vm(&self) {
        for (variant, source) in &self.sources {
            let request = DriverRequest::new(FrontendRequest::from_text(source))
                .with_capabilities(self.capabilities)
                .unwrap();
            let outcome = FrontendVmDriver::new().run(&request);
            let mut stdout = String::new();
            let mut modules = Vec::new();
            if let Some(execution) = outcome.as_executed() {
                for event in execution.events() {
                    match event {
                        VmEvent::IntrinsicOutput { text } => stdout.push_str(text),
                        VmEvent::ModuleLoaded { module } => modules.push(module.as_str()),
                        _ => {}
                    }
                }
            }
            let exit = outcome.exit_code().as_process_code();
            let diagnostics = if outcome.is_success() && outcome.report().is_none() {
                String::new()
            } else {
                format!("{outcome:?}")
            };
            if let Some(root) = evidence_root() {
                let task = root.join(variant);
                fs::create_dir(&task).unwrap();
                fs::write(task.join("source.xiao"), source).unwrap();
                fs::write(task.join("stdout.bin"), stdout.as_bytes()).unwrap();
                fs::write(task.join("stderr.bin"), diagnostics.as_bytes()).unwrap();
                write_json(
                    &task.join("vm.json"),
                    &json!({"variant": variant, "exit": exit, "error": outcome.code(),
                            "capabilities": self.capabilities, "loaded_modules": modules}),
                );
            }
            assert_eq!(exit, 0, "{variant}: {outcome:?}");
            assert!(
                outcome.code().is_none() && diagnostics.is_empty(),
                "{variant}"
            );
            assert!(
                self.modules
                    .iter()
                    .all(|name| modules.contains(&name.as_str()))
            );
            assert_eq!(stdout.as_bytes(), self.golden, "{variant}");
        }
    }
}

/// 使用生产驱动链接、校验和启动各优化档，保留同次链接证据。
pub(super) fn check_native(tutorial: &Tutorial, module: &str, batch: &str) {
    let required = |key: &str| PathBuf::from(std::env::var_os(key).expect(key));
    let target = TargetDescription::host();
    assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let evidence = evidence_root();
    let root = evidence.clone().unwrap_or_else(|| {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        std::env::temp_dir().join(format!(
            "xiao-{batch}-{module}-{}-{}",
            std::process::id(),
            stamp.as_nanos()
        ))
    });
    for (variant, source) in &tutorial.sources {
        for level in [0, 3] {
            let task = root.join(format!("{variant}-o{level}"));
            fs::create_dir_all(&task).unwrap();
            let executable = task.join(format!("program{}", std::env::consts::EXE_SUFFIX));
            fs::write(task.join("program.xiao"), source).unwrap();
            let build = NativeBuildRequest::new(
                FrontendRequest::from_text(source),
                target.clone(),
                tools.clone(),
                &executable,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(tutorial.capabilities)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            )
            .with_llvm_ir_output(task.join("program.ll"));
            let result = FrontendNativeDriver::new()
                .build(&build)
                .unwrap_or_else(|error| panic!("{task:?}: {error:?}"));
            record_artifact(module, Some(variant), &build, &result);
            let modules = &result.frontend.ir().modules;
            for expected in &tutorial.modules {
                assert!(modules.iter().any(|module| module.name == *expected));
            }

            let mut command = Command::new(&executable);
            command.current_dir(&task).env_clear();
            let launch = invocation(&command);
            let output = command.output().unwrap();
            check_output(&executable, "", launch, &output, &tutorial.golden);
        }
    }
    if evidence.is_none() {
        fs::remove_dir_all(root).unwrap();
    }
}
