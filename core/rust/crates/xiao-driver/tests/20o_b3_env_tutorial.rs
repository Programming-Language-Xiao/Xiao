//! B3-4 的冻结 env 教程经生产 VM 与原生入口执行。

use std::fs;
use std::process::Command;

use xiao_codegen_llvm::{CodegenOptions, TargetDescription};
use xiao_driver::{FrontendNativeDriver, FrontendRequest, NativeBuildRequest, RunEnvironment};

/// 原生产物与工具链辅助模块。
#[path = "support/b3_env_artifact.rs"]
mod native_artifact;

#[path = "support/b3_tutorial.rs"]
mod tutorial;
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;

/// 验证 VM 双导入教程逐字匹配黄金。
#[test]
fn env_tutorial_matches_vm_golden() {
    let examples = tutorial::Tutorial::load("env");
    for (alias, source) in examples.sources() {
        let stdout = examples.run_vm(alias, source);
        println!("env VM {alias}.env → stdlib.env，退出 0，{stdout:?}");
    }
}

/// 验证原生 O0/O3 双导入教程逐字匹配黄金。
#[test]
#[ignore = "需要固定目标、发布 Runtime 和 LLVM 工具链"]
fn env_tutorial_matches_native_golden() {
    use tutorial_artifact::{check_output, invocation, record_artifact};

    let examples = tutorial::Tutorial::load("env");
    let target = TargetDescription::host();
    let tools = native_artifact::toolchain(&target);
    let root = native_artifact::test_dir();
    let driver = FrontendNativeDriver::new();
    let environment: RunEnvironment =
        serde_json::from_value(examples.input["environment"].clone()).unwrap();
    let payload = serde_json::to_vec(&environment).unwrap();

    for (alias, source) in examples.sources() {
        for optimization in [0, 3] {
            let case = format!("env-{alias}-o{optimization}");
            let task = root.join(&case);
            fs::create_dir(&task).unwrap();
            let executable = task.join(format!("{case}{}", std::env::consts::EXE_SUFFIX));
            fs::write(executable.with_extension("xiao"), source).unwrap();
            if tutorial::evidence_root().is_some() {
                fs::write(task.join("environment.stdin"), &payload).unwrap();
            }
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(source),
                target.clone(),
                tools.clone(),
                &executable,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_optimization_level(optimization)
                    .unwrap()
                    .with_capabilities(examples.capabilities)
                    .unwrap(),
            )
            .with_llvm_ir_output(executable.with_extension("ll"));
            let result = driver
                .build(&request)
                .unwrap_or_else(|error| panic!("{case}: {error}"));
            record_artifact("env", Some(alias), &request, &result);
            let mut command = Command::new(&result.native.executable);
            command.current_dir(&task).env_clear();
            for (name, _) in &environment.0 {
                command.env(name, "synthetic-host");
            }
            let output = native_artifact::run_injected(&mut command, &payload);
            fs::write(task.join(format!("{case}.stdout")), &output.stdout).unwrap();
            fs::write(task.join(format!("{case}.stderr")), &output.stderr).unwrap();
            check_output(
                &executable,
                "",
                invocation(&command),
                &output,
                &examples.golden,
            );
            native_artifact::record(&case, source, &request, &result.native, &output);
        }
    }
}
