//! B4B TOML 解析、TOML 写出和 JSON 共用值模型的冻结向量。

use std::cell::Cell;

use super::*;

/// 对比 TOML 解析中的值形状、精确数字映射与 JSON 确定性写出。
#[test]
fn toml_value_shapes_and_json_mapping() {
    let text = concat!(
        "name = \"雪\"\n",
        "enabled = true\n",
        "values = [0x10, +1_234.00, { nested = { count = 2 } },]\n",
        "[owner]\n",
        "name = \"A\"\n",
        "[[servers]]\n",
        "ip = \"x\"\n",
    );
    let value = parse_toml(text, ready).unwrap();
    let json = parse(
        r#"{"enabled":true,"name":"雪","owner":{"name":"A"},"servers":[{"ip":"x"}],"values":[16,1234.00,{"nested":{"count":2}}]}"#,
        ready,
    )
    .unwrap();
    assert!(value.equal(&json, ready).unwrap());
    assert_eq!(value.kind(ready).unwrap(), "table");
    assert_eq!(value.table_len(ready).unwrap(), 5);
    assert_eq!(
        value
            .table_get("name", ready)
            .unwrap()
            .as_string(ready)
            .unwrap(),
        "雪"
    );
    assert_eq!(
        value
            .table_get("values", ready)
            .unwrap()
            .array_len(ready)
            .unwrap(),
        3
    );

    let serialized = stringify(&value, ready).unwrap();
    assert_eq!(
        serialized,
        r#"{"enabled":true,"name":"雪","owner":{"name":"A"},"servers":[{"ip":"x"}],"values":[16,1234.00,{"nested":{"count":2}}]}"#
    );
    assert!(
        parse(&serialized, ready)
            .unwrap()
            .equal(&json, ready)
            .unwrap()
    );

    let toml = stringify_toml(&value, ready).unwrap();
    assert_eq!(
        toml,
        concat!(
            "\"enabled\" = true\n",
            "\"name\" = \"雪\"\n",
            "\"owner\" = {\"name\" = \"A\"}\n",
            "\"servers\" = [{\"ip\" = \"x\"}]\n",
            "\"values\" = [16, 1234.00, {\"nested\" = {\"count\" = 2}}]\n",
        )
    );
    assert!(
        parse_toml(&toml, ready)
            .unwrap()
            .equal(&json, ready)
            .unwrap()
    );
    println!("TOML 表、隐式/显式表、数组表、内联表、字符串和数值与 JSON 共用值");
}

/// 核对 TOML 的整数范围、进制、精确浮点文本、次正规值及非有限写法。
#[test]
fn toml_number_tokens_and_ranges() {
    let tokens = [
        ("0x7f_ff", "32767"),
        ("0o7_55", "493"),
        ("0b10_10", "10"),
        ("9223372036854775807", "9223372036854775807"),
        ("-9223372036854775808", "-9223372036854775808"),
        ("0x7fff_ffff_ffff_ffff", "9223372036854775807"),
        ("-0", "0"),
        ("+0", "0"),
        ("+1_234.000_10E+02", "1234.00010E+02"),
        ("-0.0", "-0.0"),
        ("5e-324", "5e-324"),
        (
            "0.123456789012345678901234567890123456",
            "0.123456789012345678901234567890123456",
        ),
    ];
    for (token, expected) in tokens {
        let source = format!("x = {token}");
        let parsed = parse_toml(&source, ready).unwrap();
        let value = parsed.table_get("x", ready).unwrap();
        assert_eq!(value.number_text(ready).unwrap(), expected, "{token}");
        let reparsed = parse_toml(&stringify_toml(&parsed, ready).unwrap(), ready).unwrap();
        assert!(parsed.equal(&reparsed, ready).unwrap(), "{token}");
    }

    for (token, code) in [
        ("inf", "TOML_UNSUPPORTED_NUMBER"),
        ("+inf", "TOML_UNSUPPORTED_NUMBER"),
        ("-nan", "TOML_UNSUPPORTED_NUMBER"),
        ("1e-9999", "TOML_UNSUPPORTED_NUMBER"),
        ("-1e-9999", "TOML_UNSUPPORTED_NUMBER"),
        ("-1e309", "TOML_SYNTAX"),
        ("9223372036854775808", "TOML_SYNTAX"),
        ("0x8000000000000000", "TOML_SYNTAX"),
    ] {
        let source = format!("x = {token}");
        assert_code(parse_toml(&source, ready), code);
    }

    let long_source = format!("x=1.{}", "2".repeat(MAX_NUMBER_BYTES - 1));
    assert_position(
        parse_toml(&long_source, ready),
        "DATA_NUMBER_LIMIT_EXCEEDED",
        2,
        1,
        3,
    );
    println!("TOML i64 范围、进制规范化、浮点文本、次正规和负溢出错误分类通过");
}

/// 拒绝四种无损共享值不支持的日期时间，并保留引号内的相同文本。
#[test]
fn toml_datetime_errors_and_positions() {
    for source in [
        "x = 2026-12-01",
        "x = 01:02:03.123456789012",
        "x = 2026-12-01T01:02:03",
        "x = 2026-12-01T01:02:03+08:00",
    ] {
        let offset = source.find('=').unwrap() + 2;
        assert_position(
            parse_toml(source, ready),
            "TOML_UNSUPPORTED_DATETIME",
            offset,
            1,
            offset + 1,
        );
    }
    for source in [
        "x = 2026-02-30",
        "x = 2026-12-01T01:02:99Z",
        "x = 2026-12-01T01:02:03+24:00",
    ] {
        assert_code(parse_toml(source, ready), "TOML_SYNTAX");
    }
    let quoted = parse_toml("x = \"2026-12-01\"", ready).unwrap();
    assert_eq!(
        quoted
            .table_get("x", ready)
            .unwrap()
            .as_string(ready)
            .unwrap(),
        "2026-12-01"
    );
    assert_eq!(stringify(&quoted, ready).unwrap(), r#"{"x":"2026-12-01"}"#);
}

/// 按冻结版固定宿主 span 验证 TOML 重键、1.1 语法和 CRLF/Unicode 位置。
#[test]
fn toml_syntax_conflicts_and_spans() {
    assert_position(parse_toml("x={a=1, a=2}", ready), "TOML_SYNTAX", 3, 1, 4);
    let unicode_syntax = "x = [\r\n  '雪😀', ?]";
    let offset = unicode_syntax.find('?').unwrap();
    let line_start = unicode_syntax.rfind('\n').unwrap() + 1;
    assert_position(
        parse_toml(unicode_syntax, ready),
        "TOML_SYNTAX",
        offset,
        2,
        offset - line_start + 1,
    );
    for source in [
        "\u{feff}x=1",
        "x={a=1,}",
        "x={\na=1\n}",
        "x = 01:02",
        "x = 0x8000000000000000",
        "42",
        "x=1\r=2",
    ] {
        assert_code(parse_toml(source, ready), "TOML_SYNTAX");
    }
    assert!(parse_toml("x=1\r\ny=[1,\r\n2,]\r\n", ready).is_ok());

    let malformed = [b'x', b'=', 0xff];
    assert_position(
        parse_toml_bytes(&malformed, ready),
        "DATA_INVALID_UTF8",
        2,
        1,
        3,
    );
    assert_interrupted(
        parse_toml_bytes(&malformed, || Err(Interruption::Cancelled)),
        Interruption::Cancelled,
    );
    assert_position(
        parse_toml_bytes(&[0xef, 0xbb, 0xbf], ready),
        "TOML_SYNTAX",
        0,
        1,
        1,
    );
}

/// 验证根表、数组、键、字符串、输入和数字的 TOML 专属限额边界。
#[test]
fn toml_input_tree_and_item_limits() {
    let maximum_depth = format!(
        "x={}0{}",
        "[".repeat(MAX_DEPTH - 1),
        "]".repeat(MAX_DEPTH - 1)
    );
    assert!(parse_toml(&maximum_depth, ready).is_ok());
    let excessive_depth = format!("x={}0{}", "[".repeat(MAX_DEPTH), "]".repeat(MAX_DEPTH));
    let depth_error = runtime_error(parse_toml(&excessive_depth, ready));
    assert_eq!(depth_error.code(), "DATA_DEPTH_LIMIT_EXCEEDED");
    assert_eq!(
        depth_error.params()["byte_offset"],
        DiagnosticParam::Integer(2 + (MAX_DEPTH - 1) as i128)
    );
    let maximum_path = format!("{}leaf=0", "a.".repeat(MAX_DEPTH - 1));
    assert!(parse_toml(&maximum_path, ready).is_ok());
    let excessive_path = format!("{}leaf=0", "a.".repeat(MAX_DEPTH));
    assert_code(
        parse_toml(&excessive_path, ready),
        "DATA_DEPTH_LIMIT_EXCEEDED",
    );
    let maximum_header = format!("[{}]\nx=0", "a.".repeat(MAX_DEPTH - 2) + "leaf");
    assert!(parse_toml(&maximum_header, ready).is_ok());
    let excessive_header = format!("[{}]\nx=0", "a.".repeat(MAX_DEPTH - 1) + "leaf");
    assert_code(
        parse_toml(&excessive_header, ready),
        "DATA_DEPTH_LIMIT_EXCEEDED",
    );

    let maximum_nodes = format!("x=[{}0]", "0,".repeat(MAX_NODES - 3));
    assert!(parse_toml(&maximum_nodes, ready).is_ok());
    let excessive_nodes = format!("x=[{}0]", "0,".repeat(MAX_NODES - 2));
    let node_error = runtime_error(parse_toml(&excessive_nodes, ready));
    assert_eq!(node_error.code(), "DATA_NODE_LIMIT_EXCEEDED");

    let key = "k".repeat(MAX_STRING_BYTES);
    assert!(parse_toml(&format!("\"{key}\"=0"), ready).is_ok());
    let large_key = "k".repeat(MAX_STRING_BYTES + 1);
    assert_position(
        parse_toml(&format!("\"{large_key}\"=0"), ready),
        "DATA_STRING_LIMIT_EXCEEDED",
        MAX_STRING_BYTES + 1,
        1,
        MAX_STRING_BYTES + 2,
    );
    assert!(parse_toml(&format!("x=\"{}\"", "s".repeat(MAX_STRING_BYTES)), ready).is_ok());
    assert_position(
        parse_toml(
            &format!("x=\"{}\"", "s".repeat(MAX_STRING_BYTES + 1)),
            ready,
        ),
        "DATA_STRING_LIMIT_EXCEEDED",
        MAX_STRING_BYTES + 3,
        1,
        MAX_STRING_BYTES + 4,
    );
    let escaped = format!("x=\"{}\\U0001f600\"", "雪".repeat(MAX_STRING_BYTES / 3));
    let escape_offset = escaped.find('\\').unwrap();
    assert_position(
        parse_toml(&escaped, ready),
        "DATA_STRING_LIMIT_EXCEEDED",
        escape_offset,
        1,
        escape_offset + 1,
    );
    let continued = format!(
        "x=\"\"\"\r\n{}\\\r\n  😀\"\"\"",
        "a".repeat(MAX_STRING_BYTES - 1)
    );
    let offset = continued.find('😀').unwrap();
    assert_position(
        parse_toml(&continued, ready),
        "DATA_STRING_LIMIT_EXCEEDED",
        offset,
        3,
        3,
    );

    let prefix = format!(
        "x=[{}",
        "0xfffffffffffffff,".repeat((MAX_PAYLOAD_BYTES - 1) / 19)
    );
    let exact_payload = format!("{prefix}100]");
    assert!(exact_payload.len() < MAX_INPUT_BYTES);
    let accepted = parse_toml(&exact_payload, ready).unwrap();
    assert_eq!(accepted.footprint().unwrap().payload, MAX_PAYLOAD_BYTES);
    assert_position(
        parse_toml(&format!("{prefix}1000]"), ready),
        "DATA_PAYLOAD_LIMIT_EXCEEDED",
        prefix.len(),
        1,
        prefix.len() + 1,
    );

    let number = format!("x=1.{}", "0".repeat(MAX_NUMBER_BYTES - 2));
    assert!(parse_toml(&number, ready).is_ok());
    assert_position(
        parse_toml(&format!("x=1.{}", "0".repeat(MAX_NUMBER_BYTES - 1)), ready),
        "DATA_NUMBER_LIMIT_EXCEEDED",
        2,
        1,
        3,
    );

    let maximum_input = format!("#{}", "x".repeat(MAX_INPUT_BYTES - 1));
    assert!(parse_toml(&maximum_input, ready).is_ok());
    let excessive_input = format!("#{}", "x".repeat(MAX_INPUT_BYTES));
    assert_position(
        parse_toml(&excessive_input, ready),
        "DATA_INPUT_LIMIT_EXCEEDED",
        MAX_INPUT_BYTES,
        1,
        MAX_INPUT_BYTES + 1,
    );
    println!("TOML 输入、深度、节点、键、字符串和原始数字 token 的限额边界通过");
}

/// 按冻结优先级处理 token 预扫、宿主句法、资源预算和格式值映射。
#[test]
fn toml_error_precedence() {
    let duplicated_after_large_array = format!("x=[{}0]\nx=0", "0,".repeat(MAX_NODES - 2));
    let duplicate_error = runtime_error(parse_toml(&duplicated_after_large_array, ready));
    assert_eq!(duplicate_error.code(), "TOML_SYNTAX");

    let oversized_number_before_duplicate = format!("x={}\nx=0", "9".repeat(MAX_NUMBER_BYTES + 1));
    let number_error = runtime_error(parse_toml(&oversized_number_before_duplicate, ready));
    assert_eq!(number_error.code(), "DATA_NUMBER_LIMIT_EXCEEDED");
    assert_eq!(
        number_error.params()["byte_offset"],
        DiagnosticParam::Integer(2)
    );

    let date_before_large_string = format!(
        "x = 2026-12-01\ny = \"{}\"",
        "s".repeat(MAX_STRING_BYTES + 1)
    );
    assert_code(
        parse_toml(&date_before_large_string, ready),
        "DATA_STRING_LIMIT_EXCEEDED",
    );

    let nodes_before_date = format!("x=[{}2026-12-01]", "0,".repeat(MAX_NODES - 2));
    assert_code(
        parse_toml(&nodes_before_date, ready),
        "DATA_NODE_LIMIT_EXCEEDED",
    );

    let duplicate_after_negative_overflow = "x=-1e309\nx=0";
    assert_position(
        parse_toml(duplicate_after_negative_overflow, ready),
        "TOML_SYNTAX",
        9,
        2,
        1,
    );

    let invalid_before_number = format!("x=?\ny=1.{}", "0".repeat(MAX_NUMBER_BYTES));
    assert_position(
        parse_toml(&invalid_before_number, ready),
        "TOML_SYNTAX",
        2,
        1,
        3,
    );
    let malformed_number = format!("x=1.{}_", "0".repeat(MAX_NUMBER_BYTES));
    assert_code(parse_toml(&malformed_number, ready), "TOML_SYNTAX");
}

/// 拒绝 JSON 空值、负零、越界整数、非有限值和舍入为零的跨格式转换。
#[test]
fn toml_unrepresentable_json_values() {
    for source in [
        "true",
        r#"{"x":null}"#,
        r#"{"x":9223372036854775808}"#,
        r#"{"x":-0}"#,
        r#"{"x":1e309}"#,
        r#"{"x":1e-9999}"#,
    ] {
        let value = parse(source, ready).unwrap();
        assert_code(stringify_toml(&value, ready), "TOML_UNREPRESENTABLE_VALUE");
    }
}

/// 验证 TOML 的稳定键序、基本字符串转义、内联表和最大输出字节数。
#[test]
fn toml_stringify_escaping_and_output_limits() {
    let root = parse(
        r#"{"雪":{"z":true,"a":[1,"x"]},"control":"\u0000\u007f\n\r\t\b\f\"\\","empty":{}}"#,
        ready,
    )
    .unwrap();
    assert_eq!(
        stringify_toml(&root, ready).unwrap(),
        concat!(
            "\"control\" = \"\\u0000\\u007f\\n\\r\\t\\b\\f\\\"\\\\\"\n",
            "\"empty\" = {}\n",
            "\"雪\" = {\"a\" = [1, \"x\"], \"z\" = true}\n",
        )
    );
    assert_eq!(
        stringify_toml(&JsonValue::new_table(ready).unwrap(), ready).unwrap(),
        ""
    );

    let controls = 157_285;
    let plain = 104_857;
    let mut exact = JsonValue::new_table(ready).unwrap();
    for key in ["a", "b", "c", "d"] {
        let text = format!("{}\u{1f}", "\0".repeat(controls - 1));
        let text = format!("{text}{}", "s".repeat(plain));
        let item = JsonValue::new_string(&text, ready).unwrap();
        exact = exact.table_set(key, &item, ready).unwrap();
    }
    let expected_bytes = 4 * 6 * controls + 4 * plain + 36;
    assert_eq!(expected_bytes, MAX_OUTPUT_BYTES);
    assert_eq!(
        stringify_toml(&exact, ready).unwrap().len(),
        MAX_OUTPUT_BYTES
    );

    let mut larger_text = format!("{}\u{1f}", "\0".repeat(controls - 1));
    larger_text.push_str(&"s".repeat(plain + 1));
    let added = JsonValue::new_string(&larger_text, ready).unwrap();
    let over = exact.table_set("d", &added, ready).unwrap();
    assert_code(stringify_toml(&over, ready), "DATA_OUTPUT_LIMIT_EXCEEDED");
}

/// 验证跨格式复用的读取、不可变更新、数组顺序和旧 JSON 序列化结果。
#[test]
fn toml_values_reuse_json_access_and_updates() {
    let original = parse_toml("items = [1, true, {name = \"X\"}]\n", ready).unwrap();
    let items = original.table_get("items", ready).unwrap();
    assert_eq!(items.array_len(ready).unwrap(), 3);
    assert!(items.array_get(1, ready).unwrap().as_bool(ready).unwrap());

    let next = parse_toml("items = [2, true, {name = \"X\"}]\n", ready).unwrap();
    let updated_items = items
        .array_set(
            0,
            &next
                .table_get("items", ready)
                .unwrap()
                .array_get(0, ready)
                .unwrap(),
            ready,
        )
        .unwrap();
    let updated = original.table_set("items", &updated_items, ready).unwrap();
    assert_eq!(
        original
            .table_get("items", ready)
            .unwrap()
            .array_get(0, ready)
            .unwrap()
            .number_text(ready)
            .unwrap(),
        "1"
    );
    assert_eq!(
        updated
            .table_get("items", ready)
            .unwrap()
            .array_get(0, ready)
            .unwrap()
            .number_text(ready)
            .unwrap(),
        "2"
    );
    assert_eq!(
        stringify(&updated, ready).unwrap(),
        r#"{"items":[2,true,{"name":"X"}]}"#
    );
    assert_eq!(
        stringify_toml(&original, ready).unwrap(),
        "\"items\" = [1, true, {\"name\" = \"X\"}]\n"
    );
}

/// 注入 TOML 解析和写出的分配/取消失败，再确认原值和重试结果保持完整。
#[test]
fn toml_failure_atomicity_and_retry() {
    assert_position(
        fail_allocation_after(0, || parse_toml("x=1", ready)),
        "X06-RUNTIME-011",
        2,
        1,
        3,
    );
    let root = parse_toml("x = [1, 2, 3]\n", ready).unwrap();
    let expected = stringify_toml(&root, ready).unwrap();
    assert_code(
        fail_allocation_after(0, || stringify_toml(&root, ready)),
        "X06-RUNTIME-011",
    );
    assert_eq!(stringify_toml(&root, ready).unwrap(), expected);

    let calls = Cell::new(0);
    let interrupted = parse_toml(
        &format!("x=\"{}\"", "a".repeat(CHECKPOINT_BYTES * 2)),
        || {
            let count = calls.get() + 1;
            calls.set(count);
            if count == 2 {
                Err(Interruption::Cancelled)
            } else {
                Ok(())
            }
        },
    );
    assert_interrupted(interrupted, Interruption::Cancelled);

    // 短输入只触发入口、调用前后及发布安全点。宿主句法错误也须先经过调用后检查。
    for text in ["x=1", "x={a=1,a=2}"] {
        for (stop_at, reason) in [(2, Interruption::Cancelled), (3, Interruption::Deadline)] {
            calls.set(0);
            assert_interrupted(
                parse_toml(text, || {
                    let count = calls.get() + 1;
                    calls.set(count);
                    if count == stop_at {
                        Err(reason)
                    } else {
                        Ok(())
                    }
                }),
                reason,
            );
            assert_eq!(calls.get(), stop_at);
        }
    }
    assert!(
        parse_toml(&expected, ready)
            .unwrap()
            .equal(&root, ready)
            .unwrap()
    );
}
