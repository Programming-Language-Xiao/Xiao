//! 经典单卷 ZIP 的结构扫描和确定性写入。

use super::budget::{Buffer, Call, MAX_ENTRIES, add, bound};
use super::io::{Input, Output};
use super::path::{MAX_NAME, Name, NameBytes, sorted_indices};
use super::{Entry, Error, Method, Payload, Result, codec};
use crate::RuntimeResult;

/// 经典 EOCD 的四字节签名。
const END: [u8; 4] = *b"PK\x05\x06";
/// 中央目录记录的四字节签名。
const CENTRAL: [u8; 4] = *b"PK\x01\x02";
/// 本地文件头的四字节签名。
const LOCAL: [u8; 4] = *b"PK\x03\x04";
/// 可选的经典数据描述符签名。
const DESCRIPTOR: [u8; 4] = *b"PK\x07\x08";
/// 紧邻 EOCD 的 Zip64 定位记录签名。
const ZIP64_LOCATOR: [u8; 4] = *b"PK\x06\x07";
/// Zip64 结束记录签名。
const ZIP64_END: [u8; 4] = *b"PK\x06\x06";
/// 含注释长度字段的固定 EOCD 大小。
const END_SIZE: usize = 22;
/// 中央目录头的固定部分大小。
const CENTRAL_SIZE: usize = 46;
/// 本地头的固定部分大小。
const LOCAL_SIZE: usize = 30;
/// 固定 EOCD 加上经典字段可表示的最长注释。
const END_WINDOW: usize = END_SIZE + u16::MAX as usize;
/// 整个中央目录允许的字节上限。
const CENTRAL_LIMIT: usize = 4 * 1_048_576;
/// 每个本地或中央头的额外字段字节上限。
const EXTRA_LIMIT: usize = 1_024;
/// 每个头接纳的 TLV 项数上限。
const EXTRA_FIELDS_LIMIT: usize = 16;
/// 本地与中央目录额外字段的累计上限。
const EXTRA_TOTAL_LIMIT: usize = 256 * 1_024;
/// 单条中央目录项的注释上限。
const COMMENT_LIMIT: usize = 1_024;
/// 整包 EOCD 注释字节上限。
const END_COMMENT_LIMIT: usize = 4_096;
/// 写入 UTF-8 名称时设置的标志。
const FLAG_UTF8: u16 = 1 << 11;
/// 本地头数据在成员尾部描述符中补足时设置的标志。
const FLAG_DESCRIPTOR: u16 = 1 << 3;
/// 仅在 Deflate 方法允许的压缩等级提示位。
const FLAGS_DEFLATE_OPTIONS: u16 = 0x06;

/// 经 EOCD 约束的单卷中央目录区间。
struct Directory {
    start: usize,
    end: usize,
    count: usize,
}

/// 在末尾窗口中寻找唯一成立的 EOCD，然后核对边界与范围。
fn find_directory<C>(input: &mut Input<'_>, call: &mut Call<'_, '_, C>) -> Result<Directory, C> {
    let window_size = input.len.min(END_WINDOW);
    let origin = input.len - window_size;
    let mut window = Buffer::new(call.memory);
    window.resize(window_size, 0)?;
    input.read(origin, &mut window, call)?;
    let mut complete = None;
    let mut short = false;
    let mut contradictory = false;
    let mut unsupported = false;
    for (index, signature) in window.windows(4).enumerate().rev() {
        call.work(1)?;
        if signature != END {
            continue;
        }
        let at = origin + index;
        let Some(record) = window.get(index..index + END_SIZE) else {
            short = true;
            continue;
        };
        let comment = word(record, 20);
        let end = at + END_SIZE + comment;
        let start = long(record, 16) as usize;
        let size = long(record, 12) as usize;
        let on_disk = word(record, 8);
        let count = word(record, 10);
        let sentinel = start == u32::MAX as usize
            || size == u32::MAX as usize
            || count == u16::MAX as usize
            || on_disk == u16::MAX as usize;
        let directory = Directory {
            start,
            end: at,
            count,
        };
        let adjacent = start.checked_add(size) == Some(at);
        if sentinel
            || !adjacent
            || count * CENTRAL_SIZE > size
            || (count == 0 && at != 0)
            || !directory.matches_records(input, call)?
        {
            if end <= input.len
                && (end == input.len || adjacent)
                && (sentinel || (at >= 20 && input.fixed::<4, _>(at - 20, call)? == ZIP64_LOCATOR))
            {
                unsupported = true;
            } else {
                contradictory |= end == input.len;
            }
            continue;
        }
        if end > input.len {
            short = true;
            continue;
        }
        if complete.is_some() {
            return Err(Error::InvalidData.into());
        }
        let single_disk = word(record, 4) == 0 && word(record, 6) == 0 && on_disk == count;
        complete = Some((directory, end, comment, single_disk));
    }
    let Some((directory, end, comment, single_disk)) = complete else {
        if unsupported {
            return Err(Error::Unsupported.into());
        }
        if contradictory {
            return Err(Error::InvalidData.into());
        }
        let mut prefix = [0; 4];
        let count = input.len.min(4);
        input.read(0, &mut prefix[..count], call)?;
        if count == 4 && (prefix == ZIP64_END || prefix == ZIP64_LOCATOR) {
            return Err(Error::Unsupported.into());
        }
        return Err(if short
            || (count != 0
                && [LOCAL, CENTRAL, END]
                    .iter()
                    .any(|magic| magic.starts_with(&prefix[..count])))
        {
            Error::Truncated
        } else {
            Error::InvalidData
        }
        .into());
    };
    if end != input.len {
        return Err(Error::Trailing.into());
    }
    if !single_disk {
        return Err(Error::Unsupported.into());
    }
    bound(comment, END_COMMENT_LIMIT, "ZIP EOCD 注释")?;
    bound(
        directory.end - directory.start,
        CENTRAL_LIMIT,
        "ZIP 中央目录",
    )?;
    bound(directory.count, MAX_ENTRIES, "归档条目数")?;
    Ok(directory)
}

impl Directory {
    /// 候选的全部中央记录必须精确填满区间，注释中的伪签名不能充当边界。
    fn matches_records<C>(
        &self,
        input: &mut Input<'_>,
        call: &mut Call<'_, '_, C>,
    ) -> Result<bool, C> {
        let mut cursor = self.start;
        for _ in 0..self.count {
            if self.end - cursor < CENTRAL_SIZE {
                return Ok(false);
            }
            let header = input.fixed::<CENTRAL_SIZE, _>(cursor, call)?;
            if header[..4] != CENTRAL {
                return Ok(false);
            }
            let variable = word(&header, 28) + word(&header, 30) + word(&header, 32);
            cursor += CENTRAL_SIZE + variable;
            if cursor > self.end {
                return Ok(false);
            }
            call.node()?;
        }
        Ok(cursor == self.end)
    }
}

/// 按中央目录顺序验证记录，另行核对本地物理顺序。
pub(super) fn scan<'m, C>(
    input: &mut Input<'_>,
    call: &mut Call<'_, 'm, C>,
) -> Result<Buffer<'m, Entry<'m>>, C> {
    let directory = find_directory(input, call)?;
    let mut entries = Buffer::with_capacity(call.memory, directory.count)?;
    let mut locals = Buffer::with_capacity(call.memory, directory.count)?;
    let mut names = NameBytes::default();
    let mut extras = 0;
    let mut cursor = directory.start;
    let mut raw = [0; MAX_NAME];
    for _ in 0..directory.count {
        cursor = within(cursor, CENTRAL_SIZE, directory.end)?;
        let central = input.fixed::<CENTRAL_SIZE, _>(cursor - CENTRAL_SIZE, call)?;
        if central[..4] != CENTRAL {
            return Err(Error::InvalidData.into());
        }
        let fields = MemberFields::read(&central, 16)?;
        let flags = word(&central, 8) as u16;
        let method = method(word(&central, 10), flags, word(&central, 6))?;
        let local = long(&central, 42) as usize;
        if word(&central, 34) != 0 || local == u32::MAX as usize {
            return Err(Error::Unsupported.into());
        }
        let name_len = word(&central, 28);
        let extra_len = word(&central, 30);
        let comment_len = word(&central, 32);
        let extra = within(cursor, name_len, directory.end)?;
        cursor = within(extra, extra_len + comment_len, directory.end)?;
        bound(name_len, MAX_NAME, "归档名称字节")?;
        bound(comment_len, COMMENT_LIMIT, "ZIP 条目注释")?;
        check_extra(input, extra, extra_len, &mut extras, call)?;
        let raw = &mut raw[..name_len];
        input.read(extra - name_len, raw, call)?;
        let directory_entry = directory_entry(&central, raw.ends_with(b"/"), method, fields)?;
        let mut record = LocalRecord {
            offset: local,
            flags,
            method,
            fields,
            data: 0,
        };
        record.check(input, raw, directory.start, &mut extras, call)?;
        let name = names.parse(raw, directory_entry, call)?;
        entries.push(Entry {
            name,
            payload: Payload {
                offset: record.data,
                plain: fields.plain as usize,
                packed: fields.packed as usize,
                method,
                crc: Some(fields.crc),
            },
        })?;
        locals.push(record)?;
        call.node()?;
    }
    if cursor != directory.end {
        return Err(Error::InvalidData.into());
    }
    check_layout(input, &locals, directory.start, call)?;
    Ok(entries)
}

/// 校验容器内区间末端，以便安全访问变长字段。
fn within(offset: usize, length: usize, limit: usize) -> RuntimeResult<usize> {
    offset
        .checked_add(length)
        .filter(|end| *end <= limit)
        .ok_or_else(|| Error::InvalidData.into())
}

/// 仅接纳经典版本、允许的标志和 Store 或 Deflate。
fn method(code: usize, flags: u16, needed: usize) -> RuntimeResult<Method> {
    let method = match code {
        0 => Method::Store,
        8 => Method::Deflate,
        _ => return Err(Error::Unsupported.into()),
    };
    let allowed = FLAG_UTF8
        | FLAG_DESCRIPTOR
        | if method == Method::Deflate {
            FLAGS_DEFLATE_OPTIONS
        } else {
            0
        };
    if flags & !allowed != 0 || needed > 20 {
        return Err(Error::Unsupported.into());
    }
    if needed < 10 {
        return Err(Error::InvalidData.into());
    }
    Ok(method)
}

#[derive(Clone, Copy, PartialEq, Eq)]
/// 中央、本地和数据描述符的三项共同字段。
struct MemberFields {
    crc: u32,
    packed: u32,
    plain: u32,
}

impl MemberFields {
    const ZERO: Self = Self {
        crc: 0,
        packed: 0,
        plain: 0,
    };

    /// 读取 CRC 与经典压缩及展开长度并拒绝 Zip64 哨兵。
    fn read(bytes: &[u8], offset: usize) -> RuntimeResult<Self> {
        let fields = Self {
            crc: long(bytes, offset),
            packed: long(bytes, offset + 4),
            plain: long(bytes, offset + 8),
        };
        if fields.packed == u32::MAX || fields.plain == u32::MAX {
            return Err(Error::Unsupported.into());
        }
        Ok(fields)
    }

    /// 以固定小端顺序组装本地回填与中央目录字段。
    fn encode(self) -> [u8; 12] {
        let mut bytes = [0; 12];
        put_long(&mut bytes, 0, self.crc);
        put_long(&mut bytes, 4, self.packed);
        put_long(&mut bytes, 8, self.plain);
        bytes
    }
}

/// 联合外部属性、创建者及尾部斜杠确定普通文件或目录。
fn directory_entry(
    header: &[u8],
    slash: bool,
    method: Method,
    fields: MemberFields,
) -> RuntimeResult<bool> {
    let attributes = long(header, 38);
    let dos = attributes & 0xffff;
    let mode = (attributes >> 16) & 0xf000;
    if dos & (0x08 | 0x400) != 0 {
        return Err(Error::Unsupported.into());
    }
    match header[5] {
        3 if matches!(mode, 0 | 0x4000 | 0x8000) => {}
        0 if matches!(mode, 0 | 0x4000 | 0x8000) => {}
        0 | 3 => return Err(Error::Unsupported.into()),
        _ if attributes == 0 => {}
        _ => return Err(Error::Unsupported.into()),
    }
    let directory = mode == 0x4000 || dos & 0x10 != 0;
    if (directory && !slash) || (slash && mode == 0x8000) {
        return Err(Error::InvalidData.into());
    }
    if slash && (method != Method::Store || fields != MemberFields::ZERO) {
        return Err(Error::Unsupported.into());
    }
    if method == Method::Store && fields.packed != fields.plain {
        return Err(Error::InvalidData.into());
    }
    Ok(slash)
}

/// 限制额外字段字节和数量，并检查每个 TLV 是否可忽略。
fn check_extra<C>(
    input: &mut Input<'_>,
    offset: usize,
    size: usize,
    total: &mut usize,
    call: &mut Call<'_, '_, C>,
) -> Result<(), C> {
    bound(size, EXTRA_LIMIT, "ZIP 头额外字段字节")?;
    *total = add(*total, size, EXTRA_TOTAL_LIMIT, "ZIP 累计额外字段字节")?;
    let mut bytes = [0; EXTRA_LIMIT];
    let mut rest = &mut bytes[..size];
    input.read(offset, rest, call)?;
    let mut count = 0;
    while !rest.is_empty() {
        count += 1;
        bound(count, EXTRA_FIELDS_LIMIT, "ZIP 头额外字段数")?;
        if rest.len() < 4 {
            return Err(Error::InvalidData.into());
        }
        let id = word(rest, 0);
        let end = within(4, word(rest, 2), rest.len())?;
        if id != 0x5455 {
            return Err(Error::Unsupported.into());
        }
        rest = &mut rest[end..];
        call.node()?;
    }
    Ok(())
}

/// 待交叉核对的本地记录描述及压缩数据位置。
struct LocalRecord {
    offset: usize,
    flags: u16,
    fields: MemberFields,
    method: Method,
    data: usize,
}

impl LocalRecord {
    /// 对照中央元数据核对固定本地头、原始名称和附加字段。
    fn check<C>(
        &mut self,
        input: &mut Input<'_>,
        raw: &[u8],
        limit: usize,
        extras: &mut usize,
        call: &mut Call<'_, '_, C>,
    ) -> Result<(), C> {
        let name_at = within(self.offset, LOCAL_SIZE, limit)?;
        let local = input.fixed::<LOCAL_SIZE, _>(self.offset, call)?;
        if local[..4] != LOCAL {
            return Err(Error::InvalidData.into());
        }
        let flags = word(&local, 6) as u16;
        if method(word(&local, 8), flags, word(&local, 4))? != self.method || flags != self.flags {
            return Err(Error::InvalidData.into());
        }
        let actual = MemberFields::read(&local, 14)?;
        let expected = if self.flags & FLAG_DESCRIPTOR == 0 {
            self.fields
        } else {
            MemberFields::ZERO
        };
        let local_name_len = word(&local, 26);
        if actual != expected || local_name_len != raw.len() {
            return Err(Error::InvalidData.into());
        }
        let extra_at = within(name_at, local_name_len, limit)?;
        let extra_size = word(&local, 28);
        self.data = within(extra_at, extra_size, limit)?;
        within(self.data, self.fields.packed as usize, limit)?;
        check_extra(input, extra_at, extra_size, extras, call)?;
        let mut name = [0; MAX_NAME];
        input.read(name_at, &mut name[..local_name_len], call)?;
        if name[..local_name_len] != *raw {
            return Err(Error::InvalidData.into());
        }
        Ok(())
    }

    /// 用下一记录位置确定描述符变体，拒绝余留空洞。
    fn check_end<C>(
        &self,
        input: &mut Input<'_>,
        next: usize,
        call: &mut Call<'_, '_, C>,
    ) -> Result<(), C> {
        let end = within(self.data, self.fields.packed as usize, next)?;
        if self.flags & FLAG_DESCRIPTOR == 0 {
            if end != next {
                return Err(Error::InvalidData.into());
            }
        } else {
            let descriptor = match next - end {
                12 => input.fixed::<12, _>(end, call)?,
                16 if input.fixed::<4, _>(end, call)? == DESCRIPTOR => {
                    input.fixed::<12, _>(end + 4, call)?
                }
                _ => return Err(Error::InvalidData.into()),
            };
            if MemberFields::read(&descriptor, 0)? != self.fields {
                return Err(Error::InvalidData.into());
            }
        }
        Ok(())
    }
}

/// 按物理偏移核对本地记录从零到中央目录完整覆盖。
fn check_layout<C>(
    input: &mut Input<'_>,
    locals: &[LocalRecord],
    central: usize,
    call: &mut Call<'_, '_, C>,
) -> Result<(), C> {
    let order = sorted_indices(locals.len(), call, |left, right, _| {
        Ok(locals[left].offset.cmp(&locals[right].offset))
    })?;
    if order.first().map_or(central, |&i| locals[i].offset) != 0 {
        return Err(Error::InvalidData.into());
    }
    for (position, &index) in order.iter().enumerate() {
        let next = order
            .get(position + 1)
            .map_or(central, |&i| locals[i].offset);
        locals[index].check_end(input, next, call)?;
        call.node()?;
    }
    Ok(())
}

/// 读取已经检查范围的 ZIP 16 位小端字段。
fn word(bytes: &[u8], at: usize) -> usize {
    u16::from_le_bytes([bytes[at], bytes[at + 1]]) as usize
}

/// 读取已经检查范围的 ZIP 32 位小端字段。
fn long(bytes: &[u8], at: usize) -> u32 {
    u32::from_le_bytes(bytes[at..at + 4].try_into().expect("ZIP 固定字段"))
}

/// 存放 16 位小端 ZIP 固定字段。
fn put_word(bytes: &mut [u8], at: usize, value: u16) {
    bytes[at..at + 2].copy_from_slice(&value.to_le_bytes());
}

/// 存放 32 位小端 ZIP 固定字段。
fn put_long(bytes: &mut [u8], at: usize, value: u32) {
    bytes[at..at + 4].copy_from_slice(&value.to_le_bytes());
}

/// 为中央目录保留写出的本地头位置与实测负载信息。
pub(super) struct Written {
    offset: u32,
    method: Method,
    fields: MemberFields,
}

/// 写出本地头和成员负载，回填长度与 CRC。
pub(super) fn append<'m, C>(
    name: &Name<'_>,
    method: Method,
    input: &mut Input<'_>,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<Written, C> {
    let method = if name.directory {
        Method::Store
    } else {
        method
    };
    let mut header = [0; LOCAL_SIZE];
    header[..4].copy_from_slice(&LOCAL);
    set_common(&mut header[4..], name, method);
    let offset = output.len;
    output.append(&header, call)?;
    output.append(name.text().as_bytes(), call)?;
    let start = output.len;
    let crc = match method {
        Method::Store => codec::copy_stored(input, 0, input.len, output, call, true)?,
        Method::Deflate => codec::deflate(input, output, call)?,
    };
    let packed = output.len - start;
    codec::validate_ratio(method, input.len, packed)?;
    let fields = MemberFields {
        crc,
        packed: packed as u32,
        plain: input.len as u32,
    };
    output.patch(offset + 14, &fields.encode(), call)?;
    Ok(Written {
        offset: offset as u32,
        method,
        fields,
    })
}

// version needed, flags, method, DOS date/time, CRC/sizes, name length.
// Local and central headers share this layout starting at distinct offsets.
/// 按本地头与中央头共享的位置写入固定日期和标志。
fn set_common(bytes: &mut [u8], name: &Name<'_>, method: Method) {
    put_word(bytes, 0, 20);
    put_word(bytes, 2, FLAG_UTF8);
    put_word(bytes, 4, if method == Method::Store { 0 } else { 8 });
    put_word(bytes, 8, 0x21);
    put_word(bytes, 22, name.text().len() as u16);
}

/// 按写入序生成中央目录及单卷经典 EOCD。
pub(super) fn close<'a, 'm, C>(
    members: impl Iterator<Item = (&'a Name<'m>, &'a Written)>,
    output: &mut Output<'_, 'm>,
    call: &mut Call<'_, 'm, C>,
) -> Result<(), C>
where
    'm: 'a,
{
    let start = output.len;
    let mut count = 0;
    for (name, written) in members {
        bound(
            output.len - start + CENTRAL_SIZE + name.text().len(),
            CENTRAL_LIMIT,
            "ZIP 中央目录",
        )?;
        let mut header = [0; CENTRAL_SIZE];
        header[..4].copy_from_slice(&CENTRAL);
        put_word(&mut header, 4, (3 << 8) | 20);
        set_common(&mut header[6..], name, written.method);
        header[16..28].copy_from_slice(&written.fields.encode());
        put_long(
            &mut header,
            38,
            if name.directory {
                (0o040755 << 16) | 0x10
            } else {
                0o100644 << 16
            },
        );
        put_long(&mut header, 42, written.offset);
        output.append(&header, call)?;
        output.append(name.text().as_bytes(), call)?;
        count += 1;
        call.node()?;
    }
    let mut end = [0; END_SIZE];
    end[..4].copy_from_slice(&END);
    put_word(&mut end, 8, count);
    put_word(&mut end, 10, count);
    put_long(&mut end, 12, (output.len - start) as u32);
    put_long(&mut end, 16, start as u32);
    output.append(&end, call)
}
