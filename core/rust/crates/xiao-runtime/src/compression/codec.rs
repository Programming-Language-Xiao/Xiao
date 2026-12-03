//! 固定分段的 raw DEFLATE 与帧尾定位。

use flate2::{Compress, Compression, FlushCompress};
use zlib_rs::{Inflate, InflateError, InflateFlush};

use super::buffer::{Output, private_bytes};
use super::{CHUNK, Error, Failure, Format, MAX_FRAME, MAX_PLAIN, Result};
use crate::FatalError;
use crate::operation_control::Control;

/// 锁定 miniz_oxide 的状态上界，覆盖字典、LZ/Huffman 缓冲和初始化暂存。
const ENCODER_STATE: usize = 1_048_576;
/// 锁定 zlib-rs 的状态上界，覆盖 32 KiB 窗口、解码表和初始化暂存。
const DECODER_STATE: usize = 131_072;

/// 每段输入先用 None 送尽，最后用空输入 Finish 排空。
pub(super) fn compress<C>(
    plain: Vec<u8>,
    format: Format,
    level: u32,
    control: &mut Control<'_, C>,
) -> Result<Vec<u8>, C> {
    let other = private_bytes(&[plain.capacity(), ENCODER_STATE, CHUNK])?;
    let mut output = Output::new(MAX_FRAME, other);
    let trailer_len = format.trailer_len();
    let (header, header_len) = format.header(level);
    output.append(&header[..header_len], trailer_len, control)?;

    let mut encoder = control.host(|| Compress::new(Compression::new(level), false))?;
    let mut scratch = [0; CHUNK];
    let mut chunks = plain.chunks(CHUNK);
    let mut input = chunks.next().unwrap_or_default();
    loop {
        let finishing = input.is_empty();
        let flush = if finishing {
            FlushCompress::Finish
        } else {
            FlushCompress::None
        };
        let (before_in, before_out) = (encoder.total_in(), encoder.total_out());
        let status = control
            .host(|| encoder.compress(input, &mut scratch, flush))?
            .map_err(|_| encoder_failure())?;
        let consumed = (encoder.total_in() - before_in) as usize;
        let produced = (encoder.total_out() - before_out) as usize;
        output.append(&scratch[..produced], trailer_len, control)?;

        if status == flate2::Status::StreamEnd {
            if !finishing {
                return Err(encoder_failure());
            }
            break;
        }
        if consumed == 0 && produced == 0 {
            return Err(encoder_failure());
        }
        input = &input[consumed..];
        if input.is_empty() && !finishing {
            input = chunks.next().unwrap_or_default();
        }
    }
    drop(encoder);

    let trailer = format.trailer(&plain, control)?;
    output.append(&trailer[..trailer_len], 0, control)?;
    Ok(output.bytes)
}

/// 后端拒绝编码或违反编码推进约定。
fn encoder_failure<C>() -> Failure<C> {
    Failure::Fatal(FatalError::internal("raw DEFLATE 编码后端故障"))
}

/// 解出一帧，优先处理后端错误和绝对输出上限，再核验帧尾。
pub(super) fn decompress<C>(
    frame: Vec<u8>,
    format: Format,
    control: &mut Control<'_, C>,
) -> Result<Vec<u8>, C> {
    let payload_start = format.payload_start(&frame, control)?;
    let mut position = payload_start;
    let other = private_bytes(&[frame.capacity(), DECODER_STATE, CHUNK])?;
    let mut output = Output::new(MAX_PLAIN, other);
    let mut decoder = control.host(|| Inflate::new(false, 15))?;
    let mut scratch = [0; CHUNK];
    loop {
        let end = frame.len().min(position + CHUNK);
        let size = CHUNK.min(MAX_PLAIN - output.bytes.len() + 1);
        let before_out = decoder.total_out();
        let status = match control.host(|| {
            decoder.decompress(
                &frame[position..end],
                &mut scratch[..size],
                InflateFlush::NoFlush,
            )
        })? {
            Ok(status) => status,
            Err(InflateError::DataError) => return Err(Error::InvalidData.into()),
            Err(InflateError::MemError) => {
                return Err(Failure::Fatal(FatalError::out_of_memory(
                    "raw DEFLATE 解码后端内存耗尽",
                )));
            }
            Err(_) => {
                return Err(Failure::Fatal(FatalError::internal(
                    "raw DEFLATE 解码后端故障",
                )));
            }
        };
        let next = payload_start + decoder.total_in() as usize;
        let produced = (decoder.total_out() - before_out) as usize;
        output.append(&scratch[..produced], 0, control)?;
        if status == zlib_rs::Status::StreamEnd {
            position = next;
            break;
        }
        if next == position && produced == 0 {
            return Err(if end == frame.len() {
                Error::Truncated
            } else {
                Error::InvalidData
            }
            .into());
        }
        position = next;
    }
    drop(decoder);

    let end = position + format.trailer_len();
    let actual = frame.get(position..end).ok_or(Error::Truncated)?;
    let expected = format.trailer(&output.bytes, control)?;
    if actual != &expected[..format.trailer_len()] {
        return Err(Error::ChecksumMismatch.into());
    }
    if end != frame.len() {
        return Err(Error::TrailingData.into());
    }
    Ok(output.bytes)
}
