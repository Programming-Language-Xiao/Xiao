//! WebSocket v1 扩展沿用 HTTP 组件的借读槽、独立输出及末尾能力掩码。

use super::XiaoValue;

unsafe extern "C" {
    /// 执行 stdlib.websocket.connect。
    ///
    /// # Safety
    /// 所有槽有效且对齐，输入由调用者持有，输出已初始化且独立，句柄仅限本请求、线程。
    pub fn xiao_runtime_http_websocket_v1_connect(
        url: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.websocket.send_text。
    ///
    /// # Safety
    /// 所有槽有效且对齐，输入由调用者持有，输出已初始化且独立，句柄仅限本请求、线程。
    pub fn xiao_runtime_http_websocket_v1_send_text(
        client: *const XiaoValue,
        text: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.websocket.send_binary。
    ///
    /// # Safety
    /// 所有槽有效且对齐，输入由调用者持有，输出已初始化且独立，句柄仅限本请求、线程。
    pub fn xiao_runtime_http_websocket_v1_send_binary(
        client: *const XiaoValue,
        data: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.websocket.ping。
    ///
    /// # Safety
    /// 所有槽有效且对齐，输入由调用者持有，输出已初始化且独立，句柄仅限本请求、线程。
    pub fn xiao_runtime_http_websocket_v1_ping(
        client: *const XiaoValue,
        data: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.websocket.receive。
    ///
    /// # Safety
    /// 所有槽有效且对齐，输入由调用者持有，输出已初始化且独立，句柄仅限本请求、线程。
    pub fn xiao_runtime_http_websocket_v1_receive(
        client: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.websocket.close。
    ///
    /// # Safety
    /// 所有槽有效且对齐，输入由调用者持有，输出已初始化且独立，句柄仅限本请求、线程。
    pub fn xiao_runtime_http_websocket_v1_close(
        client: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
