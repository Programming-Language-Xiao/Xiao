//! 用 Runtime 单测的堆观察器验证 TOML 中间树预算。

use std::fmt::Write as _;

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::json_value::MAX_INPUT_BYTES;

/// 记录固定宿主的峰值与完整调用的峰值，输入构造在测量范围之外。
#[test]
fn toml_temporary_memory_budget() {
    let compact_array = |nodes: usize| format!("x=[{}0]", "0,".repeat(nodes - 3));
    let max_input_array = format!("{}\n", compact_array(MAX_INPUT_BYTES / 2));
    assert_eq!(max_input_array.len(), MAX_INPUT_BYTES);
    let mut table = String::from("x={");
    for index in 0..8_192 {
        if index != 0 {
            table.push(',');
        }
        write!(table, "a.k{index}.leaf={index}").unwrap();
    }
    table.push('}');
    let cases = [
        ("empty", String::new(), None),
        (
            "comment",
            format!("#{}", "x".repeat(MAX_INPUT_BYTES - 1)),
            None,
        ),
        ("max_nodes", compact_array(MAX_NODES), None),
        (
            "max_input_array",
            max_input_array,
            Some("DATA_NODE_LIMIT_EXCEEDED"),
        ),
        ("inline_paths", table, None),
        (
            "max_depth",
            format!(
                "x={}0{}",
                "[".repeat(MAX_DEPTH - 1),
                "]".repeat(MAX_DEPTH - 1)
            ),
            None,
        ),
        ("array_tables", "[[x.y]]\nk=1\n".repeat(4_096), None),
        (
            "malformed",
            format!("x={}?", " ".repeat(MAX_INPUT_BYTES - 3)),
            Some("TOML_SYNTAX"),
        ),
    ];
    for (name, text, expected) in cases {
        let mut ready = || Ok::<(), ()>(());
        let mut control = Control::begin(&mut ready).unwrap();
        let count = toml_scan::check(&text, &mut control).unwrap();
        let budget = ParseBudget::new(text.len(), count).unwrap();

        let scope = HeapCallScope::new();
        let document = std::hint::black_box(ImDocument::parse(text.as_str()));
        let host_peak = scope.peak_live_bytes();
        assert_eq!(document.is_err(), expected == Some("TOML_SYNTAX"), "{name}");
        drop(document);
        drop(scope);
        assert!(
            host_peak as u64 <= budget.host_bytes,
            "{name}: {host_peak} > {}",
            budget.host_bytes
        );

        let scope = HeapCallScope::new();
        let result = std::hint::black_box(parse_toml(&text, ready));
        let runtime_peak = scope.peak_live_bytes();
        match (result, expected) {
            (Ok(_), None) => {}
            (Err(Failure::Runtime(error)), Some(code)) => assert_eq!(error.code(), code, "{name}"),
            (result, _) => panic!("{name}: {result:?}"),
        }
        assert_eq!(scope.live_bytes(), 0, "{name}");
        drop(scope);

        println!(
            "case={name} input_bytes={} host_peak_bytes={host_peak} host_budget_bytes={} \
             event_budget_bytes={} runtime_peak_bytes={runtime_peak}",
            text.len(),
            budget.host_bytes,
            budget.events * size_of::<Event<'_>>(),
        );
    }
}
