//! JSON/TOML 承载在发布 ABI 入口的边界回归。

use super::*;
use crate::{ReleaseAction, start_release_trace, take_release_events};

/// 按原有挂起通道取得结构化数据错误。
fn pending() -> RuntimeError {
    PENDING_ERROR.with_borrow(|error| match error.as_ref() {
        Some(PendingError::Recoverable(error)) => error.clone(),
        _ => panic!("缺少可恢复错误"),
    })
}

/// 解析一份静态字节样本，测试直接进入 C ABI。
fn parse(text: &[u8]) -> XiaoValue {
    let mut out = XiaoValue::none();
    assert_eq!(
        unsafe { xiao_runtime_json_parse_bytes(text.as_ptr(), text.len(), &mut out) },
        0
    );
    assert_eq!(out.tag, XiaoValueTag::JsonValue);
    out
}

#[test]
/// 借读、附加位置、类型拒绝、跨线程以及失败后重试的同一值槽。
fn data_abi_borrows_and_preserves_output() {
    let _trace = start_release_trace();
    let mut root = parse(b"[42]");
    let mut child = XiaoValue::none();
    let mut alias = XiaoValue::none();
    assert_eq!(xiao_runtime_value_copy(&root, &mut alias), 0);
    assert_eq!(
        unsafe { xiao_runtime_json_array_get(&root, &XiaoValue::int(0), &mut child) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_json_array_get(&root, &XiaoValue::int(-1), &mut child) },
        5
    );
    assert_eq!(pending().code(), "X06-RUNTIME-014");
    xiao_runtime_error_clear();
    assert_eq!(
        unsafe { xiao_runtime_json_stringify(&XiaoValue::int(0), &mut child) },
        6
    );
    assert_eq!(pending().code(), "X06-RUNTIME-002");
    xiao_runtime_error_clear();

    let invalid = b"[\xff]";
    for parse in [xiao_runtime_json_parse_bytes, xiao_runtime_toml_parse_bytes] {
        assert_eq!(
            unsafe { parse(invalid.as_ptr(), invalid.len(), &mut child) },
            4
        );
        let error = pending();
        assert_eq!(error.code(), "DATA_INVALID_UTF8");
        for (name, expected) in [("byte_offset", 1), ("line", 1), ("column", 2)] {
            assert_eq!(
                error.params()[name],
                xiao_diagnostics::DiagnosticParam::Integer(expected)
            );
        }
        xiao_runtime_error_clear();
    }
    let output = &raw mut child;
    assert_eq!(unsafe { xiao_runtime_json_kind(output, output) }, 2);
    xiao_runtime_error_clear();

    // 跨线程只传裸指针整数，原线程持有槽且等待调用结束。
    let address = (&raw const root).expose_provenance();
    let status = std::thread::spawn(move || {
        let mut output = XiaoValue::none();
        let input = std::ptr::with_exposed_provenance::<XiaoValue>(address);
        let status = unsafe { xiao_runtime_json_kind(input, &mut output) };
        assert_eq!(pending().code(), "X06-RUNTIME-010");
        assert_eq!(output.tag, XiaoValueTag::None);
        status
    })
    .join()
    .unwrap();
    assert_eq!(status, 6);

    let failure = crate::allocation_testing::StringAllocationFailure::after(0);
    assert_eq!(unsafe { xiao_runtime_json_stringify(&root, &mut child) }, 6);
    assert!(failure.was_triggered());
    assert_eq!(pending().code(), "X06-RUNTIME-011");
    xiao_runtime_error_clear();
    drop(failure);
    xiao_runtime_value_release_strong(&mut root);
    xiao_runtime_value_release_strong(&mut alias);
    let mut output = XiaoValue::none();
    assert_eq!(
        unsafe { xiao_runtime_json_number_text(&child, &mut output) },
        0
    );
    assert_eq!(
        unsafe { value_to_runtime(&output) }
            .unwrap()
            .display_text()
            .unwrap(),
        "42"
    );
    xiao_runtime_value_release_strong(&mut child);
    xiao_runtime_value_release_strong(&mut output);
    let destroyed = take_release_events()
        .into_iter()
        .filter(|event| event.action == ReleaseAction::Destroy)
        .count();
    assert_eq!(destroyed, 3);
}
