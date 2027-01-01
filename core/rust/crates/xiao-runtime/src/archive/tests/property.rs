//! 固定种子属性回归：清单往返差分与 Unicode NFC/折叠不变式。

use super::*;

/// 固定种子 xorshift，保证每次运行生成相同输入。
struct Random(u64);

impl Random {
    fn next(&mut self) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 >> 32) as usize
    }

    fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.next() as u8).collect()
    }
}

/// 一条随机清单项：名称、是否为目录及文件正文。
struct Item {
    name: String,
    directory: bool,
    payload: Vec<u8>,
}

/// 生成一组互不冲突且已为 NFC 的名称，覆盖 ASCII、Unicode 与目录。
fn manifest(seed: &mut Random) -> Vec<Item> {
    let count = 1 + seed.next() % 10;
    let mut items = Vec::with_capacity(count);
    for index in 0..count {
        let kind = seed.next() % 6;
        let directory = kind == 4;
        let name = match kind {
            0 => format!("f{index}.bin"),
            1 => format!("café-{index}.txt"),
            2 => format!("日本-{index}.dat"),
            3 => format!("Straße-{index}"),
            4 => format!("d{index}/"),
            _ => format!("Ω-{index}.bin"),
        };
        let payload = if directory {
            Vec::new()
        } else {
            let len = seed.next() % 320;
            seed.bytes(len)
        };
        items.push(Item {
            name,
            directory,
            payload,
        });
    }
    items
}

/// 清单值的排序结果与容器交付顺序一致。
fn sorted_names(items: &[Item]) -> Vec<String> {
    let mut names: Vec<String> = items.iter().map(|item| item.name.clone()).collect();
    names.sort();
    names
}

#[test]
/// 固定种子清单在三种格式/方法下确定写出、枚举一致并逐条读回正文。
fn random_manifests_round_trip_deterministically() {
    let mut seed = Random(0x2545_f491_4f6c_dd1d);
    let scratch = Scratch::new();
    for iteration in 0..24 {
        let items = manifest(&mut seed);
        let names = sorted_names(&items);
        for (format, method) in [("ustar", "store"), ("zip", "store"), ("zip", "deflate")] {
            let entries = dict(items.iter().map(|item| {
                (
                    item.name.clone(),
                    if item.directory {
                        bytes(&[])
                    } else {
                        bytes(&item.payload)
                    },
                )
            }));
            let format_value = text(format);
            let method_value = text(method);
            let args = [&format_value, &entries, &method_value];
            let first = call(ArchiveWriteBytes, 0, &args).unwrap();
            let second = call(ArchiveWriteBytes, 0, &args).unwrap();
            let archive = array_bytes(&first);
            assert_eq!(
                archive,
                array_bytes(&second),
                "确定性 {format}/{method}/{iteration}"
            );
            assert_eq!(
                array_names(list_bytes(format, &archive).unwrap()),
                names,
                "枚举 {format}/{method}/{iteration}"
            );
            for item in &items {
                if item.directory {
                    identity(
                        read_bytes(format, &archive, &item.name),
                        "ARCHIVE_UNSUPPORTED",
                    );
                } else {
                    assert_eq!(
                        array_bytes(&read_bytes(format, &archive, &item.name).unwrap()),
                        item.payload,
                        "读取 {format}/{method}/{iteration}/{}",
                        item.name
                    );
                }
            }
        }
    }
    // 文件模式抽样同样覆盖三种格式/方法和真实暂存发布清理。
    let mut seed = Random(0x9e37_79b9_7f4a_7c15);
    for iteration in 0..8 {
        let items = manifest(&mut seed);
        let names = sorted_names(&items);
        let mut values = Vec::with_capacity(items.len());
        for item in &items {
            if item.directory {
                values.push((item.name.clone(), text("")));
            } else {
                let source = scratch.0.join(format!("src-{iteration}-{}", values.len()));
                fs::write(&source, &item.payload).unwrap();
                values.push((item.name.clone(), path_value(&source)));
            }
        }
        let entries = dict(values);
        for (format, method) in [("ustar", "store"), ("zip", "store"), ("zip", "deflate")] {
            let target = scratch
                .0
                .join(format!("out-{iteration}-{format}-{method}.arc"));
            call(
                ArchiveWriteFile,
                CAPABILITY_FILESYSTEM,
                &[&text(format), &entries, &text(method), &path_value(&target)],
            )
            .unwrap();
            assert_eq!(
                array_names(
                    call(
                        ArchiveListFile,
                        CAPABILITY_FILESYSTEM,
                        &[&text(format), &path_value(&target)],
                    )
                    .unwrap()
                ),
                names
            );
            for item in &items {
                if item.directory {
                    continue;
                }
                let extracted = scratch.0.join("extracted-property.bin");
                call(
                    ArchiveExtractFile,
                    CAPABILITY_FILESYSTEM,
                    &[
                        &text(format),
                        &path_value(&target),
                        &text(&item.name),
                        &path_value(&extracted),
                    ],
                )
                .unwrap();
                assert_eq!(fs::read(&extracted).unwrap(), item.payload);
                fs::remove_file(&extracted).unwrap();
            }
            fs::remove_file(&target).unwrap();
        }
    }
}

/// 断言两条 UTF-8 文本相等并保持输出在声明的分量上限内。
fn nfc_matches(expected: &str, actual: &str) {
    assert_eq!(actual, expected);
}

#[test]
/// NFC 与完全默认折叠幂等，已知等价值及长边界分量不越界、不 panic。
fn unicode_normalization_and_folding_invariants() {
    let mut out = [0u8; 4 * path::MAX_COMPONENT];
    let normalize = |text: &str, folded: bool, buffer: &mut [u8]| -> String {
        let size = super::super::unicode::nfc(text, folded, buffer);
        assert!(size <= buffer.len());
        std::str::from_utf8(&buffer[..size]).unwrap().to_owned()
    };
    // 已知组合与折叠等价。
    for (raw, expected) in [
        ("e\u{301}", "é"),
        ("E\u{301}", "É"),
        ("\u{1100}\u{1161}\u{11a8}", "각"),
        ("\u{212b}", "Å"),
        ("a\u{0308}\u{0323}", "ạ\u{0308}"),
    ] {
        nfc_matches(expected, &normalize(raw, false, &mut out));
    }
    for (raw, expected) in [
        ("Straße", "strasse"),
        ("ẞ", "ss"),
        ("Σ", "σ"),
        ("ς", "σ"),
        ("K", "k"),
        ("ﬃ", "ffi"),
        ("İ", "i\u{307}"),
    ] {
        nfc_matches(expected, &normalize(raw, true, &mut out));
    }
    // 固定种子的组合序列：结果合法 UTF-8，NFC/折叠各自幂等且不越界。
    let pool: [&str; 22] = [
        "a", "e", "o", "u", "n", "A", "E", "Σ", "σ", "ς", "K", "K", "Å", "é", "ß", "ẞ", "ǅ", "İ",
        "\u{0300}", "\u{0301}", "\u{0308}", "\u{0327}",
    ];
    let mut seed = Random(0x0ddc_0ffe_e15e_beef);
    for _ in 0..512 {
        let mut text = String::new();
        let parts = 1 + seed.next() % 16;
        for _ in 0..parts {
            let part = pool[seed.next() % pool.len()];
            if text.len() + part.len() > 240 {
                break;
            }
            text.push_str(part);
        }
        let nfc = normalize(&text, false, &mut out);
        nfc_matches(&nfc, &normalize(&nfc, false, &mut out));
        let folded = normalize(&text, true, &mut out);
        nfc_matches(&folded, &normalize(&folded, true, &mut out));
    }
    // 接近 255 字节的展开分量仍能在固定 scratch 内完成。
    let marks = "\u{0344}".repeat(127);
    assert!(marks.len() <= path::MAX_COMPONENT);
    let expanded = normalize(&marks, false, &mut out);
    assert!(expanded.len() <= 4 * path::MAX_COMPONENT);
    nfc_matches(&expanded, &normalize(&expanded, false, &mut out));
    let folded = normalize(&marks, true, &mut out);
    nfc_matches(&folded, &normalize(&folded, true, &mut out));
}
