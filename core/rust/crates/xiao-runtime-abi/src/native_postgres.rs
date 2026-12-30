//! PostgreSQL component ABI. Inputs must be valid and belong to the current request.
use super::XiaoValue;
unsafe extern "C" {
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_connect(
        profile: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_close(
        conn: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_ping(
        conn: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_begin(
        conn: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_commit(
        tx: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_rollback(
        tx: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_tx_close(
        tx: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_prepare(
        conn: *const XiaoValue,
        sql: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_tx_prepare(
        tx: *const XiaoValue,
        sql: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_stmt_close(
        stmt: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_query(
        stmt: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_exec(
        stmt: *const XiaoValue,
        ms: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_abort(
        conn: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_bind_null(
        stmt: *const XiaoValue,
        pos: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_bind_int(
        stmt: *const XiaoValue,
        pos: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_bind_bool(
        stmt: *const XiaoValue,
        pos: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_bind_float(
        stmt: *const XiaoValue,
        pos: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_bind_text(
        stmt: *const XiaoValue,
        pos: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_bind_bytes(
        stmt: *const XiaoValue,
        pos: *const XiaoValue,
        value: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_step(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_row_count(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_rows_affected(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_column_count(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_column_name(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_kind(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_is_null(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_fetch_int(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_fetch_bool(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_fetch_float(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_fetch_text(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_fetch_bytes(
        result: *const XiaoValue,
        col: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
    /// Borrow inputs and replace a distinct initialized output only on success.
    pub fn xiao_runtime_db_postgres_result_close(
        result: *const XiaoValue,
        out: *mut XiaoValue,
        capabilities: u64,
    ) -> i32;
}
