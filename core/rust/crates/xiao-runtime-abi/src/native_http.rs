//! B8 借读值槽。声明顺序为必填输入、独立拥有输出槽、能力掩码。

use super::XiaoValue;

unsafe extern "C" {
    /// 执行 `stdlib.http.client_open`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_client_open(out: *mut XiaoValue, capabilities: u64) -> i32;
    /// 执行 `stdlib.http.request`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request(
        client: *const XiaoValue,
        method: *const XiaoValue,
        url: *const XiaoValue,
        headers: *const XiaoValue,
        body: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.request_tls`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request_tls(
        client: *const XiaoValue,
        method: *const XiaoValue,
        url: *const XiaoValue,
        headers: *const XiaoValue,
        body: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.client_close`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_client_close(
        client: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.response_status`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_response_status(
        response: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.response_headers`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_response_headers(
        response: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.response_body`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_response_body(
        response: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.response_close`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_response_close(
        response: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.server_listen`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_server_listen(
        address: *const XiaoValue,
        port: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.server_port`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_server_port(
        server: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.server_next`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_server_next(
        server: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.request_method`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request_method(
        request: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.request_target`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request_target(
        request: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.request_path`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request_path(
        request: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.request_headers`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request_headers(
        request: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.request_body`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_request_body(
        request: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.server_reply`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_server_reply(
        request: *const XiaoValue,
        status: *const XiaoValue,
        headers: *const XiaoValue,
        body: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.server_discard`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_server_discard(
        request: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.http.server_close`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 输入和输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，HTTP 句柄须属于当前请求和线程。
    pub fn xiao_runtime_http_server_close(
        server: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
