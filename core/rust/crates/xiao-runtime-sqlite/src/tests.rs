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

#[test]
/// Exercise the Rust memory pool through the existing statement, result and transaction handles.
fn memory_pool_returns_a_clean_connection_with_new_handles() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use xiao_runtime_db::PoolStatus;

    let ctx = SqliteContext::with_grant(DB).unwrap();
    let direct = ctx.memory();
    assert_eq!(
        ctx.pool_return(&direct, None, DB, None, None)
            .unwrap_err()
            .code(),
        "DB_STATE"
    );
    ctx.call(Close, &[&direct, &MS]);
    assert_eq!(
        ctx.pool_open("memory", ":memory:", "memory", Some(2), DB)
            .err()
            .unwrap()
            .code(),
        "DB_INVALID_INPUT"
    );
    let pool = ctx
        .pool_open("memory", ":memory:", "memory", None, DB)
        .unwrap();
    let lease = ctx.acquire(&pool, None, DB, None, None).unwrap();
    assert_eq!(
        ctx.acquire(&pool, None, DB, None, None).unwrap_err().code(),
        "DB_POOL_BUSY"
    );
    assert_eq!(
        SqliteContext::default()
            .acquire(&pool, None, DB, None, None)
            .unwrap_err()
            .code(),
        "X06-RUNTIME-025"
    );

    ctx.exec(&lease, "CREATE TABLE t(i INTEGER)");
    ctx.exec(&lease, "INSERT INTO t VALUES (1)");
    let tx = ctx.call(Begin, &[&lease, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES (2)");
    let stmt = ctx.statement(&tx, "SELECT i FROM t ORDER BY i");
    let rows = ctx.call(Query, &[&stmt, &MS]);
    ctx.pool_return(&lease, None, DB, None, None).unwrap();
    ctx.reject(Prepare, &[&lease, &s("SELECT 1"), &MS], "X06-RUNTIME-025");
    ctx.reject(Query, &[&stmt, &MS], "X06-RUNTIME-025");
    ctx.reject(Commit, &[&tx, &MS], "DB_STATE");
    assert_eq!(ctx.call(Step, &[&rows]), Bool(true));
    assert_eq!(ctx.call(FetchInt, &[&rows, &Int(0)]), Int(1));

    let next = ctx.acquire(&pool, None, DB, None, None).unwrap();
    assert_eq!(ctx.count(&next), Int(1));
    ctx.pool_close(&pool, None, DB, None, None).unwrap();
    assert_eq!(pool.status(), PoolStatus::Closed);
    ctx.reject(Ping, &[&next, &MS], "X06-RUNTIME-025");
    assert_eq!(
        ctx.acquire(&pool, None, DB, None, None).unwrap_err().code(),
        "DB_POOL_CLOSED"
    );
}

#[test]
/// Exercise real file locks and the shared per-file quota across distinct access modes.
fn file_pool_applies_mode_lock_and_target_limits() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let dir = std::env::temp_dir().join(format!("xiao-sqlite-pool-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let file = dir.join("database.sqlite");
    let path = file.to_str().unwrap();
    let ctx = SqliteContext::with_grant(FILE).unwrap();
    assert_eq!(
        ctx.pool_open("denied", path, "create", None, DB)
            .err()
            .unwrap()
            .code(),
        "X06-RUNTIME-026"
    );
    let create = ctx
        .pool_open("create", path, "create", Some(2), FILE)
        .unwrap();
    assert!(!file.exists());
    let a = ctx.acquire(&create, None, FILE, None, None).unwrap();
    ctx.exec(&a, "CREATE TABLE t(i INTEGER)");
    let b = ctx.acquire(&create, None, FILE, None, None).unwrap();
    let rw = ctx.pool_open("rw", path, "rw", Some(2), FILE).unwrap();
    let c = ctx.acquire(&rw, None, FILE, None, None).unwrap();
    let ro = ctx.pool_open("ro", path, "ro", Some(2), FILE).unwrap();
    let readonly = ctx.acquire(&ro, None, FILE, None, None).unwrap();
    ctx.reject(Connect, &[&s(path), &s("rw"), &MS], "DB_LIMIT");
    assert_eq!(
        ctx.acquire(&ro, None, FILE, None, None).unwrap_err().code(),
        "DB_LIMIT"
    );
    ctx.reject(
        Prepare,
        &[&readonly, &s("INSERT INTO t VALUES (1)"), &MS],
        "DB_READ_ONLY",
    );
    ctx.pool_close(&ro, None, FILE, None, None).unwrap();

    let tx = ctx.call(Begin, &[&a, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES (1)");
    let write = ctx.statement(&b, "INSERT INTO t VALUES (2)");
    ctx.reject(Exec, &[&write, &MS], "DB_BUSY");
    ctx.call(Close, &[&a, &MS]);
    assert_eq!(ctx.count(&c), Int(0));
    assert_eq!(
        ctx.call(RowsAffected, &[&ctx.call(Exec, &[&write, &MS])]),
        Int(1)
    );
    let next = ctx.acquire(&create, None, FILE, None, None).unwrap();
    assert_eq!(ctx.count(&next), Int(1));
    ctx.pool_close(&create, None, FILE, None, None).unwrap();
    ctx.pool_close(&rw, None, FILE, None, None).unwrap();
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
/// Keep user savepoints inside the explicit transaction while statement cleanup remains automatic.
fn user_savepoints_rollback_and_release_without_leaking_handles() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let ctx = SqliteContext::with_grant(DB).unwrap();
    let conn = ctx.memory();
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");
    let tx = ctx.call(Begin, &[&conn, &MS]);
    let save = ctx.statement(&tx, "SAVEPOINT nested");
    let save_result = ctx.call(Exec, &[&save, &MS]);
    ctx.call(ResultClose, &[&save_result]);
    ctx.call(StmtClose, &[&save, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES (1)");
    let rollback = ctx.statement(&tx, "ROLLBACK TO SAVEPOINT nested");
    let rollback_result = ctx.call(Exec, &[&rollback, &MS]);
    ctx.call(ResultClose, &[&rollback_result]);
    ctx.call(StmtClose, &[&rollback, &MS]);
    ctx.exec(&tx, "INSERT INTO t VALUES (2)");
    let release = ctx.statement(&tx, "RELEASE SAVEPOINT nested");
    let release_result = ctx.call(Exec, &[&release, &MS]);
    ctx.call(ResultClose, &[&release_result]);
    ctx.call(StmtClose, &[&release, &MS]);
    ctx.call(Commit, &[&tx, &MS]);
    assert_eq!(ctx.count(&conn), Int(1));
    ctx.call(Close, &[&conn, &MS]);
}

#[test]
/// Clear savepoint state when SQLite automatically rolls back an active transaction.
fn automatic_transaction_rollback_clears_savepoint_state() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let ctx = SqliteContext::with_grant(DB).unwrap();
    let conn = ctx.memory();
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER UNIQUE)");
    ctx.exec(&conn, "INSERT INTO t VALUES(1)");

    let tx = ctx.call(Begin, &[&conn, &MS]);
    let savepoint = ctx.statement(&tx, "SAVEPOINT nested");
    ctx.call(Exec, &[&savepoint, &MS]);
    ctx.call(StmtClose, &[&savepoint, &MS]);

    let duplicate = ctx.statement(&tx, "INSERT OR ROLLBACK INTO t VALUES(1)");
    ctx.reject(Exec, &[&duplicate, &MS], "DB_CONSTRAINT");

    let next_tx = ctx.call(Begin, &[&conn, &MS]);
    ctx.call(Commit, &[&next_tx, &MS]);
    assert_eq!(ctx.count(&conn), Int(1));
    ctx.call(Close, &[&conn, &MS]);
}

#[test]
/// Enforce explicit-transaction ownership, top-of-stack order and the eight-savepoint cap.
fn savepoints_are_bounded_and_commit_requires_release() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let ctx = SqliteContext::with_grant(DB).unwrap();
    let conn = ctx.memory();
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");
    ctx.reject(Prepare, &[&conn, &s("SAVEPOINT outside"), &MS], "DB_STATE");

    let tx = ctx.call(Begin, &[&conn, &MS]);
    let first = ctx.statement(&tx, "SAVEPOINT first");
    let first_result = ctx.call(Exec, &[&first, &MS]);
    ctx.call(ResultClose, &[&first_result]);
    ctx.call(StmtClose, &[&first, &MS]);
    ctx.reject(Commit, &[&tx, &MS], "DB_STATE");

    let second = ctx.statement(&tx, "SAVEPOINT second");
    let second_result = ctx.call(Exec, &[&second, &MS]);
    ctx.call(ResultClose, &[&second_result]);
    ctx.call(StmtClose, &[&second, &MS]);
    let wrong_release = ctx.statement(&tx, "RELEASE SAVEPOINT first");
    ctx.reject(Exec, &[&wrong_release, &MS], "DB_STATE");
    ctx.call(StmtClose, &[&wrong_release, &MS]);

    for index in 0..6 {
        let sql = format!("SAVEPOINT extra{index}");
        let stmt = ctx.statement(&tx, &sql);
        let result = ctx.call(Exec, &[&stmt, &MS]);
        ctx.call(ResultClose, &[&result]);
        ctx.call(StmtClose, &[&stmt, &MS]);
    }
    let over = ctx.statement(&tx, "SAVEPOINT over");
    ctx.reject(Exec, &[&over, &MS], "DB_LIMIT");
    ctx.call(StmtClose, &[&over, &MS]);
    ctx.call(Rollback, &[&tx, &MS]);
    ctx.call(Close, &[&conn, &MS]);
}

#[test]
/// Aliases share a file identity and a create pool cannot recreate a pinned target.
fn file_pool_stays_pinned_after_a_path_replacement() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let dir = std::env::temp_dir().join(format!("xiao-sqlite-pin-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("original.sqlite");
    let moved = dir.join("moved.sqlite");
    let path = file.to_str().unwrap();
    let request = DbHost::global().request(FILE).unwrap();
    let ctx = SqliteContext::for_request(request.clone());
    let leases = SqliteContext::for_request(request);
    let pool = ctx
        .pool_open("pinned", path, "create", Some(4), FILE)
        .unwrap();
    let first = leases.acquire(&pool, None, FILE, None, None).unwrap();
    leases.exec(&first, "CREATE TABLE t(i)");
    let others: Vec<_> = (0..3)
        .map(|_| leases.acquire(&pool, None, FILE, None, None).unwrap())
        .collect();
    let alias = format!("{}/./original.sqlite", dir.display());
    ctx.reject(Connect, &[&s(&alias), &s("ro"), &MS], "DB_LIMIT");
    drop(leases);
    drop(others);
    drop(first);
    std::fs::rename(&file, moved).unwrap();
    assert_eq!(
        ctx.acquire(&pool, None, FILE, None, None)
            .unwrap_err()
            .code(),
        "DB_OPEN"
    );
    assert!(!file.exists());
    std::fs::File::create(&file).unwrap();
    assert_eq!(
        ctx.acquire(&pool, None, FILE, None, None)
            .unwrap_err()
            .code(),
        "DB_TARGET_DENIED"
    );
    assert_eq!(std::fs::metadata(&file).unwrap().len(), 0);
    ctx.pool_close(&pool, None, FILE, None, None).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
/// Bound a real peer lease wait and verify task cancellation and successful reuse on the same proxy.
fn sqlite_proxy_wait_respects_timeout_and_cancel() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let request = xiao_runtime_db::DbHost::global().request(DB).unwrap();
    let ctx = SqliteContext::for_request(request.clone());
    let pool = ctx
        .pool_open("memory", ":memory:", "memory", None, DB)
        .unwrap();
    let held = ctx.acquire(&pool, None, DB, None, None).unwrap();
    std::thread::scope(|scope| {
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let (released_tx, released_rx) = std::sync::mpsc::channel();
        let peer = scope.spawn(move || {
            let ctx = SqliteContext::for_request(request);
            let proxy = ctx.pool_attach("memory", DB).unwrap();
            assert_eq!(
                ctx.acquire_proxy(&proxy, Some(20), DB, None, None)
                    .unwrap_err()
                    .code(),
                "DB_POOL_TIMEOUT"
            );
            let cancel = RuntimeCancellation::default();
            cancel.cancel();
            assert_eq!(
                ctx.acquire_proxy(&proxy, None, DB, None, Some(cancel))
                    .unwrap_err()
                    .code(),
                "X06-RUNTIME-027"
            );
            ready_tx.send(()).unwrap();
            released_rx
                .recv_timeout(std::time::Duration::from_secs(2))
                .unwrap();
            let lease = ctx.acquire_proxy(&proxy, None, DB, None, None).unwrap();
            assert_eq!(ctx.call(Ping, &[&lease, &MS]), Bool(true));
            ctx.call(Close, &[&lease, &MS]);
        });
        ready_rx
            .recv_timeout(std::time::Duration::from_secs(3))
            .unwrap();
        ctx.call(Close, &[&held, &MS]);
        released_tx.send(()).unwrap();
        peer.join().unwrap();
    });
    ctx.pool_close(&pool, None, DB, None, None).unwrap();
}

#[test]
/// Keep SQLite pool waiters in FIFO order when the head cancellation retires its ticket.
fn sqlite_pool_cancelled_head_preserves_fifo() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let request = DbHost::global().request(DB).unwrap();
    let owner = SqliteContext::for_request(request.clone());
    let pool = owner
        .pool_open("fifo", ":memory:", "memory", None, DB)
        .unwrap();
    let held = owner.acquire(&pool, None, DB, None, None).unwrap();
    let cancel = RuntimeCancellation::default();
    let (completed, results) = channel();

    std::thread::scope(|scope| {
        for id in 0..3 {
            let request = request.clone();
            let cancel = cancel.clone();
            let completed = completed.clone();
            scope.spawn(move || {
                let context = SqliteContext::for_request(request);
                let proxy = context.pool_attach("fifo", DB).unwrap();
                let result = context.acquire_proxy(
                    &proxy,
                    Some(1000),
                    DB,
                    None,
                    (id == 0).then_some(cancel),
                );
                match result {
                    Ok(conn) => {
                        context.pool_return(&conn, None, DB, None, None).unwrap();
                        completed.send((id, None)).unwrap();
                    }
                    Err(error) => completed.send((id, Some(error.code().to_owned()))).unwrap(),
                }
            });
            std::thread::sleep(Duration::from_millis(15));
        }

        cancel.cancel();
        assert_eq!(
            results.recv_timeout(Duration::from_secs(2)).unwrap(),
            (0, Some("X06-RUNTIME-027".to_owned()))
        );
        owner.pool_return(&held, None, DB, None, None).unwrap();
        assert_eq!(results.recv_timeout(Duration::from_secs(2)).unwrap().0, 1);
        assert_eq!(results.recv_timeout(Duration::from_secs(2)).unwrap().0, 2);
    });

    owner.pool_close(&pool, None, DB, None, None).unwrap();
}

#[test]
/// Drain an actual busy SQLite operation and verify retirement before the worker exits.
fn draining_a_file_pool_interrupts_an_inflight_lock_wait() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let dir = std::env::temp_dir().join(format!("xiao-sqlite-drain-{}", std::process::id()));
    std::fs::create_dir(&dir).unwrap();
    let file = dir.join("main.sqlite");
    let blocker = rusqlite::Connection::open(&file).unwrap();
    blocker.execute_batch("CREATE TABLE t(i);").unwrap();
    let request = DbHost::global().request(FILE).unwrap();
    let owner = SqliteContext::for_request(request.clone());
    let pool = owner
        .pool_open("drain", file.to_str().unwrap(), "rw", None, FILE)
        .unwrap();
    let timeout = Duration::from_secs(3);
    let (prepared, prepared_rx) = channel();
    let (start, start_rx) = channel();
    let (entered, entered_rx) = channel();

    std::thread::scope(|scope| {
        let worker = scope.spawn(move || {
            let ctx = SqliteContext::for_request(request);
            let proxy = ctx.pool_attach("drain", FILE).unwrap();
            let conn = ctx.acquire_proxy(&proxy, None, FILE, None, None).unwrap();
            let stmt = ctx.statement(&conn, "SELECT i FROM t");
            backend::BUSY_ENTERED.replace(Some(entered));
            prepared.send(()).unwrap();
            start_rx.recv_timeout(timeout).unwrap();
            ctx.reject(Query, &[&stmt, &MS], "DB_POOL_CLOSED");
            ctx.reject(Ping, &[&conn, &MS], "X06-RUNTIME-025");
        });
        prepared_rx.recv_timeout(timeout).unwrap();
        blocker.execute_batch("BEGIN EXCLUSIVE").unwrap();
        start.send(()).unwrap();
        entered_rx.recv_timeout(timeout).unwrap();
        let closed = owner.pool_close(&pool, Some(10), FILE, None, None);
        assert_eq!(closed.unwrap_err().code(), "DB_CLOSE_TIMEOUT");
        worker.join().unwrap();
        assert_eq!(pool.status(), xiao_runtime_db::PoolStatus::Closed);
        blocker.execute_batch("ROLLBACK").unwrap();
    });
    drop(blocker);
    std::fs::remove_file(file).unwrap();
    std::fs::remove_dir(dir).unwrap();
}

#[test]
/// Keep the root error across acquisition and close, and retire the creator's connection.
fn pool_root_deadline_precedes_task_cancellation_and_retires_leases() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let ctx = SqliteContext::with_grant(DB).unwrap();
    let pool = ctx
        .pool_open("root", ":memory:", "memory", None, DB)
        .unwrap();
    let lease = ctx.acquire(&pool, None, DB, None, None).unwrap();
    let cancel = RuntimeCancellation::default();
    cancel.cancel();
    let root = Some(Instant::now());
    assert_eq!(
        ctx.acquire(&pool, Some(0), DB, root, Some(cancel.clone()))
            .unwrap_err()
            .code(),
        "X09-DRIVER-002"
    );
    assert_eq!(
        ctx.pool_close(&pool, Some(0), DB, root, Some(cancel))
            .unwrap_err()
            .code(),
        "X09-DRIVER-002"
    );
    assert_eq!(pool.status(), xiao_runtime_db::PoolStatus::Closed);
    ctx.reject(Ping, &[&lease, &MS], "X06-RUNTIME-025");
}

#[test]
/// Verify that a timed, authorized pool close can be followed by reuse of the pool name.
fn pool_generation_changes_without_rebinding_an_old_proxy() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let ctx = SqliteContext::with_grant(DB).unwrap();
    let first = ctx
        .pool_open("same", ":memory:", "memory", None, DB)
        .unwrap();
    let old = ctx.pool_attach("same", DB).unwrap();
    ctx.pool_close(&first, None, DB, None, None).unwrap();
    let second = ctx
        .pool_open("same", ":memory:", "memory", None, DB)
        .unwrap();
    assert_eq!(
        ctx.acquire_proxy(&old, None, DB, None, None)
            .unwrap_err()
            .code(),
        "DB_POOL_CLOSED"
    );
    let fresh = ctx.pool_attach("same", DB).unwrap();
    let lease = ctx.acquire_proxy(&fresh, None, DB, None, None).unwrap();
    ctx.pool_close(&second, None, DB, None, None).unwrap();
    ctx.reject(Ping, &[&lease, &MS], "X06-RUNTIME-025");
}

#[test]
/// Demonstrate that result and binding allocation share a byte budget and fail before publication.
fn materialization_uses_the_request_memory_budget() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use xiao_runtime_db::{DbHost, Driver, MAX_VALUE, REQUEST_MEMORY};

    let request = DbHost::global().request(DB).unwrap();
    let ctx = SqliteContext::for_request(request.clone());
    let conn = ctx.memory();
    let stmt = ctx.statement(&conn, "SELECT ? AS payload");
    let value = s(&"x".repeat(MAX_VALUE));
    let mut pressure = request.memory(Driver::Sqlite);
    pressure.grow(REQUEST_MEMORY - 128 * 1024).unwrap();
    ctx.reject(BindText, &[&stmt, &Int(1), &value], "DB_LIMIT");
    drop(pressure);
    ctx.call(BindText, &[&stmt, &Int(1), &value]);
    let mut pressure = request.memory(Driver::Sqlite);
    pressure
        .grow(REQUEST_MEMORY - MAX_VALUE - 128 * 1024)
        .unwrap();
    ctx.reject(Query, &[&stmt, &MS], "DB_LIMIT");
    drop(pressure);
    ctx.call(BindText, &[&stmt, &Int(1), &value]);
    let rows = ctx.call(Query, &[&stmt, &MS]);
    assert_eq!(ctx.call(Step, &[&rows]), Bool(true));
    assert_eq!(ctx.call(FetchText, &[&rows, &Int(0)]), value);
}

#[test]
/// Repeatedly create and retire transaction, statement and result state within one request.
fn repeated_operations_release_the_sqlite_request_budget() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use xiao_runtime_db::{DbHost, Driver, REQUEST_MEMORY};

    let request = DbHost::global().request(DB).unwrap();
    let ctx = SqliteContext::for_request(request.clone());
    let conn = ctx.memory();
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");

    for value in 0..512 {
        let tx = ctx.call(Begin, &[&conn, &MS]);
        let write = ctx.statement(&tx, "INSERT INTO t VALUES (?)");
        ctx.call(BindInt, &[&write, &Int(1), &Int(value)]);
        let result = ctx.call(Exec, &[&write, &MS]);
        assert_eq!(ctx.call(RowsAffected, &[&result]), Int(1));
        ctx.call(ResultClose, &[&result]);
        ctx.call(StmtClose, &[&write, &MS]);
        ctx.call(Rollback, &[&tx, &MS]);
    }
    assert_eq!(ctx.count(&conn), Int(0));
    ctx.call(Close, &[&conn, &MS]);
    drop(ctx);

    let mut available = request.memory(Driver::Sqlite);
    available.grow(REQUEST_MEMORY).unwrap();
}

#[test]
/// Inject errors at the file header, journal write and commit's journal deletion.
fn sqlite_vfs_failures_evict_only_the_affected_connection() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use super::test_vfs::{self, Failure};
    use std::time::{SystemTime, UNIX_EPOCH};
    use xiao_runtime_db::{Driver, REQUEST_MEMORY};

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "xiao-sqlite-vfs-faults-{}-{nonce}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("private_marker.sqlite");
    let filename = s(path.to_str().unwrap());
    let request = DbHost::global().request(FILE).unwrap();
    let ctx = SqliteContext::for_request(request.clone());
    let conn = ctx.call(Connect, &[&filename, &s("create"), &MS]);
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");
    ctx.exec(&conn, "INSERT INTO t VALUES(1)");
    ctx.call(Close, &[&conn, &MS]);

    let (_, short_read) = test_vfs::with_vfs(|| {
        test_vfs::inject(Failure::ShortRead, || {
            ctx.reject(Connect, &[&filename, &s("rw"), &MS], "DB_IO");
        })
    });
    assert!(short_read);

    let pool = ctx
        .pool_open("faults", path.to_str().unwrap(), "rw", Some(1), FILE)
        .unwrap();
    let lease = test_vfs::with_vfs(|| ctx.acquire(&pool, None, FILE, None, None).unwrap());
    let write = ctx.statement(&lease, "UPDATE t SET i = 2");
    let (failure, wrote) = test_vfs::inject(Failure::Write, || {
        run(&ctx, Exec, &[&write, &MS], FILE).unwrap_err()
    });
    assert!(wrote);
    assert_eq!(failure.code(), "DB_IO");
    assert!(!format!("{failure:?}").contains("private_marker"));
    ctx.reject(Ping, &[&lease, &MS], "X06-RUNTIME-025");

    let lease = test_vfs::with_vfs(|| ctx.acquire(&pool, None, FILE, None, None).unwrap());
    let before = ctx.statement(&lease, "SELECT i FROM t");
    let rows = ctx.call(Query, &[&before, &MS]);
    assert_eq!(ctx.call(Step, &[&rows]), Bool(true));
    assert_eq!(ctx.call(FetchInt, &[&rows, &Int(0)]), Int(1));
    ctx.call(ResultClose, &[&rows]);
    ctx.call(StmtClose, &[&before, &MS]);

    let tx = ctx.call(Begin, &[&lease, &MS]);
    ctx.exec(&tx, "UPDATE t SET i = 3");
    let (failure, deleted) = test_vfs::inject(Failure::Delete, || {
        run(&ctx, Commit, &[&tx, &MS], FILE).unwrap_err()
    });
    assert!(deleted);
    assert_eq!(failure.code(), "DB_OUTCOME_UNKNOWN");
    assert!(
        failure
            .suppressed()
            .iter()
            .any(|error| error.code() == "DB_IO")
    );
    ctx.reject(Ping, &[&lease, &MS], "X06-RUNTIME-025");

    let recovered = ctx.acquire(&pool, None, FILE, None, None).unwrap();
    assert_eq!(ctx.count(&recovered), Int(1));
    ctx.pool_close(&pool, None, FILE, None, None).unwrap();
    drop(ctx);
    drop(pool);
    request.memory(Driver::Sqlite).grow(REQUEST_MEMORY).unwrap();
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
/// Observe the root deadline after a blocked VFS read and return the matching frozen identity.
fn root_deadline_survives_a_resumed_vfs_file_read() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use super::test_vfs;
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let dir = std::env::temp_dir().join(format!(
        "xiao-sqlite-vfs-root-deadline-{}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("database.sqlite");
    let filename = s(path.to_str().unwrap());
    let ctx = SqliteContext::with_grant(FILE).unwrap();
    let conn = ctx.call(Connect, &[&filename, &s("create"), &MS]);
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");
    ctx.call(Close, &[&conn, &MS]);

    let cancelled = RuntimeCancellation::default();
    let deadline = Instant::now() + Duration::from_millis(25);
    let (entered, reached) = channel();
    let (release, resume) = channel();
    test_vfs::pause_next_main_read(entered, resume);

    std::thread::scope(|scope| {
        let trigger = cancelled.clone();
        scope.spawn(move || {
            reached.recv_timeout(Duration::from_secs(2)).unwrap();
            std::thread::sleep(Duration::from_millis(35));
            trigger.cancel();
            release.send(()).unwrap();
        });

        let failed = test_vfs::with_vfs(|| {
            ctx.execute(
                Connect,
                &[&filename, &s("rw"), &MS],
                FILE,
                Some(deadline),
                Some(cancelled.clone()),
                || Ok::<_, ()>(()),
            )
        });
        match failed {
            Err(Failure::Runtime(error)) => {
                assert_eq!(error.code(), "X09-DRIVER-002");
            }
            other => panic!("the VFS root deadline was not preserved: {other:?}"),
        }
    });

    let conn = ctx.call(Connect, &[&filename, &s("rw"), &MS]);
    assert_eq!(ctx.call(Ping, &[&conn, &MS]), Bool(true));
    ctx.call(Close, &[&conn, &MS]);
    drop(ctx);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
/// Let a blocked file read return, then preserve the host's root-cancellation identity.
fn root_cancel_survives_a_resumed_vfs_file_read() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use super::test_vfs;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::mpsc::channel;
    use std::time::Duration;

    let dir = std::env::temp_dir().join(format!(
        "xiao-sqlite-vfs-root-cancel-{}",
        std::process::id()
    ));
    std::fs::create_dir(&dir).unwrap();
    let path = dir.join("database.sqlite");
    let filename = s(path.to_str().unwrap());
    let ctx = SqliteContext::with_grant(FILE).unwrap();
    let conn = ctx.call(Connect, &[&filename, &s("create"), &MS]);
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");
    ctx.call(Close, &[&conn, &MS]);

    let cancelled = RuntimeCancellation::default();
    let root_cancelled = std::sync::Arc::new(AtomicBool::new(false));
    let (entered, reached) = channel();
    let (release, resume) = channel();
    test_vfs::pause_next_main_read(entered, resume);

    std::thread::scope(|scope| {
        let trigger = cancelled.clone();
        let notified = root_cancelled.clone();
        scope.spawn(move || {
            reached.recv_timeout(Duration::from_secs(2)).unwrap();
            std::thread::sleep(Duration::from_millis(20));
            trigger.cancel();
            notified.store(true, Ordering::Release);
            release.send(()).unwrap();
        });

        let failed = test_vfs::with_vfs(|| {
            ctx.execute(
                Connect,
                &[&filename, &s("rw"), &MS],
                FILE,
                None,
                Some(cancelled.clone()),
                || {
                    if root_cancelled.load(Ordering::Acquire) {
                        Err(RuntimeError::new(
                            xiao_runtime::RuntimeErrorKind::Resource,
                            "X09-DRIVER-001",
                            "x11.driver.rejected",
                            "root cancellation",
                        ))
                    } else {
                        Ok(())
                    }
                },
            )
        });
        match failed {
            Err(Failure::Interrupted(error)) => assert_eq!(error.code(), "X09-DRIVER-001"),
            other => panic!("the VFS root cancellation was not preserved: {other:?}"),
        }
    });

    let conn = ctx.call(Connect, &[&filename, &s("rw"), &MS]);
    assert_eq!(ctx.call(Ping, &[&conn, &MS]), Bool(true));
    ctx.call(Close, &[&conn, &MS]);
    drop(ctx);
    std::fs::remove_dir_all(dir).unwrap();
}

#[test]
/// Give SQLite's allocator failure injection a fresh, isolated process.
fn sqlite_c_allocator_failure_preserves_the_error_and_ledger() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use rusqlite::ffi;
    use std::cell::Cell;
    use std::ffi::{c_int, c_void};
    use std::mem::MaybeUninit;
    use std::sync::OnceLock;
    use xiao_runtime_db::{Driver, REQUEST_MEMORY};

    /// Child-only marker prevents the deliberately separate C allocator process from recurring.
    const CHILD: &str = "XIAO_SQLITE_ALLOCATOR_CHILD";
    if std::env::var_os(CHILD).is_none() {
        let result = std::process::Command::new(std::env::current_exe().unwrap())
            .args([
                "--exact",
                "tests::sqlite_c_allocator_failure_preserves_the_error_and_ledger",
            ])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            result.status.success(),
            "{}{}",
            String::from_utf8_lossy(&result.stdout),
            String::from_utf8_lossy(&result.stderr)
        );
        assert!(String::from_utf8_lossy(&result.stdout).contains("1 passed"));
        return;
    }

    thread_local! {
        static FAIL: Cell<bool> = const { Cell::new(false) };
        static FAILED: Cell<usize> = const { Cell::new(0) };
    }
    /// Underlying bundled SQLite allocation callback.
    type Malloc = unsafe extern "C" fn(c_int) -> *mut c_void;
    /// Underlying bundled SQLite reallocation callback.
    type Realloc = unsafe extern "C" fn(*mut c_void, c_int) -> *mut c_void;
    /// Keeps the child process's bundled SQLite allocator reachable after hook installation.
    static MALLOC: OnceLock<Malloc> = OnceLock::new();
    /// Keeps the child process's bundled SQLite reallocator reachable after hook installation.
    static REALLOC: OnceLock<Realloc> = OnceLock::new();

    /// Make only allocations on the test thread fail while preserving unrelated SQLite users.
    fn failing() -> bool {
        let fail = FAIL.get();
        if fail {
            FAILED.set(FAILED.get() + 1);
        }
        fail
    }
    /// Reject one C heap allocation when the injection is active.
    unsafe extern "C" fn malloc(size: c_int) -> *mut c_void {
        if failing() {
            return std::ptr::null_mut();
        }
        // SAFETY: preserve the original SQLite allocator's argument contract.
        unsafe { MALLOC.get().unwrap()(size) }
    }
    /// Reject one C heap reallocation when the injection is active.
    unsafe extern "C" fn realloc(data: *mut c_void, size: c_int) -> *mut c_void {
        if failing() {
            return std::ptr::null_mut();
        }
        // SAFETY: only allocations made by the original allocator can reach its realloc.
        unsafe { REALLOC.get().unwrap()(data, size) }
    }
    // SAFETY: this subprocess runs just this test before SQLite initialization. SQLite
    // returns a complete method table, copies the new one and retains its original pAppData.
    unsafe {
        let mut methods = MaybeUninit::<ffi::sqlite3_mem_methods>::uninit();
        assert_eq!(
            ffi::sqlite3_config(ffi::SQLITE_CONFIG_GETMALLOC, methods.as_mut_ptr()),
            ffi::SQLITE_OK
        );
        let mut methods = methods.assume_init();
        MALLOC.set(methods.xMalloc.unwrap()).unwrap();
        REALLOC.set(methods.xRealloc.unwrap()).unwrap();
        methods.xMalloc = Some(malloc);
        methods.xRealloc = Some(realloc);
        assert_eq!(
            ffi::sqlite3_config(ffi::SQLITE_CONFIG_MALLOC, &raw mut methods),
            ffi::SQLITE_OK
        );
    }

    let request = DbHost::global().request(DB).unwrap();
    let ctx = SqliteContext::for_request(request.clone());
    let conn = ctx.memory();
    FAIL.set(true);
    let open = run(&ctx, OpenMemory, &[&MS], DB);
    FAIL.set(false);
    assert_eq!(open.unwrap_err().code(), "X06-RUNTIME-011");
    assert!(FAILED.get() > 0);

    let sql = s(&format!("SELECT '{}'", "x".repeat(40 * 1024)));
    FAILED.set(0);
    FAIL.set(true);
    let prepare = run(&ctx, Prepare, &[&conn, &sql, &MS], DB);
    FAIL.set(false);
    assert_eq!(prepare.unwrap_err().code(), "X06-RUNTIME-011");
    assert!(FAILED.get() > 0);
    assert_eq!(ctx.call(Ping, &[&conn, &MS]), Bool(true));
    ctx.call(Close, &[&conn, &MS]);
    drop(ctx);
    request.memory(Driver::Sqlite).grow(REQUEST_MEMORY).unwrap();
}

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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
    use super::backend::Database;
    use xiao_runtime_db::{DbHost, Driver, Output, Value};

    let budget = Budget {
        deadline: Instant::now() + std::time::Duration::from_secs(3),
        root: None,
        cancel: None,
        lease: None,
    };
    let request = DbHost::global().request(DB).unwrap();
    let mut memory = request.memory(Driver::Sqlite);
    let db = Database::open_memory(&budget).unwrap();
    db.internal("CREATE TABLE t(i INTEGER PRIMARY KEY); BEGIN; INSERT INTO t VALUES(1)")
        .unwrap();
    let outcome = db.execute(
        "INSERT OR FAIL INTO t VALUES(2),(1),(3)",
        &[],
        false,
        &budget,
        &mut memory,
    );
    assert!(matches!(outcome, Err(error) if error.code() == "DB_CONSTRAINT"));
    let Output::Query(mut rows) = db
        .execute("SELECT count(*) FROM t", &[], true, &budget, &mut memory)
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    assert_eq!(error.code(), "X09-DRIVER-002");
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
/// Retire a connection when a post-dispatch checkpoint interrupts a write.
fn post_dispatch_write_interrupt_discards_the_connection() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
    let ctx = SqliteContext::with_grant(DB).unwrap();
    let conn = ctx.memory();
    ctx.exec(&conn, "CREATE TABLE t(i INTEGER)");
    let stmt = ctx.statement(&conn, "INSERT INTO t VALUES (1)");
    let mut checkpoints = 0;
    assert!(matches!(
        ctx.execute(Exec, &[&stmt, &MS], DB, None, None, || {
            checkpoints += 1;
            if checkpoints == 2 { Err(9) } else { Ok(()) }
        }),
        Err(Failure::Interrupted(9))
    ));
    ctx.reject(Ping, &[&conn, &MS], "X06-RUNTIME-025");
}

#[test]
/// Check the row, column and value limits at their acceptance and rejection boundaries.
fn result_row_column_and_byte_boundaries() {
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
    let _lock = crate::TEST_LOCK.lock().unwrap();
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
