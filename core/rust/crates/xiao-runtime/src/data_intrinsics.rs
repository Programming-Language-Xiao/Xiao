//! VM 与 C ABI 共用的值槽操作适配，输入在调用期间借读。

use xiao_intrinsics::DataOperation;

use crate::numeric_values::{decimal::DecimalValue, fractions::FractionValue, random, statistics};
use crate::{
    RuntimeError, RuntimeValue, StringHandle, compression, fmt, json_value as data, regex,
};

/// 官方值槽调用的 Runtime 错误、内部故障或中断。
pub use crate::operation_control::ExecutionFailure as Failure;

/// 保留调用方运行控制结果的值槽调用返回值。
pub type Result<T, C> = std::result::Result<T, Failure<C>>;

/// 以源码签名核对借用参数，调用同一份配额、形状及安全点实现。
pub fn execute<C>(
    operation: DataOperation,
    arguments: &[&RuntimeValue],
    checkpoint: impl FnMut() -> std::result::Result<(), C>,
) -> Result<RuntimeValue, C> {
    execute_with_capabilities(operation, arguments, 0, checkpoint)
}

/// 为包含文件操作的借读调用提供当前已授权能力。
pub fn execute_with_capabilities<C>(
    operation: DataOperation,
    arguments: &[&RuntimeValue],
    capabilities: u64,
    mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
) -> Result<RuntimeValue, C> {
    if operation.module() == "stdlib.archive" {
        return crate::archive::execute(operation, arguments, capabilities, checkpoint);
    }
    use DataOperation::*;
    use RuntimeValue::{
        Array, Bool, Decimal, Float, Fraction, Int, JsonValue, Lfloat, Lint, RandomState,
        RegexProgram, Str,
    };

    let result = match (operation, arguments) {
        (JsonParse, [Str(text)]) => text.with_str(|s| data::parse(s, &mut checkpoint))??,
        (TomlParse, [Str(text)]) => text.with_str(|s| data::parse_toml(s, &mut checkpoint))??,
        (JsonNewNumber, [Str(text)]) => {
            text.with_str(|s| data::new_number(s, &mut checkpoint))??
        }
        (JsonNewString, [Str(text)]) => {
            text.with_str(|s| data::JsonValue::new_string(s, &mut checkpoint))??
        }
        (JsonNewNull, []) => data::JsonValue::new_null(&mut checkpoint)?,
        (JsonNewBool, [Bool(value)]) => data::JsonValue::new_bool(*value, &mut checkpoint)?,
        (JsonNewArray, []) => data::JsonValue::new_array(&mut checkpoint)?,
        (JsonNewTable, []) => data::JsonValue::new_table(&mut checkpoint)?,
        (JsonStringify, [JsonValue(value)]) => {
            return string(data::stringify(value, &mut checkpoint)?, checkpoint);
        }
        (TomlStringify, [JsonValue(value)]) => {
            return string(data::stringify_toml(value, &mut checkpoint)?, checkpoint);
        }
        (JsonKind, [JsonValue(value)]) => return string(value.kind(&mut checkpoint)?, checkpoint),
        (JsonAsBool, [JsonValue(value)]) => return Ok(Bool(value.as_bool(checkpoint)?)),
        (JsonNumberText, [JsonValue(value)]) => {
            return string(value.number_text(&mut checkpoint)?, checkpoint);
        }
        (JsonAsString, [JsonValue(value)]) => {
            return string(value.as_string(&mut checkpoint)?, checkpoint);
        }
        (JsonArrayLen, [JsonValue(array)]) => return Ok(Int(array.array_len(checkpoint)?)),
        (JsonArrayGet, [JsonValue(array), Int(index)]) => array.array_get(*index, checkpoint)?,
        (JsonArraySet, [JsonValue(array), Int(index), JsonValue(value)]) => {
            array.array_set(*index, value, checkpoint)?
        }
        (JsonArrayPush, [JsonValue(array), JsonValue(value)]) => {
            array.array_push(value, checkpoint)?
        }
        (JsonArrayRemove, [JsonValue(array), Int(index)]) => {
            array.array_remove(*index, checkpoint)?
        }
        (JsonTableLen, [JsonValue(table)]) => return Ok(Int(table.table_len(checkpoint)?)),
        (JsonTableHas, [JsonValue(table), Str(key)]) => {
            return Ok(Bool(key.with_str(|key| table.table_has(key, checkpoint))??));
        }
        (JsonTableGet, [JsonValue(table), Str(key)]) => {
            key.with_str(|key| table.table_get(key, checkpoint))??
        }
        (JsonTableKeyAt, [JsonValue(table), Int(index)]) => {
            return string(table.table_key_at(*index, &mut checkpoint)?, checkpoint);
        }
        (JsonTableSet, [JsonValue(table), Str(key), JsonValue(value)]) => {
            key.with_str(|key| table.table_set(key, value, checkpoint))??
        }
        (JsonTableRemove, [JsonValue(table), Str(key)]) => {
            key.with_str(|key| table.table_remove(key, checkpoint))??
        }
        (JsonEqual, [JsonValue(left), JsonValue(right)]) => {
            return Ok(Bool(left.equal(right, checkpoint)?));
        }
        (DecimalParse, [Str(text)]) => {
            return Ok(Decimal(
                text.with_str(|s| DecimalValue::parse(s, checkpoint))??,
            ));
        }
        (DecimalFromLint, [coefficient @ Lint(_), Int(scale)]) => {
            return Ok(Decimal(DecimalValue::from_lint(
                coefficient,
                *scale,
                checkpoint,
            )?));
        }
        (DecimalFromLfloat, [value @ Lfloat(_)]) => {
            return Ok(Decimal(DecimalValue::from_lfloat(value, checkpoint)?));
        }
        (DecimalToLfloat, [Decimal(value)]) => return Ok(value.to_lfloat(checkpoint)?),
        (DecimalFormat, [Decimal(value)]) => {
            return string(value.format(&mut checkpoint)?, checkpoint);
        }
        (DecimalAdd, [Decimal(left), Decimal(right)]) => {
            return Ok(Decimal(left.add(right, checkpoint)?));
        }
        (DecimalSub, [Decimal(left), Decimal(right)]) => {
            return Ok(Decimal(left.sub(right, checkpoint)?));
        }
        (DecimalMul, [Decimal(left), Decimal(right)]) => {
            return Ok(Decimal(left.mul(right, checkpoint)?));
        }
        (DecimalDiv, [Decimal(left), Decimal(right), Int(precision), Str(rounding)]) => {
            return Ok(Decimal(rounding.with_str(|mode| {
                left.div(right, *precision, mode, checkpoint)
            })??));
        }
        (DecimalRound, [Decimal(value), Int(precision), Str(rounding)]) => {
            return Ok(Decimal(
                rounding.with_str(|mode| value.round(*precision, mode, checkpoint))??,
            ));
        }
        (DecimalQuantize, [Decimal(value), Int(scale), Str(rounding)]) => {
            return Ok(Decimal(
                rounding.with_str(|mode| value.quantize(*scale, mode, checkpoint))??,
            ));
        }
        (DecimalCompare, [Decimal(left), Decimal(right)]) => {
            return Ok(Int(left.compare(right, checkpoint)?));
        }
        (DecimalEqual, [Decimal(left), Decimal(right)]) => {
            return Ok(Bool(left.equal(right, checkpoint)?));
        }
        (DecimalHash, [Decimal(value)]) => return Ok(value.hash(checkpoint)?),
        (FractionsMake, [numerator @ Lint(_), denominator @ Lint(_)]) => {
            return Ok(Fraction(FractionValue::make(
                numerator,
                denominator,
                checkpoint,
            )?));
        }
        (FractionsNumerator, [Fraction(value)]) => return Ok(value.numerator(checkpoint)?),
        (FractionsDenominator, [Fraction(value)]) => return Ok(value.denominator(checkpoint)?),
        (FractionsFormat, [Fraction(value)]) => {
            return string(value.format(&mut checkpoint)?, checkpoint);
        }
        (FractionsAdd, [Fraction(left), Fraction(right)]) => {
            return Ok(Fraction(left.add(right, checkpoint)?));
        }
        (FractionsSub, [Fraction(left), Fraction(right)]) => {
            return Ok(Fraction(left.sub(right, checkpoint)?));
        }
        (FractionsMul, [Fraction(left), Fraction(right)]) => {
            return Ok(Fraction(left.mul(right, checkpoint)?));
        }
        (FractionsDiv, [Fraction(left), Fraction(right)]) => {
            return Ok(Fraction(left.div(right, checkpoint)?));
        }
        (FractionsCompare, [Fraction(left), Fraction(right)]) => {
            return Ok(Int(left.compare(right, checkpoint)?));
        }
        (FractionsFromDecimal, [Decimal(value)]) => {
            return Ok(Fraction(FractionValue::from_decimal(value, checkpoint)?));
        }
        (FractionsToDecimal, [Fraction(value), Int(precision), Str(rounding)]) => {
            return Ok(Decimal(rounding.with_str(|mode| {
                value.to_decimal(*precision, mode, checkpoint)
            })??));
        }
        (FractionsToFloatLossy, [Fraction(value)]) => {
            return Ok(Float(value.to_float_lossy(checkpoint)?));
        }
        (StatisticsMean, [values]) => return Ok(Float(statistics::mean(values, checkpoint)?)),
        (StatisticsMedian, [values]) => return Ok(Float(statistics::median(values, checkpoint)?)),
        (StatisticsVariance, [values, sample]) => {
            return Ok(Float(statistics::variance(values, sample, checkpoint)?));
        }
        (StatisticsStddev, [values, sample]) => {
            return Ok(Float(statistics::stddev(values, sample, checkpoint)?));
        }
        (RandomAlgorithm, []) => return string(random::algorithm(&mut checkpoint)?, checkpoint),
        (RandomSeed, [value @ Lint(_)]) => {
            return Ok(RandomState(random::seed(value, checkpoint)?));
        }
        (RandomNext, [RandomState(state)]) => return Ok(RandomState(state.next(checkpoint)?)),
        (RandomUint64, [RandomState(state)]) => return Ok(state.uint64(checkpoint)?),
        (RandomUnitFloat, [RandomState(state)]) => return Ok(Float(state.unit_float(checkpoint)?)),
        (RegexCompile, [Str(pattern)]) => {
            return Ok(RegexProgram(regex::compile(pattern, checkpoint)?));
        }
        (RegexFind, [RegexProgram(program), Str(text)]) => {
            return Ok(Array(program.find(text, checkpoint)?));
        }
        (RegexIsFullMatch, [RegexProgram(program), Str(text)]) => {
            return Ok(Bool(program.is_full_match(text, checkpoint)?));
        }
        (RegexCaptures, [RegexProgram(program), Str(text)]) => {
            return Ok(Array(program.captures(text, checkpoint)?));
        }
        (RegexReplaceAll, [RegexProgram(program), Str(text), Str(replacement)]) => {
            return Ok(Str(program.replace_all(text, replacement, checkpoint)?));
        }
        (CompressionGzipCompress, [Array(bytes), Int(level)]) => {
            return Ok(Array(compression::gzip_compress(
                bytes, *level, checkpoint,
            )?));
        }
        (CompressionGzipDecompress, [Array(bytes)]) => {
            return Ok(Array(compression::gzip_decompress(bytes, checkpoint)?));
        }
        (CompressionZlibCompress, [Array(bytes), Int(level)]) => {
            return Ok(Array(compression::zlib_compress(
                bytes, *level, checkpoint,
            )?));
        }
        (CompressionZlibDecompress, [Array(bytes)]) => {
            return Ok(Array(compression::zlib_decompress(bytes, checkpoint)?));
        }
        (FmtFormatText, [Str(template), Str(value)]) => {
            return Ok(Str(fmt::format_text(template, value, checkpoint)?));
        }
        (FmtFormatInteger, [Str(template), Int(value)]) => {
            return Ok(Str(fmt::format_integer(template, *value, checkpoint)?));
        }
        (FmtFormatFloat, [Str(template), Float(value)]) => {
            return Ok(Str(fmt::format_float(template, *value, checkpoint)?));
        }
        _ => {
            let expected = operation
                .parameters()
                .iter()
                .map(|(_, ty)| format!("{ty:?}"))
                .collect::<Vec<_>>()
                .join(", ");
            let actual = arguments
                .iter()
                .map(|value| value.type_name())
                .collect::<Vec<_>>()
                .join(", ");
            return Err(RuntimeError::type_mismatch(expected, actual).into());
        }
    };
    Ok(JsonValue(result))
}

/// 在最后一次安全点之后交付已分配的 Runtime 字符串。
fn string<C>(
    text: impl Into<String>,
    mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
) -> Result<RuntimeValue, C> {
    let string = StringHandle::new(text)?;
    checkpoint().map_err(Failure::Interrupted)?;
    Ok(RuntimeValue::Str(string))
}
