//! 前端运行时检查计划的值校验及其稳定错误码。

use xiao_diagnostics::{
    CONTAINER_HASHABILITY_CODE, ITERABLE_CODE, NUMERIC_OVERFLOW_CODE, RANDOM_COUNT_CODE,
    RANDOM_SEED_CODE, SELECTOR_BOUNDS_CODE, SELECTOR_STEP_CODE, SET_COMPARISON_CODE,
    SET_MEMBERSHIP_CODE, SET_OPERATION_CODE, TYPE_MISMATCH_CODE,
};
use xiao_runtime::{RuntimeValue, is_hashable};
use xiao_syntax::ScalarType;

/// 返回运行时检查失败对应的稳定错误码。
pub(super) fn runtime_check_code(kind: &str) -> Option<&'static str> {
    match kind {
        "boolean_condition"
        | "array_type"
        | "dynamic_conversion"
        | "string_boolean"
        | "resource_type"
        | "resource_array"
        | "resource_dictionary" => Some(TYPE_MISMATCH_CODE),
        "arithmetic" | "numeric_range" => Some(NUMERIC_OVERFLOW_CODE),
        "selector_bounds" => Some(SELECTOR_BOUNDS_CODE),
        "selector_step" => Some(SELECTOR_STEP_CODE),
        "random_count" => Some(RANDOM_COUNT_CODE),
        "random_seed" => Some(RANDOM_SEED_CODE),
        "set_operation" => Some(SET_OPERATION_CODE),
        "set_comparison" => Some(SET_COMPARISON_CODE),
        "set_hashability" => Some(CONTAINER_HASHABILITY_CODE),
        "set_membership" => Some(SET_MEMBERSHIP_CODE),
        "iterable" => Some(ITERABLE_CODE),
        _ => None,
    }
}

/// 消费前端检查计划，资源种类校验与原生 ABI 复用 Runtime 判断。
pub(super) fn check_value(
    kind: &str,
    value: &RuntimeValue,
    expected: Option<&xiao_ir::IrType>,
) -> bool {
    match kind {
        "resource_type" | "resource_array" | "resource_dictionary" => {
            let Some(xiao_ir::IrType::Resource { kind: expected }) = expected else {
                return false;
            };
            xiao_runtime::resources::resource_type_matches(value, kind, expected)
        }
        "boolean_condition" => value.as_bool().is_some(),
        "array_type" => matches!(value, RuntimeValue::Array(_)),
        "dynamic_conversion" => matches!(value, RuntimeValue::Error(_)),
        // RuntimeValue::convert_to 是字符串布尔规则的唯一来源；这里仅把
        // 成功/失败映射成检查分支，避免在 VM 复制四个冻结拼写。
        "string_boolean" => {
            matches!(value, RuntimeValue::Str(_)) && value.convert_to(ScalarType::Bool).is_ok()
        }
        "numeric_range" => match value {
            RuntimeValue::Int(_) | RuntimeValue::Sint(_) => true,
            RuntimeValue::Float(value) => value.is_finite(),
            RuntimeValue::Sfloat(value) => value.is_finite(),
            RuntimeValue::Lint(value) => xiao_types::numeric_text::validate_numeric_text(
                value,
                xiao_types::numeric_text::NumericTextKind::Integer,
            )
            .is_ok(),
            RuntimeValue::Lfloat(value) => xiao_types::numeric_text::validate_numeric_text(
                value,
                xiao_types::numeric_text::NumericTextKind::Decimal,
            )
            .is_ok(),
            _ => false,
        },
        // 与既有C ABI检查一致：单个值无法决定二元运算是否合法（如str+str）。
        // 实际操作统一由Runtime核对类型/域并返回原始002/009/013/033/034。
        "arithmetic" => true,
        "selector_bounds" => {
            matches!(
                value,
                RuntimeValue::Array(_)
                    | RuntimeValue::Tuple(_)
                    | RuntimeValue::DictColumn(_)
                    | RuntimeValue::Str(_)
            ) || integer_value(value).is_some_and(|value| value >= 0)
        }
        "selector_step" | "random_count" | "random_seed" => {
            integer_value(value).is_some_and(|value| value >= 0 || kind == "selector_step")
        }
        "set_operation" | "set_comparison" => matches!(value, RuntimeValue::Set(_)),
        "set_hashability" => is_hashable(value),
        "set_membership" => check_set_membership(value, expected),
        "iterable" => matches!(
            value,
            RuntimeValue::Array(_)
                | RuntimeValue::Tuple(_)
                | RuntimeValue::Str(_)
                | RuntimeValue::Set(_)
                | RuntimeValue::DictTable(_)
                | RuntimeValue::DictColumn(_)
        ),
        _ => true,
    }
}

/// 检查集合成员的可哈希性与声明类型边界。
fn check_set_membership(value: &RuntimeValue, expected: Option<&xiao_ir::IrType>) -> bool {
    let Some(expected) = expected else {
        return match value {
            RuntimeValue::Set(handle) => handle
                .with_elements(|elements| elements.iter().all(is_hashable))
                .unwrap_or(false),
            other => is_hashable(other),
        };
    };
    let xiao_ir::IrType::Set {
        members,
        allows_dynamic,
        empty,
        unknown,
    } = expected
    else {
        return is_hashable(value);
    };
    let accepts = |member: &RuntimeValue| {
        is_hashable(member)
            && (*unknown
                || *allows_dynamic
                || (!*empty && members.iter().any(|ty| runtime_matches_type(member, ty))))
    };
    match value {
        RuntimeValue::Set(handle) => handle
            .with_elements(|elements| elements.iter().all(accepts))
            .unwrap_or(false),
        other => accepts(other),
    }
}

/// 判断一个 Runtime 值是否满足可哈希的 IR 类型描述。
fn runtime_matches_type(value: &RuntimeValue, ty: &xiao_ir::IrType) -> bool {
    match ty {
        xiao_ir::IrType::Scalar { name } => value.type_name() == *name,
        xiao_ir::IrType::None => matches!(value, RuntimeValue::None),
        xiao_ir::IrType::Dynamic | xiao_ir::IrType::Variable { .. } => true,
        _ => false,
    }
}

/// 读取检查操作数中的整数。
fn integer_value(value: &RuntimeValue) -> Option<i128> {
    match value {
        RuntimeValue::Int(value) => Some(i128::from(*value)),
        RuntimeValue::Sint(value) => Some(i128::from(*value)),
        RuntimeValue::Lint(value) => value.parse().ok(),
        _ => None,
    }
}
