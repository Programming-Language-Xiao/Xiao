//! 含等号的额度边界，以及只能在文件载体或独立计量器上触达的限额。

use std::io::{Seek, SeekFrom, Write};

use super::vectors::{Member, extra, long_name, zip, zip_into};
use super::*;
use budget::MIB;

/// 按顺序返回 N-1、N、N+1 及相应的接纳结果。
fn neighbours(n: usize) -> [(usize, bool); 3] {
    [(n - 1, true), (n, true), (n + 1, false)]
}

/// 连同固定资源名称验证错误身份，区分同族的多个额度。
fn edge(result: Result<RuntimeValue, ()>, allowed: bool, resource: &str) {
    match (allowed, result) {
        (true, Ok(_)) => {}
        (false, Err(Failure::Runtime(error))) => {
            assert_eq!(
                error.code(),
                "ARCHIVE_LIMIT_EXCEEDED",
                "{resource}: {error:?}"
            );
            assert!(error.message().contains(resource), "{resource}: {error:?}");
        }
        (_, result) => panic!("{resource}, allowed={allowed}: {result:?}"),
    }
}

/// 用真实文件进入相同的 ZIP 结构检查。
fn list_file(path: &Path) -> Result<RuntimeValue, ()> {
    call(
        ArchiveListFile,
        CAPABILITY_FILESYSTEM,
        &[&text("zip"), &path_value(path)],
    )
}

/// 同一 ZIP 结构边界走内存与文件入口各一次。
fn both(scratch: &Scratch, fixture: &[u8], allowed: bool, resource: &str) {
    edge(list_bytes("zip", fixture), allowed, resource);
    let file = scratch.0.join("matrix.zip");
    fs::write(&file, fixture).unwrap();
    edge(list_file(&file), allowed, resource);
}

#[test]
/// 测试两个载体的归档体积上下界，ZIP Store 头尾额外占 100 字节。
fn archive_size_input_and_output() {
    const ONE_MEMBER: usize = 100;
    let format = text("zip");
    let store = text("store");
    for (size, allowed) in neighbours(Limits::MEMORY.archive) {
        let raw = vec![3; size - ONE_MEMBER];
        let fixture = zip(&[Member::store(b"a", &raw)], b"");
        assert_eq!(fixture.len(), size);
        edge(list_bytes("zip", &fixture), allowed, "内存归档输入字节");
        let manifest = dict([("a", bytes(&raw))]);
        let result = call(ArchiveWriteBytes, 0, &[&format, &manifest, &store]);
        if let Ok(value) = &result {
            assert_eq!(array_bytes(value), fixture);
        }
        edge(result, allowed, "归档或提取输出字节");
    }

    let scratch = Scratch::new();
    let first = scratch.0.join("first.bin");
    let second = scratch.0.join("second.bin");
    let fixture = scratch.0.join("matrix.zip");
    let output = scratch.0.join("output.zip");
    let first_len = Limits::FILE.member;
    fs::File::create(&first)
        .unwrap()
        .set_len(first_len as u64)
        .unwrap();
    // Two one-byte names, two local and central records, one EOCD.
    const TWO_MEMBERS: usize = 178;
    for (size, allowed) in neighbours(Limits::FILE.archive) {
        let second_len = size - first_len - TWO_MEMBERS;
        fs::File::create(&second)
            .unwrap()
            .set_len(second_len as u64)
            .unwrap();
        zip_into(
            &mut fs::File::create(&fixture).unwrap(),
            &[
                Member {
                    hole: first_len,
                    plain: first_len,
                    ..Member::empty(b"a")
                },
                Member {
                    hole: second_len,
                    plain: second_len,
                    ..Member::empty(b"b")
                },
            ],
            b"",
        );
        assert_eq!(fs::metadata(&fixture).unwrap().len(), size as u64);
        edge(list_file(&fixture), allowed, "文件输入字节");
        let manifest = dict([("a", path_value(&first)), ("b", path_value(&second))]);
        let result = call(
            ArchiveWriteFile,
            CAPABILITY_FILESYSTEM,
            &[&format, &manifest, &store, &path_value(&output)],
        );
        edge(result, allowed, "归档或提取输出字节");
        if allowed {
            assert_eq!(fs::metadata(&output).unwrap().len(), size as u64);
            assert_eq!(array_names(list_file(&output).unwrap()), ["a", "b"]);
            fs::remove_file(&output).unwrap();
        }
        assert!(!output.exists());
        assert_eq!(scratch.0.read_dir().unwrap().count(), 3);
    }
}

#[test]
/// 用压缩声明独立穿过单成员与全包上限，枚举只读取结构。
fn declared_member_and_total_expansion() {
    let scratch = Scratch::new();
    let path = scratch.0.join("declared.zip");
    let names = [b"a", b"b", b"c", b"d", b"e"];
    for (file, limits) in [(false, Limits::MEMORY), (true, Limits::FILE)] {
        let check = |sizes: &[usize], allowed, resource| {
            let members: Vec<_> = sizes
                .iter()
                .zip(names)
                .map(|(&plain, name)| Member {
                    hole: plain.saturating_sub(MIB).div_ceil(200).max(2),
                    ..Member::deflate(name, b"", plain, 0)
                })
                .collect();
            let result = if file {
                zip_into(&mut fs::File::create(&path).unwrap(), &members, b"");
                list_file(&path)
            } else {
                list_bytes("zip", &zip(&members, b""))
            };
            edge(result, allowed, resource);
        };
        for (size, allowed) in neighbours(limits.member) {
            check(&[size], allowed, "单文件展开字节");
        }
        // Five pieces keep every member below or equal to the single-member limit.
        let quarter = limits.expanded / 4;
        for (size, allowed) in neighbours(limits.expanded) {
            check(
                &[
                    quarter,
                    quarter,
                    quarter,
                    quarter - 2,
                    size - (limits.expanded - 2),
                ],
                allowed,
                "整包展开字节",
            );
        }
    }
}

#[test]
/// 两种模式各测 4,095、4,096、4,097 条，包含真正的显式目录。
fn entry_count_on_read_and_write() {
    let scratch = Scratch::new();
    let target = scratch.0.join("written.zip");
    let format = text("zip");
    let store = text("store");
    for (count, allowed) in neighbours(4_096) {
        let names: Vec<_> = (0..count).map(|i| format!("n{i:04}/")).collect();
        let members: Vec<_> = names
            .iter()
            .map(|name| Member::empty(name.as_bytes()))
            .collect();
        both(&scratch, &zip(&members, b""), allowed, "归档条目数");
        let empty = bytes(&[]);
        let manifest = dict(names.iter().map(|name| (name.as_str(), empty.clone())));
        edge(
            call(ArchiveWriteBytes, 0, &[&format, &manifest, &store]),
            allowed,
            "归档条目数",
        );
        let empty = text("");
        let manifest = dict(names.iter().map(|name| (name.as_str(), empty.clone())));
        edge(
            call(
                ArchiveWriteFile,
                CAPABILITY_FILESYSTEM,
                &[&format, &manifest, &store, &path_value(&target)],
            ),
            allowed,
            "归档条目数",
        );
        if allowed {
            assert_eq!(array_names(list_file(&target).unwrap()).len(), count);
            fs::remove_file(&target).unwrap();
        }
        assert!(!target.exists());
    }
}

#[test]
/// 逐一测试路径深度、原始/NFC 分量及全名的字节上限。
fn path_size_and_normalization_edges() {
    let scratch = Scratch::new();
    for (count, allowed) in neighbours(32) {
        let name = vec!["n"; count].join("/");
        both(
            &scratch,
            &zip(&[Member::empty(name.as_bytes())], b""),
            allowed,
            "路径分量数",
        );
    }
    for (len, allowed) in neighbours(255) {
        for name in ["n".repeat(len), format!("̈́{}", "n".repeat(len - 4))] {
            both(
                &scratch,
                &zip(&[Member::empty(name.as_bytes())], b""),
                allowed,
                "路径分量字节",
            );
        }
    }
    for (len, allowed) in neighbours(1_024) {
        let raw = long_name("p", len);
        let grows = long_name("̈́", len - 2);
        for name in [raw, grows] {
            both(
                &scratch,
                &zip(&[Member::empty(name.as_bytes())], b""),
                allowed,
                "归档名称字节",
            );
        }
    }
}

#[test]
/// 累计名称限制能经文件结构触达，内存则先被 1 MiB 外层输入挡住。
fn cumulative_original_and_canonical_name_sizes() {
    const COUNT: usize = 2_048;
    let scratch = Scratch::new();
    let path = scratch.0.join("long-names.zip");
    for (canonical_only, resource) in [(false, "原名称累计字节"), (true, "规范名称累计字节")]
    {
        for (size, allowed) in neighbours(2 * MIB) {
            let last = if size < 2 * MIB { 1_023 } else { 1_024 };
            let mut names: Vec<_> = (0..COUNT)
                .map(|i| {
                    long_name(
                        &format!("n{i:04}"),
                        if i + 1 == COUNT { last } else { 1_024 },
                    )
                })
                .collect();
            if canonical_only {
                // NFC expands the leading non-composing mark by two bytes. Replacing two
                // ASCII bytes preserves the original length while growing the canonical name.
                names[0] = long_name("̈́n0000", 1_022);
            }
            if size > 2 * MIB {
                names.push("z".to_owned());
            }
            let members: Vec<_> = names
                .iter()
                .map(|name| Member::empty(name.as_bytes()))
                .collect();
            zip_into(&mut fs::File::create(&path).unwrap(), &members, b"");
            edge(list_file(&path), allowed, resource);
        }
    }
}

#[test]
/// 文件中央目录精确跨越 4 MiB，条目注释和名称均保持自己的额度。
fn central_directory_size() {
    let scratch = Scratch::new();
    let path = scratch.0.join("central.zip");
    let names: Vec<_> = (0..2_048)
        .map(|i| long_name(&format!("n{i:04}"), 979))
        .collect();
    let comment = [b'c'; 1_024];
    for (last, allowed) in neighbours(1_023) {
        let members: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, name)| Member {
                comment: &comment[..if i == 2_047 { last } else { 1_023 }],
                ..Member::empty(name.as_bytes())
            })
            .collect();
        zip_into(&mut fs::File::create(&path).unwrap(), &members, b"");
        edge(list_file(&path), allowed, "ZIP 中央目录");
    }
}

#[test]
/// 本地/中央 TLV 字节和项数、整包 TLV、两种注释分别跨界。
fn zip_metadata_edges() {
    let scratch = Scratch::new();
    for local in [true, false] {
        for (n, allowed) in neighbours(1_024) {
            let field = extra(n);
            let mut member = Member::empty(b"x");
            if local {
                member.local_extra = &field;
            } else {
                member.central_extra = &field;
            }
            both(
                &scratch,
                &zip(&[member], b""),
                allowed,
                "ZIP 头额外字段字节",
            );
        }
        for (n, allowed) in neighbours(16) {
            let fields = extra(5).repeat(n);
            let mut member = Member::empty(b"x");
            if local {
                member.local_extra = &fields;
            } else {
                member.central_extra = &fields;
            }
            both(&scratch, &zip(&[member], b""), allowed, "ZIP 头额外字段数");
        }
    }

    let names: Vec<_> = (0..257).map(|i| format!("n{i:03}")).collect();
    let full = extra(1_024);
    let almost = extra(1_019);
    for (last, allowed) in neighbours(5) {
        let remaining = extra(last);
        let members: Vec<_> = names
            .iter()
            .enumerate()
            .map(|(i, name)| Member {
                local_extra: match i {
                    0..=254 => &full,
                    256 => &remaining,
                    _ => b"",
                },
                central_extra: if i == 255 { &almost } else { b"" },
                ..Member::empty(name.as_bytes())
            })
            .collect();
        both(
            &scratch,
            &zip(&members, b""),
            allowed,
            "ZIP 累计额外字段字节",
        );
    }
    for (len, allowed) in neighbours(1_024) {
        let comment = vec![b'c'; len];
        both(
            &scratch,
            &zip(
                &[Member {
                    comment: &comment,
                    ..Member::empty(b"x")
                }],
                b"",
            ),
            allowed,
            "ZIP 条目注释",
        );
    }
    for (len, allowed) in neighbours(4_096) {
        both(
            &scratch,
            &zip(&[], &vec![b'c'; len]),
            allowed,
            "ZIP EOCD 注释",
        );
    }
}

/// 生成一个声明指定大小的合法 USTAR 头。
fn ustar_header(name: &str, size: usize) -> [u8; 512] {
    let mut header = tar::Header::new_ustar();
    header.set_path(name).unwrap();
    header.set_mode(0o644);
    header.set_uid(0);
    header.set_gid(0);
    header.set_mtime(0);
    header.set_size(size as u64);
    header.set_entry_type(tar::EntryType::Regular);
    header.set_cksum();
    *header.as_bytes()
}

/// 在稀疏文件上写入两个 USTAR 头并精确控制归档总长；数据区和结束块保持全零。
fn sparse_ustar(path: &Path, first: usize, second: usize, total: usize) {
    let mut file = fs::File::create(path).unwrap();
    file.write_all(&ustar_header("a", first)).unwrap();
    file.seek(SeekFrom::Start((512 + first) as u64)).unwrap();
    file.write_all(&ustar_header("b", second)).unwrap();
    file.set_len(total as u64).unwrap();
}

#[test]
/// USTAR 归档总长只能按 512 字节步进；在内存与文件模式核对最近 N-1、N、N+1。
fn ustar_archive_size_edges_both_modes() {
    let scratch = Scratch::new();
    // 内存模式：一个普通文件头加数据、填充与两个结束块。
    for (size, allowed) in [(MIB - 512, true), (MIB, true), (MIB + 512, false)] {
        let payload = size - 1_536;
        let mut archive = vec![0u8; size];
        archive[..512].copy_from_slice(&ustar_header("a", payload));
        assert!(archive[512 + payload..].iter().all(|&byte| byte == 0));
        edge(list_bytes("ustar", &archive), allowed, "内存归档输入字节");
        let mut raw = vec![0u8; payload];
        if !allowed {
            raw.push(0);
        }
        edge(
            call(
                ArchiveWriteBytes,
                0,
                &[&text("ustar"), &dict([("a", bytes(&raw))]), &text("store")],
            ),
            allowed,
            "归档或提取输出字节",
        );
    }

    // 文件模式：随机读取稀疏头以无大块分配地触达 128 MiB 输入与输出上限。
    let first = scratch.0.join("first.bin");
    let second = scratch.0.join("second.bin");
    let archive = scratch.0.join("sparse.tar");
    let output = scratch.0.join("written.tar");
    fs::File::create(&first)
        .unwrap()
        .set_len(Limits::FILE.member as u64)
        .unwrap();
    for (size, allowed) in [
        (Limits::FILE.archive - 512, true),
        (Limits::FILE.archive, true),
        (Limits::FILE.archive + 512, false),
    ] {
        let second_len = size - Limits::FILE.member - 2_048;
        assert_eq!(second_len % 512, 0);
        fs::File::create(&second)
            .unwrap()
            .set_len(second_len as u64)
            .unwrap();
        sparse_ustar(&archive, Limits::FILE.member, second_len, size);
        assert_eq!(fs::metadata(&archive).unwrap().len(), size as u64);
        edge(
            call(
                ArchiveListFile,
                CAPABILITY_FILESYSTEM,
                &[&text("ustar"), &path_value(&archive)],
            ),
            allowed,
            "文件输入字节",
        );
        let manifest = dict([("a", path_value(&first)), ("b", path_value(&second))]);
        let result = call(
            ArchiveWriteFile,
            CAPABILITY_FILESYSTEM,
            &[
                &text("ustar"),
                &manifest,
                &text("store"),
                &path_value(&output),
            ],
        );
        edge(result, allowed, "归档或提取输出字节");
        if allowed {
            assert_eq!(fs::metadata(&output).unwrap().len(), size as u64);
            assert_eq!(
                array_names(
                    call(
                        ArchiveListFile,
                        CAPABILITY_FILESYSTEM,
                        &[&text("ustar"), &path_value(&output)],
                    )
                    .unwrap()
                ),
                ["a", "b"]
            );
            fs::remove_file(&output).unwrap();
        } else {
            assert!(!output.exists());
        }
    }
}

#[test]
/// 测试 Deflate 声明的实际文件边界，并直接验证内存模式中被展开限额遮挡的公式。
fn deflate_ratio_edges() {
    let scratch = Scratch::new();
    let compressed = [1; 1024];
    let expected = MIB + 200 * compressed.len();
    for (plain, allowed) in neighbours(expected) {
        let fixture = zip(&[Member::deflate(b"x", &compressed, plain, 0)], b"");
        edge(
            list_file(&scratch_path(&scratch, &fixture)),
            allowed,
            "ZIP Deflate 展开比",
        );
        edge(list_bytes("zip", &fixture), false, "单文件展开字节");
        edge(
            codec::validate_ratio(Method::Deflate, plain, compressed.len())
                .map(|()| RuntimeValue::None)
                .map_err(Failure::Runtime),
            allowed,
            "ZIP Deflate 展开比",
        );
    }
}

/// 写一份便于枚举的临时夹具。
fn scratch_path(scratch: &Scratch, fixture: &[u8]) -> PathBuf {
    let path = scratch.0.join("ratio.zip");
    fs::write(&path, fixture).unwrap();
    path
}

#[test]
/// 不可压缩 Deflate 写出超过内存输出上限时须返回可捕获额度错误。
fn deflate_write_output_overflow_is_limited() {
    let mut state = 0x9e37_79b9_7f4a_7c15u64;
    let mut raw = vec![0u8; MIB - 100];
    for byte in &mut raw {
        state ^= state << 13;
        state ^= state >> 7;
        state ^= state << 17;
        *byte = (state >> 32) as u8;
    }
    let result = call(
        ArchiveWriteBytes,
        0,
        &[&text("zip"), &dict([("x", bytes(&raw))]), &text("deflate")],
    );
    edge(result, false, "归档或提取输出字节");
}

#[test]
/// 宿主路径、ZIP 写端名称与 USTAR 读取条目数的剩余冻结边界。
fn host_path_zip_write_name_and_ustar_entry_edges() {
    for (len, allowed) in [(4_095, true), (4_096, true), (4_097, false)] {
        let long = "a".repeat(len);
        let result = call(
            ArchiveListFile,
            CAPABILITY_FILESYSTEM,
            &[&text("zip"), &text(&long)],
        );
        if allowed {
            match result {
                Err(Failure::Runtime(error)) => {
                    assert_eq!(error.code(), "FS_IO_FAILED", "{len}: {error:?}");
                }
                other => panic!("{len}: {other:?}"),
            }
        } else {
            edge(result, false, "宿主路径字节");
        }
    }
    let format = text("zip");
    let store = text("store");
    for (len, allowed) in [(1_023, true), (1_024, true), (1_025, false)] {
        let name = long_name("p", len);
        let result = call(
            ArchiveWriteBytes,
            0,
            &[&format, &dict([(name.as_str(), bytes(b"x"))]), &store],
        );
        if allowed {
            let archive = array_bytes(&result.unwrap());
            assert_eq!(array_names(list_bytes("zip", &archive).unwrap()), [name]);
        } else {
            edge(result, false, "归档名称字节");
        }
    }
    let scratch = Scratch::new();
    let path = scratch.0.join("entries.tar");
    for (count, allowed) in [(4_095, true), (4_096, true), (4_097, false)] {
        let mut archive = Vec::with_capacity((count + 2) * 512);
        for i in 0..count {
            archive.extend_from_slice(&ustar_header(&format!("n{i}"), 0));
        }
        archive.extend_from_slice(&[0; 1_024]);
        fs::write(&path, archive).unwrap();
        let result = call(
            ArchiveListFile,
            CAPABILITY_FILESYSTEM,
            &[&text("ustar"), &path_value(&path)],
        );
        if allowed {
            assert_eq!(array_names(result.unwrap()).len(), count);
        } else {
            edge(result, false, "归档条目数");
        }
    }
}

#[test]
/// 使用实际模式配置验证计量器，加一字节时由真实输入读取触发拒绝。
fn work_and_call_private_capacity() {
    for limits in [Limits::MEMORY, Limits::FILE] {
        for (size, allowed) in neighbours(limits.work_limit()) {
            let memory = Memory::new(limits.private);
            let mut checkpoint = || Ok(());
            let mut call = Call::new(&mut checkpoint, None, limits, &memory).unwrap();
            call.work(size - 1).unwrap();
            edge(
                Input::bytes(b"x")
                    .read(0, &mut [0], &mut call)
                    .map(|()| RuntimeValue::None),
                allowed,
                "累计字节工作量",
            );
        }
        for (size, allowed) in neighbours(limits.private) {
            let memory = Memory::new(limits.private);
            let first = memory.reserve(limits.private / 2).unwrap();
            let result = memory.reserve(size - limits.private / 2);
            edge(
                result.map(|_| RuntimeValue::None).map_err(Failure::Runtime),
                allowed,
                "归档私有内存",
            );
            drop(first);
            assert!(memory.reserve(limits.private).is_ok());
        }
    }
}
