use std::cmp::Ordering;
use std::hint::black_box;
use std::str::FromStr;
use std::time::Instant;

use bigdecimal::{BigDecimal, Context, RoundingMode};
use num_bigint::{BigInt, BigUint};
use num_integer::Integer;

fn decimal(text: &str) -> BigDecimal {
    BigDecimal::from_str(text).unwrap()
}

fn probe_decimal() {
    let context = Context::default();
    let quotient = decimal("1") / decimal("3");
    println!("D host_default={context:?} divide_1_3={quotient}");
    for input in [
        "1.2500",
        "125e-2",
        "-0.00",
        "1e4096",
        "1e4097",
        "1e-1000000",
        ".5",
        "1.",
        "+01",
        "1_0.2",
        " 1",
        "NaN",
        "1e9223372036854775808",
    ] {
        match BigDecimal::from_str(input) {
            Ok(value) => {
                let (coefficient, scale) = value.as_bigint_and_exponent();
                println!("D parse={input:?} coefficient={coefficient} scale={scale}");
            }
            Err(error) => println!("D parse={input:?} error={error}"),
        }
    }
    for mode in [
        RoundingMode::HalfEven,
        RoundingMode::HalfUp,
        RoundingMode::HalfDown,
        RoundingMode::Down,
        RoundingMode::Up,
        RoundingMode::Floor,
        RoundingMode::Ceiling,
    ] {
        for input in ["1.2451", "-1.245", "1.245", "9.995", "0.001255"] {
            println!(
                "D precision=3 mode={mode:?} input={input} value={}",
                decimal(input)
                    .with_precision_round(3.try_into().unwrap(), mode)
                    .normalized()
            );
        }
    }
    let value = decimal("1.2451");
    let direct = value.with_scale_round(2, RoundingMode::HalfEven);
    let twice = value
        .with_scale_round(3, RoundingMode::HalfEven)
        .with_scale_round(2, RoundingMode::HalfEven);
    println!("D double_round direct={direct} twice={twice}");
    println!(
        "D equal_scales={} ordinary_display={} f64_lift={}",
        decimal("1.25") == decimal("1.2500"),
        decimal("1.2500"),
        BigDecimal::try_from(0.1f64).unwrap()
    );
}

fn reduce(numerator: BigInt, denominator: BigInt) -> (BigInt, BigInt) {
    let divisor = numerator.gcd(&denominator);
    let divisor = if denominator.sign() == num_bigint::Sign::Minus {
        -divisor
    } else {
        divisor
    };
    (numerator / &divisor, denominator / divisor)
}

fn probe_fractions() {
    for (n, d) in [(2, -4), (-2, -4), (0, -6), (6, 9)] {
        let (n, d) = reduce(n.into(), d.into());
        println!("F normalized={n}/{d}");
    }
    let n = (
        BigInt::from(10).pow(4096) - BigInt::from(1),
        BigInt::from(10).pow(4095),
    );
    let (num, den) = reduce(&n.0 * &n.1, &n.0 * &n.1);
    println!(
        "F exact_intermediate_digits={} reduced={num}/{den}",
        (&n.0 * &n.1).to_string().len()
    );
    let x = BigInt::from(10).pow(4000);
    let n = BigDecimal::new(&x + 1, 0);
    let d = BigDecimal::new(x, 0);
    let naive = n.to_string().parse::<f64>().unwrap() / d.to_string().parse::<f64>().unwrap();
    let numerator = n.as_bigint_and_exponent().0;
    let denominator = d.as_bigint_and_exponent().0;
    println!(
        "F component_f64_fails={} exact_ratio={:016x}",
        naive.is_nan(),
        nearest_bits(numerator.magnitude(), denominator.magnitude(), false)
    );
}

// 探针只计算有限、已构造的语料，整数和以 2^-1074 为单位。
fn units(value: f64) -> BigInt {
    let bits = value.to_bits();
    let exponent = ((bits >> 52) & 0x7ff) as usize;
    let fraction = bits & 0x000f_ffff_ffff_ffff;
    let magnitude = if exponent == 0 {
        BigInt::from(fraction)
    } else {
        BigInt::from(fraction | (1 << 52)) << (exponent - 1)
    };
    if bits >> 63 == 0 {
        magnitude
    } else {
        -magnitude
    }
}

fn exact_sums(values: &[f64]) -> (BigInt, BigInt) {
    let mut sum = BigInt::from(0);
    let mut squares = BigInt::from(0);
    for &value in values {
        let integer = units(value);
        sum += &integer;
        squares += &integer * &integer;
    }
    (sum, squares)
}

// 用相邻 binary64 的精确中点做对照。Infinity 边界使用 2^1024 作为理论相邻值。
fn nearest_bits(numerator: &BigUint, denominator: &BigUint, square_root: bool) -> u64 {
    const INF: u64 = 0x7ff0_0000_0000_0000;
    let scaled: BigUint = numerator << if square_root { 2148usize } else { 1074usize };
    let at = |bits| -> BigUint {
        if bits == INF {
            BigUint::from(1u8) << 2098
        } else {
            units(f64::from_bits(bits)).into_parts().1
        }
    };
    let at_power = |units: BigUint| {
        if square_root { &units * &units } else { units }
    };
    let mut low = 0;
    let mut high = INF;
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if scaled >= denominator * at_power(at(mid)) {
            low = mid;
        } else {
            high = mid;
        }
    }
    let twice_or_four_times = scaled << if square_root { 2usize } else { 1usize };
    match twice_or_four_times.cmp(&(denominator * at_power(at(low) + at(high)))) {
        Ordering::Less => low,
        Ordering::Equal if low & 1 == 0 => low,
        _ => high,
    }
}

fn statistics_bits(values: &[f64], sample: bool) -> [u64; 4] {
    let n = values.len();
    let (sum, squares) = exact_sums(values);
    let variance = &squares * n - &sum * &sum;
    let denominator = BigUint::from(n * (n - usize::from(sample))) << 2148;
    let mut sorted = values.to_owned();
    sorted.sort_unstable_by(f64::total_cmp);
    let median = units(sorted[(n - 1) / 2]) + units(sorted[n / 2]);
    let signed = |value: &BigInt, divisor: BigUint| {
        let bits = nearest_bits(value.magnitude(), &divisor, false);
        if bits != 0 && value.sign() == num_bigint::Sign::Minus {
            bits | (1 << 63)
        } else {
            bits
        }
    };
    [
        signed(&sum, BigUint::from(n) << 1074),
        signed(&median, BigUint::from(1u8) << 1075),
        nearest_bits(variance.magnitude(), &denominator, false),
        nearest_bits(variance.magnitude(), &denominator, true),
    ]
}

fn probe_statistics() {
    for (key, values) in [
        ("cancel", [1e16, 1.0, -1e16]),
        ("reordered", [1e16, -1e16, 1.0]),
        ("max", [f64::MAX; 3]),
    ] {
        let (sum, squares) = exact_sums(&values);
        let variance_numerator = &squares * values.len() - &sum * &sum;
        println!(
            "S {key} naive_mean={:016x} exact_sum_sign={:?} exact_sum_bits={} variance_numerator_bits={}",
            (values.iter().sum::<f64>() / values.len() as f64).to_bits(),
            sum.sign(),
            sum.bits(),
            variance_numerator.bits()
        );
    }
    for value in [
        0.0,
        -0.0,
        2.0,
        f64::from_bits(1),
        f64::MIN_POSITIVE,
        f64::MAX,
    ] {
        println!(
            "S sqrt x={:016x} std={:016x} libm={:016x}",
            value.to_bits(),
            value.sqrt().to_bits(),
            libm::sqrt(value).to_bits()
        );
    }
    let tiny = f64::from_bits(1);
    let huge = f64::MAX;
    println!(
        "S intermediate tiny_variance={:016x} tiny_stddev={:016x} huge_variance_inf={} huge_stddev={:016x}",
        (tiny * tiny).to_bits(),
        tiny.to_bits(),
        (huge * huge).is_infinite(),
        huge.to_bits()
    );
    let n = BigUint::from(9u8) << 4200usize;
    let root = n.sqrt();
    println!(
        "S int_sqrt_bits={} square={}",
        root.bits(),
        &root * &root == n
    );
    for (name, values) in [
        ("tutorial", &[1.0, 2.0, 3.0][..]),
        ("cancel", &[1e16, 1.0, -1e16][..]),
        ("reordered", &[1e16, -1e16, 1.0][..]),
        ("tie", &[1.0, f64::from_bits(0x3ff0_0000_0000_0001)][..]),
        ("tiny", &[-tiny, tiny][..]),
        ("negative_zero", &[-tiny, 0.0][..]),
        ("huge", &[-huge, huge][..]),
        ("constant_huge", &[huge, huge][..]),
    ] {
        for sample in [false, true] {
            let [mean, median, variance, stddev] = statistics_bits(values, sample);
            println!(
                "S exact {name} sample={sample} mean={mean:016x} median={median:016x} variance={variance:016x} stddev={stddev:016x}"
            );
        }
    }
}

fn old_first(seed: u128) -> u64 {
    let folded = (seed as u64) ^ ((seed >> 64) as u64);
    let mut value = if folded == 0 {
        0x9e37_79b9_7f4a_7c15
    } else {
        folded
    };
    value ^= value >> 12;
    value ^= value << 25;
    value ^= value >> 27;
    value.wrapping_mul(2_685_821_657_736_338_717)
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut word = *state;
    word = (word ^ (word >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    word = (word ^ (word >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    word ^ (word >> 31)
}

fn probe_random() {
    for seed in [0, 0x9e37_79b9_7f4a_7c15, 1, 1u128 << 64] {
        println!("R selector seed={seed} first={:016x}", old_first(seed));
    }
    for seed in [0, 1, 7, 0x9e37_79b9_7f4a_7c15, u64::MAX] {
        let mut state = seed;
        for draw in 1..=4 {
            let word = splitmix64(&mut state);
            let unit = ((word >> 11) as f64) * f64::from_bits(0x3ca0_0000_0000_0000);
            println!(
                "R seed={seed} draw={draw} state={state:016x} word={word:016x} unit={:016x}",
                unit.to_bits()
            );
        }
    }
}

fn measure(mut operation: impl FnMut()) -> u128 {
    operation();
    let mut elapsed = [0; 5];
    for sample in &mut elapsed {
        let start = Instant::now();
        operation();
        *sample = start.elapsed().as_nanos();
    }
    elapsed.sort_unstable();
    elapsed[2]
}

fn timings() {
    for digits in [1024, 2048, 4096] {
        let text = "9".repeat(digits);
        let value = decimal(&text);
        let next = BigInt::from(10).pow(digits as u32) - 1;
        let previous = &next - 2;
        println!(
            "T decimal_parse digits={digits} ns={}",
            measure(|| {
                black_box(decimal(black_box(&text)));
            })
        );
        println!(
            "T decimal_multiply digits={digits} ns={}",
            measure(|| {
                black_box(black_box(&value) * black_box(&value));
            })
        );
        println!(
            "T gcd digits={digits} ns={}",
            measure(|| {
                black_box(Integer::gcd(black_box(&next), black_box(&previous)));
            })
        );
    }
    for length in [16384, 32768, 65536] {
        let values = [f64::MAX, f64::from_bits(1), -f64::MAX, 1.0].repeat(length / 4);
        println!(
            "T statistics_sums length={length} ns={}",
            measure(|| {
                black_box(exact_sums(black_box(&values)));
            })
        );
    }
    let mut state = 0;
    println!(
        "T splitmix64 draws=65536 ns={}",
        measure(|| {
            for _ in 0..65536 {
                black_box(splitmix64(black_box(&mut state)));
            }
        })
    );
}

fn main() {
    probe_decimal();
    probe_fractions();
    probe_statistics();
    probe_random();
    timings();
}
