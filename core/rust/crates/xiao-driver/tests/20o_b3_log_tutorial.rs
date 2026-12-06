//! B3-5D 冻结 log 教程的生产 VM 和原生精确入口。

use std::fs;

use tutorial_artifact::{check_output, invocation, record_artifact};
use xiao_driver::FrontendNativeDriver;

/// 原生构建、输出捕获与产物验证。
#[path = "support/b3_log_native.rs"]
mod native;
#[path = "support/b3_tutorial.rs"]
mod tutorial;
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;

/// 两条导入经生产 VM 捕获，断言退出码、诊断和黄金字节。
#[test]
fn log_tutorial_matches_vm_golden() {
    let examples = tutorial::Tutorial::load("log");
    let root = std::env::var_os("XIAO_B3_LOG_TEST_ROOT").map(|_| native::case_dir("vm"));
    for (alias, source) in examples.sources() {
        let stdout = examples.run_vm(alias, source);
        if let Some(root) = &root {
            fs::write(root.join(format!("{alias}.xiao")), source).unwrap();
            fs::write(root.join(format!("{alias}.stdout")), &stdout).unwrap();
        }
        println!("log VM {alias}.log → stdlib.log，退出 0，{stdout:?}");
    }
}

/// 两条导入各在 O0/O3 链接固定 Runtime，并在两组时区设置下捕获输出。
#[test]
#[ignore = "需要显式 LLVM 工具链和启用 test-failpoints 的固定时钟 Runtime"]
fn log_tutorial_matches_native_golden() {
    let examples = tutorial::Tutorial::load("log");
    let (wall, _) = examples.clock();
    let root = native::case_dir("tutorial");
    let driver = FrontendNativeDriver::new();
    for (alias, source) in examples.sources() {
        for level in [0, 3] {
            let name = format!("{alias}-o{level}");
            let task = root.join(&name);
            fs::create_dir(&task).unwrap();
            let build = native::request(&task, &name, source, examples.capabilities, level, true);
            let result = driver
                .build(&build)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            record_artifact("log", Some(alias), &build, &result);
            let artifact = result.native;
            for (timezone, label) in [("UTC0", ""), ("JST-9", "jst.")] {
                let trace = task.join(format!("{name}.{label}release.tsv"));
                let (command, output) =
                    native::run_captured(&artifact, &trace, label, Some(wall), timezone);
                check_output(
                    &artifact.executable,
                    label,
                    invocation(&command),
                    &output,
                    &examples.golden,
                );
                native::assert_released(&trace);
                println!(
                    "log 原生 {name} TZ={timezone} 退出 0，stdout {} 字节，stderr 0 字节",
                    output.stdout.len()
                );
            }
            native::record(&build, &artifact, Some(0));
        }
    }
}
