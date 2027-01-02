//! 严格 RESP2 子集。按命令形状解码，不构造递归的通用值树。

use std::io::Write;
use xiao_runtime::RuntimeResult;
use xiao_runtime::component_support::values::{Failure, Result};
use xiao_runtime_db::{Budget, CHECK_BYTES, DbRequest, Driver, Error, Memory, check_request};
use zeroize::Zeroizing;

/// 单条命令允许携带的参数个数上限。
pub(crate) const MAX_ARGUMENTS: usize = 3;
/// Maximum elements of a single RESP2 array, even if a command expects fewer.
const MAX_ELEMENTS: usize = 1024;
/// 一个 RESP bulk 字符串允许承载的最大字节数。
pub(crate) const MAX_BULK: usize = 64 * 1024;
/// 完整编码请求帧的大小上限，包含帧头和行终止符。
pub(crate) const MAX_REQUEST: usize = 72 * 1024;
/// 单个响应允许读取的线格式字节数上限。
pub(crate) const MAX_RESPONSE: usize = 256 * 1024;

/// 输入验证后只保留受支持的响应契约。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Shape {
    Pong,
    Ok,
    Bulk,
    Many(usize),
    Integer,
    Ttl,
    Count(usize),
}

/// 已验证的单次请求。
pub(crate) struct Command {
    pub(crate) frame: Zeroizing<Vec<u8>>,
    pub(crate) shape: Shape,
    pub(crate) writes: bool,
    _memory: Memory,
}

impl Command {
    /// 验证命令名、参数个数及内容约束，并确定允许的响应形状。
    pub(crate) fn shape(verb: &str, count: usize) -> xiao_runtime_db::Result<Shape> {
        if count > MAX_ARGUMENTS || verb.len() > 16 {
            return Err(Error::LimitExceeded);
        }
        Ok(match (verb, count) {
            ("PING", 0) => Shape::Pong,
            ("GET", 1) => Shape::Bulk,
            ("SET", 2) => Shape::Ok,
            ("MGET", 1..) => Shape::Many(count),
            ("DEL" | "EXISTS", 1..) => Shape::Count(count),
            ("INCR", 1) => Shape::Integer,
            ("TTL", 1) => Shape::Ttl,
            ("EXPIRE", 2) => Shape::Count(1),
            ("PING" | "GET" | "SET" | "MGET" | "DEL" | "EXISTS" | "INCR" | "TTL" | "EXPIRE", _) => {
                return Err(Error::Config);
            }
            _ => return Err(Error::Unsupported),
        })
    }

    /// Validate the encoded data before reserving the outbound frame.
    pub(crate) fn new<C>(
        verb: &str,
        args: &[&[u8]],
        request: &DbRequest,
        budget: &mut Budget<'_, Failure<C>>,
    ) -> Result<Self, C> {
        let count = args.len();
        let shape = Self::shape(verb, count)?;
        let keys = if matches!(verb, "SET" | "EXPIRE") {
            1
        } else {
            count
        };
        for key in &args[..keys] {
            if key.is_empty() {
                return Err(Error::Config.into());
            }
            if key.len() > 1024 {
                return Err(Error::LimitExceeded.into());
            }
        }
        if verb == "EXPIRE" && !matches!(decimal(args[1]), Some(1..=2_147_483_647)) {
            return Err(Error::Config.into());
        }
        let writes = matches!(verb, "SET" | "DEL" | "INCR" | "EXPIRE");
        Self::encode(verb, args, shape, writes, request, budget)
    }

    /// The only authority to encode AUTH belongs to the TLS startup sequence.
    pub(crate) fn auth<C>(
        user: Option<&[u8]>,
        password: &[u8],
        request: &DbRequest,
        budget: &mut Budget<'_, Failure<C>>,
    ) -> Result<Self, C> {
        let args = [user.unwrap_or_default(), password];
        Self::encode(
            "AUTH",
            &args[usize::from(user.is_none())..],
            Shape::Ok,
            false,
            request,
            budget,
        )
    }

    /// 按已验证的命令和参数计算帧大小并写入一个 RESP2 数组帧。
    fn encode<C>(
        verb: &str,
        args: &[&[u8]],
        shape: Shape,
        writes: bool,
        request: &DbRequest,
        budget: &mut Budget<'_, Failure<C>>,
    ) -> Result<Self, C> {
        /// 计算带类型字节、十进制长度和 CRLF 的协议头大小。
        fn header(len: usize) -> usize {
            4 + len.max(1).ilog10() as usize
        }
        let count = args.len() + 1;
        let items = std::iter::once(verb.as_bytes()).chain(args.iter().copied());
        let mut size = header(count);
        let mut lengths = [0; MAX_ARGUMENTS];
        for (length, item) in lengths.iter_mut().zip(args) {
            if item.len() > MAX_BULK {
                return Err(Error::LimitExceeded.into());
            }
            *length = item.len();
        }
        for item in items.clone() {
            size = size
                .checked_add(header(item.len()) + item.len() + 2)
                .ok_or(Error::LimitExceeded)?;
        }
        if size > MAX_REQUEST {
            return Err(Error::LimitExceeded.into());
        }
        check_request(&lengths[..args.len()], size).map_err(|_| Error::LimitExceeded)?;
        budget.check()?;
        let mut memory = request.memory(Driver::Redis);
        let mut frame = Zeroizing::new(Vec::new());
        memory.reserve_vec(&mut frame, size)?;
        write!(*frame, "*{count}\r\n").map_err(|_| Error::LimitExceeded)?;
        for item in items {
            write!(*frame, "${}\r\n", item.len()).map_err(|_| Error::LimitExceeded)?;
            for chunk in item.chunks(CHECK_BYTES) {
                budget.check()?;
                frame.extend_from_slice(chunk);
            }
            frame.extend_from_slice(b"\r\n");
        }
        budget.check()?;
        Ok(Self {
            frame,
            shape,
            writes,
            _memory: memory,
        })
    }
}

/// 解析长度受限、格式规范且适合有符号 64 位整数的十进制字段。
fn decimal(line: &[u8]) -> Option<i64> {
    if line.len() > 20
        || line.starts_with(b"+")
        || line.starts_with(b"-0")
        || (line.starts_with(b"0") && line.len() > 1)
    {
        return None;
    }
    std::str::from_utf8(line).ok()?.parse().ok()
}

/// 不提供 Debug/Display，服务端值只能通过显式访问器读取。
pub(crate) enum Item {
    Nil,
    Bytes(Vec<u8>),
    Int(i64),
}

impl Item {
    /// 返回结果项的稳定种类名称，区分 nil、字节与整数。
    pub(crate) fn kind(&self) -> &'static str {
        match self {
            Self::Nil => "nil",
            Self::Bytes(_) => "bytes",
            Self::Int(_) => "int",
        }
    }
}

/// 解码完成的响应，携带已拥有的结果项或分类后的服务端拒绝。
pub(crate) enum Reply {
    Items(Response),
    Rejected(Error),
}

/// A detached snapshot with its storage charged until the result is destroyed.
pub(crate) struct Response {
    pub(crate) items: Vec<Item>,
    _memory: Memory,
}

impl Response {
    /// Measure dynamic storage for the owning Xiao slot in addition to the DB ledger.
    pub(crate) fn owned_bytes(&self) -> usize {
        self.items.capacity() * size_of::<Item>()
            + self
                .items
                .iter()
                .map(|item| match item {
                    Item::Bytes(bytes) => bytes.capacity(),
                    Item::Nil | Item::Int(_) => 0,
                })
                .sum::<usize>()
    }
}

/// 精确消费一帧，按已验证长度预约。调用者负责检查 socket 上的额外数据。
pub(crate) fn decode<C>(
    shape: Shape,
    limit: usize,
    request: &DbRequest,
    read: impl FnMut(&mut [u8]) -> Result<usize, C>,
) -> Result<Reply, C> {
    let mut input = Input {
        read,
        total: 0,
        limit: limit.min(MAX_RESPONSE),
    };
    let prefix = input.byte()?;
    if prefix == b'-' {
        let mut line = [0; 1021];
        return Ok(Reply::Rejected(server_error(input.line(&mut line)?)?));
    }
    let mut memory = request.memory(Driver::Redis);
    let mut items = Vec::new();
    if !matches!(shape, Shape::Many(_)) {
        memory.reserve_vec(&mut items, 1)?;
    }
    match (prefix, shape) {
        (b'+', Shape::Ok | Shape::Pong) => {
            let mut buffer = [0; 1021];
            let line = input.line(&mut buffer)?;
            let expected: &[u8] = if shape == Shape::Pong { b"PONG" } else { b"OK" };
            if line != expected {
                return Err(Error::Protocol.into());
            }
            let mut bytes = Vec::new();
            memory.reserve_vec(&mut bytes, line.len())?;
            bytes.extend_from_slice(line);
            items.push(Item::Bytes(bytes));
        }
        (b':', Shape::Integer | Shape::Ttl | Shape::Count(_)) => {
            let n = input.number()?;
            if (shape == Shape::Ttl && n < -2)
                || matches!(shape, Shape::Count(max) if !(0..=max as i64).contains(&n))
            {
                return Err(Error::Protocol.into());
            }
            items.push(Item::Int(n));
        }
        (b'$', Shape::Bulk) => items.push(input.bulk(&mut memory)?),
        (b'*', Shape::Many(n)) => {
            let count = input.number()?;
            if count > MAX_ELEMENTS as i64 {
                return Err(Error::LimitExceeded.into());
            }
            if count != n as i64 {
                return Err(Error::Protocol.into());
            }
            memory.reserve_vec(&mut items, n)?;
            for _ in 0..n {
                if input.byte()? != b'$' {
                    return Err(Error::Protocol.into());
                }
                items.push(input.bulk(&mut memory)?);
            }
        }
        _ => return Err(Error::Protocol.into()),
    }
    Ok(Reply::Items(Response {
        items,
        _memory: memory,
    }))
}

/// 校验服务端错误类别字段并映射到静态诊断。
fn server_error(line: &[u8]) -> RuntimeResult<Error> {
    let word = line.split(|&b| b == b' ').next().unwrap_or_default();
    if word.is_empty()
        || word.len() > 32
        || !word
            .iter()
            .all(|b| b.is_ascii_uppercase() || b.is_ascii_digit() || *b == b'_')
    {
        return Err(Error::Protocol.into());
    }
    Ok(match word {
        b"NOAUTH" | b"WRONGPASS" => Error::Auth,
        b"NOPERM" => Error::AccessDenied,
        b"MOVED" | b"ASK" => Error::Redirect,
        b"WRONGTYPE" => Error::WrongType,
        _ => Error::Server,
    })
}

/// 带总读取预算的 RESP 输入适配器。
struct Input<F> {
    read: F,
    total: usize,
    limit: usize,
}

impl<C, F: FnMut(&mut [u8]) -> Result<usize, C>> Input<F> {
    /// 按累计输入预算读取下一个协议字节。
    fn byte(&mut self) -> Result<u8, C> {
        let mut byte = [0];
        self.read_exact(&mut byte)?;
        Ok(byte[0])
    }

    /// 预检总响应预算后填满目标缓冲区，并记录已消费字节数。
    fn read_exact(&mut self, mut output: &mut [u8]) -> Result<(), C> {
        let end = self
            .total
            .checked_add(output.len())
            .ok_or(Error::LimitExceeded)?;
        if end > self.limit {
            return Err(Error::LimitExceeded.into());
        }
        while !output.is_empty() {
            let count = (self.read)(output)?;
            if count == 0 {
                return Err(Error::Io.into());
            }
            if count > output.len() {
                return Err(Error::Protocol.into());
            }
            self.total += count;
            output = &mut output[count..];
        }
        Ok(())
    }

    /// 在分配或读取下一段前检查它是否能容纳在剩余响应预算内。
    fn ensure_fits(&self, additional: usize) -> RuntimeResult<()> {
        if self
            .total
            .checked_add(additional)
            .is_none_or(|end| end > self.limit)
        {
            return Err(Error::LimitExceeded.into());
        }
        Ok(())
    }

    /// 在固定缓冲区内读取一行，要求以 CRLF 结束。
    fn line<'a>(&mut self, line: &'a mut [u8]) -> Result<&'a [u8], C> {
        let mut len = 0;
        loop {
            match self.byte()? {
                b'\r' if self.byte()? == b'\n' => return Ok(&line[..len]),
                b'\r' | b'\n' => return Err(Error::Protocol.into()),
                _ if len == line.len() => return Err(Error::LimitExceeded.into()),
                byte => {
                    line[len] = byte;
                    len += 1;
                }
            }
        }
    }

    /// 读取并解析 RESP 长度或整数的规范十进制行。
    fn number(&mut self) -> Result<i64, C> {
        decimal(self.line(&mut [0; 21])?).ok_or_else(|| Error::Protocol.into())
    }

    /// 按长度与响应预算读取 bulk 内容，并将协议中的 nil 长度转换为 nil 项。
    fn bulk(&mut self, memory: &mut Memory) -> Result<Item, C> {
        let len = self.number()?;
        if len == -1 {
            return Ok(Item::Nil);
        }
        let len = usize::try_from(len).map_err(|_| Error::Protocol)?;
        if len > MAX_BULK {
            return Err(Error::LimitExceeded.into());
        }
        self.ensure_fits(len.checked_add(2).ok_or(Error::LimitExceeded)?)?;
        let mut bytes = Vec::new();
        let mut buffer = [0; CHECK_BYTES];
        while bytes.len() < len {
            let chunk_len = (len - bytes.len()).min(buffer.len());
            let chunk = &mut buffer[..chunk_len];
            self.read_exact(chunk)?;
            let needed = bytes.len() + chunk_len;
            if needed > bytes.capacity() {
                let capacity = needed.max(bytes.capacity() * 2).min(len);
                memory.reserve_vec(&mut bytes, capacity)?;
            }
            bytes.extend_from_slice(chunk);
        }
        if self.byte()? != b'\r' || self.byte()? != b'\n' {
            return Err(Error::Protocol.into());
        }
        Ok(Item::Bytes(bytes))
    }
}

#[cfg(test)]
/// 校验 RESP2 编解码、分片读取及各种资源边界。
mod tests {
    use std::io::{Cursor, Read};

    use super::*;
    use xiao_runtime_db::DbHost;

    fn command(verb: &str, args: &[Vec<u8>]) -> Result<Command, ()> {
        let db = DbHost::global().request(0).unwrap();
        let args: Vec<_> = args.iter().map(Vec::as_slice).collect();
        let mut check = || Ok(());
        Command::new(verb, &args, &db, &mut Budget::new(&mut check))
    }

    fn decode_test(
        shape: Shape,
        limit: usize,
        read: impl FnMut(&mut [u8]) -> Result<usize, ()>,
    ) -> Result<Reply, ()> {
        decode(shape, limit, &DbHost::global().request(0).unwrap(), read)
    }

    /// 构造命令编码测试需要的拥有型字节参数。
    fn bytes(value: &[u8]) -> Vec<u8> {
        value.to_vec()
    }

    /// 使用内存游标在默认响应预算内解码测试帧。
    fn decode_slice(wire: &[u8], shape: Shape) -> Result<Reply, ()> {
        let mut cursor = Cursor::new(wire);
        decode_test(shape, MAX_RESPONSE, |output| {
            Ok(cursor.read(output).unwrap())
        })
    }

    #[test]
    /// 校验允许的命令按 bulk 数组编码，同时拒绝越界或不支持的参数。
    fn encodes_only_validated_bulk_commands() {
        let ping = command("PING", &[]).unwrap();
        assert_eq!(ping.frame.as_slice(), b"*1\r\n$4\r\nPING\r\n");
        assert_eq!(ping.shape, Shape::Pong);

        let set = command("SET", &[bytes(b"k\0"), Vec::new()]).unwrap();
        assert_eq!(
            set.frame.as_slice(),
            b"*3\r\n$3\r\nSET\r\n$2\r\nk\0\r\n$0\r\n\r\n"
        );
        assert_eq!(set.shape, Shape::Ok);

        for (verb, args, shape) in [
            ("GET", vec![bytes(b"k")], Shape::Bulk),
            ("DEL", vec![bytes(b"k"), bytes(b"k2")], Shape::Count(2)),
            ("EXISTS", vec![bytes(b"k")], Shape::Count(1)),
            ("MGET", vec![bytes(b"k"), bytes(b"k2")], Shape::Many(2)),
            ("INCR", vec![bytes(b"k")], Shape::Integer),
            ("TTL", vec![bytes(b"k")], Shape::Ttl),
            (
                "EXPIRE",
                vec![bytes(b"k"), bytes(b"2147483647")],
                Shape::Count(1),
            ),
        ] {
            assert_eq!(command(verb, &args).unwrap().shape, shape);
        }

        for (verb, args) in [
            ("FLUSHALL", vec![]),
            ("AUTH", vec![bytes(b"synthetic")]),
            ("SELECT", vec![bytes(b"0")]),
            ("get", vec![bytes(b"key")]),
            ("GET", vec![]),
            ("SET", vec![bytes(b"key")]),
            ("INCR", vec![Vec::new()]),
            ("EXPIRE", vec![bytes(b"k"), bytes(b"0")]),
            ("EXPIRE", vec![bytes(b"k"), bytes(b"-1")]),
        ] {
            assert!(command(verb, &args).is_err(), "{verb}");
        }
        assert!(command("GET", &[Vec::new()]).is_err());
        assert!(command("GET", &[vec![b'k'; 1025]]).is_err());
        assert!(command("SET", &[bytes(b"k"), vec![0; MAX_BULK + 1]]).is_err());
    }

    #[test]
    /// 验证 nil、空串、带零字节内容和整数响应分别落到对应的结果类型。
    fn decodes_null_empty_binary_and_integer_shapes() {
        let values = [
            (b"$-1\r\n".as_slice(), Shape::Bulk, "nil"),
            (b"$0\r\n\r\n".as_slice(), Shape::Bulk, "bytes"),
            (b"$3\r\na\0b\r\n".as_slice(), Shape::Bulk, "bytes"),
            (b":-2\r\n".as_slice(), Shape::Ttl, "int"),
            (b":256\r\n".as_slice(), Shape::Count(256), "int"),
        ];
        for (wire, shape, kind) in values {
            let mut cursor = Cursor::new(wire);
            let Reply::Items(items) = decode_test(shape, MAX_RESPONSE, |output| {
                let count = output.len().min(1);
                Ok(cursor.read(&mut output[..count]).unwrap())
            })
            .unwrap() else {
                panic!("expected RESP data")
            };
            assert_eq!(items.items[0].kind(), kind);
        }

        let values = decode_slice(b"*3\r\n$-1\r\n$0\r\n\r\n$2\r\nx\0\r\n", Shape::Many(3));
        assert!(
            matches!(values, Ok(Reply::Items(items)) if matches!(items.items.as_slice(), [Item::Nil, Item::Bytes(empty), Item::Bytes(binary)] if empty.is_empty() && binary == b"x\0"))
        );
    }

    #[test]
    /// 以逐字节读入验证解码器恰好消费一个响应帧。
    fn fragmented_decoder_does_not_consume_the_next_reply() {
        let mut wire = Cursor::new(b"$1\r\nx\r\n$1\r\ny\r\n");
        let first = decode_test(Shape::Bulk, MAX_RESPONSE, |output| {
            let count = output.len().min(1);
            Ok(wire.read(&mut output[..count]).unwrap())
        })
        .unwrap();
        assert_eq!(wire.position(), 7);
        assert!(
            matches!(first, Reply::Items(items) if matches!(&items.items[0], Item::Bytes(value) if value == b"x"))
        );

        let second = decode_test(Shape::Bulk, MAX_RESPONSE, |output| {
            Ok(wire.read(output).unwrap())
        })
        .unwrap();
        assert!(
            matches!(second, Reply::Items(items) if matches!(&items.items[0], Item::Bytes(value) if value == b"y"))
        );
    }

    #[test]
    /// 检查 RESP3、嵌套、不规范终止符及形状不匹配的响应诊断。
    fn rejects_resp3_nested_malformed_and_wrong_shape_replies() {
        for (shape, wire, code) in [
            (Shape::Ok, b"+OK\n".as_slice(), "DB_PROTOCOL"),
            (Shape::Bulk, b"$-2\r\n".as_slice(), "DB_PROTOCOL"),
            (Shape::Bulk, b"$1\r\nx!".as_slice(), "DB_PROTOCOL"),
            (Shape::Bulk, b">1\r\n".as_slice(), "DB_PROTOCOL"),
            (Shape::Many(1), b"*1\r\n*0\r\n".as_slice(), "DB_PROTOCOL"),
            (Shape::Many(2), b"*2\r\n$1\r\na\r\n".as_slice(), "DB_IO"),
            (Shape::Count(1), b":999\r\n".as_slice(), "DB_PROTOCOL"),
            (
                Shape::Integer,
                b":9223372036854775808\r\n".as_slice(),
                "DB_PROTOCOL",
            ),
            (Shape::Bulk, b"$65537\r\n".as_slice(), "DB_LIMIT_EXCEEDED"),
            (Shape::Many(1), b"*1025\r\n".as_slice(), "DB_LIMIT_EXCEEDED"),
        ] {
            assert!(
                matches!(decode_slice(wire, shape), Err(Failure::Runtime(error)) if error.code() == code),
                "{shape:?} should report {code}"
            );
        }

        for (wire, error) in [
            (
                b"-WRONGTYPE secret payload\r\n".as_slice(),
                Error::WrongType,
            ),
            (b"-WRONGTYPEX secret payload\r\n".as_slice(), Error::Server),
            (b"-MOVED secret payload\r\n".as_slice(), Error::Redirect),
            (b"-NOAUTH secret payload\r\n".as_slice(), Error::Auth),
            (
                b"-NOPERM secret payload\r\n".as_slice(),
                Error::AccessDenied,
            ),
        ] {
            assert!(
                matches!(decode_slice(wire, Shape::Integer), Ok(Reply::Rejected(actual)) if actual == error)
            );
        }
    }

    #[test]
    /// 以固定种子覆盖畸形帧头、长度、数组项及各种 RESP 协议前缀。
    fn fixed_seed_malformed_frames_terminate_within_the_response_budget() {
        let mut state = 0x27db_2027_u32;
        for index in 0..1024 {
            let length = 1 + (index * 37) % 96;
            let mut payload = Vec::with_capacity(length);
            for _ in 0..length {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                payload.push(state as u8);
            }
            let header = format!("{}{}\r\n", '$', length);
            let (shape, wire, code) = match index % 6 {
                0 => (
                    Shape::Bulk,
                    [header.as_bytes(), &payload[..length - 1]].concat(),
                    "DB_IO",
                ),
                1 => (
                    Shape::Bulk,
                    [header.as_bytes(), &payload, b"\n\r"].concat(),
                    "DB_PROTOCOL",
                ),
                2 => (
                    Shape::Bulk,
                    format!("$0{length}\r\n").into_bytes(),
                    "DB_PROTOCOL",
                ),
                3 => (
                    Shape::Many(2),
                    [b"*2\r\n$-1\r\n*1\r\n".as_slice(), &payload].concat(),
                    "DB_PROTOCOL",
                ),
                4 => (
                    Shape::Integer,
                    format!(":92233720368547758{}\r\n", 100 + length).into_bytes(),
                    "DB_PROTOCOL",
                ),
                _ => (
                    Shape::Pong,
                    [b">1\r\n".as_slice(), &payload].concat(),
                    "DB_PROTOCOL",
                ),
            };
            let mut cursor = Cursor::new(wire);
            let result = decode_test(shape, MAX_RESPONSE, |output| {
                let count = output.len().min(1 + length % 11);
                Ok(cursor.read(&mut output[..count]).unwrap())
            });
            assert!(
                matches!(result, Err(Failure::Runtime(error)) if error.code() == code),
                "seed=0x27db2027 sample={index} expected={code}"
            );
        }
    }

    #[test]
    /// 验证累计预算不足时在读取下一个 bulk 载荷前拒绝。
    fn total_response_limit_rejects_before_consuming_another_bulk_body() {
        let mut wire = b"*4\r\n".to_vec();
        for _ in 0..3 {
            wire.extend_from_slice(b"$65536\r\n");
            wire.resize(wire.len() + MAX_BULK, 0);
            wire.extend_from_slice(b"\r\n");
        }
        wire.extend_from_slice(b"$65536\r\n");
        assert!(
            matches!(decode_slice(&wire, Shape::Many(4)), Err(Failure::Runtime(error)) if error.code() == "DB_LIMIT_EXCEEDED")
        );
    }

    #[test]
    /// 覆盖 bulk 字段的精确大小边界和半帧 EOF。
    fn bulk_size_boundary_and_truncated_body() {
        for len in [MAX_BULK - 1, MAX_BULK] {
            let mut wire = format!("${len}\r\n").into_bytes();
            wire.resize(wire.len() + len, 0xff);
            wire.extend_from_slice(b"\r\n");
            assert!(
                matches!(decode_slice(&wire, Shape::Bulk), Ok(Reply::Items(items))
                if matches!(&items.items[0], Item::Bytes(bytes) if bytes.len() == len && bytes.iter().all(|&byte| byte == 0xff)))
            );
        }
        assert!(matches!(decode_slice(b"$65536\r\nx", Shape::Bulk),
            Err(Failure::Runtime(error)) if error.code() == "DB_IO"));
    }
}
