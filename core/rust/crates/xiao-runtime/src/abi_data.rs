//! 官方库的借读值槽与 JSON/TOML 字节入口。

use std::mem::MaybeUninit;

use super::{abi_env::entry_environment, abi_value_validation::validate_structure_checked, *};
use crate::{data_intrinsics, json_value};
use xiao_intrinsics::{DataOperation, ValueType};

/// 在共享数据操作的安全点读取原生运行控制。
pub(super) fn checkpoint(entry: Option<&abi_env::NativeEnvironment>) -> Result<(), i32> {
    match entry {
        Some(entry) => entry.checkpoint(),
        None => {
            let status = abi_concurrency::cancellation_status();
            if status == 0 { Ok(()) } else { Err(status) }
        }
    }
}

/// 将数据错误送入既有挂起槽，保留字节和容器边界状态。
fn data_status<T>(result: json_value::Result<T, i32>) -> Result<T, i32> {
    result.map_err(|failure| match failure {
        json_value::Failure::Interrupted(status) => status,
        json_value::Failure::Runtime(error) => runtime_status(&error),
    })
}

/// 保留字节解析专用的 UTF-8 状态。
fn runtime_status(error: &RuntimeError) -> i32 {
    let status = status_from_error(error);
    if error.code() == "DATA_INVALID_UTF8" {
        XiaoAbiStatus::InvalidUtf8.code()
    } else {
        status
    }
}

/// 拒绝非法值槽，保持输出中已有的拥有值。
pub fn invalid_slot(status: i32) -> i32 {
    if status != XiaoAbiStatus::RuntimeError.code() {
        set_pending_runtime_error(RuntimeError::invalid_value("官方库值槽无效"));
    }
    status
}

/// 验证独立输出槽，调用者持有该槽内的旧值。
///
/// # Safety
/// 非空且对齐的输出指针须指向已初始化的值，槽中的句柄须满足 C ABI 的有效性要求。
pub unsafe fn validate_output(out: *mut XiaoValue, require_owner: bool) -> Result<(), i32> {
    if out.is_null() || !out.is_aligned() {
        return Err(invalid_slot(XiaoAbiStatus::Null.code()));
    }
    unsafe { validate_structure_checked(&*out, true, require_owner) }.map_err(invalid_slot)
}

/// 分派借读调用，成功时才用新拥有值覆盖输出。
unsafe fn execute<const N: usize>(
    operation: DataOperation,
    inputs: [*const XiaoValue; N],
    out: *mut XiaoValue,
    capabilities: u64,
) -> i32 {
    let run = || {
        let check_publication = !matches!(operation.module(), "stdlib.json" | "stdlib.toml")
            && !matches!(
                operation,
                DataOperation::ArchiveExtractFile | DataOperation::ArchiveWriteFile
            );
        let native_tools = matches!(
            operation.module(),
            "stdlib.regex" | "stdlib.compression" | "stdlib.fmt" | "stdlib.archive"
        );
        if inputs
            .iter()
            .any(|input| input.is_null() || !input.is_aligned())
        {
            return Err(invalid_slot(XiaoAbiStatus::Null.code()));
        }
        if inputs
            .iter()
            .any(|input| input.addr().abs_diff(out.addr()) < std::mem::size_of::<XiaoValue>())
        {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        unsafe { validate_output(out, native_tools) }?;
        let mut values = std::array::from_fn::<_, N, _>(|_| RuntimeValue::None);
        for ((slot, input), (_, parameter)) in
            values.iter_mut().zip(inputs).zip(operation.parameters())
        {
            let input = unsafe { &*input };
            unsafe { validate_structure_checked(input, false, native_tools) }
                .map_err(invalid_slot)?;
            let (tag, name) = match parameter {
                ValueType::Str => (XiaoValueTag::Str, "str"),
                ValueType::Int => (XiaoValueTag::Int, "int"),
                ValueType::Bool => (XiaoValueTag::Bool, "bool"),
                ValueType::Float => (XiaoValueTag::Float, "float"),
                ValueType::JsonValue => (XiaoValueTag::JsonValue, "json_value"),
                ValueType::Lint => (XiaoValueTag::Lint, "lint"),
                ValueType::Lfloat => (XiaoValueTag::Lfloat, "lfloat"),
                ValueType::FloatArray => (XiaoValueTag::Array, "[float]"),
                ValueType::IntArray => (XiaoValueTag::Array, "[int]"),
                ValueType::StrIntArrayDict => (XiaoValueTag::DictTable, "dict<str, [int]>"),
                ValueType::StrStrDict => (XiaoValueTag::DictTable, "dict<str, str>"),
                ValueType::Decimal => (XiaoValueTag::Decimal, "decimal"),
                ValueType::Fraction => (XiaoValueTag::Fraction, "fraction"),
                ValueType::RandomState => (XiaoValueTag::RandomState, "random_state"),
                ValueType::RegexProgram => (XiaoValueTag::RegexProgram, "regex_program"),
                _ => unreachable!("固定数据形参"),
            };
            if input.tag != tag {
                return Err(status_from_error(&RuntimeError::type_mismatch(
                    name,
                    format!("ABI tag {}", input.tag.raw()),
                )));
            }
            *slot = unsafe { value_to_runtime(input) }.map_err(invalid_slot)?;
        }
        let entry = entry_environment();
        if xiao_intrinsics::validate_capability_mask(capabilities).is_err() {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        let capabilities = entry
            .as_ref()
            .map_or(capabilities, |entry| capabilities & entry.capabilities);
        let result = data_intrinsics::execute_with_capabilities(
            operation,
            &values.each_ref(),
            capabilities,
            || checkpoint(entry.as_deref()),
        )
        .map_err(|failure| match failure {
            data_intrinsics::Failure::Interrupted(status) => status,
            data_intrinsics::Failure::InterruptedWithCleanup(status, cleanup) => {
                PENDING_ERROR.with_borrow_mut(|pending| {
                    match pending.as_mut() {
                        Some(PendingError::Recoverable(primary)) => {
                            primary.push_suppressed(cleanup)
                        }
                        Some(PendingError::Fatal(primary)) => {
                            // Fatal 的错误链使用 FatalError 节点。清理故障保留原诊断身份和参数。
                            let mut diagnostic = FatalError::new(
                                FatalKind::Internal,
                                cleanup.code(),
                                cleanup.message_id(),
                                cleanup.message(),
                            );
                            for (name, value) in cleanup.params() {
                                diagnostic = diagnostic.with_param(name.clone(), value.clone());
                            }
                            primary.push_suppressed(diagnostic);
                        }
                        None => {}
                    }
                });
                status
            }
            data_intrinsics::Failure::Runtime(error) => runtime_status(&error),
            data_intrinsics::Failure::Fatal(error) => {
                set_pending_error(PendingError::Fatal(error));
                XiaoAbiStatus::Fatal.code()
            }
        })?;
        let mut owned = match result {
            RuntimeValue::RegexProgram(value) => {
                boxed_output(XiaoValueTag::RegexProgram, value.into_strong_handle())?
            }
            RuntimeValue::Array(value) if native_tools => {
                boxed_output(XiaoValueTag::Array, value.into_strong_handle())?
            }
            RuntimeValue::Str(value) if native_tools => {
                boxed_output(XiaoValueTag::Str, value.into_strong_handle())?
            }
            RuntimeValue::JsonValue(value) => {
                value_from_owned_handle(XiaoValueTag::JsonValue, value.into_strong_handle())
            }
            RuntimeValue::Decimal(value) => {
                value_from_owned_handle(XiaoValueTag::Decimal, value.into_strong_handle())
            }
            RuntimeValue::Fraction(value) => {
                value_from_owned_handle(XiaoValueTag::Fraction, value.into_strong_handle())
            }
            RuntimeValue::RandomState(value) => {
                value_from_owned_handle(XiaoValueTag::RandomState, value.into_strong_handle())
            }
            value => runtime_to_value(&value)?,
        };
        if check_publication && let Err(interrupted) = checkpoint(entry.as_deref()) {
            release_value_slot(&mut owned);
            return Err(interrupted);
        }
        unsafe { write_value(out, owned) }
    };
    guarded(run)
}

/// 在有状态操作的提交点前预留 C 盒子。
pub struct OutputBox {
    slot: Box<MaybeUninit<AbiStrong>>,
    inners: Vec<StrongHandle>,
}

impl OutputBox {
    /// 可恢复地分配盒子和首个拥有引用。
    pub fn try_new(message: &'static str) -> RuntimeResult<Self> {
        let mut inners = Vec::new();
        inners.try_reserve_exact(1).map_err(|_| {
            RuntimeError::new(
                XiaoErrorKind::Resource,
                crate::ALLOCATION_CODE,
                "runtime.allocation",
                message,
            )
        })?;
        Ok(Self {
            slot: crate::memory::try_boxed_slot()?,
            inners,
        })
    }

    /// 将已拥有的引用直接交给预留的 C 槽。
    pub fn publish(mut self, tag: XiaoValueTag, handle: StrongHandle) -> XiaoValue {
        let object_tag = handle.type_tag();
        self.inners.push(handle);
        self.slot.write(abi_strong(object_tag, self.inners));
        XiaoValue {
            tag,
            payload: XiaoValuePayload {
                handle: Box::into_raw(self.slot).cast(),
            },
        }
    }
}

/// 为有界操作包装拥有的结果，分配失败时原输出槽仍由调用者持有。
fn boxed_output(tag: XiaoValueTag, handle: StrongHandle) -> Result<XiaoValue, i32> {
    Ok(status(OutputBox::try_new("无法分配值槽结果句柄"))?.publish(tag, handle))
}

/// 防止内部 Rust panic 越过 C 边界。
pub fn guarded(run: impl FnOnce() -> Result<(), i32>) -> i32 {
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(run)) {
        Ok(result) => result.map_or_else(|status| status, |()| XiaoAbiStatus::Ok.code()),
        Err(_) => {
            set_pending_error(PendingError::Fatal(FatalError::internal(
                "官方库 C ABI 内部故障",
            )));
            XiaoAbiStatus::Fatal.code()
        }
    }
}

/// 生成各操作的一致 C 调用形状。
macro_rules! data_abi {
    ($($symbol:ident => $operation:ident($($input:ident),*);)+) => {
        $(
            /// 借读数据实参，将结果交付给调用者持有的已初始化值槽。
            ///
            /// # Safety
            /// 输入和输出槽在调用期间须有效、对齐，输出须与输入独立。
            /// 句柄须来自当前 Runtime，借读槽由调用者持有。
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $symbol($($input: *const XiaoValue,)* out: *mut XiaoValue) -> i32 {
                unsafe { execute(DataOperation::$operation, [$($input),*], out, 0) }
            }
        )+
    };
}

/// 生成保持独立输出槽并显式传入文件能力的归档入口。
macro_rules! file_archive_abi {
    ($($symbol:ident => $operation:ident($($input:ident),*);)+) => {
        $(
            /// 借读实参，成功后将拥有结果写入独立输出槽。
            ///
            /// # Safety
            /// 所有槽须有效、对齐且已初始化，输出须独立。句柄须属于当前线程。
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $symbol($($input: *const XiaoValue,)* out: *mut XiaoValue, capabilities: u64) -> i32 {
                unsafe { execute(DataOperation::$operation, [$($input),*], out, capabilities) }
            }
        )+
    };
}

file_archive_abi! {
    xiao_runtime_archive_list_file => ArchiveListFile(format, archive_path);
    xiao_runtime_archive_extract_file => ArchiveExtractFile(format, archive_path, name, destination);
    xiao_runtime_archive_write_file => ArchiveWriteFile(format, entries, method, destination);
}

data_abi! {
    xiao_runtime_archive_list_bytes => ArchiveListBytes(format, archive);
    xiao_runtime_archive_read_bytes => ArchiveReadBytes(format, archive, name);
    xiao_runtime_archive_write_bytes => ArchiveWriteBytes(format, entries, method);
    xiao_runtime_regex_compile => RegexCompile(pattern);
    xiao_runtime_regex_find => RegexFind(program, text);
    xiao_runtime_regex_is_full_match => RegexIsFullMatch(program, text);
    xiao_runtime_regex_captures => RegexCaptures(program, text);
    xiao_runtime_regex_replace_all => RegexReplaceAll(program, text, replacement);
    xiao_runtime_compression_gzip_compress => CompressionGzipCompress(bytes, level);
    xiao_runtime_compression_gzip_decompress => CompressionGzipDecompress(bytes);
    xiao_runtime_compression_zlib_compress => CompressionZlibCompress(bytes, level);
    xiao_runtime_compression_zlib_decompress => CompressionZlibDecompress(bytes);
    xiao_runtime_fmt_format_text => FmtFormatText(template, value);
    xiao_runtime_fmt_format_integer => FmtFormatInteger(template, value);
    xiao_runtime_fmt_format_float => FmtFormatFloat(template, value);
    xiao_runtime_json_parse => JsonParse(text);
    xiao_runtime_json_stringify => JsonStringify(value);
    xiao_runtime_json_new_null => JsonNewNull();
    xiao_runtime_json_new_bool => JsonNewBool(value);
    xiao_runtime_json_new_number => JsonNewNumber(text);
    xiao_runtime_json_new_string => JsonNewString(value);
    xiao_runtime_json_new_array => JsonNewArray();
    xiao_runtime_json_new_table => JsonNewTable();
    xiao_runtime_json_kind => JsonKind(value);
    xiao_runtime_json_as_bool => JsonAsBool(value);
    xiao_runtime_json_number_text => JsonNumberText(value);
    xiao_runtime_json_as_string => JsonAsString(value);
    xiao_runtime_json_array_len => JsonArrayLen(array);
    xiao_runtime_json_array_get => JsonArrayGet(array, index);
    xiao_runtime_json_array_set => JsonArraySet(array, index, value);
    xiao_runtime_json_array_push => JsonArrayPush(array, value);
    xiao_runtime_json_array_remove => JsonArrayRemove(array, index);
    xiao_runtime_json_table_len => JsonTableLen(table);
    xiao_runtime_json_table_has => JsonTableHas(table, key);
    xiao_runtime_json_table_get => JsonTableGet(table, key);
    xiao_runtime_json_table_key_at => JsonTableKeyAt(table, index);
    xiao_runtime_json_table_set => JsonTableSet(table, key, value);
    xiao_runtime_json_table_remove => JsonTableRemove(table, key);
    xiao_runtime_json_equal => JsonEqual(left, right);
    xiao_runtime_toml_parse => TomlParse(text);
    xiao_runtime_toml_stringify => TomlStringify(value);
    xiao_runtime_decimal_parse => DecimalParse(text);
    xiao_runtime_decimal_from_lint => DecimalFromLint(coefficient, scale);
    xiao_runtime_decimal_from_lfloat => DecimalFromLfloat(value);
    xiao_runtime_decimal_to_lfloat => DecimalToLfloat(value);
    xiao_runtime_decimal_format => DecimalFormat(value);
    xiao_runtime_decimal_add => DecimalAdd(left, right);
    xiao_runtime_decimal_sub => DecimalSub(left, right);
    xiao_runtime_decimal_mul => DecimalMul(left, right);
    xiao_runtime_decimal_div => DecimalDiv(left, right, precision, rounding);
    xiao_runtime_decimal_round => DecimalRound(value, precision, rounding);
    xiao_runtime_decimal_quantize => DecimalQuantize(value, scale, rounding);
    xiao_runtime_decimal_compare => DecimalCompare(left, right);
    xiao_runtime_decimal_equal => DecimalEqual(left, right);
    xiao_runtime_decimal_hash => DecimalHash(value);
    xiao_runtime_fractions_make => FractionsMake(numerator, denominator);
    xiao_runtime_fractions_numerator => FractionsNumerator(value);
    xiao_runtime_fractions_denominator => FractionsDenominator(value);
    xiao_runtime_fractions_format => FractionsFormat(value);
    xiao_runtime_fractions_add => FractionsAdd(left, right);
    xiao_runtime_fractions_sub => FractionsSub(left, right);
    xiao_runtime_fractions_mul => FractionsMul(left, right);
    xiao_runtime_fractions_div => FractionsDiv(left, right);
    xiao_runtime_fractions_compare => FractionsCompare(left, right);
    xiao_runtime_fractions_from_decimal => FractionsFromDecimal(value);
    xiao_runtime_fractions_to_decimal => FractionsToDecimal(value, precision, rounding);
    xiao_runtime_fractions_to_float_lossy => FractionsToFloatLossy(value);
    xiao_runtime_statistics_mean => StatisticsMean(values);
    xiao_runtime_statistics_median => StatisticsMedian(values);
    xiao_runtime_statistics_variance => StatisticsVariance(values, sample);
    xiao_runtime_statistics_stddev => StatisticsStddev(values, sample);
    xiao_runtime_random_algorithm => RandomAlgorithm();
    xiao_runtime_random_seed_value => RandomSeed(value);
    xiao_runtime_random_next => RandomNext(state);
    xiao_runtime_random_uint64 => RandomUint64(state);
    xiao_runtime_random_unit_float => RandomUnitFloat(state);
}

/// 借读 UTF-8 字节并将格式解析结果写入独立输出槽。
unsafe fn parse_bytes(input: *const u8, len: usize, out: *mut XiaoValue, toml: bool) -> i32 {
    guarded(|| {
        if len > isize::MAX as usize || (input.is_null() && len != 0) {
            return Err(invalid_slot(XiaoAbiStatus::Null.code()));
        }
        if len != 0 {
            let end = input
                .addr()
                .checked_add(len)
                .ok_or_else(|| invalid_slot(XiaoAbiStatus::Null.code()))?;
            if input.addr() < out.addr().saturating_add(size_of::<XiaoValue>()) && out.addr() < end
            {
                return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
            }
        }
        unsafe { validate_output(out, false) }?;
        let text = if len == 0 {
            &[]
        } else {
            unsafe { std::slice::from_raw_parts(input, len) }
        };
        let entry = entry_environment();
        let control = || checkpoint(entry.as_deref());
        let result = data_status(if toml {
            json_value::parse_toml_bytes(text, control)
        } else {
            json_value::parse_bytes(text, control)
        })?;
        let owned = value_from_owned_handle(XiaoValueTag::JsonValue, result.into_strong_handle());
        unsafe { write_value(out, owned) }
    })
}

/// 借读字节解析 JSON，UTF-8 失败保留结构化字节位置。
///
/// # Safety
/// 非空输入数组在调用期间须可读，输出指向独立的已初始化值槽。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiao_runtime_json_parse_bytes(
    input: *const u8,
    len: usize,
    out: *mut XiaoValue,
) -> i32 {
    unsafe { parse_bytes(input, len, out, false) }
}

/// 借读字节解析 TOML，UTF-8 失败保留结构化字节位置。
///
/// # Safety
/// 非空输入数组在调用期间须可读，输出指向独立的已初始化值槽。
#[unsafe(no_mangle)]
pub unsafe extern "C" fn xiao_runtime_toml_parse_bytes(
    input: *const u8,
    len: usize,
    out: *mut XiaoValue,
) -> i32 {
    unsafe { parse_bytes(input, len, out, true) }
}

#[cfg(test)]
#[path = "abi_data_tests.rs"]
/// 真实 ABI 值槽、失败原子性与跨线程边界。
mod tests;
