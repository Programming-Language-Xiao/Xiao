//! 分块 ZIP Store/raw Deflate 数据校验与编码。

use crc32fast::Hasher;
use flate2::{Compress, Compression, FlushCompress};
use zlib_rs::{Inflate, InflateError, InflateFlush};

use super::budget::{CHUNK, Call, MIB, bound};
use super::io::{Input, Output};
use super::{Error, Failure, Method, Payload, Result};
use crate::{FatalError, RuntimeResult};

// 与 B6 固定后端相同的保守状态上界。归档的输入、数据和结果额度独立。
/// miniz_oxide 编码状态、字典和初始化暂存预留。
const ENCODER_STATE: usize = MIB;
/// zlib-rs 解码表、32 KiB 窗口和初始化暂存预留。
const DECODER_STATE: usize = 128 * 1_024;

/// 依据申报压缩数据长度计算单成员允许展开值。
pub(super) fn ratio(packed: usize) -> usize {
    // ZIP 经典长度字段受 128 MiB 归档额度约束，64 位目标无乘法溢出。
    MIB.saturating_add(200usize.saturating_mul(packed))
}

/// 以同一展开公式接纳读写两端的声明或实测值。
pub(super) fn validate_ratio(method: Method, plain: usize, packed: usize) -> RuntimeResult<()> {
    if method == Method::Deflate {
        bound(plain, ratio(packed), "ZIP Deflate 展开比")?;
    }
    Ok(())
}

/// 复制限定的 Store 或 USTAR 负载范围，可累积 CRC32。
pub(super) fn copy_stored<'m, C>(
    input: &mut Input<'_>,
    offset: usize,
    mut bytes: usize,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
    crc: bool,
) -> Result<u32, C> {
    let mut scratch = [0; CHUNK];
    let mut hasher = Hasher::new();
    let mut position = offset;
    while bytes != 0 {
        let count = bytes.min(CHUNK);
        let chunk = &mut scratch[..count];
        input.read(position, chunk, call)?;
        if crc {
            call.work(count)?;
            hasher.update(chunk);
        }
        output.append(chunk, call)?;
        position += count;
        bytes -= count;
    }
    Ok(hasher.finalize())
}

/// 抽取选定普通文件，完整校验后允许上层发布。
pub(super) fn extract<'m, C>(
    input: &mut Input<'_>,
    payload: Payload,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C> {
    if payload.method == Method::Deflate {
        return inflate(input, payload, output, call);
    }
    let crc = copy_stored(
        input,
        payload.offset,
        payload.plain,
        output,
        call,
        payload.crc.is_some(),
    )?;
    if payload.crc.is_some_and(|expected| crc != expected) {
        return Err(Error::Checksum.into());
    }
    Ok(())
}

/// 将 raw Deflate 限定在成员数据内，按实产大小和消费位置验证。
fn inflate<'m, C>(
    input: &mut Input<'_>,
    payload: Payload,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C> {
    let _state = call.memory.reserve(DECODER_STATE)?;
    let mut decoder = call.host(|| Inflate::new(false, 15))?;
    let absolute = call.output_limit(payload.plain).min(ratio(payload.packed));
    let mut hasher = Hasher::new();
    let mut compressed = [0; CHUNK];
    let mut scratch = [0; CHUNK];
    let mut unread = payload.offset;
    let end = payload.offset + payload.packed;
    let mut chunk = &compressed[..0];
    loop {
        if chunk.is_empty() && unread < end {
            let count = (end - unread).min(CHUNK);
            input.read(unread, &mut compressed[..count], call)?;
            unread += count;
            chunk = &compressed[..count];
        }
        let room = (absolute.min(payload.plain) - output.len + 1).min(CHUNK);
        let before_in = decoder.total_in();
        let before_out = decoder.total_out();
        let status =
            call.host(|| decoder.decompress(chunk, &mut scratch[..room], InflateFlush::NoFlush))?;
        let consumed = (decoder.total_in() - before_in) as usize;
        let produced = (decoder.total_out() - before_out) as usize;
        call.work(consumed + produced)?;
        let total = output.len + produced;
        bound(total, absolute, "ZIP 解码展开预算")?;
        let status = status.map_err(|error| match error {
            InflateError::DataError => Failure::from(Error::InvalidData),
            InflateError::MemError => {
                Failure::Fatal(FatalError::out_of_memory("ZIP Deflate 解码后端内存耗尽"))
            }
            _ => Failure::Fatal(FatalError::internal("ZIP Deflate 解码后端故障")),
        })?;
        if total > payload.plain {
            return Err(Error::InvalidData.into());
        }
        call.work(produced)?;
        hasher.update(&scratch[..produced]);
        output.append(&scratch[..produced], call)?;
        chunk = &chunk[consumed..];
        if status == zlib_rs::Status::StreamEnd {
            break;
        }
        if consumed == 0 && produced == 0 {
            return Err(if chunk.is_empty() && unread == end {
                Error::Truncated
            } else {
                Error::InvalidData
            }
            .into());
        }
    }
    if output.len != payload.plain {
        return Err(Error::InvalidData.into());
    }
    if payload.crc != Some(hasher.finalize()) {
        return Err(Error::Checksum.into());
    }
    if decoder.total_in() as usize != payload.packed {
        return Err(Error::Trailing.into());
    }
    Ok(())
}

/// 用固定级别完成 raw Deflate 编码，累积输入的 CRC32。
pub(super) fn deflate<'m, C>(
    input: &mut Input<'_>,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<u32, C> {
    let _state = call.memory.reserve(ENCODER_STATE)?;
    let mut encoder = call.host(|| Compress::new(Compression::new(6), false))?;
    let mut hasher = Hasher::new();
    let mut position = 0;
    let mut raw = [0; CHUNK];
    let mut scratch = [0; CHUNK];
    let mut chunk = &raw[..0];
    loop {
        if chunk.is_empty() && position < input.len {
            let count = (input.len - position).min(CHUNK);
            input.read(position, &mut raw[..count], call)?;
            position += count;
            chunk = &raw[..count];
            call.work(count)?;
            hasher.update(chunk);
        }
        let finish = chunk.is_empty();
        let flush = if finish {
            FlushCompress::Finish
        } else {
            FlushCompress::None
        };
        let (before_in, before_out) = (encoder.total_in(), encoder.total_out());
        let room = output.probe_room();
        let status = call
            .host(|| encoder.compress(chunk, &mut scratch[..room], flush))?
            .map_err(|_| encoder_failure())?;
        let consumed = (encoder.total_in() - before_in) as usize;
        let produced = (encoder.total_out() - before_out) as usize;
        call.work(consumed + produced)?;
        output.append(&scratch[..produced], call)?;
        if status == flate2::Status::StreamEnd && finish {
            return Ok(hasher.finalize());
        }
        if (consumed == 0 && produced == 0) || status == flate2::Status::StreamEnd {
            return Err(encoder_failure());
        }
        chunk = &chunk[consumed..];
    }
}

/// 编码器故障保留为内部错误，禁止交付不完整容器。
fn encoder_failure<C>() -> Failure<C> {
    Failure::Fatal(FatalError::internal("ZIP Deflate 编码后端故障"))
}
