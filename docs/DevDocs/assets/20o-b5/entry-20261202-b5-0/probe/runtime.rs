use xiao_runtime::{RuntimeResult, RuntimeValue, cmath_sqrt, value::lfloat_divide};
use xiao_types::ScalarType;

fn show(label: &str, result: RuntimeResult<RuntimeValue>) {
    match result.and_then(|value| value.display_text()) {
        Ok(display) => println!("{label} => {display}"),
        Err(error) => println!("{label} => {}", error.code()),
    }
}

fn main() -> RuntimeResult<()> {
    for text in [
        "1.2500", "125e-2", "-0.00", "1e4097", "1e100001", ".5", "1.", "1_0.2", "NaN",
    ] {
        show(&format!("lfloat({text:?})"), RuntimeValue::new_lfloat(text));
    }
    let a = RuntimeValue::new_lfloat("1.25")?;
    let b = RuntimeValue::new_lfloat("1.2500")?;
    println!("RuntimeValue equality 1.25/1.2500 => {}", a == b);
    let one = RuntimeValue::new_lfloat("1")?;
    let three = RuntimeValue::new_lfloat("3")?;
    show("lfloat 1 / 3", one.divide(&three));
    let half_even = RuntimeValue::new_string("half_even")?;
    let floor = RuntimeValue::new_string("floor")?;
    let precision = RuntimeValue::Int(3);
    show(
        "lfloat_divide(1,3,3,half_even)",
        lfloat_divide(&one, &three, &precision, &half_even),
    );
    show(
        "lfloat_divide(1,3,3,floor)",
        lfloat_divide(&one, &three, &precision, &floor),
    );
    show(
        "lfloat_divide(1,3,0,half_even)",
        lfloat_divide(&one, &three, &RuntimeValue::Int(0), &half_even),
    );
    let tiny = RuntimeValue::new_lfloat("-1e-400")?;
    let RuntimeValue::Float(narrow) = tiny.convert_to(ScalarType::Float)? else {
        panic!("float conversion returned a different type");
    };
    println!("lfloat -1e-400 -> float bits={:016x}", narrow.to_bits());
    show(
        "float 0.1 -> lfloat",
        RuntimeValue::Float(0.1).convert_to(ScalarType::Lfloat),
    );
    for value in [f64::NAN, f64::INFINITY, -0.0] {
        println!(
            "cmath.sqrt input={:016x} result={}",
            value.to_bits(),
            cmath_sqrt(value)
                .map(|result| format!("{:016x}", result.to_bits()))
                .unwrap_or_else(|error| error.code().into())
        );
    }
    Ok(())
}
