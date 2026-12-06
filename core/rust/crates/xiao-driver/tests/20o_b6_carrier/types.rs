//! 按机器冻结表逐项检查 ABI 绑定、私有包装和类型化指令。

use serde_json::Value;
use xiao_bytecode::{OperandWidth, encode_with_width, lower_program, verify_production};
use xiao_driver::{FrontendCompiler, FrontendRequest};
use xiao_intrinsics::{AbiBinding, DeclarationStatus, Effects, IntrinsicId, VmBinding, by_id};
use xiao_ir::{IrArrayShape, IrExpressionKind, IrStatementKind, IrType};

/// 本批冻结接口原件。
pub(super) const FREEZE: &str =
    include_str!("../../../../../../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/freeze.json");

/// 核对标准库源码形参与下游承载。
pub(super) fn check() {
    let frontend = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(super::SOURCE))
        .unwrap_or_else(|diagnostics| panic!("{diagnostics:?}"));
    let freeze: Value = serde_json::from_str(FREEZE).unwrap();
    let mut numbers = 126..=137;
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
        for entry in frozen["functions"].as_array().unwrap() {
            let expected = entry["signature"].as_str().unwrap();
            let (name, _) = expected.split_once('(').unwrap();
            exports.push(name);
            let id = IntrinsicId::new(numbers.next().unwrap()).unwrap();
            assert_eq!(u64::from(id.get()), entry["id"].as_u64().unwrap());
            let declaration = by_id(id).unwrap();
            assert_eq!(declaration.public_name, entry["intrinsic"]);
            assert_eq!(declaration.effects, Effects::Allocates);
            let VmBinding::Data(operation) = declaration.vm_binding else {
                panic!("{declaration:?}")
            };
            assert_eq!(declaration.abi_binding, AbiBinding::Data(operation));
            assert_eq!(declaration.capability.bit(), None);
            assert_eq!(operation.module(), identity);
            assert_eq!(operation.symbol(), entry["c_symbol"]);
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
        if prefix == "fmt" {
            exports.extend(["pad_left", "pad_right", "format_int"]);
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
    assert!(program.signatures.iter().any(|sig| {
        sig.return_type == IrType::RegexProgram && sig.parameter_types == [IrType::RegexProgram]
    }));
    reject_unfrozen_shapes();
}

/// 专用值只走静态变量与静态函数签名。
fn reject_unfrozen_shapes() {
    for (body, signature) in [
        ("rx.compile(1)", true),
        ("rx.find(rx.compile(\"a\"))", true),
        ("rx.find(rx.compile(\"a\"), subject = \"a\")", true),
        (
            "rx.replace_all(program = rx.compile(\"a\"), text = \"a\", text = \"b\")",
            true,
        ),
        ("codec.gzip_compress([\"a\"], 9)", true),
        ("codec.zlib_compress([1], 1.0)", true),
        ("codec.zlib_decompress([[1]])", true),
        ("fmt.format_text(\"{}\", 1)", true),
        ("fmt.format_integer(\"{}\", lint(1))", true),
        ("fmt.format_float(\"{}\", 1)", true),
        ("print(rx.compile(\"a\"))", false),
        ("p = rx.compile(\"a\")\ny = p == p", false),
        ("p = rx.compile(\"a\")\ny = p + p", false),
        ("x = [rx.compile(\"a\")]", false),
        ("x = (rx.compile(\"a\"), 1)", false),
        ("x = {key = rx.compile(\"a\")}", false),
        ("array_push([], rx.compile(\"a\"))", false),
        (
            "def pass(*args) -> int\n    return 0\nx = pass(rx.compile(\"a\"))",
            false,
        ),
        (
            "def pass<T>(T value) -> T\n    return value\nx = pass(rx.compile(\"a\"))",
            false,
        ),
        (
            "def pass([regex_program] values) -> none\n    return",
            false,
        ),
        ("const regex_program p = rx.compile(\"a\")", false),
        ("regex_compile(\"a\")", false),
        ("compression_zlib_decompress([])", false),
        ("fmt_format_integer(\"{}\", 1)", false),
    ] {
        let source = format!(
            "import std.regex as rx\nimport stdlib.compression as codec\nimport std.fmt as fmt\n{body}\n"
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
        IrType::RegexProgram => "regex_program".into(),
        IrType::Scalar { name } => name.clone(),
        IrType::Array {
            shape: IrArrayShape::Homogeneous { element, .. },
        } => format!("[{}]", spelling(element)),
        _ => panic!("{ty:?}"),
    }
}
