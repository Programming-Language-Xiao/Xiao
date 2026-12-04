//! B7 借读值槽，沿用 Runtime 的请求归属和结果预留。

use std::mem::MaybeUninit;

use xiao_intrinsics::{CryptoOperation, ValueType, validate_capability_mask};

use super::{
    abi_data::{checkpoint, guarded, invalid_slot, validate_output},
    abi_env::{ENTRY_CRYPTO, entry_environment},
    abi_value_validation::validate_structure_checked,
    *,
};
use crate::crypto_intrinsics::{CryptoHandle, CryptoRequest, Failure};

#[cfg(all(
    test,
    any(
        all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
        all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
        all(target_os = "macos", target_arch = "aarch64"),
    )
))]
#[path = "abi_crypto_tests.rs"]
mod tests;

/// 为有状态操作预留 C 盒子，提交内核结果后只移交所有权。
struct OutputBox {
    slot: Box<MaybeUninit<AbiStrong>>,
    inners: Vec<StrongHandle>,
}

impl OutputBox {
    /// 分配盒子和唯一强引用所需的空间。
    fn try_new() -> RuntimeResult<Self> {
        let mut inners = Vec::new();
        inners.try_reserve_exact(1).map_err(|_| {
            RuntimeError::new(
                XiaoErrorKind::Resource,
                crate::ALLOCATION_CODE,
                "runtime.allocation",
                "无法分配密码值槽结果",
            )
        })?;
        Ok(Self {
            slot: crate::memory::try_boxed_slot()?,
            inners,
        })
    }

    /// 直接写入已预留的盒子，将唯一拥有引用交给 C 槽。
    fn publish(mut self, tag: XiaoValueTag, handle: StrongHandle) -> XiaoValue {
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

/// 声明类型对应的 ABI 标签和固定诊断名称。
fn parameter_type(expected: ValueType) -> (XiaoValueTag, &'static str) {
    match expected {
        ValueType::Int => (XiaoValueTag::Int, "int"),
        ValueType::Str => (XiaoValueTag::Str, "str"),
        ValueType::IntArray => (XiaoValueTag::Array, "int[]"),
        ValueType::Secret => (XiaoValueTag::Secret, "Secret"),
        ValueType::AeadKey => (XiaoValueTag::AeadKey, "AeadKey"),
        ValueType::TlsSession => (XiaoValueTag::TlsSession, "TlsSession"),
        _ => unreachable!("已冻结的密码形参"),
    }
}

/// 仅在密码入口借出句柄，通用值槽转换继续拒绝这些类型。
unsafe fn borrow_value(input: &XiaoValue) -> Result<RuntimeValue, i32> {
    unsafe { validate_structure_checked(input, false, true) }.map_err(invalid_slot)?;
    let (tag, wrap): (_, fn(CryptoHandle) -> RuntimeValue) = match input.tag {
        XiaoValueTag::Secret => (RuntimeTypeTag::Secret, RuntimeValue::Secret),
        XiaoValueTag::AeadKey => (RuntimeTypeTag::AeadKey, RuntimeValue::AeadKey),
        XiaoValueTag::TlsSession => (RuntimeTypeTag::TlsSession, RuntimeValue::TlsSession),
        _ => return unsafe { value_to_runtime(input) }.map_err(invalid_slot),
    };
    let handle = unsafe { expect_strong(input.payload.handle, tag) }.map_err(invalid_slot)?;
    Ok(wrap(CryptoHandle::from_strong_handle(handle)))
}

/// 校验全部输入槽后，按当前请求授予的能力执行一次内核调用。
unsafe fn execute<const N: usize>(
    operation: CryptoOperation,
    inputs: [*const XiaoValue; N],
    out: *mut XiaoValue,
    capabilities: u64,
) -> i32 {
    guarded(|| {
        if inputs
            .iter()
            .any(|input| input.is_null() || !input.is_aligned())
        {
            return Err(invalid_slot(XiaoAbiStatus::Null.code()));
        }
        if validate_capability_mask(capabilities).is_err()
            || inputs
                .iter()
                .any(|input| input.addr().abs_diff(out.addr()) < std::mem::size_of::<XiaoValue>())
        {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        let inputs = inputs.map(|input| unsafe { &*input });
        for (input, &(_, expected)) in inputs.iter().zip(operation.parameters()) {
            if !input.tag.is_known() {
                return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
            }
            let (tag, name) = parameter_type(expected);
            if input.tag != tag {
                return Err(status_from_error(&RuntimeError::type_mismatch(
                    name,
                    "ABI 实参槽",
                )));
            }
        }
        unsafe { validate_output(out, true) }?;
        let mut values = std::array::from_fn::<_, N, _>(|_| RuntimeValue::None);
        for (value, input) in values.iter_mut().zip(inputs) {
            *value = unsafe { borrow_value(input) }?;
        }

        let environment = entry_environment();
        let capabilities = capabilities
            & environment
                .as_ref()
                .map_or(u64::MAX, |entry| entry.capabilities);
        let mut owned = None;
        let result = ENTRY_CRYPTO
            .with_borrow_mut(|scope| {
                let request = scope
                    .get_or_insert_with(|| Box::new(CryptoRequest::default()))
                    .downcast_ref::<CryptoRequest>()
                    .expect("原生线程的密码请求");
                request.execute_with_output(
                    operation,
                    &values.each_ref(),
                    capabilities,
                    abi_time::current_clock,
                    || checkpoint(environment.as_deref()),
                    || {
                        owned = Some(OutputBox::try_new()?);
                        Ok(())
                    },
                )
            })
            .map_err(|failure| match failure {
                Failure::Runtime(error) => status_from_error(&error),
                Failure::Interrupted(status) => status,
            })?;
        let (tag, handle) = match result {
            RuntimeValue::None => return unsafe { write_value(out, XiaoValue::none()) },
            RuntimeValue::Int(value) => return unsafe { write_value(out, XiaoValue::int(value)) },
            RuntimeValue::Bool(value) => {
                return unsafe { write_value(out, XiaoValue::bool(value)) };
            }
            RuntimeValue::Array(value) => (XiaoValueTag::Array, value.into_strong_handle()),
            RuntimeValue::Str(value) => (XiaoValueTag::Str, value.into_strong_handle()),
            RuntimeValue::Secret(value) => (XiaoValueTag::Secret, value.into_strong_handle()),
            RuntimeValue::AeadKey(value) => (XiaoValueTag::AeadKey, value.into_strong_handle()),
            RuntimeValue::TlsSession(value) => {
                (XiaoValueTag::TlsSession, value.into_strong_handle())
            }
            _ => unreachable!("已冻结的密码返回类型"),
        };
        let value = owned.expect("内核已预留结果盒子").publish(tag, handle);
        unsafe { write_value(out, value) }
    })
}

/// 为冻结操作登记独立的 C 符号。
macro_rules! crypto_abi {
    ($($symbol:ident => $operation:ident($($input:ident),+);)+) => {
        $(
            /// 借读实参，成功时发布结果。所有值槽须在本次调用内有效且对齐。
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $symbol(
                $($input: *const XiaoValue,)+
                out: *mut XiaoValue,
                capabilities: u64,
            ) -> i32 {
                unsafe { execute(CryptoOperation::$operation, [$($input),+], out, capabilities) }
            }
        )+
    };
}

crypto_abi! {
    xiao_runtime_hash_digest => HashDigest(algorithm, data);
    xiao_runtime_hash_hex_digest => HashHexDigest(algorithm, data);
    xiao_runtime_hmac_sign => HmacSign(algorithm, key, data);
    xiao_runtime_hmac_verify => HmacVerify(algorithm, key, data, tag);
    xiao_runtime_csprng_read => CsprngRead(count);
    xiao_runtime_csprng_size => CsprngSize(secret);
    xiao_runtime_csprng_destroy => CsprngDestroy(secret);
    xiao_runtime_aead_new_key => AeadNewKey(mode);
    xiao_runtime_aead_seal => AeadSeal(key, plaintext, ad);
    xiao_runtime_aead_seal_with_nonce => AeadSealWithNonce(key, nonce, plaintext, ad);
    xiao_runtime_aead_open => AeadOpen(key, frame, ad);
    xiao_runtime_aead_destroy => AeadDestroy(key);
    xiao_runtime_tls_client => TlsClient(server_name, alpn, timeout_ms);
    xiao_runtime_tls_feed => TlsFeed(session, wire);
    xiao_runtime_tls_take_output => TlsTakeOutput(session, max_bytes);
    xiao_runtime_tls_write => TlsWrite(session, data);
    xiao_runtime_tls_read => TlsRead(session, max_bytes);
    xiao_runtime_tls_eof => TlsEof(session);
    xiao_runtime_tls_finish => TlsFinish(session);
    xiao_runtime_tls_remaining_ms => TlsRemainingMs(session);
    xiao_runtime_tls_state => TlsState(session);
    xiao_runtime_tls_destroy => TlsDestroy(session);
}
