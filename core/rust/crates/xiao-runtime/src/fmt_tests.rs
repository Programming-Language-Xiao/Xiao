//! 直接检查共享格式化 Runtime，包含 ABI 才能直接交付的非有限值。

use super::*;

/// 宿主运行控制持续有效。
fn ready() -> std::result::Result<(), &'static str> {
    Ok(())
}

/// 执行冻结格式，并取回实际 UTF-8 输出。
fn render(template: &str, value: Value<'_>) -> String {
    format(template, value, ready)
        .unwrap()
        .with_str(str::to_owned)
        .unwrap()
}

/// 断言稳定错误、类别与结果未发布。
fn reject(template: &str, value: Value<'_>, code: &str) {
    let Failure::Runtime(error) = format(template, value, ready).unwrap_err() else {
        panic!("出现意外的根中断");
    };
    assert_eq!(error.code(), code, "{template:?}");
    assert_eq!(
        error.kind(),
        if code == "FMT_LIMIT_EXCEEDED" {
            RuntimeErrorKind::Resource
        } else {
            RuntimeErrorKind::Other
        }
    );
}

/// 转义、缺省值、Unicode 宽度和最近偶数舍入共享同一模板语法。
#[test]
fn frozen_formats_and_binary64_rounding() {
    for (template, value, expected) in [
        ("", Value::Text("原文"), ""),
        (r"\{{{}}}", Value::Text("雪"), r"\{雪}"),
        ("{:🧊^05s}", Value::Text("a\u{301}"), "🧊a\u{301}🧊🧊"),
        ("{:<>4s}", Value::Text("雪"), "<<<雪"),
        ("{:5s}", Value::Text("雪"), "雪    "),
        ("{:1s}", Value::Text("雪🧊"), "雪🧊"),
        (
            "{:0>6b}/{:o}/{:X}/{:x}/{}",
            Value::Integer(-15),
            "0-1111/-17/-F/-f/-15",
        ),
        (
            "{:b}",
            Value::Integer(i64::MIN),
            concat!(
                "-1",
                "000000000000000000000000000000000000000000000000000000000000000"
            ),
        ),
        ("{:x}", Value::Integer(i64::MIN), "-8000000000000000"),
        ("{:b}/{:o}/{:d}/{:x}/{:X}", Value::Integer(0), "0/0/0/0/0"),
        ("{}", Value::Float(-0.0), "-0.000000"),
        ("{:.00f}", Value::Float(-0.25), "-0"),
        ("{:.0f}", Value::Float(2.5), "2"),
        ("{:.0f}", Value::Float(3.5), "4"),
        ("{:.2f}", Value::Float(2.675), "2.67"),
        ("{:.17f}", Value::Float(0.1), "0.10000000000000001"),
        (
            "{:.17f}",
            Value::Float(f64::from_bits(0x8000_0000_0000_0001)),
            "-0.00000000000000000",
        ),
    ] {
        assert_eq!(render(template, value), expected);
    }
    let maximum = render("{:.17f}", Value::Float(-f64::MAX));
    assert_eq!(maximum.len(), NUMBER_BYTES);
    assert!(maximum.starts_with("-1797693134862315708"));
    assert!(maximum.ends_with(".00000000000000000"));
}

/// 拒绝优先级从输入和字段形状收口，浮点有限性检查在最终输出预算前。
#[test]
fn validation_order_and_inclusive_limits() {
    let oversized_template = "{".repeat(MAX_TEMPLATE + 1);
    let oversized_text = "x".repeat(MAX_TEXT + 1);
    let text = "x".repeat(MAX_TEXT);
    let fields = "{}".repeat(MAX_FIELDS);
    let limit = "FMT_LIMIT_EXCEEDED";
    let invalid_template = "FMT_INVALID_TEMPLATE";
    let invalid_spec = "FMT_INVALID_SPEC";
    assert_eq!(
        render(&"a".repeat(MAX_TEMPLATE), Value::Text("")).len(),
        MAX_TEMPLATE
    );
    assert_eq!(render("{}", Value::Text(&text)), text);
    assert_eq!(render(&fields, Value::Text("x")), "x".repeat(MAX_FIELDS));
    assert_eq!(render("{:🧊>65536s}", Value::Text("")).len(), MAX_OUTPUT);
    assert_eq!(render("{}{}{}{}", Value::Text(&text)).len(), MAX_OUTPUT);
    assert_eq!(render("{:>10.0f}", Value::Float(1.0)), "         1");
    assert_eq!(
        render(
            &format!("{{:>1.{}0f}}", "0".repeat(4096)),
            Value::Float(1.0)
        ),
        "1"
    );
    for (template, value, error) in [
        (oversized_template.as_str(), Value::Text(""), limit),
        ("{", Value::Text(&oversized_text), limit),
        ("{x}", Value::Text(""), invalid_template),
        ("{0}", Value::Text(""), invalid_template),
        ("{{}", Value::Text(""), invalid_template),
        ("{:{s}", Value::Text(""), invalid_template),
        (&format!("{fields}{{"), Value::Text(""), invalid_template),
        (&format!("{fields}{{:z}}"), Value::Text(""), limit),
        ("{:}", Value::Integer(1), invalid_spec),
        ("{:65537f}", Value::Integer(1), invalid_spec),
        ("{:65537.18f}", Value::Float(f64::NAN), invalid_spec),
        ("{:65537.17f}", Value::Float(f64::INFINITY), limit),
        ("{:６s}", Value::Text(""), invalid_spec),
        ("{:.1s}", Value::Text(""), invalid_spec),
        ("{:65537s}", Value::Text(""), limit),
        ("{:🧊>65536s}!", Value::Text(""), limit),
        ("{}{}{}{}{}", Value::Text(&text), limit),
        (
            "{:🧊>65536f}{:🧊>65536f}",
            Value::Float(f64::NEG_INFINITY),
            "FMT_NONFINITE",
        ),
        ("仅字面量", Value::Float(f64::NAN), "FMT_NONFINITE"),
    ] {
        reject(template, value, error);
    }
}

/// 入口、长扫描、发布中断和分配失败均可安全重试。
#[test]
fn checkpoints_and_allocation_preserve_atomic_result() {
    let template = StringHandle::new("{:🧊>65536s}").unwrap();
    let value = StringHandle::new("").unwrap();
    let mut calls = 0;
    let formatted = format_text(&template, &value, || {
        calls += 1;
        ready()
    })
    .unwrap();
    assert_eq!(formatted.with_str(str::len).unwrap(), MAX_OUTPUT);
    assert!(calls > MAX_OUTPUT / 4096);
    for stop in [1, 5, calls / 2, calls] {
        let mut checks = 0;
        assert!(matches!(
            format_text(&template, &value, || {
                checks += 1;
                if checks == stop {
                    Err("取消")
                } else {
                    Ok(())
                }
            }),
            Err(Failure::Interrupted("取消"))
        ));
        assert_eq!(checks, stop);
    }
    let failure = crate::allocation_testing::StringAllocationFailure::after(0);
    let Err(Failure::Runtime(error)) = format_text(&template, &value, ready) else {
        panic!("没有报告格式化结果分配失败");
    };
    assert_eq!(error.code(), ALLOCATION_CODE);
    assert!(failure.was_triggered());
    drop(failure);
    assert_eq!(
        format_text(&template, &value, ready)
            .unwrap()
            .with_str(str::len)
            .unwrap(),
        MAX_OUTPUT
    );
}
