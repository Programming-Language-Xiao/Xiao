//! 按机器冻结表逐项检查 ABI 绑定、私有包装和类型化指令。

use serde_json::Value;
use xiao_bytecode::{OperandWidth, encode_with_width, lower_program, verify_production};
use xiao_driver::{FrontendCompiler, FrontendRequest};
use xiao_intrinsics::{AbiBinding, DeclarationStatus, IntrinsicId, VmBinding, by_id};
use xiao_ir::{IrArrayShape, IrExpressionKind, IrStatementKind, IrType};

const FREEZE: &str =
    include_str!("../../../../../../docs/DevDocs/assets/20o-b5/entry-20261202-b5-0/freeze.json");

/// 核对标准库源码形参与下游承载。
pub(super) fn check() {
    let frontend = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(super::SOURCE))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics:?}"));
    let freeze: Value = serde_json::from_str(FREEZE).unwrap();
    let mut numbers = (90..=125).filter(|id| *id != 100);
    for frozen in freeze["modules"].as_array().unwrap() {
        let identity = frozen["canonical"].as_str().unwrap();
        let module = frontend
            .ir
            .modules
            .iter()
            .find(|module| module.name == identity)
            .unwrap();
        let prefix = identity.strip_prefix("stdlib.").unwrap();
        let mut exports = Vec::new();
        for entry in frozen["exports"].as_array().unwrap() {
            let expected = entry["signature"].as_str().unwrap();
            let (name, _) = expected.split_once('(').unwrap();
            exports.push(name);
            let id = IntrinsicId::new(numbers.next().unwrap()).unwrap();
            let declaration = by_id(id).unwrap();
            let VmBinding::Data(operation) = declaration.vm_binding else {
                panic!("{declaration:?}")
            };
            assert_eq!(declaration.abi_binding, AbiBinding::Data(operation));
            assert_eq!(declaration.capability.bit(), None);
            assert_eq!(operation.module(), identity);
            let expected_symbol = if (prefix, name) == ("random", "seed") {
                "xiao_runtime_random_seed_value".to_owned()
            } else {
                format!("xiao_runtime_{prefix}_{name}")
            };
            assert_eq!(operation.symbol(), expected_symbol);
            let wrapper = module.body.iter().find(|stmt| {
                matches!(&stmt.kind, IrStatementKind::Function { name: function, .. } if function.text == name)
            }).unwrap();
            let IrStatementKind::Function {
                parameters,
                return_type,
                body,
                ..
            } = &wrapper.kind
            else {
                unreachable!()
            };
            let signature = format!(
                "{name}({}) -> {}",
                parameters
                    .iter()
                    .map(|p| format!("{} {}", spelling(&p.ty), p.name.text))
                    .collect::<Vec<_>>()
                    .join(", "),
                spelling(return_type)
            );
            assert_eq!(signature, expected);
            let [statement] = body.as_slice() else {
                panic!("{body:?}")
            };
            let IrStatementKind::Return { value: Some(value) } = &statement.kind else {
                panic!("{body:?}")
            };
            let IrExpressionKind::IntrinsicCall {
                id: actual,
                arguments,
            } = &value.kind
            else {
                panic!("{value:?}")
            };
            assert_eq!(*actual, id.get());
            assert_eq!(&value.ty, return_type);
            assert_eq!(arguments.len(), parameters.len());
            for (argument, parameter) in arguments.iter().zip(parameters) {
                assert_eq!(argument.kind, "positional");
                assert_eq!(argument.value.ty, parameter.ty);
                assert!(
                    matches!(&argument.value.kind, IrExpressionKind::Name { name } if name.text == parameter.name.text)
                );
            }
            let mut wrapper_ir = frontend.ir.clone();
            wrapper_ir.body.clone_from(&module.body);
            wrapper_ir.ownership = Default::default();
            assert!(
                lower_program(&wrapper_ir)
                    .signatures
                    .iter()
                    .any(|sig| sig.intrinsic_id() == Some(id.get()))
            );
        }
        if prefix == "statistics" {
            exports.extend(["sum", "min", "max", "sum_float", "min_float", "max_float"]);
        }
        exports.sort_unstable();
        assert_eq!(
            module
                .symbols
                .iter()
                .map(|symbol| symbol.name.as_str())
                .collect::<Vec<_>>(),
            exports
        );
    }
    assert!(numbers.next().is_none());
    assert_eq!(
        by_id(IntrinsicId::new(100).unwrap()).unwrap().status,
        DeclarationStatus::Tombstone
    );
    let program = lower_program(&frontend.ir);
    verify_production(&frontend.ir, &program).unwrap();
    for width in [OperandWidth::Leb128, OperandWidth::FixedU16] {
        assert_eq!(
            encode_with_width(&program, width)
                .unwrap()
                .decode()
                .unwrap(),
            program
        );
    }
    for ty in [IrType::Decimal, IrType::Fraction, IrType::RandomState] {
        assert!(
            program
                .signatures
                .iter()
                .any(|sig| sig.return_type == ty && sig.parameter_types == [ty.clone()])
        );
    }
    reject_unfrozen_shapes();
}

/// 专用值只走静态变量与静态函数签名。
fn reject_unfrozen_shapes() {
    for (body, signature) in [
        ("d.format(1)", true),
        ("d.format()", true),
        ("d.format(other = d.parse(\"1\"))", true),
        ("f.from_decimal(r.seed(lint(0)))", true),
        ("s.mean([1, 2])", true),
        ("s.sum_float([1, 2])", true),
        ("s.min_float([1, 2])", true),
        ("s.max_float([1, 2])", true),
        ("s.sum_float(other = [1.0])", true),
        ("s.sum([1.0])", true),
        ("s.variance([1.0])", true),
        ("s.stddev([1.0, 2.0], 1)", true),
        ("print(d.parse(\"1\"))", false),
        ("x = d.parse(\"1\")\ny = x + x", false),
        ("x = f.make(lint(1), lint(2))\ny = x == x", false),
        ("x = [r.seed(lint(0))]", false),
        ("x = (d.parse(\"1\"), 1)", false),
        ("x = {key = f.make(lint(1), lint(2))}", false),
        ("array_push([], d.parse(\"1\"))", false),
        (
            "def pass(*args) -> int\n    return 0\nx = pass(r.seed(lint(0)))",
            false,
        ),
        (
            "def pass<T>(T value) -> T\n    return value\nx = pass(d.parse(\"1\"))",
            false,
        ),
        (
            "def pass(value) -> none\n    x = [value]\n    d.format(value)\npass(d.parse(\"1\"))",
            false,
        ),
        ("def pass([fraction] values) -> none\n    return", false),
        ("const decimal x = d.parse(\"1\")", false),
        ("decimal_parse(\"1\")", false),
    ] {
        let source = format!(
            "import std.decimal as d\nimport stdlib.fractions as f\nimport std.statistics as s\nimport stdlib.random as r\n{body}\n"
        );
        let result = super::run_source(&source, None, 0);
        assert_eq!(result["exit_code"], 1, "{body}: {result}");
        assert!(result["events"].as_array().unwrap().is_empty(), "{result}");
        if signature {
            assert!(
                result["diagnostics"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|d| d["code"] == "X04-TYPE-002"),
                "{result}"
            );
        }
    }
}

/// 源码中的类型拼写。
fn spelling(ty: &IrType) -> String {
    match ty {
        IrType::Decimal => "decimal".into(),
        IrType::Fraction => "fraction".into(),
        IrType::RandomState => "random_state".into(),
        IrType::Scalar { name } => name.clone(),
        IrType::Array {
            shape: IrArrayShape::Homogeneous { element, .. },
        } => format!("[{}]", spelling(element)),
        _ => panic!("{ty:?}"),
    }
}
