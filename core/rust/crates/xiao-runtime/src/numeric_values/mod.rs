//! 由 VM 与原生适配共用的 B5 数值内核。

/// 精确比值及其平方根的 binary64 舍入。
mod binary64;
/// 规范十进制值和逐次显式舍入。
pub mod decimal;
/// 最简分数和精确转换。
pub mod fractions;
/// 受限十进制幂和精确商余舍入。
mod integer;
/// 显式状态的 SplitMix64 伪随机数。
pub mod random;
/// 一维浮点数组的精确统计。
pub mod statistics;
/// 十进制语法、B2 文本桥接与受控文本暂存。
mod text;

use std::{any::Any, cmp::Ordering};

use num_bigint::BigInt;

use crate::memory::{
    ObjectLayout, ObjectPayload, RuntimeTypeTag, StrongHandle, try_allocate_payload,
};
use crate::operation_control::{CheckpointResult, Control};
use crate::value::numeric::allocation_error;
use crate::{RuntimeError, RuntimeResult, RuntimeValue};

/// 数值操作的 Runtime 错误或调用方中断。
pub use crate::operation_control::{Failure, Result};

/// 规范系数和分数分量的十进制位数上限。
const MAX_DIGITS: usize = 4_096;
/// 单个中间整数的十进制位数上限。
const MAX_WORK_DIGITS: usize = 16_384;

/// 保存一个已检查位数的有符号系数或分量。
struct Component {
    value: BigInt,
    digits: usize,
}

impl Component {
    /// 计算分数分量的位数并检查保存域。
    fn checked<C>(value: BigInt, control: &mut Control<'_, C>) -> Result<Self, C> {
        let text = control.host(|| value.to_str_radix(10))?;
        let digits = text.len() - usize::from(text.starts_with('-'));
        check_digits(digits, MAX_DIGITS)?;
        Ok(Self { value, digits })
    }

    /// 估算该整数存活的机器字字节数。
    fn owned_bytes(&self) -> usize {
        (self.value.bits() as usize).div_ceil(usize::BITS as usize) * size_of::<usize>()
    }
}

/// 可恢复地拒绝越过指定十进制位数预算的整数。
fn check_digits(digits: usize, limit: usize) -> RuntimeResult<()> {
    if digits > limit {
        return Err(RuntimeError::numeric_limit(format!(
            "数值的十进制位数超过 {limit}"
        )));
    }
    Ok(())
}

/// 以 Runtime 标量类型检查 B2 整数实参，返回借用的规范数值文本。
fn lint_text(value: &RuntimeValue) -> RuntimeResult<&str> {
    match value {
        RuntimeValue::Lint(text) => Ok(text),
        value => Err(RuntimeError::type_mismatch("lint", value.type_name())),
    }
}

/// 规范比较结果映射为语言的三值整数。
fn comparison(order: Ordering) -> i64 {
    match order {
        Ordering::Less => -1,
        Ordering::Equal => 0,
        Ordering::Greater => 1,
    }
}

/// 在控制分配点预留精确输出或系数缓冲区。
fn text_buffer(capacity: usize) -> RuntimeResult<String> {
    allocation_point()?;
    let mut text = String::new();
    text.try_reserve_exact(capacity)
        .map_err(|_| allocation_error())?;
    Ok(text)
}

/// 只在测试构建中允许注入受控分配失败。
fn allocation_point() -> RuntimeResult<()> {
    #[cfg(test)]
    tests::check_allocation()?;
    Ok(())
}

/// 由 Runtime 强句柄持有的不可变数值载荷。
struct Number<T> {
    value: T,
    tag: RuntimeTypeTag,
    bytes: usize,
}

impl<T: 'static> ObjectPayload for Number<T> {
    fn type_tag(&self) -> RuntimeTypeTag {
        self.tag
    }

    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.tag)
    }

    fn owned_bytes(&self) -> usize {
        self.bytes
    }

    fn on_drop(&mut self) -> RuntimeResult<()> {
        Ok(())
    }

    fn as_any(&self) -> &dyn Any {
        self
    }

    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 可失败地分配数值载荷与对象头，返回独立拥有的强句柄。
fn store<T: 'static>(value: T, tag: RuntimeTypeTag, bytes: usize) -> RuntimeResult<StrongHandle> {
    allocation_point()?;
    try_allocate_payload(Number { value, tag, bytes })
}

/// 检查一元载荷类型后进入运行控制，最终安全点通过后再交付。
fn unary<T: 'static, R, C>(
    handle: &StrongHandle,
    tag: RuntimeTypeTag,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    operation: impl FnOnce(&T, &mut Control<'_, C>) -> Result<R, C>,
) -> Result<R, C> {
    handle.with_payload(tag, |number: &Number<T>| {
        let mut control = Control::begin(&mut checkpoint)?;
        let result = operation(&number.value, &mut control)?;
        control.finish(result)
    })?
}

/// 按签名顺序校验两个载荷的类型，再进入运算。
fn binary<T: 'static, R, C>(
    left: &StrongHandle,
    right: &StrongHandle,
    tag: RuntimeTypeTag,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
    operation: impl FnOnce(&T, &T, &mut Control<'_, C>) -> Result<R, C>,
) -> Result<R, C> {
    left.with_payload(tag, |left: &Number<T>| {
        unary(right, tag, checkpoint, |right, control| {
            operation(&left.value, right, control)
        })
    })?
}

/// 冻结向量、异常优先级和内存回收回归。
#[cfg(test)]
mod tests;
