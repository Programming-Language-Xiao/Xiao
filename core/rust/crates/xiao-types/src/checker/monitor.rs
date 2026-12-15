//! 标链诊断、声明身份解析和监视引用只读规则。
use super::TypeChecker;
use crate::diagnostics::TABLE_VISIBILITY_CODE;
use crate::types::Type;
use std::collections::BTreeSet;
use xiao_source::SourceSpan;
use xiao_syntax::{Expression, LabelKind, MonitorReference, Program};
use xiao_syntax::{
    FHOOK_DUPLICATE_CODE, FHOOK_READ_ONLY_CODE, FHOOK_REFERENCE_CODE, FHOOK_RESOLUTION_CODE,
    FHOOK_TARGET_CODE,
};

impl TypeChecker<'_> {
    /// 登记有效函数标，重复标保留同一声明身份。
    pub(super) fn register_monitor_labels(&mut self, program: &Program) {
        for statement in &program.statements {
            match statement {
                xiao_syntax::Statement::Function { name, span, .. } => {
                    self.hook_function_candidates
                        .entry((None, xiao_syntax::name_identity(*name, self.source)))
                        .or_default()
                        .push(*span);
                }
                xiao_syntax::Statement::Table { name, body, .. } => {
                    for statement in body {
                        if let xiao_syntax::Statement::Function {
                            name: method, span, ..
                        } = statement
                        {
                            self.hook_function_candidates
                                .entry((
                                    Some(self.name_key(*name)),
                                    xiao_syntax::name_identity(*method, self.source),
                                ))
                                .or_default()
                                .push(*span);
                        }
                    }
                }
                _ => {}
            }
        }
        for (index, label) in program.type_directives.iter().enumerate() {
            let LabelKind::Hook(kind, form) = label.kind else {
                continue;
            };
            if let Some(target) = label.target {
                if !self.monitor_declarations.insert((target, kind)) {
                    self.type_error(
                        FHOOK_DUPLICATE_CODE,
                        "x25.label.fhook.duplicate",
                        label.span,
                        "同一函数同一族重复标".to_owned(),
                    );
                }
            } else {
                let mut last = label;
                if matches!(form, xiao_syntax::LabelForm::Adjacent) {
                    for next in program.type_directives.iter().skip(index + 1) {
                        if next.kind == LabelKind::Nochak
                            || next.indentation != label.indentation
                            || self
                                .source
                                .position_at(next.span.start())
                                .expect("标位置")
                                .line
                                != self
                                    .source
                                    .position_at(last.span.start())
                                    .expect("标位置")
                                    .line
                                    + 1
                        {
                            break;
                        }
                        last = next;
                    }
                }
                self.type_error(
                    FHOOK_TARGET_CODE,
                    "x25.label.fhook.invalid_target",
                    last.span,
                    "标没有当前作用域的唯一函数目标".to_owned(),
                );
            }
        }
    }

    /// 按声明身份读取注册标集合；不按函数名猜测。
    pub(super) fn hooks_for(&self, span: SourceSpan) -> BTreeSet<xiao_syntax::HookKind> {
        self.monitor_declarations
            .iter()
            .filter_map(|(target, kind)| (*target == span).then_some(*kind))
            .collect()
    }

    /// 读取声明身份；导入接口与本地表解析共用现有签名/绑定。
    pub(super) fn check_monitor_reference(&mut self, reference: &MonitorReference) -> Type {
        let boolean = Type::Scalar(reference.kind.descriptor().ty);
        if reference.module_scope && self.current_table.is_none() {
            self.type_error(
                FHOOK_REFERENCE_CODE,
                "x25.label.fhook.invalid_reference",
                reference.span,
                "模块锚点只能用于表体内".to_owned(),
            );
            return boolean;
        }
        let saved_environment = reference.module_scope.then(|| {
            let saved = self.environment.clone();
            while self.environment.depth() > 1 {
                self.environment.pop_scope();
            }
            saved
        });
        let result = self.resolve_monitor_reference(reference, boolean);
        if let Some(environment) = saved_environment {
            self.environment = environment;
        }
        result
    }

    /// 在已选择的模块/当前环境内按现有签名查找声明。
    fn resolve_monitor_reference(&mut self, reference: &MonitorReference, boolean: Type) -> Type {
        let path = &reference.path;
        if self.current_table.is_some() && !reference.module_scope && path.len() != 1 {
            self.type_error(
                FHOOK_RESOLUTION_CODE,
                "x25.label.fhook.unresolved_reference",
                reference.span,
                "表体外部路径需要模块锚点".to_owned(),
            );
            return boolean;
        }
        let last = *path.last().expect("非空监视路径");
        let key = self.name_key(last);
        let current_table = self.current_table.as_ref().map(|frame| frame.name.clone());
        let local_table = if !reference.module_scope && current_table.is_some() && path.len() == 1 {
            current_table.clone()
        } else if path.len() == 2 {
            let table_key = self.name_key(path[0]);
            // 使用当前绑定确认表名，避免被局部同名值遮蔽后继续匹配旧表。
            self.environment
                .lookup(&table_key)
                .and_then(|binding| match &binding.scheme.ty {
                    Type::Table(table) => Some(table.name.clone()),
                    _ => None,
                })
        } else {
            None
        };
        let mut module = None;
        let signature = if let Some(table) = local_table {
            let table_key = if table.starts_with("ascii:") {
                table.clone()
            } else {
                format!("ascii:{table}")
            };
            if self
                .hook_function_candidates
                .get(&(
                    Some(table_key),
                    xiao_syntax::name_identity(last, self.source),
                ))
                .is_none_or(|spans| spans.len() != 1)
            {
                self.type_error(
                    FHOOK_RESOLUTION_CODE,
                    "x25.label.fhook.unresolved_reference",
                    reference.span,
                    "表方法目标不唯一".to_owned(),
                );
                return boolean;
            }
            let member = self
                .table_signature(&table)
                .and_then(|table| {
                    table
                        .members
                        .iter()
                        .find(|(name, _)| same_name(name, &key))
                        .map(|(_, member)| member)
                })
                .cloned();
            if let Some(member) = &member {
                if !member.is_public() && current_table.as_deref() != Some(table.as_str()) {
                    self.type_error(
                        TABLE_VISIBILITY_CODE,
                        "x05.type.private_table_member",
                        last.span,
                        "私有方法只能在表内访问".to_owned(),
                    );
                    return boolean;
                }
            }
            member.and_then(|member| member.function)
        } else if path.len() == 1 {
            let imported = self.imported_function_signature(&Expression::Name(last));
            if imported.is_some() {
                module = self.imported_function_module(&Expression::Name(last));
                imported
            } else if current_table.is_none() || reference.module_scope {
                self.function_signatures
                    .iter()
                    .find(|(name, _)| same_name(name, &key))
                    .map(|(_, signature)| signature)
                    .filter(|signature| {
                        self.environment.lookup(&key).is_some_and(|binding| {
                            matches!(binding.scheme.ty, Type::Function { .. })
                        }) && !self.environment.has_binding_since(&key, 2)
                            && self
                                .hook_function_candidates
                                .get(&(None, xiao_syntax::name_identity(last, self.source)))
                                .is_some_and(|spans| spans.as_slice() == [signature.span])
                    })
                    .cloned()
            } else {
                None
            }
        } else {
            let mut object = Expression::Name(path[0]);
            for member in &path[1..path.len() - 1] {
                let span = self
                    .source
                    .span(object.span().start(), member.span.end())
                    .expect("路径区间");
                object = Expression::Member {
                    object: Box::new(object),
                    member: *member,
                    span,
                };
            }
            if let Some(identity) = self.imported_namespace_path(&object) {
                // 缺失/私有导出沿用模块检查能力，不推测额外模块路径。
                if self
                    .module_member_check
                    .and_then(|check| check(&identity, last.unquoted_text(self.source), last.span))
                    .is_some()
                {
                    self.type_error(
                        FHOOK_RESOLUTION_CODE,
                        "x25.label.fhook.unresolved_reference",
                        reference.span,
                        "模块目标不可访问".to_owned(),
                    );
                    return boolean;
                }
                module = Some(identity.clone());
                self.module_functions
                    .get(&identity)
                    .and_then(|members| {
                        members
                            .iter()
                            .find(|(name, _)| same_name(name, &key))
                            .map(|(_, member)| member)
                    })
                    .cloned()
            } else {
                None
            }
        };
        if let Some(signature) =
            signature.filter(|signature| signature.hooks.contains(&reference.kind))
        {
            self.monitor_references
                .insert(reference.span, (module, signature.span, reference.kind));
        } else {
            self.type_error(
                FHOOK_RESOLUTION_CODE,
                "x25.label.fhook.unresolved_reference",
                reference.span,
                "监视路径没有唯一且已标记的函数声明".to_owned(),
            );
        }
        boolean
    }

    /// 写上下文沿分组、成员和选择器的根目标检查；读取索引中的监视值不算写。
    pub(super) fn reject_monitor_write(&mut self, target: &Expression) -> bool {
        let root = match target {
            Expression::Name(name) => name.monitor_reference(self.source).map(|_| name.span),
            Expression::Group { expression, .. } => return self.reject_monitor_write(expression),
            Expression::Member { object, .. } => return self.reject_monitor_write(object),
            Expression::Selector { source, .. } => return self.reject_monitor_write(source),
            _ => None,
        };
        if let Some(span) = root {
            self.type_error(
                FHOOK_READ_ONLY_CODE,
                "x25.label.fhook.read_only",
                span,
                "监视变量只读".to_owned(),
            );
            true
        } else {
            false
        }
    }
}

/// 反引号 Name 的两个合法转义先解码再比较，不按源文本猜声明。
fn same_name(left: &str, right: &str) -> bool {
    fn decoded(key: &str) -> String {
        if let Some(name) = key.strip_prefix("backtick:") {
            let mut output = String::from("backtick:");
            let mut chars = name.chars();
            while let Some(ch) = chars.next() {
                if ch == '\\' {
                    if let Some(escaped) = chars.next() {
                        output.push(escaped);
                    }
                } else {
                    output.push(ch);
                }
            }
            output
        } else {
            key.to_owned()
        }
    }
    decoded(left) == decoded(right)
}
