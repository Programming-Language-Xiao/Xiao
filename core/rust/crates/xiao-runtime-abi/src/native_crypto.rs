//! B7 借读值槽。参数按声明顺序，最后为独立拥有槽和本次调用的能力掩码。

use super::XiaoValue;

unsafe extern "C" {
    /// 执行 `stdlib.hash.digest`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_hash_digest(
        algorithm: *const XiaoValue,
        data: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.hash.hex_digest`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_hash_hex_digest(
        algorithm: *const XiaoValue,
        data: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.hmac.sign`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_hmac_sign(
        algorithm: *const XiaoValue,
        key: *const XiaoValue,
        data: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.hmac.verify`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_hmac_verify(
        algorithm: *const XiaoValue,
        key: *const XiaoValue,
        data: *const XiaoValue,
        tag: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.csprng.read`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_csprng_read(
        count: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.csprng.size`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_csprng_size(
        secret: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.csprng.destroy`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_csprng_destroy(
        secret: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.aead.new_key`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_aead_new_key(
        mode: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.aead.seal`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_aead_seal(
        key: *const XiaoValue,
        plaintext: *const XiaoValue,
        ad: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.aead.seal_with_nonce`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_aead_seal_with_nonce(
        key: *const XiaoValue,
        nonce: *const XiaoValue,
        plaintext: *const XiaoValue,
        ad: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.aead.open`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_aead_open(
        key: *const XiaoValue,
        frame: *const XiaoValue,
        ad: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.aead.destroy`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_aead_destroy(
        key: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.client`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_client(
        server_name: *const XiaoValue,
        alpn: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.feed`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_feed(
        session: *const XiaoValue,
        wire: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.take_output`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_take_output(
        session: *const XiaoValue,
        max_bytes: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.write`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_write(
        session: *const XiaoValue,
        data: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.read`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_read(
        session: *const XiaoValue,
        max_bytes: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.eof`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_eof(
        session: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.finish`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_finish(
        session: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.remaining_ms`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_remaining_ms(
        session: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.state`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_state(
        session: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.tls.destroy`，成功时替换拥有结果槽。
    ///
    /// # Safety
    /// 所有输入与输出须有效且对齐，输出须已初始化且与输入独立。
    /// 输入由调用方持有，句柄须属于当前请求和线程。
    pub fn xiao_runtime_tls_destroy(
        session: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
