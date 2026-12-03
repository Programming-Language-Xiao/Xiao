//! B6 借读参数槽和独立拥有输出槽的 ABI 入口。

use super::XiaoValue;

unsafe extern "C" {
    /// 执行 stdlib.regex.compile 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_regex_compile(pattern: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 执行 stdlib.regex.find 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_regex_find(
        program: *const XiaoValue,
        text: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.regex.is_full_match 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_regex_is_full_match(
        program: *const XiaoValue,
        text: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.regex.captures 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_regex_captures(
        program: *const XiaoValue,
        text: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.regex.replace_all 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_regex_replace_all(
        program: *const XiaoValue,
        text: *const XiaoValue,
        replacement: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.compression.gzip_compress 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_compression_gzip_compress(
        bytes: *const XiaoValue,
        level: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.compression.gzip_decompress 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_compression_gzip_decompress(
        bytes: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.compression.zlib_compress 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_compression_zlib_compress(
        bytes: *const XiaoValue,
        level: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.compression.zlib_decompress 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_compression_zlib_decompress(
        bytes: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fmt.format_text 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_fmt_format_text(
        template: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fmt.format_integer 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_fmt_format_integer(
        template: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.fmt.format_float 并发布拥有结果。
    ///
    /// # Safety
    /// 输入槽须有效且对齐，输出槽须已初始化并与输入独立。
    /// 句柄须来自当前 Runtime 线程，调用者保有输入所有权。
    pub fn xiao_runtime_fmt_format_float(
        template: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
}
