//! 冻结向量、校验顺序和失败后的收口状态。

use std::cell::Cell;
use std::sync::atomic::Ordering;

use xiao_diagnostics::CAPABILITY_UNAVAILABLE_CODE;
use xiao_intrinsics::CAPABILITY_CRYPTO;

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::crypto::tests::BYTES_CLEANUP;
use crate::crypto::{BUDGET_TEST_LOCK, MAX_OPERATION_BYTES, MAX_PROTECTED_BYTES, protected_bytes};
use crate::operation_control::CHECKPOINT_NODES;
use crate::{
    ALLOCATION_CODE, CONCURRENCY_CANCELLED_CODE, RESOURCE_CLOSED_CODE, TYPE_MISMATCH_CODE,
};

/// B7-0 固定的已知答案向量，包含完整 AEAD 对照数据。
const FROZEN_VECTORS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../../../docs/DevDocs/assets/20o-b7/entry-20261204-b7-0/vectors/known-answer.tsv"
));
/// 契约测试覆盖的两类驱动中断与并发取消身份。
const INTERRUPTS: [&str; 3] = [
    "X09-DRIVER-001",
    "X09-DRIVER-002",
    CONCURRENCY_CANCELLED_CODE,
];

thread_local! {
    /// 记录本线程最近一次待交付整数槽擦除的长度与全零标记。
    static OUTPUT_CLEANUP: Cell<Option<(usize, bool)>> = const { Cell::new(None) };
    /// 控制下一次后端密钥构造是否注入失败。
    static REJECT_BACKEND_KEY: Cell<bool> = const { Cell::new(false) };
}

/// 在待发布结果释放前记录槽数及是否全部为零值整数。
pub(super) fn observe_output(output: &[RuntimeValue]) {
    OUTPUT_CLEANUP.set(Some((
        output.len(),
        output
            .iter()
            .all(|value| matches!(value, RuntimeValue::Int(0))),
    )));
}

/// 读取并清除单次后端密钥构造故障的注入标记。
pub(super) fn reject_backend_key() -> bool {
    REJECT_BACKEND_KEY.replace(false)
}

/// 串行回放 AEAD 的冻结向量、校验、资源及失败收口契约。
#[test]
fn frozen_contract() {
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    known_answer_and_authentication();
    validation_order();
    nonce_modes();
    length_and_key_limits();
    shared_resources();
    allocation_and_backend_failures();
    interruptions_and_cleanup();
    assert_released();
}

/// 用固定语料检查调用方 nonce 跳变、自动计数耗尽和拒绝后的状态。
#[test]
fn b7_aead_corpus() {
    use crate::crypto::tests::Corpus;
    const SEED: u64 = 0x7c0e_ae4d_116d_0001;
    const CASES: usize = 24;
    let _guard = BUDGET_TEST_LOCK.lock().unwrap();
    let mut corpus = Corpus::new(SEED);
    for case in 0..CASES {
        let mut caller = fixture("caller");
        let mut nonce = corpus.bytes(NONCE_BYTES);
        nonce[NONCE_BYTES - 1] = 0x40;
        let data_len = 1 + corpus.below(512);
        let data = runtime_bytes(&corpus.bytes(data_len));
        let ad_len = [0, 1, MAX_AD_BYTES - 1, MAX_AD_BYTES, MAX_AD_BYTES + 1][case % 5];
        let ad = runtime_bytes(&corpus.bytes(ad_len));
        let mut slots = runtime_bytes(&nonce);
        for wrong in [
            &slots[..NONCE_BYTES - 1],
            &[slots.as_slice(), &[RuntimeValue::Int(0)]].concat(),
        ] {
            assert_error(
                seal_with_nonce(&mut caller, wrong, &data, &[], ready),
                "AEAD_NONCE_LENGTH",
                RuntimeErrorKind::Other,
            );
        }
        if ad_len > MAX_AD_BYTES {
            assert_error(
                seal_with_nonce(&mut caller, &slots, &data, &ad, ready),
                "CRYPTO_LIMIT_EXCEEDED",
                RuntimeErrorKind::Resource,
            );
        }
        let ad = &ad[..ad_len.min(MAX_AD_BYTES)];
        let first = seal_with_nonce(&mut caller, &slots, &data, ad, ready).unwrap();
        let delta = 1 + corpus.below(0x80) as i64;
        slots[NONCE_BYTES - 1] = RuntimeValue::Int(0x40 + delta);
        let second = seal_with_nonce(&mut caller, &slots, &data, ad, ready).unwrap();
        assert_eq!(second[..NONCE_BYTES], slots);
        for invalid in [&slots[..], &first[..NONCE_BYTES]] {
            assert_error(
                seal_with_nonce(&mut caller, invalid, &data, ad, ready),
                "AEAD_NONCE_ORDER",
                RuntimeErrorKind::Other,
            );
        }
        assert_eq!(open(&mut caller, &first, ad, ready).unwrap(), data);
        assert_eq!(open(&mut caller, &second, ad, ready).unwrap(), data);
        let cut = FRAME_OVERHEAD + corpus.below(data_len);
        assert_auth_failure(&mut caller, &second[..cut], ad);
        let mut tampered = second;
        let index = match case % 3 {
            0 => corpus.below(NONCE_BYTES),
            1 => NONCE_BYTES + corpus.below(data_len),
            _ => NONCE_BYTES + data_len + corpus.below(TAG_BYTES),
        };
        flip(&mut tampered[index]);
        assert_auth_failure(&mut caller, &tampered, ad);

        let mut auto = fixture("auto");
        let steps = corpus.below(4) as u32;
        let start = u32::MAX - steps;
        auto.live_mut().unwrap().nonces = NonceState::Auto(u64::from(start));
        for counter in start..=u32::MAX {
            let frame = seal(&mut auto, &data, ad, ready).unwrap();
            assert_eq!(
                frame[PREFIX_BYTES..NONCE_BYTES],
                runtime_bytes(&counter.to_be_bytes())
            );
            assert_eq!(open(&mut auto, &frame, ad, ready).unwrap(), data);
        }
        assert_error(
            seal(&mut auto, &data, ad, ready),
            "AEAD_KEY_LIMIT",
            RuntimeErrorKind::Resource,
        );
        assert!(
            matches!(auto.live_mut().unwrap().nonces, NonceState::Auto(next) if next == 1 << 32)
        );
    }
    assert_released();
    corpus.report("aead", CASES);
}

/// 模拟始终允许继续执行的运行检查点。
fn ready() -> CheckpointResult<&'static str> {
    Ok(())
}

/// 核对错误身份与类别，并确认认证失败的参数为空。
fn assert_error<T>(result: Result<T, &str>, code: &str, kind: RuntimeErrorKind) {
    let Err(Failure::Runtime(error)) = result else {
        panic!("预期 Runtime 错误 {code}");
    };
    assert_eq!(error.code(), code);
    assert_eq!(error.kind(), kind);
    if code == "AEAD_AUTH_FAILED" {
        assert!(error.params().is_empty());
    }
}

/// 断言操作返回指定身份的运行中断。
fn assert_interrupted<T>(result: Result<T, &str>, reason: &str) {
    assert!(matches!(result, Err(Failure::Interrupted(actual)) if actual == reason));
}

/// 核对 AEAD 密钥槽与进程保护内存预约均已归还。
fn assert_released() {
    assert_eq!(LIVE_KEYS.load(Ordering::Relaxed), 0);
    assert_eq!(protected_bytes(), 0);
}

/// 将原始测试字节转换为内核接收的整数槽序列。
fn runtime_bytes(bytes: &[u8]) -> Vec<RuntimeValue> {
    bytes
        .iter()
        .map(|&byte| RuntimeValue::Int(i64::from(byte)))
        .collect()
}

/// 将公开向量的十六进制文本恢复为字节序列。
fn unhex(hex: &str) -> Vec<u8> {
    assert_eq!(hex.len() % 2, 0);
    hex.as_bytes()
        .chunks_exact(2)
        .map(|pair| {
            std::str::from_utf8(pair)
                .ok()
                .and_then(|pair| u8::from_str_radix(pair, 16).ok())
                .expect("向量必须由十六进制字节组成")
        })
        .collect()
}

/// 以已授权的模式和指定测试熵源执行密钥创建内核。
fn run_key(
    mode: &RuntimeValue,
    checkpoint: impl FnMut() -> CheckpointResult<&'static str>,
    mut entropy: impl FnMut(&mut [u8]) -> Option<usize>,
) -> Result<AeadKeyState, &'static str> {
    new_key_inner(
        mode,
        CAPABILITY_CRYPTO,
        checkpoint,
        || Ok(()),
        Some(&mut entropy),
    )
}

/// 用固定字节填满目标切片，模拟一次完整的熵源写入。
fn full(dest: &mut [u8]) -> Option<usize> {
    dest.fill(0xa5);
    Some(dest.len())
}

/// 在意外访问熵源时立即令测试失败。
fn forbidden_source(_: &mut [u8]) -> Option<usize> {
    panic!("不应访问熵源");
}

/// 使用确定性测试熵源创建指定模式的存活密钥。
fn fixture(mode: &str) -> AeadKeyState {
    run_key(&RuntimeValue::new_string(mode).unwrap(), ready, full).unwrap()
}

/// 分别核对封装与解封方向的尝试次数及累计字节数。
fn assert_usage(key: &AeadKeyState, sealing: (u64, u64), opening: (u64, u64)) {
    let key = key.live.as_ref().unwrap();
    assert_eq!((key.sealing.attempts, key.sealing.bytes), sealing);
    assert_eq!((key.opening.attempts, key.opening.bytes), opening);
}

/// 消费两类清理记录，断言指定数量的字节与输出槽均已擦除。
fn assert_cleanup(bytes: usize, output: usize) {
    assert_eq!(BYTES_CLEANUP.take(), Some((bytes, true)));
    assert_eq!(OUTPUT_CLEANUP.take(), Some((output, true)));
}

/// 回放 RFC 认证加密向量，核对完整帧、认证结果与双向用量。
fn known_answer_and_authentication() {
    let (input, key, nonce, ad, ciphertext_and_tag) = FROZEN_VECTORS
        .lines()
        .find_map(|line| {
            let fields: Vec<_> = line.split('\t').collect();
            match fields[..] {
                ["aead", "chacha20-poly1305", input, key, nonce, ad, expected] => {
                    Some((input, key, nonce, ad, expected))
                }
                _ => None,
            }
        })
        .unwrap();
    let key_bytes = unhex(key);
    let mut key = run_key(
        &RuntimeValue::new_string("caller").unwrap(),
        ready,
        |dest| {
            dest.copy_from_slice(&key_bytes);
            Some(dest.len())
        },
    )
    .unwrap();
    let plaintext = runtime_bytes(&unhex(input));
    let nonce = runtime_bytes(&unhex(nonce));
    let ad = runtime_bytes(&unhex(ad));
    let ciphertext_and_tag = runtime_bytes(&unhex(ciphertext_and_tag));
    let (ciphertext, tag) = ciphertext_and_tag.split_at(plaintext.len());
    assert_eq!(tag.len(), TAG_BYTES);
    let ciphertext_end = NONCE_BYTES + plaintext.len();

    let sealed = seal_with_nonce(&mut key, &nonce, &plaintext, &ad, ready).unwrap();
    assert_eq!(sealed.len(), FRAME_OVERHEAD + plaintext.len());
    assert!(sealed[..NONCE_BYTES] == nonce, "RFC 帧 nonce 不一致");
    assert!(
        sealed[NONCE_BYTES..ciphertext_end] == *ciphertext,
        "RFC 密文不一致"
    );
    assert!(sealed[ciphertext_end..] == *tag, "RFC 完整标签不一致");
    let expected = [nonce, ciphertext_and_tag].concat();
    for _ in 0..2 {
        assert!(
            open(&mut key, &expected, &ad, ready).unwrap() == plaintext,
            "RFC 明文不一致"
        );
    }

    for index in [0, NONCE_BYTES, ciphertext_end] {
        let mut tampered = expected.clone();
        flip(&mut tampered[index]);
        assert_auth_failure(&mut key, &tampered, &ad);
    }
    let mut wrong_ad = ad.clone();
    flip(&mut wrong_ad[0]);
    assert_auth_failure(&mut key, &expected, &wrong_ad);
    assert_auth_failure(&mut fixture("caller"), &expected, &ad);
    let charged = (plaintext.len() + ad.len()) as u64;
    assert_usage(&key, (1, charged), (6, 6 * charged));
}

/// 翻转测试整数槽的最低位以构造篡改样本。
fn flip(value: &mut RuntimeValue) {
    let RuntimeValue::Int(byte) = value else {
        panic!("只篡改整数槽");
    };
    *byte ^= 1;
}

/// 核对统一的认证失败身份及暂存擦除，确认没有明文槽交付。
fn assert_auth_failure(key: &mut AeadKeyState, frame: &[RuntimeValue], ad: &[RuntimeValue]) {
    assert_error(
        open(key, frame, ad, ready),
        "AEAD_AUTH_FAILED",
        RuntimeErrorKind::Other,
    );
    assert_cleanup(frame.len() + ad.len(), 0);
}

/// 核对创建、封装和解封的拒绝优先级以及销毁后的错误身份。
fn validation_order() {
    let invalid_mode = RuntimeValue::new_string("Auto").unwrap();
    let no_checkpoint =
        || -> CheckpointResult<&'static str> { panic!("不应进入运行检查点") };
    assert_error(
        new_key(&RuntimeValue::Int(0), 0, no_checkpoint),
        TYPE_MISMATCH_CODE,
        RuntimeErrorKind::Type,
    );
    assert_error(
        new_key(&invalid_mode, 0, no_checkpoint),
        CAPABILITY_UNAVAILABLE_CODE,
        RuntimeErrorKind::Resource,
    );
    assert_interrupted(
        run_key(&invalid_mode, || Err(INTERRUPTS[0]), forbidden_source),
        INTERRUPTS[0],
    );
    assert_error(
        run_key(&invalid_mode, ready, forbidden_source),
        "AEAD_INVALID_MODE",
        RuntimeErrorKind::Other,
    );
    for mode in ["auto", "caller"] {
        let key = new_key(
            &RuntimeValue::new_string(mode).unwrap(),
            CAPABILITY_CRYPTO,
            ready,
        )
        .unwrap();
        assert_eq!(key.len().unwrap(), KEY_BYTES);
        assert_eq!(key.raw().unwrap().len(), KEY_BYTES);
        assert!(format!("{key:?}") == "AeadKeyState", "密钥调试文本必须固定");
    }

    let mut auto = fixture("auto");
    let mut caller = fixture("caller");
    let nonce = runtime_bytes(&[0; NONCE_BYTES]);
    let wrong_type = [RuntimeValue::Sint(0)];
    let wrong_byte = [RuntimeValue::Int(256)];
    let long_ad = vec![RuntimeValue::Bool(false); MAX_AD_BYTES + 1];
    assert_error(
        seal_with_nonce(&mut auto, &nonce[..11], &wrong_type, &long_ad, ready),
        "AEAD_INVALID_MODE",
        RuntimeErrorKind::Other,
    );
    assert_error(
        seal(&mut caller, &wrong_type, &long_ad, ready),
        "AEAD_INVALID_MODE",
        RuntimeErrorKind::Other,
    );
    for length in [11, 13] {
        let wrong_nonce = vec![RuntimeValue::Bool(false); length];
        assert_error(
            seal_with_nonce(&mut caller, &wrong_nonce, &wrong_type, &long_ad, ready),
            "AEAD_NONCE_LENGTH",
            RuntimeErrorKind::Other,
        );
    }
    let mut invalid_nonce = nonce.clone();
    invalid_nonce[0] = RuntimeValue::Int(-1);
    invalid_nonce[1] = RuntimeValue::Bool(false);
    assert_error(
        seal_with_nonce(&mut caller, &invalid_nonce, &wrong_type, &long_ad, ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        seal_with_nonce(&mut caller, &invalid_nonce, &wrong_type, &[], ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert_error(
        seal_with_nonce(&mut caller, &nonce, &wrong_type, &wrong_byte, ready),
        TYPE_MISMATCH_CODE,
        RuntimeErrorKind::Type,
    );
    assert_error(
        seal(&mut auto, &wrong_byte, &wrong_type, ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert_usage(&auto, (0, 0), (0, 0));
    assert_usage(&caller, (0, 0), (0, 0));

    seal_with_nonce(&mut caller, &nonce, &[], &[], ready).unwrap();
    let live = caller.live_mut().unwrap();
    live.sealing.attempts = MAX_ATTEMPTS;
    live.opening.attempts = MAX_ATTEMPTS;
    assert_error(
        seal_with_nonce(&mut caller, &nonce, &[], &wrong_byte, ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert_error(
        seal_with_nonce(&mut caller, &nonce, &[], &[], ready),
        "AEAD_NONCE_ORDER",
        RuntimeErrorKind::Other,
    );
    assert_error(
        open(&mut caller, &wrong_type, &long_ad, ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        open(&mut caller, &wrong_type, &wrong_byte, ready),
        TYPE_MISMATCH_CODE,
        RuntimeErrorKind::Type,
    );
    assert_error(
        open(&mut caller, &[], &wrong_byte, ready),
        "CRYPTO_INVALID_BYTE",
        RuntimeErrorKind::Other,
    );
    assert_error(
        open(&mut caller, &[], &[], ready),
        "AEAD_AUTH_FAILED",
        RuntimeErrorKind::Other,
    );
    assert_usage(&caller, (MAX_ATTEMPTS, 0), (MAX_ATTEMPTS, 0));

    destroy(&mut caller, ready).unwrap();
    assert_interrupted(
        seal(&mut caller, &wrong_type, &long_ad, || Err(INTERRUPTS[0])),
        INTERRUPTS[0],
    );
    assert_error(
        seal(&mut caller, &wrong_type, &long_ad, ready),
        RESOURCE_CLOSED_CODE,
        RuntimeErrorKind::Resource,
    );
    assert_error(
        seal_with_nonce(&mut caller, &[], &wrong_type, &long_ad, ready),
        RESOURCE_CLOSED_CODE,
        RuntimeErrorKind::Resource,
    );
    assert_error(
        open(&mut caller, &wrong_type, &long_ad, ready),
        RESOURCE_CLOSED_CODE,
        RuntimeErrorKind::Resource,
    );
    assert!(matches!(caller.len(), Err(error) if error.code() == RESOURCE_CLOSED_CODE));
    assert!(matches!(caller.raw(), Err(error) if error.code() == RESOURCE_CLOSED_CODE));
}

/// 核对自动 nonce 的计数边界与调用方 nonce 的严格递增约束。
fn nonce_modes() {
    let mut auto = fixture("auto");
    for counter in [0, 1] {
        assert_auto_nonce(&mut auto, counter);
    }
    auto.live_mut().unwrap().nonces = NonceState::Auto(u64::from(u32::MAX) - 1);
    for counter in [u32::MAX - 1, u32::MAX] {
        assert_auto_nonce(&mut auto, counter);
    }
    assert_error(
        seal(&mut auto, &[], &[], ready),
        "AEAD_KEY_LIMIT",
        RuntimeErrorKind::Resource,
    );
    assert_usage(&auto, (4, 0), (0, 0));
    assert!(matches!(auto.live_mut().unwrap().nonces, NonceState::Auto(next) if next == 1 << 32));

    let mut caller = fixture("caller");
    let lower = runtime_bytes(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 255]);
    let higher = runtime_bytes(&[0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 0]);
    for nonce in [&lower, &higher] {
        let frame = seal_with_nonce(&mut caller, nonce, &[], &[], ready).unwrap();
        assert!(frame[..NONCE_BYTES] == **nonce);
    }
    for nonce in [&higher, &lower] {
        assert_error(
            seal_with_nonce(&mut caller, nonce, &[], &[], ready),
            "AEAD_NONCE_ORDER",
            RuntimeErrorKind::Other,
        );
    }
    seal_with_nonce(
        &mut caller,
        &runtime_bytes(&[255; NONCE_BYTES]),
        &[],
        &[],
        ready,
    )
    .unwrap();
    assert_error(
        seal_with_nonce(&mut caller, &higher, &[], &[], ready),
        "AEAD_NONCE_ORDER",
        RuntimeErrorKind::Other,
    );
    assert_usage(&caller, (3, 0), (0, 0));
}

/// 封装空帧并核对 nonce 的固定测试前缀与大端计数值。
fn assert_auto_nonce(key: &mut AeadKeyState, counter: u32) {
    let frame = seal(key, &[], &[], ready).unwrap();
    assert!(frame[..PREFIX_BYTES] == runtime_bytes(&[0xa5; PREFIX_BYTES]));
    assert!(frame[PREFIX_BYTES..NONCE_BYTES] == runtime_bytes(&counter.to_be_bytes()));
}

/// 核对单次长度上限与密钥双向累计额度的独立计费边界。
fn length_and_key_limits() {
    let mut key = fixture("auto");
    let mut plaintext = vec![RuntimeValue::Int(0x5b); MAX_PLAINTEXT_BYTES];
    let mut ad = vec![RuntimeValue::Int(0x71); MAX_AD_BYTES];
    let mut frame = seal(&mut key, &plaintext, &ad, ready).unwrap();
    assert_eq!(frame.len(), MAX_FRAME_BYTES);
    assert!(open(&mut key, &frame, &ad, ready).unwrap() == plaintext);
    plaintext.push(RuntimeValue::Bool(false));
    frame.push(RuntimeValue::Bool(false));
    assert_error(
        seal(&mut key, &plaintext, &[], ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        open(&mut key, &frame, &[], ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    ad.push(RuntimeValue::Bool(false));
    assert_error(
        seal(&mut key, &[], &ad, ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        open(&mut key, &[], &ad, ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    let charged = (MAX_PLAINTEXT_BYTES + MAX_AD_BYTES) as u64;
    assert_usage(&key, (1, charged), (1, charged));

    let mut key = fixture("auto");
    key.live_mut().unwrap().sealing.attempts = MAX_ATTEMPTS - 1;
    let empty_frame = seal(&mut key, &[], &[], ready).unwrap();
    assert_eq!(empty_frame.len(), FRAME_OVERHEAD);
    assert_error(
        seal(&mut key, &[], &[], ready),
        "AEAD_KEY_LIMIT",
        RuntimeErrorKind::Resource,
    );
    assert!(open(&mut key, &empty_frame, &[], ready).unwrap().is_empty());
    key.live_mut().unwrap().opening.attempts = MAX_ATTEMPTS - 1;
    let mut tampered = empty_frame.clone();
    flip(&mut tampered[NONCE_BYTES]);
    assert_auth_failure(&mut key, &tampered, &[]);
    assert_error(
        open(&mut key, &empty_frame, &[], ready),
        "AEAD_KEY_LIMIT",
        RuntimeErrorKind::Resource,
    );
    assert_usage(&key, (MAX_ATTEMPTS, 0), (MAX_ATTEMPTS, 0));

    let mut key = fixture("auto");
    let plaintext = [RuntimeValue::Int(2)];
    let ad = [RuntimeValue::Int(3), RuntimeValue::Int(4)];
    let live = key.live_mut().unwrap();
    live.sealing.bytes = MAX_PAYLOAD_AND_AD_BYTES - 3;
    live.opening.bytes = MAX_PAYLOAD_AND_AD_BYTES - 3;
    let frame = seal(&mut key, &plaintext, &ad, ready).unwrap();
    assert!(open(&mut key, &frame, &ad, ready).unwrap() == plaintext);
    assert_error(
        seal(&mut key, &[], &ad, ready),
        "AEAD_KEY_LIMIT",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        open(&mut key, &frame, &[], ready),
        "AEAD_KEY_LIMIT",
        RuntimeErrorKind::Resource,
    );
    assert_usage(
        &key,
        (1, MAX_PAYLOAD_AND_AD_BYTES),
        (1, MAX_PAYLOAD_AND_AD_BYTES),
    );
    let frame = seal(&mut key, &[], &[], ready).unwrap();
    assert!(open(&mut key, &frame, &[], ready).unwrap().is_empty());
    assert_usage(
        &key,
        (2, MAX_PAYLOAD_AND_AD_BYTES),
        (2, MAX_PAYLOAD_AND_AD_BYTES),
    );
}

/// 验证密钥槽、共用取熵槽及保护内存额度的超限拒绝和释放后重试。
fn shared_resources() {
    let mode = RuntimeValue::new_string("caller").unwrap();
    let mut keys: Vec<_> = (0..MAX_PROCESS_KEYS)
        .map(|_| run_key(&mode, ready, full).unwrap())
        .collect();
    assert_eq!(protected_bytes(), MAX_PROCESS_KEYS * KEY_BYTES);
    assert_error(
        run_key(&mode, ready, forbidden_source),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    destroy(keys.last_mut().unwrap(), ready).unwrap();
    keys.push(run_key(&mode, ready, full).unwrap());
    drop(keys);
    assert_released();

    let mut slots: Vec<_> = (0..64).map(|_| reserve_entropy().unwrap()).collect();
    assert_error(
        run_key(&mode, ready, forbidden_source),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        crate::csprng::read(&RuntimeValue::Int(1), CAPABILITY_CRYPTO, ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_released();
    drop(slots.pop());
    drop(run_key(&mode, ready, full).unwrap());
    assert!(crate::csprng::read(&RuntimeValue::Int(1), CAPABILITY_CRYPTO, ready).is_ok());
    drop(slots);
    assert_released();

    let mut key = fixture("caller");
    let first = runtime_bytes(&[0; NONCE_BYTES]);
    let second = runtime_bytes(&[1; NONCE_BYTES]);
    let frame = seal_with_nonce(&mut key, &first, &[], &[], ready).unwrap();
    let budget: Vec<_> = (0..MAX_PROTECTED_BYTES / MAX_OPERATION_BYTES)
        .map(|index| {
            let already_reserved = if index == 0 { KEY_BYTES } else { 0 };
            Reservation::acquire(MAX_OPERATION_BYTES - already_reserved).unwrap()
        })
        .collect();
    assert_eq!(protected_bytes(), MAX_PROTECTED_BYTES);
    assert_error(
        run_key(&mode, ready, forbidden_source),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        seal_with_nonce(&mut key, &second, &[], &[], ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_error(
        open(&mut key, &frame, &[], ready),
        "CRYPTO_LIMIT_EXCEEDED",
        RuntimeErrorKind::Resource,
    );
    assert_usage(&key, (1, 0), (0, 0));
    drop(budget);
    assert!(seal_with_nonce(&mut key, &second, &[], &[], ready).is_ok());
    assert!(open(&mut key, &frame, &[], ready).is_ok());
    assert_eq!(protected_bytes(), KEY_BYTES);
}

/// 注入分配和后端故障，核对资源回收、用量登记边界与后续重试。
fn allocation_and_backend_failures() {
    let mode = RuntimeValue::new_string("auto").unwrap();
    {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(KEY_BYTES + PREFIX_BYTES);
        assert_error(
            run_key(&mode, ready, forbidden_source),
            ALLOCATION_CODE,
            RuntimeErrorKind::Resource,
        );
        assert!(heap.injected_failure());
        assert_eq!(heap.live_bytes(), 0);
        assert_released();
    }

    let mut key = fixture("caller");
    let first = runtime_bytes(&[0; NONCE_BYTES]);
    let second = runtime_bytes(&[1; NONCE_BYTES]);
    let plaintext = runtime_bytes(&[2; 5]);
    let ad = runtime_bytes(&[3; 3]);
    let frame_len = FRAME_OVERHEAD + plaintext.len();
    for size in [frame_len + ad.len(), frame_len * size_of::<RuntimeValue>()] {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size);
        assert_error(
            seal_with_nonce(&mut key, &first, &plaintext, &ad, ready),
            ALLOCATION_CODE,
            RuntimeErrorKind::Resource,
        );
        assert!(heap.injected_failure());
        assert_eq!(heap.live_bytes(), 0);
        assert_usage(&key, (0, 0), (0, 0));
        assert!(matches!(
            key.live_mut().unwrap().nonces,
            NonceState::Caller(None)
        ));
    }

    let heap = HeapCallScope::new();
    let frame = seal_with_nonce(&mut key, &first, &plaintext, &ad, ready).unwrap();
    assert_eq!(heap.counts(), (2, 1));
    drop(heap);
    for size in [
        frame_len + ad.len(),
        plaintext.len() * size_of::<RuntimeValue>(),
    ] {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(size);
        assert_error(
            open(&mut key, &frame, &ad, ready),
            ALLOCATION_CODE,
            RuntimeErrorKind::Resource,
        );
        assert!(heap.injected_failure());
        assert_eq!(heap.live_bytes(), 0);
        assert_usage(&key, (1, 8), (0, 0));
    }
    let heap = HeapCallScope::new();
    let decoded = open(&mut key, &frame, &ad, ready).unwrap();
    assert!(decoded == plaintext);
    assert_eq!(heap.counts(), (2, 1));
    drop(decoded);
    assert_eq!(heap.live_bytes(), 0);
    drop(heap);

    REJECT_BACKEND_KEY.set(true);
    assert_error(
        seal_with_nonce(&mut key, &second, &plaintext, &ad, ready),
        "CRYPTO_INTERNAL",
        RuntimeErrorKind::Other,
    );
    assert_cleanup(frame_len + ad.len(), 0);
    assert_error(
        seal_with_nonce(&mut key, &second, &plaintext, &ad, ready),
        "AEAD_NONCE_ORDER",
        RuntimeErrorKind::Other,
    );
    REJECT_BACKEND_KEY.set(true);
    assert_error(
        open(&mut key, &frame, &ad, ready),
        "CRYPTO_INTERNAL",
        RuntimeErrorKind::Other,
    );
    assert_cleanup(frame_len + ad.len(), 0);
    assert_usage(&key, (2, 16), (2, 16));
    let third = runtime_bytes(&[2; NONCE_BYTES]);
    assert!(seal_with_nonce(&mut key, &third, &plaintext, &ad, ready).is_ok());
    assert!(open(&mut key, &frame, &ad, ready).unwrap() == plaintext);
}

/// 构造在指定检查点序号返回给定中断身份的运行控制闭包。
fn interrupt_at(at: usize, reason: &'static str) -> impl FnMut() -> CheckpointResult<&'static str> {
    let mut checks = 0;
    move || {
        checks += 1;
        if checks == at { Err(reason) } else { Ok(()) }
    }
}

/// 核对各操作中断后的用量、缓冲擦除及密钥释放契约。
fn interruptions_and_cleanup() {
    let mode = RuntimeValue::new_string("auto").unwrap();
    for reason in INTERRUPTS {
        // 入口、分配前后、取熵前后和最终交付。
        for at in 1..=6 {
            BYTES_CLEANUP.take();
            let heap = HeapCallScope::new();
            assert_interrupted(run_key(&mode, interrupt_at(at, reason), full), reason);
            assert_eq!(
                BYTES_CLEANUP.take(),
                (at >= 3).then_some((KEY_BYTES + PREFIX_BYTES, true))
            );
            assert_eq!(heap.live_bytes(), 0);
            assert_released();
        }
    }
    let mut calls = 0;
    assert_error(
        run_key(&mode, ready, |remaining| {
            calls += 1;
            if calls == 1 {
                full(&mut remaining[..KEY_BYTES])
            } else {
                None
            }
        }),
        "CSPRNG_ENTROPY_FAILED",
        RuntimeErrorKind::Resource,
    );
    assert_eq!(calls, 2);
    assert_eq!(BYTES_CLEANUP.take(), Some((KEY_BYTES + PREFIX_BYTES, true)));
    assert_released();

    let plaintext = [RuntimeValue::Int(0xb5)];
    for reason in INTERRUPTS {
        for at in 1..=6 {
            let mut key = fixture("auto");
            let frame = seal(&mut key, &plaintext, &[], ready).unwrap();
            // 短载荷的第 4 次检查在预约前，第 5、6 次分别在后端后、交付前。
            let consumed = u64::from(at >= 5);
            assert_interrupted(
                seal(&mut key, &plaintext, &[], interrupt_at(at, reason)),
                reason,
            );
            assert_usage(&key, (1 + consumed, 1 + consumed), (0, 0));
            if at >= 5 {
                assert_cleanup(frame.len(), if at == 6 { frame.len() } else { 0 });
            }
            assert_auto_nonce(&mut key, 1 + consumed as u32);
            assert_interrupted(
                open(&mut key, &frame, &[], interrupt_at(at, reason)),
                reason,
            );
            assert_usage(&key, (2 + consumed, 1 + consumed), (consumed, consumed));
            if at >= 5 {
                assert_cleanup(frame.len(), if at == 6 { plaintext.len() } else { 0 });
            }
            assert_eq!(protected_bytes(), KEY_BYTES + PREFIX_BYTES);
        }
    }

    let mut key = fixture("caller");
    let nonce = runtime_bytes(&[0; NONCE_BYTES]);
    let plaintext = vec![RuntimeValue::Int(0xb5); CHECKPOINT_NODES + 3];
    let frame = seal_with_nonce(&mut key, &nonce, &plaintext, &[], ready).unwrap();
    let reason = INTERRUPTS[0];
    assert_interrupted(open(&mut key, &frame, &[], interrupt_at(5, reason)), reason);
    assert_cleanup(CHECKPOINT_NODES, 0);
    assert_usage(&key, (1, plaintext.len() as u64), (0, 0));
    assert_interrupted(open(&mut key, &frame, &[], interrupt_at(8, reason)), reason);
    assert_cleanup(frame.len(), CHECKPOINT_NODES);
    assert_usage(
        &key,
        (1, plaintext.len() as u64),
        (1, plaintext.len() as u64),
    );
    assert!(open(&mut key, &frame, &[], ready).unwrap() == plaintext);

    assert_interrupted(
        destroy(&mut key, || {
            assert_eq!(BYTES_CLEANUP.take(), Some((KEY_BYTES, true)));
            assert_released();
            Err(reason)
        }),
        reason,
    );
    destroy(&mut key, ready).unwrap();
    assert!(BYTES_CLEANUP.take().is_none());

    let key = run_key(&mode, ready, full).unwrap();
    let heap = HeapCallScope::new();
    drop(key);
    assert_eq!(BYTES_CLEANUP.take(), Some((KEY_BYTES + PREFIX_BYTES, true)));
    assert_eq!(heap.counts(), (0, 1));
    assert_released();
}
