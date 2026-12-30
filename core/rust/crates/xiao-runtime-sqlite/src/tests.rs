//! Exercise the shared VM/native boundary against real, local SQLite databases.

use super::*;
use Op::*;
use V::{Bool, Float, Int};
use xiao_runtime::ArrayHandle;

/// Grant only the database capability for in-memory operations.
const DB: u64 = xiao_intrinsics::CAPABILITY_DATABASE;
/// Grant database and filesystem access for file-backed tests.
const FILE: u64 = DB | xiao_intrinsics::CAPABILITY_FILESYSTEM;
/// Default operation timeout for successful test calls.
const MS: V = Int(1000);

/// Construct a runtime string for an intrinsic test argument.
fn s(text: &str) -> V {
    V::new_string(text).unwrap()
}

/// Represent binary input as the integer array expected by the binding intrinsic.
fn bytes(values: &[i64]) -> V {
    V::Array(ArrayHandle::try_new(values.iter().copied().map(Int).collect()).unwrap())
}

/// Invoke a SQLite operation with an explicit grant and preserve its runtime diagnostic.
fn run(ctx: &SqliteContext, op: Op, args: &[&V], mask: u64) -> RuntimeResult<V> {
    ctx.execute(op, args, mask, None, None, || Ok(()))
        .map_err(|e| match e {
            Failure::Runtime(e) => e,
            Failure::Interrupted(()) => panic!("unexpected interruption"),
        })
}

impl SqliteContext {
    /// Invoke an operation under the file-capable grant and require success.
    fn call(&self, op: Op, args: &[&V]) -> V {
        run(self, op, args, FILE).unwrap()
    }

    /// Assert the diagnostic code and ensure the private marker is absent.
    fn reject(&self, op: Op, args: &[&V], code: &str) {
        let error = run(self, op, args, FILE).unwrap_err();
        assert_eq!(error.code(), code, "{error:?}");
        assert!(!format!("{error:?}").contains("private_marker"));
    }

    /// Open an in-memory connection with only the database capability.
    fn memory(&self) -> V {
        run(self, OpenMemory, &[&MS], DB).unwrap()
    }

    /// Prepare SQL on the connection or active transaction represented by the owner handle.
    fn statement(&self, owner: &V, sql: &str) -> V {
        let op = if matches!(owner, V::SqliteTx(_)) {
            TxPrepare
        } else {
            Prepare
        };
        self.call(op, &[owner, &s(sql), &MS])
    }

    /// Execute a write and extract the affected count from its result handle.
    fn exec(&self, owner: &V, sql: &str) -> V {
        let stmt = self.statement(owner, sql);
        let result = self.call(Exec, &[&stmt, &MS]);
        self.reject(Step, &[&result], "DB_STATE");
        self.call(RowsAffected, &[&result])
    }

    /// Query the row count in the test table and read the first result cell.
    fn count(&self, conn: &V) -> V {
        let stmt = self.statement(conn, "SELECT count(*) FROM t");
        let rows = self.call(Query, &[&stmt, &MS]);
        assert_eq!(self.call(Step, &[&rows]), Bool(true));
        self.call(FetchInt, &[&rows, &Int(0)])
    }
}

#[test]
/// Check ordinal result access and verify that snapshots survive their source connection.
fn bound_values_and_detached_results() {
    let ctx = SqliteContext::default();
    let conn = ctx.memory();
    let stmt = ctx.statement(&conn, "SELECT ? AS a, ? AS a, ?, ?, ?, ?;");
    ctx.reject(BindNull, &[&stmt, &Int(0)], "DB_BIND");
    ctx.reject(BindNull, &[&stmt, &Int(7)], "DB_BIND");
    ctx.call(BindNull, &[&stmt, &Int(1)]);
    ctx.reject(BindInt, &[&stmt, &Int(1), &Int(99)], "DB_BIND");
    ctx.reject(Query, &[&stmt, &MS], "DB_BIND");
    ctx.call(BindNull, &[&stmt, &Int(1)]);
    ctx.call(BindBool, &[&stmt, &Int(2), &Bool(true)]);
    ctx.call(BindInt, &[&stmt, &Int(3), &Int(i64::MIN)]);
    ctx.reject(BindFloat, &[&stmt, &Int(4), &Float(f64::NAN)], "DB_TYPE");
    ctx.call(BindFloat, &[&stmt, &Int(4), &Float(1.25)]);
    let value = s("private_marker'); DROP TABLE t; --");
    ctx.reject(BindText, &[&stmt, &Int(5), &s("nul\0text")], "DB_ENCODING");
    ctx.call(BindText, &[&stmt, &Int(5), &value]);
    ctx.reject(BindBytes, &[&stmt, &Int(6), &bytes(&[256])], "DB_TYPE");
    ctx.reject(BindBytes, &[&stmt, &Int(6), &bytes(&[-1])], "DB_TYPE");
    ctx.call(BindBytes, &[&stmt, &Int(6), &bytes(&[0, 255])]);
    let rows = ctx.call(Query, &[&stmt, &MS]);
    ctx.reject(Query, &[&stmt, &MS], "DB_BIND");
    let edge = ctx.statement(&conn, "SELECT ?, ?, ?");
    ctx.call(BindInt, &[&edge, &Int(1), &Int(i64::MAX)]);
    ctx.call(BindText, &[&edge, &Int(2), &s("")]);
    ctx.call(BindBytes, &[&edge, &Int(3), &bytes(&[])]);
    let empty_values = ctx.call(Query, &[&edge, &MS]);
    assert_eq!(ctx.call(Step, &[&empty_values]), Bool(true));
    assert_eq!(ctx.call(FetchInt, &[&empty_values, &Int(0)]), Int(i64::MAX));
    assert_eq!(ctx.call(FetchText, &[&empty_values, &Int(1)]), s(""));
    let V::Array(empty) = ctx.call(FetchBytes, &[&empty_values, &Int(2)]) else {
        panic!("expected a byte array");
    };
    assert!(empty.with_elements(<[_]>::is_empty).unwrap());
    let invalid_text = ctx.statement(&conn, "SELECT CAST(X'80' AS TEXT)");
    ctx.reject(Query, &[&invalid_text, &MS], "DB_ENCODING");
    ctx.call(Close, &[&conn, &MS]);
    ctx.reject(Query, &[&stmt, &MS], "X06-RUNTIME-025");
    ctx.call(StmtClose, &[&stmt, &MS]);
    assert_eq!(ctx.call(ColumnCount, &[&rows]), Int(6));
    for i in [0, 1] {
        assert_eq!(ctx.call(ColumnName, &[&rows, &Int(i)]), s("a"));
    }
    ctx.reject(ColumnName, &[&rows, &Int(-1)], "DB_INDEX");
    ctx.reject(Kind, &[&rows, &Int(0)], "DB_STATE");
    ctx.reject(RowsAffected, &[&rows], "DB_STATE");
    let alias = rows.clone();
    assert_eq!(ctx.call(Step, &[&alias]), Bool(true));
    assert_eq!(ctx.call(IsNull, &[&rows, &Int(0)]), Bool(true));
    ctx.reject(FetchInt, &[&rows, &Int(0)], "DB_TYPE");
    assert_eq!(ctx.call(Kind, &[&rows, &Int(1)]), s("int"));
    assert_eq!(ctx.call(FetchBool, &[&rows, &Int(1)]), Bool(true));
    ctx.reject(FetchBool, &[&rows, &Int(2)], "DB_TYPE");
    assert_eq!(ctx.call(FetchInt, &[&rows, &Int(2)]), Int(i64::MIN));
    assert_eq!(ctx.call(FetchFloat, &[&rows, &Int(3)]), Float(1.25));
    assert_eq!(ctx.call(FetchText, &[&rows, &Int(4)]), value);
    let V::Array(array) = ctx.call(FetchBytes, &[&rows, &Int(5)]) else {
        panic!()
    };
    array
        .with_elements(|v| assert_eq!(v, [Int(0), Int(255)]))
        .unwrap();
    ctx.reject(Kind, &[&rows, &Int(6)], "DB_INDEX");
    for _ in 0..2 {
        assert_eq!(ctx.call(Step, &[&rows]), Bool(false));
    }
    ctx.reject(FetchInt, &[&alias, &Int(2)], "DB_STATE");
    ctx.call(ResultClose, &[&rows]);
    ctx.call(ResultClose, &[&alias]);
    ctx.reject(Step, &[&alias], "X06-RUNTIME-025");
}

#[test]
/// Check isolation between private connections, transaction state and request handle ownership.
fn private_connections_transactions_and_ownership() {
    let ctx = SqliteContext::default();
    let conn = ctx.memory();
    assert_eq!(
        ctx.exec(&conn, "CREATE TABLE t(i INTEGER PRIMARY KEY)"),
        Int(0)
    );
    let second = ctx.memory();
    ctx.reject(Prepare, &[&second, &s("SELECT * FROM t"), &MS], "DB_SQL");
    SqliteContext::default().reject(Ping, &[&conn, &MS], "X06-RUNTIME-025");
    let tx = ctx.call(Begin, &[&conn, &MS]);
    ctx.reject(Begin, &[&conn, &MS], "DB_STATE");
    ctx.reject(Prepare, &[&conn, &s("SELECT 1"), &MS], "DB_STATE");
    assert_eq!(ctx.exec(&tx, "INSERT INTO t VALUES(1)"), Int(1));
    let duplicate = ctx.statement(&tx, "INSERT INTO t VALUES(1)");
    ctx.reject(Exec, &[&duplicate, &MS], "DB_CONSTRAINT");
    drop(duplicate);
    ctx.reject(Commit, &[&tx, &MS], "DB_STATE");
    ctx.call(Rollback, &[&tx, &MS]);
    ctx.call(TxClose, &[&tx, &MS]);
    assert_eq!(ctx.count(&conn), Int(0));
    let tx = ctx.call(Begin, &[&conn, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES(2)");
    drop(tx);
    assert_eq!(ctx.count(&conn), Int(0));
    let tx = ctx.call(Begin, &[&conn, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES(3)");
    ctx.call(Commit, &[&tx, &MS]);
    ctx.reject(Commit, &[&tx, &MS], "DB_STATE");
    assert_eq!(ctx.count(&conn), Int(1));
    let tx = ctx.call(Begin, &[&conn, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES(4)");
    let duplicate = ctx.statement(&tx, "INSERT OR ROLLBACK INTO t VALUES(3)");
    ctx.reject(Exec, &[&duplicate, &MS], "DB_CONSTRAINT");
    ctx.reject(Commit, &[&tx, &MS], "DB_STATE");
    ctx.reject(Exec, &[&duplicate, &MS], "X06-RUNTIME-025");
    assert_eq!(ctx.count(&conn), Int(1));
    let alias = conn.clone();
    ctx.call(Close, &[&conn, &MS]);
    ctx.call(Close, &[&alias, &MS]);
    ctx.reject(Ping, &[&alias, &MS], "X06-RUNTIME-025");
}

#[test]
/// Check that statements outside the allowed SQL subset are rejected without modifying data.
fn reject_sql_before_any_effect() {
    let ctx = SqliteContext::default();
    let conn = ctx.memory();
    ctx.exec(&conn, "CREATE TABLE t(i)");
    for sql in [
        "ATTACH ':memory:' AS db",
        "DETACH main",
        "PRAGMA journal_mode=WAL",
        "SELECT * FROM pragma_table_info('t')",
        "SELECT load_extension('private_marker')",
        "BEGIN",
        "COMMIT",
        "ROLLBACK",
        "VACUUM INTO 'private_marker'",
        "CREATE TEMP TABLE q(x)",
        "CREATE VIRTUAL TABLE q USING fts5(i)",
        "CREATE VIEW v AS SELECT * FROM t",
        "INSERT INTO t VALUES(1); INSERT INTO t VALUES(2)",
        "INSERT INTO t VALUES(1); bad suffix",
        "INSERT INTO t VALUES(3) RETURNING i",
        "SELECT ?1",
        "SELECT :name",
        "SELECT 1 --comment",
        "SELECT * FROM private_marker",
        "SELECT 1\0; SELECT 2",
    ] {
        let error = run(&ctx, Prepare, &[&conn, &s(sql), &MS], DB).expect_err(sql);
        assert!(!format!("{error:?}").contains("private_marker"));
    }
    let stmt = ctx.statement(&conn, "INSERT INTO t VALUES(1)");
    ctx.reject(Query, &[&stmt, &MS], "DB_STATE");
    let query = ctx.statement(&conn, "SELECT ';;;;;;;;;;;;', '?' ;");
    ctx.reject(Exec, &[&query, &MS], "DB_STATE");
    let rows = ctx.call(Query, &[&query, &MS]);
    assert_eq!(ctx.call(Step, &[&rows]), Bool(true));
    assert_eq!(ctx.call(FetchText, &[&rows, &Int(0)]), s(";;;;;;;;;;;;"));
    ctx.reject(
        Prepare,
        &[&conn, &s(&"SELECT 1;".repeat(3000)), &MS],
        "DB_UNSUPPORTED",
    );
    assert_eq!(ctx.count(&conn), Int(0));
}

#[test]
/// Check that a failed multi-row write leaves an enclosing transaction usable and unchanged by that write.
fn a_failed_write_reverts_the_entire_statement_inside_a_transaction() {
    use super::backend::Database;
    use xiao_runtime_db::{Output, Value};

    let budget = Budget {
        deadline: Instant::now() + std::time::Duration::from_secs(3),
        cancel: None,
    };
    let db = Database::open(":memory:", "memory", &budget).unwrap();
    db.internal("CREATE TABLE t(i INTEGER PRIMARY KEY); BEGIN; INSERT INTO t VALUES(1)")
        .unwrap();
    let outcome = db.execute(
        "INSERT OR FAIL INTO t VALUES(2),(1),(3)",
        &[],
        false,
        &budget,
    );
    assert!(matches!(outcome, Err(error) if error.code() == "DB_CONSTRAINT"));
    let Output::Query(mut rows) = db
        .execute("SELECT count(*) FROM t", &[], true, &budget)
        .unwrap()
    else {
        panic!("expected a query result");
    };
    assert!(rows.step());
    assert!(matches!(rows.cell(0), Ok(Value::Int(1))));
    db.rollback().unwrap();
}

#[test]
/// Exercise resource admission, invalid timeouts and operation interruption.
fn resource_caps_and_interrupts() {
    let ctx = SqliteContext::default();
    let conn = ctx.memory();
    ctx.reject(Ping, &[&conn, &Int(0)], "DB_INVALID_INPUT");
    assert!(matches!(
        ctx.execute(Ping, &[&conn, &MS], DB, None, None, || Err(8)),
        Err(Failure::Interrupted(8))
    ));
    let Err(Failure::Runtime(error)) =
        ctx.execute(Ping, &[&conn, &MS], DB, Some(Instant::now()), None, || {
            Ok::<(), ()>(())
        })
    else {
        panic!()
    };
    assert_eq!(error.code(), "DB_TIMEOUT");
    ctx.reject(Prepare, &[&conn, &s(&"x".repeat(65537)), &MS], "DB_LIMIT");
    let statements: Vec<_> = (0..8).map(|_| ctx.statement(&conn, "SELECT ?")).collect();
    ctx.reject(Prepare, &[&conn, &s("SELECT 1"), &MS], "DB_LIMIT");
    ctx.reject(
        BindText,
        &[&statements[0], &Int(1), &s(&"x".repeat(262145))],
        "DB_LIMIT",
    );
    drop(statements);
    ctx.exec(&conn, "CREATE TABLE t(i)");
    ctx.exec(
        &conn,
        "INSERT INTO t VALUES(1),(2),(3),(4),(5),(6),(7),(8),(9),(10),(11)",
    );
    let stmt = ctx.statement(&conn, "SELECT a.i FROM t a, t b, t c");
    ctx.reject(Query, &[&stmt, &MS], "DB_LIMIT");
    let stmt = ctx.statement(
        &conn,
        "SELECT count(*) FROM t a,t b,t c,t d,t e,t f,t g,t h,t i",
    );
    ctx.reject(Query, &[&stmt, &Int(2)], "DB_TIMEOUT");
    assert_eq!(ctx.count(&conn), Int(11));
    let stmt = ctx.statement(&conn, "SELECT 1");
    let results: Vec<_> = (0..8).map(|_| ctx.call(Query, &[&stmt, &MS])).collect();
    ctx.reject(Query, &[&stmt, &MS], "DB_LIMIT");
    drop(results);
    let connections: Vec<_> = (0..7).map(|_| ctx.memory()).collect();
    ctx.reject(Connect, &[&s(":memory:"), &s("memory"), &MS], "DB_LIMIT");
    drop(connections);
    assert_eq!(ctx.call(Ping, &[&conn, &MS]), Bool(true));
}

#[test]
/// Check the row, column and value limits at their acceptance and rejection boundaries.
fn result_row_column_and_byte_boundaries() {
    use xiao_runtime_db::{MAX_COLUMNS, MAX_ROWS, MAX_VALUE};

    let ctx = SqliteContext::default();
    let conn = ctx.memory();
    let column_list = vec!["1"; MAX_COLUMNS].join(", ");
    let stmt = ctx.statement(&conn, &format!("SELECT {column_list}"));
    let rows = ctx.call(Query, &[&stmt, &MS]);
    assert_eq!(ctx.call(ColumnCount, &[&rows]), Int(MAX_COLUMNS as i64));
    ctx.reject(
        Prepare,
        &[&conn, &s(&format!("SELECT {column_list}, 1")), &MS],
        "DB_SQL",
    );

    ctx.exec(&conn, "CREATE TABLE t(i INTEGER PRIMARY KEY)");
    let tuples = (1..=32).map(|i| format!("({i})")).collect::<Vec<_>>();
    ctx.exec(&conn, &format!("INSERT INTO t VALUES {}", tuples.join(",")));
    let stmt = ctx.statement(&conn, "SELECT a.i FROM t a, t b");
    let rows = ctx.call(Query, &[&stmt, &MS]);
    let count = (0..=MAX_ROWS)
        .take_while(|_| ctx.call(Step, &[&rows]) == Bool(true))
        .count();
    assert_eq!(count, MAX_ROWS);

    let value = s(&"x".repeat(MAX_VALUE));
    let under = ctx.statement(&conn, "SELECT ? FROM t WHERE i <= 15");
    let over = ctx.statement(&conn, "SELECT ? FROM t WHERE i <= 16");
    for stmt in [&under, &over] {
        ctx.call(BindText, &[stmt, &Int(1), &value]);
    }
    let rows = ctx.call(Query, &[&under, &MS]);
    assert_eq!(ctx.call(Step, &[&rows]), Bool(true));
    assert_eq!(ctx.call(FetchText, &[&rows, &Int(0)]), value);
    ctx.reject(Query, &[&over, &MS], "DB_LIMIT");
}

#[test]
/// Exercise file policies and lock contention and verify that closing rolls back an active write.
fn file_lock_permissions_and_rollback_on_close() {
    use std::fs;
    let ctx = SqliteContext::default();
    let dir = std::env::temp_dir().join(format!("xiao-sqlite-file-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let file = dir.join("private_marker-测试.db");
    let path = s(file.to_str().unwrap());
    for mode in ["rw", "ro"] {
        ctx.reject(Connect, &[&path, &s(mode), &MS], "DB_OPEN");
    }
    for mask in [0, 1, 0x7f, DB] {
        let e = run(&ctx, Connect, &[&path, &s("create"), &Int(0)], mask).unwrap_err();
        assert_eq!(e.code(), "X06-RUNTIME-026");
        assert!(!format!("{e:?}").contains("private_marker"));
    }
    assert!(!file.exists());
    for path in [
        "",
        "file:private_marker?mode=memory",
        "../private_marker",
        "NUL.db",
        "a\0b",
        "//server/db",
        "db:stream",
    ] {
        ctx.reject(Connect, &[&s(path), &s("create"), &MS], "DB_INVALID_INPUT");
    }
    let first = ctx.call(Connect, &[&path, &s("rwc"), &MS]);
    ctx.exec(&first, "CREATE TABLE t(i)");
    let second = ctx.call(Connect, &[&path, &s("rw"), &MS]);
    let tx = ctx.call(Begin, &[&first, &MS]);
    assert_eq!(ctx.exec(&tx, "INSERT INTO t VALUES(1)"), Int(1));
    let stmt = ctx.statement(&second, "INSERT INTO t VALUES(2)");
    ctx.reject(Exec, &[&stmt, &MS], "DB_BUSY");
    for (op, args) in [
        (Close, [&first, &MS]),
        (TxClose, [&tx, &MS]),
        (Exec, [&stmt, &MS]),
    ] {
        assert_eq!(
            run(&ctx, op, &args, DB).unwrap_err().code(),
            "X06-RUNTIME-026"
        );
    }
    ctx.call(Close, &[&first, &MS]);
    ctx.reject(Commit, &[&tx, &MS], "DB_STATE");
    assert_eq!(ctx.count(&second), Int(0));
    ctx.call(Exec, &[&stmt, &MS]);
    ctx.call(StmtClose, &[&stmt, &MS]);
    let reader = ctx.call(Connect, &[&path, &s("ro"), &MS]);
    let read_tx = ctx.call(Begin, &[&reader, &MS]);
    let read = ctx.statement(&read_tx, "SELECT i FROM t");
    ctx.call(Query, &[&read, &MS]);
    ctx.call(StmtClose, &[&read, &MS]);
    let write_tx = ctx.call(Begin, &[&second, &MS]);
    ctx.exec(&write_tx, "INSERT INTO t VALUES(3)");
    ctx.reject(Commit, &[&write_tx, &MS], "DB_BUSY");
    ctx.call(Rollback, &[&read_tx, &MS]);
    ctx.call(Close, &[&reader, &MS]);
    ctx.call(Commit, &[&write_tx, &MS]);
    ctx.call(Close, &[&second, &MS]);
    let persisted = fs::read(&file).unwrap();
    let ro = ctx.call(Connect, &[&path, &s("ro"), &MS]);
    ctx.reject(Prepare, &[&ro, &s("DELETE FROM t"), &MS], "DB_READ_ONLY");
    assert_eq!(ctx.count(&ro), Int(2));
    let stmt = ctx.statement(&ro, "SELECT i FROM t ORDER BY i");
    let rows = ctx.call(Query, &[&stmt, &MS]);
    ctx.call(Close, &[&ro, &MS]);
    assert_eq!(fs::read(&file).unwrap(), persisted);
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1);
    assert_eq!(run(&ctx, Step, &[&rows], DB).unwrap(), Bool(true));
    assert_eq!(run(&ctx, FetchInt, &[&rows, &Int(0)], DB).unwrap(), Int(2));
    let mut content = fs::read(&file).unwrap();
    content[18..20].fill(2);
    fs::write(&file, &content).unwrap();
    ctx.reject(Connect, &[&path, &s("rw"), &MS], "DB_UNSUPPORTED");
    fs::write(&file, [42u8; 50]).unwrap();
    ctx.reject(Connect, &[&path, &s("ro"), &MS], "DB_CORRUPT");
    fs::remove_file(file).unwrap();
    fs::remove_dir(dir).unwrap();
}

#[test]
/// Check native input borrowing and preservation of the output slot on failure.
fn abi_borrowed_inputs_and_atomic_output() {
    use super::abi::*;
    use xiao_runtime::component_support::native::testing::{
        enter_scope, enter_scope_with_capabilities, owned_value,
    };
    use xiao_runtime_abi::{
        XiaoValue, XiaoValueTag, xiao_runtime_error_take, xiao_runtime_value_copy,
        xiao_runtime_value_release_strong,
    };
    /// Test guard for an initialized ABI value that owns its payload.
    struct Owned(XiaoValue);
    impl Drop for Owned {
        /// Release the value slot and its owned payload when the test guard leaves scope.
        fn drop(&mut self) {
            unsafe { xiao_runtime_value_release_strong(&mut self.0) };
        }
    }
    let _unscoped = enter_scope();
    let path = Owned(owned_value(&s(":memory:")).unwrap());
    let mode = Owned(owned_value(&s("memory")).unwrap());
    let ms = XiaoValue::int(1000);
    let mut conn = Owned(XiaoValue::int(42));
    let mut alias = Owned(XiaoValue::none());
    let mut out = Owned(XiaoValue::none());
    // Slots are initialized, independently owned, and live through every call.
    unsafe {
        assert_eq!(
            xiao_runtime_db_sqlite_open_memory(&ms, &mut conn.0, 1 << 10),
            2
        );
        assert_eq!(xiao_runtime_error_take(&mut out.0), 0);
        assert_eq!(xiao_runtime_db_sqlite_open_memory(&ms, &mut conn.0, DB), 6);
        assert_eq!(xiao_runtime_error_take(&mut out.0), 0);
        assert_eq!(conn.0.payload.i64_value, 42);
    }
    let _scope = enter_scope_with_capabilities(DB);
    let file = std::env::temp_dir().join(format!("xiao-sqlite-abi-{}.db", std::process::id()));
    let file_path = Owned(owned_value(&s(file.to_str().unwrap())).unwrap());
    let create = Owned(owned_value(&s("create")).unwrap());
    unsafe {
        assert_eq!(
            xiao_runtime_db_sqlite_connect(&file_path.0, &create.0, &ms, &mut conn.0, FILE),
            6
        );
        assert_eq!(xiao_runtime_error_take(&mut out.0), 0);
        assert_eq!(conn.0.payload.i64_value, 42);
        assert!(!file.exists());
        assert_eq!(
            xiao_runtime_db_sqlite_connect(&path.0, &mode.0, &ms, &mut conn.0, 0),
            6
        );
        assert_eq!(xiao_runtime_error_take(&mut out.0), 0);
        assert_eq!(conn.0.tag, XiaoValueTag::Int);
        assert_eq!(conn.0.payload.i64_value, 42);
        assert_eq!(
            xiao_runtime_db_sqlite_connect(&path.0, &mode.0, &ms, &mut conn.0, DB),
            0
        );
        assert_eq!(conn.0.tag, XiaoValueTag::SqliteConn);
        let overlap = &raw mut conn.0;
        assert_eq!(xiao_runtime_db_sqlite_close(overlap, &ms, overlap, DB), 2);
        assert_eq!(xiao_runtime_error_take(&mut out.0), 0);
        assert_eq!(xiao_runtime_value_copy(&conn.0, &mut alias.0), 0);
        assert_eq!(xiao_runtime_db_sqlite_ping(&conn.0, &ms, &mut out.0, DB), 0);
        assert_eq!(
            xiao_runtime_db_sqlite_close(&alias.0, &ms, &mut out.0, DB),
            0
        );
        assert_eq!(xiao_runtime_db_sqlite_ping(&conn.0, &ms, &mut out.0, DB), 6);
        assert_eq!(xiao_runtime_error_take(&mut out.0), 0);
        assert_eq!(
            xiao_runtime_db_sqlite_close(&conn.0, &ms, &mut out.0, DB),
            0
        );
    }
}

#[test]
/// Verify the bundled SQLite version and compile-time configuration.
fn bundled_identity() {
    let conn = rusqlite::Connection::open_in_memory().unwrap();
    let source: String = conn
        .query_row("SELECT sqlite_source_id()", [], |row| row.get(0))
        .unwrap();
    assert_eq!(rusqlite::version(), "3.53.2");
    assert_eq!(
        source,
        "2026-06-03 19:12:13 d6e03d8c777cfa2d35e3b60d8ec3e0187f3e9f99d8e2ee9cac695fd6fcdf1a24"
    );
    let mut stmt = conn.prepare("PRAGMA compile_options").unwrap();
    let options = stmt
        .query_map([], |row| row.get::<_, String>(0))
        .unwrap()
        .collect::<rusqlite::Result<Vec<_>>>()
        .unwrap();
    assert!(options.iter().any(|s| s == "THREADSAFE=1"));
    println!("{source}: {options:?}");
}
