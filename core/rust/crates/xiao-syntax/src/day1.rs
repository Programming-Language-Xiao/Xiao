//! Batch 220: frozen official imports, expanded before any semantic consumer.

use crate::{ImportPath, ImportStatement, ModuleImport, Name, Statement};
use std::collections::BTreeMap;
use xiao_diagnostics::Diagnostic;
use xiao_source::{SourceFile, SourceSpan};

/// Explicitly reviewed snapshot. Never read the registry during a user build.
pub const MANIFEST: &str = include_str!("day1.tsv");

/// Module and alias pairs in deterministic expansion order.
pub fn modules() -> impl Iterator<Item = (&'static str, &'static str)> {
    MANIFEST
        .lines()
        .filter(|line| !line.starts_with('#') && !line.is_empty())
        .map(|line| {
            let mut fields = line.split('\t');
            (fields.next().unwrap(), fields.next().unwrap())
        })
}

fn error(code: &'static str, span: SourceSpan, message: String) -> Diagnostic {
    Diagnostic::error_at(code, "x220.day1.import", span, message)
}

/// Expand at the import parsing boundary, preserving the original source spans.
pub(crate) fn expand(
    source: &SourceFile,
    statements: &mut [Statement],
    diagnostics: &mut Vec<Diagnostic>,
) {
    for statement in statements.iter_mut() {
        match statement {
            Statement::Import { import, .. } => match import {
                ImportStatement::Modules { imports, .. } => {
                    let mut expanded = Vec::new();
                    for item in std::mem::take(imports) {
                        let first = item.path.segments[0].unquoted_text(source);
                        if first != "day1" {
                            if item
                                .alias
                                .is_some_and(|name| name.unquoted_text(source) == "day1")
                            {
                                diagnostics.push(error(
                                    "X05-DAY1-001",
                                    item.span,
                                    "day1 是保留的聚合导入名".into(),
                                ));
                            }
                            expanded.push(item);
                            continue;
                        }
                        if item.path.segments.len() != 1 || item.alias.is_some() {
                            diagnostics.push(error(
                                "X05-DAY1-001",
                                item.span,
                                "仅支持 import day1；day1 不提供命名空间、子模块或别名".into(),
                            ));
                            continue;
                        }
                        for (module, alias) in modules() {
                            let name = |text| Name {
                                span: item.span,
                                backticked: false,
                                generated: Some(text),
                            };
                            expanded.push(ModuleImport {
                                path: ImportPath::new(vec![name("std"), name(module)], item.span),
                                alias: Some(name(alias)),
                                span: item.span,
                            });
                        }
                    }
                    *imports = expanded;
                }
                ImportStatement::From { module, .. } => {
                    if module.segments[0].unquoted_text(source) == "day1" {
                        diagnostics.push(error(
                            "X05-DAY1-001",
                            module.span,
                            "day1 不提供选择导入或命名空间".into(),
                        ));
                    }
                }
            },
            Statement::Function { body, .. }
            | Statement::Table { body, .. }
            | Statement::For { body, .. }
            | Statement::While { body, .. } => expand(source, body, diagnostics),
            Statement::If {
                body,
                elif_branches,
                else_body,
                ..
            } => {
                expand(source, body, diagnostics);
                for branch in elif_branches {
                    expand(source, &mut branch.body, diagnostics);
                }
                if let Some(body) = else_body {
                    expand(source, body, diagnostics);
                }
            }
            Statement::Try {
                body,
                catches,
                finally_body,
                ..
            } => {
                expand(source, body, diagnostics);
                for catch in catches {
                    expand(source, &mut catch.body, diagnostics);
                }
                if let Some(body) = finally_body {
                    expand(source, body, diagnostics);
                }
            }
            _ => {}
        }
    }
    // A duplicate involving a generated alias is always an error, in either order.
    let mut bindings = BTreeMap::<&str, bool>::new();
    for statement in statements.iter() {
        let declaration = match statement {
            Statement::Assignment { target, .. }
            | Statement::Declaration { target, .. }
            | Statement::ConstDeclaration { target, .. } => Some(*target),
            Statement::Function { name, .. } | Statement::Table { name, .. } => Some(*name),
            _ => None,
        };
        if let Some(name) = declaration {
            let text = name.unquoted_text(source);
            if origin_in_scope(statements)
                && (text == "day1" || modules().any(|(_, alias)| alias == text))
            {
                diagnostics.push(error(
                    "X05-DAY1-002",
                    name.span,
                    format!("day1 导入与用户声明冲突: {text}"),
                ));
            }
        }
        let Statement::Import { import, .. } = statement else {
            continue;
        };
        let names: Vec<Name> = match import {
            ImportStatement::Modules { imports, .. } => imports
                .iter()
                .map(|item| item.alias.unwrap_or(item.path.segments[0]))
                .collect(),
            ImportStatement::From { imports, .. } => imports
                .iter()
                .map(|item| item.alias.unwrap_or(item.name))
                .collect(),
        };
        for name in names {
            let text = name.unquoted_text(source);
            let generated = name.generated.is_some();
            if let Some(previous) = bindings.insert(text, generated) {
                if previous || generated {
                    diagnostics.push(error(
                        "X05-DAY1-002",
                        name.span,
                        format!("day1 导入绑定冲突: {text}"),
                    ));
                }
            }
        }
    }
}

/// Return the original aggregate import span, including nested imports.
pub fn origin(statements: &[Statement]) -> Option<SourceSpan> {
    for statement in statements {
        let found = match statement {
            Statement::Import {
                import: ImportStatement::Modules { imports, .. },
                ..
            } => imports
                .iter()
                .find(|item| item.path.segments[0].generated.is_some())
                .map(|item| item.span),
            Statement::Function { body, .. }
            | Statement::Table { body, .. }
            | Statement::For { body, .. }
            | Statement::While { body, .. } => origin(body),
            Statement::If {
                body,
                elif_branches,
                else_body,
                ..
            } => origin(body)
                .or_else(|| elif_branches.iter().find_map(|branch| origin(&branch.body)))
                .or_else(|| else_body.as_ref().and_then(|body| origin(body))),
            Statement::Try {
                body,
                catches,
                finally_body,
                ..
            } => origin(body)
                .or_else(|| catches.iter().find_map(|catch| origin(&catch.body)))
                .or_else(|| finally_body.as_ref().and_then(|body| origin(body))),
            _ => None,
        };
        if found.is_some() {
            return found;
        }
    }
    None
}

fn origin_in_scope(statements: &[Statement]) -> bool {
    statements.iter().any(|statement| matches!(statement, Statement::Import { import: ImportStatement::Modules { imports, .. }, .. } if imports.iter().any(|item| item.alias.is_some_and(|name| name.generated.is_some()))))
}
