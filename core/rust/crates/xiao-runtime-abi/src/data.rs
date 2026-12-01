//! 共享 JSON/TOML 数据操作的 C ABI 声明。

use crate::XiaoValue;

unsafe extern "C" {
    /// 借读 JSON parse 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_parse(text: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON stringify 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_stringify(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON new_null 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_new_null(out: *mut XiaoValue) -> i32;
    /// 借读 JSON new_bool 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_new_bool(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON new_number 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_new_number(text: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON new_string 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_new_string(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON new_array 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_new_array(out: *mut XiaoValue) -> i32;
    /// 借读 JSON new_table 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_new_table(out: *mut XiaoValue) -> i32;
    /// 借读 JSON kind 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_kind(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON as_bool 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_as_bool(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON number_text 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_number_text(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON as_string 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_as_string(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON array_len 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_array_len(array: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON array_get 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_array_get(
        array: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON array_set 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_array_set(
        array: *const XiaoValue,
        index: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON array_push 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_array_push(
        array: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON array_remove 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_array_remove(
        array: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON table_len 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_table_len(table: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 JSON table_has 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_table_has(
        table: *const XiaoValue,
        key: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON table_get 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_table_get(
        table: *const XiaoValue,
        key: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON table_key_at 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_table_key_at(
        table: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON table_set 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_table_set(
        table: *const XiaoValue,
        key: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON table_remove 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_table_remove(
        table: *const XiaoValue,
        key: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 JSON equal 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_equal(
        left: *const XiaoValue,
        right: *const XiaoValue,
        out: *mut XiaoValue,
    ) -> i32;
    /// 借读 TOML parse 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_toml_parse(text: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 TOML stringify 实参并交付拥有结果。
    ///
    /// # Safety
    /// 指针须对齐，输入在调用期间保持存活，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_toml_stringify(value: *const XiaoValue, out: *mut XiaoValue) -> i32;
    /// 借读 UTF-8 字节并解析 JSON。
    ///
    /// # Safety
    /// 非空输入须指向 `len` 个可读字节，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_json_parse_bytes(input: *const u8, len: usize, out: *mut XiaoValue) -> i32;
    /// 借读 UTF-8 字节并解析 TOML。
    ///
    /// # Safety
    /// 非空输入须指向 `len` 个可读字节，输出为独立且已初始化的拥有槽。
    pub fn xiao_runtime_toml_parse_bytes(input: *const u8, len: usize, out: *mut XiaoValue) -> i32;
}
