//! 直接调用 B7 C 符号的所有权、失败原子性及 TLS 回归。

use super::*;
use crate::{allocation_testing::heap_observation::HeapCallScope, time::TimeContext};
use std::sync::Arc;
use std::time::Duration;
use xiao_intrinsics::{CAPABILITY_CLOCK as CLOCK, CAPABILITY_CRYPTO as CRYPTO};

/// 确认当前失败通过既有挂起错误槽报告，并为后续调用清除。
fn error(code: &str) {
    PENDING_ERROR.with_borrow(|pending| match pending.as_ref() {
        Some(PendingError::Recoverable(error)) => assert_eq!(error.code(), code),
        _ => panic!("缺少可恢复错误 {code}"),
    });
    xiao_runtime_error_clear();
}

/// 测试独占的 ABI 槽，析构时归还初始值或调用产生的结果。
struct Slot(XiaoValue);

impl Slot {
    /// 初始化空的有效输出。
    fn empty() -> Self {
        Self(XiaoValue::none())
    }

    /// 通过通用 ABI 转换拥有普通整数、字符串或数组。
    fn owned(value: RuntimeValue) -> Self {
        Self(runtime_to_value(&value).unwrap())
    }

    /// 从本次测试的固定文本生成借读来源。
    fn text(value: &str) -> Self {
        Self::owned(RuntimeValue::new_string(value).unwrap())
    }

    /// 按传入字节造测试输入。
    fn bytes(value: &[u8]) -> Self {
        Self::owned(RuntimeValue::Array(
            ArrayHandle::new(
                value
                    .iter()
                    .map(|&byte| RuntimeValue::Int(i64::from(byte)))
                    .collect(),
            )
            .unwrap(),
        ))
    }

    /// 比较通用 ABI 可读出的当前公开值。
    fn runtime(&self) -> RuntimeValue {
        unsafe { value_to_runtime(&self.0) }.unwrap()
    }

    /// 读取公开结果数组长度。
    fn len(&self) -> usize {
        match self.runtime() {
            RuntimeValue::Array(array) => array.len(),
            _ => panic!("预期数组"),
        }
    }
}

impl Drop for Slot {
    /// 归还槽中的一份强引用。
    fn drop(&mut self) {
        xiao_runtime_value_release_strong(&mut self.0);
    }
}

#[test]
/// 借读输入、独立结果、身份与线程约束，以及销毁后合法别名可重复清理。
fn b7b_abi_owned_borrowed_and_boundaries() {
    let _budget = crate::crypto::BUDGET_TEST_LOCK.lock().unwrap();
    let _scope = abi_env::enter_environment(None);
    let count = XiaoValue::int(32);
    let unknown = XiaoValue {
        tag: XiaoValueTag::from_raw(u32::MAX),
        payload: XiaoValuePayload { raw: 0 },
    };
    let forged = XiaoValue {
        tag: XiaoValueTag::Secret,
        payload: XiaoValuePayload { raw: 0 },
    };
    let mut owner = Slot::empty();
    assert_eq!(
        unsafe { xiao_runtime_csprng_read(std::ptr::null(), &mut owner.0, CRYPTO) },
        1
    );
    let overlap = &raw mut owner.0;
    assert_eq!(
        unsafe { xiao_runtime_csprng_read(overlap, overlap, CRYPTO) },
        2
    );
    assert_eq!(
        unsafe { xiao_runtime_csprng_read(&unknown, &mut owner.0, CRYPTO) },
        2
    );
    assert_eq!(
        unsafe { xiao_runtime_csprng_size(&forged, &mut owner.0, 0) },
        3
    );
    error("X06-RUNTIME-012");
    assert_eq!(
        unsafe { xiao_runtime_csprng_read(&XiaoValue::bool(false), &mut owner.0, 0) },
        6
    );
    error("X06-RUNTIME-002");
    assert_eq!(
        unsafe { xiao_runtime_csprng_read(&count, &mut owner.0, 0) },
        6
    );
    error("X06-RUNTIME-026");
    assert_eq!(owner.0.tag, XiaoValueTag::None);
    assert_eq!(
        unsafe { xiao_runtime_csprng_read(&count, &mut owner.0, CRYPTO) },
        0
    );
    assert_eq!(owner.0.tag.raw(), 24);
    assert!(unsafe { value_to_runtime(&owner.0) }.is_err());
    let mut alias = Slot::empty();
    assert_eq!(xiao_runtime_value_copy(&owner.0, &mut alias.0), 0);
    let address = (&raw const owner.0).expose_provenance();
    std::thread::spawn(move || {
        let input = std::ptr::with_exposed_provenance::<XiaoValue>(address);
        let mut outside = Slot::empty();
        assert_eq!(
            unsafe { xiao_runtime_csprng_size(input, &mut outside.0, 0) },
            6
        );
        error("X06-RUNTIME-010");
        assert_eq!(outside.0.tag, XiaoValueTag::None);
    })
    .join()
    .unwrap();
    let mut output = Slot(XiaoValue::int(-1));
    {
        let _other = abi_env::enter_environment(None);
        assert_eq!(
            unsafe { xiao_runtime_csprng_size(&alias.0, &mut output.0, 0) },
            6
        );
        error("X06-RUNTIME-010");
    }
    assert_eq!(
        unsafe { xiao_runtime_csprng_size(&alias.0, &mut output.0, 0) },
        0
    );
    assert!(matches!(output.runtime(), RuntimeValue::Int(32)));
    assert_eq!(
        unsafe { xiao_runtime_csprng_destroy(&owner.0, &mut output.0, 0) },
        0
    );
    assert_eq!(output.0.tag, XiaoValueTag::None);
    assert_eq!(
        unsafe { xiao_runtime_csprng_size(&alias.0, &mut output.0, 0) },
        6
    );
    error("X06-RUNTIME-025");
    assert_eq!(
        unsafe { xiao_runtime_csprng_destroy(&alias.0, &mut output.0, 0) },
        0
    );
}

#[test]
/// C 结果盒分配失败时原槽不动，同一 nonce 可以重试。
fn b7b_abi_output_allocation_can_retry() {
    let _budget = crate::crypto::BUDGET_TEST_LOCK.lock().unwrap();
    let _scope = abi_env::enter_environment(None);
    let mode = Slot::text("caller");
    let nonce = Slot::bytes(&[0; 12]);
    let empty = Slot::bytes(&[]);
    let mut key = Slot::empty();
    let mut output = Slot(XiaoValue::int(19));
    assert_eq!(
        unsafe { xiao_runtime_aead_new_key(&mode.0, &mut key.0, CRYPTO) },
        0
    );
    assert_eq!(key.0.tag.raw(), 25);
    let seal = |out| unsafe {
        xiao_runtime_aead_seal_with_nonce(&key.0, &nonce.0, &empty.0, &empty.0, out, 0)
    };
    {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size_of::<AbiStrong>());
        assert_eq!(seal(&mut output.0), 6);
        assert!(heap.injected_failure());
    }
    error("X06-RUNTIME-011");
    assert!(matches!(output.runtime(), RuntimeValue::Int(19)));
    assert_eq!(seal(&mut output.0), 0);
    assert_eq!(output.len(), 28);
    assert_eq!(seal(&mut output.0), 6);
    error("AEAD_NONCE_ORDER");
    assert_eq!(output.len(), 28);
}

#[test]
/// 使用正式 provider 的原生槽验证待发队列、失败重试和绝对期限。
fn b7b_abi_tls_queue_and_deadline() {
    let _budget = crate::crypto::BUDGET_TEST_LOCK.lock().unwrap();
    let _scope = abi_env::enter_environment(None);
    let clock = Arc::new(TimeContext::fixed(1_800_000_000_000, 0));
    let _clock = abi_time::enter_clock(Some(Arc::clone(&clock)));
    let name = Slot::text("example.com");
    let alpn = Slot::text("");
    let timeout = XiaoValue::int(100);
    let mut session = Slot::empty();
    let mut output = Slot(XiaoValue::int(9));
    let max = XiaoValue::int(16_384);
    for capabilities in [0, CLOCK] {
        assert_eq!(
            unsafe {
                xiao_runtime_tls_client(&name.0, &alpn.0, &timeout, &mut session.0, capabilities)
            },
            6
        );
        error("X06-RUNTIME-026");
    }
    assert_eq!(
        unsafe {
            xiao_runtime_tls_client(&name.0, &alpn.0, &timeout, &mut session.0, CLOCK | CRYPTO)
        },
        0
    );
    assert_eq!(session.0.tag.raw(), 26);
    let take = |out, caps| unsafe { xiao_runtime_tls_take_output(&session.0, &max, out, caps) };
    assert_eq!(take(&mut output.0, 0), 6);
    error("X06-RUNTIME-026");
    {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size_of::<AbiStrong>());
        assert_eq!(take(&mut output.0, CLOCK), 6);
        assert!(heap.injected_failure());
    }
    error("X06-RUNTIME-011");
    assert!(matches!(output.runtime(), RuntimeValue::Int(9)));
    assert_eq!(take(&mut output.0, CLOCK), 0);
    assert!(output.len() > 0);
    assert_eq!(take(&mut output.0, CLOCK), 0);
    assert_eq!(output.len(), 0);
    assert_eq!(
        unsafe { xiao_runtime_tls_read(&session.0, &max, &mut output.0, CLOCK) },
        6
    );
    error("TLS_STATE");
    assert_eq!(output.len(), 0);
    clock
        .sleep(Duration::from_millis(99) + Duration::from_micros(1), || {
            None::<()>
        })
        .unwrap();
    assert_eq!(
        unsafe { xiao_runtime_tls_remaining_ms(&session.0, &mut output.0, CLOCK) },
        0
    );
    assert!(matches!(output.runtime(), RuntimeValue::Int(1)));
    clock
        .sleep(Duration::from_millis(1), || None::<()>)
        .unwrap();
    assert_eq!(take(&mut output.0, CLOCK), 6);
    error("TLS_TIMEOUT");
    assert!(matches!(output.runtime(), RuntimeValue::Int(1)));
    assert_eq!(
        unsafe { xiao_runtime_tls_state(&session.0, &mut output.0, 0) },
        0
    );
    assert_eq!(output.runtime().display_text().unwrap(), "failed");
    assert_eq!(
        unsafe { xiao_runtime_tls_remaining_ms(&session.0, &mut output.0, CLOCK) },
        0
    );
    assert!(matches!(output.runtime(), RuntimeValue::Int(0)));
    assert_eq!(
        unsafe { xiao_runtime_tls_destroy(&session.0, &mut output.0, 0) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_tls_destroy(&session.0, &mut output.0, 0) },
        0
    );
}
