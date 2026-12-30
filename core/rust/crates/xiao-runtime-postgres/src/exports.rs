//! PostgreSQL component symbols.
postgres_abi! {
    xiao_runtime_db_postgres_connect => DbPostgresConnect(profile, ms);
    xiao_runtime_db_postgres_close => DbPostgresClose(conn, ms);
    xiao_runtime_db_postgres_ping => DbPostgresPing(conn, ms);
    xiao_runtime_db_postgres_begin => DbPostgresBegin(conn, ms);
    xiao_runtime_db_postgres_commit => DbPostgresCommit(tx, ms);
    xiao_runtime_db_postgres_rollback => DbPostgresRollback(tx, ms);
    xiao_runtime_db_postgres_tx_close => DbPostgresTxClose(tx, ms);
    xiao_runtime_db_postgres_prepare => DbPostgresPrepare(conn, sql, ms);
    xiao_runtime_db_postgres_tx_prepare => DbPostgresTxPrepare(tx, sql, ms);
    xiao_runtime_db_postgres_stmt_close => DbPostgresStmtClose(stmt, ms);
    xiao_runtime_db_postgres_query => DbPostgresQuery(stmt, ms);
    xiao_runtime_db_postgres_exec => DbPostgresExec(stmt, ms);
    xiao_runtime_db_postgres_abort => DbPostgresAbort(conn);
    xiao_runtime_db_postgres_bind_null => DbPostgresBindNull(stmt, pos);
    xiao_runtime_db_postgres_bind_int => DbPostgresBindInt(stmt, pos, value);
    xiao_runtime_db_postgres_bind_bool => DbPostgresBindBool(stmt, pos, value);
    xiao_runtime_db_postgres_bind_float => DbPostgresBindFloat(stmt, pos, value);
    xiao_runtime_db_postgres_bind_text => DbPostgresBindText(stmt, pos, value);
    xiao_runtime_db_postgres_bind_bytes => DbPostgresBindBytes(stmt, pos, value);
    xiao_runtime_db_postgres_step => DbPostgresStep(result);
    xiao_runtime_db_postgres_row_count => DbPostgresRowCount(result);
    xiao_runtime_db_postgres_rows_affected => DbPostgresRowsAffected(result);
    xiao_runtime_db_postgres_column_count => DbPostgresColumnCount(result);
    xiao_runtime_db_postgres_column_name => DbPostgresColumnName(result, col);
    xiao_runtime_db_postgres_kind => DbPostgresKind(result, col);
    xiao_runtime_db_postgres_is_null => DbPostgresIsNull(result, col);
    xiao_runtime_db_postgres_fetch_int => DbPostgresFetchInt(result, col);
    xiao_runtime_db_postgres_fetch_bool => DbPostgresFetchBool(result, col);
    xiao_runtime_db_postgres_fetch_float => DbPostgresFetchFloat(result, col);
    xiao_runtime_db_postgres_fetch_text => DbPostgresFetchText(result, col);
    xiao_runtime_db_postgres_fetch_bytes => DbPostgresFetchBytes(result, col);
    xiao_runtime_db_postgres_result_close => DbPostgresResultClose(result);
}
