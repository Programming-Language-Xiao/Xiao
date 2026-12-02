//! B5 最简分数、精确算术和显式转换。

use std::{borrow::Cow, cmp::Ordering};

use bigdecimal::{One, ToPrimitive, Zero};
use num_bigint::{BigInt, Sign};
use num_integer::Integer;

use super::decimal::{self, DecimalValue};
use super::integer::{Rounding, power_of_ten, rounded_quotient, scaled};
use super::text::{self, append_ascii};
use super::{Component, Result, binary, comparison, lint_text, store, text_buffer, unary};
use crate::operation_control::{CheckpointResult, Control};
use crate::{RuntimeError, RuntimeTypeTag, RuntimeValue, StrongHandle};

/// 已约分且分母为正的两个分量。零唯一为 0/1。
struct Fraction {
    numerator: Component,
    denominator: Component,
}

impl Fraction {
    /// 为已约分的分数归一分母符号并检查分量保存域。
    fn store<C>(
        mut numerator: BigInt,
        mut denominator: BigInt,
        control: &mut Control<'_, C>,
    ) -> Result<FractionValue, C> {
        if denominator.sign() == Sign::Minus {
            numerator = -numerator;
            denominator = -denominator;
        }
        let numerator = Component::checked(numerator, control)?;
        let denominator = Component::checked(denominator, control)?;
        let bytes = numerator.owned_bytes() + denominator.owned_bytes();
        let value = Self {
            numerator,
            denominator,
        };
        Ok(FractionValue(store(
            value,
            RuntimeTypeTag::Fraction,
            bytes,
        )?))
    }

    /// 用正最大公因数约分。分母在调用前已确定非零。
    fn normalized<C>(
        numerator: BigInt,
        denominator: BigInt,
        control: &mut Control<'_, C>,
    ) -> Result<FractionValue, C> {
        let gcd = control.host(|| numerator.gcd(&denominator))?;
        if gcd.is_one() {
            return Self::store(numerator, denominator, control);
        }
        let numerator = control.host(|| numerator / &gcd)?;
        let denominator = control.host(|| denominator / gcd)?;
        Self::store(numerator, denominator, control)
    }

    /// 输出规范分子、斜线和正分母。
    fn format<C>(&self, control: &mut Control<'_, C>) -> Result<String, C> {
        let p = control.host(|| self.numerator.value.to_str_radix(10))?;
        let q = control.host(|| self.denominator.value.to_str_radix(10))?;
        let mut result = text_buffer(p.len() + q.len() + 1)?;
        append_ascii(&mut result, &p, control)?;
        append_ascii(&mut result, "/", control)?;
        append_ascii(&mut result, &q, control)?;
        Ok(result)
    }
}

/// 分子与另一分母共用的消因子步骤，结果在公因数为一时借读原值。
fn cancel<'a, C>(
    left: &'a BigInt,
    right: &'a BigInt,
    control: &mut Control<'_, C>,
) -> Result<(Cow<'a, BigInt>, Cow<'a, BigInt>), C> {
    let gcd = control.host(|| left.gcd(right))?;
    if gcd.is_one() {
        return Ok((Cow::Borrowed(left), Cow::Borrowed(right)));
    }
    let left = control.host(|| left / &gcd)?;
    let right = control.host(|| right / &gcd)?;
    Ok((Cow::Owned(left), Cow::Owned(right)))
}

/// 将精确比值按交叉公因数约分后乘法，任一乘积至多 8,192 位。
fn product<C>(
    left: &Fraction,
    right_num: &BigInt,
    right_den: &BigInt,
    control: &mut Control<'_, C>,
) -> Result<FractionValue, C> {
    let (left_num, right_den) = cancel(&left.numerator.value, right_den, control)?;
    let (right_num, left_den) = cancel(right_num, &left.denominator.value, control)?;
    let numerator = control.host(|| &*left_num * &*right_num)?;
    let denominator = control.host(|| &*left_den * &*right_den)?;
    Fraction::store(numerator, denominator, control)
}

/// Runtime 线程拥有的不可变最简分数。克隆保留同一载荷的独立强引用。
///
/// ```compile_fail,E0277
/// use xiao_runtime::numeric_values::fractions::FractionValue;
/// fn sync<T: Sync>() {}
/// sync::<FractionValue>();
/// ```
///
/// ```compile_fail,E0277
/// use xiao_runtime::numeric_values::fractions::FractionValue;
/// fn send<T: Send>() {}
/// send::<FractionValue>();
/// ```
#[derive(Clone, Debug)]
pub struct FractionValue(StrongHandle);

impl FractionValue {
    /// 检查两侧 lint 的原始预算，拒绝零分母后约分并归一符号。
    pub fn make<C>(
        numerator: &RuntimeValue,
        denominator: &RuntimeValue,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        let numerator = lint_text(numerator)?;
        let denominator = lint_text(denominator)?;
        let mut control = Control::begin(&mut checkpoint)?;
        let numerator = text::lint(numerator, &mut control)?;
        let denominator = text::lint(denominator, &mut control)?;
        if denominator.is_zero() {
            return Err(RuntimeError::division_by_zero("fractions.make").into());
        }
        let p = numerator.build(&mut control)?.value;
        let q = denominator.build(&mut control)?.value;
        let result = Fraction::normalized(p, q, &mut control)?;
        control.finish(result)
    }

    /// 读取规范分子为拥有的 lint。
    pub fn numerator<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<RuntimeValue, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |value: &Fraction, control| {
                Ok(RuntimeValue::Lint(
                    control.host(|| value.numerator.value.to_str_radix(10))?,
                ))
            },
        )
    }

    /// 读取规范正分母为拥有的 lint。
    pub fn denominator<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<RuntimeValue, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |value: &Fraction, control| {
                Ok(RuntimeValue::Lint(
                    control.host(|| value.denominator.value.to_str_radix(10))?,
                ))
            },
        )
    }

    /// 格式化为 ASCII p/q，分母为一时同样输出。
    pub fn format<C>(&self, checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<String, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            Fraction::format,
        )
    }

    /// 精确求和，约分后检查分量。
    pub fn add<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.add_or_sub(other, false, checkpoint)
    }

    /// 精确求差，约分后检查分量。
    pub fn sub<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.add_or_sub(other, true, checkpoint)
    }

    /// 加减先移除分母公因数，最大交叉和或差为 8,193 位。
    fn add_or_sub<C>(
        &self,
        other: &Self,
        subtract: bool,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |left: &Fraction, right, control| {
                let (left_den, right_den) =
                    cancel(&left.denominator.value, &right.denominator.value, control)?;
                let l = control.host(|| &left.numerator.value * &*right_den)?;
                let r = control.host(|| &right.numerator.value * &*left_den)?;
                let numerator = control.host(|| if subtract { l - r } else { l + r })?;
                let denominator = control.host(|| &left.denominator.value * &*right_den)?;
                Fraction::normalized(numerator, denominator, control)
            },
        )
    }

    /// 交叉约分后精确相乘，检查规范结果。
    pub fn mul<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |left: &Fraction, right, control| {
                product(
                    left,
                    &right.numerator.value,
                    &right.denominator.value,
                    control,
                )
            },
        )
    }

    /// 拒绝零除数，交叉约分后精确乘倒数并检查结果。
    pub fn div<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |left: &Fraction, right, control| {
                if right.numerator.value.is_zero() {
                    return Err(RuntimeError::division_by_zero("fractions.div").into());
                }
                product(
                    left,
                    &right.denominator.value,
                    &right.numerator.value,
                    control,
                )
            },
        )
    }

    /// 使用精确交叉积比较，返回 -1、0 或 1。
    pub fn compare<C>(
        &self,
        other: &Self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<i64, C> {
        binary(
            &self.0,
            &other.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |left: &Fraction, right, control| {
                let l = control.host(|| &left.numerator.value * &right.denominator.value)?;
                let r = control.host(|| &right.numerator.value * &left.denominator.value)?;
                Ok(comparison(control.host(|| l.cmp(&r))?))
            },
        )
    }

    /// 将 decimal 精确表示为整数比，按最简分数的分量验限。
    pub fn from_decimal<C>(
        value: &DecimalValue,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        value.operate(checkpoint, |value, control| {
            let numerator = scaled(&value.coefficient, (-value.scale).max(0) as u32, control)?;
            let numerator = control.host(|| numerator.into_owned())?;
            let denominator = power_of_ten(value.scale.max(0) as u32, control)?;
            Fraction::normalized(numerator, denominator, control)
        })
    }

    /// 使用逐次显式 decimal 上下文对精确商舍入一次。
    pub fn to_decimal<C>(
        &self,
        precision: i64,
        rounding: &str,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<DecimalValue, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |value: &Fraction, control| {
                let (precision, rounding) = decimal::context(precision, rounding)?;
                decimal::from_ratio(
                    &value.numerator,
                    &value.denominator,
                    0,
                    precision,
                    rounding,
                    control,
                )
            },
        )
    }

    /// 将精确商舍入为最近 binary64，同距取偶。非零负值可舍到负零。
    pub fn to_float_lossy<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<f64, C> {
        unary(
            &self.0,
            RuntimeTypeTag::Fraction,
            checkpoint,
            |value: &Fraction, control| float_bits(value, control).map(f64::from_bits),
        )
    }
}

/// 直接对有理数商编码 IEEE binary64，正常数和次正规数共用商余舍入。
fn float_bits<C>(value: &Fraction, control: &mut Control<'_, C>) -> Result<u64, C> {
    const MIN_NORMAL_EXPONENT: i32 = -1022;
    const MAX_EXPONENT: i32 = 1023;
    const EXPONENT_BIAS: i32 = 1023;
    const FRACTION_BITS: i32 = 52;
    const HIDDEN_BIT: u64 = 1 << FRACTION_BITS;
    let numerator = &value.numerator.value;
    let denominator = &value.denominator.value;
    if numerator.is_zero() {
        return Ok(0);
    }
    let sign = u64::from(numerator.sign() == Sign::Minus) << 63;
    // 精确指数等于位数差或小一。远超两个边界时无需展开移位。
    let guess = numerator.bits() as i32 - denominator.bits() as i32;
    if guess < MIN_NORMAL_EXPONENT - FRACTION_BITS - 1 {
        return Ok(sign);
    }
    if guess > MAX_EXPONENT + 1 {
        return Err(float_overflow().into());
    }
    let order = if guess >= 0 {
        let shifted = control.host(|| denominator.magnitude() << guess as u32)?;
        control.host(|| numerator.magnitude().cmp(&shifted))?
    } else {
        let shifted = control.host(|| numerator.magnitude() << (-guess) as u32)?;
        control.host(|| shifted.cmp(denominator.magnitude()))?
    };
    let mut exponent = guess - i32::from(order == Ordering::Less);
    if exponent > MAX_EXPONENT {
        return Err(float_overflow().into());
    }

    // 额外移位至多 1,074 位，即至多增加 324 个十进制位。
    let quantum = exponent.max(MIN_NORMAL_EXPONENT) - FRACTION_BITS;
    let rounded = if quantum < 0 {
        let shifted = control.host(|| numerator << (-quantum) as u32)?;
        rounded_quotient(&shifted, denominator, Rounding::HalfEven, control)?
    } else {
        let shifted = control.host(|| denominator << quantum as u32)?;
        rounded_quotient(numerator, &shifted, Rounding::HalfEven, control)?
    };
    let mut significand = rounded
        .magnitude()
        .to_u64()
        .expect("binary64 尾数最多 54 位");
    if exponent < MIN_NORMAL_EXPONENT {
        // 次正规数舍入进位时，此位模式恰好是最小正常数。
        return Ok(sign | significand);
    }
    if significand == HIDDEN_BIT << 1 {
        significand >>= 1;
        exponent += 1;
        if exponent > MAX_EXPONENT {
            return Err(float_overflow().into());
        }
    }
    let biased = (exponent + EXPONENT_BIAS) as u64;
    Ok(sign | (biased << FRACTION_BITS) | (significand - HIDDEN_BIT))
}

/// 只在正确舍入的最终结果超出有限 binary64 时交付 009。
fn float_overflow() -> RuntimeError {
    RuntimeError::numeric_overflow("分数舍入结果超出有限 binary64 范围")
}
