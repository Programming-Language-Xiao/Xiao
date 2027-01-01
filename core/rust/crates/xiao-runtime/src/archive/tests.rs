//! Runtime 归档结构、限额、互操作和文件提交回归。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use xiao_intrinsics::{CAPABILITY_FILESYSTEM, DataOperation::*};

use super::*;
use crate::DictKind;

mod host_faults;
mod interop;
mod limits;
mod measure;
mod property;
mod security;
mod vectors;

/// Python tarfile 生成的带记录填充 USTAR。
const TAR: &[u8] = include_bytes!("../../../../../../tests/fixtures/docs/archive/python.tar");
/// Python zipfile 写出的带签名描述符 ZIP。
const ZIP: &[u8] = include_bytes!("../../../../../../tests/fixtures/docs/archive/python.zip");
/// 可流式解出 1.5 MiB 原文的 Deflate ZIP。
const LARGE: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-large.zip");
/// 超过允许展开比的 Deflate ZIP。
const RATIO: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-ratio.zip");
/// Python tarfile 写出的空归档（仅结束块与记录填充）。
const EMPTY_TAR: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-empty.tar");
/// Python zipfile 写出的空归档。
const EMPTY_ZIP: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-empty.zip");
/// Python tarfile 写出的嵌套目录、Unicode 与 USTAR 前缀拆分样本。
const NESTED_TAR: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-nested.tar");
/// Python zipfile 写出的嵌套目录、Unicode、时间戳额外字段与注释样本。
const NESTED_ZIP: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-nested.zip");
/// Python zipfile 仅 Store 写出的目录与 Unicode 样本。
const STORE_ZIP: &[u8] =
    include_bytes!("../../../../../../tests/fixtures/docs/archive/python-store.zip");
/// 同一测试进程中的临时目录后缀。
static NEXT: AtomicU32 = AtomicU32::new(0);

/// 独立收集测试创建的源和发布结果。
struct Scratch(PathBuf);

impl Scratch {
    /// 为一次测试创建排他测试目录。
    fn new() -> Self {
        let root = std::env::temp_dir().join(format!(
            "xiao-archive-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&root).unwrap();
        Self(root)
    }

    /// 保存输入夹具并生成对应语言路径。
    fn fixture(&self, name: &str, bytes: &[u8]) -> RuntimeValue {
        let path = self.0.join(name);
        fs::write(&path, bytes).unwrap();
        path_value(&path)
    }
}

impl Drop for Scratch {
    /// 回收当前用例创建的全部文件。
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

/// 创建测试调用借用的字符串值。
fn text(value: &str) -> RuntimeValue {
    RuntimeValue::new_string(value).unwrap()
}

/// 将测试宿主路径转为 Runtime 字符串。
fn path_value(path: &Path) -> RuntimeValue {
    text(path.to_str().unwrap())
}

/// 用字节数组构造测试语言值。
fn bytes(value: &[u8]) -> RuntimeValue {
    RuntimeValue::Array(
        ArrayHandle::new(
            value
                .iter()
                .map(|&byte| RuntimeValue::Int(i64::from(byte)))
                .collect(),
        )
        .unwrap(),
    )
}

/// 构造语言归档清单值。
fn dict(values: impl IntoIterator<Item = (impl Into<String>, RuntimeValue)>) -> RuntimeValue {
    RuntimeValue::DictTable(
        DictHandle::new(
            DictKind::Table,
            values
                .into_iter()
                .map(|(key, value)| (key.into(), value))
                .collect(),
        )
        .unwrap(),
    )
}

/// 通过生产 Runtime 路径调用并保留错误身份。
fn call(
    op: DataOperation,
    capabilities: u64,
    arguments: &[&RuntimeValue],
) -> Result<RuntimeValue, ()> {
    execute(op, arguments, capabilities, || Ok(()))
}

/// 按稳定编号核对可捕获错误结果。
fn identity(result: Result<RuntimeValue, ()>, expected: &str) {
    match result {
        Err(Failure::Runtime(error)) => assert_eq!(error.code(), expected, "{error:?}"),
        other => panic!("expected {expected}, got {other:?}"),
    }
}

#[test]
/// 一个空成员需要一次读头和一次校验和处理，两个结束块无需计算校验和。
fn ustar_checksum_charges_exact_scan_work() {
    const BLOCK: usize = 512;
    const WORK: usize = 4 * BLOCK + 3; // 三次读块、一次校验和处理、三次单字节名称处理。
    let mut header = tar::Header::new_ustar();
    header.set_path("x").unwrap();
    header.set_mode(0o644);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_size(0);
    header.set_cksum();
    let mut data = [0; 3 * BLOCK];
    data[..BLOCK].copy_from_slice(header.as_bytes());
    let scan = |data: &[u8], work| {
        let limits = Limits::MEMORY.with_work_limit(work);
        let memory = Memory::new(limits.private);
        let mut checkpoint = || Ok(());
        let mut call = Call::new(&mut checkpoint, None, limits, &memory).unwrap();
        ustar::scan(&mut Input::bytes(data), &mut call).map(|entries| entries.len())
    };
    identity(
        scan(&data, WORK - 1).map(|_| RuntimeValue::None),
        "ARCHIVE_LIMIT_EXCEEDED",
    );
    assert_eq!(scan(&data, WORK).unwrap(), 1);
    assert_eq!(scan(&data, WORK + 1).unwrap(), 1);

    data[148] = b'9';
    identity(
        scan(&data, BLOCK + 8).map(|_| RuntimeValue::None),
        "ARCHIVE_INVALID_DATA",
    );
}

/// 复制测试输出中的整数槽并验证字节域。
fn array_bytes(value: &RuntimeValue) -> Vec<u8> {
    let RuntimeValue::Array(array) = value else {
        panic!("expected byte array");
    };
    array
        .with_elements(|items| items.iter().map(|item| io::byte(item).unwrap()).collect())
        .unwrap()
}

/// 读取测试输出中的拥有名称字符串。
fn array_names(value: RuntimeValue) -> Vec<String> {
    let RuntimeValue::Array(array) = value else {
        panic!("expected names array");
    };
    array
        .with_elements(|items| {
            items
                .iter()
                .map(|item| {
                    let RuntimeValue::Str(value) = item else {
                        panic!("expected string");
                    };
                    value.with_str(str::to_owned).unwrap()
                })
                .collect()
        })
        .unwrap()
}

/// 从紧凑测试向量调用内存枚举。
fn list_bytes(format: &str, archive: &[u8]) -> Result<RuntimeValue, ()> {
    call(ArchiveListBytes, 0, &[&text(format), &bytes(archive)])
}

/// 从紧凑测试向量调用内存读取。
fn read_bytes(format: &str, archive: &[u8], name: &str) -> Result<RuntimeValue, ()> {
    call(
        ArchiveReadBytes,
        0,
        &[&text(format), &bytes(archive), &text(name)],
    )
}

#[test]
/// 覆盖确定性排序、规范拼写及三种格式和方法往返。
fn writing_is_deterministic_and_round_trips_three_methods() {
    for (format, method) in [("ustar", "store"), ("zip", "store"), ("zip", "deflate")] {
        let name = text(format);
        let method = text(method);
        let entries = dict([
            ("é.bin", bytes(&[65, 0, 255])),
            ("folder/", bytes(&[])),
            ("empty", bytes(&[])),
        ]);
        let archive = call(ArchiveWriteBytes, 0, &[&name, &entries, &method]).unwrap();
        let reversed = dict([
            ("empty", bytes(&[])),
            ("folder/", bytes(&[])),
            ("e\u{301}.bin", bytes(&[65, 0, 255])),
        ]);
        assert_eq!(
            array_bytes(&archive),
            array_bytes(&call(ArchiveWriteBytes, 0, &[&name, &reversed, &method]).unwrap())
        );
        assert_eq!(
            array_names(call(ArchiveListBytes, 0, &[&name, &archive]).unwrap()),
            ["empty", "folder/", "é.bin"]
        );
        assert_eq!(
            array_bytes(
                &call(
                    ArchiveReadBytes,
                    0,
                    &[&name, &archive, &text("e\u{301}.bin")]
                )
                .unwrap()
            ),
            [65, 0, 255]
        );
        assert!(
            array_bytes(&call(ArchiveReadBytes, 0, &[&name, &archive, &text("empty")]).unwrap())
                .is_empty()
        );
        identity(
            call(ArchiveReadBytes, 0, &[&name, &archive, &text("folder/")]),
            "ARCHIVE_UNSUPPORTED",
        );
        identity(
            call(ArchiveReadBytes, 0, &[&name, &archive, &text("É.bin")]),
            "ARCHIVE_ENTRY_NOT_FOUND",
        );
        let empty = dict(std::iter::empty::<(&str, RuntimeValue)>());
        let archive = call(ArchiveWriteBytes, 0, &[&name, &empty, &method]).unwrap();
        assert!(array_names(call(ArchiveListBytes, 0, &[&name, &archive]).unwrap()).is_empty());
    }
}

#[test]
/// 核对 Python 输入并以文件接口往返超过 B6 上限的数据。
fn python_archives_and_streaming_beyond_b6_limit() {
    let prefix = format!("{}/child.bin", "d".repeat(120));
    assert_eq!(
        array_names(list_bytes("ustar", TAR).unwrap()),
        ["empty/", "empty.bin", "é.bin", &prefix]
    );
    assert_eq!(
        array_bytes(&read_bytes("ustar", TAR, &prefix).unwrap()),
        [65, 0, 255]
    );
    assert_eq!(
        array_names(list_bytes("zip", ZIP).unwrap()),
        ["empty/", "empty.bin", "é.bin"]
    );
    assert_eq!(
        array_bytes(&read_bytes("zip", ZIP, "é.bin").unwrap()),
        [65, 0, 255]
    );
    identity(list_bytes("zip", LARGE), "ARCHIVE_LIMIT_EXCEEDED");
    let scratch = Scratch::new();
    let input = scratch.fixture("large.zip", LARGE);
    let source = scratch.0.join("source.bin");
    let output = path_value(&source);
    let format = text("zip");
    let cap = CAPABILITY_FILESYSTEM;
    assert_eq!(
        array_names(call(ArchiveListFile, cap, &[&format, &input]).unwrap()),
        ["large.bin"]
    );
    call(
        ArchiveExtractFile,
        cap,
        &[&format, &input, &text("large.bin"), &output],
    )
    .unwrap();
    let expected: Vec<_> = (0..=255u8).cycle().take(1_572_864).collect();
    assert_eq!(fs::read(&source).unwrap(), expected);
    let path = scratch.0.join("xiao.zip");
    let destination = path_value(&path);
    let files = dict([("large.bin", output)]);
    call(
        ArchiveWriteFile,
        cap,
        &[&format, &files, &text("deflate"), &destination],
    )
    .unwrap();
    let decoded = scratch.0.join("decoded.bin");
    call(
        ArchiveExtractFile,
        cap,
        &[
            &format,
            &destination,
            &text("large.bin"),
            &path_value(&decoded),
        ],
    )
    .unwrap();
    assert_eq!(fs::read(&decoded).unwrap(), expected);
    identity(
        call(
            ArchiveListFile,
            cap,
            &[&format, &scratch.fixture("ratio.zip", RATIO)],
        ),
        "ARCHIVE_LIMIT_EXCEEDED",
    );
}

#[test]
/// 从签名描述符夹具派生无签名变体，以实际记录跨度定位。
fn classic_unsigned_data_descriptor_uses_the_local_interval() {
    let mut zip = ZIP.to_vec();
    let last = zip
        .windows(4)
        .rposition(|signature| signature == b"PK\x07\x08")
        .unwrap();
    zip.drain(last..last + 4);
    let end = zip
        .windows(4)
        .rposition(|signature| signature == b"PK\x05\x06")
        .unwrap();
    let offset = u32::from_le_bytes(zip[end + 16..end + 20].try_into().unwrap());
    zip[end + 16..end + 20].copy_from_slice(&(offset - 4).to_le_bytes());
    assert_eq!(
        array_names(list_bytes("zip", &zip).unwrap()),
        ["empty/", "empty.bin", "é.bin"]
    );
    assert_eq!(
        array_bytes(&read_bytes("zip", &zip, "é.bin").unwrap()),
        [65, 0, 255]
    );
    zip[last] ^= 1;
    identity(list_bytes("zip", &zip), "ARCHIVE_INVALID_DATA");
}

#[test]
/// 逐类验证路径、折叠、类型、加密和未知额外字段拒绝。
fn rejects_unsafe_paths_conflicts_and_unsupported_records() {
    let format = text("zip");
    let store = text("store");
    for path in [
        "../up",
        "/absolute",
        "C:/drive",
        "//host/share",
        "a\\b",
        "a//b",
        "a/./b",
        "CON .bin",
        "x/LPT¹.txt",
        "x.",
        "x ",
        "x\0z",
        "x\u{85}",
    ] {
        identity(
            call(
                ArchiveWriteBytes,
                0,
                &[&format, &dict([(path, bytes(&[]))]), &store],
            ),
            "ARCHIVE_INVALID_PATH",
        );
    }
    for (left, right) in [
        ("same", "same"),
        ("A/a", "a/b"),
        ("x", "x/y"),
        ("x", "x/"),
        ("É", "E\u{301}"),
        ("Straße/a", "STRASSE/b"),
        ("가", "\u{1100}\u{1161}"),
    ] {
        let entries = dict([(left, bytes(&[])), (right, bytes(&[]))]);
        identity(
            call(ArchiveWriteBytes, 0, &[&format, &entries, &store]),
            "ARCHIVE_NAME_CONFLICT",
        );
    }
    call(
        ArchiveWriteBytes,
        0,
        &[
            &format,
            &dict([("a/b", bytes(&[])), ("a/", bytes(&[]))]),
            &store,
        ],
    )
    .unwrap();
    let central = ZIP
        .windows(4)
        .position(|prefix| prefix == b"PK\x01\x02")
        .unwrap();
    let mut link = ZIP.to_vec();
    link[central + 40..central + 42].copy_from_slice(&0o120777u16.to_le_bytes());
    identity(list_bytes("zip", &link), "ARCHIVE_UNSUPPORTED");
    let mut encrypted = ZIP.to_vec();
    encrypted[central + 8] |= 1;
    identity(list_bytes("zip", &encrypted), "ARCHIVE_UNSUPPORTED");
    let mut extra = ZIP.to_vec();
    let at = extra
        .windows(4)
        .position(|prefix| prefix == [0x55, 0x54, 5, 0])
        .unwrap();
    extra[at] = 0xff;
    identity(list_bytes("zip", &extra), "ARCHIVE_UNSUPPORTED");
    let mut tar = TAR.to_vec();
    tar[156] = b'2';
    checksum_header(&mut tar[..512]);
    identity(list_bytes("ustar", &tar), "ARCHIVE_UNSUPPORTED");
    let mut tar = TAR.to_vec();
    tar[..8].copy_from_slice(b"../bad!!");
    checksum_header(&mut tar[..512]);
    identity(list_bytes("ustar", &tar), "ARCHIVE_INVALID_PATH");
}

/// 重算测试头校验和，使变异能够到达后序验证。
fn checksum_header(header: &mut [u8]) {
    header[148..156].fill(b' ');
    let checksum: u32 = header.iter().map(|&byte| u32::from(byte)).sum();
    header[148..156].copy_from_slice(format!("{checksum:06o}\0 ").as_bytes());
}

#[test]
/// 区分校验和、截断、尾随和发布前负载完整性。
fn structure_bounds_and_payload_errors() {
    let mut tar = TAR.to_vec();
    tar[0] ^= 1;
    identity(list_bytes("ustar", &tar), "ARCHIVE_CHECKSUM_MISMATCH");
    identity(list_bytes("ustar", &TAR[..3072]), "ARCHIVE_TRUNCATED");
    let mut tar = TAR.to_vec();
    tar.push(1);
    identity(list_bytes("ustar", &tar), "ARCHIVE_TRAILING_DATA");
    identity(
        list_bytes("zip", &ZIP[..ZIP.len() - 3]),
        "ARCHIVE_TRUNCATED",
    );
    let mut zip = ZIP.to_vec();
    zip.push(1);
    identity(list_bytes("zip", &zip), "ARCHIVE_TRAILING_DATA");
    let zip = call(
        ArchiveWriteBytes,
        0,
        &[&text("zip"), &dict([("x", bytes(b"ok"))]), &text("store")],
    )
    .unwrap();
    let mut zip = array_bytes(&zip);
    zip[31] ^= 1;
    assert_eq!(array_names(list_bytes("zip", &zip).unwrap()), ["x"]);
    identity(read_bytes("zip", &zip, "x"), "ARCHIVE_CHECKSUM_MISMATCH");
    let scratch = Scratch::new();
    let input = scratch.fixture("crc.zip", &zip);
    let output = scratch.0.join("result");
    identity(
        call(
            ArchiveExtractFile,
            CAPABILITY_FILESYSTEM,
            &[&text("zip"), &input, &text("x"), &path_value(&output)],
        ),
        "ARCHIVE_CHECKSUM_MISMATCH",
    );
    assert!(!output.exists());
    assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
}

#[test]
/// ZIP 注释中的结束签名必须通过中央目录条目数和区间校验。
fn eocd_signature_inside_comment_is_not_a_second_directory() {
    let mut zip = ZIP.to_vec();
    let end = zip
        .windows(4)
        .rposition(|signature| signature == b"PK\x05\x06")
        .unwrap();
    let mut comment: [u8; 22] = zip[end..end + 22].try_into().unwrap();
    let central_size = u32::from_le_bytes(comment[12..16].try_into().unwrap());
    comment[12..16].copy_from_slice(&(central_size + 22).to_le_bytes());
    comment[20..22].fill(0);
    zip.truncate(end + 22);
    zip[end + 20..end + 22].copy_from_slice(&22u16.to_le_bytes());
    zip.extend_from_slice(&comment);
    assert_eq!(
        array_names(list_bytes("zip", &zip).unwrap()),
        ["empty/", "empty.bin", "é.bin"]
    );
}

#[test]
/// 结构阶段先报告路径冲突，再核对成员声明的展开额度。
fn path_conflict_precedes_declared_expansion_limit() {
    let format = text("zip");
    let input = dict([("name", bytes(b"a")), ("same", bytes(b"b"))]);
    let mut zip =
        array_bytes(&call(ArchiveWriteBytes, 0, &[&format, &input, &text("deflate")]).unwrap());
    let central = zip
        .windows(4)
        .rposition(|signature| signature == b"PK\x01\x02")
        .unwrap();
    let local = u32::from_le_bytes(zip[central + 42..central + 46].try_into().unwrap()) as usize;
    let oversized = ((budget::MIB + 1) as u32).to_le_bytes();
    zip[central + 24..central + 28].copy_from_slice(&oversized);
    zip[local + 22..local + 26].copy_from_slice(&oversized);
    identity(list_bytes("zip", &zip), "ARCHIVE_LIMIT_EXCEEDED");

    zip[central + 46..central + 50].copy_from_slice(b"NAME");
    zip[local + 30..local + 34].copy_from_slice(b"NAME");
    identity(list_bytes("zip", &zip), "ARCHIVE_NAME_CONFLICT");
}

#[test]
/// 验证条目数、展开总量、文件长度和扩容的拒绝边界。
fn rejects_limits_before_publication() {
    let format = text("zip");
    let store = text("store");
    let count = dict((0..=MAX_ENTRIES).map(|i| (i.to_string(), bytes(&[]))));
    identity(
        call(ArchiveWriteBytes, 0, &[&format, &count, &store]),
        "ARCHIVE_LIMIT_EXCEEDED",
    );
    let large = bytes(&vec![0; budget::MIB / 2 + 1]);
    let expanded = dict([("a", large.clone()), ("b", large)]);
    identity(
        call(
            ArchiveWriteBytes,
            0,
            &[&format, &expanded, &text("deflate")],
        ),
        "ARCHIVE_LIMIT_EXCEEDED",
    );
    let scratch = Scratch::new();
    let oversized = scratch.0.join("oversized");
    fs::File::create(&oversized)
        .unwrap()
        .set_len(Limits::FILE.archive as u64 + 1)
        .unwrap();
    identity(
        call(
            ArchiveListFile,
            CAPABILITY_FILESYSTEM,
            &[&format, &path_value(&oversized)],
        ),
        "ARCHIVE_LIMIT_EXCEEDED",
    );
    let memory = Memory::new(256);
    let mut buffer = Buffer::<u8>::with_capacity(&memory, 100).unwrap();
    assert_eq!(
        buffer.reserve(157).unwrap_err().code(),
        "ARCHIVE_LIMIT_EXCEEDED"
    );
    drop(buffer);
    assert!(memory.reserve(256).is_ok());
}

#[test]
/// 通过文件枚举触达字符串结果实际容量上限。
fn file_listing_checks_actual_unicode_result_capacity() {
    let scratch = Scratch::new();
    let format = text("zip");
    let method = text("store");
    let target = path_value(&scratch.0.join("long-names.zip"));
    let part = "n".repeat(250);
    let empty = text("");
    let entries = dict((0..2_040).map(|i| {
        (
            format!("é{i:04}/{part}/{part}/{part}/{part}/"),
            empty.clone(),
        )
    }));
    call(
        ArchiveWriteFile,
        CAPABILITY_FILESYSTEM,
        &[&format, &entries, &method, &target],
    )
    .unwrap();
    identity(
        call(ArchiveListFile, CAPABILITY_FILESYSTEM, &[&format, &target]),
        "ARCHIVE_LIMIT_EXCEEDED",
    );
}

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[test]
/// 父目录路径替换后，发布仍使用最初打开的目录对象。
fn publish_stays_in_the_opened_parent_after_the_path_is_replaced() {
    use std::io::Write;

    let scratch = Scratch::new();
    let parent = scratch.0.join("parent");
    let moved = scratch.0.join("moved");
    fs::create_dir(&parent).unwrap();
    let path = parent.join("destination");
    let mut checkpoint = || Ok::<_, ()>(());
    let memory = Memory::new(Limits::FILE.private);
    let mut call = Call::new(&mut checkpoint, Some(Instant::now()), Limits::FILE, &memory).unwrap();
    host::staged(
        host::destination(path.to_str().unwrap()).unwrap(),
        &mut call,
        |file, _| {
            file.write_all(b"verified").unwrap();
            fs::rename(&parent, &moved).unwrap();
            fs::create_dir(&parent).unwrap();
            Ok(())
        },
    )
    .unwrap();
    assert!(!path.exists());
    assert_eq!(fs::read(moved.join("destination")).unwrap(), b"verified");
    assert_eq!(moved.read_dir().unwrap().count(), 1);
}

#[test]
/// 现有目标及运行取消均清理暂存并保留原有状态。
fn existing_target_and_cancelled_commit_leave_no_temp() {
    let scratch = Scratch::new();
    let path = scratch.0.join("existing");
    fs::write(&path, b"old").unwrap();
    let format = text("ustar");
    let list = dict([("empty/", text(""))]);
    let method = text("store");
    identity(
        call(
            ArchiveWriteFile,
            CAPABILITY_FILESYSTEM,
            &[&format, &list, &method, &path_value(&path)],
        ),
        "FS_EXISTS",
    );
    assert_eq!(fs::read(&path).unwrap(), b"old");
    let target = scratch.0.join("cancelled");
    let output = path_value(&target);
    let result = execute(
        ArchiveWriteFile,
        &[&format, &list, &method, &output],
        CAPABILITY_FILESYSTEM,
        || {
            if scratch.0.read_dir().unwrap().count() > 1 {
                Err(17)
            } else {
                Ok(())
            }
        },
    );
    assert!(
        matches!(result, Err(Failure::Interrupted(17))),
        "{result:?}"
    );
    assert!(!target.exists());
    assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
    identity(
        call(ArchiveWriteFile, 0, &[&format, &list, &method, &output]),
        "X06-RUNTIME-026",
    );
    assert!(!target.exists());
}

#[test]
/// 两个调用同时发布同一目标，只保留胜者的完整内容。
fn concurrent_publication_keeps_one_complete_file() {
    use std::io::Write;
    use std::sync::mpsc;
    use std::time::Duration;

    let scratch = Scratch::new();
    let target = scratch.0.join("result");
    let (first_ready, first_done) = mpsc::channel();
    let (other_ready, other_done) = mpsc::channel();
    let contenders = [
        (b"first", first_ready, other_done),
        (b"other", other_ready, first_done),
    ];
    std::thread::scope(|scope| {
        let writers = contenders.map(|(contents, ready, peer)| {
            let target = &target;
            scope.spawn(move || {
                let memory = Memory::new(Limits::FILE.private);
                let mut checkpoint = || Ok::<_, ()>(());
                let mut call =
                    Call::new(&mut checkpoint, Some(Instant::now()), Limits::FILE, &memory)
                        .unwrap();
                let result = host::staged(
                    host::destination(target.to_str().unwrap()).unwrap(),
                    &mut call,
                    move |file, _| {
                        file.write_all(contents).unwrap();
                        ready.send(()).unwrap();
                        peer.recv_timeout(Duration::from_secs(5)).unwrap();
                        Ok(())
                    },
                );
                (contents, result)
            })
        });
        let mut winner = None;
        for writer in writers {
            let (contents, result) = writer.join().unwrap();
            if result.is_ok() {
                assert!(winner.replace(contents).is_none());
            } else {
                identity(result.map(|()| RuntimeValue::None), "FS_EXISTS");
            }
        }
        assert_eq!(fs::read(&target).unwrap(), winner.unwrap());
    });
    assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
}

#[test]
#[ignore = "requires XIAO_ARCHIVE_PYTHON for the reference reader"]
/// 以 Python tarfile 和 zipfile 独立读取 Runtime 产物（嵌套、Unicode、前缀与空文件）。
fn python_reads_runtime_output() {
    let scratch = Scratch::new();
    let empty = scratch.fixture("empty.bin", b"");
    let hello = scratch.fixture("hello.bin", &[65, 0, 255]);
    let cafe = scratch.fixture("cafe.bin", b"cafe\x00\xff");
    let long = scratch.fixture("long.bin", &[65, 0, 255]);
    let child = scratch.fixture("child.bin", b"child\n");
    let long_name = format!("{}/child.bin", "d".repeat(120));
    let files = dict([
        ("café.txt", cafe),
        (long_name.as_str(), long),
        ("dir/", text("")),
        ("dir/child.bin", child),
        ("empty/", text("")),
        ("hello.bin", hello),
        ("zero.bin", empty),
    ]);
    for (format, method, name) in [
        ("ustar", "store", "ustar.tar"),
        ("zip", "store", "store.zip"),
        ("zip", "deflate", "deflate.zip"),
    ] {
        let target = scratch.0.join(name);
        call(
            ArchiveWriteFile,
            CAPABILITY_FILESYSTEM,
            &[&text(format), &files, &text(method), &path_value(&target)],
        )
        .unwrap();
        // 相同输入必须产生逐字节相同的归档。
        let repeated = scratch.0.join(format!("repeat-{name}"));
        call(
            ArchiveWriteFile,
            CAPABILITY_FILESYSTEM,
            &[&text(format), &files, &text(method), &path_value(&repeated)],
        )
        .unwrap();
        assert_eq!(fs::read(&target).unwrap(), fs::read(&repeated).unwrap());
        fs::remove_file(&repeated).unwrap();
    }
    let script = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../tests/fixtures/docs/archive/fixtures.py");
    let output = std::process::Command::new(
        std::env::var_os("XIAO_ARCHIVE_PYTHON").expect("XIAO_ARCHIVE_PYTHON"),
    )
    .arg(script)
    .arg("--check")
    .arg(&scratch.0)
    .output()
    .unwrap();
    assert!(output.status.success(), "{output:?}");
}
