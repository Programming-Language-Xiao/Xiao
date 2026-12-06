//! 受限的整数缩放和共用的一次商余舍入。

use std::{borrow::Cow, cmp::Ordering};

use bigdecimal::Zero;
use num_bigint::BigInt;
use num_integer::Integer;

use super::{Component, MAX_WORK_DIGITS, Result, check_digits};
use crate::{RuntimeError, RuntimeResult, operation_control::Control};

/// 冻结的七种舍入方向。
#[derive(Clone, Copy)]
pub(super) enum Rounding {
    /// 最近，同距取偶。
    HalfEven,
    /// 最近，同距远离零。
    HalfUp,
    /// 最近，同距靠近零。
    HalfDown,
    /// 向零。
    TowardZero,
    /// 远离零。
    AwayFromZero,
    /// 向负无穷。
    Floor,
    /// 向正无穷。
    Ceiling,
}

impl Rounding {
    /// 逐字识别显式的舍入名称。
    pub(super) fn parse(text: &str) -> RuntimeResult<Self> {
        match text {
            "half_even" => Ok(Self::HalfEven),
            "half_up" => Ok(Self::HalfUp),
            "half_down" => Ok(Self::HalfDown),
            "toward_zero" => Ok(Self::TowardZero),
            "away_from_zero" => Ok(Self::AwayFromZero),
            "floor" => Ok(Self::Floor),
            "ceiling" => Ok(Self::Ceiling),
            _ => Err(RuntimeError::invalid_value("未知的十进制舍入名称")),
        }
    }
}

/// 构造有工作位数上限的十进制幂。
pub(super) fn power_of_ten<C>(power: u32, control: &mut Control<'_, C>) -> Result<BigInt, C> {
    check_digits(power as usize + 1, MAX_WORK_DIGITS)?;
    control.host(|| BigInt::from(10_u8).pow(power))
}

/// 对系数乘以非负十进制幂，预先检查其精确工作位数。
pub(super) fn scaled<'a, C>(
    part: &'a Component,
    power: u32,
    control: &mut Control<'_, C>,
) -> Result<Cow<'a, BigInt>, C> {
    if power == 0 || part.value.is_zero() {
        return Ok(Cow::Borrowed(&part.value));
    }
    check_digits(part.digits + power as usize, MAX_WORK_DIGITS)?;
    let factor = power_of_ten(power, control)?;
    Ok(Cow::Owned(control.host(|| &part.value * factor)?))
}

/// 按指定方向在整数商的位置舍入一次。分母非零，双倍余数至多比分母多一位。
pub(super) fn rounded_quotient<C>(
    numerator: &BigInt,
    denominator: &BigInt,
    rounding: Rounding,
    control: &mut Control<'_, C>,
) -> Result<BigInt, C> {
    let (quotient, remainder) = control.host(|| numerator.div_rem(denominator))?;
    if remainder.is_zero() {
        return Ok(quotient);
    }
    let negative = numerator.sign() != denominator.sign();
    let increment = match rounding {
        Rounding::TowardZero => false,
        Rounding::AwayFromZero => true,
        Rounding::Floor => negative,
        Rounding::Ceiling => !negative,
        Rounding::HalfEven | Rounding::HalfUp | Rounding::HalfDown => {
            let twice = control.host(|| remainder.magnitude() << 1_u8)?;
            match control.host(|| twice.cmp(denominator.magnitude()))? {
                Ordering::Greater => true,
                Ordering::Less => false,
                Ordering::Equal => match rounding {
                    Rounding::HalfEven => quotient.is_odd(),
                    Rounding::HalfUp => true,
                    _ => false,
                },
            }
        }
    };
    if increment {
        control.host(|| if negative { quotient - 1 } else { quotient + 1 })
    } else {
        Ok(quotient)
    }
}
