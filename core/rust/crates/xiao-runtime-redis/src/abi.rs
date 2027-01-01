//! Native borrow-only inputs and atomic output slot replacement.

use xiao_intrinsics::{KNOWN_CAPABILITY_MASK, RedisOperation, ValueType, validate_capability_mask};
use xiao_runtime::component_support::native::{
    self, OutputBox, guarded, invalid_slot, status_from_error, validate_output, write_value,
};
use xiao_runtime::data_intrinsics::Failure;
use xiao_runtime::{RuntimeError, RuntimeTypeTag, RuntimeValue};
use xiao_runtime_abi::{XiaoAbiStatus, XiaoValue, XiaoValueTag};
use xiao_runtime_db::DbHost;

use crate::{RedisContext, RedisControl};

/// 将 intrinsic 参数类型映射为 ABI 标签和诊断中使用的类型名称。
fn parameter_type(expected: ValueType) -> (XiaoValueTag, &'static str) {
    match expected {
        ValueType::Int => (XiaoValueTag::Int, "int"),
        ValueType::Str => (XiaoValueTag::Str, "str"),
        ValueType::IntArrayArray => (XiaoValueTag::Array, "[[int]]"),
        ValueType::RedisConnection => (XiaoValueTag::RedisConnection, "RedisConnection"),
        ValueType::RedisResult => (XiaoValueTag::RedisResult, "RedisResult"),
        _ => unreachable!("Redis parameter declaration"),
    }
}

/// 校验借用输入和独立输出槽，在当前请求的权限范围内执行操作并发布成功结果。
unsafe fn execute<const N: usize>(
    operation: RedisOperation,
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
                .any(|input| input.addr().abs_diff(out.addr()) < size_of::<XiaoValue>())
        {
            return Err(invalid_slot(XiaoAbiStatus::InvalidArgument.code()));
        }
        // SAFETY: callers supply live slots, and the raw pointers passed the outer checks.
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
        // SAFETY: out is an independent owning slot under the ABI contract.
        unsafe { validate_output(out, true) }?;
        let run = native::Run::current();
        let capabilities = run.scoped_capabilities(capabilities);
        let mut values = std::array::from_fn::<_, N, _>(|_| RuntimeValue::None);
        for (value, input) in values.iter_mut().zip(inputs) {
            // SAFETY: tags and outer slot shape were checked above. The helpers validate ownership.
            *value = unsafe {
                match input.tag {
                    XiaoValueTag::RedisConnection => {
                        native::borrow_handle(input, RuntimeTypeTag::RedisConnection)
                            .map(RuntimeValue::RedisConnection)
                    }
                    XiaoValueTag::RedisResult => {
                        native::borrow_handle(input, RuntimeTypeTag::RedisResult)
                            .map(RuntimeValue::RedisResult)
                    }
                    _ => native::borrow_value(input),
                }
            }?;
        }
        let request = run
            .shared_request(|| {
                Ok(DbHost::global().request(run.scoped_capabilities(KNOWN_CAPABILITY_MASK))?)
            })
            .map_err(|error| status_from_error(&error))?;
        let context =
            native::request_context(|| RedisContext::for_request((*request).clone()), |_| Ok(()));
        let wake = native::current_cancellation();
        let mut owned = None;
        let value = context
            .execute_with_output(
                operation,
                &values.each_ref(),
                capabilities,
                RedisControl {
                    deadline: run.deadline(),
                    wake: wake.as_ref(),
                },
                || run.checkpoint(),
                || {
                    use RedisOperation as Op;
                    if matches!(
                        operation,
                        Op::RedisConnect
                            | Op::RedisConnectLocal
                            | Op::RedisCommand
                            | Op::RedisKind
                            | Op::RedisFetchBytes
                    ) {
                        owned = Some(OutputBox::try_new("无法分配 Redis 值槽结果")?);
                    }
                    Ok(())
                },
            )
            .map_err(|failure| match failure {
                Failure::Runtime(error) => status_from_error(&error),
                Failure::Interrupted(status) => status,
                Failure::InterruptedWithCleanup(status, cause) => {
                    native::suppress_pending(cause);
                    status
                }
                Failure::Fatal(_) => unreachable!("Redis dispatch has no fatal conversion"),
            })?;
        let value = match value {
            RuntimeValue::None => XiaoValue::none(),
            RuntimeValue::Bool(value) => XiaoValue::bool(value),
            RuntimeValue::Int(value) => XiaoValue::int(value),
            value => {
                let (tag, handle) = match value {
                    RuntimeValue::Str(value) => (XiaoValueTag::Str, value.into_strong_handle()),
                    RuntimeValue::Array(value) => (XiaoValueTag::Array, value.into_strong_handle()),
                    RuntimeValue::RedisConnection(value) => {
                        (XiaoValueTag::RedisConnection, value.into_strong_handle())
                    }
                    RuntimeValue::RedisResult(value) => {
                        (XiaoValueTag::RedisResult, value.into_strong_handle())
                    }
                    _ => unreachable!("Redis return declaration"),
                };
                owned
                    .expect("Redis heap output slot was reserved")
                    .publish(tag, handle)
            }
        };
        // SAFETY: out is still the validated independent slot.
        unsafe { write_value(out, value) }
    })
}

macro_rules! redis_abi {
    ($($symbol:ident => $operation:ident($($input:ident),*);)+) => {
        $(
            /// Borrows live arguments and replaces the independent output slot on success.
            ///
            /// # Safety
            /// All arguments and the initialized output slot must satisfy the native value ABI.
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $symbol(
                $($input: *const XiaoValue,)*
                out: *mut XiaoValue,
                capabilities: u64,
            ) -> i32 {
                // SAFETY: the caller supplies the required live native values.
                unsafe { execute(RedisOperation::$operation, [$($input),*], out, capabilities) }
            }
        )+
    };
}

redis_abi! {
    xiao_runtime_redis_connect_local => RedisConnectLocal(host, port, db, timeout_ms);
    xiao_runtime_redis_connect => RedisConnect(profile, timeout_ms);
    xiao_runtime_redis_close => RedisClose(connection);
    xiao_runtime_redis_ping => RedisPing(connection, timeout_ms);
    xiao_runtime_redis_command => RedisCommand(connection, verb, args, timeout_ms);
    xiao_runtime_redis_count => RedisCount(result);
    xiao_runtime_redis_kind => RedisKind(result, index);
    xiao_runtime_redis_fetch_bytes => RedisFetchBytes(result, index);
    xiao_runtime_redis_fetch_int => RedisFetchInt(result, index);
    xiao_runtime_redis_result_close => RedisResultClose(result);
}

#[cfg(test)]
/// 校验原生 ABI 请求权限与输出槽的失败路径。
mod tests {
    use std::ptr;
    use std::rc::Rc;

    use xiao_intrinsics::{
        CAPABILITY_CLOCK, CAPABILITY_CRYPTO, CAPABILITY_DATABASE, CAPABILITY_NETWORK,
    };
    use xiao_runtime_abi::{
        XiaoAbiBytes, xiao_runtime_env_run_injected, xiao_runtime_error_code,
        xiao_runtime_error_take, xiao_runtime_string_new, xiao_runtime_value_release,
        xiao_runtime_value_str_owned,
    };

    use super::*;

    /// 发起 Redis 网络操作所需的完整能力集合。
    const MASK: u64 =
        CAPABILITY_DATABASE | CAPABILITY_NETWORK | CAPABILITY_CLOCK | CAPABILITY_CRYPTO;

    /// 测试持有的已初始化 ABI 值槽，离开作用域时归还其载荷。
    struct Owned(XiaoValue);

    impl Drop for Owned {
        /// 通过 ABI 释放测试值槽持有的载荷。
        fn drop(&mut self) {
            // SAFETY: this test owns the initialized slot.
            unsafe { xiao_runtime_value_release(&mut self.0) };
        }
    }

    /// 构造用于测试未知配置的 ABI 字符串槽。
    fn profile() -> Owned {
        let bytes = b"redis-test-only";
        let mut handle = ptr::null_mut();
        // SAFETY: bytes is readable and the handle slot is initialized to null.
        unsafe {
            assert_eq!(
                xiao_runtime_string_new(
                    XiaoAbiBytes {
                        ptr: bytes.as_ptr(),
                        len: bytes.len()
                    },
                    &mut handle
                ),
                0
            );
            Owned(xiao_runtime_value_str_owned(handle))
        }
    }

    /// 提取当前原生调用失败报告中的机器错误码。
    fn take_error() -> String {
        let mut error = Owned(XiaoValue::none());
        let mut code = XiaoAbiBytes {
            ptr: ptr::null(),
            len: 0,
        };
        // SAFETY: both output slots are writable and error lives while we copy the bytes.
        unsafe {
            assert_eq!(xiao_runtime_error_take(&mut error.0), 0);
            assert_eq!(xiao_runtime_error_code(&error.0, &mut code), 0);
            String::from_utf8_lossy(std::slice::from_raw_parts(code.ptr, code.len)).into_owned()
        }
    }

    /// 尝试按指定能力调用配置连接，并检查失败后输出槽仍保有原值。
    fn error_for_profile(mask: u64) -> String {
        let name = profile();
        let mut output = Owned(XiaoValue::int(42));
        // SAFETY: the live arguments and output are independent initialized slots.
        unsafe {
            assert_ne!(
                xiao_runtime_redis_connect(&name.0, &XiaoValue::int(1000), &mut output.0, mask),
                0
            );
            assert_eq!(output.0.tag, XiaoValueTag::Int);
            assert_eq!(output.0.payload.i64_value, 42);
        }
        take_error()
    }

    /// 验证获得宿主授权后，调用方掩码仍可限制连接操作。
    extern "C" fn authorized_entry() -> i32 {
        std::panic::catch_unwind(|| {
            let other = native::context(|_| Rc::new(73_u32), |_| Ok(()));
            assert_eq!(error_for_profile(MASK), "DB_CONFIG");
            assert_eq!(
                error_for_profile(MASK & !CAPABILITY_DATABASE),
                "X06-RUNTIME-026"
            );
            let input = profile();
            let mut output = profile();
            // SAFETY: both string slots are live and independently owned.
            unsafe {
                let old = output.0.payload.handle;
                assert_ne!(
                    xiao_runtime_redis_connect(
                        &input.0,
                        &XiaoValue::int(1000),
                        &mut output.0,
                        MASK
                    ),
                    0
                );
                assert_eq!(output.0.tag, XiaoValueTag::Str);
                assert_eq!(output.0.payload.handle, old);
            }
            assert_eq!(take_error(), "DB_CONFIG");
            assert!(Rc::ptr_eq(
                &other,
                &native::context(|_| Rc::new(2_u32), |_| Ok(()))
            ));
        })
        .map_or(1, |()| 0)
    }

    /// 在缺少宿主授权的原生请求中验证默认拒绝。
    extern "C" fn ungranted_entry() -> i32 {
        std::panic::catch_unwind(|| assert_eq!(error_for_profile(MASK), "X06-RUNTIME-026"))
            .map_or(1, |()| 0)
    }

    #[test]
    /// 覆盖原生掩码与请求授权取交集，以及失败时的输出槽保留。
    fn native_mask_intersects_request_and_failures_preserve_output() {
        assert_eq!(error_for_profile(MASK), "X06-RUNTIME-026");
        // SAFETY: null with zero length denotes the empty environment snapshot.
        let status =
            unsafe { xiao_runtime_env_run_injected(Some(authorized_entry), ptr::null(), 0, MASK) };
        assert_eq!(status, 0);
        // SAFETY: the entry uses only test-owned slots and an empty environment.
        let status = unsafe {
            xiao_runtime_env_run_injected(
                Some(ungranted_entry),
                ptr::null(),
                0,
                MASK & !CAPABILITY_DATABASE,
            )
        };
        assert_eq!(status, 0);
        assert_eq!(error_for_profile(MASK), "X06-RUNTIME-026");
    }
}
