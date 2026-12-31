//! 表达式类型检查、运算推导和调用检查。
//!
//! 表达式模块负责递归类型化并保留原有诊断/运行时检查顺序；
//! 容器、函数和表的专门规则仍由各自子模块提供。

use xiao_diagnostics::{DiagnosticParam, error_kind_of};
use xiao_intrinsics::{
    CMATH_DECLARATIONS, IntrinsicKind, ValueType, cmath_parameters, env_parameters, fs_parameters,
    log_parameters, time_parameters,
};
use xiao_source::SourceSpan;
use xiao_syntax::{
    BinaryOperator, CallArgument, CallArgumentKind, Expression, FunctionParameterKind, LiteralKind,
    ScalarType, UnaryOperator,
};

use crate::containers::{ArrayType, DictType};
use crate::conversion::{ConversionKind, can_assign, classify_conversion, is_numeric};
use crate::diagnostics::*;
use crate::functions::{FunctionParameterSignature, FunctionSignature};
use crate::numeric::{
    binary_scalar_type, is_decimal_integer, parse_float_literal, parse_integer_literal,
};
use crate::types::Type;

use super::{RuntimeCheckKind, TypeChecker, TypedNode};

/// 将宿主库声明中的语言类型映射到已有类型。
fn host_intrinsic_type(value: ValueType) -> Type {
    match value {
        ValueType::Str => Type::scalar(ScalarType::Str),
        ValueType::Int => Type::scalar(ScalarType::Int),
        ValueType::Bool => Type::scalar(ScalarType::Bool),
        ValueType::StrArray => Type::array(Type::scalar(ScalarType::Str)),
        ValueType::StrArrayArray => Type::array(Type::array(Type::scalar(ScalarType::Str))),
        ValueType::IntArrayArray => Type::array(Type::array(Type::scalar(ScalarType::Int))),
        ValueType::StrIntDict => Type::DictTable(DictType::open(Type::scalar(ScalarType::Int))),
        ValueType::StrIntArrayDict => {
            Type::DictTable(DictType::open(Type::array(Type::scalar(ScalarType::Int))))
        }
        ValueType::StrStrDict => Type::DictTable(DictType::open(Type::scalar(ScalarType::Str))),
        ValueType::None => Type::None,
        ValueType::Lint => Type::scalar(ScalarType::Lint),
        ValueType::Lfloat => Type::scalar(ScalarType::Lfloat),
        ValueType::Float => Type::scalar(ScalarType::Float),
        ValueType::FloatArray => Type::array(Type::scalar(ScalarType::Float)),
        ValueType::IntArray => Type::array(Type::scalar(ScalarType::Int)),
        ValueType::JsonValue => Type::JsonValue,
        ValueType::Decimal => Type::Decimal,
        ValueType::Fraction => Type::Fraction,
        ValueType::RandomState => Type::RandomState,
        ValueType::RegexProgram => Type::RegexProgram,
        ValueType::Secret => Type::Secret,
        ValueType::AeadKey => Type::AeadKey,
        ValueType::TlsSession => Type::TlsSession,
        ValueType::HttpClient => Type::HttpClient,
        ValueType::HttpResponse => Type::HttpResponse,
        ValueType::RedisConnection => Type::RedisConnection,
        ValueType::RedisResult => Type::RedisResult,
        ValueType::HttpServer => Type::HttpServer,
        ValueType::HttpRequest => Type::HttpRequest,
        ValueType::SqliteConn => Type::SqliteConn,
        ValueType::SqliteStmt => Type::SqliteStmt,
        ValueType::SqliteTx => Type::SqliteTx,
        ValueType::SqliteResult => Type::SqliteResult,
        ValueType::PostgresConn => Type::PostgresConn,
        ValueType::PostgresTx => Type::PostgresTx,
        ValueType::PostgresStmt => Type::PostgresStmt,
        ValueType::PostgresResult => Type::PostgresResult,
        ValueType::MysqlConn => Type::MysqlConn,
        ValueType::MysqlStmt => Type::MysqlStmt,
        ValueType::MysqlTx => Type::MysqlTx,
        ValueType::MysqlResult => Type::MysqlResult,
        _ => unreachable!("固定的宿主库类型"),
    }
}

impl<'source> TypeChecker<'source> {
    /// 显式lfloat声明的直接字面量沿文本接纳，不先窄化为宿主f64。
    ///
    /// 预算错误留到Runtime构造处正常捕获；不处理二元算术或新增转换组合。
    pub(super) fn check_lfloat_declaration_literal(
        &mut self,
        expression: &Expression,
    ) -> Option<Type> {
        match expression {
            Expression::Literal {
                kind: LiteralKind::Float,
                span,
            } => {
                let text = self.source.slice(*span).replace('_', "");
                if matches!(
                    crate::numeric_text::validate_numeric_text(
                        &text,
                        crate::numeric_text::NumericTextKind::Decimal
                    ),
                    Err(crate::numeric_text::NumericTextError::InvalidSyntax)
                ) {
                    return None;
                }
            }
            Expression::Group { expression, .. } => {
                self.check_lfloat_declaration_literal(expression)?;
            }
            Expression::Unary {
                operator: UnaryOperator::Plus | UnaryOperator::Minus,
                operand,
                ..
            } => {
                self.check_lfloat_declaration_literal(operand)?;
            }
            _ => return None,
        }
        let ty = Type::scalar(ScalarType::Lfloat);
        self.runtime_numeric_spans
            .insert((expression.span().start(), expression.span().end()));
        self.nodes.push(TypedNode {
            span: expression.span(),
            ty: ty.clone(),
        });
        Some(ty)
    }

    /// 递归检查表达式并记录其旁路类型。
    pub(super) fn check_expression(&mut self, expression: &Expression) -> Type {
        let ty = match expression {
            Expression::Literal { kind, span } => self.literal_type(*kind, *span),
            Expression::Name(name) => self.check_name(*name),
            Expression::ArrayLiteral { .. }
            | Expression::TupleLiteral { .. }
            | Expression::DictTableLiteral { .. }
            | Expression::DictColumnLiteral { .. }
            | Expression::SetLiteral { .. } => self.check_container_expression(expression),
            Expression::Group { expression, .. } => self.check_expression(expression),
            Expression::Unary {
                operator,
                operand,
                span,
            } => self.check_unary(*operator, operand, *span),
            Expression::Binary {
                operator,
                left,
                right,
                span,
            } => self.check_binary(*operator, left, right, *span),
            Expression::Call {
                callee,
                arguments,
                span,
            } => self.check_call(callee, arguments, *span),
            Expression::NewCall {
                callee,
                arguments,
                span,
            } => self.check_new_call(callee, arguments, *span),
            Expression::Member {
                object,
                member,
                span,
            } => self.check_table_member_expression(object, *member, *span),
            Expression::Cast {
                expression,
                target,
                span,
            } => self.check_cast(expression, *target, *span),
            Expression::Selector {
                source,
                step,
                selector,
                span,
            } => self.check_container_selector(source, step.as_deref(), selector, *span),
        };
        if matches!(ty, Type::Scalar(ScalarType::Lint | ScalarType::Lfloat)) {
            self.runtime_numeric_spans
                .insert((expression.span().start(), expression.span().end()));
        }
        self.nodes.push(TypedNode {
            span: expression.span(),
            ty: ty.clone(),
        });
        ty
    }

    /// 将字面量类别和文本映射为静态标量类型。
    fn literal_type(&mut self, kind: LiteralKind, span: SourceSpan) -> Type {
        match kind {
            LiteralKind::Integer => {
                let text = self.source.slice(span);
                match parse_integer_literal(text) {
                    Ok(value) if (i64::MIN as i128..=i64::MAX as i128).contains(&value) => {
                        Type::scalar(ScalarType::Int)
                    }
                    Ok(_) => Type::scalar(ScalarType::Lint),
                    Err(_error) if is_decimal_integer(text) => Type::scalar(ScalarType::Lint),
                    Err(error) => {
                        self.numeric_error(span, BinaryOperator::Add, error);
                        Type::Dynamic
                    }
                }
            }
            LiteralKind::Float => match parse_float_literal(self.source.slice(span)) {
                Ok(_) => Type::scalar(ScalarType::Float),
                Err(error) => {
                    self.numeric_error(span, BinaryOperator::Add, error);
                    Type::Dynamic
                }
            },
            LiteralKind::String => Type::scalar(ScalarType::Str),
            LiteralKind::Boolean => Type::scalar(ScalarType::Bool),
            LiteralKind::None => Type::None,
        }
    }

    /// 查找名称、检查初始化状态并实例化其类型方案。
    fn check_name(&mut self, name: xiao_syntax::Name) -> Type {
        if let Some(reference) = name.monitor_reference(self.source) {
            return self.check_monitor_reference(&reference);
        }
        let key = self.name_key(name);
        if !self.is_checking_unreachable() {
            self.check_consumed_concurrency_binding(&key, name.span);
        }
        let Some(binding) = self.environment.lookup(&key).cloned() else {
            self.undefined_name(name);
            return Type::Dynamic;
        };
        if !binding.initialized {
            self.type_error(
                UNINITIALIZED_READ_CODE,
                "x02.type.uninitialized_read",
                name.span,
                format!("名称 {} 在赋值前不能读取", self.display_name(name)),
            );
        }
        let instantiated = self.instantiate_checked(binding.scheme(), name.span);
        let ty = self.context.apply(&instantiated);
        if ty.is_request_handle()
            && let Some(frame) = &self.current_function
            && !self.environment.has_binding_since(&key, frame.scope_depth)
        {
            self.check_data_storage(&ty, name.span);
        }
        ty
    }

    /// 检查一元运算的操作数和结果类型。
    fn check_unary(
        &mut self,
        operator: UnaryOperator,
        operand: &Expression,
        span: SourceSpan,
    ) -> Type {
        let operand_type = self.check_expression(operand);
        if operand_type.is_dynamic() {
            self.push_runtime_check(span, RuntimeCheckKind::Arithmetic);
            return if operator == UnaryOperator::Not {
                Type::scalar(ScalarType::Bool)
            } else {
                Type::Dynamic
            };
        }
        if let Type::Variable(variable) = &operand_type {
            if operator == UnaryOperator::Not {
                let boolean = Type::scalar(ScalarType::Bool);
                match self.context.unify(&Type::Variable(*variable), &boolean) {
                    Ok(_) => return boolean,
                    Err(error) => {
                        self.unification_error(span, error);
                        return Type::Dynamic;
                    }
                }
            } else {
                // 一元正负只能约束“数值族”；具体宽度由返回值、赋值或
                // 调用点继续统一。暂不把未知参数错误地降成 dynamic。
                return Type::Variable(*variable);
            }
        }
        match operator {
            UnaryOperator::Not if operand_type.is_bool() => Type::scalar(ScalarType::Bool),
            UnaryOperator::Plus | UnaryOperator::Minus if operand_type.is_numeric() => {
                let result = operand_type.clone();
                if let Type::Scalar(scalar) = result {
                    if let Some(value) = self.eval_const(operand) {
                        match super::constant::eval_const_unary(operator, value) {
                            Some(Err(error)) => {
                                self.numeric_error(span, BinaryOperator::Add, error)
                            }
                            Some(Ok(value)) => {
                                if let Err(error) = self.check_constant_target(&value, scalar) {
                                    self.numeric_error(span, BinaryOperator::Add, error);
                                }
                            }
                            None => {}
                        }
                    } else if matches!(
                        scalar,
                        ScalarType::Sint | ScalarType::Int | ScalarType::Sfloat | ScalarType::Float
                    ) {
                        self.push_runtime_check(span, RuntimeCheckKind::NumericRange);
                    }
                }
                result
            }
            _ => {
                self.type_error(
                    INVALID_OPERANDS_CODE,
                    "x02.type.invalid_unary_operand",
                    span,
                    format!("一元运算 {} 不能作用于 {}", operator.as_str(), operand_type),
                );
                Type::Dynamic
            }
        }
    }

    /// 检查二元运算、数值提升和编译期算术错误。
    fn check_binary(
        &mut self,
        operator: BinaryOperator,
        left: &Expression,
        right: &Expression,
        span: SourceSpan,
    ) -> Type {
        if matches!(operator, BinaryOperator::In | BinaryOperator::NotIn) {
            return self.check_set_membership(operator, left, right, span);
        }
        let left_type = self.check_expression(left);
        let right_type = self.check_expression(right);
        if matches!(operator, BinaryOperator::Is | BinaryOperator::IsNot)
            || left_type.is_data_value()
            || right_type.is_data_value()
        {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.invalid_binary_operands",
                span,
                format!(
                    "运算 {} 不能作用于 {} 和 {}",
                    operator.as_str(),
                    left_type,
                    right_type
                ),
            );
            return Type::Dynamic;
        }
        self.check_data_storage(&left_type, left.span());
        self.check_data_storage(&right_type, right.span());
        if super::set_operations::should_attempt_set_semantics(operator, &left_type, &right_type) {
            return self
                .check_set_operation_types(operator, &left_type, &right_type, span)
                .result;
        }
        if let Some(result) =
            self.infer_binary_with_variables(operator, &left_type, &right_type, span)
        {
            return result;
        }
        let mut operation_valid = false;
        let result = match (&left_type, &right_type) {
            (Type::Dynamic, _) | (_, Type::Dynamic) => {
                self.push_runtime_check(span, RuntimeCheckKind::Arithmetic);
                Type::Dynamic
            }
            (Type::Scalar(left), Type::Scalar(right)) => {
                match binary_scalar_type(operator, *left, *right) {
                    Ok(result) => {
                        operation_valid = true;
                        Type::scalar(result)
                    }
                    Err(error) => {
                        self.numeric_error(span, operator, error);
                        Type::Dynamic
                    }
                }
            }
            _ => {
                self.type_error(
                    INVALID_OPERANDS_CODE,
                    "x02.type.invalid_binary_operands",
                    span,
                    format!(
                        "运算 {} 不能作用于 {} 和 {}",
                        operator.as_str(),
                        left_type,
                        right_type
                    ),
                );
                Type::Dynamic
            }
        };
        let constant_known = if operation_valid {
            self.check_constant_binary_result(operator, span, left, right, &result)
        } else {
            false
        };
        if operation_valid
            && !constant_known
            && let (Type::Scalar(left), Type::Scalar(right), Type::Scalar(result)) =
                (&left_type, &right_type, &result)
            && super::constant::binary_requires_runtime_check(operator, *left, *right, *result)
        {
            self.push_runtime_check(
                span,
                if operator == BinaryOperator::Divide
                    || operator == BinaryOperator::FloorDivide
                    || operator == BinaryOperator::Remainder
                {
                    RuntimeCheckKind::Arithmetic
                } else {
                    RuntimeCheckKind::NumericRange
                },
            );
        }
        result
    }

    /// 在函数签名仍含类型变量时建立最小的二元运算约束。
    ///
    /// 函数体通常先于调用点检查；如果这里把未知参数立即当成非法
    /// 操作数，合法的 `def f(x) -> int` 也无法由返回值或后续调用完成
    /// 推断。该辅助只处理可局部确定的标量约束，其余情况仍交给统一器
    /// 或最终的“无法推断”诊断，不把未知值静默改成动态类型。
    fn infer_binary_with_variables(
        &mut self,
        operator: BinaryOperator,
        left: &Type,
        right: &Type,
        span: SourceSpan,
    ) -> Option<Type> {
        let left = self.context.apply(left);
        let right = self.context.apply(right);
        let left_variable = matches!(left, Type::Variable(_));
        let right_variable = matches!(right, Type::Variable(_));
        if !left_variable && !right_variable {
            return None;
        }

        let is_comparison = matches!(
            operator,
            BinaryOperator::Equal
                | BinaryOperator::NotEqual
                | BinaryOperator::Less
                | BinaryOperator::LessEqual
                | BinaryOperator::Greater
                | BinaryOperator::GreaterEqual
        );
        if matches!(operator, BinaryOperator::And | BinaryOperator::Or) {
            return self.infer_variable_boolean(&left, &right, left_variable, right_variable, span);
        }
        if left_variable && right_variable {
            return self.infer_binary_with_two_variables(
                operator,
                &left,
                &right,
                is_comparison,
                span,
            );
        }

        let (variable, known, variable_on_left) = if left_variable {
            (&left, &right, true)
        } else {
            (&right, &left, false)
        };
        let Type::Scalar(known_scalar) = known else {
            return is_comparison.then_some(Type::scalar(ScalarType::Bool));
        };
        let candidate = Self::binary_variable_candidate(
            operator,
            *known_scalar,
            variable_on_left,
            is_comparison,
        )?;
        let candidate_type = Type::scalar(candidate);
        if let Err(error) = self.context.unify(variable, &candidate_type) {
            self.unification_error(span, error);
            return None;
        }
        let resolved_left = self.context.apply(&left);
        let resolved_right = self.context.apply(&right);
        if is_comparison {
            return Some(Type::scalar(ScalarType::Bool));
        }
        match (&resolved_left, &resolved_right) {
            (Type::Scalar(left), Type::Scalar(right)) => {
                binary_scalar_type(operator, *left, *right)
                    .ok()
                    .map(Type::scalar)
            }
            _ => Some(self.context.apply(&candidate_type)),
        }
    }

    /// 将参与布尔逻辑运算的类型变量统一为 `bool`。
    fn infer_variable_boolean(
        &mut self,
        left: &Type,
        right: &Type,
        left_variable: bool,
        right_variable: bool,
        span: SourceSpan,
    ) -> Option<Type> {
        let boolean = Type::scalar(ScalarType::Bool);
        let valid_left = !left_variable && left == &boolean;
        let valid_right = !right_variable && right == &boolean;
        if (valid_left || left_variable) && (valid_right || right_variable) {
            if left_variable {
                if let Err(error) = self.context.unify(left, &boolean) {
                    self.unification_error(span, error);
                    return None;
                }
            }
            if right_variable {
                if let Err(error) = self.context.unify(right, &boolean) {
                    self.unification_error(span, error);
                    return None;
                }
            }
            Some(boolean)
        } else {
            None
        }
    }

    /// 推导两个类型变量参与二元运算时的共同结果类型。
    fn infer_binary_with_two_variables(
        &mut self,
        operator: BinaryOperator,
        left: &Type,
        right: &Type,
        is_comparison: bool,
        span: SourceSpan,
    ) -> Option<Type> {
        if is_comparison {
            if let Err(error) = self.context.unify(left, right) {
                self.unification_error(span, error);
                return None;
            }
            return Some(Type::scalar(ScalarType::Bool));
        }
        if matches!(
            operator,
            BinaryOperator::Add
                | BinaryOperator::Subtract
                | BinaryOperator::Multiply
                | BinaryOperator::Divide
                | BinaryOperator::FloorDivide
                | BinaryOperator::Remainder
                | BinaryOperator::Power
        ) {
            if let Err(error) = self.context.unify(left, right) {
                self.unification_error(span, error);
                return None;
            }
            Some(self.context.apply(left))
        } else {
            None
        }
    }

    /// 根据已知标量和运算方向推导另一侧类型变量的候选标量。
    fn binary_variable_candidate(
        operator: BinaryOperator,
        known_scalar: ScalarType,
        variable_on_left: bool,
        is_comparison: bool,
    ) -> Option<ScalarType> {
        match operator {
            BinaryOperator::Add => {
                if known_scalar == ScalarType::Str
                    || is_numeric(known_scalar)
                    || (!variable_on_left && known_scalar == ScalarType::Bool)
                {
                    if known_scalar == ScalarType::Bool && variable_on_left {
                        None
                    } else if known_scalar == ScalarType::Bool {
                        Some(ScalarType::Int)
                    } else {
                        Some(known_scalar)
                    }
                } else {
                    None
                }
            }
            BinaryOperator::Subtract
            | BinaryOperator::Multiply
            | BinaryOperator::Divide
            | BinaryOperator::FloorDivide
            | BinaryOperator::Remainder
            | BinaryOperator::Power => {
                if is_numeric(known_scalar) {
                    Some(known_scalar)
                } else if !variable_on_left
                    && known_scalar == ScalarType::Bool
                    && matches!(operator, BinaryOperator::Subtract)
                {
                    Some(ScalarType::Int)
                } else {
                    None
                }
            }
            _ if is_comparison => Some(known_scalar),
            _ => None,
        }
    }
    /// 带源码位置的赋值兼容检查；刚性类型参数统一失败时保留 20F 诊断。
    pub(super) fn types_compatible_for_assignment_at(
        &mut self,
        source: &Type,
        target: &Type,
        span: SourceSpan,
    ) -> bool {
        let source = self.context.apply(source);
        let target = self.context.apply(target);
        if !source.free_vars().is_empty() || !target.free_vars().is_empty() {
            match self.context.unify(&source, &target) {
                Ok(_) => true,
                Err(error) => {
                    if matches!(error, crate::unify::UnifyError::RigidTypeParameter { .. }) {
                        self.type_error(
                            crate::diagnostics::RIGID_TYPE_PARAMETER_CODE,
                            "x04.type.rigid_type_parameter",
                            span,
                            error.to_string(),
                        );
                    }
                    false
                }
            }
        } else {
            can_assign(&source, &target)
        }
    }

    /// 检查常量二元运算的求值错误及结果宽度；动态表达式留给后端
    /// 的运行时检查，不在这里假装已经完成求值。
    pub(super) fn check_constant_binary_result(
        &mut self,
        operator: BinaryOperator,
        span: SourceSpan,
        left: &Expression,
        right: &Expression,
        result_type: &Type,
    ) -> bool {
        let (Some(left), Some(right)) = (self.eval_const(left), self.eval_const(right)) else {
            return false;
        };
        let Some(result) = super::constant::eval_const_binary(operator, left, right) else {
            return false;
        };
        match result {
            Err(error) => {
                self.numeric_error(span, operator, error);
                true
            }
            Ok(value) => {
                if let Type::Scalar(target) = result_type
                    && let Err(error) = self.check_constant_target(&value, *target)
                {
                    self.numeric_error(span, operator, error);
                }
                true
            }
        }
    }

    /// 检查并登记长度调用，复用 VM 已有的容器长度指令。
    fn check_length_call(&mut self, arguments: &[CallArgument], span: SourceSpan) -> Type {
        if let [argument] = arguments
            && argument.kind == CallArgumentKind::Positional
        {
            let value = self.check_expression(&argument.value);
            if value.is_container() || value.is_dynamic() || value == Type::scalar(ScalarType::Str)
            {
                self.length_calls.insert((span.start(), span.end()));
            } else {
                self.call_error(span, "len 需要字符串或容器");
            }
        } else {
            self.call_error(span, "len 需要一个位置参数");
        }
        Type::scalar(ScalarType::Int)
    }

    /// 检查标量转换、预留内建函数和 HM 函数调用。
    fn check_call(
        &mut self,
        callee: &Expression,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        if let Some(result) = self.check_error_constructor_call(callee, arguments, span) {
            return result;
        }
        if super::constant::is_random_seed_callee(callee, self.source) {
            return self.check_random_seed_call(arguments, span);
        }
        if let Some(result) = self.check_imported_function_call(callee, arguments, span) {
            return result;
        }
        if let Some(result) = self.check_dict_method_call(callee, arguments, span) {
            return result;
        }
        if let Some(result) = self.check_set_method_call(callee, arguments, span) {
            return result;
        }
        if let Some(result) = self.check_table_method_call(callee, arguments, span) {
            return result;
        }
        if let Some(result) = self.check_private_dict_builtin_call(callee, arguments, span) {
            return result;
        }
        if self.is_set_constructor(callee) {
            self.record_intrinsic_call(callee, span);
            return self.check_set_constructor(arguments, span);
        }
        if self.is_char_constructor(callee) {
            self.record_intrinsic_call(callee, span);
            return self.check_char_constructor(arguments, span);
        }
        if self
            .function_callee_key(callee)
            .is_some_and(|key| self.function_signatures.contains_key(&key))
        {
            self.check_expression(callee);
            return self
                .check_known_function_call(callee, arguments, span)
                .unwrap_or(Type::Dynamic);
        }
        if let Some(target) = self.scalar_callee(callee) {
            self.record_intrinsic_call(callee, span);
            return self.check_scalar_call(target, arguments, span);
        }
        if let Expression::Name(name) = callee
            && !name.backticked
            && name.unquoted_text(self.source) == "len"
            && self.environment.lookup(&self.name_key(*name)).is_none()
        {
            return self.check_length_call(arguments, span);
        }
        if let Some(declaration) = self.intrinsic_decl(callee)
            && declaration.kind == IntrinsicKind::Cmath
        {
            self.record_intrinsic_call(callee, span);
            return self.check_cmath_intrinsic_call(declaration, arguments, span);
        }
        if let Some(declaration) = self.intrinsic_decl(callee)
            && matches!(
                declaration.kind,
                IntrinsicKind::Time
                    | IntrinsicKind::Fs
                    | IntrinsicKind::Env
                    | IntrinsicKind::Log
                    | IntrinsicKind::Data
                    | IntrinsicKind::Crypto
                    | IntrinsicKind::Http
                    | IntrinsicKind::Sqlite
                    | IntrinsicKind::Postgres
                    | IntrinsicKind::Redis
                    | IntrinsicKind::Mysql
            )
        {
            self.record_intrinsic_call(callee, span);
            let parameters = time_parameters(declaration.id)
                .or_else(|| fs_parameters(declaration.id))
                .or_else(|| env_parameters(declaration.id))
                .or_else(|| log_parameters(declaration.id))
                .or_else(|| match declaration.vm_binding {
                    xiao_intrinsics::VmBinding::Data(operation) => Some(operation.parameters()),
                    xiao_intrinsics::VmBinding::Crypto(operation) => Some(operation.parameters()),
                    xiao_intrinsics::VmBinding::Http(operation) => Some(operation.parameters()),
                    xiao_intrinsics::VmBinding::Sqlite(operation) => Some(operation.parameters()),
                    xiao_intrinsics::VmBinding::Postgres(operation) => Some(operation.parameters()),
                    xiao_intrinsics::VmBinding::Redis(operation) => Some(operation.parameters()),
                    xiao_intrinsics::VmBinding::Mysql(operation) => Some(operation.parameters()),
                    _ => None,
                })
                .expect("宿主库形参已在契约表校验");
            let parameters: Vec<_> = parameters
                .iter()
                .map(|&(name, ty)| FunctionParameterSignature {
                    name: format!("ascii:{name}"),
                    kind: FunctionParameterKind::PositionalOrKeyword,
                    ty: host_intrinsic_type(ty),
                    has_default: false,
                })
                .collect();
            let signature = FunctionSignature::new(
                format!("ascii:{}", declaration.public_name),
                parameters,
                host_intrinsic_type(declaration.signature.return_type),
                span,
            );
            return self.check_function_arguments(&signature, arguments, span);
        }
        if let Some(declaration) = self.intrinsic_decl(callee)
            && declaration.kind == IntrinsicKind::Args
        {
            self.record_intrinsic_call(callee, span);
            let string = Type::scalar(ScalarType::Str);
            let result = match declaration.signature.return_type {
                ValueType::Str => string,
                ValueType::StrArray => Type::array(string),
                _ => unreachable!("固定的 args 返回类型"),
            };
            let signature = FunctionSignature::new(
                format!("ascii:{}", declaration.public_name),
                vec![],
                result,
                span,
            );
            return self.check_function_arguments(&signature, arguments, span);
        }
        if self
            .intrinsic_decl(callee)
            .is_some_and(|decl| decl.kind == IntrinsicKind::Input)
        {
            self.record_intrinsic_call(callee, span);
            if arguments.len() > 1 {
                self.type_error(
                    INVALID_OPERANDS_CODE,
                    "x02.type.call_arity",
                    span,
                    "input 最多接受一个提示参数".to_owned(),
                );
            }
            for argument in arguments {
                let argument_type = self.check_expression(&argument.value);
                if argument_type != Type::scalar(ScalarType::Str) {
                    self.type_error(
                        INVALID_OPERANDS_CODE,
                        "x02.type.call_argument",
                        argument.value.span(),
                        format!("input 提示参数必须是 str，实际为 {}", argument_type),
                    );
                }
            }
            return Type::scalar(ScalarType::Str);
        }
        if self
            .intrinsic_decl(callee)
            .is_some_and(|decl| decl.kind == IntrinsicKind::LfloatDivide)
        {
            self.record_intrinsic_call(callee, span);
            return self.check_lfloat_divide_call(arguments, span);
        }
        if self
            .intrinsic_decl(callee)
            .is_some_and(|decl| decl.kind == IntrinsicKind::ErrorCode)
        {
            self.record_intrinsic_call(callee, span);
            return self.check_error_code_call(arguments, span);
        }
        if self
            .intrinsic_decl(callee)
            .is_some_and(|decl| decl.kind == IntrinsicKind::Print)
        {
            self.record_intrinsic_call(callee, span);
            for argument in arguments {
                let actual = self.check_expression(&argument.value);
                self.check_data_storage(&actual, argument.span);
            }
            return Type::None;
        }
        if let Some(declaration) = self.intrinsic_decl(callee)
            && matches!(
                declaration.kind,
                IntrinsicKind::ResourceOpenFile
                    | IntrinsicKind::ResourceOpenDirectory
                    | IntrinsicKind::ResourceClose
                    | IntrinsicKind::ResourceReadText
                    | IntrinsicKind::ProcessSpawn
                    | IntrinsicKind::ProcessWait
                    | IntrinsicKind::ProcessClose
            )
        {
            self.record_intrinsic_call(callee, span);
            return self.check_resource_intrinsic_call(declaration.kind, arguments, span);
        }
        if let Some(declaration) = self.intrinsic_decl(callee)
            && matches!(
                declaration.kind,
                IntrinsicKind::SetAdd | IntrinsicKind::SetRemove | IntrinsicKind::ArrayPush
            )
        {
            self.record_intrinsic_call(callee, span);
            if declaration.kind == IntrinsicKind::ArrayPush {
                return self.check_array_push_intrinsic_call(arguments, span);
            }
            return self.check_set_mutation_intrinsic_call(declaration.kind, arguments, span);
        }
        self.check_function_value_call(callee, arguments, span)
    }

    /// 检查一元/二元 cmath 原语；使用冻结参数表和既有位置/命名匹配规则。
    fn check_cmath_intrinsic_call(
        &mut self,
        declaration: &'static xiao_intrinsics::IntrinsicDecl,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        let Some(parameters) = cmath_parameters(declaration.id) else {
            self.protected_call_error(span, "cmath intrinsic ID 缺少冻结参数表");
            return Type::Dynamic;
        };
        let Some((expected_name, _, _)) = declaration
            .id
            .get()
            .checked_sub(34)
            .and_then(|index| CMATH_DECLARATIONS.get(index as usize))
        else {
            self.protected_call_error(span, "cmath intrinsic ID 超出冻结范围");
            return Type::Dynamic;
        };
        if declaration.public_name != *expected_name
            || declaration.signature.return_type != ValueType::Float
            || declaration.signature.parameter != ValueType::Float
            || declaration.signature.arity
                != if parameters.len() == 1 {
                    xiao_intrinsics::Arity::One
                } else {
                    xiao_intrinsics::Arity::Two
                }
        {
            self.protected_call_error(span, "cmath intrinsic 声明签名与冻结参数表不一致");
            return Type::Dynamic;
        }
        let mut signature_parameters = Vec::with_capacity(parameters.len());
        for &(name, parameter_type) in parameters {
            if parameter_type != ValueType::Float {
                self.protected_call_error(span, "cmath intrinsic 参数表必须全部为 float");
                return Type::Dynamic;
            }
            signature_parameters.push(FunctionParameterSignature {
                name: format!("ascii:{name}"),
                kind: FunctionParameterKind::PositionalOrKeyword,
                ty: Type::scalar(ScalarType::Float),
                has_default: false,
            });
        }
        let signature = FunctionSignature::new(
            format!("ascii:cmath-{}", declaration.id.get()),
            signature_parameters,
            Type::scalar(ScalarType::Float),
            span,
        );
        self.check_function_arguments(&signature, arguments, span)
    }

    /// 显式除法只接受冻结四参数；动态类型和值域在调用时检查，保留实参求值顺序。
    fn check_lfloat_divide_call(&mut self, arguments: &[CallArgument], span: SourceSpan) -> Type {
        let shapes: Vec<_> = arguments
            .iter()
            .map(|argument| {
                if argument.name.as_ref().is_some_and(|name| name.backticked) {
                    return ("spread", None);
                }
                (
                    match argument.kind {
                        CallArgumentKind::Positional => "positional",
                        CallArgumentKind::Keyword => "keyword",
                        _ => "spread",
                    },
                    argument
                        .name
                        .as_ref()
                        .map(|name| name.unquoted_text(self.source)),
                )
            })
            .collect();
        let order = xiao_intrinsics::lfloat_divide_argument_order(&shapes);
        let actual: Vec<_> = arguments
            .iter()
            .map(|arg| self.check_expression(&arg.value))
            .collect();
        let Some(order) = order else {
            self.call_error(
                span,
                "lfloat_divide 需要 numerator、denominator、precision、rounding 四个必填参数",
            );
            return Type::scalar(ScalarType::Lfloat);
        };
        for (parameter, index) in order.into_iter().enumerate() {
            let expected = Type::scalar(match parameter {
                0 | 1 => ScalarType::Lfloat,
                2 => ScalarType::Int,
                _ => ScalarType::Str,
            });
            let actual = self.context.apply(&actual[index]);
            if actual != expected && !matches!(actual, Type::Dynamic | Type::Variable(_)) {
                self.pure_call_error_with_params(
                    FUNCTION_CALL_CODE,
                    "x04.type.call_argument_type",
                    arguments[index].value.span(),
                    format!("lfloat_divide 需要 {expected}，实际为 {actual}"),
                    [
                        (
                            "expected".to_owned(),
                            DiagnosticParam::Text(expected.to_string()),
                        ),
                        (
                            "actual".to_owned(),
                            DiagnosticParam::Text(actual.to_string()),
                        ),
                    ],
                );
            }
        }
        Type::scalar(ScalarType::Lfloat)
    }

    /// 内建错误读取只接受一个位置错误对象，动态边界在执行时检查。
    fn check_error_code_call(&mut self, arguments: &[CallArgument], span: SourceSpan) -> Type {
        let valid_shape = arguments.len() == 1
            && arguments[0].kind == CallArgumentKind::Positional
            && arguments[0].name.is_none();
        if !valid_shape {
            self.call_error(span, "error_code 必须接收一个位置参数");
        }
        for argument in arguments {
            let actual = self.check_expression(&argument.value);
            let actual = self.context.apply(&actual);
            if valid_shape && !matches!(actual, Type::Dynamic | Type::Variable(_)) {
                self.pure_call_error_with_params(
                    FUNCTION_CALL_CODE,
                    "x04.type.call_argument_type",
                    argument.value.span(),
                    format!("error_code 需要 Error，实际为 {actual}"),
                    [
                        (
                            "expected".to_owned(),
                            DiagnosticParam::Text("Error".to_owned()),
                        ),
                        (
                            "actual".to_owned(),
                            DiagnosticParam::Text(actual.to_string()),
                        ),
                    ],
                );
            }
        }
        Type::scalar(ScalarType::Str)
    }

    /// 检查标准库字典查询使用的编译器私有入口。
    ///
    /// 这些名称只在 `stdlib.dict` 源码中出现，不登记为 intrinsic，降低阶段
    /// 将其转换为专用 IR 动作并复用 Runtime 字典句柄。
    /// 检查标准库字典枚举/删除入口的参数和返回类型。
    fn check_private_dict_builtin_call(
        &mut self,
        callee: &Expression,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Option<Type> {
        let Expression::Name(name) = callee else {
            return None;
        };
        let operation = match name.unquoted_text(self.source) {
            "__dict_remove" => "remove",
            "__dict_keys" => "keys",
            "__dict_values" => "values",
            _ => return None,
        };
        let expected = if operation == "remove" { 2 } else { 1 };
        if arguments.len() != expected
            || arguments
                .iter()
                .any(|argument| argument.kind != CallArgumentKind::Positional)
        {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_arity",
                span,
                format!("字典私有入口 {operation} 参数数量不正确"),
            );
            return Some(Type::Dynamic);
        }
        let source_type = self.check_expression(&arguments[0].value);
        let value_type = match &source_type {
            Type::DictTable(dictionary) | Type::DictColumn(dictionary) => dictionary
                .open_value()
                .cloned()
                .or_else(|| {
                    let values = dictionary
                        .entries
                        .iter()
                        .map(|entry| (*entry.value).clone())
                        .collect::<Vec<_>>();
                    values.first().cloned()
                })
                .unwrap_or(Type::Dynamic),
            Type::Dynamic | Type::Variable(_) => Type::Dynamic,
            other => {
                self.type_error(
                    INVALID_OPERANDS_CODE,
                    "x02.type.call_argument",
                    arguments[0].value.span(),
                    format!("字典查询需要 dict，实际为 {other}"),
                );
                Type::Dynamic
            }
        };
        if operation == "remove" {
            let key_type = self.check_expression(&arguments[1].value);
            self.unify_or_report(
                &Type::scalar(ScalarType::Str),
                &key_type,
                arguments[1].value.span(),
                "x04.type.call_argument_type",
            );
            Some(Type::None)
        } else if operation == "keys" {
            Some(Type::array(Type::scalar(ScalarType::Str)))
        } else {
            Some(Type::array(value_type))
        }
    }

    /// 检查内部集合可变 intrinsic；公开库函数负责泛型关联和错误包装。
    fn check_set_mutation_intrinsic_call(
        &mut self,
        kind: IntrinsicKind,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        if arguments.len() != 2
            || arguments
                .iter()
                .any(|argument| argument.kind != CallArgumentKind::Positional)
        {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_arity",
                span,
                "集合变更 intrinsic 必须接收两个位置参数".to_owned(),
            );
            return Type::Dynamic;
        }
        let set_type = self.check_expression(&arguments[0].value);
        let element_type = self.check_expression(&arguments[1].value);
        if !matches!(set_type, Type::Set(_) | Type::Dynamic | Type::Variable(_)) {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_argument",
                arguments[0].value.span(),
                format!("集合变更 intrinsic 需要 set，实际为 {}", set_type),
            );
        }
        if crate::set_types::hashability(&element_type) == crate::set_types::Hashability::Unhashable
        {
            self.type_error(
                crate::diagnostics::SET_UNHASHABLE_ELEMENT_CODE,
                "x03.type.set_unhashable_element",
                arguments[1].value.span(),
                format!("类型 {} 不能作为集合元素", element_type),
            );
        }
        if kind == IntrinsicKind::SetRemove {
            Type::scalar(ScalarType::Bool)
        } else {
            Type::None
        }
    }

    /// 检查内部数组追加 intrinsic；公开标准库负责泛型接口，Runtime 负责共享句柄。
    fn check_array_push_intrinsic_call(
        &mut self,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        if arguments.len() != 2
            || arguments
                .iter()
                .any(|argument| argument.kind != CallArgumentKind::Positional)
        {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_arity",
                span,
                "数组追加 intrinsic 必须接收两个位置参数".to_owned(),
            );
            return Type::Dynamic;
        }
        let array_type = self.check_expression(&arguments[0].value);
        let value_type = self.check_expression(&arguments[1].value);
        self.check_data_storage(&value_type, arguments[1].value.span());
        if !matches!(
            array_type,
            Type::Array(_) | Type::Dynamic | Type::Variable(_)
        ) {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_argument",
                arguments[0].value.span(),
                format!("数组追加 intrinsic 需要 array，实际为 {}", array_type),
            );
        }
        if let Type::Array(array) = array_type {
            if let Some(element) = array.homogeneous_element()
                && !value_type.is_dynamic()
                && !crate::conversion::can_assign(&value_type, element)
            {
                self.type_error(
                    INVALID_OPERANDS_CODE,
                    "x02.type.call_argument",
                    arguments[1].value.span(),
                    format!("数组元素 {} 不符合 {}", value_type, element),
                );
            }
        }
        self.invalidate_array_length_after_mutation(&arguments[0].value);
        Type::None
    }

    /// 数组被原地修改后，绑定上的固定长度不再可靠；保留元素类型供后续检查使用。
    pub(super) fn invalidate_array_length_after_mutation(&mut self, expression: &Expression) {
        match expression {
            Expression::Name(name) => {
                let key = self.name_key(*name);
                let keys = self
                    .array_aliases
                    .get(&key)
                    .cloned()
                    .unwrap_or_else(|| std::iter::once(key.clone()).collect());
                for key in keys {
                    self.invalidate_array_binding(&key);
                }
            }
            Expression::Member { object, member, .. } => {
                self.invalidate_array_member(object, *member);
            }
            _ => {}
        }
    }

    /// 擦除表字段数组的固定长度；嵌套成员沿已记录的表类型继续追踪。
    fn invalidate_array_member(&mut self, object: &Expression, member: xiao_syntax::Name) {
        let Some(Type::Table(table)) = self.known_expression_type(object) else {
            return;
        };
        let table_name = table.name.clone();
        let member_key = self.name_key(member);
        let Some(signature) = self.table_signatures.get_mut(&table_name) else {
            return;
        };
        let Some(member_signature) = signature.members.get_mut(&member_key) else {
            return;
        };
        let Some(updated) = unknown_array_length(&member_signature.ty) else {
            return;
        };
        member_signature.ty = updated;
    }

    /// 字典删除后放弃固定键集，避免后续静态读取绕过运行时缺失键检查。
    pub(super) fn invalidate_dictionary_shape_after_mutation(&mut self, expression: &Expression) {
        match expression {
            Expression::Name(name) => {
                let key = self.name_key(*name);
                let Some(binding) = self.environment.lookup_mut(&key) else {
                    return;
                };
                let current = self.context.apply(&binding.scheme.ty);
                let updated = match current {
                    Type::DictTable(dictionary) | Type::DictColumn(dictionary) => {
                        dictionary_common_open_type(&dictionary)
                    }
                    _ => None,
                };
                if let Some(updated) = updated {
                    binding.scheme.ty = updated;
                }
            }
            Expression::Member { object, member, .. } => {
                let Some(Type::Table(table)) = self.known_expression_type(object) else {
                    return;
                };
                let member_key = self.name_key(*member);
                let Some(signature) = self.table_signatures.get_mut(&table.name) else {
                    return;
                };
                let Some(member_signature) = signature.members.get_mut(&member_key) else {
                    return;
                };
                let updated = match &member_signature.ty {
                    Type::DictTable(dictionary) | Type::DictColumn(dictionary) => {
                        dictionary_common_open_type(dictionary)
                    }
                    _ => None,
                };
                if let Some(updated) = updated {
                    member_signature.ty = updated;
                }
            }
            _ => {}
        }
    }

    /// 读取已经检查过的表达式类型，避免为成员接收者重复执行检查。
    pub(super) fn known_expression_type(&self, expression: &Expression) -> Option<Type> {
        self.nodes
            .iter()
            .rev()
            .find(|node| node.span == expression.span())
            .map(|node| node.ty.clone())
    }

    /// 记录一次名称到名称的数组别名关系。
    pub(super) fn register_array_alias(
        &mut self,
        target: xiao_syntax::Name,
        value: &Expression,
        value_type: &Type,
    ) {
        if !matches!(value_type, Type::Array(_)) {
            return;
        }
        let Expression::Name(source) = value else {
            return;
        };
        let target = self.name_key(target);
        let source = self.name_key(*source);
        let mut aliases = self
            .array_aliases
            .get(&target)
            .cloned()
            .or_else(|| self.array_aliases.get(&source).cloned())
            .unwrap_or_default();
        aliases.insert(target.clone());
        aliases.insert(source.clone());
        for alias in aliases.iter() {
            self.array_aliases.insert(alias.clone(), aliases.clone());
        }
    }

    /// 将一个数组绑定的固定长度改为未知。
    fn invalidate_array_binding(&mut self, key: &str) {
        let Some(current) = self
            .environment
            .lookup(key)
            .map(|binding| self.context.apply(&binding.scheme.ty))
        else {
            return;
        };
        let Some(updated) = unknown_array_length(&current) else {
            return;
        };
        if let Some(binding) = self.environment.lookup_mut(key) {
            binding.scheme.ty = updated;
        }
    }

    /// 检查首批资源 intrinsic 的静态参数和返回种类。
    fn check_resource_intrinsic_call(
        &mut self,
        kind: IntrinsicKind,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        if arguments.len() != 1
            || arguments[0].kind != xiao_syntax::CallArgumentKind::Positional
            || arguments[0].name.is_some()
        {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_arity",
                span,
                "资源 intrinsic 必须接收一个位置参数".to_owned(),
            );
            return Type::Dynamic;
        }
        let actual = self.check_expression(&arguments[0].value);
        let (expected, result) = match kind {
            IntrinsicKind::ResourceOpenFile | IntrinsicKind::ResourceOpenDirectory => (
                Type::scalar(ScalarType::Str),
                Type::Resource(if kind == IntrinsicKind::ResourceOpenFile {
                    xiao_syntax::ResourceKind::File
                } else {
                    xiao_syntax::ResourceKind::Directory
                }),
            ),
            IntrinsicKind::ResourceClose => (
                Type::Resource(xiao_syntax::ResourceKind::Resource),
                Type::None,
            ),
            IntrinsicKind::ResourceReadText => (
                Type::Resource(xiao_syntax::ResourceKind::File),
                Type::scalar(ScalarType::Str),
            ),
            IntrinsicKind::ProcessSpawn => (
                Type::scalar(ScalarType::Str),
                Type::Resource(xiao_syntax::ResourceKind::Process),
            ),
            IntrinsicKind::ProcessWait => (
                Type::Resource(xiao_syntax::ResourceKind::Process),
                Type::scalar(ScalarType::Int),
            ),
            IntrinsicKind::ProcessClose => (
                Type::Resource(xiao_syntax::ResourceKind::Process),
                Type::None,
            ),
            _ => unreachable!(),
        };
        if !can_assign(&actual, &expected) {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.call_argument",
                arguments[0].value.span(),
                format!("资源 intrinsic 需要 {}，实际为 {}", expected, actual),
            );
            return Type::Dynamic;
        }
        result
    }

    /// 检查内建错误对象构造调用，并处理不可捕获的 `FatalError`。
    fn check_error_constructor_call(
        &mut self,
        callee: &Expression,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Option<Type> {
        let declaration = self.intrinsic_decl(callee)?;
        if declaration.kind != IntrinsicKind::ErrorConstructor {
            return None;
        }
        self.record_intrinsic_call(callee, span);
        let name = declaration.public_name;
        if name == "FatalError" {
            for argument in arguments {
                self.check_expression(&argument.value);
            }
            self.type_error(
                CATCH_FATAL_CODE,
                "x07.type.fatal_constructor",
                span,
                "FatalError 不能构造为可恢复错误对象".to_string(),
            );
            return Some(Type::Dynamic);
        }
        if error_kind_of(name).is_some() {
            for argument in arguments {
                let value = self.check_expression(&argument.value);
                if value.is_request_handle() {
                    self.check_data_storage(&value, argument.span);
                }
            }
            return Some(Type::Dynamic);
        }
        None
    }

    /// 将已选中的契约声明记录到类型结果，供 IR 直接消费稳定 ID。
    fn record_intrinsic_call(&mut self, callee: &Expression, span: SourceSpan) {
        if let Some(id) = self
            .intrinsic_decl(callee)
            .and_then(|declaration| xiao_intrinsics::IntrinsicId::new(declaration.id.get()))
        {
            self.intrinsic_calls.insert((span.start(), span.end()), id);
        }
    }

    /// 检查标量转换构造器调用并记录必要的运行时转换检查。
    fn check_scalar_call(
        &mut self,
        target: ScalarType,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        if arguments.len() != 1 {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.conversion_arity",
                span,
                "标量转换函数必须接收一个参数".to_string(),
            );
            return Type::Dynamic;
        }
        let source_diagnostics = self.diagnostics.len();
        let source_type = self.check_expression(&arguments[0].value);
        if !self.static_conversion_value_is_valid(&arguments[0].value, target) {
            return Type::Dynamic;
        }
        if !self.static_target_range_is_valid(&arguments[0].value, target) {
            return Type::Dynamic;
        }
        let constant_known = self.eval_const(&arguments[0].value).is_some();
        match classify_conversion(&source_type, target) {
            Ok(conversion) => {
                if conversion.requires_runtime_check
                    && !constant_known
                    && !self.has_errors_since(source_diagnostics)
                {
                    // 标量转换本身就是 Runtime 的内容/范围检查入口；通用
                    // dynamic_conversion 只服务于赋值槽和错误边界，不能在
                    // `str -> int`/动态标量构造前把值提前拦掉。
                    match conversion.kind {
                        ConversionKind::StrToBool => self.push_runtime_check(
                            arguments[0].value.span(),
                            RuntimeCheckKind::StringBoolean,
                        ),
                        ConversionKind::NumericNarrowing => self.push_runtime_check(
                            arguments[0].value.span(),
                            RuntimeCheckKind::NumericRange,
                        ),
                        // `dynamic_conversion` 只属于错误边界；普通标量转换直接
                        // 交给 Runtime 的 `convert_to`，不能把合法动态值误判成 Error。
                        ConversionKind::RuntimeChecked => {}
                        ConversionKind::StrToInteger => {}
                        _ => {}
                    }
                }
                Type::scalar(target)
            }
            Err(error) => {
                self.type_error(
                    INVALID_CONVERSION_CODE,
                    "x02.type.invalid_conversion",
                    arguments[0].value.span(),
                    error.to_string(),
                );
                Type::Dynamic
            }
        }
    }

    /// 检查 `chr` 的输入类型；码点范围与字符串长度留给 Runtime，避免常量折叠。
    fn check_char_constructor(&mut self, arguments: &[CallArgument], span: SourceSpan) -> Type {
        if arguments.len() != 1 {
            self.type_error(
                INVALID_OPERANDS_CODE,
                "x02.type.conversion_arity",
                span,
                "chr 必须接收一个参数".to_string(),
            );
            return Type::Dynamic;
        }
        let source_type = self.check_expression(&arguments[0].value);
        if source_type.is_dynamic()
            || matches!(
                source_type,
                Type::Scalar(ScalarType::Sint | ScalarType::Int | ScalarType::Lint)
            )
        {
            return Type::scalar(ScalarType::Str);
        }
        self.type_error(
            INVALID_CONVERSION_CODE,
            "x02.type.invalid_conversion",
            arguments[0].value.span(),
            format!("cannot convert {} to str character", source_type),
        );
        Type::Dynamic
    }

    /// 检查函数值调用的参数数量、参数类型和返回类型。
    fn check_function_value_call(
        &mut self,
        callee: &Expression,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        let callee_type = self.check_expression(callee);
        let static_signature = matches!(callee_type, Type::Function { .. });
        let argument_types = arguments
            .iter()
            .map(|argument| {
                let ty = self.check_expression(&argument.value);
                if !static_signature
                    || matches!(
                        argument.kind,
                        CallArgumentKind::Star | CallArgumentKind::DoubleStar
                    )
                {
                    self.check_data_storage(&ty, argument.span);
                }
                if matches!(ty, Type::Array(_)) {
                    self.invalidate_array_length_after_mutation(&argument.value);
                }
                ty
            })
            .collect::<Vec<_>>();
        if let Type::Function {
            parameters,
            return_type,
        } = callee_type
        {
            if parameters.len() != argument_types.len() {
                self.type_error_with_params(
                    INVALID_OPERANDS_CODE,
                    "x02.type.call_arity",
                    span,
                    format!(
                        "函数需要 {} 个参数，实际得到 {}",
                        parameters.len(),
                        argument_types.len()
                    ),
                    [
                        (
                            "expected".to_owned(),
                            DiagnosticParam::Integer(parameters.len() as i128),
                        ),
                        (
                            "actual".to_owned(),
                            DiagnosticParam::Integer(argument_types.len() as i128),
                        ),
                    ],
                );
            } else {
                for (expected, actual) in parameters.iter().zip(argument_types.iter()) {
                    if let Err(error) = self.context.unify(expected, actual) {
                        self.unification_error(span, error);
                    }
                }
            }
            *return_type
        } else {
            Type::Dynamic
        }
    }
    /// 检查构造调用；P2 暂只报告尚未开放的表构造语义。
    fn check_new_call(
        &mut self,
        callee: &Expression,
        arguments: &[CallArgument],
        span: SourceSpan,
    ) -> Type {
        self.check_table_new_call(callee, arguments, span)
    }

    /// 检查 `as` 显式转换并记录必要的运行时检查。
    fn check_cast(
        &mut self,
        expression: &Expression,
        target: ScalarType,
        span: SourceSpan,
    ) -> Type {
        let source_diagnostics = self.diagnostics.len();
        let source_type = self.check_expression(expression);
        if !self.static_conversion_value_is_valid(expression, target) {
            return Type::Dynamic;
        }
        if !self.static_target_range_is_valid(expression, target) {
            return Type::Dynamic;
        }
        let constant_known = self.eval_const(expression).is_some();
        match classify_conversion(&source_type, target) {
            Ok(conversion) => {
                if conversion.requires_runtime_check
                    && !constant_known
                    && !self.has_errors_since(source_diagnostics)
                {
                    match conversion.kind {
                        ConversionKind::StrToBool => {
                            self.push_runtime_check(span, RuntimeCheckKind::StringBoolean)
                        }
                        ConversionKind::NumericNarrowing => {
                            self.push_runtime_check(span, RuntimeCheckKind::NumericRange)
                        }
                        // `dynamic_conversion` 只属于错误边界；普通标量转换直接
                        // 交给 Runtime 的 `convert_to`，不能把合法动态值误判成 Error。
                        ConversionKind::RuntimeChecked => {}
                        ConversionKind::StrToInteger => {}
                        _ => {}
                    }
                }
                Type::scalar(target)
            }
            Err(error) => {
                self.type_error(
                    INVALID_CONVERSION_CODE,
                    "x02.type.invalid_conversion",
                    span,
                    error.to_string(),
                );
                Type::Dynamic
            }
        }
    }
}

/// 把数组的长度擦除为未知，同时尽量保留元素类型约束。
fn unknown_array_length(ty: &Type) -> Option<Type> {
    let Type::Array(array) = ty else {
        return None;
    };
    let array = match array {
        ArrayType::Homogeneous { element, .. } => ArrayType::homogeneous((**element).clone()),
        ArrayType::Heterogeneous { elements } => {
            let element = elements
                .first()
                .filter(|first| elements.iter().all(|item| item == *first))
                .cloned()
                .unwrap_or(Type::Dynamic);
            ArrayType::homogeneous(element)
        }
        ArrayType::Unknown => ArrayType::Unknown,
    };
    Some(Type::Array(array))
}

/// 把固定字典类型转换为保持共同值类型的开放字典类型。
fn dictionary_common_open_type(dictionary: &crate::containers::DictType) -> Option<Type> {
    let value = dictionary.open_value().cloned().or_else(|| {
        let first = dictionary.entries.first()?.value.as_ref().clone();
        dictionary
            .entries
            .iter()
            .all(|entry| entry.value.as_ref() == &first)
            .then_some(first)
    })?;
    Some(Type::DictTable(crate::containers::DictType::open(value)))
}
