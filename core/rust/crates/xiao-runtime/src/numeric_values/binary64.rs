//! 精确比值的一次 binary64 舍入。

use std::cmp::Ordering;

use bigdecimal::{ToPrimitive, Zero};
use num_bigint::{BigInt, BigUint, Sign};

use super::Result;
use super::integer::{Rounding, rounded_quotient};
use crate::{RuntimeError, RuntimeResult, operation_control::Control};

/// binary64 的显式尾数位数。
pub(super) const FRACTION_BITS: i32 = 52;
/// 最小次正规数为 2^-1074。
pub(super) const SUBNORMAL_SHIFT: i32 = 1_074;
/// binary64 的符号位。
pub(super) const SIGN_BIT: u64 = 1 << 63;
/// 正常数尾数中隐含的首位。
pub(super) const HIDDEN_BIT: u64 = 1 << FRACTION_BITS;
/// 最小正常数的指数。
const MIN_NORMAL_EXPONENT: i32 = FRACTION_BITS - SUBNORMAL_SHIFT;
/// 最大正常数的指数及指数偏置。
pub(super) const MAX_EXPONENT: i32 = 1_023;

/// 精确指数等于比值两侧的位数差或小一，用整数对齐区分。
fn floor_exponent<C>(
    numerator: &BigUint,
    denominator: &BigUint,
    guess: i32,
    control: &mut Control<'_, C>,
) -> Result<i32, C> {
    let order = if guess >= 0 {
        let shifted = control.host(|| denominator << guess as u32)?;
        control.host(|| numerator.cmp(&shifted))?
    } else {
        let shifted = control.host(|| numerator << (-guess) as u32)?;
        control.host(|| shifted.cmp(denominator))?
    };
    Ok(guess - i32::from(order == Ordering::Less))
}

/// 按已经舍入的尾数编码，处理进位、次正规过渡和最终溢出。
fn encode(
    mut exponent: i32,
    sign: u64,
    mut significand: u64,
    overflow: &str,
) -> RuntimeResult<u64> {
    if exponent < MIN_NORMAL_EXPONENT {
        // 进位恰好得到最小正常数的位模式。
        return Ok(sign | significand);
    }
    if significand == HIDDEN_BIT << 1 {
        significand >>= 1;
        exponent += 1;
    }
    if exponent > MAX_EXPONENT {
        return Err(RuntimeError::numeric_overflow(overflow));
    }
    let biased = (exponent + MAX_EXPONENT) as u64;
    Ok(sign | (biased << FRACTION_BITS) | (significand - HIDDEN_BIT))
}

/// 对精确商按最近偶数舍入。分母为正，负的非零输入保留符号。
pub(super) fn ratio<C>(
    numerator: &BigInt,
    denominator: &BigInt,
    overflow: &str,
    control: &mut Control<'_, C>,
) -> Result<u64, C> {
    if numerator.is_zero() {
        return Ok(0);
    }
    let sign = if numerator.sign() == Sign::Minus {
        SIGN_BIT
    } else {
        0
    };
    let guess = numerator.bits() as i32 - denominator.bits() as i32;
    if guess < -SUBNORMAL_SHIFT - 1 {
        return Ok(sign);
    }
    if guess > MAX_EXPONENT + 1 {
        return Err(RuntimeError::numeric_overflow(overflow).into());
    }
    let exponent = floor_exponent(
        numerator.magnitude(),
        denominator.magnitude(),
        guess,
        control,
    )?;
    if exponent > MAX_EXPONENT {
        return Err(RuntimeError::numeric_overflow(overflow).into());
    }

    // 在目标间距上求整数商余，移位至多 1,074 位。
    let quantum = exponent.max(MIN_NORMAL_EXPONENT) - FRACTION_BITS;
    let rounded = if quantum < 0 {
        let shifted = control.host(|| numerator << (-quantum) as u32)?;
        rounded_quotient(&shifted, denominator, Rounding::HalfEven, control)?
    } else {
        let shifted = control.host(|| denominator << quantum as u32)?;
        rounded_quotient(numerator, &shifted, Rounding::HalfEven, control)?
    };
    let significand = rounded
        .magnitude()
        .to_u64()
        .expect("binary64 尾数最多 54 位");
    Ok(encode(exponent, sign, significand, overflow)?)
}

/// 对非负精确比值的平方根按最近偶数舍入，分母为正。
pub(super) fn sqrt_ratio<C>(
    numerator: &BigUint,
    denominator: &BigUint,
    overflow: &str,
    control: &mut Control<'_, C>,
) -> Result<u64, C> {
    if numerator.is_zero() {
        return Ok(0);
    }
    let guess = numerator.bits() as i32 - denominator.bits() as i32;
    let exponent = floor_exponent(numerator, denominator, guess, control)?.div_euclid(2);
    if exponent > MAX_EXPONENT {
        return Err(RuntimeError::numeric_overflow(overflow).into());
    }
    let shift = 2 * (exponent.max(MIN_NORMAL_EXPONENT) - FRACTION_BITS);
    let significand = if shift < 0 {
        let scaled = control.host(|| numerator << (-shift) as u32)?;
        sqrt_significand(&scaled, denominator, control)?
    } else {
        let scaled = control.host(|| denominator << shift as u32)?;
        sqrt_significand(numerator, &scaled, control)?
    };
    Ok(encode(exponent, 0, significand, overflow)?)
}

/// 求精确比值平方根的整数下界，再比较中点平方，保留除法余数对舍入的影响。
fn sqrt_significand<C>(
    numerator: &BigUint,
    denominator: &BigUint,
    control: &mut Control<'_, C>,
) -> Result<u64, C> {
    // floor(sqrt(N/D)) = isqrt(floor(N/D))。缩放后商小于 2^106。
    let quotient = control.host(|| numerator / denominator)?;
    let lower = quotient.to_u128().expect("缩放后的平方小于 2^106").isqrt() as u64;
    let lhs = control.host(|| numerator << 2_u8)?;
    let midpoint = u128::from(2 * lower + 1).pow(2);
    let rhs = control.host(|| denominator * midpoint)?;
    let order = control.host(|| lhs.cmp(&rhs))?;
    let round_up = order.is_gt() || order.is_eq() && lower & 1 != 0;
    Ok(lower + u64::from(round_up))
}
