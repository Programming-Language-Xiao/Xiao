//! B5C 的静态承载、归档回放、能力与 Windows 原生产物。

use std::{fs, time::Duration};

use xiao_driver::{CancellationToken, DriverRequest, FrontendVmDriver, RunControl};

#[path = "support/value_slot_carrier.rs"]
mod carrier;
use carrier::*;

#[path = "20o_b5_carrier/isolation.rs"]
mod isolation;
#[path = "support/stdlib_evidence_native.rs"]
mod native;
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
            ("empty-min-float", "s.min_float([])", "STATISTICS_EMPTY"),
            ("empty-max-float", "s.max_float([])", "STATISTICS_EMPTY"),
            (
                "float-sum-overflow",
                "s.sum_float([1e308, 1e308])",
                "X06-RUNTIME-009",
            ),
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

const REDUCTION_PRECISION: &str = r#"from stdlib.statistics import sum_float, min_float, max_float

def require(bool ok) -> none
    if not ok
        raise Error(code = "STATISTICS_TEST_FAILED")

big = 1.7976931348623157e308
tiny = 5e-324
normal = 2.2250738585072014e-308
values = [big, -big, tiny]
alias = values
require(sum_float(values = values) == tiny)
require(sum_float([big, big, -big]) == big)
require(min_float(values) == -big)
require(max_float(values) == big)
require(alias[0] == big and alias[2] == tiny)
require(sum_float([1.0, 1.1102230246251565e-16]) == 1.0)
require(sum_float([1.0, 1.1102230246251565e-16, tiny]) == 1.0000000000000002)
require(sum_float([tiny, big, -big]) == tiny)
require(sum_float([big, -tiny, -big]) == -tiny)
require(sum_float([tiny, tiny, tiny, 0.0]) == 3.0 * tiny)
require(sum_float([normal, -normal, -tiny, -tiny]) == -2.0 * tiny)
require(sum_float([normal, normal - tiny]) == 2.0 * normal - tiny)
require(sum_float([-normal, -normal + tiny]) == -2.0 * normal + tiny)
require(sum_float([normal, normal, -tiny]) == 2.0 * normal - tiny)
require(sum_float([normal, normal, -tiny, -tiny, -tiny]) == 2.0 * normal - 3.0 * tiny)
require(sum_float([4.0 * normal, -tiny, -tiny]) == 4.0 * normal - 2.0 * tiny)
require(str(-0.0) == "-0")
require(str(min_float([1.0, -0.0])) == "0")
require(str(max_float(values = [-1.0, -0.0])) == "0")
require(str(sum_float([-0.0])) == "0" and str(sum_float([])) == "0")
require(sum_float([float(9007199254740993), -9007199254740992.0]) == 0.0)
"#;

/// 零能力执行归约，验证抵消、最近偶数中点、次正规残差和只读语义。
#[test]
fn statistics_float_precision() {
    let result = run_source(REDUCTION_PRECISION, None, 0);
    assert_eq!(result["exit_code"], 0, "{}", result["report"]);
}

/// 重抛动态元素类型错误时保留统计内核给出的原始下标。
#[test]
fn statistics_float_sum_preserves_invalid_element_index() {
    let result = run_source(
        r#"from std.statistics import sum_float
inputs = {text = "", invalid = [1.0, 7, 3.0]}
key = "invalid"
sum_float(inputs[key])
"#,
        None,
        0,
    );
    let report = &result["report"];
    assert_eq!(result["exit_code"], 3, "{result}");
    assert_eq!(report["code"], "X06-RUNTIME-002", "{report}");
    assert_eq!(report["params"]["index"]["value"], 1, "{report}");
}

const REDUCTION_LIMIT: &str = r#"from std.statistics import sum_float as sum, min_float as min, max_float as max
values = [5e-324]
count = 1
while count < 65535
    array_push(values, 0.0)
    count = count + 1
if sum(values) != 5e-324
    raise Error(code = "STATISTICS_TEST_FAILED")
array_push(values, 1.0)
if sum(values) != 1.0 or min(values) != 0.0 or max(values) != 1.0
    raise Error(code = "STATISTICS_TEST_FAILED")
array_push(values, 1.0)
rejected = 0
try
    sum(values)
catch failure as ResourceError
    if error_code(failure) == "STATISTICS_LIMIT_EXCEEDED"
        rejected = rejected + 1
try
    min(values)
catch failure as ResourceError
    if error_code(failure) == "STATISTICS_LIMIT_EXCEEDED"
        rejected = rejected + 1
try
    max(values)
catch failure as ResourceError
    if error_code(failure) == "STATISTICS_LIMIT_EXCEEDED"
        rejected = rejected + 1
if rejected != 3
    raise Error(code = "STATISTICS_TEST_FAILED")
"#;

/// 65,535 项补零不改变输入；上限内成功，多一项时全部按资源错误拒绝。
#[test]
fn statistics_float_item_limit() {
    let result = run_source(REDUCTION_LIMIT, None, 0);
    assert_eq!(result["exit_code"], 0, "{}", result["report"]);
}

/// 以零能力验证两个原生优化档的舍入与资源边界。
#[test]
#[ignore = "requires explicit LLVM tools and this worktree's release Runtime"]
fn statistics_reductions_boundaries_native() {
    let native = native::NativeEvidence::new();
    for (name, source) in [
        ("precision", REDUCTION_PRECISION),
        ("limit", REDUCTION_LIMIT),
    ] {
        for level in [0, 3] {
            let executable = native.build(name, source, level, 0);
            native::NativeEvidence::check(&executable, b"");
        }
    }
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
