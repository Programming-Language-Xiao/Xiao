//! USTAR 与经典 ZIP 的共享 Runtime 入口。

use std::time::Instant;

use xiao_intrinsics::{Capability, DataOperation};

use crate::{
    ArrayHandle, DictHandle, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue,
    StringHandle,
};
use budget::{Buffer, Call, Limits, MAX_ENTRIES, Memory, Reservation, bound};
use io::{Input, Output};
use path::{Name, NameBytes};

/// 期限、工作量和双层私有容量。
mod budget;
/// ZIP 的分块复制、校验和、编码与解码。
mod codec;
/// 按宿主原语打开文件并原子发布。
mod host;
#[cfg(test)]
pub(crate) use host::fail_next_stage_removal;
/// 可寻址输入和暂存输出。
mod io;
/// 归档内名称安全及冲突。
mod path;
/// 固定 Unicode 16.0.0 标量数据和规范化。
mod unicode;
/// USTAR 的原始记录和结束边界。
mod ustar;
/// 经典 ZIP 的记录与大小交叉验证。
mod zip;

#[cfg(test)]
/// Runtime 容器、额度与原子写入回归。
mod tests;

use crate::operation_control::ExecutionFailure as Failure;
/// 保留 Runtime 错误、根中断和致命宿主故障。
type Result<T, C> = std::result::Result<T, Failure<C>>;

// 栈 scratch、宿主路径转换、少量句柄/诊断分配和 ABI 拥有盒子的保守预留。
/// 为栈 scratch、宿主路径转换及 ABI 壳保留固定预算。
const FIXED_PRIVATE: usize = 256 * 1_024;

#[derive(Clone, Copy, PartialEq, Eq)]
/// 调用方显式指定的两种容器格式。
enum Format {
    Ustar,
    Zip,
}

impl Format {
    /// 按精确格式名选择解析器。
    fn parse(text: &str) -> RuntimeResult<Self> {
        match text {
            "ustar" => Ok(Self::Ustar),
            "zip" => Ok(Self::Zip),
            _ => Err(Error::InvalidArgument.into()),
        }
    }

    /// 检查格式支持的写入方法。
    fn method(self, method: &str) -> RuntimeResult<Method> {
        match (self, method) {
            (_, "store") => Ok(Method::Store),
            (Self::Zip, "deflate") => Ok(Method::Deflate),
            _ => Err(Error::InvalidArgument.into()),
        }
    }

    /// 完整核对结构与名称冲突，保持容器枚举顺序。
    fn scan<'m, C>(
        self,
        input: &mut Input<'_>,
        call: &mut Call<'_, 'm, C>,
    ) -> Result<Buffer<'m, Entry<'m>>, C> {
        let entries = match self {
            Self::Ustar => ustar::scan(input, call)?,
            Self::Zip => zip::scan(input, call)?,
        };
        path::check_conflicts(&entries, |entry| &entry.name, call)?;
        for entry in entries.iter() {
            let Payload {
                plain,
                packed,
                method,
                ..
            } = entry.payload;
            call.declared(plain)?;
            codec::validate_ratio(method, plain, packed)?;
            call.node()?;
        }
        Ok(entries)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
/// 经典 ZIP 的压缩方式，USTAR 使用 Store 搬运负载。
enum Method {
    Store,
    Deflate,
}

#[derive(Clone, Copy)]
/// 已验证成员的可寻址负载范围和校验条件。
struct Payload {
    /// 首个压缩或原文负载字节的偏移。
    pub offset: usize,
    /// 普通文件声明的展开长度。
    pub plain: usize,
    /// 归档中属于此成员的有效压缩数据长度。
    pub packed: usize,
    /// ZIP 正文 CRC32，USTAR 的头校验已在结构扫描中完成。
    pub crc: Option<u32>,
    /// 提取时的负载解码方式。
    pub method: Method,
}

/// 枚举顺序保留的规范名称和已验证负载位置。
struct Entry<'m> {
    name: Name<'m>,
    payload: Payload,
}

#[derive(Clone, Copy)]
/// 待冻结的归档错误身份及其资源附加信息。
enum Error {
    InvalidArgument,
    InvalidPath,
    NameConflict,
    NotFound,
    Unsupported,
    InvalidData,
    Truncated,
    Trailing,
    Checksum,
    Limit(&'static str),
    Timeout,
}

impl From<Error> for RuntimeError {
    /// 将归档拒绝原因映射给现有结构化错误通道。
    fn from(error: Error) -> Self {
        let (code, message_id, message) = match error {
            Error::InvalidArgument => (
                "ARCHIVE_INVALID_ARGUMENT",
                "runtime.archive_invalid_argument",
                "归档调用参数无效",
            ),
            Error::InvalidPath => (
                "ARCHIVE_INVALID_PATH",
                "runtime.archive_invalid_path",
                "归档名称非法或无法表示",
            ),
            Error::NameConflict => (
                "ARCHIVE_NAME_CONFLICT",
                "runtime.archive_name_conflict",
                "归档条目名称冲突",
            ),
            Error::NotFound => (
                "ARCHIVE_ENTRY_NOT_FOUND",
                "runtime.archive_entry_not_found",
                "不存在指定归档条目",
            ),
            Error::Unsupported => (
                "ARCHIVE_UNSUPPORTED",
                "runtime.archive_unsupported",
                "归档特征或文件类型不受支持",
            ),
            Error::InvalidData => (
                "ARCHIVE_INVALID_DATA",
                "runtime.archive_invalid_data",
                "归档格式或记录不一致",
            ),
            Error::Truncated => (
                "ARCHIVE_TRUNCATED",
                "runtime.archive_truncated",
                "归档缺少必需数据",
            ),
            Error::Trailing => (
                "ARCHIVE_TRAILING_DATA",
                "runtime.archive_trailing_data",
                "归档或条目有尾随数据",
            ),
            Error::Checksum => (
                "ARCHIVE_CHECKSUM_MISMATCH",
                "runtime.archive_checksum_mismatch",
                "归档校验和不符",
            ),
            Error::Timeout => {
                return Self::new(
                    RuntimeErrorKind::Resource,
                    "ARCHIVE_TIMEOUT",
                    "runtime.archive_timeout",
                    "文件归档操作超时",
                );
            }
            Error::Limit(resource) => {
                return Self::new(
                    RuntimeErrorKind::Resource,
                    "ARCHIVE_LIMIT_EXCEEDED",
                    "runtime.archive_limit",
                    format!("归档操作的{resource}超限"),
                );
            }
        };
        Self::new(RuntimeErrorKind::Other, code, message_id, message)
    }
}

impl<C> From<Error> for Failure<C> {
    /// 在保留原运行控制类型的结果中返回可捕获错误。
    fn from(error: Error) -> Self {
        Self::Runtime(error.into())
    }
}

/// 由 VM 或 C ABI 借读的类型化调用请求。
enum Request<'a> {
    ListBytes(&'a ArrayHandle),
    ReadBytes(&'a ArrayHandle, &'a StringHandle),
    WriteBytes(&'a DictHandle, &'a StringHandle),
    ListFile(&'a StringHandle),
    ExtractFile(&'a StringHandle, &'a StringHandle, &'a StringHandle),
    WriteFile(&'a DictHandle, &'a StringHandle, &'a StringHandle),
}

/// 在参数形态和能力通过后，启动单次归档调用的控制和预算。
pub(super) fn execute<C>(
    operation: DataOperation,
    arguments: &[&RuntimeValue],
    capabilities: u64,
    mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
) -> Result<RuntimeValue, C> {
    use DataOperation::*;
    use RuntimeValue::{Array, DictTable, Str};
    let (request, format) = match (operation, arguments) {
        (ArchiveListBytes, [Str(format), Array(bytes)]) => (Request::ListBytes(bytes), format),
        (ArchiveReadBytes, [Str(format), Array(bytes), Str(name)]) => {
            (Request::ReadBytes(bytes, name), format)
        }
        (ArchiveWriteBytes, [Str(format), DictTable(entries), Str(method)]) => {
            (Request::WriteBytes(entries, method), format)
        }
        (ArchiveListFile, [Str(format), Str(path)]) => (Request::ListFile(path), format),
        (ArchiveExtractFile, [Str(format), Str(path), Str(name), Str(destination)]) => {
            (Request::ExtractFile(path, name, destination), format)
        }
        (
            ArchiveWriteFile,
            [
                Str(format),
                DictTable(entries),
                Str(method),
                Str(destination),
            ],
        ) => (Request::WriteFile(entries, method, destination), format),
        _ => {
            return Err(
                RuntimeError::type_mismatch("archive 必填形参", "调用形态或参数类型").into(),
            );
        }
    };
    let file = operation.capability() == Capability::Filesystem;
    if file {
        crate::resources::require_filesystem(capabilities)?;
    }
    let limits = if file { Limits::FILE } else { Limits::MEMORY };
    let memory = Memory::new(limits.private);
    let mut call = Call::new(&mut checkpoint, file.then(Instant::now), limits, &memory)?;
    let _scratch = memory.reserve(FIXED_PRIVATE)?;
    let format = format.with_str(Format::parse)??;
    match request {
        Request::ListBytes(bytes) => {
            let compact = read_array(bytes, &mut call)?;
            list(format, Input::bytes(&compact), &mut call)
        }
        Request::ReadBytes(bytes, name) => {
            let name = query(name, &mut call)?;
            let compact = read_array(bytes, &mut call)?;
            let mut input = Input::bytes(&compact);
            let payload = select(format, &mut input, &name, &mut call)?;
            let mut output = Output::memory(&memory, limits.member);
            codec::extract(&mut input, payload, &mut output, &mut call)?;
            bytes_result(output.into_bytes(), &mut call)
        }
        Request::WriteBytes(entries, method) => {
            let method = method.with_str(|method| format.method(method))??;
            write(format, entries, method, None, &mut call)
        }
        Request::ListFile(path) => path.with_str(|path| {
            let input = Input::open(host::path(path)?, limits.archive, &mut call)?;
            list(format, input, &mut call)
        })?,
        Request::ExtractFile(path, name, destination) => destination.with_str(|destination| {
            let target = host::destination(destination)?;
            let name = query(name, &mut call)?;
            path.with_str(|path| {
                let mut input = Input::open(host::path(path)?, limits.archive, &mut call)?;
                let payload = select(format, &mut input, &name, &mut call)?;
                host::staged(target, &mut call, |file, call| {
                    let mut output = Output::file(file, limits.member);
                    codec::extract(&mut input, payload, &mut output, call)?;
                    input.finish(call)
                })?;
                Ok(RuntimeValue::None)
            })?
        })?,
        Request::WriteFile(entries, method, destination) => {
            let method = method.with_str(|method| format.method(method))??;
            destination.with_str(|destination| {
                write(
                    format,
                    entries,
                    method,
                    Some(host::destination(destination)?),
                    &mut call,
                )
            })?
        }
    }
}

/// 用相同路径规则规范化一次查找参数。
fn query<'m, C>(name: &StringHandle, call: &mut Call<'_, 'm, C>) -> Result<Name<'m>, C> {
    name.with_str(|text| NameBytes::default().parse(text.as_bytes(), text.ends_with('/'), call))?
}

/// 在结构验证后按规范名称精确选择普通文件。
fn select<C>(
    format: Format,
    input: &mut Input<'_>,
    name: &Name<'_>,
    call: &mut Call<'_, '_, C>,
) -> Result<Payload, C> {
    let entries = format.scan(input, call)?;
    for entry in entries.iter() {
        call.node()?;
        if path::compare_text(entry.name.text(), name.text(), call)?.is_eq() {
            if entry.name.directory {
                return Err(Error::Unsupported.into());
            }
            return Ok(entry.payload);
        }
    }
    Err(Error::NotFound.into())
}

/// 在内存归档预算内校验并转换完整输入数组。
fn read_array<'m, C>(bytes: &ArrayHandle, call: &mut Call<'_, 'm, C>) -> Result<Buffer<'m, u8>, C> {
    bytes.with_elements(|elements| {
        bound(elements.len(), call.limits.archive, "内存归档输入字节")?;
        let mut compact = Buffer::new(call.memory);
        compact.resize(elements.len(), 0)?;
        Input::values(elements).read(0, &mut compact, call)?;
        Ok(compact)
    })?
}

/// 预留语言值槽后转换紧凑字节，交付独立拥有数组。
fn bytes_result<'m, C>(
    bytes: Buffer<'m, u8>,
    call: &mut Call<'_, 'm, C>,
) -> Result<RuntimeValue, C> {
    let _array = call.memory.reserve(ArrayHandle::allocation_overhead())?;
    let mut slots = Buffer::with_capacity(call.memory, bytes.len())?;
    for chunk in bytes.chunks(budget::CHUNK) {
        call.work(chunk.len())?;
        for &byte in chunk {
            slots.push(RuntimeValue::Int(i64::from(byte)))?;
            call.node()?;
        }
    }
    let (slots, _capacity) = slots.into_parts();
    Ok(RuntimeValue::Array(
        call.host(|| ArrayHandle::try_new(slots))??,
    ))
}

/// 在同一输入对象上扫描、核对长度并组装清单。
fn list<'m, C>(
    format: Format,
    mut input: Input<'_>,
    call: &mut Call<'_, 'm, C>,
) -> Result<RuntimeValue, C> {
    let entries = format.scan(&mut input, call)?;
    input.finish(call)?;
    names_result(entries, call)
}

/// 保留结果占用的额度，直到数组完成构造。
fn names_result<'m, C>(
    entries: Buffer<'m, Entry<'m>>,
    call: &mut Call<'_, 'm, C>,
) -> Result<RuntimeValue, C> {
    let _headers = call.memory.reserve(
        ArrayHandle::allocation_overhead() + entries.len() * StringHandle::allocation_overhead(),
    )?;
    let mut slots = Buffer::with_capacity(call.memory, entries.len())?;
    let mut charges: Buffer<'_, Reservation<'_>> =
        Buffer::with_capacity(call.memory, entries.len() * 2)?;
    let (entries, _index) = entries.into_parts();
    for Entry { name, .. } in entries {
        let path::Text { value, reservation } = name.canonical;
        charges.push(reservation)?;
        call.work(value.len())?;
        let offsets = if value.is_ascii() {
            None
        } else {
            call.work(value.len())?;
            let mut offsets = Buffer::with_capacity(call.memory, value.chars().count())?;
            for (at, scalar) in value.char_indices() {
                call.work(scalar.len_utf8())?;
                offsets.push(at)?;
                call.node()?;
            }
            let (offsets, capacity) = offsets.into_parts();
            charges.push(capacity)?;
            Some(offsets)
        };
        let string = call.host(|| StringHandle::try_new_with_index(value, offsets))??;
        slots.push(RuntimeValue::Str(string))?;
    }
    let (slots, _capacity) = slots.into_parts();
    Ok(RuntimeValue::Array(
        call.host(|| ArrayHandle::try_new(slots))??,
    ))
}

/// 借读显式清单，以规范路径排序后写入选定载体。
fn write<'m, C>(
    format: Format,
    entries: &DictHandle,
    method: Method,
    destination: Option<host::Destination<'_>>,
    call: &mut Call<'_, 'm, C>,
) -> Result<RuntimeValue, C> {
    entries.with_entries(|entries| {
        bound(entries.len(), MAX_ENTRIES, "归档条目数")?;
        let mut names = NameBytes::default();
        let mut manifest = Buffer::with_capacity(call.memory, entries.len())?;
        for (key, _) in entries {
            bound(key.len(), path::MAX_NAME, "归档名称字节")?;
            call.node()?;
        }
        let order = path::sorted_indices(entries.len(), call, |left, right, call| {
            path::compare_text(&entries[left].0, &entries[right].0, call)
        })?;
        for &index in order.iter() {
            let (key, value) = &entries[index];
            let name = names.parse(key.as_bytes(), key.ends_with('/'), call)?;
            validate_source(value, name.directory, destination.is_some())?;
            manifest.push((name, value))?;
        }
        path::check_conflicts(&manifest, |(name, _)| name, call)?;
        let order = path::sorted_indices(manifest.len(), call, |left, right, call| {
            path::compare_text(manifest[left].0.text(), manifest[right].0.text(), call)
        })?;
        if let Some(destination) = destination {
            host::staged(destination, call, |file, call| {
                let mut output = Output::file(file, call.limits.archive);
                encode(format, method, &manifest, &order, &mut output, call)
            })?;
            Ok(RuntimeValue::None)
        } else {
            let mut output = Output::memory(call.memory, call.limits.archive);
            encode(format, method, &manifest, &order, &mut output, call)?;
            bytes_result(output.into_bytes(), call)
        }
    })?
}

/// 依次打开各成员并写出容器，ZIP 记录保留到中央目录。
fn encode<'m, C>(
    format: Format,
    method: Method,
    manifest: &[(Name<'m>, &RuntimeValue)],
    order: &[usize],
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C> {
    let mut records = Buffer::with_capacity(
        call.memory,
        if format == Format::Zip {
            order.len()
        } else {
            0
        },
    )?;
    for &index in order.iter() {
        let (name, value) = &manifest[index];
        let mut append = |mut input: Input<'_>, call: &mut Call<'_, 'm, C>| {
            call.declared(input.len)?;
            match format {
                Format::Ustar => ustar::append(name, &mut input, output, call)?,
                Format::Zip => {
                    records.push(zip::append(name, method, &mut input, output, call)?)?
                }
            }
            input.finish(call)
        };
        match value {
            RuntimeValue::Array(bytes) => {
                bytes.with_elements(|items| append(Input::values(items), call))??
            }
            RuntimeValue::Str(source) if !name.directory => {
                let input = source.with_str(|source| {
                    Input::open(host::path(source)?, call.limits.member, call)
                })??;
                append(input, call)?;
            }
            RuntimeValue::Str(_) => append(Input::bytes(&[]), call)?,
            _ => unreachable!("归档清单类型已验证"),
        }
    }
    match format {
        Format::Ustar => ustar::close(output, call),
        Format::Zip => zip::close(
            order
                .iter()
                .zip(records.iter())
                .map(|(&index, record)| (&manifest[index].0, record)),
            output,
            call,
        ),
    }
}

/// 检查清单值的模式和目录约定，宿主路径随后按句柄打开。
fn validate_source(value: &RuntimeValue, directory: bool, file: bool) -> RuntimeResult<()> {
    match (value, file) {
        (RuntimeValue::Array(bytes), false) => {
            if directory && !bytes.with_elements(<[_]>::is_empty)? {
                return Err(Error::InvalidArgument.into());
            }
        }
        (RuntimeValue::Str(source), true) => source.with_str(|text| {
            if directory {
                if !text.is_empty() {
                    return Err(Error::InvalidArgument.into());
                }
            } else {
                host::path(text)?;
            }
            Ok::<_, RuntimeError>(())
        })??,
        _ => {
            return Err(RuntimeError::type_mismatch(
                if file { "str" } else { "[int]" },
                value.type_name(),
            ));
        }
    }
    Ok(())
}
