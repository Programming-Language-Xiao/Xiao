//! gzip 与 zlib 的头部接纳、确定性头尾和校验。

use adler2::Adler32;
use crc32fast::Hasher;

use super::{CHUNK, Error, Result};
use crate::operation_control::Control;

/// 整块 codec 支持的帧。
#[derive(Clone, Copy)]
pub(super) enum Format {
    /// 单成员 gzip。
    Gzip,
    /// 无字典的 32 KiB zlib。
    Zlib,
}

impl Format {
    /// CRC32 与 ISIZE，或 Adler-32。
    pub(super) const fn trailer_len(self) -> usize {
        match self {
            Self::Gzip => 8,
            Self::Zlib => 4,
        }
    }

    /// 构造编码头，返回有效字节数。
    pub(super) fn header(self, level: u32) -> ([u8; 10], usize) {
        let mut header = [0; 10];
        match self {
            Self::Gzip => {
                let xfl = match level {
                    1 => 4,
                    9 => 2,
                    _ => 0,
                };
                header = [0x1f, 0x8b, 8, 0, 0, 0, 0, 0, xfl, 255];
                (header, 10)
            }
            Self::Zlib => {
                let flags = match level {
                    0..=1 => 0x00,
                    2..=5 => 0x40,
                    6 => 0x80,
                    _ => 0xc0,
                };
                header[0] = 0x78;
                let check = (31 - u16::from_be_bytes([0x78, flags]) % 31) % 31;
                header[1] = flags + check as u8;
                (header, 2)
            }
        }
    }

    /// 按冻结顺序验证头部，返回 DEFLATE 起点。
    pub(super) fn payload_start<C>(
        self,
        frame: &[u8],
        control: &mut Control<'_, C>,
    ) -> Result<usize, C> {
        match self {
            Self::Gzip => gzip_payload(frame, control),
            Self::Zlib => Ok(zlib_payload(frame)?),
        }
    }

    /// 对原文计算帧尾。有效字节数由格式决定。
    pub(super) fn trailer<C>(
        self,
        plain: &[u8],
        control: &mut Control<'_, C>,
    ) -> Result<[u8; 8], C> {
        let mut trailer = [0; 8];
        match self {
            Self::Gzip => {
                trailer[..4].copy_from_slice(&crc32(plain, control)?.to_le_bytes());
                trailer[4..].copy_from_slice(&(plain.len() as u32).to_le_bytes());
            }
            Self::Zlib => {
                let mut digest = Adler32::new();
                for chunk in plain.chunks(CHUNK) {
                    control.host(|| digest.write_slice(chunk))?;
                }
                trailer[..4].copy_from_slice(&digest.checksum().to_be_bytes());
            }
        }
        Ok(trailer)
    }
}

/// 先确认完整固定头，再按格式顺序读完可选字段。
fn gzip_payload<C>(frame: &[u8], control: &mut Control<'_, C>) -> Result<usize, C> {
    let header = frame.get(..10).ok_or(Error::Truncated)?;
    let flags = header[3];
    if header[..3] != [0x1f, 0x8b, 8] || flags & 0xe0 != 0 {
        return Err(Error::InvalidData.into());
    }

    let mut position = 10;
    if flags & 4 != 0 {
        let length = frame.get(10..12).ok_or(Error::Truncated)?;
        position = 12 + usize::from(u16::from_le_bytes([length[0], length[1]]));
        frame.get(..position).ok_or(Error::Truncated)?;
    }
    for bit in [8, 16] {
        if flags & bit != 0 {
            position = skip_nul(frame, position, control)?;
        }
    }
    if flags & 2 != 0 {
        let field = frame.get(position..position + 2).ok_or(Error::Truncated)?;
        let expected = u16::from_le_bytes([field[0], field[1]]);
        if crc32(&frame[..position], control)? as u16 != expected {
            return Err(Error::ChecksumMismatch.into());
        }
        position += 2;
    }
    Ok(position)
}

/// 按字节找名字或注释的终止符，长字段分段检查运行控制。
fn skip_nul<C>(
    frame: &[u8],
    mut position: usize,
    control: &mut Control<'_, C>,
) -> Result<usize, C> {
    while position < frame.len() {
        let end = frame.len().min(position + control.remaining_bytes());
        let nul = frame[position..end].iter().position(|byte| *byte == 0);
        let length = nul.map_or(end - position, |offset| offset + 1);
        control.bytes(length)?;
        position += length;
        if nul.is_some() {
            return Ok(position);
        }
    }
    Err(Error::Truncated.into())
}

/// 固定头合法后，完整 DICTID 的拒绝优先于小窗口。
fn zlib_payload(frame: &[u8]) -> std::result::Result<usize, Error> {
    let header = frame.get(..2).ok_or(Error::Truncated)?;
    let (method, flags) = (header[0], header[1]);
    let window = method >> 4;
    if method & 15 != 8 || window > 7 || u16::from_be_bytes([method, flags]) % 31 != 0 {
        return Err(Error::InvalidData);
    }
    if flags & 32 != 0 {
        frame.get(..6).ok_or(Error::Truncated)?;
        return Err(Error::DictionaryRequired);
    }
    if window != 7 {
        return Err(Error::UnsupportedWindow);
    }
    Ok(2)
}

/// 用同一 CRC32 例程校验头部与原文。
fn crc32<C>(bytes: &[u8], control: &mut Control<'_, C>) -> Result<u32, C> {
    let mut digest = control.host(Hasher::new)?;
    for chunk in bytes.chunks(CHUNK) {
        control.host(|| digest.update(chunk))?;
    }
    Ok(digest.finalize())
}
