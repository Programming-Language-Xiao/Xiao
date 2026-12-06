//! B5 算法版本 1 的一维浮点统计。

use num_bigint::{BigInt, BigUint};

use super::binary64::{self, FRACTION_BITS, HIDDEN_BIT, MAX_EXPONENT, SIGN_BIT, SUBNORMAL_SHIFT};
use super::{Result, allocation_point};
use crate::operation_control::{CheckpointResult, Control};
use crate::{
    ALLOCATION_CODE, ArrayHandle, DiagnosticParam, RuntimeError, RuntimeErrorKind, RuntimeResult,
    RuntimeValue,
};

/// 精确归约与最近偶数舍入的冻结算法版本。
pub const ALGORITHM_VERSION: u32 = 1;
/// 输入数组的含端点项数上限。
const MAX_ITEMS: usize = 65_536;
/// 两个 64 位归并缓冲区的字节上限。
const MEDIAN_SCRATCH_BYTES: usize = 2 * MAX_ITEMS * size_of::<f64>();
/// 单个暂存整数的冻结位数上限。
const MAX_INTEGER_BITS: i32 = 8_192;
/// 最大有限 binary64 换算为最小次正规单位后的位数。
const MAX_UNIT_BITS: i32 = MAX_EXPONENT + SUBNORMAL_SHIFT + 1;
/// 项数、输入域与最多 2,148 位移位保证归约和平方中点都在预算内。
const _: () = {
    let count_exponent = MAX_ITEMS.ilog2() as i32;
    let reduction_bits = 2 * (MAX_UNIT_BITS + count_exponent);
    let denominator_bits = 2 * (SUBNORMAL_SHIFT + count_exponent) + 1;
    let max_shift = 2 * (MAX_EXPONENT - FRACTION_BITS);
    let midpoint_square_bits = 2 * (FRACTION_BITS + 2);
    // N 左移最多 2148 位再乘 4。D 至多 2181 位，移位及乘中点平方增加至多 1942 + 108 位。
    assert!(reduction_bits + 2 * SUBNORMAL_SHIFT + 2 <= MAX_INTEGER_BITS);
    assert!(denominator_bits + max_shift + midpoint_square_bits <= MAX_INTEGER_BITS);
};
/// 冻结的统计空集错误。
const EMPTY_CODE: &str = "STATISTICS_EMPTY";
/// 冻结的统计项数超限错误。
const LIMIT_CODE: &str = "STATISTICS_LIMIT_EXCEEDED";
/// binary64 舍入溢出的统计诊断。
const OVERFLOW: &str = "统计舍入结果超出有限 binary64 范围";

/// 返回一维有限浮点数组的精确算术均值，按最近偶数舍入一次。
pub fn mean<C>(
    values: &RuntimeValue,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<f64, C> {
    with_values(array(values)?, false, checkpoint, |values, control| {
        let (sum, _) = moments(values, false, control)?;
        let denominator = control.host(|| BigInt::from(values.len()) << SUBNORMAL_SHIFT)?;
        binary64::ratio(&sum, &denominator, OVERFLOW, control).map(canonical_float)
    })
}

/// 借读浮点数组并对副本做归并排序，偶数长度时精确平均中央两项。
pub fn median<C>(
    values: &RuntimeValue,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<f64, C> {
    with_values(array(values)?, false, checkpoint, |values, control| {
        let sorted = merge_sort(values, control)?;
        let middle = sorted.len() / 2;
        if sorted.len() % 2 == 1 {
            return Ok(sorted[middle]);
        }
        let left = units(sorted[middle - 1], control)?;
        let right = units(sorted[middle], control)?;
        let sum = control.host(|| left + right)?;
        let denominator = control.host(|| BigInt::from(1_u8) << (SUBNORMAL_SHIFT + 1))?;
        binary64::ratio(&sum, &denominator, OVERFLOW, control).map(canonical_float)
    })
}

/// 返回精确方差的一次舍入值。sample 为真时使用 n-1，否则使用 n。
pub fn variance<C>(
    values: &RuntimeValue,
    sample: &RuntimeValue,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<f64, C> {
    dispersion(values, sample, false, checkpoint)
}

/// 直接对精确方差求平方根并舍入一次，使用指定的总体或样本口径。
pub fn stddev<C>(
    values: &RuntimeValue,
    sample: &RuntimeValue,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<f64, C> {
    dispersion(values, sample, true, checkpoint)
}

/// 按签名顺序检查外层实参，再归约出非负的精确方差比值。
fn dispersion<C>(
    values: &RuntimeValue,
    sample: &RuntimeValue,
    square_root: bool,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<f64, C> {
    let values = array(values)?;
    let RuntimeValue::Bool(sample) = sample else {
        return Err(RuntimeError::type_mismatch("bool", sample.type_name()).into());
    };
    with_values(values, *sample, checkpoint, |values, control| {
        let (sum, squares) = moments(values, true, control)?;
        let n = values.len() as u64;
        let weighted = control.host(|| squares * n)?;
        let squared_sum = control.host(|| sum.magnitude() * sum.magnitude())?;
        // nQ >= S²。用无符号整数保留非负的精确分子。
        let numerator = control.host(|| weighted - squared_sum)?;
        let count = n * (n - u64::from(*sample));
        let denominator = control.host(|| BigUint::from(count) << (2 * SUBNORMAL_SHIFT))?;
        let bits = if square_root {
            binary64::sqrt_ratio(&numerator, &denominator, OVERFLOW, control)?
        } else {
            binary64::ratio(&numerator.into(), &denominator.into(), OVERFLOW, control)?
        };
        Ok(canonical_float(bits))
    })
}

/// 检查借读实参的外层数组类型。
fn array(value: &RuntimeValue) -> RuntimeResult<&ArrayHandle> {
    match value {
        RuntimeValue::Array(array) => Ok(array),
        value => Err(RuntimeError::type_mismatch("[float]", value.type_name())),
    }
}

/// 校验项数和元素后才进入数值运算，最终安全点通过后交付结果。
fn with_values<C>(
    values: &ArrayHandle,
    sample: bool,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    operation: impl FnOnce(&[RuntimeValue], &mut Control<'_, C>) -> Result<f64, C>,
) -> Result<f64, C> {
    values.with_elements(|values| {
        let mut control = Control::begin(&mut checkpoint)?;
        if values.len() > MAX_ITEMS {
            return Err(RuntimeError::new(
                RuntimeErrorKind::Resource,
                LIMIT_CODE,
                "statistics.limit_exceeded",
                "统计数组最多接受 65536 项",
            )
            .into());
        }
        if values.is_empty() {
            return Err(RuntimeError::new(
                RuntimeErrorKind::Other,
                EMPTY_CODE,
                "statistics.empty",
                "统计数组为空",
            )
            .into());
        }
        if sample && values.len() == 1 {
            return Err(RuntimeError::invalid_value("样本统计至少需要两项").into());
        }
        for (index, value) in values.iter().enumerate() {
            let error = match value {
                RuntimeValue::Float(value) if value.is_finite() => {
                    control.node()?;
                    control.bytes(size_of::<f64>())?;
                    continue;
                }
                RuntimeValue::Float(_) => RuntimeError::invalid_value("统计元素必须是有限浮点数"),
                value => RuntimeError::type_mismatch("float", value.type_name()),
            };
            return Err(error
                .with_param("index", DiagnosticParam::Integer(index as i128))
                .into());
        }
        let result = operation(values, &mut control)?;
        control.finish(result)
    })?
}

/// 借读已经逐项验证的浮点值。
fn finite_values(values: &[RuntimeValue]) -> impl Iterator<Item = f64> + '_ {
    values.iter().map(|value| {
        let RuntimeValue::Float(value) = value else {
            unreachable!("统计输入已经逐项验证");
        };
        *value
    })
}

/// 解码 x = 尾数 × 2^(移位 - 1074)，正常数和次正规数都使用同一个单位。
fn parts(value: f64) -> (i64, u32) {
    let bits = value.to_bits();
    let exponent = ((bits & !SIGN_BIT) >> FRACTION_BITS) as u32;
    let magnitude = (bits & (HIDDEN_BIT - 1)) | if exponent == 0 { 0 } else { HIDDEN_BIT };
    let magnitude = magnitude as i64;
    let signed = if bits & SIGN_BIT == 0 {
        magnitude
    } else {
        -magnitude
    };
    (signed, exponent.saturating_sub(1))
}

/// 按最小次正规数为单位构造精确整数。
fn units<C>(value: f64, control: &mut Control<'_, C>) -> Result<BigInt, C> {
    let (mantissa, shift) = parts(value);
    control.host(|| BigInt::from(mantissa) << shift)
}

/// 归约 S 与按需计算的 Q，尾数平方至多 106 位。
fn moments<C>(
    values: &[RuntimeValue],
    with_squares: bool,
    control: &mut Control<'_, C>,
) -> Result<(BigInt, BigUint), C> {
    let mut sum = BigInt::ZERO;
    let mut squares = BigUint::ZERO;
    for value in finite_values(values) {
        let (mantissa, shift) = parts(value);
        if mantissa != 0 {
            let units = control.host(|| BigInt::from(mantissa) << shift)?;
            control.host(|| sum += units)?;
            if with_squares {
                let square = u128::from(mantissa.unsigned_abs()).pow(2);
                let units_squared = control.host(|| BigUint::from(square) << (2 * shift))?;
                control.host(|| squares += units_squared)?;
            }
        }
        control.node()?;
        control.bytes(size_of::<f64>())?;
    }
    Ok((sum, squares))
}

/// 用两个紧凑缓冲区做自底向上的归并排序，最多比较 n × ceil(log2(n)) 次。
fn merge_sort<C>(values: &[RuntimeValue], control: &mut Control<'_, C>) -> Result<Vec<f64>, C> {
    let n = values.len();
    debug_assert!(2 * n * size_of::<f64>() <= MEDIAN_SCRATCH_BYTES);
    control.check()?;
    let mut sorted = sort_buffer(n)?;
    let mut scratch = sort_buffer(n)?;
    for value in finite_values(values) {
        sorted.push(canonical_float(value.to_bits()));
        scratch.push(0.0);
        control.node()?;
        // 对搬运预留同一保守计数，保证两个阶段合计也不会越过字节间隔。
        control.bytes(4 * size_of::<f64>())?;
    }
    let mut width = 1;
    while width < n {
        for (block, out) in sorted.chunks(2 * width).zip(scratch.chunks_mut(2 * width)) {
            let (left, right) = block.split_at(width.min(block.len()));
            merge(left, right, out, control)?;
        }
        std::mem::swap(&mut sorted, &mut scratch);
        width *= 2;
    }
    Ok(sorted)
}

/// 分配一个可恢复失败的紧凑排序缓冲区。
fn sort_buffer(len: usize) -> RuntimeResult<Vec<f64>> {
    allocation_point()?;
    let mut result = Vec::new();
    result.try_reserve_exact(len).map_err(|_| {
        RuntimeError::new(
            RuntimeErrorKind::Resource,
            ALLOCATION_CODE,
            "runtime.allocation",
            "无法分配中位数排序缓冲区",
        )
    })?;
    Ok(result)
}

/// 归并两个有序区间，对比较和余段搬运持续计量安全点。
fn merge<C>(
    left: &[f64],
    right: &[f64],
    out: &mut [f64],
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    let (mut i, mut j) = (0, 0);
    for slot in out {
        if i < left.len() && (j == right.len() || left[i].total_cmp(&right[j]).is_le()) {
            *slot = left[i];
            i += 1;
        } else {
            *slot = right[j];
            j += 1;
        }
        control.node()?;
        control.bytes(4 * size_of::<f64>())?;
    }
    Ok(())
}

/// 对所有统计结果统一输出正零，保留其它位模式。
fn canonical_float(bits: u64) -> f64 {
    f64::from_bits(if bits == SIGN_BIT { 0 } else { bits })
}

/// 冻结位模式、输入限额与受控分配回归。
#[cfg(test)]
#[path = "statistics_tests.rs"]
mod tests;
