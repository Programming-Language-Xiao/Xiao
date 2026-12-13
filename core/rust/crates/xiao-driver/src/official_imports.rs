//! Drop unused initializer-free verified official bindings after type checking.
use std::collections::BTreeSet;
use xiao_ir::{
    IrExpression, IrExpressionKind, IrProgram, IrSelectorItem, IrStatement, IrStatementKind,
};

pub(crate) fn prune(program: &mut IrProgram) {
    let pure: BTreeSet<String> = program
        .modules
        .iter()
        .filter(|module| {
            module.kind == "file"
                && module
                    .body
                    .iter()
                    .all(|statement| matches!(statement.kind, IrStatementKind::Function { .. }))
                && xiao_syntax::day1::modules()
                    .any(|(name, _)| module.name == format!("stdlib.{name}"))
        })
        .map(|module| module.name.clone())
        .chain(std::iter::once("stdlib.concurrent".to_owned()))
        .collect();
    let mut references = program.module_exports.iter().cloned().collect();
    collect_statements(&program.body, &mut references);
    strip(&mut program.body, &references, &pure);
}

fn strip(
    statements: &mut Vec<IrStatement>,
    references: &BTreeSet<String>,
    pure: &BTreeSet<String>,
) {
    for statement in statements.iter_mut() {
        match &mut statement.kind {
            IrStatementKind::Import { items, .. } => items.retain(|item| {
                let canonical = xiao_standard_library::canonical_module_identity(&item.module);
                item.selected.is_some()
                    || !canonical.is_some_and(|module| pure.contains(&module))
                    || references.contains(&item.binding.text)
            }),
            IrStatementKind::Function { body, .. }
            | IrStatementKind::Table { body, .. }
            | IrStatementKind::For { body, .. }
            | IrStatementKind::While { body, .. } => strip(body, references, pure),
            IrStatementKind::If {
                body,
                elif_branches,
                else_body,
                ..
            } => {
                strip(body, references, pure);
                for branch in elif_branches {
                    strip(&mut branch.body, references, pure);
                }
                if let Some(body) = else_body {
                    strip(body, references, pure);
                }
            }
            IrStatementKind::Try {
                body,
                catches,
                finally_body,
                ..
            } => {
                strip(body, references, pure);
                for catch in catches {
                    strip(&mut catch.body, references, pure);
                }
                if let Some(body) = finally_body {
                    strip(body, references, pure);
                }
            }
            _ => {}
        }
    }
    statements.retain(|statement| !matches!(&statement.kind, IrStatementKind::Import { items, .. } if items.is_empty()));
}

fn collect_statements(statements: &[IrStatement], references: &mut BTreeSet<String>) {
    for statement in statements {
        match &statement.kind {
            IrStatementKind::Expression { value }
            | IrStatementKind::Assignment { value, .. }
            | IrStatementKind::ConstDeclaration { value, .. }
            | IrStatementKind::Declaration {
                value: Some(value), ..
            }
            | IrStatementKind::Raise { value } => collect_expression(value, references),
            IrStatementKind::ExtendedAssignment { target, value, .. } => {
                collect_expression(target, references);
                collect_expression(value, references);
            }
            IrStatementKind::If {
                condition,
                body,
                elif_branches,
                else_body,
            } => {
                collect_expression(condition, references);
                collect_statements(body, references);
                for branch in elif_branches {
                    collect_expression(&branch.condition, references);
                    collect_statements(&branch.body, references);
                }
                if let Some(body) = else_body {
                    collect_statements(body, references);
                }
            }
            IrStatementKind::While { condition, body } => {
                collect_expression(condition, references);
                collect_statements(body, references);
            }
            IrStatementKind::For { iterable, body, .. } => {
                collect_expression(iterable, references);
                collect_statements(body, references);
            }
            IrStatementKind::Return { value } => {
                if let Some(value) = value {
                    collect_expression(value, references);
                }
            }
            IrStatementKind::Function {
                parameters, body, ..
            } => {
                for parameter in parameters {
                    if let Some(default) = &parameter.default {
                        collect_expression(default, references);
                    }
                }
                collect_statements(body, references);
            }
            IrStatementKind::Table { body, .. } => {
                collect_statements(body, references);
            }
            IrStatementKind::Try {
                body,
                catches,
                finally_body,
            } => {
                collect_statements(body, references);
                for catch in catches {
                    collect_statements(&catch.body, references);
                }
                if let Some(body) = finally_body {
                    collect_statements(body, references);
                }
            }
            IrStatementKind::Declaration { value: None, .. }
            | IrStatementKind::Import { .. }
            | IrStatementKind::Break
            | IrStatementKind::Continue => {}
        }
    }
}

/// Collect name reads from expressions, including nested selector arguments.
fn collect_expression(expression: &IrExpression, references: &mut BTreeSet<String>) {
    match &expression.kind {
        IrExpressionKind::Call {
            callee,
            arguments: args,
        } => {
            collect_expression(callee, references);
            collect_arguments(args, references);
        }
        IrExpressionKind::NewCall {
            callee,
            arguments: args,
        } => {
            collect_expression(callee, references);
            collect_arguments(args, references);
        }
        IrExpressionKind::IntrinsicCall {
            arguments: args, ..
        }
        | IrExpressionKind::DictBuiltin {
            arguments: args, ..
        } => collect_arguments(args, references),
        IrExpressionKind::Array { elements }
        | IrExpressionKind::Tuple { elements }
        | IrExpressionKind::Set { elements } => {
            for element in elements {
                collect_expression(element, references);
            }
        }
        IrExpressionKind::DictTable { entries } | IrExpressionKind::DictColumn { entries } => {
            for entry in entries {
                collect_expression(&entry.value, references);
            }
        }
        IrExpressionKind::Group { expression: inner }
        | IrExpressionKind::Cast {
            expression: inner, ..
        }
        | IrExpressionKind::Unary { operand: inner, .. }
        | IrExpressionKind::Length { value: inner } => collect_expression(inner, references),
        IrExpressionKind::Binary { left, right, .. } => {
            collect_expression(left, references);
            collect_expression(right, references);
        }
        IrExpressionKind::Member { object, .. } => collect_expression(object, references),
        IrExpressionKind::Selector {
            source,
            selector,
            step,
            ..
        } => {
            collect_expression(source, references);
            if let Some(step) = step {
                collect_expression(step, references);
            }
            for item in &selector.items {
                match item {
                    IrSelectorItem::ExactExpression { expression, .. }
                    | IrSelectorItem::Random {
                        count: expression, ..
                    } => collect_expression(expression, references),
                    _ => {}
                }
            }
        }
        IrExpressionKind::Name { name } => {
            references.insert(name.text.clone());
        }
        IrExpressionKind::Literal { .. } => {}
    }
}

/// Collect reads in argument evaluation order.
fn collect_arguments(arguments: &[xiao_ir::IrCallArgument], references: &mut BTreeSet<String>) {
    for argument in arguments {
        collect_expression(&argument.value, references);
    }
}
