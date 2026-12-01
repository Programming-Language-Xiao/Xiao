//! JSON 和 TOML 共用的 Runtime 值与内存文本入口。

/// 从有界的 JSON 文本或字节输入中解析共享值。
mod parser;
/// 从 TOML 文档映射共享值并校验有界预扫描。
mod toml_parser;
/// 对 TOML 记号进行有界预扫并定位超限字符串。
mod toml_scan;
/// 按键序输出 TOML 并拒绝跨格式不可表示的值。
mod toml_writer;
/// 把共享值写成有字节限额且顺序确定的紧凑 JSON。
mod writer;

use std::any::Any;

use crate::memory::{
    ObjectLayout, ObjectPayload, RuntimeTypeTag, StrongHandle, try_allocate_payload,
};
use crate::{ALLOCATION_CODE, DiagnosticParam, RuntimeError, RuntimeErrorKind, RuntimeResult};

/// 按 JSON 语法和输入限额接纳文本根值或单个数字 token，保留数字的原始拼写。
pub use parser::{new_number, parse, parse_bytes};
/// 从 UTF-8 文本或字节解析 TOML 1.0 子集，交付共享表根。
pub use toml_parser::{parse_toml, parse_toml_bytes};
/// 仅将 TOML 可表示的表根值写成有字节限额的确定性 TOML。
pub use toml_writer::stringify_toml;
/// 将共享值写成有字节限额的紧凑 JSON，表键按解码后的 UTF-8 字节升序输出。
pub use writer::stringify;

/// 解析输入的 UTF-8 字节限额。
pub const MAX_INPUT_BYTES: usize = 1_048_576;
/// 展开路径上的容器层数限额。
pub const MAX_DEPTH: usize = 64;
/// 展开后的值节点限额。
pub const MAX_NODES: usize = 65_536;
/// 解码后的单字符串或单键字节限额。
pub const MAX_STRING_BYTES: usize = 262_144;
/// 单数字 token 字节限额。
pub const MAX_NUMBER_BYTES: usize = 256;
/// 展开后的字符串、键和数字字节总量限额。
pub const MAX_PAYLOAD_BYTES: usize = 1_048_576;
/// 序列化后的 UTF-8 字节限额。
pub const MAX_OUTPUT_BYTES: usize = 4_194_304;

/// 两次成功安全点之间累计处理的字节上限。
const CHECKPOINT_BYTES: usize = 4_096;
/// 两次成功安全点之间累计处理的节点上限。
const CHECKPOINT_NODES: usize = 1_024;

/// 值错误和调用方提供的运行控制错误沿各自通道返回。
#[derive(Debug)]
pub enum Failure<C> {
    /// 可恢复的 Runtime 类型或资源错误。
    Runtime(RuntimeError),
    /// 调用方原有的运行中断。
    Interrupted(C),
}

impl<C> From<RuntimeError> for Failure<C> {
    /// 把 Runtime 错误装入值操作结果的 Runtime 错误通道。
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

/// 数据操作的结果，保留 VM 或原生入口的运行中断类型。
pub type Result<T, C> = std::result::Result<T, Failure<C>>;
/// 运行控制回调的结果，错误类型由调用方提供。
type CheckpointResult<C> = std::result::Result<(), C>;

/// 持有运行控制回调并累计安全点之间处理的字节和节点。
struct Control<'a, C> {
    /// 由调用方提供、可在安全点中断操作的回调。
    checkpoint: &'a mut dyn FnMut() -> CheckpointResult<C>,
    /// 自上次成功安全点以来已记账的字节数。
    bytes: usize,
    /// 自上次成功安全点以来已记账的节点数。
    nodes: usize,
}

impl<'a, C> Control<'a, C> {
    /// 初始化计数并执行入口安全点，通过后才开始操作。
    fn begin(checkpoint: &'a mut dyn FnMut() -> CheckpointResult<C>) -> Result<Self, C> {
        let mut control = Self {
            checkpoint,
            bytes: 0,
            nodes: 0,
        };
        control.check()?;
        Ok(control)
    }

    /// 执行运行控制回调，通过后清零字节和节点计数。
    fn check(&mut self) -> Result<(), C> {
        (self.checkpoint)().map_err(Failure::Interrupted)?;
        self.bytes = 0;
        self.nodes = 0;
        Ok(())
    }

    /// 返回到下一次字节安全点前可处理的字节数。
    fn remaining_bytes(&self) -> usize {
        CHECKPOINT_BYTES - self.bytes
    }

    /// 累计处理字节，在本批次跨过或恰好达到累计上限时执行安全点。
    fn bytes(&mut self, count: usize) -> Result<(), C> {
        debug_assert!(count <= CHECKPOINT_BYTES);
        if count > self.remaining_bytes() {
            self.check()?;
        }
        self.bytes += count;
        if self.bytes == CHECKPOINT_BYTES {
            self.check()?;
        }
        Ok(())
    }

    /// 累计一个已访问的节点，在达到节点间隔时执行安全点。
    fn node(&mut self) -> Result<(), C> {
        self.nodes += 1;
        if self.nodes == CHECKPOINT_NODES {
            self.check()?;
        }
        Ok(())
    }

    /// 通过最终安全点后交付暂存的结果。
    fn finish<T>(&mut self, result: T) -> Result<T, C> {
        self.check()?;
        Ok(result)
    }
}

/// 标识共享值操作中各项资源限额对应的错误类别。
#[derive(Clone, Copy)]
enum Limit {
    /// 源文本或字节输入超过总字节限额。
    Input,
    /// 展开路径上的容器层数超过深度限额。
    Depth,
    /// 展开后的值节点数超过限额。
    Nodes,
    /// 解码后的单字符串或表键超过字节限额。
    String,
    /// 单个数字 token 的原始拼写超过字节限额。
    Number,
    /// 展开后的字符串、键和数字超过总载荷限额。
    Payload,
    /// 编码结果超过输出字节限额。
    Output,
}

impl Limit {
    /// 为该限额构造带固定错误码和消息标识的 Runtime 资源错误。
    fn error(self) -> RuntimeError {
        let (code, message_id, message) = match self {
            Self::Input => (
                "DATA_INPUT_LIMIT_EXCEEDED",
                "runtime.data_input_limit",
                "输入超过字节限额",
            ),
            Self::Depth => (
                "DATA_DEPTH_LIMIT_EXCEEDED",
                "runtime.data_depth_limit",
                "容器超过深度限额",
            ),
            Self::Nodes => (
                "DATA_NODE_LIMIT_EXCEEDED",
                "runtime.data_node_limit",
                "展开后的值超过节点限额",
            ),
            Self::String => (
                "DATA_STRING_LIMIT_EXCEEDED",
                "runtime.data_string_limit",
                "单字符串或键超过字节限额",
            ),
            Self::Number => (
                "DATA_NUMBER_LIMIT_EXCEEDED",
                "runtime.data_number_limit",
                "数字 token 超过字节限额",
            ),
            Self::Payload => (
                "DATA_PAYLOAD_LIMIT_EXCEEDED",
                "runtime.data_payload_limit",
                "展开后的值超过载荷限额",
            ),
            Self::Output => (
                "DATA_OUTPUT_LIMIT_EXCEEDED",
                "runtime.data_output_limit",
                "输出超过字节限额",
            ),
        };
        RuntimeError::new(RuntimeErrorKind::Resource, code, message_id, message)
    }
}

/// 为错误补上零基字节偏移，以及从一开始计数的行号和字节列号。
fn at(error: RuntimeError, text: &[u8], offset: usize) -> RuntimeError {
    let mut line = 1;
    let mut line_start = 0;
    for (index, &byte) in text[..offset].iter().enumerate() {
        if byte == b'\n' {
            line += 1;
            line_start = index + 1;
        }
    }
    error
        .with_param("byte_offset", DiagnosticParam::Integer(offset as i128))
        .with_param("line", DiagnosticParam::Integer(line))
        .with_param(
            "column",
            DiagnosticParam::Integer((offset - line_start + 1) as i128),
        )
}

/// 构造共享值节点或暂存缓冲区分配失败时使用的 Runtime 资源错误。
fn allocation_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        ALLOCATION_CODE,
        "runtime.allocation",
        "无法分配数据值或暂存缓冲区",
    )
}

/// 标记一次可能分配内存的位置，并在测试中应用分配失败注入。
fn allocation_point() -> RuntimeResult<()> {
    #[cfg(test)]
    tests::check_allocation()?;
    Ok(())
}

/// 在向量剩余容量不足时尝试预留所需空间，将分配失败转成 Runtime 错误。
fn reserve<T>(values: &mut Vec<T>, additional: usize) -> RuntimeResult<()> {
    if additional > values.capacity() - values.len() {
        allocation_point()?;
        values
            .try_reserve(additional)
            .map_err(|_| allocation_error())?;
    }
    Ok(())
}

/// 返回按所需字节数尝试预分配容量的空字符串。
fn text_buffer(bytes: usize) -> RuntimeResult<String> {
    let mut text = String::new();
    if bytes != 0 {
        allocation_point()?;
        text.try_reserve_exact(bytes)
            .map_err(|_| allocation_error())?;
    }
    Ok(text)
}

/// 沿 UTF-8 字符边界分块复制文本，并按复制字节执行运行控制检查。
fn copy_text<C>(mut text: &str, control: &mut Control<'_, C>) -> Result<String, C> {
    let mut result = text_buffer(text.len())?;
    while !text.is_empty() {
        let mut end = text.len().min(control.remaining_bytes());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        if end == 0 {
            control.check()?;
        } else {
            result.push_str(&text[..end]);
            control.bytes(end)?;
            text = &text[end..];
        }
    }
    Ok(result)
}

/// 缓存一个值按树展开后的容器深度、节点数和载荷字节数。
#[derive(Clone, Copy)]
struct Footprint {
    /// 从当前值出发的最长路径上的容器层数。
    depth: usize,
    /// 含当前值的展开节点数，共享子值按每次出现计数。
    nodes: usize,
    /// 展开后字符串和键的解码字节数与数字原文的字节数之和。
    payload: usize,
}

impl Footprint {
    /// 按指定文本载荷创建深度为零、节点数为一的标量统计。
    fn scalar(payload: usize) -> Self {
        Self {
            depth: 0,
            nodes: 1,
            payload,
        }
    }

    /// 创建只计入一层容器和一个根节点的空容器统计。
    fn container() -> Self {
        Self {
            depth: 1,
            ..Self::scalar(0)
        }
    }

    /// 合并一个子值的展开统计，并把关联表键的字节数计入载荷。
    fn include(&mut self, child: Self, key_bytes: usize) {
        self.depth = self.depth.max(child.depth + 1);
        self.nodes += child.nodes;
        self.payload += key_bytes + child.payload;
    }

    /// 依次检查展开深度、节点数和载荷是否在限额内。
    fn check(self) -> RuntimeResult<Self> {
        if self.depth > MAX_DEPTH {
            return Err(Limit::Depth.error());
        }
        if self.nodes > MAX_NODES {
            return Err(Limit::Nodes.error());
        }
        if self.payload > MAX_PAYLOAD_BYTES {
            return Err(Limit::Payload.error());
        }
        Ok(self)
    }
}

/// 由解码后的表键和一个子值拥有引用组成的表项。
type Entry = (String, JsonValue);

/// 保存按键排序的表项和用于内存记账的键容量。
struct Table {
    /// 按解码后键的 UTF-8 字节升序排列的表项。
    entries: Vec<Entry>,
    /// 当前表中各键字符串的缓冲区容量之和。
    key_capacity: usize,
}

/// 保存共享值的实际形状及其标量数据或容器内容。
enum Shape {
    /// JSON 空值。
    Null,
    /// 一个布尔值。
    Bool(bool),
    /// 按接纳时的原始拼写保存的 JSON 数字。
    Number(String),
    /// 解码后的 UTF-8 字符串。
    String(String),
    /// 按索引排列的子值拥有引用。
    Array(Vec<JsonValue>),
    /// 按解码后键的 UTF-8 字节升序组织的表。
    Table(Table),
}

impl Shape {
    /// 返回公开形状查询和类型错误使用的名称。
    fn kind(&self) -> &'static str {
        match self {
            Self::Null => "null",
            Self::Bool(_) => "bool",
            Self::Number(_) => "number",
            Self::String(_) => "string",
            Self::Array(_) => "array",
            Self::Table(_) => "table",
        }
    }
}

/// 共享值在 Runtime 内存中的对象载荷，包含形状和展开统计。
struct Node {
    /// 当前节点保存的标量数据或容器内容。
    shape: Shape,
    /// 节点创建时计算的展开限额统计。
    footprint: Footprint,
}

impl ObjectPayload for Node {
    /// 返回共享值节点对应的 Runtime 类型标签。
    fn type_tag(&self) -> RuntimeTypeTag {
        RuntimeTypeTag::JsonValue
    }

    /// 返回分配共享值节点所用的对象布局。
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(RuntimeTypeTag::JsonValue)
    }

    /// 计算当前节点直接持有的文本、键和容器缓冲区的容量字节数。
    fn owned_bytes(&self) -> usize {
        match &self.shape {
            Shape::Number(text) | Shape::String(text) => text.capacity(),
            Shape::Array(items) => items.capacity() * size_of::<JsonValue>(),
            Shape::Table(table) => {
                table.entries.capacity() * size_of::<Entry>() + table.key_capacity
            }
            Shape::Null | Shape::Bool(_) => 0,
        }
    }

    /// 运行释放钩子并返回成功，节点字段由 Rust 析构释放。
    fn on_drop(&mut self) -> RuntimeResult<()> {
        Ok(())
    }

    /// 提供共享载荷引用，供 Runtime 向下转型读取节点。
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// 提供可变载荷引用，供 Runtime 向下转型访问节点。
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// Runtime 单线程拥有句柄。克隆及子值读取延长对应节点的生命周期。
///
/// 显式内容比较使用 [`Self::equal`]，显式文本编码使用 [`stringify`]。
///
/// ```compile_fail,E0277
/// use xiao_runtime::json_value::JsonValue;
/// fn send<T: Send>() {}
/// send::<JsonValue>();
/// ```
///
/// ```compile_fail,E0277
/// use xiao_runtime::json_value::JsonValue;
/// fn sync<T: Sync>() {}
/// sync::<JsonValue>();
/// ```
///
/// ```compile_fail,E0277
/// use std::hash::Hash;
/// use xiao_runtime::json_value::JsonValue;
/// fn hash<T: Hash>() {}
/// hash::<JsonValue>();
/// ```
///
/// ```compile_fail,E0277
/// use std::fmt::Display;
/// use xiao_runtime::json_value::JsonValue;
/// fn display<T: Display>() {}
/// display::<JsonValue>();
/// ```
///
/// ```compile_fail,E0277
/// use xiao_runtime::json_value::JsonValue;
/// fn equal<T: PartialEq>() {}
/// equal::<JsonValue>();
/// ```
#[derive(Clone, Debug)]
pub struct JsonValue(StrongHandle);

impl JsonValue {
    /// 恢复同 Runtime 的已校验强句柄。
    pub(crate) fn from_strong_handle(handle: StrongHandle) -> Self {
        debug_assert_eq!(handle.type_tag(), RuntimeTypeTag::JsonValue);
        Self(handle)
    }

    /// 将拥有节点转入 C ABI 槽。
    pub(crate) fn into_strong_handle(self) -> StrongHandle {
        self.0
    }

    /// 内部值容器按句柄身份比较，公开内容比较由 equal 提供。
    pub(crate) fn same_object(&self, other: &Self) -> bool {
        self.0.same_object(&other.0)
    }

    /// 为给定形状和展开统计分配 Runtime 节点，返回其拥有句柄。
    fn store(shape: Shape, footprint: Footprint) -> RuntimeResult<Self> {
        allocation_point()?;
        try_allocate_payload(Node { shape, footprint }).map(Self)
    }

    /// 按共享值类型标签借用节点，并把借用交给读取回调。
    fn with_node<T>(&self, read: impl FnOnce(&Node) -> T) -> RuntimeResult<T> {
        self.0.with_payload(RuntimeTypeTag::JsonValue, read)
    }

    /// 从 Runtime 节点读取缓存的展开统计。
    fn footprint(&self) -> RuntimeResult<Footprint> {
        self.with_node(|node| node.footprint)
    }

    /// 创建空值。
    pub fn new_null<C>(checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<Self, C> {
        Self::empty(Shape::Null, Footprint::scalar(0), checkpoint)
    }

    /// 创建布尔值。
    pub fn new_bool<C>(
        value: bool,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        Self::empty(Shape::Bool(value), Footprint::scalar(0), checkpoint)
    }

    /// 保存独立的 Unicode 标量序列。
    pub fn new_string<C>(
        value: &str,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        check_key(value)?;
        let mut control = Control::begin(&mut checkpoint)?;
        let shape = Shape::String(copy_text(value, &mut control)?);
        let stored = Self::store(shape, Footprint::scalar(value.len()))?;
        control.finish(stored)
    }

    /// 创建空数组。
    pub fn new_array<C>(checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<Self, C> {
        Self::empty(Shape::Array(Vec::new()), Footprint::container(), checkpoint)
    }

    /// 创建空表。
    pub fn new_table<C>(checkpoint: impl FnMut() -> CheckpointResult<C>) -> Result<Self, C> {
        Self::empty(
            Shape::Table(Table {
                entries: Vec::new(),
                key_capacity: 0,
            }),
            Footprint::container(),
            checkpoint,
        )
    }

    /// 在入口和最终安全点之间创建没有文本载荷的标量或空容器。
    fn empty<C>(
        shape: Shape,
        footprint: Footprint,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        let mut control = Control::begin(&mut checkpoint)?;
        control.finish(Self::store(shape, footprint)?)
    }

    /// 读取形状名。
    pub fn kind<C>(
        &self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<&'static str, C> {
        let kind = self.with_node(|node| node.shape.kind())?;
        Control::begin(&mut checkpoint)?;
        Ok(kind)
    }

    /// 读取布尔值，要求 bool 形状。
    pub fn as_bool<C>(
        &self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<bool, C> {
        self.with_node(|node| {
            let Shape::Bool(value) = node.shape else {
                return Err(mismatch("bool", &node.shape).into());
            };
            Control::begin(&mut checkpoint)?;
            Ok(value)
        })?
    }

    /// 读取数字的原始 ASCII token，交付拥有的文本。
    pub fn number_text<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<String, C> {
        self.read_text("number", checkpoint)
    }

    /// 读取字符串的 Unicode 标量序列，交付拥有的文本。
    pub fn as_string<C>(
        &self,
        checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<String, C> {
        self.read_text("string", checkpoint)
    }

    /// 核对数字或字符串形状，分块复制文本并在最终安全点后交付。
    fn read_text<C>(
        &self,
        kind: &'static str,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<String, C> {
        self.with_node(|node| {
            let text = match (&node.shape, kind) {
                (Shape::Number(text), "number") | (Shape::String(text), "string") => text,
                (shape, _) => return Err(mismatch(kind, shape).into()),
            };
            let mut control = Control::begin(&mut checkpoint)?;
            let text = copy_text(text, &mut control)?;
            control.finish(text)
        })?
    }

    /// 核对数组形状，并将元素切片交给读取回调。
    fn with_array<T, C>(&self, read: impl FnOnce(&[JsonValue]) -> Result<T, C>) -> Result<T, C> {
        self.with_node(|node| match &node.shape {
            Shape::Array(items) => read(items),
            shape => Err(mismatch("array", shape).into()),
        })?
    }

    /// 读取数组元素数。
    pub fn array_len<C>(
        &self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<i64, C> {
        self.with_array(|items| {
            Control::begin(&mut checkpoint)?;
            Ok(items.len() as i64)
        })
    }

    /// 读取零基位置上的元素，交付一次拥有引用。
    pub fn array_get<C>(
        &self,
        index: i64,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_array(|items| {
            let index = check_index("array", index, items.len())?;
            Control::begin(&mut checkpoint)?;
            Ok(items[index].clone())
        })
    }

    /// 替换已有位置并交付新根。
    pub fn array_set<C>(
        &self,
        index: i64,
        value: &Self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_array(|items| {
            let index = check_index("array", index, items.len())?;
            let mut control = Control::begin(&mut checkpoint)?;
            edit_array(items, index, index + 1, Some(value), &mut control)
        })
    }

    /// 在末尾追加一个元素并交付新根。
    pub fn array_push<C>(
        &self,
        value: &Self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_array(|items| {
            let mut control = Control::begin(&mut checkpoint)?;
            edit_array(items, items.len(), items.len(), Some(value), &mut control)
        })
    }

    /// 删除已有位置并交付新根，后续索引左移。
    pub fn array_remove<C>(
        &self,
        index: i64,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_array(|items| {
            let index = check_index("array", index, items.len())?;
            let mut control = Control::begin(&mut checkpoint)?;
            edit_array(items, index, index + 1, None, &mut control)
        })
    }

    /// 核对表形状，并将有序表项切片交给读取回调。
    fn with_table<T, C>(&self, read: impl FnOnce(&[Entry]) -> Result<T, C>) -> Result<T, C> {
        self.with_node(|node| match &node.shape {
            Shape::Table(table) => read(&table.entries),
            shape => Err(mismatch("table", shape).into()),
        })?
    }

    /// 读取表的键数。
    pub fn table_len<C>(
        &self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<i64, C> {
        self.with_table(|entries| {
            Control::begin(&mut checkpoint)?;
            Ok(entries.len() as i64)
        })
    }

    /// 检查键是否存在，空值也计为存在。
    pub fn table_has<C>(
        &self,
        key: &str,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<bool, C> {
        self.with_table(|entries| {
            check_key(key)?;
            let mut control = Control::begin(&mut checkpoint)?;
            Ok(find_key(entries, key, &mut control)?.is_ok())
        })
    }

    /// 读取已有键对应的值，交付一次拥有引用。
    pub fn table_get<C>(
        &self,
        key: &str,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_table(|entries| {
            check_key(key)?;
            let mut control = Control::begin(&mut checkpoint)?;
            let index = find_key(entries, key, &mut control)?
                .map_err(|_| RuntimeError::key_not_found("table", key))?;
            Ok(entries[index].1.clone())
        })
    }

    /// 按解码键的 UTF-8 字节序读取零基位置上的键名。
    pub fn table_key_at<C>(
        &self,
        index: i64,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<String, C> {
        self.with_table(|entries| {
            let index = check_index("table", index, entries.len())?;
            let mut control = Control::begin(&mut checkpoint)?;
            let key = copy_text(&entries[index].0, &mut control)?;
            control.finish(key)
        })
    }

    /// 插入或替换键并交付新根。
    pub fn table_set<C>(
        &self,
        key: &str,
        value: &Self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_table(|entries| {
            check_key(key)?;
            let mut control = Control::begin(&mut checkpoint)?;
            let (start, end) = match find_key(entries, key, &mut control)? {
                Ok(index) => (index, index + 1),
                Err(index) => (index, index),
            };
            edit_table(entries, start, end, Some((key, value)), &mut control)
        })
    }

    /// 删除已有键并交付新根。
    pub fn table_remove<C>(
        &self,
        key: &str,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<Self, C> {
        self.with_table(|entries| {
            check_key(key)?;
            let mut control = Control::begin(&mut checkpoint)?;
            let index = find_key(entries, key, &mut control)?
                .map_err(|_| RuntimeError::key_not_found("table", key))?;
            edit_table(entries, index, index + 1, None, &mut control)
        })
    }

    /// 显式比较形状和内容。
    pub fn equal<C>(
        &self,
        other: &Self,
        mut checkpoint: impl FnMut() -> CheckpointResult<C>,
    ) -> Result<bool, C> {
        let mut control = Control::begin(&mut checkpoint)?;
        let equal = equal_nodes(self, other, &mut control)?;
        control.finish(equal)
    }
}

/// 根据所需形状和实际形状构造 Runtime 类型不匹配错误。
fn mismatch(expected: &'static str, actual: &Shape) -> RuntimeError {
    RuntimeError::type_mismatch(expected, actual.kind())
}

/// 检查表键的 UTF-8 字节数是否满足单字符串限额。
fn check_key(text: &str) -> RuntimeResult<()> {
    if text.len() > MAX_STRING_BYTES {
        Err(Limit::String.error())
    } else {
        Ok(())
    }
}

/// 校验有符号零基索引是否落在容器范围内，并转换为切片索引。
fn check_index(container: &'static str, index: i64, len: usize) -> RuntimeResult<usize> {
    usize::try_from(index)
        .ok()
        .filter(|&index| index < len)
        .ok_or_else(|| RuntimeError::index_out_of_bounds(container, len, i128::from(index)))
}

/// 在有序表项中二分查找键，返回匹配索引或有序插入位置。
fn find_key<C>(
    entries: &[Entry],
    key: &str,
    control: &mut Control<'_, C>,
) -> Result<std::result::Result<usize, usize>, C> {
    use std::cmp::Ordering;
    let mut start = 0;
    let mut end = entries.len();
    while start < end {
        let mid = start + (end - start) / 2;
        match compare_text(&entries[mid].0, key, control)? {
            Ordering::Less => start = mid + 1,
            Ordering::Equal => return Ok(Ok(mid)),
            Ordering::Greater => end = mid,
        }
    }
    Ok(Err(start))
}

/// 分块比较 UTF-8 字节的字典序，并按已比较的块执行安全点检查。
fn compare_text<C>(
    left: &str,
    right: &str,
    control: &mut Control<'_, C>,
) -> Result<std::cmp::Ordering, C> {
    use std::cmp::Ordering;
    let common = left.len().min(right.len());
    let mut start = 0;
    while start < common {
        let end = (start + control.remaining_bytes()).min(common);
        let order = left.as_bytes()[start..end].cmp(&right.as_bytes()[start..end]);
        control.bytes(end - start)?;
        if order != Ordering::Equal {
            return Ok(order);
        }
        start = end;
    }
    Ok(left.len().cmp(&right.len()))
}

/// 按更新后的子值和键重新计算容器展开统计，并校验限额。
fn edited_footprint<'a, C>(
    children: impl Iterator<Item = (usize, &'a JsonValue)>,
    control: &mut Control<'_, C>,
) -> Result<Footprint, C> {
    let mut footprint = Footprint::container();
    for (key_bytes, child) in children {
        control.node()?;
        footprint.include(child.footprint()?, key_bytes);
    }
    // 已接纳的子值与传入键各自满足单项限额。这里核对展开后的新根。
    Ok(footprint.check()?)
}

/// 校验并暂存替换指定区间后的数组，在最终安全点后交付新根。
fn edit_array<C>(
    items: &[JsonValue],
    start: usize,
    end: usize,
    replacement: Option<&JsonValue>,
    control: &mut Control<'_, C>,
) -> Result<JsonValue, C> {
    let children = items[..start]
        .iter()
        .chain(replacement)
        .chain(&items[end..]);
    let footprint = edited_footprint(children.clone().map(|child| (0, child)), control)?;
    let mut staged = Vec::new();
    reserve(
        &mut staged,
        items.len() - (end - start) + usize::from(replacement.is_some()),
    )?;
    for child in children {
        control.node()?;
        staged.push(child.clone());
    }
    let value = JsonValue::store(Shape::Array(staged), footprint)?;
    control.finish(value)
}

/// 校验替换指定区间后的表，复制键并在最终安全点后交付新根。
fn edit_table<C>(
    entries: &[Entry],
    start: usize,
    end: usize,
    replacement: Option<(&str, &JsonValue)>,
    control: &mut Control<'_, C>,
) -> Result<JsonValue, C> {
    /// 把拥有的表项借用为键文本和子值引用。
    fn pair((key, value): &Entry) -> (&str, &JsonValue) {
        (key, value)
    }
    let children = entries[..start]
        .iter()
        .map(pair)
        .chain(replacement)
        .chain(entries[end..].iter().map(pair));
    let footprint = edited_footprint(
        children.clone().map(|(key, child)| (key.len(), child)),
        control,
    )?;
    let mut staged = Vec::new();
    reserve(
        &mut staged,
        entries.len() - (end - start) + usize::from(replacement.is_some()),
    )?;
    let mut key_capacity = 0;
    for (key, child) in children {
        control.node()?;
        let key = copy_text(key, control)?;
        key_capacity += key.capacity();
        staged.push((key, child.clone()));
    }
    let value = JsonValue::store(
        Shape::Table(Table {
            entries: staged,
            key_capacity,
        }),
        footprint,
    )?;
    control.finish(value)
}

/// 累计一次节点访问，对同一对象直接判等，其余节点按内容比较。
fn equal_nodes<C>(
    left: &JsonValue,
    right: &JsonValue,
    control: &mut Control<'_, C>,
) -> Result<bool, C> {
    control.node()?;
    if left.0.same_object(&right.0) {
        return Ok(true);
    }
    left.with_node(|left| {
        right.with_node(|right| equal_shapes(&left.shape, &right.shape, control))
    })??
}

/// 按值形状比较内容，比较数字原文并递归比较有序的子值。
fn equal_shapes<C>(left: &Shape, right: &Shape, control: &mut Control<'_, C>) -> Result<bool, C> {
    match (left, right) {
        (Shape::Null, Shape::Null) => Ok(true),
        (Shape::Bool(left), Shape::Bool(right)) => Ok(left == right),
        (Shape::String(left), Shape::String(right))
        | (Shape::Number(left), Shape::Number(right)) => {
            Ok(left.len() == right.len() && compare_text(left, right, control)?.is_eq())
        }
        (Shape::Array(left), Shape::Array(right)) if left.len() == right.len() => {
            for (left, right) in left.iter().zip(right) {
                if !equal_nodes(left, right, control)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        (Shape::Table(left), Shape::Table(right)) if left.entries.len() == right.entries.len() => {
            for ((left_key, left), (right_key, right)) in left.entries.iter().zip(&right.entries) {
                if left_key.len() != right_key.len()
                    || !compare_text(left_key, right_key, control)?.is_eq()
                    || !equal_nodes(left, right, control)?
                {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        _ => Ok(false),
    }
}

/// 验证共享值的语法、冻结限额、所有权和失败原子性。
#[cfg(test)]
mod tests;
