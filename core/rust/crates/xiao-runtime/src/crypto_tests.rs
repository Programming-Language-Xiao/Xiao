//! 共享敏感缓冲观测与 B7-SEC-002 回归。

use std::cell::Cell;

use ring::{digest as reference_digest, hmac as reference_hmac};

use super::{BUDGET_TEST_LOCK, protected_bytes};
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::operation_control::{CHECKPOINT_NODES, CheckpointResult, Failure, Result};
use crate::{
    ALLOCATION_CODE, CONCURRENCY_CANCELLED_CODE, RuntimeErrorKind, RuntimeValue, hash, hmac,
};

/// 使复制经过两个完整检查点，留下一个不足检查间隔的尾段。
const MESSAGE_LEN: usize = 2 * CHECKPOINT_NODES + 1;

thread_local! {
    /// 记录本线程最近一次敏感缓冲释放前的已写入长度与全零标记。
    pub(crate) static BYTES_CLEANUP: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
    /// 只在下一次 hash 或 HMAC 后端调用注入可捕获的异常。
    static FAIL_BACKEND: Cell<bool> = const { Cell::new(false) };
}

/// 在敏感缓冲释放前读取字节，只记录长度与全零标记。
pub(super) fn observe_bytes(bytes: &[u8]) {
    BYTES_CLEANUP.set(Some((bytes.len(), bytes.iter().all(|&byte| byte == 0))));
}

/// 在后端的异常边界内消费一次故障注入。
pub(crate) fn fail_backend_if_requested() {
    if FAIL_BACKEND.replace(false) {
        std::panic::resume_unwind(Box::new(()));
    }
}

/// B7 测试语料用 xorshift64。摘要计入每个生成的 u64 的小端字节。
pub(crate) struct Corpus {
    seed: u64,
    state: u64,
    digest: reference_digest::Context,
}

impl Corpus {
    /// 初始化固定语料的独立随机流。
    pub(crate) fn new(seed: u64) -> Self {
        assert_ne!(seed, 0);
        Self {
            seed,
            state: seed,
            digest: reference_digest::Context::new(&reference_digest::SHA256),
        }
    }

    /// 生成一个小于上界的语料参数。
    pub(crate) fn below(&mut self, upper: usize) -> usize {
        self.state ^= self.state << 13;
        self.state ^= self.state >> 7;
        self.state ^= self.state << 17;
        self.digest.update(&self.state.to_le_bytes());
        (self.state % upper as u64) as usize
    }

    /// 从同一随机流生成公开测试字节。
    pub(crate) fn bytes(&mut self, len: usize) -> Vec<u8> {
        (0..len).map(|_| self.below(256) as u8).collect()
    }

    /// 输出种子、用例数和生成流摘要，便于复跑对账。
    pub(crate) fn report(self, name: &str, cases: usize) {
        println!(
            "B7-CORPUS {name} seed={:016x} cases={cases} sha256={}",
            self.seed,
            hex(self.digest.finish().as_ref())
        );
    }
}

/// 将公开的固定向量转成摘要比较用的十六进制。
pub(crate) fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut output = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        write!(output, "{byte:02x}").unwrap();
    }
    output
}

/// 将公开测试字节装入 Runtime 整数槽。
pub(crate) fn values(bytes: &[u8]) -> Vec<RuntimeValue> {
    bytes
        .iter()
        .map(|&byte| RuntimeValue::Int(i64::from(byte)))
        .collect()
}

/// SHA-2 和 HMAC 共用语料，逐算法覆盖固定边界、随机输入与错误原子性。
#[test]
fn b7_hash_hmac_corpus() {
    const SEED: u64 = 0x7c0e_517a_b104_d16e;
    const BOUNDARIES: [usize; 6] = [0, 1, 255, 256, 65_536, 65_537];
    const CASES_PER_ALGORITHM: usize = 12;
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let mut corpus = Corpus::new(SEED);
    let ready = || Ok::<_, &'static str>(());
    let mut cases = 0;
    for (name, digest, mac, width) in [
        (
            "sha256",
            &reference_digest::SHA256,
            reference_hmac::HMAC_SHA256,
            32,
        ),
        (
            "sha384",
            &reference_digest::SHA384,
            reference_hmac::HMAC_SHA384,
            48,
        ),
        (
            "sha512",
            &reference_digest::SHA512,
            reference_hmac::HMAC_SHA512,
            64,
        ),
    ] {
        let key = corpus.bytes(width);
        let reference_key = reference_hmac::Key::new(mac, &key);
        for case in 0..CASES_PER_ALGORITHM {
            cases += 1;
            let len = BOUNDARIES
                .get(case)
                .copied()
                .unwrap_or_else(|| 1 + corpus.below(65_536));
            let raw = corpus.bytes(len);
            let mut data = values(&raw);
            let label = format!("{name}/{case}/{len}");
            if len == 65_537 {
                data[0] = RuntimeValue::Bool(false);
                assert_digest_rejections(
                    &label,
                    name,
                    &key,
                    &data,
                    "CRYPTO_LIMIT_EXCEEDED",
                    RuntimeErrorKind::Resource,
                );
                continue;
            }
            let expected = reference_digest::digest(digest, &raw);
            assert_eq!(
                hash::digest(name, &data, ready).unwrap(),
                values(expected.as_ref()),
                "{label}"
            );
            assert_eq!(
                hash::hex_digest(name, &data, ready).unwrap(),
                hex(expected.as_ref()),
                "{label}"
            );
            let expected_tag = reference_hmac::sign(&reference_key, &raw);
            let tag = values(expected_tag.as_ref());
            assert_eq!(
                hmac::sign(name, &key, &data, ready).unwrap(),
                tag,
                "{label}"
            );
            assert!(
                hmac::verify(name, &key, &data, &tag, ready).unwrap(),
                "{label}"
            );
            let tag_index = corpus.below(width);
            let mut wrong_tag = tag.clone();
            wrong_tag[tag_index] =
                RuntimeValue::Int(i64::from(expected_tag.as_ref()[tag_index] ^ 1));
            assert!(
                !hmac::verify(name, &key, &data, &wrong_tag, ready).unwrap(),
                "{label}"
            );
            if len == 0 {
                continue;
            }

            {
                let heap = HeapCallScope::new();
                heap.fail_once_at_size(len);
                assert_error(
                    &label,
                    hash::digest(name, &data, ready).map(drop),
                    ALLOCATION_CODE,
                    RuntimeErrorKind::Resource,
                );
                assert!(heap.injected_failure(), "{label}");
                assert_eq!(heap.live_bytes(), 0, "{label}");
            }
            FAIL_BACKEND.set(true);
            assert_error(
                &label,
                hmac::sign(name, &key, &data, ready).map(drop),
                "CRYPTO_INTERNAL",
                RuntimeErrorKind::Other,
            );
            assert!(!FAIL_BACKEND.get(), "{label}");
            assert!(
                hmac::verify(name, &key, &data, &tag, ready).unwrap(),
                "{label}"
            );

            let invalid = [
                (
                    RuntimeValue::Int(-1),
                    "CRYPTO_INVALID_BYTE",
                    RuntimeErrorKind::Other,
                ),
                (
                    RuntimeValue::Int(256),
                    "CRYPTO_INVALID_BYTE",
                    RuntimeErrorKind::Other,
                ),
                (
                    RuntimeValue::Bool(true),
                    crate::TYPE_MISMATCH_CODE,
                    RuntimeErrorKind::Type,
                ),
            ];
            let pos = corpus.below(len);
            for offset in 0..invalid.len() {
                let (value, code, kind) = &invalid[(case + offset) % invalid.len()];
                data[pos] = value.clone();
                assert_digest_rejections(&label, name, &key, &data, code, *kind);
            }
            assert_eq!(protected_bytes(), 0, "{label}");
        }
    }
    corpus.report("hash-hmac", cases);
}

/// 核对两种摘要和 HMAC 的相同参数错误。
fn assert_digest_rejections(
    label: &str,
    name: &str,
    key: &[u8],
    data: &[RuntimeValue],
    code: &str,
    kind: RuntimeErrorKind,
) {
    let ready = || Ok(());
    for result in [
        hash::digest(name, data, ready).map(drop),
        hash::hex_digest(name, data, ready).map(drop),
        hmac::sign(name, key, data, ready).map(drop),
    ] {
        assert_error(label, result, code, kind);
    }
}

/// 从四个实际入口校验成功、两处申请失败、后端异常和各检查点中断。
#[test]
fn message_scratch_zeroized() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let data = vec![RuntimeValue::Int(0xa5); MESSAGE_LEN];
    let key = [0x5a; 32];
    let tag = hmac::sign("sha256", &key, &data, || Ok::<_, &str>(())).unwrap();

    assert_message_cleanup("hash.digest", 32 * size_of::<RuntimeValue>(), 3, |check| {
        hash::digest("sha256", &data, check).map(drop)
    });
    assert_message_cleanup("hash.hex_digest", 64, 3, |check| {
        hash::hex_digest("sha256", &data, check).map(drop)
    });
    assert_message_cleanup("hmac.sign", 32 * size_of::<RuntimeValue>(), 3, |check| {
        hmac::sign("sha256", &key, &data, check).map(drop)
    });
    assert_message_cleanup("hmac.verify", 32, 4, |check| {
        hmac::verify("sha256", &key, &data, &tag, check).map(|verified| assert!(verified))
    });
}

/// 在每条路径核对已写入长度、释放前擦除和释放后的资源状态。
fn assert_message_cleanup(
    entry: &str,
    other_bytes: usize,
    checks_after_copy: usize,
    invoke: impl Fn(&mut dyn FnMut() -> CheckpointResult<&'static str>) -> Result<(), &'static str>,
) {
    BYTES_CLEANUP.take();
    {
        let heap = HeapCallScope::new();
        invoke(&mut || Ok(())).unwrap();
        assert_cleanup(entry, Some(MESSAGE_LEN), &heap);
    }

    for (size, written) in [(MESSAGE_LEN, None), (other_bytes, Some(0))] {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size);
        assert_error(
            entry,
            invoke(&mut || Ok(())),
            ALLOCATION_CODE,
            RuntimeErrorKind::Resource,
        );
        assert!(heap.injected_failure(), "{entry}");
        assert_cleanup(entry, written, &heap);
    }

    {
        let heap = HeapCallScope::new();
        FAIL_BACKEND.set(true);
        assert_error(
            entry,
            invoke(&mut || Ok(())),
            "CRYPTO_INTERNAL",
            RuntimeErrorKind::Other,
        );
        assert!(!FAIL_BACKEND.get(), "{entry}");
        assert_cleanup(entry, Some(MESSAGE_LEN), &heap);
    }

    // 入口、两次验证和分配前都尚未分配。分配后尚未复制，随后分两批复制。
    let during_copy = [
        None,
        None,
        None,
        None,
        Some(0),
        Some(CHECKPOINT_NODES),
        Some(2 * CHECKPOINT_NODES),
    ];
    let after_copy = std::iter::repeat_n(Some(MESSAGE_LEN), checks_after_copy);
    for (index, written) in during_copy.into_iter().chain(after_copy).enumerate() {
        let stop_at = index + 1;
        let mut checks = 0;
        let heap = HeapCallScope::new();
        let result = invoke(&mut || {
            checks += 1;
            if checks == stop_at {
                Err(CONCURRENCY_CANCELLED_CODE)
            } else {
                Ok(())
            }
        });
        assert!(
            matches!(
                result,
                Err(Failure::Interrupted(CONCURRENCY_CANCELLED_CODE))
            ),
            "{entry} 第 {stop_at} 个检查点"
        );
        assert_cleanup(entry, written, &heap);
    }
}

/// 核对稳定错误后释放诊断，再观察操作本身的资源回收。
fn assert_error(entry: &str, result: Result<(), &str>, code: &str, kind: RuntimeErrorKind) {
    let Err(Failure::Runtime(error)) = result else {
        panic!("{entry} 应返回 {code}");
    };
    assert_eq!(error.code(), code, "{entry}");
    assert_eq!(error.kind(), kind, "{entry}");
}

/// 核对析构内的观测结果和操作返回后的堆、保护预算回收。
fn assert_cleanup(entry: &str, written: Option<usize>, heap: &HeapCallScope) {
    assert_eq!(
        BYTES_CLEANUP.take(),
        written.map(|len| (len, true)),
        "{entry}"
    );
    assert_eq!(heap.live_bytes(), 0, "{entry}");
    assert_eq!(protected_bytes(), 0, "{entry}");
}
