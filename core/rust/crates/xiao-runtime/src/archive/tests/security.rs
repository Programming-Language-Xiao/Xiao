//! 容器结构与负载的复合错误、畸形输入和宿主链接边界。

use std::io::Write;

use super::vectors::{Member, extra, long, read_long, zip};
use super::*;

const HELLO_DEFLATE: &[u8] = &[0xcb, 0x48, 0xcd, 0xc9, 0xc9, 0x07, 0];

/// file 入口失败时核对调用者的目标和同目录暂存状态。
fn compound(scratch: &Scratch, format: &str, data: &[u8], name: &str, code: &str) {
    identity(read_bytes(format, data, name), code);
    let input = scratch.fixture("input.arc", data);
    let target = scratch.0.join("result");
    identity(
        call(
            ArchiveExtractFile,
            CAPABILITY_FILESYSTEM,
            &[&text(format), &input, &text(name), &path_value(&target)],
        ),
        code,
    );
    assert!(!target.exists());
    assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
}

#[test]
/// 结构错误优先于选择与 CRC，随后按流边界、尺寸、CRC、成员尾随观察。
fn compound_structure_selection_and_payload_priority() {
    let scratch = Scratch::new();
    let crc = crc32fast::hash(b"hello");
    let bad_crc = crc ^ 1;
    let mut payload_with_tail = HELLO_DEFLATE.to_vec();
    payload_with_tail.push(0);
    let invalid_block = [7];
    let back_reference_without_history = [3, 2, 0];
    for (packed, plain, crc, code) in [
        (&invalid_block[..], 5, bad_crc, "ARCHIVE_INVALID_DATA"),
        (
            &back_reference_without_history[..],
            5,
            bad_crc,
            "ARCHIVE_INVALID_DATA",
        ),
        (&HELLO_DEFLATE[..5], 5, bad_crc, "ARCHIVE_TRUNCATED"),
        (&payload_with_tail[..], 6, bad_crc, "ARCHIVE_INVALID_DATA"),
        (&payload_with_tail[..], 4, bad_crc, "ARCHIVE_INVALID_DATA"),
        (
            &payload_with_tail[..],
            5,
            bad_crc,
            "ARCHIVE_CHECKSUM_MISMATCH",
        ),
        (&payload_with_tail[..], 5, crc, "ARCHIVE_TRAILING_DATA"),
    ] {
        let data = zip(&[Member::deflate(b"x", packed, plain, crc)], b"");
        assert_eq!(array_names(list_bytes("zip", &data).unwrap()), ["x"]);
        compound(&scratch, "zip", &data, "x", code);
    }

    let bad_payload = Member::deflate(b"x", HELLO_DEFLATE, 5, bad_crc);
    let mut data = zip(&[bad_payload], b"comment");
    compound(&scratch, "zip", &data, "missing", "ARCHIVE_ENTRY_NOT_FOUND");
    compound(
        &scratch,
        "zip",
        &data[..data.len() - 1],
        "x",
        "ARCHIVE_TRUNCATED",
    );
    data.push(0);
    compound(&scratch, "zip", &data, "x", "ARCHIVE_TRAILING_DATA");

    let data = zip(
        &[Member {
            method: 99,
            ..Member::empty(b"../x")
        }],
        b"",
    );
    compound(&scratch, "zip", &data, "missing", "ARCHIVE_UNSUPPORTED");
    let data = zip(
        &[Member::deflate(b"../x", HELLO_DEFLATE, 70 * budget::MIB, 0)],
        b"",
    );
    compound(&scratch, "zip", &data, "x", "ARCHIVE_INVALID_PATH");
    let data = zip(
        &[
            Member::empty(b"A/a"),
            Member::deflate(b"a/b", HELLO_DEFLATE, 70 * budget::MIB, 0),
        ],
        b"",
    );
    compound(&scratch, "zip", &data, "x", "ARCHIVE_NAME_CONFLICT");

    let mut tar = TAR.to_vec();
    tar[0] = b'/';
    tar[156] = b'2';
    compound(
        &scratch,
        "ustar",
        &tar,
        "missing",
        "ARCHIVE_CHECKSUM_MISMATCH",
    );
    checksum_header(&mut tar[..512]);
    compound(&scratch, "ustar", &tar, "missing", "ARCHIVE_UNSUPPORTED");
}

#[test]
/// 输入拒绝覆盖原始无效字节、设备名、等价名及各种容器特殊类型。
fn unsafe_archive_names_and_special_entries_on_read() {
    let scratch = Scratch::new();
    for name in [
        b"../ancestor".as_slice(),
        b"/absolute",
        b"\\absolute",
        b"C:drive",
        b"//unc/a",
        b"d/../x",
        b"d//x",
        b"a\0b",
        b"a\x7fb",
        b"a\xff",
        b"NuL .txt",
        b"CONOUT$",
        "dir/com².log".as_bytes(),
        b"file.",
        b"file ",
        b"file:stream",
    ] {
        compound(
            &scratch,
            "zip",
            &zip(&[Member::empty(name)], b""),
            "x",
            "ARCHIVE_INVALID_PATH",
        );
    }
    for (left, right) in [
        ("a", "a"),
        ("a/b", "a"),
        ("a/", "a"),
        ("A/x", "a/y"),
        ("straße/x", "STRASSE/y"),
        ("é/x", "é/x"),
        ("Σ/x", "ς/y"),
        ("K/x", "K/x"),
        ("가", "가"),
    ] {
        let data = zip(
            &[
                Member::empty(left.as_bytes()),
                Member::empty(right.as_bytes()),
            ],
            b"",
        );
        compound(&scratch, "zip", &data, "x", "ARCHIVE_NAME_CONFLICT");
    }
    let valid = zip(
        &[Member::store(b"dir/x", b"data"), Member::empty(b"dir/")],
        b"",
    );
    assert_eq!(
        array_names(list_bytes("zip", &valid).unwrap()),
        ["dir/x", "dir/"]
    );
    assert_eq!(
        array_bytes(&read_bytes("zip", &valid, "dir/x").unwrap()),
        b"data"
    );

    let base = zip(&[Member::empty(b"x")], b"");
    let central = read_long(&base, base.len() - 6);
    for mode in [0o010000, 0o020000, 0o060000, 0o120000, 0o140000] {
        let mut data = base.clone();
        long(&mut data, central + 38, mode << 16);
        compound(&scratch, "zip", &data, "x", "ARCHIVE_UNSUPPORTED");
    }
    for kind in b"123467xgLK" {
        let mut tar = TAR.to_vec();
        tar[156] = *kind;
        checksum_header(&mut tar[..512]);
        compound(&scratch, "ustar", &tar, "x", "ARCHIVE_UNSUPPORTED");
    }
    let mut tar = TAR.to_vec();
    tar[5] = 0;
    tar[6] = b'x';
    checksum_header(&mut tar[..512]);
    compound(&scratch, "ustar", &tar, "x", "ARCHIVE_INVALID_PATH");
}

#[test]
/// 经典偏移哨兵、无回溯越界、额外字段及 USTAR 空白边界。
fn malformed_lengths_offsets_and_padding() {
    let scratch = Scratch::new();
    let base = zip(&[Member::empty(b"x"), Member::empty(b"y")], b"");
    let end = base.len() - 22;
    let central = read_long(&base, end + 16);
    for (offset, value, code) in [
        (end + 12, u32::MAX as usize, "ARCHIVE_UNSUPPORTED"),
        (end + 16, u32::MAX as usize - 1, "ARCHIVE_INVALID_DATA"),
        (central + 20, u32::MAX as usize, "ARCHIVE_UNSUPPORTED"),
        (central + 42, 1, "ARCHIVE_INVALID_DATA"),
        (central + 47 + 42, 0, "ARCHIVE_INVALID_DATA"),
    ] {
        let mut data = base.clone();
        long(&mut data, offset, value);
        compound(&scratch, "zip", &data, "x", code);
    }
    let mut field = extra(8);
    field[..4].copy_from_slice(&[0xff, 0xff, 5, 0]);
    let data = zip(
        &[Member {
            central_extra: &field,
            ..Member::empty(b"x")
        }],
        b"",
    );
    compound(&scratch, "zip", &data, "x", "ARCHIVE_INVALID_DATA");

    let mut tar = TAR.to_vec();
    tar[124..136].fill(b'7');
    checksum_header(&mut tar[..512]);
    compound(&scratch, "ustar", &tar, "x", "ARCHIVE_INVALID_DATA"); // 第一项是目录。
    tar[156] = b'0';
    checksum_header(&mut tar[..512]);
    compound(&scratch, "ustar", &tar, "x", "ARCHIVE_TRUNCATED");

    let format = text("ustar");
    for (field, base) in [(100, ""), (155, "/child")] {
        for width in [field - 1, field, field + 1] {
            let name = "n".repeat(width) + base;
            let result = call(
                ArchiveWriteBytes,
                0,
                &[&format, &dict([(name, bytes(b""))]), &text("store")],
            );
            if width <= field {
                assert!(result.is_ok(), "{result:?}");
            } else {
                identity(result, "ARCHIVE_INVALID_PATH");
            }
        }
    }
    for padding in [9_728, 10_239, 10_240, 10_241, 10_752] {
        let data = vec![0; 1024 + padding];
        if padding <= 10_240 && padding % 512 == 0 {
            assert!(array_names(list_bytes("ustar", &data).unwrap()).is_empty());
        } else {
            compound(&scratch, "ustar", &data, "x", "ARCHIVE_TRAILING_DATA");
        }
    }
}

#[test]
/// 声明尺寸等于内存上限，超过一字节的实际产出先于 CRC 报预算。
fn actual_expansion_is_bounded_even_when_zip_declares_less() {
    let scratch = Scratch::new();
    for size in [budget::MIB - 1, budget::MIB, budget::MIB + 1] {
        let mut encoder =
            flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::default());
        let content = vec![7; size];
        encoder.write_all(&content).unwrap();
        let packed = encoder.finish().unwrap();
        let declared = size.min(budget::MIB);
        let crc = crc32fast::hash(&content);
        let data = zip(&[Member::deflate(b"x", &packed, declared, crc)], b"");
        let result = read_bytes("zip", &data, "x");
        if size > budget::MIB {
            identity(result, "ARCHIVE_LIMIT_EXCEEDED");
            let input = scratch.fixture("ratio.zip", &data);
            let target = scratch.0.join("result");
            identity(
                call(
                    ArchiveExtractFile,
                    CAPABILITY_FILESYSTEM,
                    &[&text("zip"), &input, &text("x"), &path_value(&target)],
                ),
                "ARCHIVE_INVALID_DATA",
            );
            assert!(!target.exists());
            assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
        } else {
            assert_eq!(array_bytes(&result.unwrap()), content);
        }
    }
}

#[test]
/// 固定种子变异包含截断、翻转、追加及纯噪声，两套入口须一致且可重复。
fn deterministic_parser_mutations_match_memory_and_file_modes() {
    let scratch = Scratch::new();
    let mut state = 0x36f2_30da_7748_e095u64;
    let mut next = || {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        (state >> 32) as usize
    };
    let outcome = |result| match result {
        Ok(value) => Ok(array_names(value)),
        Err(Failure::Runtime(error)) => Err(error.code().to_owned()),
        other => panic!("unexpected parser iteration: {other:?}"),
    };
    for (format, base) in [("zip", ZIP), ("ustar", TAR)] {
        for iteration in 0..256 {
            let mut data = base.to_vec();
            match iteration % 4 {
                0 => data.truncate(next() % data.len()),
                1 => {
                    for _ in 0..=next() % 5 {
                        let at = next() % data.len();
                        data[at] ^= next() as u8 | 1;
                    }
                }
                2 => data.extend((0..=next() % 70).map(|_| next() as u8)),
                _ => data = (0..next() % 1200).map(|_| next() as u8).collect(),
            }
            let from_bytes = || outcome(list_bytes(format, &data));
            let reference = from_bytes();
            assert_eq!(from_bytes(), reference, "{format} mutation {iteration}");
            let input = scratch.fixture("mutated.arc", &data);
            assert_eq!(
                outcome(call(
                    ArchiveListFile,
                    CAPABILITY_FILESYSTEM,
                    &[&text(format), &input]
                )),
                reference,
                "{format} mutation {iteration}"
            );
        }
    }
}

#[cfg(any(unix, windows))]
#[test]
/// 末段宿主链接拒绝用于输入和源；已有目标链接和它的引用对象保持完整。
fn host_file_links_are_never_followed_at_the_final_component() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink as link_file;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as link_file;

    let scratch = Scratch::new();
    let source = scratch.0.join("source.zip");
    let link = scratch.0.join("link.zip");
    fs::write(&source, ZIP).unwrap();
    match link_file(&source, &link) {
        #[cfg(windows)]
        Err(error) if error.raw_os_error() == Some(1314) => {
            eprintln!("Windows file symlink test skipped: missing symlink privilege (1314)");
            return;
        }
        result => result.unwrap(),
    }
    let code = if cfg!(windows) {
        "ARCHIVE_UNSUPPORTED"
    } else {
        "FS_IO_FAILED"
    };
    let format = text("zip");
    identity(
        call(
            ArchiveListFile,
            CAPABILITY_FILESYSTEM,
            &[&format, &path_value(&link)],
        ),
        code,
    );
    let output = scratch.0.join("fresh.zip");
    let store = text("store");
    let manifest = dict([("x", path_value(&link))]);
    identity(
        call(
            ArchiveWriteFile,
            CAPABILITY_FILESYSTEM,
            &[&format, &manifest, &store, &path_value(&output)],
        ),
        code,
    );
    assert!(!output.exists());
    identity(
        call(
            ArchiveExtractFile,
            CAPABILITY_FILESYSTEM,
            &[
                &format,
                &path_value(&source),
                &text("é.bin"),
                &path_value(&link),
            ],
        ),
        "FS_EXISTS",
    );
    assert!(link.symlink_metadata().unwrap().file_type().is_symlink());
    assert_eq!(fs::read(&source).unwrap(), ZIP);
    assert_eq!(scratch.0.read_dir().unwrap().count(), 2);
}
