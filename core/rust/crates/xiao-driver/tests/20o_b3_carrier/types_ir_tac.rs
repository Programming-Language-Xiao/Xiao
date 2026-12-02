//! B3-6B 使用 A 批的导出清单核对前端诊断、IR 和生产 TAC。

use std::fmt::Write;

use xiao_artifacts::Digest256;
use xiao_bytecode::tac::ArgKind;
use xiao_bytecode::{
    CallSig, FuncId, OperandWidth, ParamKind, RegisterClass, TacFunction, TacInstr, TacOp,
    TacProgram, decode, encode_with_width, verify_production,
};
use xiao_driver::{FrontendCompiler, FrontendRequest, standard_library_module_loader};
use xiao_intrinsics::{Arity, Capability, DeclarationStatus, Effects, IntrinsicId, by_id};
use xiao_ir::{
    IrArrayShape, IrDictTypeEntry, IrExpression, IrExpressionKind, IrProgram, IrSpan, IrStatement,
    IrStatementKind, IrType,
};
use xiao_vm::{ModuleLoader, RunRequest, RunResult, VmEvent, run_request};

use super::{Export, MODULES, PREFIXES, USER_PRINT, replays};

/// 运行 B3-6B 矩阵，分别检查正式模块和两条导入的应用调用。
pub(super) fn check() {
    check_official_modules();
    for prefix in PREFIXES {
        check_public_calls(prefix);
        check_dynamic_calls(prefix);
        check_dynamic_arguments(prefix);
    }
    check_shared_mut();
    check_intrinsic_rejections();
    let mixed = replays::mixed_case();
    let mut request = FrontendRequest::from_text(&mixed.source);
    request.context.target = xiao_driver::ProtocolTarget::host().triple;
    let ir = FrontendCompiler::new().compile(&request).unwrap().ir;
    round_trip(
        &mixed.name,
        &mixed.source,
        &ir,
        &xiao_bytecode::lower_program(&ir),
    );
}

/// 构造期望的标量类型。
fn scalar(name: &str) -> IrType {
    IrType::Scalar { name: name.into() }
}

/// 构造签名中的同构数组类型。
fn array(element: IrType, length: Option<usize>) -> IrType {
    IrType::Array {
        shape: IrArrayShape::Homogeneous {
            element: Box::new(element),
            length,
        },
    }
}

/// 六模块冻结的类型及效果。名称和编号沿用 A 批的清单。
fn contract(export: &Export) -> (IrType, Effects, Capability, u64) {
    use Capability as Cap;
    use Effects as Fx;

    match export.intrinsic {
        Some(49 | 50) => (scalar("int"), Fx::ReadsClock, Cap::Clock, 0x02),
        Some(51) => (scalar("str"), Fx::Allocates, Cap::None, 0),
        Some(52) => (IrType::None, Fx::Sleeps, Cap::Clock, 0x02),
        Some(53) => (scalar("str"), Fx::ReadsArguments, Cap::Process, 0x04),
        Some(54) => (
            array(scalar("str"), None),
            Fx::ReadsArguments,
            Cap::Process,
            0x04,
        ),
        Some(55 | 57 | 58) => (IrType::None, Fx::WritesFilesystem, Cap::Filesystem, 0x01),
        Some(56) => (
            array(scalar("str"), None),
            Fx::ReadsFilesystemAndAllocates,
            Cap::Filesystem,
            0x01,
        ),
        Some(59) => (
            IrType::DictTable {
                entries: vec![IrDictTypeEntry {
                    key: "\0xiao-open-dict".into(),
                    value: Box::new(scalar("int")),
                }],
            },
            Fx::ReadsFilesystemAndAllocates,
            Cap::Filesystem,
            0x01,
        ),
        Some(60) => (
            array(scalar("str"), None),
            Fx::ReadsEnvironmentAndAllocates,
            Cap::Environment,
            0x80,
        ),
        Some(61) => (IrType::None, Fx::WritesEnvironment, Cap::Environment, 0x80),
        Some(62) => (
            scalar("bool"),
            Fx::WritesEnvironment,
            Cap::Environment,
            0x80,
        ),
        Some(63) => (
            IrType::None,
            Fx::ReadsClockAndWritesStdout,
            Cap::ClockAndStdout,
            0x22,
        ),
        None => (
            IrType::Array {
                shape: IrArrayShape::Heterogeneous {
                    elements: vec![array(scalar("str"), None); 2],
                },
            },
            Fx::Allocates,
            Cap::None,
            0,
        ),
        Some(id) => panic!("意外的 B3 intrinsic 编号 {id}"),
    }
}

/// 按六模块被冻结的形参名查找期望类型。
fn parameter_type(name: &str) -> IrType {
    match name {
        "unix_time" | "duration" => scalar("int"),
        "overwrite" => scalar("bool"),
        "values" => array(scalar("str"), None),
        _ => scalar("str"),
    }
}

/// 将本批涉及的 IR 类型映射到期望的 TAC 槽类别。
fn register_class(ty: &IrType) -> RegisterClass {
    match ty {
        IrType::Scalar { name } if name == "int" => RegisterClass::Int,
        IrType::Scalar { name } if name == "bool" => RegisterClass::Bool,
        IrType::None => RegisterClass::None,
        IrType::Dynamic => RegisterClass::Dynamic,
        IrType::Scalar { .. } | IrType::Array { .. } | IrType::DictTable { .. } => {
            RegisterClass::ObjHandle
        }
        _ => panic!("意外的 B3 类型 {ty:?}"),
    }
}

/// 经正式前端编译应用样本，失败时打印完整复现源码。
fn compile(source: &str) -> IrProgram {
    FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap_or_else(|error| panic!("{source}\n{error:?}"))
        .ir
}

/// 按基本块顺序访问函数的 TAC 指令。
fn instructions(function: &TacFunction) -> impl Iterator<Item = &TacInstr> {
    function.blocks.iter().flat_map(|block| &block.instructions)
}

/// 对同源 IR/TAC 分别验证两种编码的结构及字节摘要。
pub(super) fn round_trip(label: &str, source: &str, ir: &IrProgram, tac: &TacProgram) {
    verify_production(ir, tac).unwrap_or_else(|error| panic!("{label}: {error}"));
    let ir_digest = Digest256::of_bytes(ir.to_json().unwrap().as_bytes());
    for width in [OperandWidth::Leb128, OperandWidth::FixedU16] {
        let encoded = encode_with_width(tac, width).unwrap();
        let decoded = decode(&encoded.bytes).unwrap();
        assert_eq!(&decoded, tac, "{label} {width:?}");
        verify_production(ir, &decoded).unwrap();
        let first = Digest256::of_bytes(&encoded.bytes);
        let second = Digest256::of_bytes(&encode_with_width(&decoded, width).unwrap().bytes);
        assert_eq!(first, second, "{label} {width:?}");
        println!(
            "B3-6B 样本={label} 宽度={width:?} 源码={} IR={ir_digest} TAC={first} 往返={second}",
            Digest256::of_bytes(source.as_bytes())
        );
    }
}

/// 取出样本调用、包装器返回或语言数组结果。
fn expression(statement: &IrStatement) -> &IrExpression {
    match &statement.kind {
        IrStatementKind::Expression { value }
        | IrStatementKind::Assignment { value, .. }
        | IrStatementKind::Return { value: Some(value) } => value,
        kind => panic!("预期表达式语句，实际为 {kind:?}"),
    }
}

/// 用生产加载器核对六份模块的签名、槽类别和 intrinsic 契约。
fn check_official_modules() {
    let loader = standard_library_module_loader();
    let mut ids = Vec::new();
    for &(module, exports) in MODULES {
        let identity = format!("stdlib.{module}");
        let compiled = loader.compile(&identity).unwrap().unwrap();
        let ir = &compiled.ir;
        let tac = &compiled.program;
        let source = std::fs::read_to_string(&compiled.source_name).unwrap();
        for export in exports {
            let name = export.name;
            let label = format!("{identity}.{name}");
            let (expected, effects, capability, mask) = contract(export);
            let (parameters, return_type, body) = ir
                .body
                .iter()
                .find_map(|statement| match &statement.kind {
                    IrStatementKind::Function {
                        name: function,
                        parameters,
                        return_type,
                        body,
                    } if function.text == name => Some((parameters, return_type, body)),
                    _ => None,
                })
                .unwrap();
            assert_eq!(*return_type, expected, "{label}");
            let function = tac
                .functions
                .iter()
                .find(|function| function.name == name)
                .unwrap();
            let signature = tac.signatures.get(function.signature.unwrap()).unwrap();
            assert_eq!(signature.return_type, expected, "{label}");
            assert_eq!(signature.parameter_names, export.parameters, "{label}");
            assert_eq!(
                signature.parameter_kinds,
                vec![ParamKind::PositionalOrKeyword; parameters.len()],
                "{label}"
            );
            assert_eq!(
                signature.has_defaults,
                vec![false; parameters.len()],
                "{label}"
            );
            assert_eq!(
                signature.parameter_types,
                export
                    .parameters
                    .iter()
                    .map(|name| parameter_type(name))
                    .collect::<Vec<_>>(),
                "{label}"
            );
            assert_eq!(function.parameters.len(), parameters.len(), "{label}");
            for ((parameter, ty), register) in parameters
                .iter()
                .zip(&signature.parameter_types)
                .zip(&function.parameters)
            {
                assert_eq!(&parameter.ty, ty, "{label}");
                assert_eq!(
                    function.categories.get(*register),
                    register_class(ty),
                    "{label}"
                );
            }

            let value = expression(body.last().unwrap());
            assert_eq!(value.ty, expected, "{label}");
            let call = instructions(function)
                .find(|instruction| {
                    instruction.span == value.span
                        && match &instruction.op {
                            TacOp::Call { .. } => export.intrinsic.is_some(),
                            TacOp::NewArray { .. } => export.intrinsic.is_none(),
                            _ => false,
                        }
                })
                .unwrap_or_else(|| panic!("{label}: {value:?}"));
            assert_eq!(
                function.categories.get(call.dst.unwrap()),
                register_class(&expected),
                "{label}"
            );
            if let Some(id) = export.intrinsic {
                ids.push(id);
                let declaration = by_id(IntrinsicId::new(id).unwrap()).unwrap();
                assert_eq!(declaration.public_name, format!("os_{module}_{name}"));
                assert_eq!(declaration.status, DeclarationStatus::Active);
                assert_eq!(
                    (declaration.effects, declaration.capability),
                    (effects, capability),
                    "{label}"
                );
                assert_eq!(declaration.capability.bit().unwrap_or(0), mask, "{label}");
                assert_eq!(
                    declaration.signature.arity,
                    [Arity::Zero, Arity::One, Arity::Two, Arity::Three][parameters.len()]
                );
                assert!(
                    matches!(&value.kind, IrExpressionKind::IntrinsicCall { id: actual, .. } if *actual == id)
                );
                let TacOp::Call {
                    callee,
                    signature,
                    arguments,
                } = &call.op
                else {
                    unreachable!();
                };
                assert_eq!(*callee, FuncId::new(0));
                assert_eq!(
                    tac.signatures.get(*signature).unwrap().intrinsic_id(),
                    Some(id)
                );
                assert_eq!(
                    arguments
                        .iter()
                        .map(|argument| argument.value)
                        .collect::<Vec<_>>(),
                    function.parameters,
                    "{label}"
                );
                assert!(
                    arguments
                        .iter()
                        .all(|argument| argument.kind == ArgKind::Positional
                            && argument.name.is_none()),
                    "{label}"
                );
                assert_eq!(
                    &source[value.span.start..value.span.end],
                    format!(
                        "{}({})",
                        declaration.public_name,
                        export.parameters.join(", ")
                    ),
                    "{label}"
                );
            } else {
                assert!(
                    matches!(&value.kind, IrExpressionKind::Array { elements } if elements.len() == 2)
                );
                let TacOp::NewArray { elements } = &call.op else {
                    unreachable!();
                };
                assert_eq!(elements.len(), 2);
                assert!(
                    elements
                        .iter()
                        .all(|register| function.categories.get(*register)
                            == RegisterClass::ObjHandle)
                );
                assert!(
                    tac.signatures
                        .iter()
                        .filter_map(CallSig::intrinsic_id)
                        .all(|id| id < 49)
                );
            }
            check_ownership(ir, parameters, value, &label);
            println!(
                "B3-6B 导出={label} 编号={:?} 效果={effects:?} 能力={mask:#04x} 模块区间={:?}",
                export.intrinsic, value.span
            );
        }
        round_trip(&identity, &source, ir, tac);
    }
    ids.sort_unstable();
    assert_eq!(ids, (49..=63).collect::<Vec<_>>());
}

/// 核对借读形参和拥有的返回对象在 IR 中的释放与转移事实。
fn check_ownership(
    ir: &IrProgram,
    parameters: &[xiao_ir::IrParameter],
    result: &IrExpression,
    label: &str,
) {
    for parameter in parameters {
        let binding = ir
            .ownership
            .values
            .iter()
            .find(|value| value.parameter && value.span == parameter.span)
            .unwrap();
        assert!(binding.escapes.is_empty(), "{label}: {binding:?}");
        assert!(
            ir.ownership
                .release_plans
                .iter()
                .all(|plan| !plan.transferred.contains(&binding.id)),
            "{label}: {binding:?}"
        );
        if register_class(&parameter.ty) == RegisterClass::ObjHandle {
            assert!(
                ir.ownership
                    .release_plans
                    .iter()
                    .any(|plan| plan.scope == binding.scope
                        && plan.actions.iter().any(|action| action.value == binding.id)),
                "{label}: {binding:?}"
            );
            assert!(
                ir.ownership
                    .strong_edges
                    .iter()
                    .all(|edge| edge.to != binding.id),
                "{label}: {binding:?}"
            );
        }
    }
    if register_class(&result.ty) == RegisterClass::ObjHandle {
        let owned = ir
            .ownership
            .values
            .iter()
            .find(|value| value.temporary && value.span == result.span)
            .unwrap_or_else(|| panic!("{label}: 缺少返回对象的临时值槽"));
        assert_eq!(owned.ty.as_ref(), Some(&result.ty), "{label}");
        assert!(
            owned.escapes.iter().any(|reason| reason == "returned"),
            "{label}: {owned:?}"
        );
        assert!(
            ir.ownership
                .release_plans
                .iter()
                .any(|plan| plan.scope == owned.scope
                    && plan.exit == "return"
                    && plan.transferred.contains(&owned.id)
                    && plan.actions.iter().all(|action| action.value != owned.id)),
            "{label}: {owned:?}"
        );
    }
}

/// A 的多实参样本都由标量组成，唯一含逗号的数组是单实参。
fn sample_arguments(export: &Export) -> Vec<&str> {
    match export.parameters.len() {
        0 => Vec::new(),
        1 => vec![export.arguments],
        _ => export.arguments.split(", ").collect(),
    }
}

/// 为公开导出建立具名应用绑定，避免通用名称与 intrinsic 重名。
fn public_import(prefix: &str, module: &str, export: &Export, binding: &str) -> String {
    format!(
        "from {prefix}.{module} import {} as {binding}\n",
        export.name
    )
}

/// 计算样本内唯一调用文本的 UTF-8 半开字节区间。
fn exact_span(source: &str, text: &str) -> IrSpan {
    let start = source.find(text).unwrap_or_else(|| panic!("找不到 {text}"));
    IrSpan::new(start, start + text.len())
}

/// 对一条导入路径核对静态调用、命名实参求值和拒绝诊断。
fn check_public_calls(prefix: &str) {
    let mut imports = String::new();
    let mut calls = Vec::new();
    for &(module, exports) in MODULES {
        for export in exports {
            let binding = format!("call_{module}_{}", export.name);
            let import = public_import(prefix, module, export, &binding);
            imports.push_str(&import);
            let values = sample_arguments(export);
            assert_eq!(values.len(), export.parameters.len(), "{binding}");
            let named: Vec<_> = export
                .parameters
                .iter()
                .zip(&values)
                .rev()
                .map(|(name, value)| format!("{name} = {value}"))
                .collect();
            calls.push((export, false, format!("{binding}({})", export.arguments)));
            if !named.is_empty() {
                calls.push((export, true, format!("{binding}({})", named.join(", "))));
            }
            check_argument_rejections(&import, &binding, export, &values);
        }
    }
    let mut source = imports;
    for (_, _, call) in &calls {
        writeln!(source, "{call}").unwrap();
    }
    let ir = compile(&source);
    let tac = xiao_bytecode::lower_program(&ir);
    let entry = &tac.functions[0];
    let statements: Vec<_> = ir
        .body
        .iter()
        .filter(|statement| matches!(statement.kind, IrStatementKind::Expression { .. }))
        .collect();
    assert_eq!(statements.len(), calls.len());
    let ops: Vec<_> = instructions(entry).collect();
    for ((export, named, text), statement) in calls.iter().zip(statements) {
        let value = expression(statement);
        let IrExpressionKind::Call { callee, arguments } = &value.kind else {
            panic!("{text}: {value:?}");
        };
        let (expected, ..) = contract(export);
        let parameter_types: Vec<_> = export
            .parameters
            .iter()
            .map(|name| parameter_type(name))
            .collect();
        assert_eq!(value.span, exact_span(&source, text));
        assert_eq!(value.ty, expected, "{prefix} {text}");
        assert_eq!(
            callee.ty,
            IrType::Function {
                parameters: parameter_types.clone(),
                return_type: Box::new(expected.clone())
            },
            "{prefix} {text}"
        );
        let (call_index, call) = ops
            .iter()
            .enumerate()
            .find(|(_, instruction)| {
                instruction.span == value.span
                    && matches!(instruction.op, TacOp::CallDynamic { .. })
            })
            .unwrap();
        let TacOp::CallDynamic {
            arguments: slots, ..
        } = &call.op
        else {
            unreachable!();
        };
        assert_eq!(
            entry.categories.get(call.dst.unwrap()),
            register_class(&value.ty),
            "{text}"
        );
        assert_eq!(arguments.len(), export.parameters.len(), "{text}");
        assert_eq!(slots.len(), arguments.len(), "{text}");
        let mut evaluated = 0;
        for (index, (argument, slot)) in arguments.iter().zip(slots).enumerate() {
            let parameter = if *named {
                arguments.len() - 1 - index
            } else {
                index
            };
            let name = named.then_some(export.parameters[parameter]);
            assert_eq!(
                argument.name.as_ref().map(|name| name.text.as_str()),
                name,
                "{text}"
            );
            assert_eq!(slot.name.as_deref(), name, "{text}");
            let (kind, slot_kind) = if *named {
                ("keyword", ArgKind::Keyword)
            } else {
                ("positional", ArgKind::Positional)
            };
            assert_eq!(
                (argument.kind.as_str(), slot.kind),
                (kind, slot_kind),
                "{text}"
            );
            let actual = &argument.value.ty;
            let ty = &parameter_types[parameter];
            if export.parameters[parameter] == "values" {
                assert_eq!(
                    *actual,
                    IrType::Array {
                        shape: IrArrayShape::Heterogeneous {
                            elements: vec![scalar("str"); 3],
                        },
                    },
                    "{text}"
                );
            } else {
                assert_eq!(actual, ty, "{text}");
            }
            assert_eq!(
                entry.categories.get(slot.value),
                register_class(ty),
                "{text}"
            );
            let evaluation = ops[evaluated..call_index]
                .iter()
                .position(|instruction| {
                    instruction.dst == Some(slot.value) && instruction.span == argument.value.span
                })
                .unwrap_or_else(|| panic!("{text}: 实参 {index} 缺少按源码顺序求值的 TAC 指令"));
            evaluated += evaluation + 1;
        }
        println!(
            "B3-6B 路径={prefix} 调用={text} IR={:?} 槽={:?} 区间={:?}",
            value.ty,
            register_class(&value.ty),
            value.span
        );
    }
    println!("B3-6B 源码开始 {prefix}\n{source}B3-6B 源码结束 {prefix}");
    round_trip(prefix, &source, &ir, &tac);
}

/// 为一个导出构造实参错误，每份源码只含一项错误。
fn check_argument_rejections(import: &str, binding: &str, export: &Export, values: &[&str]) {
    let positional = values.join(", ");
    let reject = |case: &str, arguments: &str, diagnostic_text: Option<&str>, type_error: bool| {
        let call = format!("{binding}({arguments})");
        let source = format!("# 调用区间用 UTF-8 字节计数\n{import}{call}\n");
        let offset = source.len() - call.len() - 1;
        let diagnostic_text = diagnostic_text.unwrap_or(&call);
        let start = offset + call.rfind(diagnostic_text).unwrap();
        check_diagnostic(
            &source,
            "X04-TYPE-002",
            if type_error {
                "x04.type.call_argument_type"
            } else {
                "x04.type.call_argument"
            },
            IrSpan::new(start, start + diagnostic_text.len()),
        );
        println!(
            "B3-6B 拒绝={case} {} 调用={call} 错误=X04-TYPE-002 调用区间={offset}..{} 主区间={start}..{}",
            import.trim_end(),
            offset + call.len(),
            start + diagnostic_text.len()
        );
    };
    reject(
        "多余位置参数",
        &[values, &["123456"]].concat().join(", "),
        Some("123456"),
        false,
    );
    let unknown = "unknown_parameter = 123456";
    reject(
        "未知命名参数",
        &[values, &[unknown]].concat().join(", "),
        Some(unknown),
        false,
    );
    if let Some((last, remaining)) = values.split_last() {
        reject("缺少必填参数", &remaining.join(", "), None, false);
        let duplicate = format!("{} = {last}", export.parameters.last().unwrap());
        reject(
            "重复绑定参数",
            &format!("{positional}, {duplicate}"),
            Some(&duplicate),
            false,
        );
    }
    for (index, parameter) in export.parameters.iter().enumerate() {
        let wrong = match *parameter {
            "values" => "[[\"wrong\"]]",
            "unix_time" | "duration" | "overwrite" => "\"wrong\"",
            _ => "123456",
        };
        let mut arguments = values.to_vec();
        arguments[index] = wrong;
        reject("位置类型错误", &arguments.join(", "), Some(wrong), true);
        let bad_keyword = format!("{parameter} = {wrong}");
        let named: Vec<_> = export
            .parameters
            .iter()
            .zip(arguments)
            .rev()
            .map(|(name, value)| format!("{name} = {value}"))
            .collect();
        reject("命名类型错误", &named.join(", "), Some(&bad_keyword), true);
    }
}

/// 要求唯一的错误诊断与预期的编号、消息键和字节区间相符。
fn check_diagnostic(source: &str, code: &str, message_id: &str, expected: IrSpan) {
    let error = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .expect_err(source);
    let errors: Vec<_> = error
        .diagnostics
        .iter()
        .filter(|diagnostic| diagnostic.is_error())
        .collect();
    let [diagnostic] = errors.as_slice() else {
        panic!("{source}\n{error:?}");
    };
    assert_eq!(
        (diagnostic.code(), diagnostic.message_id()),
        (code, message_id),
        "{source}\n{error:?}"
    );
    let span = diagnostic.span().unwrap();
    assert_eq!(
        IrSpan::new(span.start(), span.end()),
        expected,
        "{source}\n{error:?}"
    );
}

/// 从异构数组取出函数值，验证失去静态签名的调用采用动态槽。
fn check_dynamic_calls(prefix: &str) {
    for &(module, exports) in MODULES {
        for export in exports
            .iter()
            .filter(|export| matches!(export.intrinsic, None | Some(54 | 56 | 59 | 60)))
        {
            let import = public_import(prefix, module, export, "bound_call");
            let call = format!("indirect_call({})", export.arguments);
            let source =
                format!("{import}for indirect_call in [bound_call, 0]\n    {call}\n    break\n");
            let ir = compile(&source);
            let IrStatementKind::For { iterable, body, .. } = &ir.body[1].kind else {
                unreachable!();
            };
            let IrExpressionKind::Array { elements } = &iterable.kind else {
                unreachable!();
            };
            let (expected, ..) = contract(export);
            assert!(
                matches!(&elements[0].ty, IrType::Function { return_type, .. } if **return_type == expected),
                "{source}\n{iterable:?}"
            );
            let value = expression(&body[0]);
            assert_eq!(value.span, exact_span(&source, &call));
            assert_eq!(value.ty, IrType::Dynamic, "{source}\n{value:?}");
            let tac = xiao_bytecode::lower_program(&ir);
            let entry = &tac.functions[0];
            let dynamic = instructions(entry)
                .find(|instruction| {
                    instruction.span == value.span
                        && matches!(instruction.op, TacOp::CallDynamic { .. })
                })
                .unwrap();
            assert_eq!(
                entry.categories.get(dynamic.dst.unwrap()),
                RegisterClass::Dynamic
            );
            round_trip(
                &format!("{prefix}.{module}.{}.dynamic", export.name),
                &source,
                &ir,
                &tac,
            );
        }
    }
}

/// 只擦除实参类型时，调用结果仍保留公开签名中的类型。
fn check_dynamic_arguments(prefix: &str) {
    let loader = standard_library_module_loader();
    for &(module, exports) in MODULES {
        for export in exports
            .iter()
            .filter(|export| !export.parameters.is_empty())
        {
            let import = public_import(prefix, module, export, "bound_call");
            let mut values = sample_arguments(export);
            let last = values.last_mut().unwrap();
            let valid = *last;
            *last = "item";
            let call = format!("bound_call({})", values.join(", "));
            let source = format!("{import}for item in [123456, {valid}]\n    {call}\n    break\n");
            let ir = compile(&source);
            let IrStatementKind::For { body, .. } = &ir.body[1].kind else {
                unreachable!();
            };
            let value = expression(&body[0]);
            let IrExpressionKind::Call { arguments, .. } = &value.kind else {
                unreachable!();
            };
            let (expected, ..) = contract(export);
            assert_eq!(value.ty, expected, "{source}");
            assert_eq!(value.span, exact_span(&source, &call));
            assert_eq!(
                arguments.last().unwrap().value.ty,
                IrType::Dynamic,
                "{source}"
            );

            let tac = xiao_bytecode::lower_program(&ir);
            let entry = &tac.functions[0];
            let instruction = instructions(entry)
                .find(|instruction| {
                    instruction.span == value.span
                        && matches!(instruction.op, TacOp::CallDynamic { .. })
                })
                .unwrap();
            let TacOp::CallDynamic { arguments, .. } = &instruction.op else {
                unreachable!();
            };
            assert_eq!(
                entry.categories.get(arguments.last().unwrap().value),
                RegisterClass::Dynamic,
                "{source}"
            );
            assert_eq!(
                entry.categories.get(instruction.dst.unwrap()),
                register_class(&expected),
                "{source}"
            );
            let outcome = run_request(&RunRequest::new(&ir, &tac).with_module_loader(&loader));
            assert_eq!(
                outcome.result.error_code(),
                Some("X06-RUNTIME-002"),
                "{source}\n{outcome:?}"
            );
            let report = outcome.report.unwrap();
            assert!(
                report.stack.iter().any(|frame| frame
                    .span
                    .is_some_and(|span| IrSpan::new(span.start(), span.end()) == value.span)),
                "{source}\n{report:?}"
            );
            println!(
                "B3-6B 动态实参={prefix}.{module}.{} 错误={} 调用区间={:?} IR={expected:?} 槽={:?}",
                export.name,
                report.code,
                value.span,
                register_class(&expected)
            );
        }
    }
}

/// 用已拥有的字符串核对同 Runtime 共享传递及跨 Runtime 拒绝。
fn check_shared_mut() {
    let source = concat!(
        "from std.concurrent import current_runtime, runtime_create, shared_mut, spawn\n",
        "from stdlib.time import format_utc\n",
        "def worker(shared_mut<str> payload) -> int\n",
        "    return 1\n",
        "stamp = format_utc(0, \"ms\")\n",
        "payload = shared_mut(stamp)\n",
        "rt = current_runtime()\n",
        "handle = spawn(rt, worker, payload)\n",
    );
    let ir = compile(source);
    let [fact] = ir.ownership.cross_thread_facts.as_slice() else {
        panic!("{:?}", ir.ownership.cross_thread_facts);
    };
    let [transfer] = ir.ownership.boundary_transfers.as_slice() else {
        panic!("{:?}", ir.ownership.boundary_transfers);
    };
    let span = exact_span(source, "spawn(rt, worker, payload)");
    let value = ir
        .ownership
        .values
        .iter()
        .find(|value| value.id == fact.value)
        .unwrap();
    assert_eq!(value.ty, Some(IrType::shared_mut(scalar("str"))));
    assert_eq!(fact.span, span);
    assert!(fact.thread_boundary && fact.task_boundary, "{fact:?}");
    assert_ne!(fact.runtime_id, 0);
    assert_eq!(fact.source_runtime_id, Some(fact.runtime_id));
    assert_eq!(
        (transfer.runtime_id, transfer.span),
        (fact.runtime_id, span)
    );
    assert_eq!(transfer.parameters, [fact.value]);
    assert_eq!(transfer.cleanup_order, [fact.value]);
    assert_eq!(transfer.copy_kind, "deep_copy");

    let across = source.replace("rt = current_runtime()", "rt = runtime_create()");
    check_diagnostic(
        &across,
        "X06-LIFETIME-008",
        "x06.lifetime.runtime_boundary",
        exact_span(&across, "spawn(rt, worker, payload)"),
    );
    println!(
        "B3-6B shared_mut 同 Runtime 来源={} 目标={} 调用区间={span:?} 跨 Runtime=X06-LIFETIME-008",
        fact.runtime_id, transfer.runtime_id
    );
}

/// 对账保留编号，并让生产验证器在用户指令执行前拒绝未知号和墓碑。
fn check_intrinsic_rejections() {
    for id in 126..136 {
        assert_eq!(by_id(IntrinsicId::new(id).unwrap()), None);
    }
    let tombstone = by_id(IntrinsicId::new(100).unwrap()).unwrap();
    assert_eq!(
        (tombstone.public_name, tombstone.status),
        ("__reserved_100", DeclarationStatus::Tombstone)
    );
    let source = format!("from std.time import utc_now\n{USER_PRINT}os_time_utc_now(\"ms\")\n");
    let ir = compile(&source);
    let original = xiao_bytecode::lower_program(&ir);
    verify_production(&ir, &original).unwrap();
    for id in [126, 100] {
        let mut tac = original.clone();
        let signature_id = tac.signatures.intern(CallSig::intrinsic(id));
        let call_span = exact_span(&source, "os_time_utc_now(\"ms\")");
        let call = tac.functions[0]
            .blocks
            .iter_mut()
            .flat_map(|block| &mut block.instructions)
            .find(|instruction| {
                instruction.span == call_span && matches!(instruction.op, TacOp::Call { .. })
            })
            .unwrap();
        let TacOp::Call { signature, .. } = &mut call.op else {
            unreachable!()
        };
        assert_eq!(
            original.signatures.get(*signature).unwrap().intrinsic_id(),
            Some(49)
        );
        *signature = signature_id;
        let error = verify_production(&ir, &tac).unwrap_err();
        assert_eq!(error.code, "X09-BYTECODE-002");
        assert_eq!(error.path, "program");
        assert_eq!(
            error.message,
            format!(
                "signatures[{}]: 未知或已废弃的 intrinsic ID {id}",
                signature_id.get()
            )
        );
        let loader = standard_library_module_loader();
        let result = run_request(&RunRequest::new(&ir, &tac).with_module_loader(&loader));
        assert!(
            matches!(result.result, RunResult::Fatal(ref error) if error.code() == "X07-FATAL-006")
        );
        assert!(
            matches!(result.events.as_slice(), [VmEvent::FatalRaised { code }, VmEvent::Metrics { instructions: 0, .. }] if code == "X07-FATAL-006"),
            "{result:?}"
        );
        assert_eq!(result.dropped_events, 0);
        println!(
            "B3-6B 编号拒绝={id} 验证={} VM=X07-FATAL-006 输出=0 加载=0",
            error.code
        );
    }
}
