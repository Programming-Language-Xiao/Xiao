//! TOML 1.0 句法验证、源位置预算和共享值构建。

use std::cmp::Ordering;
use std::collections::{BinaryHeap, HashMap};
use std::ops::Range;

use toml_edit::{ArrayOfTables, ImDocument, Item, Key, TableLike, Value};

use super::parser::{check_input, ordered_table, validate_utf8};
use super::{
    CheckpointResult, Control, Failure, Footprint, JsonValue, Limit, MAX_DEPTH, MAX_NODES,
    MAX_NUMBER_BYTES, MAX_PAYLOAD_BYTES, MAX_STRING_BYTES, Result, Shape, allocation_error,
    allocation_point, at, copy_text, reserve, text_buffer, toml_scan,
};
use crate::{RuntimeError, RuntimeErrorKind, RuntimeResult};

/// 固定版宿主的解析状态和单个诊断的基础预算。
const HOST_FIXED_BYTES: u64 = 65_536;
/// 原始文档诊断、副本、解码文本与格式化中间文本的字节预算系数。
const HOST_TEXT_FACTOR: u64 = 32;
/// 键路径、映射桶（含索引）和内联表暂存项的容量及扩容重叠。
const HOST_KEY_BYTES: u64 = 8
    * (size_of::<Key>() + size_of::<(Key, Item, [usize; 4])>() + size_of::<(Vec<Key>, Key, Item)>())
        as u64;
/// 普通数组及数组表的元素容量与扩容重叠。
const HOST_ITEM_BYTES: u64 = 8 * size_of::<Item>() as u64;

/// 解析已通过 UTF-8 校验的 TOML 1.0 子集并交付共享表根。
///
/// 整篇宿主解析期间不可中断，调用前后均检查调用方的运行控制。
pub fn parse_toml<C>(
    text: &str,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<JsonValue, C> {
    check_input(text.as_bytes())?;
    let control = Control::begin(&mut checkpoint)?;
    parse_document(text, control)
}

/// 从底层字节边界解析 TOML，按输入上限、运行控制、UTF-8 和 BOM 的顺序检查。
///
/// 整篇宿主解析期间不可中断，调用前后均检查调用方的运行控制。
pub fn parse_toml_bytes<C>(
    input: &[u8],
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<JsonValue, C> {
    check_input(input)?;
    let mut control = Control::begin(&mut checkpoint)?;
    let text = validate_utf8(input, &mut control)?;
    parse_document(text, control)
}

/// 通过预扫描、宿主、树预算与映射检查后，在最终安全点一次交付结果。
fn parse_document<C>(text: &str, mut control: Control<'_, C>) -> Result<JsonValue, C> {
    if text.starts_with('\u{feff}') {
        return Err(syntax(text, 0).into());
    }
    let structure = toml_scan::check(text, &mut control)?;
    let budget =
        ParseBudget::new(text.len(), structure).map_err(|error| at(error, text.as_bytes(), 0))?;

    // 只在宿主调用的两侧检查运行控制。返回的语法错误也经过后置检查。
    control.check()?;
    let document = ImDocument::parse(text);
    control.check()?;
    let document = document
        .map_err(|error| syntax(text, error.span().map_or(text.len(), |span| span.start)))?;

    let root = SourceNode::Table(document.as_table());
    let mut events = SourceEvents {
        heap: BinaryHeap::new(),
        text,
        limit: budget.events,
    };
    events.collect(root, 0, 1, &mut control)?;
    admit(events.heap, text, &mut control)?;
    let value = build(root, 0, text, &mut control)?;
    drop(document);
    control.finish(value)
}

/// 宿主解析前确定的输入派生预算。
struct ParseBudget {
    /// 适配层允许暂存的最大事件数。
    events: usize,
    /// 用于实测核对的宿主峰值预算。
    #[cfg(test)]
    host_bytes: u64,
}

impl ParseBudget {
    /// 以源字节约束宿主结构规模，并为后续源位置事件确定容量。
    fn new(bytes: usize, structure: Option<toml_scan::StructureCount>) -> RuntimeResult<Self> {
        // 每个键段、值起始和数组表头分别占用互不重叠的源字节。
        // 无法完整预扫时，以每字节一个最昂贵的结构项计算上界。
        let text_bytes = HOST_FIXED_BYTES + bytes as u64 * HOST_TEXT_FACTOR;
        let host_envelope = text_bytes + bytes as u64 * HOST_KEY_BYTES.max(HOST_ITEM_BYTES);
        let (host_bytes, events) = match structure {
            Some(count) => {
                let items = count.values + count.array_tables;
                if count.keys + items > bytes {
                    return Err(allocation_error());
                }
                let host_bytes = text_bytes
                    + count.keys as u64 * HOST_KEY_BYTES
                    + items as u64 * HOST_ITEM_BYTES;
                // 键段至多对应一个键事件和一个节点，其余节点对应值、数组表成员或根。
                (host_bytes, 1 + 2 * count.keys + items)
            }
            None => (host_envelope, 1 + 2 * bytes),
        };
        if host_bytes > host_envelope || events > isize::MAX as usize / size_of::<Event<'_>>() {
            return Err(allocation_error());
        }
        Ok(Self {
            events,
            #[cfg(test)]
            host_bytes,
        })
    }
}

/// 构造使用宿主 span 或产品识别位置的 TOML 语法错误。
fn syntax(text: &str, offset: usize) -> RuntimeError {
    toml_error(
        text,
        offset,
        "TOML_SYNTAX",
        "runtime.toml_syntax",
        "TOML 语法错误",
    )
}

/// 构造带源位置的稳定 TOML 类型错误。
fn toml_error(
    text: &str,
    offset: usize,
    code: &'static str,
    message_id: &'static str,
    message: &'static str,
) -> RuntimeError {
    at(
        RuntimeError::new(RuntimeErrorKind::Type, code, message_id, message),
        text.as_bytes(),
        offset,
    )
}

/// 借用宿主的普通表、数组表或行内值。
#[derive(Clone, Copy)]
enum SourceNode<'a> {
    /// 普通表、内联表或数组表中的单个表。
    Table(&'a dyn TableLike),
    /// 按输入顺序排列的表数组。
    Tables(&'a ArrayOfTables),
    /// 标量或普通数组。
    Value(&'a Value),
}

/// 将宿主表项转换为统一访问形状，保留所有源跨度。
fn source_item(item: &Item) -> SourceNode<'_> {
    match item {
        Item::Table(table) => SourceNode::Table(table),
        Item::ArrayOfTables(tables) => SourceNode::Tables(tables),
        Item::Value(Value::InlineTable(table)) => SourceNode::Table(table),
        Item::Value(value) => SourceNode::Value(value),
        Item::None => unreachable!("只遍历宿主解析出的实际表项"),
    }
}

/// 记录源事件及其容器深度，同位时先计入节点，再检查键载荷。
struct Event<'a> {
    /// 源 token 的字节范围。
    span: Range<usize>,
    /// 到该事件的逻辑值树深度。
    depth: usize,
    /// 节点或解码后的表键。
    part: Part<'a>,
}

/// 用于按源位置核对树配额的项。
enum Part<'a> {
    /// 表或数组也各计一个节点。
    Node(SourceNode<'a>),
    /// 每个逻辑表项的键计入载荷。
    Key(&'a str),
}

impl Event<'_> {
    /// 将同位的浅层节点和资源检查置于其后代或键之前。
    fn order(&self) -> (usize, usize, bool) {
        (
            self.span.start,
            self.depth,
            matches!(self.part, Part::Key(_)),
        )
    }
}

impl Ord for Event<'_> {
    fn cmp(&self, other: &Self) -> Ordering {
        other.order().cmp(&self.order())
    }
}

impl PartialOrd for Event<'_> {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl PartialEq for Event<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.order() == other.order()
    }
}

impl Eq for Event<'_> {}

/// 以预解析预算约束源位置事件的暂存容量。
struct SourceEvents<'host, 'source> {
    /// 以源位置为序的键与节点。
    heap: BinaryHeap<Event<'host>>,
    /// 构造源位置诊断使用的原始输入。
    text: &'source str,
    /// 解析前确定的最大暂存事件数。
    limit: usize,
}

impl<'host> SourceEvents<'host, '_> {
    /// 收集宿主树中的源位置，隐式容器使用首次路径的键范围。
    fn collect<C>(
        &mut self,
        node: SourceNode<'host>,
        offset: usize,
        depth: usize,
        control: &mut Control<'_, C>,
    ) -> Result<usize, C> {
        let mut first = offset;
        match node {
            SourceNode::Table(table) => {
                for (name, item) in table.iter() {
                    let (key, _) = table.get_key_value(name).expect("宿主表项有键");
                    let span = key.span().expect("宿主解析保留键的源范围");
                    let start = item.span().map_or(span.start, |range| range.start);
                    let child_start = self.collect(source_item(item), start, depth + 1, control)?;
                    first = first.min(child_start).min(span.start);
                    self.push(
                        Event {
                            span,
                            depth: depth + 1,
                            part: Part::Key(name),
                        },
                        control,
                    )?;
                }
            }
            SourceNode::Tables(tables) => {
                for table in tables.iter() {
                    let start = table.span().expect("数组表头有源范围").start;
                    self.collect(SourceNode::Table(table), start, depth + 1, control)?;
                }
            }
            SourceNode::Value(Value::Array(array)) => {
                for value in array.iter() {
                    let start = value.span().expect("数组元素有源范围").start;
                    let node = match value {
                        Value::InlineTable(table) => SourceNode::Table(table),
                        _ => SourceNode::Value(value),
                    };
                    self.collect(node, start, depth + 1, control)?;
                }
            }
            SourceNode::Value(_) => {}
        }
        let span = match node {
            SourceNode::Value(value) => value.span().expect("宿主值有源范围"),
            _ => first..first,
        };
        self.push(
            Event {
                span,
                depth,
                part: Part::Node(node),
            },
            control,
        )?;
        Ok(first)
    }

    /// 在预算内按需增长暂存堆，分配失败时交付现有的 Runtime 错误。
    fn push<C>(&mut self, event: Event<'host>, control: &mut Control<'_, C>) -> Result<(), C> {
        control.node()?;
        let length = self.heap.len();
        let capacity = self.heap.capacity();
        let offset = event.span.start;
        let located = |error| at(error, self.text.as_bytes(), offset);
        if length >= self.limit {
            return Err(located(allocation_error()).into());
        }
        if length == capacity {
            let next = (capacity * 2).max(4).min(self.limit);
            allocation_point().map_err(located)?;
            self.heap
                .try_reserve_exact(next - length)
                .map_err(|_| located(allocation_error()))?;
        }
        self.heap.push(event);
        Ok(())
    }
}

/// 按源位置复核容器深度、节点、单项及累计载荷，通过后才返回首个映射错误。
fn admit<C>(
    mut events: BinaryHeap<Event<'_>>,
    text: &str,
    control: &mut Control<'_, C>,
) -> Result<(), C> {
    let mut nodes = 0;
    let mut payload = 0;
    let mut rejected = None;
    while let Some(event) = events.pop() {
        control.node()?;
        let offset = event.span.start;
        let bytes = match event.part {
            Part::Node(node) => {
                if event.depth > MAX_DEPTH
                    && matches!(
                        node,
                        SourceNode::Table(_)
                            | SourceNode::Tables(_)
                            | SourceNode::Value(Value::Array(_))
                    )
                {
                    return Err(at(Limit::Depth.error(), text.as_bytes(), offset).into());
                }
                nodes += 1;
                if nodes > MAX_NODES {
                    return Err(at(Limit::Nodes.error(), text.as_bytes(), offset).into());
                }
                match node {
                    SourceNode::Value(Value::String(value)) => {
                        string_bytes(value.value(), &event.span, text, control)?
                    }
                    SourceNode::Value(Value::Integer(value)) => {
                        check_number_bytes(&event.span, text)?;
                        let mut buffer = [0; 20];
                        decimal(*value.value(), &mut buffer).len()
                    }
                    SourceNode::Value(Value::Float(value)) => {
                        check_number_bytes(&event.span, text)?;
                        let token = &text[event.span];
                        if rejected.is_none() {
                            rejected =
                                float_problem(token, *value.value()).map(|kind| (offset, kind));
                        }
                        float_text(token).count()
                    }
                    SourceNode::Value(Value::Datetime(_)) => {
                        rejected.get_or_insert((offset, Mapping::Datetime));
                        0
                    }
                    _ => 0,
                }
            }
            Part::Key(key) => string_bytes(key, &event.span, text, control)?,
        };
        payload += bytes;
        if payload > MAX_PAYLOAD_BYTES {
            return Err(at(Limit::Payload.error(), text.as_bytes(), offset).into());
        }
    }
    if let Some((offset, rejected)) = rejected {
        return Err(rejected.error(text, offset).into());
    }
    Ok(())
}

/// 检查宿主数字的原始跨度，保留进制前缀、符号和下划线的计量。
fn check_number_bytes<C>(span: &Range<usize>, text: &str) -> Result<(), C> {
    if span.len() > MAX_NUMBER_BYTES {
        return Err(at(Limit::Number.error(), text.as_bytes(), span.start).into());
    }
    Ok(())
}

/// 使用原文标出解码后首个超过单项限额的标量。
fn string_bytes<C>(
    decoded: &str,
    span: &Range<usize>,
    text: &str,
    control: &mut Control<'_, C>,
) -> Result<usize, C> {
    if decoded.len() > MAX_STRING_BYTES {
        let offset = toml_scan::string_overflow(text, span.start, span.end, control)?;
        return Err(at(Limit::String.error(), text.as_bytes(), offset).into());
    }
    Ok(decoded.len())
}

/// 保存通过句法检查后仍不能映射为共享值的来源。
#[derive(Clone, Copy)]
enum Mapping {
    /// 合法的 TOML 日期或时间。
    Datetime,
    /// 非有限字面量或非零有效数字舍入为零。
    Number,
    /// 固定宿主接受成负无穷的浮点溢出。
    Overflow,
}

impl Mapping {
    /// 使用原始 token 的起点交付相应类型错误。
    fn error(self, text: &str, offset: usize) -> RuntimeError {
        match self {
            Self::Datetime => toml_error(
                text,
                offset,
                "TOML_UNSUPPORTED_DATETIME",
                "runtime.toml_unsupported_datetime",
                "不支持映射 TOML 日期时间",
            ),
            Self::Number => toml_error(
                text,
                offset,
                "TOML_UNSUPPORTED_NUMBER",
                "runtime.toml_unsupported_number",
                "不支持映射此 TOML 数字",
            ),
            Self::Overflow => syntax(text, offset),
        }
    }
}

/// 将显式非有限字面量、浮点溢出和非零舍入为零区分开。
fn float_problem(token: &str, value: f64) -> Option<Mapping> {
    let unsigned = token.strip_prefix(['+', '-']).unwrap_or(token);
    if matches!(unsigned, "inf" | "nan") {
        Some(Mapping::Number)
    } else if !value.is_finite() {
        Some(Mapping::Overflow)
    } else if value == 0.0 && has_nonzero_mantissa(token) {
        Some(Mapping::Number)
    } else {
        None
    }
}

/// 判断浮点 token 的有效数字是否含有非零数字。
pub(super) fn has_nonzero_mantissa(token: &str) -> bool {
    token
        .bytes()
        .take_while(|byte| !matches!(byte, b'e' | b'E'))
        .any(|byte| matches!(byte, b'1'..=b'9'))
}

/// 仅去掉浮点原文的前置加号和数字分隔符。
fn float_text(token: &str) -> impl Iterator<Item = u8> + '_ {
    token
        .strip_prefix('+')
        .unwrap_or(token)
        .bytes()
        .filter(|&byte| byte != b'_')
}

/// 无分配地格式化已接纳的 i64，十进制零保持唯一拼写。
fn decimal(value: i64, buffer: &mut [u8; 20]) -> &str {
    let mut magnitude = value.unsigned_abs();
    let mut end = buffer.len();
    loop {
        end -= 1;
        buffer[end] = b'0' + (magnitude % 10) as u8;
        magnitude /= 10;
        if magnitude == 0 {
            break;
        }
    }
    if value < 0 {
        end -= 1;
        buffer[end] = b'-';
    }
    std::str::from_utf8(&buffer[end..]).expect("整数格式仅含 ASCII")
}

/// 将配额通过的宿主节点转换为共享值，暂存失败时保留所属节点的源位置。
fn build<C>(
    node: SourceNode<'_>,
    offset: usize,
    text: &str,
    control: &mut Control<'_, C>,
) -> Result<JsonValue, C> {
    control.node()?;
    build_shape(node, text, control)
        .and_then(|(shape, size)| Ok(JsonValue::store(shape, size)?))
        .map_err(|error| match error {
            Failure::Runtime(error) if error.params().get("byte_offset").is_none() => {
                at(error, text.as_bytes(), offset).into()
            }
            error => error,
        })
}

/// 构造已接纳的数值、字符串和容器，累计共享值的展开统计。
fn build_shape<C>(
    node: SourceNode<'_>,
    text: &str,
    control: &mut Control<'_, C>,
) -> Result<(Shape, Footprint), C> {
    match node {
        SourceNode::Table(table) => {
            let mut entries = HashMap::new();
            let mut size = Footprint::container();
            for (name, item) in table.iter() {
                let (key, _) = table.get_key_value(name).expect("宿主表项有键");
                let offset = item
                    .span()
                    .or_else(|| key.span())
                    .expect("表项有源范围")
                    .start;
                let value = build(source_item(item), offset, text, control)?;
                size.include(value.footprint()?, name.len());
                if entries.len() == entries.capacity() {
                    allocation_point()?;
                    entries.try_reserve(1).map_err(|_| allocation_error())?;
                }
                entries.insert(copy_text(name, control)?, value);
            }
            Ok((Shape::Table(ordered_table(entries, control)?), size))
        }
        SourceNode::Tables(tables) => build_array(
            tables
                .iter()
                .map(|table| (SourceNode::Table(table), table.span())),
            text,
            control,
        ),
        SourceNode::Value(Value::Array(array)) => build_array(
            array.iter().map(|value| {
                let node = match value {
                    Value::InlineTable(table) => SourceNode::Table(table),
                    _ => SourceNode::Value(value),
                };
                (node, value.span())
            }),
            text,
            control,
        ),
        SourceNode::Value(Value::Boolean(value)) => {
            Ok((Shape::Bool(*value.value()), Footprint::scalar(0)))
        }
        SourceNode::Value(Value::String(value)) => {
            let value = copy_text(value.value(), control)?;
            let size = Footprint::scalar(value.len());
            Ok((Shape::String(value), size))
        }
        SourceNode::Value(Value::Integer(value)) => {
            let mut buffer = [0; 20];
            let value = copy_text(decimal(*value.value(), &mut buffer), control)?;
            let size = Footprint::scalar(value.len());
            Ok((Shape::Number(value), size))
        }
        SourceNode::Value(Value::Float(value)) => {
            let token = &text[value.span().expect("宿主数字有源范围")];
            let mut value = text_buffer(float_text(token).count())?;
            control.bytes(token.len())?;
            value.extend(float_text(token).map(char::from));
            let size = Footprint::scalar(value.len());
            Ok((Shape::Number(value), size))
        }
        SourceNode::Value(Value::Datetime(_) | Value::InlineTable(_)) => {
            unreachable!("构建前已经校验日期时间并合并表形状")
        }
    }
}

/// 构造普通数组或数组表，按宿主索引顺序发布元素。
fn build_array<'a, C>(
    children: impl Iterator<Item = (SourceNode<'a>, Option<Range<usize>>)>,
    text: &str,
    control: &mut Control<'_, C>,
) -> Result<(Shape, Footprint), C> {
    let mut items = Vec::new();
    let mut size = Footprint::container();
    for (child, span) in children {
        let offset = span.expect("数组成员有源范围").start;
        let value = build(child, offset, text, control)?;
        size.include(value.footprint()?, 0);
        reserve(&mut items, 1)?;
        items.push(value);
    }
    Ok((Shape::Array(items), size))
}

/// 实测固定版宿主中间树和完整 TOML 调用的堆峰值。
#[cfg(test)]
#[path = "toml_memory_tests.rs"]
mod memory_tests;
