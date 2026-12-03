//! B6 整块压缩和解压的共享 Runtime 入口。

/// 紧凑字节缓冲和私有内存预算。
mod buffer;
/// 有界 raw DEFLATE 推进。
mod codec;
/// gzip 与 zlib 的帧格式和校验。
mod frame;
/// 冻结错误、资源、所有权和互操作回归。
#[cfg(test)]
mod tests;

use crate::operation_control::{self, CheckpointResult, Control};
use crate::{ALLOCATION_CODE, ArrayHandle, FatalError, RuntimeError, RuntimeErrorKind};

use frame::Format;

/// 原文输入和解压结果的字节上限。
const MAX_PLAIN: usize = 1_048_576;
/// 解压帧输入和编码帧结果的字节上限。
const MAX_FRAME: usize = 1_114_112;
/// 后端每次调用的输入或输出字节上限。
const CHUNK: usize = operation_control::CHECKPOINT_BYTES;

/// 压缩操作的可恢复错误、内部故障或调用方中断。
#[derive(Debug)]
pub enum Failure<C> {
    /// 可由语言捕获的值或资源错误。
    Runtime(RuntimeError),
    /// 后端故障，沿已有 Runtime 致命错误通道传播。
    Fatal(FatalError),
    /// 调用方的运行控制结果。
    Interrupted(C),
}

/// 压缩操作的结果，保留调用方提供的中断类型。
pub type Result<T, C> = std::result::Result<T, Failure<C>>;

impl<C> From<operation_control::Failure<C>> for Failure<C> {
    /// 保留共享安全点的原始中断或 Runtime 错误。
    fn from(failure: operation_control::Failure<C>) -> Self {
        match failure {
            operation_control::Failure::Runtime(error) => Self::Runtime(error),
            operation_control::Failure::Interrupted(reason) => Self::Interrupted(reason),
        }
    }
}

impl<C> From<RuntimeError> for Failure<C> {
    /// 将共享数组或分配错误转发到可恢复通道。
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

/// 以指定级别压缩字节数组，返回独立拥有的单成员 gzip 帧。
pub fn gzip_compress<C>(
    bytes: &ArrayHandle,
    level: i64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<ArrayHandle, C> {
    execute(bytes, Format::Gzip, Some(level), checkpoint)
}

/// 解压恰好一个 gzip 成员，返回独立拥有的字节数组。
pub fn gzip_decompress<C>(
    bytes: &ArrayHandle,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<ArrayHandle, C> {
    execute(bytes, Format::Gzip, None, checkpoint)
}

/// 以指定级别压缩字节数组，返回独立拥有的 32 KiB 窗口 zlib 帧。
pub fn zlib_compress<C>(
    bytes: &ArrayHandle,
    level: i64,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<ArrayHandle, C> {
    execute(bytes, Format::Zlib, Some(level), checkpoint)
}

/// 解压恰好一份无字典的 32 KiB 窗口 zlib 帧，返回独立拥有的字节数组。
pub fn zlib_decompress<C>(
    bytes: &ArrayHandle,
    checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<ArrayHandle, C> {
    execute(bytes, Format::Zlib, None, checkpoint)
}

/// 验证借入数组和参数，将紧凑字节交给后端，最后一次性交付结果。
fn execute<C>(
    array: &ArrayHandle,
    format: Format,
    requested_level: Option<i64>,
    mut checkpoint: impl FnMut() -> CheckpointResult<C>,
) -> Result<ArrayHandle, C> {
    let checkpoint = &mut checkpoint;
    let (input, level, mut control) = array.with_elements(move |elements| {
        let mut control = Control::begin(checkpoint)?;
        let level = requested_level
            .map(|level| {
                u32::try_from(level)
                    .ok()
                    .filter(|level| *level <= 9)
                    .ok_or(Error::InvalidLevel)
            })
            .transpose()?;
        let limit = if level.is_some() {
            MAX_PLAIN
        } else {
            MAX_FRAME
        };
        if elements.len() > limit {
            return Err(Error::Limit("输入字节").into());
        }
        let input = buffer::read(elements, &mut control)?;
        Ok::<_, Failure<C>>((input, level, control))
    })??;

    let output = match level {
        Some(level) => codec::compress(input, format, level, &mut control)?,
        None => codec::decompress(input, format, &mut control)?,
    };
    buffer::into_array(output, &mut control)
}

/// 冻结的错误身份，资源项保留具体超限原因。
#[derive(Clone, Copy)]
enum Error {
    /// 级别超出 0～9。
    InvalidLevel,
    /// 整数元素超出字节域。
    InvalidByte,
    /// 非法帧头、非法 raw 数据或非末端无进展。
    InvalidData,
    /// 缺少必须的字段或 raw 末端不完整。
    Truncated,
    /// 帧头或帧尾校验失败。
    ChecksumMismatch,
    /// 头部要求预置字典且 DICTID 完整。
    DictionaryRequired,
    /// 合法 zlib 头声明小于 32 KiB 的窗口。
    UnsupportedWindow,
    /// 校验成功后仍有字节。
    TrailingData,
    /// 字节或内存预算超限。
    Limit(&'static str),
}

impl From<Error> for RuntimeError {
    /// 将模块拒绝原因转换为冻结错误身份。
    fn from(error: Error) -> Self {
        let (identity, message_id, message) = match error {
            Error::InvalidLevel => (
                "COMPRESSION_INVALID_LEVEL",
                "runtime.compression_invalid_level",
                "压缩级别必须在 0～9",
            ),
            Error::InvalidByte => (
                "COMPRESSION_INVALID_BYTE",
                "runtime.compression_invalid_byte",
                "字节值必须在 0～255",
            ),
            Error::InvalidData => (
                "COMPRESSION_INVALID_DATA",
                "runtime.compression_invalid_data",
                "压缩帧格式无效",
            ),
            Error::Truncated => (
                "COMPRESSION_TRUNCATED",
                "runtime.compression_truncated",
                "压缩帧缺少必需数据",
            ),
            Error::ChecksumMismatch => (
                "COMPRESSION_CHECKSUM_MISMATCH",
                "runtime.compression_checksum",
                "压缩帧校验失败",
            ),
            Error::DictionaryRequired => (
                "COMPRESSION_DICTIONARY_REQUIRED",
                "runtime.compression_dictionary",
                "压缩帧要求预置字典",
            ),
            Error::UnsupportedWindow => (
                "COMPRESSION_UNSUPPORTED_WINDOW",
                "runtime.compression_window",
                "zlib 窗口必须为 32 KiB",
            ),
            Error::TrailingData => (
                "COMPRESSION_TRAILING_DATA",
                "runtime.compression_trailing",
                "压缩帧后仍有字节",
            ),
            Error::Limit(resource) => {
                return Self::new(
                    RuntimeErrorKind::Resource,
                    "COMPRESSION_LIMIT_EXCEEDED",
                    "runtime.compression_limit",
                    format!("压缩操作的{resource}超限"),
                );
            }
        };
        Self::new(RuntimeErrorKind::Other, identity, message_id, message)
    }
}

impl<C> From<Error> for Failure<C> {
    /// 将模块拒绝交付给 Runtime 的可恢复通道。
    fn from(error: Error) -> Self {
        Self::Runtime(error.into())
    }
}

/// 受控缓冲区与元素槽的分配失败。
fn allocation_error() -> RuntimeError {
    RuntimeError::new(
        RuntimeErrorKind::Resource,
        ALLOCATION_CODE,
        "runtime.allocation",
        "无法分配压缩暂存或结果缓冲区",
    )
}
