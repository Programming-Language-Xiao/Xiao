//! C declarations for the optional MySQL component.
use crate::XiaoValue;

unsafe extern "C" {
    /// Borrow inputs and publish connect only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_connect(
        profile: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish close only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_close(
        conn: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish ping only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_ping(
        conn: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish begin only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_begin(
        conn: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish commit only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_commit(
        tx: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish rollback only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_rollback(
        tx: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish transaction_close only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_transaction_close(
        tx: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish prepare only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_prepare(
        conn: *const XiaoValue,
        sql: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish tx_prepare only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_tx_prepare(
        tx: *const XiaoValue,
        sql: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish statement_close only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_statement_close(
        stmt: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish exec only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_exec(
        stmt: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish query only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_query(
        stmt: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish param_count only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_param_count(
        stmt: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish bind_null only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_bind_null(
        stmt: *const XiaoValue,
        index: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish bind_int only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_bind_int(
        stmt: *const XiaoValue,
        index: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish bind_float only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_bind_float(
        stmt: *const XiaoValue,
        index: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish bind_bool only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_bind_bool(
        stmt: *const XiaoValue,
        index: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish bind_text only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_bind_text(
        stmt: *const XiaoValue,
        index: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish bind_bytes only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_bind_bytes(
        stmt: *const XiaoValue,
        index: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish clear only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_clear(
        stmt: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish result_close only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_result_close(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish row_count only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_row_count(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish column_count only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_column_count(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish column_name only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_column_name(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish column_kind only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_column_kind(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish is_null only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_is_null(
        result: *const XiaoValue,
        row: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish get_int only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_get_int(
        result: *const XiaoValue,
        row: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish get_float only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_get_float(
        result: *const XiaoValue,
        row: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish get_bool only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_get_bool(
        result: *const XiaoValue,
        row: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish get_text only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_get_text(
        result: *const XiaoValue,
        row: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish get_bytes only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_get_bytes(
        result: *const XiaoValue,
        row: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish rows_affected only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_rows_affected(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish insert_id only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_insert_id(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and publish warning_count only on success.
    /// # Safety
    /// Valid, aligned input slots and a distinct initialized output are required.
    pub fn xiao_runtime_mysql_warning_count(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
