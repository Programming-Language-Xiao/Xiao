//! 密码请求的归属、清退和失败原子性回归。

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_CRYPTO};

/// 稳定的测试能力集合。
const BOTH: u64 = CAPABILITY_CLOCK | CAPABILITY_CRYPTO;

/// 执行不受中断的受控调用，复用固定钟与正常内核。
fn run(
    request: &CryptoRequest,
    operation: CryptoOperation,
    values: &[&RuntimeValue],
) -> Result<RuntimeValue, &'static str> {
    request.execute(operation, values, BOTH, clock(), || Ok(()))
}

/// 固定钟只用于验证阶段和剩余期限。
fn clock() -> Arc<TimeContext> {
    Arc::new(TimeContext::fixed(1_800_000_000_000, 0))
}

/// 从公开输入创建受控测试字符串。
fn text(value: &str) -> RuntimeValue {
    RuntimeValue::Str(StringHandle::new(value).unwrap())
}

/// 断言操作拒绝身份，不格式化返回值。
fn rejected<T>(result: Result<T, &'static str>, code: &str) {
    let Err(Failure::Runtime(error)) = result else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code);
}

/// 原请求的别名失活，复用槽不继承旧代际，清退擦除仍被持有的载荷。
#[test]
fn b7_request_owner_and_generation() {
    use CryptoOperation::*;
    let _guard = crate::crypto::BUDGET_TEST_LOCK.lock().unwrap();
    let request = CryptoRequest::default();
    let old = run(&request, CsprngRead, &[&RuntimeValue::Int(1)]).unwrap();
    let other_request = CryptoRequest::default();
    rejected(run(&other_request, CsprngSize, &[&old]), "X06-RUNTIME-010");
    let old_slot = handle(&old).unwrap();
    let original = old_slot.identity().unwrap();
    let mut foreign_process = original;
    foreign_process.owner.process = foreign_process.owner.process.wrapping_add(1);
    rejected(
        run(&request, CsprngSize, &[&fixture(foreign_process)]),
        "X06-RUNTIME-025",
    );
    let foreign_thread = thread::spawn(|| thread::current().id()).join().unwrap();
    let mut foreign = original;
    foreign.owner.thread = foreign_thread;
    rejected(
        run(&request, CsprngSize, &[&fixture(foreign)]),
        "X06-RUNTIME-010",
    );

    let released = request.execute(CsprngDestroy, &[&old], 0, clock(), || Err("cancelled"));
    assert!(matches!(released, Err(Failure::Interrupted("cancelled"))));
    assert!(
        matches!(run(&request, CsprngSize, &[&old]), Err(Failure::Runtime(error)) if error.code() == "X06-RUNTIME-025")
    );

    let new = run(&request, CsprngRead, &[&RuntimeValue::Int(2)]).unwrap();
    let new_slot = handle(&new).unwrap();
    let replacement = new_slot.identity().unwrap();
    assert_eq!(original.slot, replacement.slot);
    assert_ne!(original.generation, replacement.generation);
    run(&request, CsprngDestroy, &[&old]).unwrap();
    assert_eq!(
        run(&request, CsprngSize, &[&new]).unwrap(),
        RuntimeValue::Int(2)
    );
    assert_eq!(format!("{new_slot:?}"), "Secret");
    assert_eq!(new.display_text().unwrap_err().code(), "X06-RUNTIME-002");
    assert_eq!(
        crate::VmTransferValue::encode(&new, 0).unwrap_err().code(),
        "X06-RUNTIME-010"
    );
    assert!(!crate::is_hashable(&new));
    drop(request);
    let empty = new_slot
        .0
        .with_payload(RuntimeTypeTag::Secret, |slot: &Material<SecretBytes>| {
            slot.value.is_none()
        })
        .unwrap();
    assert!(empty);
}

/// 构造只有身份的测试对象，用于验证宿主隔离。
fn fixture(identity: Identity) -> RuntimeValue {
    RuntimeValue::Secret(CryptoHandle(
        try_allocate_payload(Material::<SecretBytes> {
            identity,
            value: None,
        })
        .unwrap(),
    ))
}

/// 校验请求槽上限和最晚一次发布检查点回收。
#[test]
fn b7_request_limits_and_cancellation() {
    use CryptoOperation::*;
    let _guard = crate::crypto::BUDGET_TEST_LOCK.lock().unwrap();
    let request = CryptoRequest::default();
    let count = RuntimeValue::Int(1);
    let mut handles = Vec::new();
    for _ in 0..64 {
        handles.push(run(&request, CsprngRead, &[&count]).unwrap());
    }
    rejected(
        run(&request, CsprngRead, &[&count]),
        "CRYPTO_LIMIT_EXCEEDED",
    );
    run(&request, CsprngDestroy, &[&handles[0]]).unwrap();
    let mut checks = 0;
    let interrupted = request.execute(CsprngRead, &[&count], BOTH, clock(), || {
        checks += 1;
        if checks == 6 { Err("deadline") } else { Ok(()) }
    });
    assert!(matches!(interrupted, Err(Failure::Interrupted("deadline"))));
    assert!(run(&request, CsprngRead, &[&count]).is_ok());
    let name = text("example.com");
    let alpn = text("");
    let timeout = RuntimeValue::Int(120_000);
    let sessions: Vec<_> = (0..8)
        .map(|_| run(&request, TlsClient, &[&name, &alpn, &timeout]).unwrap())
        .collect();
    rejected(
        run(&request, TlsClient, &[&name, &alpn, &timeout]),
        "TLS_LIMIT_EXCEEDED",
    );
    drop(sessions);
    assert!(run(&request, TlsClient, &[&name, &alpn, &timeout]).is_ok());
}

/// 让分配恰好失败在发布对象上，确认重试不会丢失 nonce 或待发送字节。
#[test]
fn b7_output_allocation_can_retry() {
    use CryptoOperation::*;
    let _guard = crate::crypto::BUDGET_TEST_LOCK.lock().unwrap();
    let request = CryptoRequest::default();
    let key = run(&request, AeadNewKey, &[&text("caller")]).unwrap();
    let empty = RuntimeValue::Array(ArrayHandle::new(Vec::new()).unwrap());
    let nonce = RuntimeValue::Array(ArrayHandle::new(vec![RuntimeValue::Int(0); 12]).unwrap());
    let arguments = [&key, &nonce, &empty, &empty];
    {
        let heap = HeapCallScope::new();
        // ArrayObject 只拥有一个 Vec。操作的暂存区和完整帧都大于这个大小。
        heap.fail_once_at_size(size_of::<Vec<RuntimeValue>>());
        rejected(
            run(&request, AeadSealWithNonce, &arguments),
            "X06-RUNTIME-011",
        );
        assert!(heap.injected_failure());
    }
    assert!(run(&request, AeadSealWithNonce, &arguments).is_ok());
    rejected(
        run(&request, AeadSealWithNonce, &arguments),
        "AEAD_NONCE_ORDER",
    );

    let session = run(
        &request,
        TlsClient,
        &[&text("example.com"), &text(""), &RuntimeValue::Int(120_000)],
    )
    .unwrap();
    let limit = RuntimeValue::Int(16_384);
    {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size_of::<Vec<RuntimeValue>>());
        rejected(
            run(&request, TlsTakeOutput, &[&session, &limit]),
            "X06-RUNTIME-011",
        );
        assert!(heap.injected_failure());
    }
    let RuntimeValue::Array(wire) = run(&request, TlsTakeOutput, &[&session, &limit]).unwrap()
    else {
        unreachable!();
    };
    assert!(!wire.is_empty());
    let RuntimeValue::Array(drained) = run(&request, TlsTakeOutput, &[&session, &limit]).unwrap()
    else {
        unreachable!();
    };
    assert!(drained.is_empty());
}

/// 拒绝参数和能力缺位时不进入宿主操作检查点。
#[test]
fn b7_capability_precedes_checkpoint() {
    use CryptoOperation::*;
    let request = CryptoRequest::default();
    let count = RuntimeValue::Int(0);
    let mode = text("invalid");
    let name = text("invalid");
    let alpn = text("");
    for (op, values, mask, expected) in [
        (CsprngRead, vec![&count], 0, "X06-RUNTIME-026"),
        (AeadNewKey, vec![&mode], 0, "X06-RUNTIME-026"),
        (
            TlsClient,
            vec![&name, &alpn, &count],
            CAPABILITY_CRYPTO,
            "X06-RUNTIME-026",
        ),
        (
            TlsClient,
            vec![&name, &alpn, &count],
            CAPABILITY_CLOCK,
            "X06-RUNTIME-026",
        ),
        (CsprngRead, vec![&mode], 0, "X06-RUNTIME-002"),
    ] {
        rejected(
            request.execute(op, &values, mask, clock(), || {
                panic!("拒绝必须先于运行检查点");
            }),
            expected,
        );
    }
}
