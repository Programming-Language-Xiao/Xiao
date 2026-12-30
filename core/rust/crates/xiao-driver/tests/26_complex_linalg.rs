//! 批次 26：真实官方模块的 VM 数值边界、示例和最小能力。

use std::fs;
use std::path::Path;
use xiao_driver::{
    DriverOutcome, DriverRequest, FrontendCompiler, FrontendRequest, FrontendVmDriver,
};
use xiao_intrinsics::CAPABILITY_STDOUT;
use xiao_ir::{IrExpressionKind, IrStatementKind};
use xiao_vm::VmEvent;

/// 通过生产加载器运行，核对规范模块身份及全部输出。
fn check_vm(source: &str, capabilities: u64, modules: &[&str], expected: &str) {
    let request = DriverRequest::new(FrontendRequest::from_text(source))
        .with_event_capacity(65_536)
        .with_capabilities(capabilities)
        .unwrap();
    check_output(FrontendVmDriver::new().run(&request), modules, expected);
}

/// 正常编译和测试注入均须经过同一模块加载与输出断言。
fn check_output(outcome: DriverOutcome, modules: &[&str], expected: &str) {
    assert!(outcome.is_success(), "{:?}", outcome.report());
    let mut stdout = String::new();
    let mut loaded = Vec::new();
    for event in outcome.as_executed().unwrap().events() {
        match event {
            VmEvent::IntrinsicOutput { text } => stdout.push_str(text),
            VmEvent::ModuleLoaded { module } => loaded.push(module.as_str()),
            VmEvent::Metrics { dropped_events, .. } => assert_eq!(*dropped_events, 0),
            _ => {}
        }
    }
    for name in modules {
        assert!(loaded.contains(name), "{name}: {loaded:?}");
    }
    assert_eq!(stdout, expected);
}

/// 检查示例与 UseDocs 的源码、黄金一致，短名和规范路径应加载同一模块。
fn check_example(name: &str, example: &str) {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let case = root.join(format!("tests/fixtures/docs/{name}/{example}"));
    let source = fs::read_to_string(case.with_extension("xiao")).unwrap();
    let expected = fs::read_to_string(case.with_extension("stdout")).unwrap();
    let module = format!("stdlib.{name}");
    check_vm(&source, CAPABILITY_STDOUT, &[module.as_str()], &expected);
    if example == "tutorial" {
        let page =
            fs::read_to_string(root.join(format!("docs/UseDocs/library/{name}.md"))).unwrap();
        for (lang, body) in [("xiao", &source), ("text", &expected)] {
            let fence = format!("```{lang}\n{body}```\n");
            assert_eq!(page.matches(&fence).count(), 1, "{name}: {lang}");
        }
        let full = source.replacen("import std.", "import stdlib.", 1);
        assert_ne!(source, full);
        check_vm(&full, CAPABILITY_STDOUT, &[module.as_str()], &expected);
    }
}

/// 包括四象限、极端数量级、最小整数指数与错误类别。
#[test]
fn complex_boundary() {
    check_example("complex", "boundary");
}

/// 包括交换主元行后的残差、输入只读、无效形状与资源上限。
#[test]
fn linalg_boundary() {
    check_example("linalg", "boundary");
}

/// 运行复数教程的两种导入拼写。
#[test]
fn complex_tutorial() {
    check_example("complex", "tutorial");
}

/// 运行矩阵教程的两种导入拼写。
#[test]
fn linalg_tutorial() {
    check_example("linalg", "tutorial");
}

/// 错误的分量、维度、指数和向量元素应在进入算法前被拒绝。
#[test]
fn typed_signatures() {
    for source in [
        "from std.complex import make\nmake(1, 0.0)\n",
        "from stdlib.complex import pow\npow([1.0, 1.0], 0.5)\n",
        "from std.linalg import zeros\nzeros(1.5, 2)\n",
        "from stdlib.linalg import solve\nsolve([1.0, 1.0, 2.0], [1])\n",
    ] {
        let error = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap_err();
        assert!(
            error
                .diagnostics()
                .iter()
                .any(|d| d.is_error() && d.code() == "X04-TYPE-002"),
            "{source}: {error:?}"
        );
    }
}

/// 源码不接纳非有限字面量；在前端之后替换一个浮点常量，验证模块入口的有限性检查。
#[test]
fn non_finite_inputs() {
    let source = r#"import std.complex as z
import std.linalg as m
bad = 2.0
try
    z.make(bad, 0.0)
catch failure as ArithmeticError
    print(error_code(failure))
try
    z.equal([0.0, bad], [0.0, 0.0])
catch failure as ArithmeticError
    print(error_code(failure))
try
    m.shape([bad, 1.0, 1.0])
catch failure as ArithmeticError
    print(error_code(failure))
try
    m.det([1.0, 1.0, bad])
catch failure as ArithmeticError
    print(error_code(failure))
try
    m.solve(m.identity(1), [bad])
catch failure as ArithmeticError
    print(error_code(failure))
"#;
    let frontend = FrontendRequest::from_text(source);
    let mut artifact = FrontendCompiler::new().compile(&frontend).unwrap();
    let request = DriverRequest::new(frontend).with_event_capacity(4096);
    for special in ["NaN", "inf", "-inf"] {
        let IrStatementKind::Assignment { value, .. } = &mut artifact.ir.body[2].kind else {
            panic!("expected bad assignment")
        };
        let IrExpressionKind::Literal { text, .. } = &mut value.kind else {
            panic!("expected float literal")
        };
        *text = special.to_owned();
        check_output(
            FrontendVmDriver::new().run_artifact(&artifact, &request),
            &["stdlib.complex", "stdlib.linalg"],
            &"X06-RUNTIME-009\n".repeat(5),
        );
    }
}

/// 选择导入的纯计算在空能力集合下也应能执行。
#[test]
fn zero_capabilities() {
    check_vm(
        r#"from std.complex import abs as magnitude
from std.complex import div, real
from std.linalg import identity, det
if magnitude([3.0, 4.0]) != 5.0 or det(identity(2)) != 1.0
    raise Error(code = "UNEXPECTED_RESULT")
if real(div([2.0, 0.0], [1.0, 1.0])) != 1.0
    raise Error(code = "UNEXPECTED_RESULT")
"#,
        0,
        &["stdlib.complex", "stdlib.linalg"],
        "",
    );
}
