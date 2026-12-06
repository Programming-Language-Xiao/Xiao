//! JSON 与 TOML 教程的 VM 和受控原生精确入口。

#[path = "support/b4_tutorial.rs"]
mod tutorial;
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;

#[path = "support/tutorial_execution.rs"]
mod tutorial_execution;

use tutorial_execution::{Tutorial, check_native};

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
    check_native(&Tutorial::load("json"), "json", "b4d");
}

/// 编译并执行两种导入的 TOML 示例，各覆盖 O0 和 O3。
#[test]
#[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
fn toml_tutorial_matches_native_golden() {
    check_native(&Tutorial::load("toml"), "toml", "b4d");
}
