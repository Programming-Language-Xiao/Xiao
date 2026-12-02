//! B5 随机状态的冻结向量、所有权和错误回归。

use xiao_runtime_abi::native_control::Interruption;

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::numeric_values::tests::{
    assert_code, assert_interruption, fail_after, freeze_manifest, lint, ready,
};
use crate::{ALLOCATION_CODE, INVALID_VALUE_CODE, RuntimeErrorKind, TYPE_MISMATCH_CODE};

/// 读取当前混合结果，要求 Runtime 交付规范 lint。
fn word(state: &RandomState) -> u64 {
    let RuntimeValue::Lint(decimal) = state.uint64(ready).unwrap() else {
        panic!("uint64 应交付 lint");
    };
    let value: u64 = decimal.parse().unwrap();
    assert_eq!(value.to_string(), decimal);
    value
}

/// 校验两项结果的冻结位模式以及版本、种子域和固定单步。
#[test]
fn frozen_random_vectors_and_manifest() {
    let frozen = freeze_manifest();
    let module = frozen["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["canonical"] == "stdlib.random")
        .unwrap();
    let contract = &module["contract"];
    assert_eq!(contract["algorithm_version"], algorithm(ready).unwrap());
    assert_eq!(contract["state_bits"], u64::BITS);
    assert_eq!(contract["cryptographic"], false);
    assert_eq!(contract["increment_hex"], format!("{INCREMENT:016x}"));
    for id in ["random_seed", "random_advance"] {
        let row = frozen["limits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap();
        if id == "random_seed" {
            assert_eq!(row["min"], "0");
            assert_eq!(row["max"], MAX_SEED);
            assert_eq!(row["error"], INVALID_VALUE_CODE);
        } else {
            assert_eq!(row["min"], 1);
            assert_eq!(row["max"], 1);
            assert!(row["error"].is_null());
        }
    }
    // 固定向量由 B5-0 的独立参考复算，覆盖零、低位种子、原选择器碰撞种子及 u64 上界。
    let vectors = [
        (
            "0",
            [
                (0xe220_a839_7b1d_cdaf, 0x3fec_4415_072f_63b9),
                (0x6e78_9e6a_a1b9_65f4, 0x3fdb_9e27_9aa8_6e58),
                (0x06c4_5d18_8009_454f, 0x3f9b_1174_6200_2500),
                (0xf88b_b8a8_724c_81ec, 0x3fef_1177_150e_4990),
            ],
        ),
        (
            "1",
            [
                (0x910a_2dec_8902_5cc1, 0x3fe2_2145_bd91_204b),
                (0xbeeb_8da1_658e_ec67, 0x3fe7_dd71_b42c_b1dd),
                (0xf893_a2ee_fb32_555e, 0x3fef_1274_5ddf_664a),
                (0x71c1_8690_ee42_c90b, 0x3fdc_7061_a43b_90b2),
            ],
        ),
        (
            "7",
            [
                (0x63cb_e1e4_5932_0dd7, 0x3fd8_f2f8_7916_4c82),
                (0x044c_3cd7_f43c_661c, 0x3f91_30f3_5fd0_f180),
                (0xe698_4080_bab1_2a02, 0x3fec_d308_1017_5625),
                (0x953a_eb70_673e_29cb, 0x3fe2_a75d_6e0c_e7c5),
            ],
        ),
        (
            "11400714819323198485",
            [
                (0x6e78_9e6a_a1b9_65f4, 0x3fdb_9e27_9aa8_6e58),
                (0x06c4_5d18_8009_454f, 0x3f9b_1174_6200_2500),
                (0xf88b_b8a8_724c_81ec, 0x3fef_1177_150e_4990),
                (0x1b39_896a_51a8_749b, 0x3fbb_3989_6a51_a870),
            ],
        ),
        (
            MAX_SEED,
            [
                (0xe4d9_7177_1b65_2c20, 0x3fec_9b2e_2ee3_6ca5),
                (0xe99f_f867_dbf6_82c9, 0x3fed_33ff_0cfb_7ed0),
                (0x382f_f84c_b272_81e9, 0x3fcc_17fc_2659_3940),
                (0x6d1d_b36c_cba9_82d2, 0x3fdb_476c_db32_ea60),
            ],
        ),
    ];
    for (text, expected) in vectors {
        let mut state = seed(&lint(text), ready).unwrap();
        for (index, (expected_word, expected_float)) in expected.into_iter().enumerate() {
            state = state.next(ready).unwrap();
            let actual_word = word(&state);
            let actual_float = state.unit_float(ready).unwrap().to_bits();
            assert_eq!((actual_word, actual_float), (expected_word, expected_float));
            let draw = index + 1;
            println!(
                "random seed={text} draw={draw} word={actual_word:016x} unit={actual_float:016x}"
            );
            if text == "0" {
                assert_eq!(
                    frozen["vectors"]["random"]["seed_zero_first_four_word_hex"][index],
                    format!("{actual_word:016x}")
                );
                if index == 0 {
                    assert_eq!(
                        frozen["vectors"]["random"]["first_unit_float_hex"],
                        format!("{actual_float:016x}")
                    );
                }
            }
        }
    }
}

/// 检查零、上下界、不同种子的同一步、进位回绕及 unit_float 的端点。
#[test]
fn random_seed_range_collisions_and_wraparound() {
    let frozen = freeze_manifest();
    let zero = seed(&lint("-000"), ready).unwrap();
    let increment = seed(&lint("11400714819323198485"), ready).unwrap();
    let high_bit = seed(&lint("9223372036854775808"), ready).unwrap();
    let maximum = seed(&lint(MAX_SEED), ready).unwrap();
    let one = seed(&lint("+0001"), ready).unwrap();
    assert_eq!(word(&zero), 0);
    assert_eq!(zero.unit_float(ready).unwrap().to_bits(), 0);
    assert_eq!(word(&one), 0x5692_161d_100b_05e5);
    let states = [zero, one, high_bit, increment.clone(), maximum];
    for advance in [false, true] {
        let words: std::collections::BTreeSet<u64> = states
            .iter()
            .map(|state| {
                if advance {
                    word(&state.next(ready).unwrap())
                } else {
                    word(state)
                }
            })
            .collect();
        assert_eq!(words.len(), states.len());
    }
    assert_eq!(word(&states[0].next(ready).unwrap()), word(&increment));
    let wrap_to_zero = seed(&lint("7046029254386353131"), ready)
        .unwrap()
        .next(ready)
        .unwrap();
    assert_eq!(word(&wrap_to_zero), 0);
    assert_eq!(wrap_to_zero.0.type_tag(), RuntimeTypeTag::RandomState);

    let maximum_word = seed(&lint("14959274266131672512"), ready).unwrap();
    assert_eq!(word(&maximum_word), u64::MAX);
    assert_eq!(
        maximum_word.unit_float(ready).unwrap().to_bits(),
        1.0_f64.to_bits() - 1
    );

    for (value, code, class) in [
        (lint("-1"), INVALID_VALUE_CODE, "TypeError"),
        (
            lint("18446744073709551616"),
            INVALID_VALUE_CODE,
            "TypeError",
        ),
        (lint(&"9".repeat(32_768)), INVALID_VALUE_CODE, "TypeError"),
        (
            RuntimeValue::Lint("oops".to_owned()),
            INVALID_VALUE_CODE,
            "TypeError",
        ),
        (RuntimeValue::Int(0), TYPE_MISMATCH_CODE, "TypeError"),
    ] {
        assert_eq!(
            assert_code(seed(&value, ready), code).kind(),
            RuntimeErrorKind::Type
        );
        assert_eq!(frozen["errors"][code]["kind"], class);
    }
}

/// 两个同线程的强引用可独立重放，工作线程从显式种子构造自己的状态。
#[test]
fn random_state_aliases_replay_across_threads() {
    let replay = || {
        let start = seed(&lint("1"), ready).unwrap();
        let alias = start.clone();
        let origin = word(&start);
        let first = start.next(ready).unwrap();
        drop(start);
        assert_eq!(word(&alias), origin);
        let seeded_again = alias.next(ready).unwrap();
        assert_eq!(word(&first), word(&seeded_again));
        std::iter::successors(Some(first), |state| Some(state.next(ready).unwrap()))
            .take(256)
            .map(|state| word(&state))
            .collect::<Vec<_>>()
    };
    let first = std::thread::spawn(replay);
    let second = std::thread::spawn(replay);
    assert_eq!(first.join().unwrap(), replay());
    assert_eq!(second.join().unwrap(), replay());
}

/// 错误类型和载荷布局先于运行控制，值域检查位于入口安全点之后。
#[test]
fn random_wrong_handle_precedes_run_control() {
    let cancel = || Err(Interruption::Cancelled);
    let deadline = || Err(Interruption::Deadline);
    assert_code(seed(&RuntimeValue::None, cancel), TYPE_MISMATCH_CODE);
    assert_interruption(seed(&lint("-1"), cancel), Interruption::Cancelled);
    assert_interruption(
        seed(&lint("18446744073709551616"), deadline),
        Interruption::Deadline,
    );
    for handle in [
        store(0_u64, RuntimeTypeTag::Fraction, 0).unwrap(),
        store(0_i64, RuntimeTypeTag::RandomState, 0).unwrap(),
    ] {
        let invalid = RandomState(handle);
        assert_code(invalid.next(cancel), TYPE_MISMATCH_CODE);
        assert_code(invalid.uint64(cancel), TYPE_MISMATCH_CODE);
        assert_code(invalid.unit_float(cancel), TYPE_MISMATCH_CODE);
    }
}

/// 注入结果分配和最终中断，检查输入继续可读且无未释放的 Runtime 对象。
#[test]
fn random_allocation_and_interruption_reclaim_results_and_retry() {
    let input = lint("0");
    let state = seed(&input, ready).unwrap();
    let alias = state.clone();
    for error in [
        assert_code(fail_after(0, || algorithm(ready)), ALLOCATION_CODE),
        assert_code(fail_after(0, || state.uint64(ready)), ALLOCATION_CODE),
        assert_code(fail_after(0, || seed(&input, ready)), ALLOCATION_CODE),
        assert_code(fail_after(0, || state.next(ready)), ALLOCATION_CODE),
    ] {
        assert_eq!(error.kind(), RuntimeErrorKind::Resource);
    }
    let heap = HeapCallScope::new();
    for interruption in [Interruption::Cancelled, Interruption::Deadline] {
        let mut seen_entry = false;
        let mut at_finish = || {
            if std::mem::replace(&mut seen_entry, true) {
                Err(interruption)
            } else {
                ready()
            }
        };
        assert_interruption(state.next(&mut at_finish), interruption);
        assert_eq!(heap.live_bytes(), 0);
    }
    drop(heap);
    drop(state);
    {
        let heap = HeapCallScope::new();
        assert_eq!(
            fail_after(0, || alias.unit_float(ready)).unwrap().to_bits(),
            0
        );
        assert_eq!(heap.counts(), (0, 0));
    }
    assert_eq!(word(&alias.next(ready).unwrap()), 0xe220_a839_7b1d_cdaf);
}
