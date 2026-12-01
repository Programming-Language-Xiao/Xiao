//! 确定性 JSON 写出，完整结果经最终安全点后才交付。

use super::{
    CHECKPOINT_BYTES, CheckpointResult, Control, JsonValue, Limit, MAX_OUTPUT_BYTES, Result, Shape,
    reserve,
};

/// 将任意共享值写成有界的紧凑 JSON 文本。
pub fn stringify<C>(
    value: &JsonValue,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<String, C> {
    let control = Control::begin(&mut checkpoint)?;
    let mut writer = Writer {
        output: Vec::new(),
        control,
    };
    writer.value(value)?;
    // SAFETY: 原 UTF-8 字节或 ASCII 转义全部写完。切分写入的中间缓冲不会交付。
    let text = unsafe { String::from_utf8_unchecked(writer.output) };
    writer.control.finish(text)
}

/// 保存待交付的 JSON 字节缓冲区与写出时的运行控制状态。
struct Writer<'a, C> {
    /// 暂存已编码的字节，供完整写出后构造返回文本。
    output: Vec<u8>,
    /// 写出字节和访问值节点时使用的运行控制状态。
    control: Control<'a, C>,
}

impl<C> Writer<'_, C> {
    /// 按输出剩余限额和字节安全点间隔，将数据分块追加到缓冲区。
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

    /// 按形状递归写出紧凑 JSON，保留数字原文与表键顺序。
    fn value(&mut self, value: &JsonValue) -> Result<(), C> {
        self.control.node()?;
        value.with_node(|node| match &node.shape {
            Shape::Null => self.write(b"null"),
            Shape::Bool(true) => self.write(b"true"),
            Shape::Bool(false) => self.write(b"false"),
            Shape::Number(text) => self.write(text.as_bytes()),
            Shape::String(text) => self.string(text),
            Shape::Array(items) => {
                self.write(b"[")?;
                for (index, item) in items.iter().enumerate() {
                    if index != 0 {
                        self.write(b",")?;
                    }
                    self.value(item)?;
                }
                self.write(b"]")
            }
            Shape::Table(table) => {
                self.write(b"{")?;
                for (index, (key, item)) in table.entries.iter().enumerate() {
                    if index != 0 {
                        self.write(b",")?;
                    }
                    self.string(key)?;
                    self.write(b":")?;
                    self.value(item)?;
                }
                self.write(b"}")
            }
        })?
    }

    /// 写出带双引号的字符串，按 JSON 规则转义引号、反斜杠和控制字符。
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
                0x00..=0x1f => {
                    let hex = b"0123456789abcdef";
                    unicode[4] = hex[usize::from(byte >> 4)];
                    unicode[5] = hex[usize::from(byte & 0xf)];
                    &unicode
                }
                _ => {
                    // 常规字节成段写入，任意长的不转义文本也经过安全点。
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
