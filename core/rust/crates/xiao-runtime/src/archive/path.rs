//! 归档名的规范化与父路径冲突检测。

use std::cmp::Ordering;

use super::budget::{Buffer, Call, MIB, Reservation, add, bound};
use super::{Error, Result, unicode};
use crate::RuntimeResult;

/// 含目录尾部斜杠的规范名称与原名长度上限。
pub(super) const MAX_NAME: usize = 1_024;
/// 规范化前后单个路径分量的 UTF-8 上限。
pub(super) const MAX_COMPONENT: usize = 255;
/// 单个归档名可含的最多路径分量。
const MAX_COMPONENTS: usize = 32;
/// 原名与规范名各自累计的字节额度。
const MAX_TOTAL: usize = 2 * MIB;

/// 规范字符串和它在调用中占用的容量凭据。
pub(super) struct Text<'m> {
    /// 已经验证的 UTF-8 拼写。
    pub value: String,
    /// 允许文本移入 Runtime 字符串后继续计入调用预算。
    pub reservation: Reservation<'m>,
}

impl<'m> Text<'m> {
    /// 以实际容量预留有界 UTF-8 缓冲。
    fn new<C>(value: &[u8], call: &Call<'_, 'm, C>) -> RuntimeResult<Self> {
        let mut buffer = Buffer::with_capacity(call.memory, value.len())?;
        buffer.extend(value, value.len())?;
        let (bytes, reservation) = buffer.into_parts();
        let value = String::from_utf8(bytes).map_err(|_| Error::InvalidPath)?;
        Ok(Self { value, reservation })
    }
}

/// 同时保留原语义拼写和跨平台冲突比较键。
pub(super) struct Name<'m> {
    /// NFC 完整名称，显式目录带尾部斜杠。
    pub canonical: Text<'m>,
    folded: Text<'m>,
    /// 由容器结构或清单声明确定的目录标志。
    pub directory: bool,
}

#[derive(Default)]
/// 分开累计原始和规范名称的字节总量。
pub(super) struct NameBytes {
    original: usize,
    canonical: usize,
}

impl NameBytes {
    /// 校验每个分量并构造 NFC 拼写与默认完全折叠键。
    pub fn parse<'m, C>(
        &mut self,
        raw: &[u8],
        directory: bool,
        call: &mut Call<'_, 'm, C>,
    ) -> Result<Name<'m>, C> {
        bound(raw.len(), MAX_NAME, "归档名称字节")?;
        let text = std::str::from_utf8(raw).map_err(|_| Error::InvalidPath)?;
        let raw_len = raw.len();
        let text = match text.strip_suffix('/') {
            Some(path) if directory => path,
            Some(_) => return Err(Error::InvalidPath.into()),
            None => text,
        };
        let mut canonical = [0; MAX_NAME];
        let mut folded = [0; 4 * MAX_NAME];
        let mut scratch = [0; 4 * MAX_COMPONENT];
        let mut length = 0;
        let mut key_length = 0;
        for (index, part) in text.split('/').enumerate() {
            bound(index + 1, MAX_COMPONENTS, "路径分量数")?;
            bound(part.len(), MAX_COMPONENT, "路径分量字节")?;
            validate_component(part)?;
            call.work(part.len())?;
            let size = unicode::nfc(part, false, &mut scratch);
            let normalized = std::str::from_utf8(&scratch[..size]).expect("Unicode NFC");
            bound(size, MAX_COMPONENT, "路径分量字节")?;
            validate_component(normalized)?;
            call.work(size)?;
            if index != 0 {
                append(&mut canonical, &mut length, b"/")?;
                // 折叠键使用比所有合法路径字节都小的分隔符，使字节序与分量序一致。
                append(&mut folded, &mut key_length, &[0])?;
            }
            append(&mut canonical, &mut length, normalized.as_bytes())?;
            let normalized =
                std::str::from_utf8(&canonical[length - size..length]).expect("Unicode NFC");
            let folded_size = unicode::nfc(normalized, true, &mut scratch);
            call.work(folded_size)?;
            append(&mut folded, &mut key_length, &scratch[..folded_size])?;
            call.node()?;
        }
        if directory {
            append(&mut canonical, &mut length, b"/")?;
        }
        self.original = add(self.original, raw_len, MAX_TOTAL, "原名称累计字节")?;
        self.canonical = add(self.canonical, length, MAX_TOTAL, "规范名称累计字节")?;
        Ok(Name {
            canonical: Text::new(&canonical[..length], call)?,
            folded: Text::new(&folded[..key_length], call)?,
            directory,
        })
    }
}

/// 在名称缓冲区边界内追加一个分量或分隔符。
fn append(out: &mut [u8], length: &mut usize, input: &[u8]) -> RuntimeResult<()> {
    let end = add(*length, input.len(), out.len(), "归档名称字节")?;
    out[*length..end].copy_from_slice(input);
    *length = end;
    Ok(())
}

/// 拒绝无法安全表示在归档路径内的字符、拼写和设备名。
pub(super) fn validate_component(part: &str) -> RuntimeResult<()> {
    if part.is_empty()
        || part.ends_with(['.', ' '])
        || part.chars().any(|c| {
            c.is_control() || matches!(c, '<' | '>' | ':' | '"' | '|' | '?' | '*' | '\\' | '/')
        })
    {
        return Err(Error::InvalidPath.into());
    }
    let stem = part
        .split('.')
        .next()
        .unwrap_or_default()
        .trim_end_matches(' ');
    let device = ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"]
        .iter()
        .any(|name| stem.eq_ignore_ascii_case(name));
    let port = stem
        .get(..3)
        .is_some_and(|p| p.eq_ignore_ascii_case("COM") || p.eq_ignore_ascii_case("LPT"))
        && matches!(
            &stem[3..],
            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
        );
    if device || port {
        return Err(Error::InvalidPath.into());
    }
    Ok(())
}

impl Name<'_> {
    /// 借读包含显式目录尾标记的规范名称。
    pub fn text(&self) -> &str {
        &self.canonical.value
    }

    /// 逐分量访问规范拼写，跳过目录尾标记。
    fn components(&self) -> impl Iterator<Item = &str> + Clone {
        self.text().trim_end_matches('/').split('/')
    }

    /// 逐分量访问同名冲突比较键。
    fn key(&self) -> impl Iterator<Item = &str> {
        self.folded.value.split(char::from(0))
    }
}

/// 按折叠后的分量序排序，隐式父目录的所有后代会组成连续区间。
pub(super) fn check_conflicts<'m, C, T>(
    entries: &[T],
    name: impl Fn(&T) -> &Name<'m>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C> {
    let order = sorted_indices(entries.len(), call, |left, right, call| {
        compare_text(
            &name(&entries[left]).folded.value,
            &name(&entries[right]).folded.value,
            call,
        )
    })?;
    for pair in order.windows(2) {
        let first = name(&entries[pair[0]]);
        let second = name(&entries[pair[1]]);
        let mut first_components = first.components();
        let mut second_components = second.components();
        for (left, right) in first.key().zip(second.key()) {
            call.node()?;
            if compare_text(left, right, call)? != Ordering::Equal {
                break;
            }
            if compare_text(
                first_components.next().unwrap(),
                second_components.next().unwrap(),
                call,
            )? != Ordering::Equal
            {
                return Err(Error::NameConflict.into());
            }
            if first_components.clone().next().is_none()
                && (!first.directory || second_components.clone().next().is_none())
            {
                return Err(Error::NameConflict.into());
            }
        }
    }
    Ok(())
}

/// 比较字节拼写，每个实际检查的前缀字节计入工作量。
pub(super) fn compare_text<C>(
    left: &str,
    right: &str,
    call: &mut Call<'_, '_, C>,
) -> Result<Ordering, C> {
    for (index, (left, right)) in left.bytes().zip(right.bytes()).enumerate() {
        if left != right {
            call.work(2 * (index + 1))?;
            return Ok(left.cmp(&right));
        }
    }
    call.work(2 * left.len().min(right.len()))?;
    Ok(left.len().cmp(&right.len()))
}

/// 对有界索引做可中断归并，保持同键条目的原始顺序。
pub(super) fn sorted_indices<'m, C>(
    len: usize,
    call: &mut Call<'_, 'm, C>,
    mut compare: impl FnMut(usize, usize, &mut Call<'_, 'm, C>) -> Result<Ordering, C>,
) -> Result<Buffer<'m, usize>, C> {
    let mut order = Buffer::with_capacity(call.memory, len)?;
    let mut scratch = Buffer::with_capacity(call.memory, len)?;
    for index in 0..len {
        order.push(index)?;
        call.node()?;
    }
    scratch.resize(len, 0)?;
    let mut width = 1;
    while width < len {
        for (chunk, out) in order.chunks(2 * width).zip(scratch.chunks_mut(2 * width)) {
            let (mut left, mut right) = chunk.split_at(width.min(chunk.len()));
            for index in out {
                let source = if right.is_empty()
                    || (!left.is_empty() && compare(left[0], right[0], call)? != Ordering::Greater)
                {
                    &mut left
                } else {
                    &mut right
                };
                *index = source[0];
                *source = &source[1..];
                call.node()?;
            }
        }
        std::mem::swap(&mut order, &mut scratch);
        width *= 2;
    }
    Ok(order)
}
