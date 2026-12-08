//! 在 HTTP 私有额度内构造独立的 Xiao 值，通过内核的最终检查后交付。

use std::sync::{Arc, atomic::AtomicUsize};

use xiao_runtime::component_support::values::{CHECKPOINT_NODES, Control, Failure, Result};
use xiao_runtime::{ArrayHandle, RuntimeValue, StringHandle};

use super::limits::Memory;
use super::{Headers, allocate, copy_string};

/// 校验前保留结果的内存预约，内核最终检查通过后移交给用户值账本。
pub(super) type Staged<C> = Result<(RuntimeValue, Option<Memory>), C>;

/// Runtime 对象头与静态载荷的保守预约。
const OBJECT_BYTES: usize = 256;

/// 在最终检查前升宽字节并预留用户数组。
pub(super) fn body<C>(
    source: &[u8],
    account: &Arc<AtomicUsize>,
    mut check: impl FnMut() -> Result<(), C>,
) -> Staged<C> {
    let memory = Memory::reserve(
        account,
        OBJECT_BYTES + size_of_val(source) * size_of::<RuntimeValue>(),
    )?;
    let mut values = allocate(source.len())?;
    for chunk in source.chunks(CHECKPOINT_NODES) {
        check()?;
        values.extend(chunk.iter().map(|&byte| RuntimeValue::Int(i64::from(byte))));
    }
    Ok((
        RuntimeValue::Array(ArrayHandle::try_new(values)?),
        Some(memory),
    ))
}

/// 生成头的独立二维数组，保留内核排序。
pub(super) fn headers<C>(
    source: &Headers,
    account: &Arc<AtomicUsize>,
    mut check: impl FnMut() -> Result<(), C>,
) -> Staged<C> {
    // 头部已由内核保证为 ASCII，每行最多两个字符串和一个数组。
    let bytes = OBJECT_BYTES
        + source.len() * (3 * OBJECT_BYTES + 3 * size_of::<RuntimeValue>())
        + source
            .iter()
            .map(|(name, value)| name.len() + value.len())
            .sum::<usize>();
    let memory = Memory::reserve(account, bytes)?;
    let mut rows = allocate(source.len())?;
    for (name, value) in source {
        let mut row = allocate(2)?;
        row.push(RuntimeValue::Str(string(name, &mut check)?));
        row.push(RuntimeValue::Str(string(value, &mut check)?));
        rows.push(RuntimeValue::Array(ArrayHandle::try_new(row)?));
    }
    Ok((
        RuntimeValue::Array(ArrayHandle::try_new(rows)?),
        Some(memory),
    ))
}

/// 为字符串及 UTF-8 字符索引预约暂存。
pub(super) fn text<C>(
    source: &str,
    account: &Arc<AtomicUsize>,
    mut check: impl FnMut() -> Result<(), C>,
) -> Staged<C> {
    let bytes = OBJECT_BYTES + source.len() * (1 + 2 * size_of::<usize>());
    let memory = Memory::reserve(account, bytes)?;
    Ok((RuntimeValue::Str(string(source, &mut check)?), Some(memory)))
}

/// 有界复制字符串并建立字符索引。
fn string<C>(source: &str, mut check: impl FnMut() -> Result<(), C>) -> Result<StringHandle, C> {
    let copied = copy_string(source, &mut check)?;
    let control = &mut Control::begin(&mut check).map_err(flatten)?;
    StringHandle::try_new_controlled(copied, control).map_err(flatten)
}

/// 保留内核检查点产生的 HTTP 错误与原始运行中断。
fn flatten<C>(failure: Failure<Failure<C>>) -> Failure<C> {
    match failure {
        Failure::Runtime(error) => Failure::Runtime(error),
        Failure::Interrupted(failure) => failure,
    }
}
