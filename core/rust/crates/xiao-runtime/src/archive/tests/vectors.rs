//! 直接构造经典 ZIP 记录，可独立控制元数据、负载及各字段长度。

use std::io::{Cursor, Seek, SeekFrom, Write};

/// 一个测试成员，空洞用于快速构造只枚举的稀疏文件夹具。
pub(super) struct Member<'a> {
    /// 条目原始名称字节。
    pub name: &'a [u8],
    /// 写入的压缩或原文负载字节。
    pub payload: &'a [u8],
    /// 本地记录后的稀疏空洞字节数。
    pub hole: usize,
    /// 声明展开长度。
    pub plain: usize,
    /// 声明 CRC32。
    pub crc: u32,
    /// ZIP 方法编号。
    pub method: u16,
    /// 本地记录额外字段。
    pub local_extra: &'a [u8],
    /// 中央目录额外字段。
    pub central_extra: &'a [u8],
    /// 中央目录条目注释。
    pub comment: &'a [u8],
}

impl<'a> Member<'a> {
    /// 默认条目为无额外字段的空 Store 文件或目录。
    pub fn empty(name: &'a [u8]) -> Self {
        Self {
            name,
            payload: b"",
            hole: 0,
            plain: 0,
            crc: 0,
            method: 0,
            local_extra: b"",
            central_extra: b"",
            comment: b"",
        }
    }

    /// 写入 raw Deflate 与独立的 CRC 和展开声明。
    pub fn deflate(name: &'a [u8], payload: &'a [u8], plain: usize, crc: u32) -> Self {
        Self {
            method: 8,
            payload,
            plain,
            crc,
            ..Self::empty(name)
        }
    }

    /// 设置 Store 的原始负载和相符的 CRC。
    pub fn store(name: &'a [u8], payload: &'a [u8]) -> Self {
        Self {
            payload,
            plain: payload.len(),
            crc: crc32fast::hash(payload),
            ..Self::empty(name)
        }
    }
}

/// 写入 u16 字段。
fn word(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 2].copy_from_slice(&u16::try_from(value).unwrap().to_le_bytes());
}

/// 写入 u32 字段。
pub(super) fn long(bytes: &mut [u8], at: usize, value: usize) {
    bytes[at..at + 4].copy_from_slice(&u32::try_from(value).unwrap().to_le_bytes());
}

/// 读取用于变异定位的 ZIP u32 字段。
pub(super) fn read_long(bytes: &[u8], at: usize) -> usize {
    u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap()) as usize
}

/// 在空输出上按规范记录布局写出独立测试输入。
pub(super) fn zip_into(output: &mut (impl Write + Seek), members: &[Member<'_>], comment: &[u8]) {
    let mut offsets = Vec::with_capacity(members.len());
    for member in members {
        offsets.push(output.stream_position().unwrap() as usize);
        let mut header = [0; 30];
        header[..4].copy_from_slice(b"PK\x03\x04");
        fields(&mut header[4..], member);
        word(&mut header, 28, member.local_extra.len());
        output.write_all(&header).unwrap();
        output.write_all(member.name).unwrap();
        output.write_all(member.local_extra).unwrap();
        output.write_all(member.payload).unwrap();
        output.seek(SeekFrom::Current(member.hole as i64)).unwrap();
    }
    let start = output.stream_position().unwrap() as usize;
    for (member, offset) in members.iter().zip(offsets) {
        let mut header = [0; 46];
        header[..4].copy_from_slice(b"PK\x01\x02");
        word(&mut header, 4, 3 << 8 | 20);
        fields(&mut header[6..], member);
        word(&mut header, 30, member.central_extra.len());
        word(&mut header, 32, member.comment.len());
        let mode = if member.name.ends_with(b"/") {
            0o40755
        } else {
            0o100644
        };
        long(&mut header, 38, mode << 16);
        long(&mut header, 42, offset);
        output.write_all(&header).unwrap();
        output.write_all(member.name).unwrap();
        output.write_all(member.central_extra).unwrap();
        output.write_all(member.comment).unwrap();
    }
    let end = output.stream_position().unwrap() as usize;
    let mut header = [0; 22];
    header[..4].copy_from_slice(b"PK\x05\x06");
    word(&mut header, 8, members.len());
    word(&mut header, 10, members.len());
    long(&mut header, 12, end - start);
    long(&mut header, 16, start);
    word(&mut header, 20, comment.len());
    output.write_all(&header).unwrap();
    output.write_all(comment).unwrap();
}

/// ZIP 本地与中央定长字段共用的布局。
fn fields(header: &mut [u8], member: &Member<'_>) {
    word(header, 0, 20);
    word(header, 2, 1 << 11);
    word(header, 4, usize::from(member.method));
    word(header, 8, 0x21);
    long(header, 10, member.crc as usize);
    long(header, 14, member.payload.len() + member.hole);
    long(header, 18, member.plain);
    word(header, 22, member.name.len());
}

/// 构造可直接传给字节 API 的测试输入。
pub(super) fn zip(members: &[Member<'_>], comment: &[u8]) -> Vec<u8> {
    let mut output = Cursor::new(Vec::new());
    zip_into(&mut output, members, comment);
    output.into_inner()
}

/// 单个允许忽略的 ZIP 时间戳 TLV。
pub(super) fn extra(size: usize) -> Vec<u8> {
    let mut field = vec![0; size];
    word(&mut field, 0, 0x5455);
    word(&mut field, 2, size - 4);
    field
}

/// 生成指定总长的合法名称，编号放在首段以免长公共前缀放大排序成本。
pub(super) fn long_name(prefix: &str, size: usize) -> String {
    let mut name = prefix.to_owned();
    while name.len() < size {
        let part = (size - name.len() - 1).min(255);
        name.push('/');
        name.push_str(&"n".repeat(part));
    }
    name
}
