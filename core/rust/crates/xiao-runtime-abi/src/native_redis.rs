//! Redis 白名单操作：借读输入，成功才替换独立的拥有输出槽。

use super::XiaoValue;

unsafe extern "C" {
    /// 执行 `stdlib.db.redis.connect_local`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_connect_local(
        host: *const XiaoValue,
        port: *const XiaoValue,
        db: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.connect`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_connect(
        profile: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.close`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_close(
        connection: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.ping`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_ping(
        connection: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.command`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_command(
        connection: *const XiaoValue,
        verb: *const XiaoValue,
        args: *const XiaoValue,
        timeout_ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.count`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_count(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.kind`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_kind(
        result: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.fetch_bytes`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_fetch_bytes(
        result: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.fetch_int`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_fetch_int(
        result: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 `stdlib.db.redis.result_close`。
    ///
    /// # Safety
    /// 借读对齐的活值槽，输出须初始化且独立，句柄属于当前线程和请求。
    pub fn xiao_runtime_redis_result_close(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
