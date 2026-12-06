//! 固定版 TOML 宿主的浮点溢出诊断复现。

use toml_edit::ImDocument;

/// 读取宿主诊断的偏移或浮点位模式，检查符号与后续重复键的影响。
#[test]
fn signed_overflow_and_error_order() {
    let cases = [
        ("x = 1e309", Err(4)),
        ("x = +1e309", Err(4)),
        ("x = -1e309", Ok(f64::NEG_INFINITY.to_bits())),
        ("x = -1.8e308", Ok(f64::NEG_INFINITY.to_bits())),
        ("x = -1.7976931348623157e308", Ok((-f64::MAX).to_bits())),
        ("x = -inf", Ok(f64::NEG_INFINITY.to_bits())),
        ("x = -1e-9999", Ok((-0.0_f64).to_bits())),
        ("x = 5e-324", Ok(1)),
        ("x=1e309\nx=0", Err(2)),
        ("x=-1e309\nx=0", Err(9)),
    ];
    for (source, expected) in cases {
        let result = match ImDocument::parse(source) {
            Ok(document) => {
                let bits = document["x"]
                    .as_value()
                    .and_then(toml_edit::Value::as_float)
                    .expect("宿主交付浮点值")
                    .to_bits();
                println!("{source:?} OK bits=0x{bits:016x}");
                Ok(bits)
            }
            Err(error) => {
                let span = error.span().expect("宿主交付错误 span");
                println!("{source:?} ERR span={span:?} message={:?}", error.message());
                Err(span.start)
            }
        };
        assert_eq!(result, expected, "{source:?}");
    }
}
