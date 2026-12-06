//! 有界的 JSON 语法扫描与值接纳。

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::ops::Range;
use std::str;

use super::{
    CheckpointResult, Control, Entry, Failure, Footprint, JsonValue, Limit, MAX_DEPTH,
    MAX_INPUT_BYTES, MAX_NODES, MAX_NUMBER_BYTES, MAX_PAYLOAD_BYTES, MAX_STRING_BYTES, Result,
    Shape, Table, allocation_error, allocation_point, at, copy_text, reserve, text_buffer,
};
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult};

/// 解析已通过 Rust UTF-8 校验的文本，交付一个根值。
pub fn parse<C>(
    text: &str,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<JsonValue, C> {
    check_input(text.as_bytes())?;
    let control = Control::begin(&mut checkpoint)?;
    Parser::new(text, control).document()
}

/// 从底层字节边界解析，输入限额和运行控制先于 UTF-8 校验。
pub fn parse_bytes<C>(
    input: &[u8],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<JsonValue, C> {
    check_input(input)?;
    let mut control = Control::begin(&mut checkpoint)?;
    let text = validate_utf8(input, &mut control)?;
    Parser::new(text, control).document()
}

/// 接纳恰好一个 JSON 数字 token，保存其精确文本。
pub fn new_number<C>(
    text: &str,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<JsonValue, C> {
    check_input(text.as_bytes())?;
    let control = Control::begin(&mut checkpoint)?;
    let mut parser = Parser::new(text, control);
    parser.number()?;
    if parser.peek().is_some() {
        return Err(parser.syntax(parser.offset).into());
    }
    let value = parser.admit_number(0)?;
    parser.control.finish(value)
}

/// 检查输入字节数，并在第一个超限字节处报告错误。
pub(super) fn check_input(input: &[u8]) -> RuntimeResult<()> {
    if input.len() > MAX_INPUT_BYTES {
        return Err(at(Limit::Input.error(), input, MAX_INPUT_BYTES));
    }
    Ok(())
}

/// 从指定的载荷计数开始解析文档，供测试构造限额边界。
#[cfg(test)]
pub(super) fn parse_with_payload(text: &str, payload: usize) -> Result<JsonValue, ()> {
    let mut checkpoint = || Ok(());
    let control = Control::begin(&mut checkpoint)?;
    let mut parser = Parser::new(text, control);
    parser.payload = payload;
    parser.document()
}

/// 按运行控制允许的字节块校验 UTF-8，并定位第一个无效序列。
pub(super) fn validate_utf8<'a, C>(
    input: &'a [u8],
    control: &mut Control<'_, C>,
) -> Result<&'a str, C> {
    let mut start = 0;
    while start < input.len() {
        let end = input.len().min(start + control.remaining_bytes());
        match str::from_utf8(&input[start..end]) {
            Ok(_) => {
                control.bytes(end - start)?;
                start = end;
            }
            Err(error) if error.error_len().is_none() && end < input.len() => {
                // 块边界切进了一个标量，下一块从该标量首字节重新校验。
                control.bytes(end - start)?;
                start += error.valid_up_to();
            }
            Err(error) => {
                let error = at(
                    RuntimeError::new(
                        RuntimeErrorKind::Type,
                        "DATA_INVALID_UTF8",
                        "runtime.data_invalid_utf8",
                        "输入含无效 UTF-8 序列",
                    ),
                    input,
                    start + error.valid_up_to(),
                );
                return Err(error.into());
            }
        }
    }
    // SAFETY: 所有字节均已通过检查，块末不完整的序列从其首字节重新检查。
    Ok(unsafe { str::from_utf8_unchecked(input) })
}

/// 跟踪 JSON 扫描位置、已用限额和运行控制状态。
struct Parser<'a, 'control, C> {
    /// 已经通过 UTF-8 校验的原始 JSON 文本。
    text: &'a str,
    /// 下一个待读取字节在原文中的零基偏移。
    offset: usize,
    /// 已计入节点限额的值节点数。
    nodes: usize,
    /// 已计入载荷限额的字符串、表键和数字的字节总数。
    payload: usize,
    /// 扫描和构造值时使用的运行控制状态。
    control: Control<'control, C>,
}

/// 记录已校验字符串的原文范围和解码信息。
struct StringToken {
    /// 两个双引号之间的原始字节范围。
    content: Range<usize>,
    /// 解码后的 UTF-8 字节数，用于载荷记账和缓冲区预分配。
    decoded_bytes: usize,
    /// 标记字符串中是否有需要展开的转义序列。
    escaped: bool,
}

impl<'a, 'control, C> Parser<'a, 'control, C> {
    /// 创建绑定输入和运行控制的解析器，从文首和零用量开始扫描。
    fn new(text: &'a str, control: Control<'control, C>) -> Self {
        Self {
            text,
            offset: 0,
            nodes: 0,
            payload: 0,
            control,
        }
    }

    /// 校验文首和尾部，解析恰好一个根值并通过最终安全点交付。
    fn document(mut self) -> Result<JsonValue, C> {
        if self.text.starts_with('\u{feff}') {
            return Err(self.syntax(0).into());
        }
        self.whitespace()?;
        let root = self.value(0)?;
        self.whitespace()?;
        if self.peek().is_some() {
            return Err(self.syntax(self.offset).into());
        }
        self.control.finish(root)
    }

    /// 查看游标处的字节，输入耗尽时返回空值。
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.offset).copied()
    }

    /// 先将待消耗的字节计入运行控制，再向前移动游标。
    fn advance(&mut self, bytes: usize) -> Result<(), C> {
        self.control.bytes(bytes)?;
        self.offset += bytes;
        Ok(())
    }

    /// 游标处的字节匹配时消耗它，并返回是否匹配。
    fn consume(&mut self, byte: u8) -> Result<bool, C> {
        if self.peek() == Some(byte) {
            self.advance(1)?;
            Ok(true)
        } else {
            Ok(false)
        }
    }

    /// 要求下一个字节与预期匹配，否则报告当前位置的语法错误。
    fn expect(&mut self, byte: u8) -> Result<(), C> {
        if !self.consume(byte)? {
            return Err(self.syntax(self.offset).into());
        }
        Ok(())
    }

    /// 消耗当前游标之后连续出现的 JSON 空白字节。
    fn whitespace(&mut self) -> Result<(), C> {
        while self.peek().is_some_and(is_whitespace) {
            self.advance(1)?;
        }
        Ok(())
    }

    /// 按原始输入为 Runtime 错误补上指定偏移处的位置参数。
    fn error_at(&self, error: RuntimeError, offset: usize) -> RuntimeError {
        at(error, self.text.as_bytes(), offset)
    }

    /// 为分配调用返回的 Runtime 错误标注输入位置。
    fn allocation_at<T>(&self, result: Result<T, C>, offset: usize) -> Result<T, C> {
        result.map_err(|failure| match failure {
            Failure::Runtime(error) => self.error_at(error, offset).into(),
            interruption => interruption,
        })
    }

    /// 存储已解析的值节点，并为分配错误标注该节点的起点。
    fn store(&self, shape: Shape, footprint: Footprint, offset: usize) -> Result<JsonValue, C> {
        Ok(JsonValue::store(shape, footprint).map_err(|error| self.error_at(error, offset))?)
    }

    /// 构造指向指定源字节偏移的 JSON 语法错误。
    fn syntax(&self, offset: usize) -> RuntimeError {
        self.error_at(
            RuntimeError::new(
                RuntimeErrorKind::Type,
                "JSON_SYNTAX",
                "runtime.json_syntax",
                "JSON 语法错误",
            ),
            offset,
        )
    }

    /// 累加当前项的载荷字节数，在超限时报告该项的输入位置。
    fn charge_payload(&mut self, bytes: usize, offset: usize) -> Result<(), C> {
        self.payload += bytes;
        if self.payload > MAX_PAYLOAD_BYTES {
            return Err(self.error_at(Limit::Payload.error(), offset).into());
        }
        Ok(())
    }

    /// 按当前字节选择值形状，并在解析该值前核对深度和节点限额。
    fn value(&mut self, depth: usize) -> Result<JsonValue, C> {
        let start = self.offset;
        let next = self.peek().ok_or_else(|| self.syntax(start))?;
        if matches!(next, b'[' | b'{') && depth == MAX_DEPTH {
            return Err(self.error_at(Limit::Depth.error(), start).into());
        }
        self.nodes += 1;
        if self.nodes > MAX_NODES {
            return Err(self.error_at(Limit::Nodes.error(), start).into());
        }
        self.control.node()?;
        match next {
            b'[' => self.array(depth + 1),
            b'{' => self.table(depth + 1),
            b'"' => {
                let token = self.string_token()?;
                self.charge_payload(token.decoded_bytes, start)?;
                let text = self.decode_string(&token)?;
                self.store(
                    Shape::String(text),
                    Footprint::scalar(token.decoded_bytes),
                    start,
                )
            }
            b'-' | b'0'..=b'9' => {
                self.number()?;
                if self
                    .peek()
                    .is_some_and(|byte| !is_whitespace(byte) && !matches!(byte, b',' | b']' | b'}'))
                {
                    return Err(self.syntax(self.offset).into());
                }
                self.admit_number(start)
            }
            b'n' => self.literal(b"null", Shape::Null),
            b't' => self.literal(b"true", Shape::Bool(true)),
            b'f' => self.literal(b"false", Shape::Bool(false)),
            _ => Err(self.syntax(start).into()),
        }
    }

    /// 逐字匹配固定字面量，并保存对应的空值或布尔标量。
    fn literal(&mut self, token: &[u8], shape: Shape) -> Result<JsonValue, C> {
        let start = self.offset;
        for &byte in token {
            self.expect(byte)?;
        }
        self.store(shape, Footprint::scalar(0), start)
    }

    /// 解析由逗号分隔的数组元素，累计其展开统计后保存数组。
    fn array(&mut self, depth: usize) -> Result<JsonValue, C> {
        let start = self.offset;
        self.advance(1)?;
        self.whitespace()?;
        let mut items = Vec::new();
        let mut footprint = Footprint::container();
        if !self.consume(b']')? {
            loop {
                let offset = self.offset;
                let item = self.value(depth)?;
                footprint.include(item.footprint()?, 0);
                reserve(&mut items, 1).map_err(|error| self.error_at(error, offset))?;
                items.push(item);
                self.whitespace()?;
                if self.consume(b']')? {
                    break;
                }
                self.expect(b',')?;
                self.whitespace()?;
            }
        }
        self.store(Shape::Array(items), footprint, start)
    }

    /// 解析表的键和值，拒绝解码后重复的键并按键排序保存。
    fn table(&mut self, depth: usize) -> Result<JsonValue, C> {
        let start = self.offset;
        self.advance(1)?;
        self.whitespace()?;
        let mut entries = HashMap::new();
        let mut footprint = Footprint::container();
        if !self.consume(b'}')? {
            loop {
                let offset = self.offset;
                let token = self.string_token()?;
                let key = self.decode_string(&token)?;
                if entries.contains_key(&key) {
                    let error = RuntimeError::new(
                        RuntimeErrorKind::Type,
                        "JSON_DUPLICATE_KEY",
                        "runtime.json_duplicate_key",
                        "JSON 表中存在重复键",
                    );
                    return Err(self.error_at(error, offset).into());
                }
                self.charge_payload(key.len(), offset)?;
                self.whitespace()?;
                self.expect(b':')?;
                self.whitespace()?;
                let value = self.value(depth)?;
                footprint.include(value.footprint()?, key.len());
                if entries.len() == entries.capacity() {
                    allocation_point().map_err(|error| self.error_at(error, offset))?;
                    entries
                        .try_reserve(1)
                        .map_err(|_| self.error_at(allocation_error(), offset))?;
                }
                entries.insert(key, value);
                self.whitespace()?;
                if self.consume(b'}')? {
                    break;
                }
                self.expect(b',')?;
                self.whitespace()?;
            }
        }
        let sorted = ordered_table(entries, &mut self.control);
        let table = self.allocation_at(sorted, start)?;
        self.store(Shape::Table(table), footprint, start)
    }

    /// 消耗至少一个连续的 ASCII 数字，缺少数字时报告语法错误。
    fn digits(&mut self) -> Result<(), C> {
        if !self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            return Err(self.syntax(self.offset).into());
        }
        while self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
            self.advance(1)?;
        }
        Ok(())
    }

    /// 扫描 JSON 数字的整数、小数和指数部分，校验前导零和必需的数字。
    fn number(&mut self) -> Result<(), C> {
        self.consume(b'-')?;
        if self.consume(b'0')? {
            if self.peek().is_some_and(|byte| byte.is_ascii_digit()) {
                return Err(self.syntax(self.offset).into());
            }
        } else {
            self.digits()?;
        }
        if self.consume(b'.')? {
            self.digits()?;
        }
        if matches!(self.peek(), Some(b'e' | b'E')) {
            self.advance(1)?;
            if matches!(self.peek(), Some(b'+' | b'-')) {
                self.advance(1)?;
            }
            self.digits()?;
        }
        Ok(())
    }

    /// 核对数字长度和累计载荷，将通过检查的原始 token 保存为数字节点。
    fn admit_number(&mut self, start: usize) -> Result<JsonValue, C> {
        let end = self.offset;
        let size = end - start;
        if size > MAX_NUMBER_BYTES {
            return Err(self.error_at(Limit::Number.error(), start).into());
        }
        self.charge_payload(size, start)?;
        let copied = copy_text(&self.text[start..end], &mut self.control);
        let text = self.allocation_at(copied, start)?;
        self.store(Shape::Number(text), Footprint::scalar(size), start)
    }

    /// 扫描完整的带引号字符串，校验语法和解码长度并记录内容范围。
    fn string_token(&mut self) -> Result<StringToken, C> {
        self.expect(b'"')?;
        let start = self.offset;
        let mut decoded_bytes = 0;
        let mut escaped = false;
        let mut overflow = None;
        while self.peek() != Some(b'"') {
            let offset = self.offset;
            escaped |= self.peek() == Some(b'\\');
            decoded_bytes += self.string_scalar()?.len_utf8();
            if decoded_bytes > MAX_STRING_BYTES {
                overflow.get_or_insert(offset);
            }
        }
        let end = self.offset;
        self.advance(1)?;
        if let Some(offset) = overflow {
            return Err(self.error_at(Limit::String.error(), offset).into());
        }
        Ok(StringToken {
            content: start..end,
            decoded_bytes,
            escaped,
        })
    }

    /// 按已校验的范围复制或解码字符串内容，并保持后续扫描从结束引号之后继续。
    fn decode_string(&mut self, token: &StringToken) -> Result<String, C> {
        let start = token.content.start - 1;
        if !token.escaped {
            let copied = copy_text(&self.text[token.content.clone()], &mut self.control);
            return self.allocation_at(copied, start);
        }
        let mut decoded =
            text_buffer(token.decoded_bytes).map_err(|error| self.error_at(error, start))?;
        let resume = self.offset;
        self.offset = token.content.start;
        while self.offset < token.content.end {
            decoded.push(self.string_scalar()?);
        }
        self.offset = resume;
        Ok(decoded)
    }

    /// 读取一个原文或转义的 Unicode 标量，并拒绝未转义的控制字符。
    fn string_scalar(&mut self) -> Result<char, C> {
        let start = self.offset;
        match self.peek() {
            Some(b'\\') => self.escape(start),
            None | Some(0x00..=0x1f) => Err(self.syntax(start).into()),
            Some(_) => {
                let ch = self.text[start..].chars().next().expect("存在当前字符");
                self.advance(ch.len_utf8())?;
                Ok(ch)
            }
        }
    }

    /// 将反斜杠开头的 JSON 转义序列解码为一个字符。
    fn escape(&mut self, start: usize) -> Result<char, C> {
        self.advance(1)?;
        let ch = match self.peek() {
            Some(b'"') => '"',
            Some(b'\\') => '\\',
            Some(b'/') => '/',
            Some(b'b') => '\u{8}',
            Some(b'f') => '\u{c}',
            Some(b'n') => '\n',
            Some(b'r') => '\r',
            Some(b't') => '\t',
            Some(b'u') => {
                self.advance(1)?;
                return self.unicode_escape(start);
            }
            None => return Err(self.syntax(self.offset).into()),
            _ => return Err(self.syntax(start).into()),
        };
        self.advance(1)?;
        Ok(ch)
    }

    /// 读取恰好四位十六进制数字，作为 Unicode 转义的一个码元。
    fn hex4(&mut self, start: usize) -> Result<u32, C> {
        let mut value = 0;
        for _ in 0..4 {
            let byte = self.peek().ok_or_else(|| self.syntax(self.offset))?;
            let digit = char::from(byte)
                .to_digit(16)
                .ok_or_else(|| self.syntax(start))?;
            value = value * 16 + digit;
            self.advance(1)?;
        }
        Ok(value)
    }

    /// 将一个 Unicode 转义码元或一对合法代理项转换为 Unicode 标量。
    fn unicode_escape(&mut self, start: usize) -> Result<char, C> {
        let high = self.hex4(start)?;
        let scalar = match high {
            0xd800..=0xdbff => {
                let low_start = self.offset;
                if self.peek().is_none() {
                    return Err(self.syntax(self.offset).into());
                }
                if !self.consume(b'\\')? {
                    return Err(self.syntax(start).into());
                }
                match self.peek() {
                    None => return Err(self.syntax(self.offset).into()),
                    Some(b'u') => self.advance(1)?,
                    _ => return Err(self.syntax(start).into()),
                }
                let low = self.hex4(low_start)?;
                if !(0xdc00..=0xdfff).contains(&low) {
                    return Err(self.syntax(start).into());
                }
                0x1_0000 + ((high - 0xd800) << 10) + low - 0xdc00
            }
            0xdc00..=0xdfff => return Err(self.syntax(start).into()),
            _ => high,
        };
        Ok(char::from_u32(scalar).expect("已校验 Unicode 标量范围"))
    }
}

/// 判断字节是否为空格、水平制表符、换行或回车。
fn is_whitespace(byte: u8) -> bool {
    matches!(byte, b' ' | b'\t' | b'\n' | b'\r')
}

// 堆逐项取出按 UTF-8 字节最小的键，转序期间也保留节点安全点。
/// 包装参与排序的表项，让堆按解码后的键决定出队顺序。
struct ByKey(Entry);

impl Ord for ByKey {
    /// 反转键的 UTF-8 字节比较顺序，让最大堆优先取出最小键。
    fn cmp(&self, other: &Self) -> Ordering {
        other.0.0.cmp(&self.0.0)
    }
}

impl PartialOrd for ByKey {
    /// 用同一套按键全序返回部分比较的结果。
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for ByKey {
    /// 判断两个表项的解码键是否按字节相等。
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other).is_eq()
    }
}

impl Eq for ByKey {}

/// 通过支持节点安全点的堆排序生成有序表项，并累计键容量。
pub(super) fn ordered_table<C>(
    entries: HashMap<String, JsonValue>,
    control: &mut Control<'_, C>,
) -> Result<Table, C> {
    let mut heap = BinaryHeap::new();
    if !entries.is_empty() {
        allocation_point()?;
        heap.try_reserve_exact(entries.len())
            .map_err(|_| allocation_error())?;
    }
    for entry in entries {
        control.node()?;
        heap.push(ByKey(entry));
    }
    let mut sorted = Vec::new();
    reserve(&mut sorted, heap.len())?;
    let mut key_capacity = 0;
    while let Some(ByKey(entry)) = heap.pop() {
        control.node()?;
        key_capacity += entry.0.capacity();
        sorted.push(entry);
    }
    Ok(Table {
        entries: sorted,
        key_capacity,
    })
}
