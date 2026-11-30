//! args、cli 和 fs 的受控原生教程。旧批次的兼容及边界用例保留各自入口。

use std::fs;
use std::path::PathBuf;
use std::process::Command;

use xiao_codegen_llvm::{CodegenOptions, TargetDescription, Toolchain};
use xiao_driver::{
    FrontendNativeDriver, FrontendRequest, NativeBuildRequest, protocol::RunArguments,
};

use crate::tutorial::Tutorial;
use crate::tutorial_artifact::{check_output, invocation, record_artifact};

/// 两种导入分别生成和运行 O0/O3，逐件检查产品证据。
pub(super) fn check(module: &str) {
    let examples = Tutorial::load(module);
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
    let root = std::env::temp_dir().join(format!("xiao-b3-7-{module}-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let arguments: Option<RunArguments> = serde_json::from_value(examples.input.clone()).unwrap();
    for (alias, source) in examples.sources() {
        for level in [0, 3] {
            let task = root.join(format!("{alias}-o{level}"));
            fs::create_dir(&task).unwrap();
            let executable = task.join(format!("program{}", std::env::consts::EXE_SUFFIX));
            fs::write(executable.with_extension("xiao"), source).unwrap();
            let build = NativeBuildRequest::new(
                FrontendRequest::from_text(source),
                target.clone(),
                tools.clone(),
                &executable,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(examples.capabilities)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            )
            .with_llvm_ir_output(executable.with_extension("ll"));
            let result = FrontendNativeDriver::new()
                .build(&build)
                .unwrap_or_else(|error| panic!("{module} {alias} O{level}: {error:?}"));
            record_artifact(module, Some(alias), &build, &result);

            let demo = task.join("demo");
            if module == "fs" {
                fs::create_dir(&demo).unwrap();
            }
            let mut command = Command::new(&executable);
            command.current_dir(&task).env_clear();
            let mut expected = examples.golden.clone();
            if let Some(arguments) = &arguments {
                command.args(&arguments.argv);
                let vm_line = format!("program={}\n", arguments.program_name);
                let rest = expected.strip_prefix(vm_line.as_bytes()).unwrap();
                let program = command.get_program().to_str().unwrap();
                expected = [format!("program={program}\n").as_bytes(), rest].concat();
            }
            let launch = invocation(&command);
            let output = command.output().unwrap();
            check_output(&executable, "", launch, &output, &expected);
            if module == "fs" {
                assert!(fs::read_dir(demo).unwrap().next().is_none(), "{task:?}");
                if crate::tutorial::evidence_root().is_some() {
                    crate::tutorial::write_json(
                        &task.join("filesystem.json"),
                        &serde_json::json!({"initial_demo_empty": true, "final_demo_empty": true}),
                    );
                }
            }
        }
    }
}
