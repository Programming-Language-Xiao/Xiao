#[cfg(feature = "compression")]
mod codec;
#[cfg(feature = "pike")]
mod patterns;

pub fn run() {
    #[cfg(feature = "pike")]
    patterns::run();
    #[cfg(feature = "compression")]
    codec::run();
    #[cfg(feature = "high-level")]
    high_level();

    println!(
        "V|fmt|string-bytes-and-scalars|{} {}",
        "猫e\u{301}".len(),
        "猫e\u{301}".chars().count()
    );
    println!("V|fmt|host-width|{:界^6}", "猫");
    println!("V|fmt|host-int-min-twos-complement|{:x}", i64::MIN);
    println!("V|fmt|signed-int-min|{}{:x}", "-", i64::MIN.unsigned_abs());
    println!("V|fmt|tie|{:.1} {:.1} {:.1}", 1.25_f64, 1.75_f64, -1.25_f64);
    println!("V|fmt|signed-zero|{:.2} {:.2}", -0.0_f64, -0.001_f64);
    println!(
        "V|fmt|nonfinite|{} {} {}",
        f64::NAN,
        f64::INFINITY,
        f64::NEG_INFINITY
    );
    println!("V|fmt|smallest|{:.17}", f64::from_bits(1));
    println!("V|fmt|max-digits|{}", format!("{:.17}", f64::MAX).len());
    println!("V|fmt|tutorial|{{{:界^6}}}", "猫");
    println!("V|fmt|tutorial|{:0>6X}", 255);
    println!("V|fmt|tutorial|-{:x}", i64::MIN.unsigned_abs());
    println!("V|fmt|tutorial|{:.1} / {:.2}", 1.25_f64, -0.0_f64);
}

#[cfg(feature = "high-level")]
fn high_level() {
    use regex::{Regex, RegexBuilder};
    let source = "🙂猫=42";
    let regex = Regex::new(r"(\p{L}+)=([0-9]+)").unwrap();
    println!(
        "V|high-level|utf8-byte-span|{:?}",
        regex.find(source).unwrap().range()
    );
    println!("V|high-level|nested|{}", Regex::new("(a+)+").is_ok());
    for pattern in [r"(a)\1", "(?=a)", r"\p{MadeUp}"] {
        println!(
            "V|high-level|rejected|{pattern:?} {}",
            Regex::new(pattern).is_err()
        );
    }
    println!(
        "V|high-level|replacement|{}",
        regex.replace_all("猫=42", "$2:$1$$-$unknown")
    );
    println!(
        "V|high-level|tiny-size|{}",
        RegexBuilder::new(r"\pL").size_limit(64).build().is_err()
    );
    let regex = Regex::new("a.*z|a").unwrap();
    for length in [1024, 2048, 4096] {
        let haystack = "a".repeat(length);
        let start = std::time::Instant::now();
        let matches = regex.find_iter(&haystack).count();
        println!(
            "M|high-level|suffix-rescan|{length} {matches} {} ns",
            start.elapsed().as_nanos()
        );
        assert_eq!(matches, length);
    }
}
