//! N0-A 静态标量降低规格。

use xiao_codegen_llvm::{
    CodegenError, CodegenOptions, EntryObservation, NativeBuild, TargetDescription, Toolchain,
    lower_program,
};
use xiao_ir::{
    IrElifBranch, IrEntryMode, IrExpression, IrExpressionKind, IrName, IrParameter, IrProgram,
    IrSpan, IrStatement, IrStatementKind, IrType,
};

/// 返回测试用的最小有效源码区间。
fn span() -> IrSpan {
    IrSpan::new(0, 1)
}

/// 构造未加反引号的测试名称。
fn name(text: &str) -> IrName {
    IrName {
        text: text.to_owned(),
        backticked: false,
        span: span(),
    }
}

/// 构造一个固定宽度标量类型。
fn scalar(text: &str) -> IrType {
    IrType::Scalar {
        name: text.to_owned(),
    }
}

/// 读取环境依赖原生测试使用的固定目标三元组。
fn configured_native_target() -> TargetDescription {
    let configured_triple = std::env::var("XIAO_TARGET_TRIPLE")
        .expect("显式运行 --ignored 时 XIAO_TARGET_TRIPLE 必须已设置；准备方式见 10D §4");
    let target = TargetDescription::host();
    assert_eq!(
        configured_triple, target.triple,
        "XIAO_TARGET_TRIPLE 必须与当前 Rust 编译目标一致"
    );
    target
}

/// 构造带类型和文本的测试字面量。
fn literal(ty: &str, text: &str) -> IrExpression {
    IrExpression {
        kind: IrExpressionKind::Literal {
            literal: ty.to_owned(),
            text: text.to_owned(),
        },
        ty: scalar(ty),
        span: span(),
    }
}

/// 用脚本入口包装测试语句。
fn simple_program(body: Vec<IrStatement>) -> IrProgram {
    IrProgram::new(IrEntryMode::Script, body, span())
}

/// 构造一个简单名称赋值语句。
fn assignment(target: &str, value: IrExpression) -> IrStatement {
    IrStatement {
        kind: IrStatementKind::Assignment {
            target: name(target),
            value,
        },
        span: span(),
        leading_docs: Vec::new(),
    }
}

/// 构造用于原生编译 smoke test 的加法程序。
fn compile_scalar_program() -> IrProgram {
    let add = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "+".to_owned(),
            left: Box::new(literal("int", "1")),
            right: Box::new(literal("int", "2")),
        },
        ty: scalar("int"),
        span: span(),
    };
    simple_program(vec![assignment("value", add)])
}

/// 构造一个运行时会溢出的 checked `int` 加法程序。
fn compile_overflow_program() -> IrProgram {
    let overflow = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "+".to_owned(),
            left: Box::new(literal("int", &i64::MAX.to_string())),
            right: Box::new(literal("int", "1")),
        },
        ty: scalar("int"),
        span: span(),
    };
    simple_program(vec![assignment("value", overflow)])
}

/// 构造不包含失败检查的纯静态标量程序。
fn compile_plain_static_program() -> IrProgram {
    simple_program(vec![assignment("value", literal("bool", "true"))])
}

/// 构造一个固定宽度数值二元运算函数，并用给定边界参数调用它。
fn numeric_binary_program(operator: &str, ty: &str, left: &str, right: &str) -> IrProgram {
    let parameter_types = vec![scalar(ty), scalar(ty)];
    let left_expression = IrExpression {
        kind: IrExpressionKind::Name { name: name("left") },
        ty: scalar(ty),
        span: span(),
    };
    let right_expression = IrExpression {
        kind: IrExpressionKind::Name {
            name: name("right"),
        },
        ty: scalar(ty),
        span: span(),
    };
    let value = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: operator.to_owned(),
            left: Box::new(left_expression),
            right: Box::new(right_expression),
        },
        ty: scalar(ty),
        span: span(),
    };
    let function = IrStatement {
        kind: IrStatementKind::Function {
            name: name("compute"),
            parameters: ["left", "right"]
                .into_iter()
                .zip(parameter_types.iter())
                .map(|(parameter, ty)| IrParameter {
                    name: name(parameter),
                    kind: "positional".to_owned(),
                    ty: ty.clone(),
                    default: None,
                    span: span(),
                })
                .collect(),
            return_type: scalar(ty),
            body: vec![IrStatement {
                kind: IrStatementKind::Return { value: Some(value) },
                span: span(),
                leading_docs: Vec::new(),
            }],
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let callee = IrExpression {
        kind: IrExpressionKind::Name {
            name: name("compute"),
        },
        ty: IrType::Function {
            parameters: parameter_types,
            return_type: Box::new(scalar(ty)),
        },
        span: span(),
    };
    let call = IrExpression {
        kind: IrExpressionKind::Call {
            callee: Box::new(callee),
            arguments: [left, right]
                .into_iter()
                .map(|value| xiao_ir::IrCallArgument {
                    kind: "positional".to_owned(),
                    name: None,
                    value: literal(ty, value),
                    span: span(),
                })
                .collect(),
        },
        ty: scalar(ty),
        span: span(),
    };
    simple_program(vec![
        function,
        IrStatement {
            kind: IrStatementKind::Expression { value: call },
            span: span(),
            leading_docs: Vec::new(),
        },
    ])
}

/// 构造从指定整数/浮点来源窄化到目标标量的函数调用。
fn narrowing_program(source_type: &str, target_type: &str, value: &str) -> IrProgram {
    let parameter_type = scalar(source_type);
    let parameter = IrExpression {
        kind: IrExpressionKind::Name {
            name: name("value"),
        },
        ty: parameter_type.clone(),
        span: span(),
    };
    let function = IrStatement {
        kind: IrStatementKind::Function {
            name: name("narrow"),
            parameters: vec![IrParameter {
                name: name("value"),
                kind: "positional".to_owned(),
                ty: parameter_type.clone(),
                default: None,
                span: span(),
            }],
            return_type: scalar(target_type),
            body: vec![IrStatement {
                kind: IrStatementKind::Return {
                    value: Some(parameter),
                },
                span: span(),
                leading_docs: Vec::new(),
            }],
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let call = IrExpression {
        kind: IrExpressionKind::Call {
            callee: Box::new(IrExpression {
                kind: IrExpressionKind::Name {
                    name: name("narrow"),
                },
                ty: IrType::Function {
                    parameters: vec![parameter_type],
                    return_type: Box::new(scalar(target_type)),
                },
                span: span(),
            }),
            arguments: vec![xiao_ir::IrCallArgument {
                kind: "positional".to_owned(),
                name: None,
                value: literal(source_type, value),
                span: span(),
            }],
        },
        ty: scalar(target_type),
        span: span(),
    };
    simple_program(vec![
        function,
        IrStatement {
            kind: IrStatementKind::Expression { value: call },
            span: span(),
            leading_docs: Vec::new(),
        },
    ])
}

#[test]
/// 调试入口必须先调用原生启动 shim，再进入用户入口。
fn debug_startup_shim_precedes_user_entry() {
    let options = CodegenOptions::for_target(TargetDescription::windows_x86_64())
        .with_debug_startup("xiao-diagnostics.exe");
    let module = lower_program(&compile_scalar_program(), &options).expect("应生成调试 IR");
    let main = module
        .text
        .split("define i32 @main() {")
        .nth(1)
        .expect("main");
    let startup = main
        .find("call i32 @xiao_native_debug_start()")
        .expect("启动 shim");
    let user = main.find("call void @xiao_entry()").expect("用户入口");
    assert!(startup < user, "启动 shim 必须位于用户入口之前");
}

#[test]
/// 普通静态产物不得携带调试启动调用或尝试自动开窗。
fn ordinary_static_artifact_does_not_activate_diagnostics() {
    let module = lower_program(&compile_scalar_program(), &CodegenOptions::default())
        .expect("应生成普通静态 IR");
    assert!(!module.text.contains("xiao_native_debug_start"));
    assert!(!module.text.contains("xiao_runtime_diagnostic_"));
}

#[test]
/// 同一前端 IR 应生成固定宽度标量、函数和入口。
fn lowers_scalar_calls_and_control_flow() {
    let total_name = || IrExpression {
        kind: IrExpressionKind::Name {
            name: name("total"),
        },
        ty: scalar("int"),
        span: span(),
    };
    let limit_name = || IrExpression {
        kind: IrExpressionKind::Name {
            name: name("limit"),
        },
        ty: scalar("int"),
        span: span(),
    };
    let condition = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "!=".to_owned(),
            left: Box::new(total_name()),
            right: Box::new(limit_name()),
        },
        ty: scalar("bool"),
        span: span(),
    };
    let increment = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "+".to_owned(),
            left: Box::new(total_name()),
            right: Box::new(literal("int", "1")),
        },
        ty: scalar("int"),
        span: span(),
    };
    let function = IrStatement {
        kind: IrStatementKind::Function {
            name: name("count"),
            parameters: vec![IrParameter {
                name: name("limit"),
                kind: "positional".to_owned(),
                ty: scalar("int"),
                default: None,
                span: span(),
            }],
            return_type: scalar("int"),
            body: vec![
                IrStatement {
                    kind: IrStatementKind::Declaration {
                        target: name("total"),
                        declared_type: scalar("int"),
                        constraint_path: None,
                        value: Some(literal("int", "0")),
                    },
                    span: span(),
                    leading_docs: Vec::new(),
                },
                IrStatement {
                    kind: IrStatementKind::While {
                        condition,
                        body: vec![assignment("total", increment)],
                    },
                    span: span(),
                    leading_docs: Vec::new(),
                },
                IrStatement {
                    kind: IrStatementKind::Return {
                        value: Some(total_name()),
                    },
                    span: span(),
                    leading_docs: Vec::new(),
                },
            ],
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let call = IrExpression {
        kind: IrExpressionKind::Call {
            callee: Box::new(IrExpression {
                kind: IrExpressionKind::Name {
                    name: name("count"),
                },
                ty: IrType::Function {
                    parameters: vec![scalar("int")],
                    return_type: Box::new(scalar("int")),
                },
                span: span(),
            }),
            arguments: vec![xiao_ir::IrCallArgument {
                kind: "positional".to_owned(),
                name: None,
                value: literal("int", "3"),
                span: span(),
            }],
        },
        ty: scalar("int"),
        span: span(),
    };
    let program = simple_program(vec![function, assignment("result", call)]);
    let module = lower_program(
        &program,
        &CodegenOptions::for_target(TargetDescription::linux_x86_64()),
    )
    .expect("降低");
    assert!(module.text.contains("define i64 @xiao_fn_0_count"));
    assert!(module.text.contains("define void @xiao_entry"));
    assert!(module.text.contains("define i32 @main"));
    assert!(module.text.contains("llvm.sadd.with.overflow.i64"));
    assert!(module.uses_runtime);
    assert!(module.text.contains("xiao_runtime_error_raise_numeric"));
    if let Some(clang) = std::env::var_os("XIAO_CLANG") {
        let toolchain = Toolchain::new(clang);
        NativeBuild::new()
            .validate_llvm(&module.text, &TargetDescription::linux_x86_64(), &toolchain)
            .expect("LLVM 应接受控制流模块");
    }
}

#[test]
/// 溢出路径必须进入统一可恢复错误报告，而不能生成裸回绕算术或非法指令。
fn emits_checked_integer_arithmetic() {
    let program = compile_scalar_program();
    let module = lower_program(&program, &CodegenOptions::default()).expect("降低");
    assert!(module.text.contains("llvm.sadd.with.overflow.i64"));
    assert!(module.text.contains("xiao_runtime_error_raise_numeric"));
    assert!(module.text.contains("i32 0"), "溢出必须映射到数值错误类别");
    assert!(
        module
            .text
            .contains("int \\E8\\BF\\90\\E7\\AE\\97\\E6\\BA\\A2\\E5\\87\\BA")
    );
    assert!(!module.text.contains("call void @llvm.trap()"));
}

#[test]
/// 32/64 位浮点和 bool 标量使用独立 LLVM 类型，并检查非有限结果。
fn lowers_float_and_bool_scalars() {
    let float_add = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "+".to_owned(),
            left: Box::new(literal("float", "1.5")),
            right: Box::new(literal("float", "2.5")),
        },
        ty: scalar("float"),
        span: span(),
    };
    let program = simple_program(vec![
        assignment("value", float_add),
        assignment("flag", literal("bool", "true")),
    ]);
    let module = lower_program(&program, &CodegenOptions::default()).expect("降低");
    assert!(module.text.contains("fadd double"));
    assert!(module.text.contains("fcmp ord double"));
    assert!(module.text.contains("store i1 true"));
    if let Some(clang) = std::env::var_os("XIAO_CLANG") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new(clang),
            )
            .expect("LLVM 应接受浮点模块");
    }
}

#[test]
/// 布尔相等比较属于共享标量语义，直接映射为 `icmp` 而不引入 Runtime。
fn lowers_boolean_equality() {
    let equality = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "==".to_owned(),
            left: Box::new(literal("bool", "true")),
            right: Box::new(literal("bool", "false")),
        },
        ty: scalar("bool"),
        span: span(),
    };
    let module = lower_program(
        &simple_program(vec![assignment("value", equality)]),
        &CodegenOptions::default(),
    )
    .expect("布尔相等比较应降低");
    assert!(module.text.contains("icmp eq i1 true, false"));
    assert!(!module.uses_runtime);
    if let Some(clang) = std::env::var_os("XIAO_CLANG") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new(clang),
            )
            .expect("LLVM 应接受布尔相等比较");
    }
}

#[test]
/// 显式窄宽度声明决定局部槽类型，并对初始化值执行受检窄化。
fn respects_declared_scalar_width() {
    let declaration = IrStatement {
        kind: IrStatementKind::Declaration {
            target: name("small"),
            declared_type: scalar("sint"),
            constraint_path: None,
            value: Some(literal("int", "7")),
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let module = lower_program(
        &simple_program(vec![declaration, assignment("small", literal("int", "8"))]),
        &CodegenOptions::default(),
    )
    .expect("显式 sint 声明应降低");
    assert!(module.text.contains("alloca i32"));
    assert!(module.text.contains("trunc i64 7 to i32"));
    if let Some(clang) = std::env::var_os("XIAO_CLANG") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new(clang),
            )
            .expect("LLVM 应接受显式窄化");
    }
}

#[test]
/// Float幂改接共享cmath C ABI，保留两实参/独立out并能通过真实汇编器验证。
fn lowers_float_power_with_valid_intrinsic_signature() {
    let power = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "**".to_owned(),
            left: Box::new(literal("float", "2.0")),
            right: Box::new(literal("float", "3.0")),
        },
        ty: scalar("float"),
        span: span(),
    };
    let program = simple_program(vec![assignment("value", power)]);
    let module = lower_program(&program, &CodegenOptions::default()).expect("降低");
    assert!(
        module
            .text
            .contains("declare i32 @xiao_runtime_cmath_pow(ptr, ptr, ptr)")
    );
    assert!(module.uses_runtime);
    assert!(!module.text.contains("llvm.pow.f64"));
    assert!(!module.text.contains("double double"));
    if let Some(llvm_as) = std::env::var_os("XIAO_LLVM_AS") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new("unused").with_llvm_as(llvm_as),
            )
            .expect("llvm-as 应接受浮点幂模块");
    }
}

#[test]
/// 顶层常量整数幂必须沿受检整数乘法路径降低，而不是误报动态整数幂。
fn lowers_constant_integer_power_with_checked_multiplication() {
    let power = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "**".to_owned(),
            left: Box::new(literal("int", "2")),
            right: Box::new(literal("int", "3")),
        },
        ty: scalar("int"),
        span: span(),
    };
    let module = lower_program(
        &simple_program(vec![assignment("value", power)]),
        &CodegenOptions::default(),
    )
    .expect("常量整数幂应降低");
    assert!(module.text.contains("llvm.smul.with.overflow.i64"));
    assert!(!module.text.contains("动态整数幂"));
    if let Some(llvm_as) = std::env::var_os("XIAO_LLVM_AS") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new("unused").with_llvm_as(llvm_as),
            )
            .expect("llvm-as 应接受常量整数幂模块");
    }
}

#[test]
/// N0-B 把字符串值切到稳定 ABI，同时保留可解释的 Runtime 组件清单。
fn lowers_runtime_values_with_abi() {
    let string_program = simple_program(vec![assignment(
        "value",
        IrExpression {
            kind: IrExpressionKind::Literal {
                literal: "str".to_owned(),
                text: "\"heap\"".to_owned(),
            },
            ty: scalar("str"),
            span: span(),
        },
    )]);
    let module = lower_program(&string_program, &CodegenOptions::default()).expect("动态值应降低");
    assert!(module.uses_runtime);
    assert!(module.text.contains("@xiao_runtime_string_new"));
    assert!(module.text.contains("@xiao_runtime_value_str"));
    assert!(
        module
            .runtime_components
            .iter()
            .any(|component| component == "value")
    );
    assert!(
        !module
            .runtime_components
            .iter()
            .any(|component| component == "containers")
    );
}

#[test]
/// 静态数值错误路径仅登记发射的 Runtime 组件，不声明容器或表组件。
fn static_runtime_components_follow_emitted_symbols() {
    let module = lower_program(&compile_overflow_program(), &CodegenOptions::default())
        .expect("静态数值错误应降低");
    assert!(module.uses_runtime);
    assert_eq!(module.runtime_components, vec!["value"]);
}

#[test]
/// 固定参数接受合法命名绑定，展开实参和未知关键字仍明确拒绝。
fn accepts_fixed_named_and_rejects_expanded_arguments() {
    let function = IrStatement {
        kind: IrStatementKind::Function {
            name: name("identity"),
            parameters: vec![IrParameter {
                name: name("value"),
                kind: "positional".to_owned(),
                ty: scalar("int"),
                default: None,
                span: span(),
            }],
            return_type: scalar("int"),
            body: vec![IrStatement {
                kind: IrStatementKind::Return {
                    value: Some(literal("int", "1")),
                },
                span: span(),
                leading_docs: Vec::new(),
            }],
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let call = IrExpression {
        kind: IrExpressionKind::Call {
            callee: Box::new(IrExpression {
                kind: IrExpressionKind::Name {
                    name: name("identity"),
                },
                ty: IrType::Function {
                    parameters: vec![scalar("int")],
                    return_type: Box::new(scalar("int")),
                },
                span: span(),
            }),
            arguments: vec![xiao_ir::IrCallArgument {
                kind: "keyword".to_owned(),
                name: Some(name("value")),
                value: literal("int", "1"),
                span: span(),
            }],
        },
        ty: scalar("int"),
        span: span(),
    };
    let program = simple_program(vec![function, assignment("result", call)]);
    let module = lower_program(&program, &CodegenOptions::default()).expect("固定命名绑定应降低");
    assert!(module.text.contains("call i64 @xiao_fn_0_identity(i64 1)"));
    for kind in ["star", "keyword_star", "unknown"] {
        let mut bad = program.clone();
        let IrStatementKind::Assignment { value, .. } = &mut bad.body[1].kind else {
            panic!("调用赋值");
        };
        let IrExpressionKind::Call { arguments, .. } = &mut value.kind else {
            panic!("调用表达式");
        };
        if kind == "unknown" {
            arguments[0].name = Some(name("missing"));
        } else {
            arguments[0].kind = kind.to_owned();
            arguments[0].name = None;
        }
        let error =
            lower_program(&bad, &CodegenOptions::default()).expect_err("展开或未知名称应拒绝");
        assert!(matches!(error, CodegenError::Unsupported { .. }));
    }
}

#[test]
/// 逻辑运算必须走短路控制流；身份运算只允许由类型层拒绝。
fn lowers_logical_and_rejects_identity_in_raw_ir() {
    for operator in ["and", "or"] {
        let expression = IrExpression {
            kind: IrExpressionKind::Binary {
                operator: operator.to_owned(),
                left: Box::new(literal("bool", "true")),
                right: Box::new(literal("bool", "false")),
            },
            ty: scalar("bool"),
            span: span(),
        };
        let module = lower_program(
            &simple_program(vec![assignment("value", expression)]),
            &CodegenOptions::default(),
        )
        .expect("逻辑运算应降低");
        assert!(module.text.contains("logical.merge"), "{operator}");
        if let Some(llvm_as) = std::env::var_os("XIAO_LLVM_AS") {
            NativeBuild::new()
                .validate_llvm(
                    &module.text,
                    &TargetDescription::host(),
                    &Toolchain::new("unused").with_llvm_as(llvm_as),
                )
                .unwrap_or_else(|error| panic!("{operator} LLVM 校验失败：{error}"));
        }
    }
    for operator in ["is", "is not"] {
        let expression = IrExpression {
            kind: IrExpressionKind::Binary {
                operator: operator.to_owned(),
                left: Box::new(literal("bool", "true")),
                right: Box::new(literal("bool", "false")),
            },
            ty: scalar("bool"),
            span: span(),
        };
        let error = lower_program(
            &simple_program(vec![assignment("value", expression)]),
            &CodegenOptions::default(),
        )
        .expect_err("原始 IR 中的身份运算必须拒绝");
        assert!(
            matches!(error, CodegenError::Unsupported { .. }),
            "{operator}"
        );
    }
}

#[test]
/// 整数除法按类型阶段规则提升到对应浮点宽度，而不是被误报为整数 `/`。
fn lowers_integer_division_to_float() {
    let expression = IrExpression {
        kind: IrExpressionKind::Binary {
            operator: "/".to_owned(),
            left: Box::new(literal("int", "5")),
            right: Box::new(literal("int", "2")),
        },
        ty: scalar("float"),
        span: span(),
    };
    let module = lower_program(
        &simple_program(vec![assignment("value", expression)]),
        &CodegenOptions::default(),
    )
    .expect("整数除法应降低");
    assert!(module.text.contains("fdiv double"));
    if let Some(clang) = std::env::var_os("XIAO_CLANG") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new(clang),
            )
            .expect("LLVM 应接受整数提升后的除法");
    }
}

#[test]
/// `elif` 的最终假路径必须有终结跳转，避免生成 llvm-as 无法接受的空基本块。
fn emits_terminated_elif_false_path() {
    let condition = IrExpression {
        kind: IrExpressionKind::Name { name: name("flag") },
        ty: scalar("bool"),
        span: span(),
    };
    let function = IrStatement {
        kind: IrStatementKind::Function {
            name: name("choose"),
            parameters: vec![IrParameter {
                name: name("flag"),
                kind: "positional".to_owned(),
                ty: scalar("bool"),
                default: None,
                span: span(),
            }],
            return_type: scalar("int"),
            body: vec![IrStatement {
                kind: IrStatementKind::If {
                    condition,
                    body: vec![IrStatement {
                        kind: IrStatementKind::Return {
                            value: Some(literal("int", "1")),
                        },
                        span: span(),
                        leading_docs: Vec::new(),
                    }],
                    elif_branches: vec![IrElifBranch {
                        condition: literal("bool", "false"),
                        body: vec![IrStatement {
                            kind: IrStatementKind::Return {
                                value: Some(literal("int", "2")),
                            },
                            span: span(),
                            leading_docs: Vec::new(),
                        }],
                        span: span(),
                    }],
                    else_body: None,
                },
                span: span(),
                leading_docs: Vec::new(),
            }],
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let module = lower_program(&simple_program(vec![function]), &CodegenOptions::default())
        .expect("elif 应降低");
    if let Some(clang) = std::env::var_os("XIAO_CLANG") {
        NativeBuild::new()
            .validate_llvm(
                &module.text,
                &TargetDescription::host(),
                &Toolchain::new(clang),
            )
            .expect("LLVM 应接受所有 elif 基本块");
    }
}

#[test]
/// 外部工具路径由调用方注入；缺失工具会返回稳定的结构化错误。
fn missing_toolchain_is_structured() {
    let program = compile_scalar_program();
    let root = std::env::temp_dir().join(format!("xiao-n0-a-missing-{}", std::process::id()));
    let output = root.join("missing.exe");
    let ir_output = root.join("missing.ll");
    let _ = std::fs::remove_dir_all(&root);
    let request = xiao_codegen_llvm::BuildRequest::new(
        program,
        TargetDescription::new(
            "x86_64-w64-windows-gnu",
            64,
            xiao_codegen_llvm::Endian::Little,
            xiao_codegen_llvm::ObjectFormat::Coff,
        )
        .expect("目标"),
        Toolchain::new("xiao-clang-that-does-not-exist"),
        &output,
    )
    .with_llvm_ir_output(&ir_output);
    let error = NativeBuild::new()
        .build(&request)
        .expect_err("应报告工具缺失");
    assert!(matches!(error, CodegenError::ToolchainUnavailable { .. }));
    assert!(!output.exists(), "失败构建不能留下原生半成品");
    assert!(!ir_output.exists(), "失败构建不能提前提交 LLVM 半成品");
}

#[test]
/// 入口观察策略属于测试驱动器选项，不改变默认零 Runtime 模块形态。
fn entry_observation_is_explicit() {
    let program = simple_program(vec![assignment("value", literal("bool", "true"))]);
    let options = CodegenOptions::default().with_entry_observation(EntryObservation::ExitCode);
    let module = lower_program(&program, &options).expect("降低");
    assert!(module.text.contains("define i32 @main"));
    assert!(!module.uses_runtime);
}

#[test]
#[ignore = "需要 XIAO_CLANG 与 XIAO_TARGET_TRIPLE；准备方式见 10D §4"]
/// 入口观察值必须来自实际执行的分支，而不是降低顺序中的最后一个赋值。
fn optional_entry_observation_tracks_runtime_branch() {
    let clang = std::env::var_os("XIAO_CLANG")
        .expect("显式运行 --ignored 时 XIAO_CLANG 必须已设置；准备方式见 10D §4");
    let branch = IrStatement {
        kind: IrStatementKind::If {
            condition: literal("bool", "true"),
            body: vec![assignment("value", literal("int", "7"))],
            elif_branches: Vec::new(),
            else_body: Some(vec![assignment("value", literal("int", "2"))]),
        },
        span: span(),
        leading_docs: Vec::new(),
    };
    let target = configured_native_target();
    let options = CodegenOptions::for_target(target.clone())
        .with_entry_observation(EntryObservation::ExitCode);
    let request = xiao_codegen_llvm::BuildRequest::new(
        simple_program(vec![branch]),
        target,
        Toolchain::new(clang),
        std::env::temp_dir().join(format!("xiao-n0-a-observe-{}.exe", std::process::id())),
    )
    .with_options(options);
    let artifact = NativeBuild::new().build(&request).expect("构建");
    let run = xiao_codegen_llvm::NativeRun::new(&artifact)
        .run()
        .expect("启动");
    assert_eq!(run.status, Some(7), "stderr: {}", run.stderr);
    let _ = std::fs::remove_file(artifact.executable);
}

#[test]
#[ignore = "需要 XIAO_CLANG（可选 XIAO_LLVM_AS）与 XIAO_TARGET_TRIPLE；准备方式见 10D §4"]
/// 在调用方显式提供 LLVM 工具链时，生成文本必须能验证、链接并启动。
fn optional_real_llvm_round_trip() {
    let clang = std::env::var_os("XIAO_CLANG")
        .expect("显式运行 --ignored 时 XIAO_CLANG 必须已设置；准备方式见 10D §4");
    let llvm_as = std::env::var_os("XIAO_LLVM_AS");
    let root = std::env::temp_dir().join(format!("xiao-n0-a-{}", std::process::id()));
    let output = root.join(if cfg!(windows) {
        "scalar.exe"
    } else {
        "scalar"
    });
    let ir_path = root.join("scalar.ll");
    let mut toolchain = Toolchain::new(clang);
    if let Some(llvm_as) = llvm_as {
        toolchain = toolchain.with_llvm_as(llvm_as);
    }
    let target = configured_native_target();
    let request = xiao_codegen_llvm::BuildRequest::new(
        compile_plain_static_program(),
        target.clone(),
        toolchain.clone(),
        &output,
    )
    .with_llvm_ir_output(&ir_path);
    let artifact = NativeBuild::new().build(&request).expect("LLVM 构建");
    assert!(artifact.executable.exists());
    assert_eq!(artifact.optimization_level, 0);
    assert_eq!(artifact.module.optimization_level, 0);
    assert!(!artifact.module.uses_runtime);
    assert!(artifact.module.runtime_components.is_empty());
    assert!(artifact.artifact_runtime.declared_components.is_empty());
    assert!(artifact.artifact_runtime.observed_components.is_empty());
    assert!(artifact.artifact_runtime.runtime_symbols.is_empty());
    assert!(artifact.artifact_runtime.diagnostic_symbols.is_empty());
    let run = xiao_codegen_llvm::NativeRun::new(&artifact)
        .run()
        .expect("启动");
    assert_eq!(run.status, Some(0), "stderr: {}", run.stderr);

    let debug_output = root.join(if cfg!(windows) {
        "scalar-debug.exe"
    } else {
        "scalar-debug"
    });
    let debug_options = xiao_codegen_llvm::CodegenOptions::for_target(target.clone())
        .with_debug_startup("xiao-diagnostics.exe");
    let debug_request = xiao_codegen_llvm::BuildRequest::new(
        compile_plain_static_program(),
        target,
        toolchain,
        &debug_output,
    )
    .with_options(debug_options);
    let debug_artifact = NativeBuild::new()
        .build(&debug_request)
        .expect("调试原生构建应保留启动符号证据");
    assert!(
        debug_artifact
            .artifact_runtime
            .diagnostic_symbols
            .iter()
            .any(|symbol| symbol == "xiao_native_debug_start")
    );
    let _ = std::fs::remove_dir_all(root);
}

#[test]
#[ignore = "需要 XIAO_CLANG；准备方式见 10D §4"]
/// LLVM 语法损坏时，验证器必须拒绝文本而不是继续链接。
fn optional_corrupt_llvm_is_rejected() {
    let clang = std::env::var_os("XIAO_CLANG")
        .expect("显式运行 --ignored 时 XIAO_CLANG 必须已设置；准备方式见 10D §4");
    let toolchain = Toolchain::new(clang);
    let error = NativeBuild::new()
        .validate_llvm(
            "define i32 @broken( {",
            &TargetDescription::host(),
            &toolchain,
        )
        .expect_err("损坏 IR 应拒绝");
    assert!(matches!(error, CodegenError::ToolchainFailed { .. }));
}

#[test]
#[ignore = "需要 XIAO_CLANG、XIAO_RUNTIME_LIBRARY 与 XIAO_TARGET_TRIPLE；准备方式见 10D §4"]
/// 真实静态溢出必须返回 Runtime 可恢复错误、稳定 span 与退出码，而不是平台非法指令。
fn optional_static_overflow_uses_recoverable_runtime_report() {
    let clang = std::env::var_os("XIAO_CLANG").expect("XIAO_CLANG");
    let runtime = std::path::PathBuf::from(
        std::env::var_os("XIAO_RUNTIME_LIBRARY").expect("XIAO_RUNTIME_LIBRARY"),
    );
    assert!(runtime.is_file(), "Runtime staticlib 必须存在");
    let target = configured_native_target();
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let toolchain = Toolchain::new(clang)
        .with_runtime_library(&runtime)
        .probe_native_static_libraries(rustc, &target)
        .expect("Runtime 原生库清单")
        .probe_versions()
        .expect("工具版本");
    let output = std::env::temp_dir().join(format!(
        "xiao-n0-a-static-overflow-{}.exe",
        std::process::id()
    ));
    let artifact = NativeBuild::new()
        .build(&xiao_codegen_llvm::BuildRequest::new(
            compile_overflow_program(),
            target,
            toolchain,
            &output,
        ))
        .expect("静态错误路径应可链接");
    assert!(artifact.module.uses_runtime);
    assert!(!artifact.module.text.contains("call void @llvm.trap()"));
    assert!(
        !artifact
            .artifact_runtime
            .dependencies
            .iter()
            .any(|dependency| ["WS2_32.dll", "IPHLPAPI.dll"]
                .iter()
                .any(|dll| dependency.eq_ignore_ascii_case(dll))),
        "普通报告不能拉入诊断事件网络依赖：{:?}",
        artifact.artifact_runtime.dependencies
    );
    println!(
        "n0_a static overflow imports={:?}",
        artifact.artifact_runtime.dependencies
    );
    let run = xiao_codegen_llvm::NativeRun::new(&artifact)
        .run()
        .expect("启动静态溢出产物");
    assert_eq!(run.status, Some(3), "stderr: {}", run.stderr);
    assert!(
        run.stderr.contains("code=X06-RUNTIME-009"),
        "{}",
        run.stderr
    );
    assert!(run.stderr.contains("span=0..1"), "{}", run.stderr);
    let _ = std::fs::remove_file(artifact.executable);
}

#[test]
#[ignore = "需要 XIAO_CLANG、XIAO_RUNTIME_LIBRARY 与 XIAO_TARGET_TRIPLE；准备方式见 10D §4"]
/// 外部非法指令仍走平台 Fatal 处理器，不得改写成可恢复数值错误。
fn optional_external_illegal_instruction_remains_fatal() {
    let clang = std::env::var_os("XIAO_CLANG").expect("XIAO_CLANG");
    let runtime = std::path::PathBuf::from(
        std::env::var_os("XIAO_RUNTIME_LIBRARY").expect("XIAO_RUNTIME_LIBRARY"),
    );
    assert!(runtime.is_file(), "Runtime staticlib 必须存在");
    let target = configured_native_target();
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let toolchain = Toolchain::new(clang)
        .with_runtime_library(&runtime)
        .probe_native_static_libraries(rustc, &target)
        .expect("Runtime 原生库清单")
        .probe_versions()
        .expect("工具版本");
    let root =
        std::env::temp_dir().join(format!("xiao-n0-a-external-fatal-{}", std::process::id()));
    let output = root.join(if cfg!(windows) {
        "external-fatal.exe"
    } else {
        "external-fatal"
    });
    let llvm = format!(
        "target triple = \"{}\"\ndeclare i32 @xiao_runtime_abi_is_compatible(i32, i32)\ndeclare void @xiao_runtime_fatal_abi()\ndeclare void @llvm.trap()\ndefine i32 @main() {{\nentry:\n  %compatible = call i32 @xiao_runtime_abi_is_compatible(i32 {}, i32 {})\n  %ok = icmp eq i32 %compatible, 1\n  br i1 %ok, label %fatal.instruction, label %fatal.abi\nfatal.abi:\n  call void @xiao_runtime_fatal_abi()\n  unreachable\nfatal.instruction:\n  call void @llvm.trap()\n  unreachable\n}}\n",
        target.triple,
        xiao_runtime_abi::ABI_MAJOR_VERSION,
        xiao_runtime_abi::ABI_MINOR_VERSION,
    );
    let executable = toolchain
        .compile_with_runtime_components_at_level(&llvm, &target, &output, Some(&runtime), &[], 0)
        .expect("Fatal 夹具应链接");
    let run = xiao_codegen_llvm::NativeRun { executable }
        .run()
        .expect("启动 Fatal 夹具");
    assert_eq!(run.status, Some(132), "stderr: {}", run.stderr);
    assert!(
        run.stderr.contains("class=fatal code=X07-FATAL-005"),
        "{}",
        run.stderr
    );
    assert!(!run.stderr.contains("class=recoverable"), "{}", run.stderr);
    assert!(!run.stderr.contains("X06-RUNTIME-009"), "{}", run.stderr);
    let _ = std::fs::remove_dir_all(root);
}

#[test]
#[ignore = "需要 XIAO_CLANG、XIAO_RUNTIME_LIBRARY 与 XIAO_TARGET_TRIPLE；准备方式见 10D §4"]
/// 外部访问违例必须沿另一类平台故障映射到 139，验证 N-3 不是只写死一个码。
fn optional_external_access_violation_remains_fatal() {
    let clang = std::env::var_os("XIAO_CLANG").expect("XIAO_CLANG");
    let runtime = std::path::PathBuf::from(
        std::env::var_os("XIAO_RUNTIME_LIBRARY").expect("XIAO_RUNTIME_LIBRARY"),
    );
    assert!(runtime.is_file(), "Runtime staticlib 必须存在");
    let target = configured_native_target();
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let toolchain = Toolchain::new(clang)
        .with_runtime_library(&runtime)
        .probe_native_static_libraries(rustc, &target)
        .expect("Runtime 原生库清单")
        .probe_versions()
        .expect("工具版本");
    let root =
        std::env::temp_dir().join(format!("xiao-n0-a-external-access-{}", std::process::id()));
    let output = root.join(if cfg!(windows) {
        "external-access.exe"
    } else {
        "external-access"
    });
    let llvm = format!(
        "target triple = \"{}\"\ndeclare i32 @xiao_runtime_abi_is_compatible(i32, i32)\ndeclare void @xiao_runtime_fatal_abi()\ndefine i32 @main() {{\nentry:\n  %compatible = call i32 @xiao_runtime_abi_is_compatible(i32 {}, i32 {})\n  %ok = icmp eq i32 %compatible, 1\n  br i1 %ok, label %fatal.access, label %fatal.abi\nfatal.abi:\n  call void @xiao_runtime_fatal_abi()\n  unreachable\nfatal.access:\n  store i32 1, ptr null\n  unreachable\n}}\n",
        target.triple,
        xiao_runtime_abi::ABI_MAJOR_VERSION,
        xiao_runtime_abi::ABI_MINOR_VERSION,
    );
    let executable = toolchain
        .compile_with_runtime_components_at_level(&llvm, &target, &output, Some(&runtime), &[], 0)
        .expect("访问违例夹具应链接");
    let run = xiao_codegen_llvm::NativeRun { executable }
        .run()
        .expect("启动访问违例夹具");
    assert_eq!(run.status, Some(139), "stderr: {}", run.stderr);
    assert!(
        run.stderr.contains("class=fatal code=X07-FATAL-005"),
        "{}",
        run.stderr
    );
    assert!(!run.stderr.contains("class=recoverable"), "{}", run.stderr);
    let _ = std::fs::remove_dir_all(root);
}

/// 在临时 Runtime 链接下编译并运行一个静态数值边界夹具。
fn run_static_numeric_case(
    label: &str,
    program: IrProgram,
    target: &TargetDescription,
    toolchain: &Toolchain,
) -> xiao_codegen_llvm::NativeRunResult {
    let root = std::env::temp_dir().join(format!("xiao-n0-a-{label}-{}", std::process::id()));
    let output = root.join(if cfg!(windows) { "case.exe" } else { "case" });
    let artifact = NativeBuild::new()
        .build(&xiao_codegen_llvm::BuildRequest::new(
            program,
            target.clone(),
            toolchain.clone(),
            &output,
        ))
        .unwrap_or_else(|error| panic!("{label} 应成功链接：{error}"));
    assert!(artifact.module.uses_runtime, "{label} 必须使用错误 Runtime");
    assert!(
        !artifact
            .artifact_runtime
            .dependencies
            .iter()
            .any(|dependency| ["WS2_32.dll", "IPHLPAPI.dll"]
                .iter()
                .any(|dll| dependency.eq_ignore_ascii_case(dll))),
        "{label} 不得链接诊断窗口通道：{:?}",
        artifact.artifact_runtime.dependencies
    );
    println!(
        "n0_a {label} imports={:?}",
        artifact.artifact_runtime.dependencies
    );
    let run = xiao_codegen_llvm::NativeRun::new(&artifact)
        .run()
        .unwrap_or_else(|error| panic!("{label} 应可启动：{error}"));
    let _ = std::fs::remove_dir_all(root);
    run
}

#[test]
#[ignore = "需要 XIAO_CLANG、XIAO_RUNTIME_LIBRARY 与 XIAO_TARGET_TRIPLE；准备方式见 10D §4"]
/// 七类静态数值失败块分别验证边界内/外输入、错误身份、span 和退出码。
fn optional_static_numeric_failure_boundaries_match_runtime_contract() {
    let runtime = std::path::PathBuf::from(
        std::env::var_os("XIAO_RUNTIME_LIBRARY").expect("XIAO_RUNTIME_LIBRARY"),
    );
    assert!(runtime.is_file(), "Runtime staticlib 必须存在");
    let target = configured_native_target();
    let rustc = std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into());
    let toolchain = Toolchain::new(std::env::var_os("XIAO_CLANG").expect("XIAO_CLANG"))
        .with_runtime_library(&runtime)
        .probe_native_static_libraries(rustc, &target)
        .expect("Runtime 原生库清单")
        .probe_versions()
        .expect("工具版本");
    let cases = [
        (
            "integer-overflow-boundary-in",
            numeric_binary_program("+", "int", "9223372036854775806", "1"),
            None,
        ),
        (
            "integer-overflow-boundary-out",
            numeric_binary_program("+", "int", "9223372036854775807", "1"),
            Some("X06-RUNTIME-009"),
        ),
        (
            "division-boundary-in",
            numeric_binary_program("//", "int", "12", "3"),
            None,
        ),
        (
            "division-boundary-out",
            numeric_binary_program("//", "int", "12", "0"),
            Some("X06-RUNTIME-013"),
        ),
        (
            "minimum-division-boundary-in",
            numeric_binary_program("//", "int", "-9223372036854775808", "1"),
            None,
        ),
        (
            "minimum-division-boundary-out",
            numeric_binary_program("//", "int", "-9223372036854775808", "-1"),
            Some("X06-RUNTIME-009"),
        ),
        (
            "integer-narrow-boundary-in",
            narrowing_program("int", "sint", "2147483647"),
            None,
        ),
        (
            "integer-narrow-boundary-out",
            narrowing_program("int", "sint", "2147483648"),
            Some("X06-RUNTIME-009"),
        ),
        (
            "float-to-int-boundary-in",
            narrowing_program("float", "sint", "2147483647.0"),
            None,
        ),
        (
            "float-to-int-boundary-out",
            narrowing_program("float", "sint", "2147483648.0"),
            Some("X06-RUNTIME-009"),
        ),
        (
            "float-finite-boundary-in",
            numeric_binary_program("*", "float", "1.5", "2.0"),
            None,
        ),
        (
            "float-nan-boundary-out",
            numeric_binary_program("/", "float", "0.0", "0.0"),
            Some("X06-RUNTIME-009"),
        ),
        (
            "float-range-boundary-out",
            numeric_binary_program("*", "float", "1.7976931348623157e308", "2.0"),
            Some("X06-RUNTIME-009"),
        ),
    ];
    for (label, program, expected_error) in cases {
        let run = run_static_numeric_case(label, program, &target, &toolchain);
        match expected_error {
            None => {
                assert_eq!(run.status, Some(0), "{label}: {}", run.stderr);
                assert!(run.stderr.is_empty(), "{label}: {}", run.stderr);
            }
            Some(code) => {
                assert_eq!(run.status, Some(3), "{label}: {}", run.stderr);
                assert!(
                    run.stderr.contains(&format!("code={code}")),
                    "{label}: {}",
                    run.stderr
                );
                assert!(run.stderr.contains("span=0..1"), "{label}: {}", run.stderr);
            }
        }
    }
}
