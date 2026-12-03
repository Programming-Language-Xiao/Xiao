//! 校验冻结 HMAC 契约及无部分结果的失败路径。

use ring::digest::{self as ring_digest, SHA256, SHA384, SHA512};
use subtle::ConstantTimeEq;

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::crypto::{BUDGET_TEST_LOCK, MAX_OPERATION_BYTES, MAX_PROTECTED_BYTES, protected_bytes};
use crate::operation_control::{CHECKPOINT_NODES, Failure};
use crate::{ALLOCATION_CODE, CONCURRENCY_CANCELLED_CODE, TYPE_MISMATCH_CODE};

/// 冻结契约固定的 RFC 4231 用例 1。
const FROZEN_VECTORS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-0/vectors/known-answer.tsv"
));
/// RFC 4231 用例 6 的完整标签。
const LONG_KEY_VECTORS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-2/rfc4231-case-6.tsv"
));
/// 三种算法各自冻结的密钥和标签宽度。
const ALGORITHMS: [(&str, usize); 3] = [("sha256", 32), ("sha384", 48), ("sha512", 64)];

/// 单个入口回放向量、校验顺序、比较路径与失败后的重试。
#[test]
fn frozen_contract() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    known_answers();
    input_boundaries();
    validation_order();
    comparison_path();
    resource_budget();
    atomic_failures();
}

/// 模拟正常运行控制。
fn ready() -> CheckpointResult<&'static str> {
    Ok(())
}

/// 恢复十六进制向量，断言失败时只报告格式或长度。
fn unhex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            let text = std::str::from_utf8(pair).ok();
            text.and_then(|text| u8::from_str_radix(text, 16).ok())
                .expect("向量必须由十六进制字节组成")
        })
        .collect()
}

/// 将测试字节放入运行时的整数槽。
fn runtime_bytes(bytes: &[u8]) -> Vec<RuntimeValue> {
    bytes
        .iter()
        .map(|&byte| RuntimeValue::Int(i64::from(byte)))
        .collect()
}

/// 核对完整签名、向量验证与重复签名的确定性。
fn assert_vector(algorithm: &str, key: &[u8], data: &[u8], expected: &[u8]) {
    let data = runtime_bytes(data);
    let expected_slots = runtime_bytes(expected);
    for _ in 0..2 {
        let output = sign(algorithm, key, &data, ready).unwrap();
        let tag: Vec<_> = output
            .iter()
            .map(|value| match value {
                RuntimeValue::Int(byte) => u8::try_from(*byte).expect("标签字节越界"),
                _ => panic!("标签项必须是 int"),
            })
            .collect();
        assert_eq!(tag.len(), expected.len());
        assert!(bool::from(tag.as_slice().ct_eq(expected)), "{algorithm}");
        assert!(verify(algorithm, key, &data, &expected_slots, ready).unwrap());
    }
}

/// 回放用例 1 的零扩展密钥与用例 6 的摘要等价密钥。
fn known_answers() {
    let long_key = [0xaa; 131];
    let long_data = b"Test Using Larger Than Block-Size Key - Hash Key First";
    for ((algorithm, width), digest) in ALGORITHMS.into_iter().zip([&SHA256, &SHA384, &SHA512]) {
        let mut rows = FROZEN_VECTORS.lines().filter_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            match fields[..] {
                ["hmac", name, data, key, "-", "-", tag] if name == algorithm => {
                    Some((data, key, tag))
                }
                _ => None,
            }
        });
        let (data, key, tag) = rows.next().unwrap();
        assert!(rows.next().is_none());
        let mut key = unhex(key);
        let tag = unhex(tag);
        assert_eq!(key.len(), 20);
        assert_eq!(tag.len(), width);
        key.resize(width, 0);
        assert_vector(algorithm, &key, &unhex(data), &tag);

        let mut tags = LONG_KEY_VECTORS.lines().filter_map(|line| {
            let (name, tag) = line.split_once('\t')?;
            (name == algorithm).then_some(tag)
        });
        let tag = unhex(tags.next().unwrap());
        assert!(tags.next().is_none());
        assert_eq!(tag.len(), width);
        let data = runtime_bytes(long_data);
        assert_error(
            sign(algorithm, &long_key, &data, ready),
            "HMAC_KEY_LENGTH",
            RuntimeErrorKind::Other,
        );
        assert_error(
            verify(algorithm, &long_key, &data, &runtime_bytes(&tag), ready),
            "HMAC_KEY_LENGTH",
            RuntimeErrorKind::Other,
        );
        let normalized = ring_digest::digest(digest, &long_key);
        assert_vector(algorithm, normalized.as_ref(), long_data, &tag);
    }
}

/// 接纳空输入和全字节上界，拒绝首尾差异及截断的标签。
fn input_boundaries() {
    let full: Vec<_> = (0..256)
        .flat_map(|_| (0..=255).map(RuntimeValue::Int))
        .collect();
    assert_eq!(full.len(), MAX_INPUT_BYTES);
    for (algorithm, width) in ALGORITHMS {
        let key = [0x5a; 64];
        let key = &key[..width];
        for data in [&[][..], &full] {
            let mut tag = sign(algorithm, key, data, ready).unwrap();
            assert_eq!(tag.len(), width);
            assert!(verify(algorithm, key, data, &tag, ready).unwrap());
            assert_error(
                verify(algorithm, key, data, &tag[..width - 1], ready),
                "HMAC_TAG_LENGTH",
                RuntimeErrorKind::Other,
            );
            for index in [0, width - 1] {
                let RuntimeValue::Int(byte) = tag[index] else {
                    panic!("标签项必须是 int");
                };
                tag[index] = RuntimeValue::Int(byte ^ 1);
                assert!(!verify(algorithm, key, data, &tag, ready).unwrap());
                tag[index] = RuntimeValue::Int(byte);
            }
        }
    }
}

/// 同时断言错误身份和类别，失败时只显示诊断码。
fn assert_error<T>(result: Result<T, &'static str>, code: &str, kind: RuntimeErrorKind) {
    let Err(Failure::Runtime(error)) = result else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code);
    assert_eq!(error.kind(), kind);
}

/// 用同时无效的实参核对错误优先级与参数、索引顺序。
fn validation_order() {
    let mut oversized = vec![RuntimeValue::Int(0); MAX_INPUT_BYTES + 1];
    oversized[0] = RuntimeValue::Int(-1);
    let invalid_tag = [RuntimeValue::Bool(false)];
    for reason in [
        "X09-DRIVER-001",
        "X09-DRIVER-002",
        CONCURRENCY_CANCELLED_CODE,
    ] {
        assert!(matches!(
            sign("SHA256", &[], &oversized, || Err(reason)),
            Err(Failure::Interrupted(actual)) if actual == reason
        ));
        assert!(matches!(
            verify("SHA256", &[], &oversized, &invalid_tag, || Err(reason)),
            Err(Failure::Interrupted(actual)) if actual == reason
        ));
    }
    for name in ["md5", "sha1", "SHA256", "Sha384", "SHA512", "", "sha256 "] {
        assert_error(
            sign(name, &[], &oversized, ready),
            "CRYPTO_UNSUPPORTED_ALGORITHM",
            RuntimeErrorKind::Other,
        );
        assert_error(
            verify(name, &[], &oversized, &invalid_tag, ready),
            "CRYPTO_UNSUPPORTED_ALGORITHM",
            RuntimeErrorKind::Other,
        );
    }
    let key = [0; 65];
    let invalid_byte = [RuntimeValue::Int(256)];
    let tags = vec![RuntimeValue::Bool(false); 65];
    for (algorithm, width) in ALGORITHMS {
        for wrong in [width - 1, width + 1] {
            assert_error(
                sign(algorithm, &key[..wrong], &oversized, ready),
                "HMAC_KEY_LENGTH",
                RuntimeErrorKind::Other,
            );
            assert_error(
                verify(algorithm, &key[..wrong], &oversized, &invalid_tag, ready),
                "HMAC_KEY_LENGTH",
                RuntimeErrorKind::Other,
            );
            assert_error(
                verify(
                    algorithm,
                    &key[..width],
                    &invalid_byte,
                    &tags[..wrong],
                    ready,
                ),
                "HMAC_TAG_LENGTH",
                RuntimeErrorKind::Other,
            );
        }
        assert_error(
            sign(algorithm, &key[..width], &oversized, ready),
            "CRYPTO_LIMIT_EXCEEDED",
            RuntimeErrorKind::Resource,
        );
        assert_error(
            verify(algorithm, &key[..width], &oversized, &invalid_tag, ready),
            "CRYPTO_LIMIT_EXCEEDED",
            RuntimeErrorKind::Resource,
        );
    }

    let key = &key[..32];
    let flags = [RuntimeValue::Bool(true), RuntimeValue::Int(-1)];
    let integers = [RuntimeValue::Int(256), RuntimeValue::Bool(true)];
    let mut tag = vec![RuntimeValue::Int(0); 32];
    tag[..2].clone_from_slice(&flags);
    assert_error(
        verify("sha256", key, &integers, &tag, ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert_error(
        verify("sha256", key, &[], &tag, ready),
        TYPE_MISMATCH_CODE,
        RuntimeErrorKind::Type,
    );
    tag[..2].clone_from_slice(&integers);
    assert_error(
        verify("sha256", key, &flags, &tag, ready),
        TYPE_MISMATCH_CODE,
        RuntimeErrorKind::Type,
    );
    assert_error(
        verify("sha256", key, &[], &tag, ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    for (data, code, kind) in [
        (&flags[..], TYPE_MISMATCH_CODE, RuntimeErrorKind::Type),
        (
            &integers[..],
            "CRYPTO_INVALID_BYTE",
            RuntimeErrorKind::Other,
        ),
        (
            &[RuntimeValue::Int(-1)][..],
            "CRYPTO_INVALID_BYTE",
            RuntimeErrorKind::Other,
        ),
    ] {
        assert_error(sign("sha256", key, data, ready), code, kind);
    }
}

/// 锁定实现中的来端长度检查、后端检查与比较调用的先后关系。
fn comparison_path() {
    let source = include_str!("mod.rs");
    assert!(
        source.contains("verify_with_backend(algorithm, key, data, tag, checkpoint, compute_tag)")
    );
    let (_, implementation) = source.split_once("fn verify_with_backend").unwrap();
    let (mut remaining, _) = implementation.split_once("\n}").unwrap();
    assert_eq!(remaining.matches("ct_eq(").count(), 1);
    assert!(!remaining.contains("==") && !remaining.contains(".eq("));
    for statement in [
        "if tag.len() != tag_len",
        "validate_bytes(data, &mut control)?;",
        "validate_bytes(tag, &mut control)?;",
        "let (_reservation, mut input, mut received) = buffers(",
        "let computed = call_backend(",
        "if computed.len() != tag_len || received.len() != tag_len",
        "let equal = bool::from(subtle::ConstantTimeEq::ct_eq(computed, received.as_slice()));",
        "control.finish(equal)",
    ] {
        remaining = remaining.split_once(statement).expect(statement).1;
    }
}

/// 核对同 hash 共用的进程预算，以及额度归还后的重试。
fn resource_budget() {
    let key = [0; 32];
    let tag = sign("sha256", &key, &[], ready).unwrap();
    assert!(Reservation::acquire(MAX_OPERATION_BYTES + 1).is_none());
    let held: Vec<_> = (0..MAX_PROTECTED_BYTES / MAX_OPERATION_BYTES)
        .map(|_| Reservation::acquire(MAX_OPERATION_BYTES).unwrap())
        .collect();
    assert_eq!(protected_bytes(), 128 * 1024 * 1024);
    assert_error(
        verify("sha256", &key, &[RuntimeValue::Int(-1)], &tag, ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    for result in [
        sign("sha256", &key, &[], ready).map(drop),
        verify("sha256", &key, &[], &tag, ready).map(drop),
        crate::hash::digest("sha256", &[], ready).map(drop),
    ] {
        assert_error(result, "CRYPTO_LIMIT_EXCEEDED", RuntimeErrorKind::Resource);
    }
    drop(held);
    assert_eq!(protected_bytes(), 0);
    assert!(verify("sha256", &key, &[], &tag, ready).unwrap());
}

/// 在两次缓冲申请分别注入故障并观察缓冲和额度回收。
fn assert_allocation_atomic<T>(sizes: &[usize], hmac: impl Fn() -> Result<T, &'static str>) {
    for &size in sizes {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size);
        assert_error(hmac(), ALLOCATION_CODE, RuntimeErrorKind::Resource);
        assert!(heap.injected_failure());
        assert_eq!(heap.live_bytes(), 0);
        assert_eq!(protected_bytes(), 0);
    }
    assert!(hmac().is_ok());
}

/// 对入口至最终发布的每一个检查点注入中断。
fn assert_interruption_atomic<T>(
    checkpoints: usize,
    hmac: impl Fn(&mut dyn FnMut() -> CheckpointResult<&'static str>) -> Result<T, &'static str>,
) {
    let mut calls = 0;
    drop(
        hmac(&mut || {
            calls += 1;
            ready()
        })
        .unwrap(),
    );
    assert_eq!(calls, checkpoints);

    let reasons = [
        "X09-DRIVER-001",
        "X09-DRIVER-002",
        CONCURRENCY_CANCELLED_CODE,
    ];
    for stop_at in 1..=checkpoints {
        let heap = HeapCallScope::new();
        let mut calls = 0;
        let reason = reasons[(stop_at - 1) % reasons.len()];
        let result = hmac(&mut || {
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
    assert!(hmac(&mut ready).is_ok());
}

/// 核对后端宽度违约与异常展开和内存回收，随后用原数据重试。
fn atomic_failures() {
    let key = [0x5a; 32];
    let data = vec![RuntimeValue::Int(255); 257];
    let tag = sign("sha256", &key, &data, ready).unwrap();
    assert_allocation_atomic(&[data.len(), 32 * size_of::<RuntimeValue>()], || {
        sign("sha256", &key, &data, ready)
    });
    assert_allocation_atomic(&[data.len(), 32], || {
        verify("sha256", &key, &data, &tag, ready)
    });

    let data = vec![RuntimeValue::Int(255); 2 * CHECKPOINT_NODES + 1];
    let tag = sign("sha256", &key, &data, ready).unwrap();
    assert_interruption_atomic(10, |checkpoint| sign("sha256", &key, &data, checkpoint));
    assert_interruption_atomic(11, |checkpoint| {
        verify("sha256", &key, &data, &tag, checkpoint)
    });

    let heap = HeapCallScope::new();
    let wrong_width = verify_with_backend("sha256", &key, &data, &tag, ready, |_, key, data| {
        compute_tag(ring_hmac::HMAC_SHA384, key, data)
    });
    let unwind = verify_with_backend("sha256", &key, &data, &tag, ready, |_, _, _| {
        std::panic::resume_unwind(Box::new(()))
    });
    for result in [wrong_width, unwind] {
        assert_error(result, "CRYPTO_INTERNAL", RuntimeErrorKind::Other);
    }
    assert_eq!(heap.live_bytes(), 0);
    assert_eq!(protected_bytes(), 0);
    assert!(verify("sha256", &key, &data, &tag, ready).unwrap());
}
