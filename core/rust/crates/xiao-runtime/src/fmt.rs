//! B6 单实参模板的校验、字节预算和原子发布。

use std::io::{Cursor, Write};

use crate::operation_control::{CheckpointResult, Control};
use crate::{ALLOCATION_CODE, RuntimeError, RuntimeErrorKind, StringHandle};

/// 冻结格式、边界和中断回归。
#[cfg(test)]
#[path = "fmt_tests.rs"]
mod tests;

/// 模板格式化的 Runtime 错误或调用方中断。
pub use crate::operation_control::{Failure, Result};

/// UTF-8 模板、文本实参和最终结果的含边界限额。
const MAX_TEMPLATE: usize = 8_192;
/// 文本实参的 UTF-8 字节上限。
const MAX_TEXT: usize = 65_536;
/// 单个格式项的标量宽度上限。
const MAX_WIDTH: usize = 65_536;
/// 模板的格式项数上限。
const MAX_FIELDS: usize = 32;
/// 最终结果的 UTF-8 字节上限。
const MAX_OUTPUT: usize = 262_144;
/// 定点格式的小数位数上限。
const MAX_PRECISION: usize = 17;
/// 符号、最多 309 位整数、点和最多 17 位小数。
const NUMBER_BYTES: usize = 328;

/// 将同一个文本实参填入模板中的各个字段。
pub fn format_text<C>(
    template: &StringHandle,
    value: &StringHandle,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<StringHandle, C> {
    template.with_str(|template| {
        value.with_str(|text| format(template, Value::Text(text), checkpoint))
    })??
}

/// 按模板所选的进制和对齐格式化有符号整数。
pub fn format_integer<C>(
    template: &StringHandle,
    value: i64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<StringHandle, C> {
    template.with_str(|template| format(template, Value::Integer(value), checkpoint))?
}

/// 按模板所选的精度和对齐格式化有限 binary64 值。
pub fn format_float<C>(
    template: &StringHandle,
    value: f64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<StringHandle, C> {
    template.with_str(|template| format(template, Value::Float(value), checkpoint))?
}

/// 实参借读视图，贯穿格式检查和结果生成。
#[derive(Clone, Copy)]
enum Value<'a> {
    Text(&'a str),
    Integer(i64),
    Float(f64),
}

impl<'a> Value<'a> {
    /// 根据实参类型选择缺省格式项。
    fn default_spec(self) -> Spec {
        let (kind, align) = match self {
            Self::Text(_) => ('s', '<'),
            Self::Integer(_) => ('d', '>'),
            Self::Float(_) => ('f', '>'),
        };
        Spec {
            kind,
            align,
            fill: ' ',
            width: 0,
            precision: 6,
        }
    }

    /// 检查格式项是否适用于当前实参。
    fn accepts(self, kind: char) -> bool {
        match self {
            Self::Text(_) => kind == 's',
            Self::Integer(_) => matches!(kind, 'd' | 'b' | 'o' | 'x' | 'X'),
            Self::Float(_) => kind == 'f',
        }
    }

    /// 借出原文本或在固定暂存中渲染数字。
    fn render<'b>(self, spec: Spec, buffer: &'b mut [u8; NUMBER_BYTES]) -> &'b str
    where
        'a: 'b,
    {
        let mut number = Cursor::new(buffer.as_mut_slice());
        let written = match self {
            Self::Text(text) => return text,
            Self::Integer(value) if spec.kind == 'd' => write!(number, "{value}"),
            Self::Integer(value) => {
                if value < 0 {
                    number.write_all(b"-").expect("数字缓冲容纳符号");
                }
                let magnitude = value.unsigned_abs();
                match spec.kind {
                    'b' => write!(number, "{magnitude:b}"),
                    'o' => write!(number, "{magnitude:o}"),
                    'x' => write!(number, "{magnitude:x}"),
                    'X' => write!(number, "{magnitude:X}"),
                    _ => unreachable!("已验证整数格式"),
                }
            }
            // Rust 的 Display 定点格式直接对 binary64 精确值取最近偶数，并保留符号位。
            Self::Float(value) => write!(number, "{value:.precision$}", precision = spec.precision),
        };
        written.expect("数字缓冲容纳冻结精度下的有限数字");
        let len = number.position() as usize;
        std::str::from_utf8(&buffer[..len]).expect("数字输出为 ASCII")
    }
}

/// 一个校验后的字段及其填充规格。
#[derive(Clone, Copy)]
struct Field {
    start: usize,
    end: usize,
    spec: Spec,
}

/// 格式项各部分，宽度和精度已检验。
#[derive(Clone, Copy)]
struct Spec {
    kind: char,
    align: char,
    fill: char,
    width: usize,
    precision: usize,
}

/// 在所有模板语义通过后核算输出预算，最后一次性发布拥有字符串。
fn format<C>(
    template: &str,
    value: Value<'_>,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<StringHandle, C> {
    let mut control = Control::begin(&mut checkpoint)?;
    let text = match value {
        Value::Text(text) => text,
        _ => "",
    };
    if template.len() > MAX_TEMPLATE || text.len() > MAX_TEXT {
        return Err(Error::Limit.into());
    }
    let mut fields = [None; MAX_FIELDS];
    let literal_bytes = scan(template, value, &mut fields, &mut control)?;
    if matches!(value, Value::Float(number) if !number.is_finite()) {
        return Err(Error::Nonfinite.into());
    }

    let mut text_width = 0;
    if fields[0].is_some() {
        for ch in text.chars() {
            account(ch, &mut control)?;
            text_width += 1;
        }
    }
    let mut numbers = [[0; NUMBER_BYTES]; MAX_FIELDS];
    let mut plan = [None; MAX_FIELDS];
    let mut size = literal_bytes;
    for ((slot, number), field) in plan
        .iter_mut()
        .zip(&mut numbers)
        .zip(fields.into_iter().flatten())
    {
        let spec = field.spec;
        let rendered = control.host(|| value.render(spec, number))?;
        let width = if matches!(value, Value::Text(_)) {
            text_width
        } else {
            rendered.len()
        };
        let fill = spec.width.saturating_sub(width);
        size += rendered.len() + fill * spec.fill.len_utf8();
        if size > MAX_OUTPUT {
            return Err(Error::Limit.into());
        }
        *slot = Some((field, rendered, fill));
    }

    let mut output = String::new();
    output
        .try_reserve_exact(size)
        .map_err(|_| allocation_error())?;
    let mut offset = 0;
    for (field, rendered, fill) in plan.into_iter().flatten() {
        literal(&template[offset..field.start], &mut output, &mut control)?;
        let left = match field.spec.align {
            '<' => 0,
            '^' => fill / 2,
            _ => fill,
        };
        for ch in std::iter::repeat_n(field.spec.fill, left)
            .chain(rendered.chars())
            .chain(std::iter::repeat_n(field.spec.fill, fill - left))
        {
            account(ch, &mut control)?;
            output.push(ch);
        }
        offset = field.end;
    }
    literal(&template[offset..], &mut output, &mut control)?;
    debug_assert_eq!(output.len(), size);
    let output = StringHandle::try_new_controlled(output, &mut control)?;
    control.finish(output)
}

/// 按源码顺序校验结构、完整字段的计数和规格，并计算字面量字节数。
fn scan<C>(
    template: &str,
    value: Value<'_>,
    fields: &mut [Option<Field>; MAX_FIELDS],
    control: &mut Control<'_, C>,
) -> Result<usize, C> {
    let mut chars = template.char_indices().peekable();
    let mut literal_bytes = 0;
    let mut count = 0;
    while let Some((start, ch)) = chars.next() {
        account(ch, control)?;
        match ch {
            '{' | '}' if chars.next_if(|&(_, next)| next == ch).is_some() => {
                account(ch, control)?;
                literal_bytes += 1;
            }
            '{' => {
                let spec_start = start + 1;
                let end = loop {
                    let (index, next) = chars.next().ok_or(Error::Template)?;
                    account(next, control)?;
                    match next {
                        '}' => break index,
                        '{' => return Err(Error::Template.into()),
                        _ => {}
                    }
                };
                let content = &template[spec_start..end];
                let spec = if content.is_empty() {
                    None
                } else {
                    Some(content.strip_prefix(':').ok_or(Error::Template)?)
                };
                let slot = fields.get_mut(count).ok_or(Error::Limit)?;
                *slot = Some(Field {
                    start,
                    end: end + 1,
                    spec: match spec {
                        Some(spec) => parse_spec(spec, value, control)?,
                        None => value.default_spec(),
                    },
                });
                count += 1;
            }
            '}' => return Err(Error::Template.into()),
            _ => literal_bytes += ch.len_utf8(),
        }
    }
    Ok(literal_bytes)
}

/// 先匹配 fill+align，再匹配 align，延迟宽度错误直到格式和精度通过。
fn parse_spec<C>(text: &str, value: Value<'_>, control: &mut Control<'_, C>) -> Result<Spec, C> {
    let mut spec = value.default_spec();
    let mut chars = text.chars();
    let first = chars.next();
    let second = chars.next();
    let align = |ch| matches!(ch, '<' | '>' | '^');
    let rest = match (first, second) {
        (Some(fill), Some(direction)) if align(direction) => {
            spec.fill = fill;
            spec.align = direction;
            chars.as_str()
        }
        (Some(direction), _) if align(direction) => {
            spec.align = direction;
            &text[1..]
        }
        _ => text,
    };
    let mut chars = rest.chars().peekable();
    spec.width = decimal(&mut chars, control)?.unwrap_or(0);
    let precision = if chars.next_if_eq(&'.').is_some() {
        Some(decimal(&mut chars, control)?.ok_or(Error::Spec)?)
    } else {
        None
    };
    spec.kind = chars.next().ok_or(Error::Spec)?;
    if chars.next().is_some() || !value.accepts(spec.kind) {
        return Err(Error::Spec.into());
    }
    if let Some(precision) = precision {
        if spec.kind != 'f' || precision > MAX_PRECISION {
            return Err(Error::Spec.into());
        }
        spec.precision = precision;
    }
    if spec.width > MAX_WIDTH {
        return Err(Error::Limit.into());
    }
    Ok(spec)
}

/// 消费所有前导 ASCII 数字，饱和累加保留任意长前导零。
fn decimal<C>(
    chars: &mut std::iter::Peekable<std::str::Chars<'_>>,
    control: &mut Control<'_, C>,
) -> Result<Option<usize>, C> {
    let mut value: Option<usize> = None;
    while let Some(digit) = chars.next_if(char::is_ascii_digit) {
        account(digit, control)?;
        value = Some(
            value
                .unwrap_or(0)
                .saturating_mul(10)
                .saturating_add(digit as usize - '0' as usize),
        );
    }
    Ok(value)
}

/// 写出已校验的字面区段，每对转义花括号输出一个标量。
fn literal<C>(text: &str, output: &mut String, control: &mut Control<'_, C>) -> Result<(), C> {
    let mut chars = text.chars();
    while let Some(ch) = chars.next() {
        account(ch, control)?;
        output.push(ch);
        if matches!(ch, '{' | '}') {
            chars.next();
            account(ch, control)?;
        }
    }
    Ok(())
}

/// 按字节和标量累计运行控制预算。
fn account<C>(ch: char, control: &mut Control<'_, C>) -> Result<(), C> {
    control.bytes(ch.len_utf8())?;
    control.node()
}

/// 冻结的模板、格式项、非有限数及配额错误。
enum Error {
    Template,
    Spec,
    Nonfinite,
    Limit,
}

impl<C> From<Error> for Failure<C> {
    /// 交付对应的 Runtime 错误身份与类别。
    fn from(error: Error) -> Self {
        let (kind, code, id, message) = match error {
            Error::Template => (
                RuntimeErrorKind::Other,
                "FMT_INVALID_TEMPLATE",
                "runtime.fmt_template",
                "格式模板结构无效",
            ),
            Error::Spec => (
                RuntimeErrorKind::Other,
                "FMT_INVALID_SPEC",
                "runtime.fmt_spec",
                "格式项无效",
            ),
            Error::Nonfinite => (
                RuntimeErrorKind::Other,
                "FMT_NONFINITE",
                "runtime.fmt_nonfinite",
                "定点格式只接受有限浮点数",
            ),
            Error::Limit => (
                RuntimeErrorKind::Resource,
                "FMT_LIMIT_EXCEEDED",
                "runtime.fmt_limit",
                "格式化资源超限",
            ),
        };
        Self::Runtime(RuntimeError::new(kind, code, id, message))
    }
}

/// 受控输出缓冲区的分配错误沿共享 Runtime 身份返回。
fn allocation_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        ALLOCATION_CODE,
        "runtime.allocation",
        "无法分配格式化结果缓冲区",
    )
}
