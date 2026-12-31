//! 从入口导入构建可达模块图，代码生成使用同一份解析结果。

use std::collections::{BTreeMap, BTreeSet};

use xiao_ir::{
    IrExpression, IrExpressionKind, IrImportItem, IrModule, IrName, IrProgram, IrStatement,
    IrStatementKind,
};
use xiao_standard_library::{STANDARD_LIBRARY_PREFIX, canonical_module_identity};

/// 选择命名空间下的子模块时，目标是子模块本身。文件模块的选择项是导出名。
#[derive(Clone)]
pub(super) struct ResolvedImport<'a> {
    pub(super) identity: String,
    pub(super) module: Option<&'a IrModule>,
    pub(super) selected: Option<&'a IrName>,
}

/// 从每个可达的导入节点定位目标，保留在不同模块中同形的导入各自的解析结果。
#[derive(Default)]
pub(super) struct ModuleImports<'a> {
    pub(super) reachable: BTreeSet<String>,
    resolved: BTreeMap<*const IrImportItem, ResolvedImport<'a>>,
}

impl<'a> ModuleImports<'a> {
    /// 函数、表和控制流中的导入均纳入模块闭包，每个可达模块体至多遍历一次。
    pub(super) fn new(program: &'a IrProgram) -> Self {
        let index = program
            .modules
            .iter()
            .map(|module| (module.name.as_str(), module))
            .collect::<BTreeMap<_, _>>();
        let mut imports = Self::default();
        let mut pending = Vec::new();
        imports.collect(&program.body, "", &index, &mut pending);
        while let Some(identity) = pending.pop() {
            if imports.reachable.insert(identity.clone())
                && let Some(module) = index.get(identity.as_str())
            {
                imports.collect(&module.body, &module.name, &index, &mut pending);
            }
        }
        imports
    }

    pub(super) fn get(&self, item: &IrImportItem) -> &ResolvedImport<'a> {
        &self.resolved[&std::ptr::from_ref(item)]
    }

    fn collect(
        &mut self,
        statements: &'a [IrStatement],
        owner: &str,
        index: &BTreeMap<&str, &'a IrModule>,
        pending: &mut Vec<String>,
    ) {
        for statement in statements {
            match &statement.kind {
                IrStatementKind::Import { items, .. } => {
                    for item in items {
                        let identity =
                            canonical_module_identity(&item.module).unwrap_or_else(|| {
                                // 与 VM 一致，官方模块的相对路径以官方源码根为基准。
                                if owner.starts_with(STANDARD_LIBRARY_PREFIX) {
                                    format!("{STANDARD_LIBRARY_PREFIX}{}", item.module)
                                } else {
                                    item.module.clone()
                                }
                            });
                        pending.push(identity.clone());
                        let module = index.get(identity.as_str()).copied();
                        let mut import = ResolvedImport {
                            identity,
                            module,
                            selected: item.selected.as_ref(),
                        };
                        if let Some(selected) = &item.selected
                            && module.is_none_or(|module| module.kind != "file")
                        {
                            let child = format!("{}.{}", import.identity, selected.text);
                            if !selected.backticked
                                && let Some(module) = index.get(child.as_str())
                            {
                                pending.push(child.clone());
                                import = ResolvedImport {
                                    identity: child,
                                    module: Some(module),
                                    selected: None,
                                };
                            }
                        }
                        self.resolved.insert(std::ptr::from_ref(item), import);
                    }
                }
                IrStatementKind::Table { body, .. }
                | IrStatementKind::Function { body, .. }
                | IrStatementKind::For { body, .. }
                | IrStatementKind::While { body, .. } => self.collect(body, owner, index, pending),
                IrStatementKind::If {
                    body,
                    elif_branches,
                    else_body,
                    ..
                } => {
                    self.collect(body, owner, index, pending);
                    for branch in elif_branches {
                        self.collect(&branch.body, owner, index, pending);
                    }
                    if let Some(body) = else_body {
                        self.collect(body, owner, index, pending);
                    }
                }
                IrStatementKind::Try {
                    body,
                    catches,
                    finally_body,
                } => {
                    self.collect(body, owner, index, pending);
                    for catch in catches {
                        self.collect(&catch.body, owner, index, pending);
                    }
                    if let Some(body) = finally_body {
                        self.collect(body, owner, index, pending);
                    }
                }
                _ => {}
            }
        }
    }
}

/// 返回入口导入的模块闭包，供 Runtime 组件和能力预检使用。
pub(crate) fn reachable_modules(program: &IrProgram) -> BTreeSet<String> {
    ModuleImports::new(program).reachable
}

/// 这些官方模块由既有静态入口提供，导入时无需发射模块初始化。
pub(super) fn is_static_only_module(identity: &str) -> bool {
    matches!(identity, "stdlib.hex" | "stdlib.unicode")
        || xiao_intrinsics::value_slot_module(identity).is_some()
        || xiao_intrinsics::crypto_module(identity)
}

/// 提取模块别名或根命名空间成员的源码路径。
pub(super) fn static_module_reference(
    expression: &IrExpression,
) -> Option<(&xiao_ir::IrName, Option<String>)> {
    match &expression.kind {
        IrExpressionKind::Name { name } => Some((name, None)),
        IrExpressionKind::Member { object, member } if !member.backticked => {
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

#[cfg(test)]
mod tests {
    use super::*;
    use xiao_ir::{IrEntryMode, IrSpan};

    fn import(module: &str, selected: Option<&str>) -> IrStatement {
        let span = IrSpan::new(0, 1);
        IrStatement {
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
        }
    }

    fn module(name: &str, body: Vec<IrStatement>) -> IrModule {
        IrModule {
            hooks: Vec::new(),
            hook_reads: Vec::new(),
            name: name.to_owned(),
            kind: "file".to_owned(),
            path: name.to_owned(),
            body,
            has_concurrency: false,
            symbols: Vec::new(),
        }
    }

    #[test]
    /// 命名空间选择导入只展开所选子模块，不把同级未选模块的依赖纳入闭包。
    fn namespace_selection_does_not_expand_unselected_siblings() {
        let mut program = IrProgram::new(
            IrEntryMode::Script,
            vec![import("std.group", Some("chosen"))],
            IrSpan::new(0, 1),
        );
        program.modules = vec![
            module("stdlib.group.chosen", vec![import("std.text", None)]),
            module("stdlib.group.unused", vec![import("std.cmath", None)]),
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

    #[test]
    /// 相同的源码路径按入口和标准库模块各自的身份解释。
    fn short_import_resolution_uses_the_owner() {
        let mut program = IrProgram::new(
            IrEntryMode::Script,
            vec![import("json", None), import("std.yaml", None)],
            IrSpan::new(0, 1),
        );
        program.modules = vec![
            module("stdlib.yaml", vec![import("json", None)]),
            module("stdlib.json", vec![]),
            module("json", vec![]),
        ];
        let imports = ModuleImports::new(&program);
        for (statement, expected) in [
            (&program.body[0], "json"),
            (&program.modules[0].body[0], "stdlib.json"),
        ] {
            let IrStatementKind::Import { items, .. } = &statement.kind else {
                unreachable!();
            };
            let resolved = imports.get(&items[0]);
            assert_eq!(resolved.module.unwrap().name, expected);
        }
        assert_eq!(
            imports.reachable,
            ["json", "stdlib.json", "stdlib.yaml"]
                .map(str::to_owned)
                .into()
        );
    }
}
