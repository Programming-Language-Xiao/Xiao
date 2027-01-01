//! HTTP ABI 值槽、归属、失败原子性与本地宿主效果。

use super::*;
use std::net::{Ipv4Addr, TcpListener};

use xiao_runtime::ArrayHandle;
use xiao_runtime::component_support::native::testing::{enter_scope, output_box_size, owned_value};
use xiao_runtime_abi::{
    XiaoAbiBytes, xiao_runtime_error_code, xiao_runtime_error_take, xiao_runtime_value_copy,
    xiao_runtime_value_release_strong,
};

/// 在本测试二进制中挂接共用的堆故障注入。
#[path = "../../xiao-runtime/src/heap_observation.rs"]
#[allow(dead_code, reason = "HTTP ABI 测试只使用共用堆观察器的单次失败注入")]
pub(crate) mod heap_observation;
use heap_observation::HeapCallScope;

const NET: u64 = xiao_intrinsics::CAPABILITY_NETWORK;
const CLOCK: u64 = xiao_intrinsics::CAPABILITY_CLOCK;
const CRYPTO: u64 = xiao_intrinsics::CAPABILITY_CRYPTO;

/// 当前测试独占的 ABI 拥有槽。
struct Slot(XiaoValue);

impl Slot {
    /// 从公开 Runtime 值构造拥有槽。
    fn owned(value: RuntimeValue) -> Self {
        Self(owned_value(&value).unwrap())
    }

    /// 核对失败没有覆盖原输出。
    fn assert_int(&self, expected: i64) {
        assert_eq!(self.0.tag, XiaoValueTag::Int);
        assert_eq!(unsafe { self.0.payload.i64_value }, expected);
    }
}

impl Drop for Slot {
    /// 测试退出时归还槽内拥有引用。
    fn drop(&mut self) {
        unsafe { xiao_runtime_value_release_strong(&mut self.0) };
    }
}

/// 比对固定的挂起错误码并清除。
fn error(expected: &str) {
    let mut error = Slot(XiaoValue::none());
    let mut code = XiaoAbiBytes {
        ptr: std::ptr::null(),
        len: 0,
    };
    assert_eq!(unsafe { xiao_runtime_error_take(&mut error.0) }, 0);
    assert_eq!(unsafe { xiao_runtime_error_code(&error.0, &mut code) }, 0);
    assert_eq!(
        unsafe { std::slice::from_raw_parts(code.ptr, code.len) },
        expected.as_bytes()
    );
}

#[test]
fn websocket_v1_abi_preflight() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let _scope = enter_scope();
    let mut out = Slot(XiaoValue::int(42));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    listener.set_nonblocking(true).unwrap();
    let url = format!("wss://{}/", listener.local_addr().unwrap());
    let url = Slot::owned(RuntimeValue::new_string(&url).unwrap());
    for (mask, expected) in [
        (NET, "X06-RUNTIME-026"),
        (NET | CRYPTO, "X06-RUNTIME-026"),
        (NET | CLOCK | CRYPTO, "HTTP_INVALID_INPUT"),
    ] {
        assert_ne!(
            unsafe {
                xiao_runtime_abi::websocket_v1::xiao_runtime_http_websocket_v1_connect(
                    &url.0,
                    &XiaoValue::int(1000),
                    &mut out.0,
                    mask,
                )
            },
            0
        );
        error(expected);
        out.assert_int(42);
        assert_eq!(
            listener.accept().unwrap_err().kind(),
            std::io::ErrorKind::WouldBlock
        );
    }
}

#[test]
/// 核对四种标签、线程/请求边界、缺位预检、分配失败及关闭后的别名。
fn b8_3b_http_abi() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let _scope = enter_scope();
    let mut client = Slot(XiaoValue::none());
    let mut output = Slot(XiaoValue::int(42));
    let mut server = Slot(XiaoValue::none());
    let mut alias = Slot(XiaoValue::none());

    assert_eq!(
        unsafe { xiao_runtime_http_client_open(std::ptr::null_mut(), 0) },
        1
    );
    error("X06-RUNTIME-012");
    assert_eq!(
        unsafe { xiao_runtime_http_client_open(&mut client.0, 0) },
        0
    );
    assert_eq!(client.0.tag.raw(), 27);
    assert!(unsafe { native::borrow_value(&client.0) }.is_err());
    let overlap = &raw mut client.0;
    assert_eq!(
        unsafe { xiao_runtime_http_client_close(overlap, overlap, NET) },
        2
    );
    error("X06-RUNTIME-012");

    let address = Slot::owned(RuntimeValue::new_string("").unwrap());
    let reservation = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    let port = XiaoValue::int(i64::from(reservation.local_addr().unwrap().port()));
    drop(reservation);
    assert_eq!(
        unsafe { xiao_runtime_http_server_listen(&address.0, &port, &mut output.0, 0) },
        6
    );
    error("X06-RUNTIME-026");
    output.assert_int(42);
    assert!(
        TcpListener::bind((Ipv4Addr::LOCALHOST, unsafe { port.payload.i64_value }
            as u16))
        .is_ok()
    );
    let method = Slot::owned(RuntimeValue::new_string("GET").unwrap());
    let url = Slot::owned(RuntimeValue::new_string("https://127.0.0.1:1/").unwrap());
    let empty = Slot::owned(RuntimeValue::Array(ArrayHandle::new(Vec::new()).unwrap()));
    let timeout = XiaoValue::int(1000);
    for mask in [0, NET, NET | CLOCK] {
        assert_eq!(
            unsafe {
                xiao_runtime_http_request_tls(
                    &client.0,
                    &method.0,
                    &url.0,
                    &empty.0,
                    &empty.0,
                    &timeout,
                    &mut output.0,
                    mask,
                )
            },
            6
        );
        error("X06-RUNTIME-026");
        output.assert_int(42);
    }
    assert_eq!(
        unsafe {
            xiao_runtime_http_request_tls(
                &client.0,
                &method.0,
                &url.0,
                &empty.0,
                &empty.0,
                &XiaoValue::int(0),
                &mut output.0,
                NET | CLOCK | CRYPTO,
            )
        },
        6
    );
    error("HTTP_INVALID_INPUT");
    output.assert_int(42);

    {
        let heap = HeapCallScope::new();
        heap.fail_once_at_size(output_box_size());
        assert_eq!(
            unsafe { xiao_runtime_http_server_listen(&address.0, &port, &mut output.0, NET) },
            6
        );
        error("X06-RUNTIME-011");
        output.assert_int(42);
    }
    assert_eq!(
        unsafe { xiao_runtime_http_server_listen(&address.0, &port, &mut server.0, NET) },
        0
    );
    assert_eq!(server.0.tag.raw(), 29);
    assert_eq!(
        unsafe { xiao_runtime_value_copy(&server.0, &mut alias.0) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_http_server_port(&alias.0, &mut output.0, 0) },
        0
    );
    output.assert_int(unsafe { port.payload.i64_value });

    let pointer = (&raw const server.0).expose_provenance();
    std::thread::spawn(move || {
        let mut outside = Slot(XiaoValue::int(42));
        let input = std::ptr::with_exposed_provenance::<XiaoValue>(pointer);
        assert_eq!(
            unsafe { xiao_runtime_http_server_port(input, &mut outside.0, 0) },
            6
        );
        error("X06-RUNTIME-010");
        outside.assert_int(42);
    })
    .join()
    .unwrap();
    {
        let _other = enter_scope();
        assert_eq!(
            unsafe { xiao_runtime_http_server_close(&alias.0, &mut output.0, 0) },
            6
        );
        error("X06-RUNTIME-025");
    }
    assert_eq!(
        unsafe { xiao_runtime_http_server_close(&server.0, &mut output.0, NET) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_http_server_close(&alias.0, &mut output.0, NET) },
        0
    );
    assert_eq!(
        unsafe { xiao_runtime_http_server_port(&alias.0, &mut output.0, 0) },
        6
    );
    error("X06-RUNTIME-025");
    assert_eq!(
        unsafe { xiao_runtime_http_client_close(&client.0, &mut output.0, NET) },
        0
    );
}
