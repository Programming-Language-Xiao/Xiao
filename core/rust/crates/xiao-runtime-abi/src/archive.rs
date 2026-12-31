//! 归档的借读实参、独立拥有结果槽和文件能力。

use super::XiaoValue;

unsafe extern "C" {
    /// 执行 stdlib.archive.list_bytes，成功后替换输出槽。
    ///
    /// # Safety
    /// 所有槽须有效、对齐且已初始化，输出与输入独立。句柄须属于当前线程。
    pub fn xiao_runtime_archive_list_bytes(
        format: *const XiaoValue,
        archive: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.archive.read_bytes，成功后替换输出槽。
    ///
    /// # Safety
    /// 所有槽须有效、对齐且已初始化，输出与输入独立。句柄须属于当前线程。
    pub fn xiao_runtime_archive_read_bytes(
        format: *const XiaoValue,
        archive: *const XiaoValue,
        name: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.archive.write_bytes，成功后替换输出槽。
    ///
    /// # Safety
    /// 所有槽须有效、对齐且已初始化，输出与输入独立。句柄须属于当前线程。
    pub fn xiao_runtime_archive_write_bytes(
        format: *const XiaoValue,
        entries: *const XiaoValue,
        method: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 执行 stdlib.archive.list_file，成功后替换输出槽。
    ///
    /// # Safety
    /// 所有槽须有效、对齐且已初始化，输出与输入独立。句柄须属于当前线程。
    pub fn xiao_runtime_archive_list_file(
        format: *const XiaoValue,
        archive_path: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.archive.extract_file，成功后替换输出槽。
    ///
    /// # Safety
    /// 所有槽须有效、对齐且已初始化，输出与输入独立。句柄须属于当前线程。
    pub fn xiao_runtime_archive_extract_file(
        format: *const XiaoValue,
        archive_path: *const XiaoValue,
        name: *const XiaoValue,
        destination: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// 执行 stdlib.archive.write_file，成功后替换输出槽。
    ///
    /// # Safety
    /// 所有槽须有效、对齐且已初始化，输出与输入独立。句柄须属于当前线程。
    pub fn xiao_runtime_archive_write_file(
        format: *const XiaoValue,
        entries: *const XiaoValue,
        method: *const XiaoValue,
        destination: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
