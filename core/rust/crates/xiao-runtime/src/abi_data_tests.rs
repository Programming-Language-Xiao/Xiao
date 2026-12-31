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
/// 归档槽在类型、数据和能力失败后保留调用方的旧拥有值。
fn archive_abi_validates_before_replacing_the_output() {
    let mut format = runtime_to_value(&RuntimeValue::new_string("zip").unwrap()).unwrap();
    let mut path = runtime_to_value(&RuntimeValue::new_string("absent.zip").unwrap()).unwrap();
    let mut out = runtime_to_value(&RuntimeValue::new_string("preserved").unwrap()).unwrap();
    let before = unsafe { out.payload.raw };
    let unchanged = |status, code, out: &XiaoValue| {
        assert_ne!(status, 0);
        assert_eq!(pending().code(), code);
        assert_eq!(unsafe { out.payload.raw }, before);
        xiao_runtime_error_clear();
    };
    let status = unsafe { xiao_runtime_archive_list_bytes(&format, &XiaoValue::int(0), &mut out) };
    unchanged(status, "X06-RUNTIME-002", &out);
    let status = unsafe { xiao_runtime_archive_list_file(&format, &path, &mut out, 0) };
    unchanged(status, "X06-RUNTIME-026", &out);
    let fixture = include_bytes!("../../../../../tests/fixtures/docs/archive/python.zip");
    let items = fixture
        .iter()
        .map(|&byte| RuntimeValue::Int(i64::from(byte)))
        .collect();
    let mut fixture =
        runtime_to_value(&RuntimeValue::Array(ArrayHandle::new(items).unwrap())).unwrap();
    assert_eq!(
        unsafe { xiao_runtime_archive_list_bytes(&format, &fixture, &mut out) },
        0
    );
    assert_eq!(out.tag, XiaoValueTag::Array);
    for value in [&mut out, &mut fixture, &mut path, &mut format] {
        xiao_runtime_value_release_strong(value);
    }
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

#[test]
/// 新标签按 Runtime 线程隔离，错误、分配失败后可用原槽继续构造和读值。
fn numeric_abi_borrows_and_preserves_output() {
    let mut text = runtime_to_value(&RuntimeValue::Str(StringHandle::new("0.5").unwrap())).unwrap();
    let mut lint = runtime_to_value(&RuntimeValue::new_lint("0").unwrap()).unwrap();
    let mut decimal = XiaoValue::none();
    let mut fraction = XiaoValue::none();
    let mut random = XiaoValue::none();
    assert_eq!(
        unsafe { xiao_runtime_decimal_parse(&text, &mut decimal) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_fractions_from_decimal(&decimal, &mut fraction) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_random_seed_value(&lint, &mut random) },
        0
    );
    for (slot, tag, read) in [
        (
            &decimal,
            XiaoValueTag::Decimal,
            xiao_runtime_decimal_format as unsafe extern "C" fn(_, _) -> _,
        ),
        (
            &fraction,
            XiaoValueTag::Fraction,
            xiao_runtime_fractions_format,
        ),
        (
            &random,
            XiaoValueTag::RandomState,
            xiao_runtime_random_unit_float,
        ),
    ] {
        assert_eq!(slot.tag, tag);
        let address = std::ptr::from_ref(slot).expose_provenance();
        std::thread::spawn(move || {
            let input = std::ptr::with_exposed_provenance::<XiaoValue>(address);
            let mut out = XiaoValue::int(42);
            assert_eq!(unsafe { read(input, &mut out) }, 6);
            assert_eq!(pending().code(), "X06-RUNTIME-010");
            assert_eq!(out.tag, XiaoValueTag::Int);
            assert_eq!(unsafe { out.payload.i64_value }, 42);
        })
        .join()
        .unwrap();
    }

    let mut alias = XiaoValue::none();
    assert_eq!(xiao_runtime_value_copy(&decimal, &mut alias), 0);
    xiao_runtime_value_release_strong(&mut decimal);
    assert_eq!(decimal.tag, XiaoValueTag::None);
    assert_eq!(
        unsafe { xiao_runtime_decimal_format(std::ptr::null(), &mut text) },
        1
    );
    assert_eq!(pending().code(), "X06-RUNTIME-012");
    xiao_runtime_error_clear();
    assert_eq!(
        unsafe { xiao_runtime_decimal_format(&fraction, &mut text) },
        6
    );
    assert_eq!(pending().code(), "X06-RUNTIME-002");
    xiao_runtime_error_clear();
    let overlapping = &raw mut alias;
    assert_eq!(
        unsafe { xiao_runtime_decimal_format(overlapping, overlapping) },
        2
    );
    xiao_runtime_error_clear();

    let failure = crate::allocation_testing::StringAllocationFailure::after(0);
    assert_eq!(
        unsafe { xiao_runtime_fractions_format(&fraction, &mut text) },
        6
    );
    assert!(failure.was_triggered());
    assert_eq!(pending().code(), "X06-RUNTIME-011");
    xiao_runtime_error_clear();
    drop(failure);
    assert_eq!(
        unsafe { value_to_runtime(&text) }
            .unwrap()
            .display_text()
            .unwrap(),
        "0.5"
    );
    assert_eq!(
        unsafe { xiao_runtime_fractions_format(&fraction, &mut text) },
        0
    );
    assert_eq!(
        unsafe { value_to_runtime(&text) }
            .unwrap()
            .display_text()
            .unwrap(),
        "1/2"
    );
    assert_eq!(unsafe { xiao_runtime_decimal_format(&alias, &mut text) }, 0);
    assert_eq!(
        unsafe { value_to_runtime(&text) }
            .unwrap()
            .display_text()
            .unwrap(),
        "0.5"
    );
    for slot in [&mut alias, &mut fraction, &mut random, &mut lint, &mut text] {
        xiao_runtime_value_release_strong(slot);
        assert_eq!(slot.tag, XiaoValueTag::None);
    }
}

/// B6 的正则程序、文本和数组均校验归属，成功发布独立拥有值。
#[test]
fn native_tools_abi_owns_results_and_preserves_slots() {
    let _trace = start_release_trace();
    let string =
        |text| runtime_to_value(&RuntimeValue::Str(StringHandle::new(text).unwrap())).unwrap();
    let mut pattern = string("猫");
    let mut template = string("{:🧊^4s}");
    let mut text = string("猫");
    let mut program = XiaoValue::none();
    let mut alias = XiaoValue::none();
    let mut out = XiaoValue::int(42);
    assert_eq!(
        unsafe { xiao_runtime_regex_compile(&pattern, &mut program) },
        0
    );
    assert_eq!(program.tag.raw(), 23);
    assert_eq!(xiao_runtime_value_copy(&program, &mut alias), 0);
    xiao_runtime_value_release_strong(&mut program);
    assert_eq!(program.tag, XiaoValueTag::None);
    assert_eq!(
        unsafe { xiao_runtime_regex_is_full_match(&alias, &text, &mut out) },
        0
    );
    assert_eq!(out.tag, XiaoValueTag::Bool);
    assert_eq!(unsafe { out.payload.bool_value }, 1);

    let mut empty = runtime_to_value(&RuntimeValue::Array(
        crate::ArrayHandle::try_new(vec![]).unwrap(),
    ))
    .unwrap();
    for (value, probe) in [(&alias, 0), (&template, 1), (&empty, 2)] {
        let address = std::ptr::from_ref(value).expose_provenance();
        std::thread::spawn(move || {
            let input = std::ptr::with_exposed_provenance::<XiaoValue>(address);
            let mut out = XiaoValue::int(42);
            let status = unsafe {
                match probe {
                    0 => xiao_runtime_regex_find(input, input, &mut out),
                    1 => xiao_runtime_fmt_format_text(input, input, &mut out),
                    _ => xiao_runtime_compression_zlib_decompress(input, &mut out),
                }
            };
            assert_eq!(status, 6);
            assert_eq!(pending().code(), "X06-RUNTIME-010");
            assert_eq!(out.tag, XiaoValueTag::Int);
            assert_eq!(unsafe { out.payload.i64_value }, 42);
        })
        .join()
        .unwrap();
    }

    let failure = crate::allocation_testing::StringAllocationFailure::after(0);
    assert_eq!(
        unsafe { xiao_runtime_fmt_format_text(&template, &text, &mut alias) },
        6
    );
    assert_eq!(pending().code(), crate::ALLOCATION_CODE);
    assert_eq!(alias.tag, XiaoValueTag::RegexProgram);
    assert!(failure.was_triggered());
    xiao_runtime_error_clear();
    drop(failure);
    assert_eq!(
        unsafe { xiao_runtime_fmt_format_text(&template, &text, &mut out) },
        0
    );
    assert_eq!(
        unsafe { value_to_runtime(&out) }
            .unwrap()
            .display_text()
            .unwrap(),
        "🧊猫🧊🧊"
    );
    assert_eq!(
        unsafe { xiao_runtime_regex_find(&alias, &text, &mut out) },
        0
    );
    assert_eq!(out.tag, XiaoValueTag::Array);
    for value in [
        &mut pattern,
        &mut template,
        &mut text,
        &mut empty,
        &mut alias,
        &mut out,
    ] {
        xiao_runtime_value_release_strong(value);
        assert_eq!(value.tag, XiaoValueTag::None);
    }
    assert_eq!(
        take_release_events()
            .into_iter()
            .filter(|event| event.action == ReleaseAction::Destroy)
            .count(),
        7
    );
}
