//! 回放冻结向量，检查错误顺序、额度和发布原子性。

use std::fmt::Debug;

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::crypto::{BUDGET_TEST_LOCK, MAX_OPERATION_BYTES, MAX_PROTECTED_BYTES, protected_bytes};
use crate::operation_control::{CHECKPOINT_NODES, Failure};
use crate::{ALLOCATION_CODE, CONCURRENCY_CANCELLED_CODE, TYPE_MISMATCH_CODE};

/// NIST CAVP 在 B7-0 固定的三条 24 位向量。
const FROZEN_VECTORS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-0/vectors/known-answer.tsv"
));

/// 空块、abc 和 65,536 字节的独立对照摘要。
const EXTRA_VECTORS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-1/vectors.tsv"
));

/// 一次执行两种输出的向量、拒绝顺序、故障原子性与预算测试。
#[test]
fn frozen_contract() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    known_answers();
    validation_order();
    resource_budget();
    atomic_failures();
}

/// 模拟正常运行控制。
fn ready() -> CheckpointResult<&'static str> {
    Ok(())
}

/// 将公开的十六进制向量恢复为原始字节。
fn unhex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap())
        .collect()
}

/// 逐字比较原始摘要和十六进制，重复调用核对确定性。
fn assert_digest(algorithm: &str, input: &[u8], expected: &str) {
    let data: Vec<_> = input
        .iter()
        .map(|&byte| RuntimeValue::Int(i64::from(byte)))
        .collect();
    let bytes = unhex(expected);
    for _ in 0..2 {
        let raw = digest(algorithm, &data, ready).unwrap();
        assert_eq!(raw.len(), bytes.len());
        for (element, &byte) in raw.iter().zip(&bytes) {
            assert!(matches!(element, RuntimeValue::Int(value) if *value == i64::from(byte)));
        }
        let hex = hex_digest(algorithm, &data, ready).unwrap();
        assert_eq!(hex, expected, "{algorithm} / {} 字节", input.len());
        assert_eq!(hex.len(), 2 * raw.len());
        assert!(
            hex.bytes()
                .all(|byte| matches!(byte, b'0'..=b'9' | b'a'..=b'f'))
        );
    }
}

/// 回放三条原始冻结向量与九条补充向量。
fn known_answers() {
    let long: Vec<_> = (0..256).flat_map(|_| 0..=255u8).collect();
    assert_eq!(long.len(), 65_536);

    for (algorithm, width) in [("sha256", 32), ("sha384", 48), ("sha512", 64)] {
        let mut frozen = FROZEN_VECTORS.lines().filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            match fields[..] {
                ["hash", name, input, "-", "-", "-", expected] if name == algorithm => {
                    Some((input, expected))
                }
                _ => None,
            }
        });
        let (input, expected) = frozen.next().unwrap();
        assert!(frozen.next().is_none());
        assert_eq!(input.len(), 6);
        assert_eq!(expected.len(), 2 * width);
        assert_digest(algorithm, &unhex(input), expected);

        for (name, input) in [
            ("empty", &[][..]),
            ("abc", &b"abc"[..]),
            ("all-bytes-65536", &long),
        ] {
            let row = format!("{algorithm}\t{name}\t");
            let mut matches = EXTRA_VECTORS
                .lines()
                .filter_map(|line| line.strip_prefix(&row));
            let expected = matches.next().unwrap();
            assert!(matches.next().is_none());
            assert_eq!(expected.len(), 2 * width);
            assert_digest(algorithm, input, expected);
        }
    }
}

/// 同时断言 Runtime 错误的稳定身份和可捕获类别。
fn assert_error<T: Debug>(result: Result<T, &'static str>, code: &str, kind: RuntimeErrorKind) {
    let Failure::Runtime(error) = result.unwrap_err() else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code);
    assert_eq!(error.kind(), kind);
}

/// 两种输出在相同输入上采用相同的拒绝规则。
fn assert_rejected(algorithm: &str, data: &[RuntimeValue], code: &str, kind: RuntimeErrorKind) {
    assert_error(digest(algorithm, data, ready), code, kind);
    assert_error(hex_digest(algorithm, data, ready), code, kind);
}

/// 根控制、算法、总长度、逐索引类型与值域依次生效。
fn validation_order() {
    let mut oversized = vec![RuntimeValue::Int(0); 65_537];
    oversized[0] = RuntimeValue::Int(-1);
    for algorithm in ["md5", "sha1", "SHA256", "Sha384", "SHA512", "", "sha256 "] {
        assert_rejected(
            algorithm,
            &oversized,
            "CRYPTO_UNSUPPORTED_ALGORITHM",
            RuntimeErrorKind::Other,
        );
    }
    for algorithm in ["sha256", "sha384", "sha512"] {
        assert_rejected(
            algorithm,
            &oversized,
            "CRYPTO_LIMIT_EXCEEDED",
            RuntimeErrorKind::Resource,
        );
    }
    for byte in [-1, 256] {
        assert_rejected(
            "sha256",
            &[RuntimeValue::Int(byte), RuntimeValue::Bool(false)],
            "CRYPTO_INVALID_BYTE",
            RuntimeErrorKind::Other,
        );
    }
    assert_rejected(
        "sha256",
        &[RuntimeValue::Bool(true), RuntimeValue::Int(-1)],
        TYPE_MISMATCH_CODE,
        RuntimeErrorKind::Type,
    );

    let mut input = vec![RuntimeValue::Int(0); MAX_INPUT_BYTES];
    input[MAX_INPUT_BYTES - 1] = RuntimeValue::Int(256);
    assert_rejected(
        "sha512",
        &input,
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert!(matches!(
        digest("md5", &oversized, || Err("X09-DRIVER-001")),
        Err(Failure::Interrupted("X09-DRIVER-001"))
    ));
    assert!(matches!(
        hex_digest("md5", &oversized, || Err("X09-DRIVER-002")),
        Err(Failure::Interrupted("X09-DRIVER-002"))
    ));
}

/// 核对单次和进程限额、先验字节再预约，以及归还额度后的重试。
fn resource_budget() {
    let limit = "CRYPTO_LIMIT_EXCEEDED";
    assert!(Reservation::acquire(MAX_OPERATION_BYTES + 1).is_none());

    let held: Vec<_> = (0..MAX_PROTECTED_BYTES / MAX_OPERATION_BYTES)
        .map(|_| Reservation::acquire(MAX_OPERATION_BYTES).unwrap())
        .collect();
    assert_eq!(protected_bytes(), 128 * 1024 * 1024);
    assert_rejected(
        "sha256",
        &[RuntimeValue::Int(256)],
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert_rejected("sha256", &[], limit, RuntimeErrorKind::Resource);
    drop(held);
    assert_eq!(protected_bytes(), 0);
    assert!(digest("sha256", &[], ready).is_ok());
    assert!(hex_digest("sha256", &[], ready).is_ok());
}

/// 在两类缓冲的申请点注入失败，确认结果和额度均已回收。
fn assert_allocation_atomic<T: Debug>(sizes: &[usize], hash: impl Fn() -> Result<T, &'static str>) {
    for &size in sizes {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size);
        assert_error(hash(), ALLOCATION_CODE, RuntimeErrorKind::Resource);
        assert!(heap.injected_failure());
        assert_eq!(heap.live_bytes(), 0);
        assert_eq!(protected_bytes(), 0);
    }
    assert!(hash().is_ok());
}

/// 逐一中断入口、扫描、分配前后、后端前后和最终发布检查点。
fn assert_interruption_atomic<T: Debug>(
    hash: impl Fn(&mut dyn FnMut() -> CheckpointResult<&'static str>) -> Result<T, &'static str>,
) {
    let mut checkpoints = 0;
    drop(
        hash(&mut || {
            checkpoints += 1;
            ready()
        })
        .unwrap(),
    );
    assert_eq!(checkpoints, 10);

    let reasons = [
        "X09-DRIVER-001",
        "X09-DRIVER-002",
        CONCURRENCY_CANCELLED_CODE,
    ];
    for stop_at in 1..=checkpoints {
        let mut calls = 0;
        let reason = reasons[(stop_at - 1) % reasons.len()];
        let heap = HeapCallScope::new();
        let result = hash(&mut || {
            calls += 1;
            if calls == stop_at {
                Err(reason)
            } else {
                ready()
            }
        });
        assert!(matches!(result, Err(Failure::Interrupted(actual)) if actual == reason));
        assert_eq!(calls, stop_at);
        assert_eq!(heap.live_bytes(), 0);
        assert_eq!(protected_bytes(), 0);
    }
    assert!(hash(&mut ready).is_ok());
}

/// 后端异常、分配失败和中断都走独立错误通道。
fn atomic_failures() {
    let input = vec![RuntimeValue::Int(255); 257];
    assert_allocation_atomic(&[input.len(), 32 * size_of::<RuntimeValue>()], || {
        digest("sha256", &input, ready)
    });
    assert_allocation_atomic(&[input.len(), 64], || hex_digest("sha256", &input, ready));

    let input = vec![RuntimeValue::Int(255); 2 * CHECKPOINT_NODES + 1];
    assert_interruption_atomic(|checkpoint| digest("sha512", &input, checkpoint));
    assert_interruption_atomic(|checkpoint| hex_digest("sha512", &input, checkpoint));

    let mut checkpoint = ready;
    let mut control = Control::begin(&mut checkpoint).unwrap();
    let sha256 = &ring_digest::SHA256;
    let wrong_width = checked_backend(sha256, 48, &mut control, || {
        ring_digest::digest(sha256, b"abc")
    });
    let panic = checked_backend(sha256, 32, &mut control, || panic!("测试后端异常"));
    for result in [wrong_width, panic] {
        assert_error(result.map(drop), "CRYPTO_INTERNAL", RuntimeErrorKind::Other);
    }
    assert_digest(
        "sha256",
        b"abc",
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad",
    );
}
