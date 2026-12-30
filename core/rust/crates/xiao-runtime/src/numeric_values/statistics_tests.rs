//! B5 浮点统计的冻结向量、正确舍入与资源边界。

use std::time::Instant;

use xiao_runtime_abi::native_control::Interruption;

use super::*;
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::numeric_values::tests::{
    assert_code, assert_interruption, fail_after, freeze_manifest, ready,
};
use crate::{INVALID_VALUE_CODE, NUMERIC_OVERFLOW_CODE, TYPE_MISMATCH_CODE};

/// 构造既有 Runtime 数组供入口借读。
fn array_of(values: impl IntoIterator<Item = RuntimeValue>) -> RuntimeValue {
    RuntimeValue::Array(ArrayHandle::new(values.into_iter().collect()).unwrap())
}

/// 构造以原位模式保存各项的 Runtime 浮点数组。
fn floats(values: impl IntoIterator<Item = f64>) -> RuntimeValue {
    array_of(values.into_iter().map(RuntimeValue::Float))
}

/// 将有限输出或溢出记为冻结探针使用的位模式。
fn bits(result: Result<f64, Interruption>) -> u64 {
    match result {
        Ok(value) => {
            assert!(value.is_finite());
            value.to_bits()
        }
        Err(error) => {
            assert_code::<f64>(Err(error), NUMERIC_OVERFLOW_CODE);
            f64::INFINITY.to_bits()
        }
    }
}

/// 用固定向量核对总体和样本口径，重复执行及改序均保持相同输出位。
#[test]
fn frozen_statistics_vectors_and_permutations() {
    let tiny = f64::from_bits(1);
    let big = f64::MAX;
    let infinity = f64::INFINITY.to_bits();
    // 期望顺序为均值、中位数、总体方差、总体标准差、样本方差、样本标准差。
    let cases: [(&str, &[f64], [u64; 6]); 8] = [
        (
            "tutorial",
            &[1.0, 2.0, 3.0],
            [
                0x4000_0000_0000_0000,
                0x4000_0000_0000_0000,
                0x3fe5_5555_5555_5555,
                0x3fea_20bd_700c_2c3e,
                0x3ff0_0000_0000_0000,
                0x3ff0_0000_0000_0000,
            ],
        ),
        (
            "cancel",
            &[1e16, 1.0, -1e16],
            [
                0x3fd5_5555_5555_5555,
                0x3ff0_0000_0000_0000,
                0x468a_4b9c_f15c_92c9,
                0x433d_01fe_3eaa_494c,
                0x4693_b8b5_b505_6e17,
                0x4341_c379_37e0_8000,
            ],
        ),
        (
            "reordered",
            &[1e16, -1e16, 1.0],
            [
                0x3fd5_5555_5555_5555,
                0x3ff0_0000_0000_0000,
                0x468a_4b9c_f15c_92c9,
                0x433d_01fe_3eaa_494c,
                0x4693_b8b5_b505_6e17,
                0x4341_c379_37e0_8000,
            ],
        ),
        (
            "tie",
            &[1.0, f64::from_bits(0x3ff0_0000_0000_0001)],
            [
                0x3ff0_0000_0000_0000,
                0x3ff0_0000_0000_0000,
                0x3950_0000_0000_0000,
                0x3ca0_0000_0000_0000,
                0x3960_0000_0000_0000,
                0x3ca6_a09e_667f_3bcd,
            ],
        ),
        ("tiny", &[-tiny, tiny], [0, 0, 0, 1, 0, 1]),
        ("negative_zero", &[-tiny, 0.0], [0, 0, 0, 0, 0, 1]),
        (
            "huge",
            &[-big, big],
            [0, 0, infinity, big.to_bits(), infinity, infinity],
        ),
        (
            "constant_huge",
            &[big, big],
            [big.to_bits(), big.to_bits(), 0, 0, 0, 0],
        ),
    ];
    let population = RuntimeValue::Bool(false);
    let sample = RuntimeValue::Bool(true);
    for (name, original, expected) in cases {
        for (index, order) in [original.to_vec(), original.iter().rev().copied().collect()]
            .into_iter()
            .enumerate()
        {
            let values = floats(order);
            let actual = [
                bits(mean(&values, ready)),
                bits(median(&values, ready)),
                bits(variance(&values, &population, ready)),
                bits(stddev(&values, &population, ready)),
                bits(variance(&values, &sample, ready)),
                bits(stddev(&values, &sample, ready)),
            ];
            assert_eq!(actual, expected, "{name}");
            if index == 0 {
                println!("statistics {name} {actual:016x?}");
            }
        }
    }
}

/// 核对两侧偶数、指数过渡、次正规半步与理论溢出中点。
#[test]
fn statistics_midpoint_ties_and_overflow_threshold() {
    let one = 1.0_f64.to_bits();
    let min_normal = f64::MIN_POSITIVE.to_bits();
    for (left, right, expected) in [
        (one, one + 1, one),
        (one + 1, one + 2, one + 2),
        (one - 1, one, one),
        (SIGN_BIT | one, SIGN_BIT | (one + 1), SIGN_BIT | one),
        (0, 1, 0),
        (SIGN_BIT | 1, 0, 0),
        (1, 2, 2),
        (min_normal - 1, min_normal, min_normal),
    ] {
        let values = floats([f64::from_bits(left), f64::from_bits(right)]);
        assert_eq!(mean(&values, ready).unwrap().to_bits(), expected);
        assert_eq!(median(&values, ready).unwrap().to_bits(), expected);
    }
    let population = RuntimeValue::Bool(false);
    for (left, right, expected) in [
        (0, 1, 0),
        (0, 3, 2),
        (0, 2 * min_normal - 1, min_normal),
        (SIGN_BIT | one, one + 1, one),
        (SIGN_BIT | one, one + 3, one + 2),
    ] {
        let values = floats([f64::from_bits(left), f64::from_bits(right)]);
        assert_eq!(
            stddev(&values, &population, ready).unwrap().to_bits(),
            expected
        );
    }
    // 单项方差、平方根及奇数中位数的负零都统一为正零。
    let values = floats([-0.0]);
    for result in [
        mean(&values, ready),
        median(&values, ready),
        variance(&values, &population, ready),
        stddev(&values, &population, ready),
    ] {
        assert_eq!(result.unwrap().to_bits(), 0);
    }

    let mut checkpoint = ready;
    let mut control = Control::begin(&mut checkpoint).unwrap();
    let midpoint = (BigUint::from(1_u8) << 1024_u32) - (BigUint::from(1_u8) << 970_u32);
    let max = f64::MAX.to_bits();
    let one = BigInt::from(1_u8);
    let mag_one = one.magnitude();
    let below = BigInt::from(&midpoint - 1_u8);
    assert_eq!(
        binary64::ratio(&below, &one, OVERFLOW, &mut control).unwrap(),
        max
    );
    assert_code(
        binary64::ratio(
            &BigInt::from(midpoint.clone()),
            &one,
            OVERFLOW,
            &mut control,
        ),
        NUMERIC_OVERFLOW_CODE,
    );
    let square = &midpoint * &midpoint;
    assert_eq!(
        binary64::sqrt_ratio(&(&square - 1_u8), mag_one, OVERFLOW, &mut control).unwrap(),
        max
    );
    assert_code(
        binary64::sqrt_ratio(&square, mag_one, OVERFLOW, &mut control),
        NUMERIC_OVERFLOW_CODE,
    );
}

/// 独立地把非负参考候选换算成最小次正规单位，包含理论的溢出下一点。
fn reference_units(bits: u64) -> BigUint {
    let (biased, tail) = (bits >> 52, bits & 0x000f_ffff_ffff_ffff);
    match biased {
        0 => BigUint::from(tail),
        _ => BigUint::from((1_u64 << 52) | tail) << (biased - 1),
    }
}

/// 使用精确相邻中点检查半间距误差与平局偶数，平方根场景比较平方后的中点。
fn assert_half_spacing(value: f64, numerator: BigUint, denominator: BigUint, root: bool) {
    let bits = value.to_bits();
    let point = reference_units(bits);
    let exact = numerator << if root { 2150_u32 } else { 1075_u32 };
    for neighbor in [bits.checked_sub(1), Some(bits + 1)].into_iter().flatten() {
        let midpoint = &point + reference_units(neighbor);
        let midpoint = if root {
            &midpoint * &midpoint
        } else {
            midpoint
        };
        let order = exact.cmp(&(&denominator * midpoint));
        assert!(if neighbor < bits {
            order.is_ge()
        } else {
            order.is_le()
        });
        if order.is_eq() {
            assert_eq!(bits & 1, 0);
        }
    }
}

/// 直接核对代表性正常数、次正规数与溢出边界的数学误差界。
#[test]
fn statistics_half_spacing_error_bound() {
    let population = RuntimeValue::Bool(false);
    let one = BigUint::from(1_u8);
    let ratio = floats([1e16, 1.0, -1e16]);
    assert_half_spacing(
        mean(&ratio, ready).unwrap(),
        one.clone(),
        3_u8.into(),
        false,
    );
    let adjacent = floats([1.0, f64::from_bits(1.0_f64.to_bits() + 1)]);
    assert_half_spacing(
        median(&adjacent, ready).unwrap(),
        ((1_u64 << 53) + 1).into(),
        &one << 53_u8,
        false,
    );

    let three = floats([1.0, 2.0, 3.0]);
    assert_half_spacing(
        variance(&three, &population, ready).unwrap(),
        2_u8.into(),
        3_u8.into(),
        false,
    );
    assert_half_spacing(
        stddev(&three, &population, ready).unwrap(),
        2_u8.into(),
        3_u8.into(),
        true,
    );
    let tiny = f64::from_bits(1);
    let tiny_pair = floats([-tiny, tiny]);
    let squared_denominator = &one << 2148_u32;
    assert_half_spacing(
        variance(&tiny_pair, &population, ready).unwrap(),
        one.clone(),
        squared_denominator.clone(),
        false,
    );
    assert_half_spacing(
        stddev(&tiny_pair, &population, ready).unwrap(),
        one.clone(),
        squared_denominator,
        true,
    );
    let zero_tie = floats([0.0, tiny]);
    assert_half_spacing(
        stddev(&zero_tie, &population, ready).unwrap(),
        one.clone(),
        &one << 2150_u32,
        true,
    );

    let extreme = floats([-f64::MAX, f64::MAX]);
    let exact = (BigUint::from((1_u64 << 53) - 1) << 971_u32).pow(2);
    assert_half_spacing(
        stddev(&extreme, &population, ready).unwrap(),
        exact,
        one,
        true,
    );
}

/// 校验冻结的错误类别、项数优先级、动态类型与首个非法元素。
#[test]
fn statistics_error_identities_and_validation_order() {
    let frozen = freeze_manifest();
    let stats = frozen["modules"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["canonical"] == "stdlib.statistics")
        .unwrap();
    assert_eq!(stats["contract"]["algorithm"]["version"], ALGORITHM_VERSION);
    assert_eq!(
        stats["contract"]["error_bound"],
        "最近 binary64，同距取偶；绝对误差至多相邻间距的一半；次正规间距 2^-1074"
    );
    let empty = floats([]);
    let sample = RuntimeValue::Bool(true);
    let scalar = RuntimeValue::Int(0);
    let singleton = floats([f64::NAN]);
    let excessive = array_of(std::iter::repeat_n(RuntimeValue::Int(0), MAX_ITEMS + 1));
    let extreme = floats([-f64::MAX, f64::MAX]);
    let bad_array = array_of([
        RuntimeValue::Float(7.0),
        RuntimeValue::Int(0),
        RuntimeValue::Float(f64::NAN),
    ]);
    let cancel = || Err(Interruption::Cancelled);
    let matches_error = |result, code: &str, kind, expected_class: &str| {
        assert_eq!(assert_code(result, code).kind(), kind);
        assert_eq!(frozen["errors"][code]["kind"], expected_class);
    };
    for (values, code, kind, class) in [
        (&empty, EMPTY_CODE, RuntimeErrorKind::Other, "Error"),
        (
            &excessive,
            LIMIT_CODE,
            RuntimeErrorKind::Resource,
            "ResourceError",
        ),
    ] {
        for result in [
            mean(values, ready),
            median(values, ready),
            variance(values, &sample, ready),
            stddev(values, &sample, ready),
        ] {
            matches_error(result, code, kind, class);
        }
    }
    for result in [
        mean(&scalar, cancel),
        variance(&empty, &scalar, cancel),
        stddev(&empty, &scalar, cancel),
    ] {
        matches_error(
            result,
            TYPE_MISMATCH_CODE,
            RuntimeErrorKind::Type,
            "TypeError",
        );
    }
    for result in [
        variance(&singleton, &sample, ready),
        stddev(&singleton, &sample, ready),
    ] {
        matches_error(
            result,
            INVALID_VALUE_CODE,
            RuntimeErrorKind::Type,
            "TypeError",
        );
    }
    for result in [
        variance(&extreme, &sample, ready),
        stddev(&extreme, &sample, ready),
    ] {
        matches_error(
            result,
            NUMERIC_OVERFLOW_CODE,
            RuntimeErrorKind::Arithmetic,
            "ArithmeticError",
        );
    }
    assert_eq!(
        assert_code(variance(&scalar, &scalar, cancel), TYPE_MISMATCH_CODE).params()["expected"],
        DiagnosticParam::Text("[float]".into())
    );
    let error = assert_code(median(&bad_array, ready), TYPE_MISMATCH_CODE);
    assert_eq!(error.params()["index"], DiagnosticParam::Integer(1));
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        // Xiao 浮点归约在补零或比较前先由 mean 校验原数组。
        let input = floats([1.0, -1.0, bad]);
        let error = assert_code(mean(&input, ready), INVALID_VALUE_CODE);
        assert_eq!(error.params()["index"], DiagnosticParam::Integer(2));
        let nested = floats([1.0]);
        let values = array_of([RuntimeValue::Float(bad), nested.clone()]);
        let error = assert_code(variance(&values, &sample, ready), INVALID_VALUE_CODE);
        assert_eq!(error.params()["index"], DiagnosticParam::Integer(0));
        let reversed = array_of([nested, RuntimeValue::Float(bad)]);
        assert_code(mean(&reversed, ready), TYPE_MISMATCH_CODE);
    }
    let error = assert_code(variance(&singleton, &sample, ready), INVALID_VALUE_CODE);
    assert!(!error.params().contains_key("index"));
    assert_interruption(median(&excessive, cancel), Interruption::Cancelled);
}

/// 验证含端点项数、两个 64 位排序缓冲区和源数组的位模式不变。
#[test]
fn statistics_limits_and_scratch_budget() {
    let frozen = freeze_manifest();
    for (id, maximum, code) in [
        ("statistics_input_items", MAX_ITEMS, LIMIT_CODE),
        (
            "statistics_median_scratch_bytes",
            MEDIAN_SCRATCH_BYTES,
            ALLOCATION_CODE,
        ),
        (
            "statistics_integer_work_bits",
            MAX_INTEGER_BITS as usize,
            ALLOCATION_CODE,
        ),
    ] {
        let row = frozen["limits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap();
        assert_eq!(row["max"], maximum);
        assert_eq!(row["error"], code);
    }
    let source = (1..=MAX_ITEMS).rev().map(|value| value as f64);
    let values = floats(source.clone());
    {
        let heap = HeapCallScope::new();
        assert_eq!(median(&values, ready).unwrap(), 32_768.5);
        assert_eq!(heap.peak_live_bytes(), MEDIAN_SCRATCH_BYTES);
        assert_eq!(heap.live_bytes(), 0);
    }
    array(&values)
        .unwrap()
        .with_elements(|actual| {
            for (element, expected) in actual.iter().zip(source) {
                assert_eq!(*element, RuntimeValue::Float(expected));
            }
        })
        .unwrap();
    let signed_zeros = floats([-0.0, 0.0, -0.0]);
    assert_eq!(median(&signed_zeros, ready).unwrap().to_bits(), 0);
    assert_eq!(
        array(&signed_zeros).unwrap().element(0).unwrap(),
        Some(RuntimeValue::Float(-0.0))
    );
}

/// 在逐项校验、宿主操作、归并及最终交付处中断后可沿原输入重试。
#[test]
fn statistics_checkpoints_cover_scan_reduction_and_merge() {
    let values =
        array_of(std::iter::repeat_n(RuntimeValue::Float(2.0), 512).chain([RuntimeValue::Int(0)]));
    let mut calls = 0;
    assert_interruption(
        mean(&values, || {
            calls += 1;
            if calls == 2 {
                Err(Interruption::Deadline)
            } else {
                ready()
            }
        }),
        Interruption::Deadline,
    );
    assert_eq!(calls, 2);
    assert_code(mean(&values, ready), TYPE_MISMATCH_CODE);

    let one = floats([2.0]);
    for stop in [2, 3] {
        let mut calls = 0;
        let heap = HeapCallScope::new();
        assert_interruption(
            mean(&one, || {
                calls += 1;
                if calls == stop {
                    Err(Interruption::Cancelled)
                } else {
                    ready()
                }
            }),
            Interruption::Cancelled,
        );
        assert_eq!(calls, stop);
        assert_eq!(heap.live_bytes(), 0);
    }

    let values = floats((1..=512).rev().map(f64::from));
    let mut calls = 0;
    assert_eq!(
        median(&values, || {
            calls += 1;
            ready()
        })
        .unwrap(),
        256.5
    );
    let final_checkpoint = calls;
    // 入口、校验、排序入口及四次拷贝检查之后，下一次安全点位于归并中。
    for stop in [8, final_checkpoint] {
        let heap = HeapCallScope::new();
        calls = 0;
        assert_interruption(
            median(&values, || {
                calls += 1;
                if calls == stop {
                    Err(Interruption::Deadline)
                } else {
                    ready()
                }
            }),
            Interruption::Deadline,
        );
        assert_eq!(calls, stop);
        assert_eq!(heap.live_bytes(), 0);
    }
    assert_eq!(median(&values, ready).unwrap(), 256.5);
}

/// 两个排序缓冲区各自可失败，错误保持资源类别并释放已分配暂存。
#[test]
fn statistics_allocation_failure_reclaims_and_retries() {
    let values = floats([5.0, -1.0, 2.0]);
    for after in [0, 1] {
        let heap = HeapCallScope::new();
        let error = assert_code(
            fail_after(after, || median(&values, ready)),
            ALLOCATION_CODE,
        );
        assert_eq!(error.kind(), RuntimeErrorKind::Resource);
        drop(error);
        assert_eq!(heap.live_bytes(), 0);
    }
    let bad = array_of([RuntimeValue::Float(1.0), RuntimeValue::Bool(true)]);
    assert_code(fail_after(0, || median(&bad, ready)), TYPE_MISMATCH_CODE);
    assert_eq!(median(&values, ready).unwrap(), 2.0);
}

/// 观测最大合法长度和动态范围的安全点间隔，输入准备在窗口外。
#[test]
fn statistics_maximum_input_checkpoint_pause() {
    let tiny = f64::from_bits(1);
    let pattern = [f64::MAX, tiny, -f64::MAX, -tiny];
    let input = floats(pattern.into_iter().cycle().take(MAX_ITEMS));
    let population = RuntimeValue::Bool(false);
    for operation in ["mean", "median", "variance", "stddev"] {
        let mut previous = None;
        let mut max_gap = std::time::Duration::ZERO;
        let mut checks = 0;
        let checkpoint = || {
            let now = Instant::now();
            if let Some(last) = previous.replace(now) {
                max_gap = max_gap.max(now.duration_since(last));
            }
            checks += 1;
            ready()
        };
        let start = Instant::now();
        let result = match operation {
            "mean" => mean(&input, checkpoint),
            "median" => median(&input, checkpoint),
            "variance" => variance(&input, &population, checkpoint),
            _ => stddev(&input, &population, checkpoint),
        };
        let total = start.elapsed();
        assert_eq!(
            bits(result),
            match operation {
                "mean" | "median" => 0,
                "variance" => f64::INFINITY.to_bits(),
                _ => 0x7fe6_a09e_667f_3bcc,
            }
        );
        assert!(checks > MAX_ITEMS / 1024);
        println!(
            "{operation} items={MAX_ITEMS} checkpoints={checks} max_checkpoint_gap_us={:.3} total_us={:.3}",
            max_gap.as_secs_f64() * 1e6,
            total.as_secs_f64() * 1e6
        );
    }
}
