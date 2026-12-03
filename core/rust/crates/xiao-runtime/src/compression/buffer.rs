//! 压缩的私有内存预算和拥有数组的转换。

use std::mem::size_of;

use super::{Error, Result, allocation_error};
use crate::operation_control::Control;
use crate::{ArrayHandle, RuntimeError, RuntimeResult, RuntimeValue};

/// 本次调用允许新增的私有内存字节数。
pub(super) const MAX_PRIVATE: usize = 134_217_728;

/// 将同时存活的请求字节相加，含上限。
pub(super) fn private_bytes(parts: &[usize]) -> RuntimeResult<usize> {
    parts
        .iter()
        .try_fold(0usize, |sum, &bytes| sum.checked_add(bytes))
        .filter(|sum| *sum <= MAX_PRIVATE)
        .ok_or_else(|| Error::Limit("私有内存").into())
}

/// 算出指定容量的元素槽字节数。
fn slots<T>(capacity: usize) -> RuntimeResult<usize> {
    capacity
        .checked_mul(size_of::<T>())
        .ok_or_else(|| Error::Limit("私有内存").into())
}

/// 在申请前预扣新旧并存容量，复核实际容量。
pub(super) fn reserve<T, C>(
    buffer: &mut Vec<T>,
    capacity: usize,
    other: usize,
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    if capacity > buffer.capacity() {
        let old = slots::<T>(buffer.capacity())?;
        private_bytes(&[other, old, slots::<T>(capacity)?])?;
        control
            .host(|| buffer.try_reserve_exact(capacity - buffer.len()))?
            .map_err(|_| allocation_error())?;
        private_bytes(&[other, old, slots::<T>(buffer.capacity())?])?;
    }
    Ok(())
}

/// 顺序验证借入元素，以一次申请构造紧凑输入。
pub(super) fn read<C>(
    elements: &[RuntimeValue],
    control: &mut Control<'_, C>,
) -> Result<Vec<u8>, C> {
    let mut bytes = Vec::new();
    reserve(&mut bytes, elements.len(), 0, control)?;
    for element in elements {
        let RuntimeValue::Int(value) = element else {
            return Err(RuntimeError::type_mismatch("int", element.type_name()).into());
        };
        bytes.push(u8::try_from(*value).map_err(|_| Error::InvalidByte)?);
        control.node()?;
    }
    Ok(bytes)
}

/// 一次申请结果槽，最后的安全点通过后交付强句柄。
pub(super) fn into_array<C>(
    bytes: Vec<u8>,
    control: &mut Control<'_, C>,
) -> Result<ArrayHandle, C> {
    let other = private_bytes(&[
        bytes.capacity(),
        ArrayHandle::allocation_overhead(),
        size_of::<ArrayHandle>(),
    ])?;
    let mut elements = Vec::new();
    reserve(&mut elements, bytes.len(), other, control)?;
    for byte in bytes {
        elements.push(RuntimeValue::Int(i64::from(byte)));
        control.node()?;
    }
    Ok(control.host(|| ArrayHandle::try_new(elements))??)
}

/// 紧凑的流输出，持有字节限额和同时存活的私有预算。
pub(super) struct Output {
    /// 已通过预算检查的字节。
    pub(super) bytes: Vec<u8>,
    limit: usize,
    other: usize,
}

impl Output {
    /// 开始收集后端结果。
    pub(super) fn new(limit: usize, other: usize) -> Self {
        Self {
            bytes: Vec::new(),
            limit,
            other,
        }
    }

    /// 追加前预留指定的帧尾字节，扩容按实际分配容量记账。
    pub(super) fn append<C>(
        &mut self,
        bytes: &[u8],
        trailer: usize,
        control: &mut Control<'_, C>,
    ) -> Result<(), C> {
        let required = self
            .bytes
            .len()
            .checked_add(bytes.len())
            .and_then(|length| length.checked_add(trailer))
            .filter(|length| *length <= self.limit)
            .ok_or(Error::Limit("输出字节"))?;
        if required > self.bytes.capacity() {
            let grown = self.bytes.capacity().saturating_mul(2).min(self.limit);
            reserve(&mut self.bytes, required.max(grown), self.other, control)?;
        }
        for chunk in bytes.chunks(super::CHUNK) {
            if chunk.len() > control.remaining_bytes() {
                control.check()?;
            }
            self.bytes.extend_from_slice(chunk);
            control.bytes(chunk.len())?;
        }
        Ok(())
    }
}
