//! VM 与 C ABI 共用的数据操作适配，输入在调用期间借读。

use xiao_intrinsics::DataOperation;

use crate::{RuntimeError, RuntimeValue, StringHandle, json_value as data};

/// 以源码签名核对借用参数，调用同一份配额、形状及安全点实现。
pub fn execute<C>(
    operation: DataOperation,
    arguments: &[&RuntimeValue],
    mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
) -> data::Result<RuntimeValue, C> {
    use DataOperation::*;
    use RuntimeValue::{Bool, Int, JsonValue, Str};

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
    mut checkpoint: impl FnMut() -> Result<(), C>,
) -> data::Result<RuntimeValue, C> {
    let string = StringHandle::new(text)?;
    checkpoint().map_err(data::Failure::Interrupted)?;
    Ok(RuntimeValue::Str(string))
}
