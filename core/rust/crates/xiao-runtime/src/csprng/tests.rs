//! 验证冻结的检查顺序、系统熵调用与失败清理。

use std::cell::Cell;
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

use xiao_diagnostics::CAPABILITY_UNAVAILABLE_CODE;
use xiao_intrinsics::{CAPABILITY_CRYPTO, DEFAULT_CAPABILITY_MASK};

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::crypto::{BUDGET_TEST_LOCK, MAX_OPERATION_BYTES, MAX_PROTECTED_BYTES, protected_bytes};
use crate::operation_control::Failure;
use crate::{ALLOCATION_CODE, CONCURRENCY_CANCELLED_CODE, TYPE_MISMATCH_CODE};

thread_local! {
    /// 记录本测试线程最近一次秘密缓冲擦除的长度与全零标记。
    static CLEANUP: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
}

/// 在缓冲释放前记录是否已完整擦除，只保留长度与判断结果。
pub(super) fn observe_cleanup(bytes: &[u8]) {
    CLEANUP.set(Some((bytes.len(), bytes.iter().all(|&byte| byte == 0))));
}

/// 串行回放 CSPRNG 的校验、熵源、并发和失败清理契约。
#[test]
fn frozen_contract() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    validation_order();
    system_source();
    resource_limits();
    concurrent_entropy();
    short_reads_and_failures();
    allocation_failure();
    interruptions();
}

/// 模拟始终允许继续执行的运行检查点。
fn ready() -> CheckpointResult<&'static str> {
    Ok(())
}

/// 以已授权的整数请求和指定测试熵源执行取熵内核。
fn run(
    count: i64,
    checkpoint: impl FnMut() -> CheckpointResult<&'static str>,
    mut source: impl FnMut(&mut [u8]) -> Option<usize>,
) -> Result<SecretBytes, &'static str> {
    read_inner(
        &RuntimeValue::Int(count),
        CAPABILITY_CRYPTO,
        checkpoint,
        || Ok(()),
        Some(&mut source),
    )
}

/// 用固定字节填满请求切片，模拟一次完整的熵源写入。
fn full(dest: &mut [u8]) -> Option<usize> {
    dest.fill(0xa5);
    Some(dest.len())
}

/// 在意外访问熵源时立即令测试失败。
fn forbidden_source(_: &mut [u8]) -> Option<usize> {
    panic!("不应访问熵源");
}

/// 断言取熵失败的稳定错误码与 Runtime 错误类别。
fn assert_error(result: Result<SecretBytes, &'static str>, code: &str, kind: RuntimeErrorKind) {
    let Err(Failure::Runtime(error)) = result else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code);
    assert_eq!(error.kind(), kind);
}

/// 核对秘密槽、取熵槽和保护内存预约均已归还。
fn assert_released() {
    assert_eq!(LIVE_SECRETS.load(Ordering::Relaxed), 0);
    assert_eq!(ENTROPY_OPERATIONS.load(Ordering::Relaxed), 0);
    assert_eq!(protected_bytes(), 0);
}

/// 核对类型、能力、入口中断和长度检查的优先级。
fn validation_order() {
    for (count, code, kind) in [
        (
            RuntimeValue::Bool(false),
            TYPE_MISMATCH_CODE,
            RuntimeErrorKind::Type,
        ),
        (
            RuntimeValue::Int(0),
            CAPABILITY_UNAVAILABLE_CODE,
            RuntimeErrorKind::Resource,
        ),
        (
            RuntimeValue::Int(32),
            CAPABILITY_UNAVAILABLE_CODE,
            RuntimeErrorKind::Resource,
        ),
    ] {
        assert_error(
            read_inner(
                &count,
                DEFAULT_CAPABILITY_MASK,
                || panic!("不应进入运行检查点"),
                || Ok(()),
                Some(&mut forbidden_source),
            ),
            code,
            kind,
        );
    }
    assert!(matches!(
        run(0, || Err("X09-DRIVER-001"), forbidden_source),
        Err(Failure::Interrupted("X09-DRIVER-001"))
    ));
    for count in [i64::MIN, -1, 0, 65_537, i64::MAX] {
        assert_error(
            run(count, ready, forbidden_source),
            "CSPRNG_INVALID_LENGTH",
            RuntimeErrorKind::Other,
        );
    }
    assert_released();
}

/// 验证实际系统熵读取的长度边界、释放擦除和调试文本约定。
fn system_source() {
    for count in [1, 65_536] {
        let heap = HeapCallScope::new();
        let secret = read(&RuntimeValue::Int(count), CAPABILITY_CRYPTO, ready).unwrap();
        assert_eq!(secret.len(), count as usize);
        assert_eq!(secret.as_bytes().len(), secret.len());
        assert_eq!(protected_bytes(), secret.len());
        assert_eq!(ENTROPY_OPERATIONS.load(Ordering::Relaxed), 0);
        drop(secret);
        assert_eq!(heap.live_bytes(), 0);
        assert_eq!(CLEANUP.take(), Some((count as usize, true)));
        assert_released();
    }

    let secret = run(32, ready, full).unwrap();
    assert_eq!(format!("{secret:?}"), "SecretBytes");
    assert!(
        include_str!("../lib.rs")
            .lines()
            .any(|line| line == "mod csprng;")
    );
}

/// 填满秘密槽或保护内存预算，核对拒绝和释放后的重试。
fn resource_limits() {
    let mut secrets: Vec<_> = (0..256).map(|_| run(1, ready, full).unwrap()).collect();
    assert_eq!(protected_bytes(), 256);
    assert_error(
        run(1, ready, forbidden_source),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    drop(secrets.pop());
    secrets.push(run(1, ready, full).unwrap());
    drop(secrets);
    assert_released();

    let budget: Vec<_> = (0..MAX_PROTECTED_BYTES / MAX_OPERATION_BYTES)
        .map(|_| Reservation::acquire(MAX_OPERATION_BYTES).unwrap())
        .collect();
    assert_error(
        run(1, ready, forbidden_source),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_eq!(protected_bytes(), MAX_PROTECTED_BYTES);
    assert_eq!(LIVE_SECRETS.load(Ordering::Relaxed), 0);
    assert_eq!(ENTROPY_OPERATIONS.load(Ordering::Relaxed), 0);
    drop(budget);
    assert_eq!(run(1, ready, full).unwrap().len(), 1);
    assert_released();
}

/// 占满并发取熵槽，验证超限拒绝及工作线程退出后的额度回收。
fn concurrent_entropy() {
    thread::scope(|scope| {
        let (entered, signals) = mpsc::channel();
        let mut releases = Vec::new();
        let mut workers = Vec::new();
        for _ in 0..64 {
            let (release, wait) = mpsc::channel::<()>();
            let entered = entered.clone();
            releases.push(release);
            workers.push(scope.spawn(move || {
                run(1, ready, |dest| {
                    entered.send(()).unwrap();
                    // 离开测试作用域也会关闭发送端，释放所有等待者。
                    let _ = wait.recv();
                    full(dest)
                })
                .map(|secret| secret.len())
            }));
        }
        for _ in 0..64 {
            signals.recv_timeout(Duration::from_secs(20)).unwrap();
        }
        assert_error(
            run(0, ready, forbidden_source),
            "CSPRNG_INVALID_LENGTH",
            RuntimeErrorKind::Other,
        );
        assert_error(
            run(1, ready, forbidden_source),
            "CRYPTO_LIMIT_EXCEEDED",
            RuntimeErrorKind::Resource,
        );
        assert_eq!(ENTROPY_OPERATIONS.load(Ordering::Relaxed), 64);
        assert_eq!(LIVE_SECRETS.load(Ordering::Relaxed), 64);
        assert_eq!(protected_bytes(), 64);
        drop(releases);
        for worker in workers {
            assert_eq!(worker.join().unwrap().unwrap(), 1);
        }
    });
    assert_released();
    assert_eq!(run(1, ready, full).unwrap().len(), 1);
}

/// 模拟短读、非法写入量和异常，核对补齐行为与失败回收。
fn short_reads_and_failures() {
    let heap = HeapCallScope::new();
    let mut lengths = [0; 3];
    let mut calls = 0;
    let secret = run(11, ready, |dest| {
        lengths[calls] = dest.len();
        calls += 1;
        let filled = dest.len().min(4);
        dest[..filled].fill(0xa5);
        Some(filled)
    })
    .unwrap();
    assert_eq!(secret.len(), 11);
    assert_eq!(lengths, [11, 7, 3]);
    assert!(secret.as_bytes().iter().all(|&byte| byte == 0xa5));
    drop(secret);
    assert_eq!(heap.counts(), (1, 1));
    assert_eq!(CLEANUP.take(), Some((11, true)));

    assert_error(
        run(11, ready, |_| None),
        "CSPRNG_ENTROPY_FAILED",
        RuntimeErrorKind::Resource,
    );
    assert_eq!(CLEANUP.take(), Some((11, true)));
    for failure in [None, Some(0), Some(12)] {
        let mut calls = 0;
        let result = run(11, ready, |dest| {
            calls += 1;
            dest[0] = 0xa5;
            if calls == 1 { Some(1) } else { failure }
        });
        assert_error(result, "CSPRNG_ENTROPY_FAILED", RuntimeErrorKind::Resource);
        assert_eq!(calls, 2);
        assert_eq!(CLEANUP.take(), Some((11, true)));
        assert_eq!(heap.live_bytes(), 0);
        assert_released();
    }

    let unwind = std::panic::catch_unwind(|| {
        run(11, ready, |dest| {
            dest.fill(0xa5);
            std::panic::resume_unwind(Box::new(()));
        })
    });
    assert!(unwind.is_err());
    assert_eq!(CLEANUP.take(), Some((11, true)));
    assert_eq!(heap.live_bytes(), 0);
    assert_released();
    assert_eq!(run(11, ready, full).unwrap().len(), 11);
}

/// 注入秘密缓冲申请失败，验证额度归还且重试成功。
fn allocation_failure() {
    let heap = HeapCallScope::new();
    heap.fail_once_at_size(73);
    assert_error(
        run(73, ready, forbidden_source),
        ALLOCATION_CODE,
        RuntimeErrorKind::Resource,
    );
    assert!(heap.injected_failure());
    assert_eq!(heap.live_bytes(), 0);
    assert_released();
    assert_eq!(run(73, ready, full).unwrap().len(), 73);
}

/// 两个整块各短读一次，末尾的一字节一次写完，共五次熵源调用。
fn short(dest: &mut [u8]) -> Option<usize> {
    let len = if dest.len() > 1 { dest.len() - 1 } else { 1 };
    full(&mut dest[..len])
}

/// 逐个中断取熵检查点，核对中断身份、擦除、额度回收及后续重试。
fn interruptions() {
    /// 跨过两个完整取熵分块并带一个尾字节的请求长度。
    const COUNT: i64 = 8193;
    /// 短读夹具一次成功读取应经过的运行检查点总数。
    const CHECKPOINTS: usize = 14;
    let mut checks = 0;
    drop(
        run(
            COUNT,
            || {
                checks += 1;
                ready()
            },
            short,
        )
        .unwrap(),
    );
    assert_eq!(checks, CHECKPOINTS);
    assert_eq!(CLEANUP.take(), Some((COUNT as usize, true)));

    for reason in [
        "X09-DRIVER-001",
        "X09-DRIVER-002",
        CONCURRENCY_CANCELLED_CODE,
    ] {
        for stop_at in 1..=CHECKPOINTS {
            let heap = HeapCallScope::new();
            let mut checks = 0;
            let result = run(
                COUNT,
                || {
                    checks += 1;
                    if checks == stop_at {
                        Err(reason)
                    } else {
                        ready()
                    }
                },
                short,
            );
            assert!(matches!(result, Err(Failure::Interrupted(actual)) if actual == reason));
            assert_eq!(checks, stop_at);
            assert_eq!(
                CLEANUP.take(),
                (stop_at >= 3).then_some((COUNT as usize, true))
            );
            assert_eq!(heap.live_bytes(), 0);
            assert_released();
        }
    }

    let source_failed = Cell::new(false);
    let result = run(
        1,
        || {
            if source_failed.get() {
                Err("X09-DRIVER-001")
            } else {
                ready()
            }
        },
        |dest| {
            dest[0] = 0xa5;
            source_failed.set(true);
            None
        },
    );
    assert!(matches!(
        result,
        Err(Failure::Interrupted("X09-DRIVER-001"))
    ));
    assert_eq!(CLEANUP.take(), Some((1, true)));
    assert_released();
    assert_eq!(run(COUNT, ready, short).unwrap().len(), COUNT as usize);
}
