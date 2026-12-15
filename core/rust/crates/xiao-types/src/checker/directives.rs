//! 内部纯类型类别、语句归属和检查完成后的指令结算。

use super::TypeChecker;
use crate::diagnostics::*;
use xiao_diagnostics::{Diagnostic, DiagnosticParam};
use xiao_source::SourceSpan;
use xiao_syntax::{Program, TypeDirectiveKind};

/// 已审计的纯类型编号；混用的调用错误必须在产生处显式分类。
pub(super) fn is_pure_type_code(code: &str, message_id: &str) -> bool {
    matches!(
        code,
        FUNCTION_DECLARATION_CODE
            | FUNCTION_RETURN_CODE
            | FUNCTION_INFERENCE_CODE
            | CONDITION_TYPE_CODE
            | ITERABLE_TYPE_CODE
            | RIGID_TYPE_PARAMETER_CODE
    ) && message_id != "x04.type.return_outside_function"
}

/// 文件级指令新增的静态类型类别；能力错误默认不可过滤。
pub(super) fn is_file_type_code(code: &str) -> bool {
    matches!(
        code,
        UNDEFINED_NAME_CODE
            | DUPLICATE_DECLARATION_CODE
            | UNINITIALIZED_READ_CODE
            | ASSIGNMENT_TYPE_MISMATCH_CODE
            | INVALID_OPERANDS_CODE
            | INVALID_CONVERSION_CODE
            | ARITHMETIC_ERROR_CODE
            | NON_CONSTANT_CODE
            | UNIFICATION_ERROR_CODE
            | CONTAINER_TYPE_MISMATCH_CODE
            | DUPLICATE_CONTAINER_KEY_CODE
            | INVALID_CONTAINER_PATH_CODE
            | CONTAINER_INDEX_OUT_OF_BOUNDS_CODE
            | CONTAINER_KEY_NOT_FOUND_CODE
            | INVALID_DECLARATION_PATH_CODE
            | SELECTOR_UNORDERED_CONTAINER_CODE
            | SELECTOR_INVALID_STEP_CODE
            | SELECTOR_INVALID_RANDOM_COUNT_CODE
            | SELECTOR_RANDOM_EXHAUSTED_CODE
            | SELECTOR_ASSIGNMENT_CODE
            | RANDOM_SEED_CODE
            | RANDOM_SEED_ARITY_CODE
            | SET_ELEMENT_TYPE_MISMATCH_CODE
            | SET_UNHASHABLE_ELEMENT_CODE
            | SET_DUPLICATE_ELEMENT_CODE
            | SET_CONSTRUCTOR_ARITY_CODE
            | SET_MEMBERSHIP_TYPE_CODE
            | SET_INDEX_UNSUPPORTED_CODE
            | SET_OPERATION_TYPE_CODE
            | SET_COMPARISON_TYPE_CODE
            | SET_GENERIC_UNHASHABLE_CODE
            | SET_METHOD_RECEIVER_CODE
            | SET_METHOD_VALUE_CODE
            | SET_METHOD_UNKNOWN_CODE
            | DICT_METHOD_RECEIVER_CODE
            | DICT_METHOD_VALUE_CODE
            | DICT_METHOD_UNKNOWN_CODE
    )
}

impl TypeChecker<'_> {
    /// 普通调用形状和参数类型错误的显式纯类型入口。
    pub(super) fn pure_call_error_with_params(
        &mut self,
        code: &'static str,
        message_id: &'static str,
        span: SourceSpan,
        message: String,
        params: impl IntoIterator<Item = (String, DiagnosticParam)>,
    ) {
        self.classified_type_error((code, message_id), span, message, params, true);
    }

    /// 内建契约、能力和线程局部承载限制沿用原编号，但不可抑制。
    pub(super) fn protected_call_error(&mut self, span: SourceSpan, message: &str) {
        self.type_error(
            FUNCTION_CALL_CODE,
            "x04.type.call_argument",
            span,
            message.to_owned(),
        );
    }

    /// 正常检查使用当前语句；预登记和延迟推断按 AST 区间定位最小声明。
    pub(super) fn directive_owner(&self, span: SourceSpan) -> Option<SourceSpan> {
        self.current_statement.or_else(|| {
            self.statement_spans
                .iter()
                .copied()
                .filter(|owner| owner.start() <= span.start() && owner.end() >= span.end())
                .min_by_key(|owner| owner.len())
        })
    }

    /// 检查完整运行后过滤诊断；不影响推断、恢复、运行时检查计划或去重。
    pub(super) fn apply_type_directives(&mut self, program: &Program) {
        let file_scopes = program
            .type_directives
            .iter()
            .filter(|directive| directive.kind == TypeDirectiveKind::Nochak)
            .filter_map(|directive| directive.target)
            .collect::<Vec<_>>();
        let in_file_scope = |span: SourceSpan| {
            file_scopes
                .iter()
                .any(|scope| scope.start() <= span.start() && span.end() <= scope.end())
        };
        let mut suppressed = self
            .diagnostics
            .iter()
            .zip(&self.file_type_errors)
            .map(|(diagnostic, pure)| *pure && diagnostic.span().is_some_and(in_file_scope))
            .collect::<Vec<_>>();
        let mut unused = Vec::new();
        for directive in &program.type_directives {
            if matches!(
                directive.kind,
                TypeDirectiveKind::Nochak | TypeDirectiveKind::Hook(..)
            ) || in_file_scope(directive.span)
            {
                continue;
            }
            let mut hit = false;
            if let Some(target) = directive.target {
                for (index, owner) in self.directive_owners.iter().enumerate() {
                    if *owner == Some(target) {
                        suppressed[index] = true;
                        hit = true;
                    }
                }
            }
            if directive.target.is_none() || directive.kind == TypeDirectiveKind::Expect && !hit {
                let reason = if directive.target.is_none() {
                    "no_target"
                } else {
                    "no_type_error"
                };
                unused.push(
                    Diagnostic::error_at(
                        TYPE_DIRECTIVE_CODE,
                        "x24.type.unused_directive",
                        directive.span,
                        "未使用类型检查指令".to_owned(),
                    )
                    .with_params([(
                        "reason".to_owned(),
                        DiagnosticParam::Text(reason.to_owned()),
                    )]),
                );
            }
        }
        let mut index = 0;
        self.diagnostics.retain(|_| {
            let keep = !suppressed[index];
            index += 1;
            keep
        });
        self.diagnostics.extend(unused);
    }
}
