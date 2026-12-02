//! 十进制语法、B2 输入桥接和有安全点的文本拷贝。

use num_bigint::BigInt;
use xiao_types::numeric_text::{NUMERIC_DIGIT_LIMIT, NUMERIC_SCALE_LIMIT, NUMERIC_TEXT_LIMIT};

use super::{Component, MAX_DIGITS, Result, check_digits, text_buffer};
use crate::{RuntimeError, RuntimeResult, operation_control::Control};

/// B5 的原始十进制输入字节上限。
pub(super) const MAX_PARSE_BYTES: usize = 8_192;
/// 显式指数和规范 scale 的绝对值上限。
pub(super) const MAX_SCALE: i32 = 4_096;

/// 已扫描的数字片段，允许在 B2 系数中跳过小数点和分隔符。
pub(super) struct Coefficient<'a> {
    bytes: &'a [u8],
    digits: usize,
    negative: bool,
}

impl Coefficient<'_> {
    /// 分配大整数以前可判定输入是否为零。
    pub(super) fn is_zero(&self) -> bool {
        self.bytes == b"0"
    }

    /// 移除整数输入的十进制尾零，返回规范系数和应扣减的 scale。
    pub(super) fn trim_lint<C>(mut self, control: &mut Control<'_, C>) -> Result<(Self, i32), C> {
        let removed = trailing_zeros(self.bytes, control)?;
        self.bytes = &self.bytes[..self.bytes.len() - removed];
        self.digits -= removed;
        Ok((self, removed as i32))
    }

    /// 构造已按适用预算检查的整数。
    pub(super) fn build<C>(self, control: &mut Control<'_, C>) -> Result<Component, C> {
        let mut buffer;
        let bytes = if self.bytes.len() == self.digits {
            self.bytes
        } else {
            buffer = text_buffer(self.digits)?;
            for &byte in self.bytes {
                if byte.is_ascii_digit() {
                    buffer.push(char::from(byte));
                }
                control.bytes(1)?;
            }
            buffer.as_bytes()
        };
        let value = control.host(|| {
            let magnitude = BigInt::parse_bytes(bytes, 10).expect("已检查 ASCII 系数");
            if self.negative { -magnitude } else { magnitude }
        })?;
        Ok(Component {
            value,
            digits: self.digits,
        })
    }
}

/// 计数连续的尾零，保留至少一个数字。
pub(super) fn trailing_zeros<C>(text: &[u8], control: &mut Control<'_, C>) -> Result<usize, C> {
    let mut end = text.len();
    while end > 1 && text[end - 1] == b'0' {
        end -= 1;
        control.bytes(1)?;
    }
    Ok(text.len() - end)
}

/// ASCII 数字扫描器。段内每消费一个字节即计入运行控制。
struct Scanner<'a, 'control, 'run, C> {
    pending: &'a [u8],
    control: &'control mut Control<'run, C>,
}

impl<'a, C> Scanner<'a, '_, '_, C> {
    /// 如果下一字节符合条件，消费并记账。
    fn take(&mut self, predicate: impl FnOnce(u8) -> bool) -> Result<Option<u8>, C> {
        let Some((&byte, rest)) = self.pending.split_first() else {
            return Ok(None);
        };
        if predicate(byte) {
            self.pending = rest;
            self.control.bytes(1)?;
            Ok(Some(byte))
        } else {
            Ok(None)
        }
    }

    /// 读取可选正负号。
    fn sign(&mut self) -> Result<bool, C> {
        Ok(self.take(|byte| matches!(byte, b'+' | b'-'))? == Some(b'-'))
    }

    /// 读取数字段。B2 分隔符须紧邻两位数字。
    fn digits(&mut self, separators: bool) -> Result<usize, C> {
        let mut count = 0;
        while self.take(|byte| byte.is_ascii_digit())?.is_some() {
            count += 1;
            if separators
                && self.take(|byte| byte == b'_')?.is_some()
                && !self.pending.first().is_some_and(u8::is_ascii_digit)
            {
                return Err(syntax().into());
            }
        }
        Ok(count)
    }

    /// 读取完整指数段。饱和计数使任意个前导零可用且无宿主整数溢出。
    fn exponent(&mut self, separators: bool, limit: i32) -> Result<i32, C> {
        let negative = self.sign()?;
        let bytes = self.pending;
        if self.digits(separators)? == 0 {
            return Err(syntax().into());
        }
        let mut value = 0;
        for &byte in &bytes[..bytes.len() - self.pending.len()] {
            if byte.is_ascii_digit() {
                value = (value * 10 + i32::from(byte - b'0')).min(limit + 1);
            }
            self.control.bytes(1)?;
        }
        Ok(if negative { -value } else { value })
    }
}

/// 稳定的文本语法错误。
fn syntax() -> RuntimeError {
    RuntimeError::invalid_value("数值文本不符合 ASCII 十进制语法")
}

/// 从已验证的尾数移除前后零，返回规范系数和被移除的尾零数。
fn canonical_coefficient<'a, C>(
    bytes: &'a [u8],
    negative: bool,
    control: &mut Control<'_, C>,
) -> Result<(Coefficient<'a>, i32), C> {
    let mut first = None;
    let mut end = 0;
    let mut digits = 0;
    let mut trailing = 0;
    for (index, &byte) in bytes.iter().enumerate() {
        if byte.is_ascii_digit() {
            if byte != b'0' {
                first.get_or_insert(index);
                end = index + 1;
                trailing = 0;
            } else if first.is_some() {
                trailing += 1;
            }
            digits += usize::from(first.is_some());
        }
        control.bytes(1)?;
    }
    Ok(match first {
        Some(first) => (
            Coefficient {
                bytes: &bytes[first..end],
                digits: digits - trailing,
                negative,
            },
            trailing as i32,
        ),
        None => (
            Coefficient {
                bytes: b"0",
                digits: 1,
                negative: false,
            },
            0,
        ),
    })
}

/// 检查已标记为 B2 lint 的原始分量，保留整数的数值位数和尾零。
pub(super) fn lint<'a, C>(
    text: &'a str,
    control: &mut Control<'_, C>,
) -> Result<Coefficient<'a>, C> {
    if text.len() > NUMERIC_TEXT_LIMIT {
        return Err(RuntimeError::numeric_limit("lint 文本超过 B2 输入上限").into());
    }
    let mut scan = Scanner {
        pending: text.as_bytes(),
        control,
    };
    let negative = scan.sign()?;
    let bytes = scan.pending;
    if scan.digits(false)? == 0 || !scan.pending.is_empty() {
        return Err(syntax().into());
    }
    let mut start = 0;
    while start + 1 < bytes.len() && bytes[start] == b'0' {
        start += 1;
        control.bytes(1)?;
    }
    let bytes = &bytes[start..];
    check_digits(bytes.len(), MAX_DIGITS)?;
    Ok(Coefficient {
        bytes,
        digits: bytes.len(),
        negative: negative && bytes != b"0",
    })
}

/// 检查规范 scale 的保存域。
pub(super) fn check_scale(scale: i32) -> RuntimeResult<()> {
    if scale.abs() > MAX_SCALE {
        return Err(RuntimeError::numeric_limit("规范 decimal scale 超过 4096"));
    }
    Ok(())
}

/// 解析 B5 严格文本，或从 B2 lfloat 的合法拼写取出精确数值。
pub(super) fn decimal<'a, C>(
    text: &'a str,
    b2: bool,
    control: &mut Control<'_, C>,
) -> Result<(Coefficient<'a>, i32), C> {
    let (byte_limit, exponent_limit) = if b2 {
        (NUMERIC_TEXT_LIMIT, NUMERIC_SCALE_LIMIT)
    } else {
        (MAX_PARSE_BYTES, MAX_SCALE)
    };
    if text.len() > byte_limit {
        return Err(RuntimeError::numeric_limit("decimal 输入文本超过字节上限").into());
    }
    let mut scan = Scanner {
        pending: text.as_bytes(),
        control,
    };
    let negative = scan.sign()?;
    let mantissa = scan.pending;
    let integer = scan.digits(b2)?;
    let point = scan.take(|byte| byte == b'.')?.is_some();
    let fraction = if point { scan.digits(b2)? } else { 0 };
    let raw_digits = integer + fraction;
    if raw_digits == 0 || (!b2 && (integer == 0 || point && fraction == 0)) {
        return Err(syntax().into());
    }
    let mantissa = &mantissa[..mantissa.len() - scan.pending.len()];
    let exponent = if scan.take(|byte| matches!(byte, b'e' | b'E'))?.is_some() {
        scan.exponent(b2, exponent_limit)?
    } else {
        0
    };
    if !scan.pending.is_empty() {
        return Err(syntax().into());
    }
    if !b2 {
        check_digits(raw_digits, MAX_DIGITS)?;
    }
    if exponent.abs() > exponent_limit {
        return Err(RuntimeError::numeric_limit("decimal 原始指数超过上限").into());
    }
    let (part, removed) = canonical_coefficient(mantissa, negative, control)?;
    let scale = if part.is_zero() {
        0
    } else {
        fraction as i32 - exponent - removed
    };
    if b2 && !part.is_zero() {
        check_digits(part.digits + removed as usize, NUMERIC_DIGIT_LIMIT)?;
        if (scale + removed).abs() > NUMERIC_SCALE_LIMIT {
            return Err(RuntimeError::numeric_limit("lfloat 显示 scale 超过 B2 上限").into());
        }
    }
    check_digits(part.digits, MAX_DIGITS)?;
    check_scale(scale)?;
    Ok((part, scale))
}

/// 逐段拷贝 ASCII 数值文本，并在累计字节达到上限时检查运行控制。
pub(super) fn append_ascii<C>(
    output: &mut String,
    mut text: &str,
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    while !text.is_empty() {
        let count = text.len().min(control.remaining_bytes());
        let (chunk, rest) = text.split_at(count);
        output.push_str(chunk);
        control.bytes(count)?;
        text = rest;
    }
    Ok(())
}
