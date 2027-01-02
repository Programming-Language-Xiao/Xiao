//! MySQL request, TLS, wire and native ABI regression tests.
use super::{
    codec::{count, eof, prepare_ok, server_error},
    fixture::{Mode, run},
    *,
};
use xiao_intrinsics::{MysqlOperation as Op, MysqlOperation::*};
use xiao_runtime::{RuntimeValue as V, StringHandle, component_support::values::Failure};

/// Service evidence using the pinned MySQL Docker fixture.
#[path = "real_service.rs"]
mod real_service;

/// Full capability grant used by the MySQL fixture calls.
const CAP: u64 = 0x30a;
/// Default fixture operation deadline in milliseconds.
const MS: V = V::Int(2000);
/// First zero-based slot or column index for accessor tests.
const ZERO: V = V::Int(0);
/// Build a runtime string argument for a fixture invocation.
fn text(s: &str) -> V {
    V::Str(StringHandle::new(s).unwrap())
}
/// Execute a MySQL intrinsic with the fixture grant and require success.
fn call(c: &MysqlContext, op: Op, args: &[&V]) -> V {
    match c.execute(op, args, CAP, || Ok::<_, ()>(())) {
        Ok(value) => value,
        Err(Failure::Runtime(error)) => {
            panic!(
                "MySQL fixture operation {op:?} failed with {}",
                error.code()
            );
        }
        Err(Failure::Interrupted(_)) => {
            panic!("MySQL fixture operation {op:?} was interrupted");
        }
    }
}
/// Assert the classified runtime error and check diagnostic redaction.
fn fail(c: &MysqlContext, op: Op, args: &[&V], code: &str) {
    let Err(Failure::Runtime(e)) = c.execute(op, args, CAP, || Ok::<_, ()>(())) else {
        panic!("expected {code}")
    };
    assert_eq!(e.code(), code);
    assert!(!format!("{e:?}").contains("sentinel"));
}
/// Connect using the profile alias installed by the fixture.
fn connect(c: &MysqlContext) -> V {
    call(c, MysqlConnect, &[&text("example"), &MS])
}
/// Bind an integer to the first parameter slot of a prepared statement.
fn bind(c: &MysqlContext, s: &V) {
    call(c, MysqlBindInt, &[s, &ZERO, &V::Int(1)]);
}

#[test]
/// Exercise authorization followed by querying, writing and releasing request-owned resources.
fn query_and_write_lifecycle() {
    run(Mode::Fast, || {
        let c = &MysqlContext::default();
        for mask in [0x7f, 0x200, 0x208, 0x20a] {
            let Err(Failure::Runtime(e)) =
                c.execute(MysqlConnect, &[&text("example"), &MS], mask, || Err(()))
            else {
                panic!()
            };
            assert_eq!(e.code(), "X06-RUNTIME-026");
        }
        let conn = connect(c);
        fail(
            &MysqlContext::default(),
            MysqlPing,
            &[&conn, &MS],
            "X06-RUNTIME-025",
        );
        call(c, MysqlPing, &[&conn, &MS]);
        let s = call(c, MysqlPrepare, &[&conn, &text("SELECT ?"), &MS]);
        assert!(matches!(call(c, MysqlParamCount, &[&s]), V::Int(1)));
        fail(c, MysqlQuery, &[&s, &MS], "DB_BIND");
        bind(c, &s);
        fail(c, MysqlBindNull, &[&s, &ZERO], "DB_BIND");
        let r = call(c, MysqlQuery, &[&s, &MS]);
        fail(c, MysqlQuery, &[&s, &MS], "DB_BIND");
        call(c, MysqlStatementClose, &[&s]);
        let tx = call(c, MysqlBegin, &[&conn, &MS]);
        fail(c, MysqlPing, &[&conn, &MS], "DB_STATE");
        let write = call(
            c,
            MysqlTxPrepare,
            &[&tx, &text("INSERT INTO items (v) VALUES (?)"), &MS],
        );
        call(c, MysqlStatementClose, &[&s]);
        fail(c, MysqlCommit, &[&tx, &MS], "DB_STATE");
        bind(c, &write);
        let stats = call(c, MysqlExec, &[&write, &MS]);
        assert!(matches!(call(c, MysqlRowsAffected, &[&stats]), V::Int(1)));
        assert!(matches!(call(c, MysqlInsertId, &[&stats]), V::Int(42)));
        bind(c, &write);
        fail(c, MysqlExec, &[&write, &MS], "DB_LIMIT");
        call(c, MysqlResultClose, &[&stats]);
        fail(c, MysqlExec, &[&write, &MS], "DB_BIND");
        call(c, MysqlStatementClose, &[&write]);
        call(c, MysqlCommit, &[&tx, &MS]);
        fail(c, MysqlRollback, &[&tx, &MS], "X06-RUNTIME-025");
        let tx = call(c, MysqlBegin, &[&conn, &MS]);
        call(c, MysqlClose, &[&conn]);
        call(c, MysqlClose, &[&conn]);
        fail(c, MysqlCommit, &[&tx, &MS], "X06-RUNTIME-025");
        assert!(matches!(call(c, MysqlRowCount, &[&r]), V::Int(1)));
        assert!(matches!(
            call(c, MysqlGetInt, &[&r, &ZERO, &ZERO]),
            V::Int(1)
        ));
        assert!(matches!(
            call(c, MysqlGetBool, &[&r, &ZERO, &ZERO]),
            V::Bool(true)
        ));
        fail(c, MysqlGetFloat, &[&r, &ZERO, &ZERO], "DB_TYPE");
        fail(c, MysqlGetInt, &[&r, &V::Int(-1), &ZERO], "DB_RANGE");
        call(c, MysqlResultClose, &[&r]);
        fail(c, MysqlRowCount, &[&r], "X06-RUNTIME-025");
        fail(c, MysqlConnect, &[&text("example"), &MS], "DB_CONFIG");
    });
}

#[test]
/// Exercise supported TLS logins and reject unsuitable authentication modes or TLS peers.
fn verified_tls_login_only() {
    for mode in [
        Mode::Full,
        Mode::NoAutocommit,
        #[cfg(feature = "legacy-auth")]
        Mode::Native,
    ] {
        run(mode, || {
            let c = &MysqlContext::default();
            call(c, MysqlClose, &[&connect(c)]);
        });
    }
    for (mode, code) in [
        (Mode::NoSsl, "DB_TLS"),
        (Mode::UnknownRoot, "DB_TLS"),
        (Mode::WrongName, "DB_TLS"),
        (Mode::UnexpectedNative, "DB_AUTH_UNSUPPORTED"),
        (Mode::Switch, "DB_AUTH_UNSUPPORTED"),
        (Mode::RejectLogin, "DB_AUTH"),
    ] {
        run(mode, || {
            fail(
                &MysqlContext::default(),
                MysqlConnect,
                &[&text("example"), &MS],
                code,
            )
        });
    }
}

#[test]
/// Verify that invalid or truncated protocol frames retire the live connection.
fn invalid_frames_poison_connection() {
    for (mode, code) in [
        (Mode::BadSequence, "DB_PROTOCOL"),
        (Mode::TruncatedHeader, "DB_PROTOCOL"),
        (Mode::TruncatedBody, "DB_PROTOCOL"),
        (Mode::Oversize, "DB_LIMIT"),
        (Mode::LocalFile, "DB_UNSUPPORTED"),
        (Mode::More, "DB_UNSUPPORTED"),
    ] {
        run(mode, || {
            let c = &MysqlContext::default();
            let conn = connect(c);
            fail(c, MysqlPing, &[&conn, &MS], code);
            fail(c, MysqlPing, &[&conn, &MS], "X06-RUNTIME-025");
        });
    }
    run(Mode::Rows, || {
        let c = &MysqlContext::default();
        let conn = connect(c);
        let s = call(c, MysqlPrepare, &[&conn, &text("SELECT ?"), &MS]);
        bind(c, &s);
        fail(c, MysqlQuery, &[&s, &MS], "DB_LIMIT");
        fail(c, MysqlPing, &[&conn, &MS], "X06-RUNTIME-025");
    });
}

#[test]
/// Verify rollback-only state and stable classification when the commit reply is lost.
fn rollback_only_and_unconfirmed_commit() {
    for mode in [Mode::Reject, Mode::LoseCommit, Mode::TruncatedCommit] {
        run(mode, || {
            let c = &MysqlContext::default();
            let conn = connect(c);
            let tx = call(c, MysqlBegin, &[&conn, &MS]);
            if mode == Mode::Reject {
                let s = call(
                    c,
                    MysqlTxPrepare,
                    &[&tx, &text("SELECT ? AS review_sql_sentinel"), &MS],
                );
                call(
                    c,
                    MysqlBindText,
                    &[&s, &ZERO, &text("review_bound_sentinel")],
                );
                fail(c, MysqlQuery, &[&s, &MS], "DB_CONSTRAINT");
                call(c, MysqlStatementClose, &[&s]);
                fail(c, MysqlCommit, &[&tx, &MS], "DB_STATE");
                call(c, MysqlRollback, &[&tx, &MS]);
                call(c, MysqlClose, &[&conn]);
            } else {
                fail(c, MysqlCommit, &[&tx, &MS], "DB_OUTCOME_UNKNOWN");
                fail(c, MysqlCommit, &[&tx, &MS], "X06-RUNTIME-025");
            }
        });
    }
}

#[test]
/// A malformed write confirmation retires the connection just like a lost COMMIT confirmation.
fn malformed_execute_acknowledgement_has_unknown_outcome() {
    run(Mode::MalformedWrite, || {
        let c = &MysqlContext::default();
        let conn = connect(c);
        let stmt = call(
            c,
            MysqlPrepare,
            &[&conn, &text("INSERT INTO items (v) VALUES (?)"), &MS],
        );
        fail(c, MysqlExec, &[&stmt, &MS], "DB_BIND");
        bind(c, &stmt);
        fail(c, MysqlExec, &[&stmt, &MS], "DB_OUTCOME_UNKNOWN");
        fail(c, MysqlPing, &[&conn, &MS], "X06-RUNTIME-025");
    });
}

#[test]
/// Drive a stalled operation to its timeout or request cancellation.
fn cancellation_and_timeout_abort_io() {
    for cancel in [false, true] {
        run(Mode::Stall, || {
            let c = &MysqlContext::default();
            let conn = connect(c);
            if cancel {
                let start = std::time::Instant::now();
                let r = c.execute(MysqlPing, &[&conn, &MS], CAP, || {
                    if start.elapsed().as_millis() > 40 {
                        Err(17)
                    } else {
                        Ok(())
                    }
                });
                assert!(matches!(r, Err(Failure::Interrupted(17))));
            } else {
                fail(c, MysqlPing, &[&conn, &V::Int(50)], "DB_TIMEOUT");
            }
            fail(c, MysqlPing, &[&conn, &MS], "X06-RUNTIME-025");
        });
    }
}

#[test]
/// Exercise binary result conversion and decoder size bounds.
fn binary_cells_and_budgets() {
    use codec::*;
    let request = DbHost::global().request(CAP).unwrap();
    let mut checkpoint = || Ok(());
    let mut budget = Budget::new(&mut checkpoint);
    let mut decode = |packet: &[u8], cols: &[Column], decoded| {
        row(
            packet,
            cols,
            &mut { decoded },
            &mut request.memory(xiao_runtime_db::Driver::Mysql),
            &mut budget,
        )
    };
    let cols = [
        (6, 0, 63),
        (1, 0, 63),
        (8, 32, 63),
        (5, 0, 63),
        (253, 0, 45),
        (252, 0, 63),
        (1, 0, 63),
    ]
    .map(|(kind, flags, charset)| Column {
        name: String::new(),
        kind,
        flags,
        charset,
    });
    let mut packet = vec![0, 4, 1, 255];
    packet.extend(u64::MAX.to_le_bytes());
    packet.extend(1.25f64.to_le_bytes());
    packet.extend([2, 0xc3, 0xa9, 2, 0, 255]);
    let cells = decode(&packet, &cols, 0).unwrap();
    assert!(
        cells
            == [
                Value::Null,
                Value::Int(-1),
                Value::UInt(u64::MAX),
                Value::Float(1.25),
                Value::Text("\u{e9}".into()),
                Value::Bytes(vec![0, 255]),
                Value::Null
            ]
    );
    assert!(matches!(
        decode(&packet, &cols, MAX_RESULT),
        Err(Error::Limit)
    ));
    assert!(matches!(
        decode(&[0, 0, 1, 255], &cols[4..5], 0),
        Err(Error::Encoding)
    ));
    assert!(matches!(
        decode(&[0, 0, 253, 1, 0, 4], &cols[4..5], 0),
        Err(Error::Limit)
    ));
    assert_eq!(count(&[65]), Err(Error::Limit));
    assert_eq!(count(&[252, 1]), Err(Error::Protocol));
    assert_eq!(
        prepare_ok(&[0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0]),
        Err(Error::Limit)
    );
    assert_eq!(server_error(b"\xff\x26\x04#HY000"), Error::Server);
    assert_eq!(server_error(b"\xff\x26\x04#2300!"), Error::Protocol);
    let bound = execute(
        9,
        &[
            Value::Null,
            Value::Bool(true),
            Value::Text("a".into()),
            Value::Bytes(vec![0]),
        ]
        .map(Some),
        &request,
        &mut budget,
    )
    .unwrap();
    assert_eq!(
        &bound[10..],
        &[1, 1, 6, 0, 1, 0, 253, 0, 252, 0, 1, 1, 97, 1, 0]
    );
    let mut values: Vec<_> = (0..4)
        .map(|_| Some(Value::Bytes(vec![0; MAX_FIELD])))
        .collect();
    assert!(execute(1, &values, &request, &mut budget).is_ok());
    values.push(Some(Value::Int(1)));
    assert!(matches!(
        execute(1, &values, &request, &mut budget),
        Err(Error::Limit)
    ));
    assert_eq!(
        server_error(b"\xff\x19\x04#42000unknown database"),
        Error::NotFound
    );
    assert_eq!(
        server_error(b"\xff\x19\x04#HY000unknown database"),
        Error::Server
    );
    assert_eq!(
        server_error(b"\xff\x7a\x04#42S02missing table"),
        Error::NotFound
    );
    assert_eq!(
        server_error(b"\xff\x7a\x04#42000missing table"),
        Error::Server
    );
    assert_eq!(
        server_error(b"\xff\x19\x04#4200!unknown database"),
        Error::Protocol
    );
}

#[test]
/// Exercise deterministic malformed packets through every bounded row and length decoder.
fn malformed_packet_property_matrix() {
    let columns = [Column {
        name: String::new(),
        kind: 253,
        flags: 0,
        charset: 45,
    }];
    for seed in 0..4096u32 {
        let length = ((seed.wrapping_mul(1_103_515_245).wrapping_add(12_345) >> 16) % 256) as usize;
        let mut packet = Vec::with_capacity(length + 8);
        let mut value = seed;
        for _ in 0..length {
            value = value.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            packet.push((value >> 24) as u8);
        }
        let result = std::panic::catch_unwind(|| {
            let mut cursor = super::codec::Cursor(&packet);
            let _ = cursor.field();
            let _ = server_error(&packet);
            let _ = count(&packet);
            let _ = prepare_ok(&packet);
            let _ = eof(&packet, false);
            let request = DbHost::global().request(CAP).unwrap();
            let mut memory = request.memory(xiao_runtime_db::Driver::Mysql);
            let mut decoded = 0;
            let mut checkpoint = || Ok(());
            let mut budget = Budget::new(&mut checkpoint);
            let _ = super::codec::column(&packet, &mut decoded, false, &mut memory, &mut budget);
            let _ = super::codec::row(&packet, &columns, &mut decoded, &mut memory, &mut budget);
        });
        assert!(result.is_ok(), "decoder panicked for seed {seed}");
    }
}

#[test]
/// Round-trip every MySQL length-prefix transition and reject reserved and oversized encodings.
fn field_length_prefix_boundaries() {
    for length in [
        0usize,
        250,
        251,
        255,
        256,
        65535,
        65536,
        super::codec::MAX_FIELD,
    ] {
        let mut packet = Vec::with_capacity(length + 4);
        match length {
            0..=250 => packet.push(length as u8),
            251..=65535 => {
                packet.push(252);
                packet.extend_from_slice(&(length as u16).to_le_bytes());
            }
            _ => {
                packet.push(253);
                packet.extend_from_slice(&(length as u32).to_le_bytes()[..3]);
            }
        }
        packet.resize(packet.len() + length, b'v');
        let mut cursor = super::codec::Cursor(&packet);
        assert_eq!(cursor.field().unwrap().len(), length);
        cursor.end().unwrap();
    }
    for packet in [
        &[251][..],
        &[252][..],
        &[253, 0, 0][..],
        &[254, 0, 0, 0, 0, 0, 0, 0][..],
        &[253, 1, 0, 4][..],
        &[254, 255, 255, 255, 255, 255, 255, 255, 255][..],
    ] {
        assert!(super::codec::Cursor(packet).field().is_err());
    }
    assert_eq!(
        super::codec::Cursor(&[253, 1, 0, 4]).field(),
        Err(Error::Limit)
    );
}

#[test]
/// Verify that unwinding out of a host connector leaves the context available for another connect.
fn host_unwind_releases_reserved_handle() {
    use std::panic::{AssertUnwindSafe, catch_unwind};

    let context = MysqlContext::default();
    let mut profile = Profile::fixture("127.0.0.1:1".parse().unwrap());
    profile.dial = |_, _| panic!("fixture dial callback panicked");
    with_profile("example", profile, || {
        assert!(catch_unwind(AssertUnwindSafe(|| connect(&context))).is_err());
        fail(
            &context,
            MysqlConnect,
            &[&text("example"), &MS],
            "DB_CONFIG",
        );
    })
    .unwrap();

    run(Mode::Fast, || {
        let conn = connect(&context);
        call(&context, MysqlClose, &[&conn]);
    });
}

#[test]
/// Verify that a host connector failure is reported without the host-provided sentinel.
fn host_dial_failure_is_redacted() {
    let mut profile = Profile::fixture("127.0.0.1:1".parse().unwrap());
    profile.dial = |_, _| Err(Error::Capability("private-host-sentinel"));
    with_profile("example", profile, || {
        fail(
            &MysqlContext::default(),
            MysqlConnect,
            &[&text("example"), &MS],
            "DB_CONNECT",
        );
    })
    .unwrap();
}

#[test]
/// Exercise native slot ownership and the intersection of requested and host capabilities.
fn native_slots_and_authorization_ceiling() {
    use xiao_runtime::component_support::native::testing::owned_value;
    use xiao_runtime_abi::*;
    thread_local! {
        static OUTER_CONN: std::cell::Cell<*const XiaoValue> = const {
            std::cell::Cell::new(std::ptr::null())
        };
    }
    /// Guard for a test-owned ABI slot.
    struct Owned(XiaoValue);
    impl Drop for Owned {
        /// Release the slot payload when the native ABI test guard is dropped.
        fn drop(&mut self) {
            unsafe { xiao_runtime_value_release_strong(&mut self.0) }
        }
    }
    /// Read the current native error snapshot and assert its stable code.
    fn error(expected: &str) {
        let mut error = Owned(XiaoValue::none());
        let mut bytes = XiaoAbiBytes {
            ptr: std::ptr::null(),
            len: 0,
        };
        unsafe {
            assert_eq!(xiao_runtime_error_take(&mut error.0), 0);
            assert_eq!(xiao_runtime_error_code(&error.0, &mut bytes), 0);
            assert_eq!(
                std::slice::from_raw_parts(bytes.ptr, bytes.len),
                expected.as_bytes()
            );
        }
    }
    /// Exercise a native call under a grant that denies database access.
    extern "C" fn denied() -> i32 {
        std::panic::catch_unwind(|| unsafe {
            let profile = Owned(owned_value(&text("example")).unwrap());
            let ms = XiaoValue::int(3000);
            let mut out = Owned(XiaoValue::int(42));
            assert_eq!(
                xiao_runtime_mysql_connect(&profile.0, &ms, &mut out.0, CAP),
                6
            );
            error("X06-RUNTIME-026");
            assert_eq!(out.0.tag, XiaoValueTag::Int);
            assert_eq!(out.0.payload.i64_value, 42);
            let overlap = &raw mut out.0;
            assert_eq!(
                xiao_runtime_mysql_connect(&profile.0, overlap, overlap, CAP),
                2
            );
            error("X06-RUNTIME-012");
            0
        })
        .unwrap_or(99)
    }
    /// Exercise native operations with the fixture grant and preserve the outer handle for the nested call.
    extern "C" fn allowed() -> i32 {
        std::panic::catch_unwind(|| unsafe {
            let profile = Owned(owned_value(&text("example")).unwrap());
            let ms = XiaoValue::int(2000);
            let mut conn = Owned(XiaoValue::none());
            let mut out = Owned(XiaoValue::int(7));
            assert_eq!(
                xiao_runtime_mysql_connect(&profile.0, &ms, &mut conn.0, CAP),
                0
            );
            assert_eq!(conn.0.tag, XiaoValueTag::MysqlConn);
            OUTER_CONN.set(&conn.0);
            let nested = xiao_runtime_env_run_injected(Some(foreign), std::ptr::null(), 0, 0x7f);
            OUTER_CONN.set(std::ptr::null());
            assert_eq!(nested, 0);
            assert_eq!(xiao_runtime_mysql_ping(&conn.0, &ms, &mut out.0, 0x200), 6);
            error("X06-RUNTIME-026");
            assert_eq!(out.0.payload.i64_value, 7);
            assert_eq!(xiao_runtime_mysql_ping(&conn.0, &ms, &mut out.0, CAP), 0);
            assert_eq!(xiao_runtime_mysql_close(&conn.0, &mut out.0, CAP), 0);
            assert_ne!(xiao_runtime_mysql_ping(&conn.0, &ms, &mut out.0, CAP), 0);
            error("X06-RUNTIME-025");
            0
        })
        .unwrap_or(99)
    }
    /// Try the outer scope connection from a distinct native execution scope.
    extern "C" fn foreign() -> i32 {
        std::panic::catch_unwind(|| unsafe {
            let mut out = Owned(XiaoValue::int(7));
            let ms = XiaoValue::int(2000);
            let conn = OUTER_CONN.get();
            assert_ne!(xiao_runtime_mysql_ping(conn, &ms, &mut out.0, CAP), 0);
            error("X06-RUNTIME-025");
            assert_eq!(out.0.payload.i64_value, 7);
            0
        })
        .unwrap_or(99)
    }
    run(Mode::Fast, || unsafe {
        assert_eq!(denied(), 0);
        assert_eq!(
            xiao_runtime_env_run_injected(Some(denied), std::ptr::null(), 0, 0x7f),
            0
        );
        assert_eq!(
            xiao_runtime_env_run_injected(Some(allowed), std::ptr::null(), 0, CAP),
            0
        );
    });
}
