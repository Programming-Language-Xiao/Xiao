//! 只读取入口可达模块的导入边，不扫描完整索引中不可达的模块体。

use std::collections::{BTreeMap, BTreeSet};

use xiao_ir::{
    IrExpression, IrExpressionKind, IrImportItem, IrModule, IrProgram, IrStatement, IrStatementKind,
};

/// 返回限定调用走静态函数表的官方模块身份。
fn static_module_identity(identity: &str) -> Option<&'static str> {
    match identity {
        "stdlib.hex" => Some("stdlib.hex"),
        "stdlib.unicode" => Some("stdlib.unicode"),
        _ => xiao_intrinsics::value_slot_module(identity)
            .or_else(|| xiao_intrinsics::crypto_module_identity(identity)),
    }
}

/// 返回静态链接模块的真实身份及其在根命名空间下的限定名。
pub(super) fn static_module_binding(
    item: &IrImportItem,
    canonical: &str,
    modules: &[IrModule],
) -> Option<(&'static str, Option<&'static str>)> {
    let (identity, member) = match (&item.selected, canonical) {
        (None, _) => {
            let identity = static_module_identity(canonical)?;
            let (_, short) = identity.split_once('.')?;
            (
                identity,
                (item.binding_module != item.module).then_some(short),
            )
        }
        (Some(selected), namespace) => (
            static_module_identity(&format!("{namespace}.{}", selected.text))?,
            None,
        ),
    };
    modules
        .iter()
        .any(|module| module.name == identity)
        .then_some((identity, member))
}

/// 提取模块别名或根命名空间成员的源码路径。
pub(super) fn static_module_reference(
    expression: &IrExpression,
) -> Option<(&xiao_ir::IrName, Option<String>)> {
    match &expression.kind {
        IrExpressionKind::Name { name } => Some((name, None)),
        IrExpressionKind::Member { object, member } => {
            let (name, prefix) = static_module_reference(object)?;
            let path = if let Some(mut prefix) = prefix {
                prefix.push('.');
                prefix.push_str(&member.text);
                prefix
            } else {
                member.text.clone()
            };
            Some((name, Some(path)))
        }
        IrExpressionKind::Group { expression } => static_module_reference(expression),
        _ => None,
    }
}

/// 从入口导入出发计算模块闭包；模块索引仅用于查找，每个可达模块体至多访问一次。
///
/// 函数、表和控制流中的语法导入均保守纳入所属模块的边；不据运行时分支条件删边。
/// `std.` 使用既有规范身份，项目模块也可作为通往标准库依赖的中间节点。
pub(crate) fn reachable_modules(program: &IrProgram) -> BTreeSet<String> {
    let index = program
        .modules
        .iter()
        .map(|module| (module.name.as_str(), module))
        .collect::<BTreeMap<_, _>>();
    let mut pending = Vec::new();
    collect_imports(&program.body, &index, &mut pending);
    let mut visited = BTreeSet::new();
    while let Some(identity) = pending.pop() {
        if visited.insert(identity.clone())
            && let Some(module) = index.get(identity.as_str())
        {
            collect_imports(&module.body, &index, &mut pending);
        }
    }
    visited
}

/// 收集单个已可达语句树的直接导入；从命名空间选取文件模块时加入对应子模块。
fn collect_imports(
    statements: &[IrStatement],
    index: &BTreeMap<&str, &IrModule>,
    pending: &mut Vec<String>,
) {
    for statement in statements {
        match &statement.kind {
            IrStatementKind::Import { items, .. } => {
                for item in items {
                    let identity = xiao_standard_library::canonical_module_identity(&item.module)
                        .unwrap_or_else(|| item.module.clone());
                    if let Some(selected) = &item.selected
                        && index
                            .get(identity.as_str())
                            .is_none_or(|module| module.kind != "file")
                    {
                        let child = format!("{identity}.{}", selected.text);
                        if index.contains_key(child.as_str()) {
                            pending.push(child);
                        }
                    }
                    pending.push(identity);
                }
            }
            IrStatementKind::Table { body, .. }
            | IrStatementKind::Function { body, .. }
            | IrStatementKind::For { body, .. }
            | IrStatementKind::While { body, .. } => collect_imports(body, index, pending),
            IrStatementKind::If {
                body,
                elif_branches,
                else_body,
                ..
            } => {
                collect_imports(body, index, pending);
                for branch in elif_branches {
                    collect_imports(&branch.body, index, pending);
                }
                if let Some(body) = else_body {
                    collect_imports(body, index, pending);
                }
            }
            IrStatementKind::Try {
                body,
                catches,
                finally_body,
            } => {
                collect_imports(body, index, pending);
                for catch in catches {
                    collect_imports(&catch.body, index, pending);
                }
                if let Some(body) = finally_body {
                    collect_imports(body, index, pending);
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use xiao_ir::{IrEntryMode, IrName, IrSpan};

    #[test]
    /// 命名空间选择导入只展开所选子模块，不把同级未选模块的依赖纳入闭包。
    fn namespace_selection_does_not_expand_unselected_siblings() {
        let span = IrSpan::new(0, 1);
        let make_import = |module: &str, selected: Option<&str>| IrStatement {
            kind: IrStatementKind::Import {
                description: String::new(),
                items: vec![IrImportItem {
                    module: module.to_owned(),
                    selected: selected.map(|text| IrName {
                        text: text.to_owned(),
                        backticked: false,
                        span,
                    }),
                    binding: IrName {
                        text: "chosen".to_owned(),
                        backticked: false,
                        span,
                    },
                    binding_module: String::new(),
                }],
            },
            span,
            leading_docs: Vec::new(),
        };
        let make_module = |name: &str, body| IrModule {
            hooks: Vec::new(),
            hook_reads: Vec::new(),
            name: name.to_owned(),
            kind: "file".to_owned(),
            path: name.to_owned(),
            body,
            has_concurrency: false,
            symbols: Vec::new(),
        };
        let mut program = IrProgram::new(
            IrEntryMode::Script,
            vec![make_import("std.group", Some("chosen"))],
            span,
        );
        program.modules = vec![
            make_module("stdlib.group.chosen", vec![make_import("std.text", None)]),
            make_module("stdlib.group.unused", vec![make_import("std.cmath", None)]),
        ];
        assert_eq!(
            reachable_modules(&program),
            BTreeSet::from([
                "stdlib.group".to_owned(),
                "stdlib.group.chosen".to_owned(),
                "stdlib.text".to_owned(),
            ])
        );
    }
}
