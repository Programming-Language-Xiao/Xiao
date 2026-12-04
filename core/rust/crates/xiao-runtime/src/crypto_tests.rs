//! 共享敏感缓冲观测与 B7-SEC-002 回归。

use std::cell::Cell;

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
