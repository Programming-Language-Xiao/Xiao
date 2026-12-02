//! JSON 与 TOML 教程的 VM 和受控原生精确入口。

#[path = "support/b4_tutorial.rs"]
mod tutorial;
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;

use std::fs;
use std::path::PathBuf;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use xiao_codegen_llvm::{CodegenOptions, TargetDescription, Toolchain};
use xiao_driver::{FrontendNativeDriver, FrontendRequest, NativeBuildRequest};

use tutorial::Tutorial;
use tutorial_artifact::{check_output, invocation, record_artifact};

/// 执行页面中的 JSON 示例并核对两种导入。
#[test]
fn json_tutorial_matches_vm_golden() {
    Tutorial::load("json").check_vm();
}

/// 执行页面中的 TOML 示例并核对两种模块的导入。
#[test]
fn toml_tutorial_matches_vm_golden() {
    Tutorial::load("toml").check_vm();
}

/// 编译并执行两种导入的 JSON 示例，各覆盖 O0 和 O3。
#[test]
#[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
fn json_tutorial_matches_native_golden() {
    check_native("json");
}

/// 编译并执行两种导入的 TOML 示例，各覆盖 O0 和 O3。
#[test]
#[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
fn toml_tutorial_matches_native_golden() {
    check_native("toml");
}

/// 使用生产驱动链接、校验和启动各优化档，保留同次链接证据。
fn check_native(module: &str) {
    let tutorial = Tutorial::load(module);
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
    let evidence = tutorial::evidence_root();
    let root = evidence.clone().unwrap_or_else(|| {
        let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
        std::env::temp_dir().join(format!(
            "xiao-b4d-{module}-{}-{}",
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
