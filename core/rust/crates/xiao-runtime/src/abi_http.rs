//! HTTP 原生值槽校验、请求归属与结果交付。

use xiao_intrinsics::{HttpOperation, ValueType, validate_capability_mask};

use super::{
    abi_data::{OutputBox, checkpoint, guarded, invalid_slot, validate_output},
    abi_env::{ENTRY_HTTP, HttpEntry, entry_environment},
    abi_value_validation::validate_structure_checked,
    *,
};
use crate::http_intrinsics::{Failure, HttpContext, HttpHandle};

#[cfg(all(
    test,
    any(
        all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
        all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
        all(target_os = "macos", target_arch = "aarch64"),
    )
))]
#[path = "abi_http_tests.rs"]
/// 值槽、能力与发布失败回归。
mod tests;

/// 先比对全部外层标签，随后才借读非原子载荷。
fn parameter_type(expected: ValueType) -> (XiaoValueTag, &'static str) {
    match expected {
        ValueType::Int => (XiaoValueTag::Int, "int"),
        ValueType::Str => (XiaoValueTag::Str, "str"),
        ValueType::IntArray => (XiaoValueTag::Array, "[int]"),
        ValueType::StrArrayArray => (XiaoValueTag::Array, "[[str]]"),
        ValueType::HttpClient => (XiaoValueTag::HttpClient, "HttpClient"),
        ValueType::HttpResponse => (XiaoValueTag::HttpResponse, "HttpResponse"),
        ValueType::HttpServer => (XiaoValueTag::HttpServer, "HttpServer"),
        ValueType::HttpRequest => (XiaoValueTag::HttpRequest, "HttpRequest"),
        _ => unreachable!("已冻结的 HTTP 形参"),
    }
}

/// HTTP 借读不向通用值转换开放句柄。
unsafe fn borrow_value(input: &XiaoValue) -> Result<RuntimeValue, i32> {
    unsafe { validate_structure_checked(input, false, true) }.map_err(invalid_slot)?;
    let (tag, wrap): (_, fn(HttpHandle) -> RuntimeValue) = match input.tag {
        XiaoValueTag::HttpClient => (RuntimeTypeTag::HttpClient, RuntimeValue::HttpClient),
        XiaoValueTag::HttpResponse => (RuntimeTypeTag::HttpResponse, RuntimeValue::HttpResponse),
        XiaoValueTag::HttpServer => (RuntimeTypeTag::HttpServer, RuntimeValue::HttpServer),
        XiaoValueTag::HttpRequest => (RuntimeTypeTag::HttpRequest, RuntimeValue::HttpRequest),
        _ => return unsafe { value_to_runtime(input) }.map_err(invalid_slot),
    };
    let handle = unsafe { expect_strong(input.payload.handle, tag) }.map_err(invalid_slot)?;
    Ok(wrap(HttpHandle::from_strong_handle(handle)))
}

/// 绑定输入和启动授权，在共享 HTTP 内核的提交点前预留拥有结果槽。
unsafe fn execute<const N: usize>(
    operation: HttpOperation,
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
        let deadline = environment
            .as_deref()
            .and_then(abi_env::NativeEnvironment::deadline);
        let capabilities = capabilities
            & environment
                .as_ref()
                .map_or(u64::MAX, |entry| entry.capabilities);
        let wake = crate::scheduler::current_cancellation_context();
        let owned = RefCell::new(None);
        let context = ENTRY_HTTP.with_borrow_mut(|scope| {
            scope
                .get_or_insert_with(|| HttpEntry {
                    context: Box::new(HttpContext::new(abi_time::current_clock())),
                    check_handlers: |context| {
                        context
                            .downcast_ref::<HttpContext>()
                            .expect("原生 HTTP 请求")
                            .check_handlers()
                    },
                })
                .context
                .downcast_ref::<HttpContext>()
                .expect("原生线程的 HTTP 请求")
                .clone()
        });
        let result = context
            .execute_with_output(
                operation,
                &values.each_ref(),
                capabilities,
                deadline,
                wake.as_ref(),
                || checkpoint(environment.as_deref()),
                Some(&|| {
                    owned.replace(Some(OutputBox::try_new("无法分配 HTTP 值槽结果")?));
                    Ok(())
                }),
            )
            .map_err(|failure| match failure {
                Failure::Runtime(error) => status_from_error(&error),
                Failure::Interrupted(status) => status,
            })?;
        let (tag, handle) = match result {
            RuntimeValue::None => return unsafe { write_value(out, XiaoValue::none()) },
            RuntimeValue::Int(value) => return unsafe { write_value(out, XiaoValue::int(value)) },
            RuntimeValue::Array(value) => (XiaoValueTag::Array, value.into_strong_handle()),
            RuntimeValue::Str(value) => (XiaoValueTag::Str, value.into_strong_handle()),
            RuntimeValue::HttpClient(value) => {
                (XiaoValueTag::HttpClient, value.into_strong_handle())
            }
            RuntimeValue::HttpResponse(value) => {
                (XiaoValueTag::HttpResponse, value.into_strong_handle())
            }
            RuntimeValue::HttpServer(value) => {
                (XiaoValueTag::HttpServer, value.into_strong_handle())
            }
            RuntimeValue::HttpRequest(value) => {
                (XiaoValueTag::HttpRequest, value.into_strong_handle())
            }
            _ => unreachable!("已冻结的 HTTP 返回类型"),
        };
        let value = owned
            .into_inner()
            .expect("内核已预留结果盒子")
            .publish(tag, handle);
        unsafe { write_value(out, value) }
    })
}

/// 为每条冻结操作生成独立的导出符号。
macro_rules! http_abi {
    ($($symbol:ident => $operation:ident($($input:ident),*);)+) => {
        $(
            /// 借读实参，成功时替换调用者持有的结果槽。
            #[unsafe(no_mangle)]
            pub unsafe extern "C" fn $symbol(
                $($input: *const XiaoValue,)*
                out: *mut XiaoValue,
                capabilities: u64,
            ) -> i32 {
                let run = || unsafe { execute(HttpOperation::$operation, [$($input),*], out, capabilities) };
                #[cfg(all(feature = "b8-evidence", any(
                    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
                    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
                    all(target_os = "macos", target_arch = "aarch64")
                )))]
                return crate::http::fixture::with_native_loopback(run);
                #[cfg(not(all(feature = "b8-evidence", any(
                    all(target_os = "windows", target_arch = "x86_64", target_env = "msvc"),
                    all(target_os = "linux", target_arch = "x86_64", target_env = "gnu"),
                    all(target_os = "macos", target_arch = "aarch64")
                ))))]
                run()
            }
        )+
    };
}

http_abi! {
    xiao_runtime_http_client_open => HttpClientOpen();
    xiao_runtime_http_request => HttpRequest(client, method, url, headers, body, timeout_ms);
    xiao_runtime_http_request_tls => HttpRequestTls(client, method, url, headers, body, timeout_ms);
    xiao_runtime_http_client_close => HttpClientClose(client);
    xiao_runtime_http_response_status => HttpResponseStatus(response);
    xiao_runtime_http_response_headers => HttpResponseHeaders(response);
    xiao_runtime_http_response_body => HttpResponseBody(response);
    xiao_runtime_http_response_close => HttpResponseClose(response);
    xiao_runtime_http_server_listen => HttpServerListen(address, port);
    xiao_runtime_http_server_port => HttpServerPort(server);
    xiao_runtime_http_server_next => HttpServerNext(server, timeout_ms);
    xiao_runtime_http_request_method => HttpRequestMethod(request);
    xiao_runtime_http_request_target => HttpRequestTarget(request);
    xiao_runtime_http_request_path => HttpRequestPath(request);
    xiao_runtime_http_request_headers => HttpRequestHeaders(request);
    xiao_runtime_http_request_body => HttpRequestBody(request);
    xiao_runtime_http_server_reply => HttpServerReply(request, status, headers, body);
    xiao_runtime_http_server_discard => HttpServerDiscard(request);
    xiao_runtime_http_server_close => HttpServerClose(server);
}
