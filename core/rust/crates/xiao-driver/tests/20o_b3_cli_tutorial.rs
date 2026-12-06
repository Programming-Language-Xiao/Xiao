//! 参数分组教程的 VM 与受控原生精确入口。

#[path = "support/b3_tutorial.rs"]
mod tutorial;
#[cfg(feature = "args-cli-native-test")]
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;
#[cfg(feature = "args-cli-native-test")]
#[path = "support/b3_tutorial_native.rs"]
mod tutorial_native;

#[test]
fn cli_tutorial_matches_vm_golden() {
    let examples = tutorial::Tutorial::load("cli");
    for (alias, source) in examples.sources() {
        examples.run_vm(alias, source);
    }
}

#[cfg(feature = "args-cli-native-test")]
#[test]
#[ignore = "需要固定目标、发布 Runtime 和 LLVM 工具链"]
fn cli_tutorial_matches_native_golden() {
    tutorial_native::check("cli");
}
