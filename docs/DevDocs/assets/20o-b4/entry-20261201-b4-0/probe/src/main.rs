use std::hint::black_box;
use std::time::Instant;

use serde_json::Value;
use toml_edit::{ImDocument, Item};

fn json_case(name: &str, input: &[u8], summarize: bool) {
    match serde_json::from_slice::<Value>(input) {
        Ok(Value::Number(number)) if !summarize => println!(
            "json {name} bytes={} OK number={number} i64={:?} u64={:?} f64_bits={:?}",
            input.len(),
            number.as_i64(),
            number.as_u64(),
            number.as_f64().map(f64::to_bits),
        ),
        Ok(value) if !summarize => println!("json {name} bytes={} OK {value}", input.len()),
        Ok(_) => println!("json {name} bytes={} OK", input.len()),
        Err(error) => println!(
            "json {name} bytes={} ERR {:?} line={} col={} message={error:?}",
            input.len(),
            error.classify(),
            error.line(),
            error.column(),
        ),
    }
}

fn toml_case(name: &str, input: &[u8], summarize: bool) {
    let text = match std::str::from_utf8(input) {
        Ok(text) => text,
        Err(error) => {
            println!(
                "toml {name} bytes={} ERR utf8 valid_up_to={} error_len={:?}",
                input.len(),
                error.valid_up_to(),
                error.error_len(),
            );
            return;
        }
    };
    match ImDocument::parse(text) {
        Ok(doc) if !summarize => {
            if let Some(value) = doc.get("x").and_then(Item::as_value) {
                let raw = value.span().map(|span| &text[span]);
                println!(
                    "toml {name} bytes={} OK type={} raw={raw:?} int={:?} bits={:?} datetime={:?} string={:?}",
                    input.len(),
                    value.type_name(),
                    value.as_integer(),
                    value.as_float().map(f64::to_bits),
                    value.as_datetime(),
                    value.as_str(),
                );
            } else {
                let kind = doc.get("x").map(Item::type_name);
                println!(
                    "toml {name} bytes={} OK root_entries={} x={kind:?}",
                    input.len(),
                    doc.len()
                );
            }
        }
        Ok(_) => println!("toml {name} bytes={} OK", input.len()),
        Err(error) => println!(
            "toml {name} bytes={} ERR span={:?} message={:?}",
            input.len(),
            error.span(),
            error.message(),
        ),
    }
}

fn lexical_cases() {
    for (name, text) in [
        ("root-null", "null"),
        ("root-whitespace", " \t\r\ntrue "),
        ("trailing-data", "[1] true"),
        ("trailing-comma", "[1,]"),
        ("comment", "/*x*/1"),
        ("nan", "NaN"),
        ("inf", "Infinity"),
        ("plus", "+1"),
        ("leading-zero", "01"),
        ("dot", "1."),
        ("exponent", "1e+"),
        ("whitespace-nbsp", "\u{a0}1"),
        ("bom", "\u{feff}{\"x\": 1}"),
        ("surrogate-pair", r#""\ud83d\ude00""#),
        ("surrogate-high", r#""\ud83d""#),
        ("surrogate-low", r#""\ude00""#),
        ("surrogate-wrong-pair", r#""\ud83d\u0041""#),
        ("raw-control", "\"a\0b\""),
        ("escaped-control", r#""a\u0000b""#),
        ("unicode-raw", "\"雪😀\""),
        ("unicode-column", "[\"雪😀\",?]"),
        ("unicode-eof", "[\"雪😀\","),
        ("duplicate-same", r#"{"a":1,"a":2}"#),
        ("duplicate-escaped", r#"{"a":1,"\u0061":2}"#),
        ("unicode-normalization", r#"{"\u00e9":1,"e\u0301":2}"#),
        ("key-order", r#"{"z":1,"a":2}"#),
        (
            "private-number-key",
            r#"{"$serde_json::private::Number":"42"}"#,
        ),
        ("int-min", "-9223372036854775808"),
        ("int-below-min", "-9223372036854775809"),
        ("u64-max", "18446744073709551615"),
        ("u64-over", "18446744073709551616"),
        ("negative-zero", "-0"),
        ("negative-zero-fraction", "-0.0"),
        ("beyond-float-integer", "9007199254740993"),
        ("precise", "0.123456789012345678901234567890123456"),
        ("exponent-case", "1E+016"),
        ("overflow", "1e309"),
        ("underflow", "1e-9999"),
        ("subnormal", "5e-324"),
    ] {
        json_case(name, text.as_bytes(), false);
    }
    json_case("invalid-utf8", b"\"\xf0\x28\x8c\x28\"", false);
    json_case("257-digit-integer", "9".repeat(257).as_bytes(), false);

    #[cfg(feature = "lossless")]
    for (name, text) in [
        ("exponent-case", "1E+016"),
        ("negative-zero", "-0"),
        ("duplicate-escaped", r#"{"a":1,"\u0061":2}"#),
        ("surrogate-high", r#""\ud83d""#),
    ] {
        let raw = serde_json::from_str::<&serde_json::value::RawValue>(text);
        println!(
            "json-raw {name} {:?}",
            raw.map(serde_json::value::RawValue::get)
        );
    }

    for (name, text) in [
        ("empty", ""),
        ("scalar", "true"),
        ("bom", "\u{feff}x=1\n"),
        ("crlf", "# header\r\nx = 1\r\n"),
        ("bare-cr", "x=1\ry=2"),
        ("mixed-array", "x = [1, 'a', false, {y = 1},]"),
        ("table", "[x]\nq.r=1\n[x.n]\nz='a'"),
        ("implicit-parent", "[x.y]\nq=1\n[x]\np=2"),
        ("array-of-tables", "[[x]]\ny=1\n[[x]]\ny=2\n[x.nested]\nz=3"),
        ("dotted", "x.a=1\nx.b=2"),
        ("quoted-dotted", "'x.a'=1\nx.a=2"),
        ("duplicate", "x=1\nx=2"),
        ("duplicate-escaped", "x=1\n\"\\u0078\"=2"),
        ("duplicate-inline", "x={a=1, a=2}"),
        ("reopen", "[x]\na=1\n[x]\nb=2"),
        ("scalar-table-conflict", "x=1\n[x]\na=2"),
        ("dotted-table-conflict", "x.y=1\n[x]\na=2"),
        ("inline-conflict", "x = {a=1}\nx.b=2"),
        ("array-table-conflict", "x=[]\n[[x]]\na=1"),
        ("inline-trailing-comma", "x={a=1,}"),
        ("inline-multiline-1.1", "x={\na=1\n}"),
        ("escape-e-1.1", r#"x = "\e""#),
        ("escape-x-1.1", r#"x = "\x41""#),
        ("short-time-1.1", "x = 01:02"),
        ("unicode-escaped", r#"x = "\U0001F600""#),
        ("unicode-surrogate", r#"x = "\uD83D\uDE00""#),
        ("control-raw", "x = \"a\0b\""),
        ("control-escaped", r#"x = "a\u0000\u007fb""#),
        ("unicode-column", "x = ['雪😀',?]"),
        ("unicode-normalization", "\"é\"=1\n\"e\u{301}\"=2"),
        ("multiline", "x=\"\"\"\r\n雪\\\r\n  😀\r\n\"\"\""),
        ("date", "x = 2026-12-01"),
        ("local-time", "x = 01:02:03.123456789012"),
        ("local-datetime", "x = 2026-12-01 01:02:03"),
        ("offset-datetime", "x = 2026-12-01T01:02:03+08:00"),
        ("invalid-date", "x = 2026-02-30"),
        ("invalid-offset", "x = 2026-12-01T01:02:03+24:00"),
        ("int-min", "x = -9223372036854775808"),
        ("int-max", "x = 9223372036854775807"),
        ("int-over", "x = 9223372036854775808"),
        ("hex", "x = 0xff_ff"),
        ("hex-over", "x = 0x8000000000000000"),
        ("signed-hex", "x = -0xff"),
        ("octal", "x = 0o7_55"),
        ("binary", "x = 0b10_10"),
        ("int-leading-zero", "x = 01"),
        ("int-negative-zero", "x = -0"),
        ("underscore-double", "x = 2__3"),
        ("float", "x = +1_234.000_10E+02"),
        (
            "float-precise",
            "x = 0.123456789012345678901234567890123456",
        ),
        ("float-negative-zero", "x = -0.0"),
        ("float-overflow", "x = 1e309"),
        ("float-underflow", "x = 1e-9999"),
        ("float-subnormal", "x = 5e-324"),
        ("inf", "x = +inf"),
        ("nan", "x = -nan"),
    ] {
        toml_case(name, text.as_bytes(), false);
    }
    toml_case("invalid-utf8", b"x = \"\xf0\x28\x8c\x28\"", false);
    toml_case(
        "257-byte-float",
        format!("x = 1.{}", "2".repeat(255)).as_bytes(),
        false,
    );
}

fn resource_cases() {
    for depth in [63, 64, 65, 79, 80, 81, 127, 128, 129, 256] {
        json_case(
            &format!("array-depth-{depth}"),
            format!("{}0{}", "[".repeat(depth), "]".repeat(depth)).as_bytes(),
            true,
        );
        toml_case(
            &format!("array-depth-{depth}"),
            format!("x={}0{}", "[".repeat(depth), "]".repeat(depth)).as_bytes(),
            true,
        );
        toml_case(
            &format!("dotted-parts-{depth}"),
            format!("{}x=0", "a.".repeat(depth - 1)).as_bytes(),
            true,
        );
    }
    for count in [65534, 65535, 65536] {
        let array = format!("[{}0]", "0,".repeat(count - 1));
        json_case(&format!("array-items-{count}"), array.as_bytes(), true);
        toml_case(
            &format!("array-items-{count}"),
            format!("x={array}").as_bytes(),
            true,
        );
    }
    for length in [262144, 262145] {
        let body = "x".repeat(length);
        json_case(
            &format!("string-bytes-{length}"),
            format!("\"{body}\"").as_bytes(),
            true,
        );
        toml_case(
            &format!("string-bytes-{length}"),
            format!("x=\"{body}\"").as_bytes(),
            true,
        );
    }
    for size in [1048575, 1048576, 1048577] {
        json_case(
            &format!("input-bytes-{size}"),
            format!("0{}", " ".repeat(size - 1)).as_bytes(),
            true,
        );
        toml_case(
            &format!("input-bytes-{size}"),
            format!("#{}", "a".repeat(size - 1)).as_bytes(),
            true,
        );
    }
}

fn measure(name: &str, size: usize, mut parse: impl FnMut()) {
    const SAMPLES: usize = 7;
    const ITERATIONS: usize = 8;
    parse();
    let mut samples = [0; SAMPLES];
    for sample in &mut samples {
        let start = Instant::now();
        for _ in 0..ITERATIONS {
            parse();
        }
        *sample = start.elapsed().as_nanos() / ITERATIONS as u128;
    }
    let mut sorted = samples;
    sorted.sort_unstable();
    println!(
        "timing {name} input_bytes={size} samples_ns={samples:?} median_ns={}",
        sorted[SAMPLES / 2]
    );
}

fn main() {
    println!(
        "target os={} arch={} pointer_bytes={} lossless={}",
        std::env::consts::OS,
        std::env::consts::ARCH,
        size_of::<usize>(),
        cfg!(feature = "lossless"),
    );
    lexical_cases();
    resource_cases();
    for size in [65536, 131072, 262144, 524288, 1048576] {
        let entry = "\"xxxxxxxxxxxxxxxxxxxxxxxxxxxxx\",";
        let array = format!("[{}0]", entry.repeat((size - 5) / entry.len()));
        let json = format!("{array}{}", " ".repeat(size - array.len()));
        let toml = format!("x={array}{}", " ".repeat(size - array.len() - 2));
        measure("json", json.len(), || {
            drop(black_box(
                serde_json::from_str::<Value>(black_box(&json)).unwrap(),
            ))
        });
        measure("toml", toml.len(), || {
            drop(black_box(
                ImDocument::parse(black_box(toml.as_str())).unwrap(),
            ))
        });
    }
}
