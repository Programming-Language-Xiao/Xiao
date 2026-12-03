//! B6 冻结的 Unicode 方言、PikeVM 匹配和有界替换。

/// AST 接纳、HIR 翻译和两份 NFA 的编译。
mod pattern;
/// 原串内推进、模板校验和替换输出。
mod replacement;
/// 冻结错误、资源、匹配和运行控制回归。
#[cfg(test)]
mod tests;

use std::any::Any;

use regex_automata::{Span, nfa::thompson::pikevm::PikeVM};

use crate::memory::{ObjectLayout, ObjectPayload, try_allocate_payload};
use crate::operation_control::{CheckpointResult, Control};
use crate::{
    ALLOCATION_CODE, ArrayHandle, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeTypeTag,
    RuntimeValue, StringHandle, StrongHandle,
};

/// 正则运算的 Runtime 错误或调用方中断。
pub use crate::operation_control::{Failure, Result};

/// 显式捕获组上限。另有一个记录整次匹配的组。
const MAX_GROUPS: usize = 16;
/// 被搜索文本的 UTF-8 字节上限。
const MAX_TEXT: usize = 262_144;
/// 单次 PikeVM 搜索可预扣的工作量。
const MAX_SEARCH_WORK: u64 = 16_777_216;

/// Runtime 线程内拥有的不可变正则程序。克隆取得独立的强引用。
///
/// ~~~compile_fail,E0277
/// use xiao_runtime::regex::RegexProgram;
/// fn require_send<T: Send>() {}
/// require_send::<RegexProgram>();
/// ~~~
///
/// ~~~compile_fail,E0277
/// use xiao_runtime::regex::RegexProgram;
/// fn require_sync<T: Sync>() {}
/// require_sync::<RegexProgram>();
/// ~~~
#[derive(Clone, Debug)]
pub struct RegexProgram(StrongHandle);

/// 同一份已接纳模式的查找和整串程序。
struct Program {
    search: PikeVM,
    full: PikeVM,
    /// 源码中的显式组数，包含 HIR 化简省掉的组。
    groups: usize,
}

impl ObjectPayload for Program {
    fn type_tag(&self) -> RuntimeTypeTag {
        RuntimeTypeTag::RegexProgram
    }

    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.type_tag())
    }

    fn owned_bytes(&self) -> usize {
        self.search.get_nfa().memory_usage() + self.full.get_nfa().memory_usage()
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

/// 编译冻结方言，交付查找及整串匹配共用的程序句柄。
pub fn compile<C>(
    pattern: &StringHandle,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<RegexProgram, C> {
    pattern.with_str(|pattern| {
        let mut control = Control::begin(&mut checkpoint)?;
        let program = pattern::compile(pattern, &mut control)?;
        let result = RegexProgram(try_allocate_payload(program)?);
        control.finish(result)
    })?
}

impl RegexProgram {
    /// 接收经 ABI 核对标签和归属的强句柄。
    pub(crate) fn from_strong_handle(handle: StrongHandle) -> Self {
        Self(handle)
    }

    /// 将独立拥有的强引用转入 ABI 值槽。
    pub(crate) fn into_strong_handle(self) -> StrongHandle {
        self.0
    }

    /// 比较 Runtime 对象身份，用于内部保留与释放的验证。
    pub(crate) fn same_object(&self, other: &Self) -> bool {
        self.0.same_object(&other.0)
    }

    /// 返回首次命中的零基 Unicode 标量半开区间。未命中时返回空数组。
    pub fn find<C>(
        &self,
        text: &StringHandle,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<ArrayHandle, C> {
        self.spans(text, false, checkpoint)
    }

    /// 按组号返回首次命中的标量半开区间，从整次命中开始。缺席组为 [-1,-1]。
    pub fn captures<C>(
        &self,
        text: &StringHandle,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<ArrayHandle, C> {
        self.spans(text, true, checkpoint)
    }

    /// 运行绝对首尾锚定的程序，判断整个文本是否匹配。
    pub fn is_full_match<C>(
        &self,
        text: &StringHandle,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<bool, C> {
        self.with_text(text, |program, text| {
            let mut control = Control::begin(&mut checkpoint)?;
            check_limit(text.len(), MAX_TEXT, "搜索文本字节")?;
            let re = &program.full;
            charge(re, program.groups, text.len(), MAX_SEARCH_WORK)?;
            let mut cache = control.host(|| re.create_cache())?;
            let matched = control.host(|| re.is_match(&mut cache, text))?;
            control.finish(matched)
        })
    }

    /// 依次替换所有不重叠命中。无命中时返回同一文本对象的拥有引用。
    pub fn replace_all<C>(
        &self,
        text: &StringHandle,
        replacement: &StringHandle,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<StringHandle, C> {
        self.with_text(text, |program, source| {
            replacement.with_str(|template| {
                let mut control = Control::begin(&mut checkpoint)?;
                check_limit(source.len(), MAX_TEXT, "搜索文本字节")?;
                let result = match replacement::replace(program, source, template, &mut control)? {
                    Some(output) => StringHandle::try_new_controlled(output, &mut control)?,
                    None => text.try_clone()?,
                };
                control.finish(result)
            })?
        })
    }

    /// 按参数顺序验证程序和文本句柄，再借读各自载荷。
    fn with_text<R, C>(
        &self,
        text: &StringHandle,
        operation: impl FnOnce(&Program, &str) -> Result<R, C>,
    ) -> Result<R, C> {
        self.0
            .with_payload(RuntimeTypeTag::RegexProgram, |program| {
                text.with_str(|text| operation(program, text))
            })??
    }

    /// 共用首次查找和捕获区间的收集与转换。
    fn spans<C>(
        &self,
        text: &StringHandle,
        all_groups: bool,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<ArrayHandle, C> {
        self.with_text(text, |program, text| {
            let mut control = Control::begin(&mut checkpoint)?;
            check_limit(text.len(), MAX_TEXT, "搜索文本字节")?;
            let re = &program.search;
            charge(re, program.groups, text.len(), MAX_SEARCH_WORK)?;
            let mut cache = control.host(|| re.create_cache())?;
            let mut spans = [None; MAX_GROUPS + 1];
            let count = if all_groups {
                let mut caps = control.host(|| re.create_captures())?;
                control.host(|| re.captures(&mut cache, text, &mut caps))?;
                if caps.is_match() {
                    for (group, span) in spans[..=program.groups].iter_mut().enumerate() {
                        *span = caps.get_group(group);
                    }
                    program.groups + 1
                } else {
                    0
                }
            } else if let Some(found) = control.host(|| re.find(&mut cache, text))? {
                spans[0] = Some(found.span());
                1
            } else {
                0
            };
            let result = scalar_array(text, &spans[..count], &mut control)?;
            control.finish(result)
        })
    }
}

/// 按起点之后的 UTF-8 字节数预扣一次搜索，包含末端位置。
fn charge(re: &PikeVM, groups: usize, suffix_len: usize, remaining: u64) -> RuntimeResult<u64> {
    let work =
        re.get_nfa().states().len() as u64 * (2 * (groups + 1)) as u64 * (suffix_len as u64 + 1);
    if work > MAX_SEARCH_WORK.min(remaining) {
        return Err(limit_error("搜索工作量"));
    }
    Ok(remaining - work)
}

/// 对已收集的捕获端点排序，只遍历一遍有用的原串前缀。
fn scalar_array<C>(
    text: &str,
    spans: &[Option<Span>],
    control: &mut Control<'_, C>,
) -> Result<ArrayHandle, C> {
    let mut offsets = [(0, 0); 2 * (MAX_GROUPS + 1)];
    let mut scalar_offsets = [-1; 2 * (MAX_GROUPS + 1)];
    let mut endpoints = 0;
    for (group, span) in spans.iter().enumerate() {
        if let Some(span) = span {
            offsets[endpoints] = (span.start, group * 2);
            offsets[endpoints + 1] = (span.end, group * 2 + 1);
            endpoints += 2;
        }
    }
    let offsets = &mut offsets[..endpoints];
    offsets.sort_unstable();
    let mut previous_byte = 0;
    let mut scalar = 0;
    for &(byte, slot) in offsets.iter() {
        for ch in text[previous_byte..byte].chars() {
            control.bytes(ch.len_utf8())?;
            control.node()?;
            scalar += 1;
        }
        previous_byte = byte;
        scalar_offsets[slot] = scalar;
    }
    let mut elements = Vec::new();
    elements
        .try_reserve_exact(spans.len() * 2)
        .map_err(|_| allocation_error())?;
    elements.extend(
        scalar_offsets[..spans.len() * 2]
            .iter()
            .copied()
            .map(RuntimeValue::Int),
    );
    Ok(ArrayHandle::try_new(elements)?)
}

/// 检查一项含上限的冻结资源预算。
fn check_limit(actual: usize, limit: usize, resource: &str) -> RuntimeResult<()> {
    if actual > limit {
        return Err(limit_error(resource));
    }
    Ok(())
}

/// 构造冻结的正则资源错误。
fn limit_error(resource: &str) -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        "REGEX_LIMIT_EXCEEDED",
        "runtime.regex_limit",
        format!("正则{resource}超限"),
    )
}

/// 构造受控正则暂存或结果缓冲区的分配错误。
fn allocation_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        ALLOCATION_CODE,
        "runtime.allocation",
        "无法分配正则暂存或结果缓冲区",
    )
}
