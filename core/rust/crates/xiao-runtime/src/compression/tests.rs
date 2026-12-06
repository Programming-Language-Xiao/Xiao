//! 回放冻结向量并校验 Runtime 的资源和所有权边界。

use std::fmt::Debug;
use std::io::Write;
use std::mem::size_of;

use serde_json::Value;
use xiao_runtime_abi::native_control::Interruption;

use super::buffer::{MAX_PRIVATE, Output, private_bytes, reserve};
use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::{RuntimeValue, TYPE_MISMATCH_CODE};

/// 绝对字节数或私有容量越界。
const LIMIT: &str = "COMPRESSION_LIMIT_EXCEEDED";
/// 完整但非法的帧头或 raw 数据。
const INVALID: &str = "COMPRESSION_INVALID_DATA";
/// 截断的字段、raw 数据或帧尾。
const TRUNCATED: &str = "COMPRESSION_TRUNCATED";
/// 可选头 CRC 或帧尾校验失败。
const CHECKSUM: &str = "COMPRESSION_CHECKSUM_MISMATCH";
/// 完整帧后还有输入。
const TRAILING: &str = "COMPRESSION_TRAILING_DATA";
/// 共用契约覆盖两种帧。
const FORMATS: [Format; 2] = [Format::Gzip, Format::Zlib];
/// B6-0 使用独立实现生成的解码向量。
const VECTORS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/probe/vectors.tsv"
));

/// 提供允许本次操作继续的运行控制回调。
fn ready() -> CheckpointResult<Interruption> {
    Ok(())
}

/// 将用例字节装入 Runtime 数组。
fn array(bytes: &[u8]) -> ArrayHandle {
    ArrayHandle::new(
        bytes
            .iter()
            .map(|&byte| RuntimeValue::Int(i64::from(byte)))
            .collect(),
    )
    .unwrap()
}

/// 为散列核对从 Runtime 数组中提取字节。
fn bytes(array: &ArrayHandle) -> Vec<u8> {
    array
        .with_elements(|elements| {
            elements
                .iter()
                .map(|element| match element {
                    RuntimeValue::Int(value) => u8::try_from(*value).unwrap(),
                    other => panic!("预期字节整数，实际 {other:?}"),
                })
                .collect()
        })
        .unwrap()
}

/// 借读整数数组并逐字对比，避免复制一次实测结果。
fn matches_bytes(array: &ArrayHandle, expected: &[u8]) {
    array
        .with_elements(|elements| {
            assert_eq!(elements.len(), expected.len());
            for (element, byte) in elements.iter().zip(expected) {
                assert!(matches!(element, RuntimeValue::Int(value) if *value == i64::from(*byte)));
            }
        })
        .unwrap();
}

/// 通过公开接口执行相应格式和方向。
fn apply(
    format: Format,
    input: &ArrayHandle,
    level: Option<i64>,
    checkpoint: impl FnMut() -> CheckpointResult<Interruption>,
) -> Result<ArrayHandle, Interruption> {
    match (format, level) {
        (Format::Gzip, Some(level)) => gzip_compress(input, level, checkpoint),
        (Format::Zlib, Some(level)) => zlib_compress(input, level, checkpoint),
        (Format::Gzip, None) => gzip_decompress(input, checkpoint),
        (Format::Zlib, None) => zlib_decompress(input, checkpoint),
    }
}

/// 将用例帧装入数组，再调用公开解码入口。
fn decode(format: Format, frame: &[u8]) -> Result<ArrayHandle, Interruption> {
    apply(format, &array(frame), None, ready)
}

/// 同时核对可恢复通道、错误码及 Runtime 类别。
fn error<T: Debug>(result: Result<T, Interruption>, code: &str, kind: RuntimeErrorKind) {
    let Failure::Runtime(error) = result.unwrap_err() else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code, "{error:?}");
    assert_eq!(error.kind(), kind, "{error:?}");
}

/// 断言帧内容错误走通用 Error 类别。
fn frame_error(format: Format, frame: &[u8], code: &str) {
    error(decode(format, frame), code, RuntimeErrorKind::Other);
}

/// 解析冻结日志或向量的格式列。
fn format_named(name: &str) -> Format {
    match name {
        "gzip" => Format::Gzip,
        "zlib" => Format::Zlib,
        _ => panic!("未知向量格式 {name}"),
    }
}

/// 从冻结夹具的十六进制列恢复原始字节。
fn unhex(hex: &str) -> Vec<u8> {
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// 用固定参考头尾包裹独立构造的 raw 数据。
fn reference_frame(format: Format, raw: &[u8], plain: &[u8]) -> Vec<u8> {
    let mut frame = match format {
        Format::Gzip => vec![0x1f, 0x8b, 8, 0, 0, 0, 0, 0, 0, 255],
        Format::Zlib => vec![0x78, 0x9c],
    };
    frame.extend_from_slice(raw);
    match format {
        Format::Gzip => {
            frame.extend(crc32fast::hash(plain).to_le_bytes());
            frame.extend((plain.len() as u32).to_le_bytes());
        }
        Format::Zlib => frame.extend(adler2::adler32_slice(plain).to_be_bytes()),
    }
    frame
}

/// 按冻结探针的固定序列生成不可压缩样本。
fn random_bytes(length: usize) -> Vec<u8> {
    let mut state = 0x891a40c3_d40a79d9_u64;
    (0..length)
        .map(|_| {
            state ^= state << 13;
            state ^= state >> 7;
            state ^= state << 17;
            (state >> 56) as u8
        })
        .collect()
}

/// 核对机器冻结表中的九个错误身份和四项绝对限额。
#[test]
fn frozen_error_identities_and_limits() {
    let manifest: Value = serde_json::from_str(include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/freeze.json"
    )))
    .unwrap();
    let compression = &manifest["compression"];
    let limits = compression["limits"].as_object().unwrap();
    assert_eq!(limits.len(), 4);
    for (name, limit) in [
        ("compress_input", MAX_PLAIN),
        ("compressed_frame", MAX_FRAME),
        ("decompress_output", MAX_PLAIN),
        ("private_peak", MAX_PRIVATE),
    ] {
        assert_eq!(limits[name]["max"], limit, "{name}");
        assert_eq!(limits[name]["error"], LIMIT);
    }
    assert_eq!(compression["level"]["max"], 9);
    assert_eq!(compression["byte"]["max"], u8::MAX);
    assert_eq!(compression["chunk_bytes"], CHUNK);
    assert!(compression["ratio_limit"].is_null());

    let errors = manifest["error_codes"].as_array().unwrap();
    let expected: Vec<_> = errors
        .iter()
        .filter(|entry| entry["code"].as_str().unwrap().starts_with("COMPRESSION_"))
        .collect();
    let actual = [
        Error::InvalidLevel,
        Error::InvalidByte,
        Error::InvalidData,
        Error::Truncated,
        Error::ChecksumMismatch,
        Error::DictionaryRequired,
        Error::UnsupportedWindow,
        Error::TrailingData,
        Error::Limit("私有内存"),
    ];
    assert_eq!(expected.len(), actual.len());
    for reason in actual {
        let error = RuntimeError::from(reason);
        let entry = expected
            .iter()
            .find(|entry| entry["code"] == error.code())
            .unwrap();
        let (kind, name) = if matches!(reason, Error::Limit(_)) {
            (RuntimeErrorKind::Resource, "ResourceError")
        } else {
            (RuntimeErrorKind::Other, "Error")
        };
        assert_eq!(error.kind(), kind);
        assert_eq!(entry["kind"], name);
    }
}

/// 用 Runtime 解码逐条回放 B6-0 的独立向量。
#[test]
fn frozen_decode_vectors() {
    let mut count = 0;
    for line in VECTORS.lines().filter(|line| !line.starts_with('#')) {
        let fields: Vec<_> = line.split('\t').collect();
        let [label, format, hex, expected] = fields.as_slice() else {
            panic!("冻结向量列数不符 {line}");
        };
        let result = decode(format_named(format), &unhex(hex));
        if let Some(expected) = expected.strip_prefix("ok:") {
            matches_bytes(&result.unwrap(), &unhex(expected));
        } else {
            error(result, expected, RuntimeErrorKind::Other);
        }
        println!("{label} {format} {expected}");
        count += 1;
    }
    assert_eq!(count, 26);
}

/// 全级别逐字比对双格式黄金，复跑后再往返解出原文。
#[test]
fn deterministic_levels_match_frozen_goldens() {
    let golden = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../../../docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/logs/windows.log"
    ));
    let plain = array(b"Xiao");
    let mut count = 0;
    for record in golden
        .lines()
        .filter_map(|line| line.strip_prefix("V|codec|packed|"))
    {
        let mut fields = record.split_ascii_whitespace();
        let name = fields.next().unwrap();
        let format = format_named(name);
        let level = fields.next().unwrap().parse().unwrap();
        let expected = unhex(fields.next().unwrap());
        for _ in 0..2 {
            let frame = apply(format, &plain, Some(level), ready).unwrap();
            matches_bytes(&frame, &expected);
            matches_bytes(&apply(format, &frame, None, ready).unwrap(), b"Xiao");
        }
        println!(
            "{name} {level} {}",
            record.split_ascii_whitespace().last().unwrap()
        );
        count += 1;
    }
    assert_eq!(count, 20);
}

/// 验证空块、全字节域和独立的输入输出数组生命周期。
#[test]
fn empty_and_binary_arrays_have_independent_ownership() {
    let binary: Vec<_> = (0..=255).collect();
    for format in FORMATS {
        for plain in [&[][..], binary.as_slice()] {
            let input = array(plain);
            let alias = input.clone();
            for level in [0, 9] {
                let packed = apply(format, &input, Some(level), ready).unwrap();
                let restored = apply(format, &packed, None, ready).unwrap();
                matches_bytes(&restored, plain);
                assert_eq!(packed.strong_count(), 1);
                assert_eq!(restored.strong_count(), 1);
                let first_byte = packed.element(0).unwrap().unwrap();
                restored.push(RuntimeValue::Int(7)).unwrap();
                assert_eq!(restored.len(), plain.len() + 1);
                assert_eq!(packed.element(0).unwrap().unwrap(), first_byte);
                packed.push(RuntimeValue::Int(0)).unwrap();
                matches_bytes(&alias, plain);
                assert_eq!(input.strong_count(), 2);
            }
        }
    }
}

/// 验证级别、长度以及按位置检查类型和值域的优先级。
#[test]
fn byte_type_level_and_array_length_precede_frames() {
    let too_large = ArrayHandle::new(vec![RuntimeValue::Bool(false); MAX_FRAME + 1]).unwrap();
    for format in FORMATS {
        for level in [i64::MIN, -1, 10, i64::MAX] {
            error(
                apply(format, &too_large, Some(level), ready),
                "COMPRESSION_INVALID_LEVEL",
                RuntimeErrorKind::Other,
            );
        }
        for level in [Some(0), None] {
            error(
                apply(format, &too_large, level, ready),
                LIMIT,
                RuntimeErrorKind::Resource,
            );
            for bad in [-1, 256, i64::MAX] {
                let bad_byte = ArrayHandle::new(vec![
                    RuntimeValue::Int(0),
                    RuntimeValue::Int(bad),
                    RuntimeValue::Bool(false),
                ])
                .unwrap();
                error(
                    apply(format, &bad_byte, level, ready),
                    "COMPRESSION_INVALID_BYTE",
                    RuntimeErrorKind::Other,
                );
            }
            let bad_type =
                ArrayHandle::new(vec![RuntimeValue::Bool(false), RuntimeValue::Int(256)]).unwrap();
            error(
                apply(format, &bad_type, level, ready),
                TYPE_MISMATCH_CODE,
                RuntimeErrorKind::Type,
            );
        }
    }
}

/// 验证跨段可选字段与固定头、FHCRC、错误帧尾的优先级。
#[test]
fn gzip_optional_fields_and_frame_error_priority() {
    let format = Format::Gzip;
    let fixed = [0x1f, 0x8b, 8, 0x1f, 0, 0, 0, 0, 0, 255];
    let raw_empty = [3, 0];
    let mut frame = fixed.to_vec();
    frame.extend([3, 0, 0, 0xff, 1]);
    frame.extend(std::iter::repeat_n(0xfe, CHUNK + 5));
    frame.push(0);
    frame.extend(std::iter::repeat_n(0xff, CHUNK - 7));
    let comment_end = frame.len();
    frame.push(0);
    let header_end = frame.len();
    frame.extend((crc32fast::hash(&frame) as u16).to_le_bytes());
    let footer = reference_frame(format, &raw_empty, &[]);
    frame.extend(&footer[10..]);
    assert!(decode(format, &frame).unwrap().is_empty());
    for end in [9, 11, 13, comment_end, header_end + 1, frame.len() - 1] {
        frame_error(format, &frame[..end], TRUNCATED);
    }
    let mut invalid_header = fixed;
    invalid_header[0] = 0xff;
    frame_error(format, &invalid_header[..9], TRUNCATED);
    frame_error(format, &invalid_header, INVALID);
    frame[header_end] ^= 1;
    frame[header_end + 2] = 7;
    frame_error(format, &frame, CHECKSUM);

    let mut bad_footer = footer;
    bad_footer[12] ^= 1;
    bad_footer.push(0);
    frame_error(format, &bad_footer, CHECKSUM);
}

/// 遍历各窗口码，区分合法小窗口、无效头与截断字典标识。
#[test]
fn zlib_window_method_and_dictionary_precedence() {
    let format = Format::Zlib;
    for window in 0..=7 {
        let cmf = window << 4 | 8;
        for base in [0, 0x20] {
            let fcheck = (31 - u16::from_be_bytes([cmf, base]) % 31) % 31;
            let mut frame = vec![cmf, base + fcheck as u8];
            if base == 0x20 {
                for _ in 0..4 {
                    frame_error(format, &frame, TRUNCATED);
                    frame.push(0xff);
                }
                frame_error(format, &frame, "COMPRESSION_DICTIONARY_REQUIRED");
                frame[1] ^= 1;
                frame_error(format, &frame, INVALID);
            } else if window < 7 {
                frame_error(format, &frame, "COMPRESSION_UNSUPPORTED_WINDOW");
            } else {
                frame_error(format, &frame, TRUNCATED);
            }
        }
    }
    for cmf in [0x77, 0x88, 0xf8] {
        let check = (31 - u16::from_be_bytes([cmf, 0]) % 31) % 31;
        frame_error(format, &[cmf, check as u8], INVALID);
    }
}

/// 验证越界回溯与分段无关，允许距离恰好等于已输出字节。
#[test]
fn invalid_backreferences_are_rejected_across_chunks() {
    let fixed_match = [3, 2, 0];
    let mut across_chunks = [0, 0, 0, 255, 255].repeat(CHUNK / 5 + 1);
    across_chunks.extend(fixed_match);
    let mut with_history = vec![0, 1, 0, 0xfe, 0xff, 0xfe];
    with_history.extend(fixed_match);
    for format in FORMATS {
        for raw in [fixed_match.as_slice(), &across_chunks] {
            frame_error(format, &reference_frame(format, raw, &[0; 3]), INVALID);
        }
        let expected = [0xfe; 4];
        let frame = reference_frame(format, &with_history, &expected);
        matches_bytes(&decode(format, &frame).unwrap(), &expected);
    }
}

/// 验证最大原文与最大合法帧，观察实际堆峰值。
#[test]
fn codec_byte_limits_include_exact_input_and_output() {
    let too_large = ArrayHandle::new(vec![RuntimeValue::Int(0); MAX_PLAIN + 1]).unwrap();
    let plain = random_bytes(MAX_PLAIN);
    let input = array(&plain);
    for format in FORMATS {
        error(
            apply(format, &too_large, Some(6), ready),
            LIMIT,
            RuntimeErrorKind::Resource,
        );
        let heap = HeapCallScope::new();
        let frame = apply(format, &input, Some(6), ready).unwrap();
        assert!(frame.len() <= MAX_FRAME);
        let frame_len = frame.len();
        let encode_peak = heap.peak_live_bytes();
        assert!(encode_peak <= MAX_PRIVATE);
        drop(heap);
        if matches!(format, Format::Gzip) {
            assert_eq!(frame_len, 1_048_764);
            assert_eq!(crc32fast::hash(&bytes(&frame)), 0xc77d_57fe);
        }
        let heap = HeapCallScope::new();
        let unpacked = apply(format, &frame, None, ready).unwrap();
        matches_bytes(&unpacked, &plain);
        let decode_peak = heap.peak_live_bytes();
        assert!(decode_peak <= MAX_PRIVATE);
        drop(unpacked);
        assert_eq!(heap.live_bytes(), 0);
        drop(heap);
        println!("帧字节 {frame_len}，编码堆峰值 {encode_peak}，解码堆峰值 {decode_peak}");
    }

    for (format, header_len) in [(Format::Gzip, 10), (Format::Zlib, 2)] {
        let remaining = MAX_FRAME - header_len - format.trailer_len() - 5;
        let payload = &b"Xiao"[..remaining % 5];
        let length = payload.len() as u8;
        let mut raw = [0, 0, 0, 0xff, 0xff].repeat(remaining / 5);
        raw.extend([1, length, 0, !length, 0xff]);
        raw.extend(payload);
        let mut frame = reference_frame(format, &raw, payload);
        assert_eq!(frame.len(), MAX_FRAME);
        matches_bytes(&decode(format, &frame).unwrap(), payload);
        frame.push(0);
        error(decode(format, &frame), LIMIT, RuntimeErrorKind::Resource);
    }
}

/// 验证高压缩比边界和输出超限优先于帧尾或尾随错误。
#[test]
fn expansion_limit_precedes_trailer_validation() {
    let plain = vec![0; MAX_PLAIN + 1];
    for length in [MAX_PLAIN, MAX_PLAIN + 1] {
        let mut raw = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
        raw.write_all(&plain[..length]).unwrap();
        let raw = raw.finish().unwrap();
        for format in FORMATS {
            let mut frame = reference_frame(format, &raw, &plain[..length]);
            if length == MAX_PLAIN {
                assert_eq!(decode(format, &frame).unwrap().len(), MAX_PLAIN);
                *frame.last_mut().unwrap() ^= 1;
                frame.push(33);
                frame_error(format, &frame, CHECKSUM);
            } else {
                error(decode(format, &frame), LIMIT, RuntimeErrorKind::Resource);
                *frame.last_mut().unwrap() ^= 1;
                frame.push(33);
                error(decode(format, &frame), LIMIT, RuntimeErrorKind::Resource);
                frame.truncate(frame.len() - format.trailer_len() - 1);
                error(decode(format, &frame), LIMIT, RuntimeErrorKind::Resource);
            }
        }
    }
}

/// 检查帧尾预留、扩容并存容量以及私有内存算术溢出。
#[test]
fn output_trailer_headroom_and_private_capacity_are_charged_before_reserve() {
    let mut checkpoint = ready;
    let mut control = Control::begin(&mut checkpoint).unwrap();
    for format in FORMATS {
        let trailer = format.trailer_len();
        let mut output = Output::new(MAX_FRAME, 0);
        output
            .append(&vec![0; MAX_FRAME - trailer], trailer, &mut control)
            .unwrap();
        error(
            output.append(&[1], trailer, &mut control),
            LIMIT,
            RuntimeErrorKind::Resource,
        );
        assert_eq!(output.bytes.len(), MAX_FRAME - trailer);
        output.append(&[0; 8][..trailer], 0, &mut control).unwrap();
        assert_eq!(output.bytes.len(), MAX_FRAME);
    }

    assert_eq!(private_bytes(&[MAX_PRIVATE - 1, 1]).unwrap(), MAX_PRIVATE);
    assert_eq!(private_bytes(&[MAX_PRIVATE, 1]).unwrap_err().code(), LIMIT);
    assert_eq!(private_bytes(&[usize::MAX, 1]).unwrap_err().code(), LIMIT);

    let mut values = Vec::<u8>::with_capacity(16);
    values.extend([9; 13]);
    let old = values.capacity();
    let next = old * 2;
    let other = MAX_PRIVATE - old - next;
    let heap = HeapCallScope::new();
    error(
        reserve(&mut values, next, other + 1, &mut control),
        LIMIT,
        RuntimeErrorKind::Resource,
    );
    assert_eq!(values.capacity(), old);
    assert_eq!(values, [9; 13]);
    assert!(heap.peak_live_bytes() < next + 1024);
    drop(heap);
    reserve(&mut values, next, other, &mut control).unwrap();

    let mut slots = Vec::<RuntimeValue>::new();
    error(
        reserve(&mut slots, usize::MAX, 0, &mut control),
        LIMIT,
        RuntimeErrorKind::Resource,
    );
    assert_eq!(slots.capacity(), 0);
}

/// 各阶段失败后释放所有临时存储，借入值仍可重试。
#[test]
fn failed_validation_allocation_and_publication_are_atomic() {
    let plain = [0xfe; 257];
    let input = array(&plain);
    for format in FORMATS {
        let mut raw = vec![1, 1, 1, 0xfe, 0xfe];
        raw.extend(plain);
        let valid = reference_frame(format, &raw, &plain);
        let frame = array(&valid);
        let payload_size = size_of::<Vec<RuntimeValue>>();
        let head_size = ArrayHandle::allocation_overhead() - payload_size;
        for size in [
            valid.len(),
            plain.len(),
            plain.len() * size_of::<RuntimeValue>(),
            payload_size,
            head_size,
        ] {
            let heap = HeapCallScope::new();
            heap.fail_once_at_size(size);
            error(
                apply(format, &frame, None, ready),
                ALLOCATION_CODE,
                RuntimeErrorKind::Resource,
            );
            assert!(heap.injected_failure());
            assert_eq!(heap.live_bytes(), 0);
        }
        let mut damaged = valid.clone();
        damaged.push(0);
        let damaged = array(&damaged);
        let heap = HeapCallScope::new();
        error(
            apply(format, &damaged, None, ready),
            TRAILING,
            RuntimeErrorKind::Other,
        );
        assert_eq!(heap.live_bytes(), 0);
        drop(heap);
        matches_bytes(&frame, &valid);

        for (source, level) in [(&input, Some(9)), (&frame, None)] {
            let mut count = 0;
            drop(
                apply(format, source, level, || {
                    count += 1;
                    ready()
                })
                .unwrap(),
            );
            let last = count;
            let heap = HeapCallScope::new();
            count = 0;
            let failed = apply(format, source, level, || {
                count += 1;
                if count == last {
                    Err(Interruption::Deadline)
                } else {
                    ready()
                }
            });
            assert!(matches!(
                failed,
                Err(Failure::Interrupted(Interruption::Deadline))
            ));
            assert_eq!(count, last);
            assert_eq!(heap.live_bytes(), 0);
        }
        matches_bytes(&input, &plain);
        matches_bytes(&apply(format, &frame, None, ready).unwrap(), &plain);
    }
}

/// 验证根中断优先级和字节扫描检查间隔。
#[test]
fn checkpoints_precede_validation_and_cover_byte_scans() {
    let invalid = array(&[]);
    assert!(matches!(
        gzip_compress(&invalid, -1, || Err(Interruption::Cancelled)),
        Err(Failure::Interrupted(Interruption::Cancelled))
    ));
    let mut values = vec![RuntimeValue::Int(0); 1_024];
    values.push(RuntimeValue::Int(256));
    let source = ArrayHandle::new(values).unwrap();
    let mut calls = 0;
    assert!(matches!(
        zlib_decompress(&source, || {
            calls += 1;
            if calls == 4 {
                Err(Interruption::Deadline)
            } else {
                ready()
            }
        }),
        Err(Failure::Interrupted(Interruption::Deadline))
    ));
    assert_eq!(calls, 4);

    let mut header = vec![0x1f, 0x8b, 8, 8, 0, 0, 0, 0, 0, 255];
    header.resize(CHUNK * 3, 0xff);
    let source = array(&header);
    let mut calls = 0;
    let before_scan = 3 + header.len() / 1_024;
    assert!(matches!(
        gzip_decompress(&source, || {
            calls += 1;
            if calls == before_scan + 1 {
                Err(Interruption::Cancelled)
            } else {
                ready()
            }
        }),
        Err(Failure::Interrupted(Interruption::Cancelled))
    ));
    assert_eq!(calls, before_scan + 1);
}
