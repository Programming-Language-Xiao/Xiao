//! 严格 USTAR 头、正文区间、零填充和结束块。

use super::budget::{Buffer, Call, MAX_ENTRIES, bound};
use super::io::{Input, Output};
use super::path::NameBytes;
use super::{Entry, Error, Method, Payload, Result, codec};
use crate::RuntimeResult;

/// POSIX USTAR 固定块大小。
const BLOCK: usize = 512;
/// 两个结束块后的可接受全零填充量。
const PADDING_LIMIT: usize = 10 * 1_024;

/// 扫描原始 USTAR 记录，验证正文范围、填充和结尾。
pub(super) fn scan<'m, C>(
    input: &mut Input<'_>,
    call: &mut Call<'_, 'm, C>,
) -> Result<Buffer<'m, Entry<'m>>, C> {
    let mut entries = Buffer::new(call.memory);
    let mut names = NameBytes::default();
    let mut offset = 0;
    loop {
        let header = input.fixed::<BLOCK, _>(offset, call)?;
        offset += BLOCK;
        if zero(&header) {
            end(input, offset, call)?;
            return Ok(entries);
        }
        validate_header(&header, call)?;
        let directory = match header[156] {
            0 | b'0' => false,
            b'5' => true,
            _ => return Err(Error::Unsupported.into()),
        };
        if !zero(&header[157..257]) {
            return Err(Error::Unsupported.into());
        }
        let plain = octal(&header[124..136], false)?;
        if directory && plain != 0 {
            return Err(Error::InvalidData.into());
        }
        let padding = (BLOCK - plain % BLOCK) % BLOCK;
        let data_end = offset.checked_add(plain).ok_or(Error::Truncated)?;
        let next = data_end
            .checked_add(padding)
            .filter(|end| *end <= input.len)
            .ok_or(Error::Truncated)?;
        let mut scratch = [0; BLOCK];
        input.read(data_end, &mut scratch[..padding], call)?;
        if !zero(&scratch[..padding]) {
            return Err(Error::InvalidData.into());
        }
        let raw = raw_name(&header, &mut scratch)?;
        let name = names.parse(raw, directory, call)?;
        bound(entries.len() + 1, MAX_ENTRIES, "归档条目数")?;
        entries.push(Entry {
            name,
            payload: Payload {
                offset,
                plain,
                packed: plain,
                crc: None,
                method: Method::Store,
            },
        })?;
        call.node()?;
        offset = next;
    }
}

/// 校验和通过后才能解释 USTAR 头的版本和数字字段。
fn validate_header<C>(header: &[u8; BLOCK], call: &mut Call<'_, '_, C>) -> Result<(), C> {
    let (prefix, rest) = header.split_at(148);
    let (checksum_field, suffix) = rest.split_at(8);
    // 读取头部和处理校验和是两次工作。校验和字段按空格参与求和，原字节只在解析时计入。
    call.work(checksum_field.len())?;
    let checksum = octal(checksum_field, false)?;
    call.work(prefix.len() + suffix.len())?;
    let actual = prefix
        .iter()
        .chain(suffix)
        .map(|b| usize::from(*b))
        .sum::<usize>()
        + checksum_field.len() * usize::from(b' ');
    if checksum != actual {
        return Err(Error::Checksum.into());
    }
    if &header[257..265] != b"ustar\x0000" {
        return Err(if &header[257..262] == b"ustar" {
            Error::Unsupported
        } else {
            Error::InvalidData
        }
        .into());
    }
    for (field, empty) in [
        (&header[100..108], false),
        (&header[108..116], false),
        (&header[116..124], false),
        (&header[136..148], false),
        (&header[329..337], true),
        (&header[337..345], true),
    ] {
        octal(field, empty)?;
    }
    Ok(())
}

/// 以八进制累乘检查数字，拒绝扩展数字编码。
fn octal(bytes: &[u8], empty: bool) -> RuntimeResult<usize> {
    if bytes[0] & 0x80 != 0 {
        return Err(Error::Unsupported.into());
    }
    let leading = bytes
        .iter()
        .position(|byte| *byte != b' ')
        .unwrap_or(bytes.len());
    let body = &bytes[leading..];
    let digits = body
        .iter()
        .take_while(|byte| matches!(byte, b'0'..=b'7'))
        .count();
    if (!empty && digits == 0) || body[digits..].iter().any(|byte| !matches!(byte, 0 | b' ')) {
        return Err(Error::InvalidData.into());
    }
    body[..digits].iter().try_fold(0usize, |n, &digit| {
        n.checked_mul(8)
            .and_then(|n| n.checked_add(usize::from(digit - b'0')))
            .ok_or_else(|| Error::InvalidData.into())
    })
}

/// NUL 后的名称字段填充须逐字节为零。
fn name_field(bytes: &[u8]) -> RuntimeResult<&[u8]> {
    let end = bytes
        .iter()
        .position(|byte| *byte == 0)
        .unwrap_or(bytes.len());
    if !zero(&bytes[end..]) {
        return Err(Error::InvalidPath.into());
    }
    Ok(&bytes[..end])
}

/// 拼接受字段边界限制的 USTAR 前缀和名称。
fn raw_name<'a>(header: &[u8; BLOCK], scratch: &'a mut [u8]) -> RuntimeResult<&'a [u8]> {
    let name = name_field(&header[..100])?;
    let prefix = name_field(&header[345..500])?;
    if name.is_empty() {
        return Err(Error::InvalidPath.into());
    }
    let start = if prefix.is_empty() {
        0
    } else {
        scratch[..prefix.len()].copy_from_slice(prefix);
        scratch[prefix.len()] = b'/';
        prefix.len() + 1
    };
    scratch[start..start + name.len()].copy_from_slice(name);
    Ok(&scratch[..start + name.len()])
}

/// 核对第二个结束块及其后的有界整块零填充。
fn end<C>(input: &mut Input<'_>, mut offset: usize, call: &mut Call<'_, '_, C>) -> Result<(), C> {
    let second = input.fixed::<BLOCK, _>(offset, call)?;
    if !zero(&second) {
        return Err(Error::InvalidData.into());
    }
    offset += BLOCK;
    let padding = input.len - offset;
    if padding > PADDING_LIMIT || padding % BLOCK != 0 {
        return Err(Error::Trailing.into());
    }
    while offset < input.len {
        if !zero(&input.fixed::<BLOCK, _>(offset, call)?) {
            return Err(Error::Trailing.into());
        }
        offset += BLOCK;
    }
    Ok(())
}

/// 判断指定块是否全为零填充。
fn zero(bytes: &[u8]) -> bool {
    bytes.iter().all(|byte| *byte == 0)
}

/// 选择能放入 USTAR 前缀和名称字段的最后一个合法分隔处。
fn split_path(name: &str) -> RuntimeResult<(&[u8], &[u8])> {
    if name.len() <= 100 {
        return Ok((&[], name.as_bytes()));
    }
    name.rmatch_indices('/')
        .find_map(|(at, _)| {
            let rest = &name.as_bytes()[at + 1..];
            (at <= 155 && !rest.is_empty() && rest.len() <= 100)
                .then_some((&name.as_bytes()[..at], rest))
        })
        .ok_or_else(|| Error::InvalidPath.into())
}

/// 写一个确定性 USTAR 头及已验证大小的正文和填充。
pub(super) fn append<'m, C>(
    name: &super::path::Name<'_>,
    input: &mut Input<'_>,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C> {
    let (prefix, basename) = split_path(name.text())?;
    let mut header = tar::Header::new_ustar();
    let ustar = header.as_ustar_mut().expect("USTAR 头");
    ustar.prefix[..prefix.len()].copy_from_slice(prefix);
    ustar.name[..basename.len()].copy_from_slice(basename);
    header.set_mode(if name.directory { 0o755 } else { 0o644 });
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_size(input.len as u64);
    header.set_entry_type(if name.directory {
        tar::EntryType::Directory
    } else {
        tar::EntryType::Regular
    });
    header.set_cksum();
    output.append(header.as_bytes(), call)?;
    codec::copy_stored(input, 0, input.len, output, call, false)?;
    let padding = (BLOCK - input.len % BLOCK) % BLOCK;
    output.append(&[0; BLOCK][..padding], call)
}

/// 写完两个 USTAR 结束块。
pub(super) fn close<'m, C>(
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C> {
    output.append(&[0; 2 * BLOCK], call)
}
