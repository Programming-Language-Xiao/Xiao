//! SQLite borrowed-slot declarations shared with the static component.
use super::XiaoValue;

/// Enumerates ABI symbols and argument order for SQLite declarations and definitions.
#[doc(hidden)]
#[macro_export]
macro_rules! sqlite_entries {
    ($emit:ident) => {
        $emit! {
            xiao_runtime_db_sqlite_connect => Connect(path, mode, ms);
            xiao_runtime_db_sqlite_close => Close(conn, ms);
            xiao_runtime_db_sqlite_ping => Ping(conn, ms);
            xiao_runtime_db_sqlite_begin => Begin(conn, ms);
            xiao_runtime_db_sqlite_commit => Commit(tx, ms);
            xiao_runtime_db_sqlite_rollback => Rollback(tx, ms);
            xiao_runtime_db_sqlite_tx_close => TxClose(tx, ms);
            xiao_runtime_db_sqlite_prepare => Prepare(conn, sql, ms);
            xiao_runtime_db_sqlite_tx_prepare => TxPrepare(tx, sql, ms);
            xiao_runtime_db_sqlite_bind_null => BindNull(stmt, pos);
            xiao_runtime_db_sqlite_bind_int => BindInt(stmt, pos, value);
            xiao_runtime_db_sqlite_bind_bool => BindBool(stmt, pos, value);
            xiao_runtime_db_sqlite_bind_float => BindFloat(stmt, pos, value);
            xiao_runtime_db_sqlite_bind_text => BindText(stmt, pos, value);
            xiao_runtime_db_sqlite_bind_bytes => BindBytes(stmt, pos, value);
            xiao_runtime_db_sqlite_query => Query(stmt, ms);
            xiao_runtime_db_sqlite_exec => Exec(stmt, ms);
            xiao_runtime_db_sqlite_rows_affected => RowsAffected(result);
            xiao_runtime_db_sqlite_step => Step(result);
            xiao_runtime_db_sqlite_column_count => ColumnCount(result);
            xiao_runtime_db_sqlite_column_name => ColumnName(result, col);
            xiao_runtime_db_sqlite_kind => Kind(result, col);
            xiao_runtime_db_sqlite_is_null => IsNull(result, col);
            xiao_runtime_db_sqlite_fetch_bool => FetchBool(result, col);
            xiao_runtime_db_sqlite_fetch_int => FetchInt(result, col);
            xiao_runtime_db_sqlite_fetch_float => FetchFloat(result, col);
            xiao_runtime_db_sqlite_fetch_text => FetchText(result, col);
            xiao_runtime_db_sqlite_fetch_bytes => FetchBytes(result, col);
            xiao_runtime_db_sqlite_result_close => ResultClose(result);
            xiao_runtime_db_sqlite_stmt_close => StmtClose(stmt, ms);
            xiao_runtime_db_sqlite_open_memory => OpenMemory(ms);
        }
    };
}

macro_rules! declare {
    ($($symbol:ident => $op:ident($($arg:ident),+);)+) => {
        unsafe extern "C" {
            $(
                /// Borrows live input slots. On success replaces the distinct initialized output.
                pub fn $symbol($($arg: *const XiaoValue,)+ out: *mut XiaoValue, capabilities: u64) -> i32;
            )+
        }
    };
}

sqlite_entries!(declare);
