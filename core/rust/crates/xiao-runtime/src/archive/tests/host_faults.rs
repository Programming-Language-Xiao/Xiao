//! 在实际文件调用的边界验证失败、控制点和发布。

use std::cell::Cell;
use std::io::{Error as IoError, ErrorKind, Write};
use std::rc::Rc;
use std::time::Duration;

use super::*;
use host::faults::{Step, with as with_fault};

const PRIVATE: &str = "private-path-and-payload";

/// 从 Runtime 失败中取出原诊断，并扫描其附属链。
fn report(result: Result<RuntimeValue, ()>, code: &str) -> RuntimeError {
    let Err(Failure::Runtime(error)) = result else {
        panic!("expected {code}, got {result:?}");
    };
    assert_eq!(error.code(), code, "{error:?}");
    assert!(!format!("{:?}", error.report()).contains(PRIVATE));
    error
}

#[test]
/// 授权检查必须比根回调、错误参数和宿主打开更早。
fn denied_capability_does_not_enter_host_or_root_checkpoint() {
    with_fault(
        |_| panic!("denied operation reached a host primitive"),
        || {
            identity(
                execute(
                    ArchiveListFile,
                    &[&text("wrong"), &text("missing")],
                    0,
                    || panic!("denied operation reached a checkpoint"),
                ),
                "X06-RUNTIME-026",
            );
            identity(
                execute(
                    ArchiveListFile,
                    &[&text("wrong"), &RuntimeValue::None],
                    0,
                    || panic!("invalid call reached a checkpoint"),
                ),
                "X06-RUNTIME-002",
            );
        },
    );
}

#[test]
/// 许可拒绝、部分写入之后磁盘满、以及清刷失败均禁止发布。
fn open_write_and_sync_fail_closed() {
    let scratch = Scratch::new();
    let input = scratch.fixture("source.tar", TAR);
    let output_path = scratch.0.join("result");
    let output = path_value(&output_path);
    let extract = || {
        call(
            ArchiveExtractFile,
            CAPABILITY_FILESYSTEM,
            &[&text("ustar"), &input, &text("é.bin"), &output],
        )
    };
    for (target_step, kind) in [
        (Step::OpenInput, ErrorKind::PermissionDenied),
        (Step::Sync, ErrorKind::StorageFull),
    ] {
        let result = with_fault(
            move |step| {
                if step == target_step {
                    Err(IoError::new(kind, PRIVATE))
                } else {
                    Ok(())
                }
            },
            extract,
        );
        report(result, "FS_IO_FAILED");
        assert!(!output_path.exists());
        assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
    }

    let manifest = dict([("empty/", text(""))]);
    let writes = Rc::new(Cell::new(0));
    let calls = Rc::clone(&writes);
    let result = with_fault(
        move |step| {
            if step == Step::Write {
                calls.set(calls.get() + 1);
                if calls.get() == 2 {
                    return Err(IoError::new(ErrorKind::StorageFull, PRIVATE));
                }
            }
            Ok(())
        },
        || {
            call(
                ArchiveWriteFile,
                CAPABILITY_FILESYSTEM,
                &[&text("ustar"), &manifest, &text("store"), &output],
            )
        },
    );
    report(result, "FS_IO_FAILED");
    assert_eq!(writes.get(), 2);
    assert!(!output_path.exists());
    assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
    extract().unwrap();
    assert_eq!(fs::read(output_path).unwrap(), [65, 0, 255]);
}

#[test]
/// 已打开的输入缩短到负载中间，实际正数短读后遇到 EOF 并回收暂存。
fn short_read_after_staging_is_io_failure() {
    let scratch = Scratch::new();
    let source_path = scratch.0.join("source.zip");
    let output = scratch.0.join("result");
    let zip = array_bytes(
        &call(
            ArchiveWriteBytes,
            0,
            &[
                &text("zip"),
                &dict([("x", bytes(b"abcdef"))]),
                &text("store"),
            ],
        )
        .unwrap(),
    );
    fs::write(&source_path, zip).unwrap();
    let parent = scratch.0.clone();
    // Open the truncation handle before invoking archive; the Runtime input still opens it once.
    let writer = fs::OpenOptions::new()
        .write(true)
        .open(&source_path)
        .unwrap();
    let reads = Rc::new(Cell::new(0));
    let during_payload = Rc::clone(&reads);
    let result = with_fault(
        move |step| {
            if step == Step::Read && parent.read_dir().unwrap().count() == 2 {
                during_payload.set(during_payload.get() + 1);
                if during_payload.get() == 1 {
                    writer.set_len(33)?; // 30-byte header, one-byte name, two remaining payload bytes.
                }
            }
            Ok(())
        },
        || {
            call(
                ArchiveExtractFile,
                CAPABILITY_FILESYSTEM,
                &[
                    &text("zip"),
                    &path_value(&source_path),
                    &text("x"),
                    &path_value(&output),
                ],
            )
        },
    );
    report(result, "FS_IO_FAILED");
    assert_eq!(reads.get(), 2);
    assert!(!output.exists());
    assert_eq!(scratch.0.read_dir().unwrap().count(), 1);
}

#[test]
/// 取消、普通错误和 Fatal 各保留主错误，持续拒绝时有限重试且残留有诊断。
fn persistent_cleanup_fault_keeps_primary_and_never_publishes() {
    let scratch = Scratch::new();
    let output = scratch.0.join("result");
    let runtime = || Failure::Runtime(Error::Checksum.into());
    let fatal = || Failure::Fatal(crate::FatalError::internal("codec failure"));
    let cancelled = || Failure::Interrupted(77);
    for (case, primary) in [
        ("runtime", runtime as fn() -> _),
        ("fatal", fatal),
        ("cancel", cancelled),
    ] {
        let attempts = Rc::new(Cell::new(0));
        let calls = Rc::clone(&attempts);
        let memory = Memory::new(Limits::FILE.private);
        let mut checkpoint = || Ok::<_, u8>(());
        let mut call =
            Call::new(&mut checkpoint, Some(Instant::now()), Limits::FILE, &memory).unwrap();
        let result = with_fault(
            move |step| {
                if step == Step::Discard {
                    calls.set(calls.get() + 1);
                    return Err(IoError::new(ErrorKind::PermissionDenied, PRIVATE));
                }
                Ok(())
            },
            || {
                host::staged(
                    host::destination(output.to_str().unwrap()).unwrap(),
                    &mut call,
                    |file, _| {
                        file.write_all(b"partial").unwrap();
                        Err(primary())
                    },
                )
            },
        );
        let cleanup = match (case, result) {
            ("runtime", Err(Failure::Runtime(error))) => {
                assert_eq!(error.code(), "ARCHIVE_CHECKSUM_MISMATCH");
                error.report().suppressed
            }
            ("fatal", Err(Failure::Fatal(error))) => {
                assert_eq!(error.code(), crate::FATAL_INTERNAL_CODE);
                error.report().suppressed
            }
            ("cancel", Err(Failure::InterruptedWithCleanup(77, cleanup))) => vec![cleanup.report()],
            (_, result) => panic!("{case}: {result:?}"),
        };
        assert_eq!(cleanup.len(), 1);
        assert_eq!(cleanup[0].code, "FS_IO_FAILED");
        assert!(!format!("{cleanup:?}").contains(PRIVATE));
        assert_eq!(attempts.get(), 2);
        assert!(!output.exists());
        let leftovers: Vec<_> = scratch
            .0
            .read_dir()
            .unwrap()
            .map(|entry| entry.unwrap().path())
            .collect();
        assert_eq!(leftovers.len(), 1);
        assert_eq!(fs::read(&leftovers[0]).unwrap(), b"partial");
        fs::remove_file(&leftovers[0]).unwrap();
    }
}

#[test]
/// 模拟写失败时根控制先于本地超时，且任何失败均不提交目录项。
fn root_checkpoint_wins_over_host_error_and_local_deadline() {
    let scratch = Scratch::new();
    let output = scratch.0.join("result");
    let interrupted = Rc::new(Cell::new(false));
    let during_sync = Rc::clone(&interrupted);
    let result = with_fault(
        move |step| {
            if step == Step::Sync {
                during_sync.set(true);
                return Err(ErrorKind::StorageFull.into());
            }
            Ok(())
        },
        || {
            execute(
                ArchiveWriteFile,
                &[
                    &text("ustar"),
                    &dict([("empty/", text(""))]),
                    &text("store"),
                    &path_value(&output),
                ],
                CAPABILITY_FILESYSTEM,
                || if interrupted.get() { Err(77) } else { Ok(()) },
            )
        },
    );
    assert!(
        matches!(result, Err(Failure::Interrupted(77))),
        "{result:?}"
    );
    assert_eq!(scratch.0.read_dir().unwrap().count(), 0);

    let memory = Memory::new(Limits::FILE.private);
    let expired = Some(Instant::now() - Duration::from_secs(10));
    assert!(matches!(
        Call::new(&mut || Err(77), expired, Limits::FILE, &memory),
        Err(Failure::Interrupted(77))
    ));
    assert!(
        matches!(Call::new(&mut || Ok::<_, ()>(()), expired, Limits::FILE, &memory),
                     Err(Failure::Runtime(error)) if error.code() == "ARCHIVE_TIMEOUT")
    );
}
