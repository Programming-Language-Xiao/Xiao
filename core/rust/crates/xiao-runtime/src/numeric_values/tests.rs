//! B5A 冻结样本、配额、错误优先级和所有权回归。

use std::{
    cell::Cell,
    fmt::Debug,
    time::{Duration, Instant},
};

use serde_json::Value;
use xiao_runtime_abi::native_control::Interruption;

use super::decimal::DecimalValue;
use super::fractions::FractionValue;
use super::{Failure, Result};
use crate::allocation_testing::heap_observation::HeapCallScope;
use crate::{
    ALLOCATION_CODE, DIVISION_BY_ZERO_CODE, INVALID_VALUE_CODE, NUMERIC_LIMIT_CODE,
    NUMERIC_OVERFLOW_CODE, RuntimeError, RuntimeErrorKind, RuntimeResult, RuntimeValue,
    TYPE_MISMATCH_CODE,
};

thread_local! {
    /// 当前线程允许通过的受控分配次数。
    static ALLOCATIONS: Cell<Option<usize>> = const { Cell::new(None) };
}

/// 消耗一次测试分配点，归零时注入一次 011。
pub(super) fn check_allocation() -> RuntimeResult<()> {
    match ALLOCATIONS.get() {
        Some(0) => {
            ALLOCATIONS.set(None);
            Err(RuntimeError::new(
                RuntimeErrorKind::Resource,
                ALLOCATION_CODE,
                "runtime.allocation",
                "测试注入的数值分配失败",
            ))
        }
        Some(remaining) => {
            ALLOCATIONS.set(Some(remaining - 1));
            Ok(())
        }
        None => Ok(()),
    }
}

/// 临时开启分配失败注入，退出时恢复原作用域。
pub(super) fn fail_after<T>(count: usize, action: impl FnOnce() -> T) -> T {
    /// 用析构保证展开时也恢复线程局部状态。
    struct Restore(Option<usize>);
    impl Drop for Restore {
        fn drop(&mut self) {
            ALLOCATIONS.set(self.0);
        }
    }
    let _restore = Restore(ALLOCATIONS.replace(Some(count)));
    action()
}

/// 提供正常运行的控制回调。
pub(super) fn ready() -> std::result::Result<(), Interruption> {
    Ok(())
}

/// 取得可恢复错误并检查其身份。
pub(super) fn assert_code<T: Debug>(result: Result<T, Interruption>, code: &str) -> RuntimeError {
    match result.unwrap_err() {
        Failure::Runtime(error) => {
            assert_eq!(error.code(), code, "{error:?}");
            error
        }
        Failure::Interrupted(interruption) => panic!("意外中断 {interruption:?}"),
    }
}

/// 检查运行控制原样送回中断身份。
pub(super) fn assert_interruption<T: Debug>(
    result: Result<T, Interruption>,
    expected: Interruption,
) {
    match result.unwrap_err() {
        Failure::Interrupted(actual) => assert_eq!(actual.code(), expected.code()),
        Failure::Runtime(error) => panic!("意外 Runtime 错误 {error:?}"),
    }
}

/// 构造已通过 B2 接纳的整数。
pub(super) fn lint(text: &str) -> RuntimeValue {
    RuntimeValue::new_lint(text).unwrap()
}

/// 读取数值内核共用的机器冻结表。
pub(super) fn freeze_manifest() -> Value {
    serde_json::from_str(include_str!(
        "../../../../../../docs/DevDocs/assets/20o-b5/entry-20261202-b5-0/freeze.json"
    ))
    .unwrap()
}

/// 解析合法 decimal 并返回拥有句柄。
fn dec(text: &str) -> DecimalValue {
    DecimalValue::parse(text, ready).unwrap()
}

/// 从已接纳的 lint 构造最简分数。
fn fraction(numerator: &str, denominator: &str) -> FractionValue {
    FractionValue::make(&lint(numerator), &lint(denominator), ready).unwrap()
}

/// 比较计算成功的 decimal 与期望规范文本。
fn decimal_is(result: Result<DecimalValue, Interruption>, expected: &str) {
    assert_eq!(result.unwrap().format(ready).unwrap(), expected);
}

/// 比较计算成功的 fraction 与期望规范文本。
fn fraction_is(result: Result<FractionValue, Interruption>, expected: &str) {
    assert_eq!(result.unwrap().format(ready).unwrap(), expected);
}

/// 验证 ASCII 语法、去尾零、负零、定点阈值和最长指数文本。
#[test]
fn decimal_parse_normalizes_and_formats() {
    for (input, expected) in [
        ("1.2500", "1.25"),
        ("+000001.2500E+0000", "1.25"),
        ("-000.000e+4096", "0"),
        ("-001.20e2", "-120"),
        ("0.001200", "0.0012"),
        ("1.0e-4096", "1e-4096"),
        ("1e4096", "1e4096"),
    ] {
        let value = dec(input);
        assert_eq!(value.format(ready).unwrap(), expected, "{input}");
        assert!(value.equal(&dec(expected), ready).unwrap());
    }
    let plain_integer = "1".to_owned() + &"0".repeat(4095);
    assert_eq!(dec("1e4095").format(ready).unwrap(), plain_integer);
    let plain_fraction = "0.".to_owned() + &"0".repeat(4094) + "1";
    assert_eq!(dec("1e-4095").format(ready).unwrap(), plain_fraction);
    let longest = format!("-{}e-4096", "9".repeat(4096));
    assert_eq!(longest.len(), 4103);
    assert_eq!(dec(&longest).format(ready).unwrap(), longest);
    for malformed in [
        "", "+", ".5", "1.", "1.e0", "1..2", "1_0.2", "1e1_0", "NaN", "-inf", " 1", "1\n", "１２",
        "١", "1,2", "1e", "1e+", "1e--1", "1e1.0", "−1",
    ] {
        assert_code(DecimalValue::parse(malformed, ready), INVALID_VALUE_CODE);
    }
}

/// 检查 8,192 字节、4,096 原始位、原始指数和规范 scale 的临界值及顺序。
#[test]
fn decimal_input_limits_and_error_order() {
    let full = format!("1e+{}4096", "0".repeat(8185));
    assert_eq!(full.len(), 8192);
    decimal_is(DecimalValue::parse(&full, ready), "1e4096");
    assert_code(
        DecimalValue::parse(&(full + "?"), ready),
        NUMERIC_LIMIT_CODE,
    );
    assert_code(
        DecimalValue::parse(&"１".repeat(2731), ready),
        NUMERIC_LIMIT_CODE,
    );
    let padded = "0".repeat(4095) + "1";
    decimal_is(DecimalValue::parse(&padded, ready), "1");
    assert_code(
        DecimalValue::parse(&("0".to_owned() + &padded), ready),
        NUMERIC_LIMIT_CODE,
    );
    assert_code(
        DecimalValue::parse(&("0".to_owned() + &padded + "e99x"), ready),
        INVALID_VALUE_CODE,
    );
    assert_code(
        DecimalValue::parse(&"9".repeat(4097), ready),
        NUMERIC_LIMIT_CODE,
    );
    for (input, code) in [
        ("1e4097", NUMERIC_LIMIT_CODE),
        ("1e-4097", NUMERIC_LIMIT_CODE),
        ("0e4097", NUMERIC_LIMIT_CODE),
        (
            "1e99999999999999999999999999999999999999999999999999",
            NUMERIC_LIMIT_CODE,
        ),
        (
            "1e99999999999999999999999999999999999999999999999999x",
            INVALID_VALUE_CODE,
        ),
        ("10e4096", NUMERIC_LIMIT_CODE),
        ("0.01e-4096", NUMERIC_LIMIT_CODE),
    ] {
        assert_code(DecimalValue::parse(input, ready), code);
    }
}

/// 验证 B2 lint/lfloat 显式往返，B5 接纳使用规范系数与 scale。
#[test]
fn decimal_b2_bridges_ignore_display_zeros() {
    decimal_is(DecimalValue::from_lint(&lint("12500"), 4, ready), "1.25");
    decimal_is(DecimalValue::from_lint(&lint("1"), -4096, ready), "1e4096");
    decimal_is(DecimalValue::from_lint(&lint("1"), 4096, ready), "1e-4096");
    decimal_is(DecimalValue::from_lint(&lint("0"), 4096, ready), "0");
    decimal_is(
        DecimalValue::from_lint(&lint(&("1".to_owned() + &"0".repeat(4095))), 4096, ready),
        "0.1",
    );
    let over = lint(&("1".to_owned() + &"0".repeat(4096)));
    assert_code(
        DecimalValue::from_lint(&over, 4096, ready),
        NUMERIC_LIMIT_CODE,
    );
    assert_code(
        DecimalValue::from_lint(&over, i64::MIN, ready),
        INVALID_VALUE_CODE,
    );
    assert_code(
        DecimalValue::from_lint(&lint("10"), -4096, ready),
        NUMERIC_LIMIT_CODE,
    );

    let trailing = RuntimeValue::new_lfloat(&format!("1.{}", "0".repeat(10_000))).unwrap();
    decimal_is(DecimalValue::from_lfloat(&trailing, ready), "1");
    for (source, expected) in [
        (".5", "0.5"),
        ("1.", "1"),
        ("1_0.2", "10.2"),
        ("-0.00", "0"),
        ("0.1e4097", "1e4096"),
        ("1e-4096", "1e-4096"),
    ] {
        let input = RuntimeValue::new_lfloat(source).unwrap();
        let decimal = DecimalValue::from_lfloat(&input, ready).unwrap();
        assert_eq!(decimal.format(ready).unwrap(), expected);
        let lfloat = decimal.to_lfloat(ready).unwrap();
        assert_eq!(input, lfloat);
        assert_eq!(
            lfloat.display_text().unwrap(),
            RuntimeValue::new_lfloat(expected)
                .unwrap()
                .display_text()
                .unwrap()
        );
    }
    let legal_b2_spelling = RuntimeValue::Lfloat("-1_0.2_0e+0_1".to_owned());
    decimal_is(DecimalValue::from_lfloat(&legal_b2_spelling, ready), "-102");
    for source in ["1e4097".to_owned(), "1e-4097".to_owned(), "8".repeat(4097)] {
        let input = RuntimeValue::new_lfloat(&source).unwrap();
        assert_code(DecimalValue::from_lfloat(&input, ready), NUMERIC_LIMIT_CODE);
    }
}

/// 核对精确加减乘、比较、完全消去以及冻结的无符号散列。
#[test]
fn decimal_exact_arithmetic_compare_and_hash() {
    let x = dec("1.250");
    let y = dec("-0.375");
    decimal_is(x.add(&y, ready), "0.875");
    decimal_is(x.sub(&y, ready), "1.625");
    decimal_is(x.mul(&y, ready), "-0.46875");
    decimal_is(x.sub(&x, ready), "0");
    decimal_is(dec("2e-4096").mul(&dec("5e-1"), ready), "1e-4096");
    assert_eq!(x.compare(&y, ready).unwrap(), 1);
    assert_eq!(y.compare(&x, ready).unwrap(), -1);
    assert_eq!(x.compare(&dec("+125e-2"), ready).unwrap(), 0);
    assert!(!x.equal(&y, ready).unwrap());
    for (source, hash) in [
        ("1.25", "4747177672756761147"),
        ("1.2500", "4747177672756761147"),
        ("0", "12638135523509116079"),
        ("-1.25", "14609639352288823558"),
        ("1e4096", "3150257743804189460"),
    ] {
        assert_eq!(dec(source).hash(ready).unwrap(), lint(hash));
    }

    let tiny = dec("1e-4096");
    let large_text = format!("{}e4096", "9".repeat(4096));
    let large = dec(&large_text);
    assert_eq!(large.compare(&tiny, ready).unwrap(), 1);
    decimal_is(large.add(&dec("0"), ready), &large_text);
    decimal_is(large.sub(&large, ready), "0");
    assert_code(large.add(&tiny, ready), NUMERIC_LIMIT_CODE);
    assert_code(large.sub(&tiny, ready), NUMERIC_LIMIT_CODE);
    assert_code(
        dec(&"9".repeat(4096)).mul(&dec("2"), ready),
        NUMERIC_LIMIT_CODE,
    );
    assert_code(dec("1e4096").mul(&dec("10"), ready), NUMERIC_LIMIT_CODE);
}

/// 用正负同距、偶数/奇数商和单次舍入反例核对所有舍入方向。
#[test]
fn decimal_all_rounding_modes_and_single_rounding() {
    for (mode, positive, negative, odd) in [
        ("half_even", "1.24", "-1.24", "1.26"),
        ("half_up", "1.25", "-1.25", "1.26"),
        ("half_down", "1.24", "-1.24", "1.25"),
        ("toward_zero", "1.24", "-1.24", "1.25"),
        ("away_from_zero", "1.25", "-1.25", "1.26"),
        ("floor", "1.24", "-1.25", "1.25"),
        ("ceiling", "1.25", "-1.24", "1.26"),
    ] {
        decimal_is(dec("1.245").round(3, mode, ready), positive);
        decimal_is(dec("-1.245").round(3, mode, ready), negative);
        decimal_is(dec("1.255").round(3, mode, ready), odd);
        decimal_is(dec("-1.245").quantize(2, mode, ready), negative);
        decimal_is(dec("-249").div(&dec("-200"), 3, mode, ready), positive);
        decimal_is(dec("249").div(&dec("-200"), 3, mode, ready), negative);
        decimal_is(fraction("-249", "200").to_decimal(3, mode, ready), negative);
    }
    decimal_is(dec("1.2451").quantize(2, "half_even", ready), "1.25");
    decimal_is(dec("1.2449").quantize(2, "half_up", ready), "1.24");
    decimal_is(dec("9.99").round(2, "half_even", ready), "10");
    decimal_is(dec("0.00099").round(1, "half_even", ready), "0.001");
    decimal_is(dec("1").div(&dec("3"), 3, "half_even", ready), "0.333");
    decimal_is(dec("10").div(&dec("6"), 1, "half_even", ready), "2");
    decimal_is(dec("1").div(&dec("6"), 1, "toward_zero", ready), "0.1");
    decimal_is(dec("0").div(&dec("3"), 4096, "floor", ready), "0");
    decimal_is(
        dec("1").div(&dec("3"), 4096, "half_even", ready),
        &("3".repeat(4096) + "e-4096"),
    );
    decimal_is(dec("1").round(4096, "away_from_zero", ready), "1");
}

/// 验证次序、scale 边界及精确结果舍入进位后的预算。
#[test]
fn decimal_rounding_budget_priority_and_scale_carry() {
    let x = dec("1");
    let zero = dec("-0");
    for precision in [i64::MIN, 0, 4097, i64::MAX] {
        assert_code(
            x.div(&zero, precision, "invalid", ready),
            INVALID_VALUE_CODE,
        );
        assert_code(x.round(precision, "half_even", ready), INVALID_VALUE_CODE);
    }
    for rounding in ["", "HalfEven", "half_even ", "floor\0"] {
        assert_code(zero.div(&zero, 3, rounding, ready), INVALID_VALUE_CODE);
        assert_code(zero.round(3, rounding, ready), INVALID_VALUE_CODE);
        assert_code(zero.quantize(0, rounding, ready), INVALID_VALUE_CODE);
    }
    assert_code(x.div(&zero, 3, "half_even", ready), DIVISION_BY_ZERO_CODE);
    for scale in [i64::MIN, -4097, 4097, i64::MAX] {
        assert_code(x.quantize(scale, "half_even", ready), INVALID_VALUE_CODE);
    }
    decimal_is(x.quantize(4096, "floor", ready), "1");
    decimal_is(dec("-1").quantize(-4096, "toward_zero", ready), "0");
    decimal_is(dec("-1").quantize(-4096, "floor", ready), "-1e4096");
    assert_code(
        dec("95e4095").quantize(-4096, "half_even", ready),
        NUMERIC_LIMIT_CODE,
    );
    decimal_is(
        dec("95e4095").quantize(-4096, "toward_zero", ready),
        "9e4096",
    );
    assert_code(
        dec("9.95e4096").round(2, "half_even", ready),
        NUMERIC_LIMIT_CODE,
    );
    decimal_is(dec("9.95e4096").round(2, "toward_zero", ready), "99e4095");
    assert_code(
        dec("1e-4096").div(&dec("3"), 1, "half_even", ready),
        NUMERIC_LIMIT_CODE,
    );
    decimal_is(
        dec("9e-4096").div(&dec("9"), 4096, "half_even", ready),
        "1e-4096",
    );
}

/// 覆盖构造、符号归一、零、已约分分量及 8,194 字节输出。
#[test]
fn fractions_make_and_component_limits() {
    for (p, q, expected) in [
        ("2", "-4", "-1/2"),
        ("-2", "-4", "1/2"),
        ("0", "-6", "0/1"),
        ("-3", "1", "-3/1"),
        ("6", "18", "1/3"),
    ] {
        assert_eq!(fraction(p, q).format(ready).unwrap(), expected);
    }
    let half = fraction("2", "-4");
    assert_eq!(half.numerator(ready).unwrap(), lint("-1"));
    assert_eq!(half.denominator(ready).unwrap(), lint("2"));
    assert_code(
        FractionValue::make(&lint("1"), &lint("-0"), ready),
        DIVISION_BY_ZERO_CODE,
    );

    let max = "9".repeat(4096);
    let next = "9".repeat(4095) + "8";
    let longest = format!("-{max}/{next}");
    assert_eq!(longest.len(), 8194);
    assert_eq!(
        fraction(&format!("-{max}"), &next).format(ready).unwrap(),
        longest
    );
    assert_eq!(fraction(&max, &max).format(ready).unwrap(), "1/1");
    let oversized = lint(&("1".to_owned() + &"0".repeat(4096)));
    for (left, right) in [
        (&oversized, &lint("0")),
        (&lint("0"), &oversized),
        (&oversized, &oversized),
    ] {
        assert_code(FractionValue::make(left, right, ready), NUMERIC_LIMIT_CODE);
    }
}

/// 验证中间乘积可超过分量域，检查约分结果而非暂存分量。
#[test]
fn fractions_exact_arithmetic_reduces_before_limits() {
    let a = fraction("-1", "3");
    let b = fraction("2", "5");
    fraction_is(a.add(&b, ready), "1/15");
    fraction_is(a.sub(&b, ready), "-11/15");
    fraction_is(a.mul(&b, ready), "-2/15");
    fraction_is(a.div(&b, ready), "-5/6");
    fraction_is(b.div(&a, ready), "-6/5");
    fraction_is(fraction("0", "-5").div(&a, ready), "0/1");
    assert_eq!(a.compare(&b, ready).unwrap(), -1);
    assert_eq!(b.compare(&a, ready).unwrap(), 1);
    assert_eq!(b.compare(&fraction("4", "10"), ready).unwrap(), 0);
    assert_code(a.div(&fraction("0", "2"), ready), DIVISION_BY_ZERO_CODE);

    let max = "9".repeat(4096);
    let integer = fraction(&max, "1");
    let unit = fraction("1", &max);
    fraction_is(integer.mul(&unit, ready), "1/1");
    fraction_is(integer.div(&integer, ready), "1/1");
    let near_one = fraction(&("9".repeat(4095) + "8"), &max);
    fraction_is(unit.add(&near_one, ready), "1/1");
    fraction_is(near_one.sub(&near_one, ready), "0/1");
    assert_eq!(near_one.compare(&fraction("1", "1"), ready).unwrap(), -1);
    assert_code(integer.add(&fraction("1", "1"), ready), NUMERIC_LIMIT_CODE);
    assert_code(unit.sub(&integer, ready), NUMERIC_LIMIT_CODE);
    assert_code(unit.mul(&unit, ready), NUMERIC_LIMIT_CODE);
    assert_code(unit.div(&integer, ready), NUMERIC_LIMIT_CODE);
}

/// 精确 decimal 转分数，转回时再次使用显式上下文并检查保存域。
#[test]
fn fraction_decimal_context_and_boundaries() {
    fraction_is(FractionValue::from_decimal(&dec("-1.25"), ready), "-5/4");
    fraction_is(FractionValue::from_decimal(&dec("1e3"), ready), "1000/1");
    fraction_is(FractionValue::from_decimal(&dec("-0.00"), ready), "0/1");
    assert_code(
        FractionValue::from_decimal(&dec("1e4096"), ready),
        NUMERIC_LIMIT_CODE,
    );
    assert_code(
        FractionValue::from_decimal(&dec("1e-4096"), ready),
        NUMERIC_LIMIT_CODE,
    );
    let boundary = FractionValue::from_decimal(&dec("2e-4096"), ready).unwrap();
    assert_eq!(
        boundary.denominator(ready).unwrap(),
        lint(&("5".to_owned() + &"0".repeat(4095)))
    );
    decimal_is(boundary.to_decimal(4096, "half_up", ready), "2e-4096");
    decimal_is(fraction("1", "8").to_decimal(1, "half_even", ready), "0.1");
    decimal_is(fraction("1", "8").to_decimal(2, "half_even", ready), "0.12");
    let tiny = fraction("1", &"9".repeat(4096));
    decimal_is(tiny.to_decimal(2, "half_even", ready), "1e-4096");
    assert_code(tiny.to_decimal(2, "ceiling", ready), NUMERIC_LIMIT_CODE);
    assert_code(tiny.to_decimal(4097, "floor", ready), INVALID_VALUE_CODE);
    assert_code(tiny.to_decimal(0, "floor", ready), INVALID_VALUE_CODE);
    assert_code(tiny.to_decimal(1, "Floor", ready), INVALID_VALUE_CODE);
}

/// 以确切整数分子、分母构造 binary64 样本。
fn ratio(p: impl ToString, q: impl ToString) -> FractionValue {
    fraction(&p.to_string(), &q.to_string())
}

/// 核对一次 binary64 舍入、同距偶数、次正规、有符号零和溢出中点。
#[test]
fn fraction_float_rounds_exact_binary64_boundaries() {
    use num_bigint::BigInt;

    let near_one = BigInt::from(10_u8).pow(4000);
    let d53 = BigInt::from(1_u8) << 53_u32;
    let d1074 = BigInt::from(1_u8) << 1074_u32;
    let d1075 = &d1074 << 1_u32;
    let limit = BigInt::from(1_u8) << 1024_u32;
    let max = &limit - (BigInt::from(1_u8) << 971_u32);
    let midpoint = &limit - (BigInt::from(1_u8) << 970_u32);
    let negative_zero = 1_u64 << 63;
    for (value, expected) in [
        (ratio(&near_one + 1, &near_one), 0x3ff0_0000_0000_0000),
        (ratio(&d53 + 1, &d53), 0x3ff0_0000_0000_0000),
        (ratio(&d53 + 3, &d53), 0x3ff0_0000_0000_0002),
        (
            ratio(-(&d53 + BigInt::from(3)), &d53),
            0xbff0_0000_0000_0002,
        ),
        (ratio(-1, &near_one), negative_zero),
        (ratio(0, -1), 0),
        (ratio(1, &d1074), 1),
        (ratio(-1, &d1074), negative_zero | 1),
        (ratio(1, &d1075), 0),
        (ratio(-1, &d1075), negative_zero),
        (ratio(3, &d1075 << 1_u32), 1),
        (ratio(3, &d1075), 2),
        (ratio(&d53 - 1, &d1075), 0x0010_0000_0000_0000),
        (ratio(&max, 1), 0x7fef_ffff_ffff_ffff),
        (ratio(&midpoint - 1, 1), 0x7fef_ffff_ffff_ffff),
    ] {
        assert_eq!(value.to_float_lossy(ready).unwrap().to_bits(), expected);
    }
    for p in [&midpoint + 0, -&midpoint, &midpoint + 1, limit] {
        assert_code(ratio(p, 1).to_float_lossy(ready), NUMERIC_OVERFLOW_CODE);
    }
}

/// 逐项核对机器冻结表的配额、错误码和错误类别。
#[test]
fn frozen_errors_and_limits_match_manifest() {
    let contract = freeze_manifest();
    let errors = &contract["errors"];
    let observed = [
        (
            assert_code(DecimalValue::parse(".5", ready), INVALID_VALUE_CODE),
            RuntimeErrorKind::Type,
            "TypeError",
        ),
        (
            assert_code(DecimalValue::parse("1e4097", ready), NUMERIC_LIMIT_CODE),
            RuntimeErrorKind::Resource,
            "ResourceError",
        ),
        (
            assert_code(
                dec("1").div(&dec("0"), 3, "half_even", ready),
                DIVISION_BY_ZERO_CODE,
            ),
            RuntimeErrorKind::Arithmetic,
            "ArithmeticError",
        ),
        (
            assert_code(
                ratio(num_bigint::BigInt::from(1_u8) << 1024_u32, 1).to_float_lossy(ready),
                NUMERIC_OVERFLOW_CODE,
            ),
            RuntimeErrorKind::Arithmetic,
            "ArithmeticError",
        ),
        (
            assert_code(
                fail_after(0, || DecimalValue::parse("1", ready)),
                ALLOCATION_CODE,
            ),
            RuntimeErrorKind::Resource,
            "ResourceError",
        ),
        (
            assert_code(
                DecimalValue::from_lfloat(&RuntimeValue::Int(3), ready),
                TYPE_MISMATCH_CODE,
            ),
            RuntimeErrorKind::Type,
            "TypeError",
        ),
    ];
    for (error, kind, class) in observed {
        assert_eq!(error.kind(), kind);
        assert_eq!(errors[error.code()]["kind"], class);
    }
    for (id, code) in [
        ("decimal_parse_bytes", NUMERIC_LIMIT_CODE),
        ("decimal_coefficient_digits", NUMERIC_LIMIT_CODE),
        ("decimal_exponent_and_canonical_scale", NUMERIC_LIMIT_CODE),
        ("decimal_scale_argument", INVALID_VALUE_CODE),
        ("decimal_precision", INVALID_VALUE_CODE),
        ("fraction_component_digits", NUMERIC_LIMIT_CODE),
        ("decimal_fraction_work_digits", NUMERIC_LIMIT_CODE),
    ] {
        let row = contract["limits"]
            .as_array()
            .unwrap()
            .iter()
            .find(|row| row["id"] == id)
            .unwrap();
        let (minimum, maximum) = match id {
            "decimal_parse_bytes" => (0, 8192),
            "decimal_exponent_and_canonical_scale" | "decimal_scale_argument" => (-4096, 4096),
            "decimal_fraction_work_digits" => (1, 16384),
            _ => (1, 4096),
        };
        assert_eq!(row["min"], minimum);
        assert_eq!(row["max"], maximum);
        assert_eq!(row["error"], code);
    }
    assert_eq!(
        contract["common"]["checkpoint"]["bytes"],
        crate::operation_control::CHECKPOINT_BYTES
    );
    assert_eq!(
        contract["common"]["checkpoint"]["elements_or_comparisons"],
        crate::operation_control::CHECKPOINT_NODES
    );
    for identity in [
        xiao_types::FUNCTION_CALL_CODE,
        crate::CROSS_THREAD_CODE,
        Interruption::Cancelled.code(),
        Interruption::Deadline.code(),
    ] {
        assert!(
            contract["common"]["common_errors"]
                .as_array()
                .unwrap()
                .iter()
                .any(|value| *value == identity)
        );
    }
}

/// 验证暂存整数自身的 16,384 位预算及上限加一。
#[test]
fn work_integer_limit_inclusive() {
    let mut checkpoint = ready;
    let mut control = crate::operation_control::Control::begin(&mut checkpoint).unwrap();
    let largest_power = super::integer::power_of_ten(16_383, &mut control).unwrap();
    assert_eq!(largest_power.to_str_radix(10).len(), 16_384);
    assert_code(
        super::integer::power_of_ten(16_384, &mut control),
        NUMERIC_LIMIT_CODE,
    );
}

/// 类型先于运行控制，扫描和单次宿主原语均可在安全点中断。
#[test]
fn checkpoints_bound_scans_and_bigint_results() {
    let cancelled = || Err(Interruption::Cancelled);
    let deadline = || Err(Interruption::Deadline);
    assert_code(
        DecimalValue::from_lint(&RuntimeValue::Int(1), i64::MIN, cancelled),
        TYPE_MISMATCH_CODE,
    );
    assert_code(
        FractionValue::make(&lint(&"9".repeat(4097)), &RuntimeValue::Int(0), cancelled),
        TYPE_MISMATCH_CODE,
    );
    assert_interruption(
        DecimalValue::parse(&"?".repeat(8193), cancelled),
        Interruption::Cancelled,
    );
    assert_interruption(
        dec("1").div(&dec("0"), 0, "bad", deadline),
        Interruption::Deadline,
    );
    for input in [
        "9".repeat(4096) + "?",
        "1e".to_owned() + &"0".repeat(4094) + "?",
    ] {
        let mut calls = 0;
        assert_interruption(
            DecimalValue::parse(&input, || {
                calls += 1;
                if calls == 2 { deadline() } else { ready() }
            }),
            Interruption::Deadline,
        );
        assert_eq!(calls, 2);
    }

    for stop in [2, 3] {
        let mut calls = 0;
        let mut checkpoint = || {
            calls += 1;
            if calls == stop { cancelled() } else { ready() }
        };
        let mut control = crate::operation_control::Control::begin(&mut checkpoint).unwrap();
        let mut used = false;
        let result = control.host(|| {
            used = true;
            num_bigint::BigInt::from(2_u8).pow(4096)
        });
        assert_interruption(result, Interruption::Cancelled);
        assert_eq!(used, stop == 3);
    }
}

/// 检查受控分配失败和最终中断释放暂存，输入和克隆可以继续使用。
#[test]
fn allocation_and_interruption_reclaim_results_and_retry() {
    let left = dec("1.25");
    let alias = left.clone();
    let right = dec("0.75");
    let p = lint("2");
    let q = lint("-4");
    for count in [0, 1] {
        let heap = HeapCallScope::new();
        drop(assert_code(
            fail_after(count, || DecimalValue::parse("12.34", ready)),
            ALLOCATION_CODE,
        ));
        assert_eq!(heap.live_bytes(), 0);
    }
    {
        let heap = HeapCallScope::new();
        drop(assert_code(
            fail_after(0, || left.add(&right, ready)),
            ALLOCATION_CODE,
        ));
        drop(assert_code(
            fail_after(0, || FractionValue::make(&p, &q, ready)),
            ALLOCATION_CODE,
        ));
        assert_eq!(heap.live_bytes(), 0);
    }
    let calls = Cell::new(0);
    let count = || {
        calls.set(calls.get() + 1);
        ready()
    };
    let result = left.add(&right, count).unwrap();
    let finish = calls.replace(0);
    drop(result);
    {
        let heap = HeapCallScope::new();
        assert_interruption(
            left.add(&right, || {
                count()?;
                if calls.get() == finish {
                    Err(Interruption::Cancelled)
                } else {
                    ready()
                }
            }),
            Interruption::Cancelled,
        );
        assert_eq!(calls.get(), finish);
        assert_eq!(heap.live_bytes(), 0);
    }
    drop(left);
    assert_eq!(alias.format(ready).unwrap(), "1.25");
    decimal_is(alias.add(&right, ready), "2");
    let fraction = FractionValue::make(&p, &q, ready).unwrap();
    let alias = fraction.clone();
    drop(fraction);
    assert_eq!(alias.format(ready).unwrap(), "-1/2");
}

/// 观测最大合法输入的安全点间隔，输入准备在窗口外。
#[test]
fn max_legal_host_pause() {
    use num_bigint::BigInt;

    let large = dec(&format!("{}e4096", "9".repeat(4096)));
    let tiny = dec("1e-4096");
    let denominator = dec(&("9".repeat(4095) + "1"));
    let numerator = dec(&"9".repeat(4096));
    let mut a = BigInt::from(0);
    let mut b = BigInt::from(1);
    while b.bits() < 13_606 {
        (a, b) = (b.clone(), a + b);
    }
    let p = lint(&a.to_str_radix(10));
    let q = lint(&b.to_str_radix(10));
    assert_eq!(q.display_text().unwrap().len(), 4096);

    assert_code(
        pause("decimal_align", |checkpoint| large.add(&tiny, checkpoint)),
        NUMERIC_LIMIT_CODE,
    );
    let decimal = pause("decimal_div", |checkpoint| {
        numerator.div(&denominator, 4096, "half_even", checkpoint)
    });
    decimal_is(decimal, &("1.".to_owned() + &"0".repeat(4094) + "1"));
    let fraction = pause("fraction_gcd", |checkpoint| {
        FractionValue::make(&p, &q, checkpoint)
    });
    assert_eq!(fraction.unwrap().denominator(ready).unwrap(), q);
}

/// 记录一次最大输入操作中相邻安全点的最大间隔。
fn pause<T>(
    label: &str,
    action: impl FnOnce(&mut dyn FnMut() -> std::result::Result<(), Interruption>) -> T,
) -> T {
    let mut previous = None;
    let mut peak = Duration::ZERO;
    let mut checkpoints = 0;
    let result = action(&mut || {
        let now = Instant::now();
        if let Some(last) = previous.replace(now) {
            peak = peak.max(now.duration_since(last));
        }
        checkpoints += 1;
        ready()
    });
    assert!(checkpoints > 1);
    println!(
        "{label} max_input_digits=4096 checkpoints={checkpoints} max_checkpoint_gap_us={:.3}",
        peak.as_secs_f64() * 1_000_000.0
    );
    result
}
