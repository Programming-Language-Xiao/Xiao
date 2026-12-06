//! 在原串语境中推进匹配，按冻结文法展开已校验的模板。

use std::str::CharIndices;

use regex_automata::Input;

use super::{Program, Result, allocation_error, charge, check_limit};
use crate::operation_control::Control;
use crate::{RuntimeError, RuntimeErrorKind};

/// 替换模板 UTF-8 字节限额。
pub(super) const MAX_TEMPLATE: usize = 8_192;
/// 替换调用内所有搜索的累计工作量。
pub(super) const MAX_REPLACE_WORK: u64 = 67_108_864;
/// 替换调用的命中次数限额。
pub(super) const MAX_MATCHES: usize = 1_024;
/// 展开后文本的 UTF-8 字节限额。
pub(super) const MAX_OUTPUT: usize = 1_048_576;

/// 借用的模板片段或已验证的捕获组号。
enum Fragment<'a> {
    Literal(&'a str),
    Group(usize),
}

/// 返回独立构造的替换结果，无命中时指示调用方保留原值。
pub(super) fn replace<C>(
    program: &Program,
    text: &str,
    replacement: &str,
    control: &mut Control<'_, C>,
) -> Result<Option<String>, C> {
    check_limit(replacement.len(), MAX_TEMPLATE, "替换模板字节")?;
    let fragments = template(replacement, program.groups, control)?;
    let re = &program.search;
    let mut work = charge(re, program.groups, text.len(), MAX_REPLACE_WORK)?;
    let mut cache = control.host(|| re.create_cache())?;
    let mut caps = control.host(|| re.create_captures())?;
    let mut output = String::new();
    let mut copied = 0;
    let mut cursor = 0;
    let mut matches = 0;
    loop {
        control.host(|| {
            re.captures(
                &mut cache,
                Input::new(text).span(cursor..text.len()),
                &mut caps,
            )
        })?;
        let Some(found) = caps.get_match() else {
            break;
        };
        matches += 1;
        check_limit(matches, MAX_MATCHES, "替换命中数")?;
        control.node()?;
        append(&mut output, &text[copied..found.start()], control)?;
        for fragment in &fragments {
            control.node()?;
            match fragment {
                Fragment::Literal(literal) => append(&mut output, literal, control)?,
                Fragment::Group(group) => {
                    if let Some(span) = caps.get_group(*group) {
                        append(&mut output, &text[span.range()], control)?;
                    }
                }
            }
        }
        copied = found.end();
        cursor = copied;
        if found.is_empty() {
            let Some(scalar) = text[cursor..].chars().next() else {
                break;
            };
            cursor += scalar.len_utf8();
            control.bytes(scalar.len_utf8())?;
            control.node()?;
        }
        work = charge(re, program.groups, text.len() - cursor, work)?;
    }
    if matches == 0 {
        return Ok(None);
    }
    append(&mut output, &text[copied..], control)?;
    Ok(Some(output))
}

/// 完整校验模板，文字片段保留原 UTF-8 及反斜杠。
fn template<'a, C>(
    source: &'a str,
    max_group: usize,
    control: &mut Control<'_, C>,
) -> Result<Vec<Fragment<'a>>, C> {
    let mut fragments = Vec::new();
    let mut chars = source.char_indices();
    let mut literal_start = 0;
    while let Some((index, scalar)) = next_scalar(&mut chars, control)? {
        if scalar != '$' {
            continue;
        }
        if literal_start < index {
            push_fragment(
                &mut fragments,
                Fragment::Literal(&source[literal_start..index]),
            )?;
        }
        let fragment = match next_scalar(&mut chars, control)? {
            Some((_, '$')) => Fragment::Literal("$"),
            Some((_, '{')) => Fragment::Group(reference(&mut chars, max_group, control)?),
            _ => return Err(invalid().into()),
        };
        push_fragment(&mut fragments, fragment)?;
        literal_start = chars.offset();
    }
    if literal_start < source.len() {
        push_fragment(&mut fragments, Fragment::Literal(&source[literal_start..]))?;
    }
    Ok(fragments)
}

/// 读取无前导零的 ASCII 组号，累积值超出组域后立即拒绝。
fn reference<C>(
    chars: &mut CharIndices<'_>,
    max_group: usize,
    control: &mut Control<'_, C>,
) -> Result<usize, C> {
    let Some((_, first @ '0'..='9')) = next_scalar(chars, control)? else {
        return Err(invalid().into());
    };
    let mut group = first as usize - '0' as usize;
    while group <= max_group {
        match next_scalar(chars, control)? {
            Some((_, '}')) => return Ok(group),
            Some((_, digit @ '0'..='9')) if first != '0' => {
                group = group * 10 + (digit as usize - '0' as usize);
            }
            _ => break,
        }
    }
    Err(invalid().into())
}

/// 读取并记账一个模板标量。
fn next_scalar<C>(
    chars: &mut CharIndices<'_>,
    control: &mut Control<'_, C>,
) -> Result<Option<(usize, char)>, C> {
    let scalar = chars.next();
    if let Some((_, ch)) = scalar {
        control.bytes(ch.len_utf8())?;
        control.node()?;
    }
    Ok(scalar)
}

/// 增加一个片段，保留暂存分配失败的 Runtime 身份。
fn push_fragment<'a>(
    fragments: &mut Vec<Fragment<'a>>,
    fragment: Fragment<'a>,
) -> crate::RuntimeResult<()> {
    fragments.try_reserve(1).map_err(|_| allocation_error())?;
    fragments.push(fragment);
    Ok(())
}

/// 先核算一段的输出字节，再按共享字节安全点分段复制。
fn append<C>(output: &mut String, mut text: &str, control: &mut Control<'_, C>) -> Result<(), C> {
    let size = output.len() + text.len();
    check_limit(size, MAX_OUTPUT, "替换结果字节")?;
    if size > output.capacity() {
        let capacity = size.max(output.capacity() * 2).min(MAX_OUTPUT);
        output
            .try_reserve_exact(capacity - output.len())
            .map_err(|_| allocation_error())?;
    }
    while !text.is_empty() {
        let mut end = text.len().min(control.remaining_bytes());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        if end == 0 {
            control.check()?;
            continue;
        }
        output.push_str(&text[..end]);
        control.bytes(end)?;
        text = &text[end..];
    }
    Ok(())
}

/// 构造替换模板语法或捕获组号错误。
fn invalid() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Other,
        "REGEX_INVALID_REPLACEMENT",
        "runtime.regex_invalid_replacement",
        "正则替换模板或捕获引用无效",
    )
}
