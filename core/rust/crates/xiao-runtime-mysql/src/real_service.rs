//! Opt-in MySQL 8.4 service evidence. The only endpoint is the worktree fixture's loopback relay.

use super::{CAP, MS, ZERO, call, fail, text};
use crate::{DbHost, DbRequest, MysqlContext, MysqlPool, Profile, auth, with_profile};
use rustls::{
    RootCertStore,
    pki_types::{CertificateDer, pem::PemObject},
};
use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};
use xiao_intrinsics::MysqlOperation::*;
use xiao_runtime::{
    RuntimeValue as V,
    component_support::values::{ExecutionFailure, Failure},
};
use xiao_runtime_abi::{XiaoValue, xiao_runtime_env_run_injected};
use xiao_runtime_db::{Budget, Driver, PoolStatus, REQUEST_MEMORY};
use zeroize::Zeroizing;

/// Use only the transient CA exported by the service fixture and the synthetic TLS-only account.
fn profile() -> Profile {
    let body =
        std::env::var("XIAO_DB_MYSQL_FIXTURE_CA").expect("run with the MySQL TLS service fixture");
    let pem = format!("-----BEGIN CERTIFICATE-----\n{body}\n-----END CERTIFICATE-----\n");
    let mut roots = RootCertStore::empty();
    roots
        .add(CertificateDer::from_pem_slice(pem.as_bytes()).expect("fixture CA format"))
        .expect("fixture CA trust anchor");
    let mut p = Profile::fixture("127.0.0.1:13306".parse().unwrap());
    p.target.host = "mysql.xiao.test".into();
    p.target.database = "xiao_fixture".into();
    p.target.user = "xiao_mysql_tls".into();
    p.target.password = Box::new(|| Zeroizing::new(b"xiao_mysql_tls_fixture_password".to_vec()));
    p.test_root = Some(roots);
    p.test_wall_ms = None;
    p.with_generations(1, 1)
}

/// Test value assertions without rendering the potentially secret value on failure.
fn int(v: V) -> i64 {
    let V::Int(n) = v else {
        panic!("expected a MySQL integer")
    };
    n
}

/// Run a single SELECT template with one integer parameter and return its detached result.
fn query(c: &MysqlContext, conn: &V, sql: &str, arg: i64) -> V {
    let stmt = call(c, MysqlPrepare, &[conn, &text(sql), &MS]);
    call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(arg)]);
    let rows = call(c, MysqlQuery, &[&stmt, &MS]);
    call(c, MysqlStatementClose, &[&stmt]);
    rows
}

/// Read a row count by primary key using a server-side bind.
fn count(c: &MysqlContext, conn: &V, id: i64) -> i64 {
    let rows = query(c, conn, "SELECT id FROM mysql_items WHERE id=?", id);
    let count = int(call(c, MysqlRowCount, &[&rows]));
    call(c, MysqlResultClose, &[&rows]);
    count
}

/// An existing lease must be reused without consulting the credential supplier.
fn idle_profile() -> Profile {
    let mut p = profile();
    p.target.password = Box::new(|| panic!("idle acquire consulted the credential supplier"));
    p
}

#[test]
#[ignore = "requires bun run db:services verify with XIAO_DB_MYSQL_TLS=1"]
/// Verify TLS, prepared statements, transactions, error mapping and shared pool lifecycle on MySQL 8.4.
fn real_mysql_84_tls_pool() {
    let request = DbHost::global().request(CAP).unwrap();
    let c = MysqlContext::for_request(request.clone());
    let pool = c
        .pool_open(
            "mysql-service",
            &idle_profile(),
            Some(2),
            CAP,
            &mut Budget::new(&mut || Ok(())),
        )
        .unwrap();
    assert_eq!(pool.status(), PoolStatus::Open);

    // A cold account requires the full TLS password flow. The second physical login is warm.
    let first = acquire(&c, &pool, profile());
    assert_eq!(auth::FULL_AUTH.get(), Some(true));
    let second = acquire(&c, &pool, profile());
    assert_eq!(auth::FULL_AUTH.get(), Some(false));
    assert_eq!(
        pool_error(c.acquire(
            &pool,
            profile(),
            Some(5000),
            CAP,
            &mut Budget::new(&mut || Ok(()))
        )),
        "DB_POOL_BUSY"
    );
    assert_eq!(
        pool_error(c.acquire(
            &pool,
            profile().with_generations(2, 1),
            None,
            CAP,
            &mut Budget::new(&mut || Ok(()))
        )),
        "DB_TARGET_DENIED"
    );
    let mut different_auth = profile();
    different_auth.legacy = true;
    assert_eq!(
        pool_error(c.acquire(
            &pool,
            different_auth,
            None,
            CAP,
            &mut Budget::new(&mut || Ok(()))
        )),
        "DB_TARGET_DENIED"
    );

    let mut wrong = profile();
    wrong.target.password = Box::new(|| Zeroizing::new(b"synthetic_wrong_password".to_vec()));
    with_profile("example", wrong, || {
        fail(&c, MysqlConnect, &[&text("example"), &MS], "DB_AUTH");
    })
    .unwrap();
    let mut wrong_name = profile();
    wrong_name.target.host = "wrong.xiao.test".into();
    let credential_reads = Rc::new(Cell::new(0));
    let reads = credential_reads.clone();
    wrong_name.target.password = Box::new(move || {
        reads.set(reads.get() + 1);
        Zeroizing::new(Vec::new())
    });
    with_profile("example", wrong_name, || {
        fail(&c, MysqlConnect, &[&text("example"), &MS], "DB_TLS");
    })
    .unwrap();
    assert_eq!(credential_reads.get(), 0);
    let mut missing_database = profile();
    missing_database.target.database = "xiao_missing_database".into();
    missing_database.target.user = "xiao_mysql_database_probe".into();
    missing_database.target.password =
        Box::new(|| Zeroizing::new(b"xiao_mysql_database_probe_password".to_vec()));
    with_profile("example", missing_database, || {
        fail(&c, MysqlConnect, &[&text("example"), &MS], "DB_NOT_FOUND");
    })
    .unwrap();
    with_profile("example", profile(), || unsafe {
        assert_eq!(
            xiao_runtime_env_run_injected(Some(real_tls_native_abi), std::ptr::null(), 0, CAP),
            0
        );
    })
    .unwrap();
    fail(
        &c,
        MysqlPrepare,
        &[&first, &text("SELECT id FROM mysql_missing_sentinel"), &MS],
        "DB_NOT_FOUND",
    );
    fail(
        &c,
        MysqlPrepare,
        &[&first, &text("SELECT SELECT"), &MS],
        "DB_SYNTAX",
    );

    let tx = call(&c, MysqlBegin, &[&first, &MS]);
    let stmt = insert(&c, &tx, 7);
    let stats = call(&c, MysqlExec, &[&stmt, &MS]);
    assert_eq!(int(call(&c, MysqlRowsAffected, &[&stats])), 1);
    call(&c, MysqlResultClose, &[&stats]);
    call(&c, MysqlStatementClose, &[&stmt]);
    assert_eq!(count(&c, &second, 7), 0);
    call(&c, MysqlCommit, &[&tx, &MS]);
    assert_eq!(count(&c, &second, 7), 1);

    let tx = call(&c, MysqlBegin, &[&first, &MS]);
    let stmt = insert(&c, &tx, 9);
    let stats = call(&c, MysqlExec, &[&stmt, &MS]);
    call(&c, MysqlResultClose, &[&stats]);
    call(&c, MysqlStatementClose, &[&stmt]);
    call(&c, MysqlRollback, &[&tx, &MS]);
    assert_eq!(count(&c, &second, 9), 0);

    let rows = query(
        &c,
        &second,
        "SELECT label,payload FROM mysql_items WHERE id=?",
        7,
    );
    let V::Str(label) = call(&c, MysqlGetText, &[&rows, &ZERO, &ZERO]) else {
        panic!("expected utf8mb4 text")
    };
    assert!(label.with_str(|s| s == "汉字🦀 ';-- ?").unwrap());
    let V::Array(bytes) = call(&c, MysqlGetBytes, &[&rows, &ZERO, &V::Int(1)]) else {
        panic!("expected a BLOB")
    };
    assert!(
        bytes
            .with_elements(|items| matches!(items, [V::Int(0), V::Int(255), V::Int(63)]))
            .unwrap()
    );

    let tx = call(&c, MysqlBegin, &[&first, &MS]);
    let duplicate = insert(&c, &tx, 7);
    fail(&c, MysqlExec, &[&duplicate, &MS], "DB_CONSTRAINT");
    call(&c, MysqlStatementClose, &[&duplicate]);
    fail(&c, MysqlCommit, &[&tx, &MS], "DB_STATE");
    call(&c, MysqlRollback, &[&tx, &MS]);
    let tx = call(&c, MysqlBegin, &[&first, &MS]);
    let stmt = insert(&c, &tx, 8);
    let stats = call(&c, MysqlExec, &[&stmt, &MS]);
    assert_eq!(int(call(&c, MysqlRowsAffected, &[&stats])), 1);
    // Two detached snapshots span both connections. A third would exceed the request limit.
    let blocked = call(
        &c,
        MysqlPrepare,
        &[&second, &text("SELECT id FROM mysql_items"), &MS],
    );
    fail(&c, MysqlQuery, &[&blocked, &MS], "DB_LIMIT");
    call(&c, MysqlStatementClose, &[&blocked]);
    call(&c, MysqlResultClose, &[&stats]);
    call(&c, MysqlClose, &[&first]); // Reset also closes the statement and rolls back the transaction.
    fail(&c, MysqlExec, &[&stmt, &MS], "X06-RUNTIME-025");
    fail(&c, MysqlCommit, &[&tx, &MS], "X06-RUNTIME-025");
    assert_eq!(int(call(&c, MysqlRowCount, &[&rows])), 1);
    call(&c, MysqlResultClose, &[&rows]);
    assert_eq!(count(&c, &second, 8), 0);

    let recycled = acquire(&c, &pool, idle_profile());
    fail(&c, MysqlPing, &[&first, &MS], "X06-RUNTIME-025");
    call(&c, MysqlPing, &[&recycled, &MS]);
    call(&c, MysqlClose, &[&recycled]);
    call(&c, MysqlClose, &[&second]);

    pooled_waits_and_reset(&c, &request);
    target_limit_and_drain(&c, &pool, &request);
    bounded_results(&c, &pool, &request);
    blocked_writes(&c, &pool, &request);
    borrow_cancel_pressure(&c, &pool, &request);
    let local = acquire(&c, &pool, profile());
    c.pool_close(&pool, None, CAP, &mut Budget::new(&mut || Ok(())))
        .unwrap();
    assert_eq!(pool.status(), PoolStatus::Closed);
    fail(&c, MysqlPing, &[&local, &MS], "X06-RUNTIME-025");
    c.pool_close(&pool, None, CAP, &mut Budget::new(&mut || Ok(())))
        .unwrap();
    drop(pool);
    let permits = (0..8)
        .map(|_| request.connection(Driver::Mysql, None).unwrap())
        .collect::<Vec<_>>();
    drop(permits);
    request.memory(Driver::Mysql).grow(REQUEST_MEMORY).unwrap();
}

/// Verify that two pools and the direct entry share the same target cap and isolated slot charges.
fn target_limit_and_drain(c: &MysqlContext, pool: &MysqlPool, request: &DbRequest) {
    let first = acquire(c, pool, idle_profile());
    let second = acquire(c, pool, idle_profile());
    let draining = c
        .pool_open(
            "mysql-drain",
            &profile(),
            Some(2),
            CAP,
            &mut Budget::new(&mut || Ok(())),
        )
        .unwrap();
    let local = acquire(c, &draining, profile());
    std::thread::scope(|scope| {
        let (ready, held) = std::sync::mpsc::channel();
        let (resume, revoked) = std::sync::mpsc::channel();
        scope.spawn(move || {
            let other = MysqlContext::for_request(request.clone());
            let proxy = other
                .pool_attach("mysql-drain", CAP, &mut Budget::new(&mut || Ok(())))
                .unwrap();
            let conn = other
                .acquire_proxy(
                    &proxy,
                    profile(),
                    None,
                    CAP,
                    &mut Budget::new(&mut || Ok(())),
                )
                .unwrap();
            ready.send(()).unwrap();
            if revoked.recv_timeout(Duration::from_secs(4)).is_ok() {
                fail(&other, MysqlPing, &[&conn, &MS], "DB_POOL_CLOSED");
            }
        });
        held.recv_timeout(Duration::from_secs(4)).unwrap();
        with_profile("example", idle_profile(), || {
            fail(c, MysqlConnect, &[&text("example"), &MS], "DB_LIMIT");
        })
        .unwrap();
        assert_eq!(
            pool_error(c.pool_close(&draining, Some(40), CAP, &mut Budget::new(&mut || Ok(())))),
            "DB_CLOSE_TIMEOUT"
        );
        assert_eq!(draining.status(), PoolStatus::Draining);
        fail(c, MysqlPing, &[&local, &MS], "X06-RUNTIME-025");
        resume.send(()).unwrap();
    });
    assert_eq!(draining.status(), PoolStatus::Closed);
    with_profile("example", profile(), || {
        let direct = call(c, MysqlConnect, &[&text("example"), &MS]);
        call(c, MysqlClose, &[&direct]);
    })
    .unwrap();
    call(c, MysqlClose, &[&first]);
    call(c, MysqlClose, &[&second]);
}

/// Borrow from the creator with one bounded acquire budget.
fn acquire(c: &MysqlContext, pool: &MysqlPool, profile: Profile) -> V {
    c.acquire(
        pool,
        profile,
        Some(2500),
        CAP,
        &mut Budget::new(&mut || Ok(())),
    )
    .unwrap()
}

/// Extract just the stable error code without formatting a runtime value or server text.
fn pool_error<T>(r: xiao_runtime::RuntimeResult<T>) -> String {
    r.err()
        .expect("expected a MySQL pool error")
        .code()
        .to_owned()
}

/// Bind real UTF-8 and binary data, keeping SQL structural tokens in the checked template only.
fn insert(c: &MysqlContext, tx: &V, id: i64) -> V {
    let stmt = call(
        c,
        MysqlTxPrepare,
        &[
            tx,
            &text("INSERT INTO mysql_items (id,label,payload) VALUES (?,?,?)"),
            &MS,
        ],
    );
    call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(id)]);
    call(
        c,
        MysqlBindText,
        &[&stmt, &V::Int(1), &text("汉字🦀 ';-- ?")],
    );
    let bytes = V::Array(
        xiao_runtime::ArrayHandle::try_new(vec![V::Int(0), V::Int(255), V::Int(63)]).unwrap(),
    );
    call(c, MysqlBindBytes, &[&stmt, &V::Int(2), &bytes]);
    stmt
}

/// Verify a DB request can hand over a reset socket and all old proxies remain bound to their generation.
fn pooled_waits_and_reset(c: &MysqlContext, request: &DbRequest) {
    let pool = c
        .pool_open(
            "mysql-reset",
            &profile(),
            Some(1),
            CAP,
            &mut Budget::new(&mut || Ok(())),
        )
        .unwrap();
    // Use a dedicated registry on this thread to isolate the session-local table injection.
    let owner = MysqlContext::for_request(request.clone());
    let conn = acquire(&owner, &pool, profile());
    let connection_id = owner.fixture_session_state();
    let tmp = call(
        &owner,
        MysqlPrepare,
        &[&conn, &text("SELECT id FROM mysql_reset_probe"), &MS],
    );
    call(&owner, MysqlStatementClose, &[&tmp]);
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let other = MysqlContext::for_request(request.clone());
                let proxy = other
                    .pool_attach("mysql-reset", CAP, &mut Budget::new(&mut || Ok(())))
                    .unwrap();
                assert_eq!(
                    pool_error(other.acquire_proxy(
                        &proxy,
                        idle_profile(),
                        Some(30),
                        CAP,
                        &mut Budget::new(&mut || Ok(()))
                    )),
                    "DB_POOL_TIMEOUT"
                );
                let mut checks = 0;
                let mut cancel = || {
                    checks += 1;
                    if checks > 8 {
                        Err(crate::Error::Cancelled.into())
                    } else {
                        Ok(())
                    }
                };
                let result = other.acquire_proxy(
                    &proxy,
                    idle_profile(),
                    Some(1000),
                    CAP,
                    &mut Budget::new(&mut cancel),
                );
                assert_eq!(pool_error(result), "X06-RUNTIME-027");
                assert!(checks > 5, "cancelled before occupying a FIFO ticket");
            })
            .join()
            .unwrap();
    });
    call(&owner, MysqlClose, &[&conn]);
    std::thread::scope(|scope| {
        scope
            .spawn(|| {
                let other = MysqlContext::for_request(request.clone());
                let proxy = other
                    .pool_attach("mysql-reset", CAP, &mut Budget::new(&mut || Ok(())))
                    .unwrap();
                let lease = other
                    .acquire_proxy(
                        &proxy,
                        idle_profile(),
                        None,
                        CAP,
                        &mut Budget::new(&mut || Ok(())),
                    )
                    .unwrap();
                fail(
                    &other,
                    MysqlPrepare,
                    &[&lease, &text("SELECT id FROM mysql_reset_probe"), &MS],
                    "DB_NOT_FOUND",
                );
                assert_eq!(count(&other, &lease, 7), 1);
                other.fixture_session_reset_check(connection_id);
                call(&other, MysqlClose, &[&lease]);
            })
            .join()
            .unwrap()
    });

    let stale = c
        .pool_attach("mysql-reset", CAP, &mut Budget::new(&mut || Ok(())))
        .unwrap();
    c.pool_close(&pool, None, CAP, &mut Budget::new(&mut || Ok(())))
        .unwrap();
    let rotated = c
        .pool_open(
            "mysql-reset",
            &profile().with_generations(2, 2),
            Some(1),
            CAP,
            &mut Budget::new(&mut || Ok(())),
        )
        .unwrap();
    assert_eq!(
        pool_error(c.acquire_proxy(
            &stale,
            profile(),
            None,
            CAP,
            &mut Budget::new(&mut || Ok(()))
        )),
        "DB_POOL_CLOSED"
    );
    let new = acquire(c, &rotated, profile().with_generations(2, 2));
    call(c, MysqlPing, &[&new, &MS]);
    c.pool_close(&rotated, None, CAP, &mut Budget::new(&mut || Ok(())))
        .unwrap();
}

/// Run one thousand FIFO cancellation attempts while two pool slots remain leased.
fn borrow_cancel_pressure(c: &MysqlContext, pool: &MysqlPool, request: &DbRequest) {
    let first = acquire(c, pool, idle_profile());
    let second = acquire(c, pool, idle_profile());
    std::thread::scope(|scope| {
        let request = request.clone();
        let (ready_tx, ready_rx) = std::sync::mpsc::channel();
        let (finished_tx, finished_rx) = std::sync::mpsc::channel();
        scope.spawn(move || {
            let other = MysqlContext::for_request(request);
            let proxy = other
                .pool_attach("mysql-service", CAP, &mut Budget::new(&mut || Ok(())))
                .unwrap();
            ready_tx.send(()).unwrap();
            for _ in 0..1000 {
                let mut checks = 0;
                let mut cancel = || {
                    checks += 1;
                    if checks > 5 {
                        Err(crate::Error::Cancelled.into())
                    } else {
                        Ok(())
                    }
                };
                assert_eq!(
                    pool_error(other.acquire_proxy(
                        &proxy,
                        idle_profile(),
                        Some(1000),
                        CAP,
                        &mut Budget::new(&mut cancel)
                    )),
                    "X06-RUNTIME-027"
                );
                assert!(checks > 5, "cancelled before occupying a FIFO ticket");
            }
            finished_tx.send(()).unwrap();
        });
        ready_rx.recv_timeout(Duration::from_secs(4)).unwrap();
        finished_rx.recv_timeout(Duration::from_secs(30)).unwrap();
    });
    call(c, MysqlClose, &[&first]);
    call(c, MysqlClose, &[&second]);
    let start = Instant::now();
    for _ in 0..1000 {
        let lease = acquire(c, pool, idle_profile());
        call(c, MysqlClose, &[&lease]);
    }
    assert!(start.elapsed() < Duration::from_secs(60));
}

/// Call the public native ABI while the real TLS profile is active in the host scope.
extern "C" fn real_tls_native_abi() -> i32 {
    use xiao_runtime::component_support::native::testing::owned_value;

    std::panic::catch_unwind(|| unsafe {
        /// Own one ABI value for the duration of the injected MySQL probe.
        struct Owned(XiaoValue);
        impl Drop for Owned {
            /// Release the strong reference on success, early return or unwind.
            fn drop(&mut self) {
                unsafe { xiao_runtime_abi::xiao_runtime_value_release_strong(&mut self.0) }
            }
        }
        let alias = Owned(owned_value(&text("example")).unwrap());
        let timeout = XiaoValue::int(2000);
        let mut connection = Owned(XiaoValue::none());
        let mut output = Owned(XiaoValue::none());
        if xiao_runtime_abi::xiao_runtime_mysql_connect(&alias.0, &timeout, &mut connection.0, CAP)
            != 0
        {
            return 1;
        }
        if xiao_runtime_abi::xiao_runtime_mysql_ping(&connection.0, &timeout, &mut output.0, CAP)
            != 0
        {
            return 2;
        }
        if xiao_runtime_abi::xiao_runtime_mysql_close(&connection.0, &mut output.0, CAP) != 0 {
            return 3;
        }
        0
    })
    .unwrap_or(99)
}

/// Check the retained MySQL row and field boundaries and contended shared memory admission.
fn bounded_results(c: &MysqlContext, pool: &MysqlPool, request: &DbRequest) {
    let conn = acquire(c, pool, idle_profile());
    let stmt = call(
        c,
        MysqlPrepare,
        &[
            &conn,
            &text("SELECT id FROM mysql_limits WHERE id<=? ORDER BY id"),
            &MS,
        ],
    );
    for bound in [1023, 1024] {
        call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(bound)]);
        let rows = call(c, MysqlQuery, &[&stmt, &MS]);
        assert_eq!(int(call(c, MysqlRowCount, &[&rows])), bound);
        call(c, MysqlResultClose, &[&rows]);
    }
    call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(1025)]);
    fail(c, MysqlQuery, &[&stmt, &MS], "DB_LIMIT");
    fail(c, MysqlPing, &[&conn, &MS], "X06-RUNTIME-025");

    let conn = acquire(c, pool, idle_profile());
    let stmt = call(
        c,
        MysqlPrepare,
        &[
            &conn,
            &text("SELECT payload FROM mysql_blobs WHERE id=?"),
            &MS,
        ],
    );
    for id in [1, 2] {
        call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(id)]);
        let rows = call(c, MysqlQuery, &[&stmt, &MS]);
        let V::Array(bytes) = call(c, MysqlGetBytes, &[&rows, &ZERO, &ZERO]) else {
            panic!("expected BLOB bytes")
        };
        assert_eq!(
            bytes.with_elements(|values| values.len()).unwrap(),
            262142 + id as usize
        );
        call(c, MysqlResultClose, &[&rows]);
    }
    call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(3)]);
    fail(c, MysqlQuery, &[&stmt, &MS], "DB_LIMIT");

    let conn = acquire(c, pool, profile());
    let stmt = call(
        c,
        MysqlPrepare,
        &[
            &conn,
            &text("SELECT payload FROM mysql_blobs WHERE id=?"),
            &MS,
        ],
    );
    call(c, MysqlBindInt, &[&stmt, &ZERO, &V::Int(2)]);
    let mut pressure = request.memory(Driver::Sqlite);
    pressure.grow(REQUEST_MEMORY - 192 * 1024).unwrap();
    fail(c, MysqlQuery, &[&stmt, &MS], "DB_LIMIT");
    drop(pressure);
    fail(c, MysqlPing, &[&conn, &MS], "X06-RUNTIME-025");
}

/// Exercise a real InnoDB lock wait through both the local deadline and host cancellation channels.
fn blocked_writes(c: &MysqlContext, pool: &MysqlPool, request: &DbRequest) {
    let holder = MysqlContext::for_request(request.clone());
    let first = acquire(&holder, pool, profile());
    holder.fixture_lock_wait_timeout();
    let tx = call(&holder, MysqlBegin, &[&first, &MS]);
    let locked = call(
        &holder,
        MysqlTxPrepare,
        &[
            &tx,
            &text("UPDATE mysql_items SET label='holding' WHERE id=1"),
            &MS,
        ],
    );
    let stats = call(&holder, MysqlExec, &[&locked, &MS]);
    assert_eq!(int(call(&holder, MysqlRowsAffected, &[&stats])), 1);
    call(&holder, MysqlResultClose, &[&stats]);
    call(&holder, MysqlStatementClose, &[&locked]);
    let victim = acquire(c, pool, profile());
    c.fixture_lock_wait_timeout();
    let waiting = call(
        c,
        MysqlPrepare,
        &[
            &victim,
            &text("UPDATE mysql_items SET label='waiting' WHERE id=1"),
            &MS,
        ],
    );
    let Err(Failure::Runtime(timeout)) = c.execute(
        MysqlExec,
        &[&waiting, &V::Int(150)],
        CAP,
        || Ok::<_, ()>(()),
    ) else {
        panic!("expected deadline while waiting on InnoDB")
    };
    assert_eq!(timeout.code(), "DB_TIMEOUT");
    assert_eq!(timeout.suppressed()[0].code(), "DB_OUTCOME_UNKNOWN");
    fail(c, MysqlPing, &[&victim, &MS], "X06-RUNTIME-025");
    let victim = acquire(c, pool, profile());
    c.fixture_lock_wait_timeout();
    let waiting = call(
        c,
        MysqlPrepare,
        &[
            &victim,
            &text("UPDATE mysql_items SET label='cancelled' WHERE id=1"),
            &MS,
        ],
    );
    let start = Instant::now();
    let Err(ExecutionFailure::InterruptedWithCleanup(27, unknown)) =
        c.execute_controlled(MysqlExec, &[&waiting, &MS], CAP, None, || {
            if start.elapsed() >= Duration::from_millis(150) {
                Err(27)
            } else {
                Ok(())
            }
        })
    else {
        panic!("expected host cancellation of a dispatched InnoDB write")
    };
    assert_eq!(unknown.code(), "DB_OUTCOME_UNKNOWN");
    fail(c, MysqlPing, &[&victim, &MS], "X06-RUNTIME-025");
    // A second lease recovers after cancellation while the independent holder retains its lock.
    let conn = acquire(c, pool, profile());
    call(c, MysqlPing, &[&conn, &MS]);
    call(c, MysqlClose, &[&conn]);
    call(&holder, MysqlRollback, &[&tx, &MS]);
    call(&holder, MysqlClose, &[&first]);

    let first = acquire(&holder, pool, profile());
    holder.fixture_lock_wait_timeout();
    let tx = call(&holder, MysqlBegin, &[&first, &MS]);
    let locked = call(
        &holder,
        MysqlTxPrepare,
        &[
            &tx,
            &text("UPDATE mysql_items SET label='timeout-holder' WHERE id=1"),
            &MS,
        ],
    );
    let stats = call(&holder, MysqlExec, &[&locked, &MS]);
    call(&holder, MysqlResultClose, &[&stats]);
    call(&holder, MysqlStatementClose, &[&locked]);
    let victim = acquire(c, pool, profile());
    c.fixture_lock_wait_timeout();
    let waiting = call(
        c,
        MysqlPrepare,
        &[
            &victim,
            &text("UPDATE mysql_items SET label='server-lock-timeout' WHERE id=1"),
            &MS,
        ],
    );
    fail(c, MysqlExec, &[&waiting, &V::Int(4000)], "DB_LOCK_TIMEOUT");
    call(c, MysqlClose, &[&victim]);
    call(&holder, MysqlRollback, &[&tx, &MS]);
    call(&holder, MysqlClose, &[&first]);
}
