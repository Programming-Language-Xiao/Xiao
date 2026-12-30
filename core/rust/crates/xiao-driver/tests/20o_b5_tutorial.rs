//! B5 四份 UseDocs 教程的 VM 与受控原生精确入口。

#[path = "support/b5_tutorial.rs"]
mod tutorial;
#[path = "support/b3_tutorial_artifact.rs"]
mod tutorial_artifact;
#[path = "support/tutorial_execution.rs"]
mod tutorial_execution;

use tutorial_execution::{Tutorial, check_native};

/// 为冻结清单中的一个教程生成两个独立入口。
macro_rules! tutorial_entries {
    ($module:literal, $vm:ident, $native:ident) => {
        #[test]
        fn $vm() {
            Tutorial::load($module, stringify!($vm), "vm").check_vm();
        }

        #[test]
        #[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
        fn $native() {
            let tutorial = Tutorial::load($module, stringify!($native), "native");
            check_native(&tutorial, $module, "b5d");
        }
    };
}

tutorial_entries!(
    "decimal",
    b5d_decimal_tutorial_vm,
    b5d_decimal_tutorial_native
);
tutorial_entries!(
    "fractions",
    b5d_fractions_tutorial_vm,
    b5d_fractions_tutorial_native
);
tutorial_entries!(
    "statistics",
    b5d_statistics_tutorial_vm,
    b5d_statistics_tutorial_native
);
tutorial_entries!("random", b5d_random_tutorial_vm, b5d_random_tutorial_native);

/// 用两种导入执行独立的浮点归约教程。
#[test]
fn statistics_reductions_vm() {
    Tutorial::statistics_reductions().check_vm();
}

/// 用两个原生优化档核对浮点归约的教程黄金。
#[test]
#[ignore = "需要明确指定本机目标、发布 Runtime 和 LLVM 工具链"]
fn statistics_reductions_native() {
    check_native(
        &Tutorial::statistics_reductions(),
        "statistics",
        "reductions",
    );
}
