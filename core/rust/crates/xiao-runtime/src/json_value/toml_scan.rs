//! 先于宿主解析，对可识别的 TOML 记号检查资源上限。

use super::{Control, Failure, Limit, MAX_DEPTH, MAX_NUMBER_BYTES, MAX_STRING_BYTES, Result, at};

/// 在 TOML 预扫描中遇到待宿主诊断的句法问题或可直接交付的失败。
enum Stop<C> {
    /// 当前记号无法继续识别，保留宿主的句法诊断。
    Syntax,
    /// 已触发资源限额或运行中断。
    Failure(Failure<C>),
}

/// 预扫描的局部结果。
type Scan<T, C> = std::result::Result<T, Stop<C>>;

/// 源记号为宿主中间树提供的结构项上界，重复路径仍按每次出现计数。
#[derive(Clone, Copy, Default)]
pub(super) struct StructureCount {
    /// 裸键和引用键的路径段数。
    pub(super) keys: usize,
    /// 包括容器在内的赋值及数组元素数。
    pub(super) values: usize,
    /// 数组表额外生成的表节点数。
    pub(super) array_tables: usize,
}

/// 检查显式嵌套、点分路径和原始数字长度，遇到非法记号时交回宿主。
///
/// 识别完全文时交付结构计数，提前停止时由调用者使用全输入最坏预算。
pub(super) fn check<C>(
    text: &str,
    control: &mut Control<'_, C>,
) -> Result<Option<StructureCount>, C> {
    let mut cursor = Cursor::new(text, 0, control);
    match cursor.document() {
        Ok(()) => Ok(Some(cursor.structure)),
        Err(Stop::Syntax) => Ok(None),
        Err(Stop::Failure(error)) => Err(error),
    }
}

/// 沿宿主已验证的键或字符串范围找出首个超过解码字节预算的标量。
pub(super) fn string_overflow<C>(
    text: &str,
    start: usize,
    end: usize,
    control: &mut Control<'_, C>,
) -> Result<usize, C> {
    let mut cursor = Cursor::new(&text[..end], start, control);
    match cursor.peek() {
        Some(b'"' | b'\'') => match cursor.quoted(true) {
            Ok(Some(offset)) => Ok(offset),
            Err(Stop::Failure(error)) => Err(error),
            _ => unreachable!("宿主已提供超限字符串与源范围"),
        },
        _ => Ok(start + MAX_STRING_BYTES),
    }
}

/// 预扫描字节游标，保留原始位置和同一操作的运行控制计数。
struct Cursor<'a, 'control, 'callback, C> {
    /// 已通过 UTF-8 检查的源文本。
    text: &'a str,
    /// 下一个待检查的字节位置。
    pos: usize,
    /// 累计源扫描字节和运行控制状态。
    control: &'control mut Control<'callback, C>,
    /// 已识别的源结构项，用于计算整篇解析的中间存储预算。
    structure: StructureCount,
}

impl<'a, 'control, 'callback, C> Cursor<'a, 'control, 'callback, C> {
    /// 从给定源位置建立 TOML 记号游标。
    fn new(text: &'a str, pos: usize, control: &'control mut Control<'callback, C>) -> Self {
        Self {
            text,
            pos,
            control,
            structure: StructureCount::default(),
        }
    }

    /// 查看当前字节。
    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.pos).copied()
    }

    /// 判断源游标后是否紧接指定的 ASCII 拼写。
    fn starts(&self, bytes: &[u8]) -> bool {
        self.text.as_bytes()[self.pos..].starts_with(bytes)
    }

    /// 推进指定字节数，在冻结间隔处执行安全点。
    fn bump(&mut self, mut count: usize) -> Scan<(), C> {
        while count != 0 {
            let size = count.min(self.control.remaining_bytes());
            self.control.bytes(size).map_err(Stop::Failure)?;
            self.pos += size;
            count -= size;
        }
        Ok(())
    }

    /// 若下一字节匹配便消耗它。
    fn eat(&mut self, byte: u8) -> Scan<bool, C> {
        if self.peek() != Some(byte) {
            return Ok(false);
        }
        self.bump(1)?;
        Ok(true)
    }

    /// 消耗固定分隔符，缺失时交给宿主。
    fn require(&mut self, byte: u8) -> Scan<(), C> {
        if self.eat(byte)? {
            Ok(())
        } else {
            Err(Stop::Syntax)
        }
    }

    /// 标注首次遇到的预扫描资源超额位置。
    fn limit(&self, limit: Limit, start: usize) -> Stop<C> {
        Stop::Failure(at(limit.error(), self.text.as_bytes(), start).into())
    }

    /// 消耗 TOML 的水平空白。
    fn space(&mut self) -> Scan<(), C> {
        while matches!(self.peek(), Some(b' ' | b'\t')) {
            self.bump(1)?;
        }
        Ok(())
    }

    /// 消耗 LF 或完整 CRLF，返回是否匹配。
    fn newline(&mut self) -> Scan<bool, C> {
        if self.starts(b"\r\n") {
            self.bump(2)?;
            return Ok(true);
        }
        self.eat(b'\n')
    }

    /// 跳过一个行尾注释，保留换行供调用者处理。
    fn comment(&mut self) -> Scan<(), C> {
        if self.eat(b'#')? {
            while let Some(byte) = self.peek() {
                match byte {
                    b'\r' | b'\n' => break,
                    0..=8 | 11..=31 | 127 => return Err(Stop::Syntax),
                    _ => self.bump(1)?,
                }
            }
        }
        Ok(())
    }

    /// 跳过数组允许的水平空白、换行和注释。
    fn array_space(&mut self) -> Scan<(), C> {
        loop {
            self.space()?;
            self.comment()?;
            if !self.newline()? {
                return Ok(());
            }
        }
    }

    /// 一次读取一个表头或键值，并保留当前表的最小实际深度。
    fn document(&mut self) -> Scan<(), C> {
        let mut table_depth = 1;
        loop {
            self.space()?;
            match self.peek() {
                None => return Ok(()),
                Some(b'[') => {
                    self.bump(1)?;
                    let array = self.eat(b'[')?;
                    self.structure.array_tables += usize::from(array);
                    table_depth = self.path(1, 1 + usize::from(array))?;
                    self.require(b']')?;
                    if array {
                        self.require(b']')?;
                    }
                }
                Some(b'\r' | b'\n' | b'#') => {}
                _ => self.pair(table_depth)?,
            }
            self.space()?;
            self.comment()?;
            if self.peek().is_none() {
                return Ok(());
            }
            if !self.newline()? {
                return Err(Stop::Syntax);
            }
        }
    }

    /// 读取裸键或单行引用键组成的路径，并检查路径创建容器的最少层数。
    fn path(&mut self, mut depth: usize, tail: usize) -> Scan<usize, C> {
        loop {
            self.space()?;
            let start = self.pos;
            match self.peek() {
                Some(b'"' | b'\'') => {
                    self.quoted(false)?;
                }
                Some(byte) if bare_key(byte) => {
                    self.bump(1)?;
                    while self.peek().is_some_and(bare_key) {
                        self.bump(1)?;
                    }
                }
                _ => return Err(Stop::Syntax),
            }
            self.structure.keys += 1;
            self.space()?;
            let parent = self.eat(b'.')?;
            depth += if parent { 1 } else { tail };
            if depth > MAX_DEPTH {
                return Err(self.limit(Limit::Depth, start));
            }
            if !parent {
                return Ok(depth);
            }
        }
    }

    /// 识别赋值，并将点分键生成的父表计入该值的最小深度。
    fn pair(&mut self, depth: usize) -> Scan<(), C> {
        let depth = self.path(depth, 0)?;
        self.require(b'=')?;
        self.space()?;
        self.value(depth)
    }

    /// 根据首记号选择值的词法形状。
    fn value(&mut self, depth: usize) -> Scan<(), C> {
        self.structure.values += 1;
        match self.peek() {
            Some(b'"' | b'\'') => self.quoted(true).map(|_| ()),
            Some(b'[' | b'{') => {
                if depth == MAX_DEPTH {
                    return Err(self.limit(Limit::Depth, self.pos));
                }
                if self.eat(b'[')? {
                    self.array(depth + 1)
                } else {
                    self.inline_table(depth + 1)
                }
            }
            Some(b't') if self.starts(b"true") => self.bump(4),
            Some(b'f') if self.starts(b"false") => self.bump(5),
            Some(b'0'..=b'9' | b'+' | b'-' | b'i' | b'n') => self.number_or_date(),
            _ => Err(Stop::Syntax),
        }
    }

    /// 识别数组元素和尾逗号，允许数组自身的换行和注释。
    fn array(&mut self, depth: usize) -> Scan<(), C> {
        loop {
            self.array_space()?;
            if self.eat(b']')? {
                return Ok(());
            }
            self.value(depth)?;
            self.array_space()?;
            if self.eat(b']')? {
                return Ok(());
            }
            self.require(b',')?;
        }
    }

    /// 识别 1.0 内联表的连续键值，容器间隙只接受水平空白。
    fn inline_table(&mut self, depth: usize) -> Scan<(), C> {
        self.require(b'{')?;
        self.space()?;
        if self.eat(b'}')? {
            return Ok(());
        }
        loop {
            self.pair(depth)?;
            self.space()?;
            if self.eat(b'}')? {
                return Ok(());
            }
            self.require(b',')?;
        }
    }

    /// 识别基本、字面和多行字符串，记录首个超限标量的原文位置。
    fn quoted(&mut self, allow_multiline: bool) -> Scan<Option<usize>, C> {
        let quote = self.peek().ok_or(Stop::Syntax)?;
        let multiline = allow_multiline && self.starts(&[quote; 3]);
        self.bump(if multiline { 3 } else { 1 })?;
        if multiline {
            self.newline()?;
        }
        let mut decoded = 0;
        let mut overflow = None;
        loop {
            let start = self.pos;
            if self.peek() == Some(quote) {
                if !multiline {
                    self.bump(1)?;
                    return Ok(overflow);
                }
                let run = (1..=5)
                    .take_while(|&count| self.starts(&[quote; 5][..count]))
                    .count();
                if run >= 3 {
                    if decoded + run - 3 > MAX_STRING_BYTES {
                        overflow.get_or_insert(start + MAX_STRING_BYTES.saturating_sub(decoded));
                    }
                    self.bump(run)?;
                    return Ok(overflow);
                }
                self.bump(1)?;
                decoded += 1;
            } else if quote == b'"' && self.eat(b'\\')? {
                decoded += self.escape(multiline)?;
            } else if multiline && self.newline()? {
                decoded += 1;
            } else {
                let ch = self.text[start..].chars().next().ok_or(Stop::Syntax)?;
                if ch.is_ascii_control() && ch != '\t' {
                    return Err(Stop::Syntax);
                }
                self.bump(ch.len_utf8())?;
                decoded += ch.len_utf8();
            }
            if decoded > MAX_STRING_BYTES {
                overflow.get_or_insert(start);
            }
        }
    }

    /// 识别基本字符串的短转义、Unicode 标量和多行续行。
    fn escape(&mut self, multiline: bool) -> Scan<usize, C> {
        let count = match self.peek() {
            Some(b'b' | b'f' | b'n' | b'r' | b't' | b'"' | b'\\') => {
                self.bump(1)?;
                return Ok(1);
            }
            Some(b'u') => 4,
            Some(b'U') => 8,
            Some(b' ' | b'\t' | b'\r' | b'\n') if multiline => {
                self.space()?;
                if !self.newline()? {
                    return Err(Stop::Syntax);
                }
                loop {
                    self.space()?;
                    if !self.newline()? {
                        return Ok(0);
                    }
                }
            }
            _ => return Err(Stop::Syntax),
        };
        self.bump(1)?;
        let mut code = 0;
        for _ in 0..count {
            let digit = self
                .peek()
                .and_then(|byte| char::from(byte).to_digit(16))
                .ok_or(Stop::Syntax)?;
            code = code * 16 + digit;
            self.bump(1)?;
        }
        char::from_u32(code).map(char::len_utf8).ok_or(Stop::Syntax)
    }

    /// 区分日期时间和数字，数字限额只应用于完整数字记号。
    fn number_or_date(&mut self) -> Scan<(), C> {
        let start = self.pos;
        let token = &self.text.as_bytes()[start..];
        let date = token.get(4) == Some(&b'-') && token[..4].iter().all(u8::is_ascii_digit);
        let time = token.get(2) == Some(&b':') && token[..2].iter().all(u8::is_ascii_digit);
        if date || time {
            return self.datetime(date);
        }
        let signed = self.eat(b'+')? || self.eat(b'-')?;
        if self.starts(b"inf") || self.starts(b"nan") {
            self.bump(3)?;
        } else if !signed && self.starts(b"0x") {
            self.bump(2)?;
            self.digits(16, true)?;
        } else if !signed && self.starts(b"0o") {
            self.bump(2)?;
            self.digits(8, true)?;
        } else if !signed && self.starts(b"0b") {
            self.bump(2)?;
            self.digits(2, true)?;
        } else {
            if !self.eat(b'0')? {
                self.digits(10, true)?;
            }
            if self.eat(b'.')? {
                self.digits(10, true)?;
            }
            if self.eat(b'e')? || self.eat(b'E')? {
                let _ = self.eat(b'+')? || self.eat(b'-')?;
                self.digits(10, true)?;
            }
        }
        if !matches!(
            self.peek(),
            None | Some(b' ' | b'\t' | b'\n' | b'\r' | b'#' | b',' | b']' | b'}')
        ) {
            return Err(Stop::Syntax);
        }
        if self.pos - start > MAX_NUMBER_BYTES {
            return Err(self.limit(Limit::Number, start));
        }
        Ok(())
    }

    /// 消耗给定进制的数字组，分隔符只能位于两个数字之间。
    fn digits(&mut self, radix: u32, underscores: bool) -> Scan<(), C> {
        loop {
            if !self
                .peek()
                .is_some_and(|byte| char::from(byte).is_digit(radix))
            {
                return Err(Stop::Syntax);
            }
            self.bump(1)?;
            while self
                .peek()
                .is_some_and(|byte| char::from(byte).is_digit(radix))
            {
                self.bump(1)?;
            }
            if !underscores || !self.eat(b'_')? {
                return Ok(());
            }
        }
    }

    /// 跳过日期时间的固定数字组，把有效范围验证留给宿主。
    fn fixed_digits(&mut self, count: usize) -> Scan<(), C> {
        for _ in 0..count {
            if !matches!(self.peek(), Some(b'0'..=b'9')) {
                return Err(Stop::Syntax);
            }
            self.bump(1)?;
        }
        Ok(())
    }

    /// 识别日期、时间和带偏移的日期时间，不将其计入数字 token。
    fn datetime(&mut self, date: bool) -> Scan<(), C> {
        if date {
            self.fixed_digits(4)?;
            self.require(b'-')?;
            self.fixed_digits(2)?;
            self.require(b'-')?;
            self.fixed_digits(2)?;
            let space_then_digit = self.peek() == Some(b' ')
                && self
                    .text
                    .as_bytes()
                    .get(self.pos + 1)
                    .is_some_and(u8::is_ascii_digit);
            if !matches!(self.peek(), Some(b'T' | b't')) && !space_then_digit {
                return Ok(());
            }
            self.bump(1)?;
        }
        self.fixed_digits(2)?;
        self.require(b':')?;
        self.fixed_digits(2)?;
        self.require(b':')?;
        self.fixed_digits(2)?;
        if self.eat(b'.')? {
            self.digits(10, false)?;
        }
        if date {
            if self.eat(b'+')? || self.eat(b'-')? {
                self.fixed_digits(2)?;
                self.require(b':')?;
                self.fixed_digits(2)?;
            } else if matches!(self.peek(), Some(b'Z' | b'z')) {
                self.bump(1)?;
            }
        }
        Ok(())
    }
}

/// 匹配 TOML 1.0 裸键许可的 ASCII 字节。
fn bare_key(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'-' | b'_')
}
