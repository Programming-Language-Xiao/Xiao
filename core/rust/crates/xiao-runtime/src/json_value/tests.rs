//! B4A 对冻结语法、错误、配额和所有权的 Rust 回归。

use std::cell::Cell;

use serde_json::Value;
use xiao_runtime_abi::native_control::Interruption;

use super::*;
use crate::{ReleaseAction, start_release_trace, take_release_events};

/// 验证 TOML 解析、写出及其与共享值的交互。
#[path = "toml_tests.rs"]
mod toml_tests;

thread_local! {
    /// 当前线程在下次注入失败前允许通过的分配检查数，空值表示停用注入。
    static ALLOCATIONS_UNTIL_FAILURE: Cell<Option<usize>> = const { Cell::new(None) };
}

/// 消耗一次已启用的分配检查计数，归零后在下一次检查中注入一次失败。
pub(super) fn check_allocation() -> RuntimeResult<()> {
    ALLOCATIONS_UNTIL_FAILURE.with(|count| match count.get() {
        Some(0) => {
            count.set(None);
            Err(allocation_error())
        }
        Some(remaining) => {
            count.set(Some(remaining - 1));
            Ok(())
        }
        None => Ok(()),
    })
}

/// 让指定操作在经过给定次数的分配检查后遭遇一次分配失败。
fn fail_allocation_after<T>(count: usize, call: impl FnOnce() -> T) -> T {
    /// 保存原有的线程局部分配计数，以便测试操作结束时恢复。
    struct Restore(Option<usize>);
    impl Drop for Restore {
        /// 恢复进入分配失败注入作用域前的线程局部状态。
        fn drop(&mut self) {
            ALLOCATIONS_UNTIL_FAILURE.set(self.0);
        }
    }
    let _restore = Restore(ALLOCATIONS_UNTIL_FAILURE.replace(Some(count)));
    call()
}

/// 提供始终通过安全点的回调。
fn ready() -> CheckpointResult<()> {
    Ok(())
}

/// 提供在安全点返回取消中断的回调。
fn cancelled() -> CheckpointResult<Interruption> {
    Err(Interruption::Cancelled)
}

/// 提供在安全点返回截止时间中断的回调。
fn deadline() -> CheckpointResult<Interruption> {
    Err(Interruption::Deadline)
}

/// 从失败结果提取 Runtime 错误，并在出现其他结果时使测试失败。
fn runtime_error<T: std::fmt::Debug, C: std::fmt::Debug>(result: Result<T, C>) -> RuntimeError {
    match result.unwrap_err() {
        Failure::Runtime(error) => error,
        Failure::Interrupted(reason) => panic!("意外运行中断 {reason:?}"),
    }
}

/// 验证操作通过 Runtime 错误通道返回指定错误码。
fn assert_code<T: std::fmt::Debug, C: std::fmt::Debug>(result: Result<T, C>, code: &str) {
    assert_eq!(runtime_error(result).code(), code);
}

/// 验证 Runtime 错误码及其字节偏移、行号和字节列号。
fn assert_position(
    result: Result<JsonValue, ()>,
    code: &str,
    offset: usize,
    line: usize,
    column: usize,
) {
    let error = runtime_error(result);
    assert_eq!(error.code(), code);
    for (key, expected) in [("byte_offset", offset), ("line", line), ("column", column)] {
        assert_eq!(
            error.params()[key],
            DiagnosticParam::Integer(expected as i128),
            "{key}"
        );
    }
}

/// 验证操作通过运行控制通道返回预期的中断码。
fn assert_interrupted<T: std::fmt::Debug>(result: Result<T, Interruption>, expected: Interruption) {
    let error = result.unwrap_err();
    let Failure::Interrupted(reason) = error else {
        panic!("意外 Runtime 错误 {error:?}");
    };
    assert_eq!(reason.code(), expected.code());
}

/// 生成含指定数量数字零的紧凑 JSON 数组文本，用于触发节点边界。
fn nulls(count: usize) -> String {
    let mut text = String::from("[");
    for index in 0..count {
        if index != 0 {
            text.push(',');
        }
        text.push('0');
    }
    text.push(']');
    text
}

/// 核对冻结表中的 22 个错误身份、七项限额、位置字段和安全点间隔。
#[test]
fn frozen_error_and_limit_matrix() {
    let table: Value = serde_json::from_str(include_str!(
        "../../../../../../docs/DevDocs/assets/20o-b4/entry-20261201-b4-0/freeze.json"
    ))
    .unwrap();

    let scalar = JsonValue::new_null(ready).unwrap();
    let array = JsonValue::new_array(ready).unwrap();
    let object = JsonValue::new_table(ready).unwrap();
    let observed = [
        runtime_error(scalar.as_bool(ready)),
        runtime_error(array.array_get(-1, ready)),
        runtime_error(object.table_get("", ready)),
        runtime_error(parse("?", ready)),
        runtime_error(parse(r#"{"a":0,"a":0}"#, ready)),
        runtime_error(parse_bytes(&[0x80], ready)),
        runtime_error(fail_allocation_after(0, || JsonValue::new_null(ready))),
        Limit::Input.error(),
        Limit::Depth.error(),
        Limit::Nodes.error(),
        Limit::String.error(),
        Limit::Number.error(),
        Limit::Payload.error(),
        Limit::Output.error(),
    ];
    let later = [
        xiao_types::FUNCTION_CALL_CODE,
        crate::CROSS_THREAD_CODE,
        "TOML_SYNTAX",
        "TOML_UNSUPPORTED_DATETIME",
        "TOML_UNSUPPORTED_NUMBER",
        "TOML_UNREPRESENTABLE_VALUE",
    ];
    let controls = [
        Interruption::Cancelled.code(),
        Interruption::Deadline.code(),
    ];
    let frozen = table["errors"].as_array().unwrap();
    assert_eq!(frozen.len(), 22);
    let mut covered = std::collections::BTreeSet::new();
    for error in &observed {
        assert!(covered.insert(error.code()));
        let row = frozen
            .iter()
            .find(|row| row["code"] == error.code())
            .unwrap();
        let class = match error.kind() {
            RuntimeErrorKind::Type => "TypeError",
            RuntimeErrorKind::Resource => "ResourceError",
            other => panic!("错误类别意外变化 {other:?}"),
        };
        assert_eq!(row["class"], class);
        assert_eq!(row["catchable"], true);
        assert_eq!(row["uncaught_exit"], 3);
    }
    for control in controls {
        assert!(covered.insert(control));
        let row = frozen.iter().find(|row| row["code"] == control).unwrap();
        assert_eq!(row["class"], "根控制");
        assert_eq!(row["catchable"], false);
        assert_eq!(
            row["uncaught_exit"],
            xiao_runtime_abi::native_control::INTERRUPTED_EXIT
        );
    }
    for code in later {
        assert!(covered.insert(code));
    }
    let frozen_codes = frozen
        .iter()
        .map(|row| row["code"].as_str().unwrap())
        .collect();
    assert_eq!(covered, frozen_codes);
    assert_eq!(table["shared_model"]["hashing"], "unsupported");
    assert_eq!(table["shared_model"]["implicit_display"], "unsupported");
    assert_eq!(
        table["shared_model"]["language_operator_equality"],
        "unsupported"
    );
    assert_eq!(
        table["error_position"]["fields"],
        serde_json::json!(["byte_offset", "line", "column"])
    );
    assert_eq!(table["run_control"]["checkpoint_bytes"], CHECKPOINT_BYTES);
    assert_eq!(table["run_control"]["checkpoint_nodes"], CHECKPOINT_NODES);

    let limits = [
        (Limit::Input, MAX_INPUT_BYTES),
        (Limit::Depth, MAX_DEPTH),
        (Limit::Nodes, MAX_NODES),
        (Limit::String, MAX_STRING_BYTES),
        (Limit::Number, MAX_NUMBER_BYTES),
        (Limit::Payload, MAX_PAYLOAD_BYTES),
        (Limit::Output, MAX_OUTPUT_BYTES),
    ];
    let frozen_limits = table["limits"].as_array().unwrap();
    assert_eq!(frozen_limits.len(), limits.len());
    for (row, (limit, max)) in frozen_limits.iter().zip(limits) {
        assert_eq!(row["error"], limit.error().code());
        assert_eq!(row["max"], max);
        assert_eq!(row["inclusive"], true);
    }
    println!("冻结矩阵 22 个身份（14 个 Runtime，2 个运行控制，6 个后续接线），7 项限额");
}

/// 验证严格 JSON 语法、Unicode 解码、重复键与无效 UTF-8 的错误位置及往返写出。
#[test]
fn json_syntax_unicode_and_positions() {
    let vectors = [
        ("", 0),
        ("+1", 0),
        ("NaN", 0),
        ("Infinity", 0),
        ("-Infinity", 1),
        ("01", 1),
        ("1.", 2),
        ("1e+", 3),
        ("1e,2", 2),
        ("0x10", 1),
        ("1\u{a0}", 1),
        ("/*x*/null", 0),
        ("true//x", 4),
        ("true false", 5),
        ("nul", 3),
        ("falsee", 5),
        ("['a']", 1),
        ("[1,]", 3),
        (r#"{"x":0,}"#, 7),
        (r#"{"x" ?}"#, 5),
        ("\u{feff}null", 0),
        (" \u{feff}null", 1),
        ("\u{000b}null", 0),
        ("\"a\u{0000}\"", 2),
        (r#""\q""#, 1),
        (r#""\uX000""#, 1),
        (r#""\ud800""#, 1),
        (r#""\udc00""#, 1),
        (r#""\ud800\u0000""#, 1),
        (r#""\ud800\uZ000""#, 7),
        (r#""\ud800\n""#, 1),
        ("\"\\", 2),
        (r#""\u12"#, 5),
        (r#""\ud800\u12"#, 11),
        (r#"["雪😀",?]"#, 11),
        (r#"["雪😀","#, 11),
    ];
    for (text, offset) in vectors {
        assert_position(parse(text, ready), "JSON_SYNTAX", offset, 1, offset + 1);
    }
    assert_position(
        parse(r#"{"a":1,"\u0061":2}"#, ready),
        "JSON_DUPLICATE_KEY",
        7,
        1,
        8,
    );
    let duplicate = "{\r\n\"雪\":1,\r\n\"\\u96Ea\" ?";
    let offset = duplicate.find("\"\\u96Ea").unwrap();
    assert_position(parse(duplicate, ready), "JSON_DUPLICATE_KEY", offset, 3, 1);
    let invalid_bytes = [b'[', b'\r', b'\n', b'"', 0xf0, 0x9f, b'"'];
    assert_position(
        parse_bytes(&invalid_bytes, ready),
        "DATA_INVALID_UTF8",
        4,
        2,
        2,
    );
    let split_scalar = format!("\"{}😀\"", "x".repeat(CHECKPOINT_BYTES - 2));
    let value = parse_bytes(split_scalar.as_bytes(), ready).unwrap();
    assert_eq!(stringify(&value, ready).unwrap(), split_scalar);

    let input = r#"{"雪":"雪","a":["\u0000\u000b\u001f", "\"\\\/\b\f\n\r\t", "\ud83d\uDE00", "\udbff\udfff", "\ud800\udc00", "\u007f", "\uFEFF"], "é":null, "e\u0301":true, "":{"a":false}}"#;
    let expected = "{\"\":{\"a\":false},\"a\":[\"\\u0000\\u000b\\u001f\",\"\\\"\\\\/\\b\\f\\n\\r\\t\",\"😀\",\"\u{10ffff}\",\"\u{10000}\",\"\u{7f}\",\"\u{feff}\"],\"e\u{301}\":true,\"é\":null,\"雪\":\"雪\"}";
    let decoded = parse(input, ready).unwrap();
    assert_eq!(stringify(&decoded, ready).unwrap(), expected);
    assert!(
        decoded
            .equal(&parse(expected, ready).unwrap(), ready)
            .unwrap()
    );
    println!(
        "{} 个 JSON 语法位置，重键、字节边界、CRLF 和 Unicode 转义通过",
        vectors.len()
    );
}

/// 验证数字原文的保存和判等、独立数字入口的语法限制及按键确定性写出。
#[test]
fn json_exact_numbers_and_deterministic_output() {
    let long = "9".repeat(MAX_NUMBER_BYTES);
    let tokens = [
        "0",
        "-0",
        "1",
        "1.0",
        "1e0",
        "1E+016",
        "1e309",
        "1e-9999",
        "9007199254740993",
        "0.1234567890123456789012345678",
        &long,
    ];
    for (index, token) in tokens.iter().enumerate() {
        let number = new_number(token, ready).unwrap();
        assert_eq!(number.kind(ready).unwrap(), "number");
        assert_eq!(number.number_text(ready).unwrap(), *token);
        assert_eq!(stringify(&number, ready).unwrap(), *token);
        assert!(number.equal(&parse(token, ready).unwrap(), ready).unwrap());
        for previous in &tokens[..index] {
            assert!(
                !number
                    .equal(&new_number(previous, ready).unwrap(), ready)
                    .unwrap()
            );
        }
    }
    for (text, offset) in [
        (" 1", 0),
        ("1 ", 1),
        ("1\n", 1),
        ("-01", 2),
        ("0e-", 3),
        ("true", 0),
    ] {
        assert_position(
            new_number(text, ready),
            "JSON_SYNTAX",
            offset,
            1,
            offset + 1,
        );
    }
    let left = parse(r#"{"😀":1,"":1.0,"":-0,"a":1E+016}"#, ready).unwrap();
    let right = parse(r#"{"a":1E+016,"":-0,"":1.0,"😀":1}"#, ready).unwrap();
    assert!(left.equal(&right, ready).unwrap());
    assert_eq!(
        stringify(&left, ready).unwrap(),
        r#"{"":-0,"a":1E+016,"":1.0,"😀":1}"#
    );
    assert_eq!(
        stringify(&left, ready).unwrap(),
        stringify(&right, ready).unwrap()
    );
    assert!(
        !parse("[0,1]", ready)
            .unwrap()
            .equal(&parse("[1,0]", ready).unwrap(), ready)
            .unwrap()
    );
    assert!(
        !parse("0", ready)
            .unwrap()
            .equal(&parse(r#""0""#, ready).unwrap(), ready)
            .unwrap()
    );
    assert!(
        !parse(r#"{"a":null}"#, ready)
            .unwrap()
            .equal(&parse(r#"{"b":null}"#, ready).unwrap(), ready)
            .unwrap()
    );
    println!("{} 种逐字保留的数字和按键确定性输出通过", tokens.len());
}

/// 验证数组和表更新后的新旧值、访问错误及子值随最后一个拥有引用释放。
#[test]
fn immutable_updates_and_alias_lifetimes() {
    let _trace = start_release_trace();
    let null = JsonValue::new_null(ready).unwrap();
    let boolean = JsonValue::new_bool(true, ready).unwrap();
    let text = JsonValue::new_string("雪\0", ready).unwrap();
    let array = JsonValue::new_array(ready).unwrap();
    let table = JsonValue::new_table(ready).unwrap();
    for (value, kind) in [
        (&null, "null"),
        (&boolean, "bool"),
        (&text, "string"),
        (&array, "array"),
        (&table, "table"),
    ] {
        assert_eq!(value.kind(ready).unwrap(), kind);
    }
    assert_eq!(stringify(&array, ready).unwrap(), "[]");
    assert_eq!(stringify(&table, ready).unwrap(), "{}");
    assert!(boolean.as_bool(ready).unwrap());
    let initial = array.array_push(&text, ready).unwrap();
    let child = initial.array_get(0, ready).unwrap();
    assert!(text.0.same_object(&child.0));
    let appended = initial.array_push(&null, ready).unwrap();
    let replaced = appended.array_set(0, &boolean, ready).unwrap();
    let removed = replaced.array_remove(0, ready).unwrap();
    assert_eq!(initial.array_len(ready).unwrap(), 1);
    assert_eq!(appended.array_len(ready).unwrap(), 2);
    assert!(
        removed
            .array_get(0, ready)
            .unwrap()
            .equal(&null, ready)
            .unwrap()
    );
    assert_eq!(stringify(&replaced, ready).unwrap(), "[true,null]");
    assert_eq!(stringify(&appended, ready).unwrap(), r#"["雪\u0000",null]"#);
    drop(initial);
    drop(appended);
    assert_eq!(child.as_string(ready).unwrap(), "雪\0");

    let first = table
        .table_set("雪", &child, ready)
        .unwrap()
        .table_set("", &null, ready)
        .unwrap();
    let changed = first.table_set("雪", &boolean, ready).unwrap();
    assert!(first.table_has("", ready).unwrap());
    assert!(!first.table_has("missing", ready).unwrap());
    assert!(
        first
            .table_get("雪", ready)
            .unwrap()
            .0
            .same_object(&child.0)
    );
    assert_eq!(changed.table_key_at(0, ready).unwrap(), "");
    assert_eq!(changed.table_key_at(1, ready).unwrap(), "雪");
    assert_eq!(first.table_len(ready).unwrap(), 2);
    let rest = changed.table_remove("", ready).unwrap();
    assert_eq!(stringify(&rest, ready).unwrap(), r#"{"雪":true}"#);
    assert!(changed.table_has("", ready).unwrap());
    for index in [-1, 1, i64::MAX] {
        assert_code(removed.array_get(index, ready), "X06-RUNTIME-014");
        assert_code(removed.array_set(index, &null, ready), "X06-RUNTIME-014");
        assert_code(removed.array_remove(index, ready), "X06-RUNTIME-014");
        assert_code(rest.table_key_at(index, ready), "X06-RUNTIME-014");
    }
    assert_code(rest.table_get("absent", ready), "X06-RUNTIME-015");
    assert_code(rest.table_remove("absent", ready), "X06-RUNTIME-015");
    assert_code(text.number_text(ready), "X06-RUNTIME-002");
    assert_code(null.as_string(ready), "X06-RUNTIME-002");
    let owned = child.as_string(ready).unwrap();
    drop((
        first, changed, rest, table, array, replaced, removed, boolean, null, text,
    ));
    assert_eq!(child.0.strong_count(), 1);
    let weak = child.0.downgrade();
    drop(child);
    assert!(weak.upgrade().is_err());
    assert_eq!(owned, "雪\0");
    assert!(
        take_release_events()
            .iter()
            .any(|event| event.action == ReleaseAction::Destroy)
    );
}

/// 验证输入字节、容器深度、节点数、解码后字符串和键以及数字 token 的限额边界。
#[test]
fn input_depth_node_and_token_limits() {
    let input = format!("{}null", " ".repeat(MAX_INPUT_BYTES - 4));
    assert_eq!(parse(&input, ready).unwrap().kind(ready).unwrap(), "null");
    assert_eq!(
        parse_bytes(input.as_bytes(), ready)
            .unwrap()
            .kind(ready)
            .unwrap(),
        "null"
    );
    assert_position(
        parse(&(input + " "), ready),
        "DATA_INPUT_LIMIT_EXCEEDED",
        MAX_INPUT_BYTES,
        1,
        MAX_INPUT_BYTES + 1,
    );
    let number_input = "1".repeat(MAX_INPUT_BYTES + 1);
    assert_position(
        new_number(&number_input, ready),
        "DATA_INPUT_LIMIT_EXCEEDED",
        MAX_INPUT_BYTES,
        1,
        MAX_INPUT_BYTES + 1,
    );

    let depth = |count: usize| format!("{}true{}", "[".repeat(count), "]".repeat(count));
    let deepest = parse(&depth(MAX_DEPTH), ready).unwrap();
    assert_eq!(deepest.footprint().unwrap().depth, MAX_DEPTH);
    assert_eq!(stringify(&deepest, ready).unwrap(), depth(MAX_DEPTH));
    assert_position(
        parse(&depth(MAX_DEPTH + 1), ready),
        "DATA_DEPTH_LIMIT_EXCEEDED",
        64,
        1,
        65,
    );
    let full = parse(&nulls(MAX_NODES - 1), ready).unwrap();
    assert_eq!(full.array_len(ready).unwrap() as usize, MAX_NODES - 1);
    let node_offset = (MAX_NODES - 1) * 2 + 1;
    assert_position(
        parse(&nulls(MAX_NODES), ready),
        "DATA_NODE_LIMIT_EXCEEDED",
        node_offset,
        1,
        node_offset + 1,
    );

    let max = "a".repeat(MAX_STRING_BYTES);
    let quoted = format!("\"{max}\"");
    assert_eq!(
        parse(&quoted, ready).unwrap().as_string(ready).unwrap(),
        max
    );
    assert_eq!(
        JsonValue::new_string(&max, ready)
            .unwrap()
            .as_string(ready)
            .unwrap(),
        max
    );
    let over = format!("\"{max}a\"");
    assert_position(
        parse(&over, ready),
        "DATA_STRING_LIMIT_EXCEEDED",
        MAX_STRING_BYTES + 1,
        1,
        MAX_STRING_BYTES + 2,
    );
    let escaped_over = format!(r#""{}\uD83D\uDE00""#, &max[..MAX_STRING_BYTES - 3]);
    assert_position(
        parse(&escaped_over, ready),
        "DATA_STRING_LIMIT_EXCEEDED",
        MAX_STRING_BYTES - 2,
        1,
        MAX_STRING_BYTES - 1,
    );
    let plain_over = format!("{}雪", &max[..MAX_STRING_BYTES - 2]);
    assert_code(
        JsonValue::new_string(&plain_over, ready),
        "DATA_STRING_LIMIT_EXCEEDED",
    );
    let key_table = parse(&format!("{{{quoted}:0}}"), ready).unwrap();
    assert!(key_table.table_has(&max, ready).unwrap());
    assert_eq!(key_table.table_key_at(0, ready).unwrap(), max);
    assert_position(
        parse(&format!("{{{over}:0}}"), ready),
        "DATA_STRING_LIMIT_EXCEEDED",
        MAX_STRING_BYTES + 2,
        1,
        MAX_STRING_BYTES + 3,
    );
    for error in [
        runtime_error(key_table.table_has(&plain_over, ready)),
        runtime_error(key_table.table_get(&plain_over, ready)),
        runtime_error(key_table.table_set(&plain_over, &deepest, ready)),
        runtime_error(key_table.table_remove(&plain_over, ready)),
    ] {
        assert_eq!(error.code(), "DATA_STRING_LIMIT_EXCEEDED");
    }

    let number = "1".repeat(MAX_NUMBER_BYTES);
    assert_eq!(
        parse(&number, ready).unwrap().number_text(ready).unwrap(),
        number
    );
    assert_eq!(
        new_number(&number, ready)
            .unwrap()
            .number_text(ready)
            .unwrap(),
        number
    );
    let over = number + "1";
    assert_position(
        parse(&format!("[{over}]"), ready),
        "DATA_NUMBER_LIMIT_EXCEEDED",
        1,
        1,
        2,
    );
    assert_position(
        new_number(&over, ready),
        "DATA_NUMBER_LIMIT_EXCEEDED",
        0,
        1,
        1,
    );
}

/// 验证共享子值按展开计入更新限额，以及写出在字节边界处的接纳、拒绝和重试。
#[test]
fn expanded_update_and_output_limits() {
    let item = JsonValue::new_string(&"\0".repeat(MAX_STRING_BYTES), ready).unwrap();
    let initial = JsonValue::new_array(ready).unwrap();
    let twice = initial
        .array_push(&item, ready)
        .unwrap()
        .array_push(&item, ready)
        .unwrap();
    let payload_full = twice
        .array_push(&item, ready)
        .unwrap()
        .array_push(&item, ready)
        .unwrap();
    assert_eq!(payload_full.footprint().unwrap().payload, MAX_PAYLOAD_BYTES);
    assert_eq!(payload_full.footprint().unwrap().nodes, 5);
    let one = JsonValue::new_string("x", ready).unwrap();
    assert_code(
        payload_full.array_push(&one, ready),
        "DATA_PAYLOAD_LIMIT_EXCEEDED",
    );
    assert!(
        payload_full
            .array_set(0, &item, ready)
            .unwrap()
            .equal(&payload_full, ready)
            .unwrap()
    );
    let table = JsonValue::new_table(ready).unwrap();
    assert_code(
        table.table_set("x", &payload_full, ready),
        "DATA_PAYLOAD_LIMIT_EXCEEDED",
    );
    let table = table.table_set("", &payload_full, ready).unwrap();
    assert!(
        table
            .table_set("", &payload_full, ready)
            .unwrap()
            .equal(&table, ready)
            .unwrap()
    );
    assert_code(
        table.table_set("x", &one, ready),
        "DATA_PAYLOAD_LIMIT_EXCEEDED",
    );
    assert_eq!(
        table
            .table_remove("", ready)
            .unwrap()
            .footprint()
            .unwrap()
            .payload,
        0
    );

    let full = parse(&nulls(MAX_NODES - 1), ready).unwrap();
    assert_code(full.array_push(&one, ready), "DATA_NODE_LIMIT_EXCEEDED");
    assert_eq!(
        full.array_set(0, &one, ready)
            .unwrap()
            .footprint()
            .unwrap()
            .nodes,
        MAX_NODES
    );
    let deep = parse(
        &format!("{}{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH)),
        ready,
    )
    .unwrap();
    assert_code(full.array_set(0, &deep, ready), "DATA_DEPTH_LIMIT_EXCEEDED");
    let almost_deep = deep.array_get(0, ready).unwrap();
    let deep_array = initial.array_push(&almost_deep, ready).unwrap();
    assert_eq!(deep_array.footprint().unwrap().depth, MAX_DEPTH);
    assert_eq!(
        deep_array
            .array_remove(0, ready)
            .unwrap()
            .footprint()
            .unwrap()
            .depth,
        1
    );

    let escaped = "\0".repeat((MAX_OUTPUT_BYTES - 10) / 6 - 2 * MAX_STRING_BYTES);
    let tail = JsonValue::new_string(&escaped, ready).unwrap();
    let boundary = twice.array_push(&tail, ready).unwrap();
    let output = stringify(&boundary, ready).unwrap();
    assert_eq!(output.len(), MAX_OUTPUT_BYTES);
    assert_code(parse(&output, ready), "DATA_INPUT_LIMIT_EXCEEDED");
    let tail_over = JsonValue::new_string(&(escaped + "x"), ready).unwrap();
    let oversized = boundary.array_set(2, &tail_over, ready).unwrap();
    assert_code(stringify(&oversized, ready), "DATA_OUTPUT_LIMIT_EXCEEDED");
    assert_eq!(stringify(&boundary, ready).unwrap(), output);
    println!(
        "展开载荷 {}、节点 {}、输出 {} 边界与原根重试通过",
        MAX_PAYLOAD_BYTES, MAX_NODES, MAX_OUTPUT_BYTES
    );
}

/// 验证解析和访问时语法、类型、限额和运行中断相遇时的错误优先级。
#[test]
fn error_precedence() {
    let mut oversized_invalid = vec![b'\n'; MAX_INPUT_BYTES + 1];
    oversized_invalid[0] = 0xff;
    assert_code(
        parse_bytes(&oversized_invalid, cancelled),
        "DATA_INPUT_LIMIT_EXCEEDED",
    );
    assert_interrupted(parse_bytes(&[0xff], cancelled), Interruption::Cancelled);
    assert_position(
        parse_bytes(b"\xef\xbb\xbf\xff", ready),
        "DATA_INVALID_UTF8",
        3,
        1,
        4,
    );
    assert_interrupted(parse("\u{feff}null", deadline), Interruption::Deadline);

    let scalar = JsonValue::new_null(ready).unwrap();
    let too_long = "x".repeat(MAX_STRING_BYTES + 1);
    assert_code(scalar.array_get(-1, cancelled), "X06-RUNTIME-002");
    assert_code(
        scalar.table_set(&too_long, &scalar, cancelled),
        "X06-RUNTIME-002",
    );
    let table = JsonValue::new_table(ready).unwrap();
    assert_code(
        table.table_get(&too_long, cancelled),
        "DATA_STRING_LIMIT_EXCEEDED",
    );
    assert_interrupted(
        table.table_get("missing", cancelled),
        Interruption::Cancelled,
    );
    let empty = JsonValue::new_array(ready).unwrap();
    assert_code(empty.array_set(0, &scalar, cancelled), "X06-RUNTIME-014");

    let mut full = nulls(MAX_NODES - 1);
    full.pop();
    let offset = full.len() + 1;
    assert_position(
        parse(&format!("{full},"), ready),
        "JSON_SYNTAX",
        offset,
        1,
        offset + 1,
    );
    full.push_str(",?]");
    assert_position(
        parse(&full, ready),
        "DATA_NODE_LIMIT_EXCEEDED",
        offset,
        1,
        offset + 1,
    );
    let mut full_and_deep = format!(
        "[{}{}",
        "0,".repeat(MAX_NODES - MAX_DEPTH),
        "[".repeat(MAX_DEPTH)
    );
    let last_bracket = full_and_deep.len() - 1;
    full_and_deep.push('?');
    assert_position(
        parse(&full_and_deep, ready),
        "DATA_DEPTH_LIMIT_EXCEEDED",
        last_bracket,
        1,
        last_bracket + 1,
    );

    let invalid_number = format!("{}e+", "1".repeat(MAX_NUMBER_BYTES + 1));
    assert_position(
        new_number(&invalid_number, ready),
        "JSON_SYNTAX",
        invalid_number.len(),
        1,
        invalid_number.len() + 1,
    );
    let invalid_string = format!(r#""{too_long}\q""#);
    assert_position(
        parse(&invalid_string, ready),
        "JSON_SYNTAX",
        too_long.len() + 1,
        1,
        too_long.len() + 2,
    );
    assert_position(
        parse(r#"{"x":null,"\u0078"?}"#, ready),
        "JSON_DUPLICATE_KEY",
        10,
        1,
        11,
    );

    let seeded = |text| parser::parse_with_payload(text, MAX_PAYLOAD_BYTES - 1);
    assert_eq!(
        stringify(&seeded(r#"["a"]"#).unwrap(), ready).unwrap(),
        r#"["a"]"#
    );
    assert_position(
        seeded(r#"{"x":null,"x"?}"#),
        "JSON_DUPLICATE_KEY",
        10,
        1,
        11,
    );
    assert_position(
        seeded(r#"{"x":null,"y"?}"#),
        "DATA_PAYLOAD_LIMIT_EXCEEDED",
        10,
        1,
        11,
    );
    assert_position(seeded(r#"["ab"]"#), "DATA_PAYLOAD_LIMIT_EXCEEDED", 1, 1, 2);
}

/// 验证字节、节点和最终安全点可中断操作，且失败会释放暂存值并允许重试。
#[test]
fn control_checkpoints_and_atomicity() {
    /// 构造在指定调用次数返回截止时间中断的安全点回调。
    fn fail_at(
        calls: &Cell<usize>,
        target: usize,
    ) -> impl FnMut() -> CheckpointResult<Interruption> + '_ {
        move || {
            calls.set(calls.get() + 1);
            if calls.get() == target {
                deadline()
            } else {
                Ok(())
            }
        }
    }

    let calls = Cell::new(0);
    let just_bytes = " ".repeat(CHECKPOINT_BYTES) + "?";
    assert_interrupted(
        parse(&just_bytes, fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    assert_eq!(calls.get(), 2);
    calls.set(0);
    let mut bytes = vec![b' '; CHECKPOINT_BYTES];
    bytes.push(0xff);
    assert_interrupted(
        parse_bytes(&bytes, fail_at(&calls, 2)),
        Interruption::Deadline,
    );

    let just_nodes = format!("[{}?", "0,".repeat(CHECKPOINT_NODES - 1));
    calls.set(0);
    let _trace = start_release_trace();
    assert_interrupted(
        parse(&just_nodes, fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    assert_eq!(
        take_release_events()
            .iter()
            .filter(|event| event.action == ReleaseAction::Destroy)
            .count(),
        CHECKPOINT_NODES - 2
    );

    calls.set(0);
    assert_interrupted(
        parse("[null,true]", fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    assert_eq!(
        take_release_events()
            .iter()
            .filter(|event| event.action == ReleaseAction::Destroy)
            .count(),
        3
    );

    let original = parse("[0]", ready).unwrap();
    let shared = original.array_get(0, ready).unwrap();
    calls.set(0);
    assert_interrupted(
        original.array_push(&shared, fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    assert_eq!(shared.0.strong_count(), 2);
    assert_eq!(stringify(&original, ready).unwrap(), "[0]");

    calls.set(0);
    let large = JsonValue::new_string(&"x".repeat(CHECKPOINT_BYTES), ready).unwrap();
    assert_interrupted(
        stringify(&large, fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    calls.set(0);
    assert_interrupted(
        stringify(&original, fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    assert_eq!(stringify(&original, ready).unwrap(), "[0]");
    let replacement = original.array_push(&shared, ready).unwrap();
    assert_eq!(stringify(&replacement, ready).unwrap(), "[0,0]");

    // 1024 个单字节标量触发节点检查时，输出还不到 4096 字节。
    let many = nulls(CHECKPOINT_NODES);
    let array = parse(&many, ready).unwrap();
    assert!(many.len() < CHECKPOINT_BYTES);
    calls.set(0);
    assert_interrupted(
        stringify(&array, fail_at(&calls, 2)),
        Interruption::Deadline,
    );
    calls.set(0);
    let first = array.array_get(0, ready).unwrap();
    assert_interrupted(
        array.array_push(&first, fail_at(&calls, 3)),
        Interruption::Deadline,
    );
    assert_eq!(first.0.strong_count(), 2);
    assert_eq!(stringify(&array, ready).unwrap(), many);

    let existing_control = |cancellation: bool, expired: bool| {
        if cancellation {
            cancelled()
        } else if expired {
            deadline()
        } else {
            Ok(())
        }
    };
    assert_interrupted(
        parse("null", || existing_control(true, true)),
        Interruption::Cancelled,
    );
    assert_interrupted(
        parse("null", || existing_control(false, true)),
        Interruption::Deadline,
    );
}

/// 逐个注入解析、更新和写出的分配失败，验证诊断、暂存值释放及原值可重试。
#[test]
fn allocation_failure_and_atomicity() {
    assert_position(
        fail_allocation_after(0, || new_number("12", ready)),
        "X06-RUNTIME-011",
        0,
        1,
        1,
    );
    assert_position(
        fail_allocation_after(0, || parse("[\r\n  true]", ready)),
        "X06-RUNTIME-011",
        5,
        2,
        3,
    );
    let input = r#"{"b":[1,"雪","\uD83D\uDE00"],"a":true}"#;
    let parse_failures = (0..64)
        .take_while(|&count| {
            let _trace = start_release_trace();
            let result = fail_allocation_after(count, || parse(input, ready));
            if result.is_ok() {
                let _ = take_release_events();
                return false;
            }
            assert_code(result, "X06-RUNTIME-011");
            let events = take_release_events();
            for event in &events {
                assert!(events.iter().any(|other| other.object_id == event.object_id
                    && other.action == ReleaseAction::Destroy));
            }
            true
        })
        .count();
    assert!((10..64).contains(&parse_failures));

    let root = parse(input, ready).unwrap();
    let retained = root.table_get("b", ready).unwrap();
    let golden = stringify(&root, ready).unwrap();
    let update_failures = (0..16)
        .take_while(|&count| {
            let result = fail_allocation_after(count, || root.table_set("c", &retained, ready));
            if result.is_ok() {
                return false;
            }
            assert_code(result, "X06-RUNTIME-011");
            assert_eq!(retained.0.strong_count(), 2);
            assert_eq!(stringify(&root, ready).unwrap(), golden);
            true
        })
        .count();
    assert!((4..16).contains(&update_failures));

    let large = JsonValue::new_string(&"\0".repeat(2 * CHECKPOINT_BYTES), ready).unwrap();
    let large_golden = stringify(&large, ready).unwrap();
    let write_failures = (0..32)
        .take_while(|&count| {
            let result = fail_allocation_after(count, || stringify(&large, ready));
            if result.is_ok() {
                return false;
            }
            assert_code(result, "X06-RUNTIME-011");
            assert_eq!(stringify(&large, ready).unwrap(), large_golden);
            true
        })
        .count();
    assert!((4..32).contains(&write_failures));
    assert!(root.equal(&parse(input, ready).unwrap(), ready).unwrap());
    println!(
        "分配失败并重试通过，解析 {parse_failures} 处、更新 {update_failures} 处、写出 {write_failures} 处"
    );
}
