//! B5 decimal 的规范表示、精确运算与逐次显式舍入。

use std::{cmp::Ordering, fmt::Write};

use bigdecimal::Zero;
use num_bigint::BigInt;

use super::integer::{Rounding, power_of_ten, rounded_quotient, scaled};
use super::text::{MAX_SCALE, append_ascii, check_scale};
use super::{Component, MAX_DIGITS, Result, binary, check_digits, comparison, lint_text, store};
use super::{text, text_buffer, unary};
use crate::operation_control::{CheckpointResult, Control};
use crate::{RuntimeError, RuntimeResult, RuntimeTypeTag, RuntimeValue, StrongHandle};

/// 一次有效位舍入的最大精度。
const MAX_PRECISION: i64 = 4_096;

/// 规范表示 C × 10^-s。非零 C 不带十进制尾零，零的 scale 固定为零。
pub(super) struct Decimal {
    pub(super) coefficient: Component,
    pub(super) scale: i32,
}

impl Decimal {
    /// 将系数、scale 及其位数存入 Runtime 对象。
    fn store(self) -> RuntimeResult<DecimalValue> {
        let bytes = self.coefficient.owned_bytes();
        store(self, RuntimeTypeTag::Decimal, bytes).map(DecimalValue)
    }

    /// 从有界算术结果移除尾零，然后检查结果系数与 scale。
    fn normalized<C>(
        value: BigInt,
        scale: i32,
        control: &mut Control<'_, C>,
    ) -> Result<DecimalValue, C> {
        if value.is_zero() {
            return Ok(Self {
                coefficient: Component { value, digits: 1 },
                scale: 0,
            }
            .store()?);
        }
        let signed = control.host(|| value.to_str_radix(10))?;
        let digits = signed.len() - usize::from(signed.starts_with('-'));
        let removed = text::trailing_zeros(signed.as_bytes(), control)?;
        let scale = scale - removed as i32;
        let digits = digits - removed;
        check_digits(digits, MAX_DIGITS)?;
        check_scale(scale)?;
        let value = if removed == 0 {
            value
        } else {
            let end = signed.len() - removed;
            control.host(|| {
                BigInt::parse_bytes(&signed.as_bytes()[..end], 10).expect("规范的十进制整数")
            })?
        };
        Ok(Self {
            coefficient: Component { value, digits },
            scale,
        }
        .store()?)
    }

    /// 以共有 scale 将两系数对齐。任一对齐系数至多 12,288 位。
    fn aligned<'a, C>(
        &'a self,
        other: &'a Self,
        control: &mut Control<'_, C>,
    ) -> Result<
        (
            std::borrow::Cow<'a, BigInt>,
            std::borrow::Cow<'a, BigInt>,
            i32,
        ),
        C,
    > {
        let scale = self.scale.max(other.scale);
        let left = scaled(&self.coefficient, (scale - self.scale) as u32, control)?;
        let right = scaled(&other.coefficient, (scale - other.scale) as u32, control)?;
        Ok((left, right, scale))
    }

    /// 写出冻结的 ASCII 格式，计入整数部分的零。
    fn format<C>(&self, control: &mut Control<'_, C>) -> Result<String, C> {
        let signed = control.host(|| self.coefficient.value.to_str_radix(10))?;
        let digits = signed.strip_prefix('-').unwrap_or(&signed);
        let scale = self.scale;
        let count = digits.len() as i32;
        let plain_digits = if scale < 0 {
            count - scale
        } else {
            count.max(scale + 1)
        };
        if plain_digits as usize > MAX_DIGITS {
            let mut output = text_buffer(signed.len() + 6)?;
            append_ascii(&mut output, &signed, control)?;
            let prefix = output.len();
            write!(&mut output, "e{}", -scale).expect("预留了指数空间");
            control.bytes(output.len() - prefix)?;
            return Ok(output);
        }
        let mut output = text_buffer(plain_digits as usize + usize::from(scale > 0) + 1)?;
        if signed.starts_with('-') {
            output.push('-');
            control.bytes(1)?;
        }
        if scale <= 0 {
            append_ascii(&mut output, digits, control)?;
            append_zeros(&mut output, -scale, control)?;
        } else if scale < count {
            let (integer, fraction) = digits.split_at((count - scale) as usize);
            append_ascii(&mut output, integer, control)?;
            append_ascii(&mut output, ".", control)?;
            append_ascii(&mut output, fraction, control)?;
        } else {
            append_ascii(&mut output, "0.", control)?;
            append_zeros(&mut output, scale - count, control)?;
            append_ascii(&mut output, digits, control)?;
        }
        Ok(output)
    }
}

/// 向已预留的 ASCII 缓冲区写入零并记入相同字节间隔。
fn append_zeros<C>(text: &mut String, count: i32, control: &mut Control<'_, C>) -> Result<(), C> {
    for _ in 0..count {
        text.push('0');
        control.bytes(1)?;
    }
    Ok(())
}

/// Runtime 线程拥有的不可变十进制值。克隆保留同一载荷的独立强引用。
///
/// ```compile_fail,E0277
/// use xiao_runtime::numeric_values::decimal::DecimalValue;
/// fn send<T: Send>() {}
/// send::<DecimalValue>();
/// ```
///
/// ```compile_fail,E0277
/// use xiao_runtime::numeric_values::decimal::DecimalValue;
/// fn sync<T: Sync>() {}
/// sync::<DecimalValue>();
/// ```
#[derive(Clone, Debug)]
pub struct DecimalValue(StrongHandle);

impl DecimalValue {
    /// 恢复经 ABI 核对类型的拥有句柄。
    pub(crate) fn from_strong_handle(handle: StrongHandle) -> Self {
        Self(handle)
    }

    /// 把拥有引用交给 ABI 值槽。
    pub(crate) fn into_strong_handle(self) -> StrongHandle {
        self.0
    }

    /// 比较 Runtime 对象身份。
    pub(crate) fn same_object(&self, other: &Self) -> bool {
        self.0.same_object(&other.0)
    }

    /// 借读规范系数与 scale，在运行控制范围内交付转换结果。
    pub(super) fn operate<R, C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
        operation: impl FnOnce(&Decimal, &mut Control<'_, C>) -> Result<R, C>,
    ) -> Result<R, C> {
        unary(&self.0, RuntimeTypeTag::Decimal, checkpoint, operation)
    }

    /// 按 B5 严格 ASCII 语法、输入和保存限额解析文本。
    pub fn parse<C>(
        text: &str,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        let mut control = Control::begin(&mut checkpoint)?;
        let result = Self::from_text(text, false, &mut control)?;
        control.finish(result)
    }

    /// 以已接纳的 B2 lint 系数和显式有符号 scale 构造精确值。
    pub fn from_lint<C>(
        coefficient: &RuntimeValue,
        scale: i64,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        let text = lint_text(coefficient)?;
        let mut control = Control::begin(&mut checkpoint)?;
        let scale = scale_argument(scale)?;
        let coefficient = text::lint(text, &mut control)?;
        let (coefficient, removed) = coefficient.trim_lint(&mut control)?;
        let scale = if coefficient.is_zero() {
            0
        } else {
            scale - removed
        };
        check_scale(scale)?;
        let result = Decimal {
            coefficient: coefficient.build(&mut control)?,
            scale,
        }
        .store()?;
        control.finish(result)
    }

    /// 读取已接纳的 B2 lfloat 的精确值，检查其规范系数和 scale。
    pub fn from_lfloat<C>(
        value: &RuntimeValue,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        let RuntimeValue::Lfloat(text) = value else {
            return Err(RuntimeError::type_mismatch("lfloat", value.type_name()).into());
        };
        let mut control = Control::begin(&mut checkpoint)?;
        let result = Self::from_text(text, true, &mut control)?;
        control.finish(result)
    }

    /// 按对应文本入口检查系数和 scale，再分配值。
    fn from_text<C>(text: &str, b2: bool, control: &mut Control<'_, C>) -> Result<Self, C> {
        let (coefficient, scale) = text::decimal(text, b2, control)?;
        Ok(Decimal {
            coefficient: coefficient.build(control)?,
            scale,
        }
        .store()?)
    }

    /// 用规范文本精确构造 B2 lfloat，沿用该类型的显示规则。
    pub fn to_lfloat<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<RuntimeValue, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |value: &Decimal, control| {
                let text = value.format(control)?;
                Ok(control.host(|| RuntimeValue::new_lfloat(&text))??)
            },
        )
    }

    /// 返回可按 B5 语法往返的规范 ASCII 文本。
    pub fn format<C>(&self, checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<String, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            Decimal::format,
        )
    }

    /// 对齐 scale 后精确相加，规范化后检查保存域。
    pub fn add<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.add_or_sub(other, false, checkpoint)
    }

    /// 对齐 scale 后精确相减，规范化后检查保存域。
    pub fn sub<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.add_or_sub(other, true, checkpoint)
    }

    /// 加减共用对齐和结果规范化，和或差最多 12,289 位。
    fn add_or_sub<C>(
        &self,
        other: &Self,
        subtract: bool,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |left: &Decimal, right, control| {
                let (left, right, scale) = left.aligned(right, control)?;
                let value = control.host(|| {
                    if subtract {
                        &*left - &*right
                    } else {
                        &*left + &*right
                    }
                })?;
                Decimal::normalized(value, scale, control)
            },
        )
    }

    /// 精确乘系数并相加 scale，规范化后检查保存域。
    pub fn mul<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |left: &Decimal, right, control| {
                let value = control.host(|| &left.coefficient.value * &right.coefficient.value)?;
                Decimal::normalized(value, left.scale + right.scale, control)
            },
        )
    }

    /// 以本次精度和舍入方向对精确商舍入一次。
    pub fn div<C>(
        &self,
        other: &Self,
        precision: i64,
        rounding: &str,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |left: &Decimal, right, control| {
                let (precision, rounding) = context(precision, rounding)?;
                if right.coefficient.value.is_zero() {
                    return Err(RuntimeError::division_by_zero("decimal.div").into());
                }
                from_ratio(
                    &left.coefficient,
                    &right.coefficient,
                    right.scale - left.scale,
                    precision,
                    rounding,
                    control,
                )
            },
        )
    }

    /// 按本次上下文保留至多 precision 个有效十进制位。
    pub fn round<C>(
        &self,
        precision: i64,
        rounding: &str,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |value: &Decimal, control| {
                let (precision, rounding) = context(precision, rounding)?;
                let scale = value.scale + precision - value.coefficient.digits as i32;
                self.at_scale(value, scale, rounding, control)
            },
        )
    }

    /// 舍入为 10^-scale 的整数倍，并规范化结果。
    pub fn quantize<C>(
        &self,
        scale: i64,
        rounding: &str,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |value: &Decimal, control| {
                let scale = scale_argument(scale)?;
                let rounding = Rounding::parse(rounding)?;
                self.at_scale(value, scale, rounding, control)
            },
        )
    }

    /// 仅当目标步长需要去位时执行一次商余舍入。
    fn at_scale<C>(
        &self,
        value: &Decimal,
        scale: i32,
        rounding: Rounding,
        control: &mut Control<'_, C>,
    ) -> Result<Self, C> {
        if scale >= value.scale {
            return Ok(Self(self.0.try_clone()?));
        }
        let divisor = power_of_ten((value.scale - scale) as u32, control)?;
        let coefficient = rounded_quotient(&value.coefficient.value, &divisor, rounding, control)?;
        Decimal::normalized(coefficient, scale, control)
    }

    /// 精确比较两个数值，返回 -1、0 或 1。
    pub fn compare<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<i64, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |left: &Decimal, right, control| {
                let (left, right, _) = left.aligned(right, control)?;
                Ok(comparison(control.host(|| left.cmp(&right))?))
            },
        )
    }

    /// 检查两个已规范化的值是否相等。
    pub fn equal<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<bool, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |left: &Decimal, right, control| {
                Ok(left.scale == right.scale
                    && control.host(|| left.coefficient.value == right.coefficient.value)?)
            },
        )
    }

    /// 对规范输出计算无符号 FNV-1a-64，并精确返回 lint。
    pub fn hash<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<RuntimeValue, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Decimal,
            checkpoint,
            |value: &Decimal, control| {
                let text = value.format(control)?;
                let mut hash = 0xcbf2_9ce4_8422_2325_u64;
                for byte in text.bytes() {
                    hash = (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3);
                    control.bytes(1)?;
                }
                let mut result = text_buffer(20)?;
                write!(&mut result, "{hash}").expect("u64 至多 20 位");
                Ok(RuntimeValue::Lint(result))
            },
        )
    }
}

/// 按签名顺序检查精度和舍入名。
pub(super) fn context(precision: i64, rounding: &str) -> RuntimeResult<(i32, Rounding)> {
    if !(1..=MAX_PRECISION).contains(&precision) {
        return Err(RuntimeError::invalid_value(
            "decimal 精度必须在 1 到 4096 之间",
        ));
    }
    Ok((precision as i32, Rounding::parse(rounding)?))
}

/// 检查显式 scale 参数，保留 012 参数错误身份。
fn scale_argument(scale: i64) -> RuntimeResult<i32> {
    let limit = i64::from(MAX_SCALE);
    if !(-limit..=limit).contains(&scale) {
        return Err(RuntimeError::invalid_value(
            "decimal 的 scale 参数超出 -4096 到 4096",
        ));
    }
    Ok(scale as i32)
}

/// 将精确比值乘 10^shift 后按有效位舍入。分母已验证非零。
pub(super) fn from_ratio<C>(
    numerator: &Component,
    denominator: &Component,
    shift: i32,
    precision: i32,
    rounding: Rounding,
    control: &mut Control<'_, C>,
) -> Result<DecimalValue, C> {
    if numerator.value.is_zero() {
        return Decimal::normalized(BigInt::ZERO, 0, control);
    }
    // 位数差是 floor(log10(|n/d|)) 或比它大 1。一次整数比较判定。
    let guess = numerator.digits as i32 - denominator.digits as i32;
    let left = scaled(numerator, (-guess).max(0) as u32, control)?;
    let right = scaled(denominator, guess.max(0) as u32, control)?;
    let order = control.host(|| left.magnitude().cmp(right.magnitude()))?;
    let exponent = guess - i32::from(order == Ordering::Less);

    // 原输入的 scale 差只影响结果 scale。为舍入扩大的系数至多 8,192 位。
    let power = precision - 1 - exponent;
    let left = scaled(numerator, power.max(0) as u32, control)?;
    let right = scaled(denominator, (-power).max(0) as u32, control)?;
    let coefficient = rounded_quotient(&left, &right, rounding, control)?;
    Decimal::normalized(coefficient, power - shift, control)
}
