//! B6 三份 UseDocs 教程的 VM 与受控原生精确入口。

#[path = "support/b6_tutorial.rs"]
mod tutorial;
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;
#[path = "support/tutorial_execution.rs"]
mod tutorial_execution;

use tutorial_execution::{Tutorial, check_native};

/// 为冻结清单中的教程生成两个独立入口。
macro_rules! tutorial_entries {
    ($module:literal, $page:literal, $vm:ident, $native:ident) => {
        #[test]
        fn $vm() {
            Tutorial::load($module, $page, stringify!($vm), "vm").check_vm();
        }

        #[test]
        #[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
        fn $native() {
            let tutorial = Tutorial::load($module, $page, stringify!($native), "native");
            check_native(&tutorial, $module, "b6d");
        }
    };
}

tutorial_entries!(
    "regex",
    "regex",
    b6d_regex_tutorial_vm,
    b6d_regex_tutorial_native
);
tutorial_entries!(
    "compression",
    "compression",
    b6d_compression_tutorial_vm,
    b6d_compression_tutorial_native
);
tutorial_entries!(
    "fmt",
    "fmt-extensions",
    b6d_fmt_tutorial_vm,
    b6d_fmt_tutorial_native
);
