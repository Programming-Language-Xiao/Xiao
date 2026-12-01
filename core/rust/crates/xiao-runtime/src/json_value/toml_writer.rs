//! 按冻结键序将共享表值写成 TOML，拒绝所有不可表示项。

use super::toml_parser::has_nonzero_mantissa;
use super::{
    CHECKPOINT_BYTES, CheckpointResult, Control, JsonValue, Limit, MAX_OUTPUT_BYTES, Result, Shape,
    reserve,
};
use crate::{RuntimeError, RuntimeErrorKind};

/// 将 TOML 可表示的表根值写成紧凑、稳定且有界的 TOML 文本。
pub fn stringify_toml<C>(
    value: &JsonValue,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<String, C> {
    let root_is_table = value.with_node(|node| matches!(&node.shape, Shape::Table(_)))?;
    if !root_is_table {
        return Err(unrepresentable().into());
    }
    let mut control = Control::begin(&mut checkpoint)?;
    validate_value(value, &mut control)?;

    let mut writer = Writer {
        output: Vec::new(),
        control,
    };
    value.with_node(|node| -> Result<(), C> {
        let Shape::Table(table) = &node.shape else {
            return Err(unrepresentable().into());
        };
        for (key, item) in &table.entries {
            writer.string(key)?;
            writer.write(b" = ")?;
            writer.value(item)?;
            writer.write(b"\n")?;
        }
        Ok(())
    })??;
    // SAFETY: 已写完所有合法 UTF-8 源片段和 ASCII 转义。
    let text = unsafe { String::from_utf8_unchecked(writer.output) };
    writer.control.finish(text)
}

/// 构造 TOML 跨格式不可表示值的稳定类型错误。
fn unrepresentable() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Type,
        "TOML_UNREPRESENTABLE_VALUE",
        "runtime.toml_unrepresentable_value",
        "共享值无法无损表示为 TOML",
    )
}

/// 在写出开始前校验每个值节点，并按已排序键序检查数组子值。
fn validate_value<C>(value: &JsonValue, control: &mut Control<'_, C>) -> Result<(), C> {
    control.node()?;
    value.with_node(|node| match &node.shape {
        Shape::Null => Err(unrepresentable().into()),
        Shape::Bool(_) | Shape::String(_) => Ok(()),
        Shape::Number(text) => {
            control.bytes(text.len())?;
            validate_number(text)
        }
        Shape::Array(items) => {
            for item in items {
                validate_value(item, control)?;
            }
            Ok(())
        }
        Shape::Table(table) => {
            for (_, item) in &table.entries {
                validate_value(item, control)?;
            }
            Ok(())
        }
    })?
}

/// 按 JSON 数字的整型或浮点拼写，核对 TOML 的值域和 binary64 接纳规则。
fn validate_number<C>(text: &str) -> Result<(), C> {
    let floating = text.bytes().any(|byte| matches!(byte, b'.' | b'e' | b'E'));
    if !floating {
        if text == "-0" || text.parse::<i64>().is_err() {
            return Err(unrepresentable().into());
        }
        return Ok(());
    }
    let Ok(number) = text.parse::<f64>() else {
        return Err(unrepresentable().into());
    };
    if !number.is_finite() || (number == 0.0 && has_nonzero_mantissa(text)) {
        return Err(unrepresentable().into());
    }
    Ok(())
}

/// 持有 UTF-8 输出暂存字节和 TOML 编码中的运行控制状态。
struct Writer<'a, C> {
    /// 只在成功完成 TOML 编码后构造成返回字符串的暂存缓冲。
    output: Vec<u8>,
    /// 写出字节和访问共享值节点时使用的控制状态。
    control: Control<'a, C>,
}

impl<C> Writer<'_, C> {
    /// 按输出限额和安全点间隔追加固定标点或文本片段。
    fn write(&mut self, mut bytes: &[u8]) -> Result<(), C> {
        while !bytes.is_empty() {
            let space = MAX_OUTPUT_BYTES - self.output.len();
            if space == 0 {
                return Err(Limit::Output.error().into());
            }
            let count = bytes.len().min(space).min(self.control.remaining_bytes());
            reserve(&mut self.output, count)?;
            self.output.extend_from_slice(&bytes[..count]);
            self.control.bytes(count)?;
            bytes = &bytes[count..];
        }
        Ok(())
    }

    /// 递归写出单个非空值及其按 UTF-8 键序组织的内联表子值。
    fn value(&mut self, value: &JsonValue) -> Result<(), C> {
        self.control.node()?;
        value.with_node(|node| match &node.shape {
            Shape::Null => Err(unrepresentable().into()),
            Shape::Bool(true) => self.write(b"true"),
            Shape::Bool(false) => self.write(b"false"),
            Shape::Number(text) => self.write(text.as_bytes()),
            Shape::String(text) => self.string(text),
            Shape::Array(items) => {
                self.write(b"[")?;
                for (index, item) in items.iter().enumerate() {
                    if index != 0 {
                        self.write(b", ")?;
                    }
                    self.value(item)?;
                }
                self.write(b"]")
            }
            Shape::Table(table) => {
                self.write(b"{")?;
                for (index, (key, item)) in table.entries.iter().enumerate() {
                    if index != 0 {
                        self.write(b", ")?;
                    }
                    self.string(key)?;
                    self.write(b" = ")?;
                    self.value(item)?;
                }
                self.write(b"}")
            }
        })?
    }

    /// 将 Unicode TOML 键或字符串写成带基本字符串转义的双引号文本。
    fn string(&mut self, text: &str) -> Result<(), C> {
        self.write(b"\"")?;
        let bytes = text.as_bytes();
        let mut start = 0;
        for (offset, &byte) in bytes.iter().enumerate() {
            let mut unicode = *b"\\u0000";
            let escaped: &[u8] = match byte {
                b'"' => b"\\\"",
                b'\\' => b"\\\\",
                b'\x08' => b"\\b",
                b'\x0c' => b"\\f",
                b'\n' => b"\\n",
                b'\r' => b"\\r",
                b'\t' => b"\\t",
                0x00..=0x1f | 0x7f => {
                    let hex = b"0123456789abcdef";
                    unicode[4] = hex[usize::from(byte >> 4)];
                    unicode[5] = hex[usize::from(byte & 0x0f)];
                    &unicode
                }
                _ => {
                    if offset - start == CHECKPOINT_BYTES / 2 {
                        self.write(&bytes[start..offset])?;
                        start = offset;
                    }
                    continue;
                }
            };
            self.write(&bytes[start..offset])?;
            self.write(escaped)?;
            start = offset + 1;
        }
        self.write(&bytes[start..])?;
        self.write(b"\"")
    }
}
