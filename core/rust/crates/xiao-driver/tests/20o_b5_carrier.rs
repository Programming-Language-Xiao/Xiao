//! B5C 的静态承载、归档回放、能力与 Windows 原生产物。

use std::{fs, time::Duration};

use xiao_driver::{CancellationToken, DriverRequest, FrontendVmDriver, RunControl};

#[path = "support/value_slot_carrier.rs"]
mod carrier;
use carrier::*;

#[path = "20o_b5_carrier/isolation.rs"]
mod isolation;
#[path = "support/value_slot_carrier_products.rs"]
mod products;
#[path = "20o_b5_carrier/types.rs"]
mod types;

const SOURCE: &str = include_str!("20o_b5_carrier/numeric.xiao");
const MODULES: [&str; 4] = [
    "stdlib.decimal",
    "stdlib.fractions",
    "stdlib.statistics",
    "stdlib.random",
];
const BATCH: &str = "B5C";

/// 对账冻结声明、静态签名、IR、两种 TAC 编码及官方模块隔离。
#[test]
fn carrier_types_ir_tac() {
    isolated(BATCH, "carrier_types_ir_tac", |root| {
        types::check();
        isolation::check(root);
        println!("B5C 35 项签名、编号与双宽度 TAC，双导入与普通包隔离通过");
    });
}

/// 验证冷写、热命中、删源及两种便携载体的回放。
#[test]
fn carrier_replays_xiaoc_and_xar() {
    isolated(BATCH, "carrier_replays_xiaoc_and_xar", products::replay);
}

/// 验证零能力、Runtime 错误、根控制优先级与重试。
#[test]
fn carrier_capabilities_and_run_control() {
    isolated(BATCH, "carrier_capabilities_and_run_control", |root| {
        for (name, body, code) in [
            ("parse", "d.parse(\"1.\")", "X06-RUNTIME-012"),
            ("resource", "d.parse(\"1e4097\")", "X06-RUNTIME-033"),
            (
                "divide",
                "d.div(d.parse(\"1\"), d.parse(\"0\"), 2, \"floor\")",
                "X06-RUNTIME-013",
            ),
            ("empty", "s.mean([])", "STATISTICS_EMPTY"),
            ("sample", "s.stddev([1.0], true)", "X06-RUNTIME-012"),
            (
                "overflow",
                "s.variance([1e300, -1e300], false)",
                "X06-RUNTIME-009",
            ),
            ("seed", "r.seed(lint(-1))", "X06-RUNTIME-012"),
        ] {
            let text = format!(
                "import std.decimal as d\nimport stdlib.statistics as s\nimport std.random as r\n{body}\n"
            );
            let result = run_source(&text, None, 0);
            assert_eq!(result["exit_code"], 3, "{result}");
            assert_eq!(result["report"]["code"], code, "{result}");
            write_json(&root.join(format!("{name}.json")), &result);
        }
        let path = root.join("main.xiao");
        fs::write(&path, SOURCE).unwrap();
        let run = |control| {
            FrontendVmDriver::new().run(
                &DriverRequest::new(request(&path))
                    .with_capabilities(0)
                    .unwrap()
                    .with_control(control),
            )
        };
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let deadline = RunControl::new().with_timeout(Duration::ZERO);
        for (control, code) in [
            (
                deadline.clone().with_cancellation(cancelled),
                "X09-DRIVER-001",
            ),
            (deadline, "X09-DRIVER-002"),
        ] {
            let result = run(control);
            assert_eq!(result.code(), Some(code));
            assert_eq!(result.exit_code().as_process_code(), 2);
            assert!(result.as_executed().is_none());
        }
        assert!(run(RunControl::new()).is_success());
        println!("B5C 零能力、Runtime 错误、取消优先及运行重试通过");
    });
}

/// 使用同一程序对比 VM、O0 与 O3，核对产品验证器与退出码。
#[test]
#[ignore = "需要显式 LLVM 工具链与本批发布 Runtime"]
fn carrier_native_matches_vm() {
    isolated(BATCH, "carrier_native_matches_vm", products::native);
}

/// 两组源交换全部短写与全写，保持用例和预期相同。
fn sources() -> [(&'static str, String); 2] {
    [
        ("decimal-short", SOURCE.to_owned()),
        (
            "decimal-full",
            SOURCE
                .replace("stdlib.", "%full%.")
                .replace("std.", "stdlib.")
                .replace("%full%.", "std.")
                .replace("from stdlib import ", "from %full% import ")
                .replace("from std import ", "from stdlib import ")
                .replace("from %full% import ", "from std import "),
        ),
    ]
}
