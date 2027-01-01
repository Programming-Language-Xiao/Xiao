//! Python tarfile/zipfile 参考样本的内存与文件模式互操作回归。

use super::*;

const DATA: [u8; 3] = [65, 0, 255];
const REPEATED: [u8; 300] = [b'b'; 300];

/// 嵌套样本的规范名称顺序与期望正文。
fn nested_entries() -> Vec<(String, &'static [u8])> {
    vec![
        ("café.txt".to_owned(), b"cafe\x00\xff".as_slice()),
        ("datasets/".to_owned(), b"".as_slice()),
        ("datasets/2026/".to_owned(), b"".as_slice()),
        ("datasets/2026/notes.txt".to_owned(), b"notes\n".as_slice()),
        (format!("{}/child.bin", "d".repeat(120)), DATA.as_slice()),
        ("empty.bin".to_owned(), b"".as_slice()),
        (
            "nested/日本語.txt".to_owned(),
            b"\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e".as_slice(),
        ),
    ]
}

/// 仅 Store 样本的规范名称顺序与期望正文。
fn store_entries() -> Vec<(String, &'static [u8])> {
    vec![
        ("a.txt".to_owned(), DATA.as_slice()),
        ("dir/".to_owned(), b"".as_slice()),
        ("dir/b.bin".to_owned(), REPEATED.as_slice()),
        ("empty.bin".to_owned(), b"".as_slice()),
        ("日本語.txt".to_owned(), b"japanese".as_slice()),
    ]
}

/// 同时核对内存与文件入口的枚举、读取和提取。
fn check_fixture(scratch: &Scratch, format: &str, data: &[u8], entries: &[(String, &[u8])]) {
    let before = scratch.0.read_dir().unwrap().count();
    let expected: Vec<String> = entries.iter().map(|(name, _)| name.clone()).collect();
    assert_eq!(array_names(list_bytes(format, data).unwrap()), expected);
    let input = scratch.fixture(&format!("{format}-fixture.arc"), data);
    let format_value = text(format);
    assert_eq!(
        array_names(
            call(
                ArchiveListFile,
                CAPABILITY_FILESYSTEM,
                &[&format_value, &input]
            )
            .unwrap()
        ),
        expected
    );
    for (name, content) in entries {
        if name.ends_with('/') {
            identity(read_bytes(format, data, name), "ARCHIVE_UNSUPPORTED");
            continue;
        }
        assert_eq!(
            array_bytes(&read_bytes(format, data, name).unwrap()),
            *content,
            "{format} {name}"
        );
        let target = scratch.0.join("extracted.bin");
        call(
            ArchiveExtractFile,
            CAPABILITY_FILESYSTEM,
            &[&format_value, &input, &text(name), &path_value(&target)],
        )
        .unwrap();
        assert_eq!(fs::read(&target).unwrap(), *content, "{format} {name}");
        fs::remove_file(&target).unwrap();
    }
    fs::remove_file(scratch.0.join(format!("{format}-fixture.arc"))).unwrap();
    assert_eq!(scratch.0.read_dir().unwrap().count(), before);
}

#[test]
/// Python 空归档与嵌套归档在两个载体与文件模式均可枚举、读取和提取。
fn python_empty_nested_and_store_fixtures() {
    let scratch = Scratch::new();
    for (format, data) in [("ustar", EMPTY_TAR), ("zip", EMPTY_ZIP)] {
        assert!(array_names(list_bytes(format, data).unwrap()).is_empty());
        let input = scratch.fixture(&format!("{format}-empty.arc"), data);
        let format_value = text(format);
        assert!(
            array_names(
                call(
                    ArchiveListFile,
                    CAPABILITY_FILESYSTEM,
                    &[&format_value, &input]
                )
                .unwrap()
            )
            .is_empty()
        );
    }
    for (format, data) in [("ustar", NESTED_TAR), ("zip", NESTED_ZIP)] {
        check_fixture(&scratch, format, data, &nested_entries());
    }
    check_fixture(&scratch, "zip", STORE_ZIP, &store_entries());
}
