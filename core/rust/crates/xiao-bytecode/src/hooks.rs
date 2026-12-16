//! 函数标的稳定编码身份、声明与只读引用验证。
use crate::{TacOp, TacProgram};
use xiao_syntax::{HookKind, LABEL_REGISTRY, LabelDescriptor};
/// 稳定的变量族编码；只能追加，不能重排。
pub fn descriptor(kind: u8) -> Result<&'static LabelDescriptor, String> {
    let hook = match kind {
        0 => HookKind::Moni,
        1 => HookKind::Freq,
        _ => return Err(format!("未知函数标族 {kind}")),
    };
    LABEL_REGISTRY
        .iter()
        .find(|entry| entry.kind == hook)
        .ok_or_else(|| "未注册函数标".to_owned())
}
/// 获取注册标的稳定 opcode 载荷，独立于描述表排列顺序。
pub fn code(kind: HookKind) -> u8 {
    match kind {
        HookKind::Moni => 0,
        HookKind::Freq => 1,
    }
}
/// 验证声明唯一、读取目标存在，以及更新只出现于进入函数体之前的桥接块。
pub fn validate(program: &TacProgram) -> Result<(), String> {
    for function in &program.functions {
        let mut kinds = std::collections::BTreeSet::new();
        for block in &function.blocks {
            let mut body_started = false;
            for instruction in &block.instructions {
                match &instruction.op {
                    TacOp::HookEnter { kind } => {
                        descriptor(*kind)?;
                        if block.id != function.entry || body_started {
                            return Err("函数标更新不在入口前缀".to_owned());
                        }
                        if instruction.dst.is_some()
                            || function.name.is_empty()
                            || !kinds.insert(*kind)
                        {
                            return Err("无效或重复函数标入口".to_owned());
                        }
                        if instruction.span != function.span {
                            return Err("函数标入口声明身份不符".to_owned());
                        }
                    }
                    TacOp::HookRead {
                        kind,
                        function: target,
                        module,
                    } => {
                        let descriptor = descriptor(*kind)?;
                        body_started = true;
                        let expected = match descriptor.ty {
                            xiao_syntax::ScalarType::Bool => crate::RegisterClass::Bool,
                            _ => crate::RegisterClass::Int,
                        };
                        if instruction
                            .dst
                            .is_some_and(|dst| function.categories.get(dst) != expected)
                        {
                            return Err("监视读取结果类型不符".to_owned());
                        }
                        if module.as_ref().is_some_and(|identity| identity.is_empty()) {
                            return Err("监视模块身份为空".to_owned());
                        }
                        if instruction.dst.is_none() {
                            return Err("监视读取缺少结果".to_owned());
                        }
                        if module.is_none()
                            && !program.functions.iter().any(|f| {
                                f.span == *target
                                && f.blocks.iter().flat_map(|b| &b.instructions).any(
                                    |i| matches!(i.op, TacOp::HookEnter { kind: k } if k == *kind),
                                )
                            })
                        {
                            return Err("监视读取没有对应族声明".to_owned());
                        }
                    }
                    TacOp::EnterScope(_) => {
                        if !kinds.is_empty() {
                            body_started = true;
                        }
                    }
                    TacOp::Check { value, .. } => {
                        if !kinds.is_empty() || !function.parameters.contains(value) {
                            body_started = true;
                        }
                    }
                    _ => {
                        body_started = true;
                    }
                }
            }
        }
        if !kinds.is_empty()
            && function
                .blocks
                .iter()
                .flat_map(|block| &block.instructions)
                .any(|instruction| match instruction.op {
                    TacOp::Check {
                        on_failure: target, ..
                    }
                    | TacOp::Jump(target)
                    | TacOp::CallSub { sub: target } => target == function.entry,
                    TacOp::BranchIf {
                        if_true, if_false, ..
                    } => if_true == function.entry || if_false == function.entry,
                    _ => false,
                })
        {
            return Err("控制流不得重新进入函数标入口".to_owned());
        }
    }
    Ok(())
}

/// 对照来源 IR，防止优化错误删除全部入口标记后绕过独立 TAC 验证。
pub fn validate_declarations(ir: &xiao_ir::IrProgram, program: &TacProgram) -> Result<(), String> {
    let expected = ir
        .hooks
        .iter()
        .map(|hook| (hook.function, hook.kind.clone()))
        .collect::<std::collections::BTreeSet<_>>();
    let actual = program
        .functions
        .iter()
        .flat_map(|function| {
            function
                .blocks
                .iter()
                .flat_map(|block| &block.instructions)
                .filter_map(move |instruction| {
                    if let TacOp::HookEnter { kind } = instruction.op {
                        descriptor(kind)
                            .ok()
                            .map(|entry| (function.span, entry.variable.to_owned()))
                    } else {
                        None
                    }
                })
        })
        .collect::<std::collections::BTreeSet<_>>();
    if expected != actual {
        return Err("TAC 入口标与来源 IR 声明不一致".to_owned());
    }
    fn parameter_spans(
        body: &[xiao_ir::IrStatement],
        spans: &mut std::collections::BTreeMap<xiao_ir::IrSpan, Vec<xiao_ir::IrSpan>>,
    ) {
        for statement in body {
            match &statement.kind {
                xiao_ir::IrStatementKind::Function { parameters, .. } => {
                    spans.insert(
                        statement.span,
                        parameters
                            .iter()
                            .map(|parameter| parameter.name.span)
                            .collect(),
                    );
                }
                xiao_ir::IrStatementKind::Table { body, .. } => parameter_spans(body, spans),
                _ => {}
            }
        }
    }
    let mut parameters = std::collections::BTreeMap::new();
    parameter_spans(&ir.body, &mut parameters);
    for function in &program.functions {
        let Some(spans) = parameters.get(&function.span) else {
            continue;
        };
        let mut entered = false;
        if let Some(entry) = function.block(function.entry) {
            for instruction in &entry.instructions {
                if matches!(instruction.op, TacOp::HookEnter { .. }) {
                    entered = true;
                }
                if entered
                    && matches!(instruction.op, TacOp::Check { .. })
                    && spans.contains(&instruction.span)
                {
                    return Err("形参检查不得移动到函数标入口之后".to_owned());
                }
            }
        }
    }
    Ok(())
}
