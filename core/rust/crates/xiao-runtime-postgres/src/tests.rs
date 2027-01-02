//! Deterministic protocol and lifecycle tests, never dependent on an installed service.
use super::*;
use fixture::{command, receive, send, serve, terminate};
use std::{
    io::{Read, Write},
    net::TcpListener,
    sync::{Arc, mpsc},
    time::{Duration, Instant},
};
use xiao_intrinsics::{PostgresOperation, PostgresOperation::*};
use xiao_runtime::{RuntimeValue as V, component_support::native, time::TimeContext};

const MASK: u64 = 0x30a;
fn context() -> PgContext {
    PgContext::new(Arc::new(TimeContext::host()))
}
fn string(s: &str) -> V {
    V::new_string(s).unwrap()
}
fn call(c: &PgContext, op: PostgresOperation, args: &[&V]) -> Result<V> {
    c.execute(op, args, MASK, || Ok::<_, ()>(()))
        .map_err(|e| match e {
            Failure::Runtime(e) => e,
            _ => panic!(),
        })
}
fn connect(c: &PgContext) -> V {
    call(c, DbPostgresConnect, &[&string("tutorial"), &V::Int(5000)]).unwrap()
}

#[test]
fn framing_before_allocation() {
    let mut remaining = 1 << 20;
    for size in [i32::MIN, -1, 0, 3, 1 << 20, i32::MAX] {
        assert!(wire::payload_size(size, 1 << 20, &mut remaining).is_err());
    }
    assert_eq!(
        wire::payload_size((1 << 20) - 1, 1 << 20, &mut remaining).unwrap(),
        (1 << 20) - 5
    );
    assert_eq!(remaining, 0);
    assert!(wire::payload_size(4, 1 << 20, &mut remaining).is_err());
    assert!(wire::Reader(&[0; 4]).take(usize::MAX).is_err());
}

#[test]
fn sqlstate_is_the_only_diagnostic_input() {
    for (code, expected) in [
        ("23505", "DB_UNIQUE"),
        ("23503", "DB_FOREIGN_KEY"),
        ("28P01", "DB_AUTH_FAILED"),
        ("42501", "DB_PERMISSION_DENIED"),
        ("40001", "DB_SERIALIZATION"),
        ("57014", "DB_QUERY_CANCELED"),
        ("08007", "DB_OUTCOME_UNKNOWN"),
        ("42P01", "DB_UNDEFINED_TABLE"),
        ("99999", "DB_SERVER_ERROR"),
    ] {
        let packet = format!("SERROR\0C{code}\0MDO_NOT_LOG\0DROW_SENTINEL\0\0");
        let (code, fatal) = wire::server_error(packet.as_bytes()).unwrap();
        assert_eq!(code, expected);
        assert!(!fatal);
        let diagnostic = format!("{:?}", error(code));
        assert!(!diagnostic.contains("DO_NOT_LOG") && !diagnostic.contains("ROW_SENTINEL"));
    }
    for message in [
        b"\0".as_slice(),
        b"C28p01\0\0",
        b"C42501\0C23505\0\0",
        b"C00000\0",
        b"C28000\0\0extra",
    ] {
        assert!(wire::server_error(message).is_err());
    }
}

#[test]
fn slots_and_sql_bounds() {
    let mut check = || Ok(());
    let mut budget = Budget::new(&mut check);
    for sql in [
        "SELECT $1, $3",
        "SELECT $0",
        "SELECT $257",
        "--comment\nSELECT 1",
        "SELECT 1; COMMIT",
        "SELECT $1, ?",
        "SET x=1",
        "SELECT pg_sleep(1)",
        "INSERT INTO t SELECT pg_sleep(1)",
        "SELECT $1\0",
    ] {
        assert!(query::template(sql, &mut budget).is_err());
    }
    assert_eq!(
        query::template("SELECT $2, $1, $1", &mut budget).unwrap(),
        ("SELECT", 2)
    );
    let mut sql = "SELECT $1".to_owned();
    sql.push_str(&" ".repeat(MAX_SQL - sql.len()));
    assert!(query::template(&sql, &mut budget).is_ok());
    sql.push(' ');
    assert_eq!(
        query::template(&sql, &mut budget).unwrap_err().code(),
        "DB_LIMIT_EXCEEDED"
    );
}

#[test]
fn no_grant_no_profile_and_interruption_precedes_io() {
    let c = context();
    let args = [&string("tutorial"), &V::Int(3000)];
    with_profiles(
        |_| panic!("unexpected provider"),
        || {
            for mask in [0, 0x7f, 0x10a, 0x302, 0x308, 0x20a] {
                let failure = c.execute(DbPostgresConnect, &args, mask, || {
                    panic!("unexpected checkpoint")
                });
                assert!(
                    matches!(failure,Err(Failure::<()>::Runtime(e)) if e.code()=="X06-RUNTIME-026")
                );
            }
            assert!(matches!(
                c.execute(DbPostgresConnect, &args, MASK, || Err(9)),
                Err(Failure::Interrupted(9))
            ));
        },
    );
}

fn assert_no_plaintext(reply: &'static [u8]) {
    let server = TcpListener::bind("127.0.0.1:0").unwrap();
    let peer = server.local_addr().unwrap();
    let worker = std::thread::spawn(move || {
        let (mut stream, _) = server.accept().unwrap();
        stream
            .set_read_timeout(Some(Duration::from_secs(2)))
            .unwrap();
        let mut ssl = [0; 8];
        stream.read_exact(&mut ssl).unwrap();
        assert_eq!(ssl, transport::SSL_REQUEST);
        stream.write_all(reply).unwrap();
        assert!(!matches!(stream.read(&mut [0]), Ok(1)));
    });
    let c = context();
    with_profiles(
        move |_| {
            Some(Profile {
                peer,
                host: fixture::NAME.into(),
                database: "test".into(),
                user: "test".into(),
                password: Zeroizing::new(vec![65; 16]),
            })
        },
        || {
            assert_eq!(
                call(&c, DbPostgresConnect, &[&string("tutorial"), &V::Int(3000)])
                    .unwrap_err()
                    .code(),
                "DB_TLS_FAILED"
            );
        },
    );
    worker.join().unwrap();
}

#[test]
fn no_plaintext_on_ssl_refusal_or_extra_bytes() {
    assert_no_plaintext(b"N");
    assert_no_plaintext(b"Sx");
}

#[test]
fn rejects_unsupported_auth_and_invalid_server_signature() {
    use fixture::{authenticate, serve_with_auth};

    for (challenge, expected) in [
        (b"\0\0\0\0".as_slice(), "DB_AUTH_UNSUPPORTED"),
        (b"\0\0\0\x03", "DB_AUTH_UNSUPPORTED"),
        (b"\0\0\0\x05salt", "DB_AUTH_UNSUPPORTED"),
        (b"\0\0\0\x0aSCRAM-SHA-256-PLUS\0\0", "DB_AUTH_UNSUPPORTED"),
        (b"", "DB_AUTH_FAILED"),
    ] {
        serve_with_auth(
            move |p, password| {
                if challenge.is_empty() {
                    authenticate(p, password, false);
                } else {
                    receive(p, 0);
                    send(p, b'R', challenge);
                }
            },
            |p| assert!(!matches!(p.read(&mut [0]), Ok(1))),
            || {
                let c = context();
                let failure =
                    call(&c, DbPostgresConnect, &[&string("tutorial"), &V::Int(2000)]).unwrap_err();
                assert_eq!(failure.code(), expected);
            },
        );
    }
}

#[test]
fn invalid_wire_frame_retires_connection() {
    for (frame, expected) in [
        (b"Z\xff\xff\xff\xff".as_slice(), "DB_PROTOCOL"),
        (b"Z\0\x01\0\0", "DB_LIMIT_EXCEEDED"),
        (b"Z\0\0\0\x05", "DB_CONNECTION_LOST"),
    ] {
        serve(
            move |p| {
                receive(p, b'S');
                p.write_all(frame).unwrap();
                p.flush().unwrap();
            },
            || {
                let c = context();
                let conn = connect(&c);
                let ms = V::Int(2000);
                assert_eq!(
                    call(&c, DbPostgresPing, &[&conn, &ms]).unwrap_err().code(),
                    expected
                );
                assert_eq!(
                    call(&c, DbPostgresPing, &[&conn, &ms]).unwrap_err().code(),
                    "X06-RUNTIME-025"
                );
            },
        );
    }
}

#[test]
fn timeout_and_cancel_retire_the_socket() {
    for cancel in [false, true] {
        serve(
            |p| {
                receive(p, b'S');
                assert!(!matches!(p.read(&mut [0]), Ok(1)));
            },
            || {
                let c = context();
                let conn = connect(&c);
                let start = Instant::now();
                let response = c.execute(
                    DbPostgresPing,
                    &[&conn, &V::Int(if cancel { 1000 } else { 60 })],
                    MASK,
                    || {
                        if cancel && start.elapsed() > Duration::from_millis(40) {
                            Err(27)
                        } else {
                            Ok(())
                        }
                    },
                );
                if cancel {
                    assert!(matches!(response, Err(Failure::Interrupted(27))));
                } else {
                    assert!(matches!(response,Err(Failure::Runtime(e)) if e.code()=="DB_TIMEOUT"));
                }
                assert_eq!(
                    call(&c, DbPostgresPing, &[&conn, &V::Int(10)])
                        .unwrap_err()
                        .code(),
                    "X06-RUNTIME-025"
                );
            },
        );
    }
}

#[test]
fn first_response_uses_operation_deadline() {
    serve(
        |p| {
            receive(p, b'S');
            std::thread::sleep(Duration::from_millis(1250));
            send(p, b'Z', b"I");
            terminate(p);
        },
        || {
            let c = context();
            let conn = connect(&c);
            let ms = V::Int(3000);
            assert_eq!(
                call(&c, DbPostgresPing, &[&conn, &ms]).unwrap(),
                V::Bool(true)
            );
            call(&c, DbPostgresClose, &[&conn, &V::Int(2000)]).unwrap();
        },
    );
}

#[test]
fn server_error_survives_truncated_sync() {
    serve(
        |p| {
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'E', b"SERROR\0C23505\0MREDACTION_SENTINEL\0\0");
        },
        || {
            let c = context();
            let conn = connect(&c);
            let ms = V::Int(2000);
            let e = call(&c, DbPostgresPrepare, &[&conn, &string("SELECT 1"), &ms]).unwrap_err();
            assert_eq!(e.code(), "DB_UNIQUE");
            assert_eq!(e.suppressed()[0].code(), "DB_CONNECTION_LOST");
            assert!(!format!("{e:?}").contains("REDACTION_SENTINEL"));
            assert_eq!(
                call(&c, DbPostgresPing, &[&conn, &ms]).unwrap_err().code(),
                "X06-RUNTIME-025"
            );
        },
    );
}

#[test]
fn portal_description_is_checked_before_execute() {
    serve(
        |p| {
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'1', &[]);
            send(p, b't', b"\0\0");
            send(p, b'n', &[]);
            send(p, b'Z', b"I");
            receive(p, b'B');
            receive(p, b'D');
            receive(p, b'H');
            send(p, b'2', &[]);
            // The statement was described as having no rows. Reject a portal claiming a row.
            send(
                p,
                b'T',
                b"\0\x01value\0\0\0\0\0\0\0\0\0\0\x14\0\x08\xff\xff\xff\xff\0\x01",
            );
            assert!(!matches!(p.read(&mut [0]), Ok(1)));
        },
        || {
            let c = context();
            let conn = connect(&c);
            let ms = V::Int(2000);
            let stmt = call(
                &c,
                DbPostgresPrepare,
                &[&conn, &string("DELETE FROM t"), &ms],
            )
            .unwrap();
            assert_eq!(
                call(&c, DbPostgresExec, &[&stmt, &ms]).unwrap_err().code(),
                "DB_PROTOCOL"
            );
            assert_eq!(
                call(&c, DbPostgresPing, &[&conn, &ms]).unwrap_err().code(),
                "X06-RUNTIME-025"
            );
        },
    );
}

#[test]
fn bind_error_resynchronizes_without_execute() {
    serve(
        |p| {
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'1', &[]);
            send(p, b't', b"\0\0");
            send(p, b'n', &[]);
            send(p, b'Z', b"I");
            receive(p, b'B');
            receive(p, b'D');
            receive(p, b'H');
            send(p, b'E', b"SERROR\0C22000\0MREDACTION_SENTINEL\0\0");
            receive(p, b'S');
            send(p, b'Z', b"I");
            receive(p, b'C');
            receive(p, b'S');
            send(p, b'3', &[]);
            send(p, b'Z', b"I");
            terminate(p);
        },
        || {
            let c = context();
            let conn = connect(&c);
            let ms = V::Int(2000);
            let stmt = call(
                &c,
                DbPostgresPrepare,
                &[&conn, &string("DELETE FROM t"), &ms],
            )
            .unwrap();
            let failure = call(&c, DbPostgresExec, &[&stmt, &ms]).unwrap_err();
            assert_eq!(failure.code(), "DB_DATA");
            assert!(failure.suppressed().is_empty());
            assert!(!format!("{failure:?}").contains("REDACTION_SENTINEL"));
            call(&c, DbPostgresStmtClose, &[&stmt, &ms]).unwrap();
            call(&c, DbPostgresClose, &[&conn, &ms]).unwrap();
        },
    );
}

#[test]
fn materialization_enforces_row_limit_without_partial_result() {
    for count in [MAX_ROWS, MAX_ROWS + 1] {
        serve(
            move |p| {
                receive(p, b'P');
                receive(p, b'D');
                receive(p, b'S');
                send(p, b'1', &[]);
                send(p, b't', b"\0\0");
                let mut desc =
                    b"\0\x01value\0\0\0\0\0\0\0\0\0\0\x14\0\x08\xff\xff\xff\xff\0\0".to_vec();
                send(p, b'T', &desc);
                send(p, b'Z', b"I");
                receive(p, b'B');
                receive(p, b'D');
                receive(p, b'H');
                send(p, b'2', &[]);
                *desc.last_mut().unwrap() = 1;
                send(p, b'T', &desc);
                receive(p, b'E');
                receive(p, b'S');
                let row = b"D\0\0\0\x0a\0\x01\xff\xff\xff\xff";
                p.write_all(&row.repeat(count)).unwrap();
                p.flush().unwrap();
                if count == MAX_ROWS {
                    send(p, b'C', format!("SELECT {count}\0").as_bytes());
                    send(p, b'Z', b"I");
                    terminate(p);
                } else {
                    assert!(!matches!(p.read(&mut [0]), Ok(1)));
                }
            },
            || {
                let c = context();
                let conn = connect(&c);
                let ms = V::Int(2000);
                let stmt = call(&c, DbPostgresPrepare, &[&conn, &string("SELECT 1"), &ms]).unwrap();
                let res = call(&c, DbPostgresQuery, &[&stmt, &ms]);
                if count == MAX_ROWS {
                    let rows = res.unwrap();
                    assert_eq!(
                        call(&c, DbPostgresRowCount, &[&rows]).unwrap(),
                        V::Int(count as i64)
                    );
                    call(&c, DbPostgresClose, &[&conn, &ms]).unwrap();
                } else {
                    assert_eq!(res.unwrap_err().code(), "DB_LIMIT_EXCEEDED");
                    assert_eq!(
                        call(&c, DbPostgresPing, &[&conn, &ms]).unwrap_err().code(),
                        "X06-RUNTIME-025"
                    );
                }
            },
        );
    }
}

#[test]
fn unknown_commit_is_never_replayed() {
    for expires in [false, true] {
        serve(
            move |p| {
                command(p, b"BEGIN\0", b'T');
                assert_eq!(receive(p, b'Q'), b"COMMIT\0");
                if expires {
                    assert!(!matches!(p.read(&mut [0]), Ok(1)));
                }
            },
            || {
                let c = context();
                let conn = connect(&c);
                let ms = V::Int(2000);
                let tx = call(&c, DbPostgresBegin, &[&conn, &ms]).unwrap();
                let commit_ms = if expires { V::Int(250) } else { ms.clone() };
                let err = call(&c, DbPostgresCommit, &[&tx, &commit_ms]).unwrap_err();
                if expires {
                    assert_eq!(err.code(), "DB_TIMEOUT");
                    assert_eq!(err.suppressed()[0].code(), "DB_OUTCOME_UNKNOWN");
                } else {
                    assert_eq!(err.code(), "DB_OUTCOME_UNKNOWN");
                    assert_eq!(err.cause().unwrap().code(), "DB_CONNECTION_LOST");
                }
                assert!(call(&c, DbPostgresCommit, &[&tx, &ms]).is_err());
            },
        );
    }
}

#[test]
fn interrupted_unconfirmed_commit_delivers_unknown_outcome_without_replay() {
    let (committed_tx, committed_rx) = mpsc::sync_channel(1);
    let (cancelled_tx, cancelled_rx) = mpsc::sync_channel(1);

    serve(
        move |p| {
            command(p, b"BEGIN\0", b'T');
            assert_eq!(receive(p, b'Q'), b"COMMIT\0");
            committed_tx.send(()).unwrap();
            cancelled_rx
                .recv_timeout(Duration::from_secs(4))
                .expect("client cancels only after the server receives COMMIT");
            let mut byte = [0u8; 1];
            assert!(
                !matches!(p.read(&mut byte), Ok(1)),
                "unexpected replay or trailing payload"
            );
        },
        || {
            let context = context();
            let conn = connect(&context);
            let ms = V::Int(2000);
            let tx = call(&context, DbPostgresBegin, &[&conn, &ms]).unwrap();
            let mut cancellation_released = false;
            let mut diagnostic = None;

            let result = context.execute_with_diagnostics(
                DbPostgresCommit,
                &[&tx, &ms],
                MASK,
                || {
                    if !cancellation_released && committed_rx.try_recv().is_ok() {
                        cancellation_released = true;
                        cancelled_tx
                            .send(())
                            .expect("the PostgreSQL peer is waiting for client cancellation");
                    }
                    if cancellation_released {
                        Err("root cancellation")
                    } else {
                        Ok(())
                    }
                },
                |error| diagnostic = Some(error),
            );

            assert!(matches!(
                result,
                Err(Failure::Interrupted("root cancellation"))
            ));
            assert_eq!(
                diagnostic.as_ref().map(RuntimeError::code),
                Some("DB_OUTCOME_UNKNOWN")
            );
            assert_eq!(
                call(&context, DbPostgresCommit, &[&tx, &ms])
                    .unwrap_err()
                    .code(),
                "X06-RUNTIME-025"
            );
        },
    );
}

#[test]
fn interrupted_non_write_has_no_outcome_diagnostic() {
    let (written_tx, written_rx) = mpsc::sync_channel(1);

    serve(
        move |p| {
            receive(p, b'S');
            written_tx.send(()).unwrap();
            let mut byte = [0u8; 1];
            assert!(
                !matches!(p.read(&mut byte), Ok(1)),
                "unexpected trailing payload"
            );
        },
        || {
            let context = context();
            let conn = connect(&context);
            let mut diagnostic = None;
            let result = context.execute_with_diagnostics(
                DbPostgresPing,
                &[&conn, &V::Int(1000)],
                MASK,
                || {
                    if written_rx.try_recv().is_ok() {
                        Err("root cancellation")
                    } else {
                        Ok(())
                    }
                },
                |error| diagnostic = Some(error),
            );
            assert!(matches!(
                result,
                Err(Failure::Interrupted("root cancellation"))
            ));
            assert!(diagnostic.is_none());
            assert_eq!(
                call(&context, DbPostgresPing, &[&conn, &V::Int(10)])
                    .unwrap_err()
                    .code(),
                "X06-RUNTIME-025"
            );
        },
    );
}

#[test]
fn failed_transaction_requires_rollback() {
    serve(
        |p| {
            command(p, b"BEGIN\0", b'T');
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'E', b"SERROR\0C23505\0MSECRET_SENTINEL\0\0");
            send(p, b'Z', b"E");
            command(p, b"ROLLBACK\0", b'I');
            terminate(p);
        },
        || {
            let c = context();
            let conn = connect(&c);
            let ms = V::Int(2000);
            let tx = call(&c, DbPostgresBegin, &[&conn, &ms]).unwrap();
            assert!(call(&c, DbPostgresPing, &[&conn, &ms]).is_err());
            let e = call(&c, DbPostgresTxPrepare, &[&tx, &string("SELECT 1"), &ms]).unwrap_err();
            assert_eq!(e.code(), "DB_UNIQUE");
            assert!(!format!("{e:?}").contains("SECRET_SENTINEL"));
            assert_eq!(
                call(&c, DbPostgresCommit, &[&tx, &ms]).unwrap_err().code(),
                "DB_TX_ABORTED"
            );
            call(&c, DbPostgresRollback, &[&tx, &ms]).unwrap();
            assert!(call(&c, DbPostgresRollback, &[&tx, &ms]).is_err());
            call(&c, DbPostgresClose, &[&conn, &ms]).unwrap();
            call(&c, DbPostgresClose, &[&conn, &ms]).unwrap();
        },
    );
}

#[test]
fn binary_dml_bind_and_commit() {
    serve(
        |p| {
            command(p, b"BEGIN\0", b'T');
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'1', &[]);
            send(p, b't', b"\0\x01\0\0\0\x19");
            send(p, b'n', &[]);
            send(p, b'Z', b"T");
            let bind = receive(p, b'B');
            assert!(bind.windows(6).any(|w| w == b"';--$2"));
            receive(p, b'D');
            receive(p, b'H');
            send(p, b'2', &[]);
            send(p, b'n', &[]);
            receive(p, b'E');
            receive(p, b'S');
            send(p, b'C', b"UPDATE 2\0");
            send(p, b'Z', b"T");
            receive(p, b'C');
            receive(p, b'S');
            send(p, b'3', &[]);
            send(p, b'Z', b"T");
            command(p, b"COMMIT\0", b'I');
            terminate(p);
        },
        || {
            let c = context();
            let conn = connect(&c);
            let ms = V::Int(2000);
            let tx = call(&c, DbPostgresBegin, &[&conn, &ms]).unwrap();
            let stmt = call(
                &c,
                DbPostgresTxPrepare,
                &[&tx, &string("UPDATE t SET x = $1"), &ms],
            )
            .unwrap();
            assert!(call(&c, DbPostgresCommit, &[&tx, &ms]).is_err());
            assert!(call(&c, DbPostgresQuery, &[&stmt, &ms]).is_err());
            assert!(call(&c, DbPostgresExec, &[&stmt, &ms]).is_err());
            let args = [&stmt, &V::Int(1), &string("';--$2")];
            call(&c, DbPostgresBindText, &args).unwrap();
            assert!(call(&c, DbPostgresBindText, &args).is_err());
            let rows = call(&c, DbPostgresExec, &[&stmt, &ms]).unwrap();
            assert!(call(&c, DbPostgresExec, &[&stmt, &ms]).is_err());
            call(&c, DbPostgresStmtClose, &[&stmt, &ms]).unwrap();
            call(&c, DbPostgresCommit, &[&tx, &ms]).unwrap();
            call(&c, DbPostgresClose, &[&conn, &ms]).unwrap();
            assert_eq!(
                call(&c, DbPostgresRowsAffected, &[&rows]).unwrap(),
                V::Int(2)
            );
            assert!(call(&context(), DbPostgresRowsAffected, &[&rows]).is_err());
            call(&c, DbPostgresResultClose, &[&rows]).unwrap();
            assert!(call(&c, DbPostgresRowsAffected, &[&rows]).is_err());
        },
    );
}

#[test]
fn abi_preserves_output_and_other_components() {
    use xiao_runtime_abi::*;
    let _scope = native::testing::enter_scope();
    native::context(|_| 7_u32, |_| Ok(()));
    let mut alias = native::testing::owned_value(&string("tutorial")).unwrap();
    let mut out = XiaoValue::int(42);
    let ms = XiaoValue::int(3000);
    unsafe {
        assert_eq!(
            xiao_runtime_db_postgres_connect(&alias, &ms, &mut out, 0),
            6
        );
        assert_eq!(out.payload.i64_value, 42);
        xiao_runtime_error_clear();
        let p = &raw mut alias;
        assert_eq!(xiao_runtime_db_postgres_connect(p, &ms, p, MASK), 2);
        xiao_runtime_error_clear();
        xiao_runtime_value_release_strong(&mut alias);
    }
    assert_eq!(native::context(|_| 0_u32, |_| Ok(())), 7);
}

#[test]
fn abi_full_mask_needs_a_host_grant() {
    use std::cell::Cell;
    use xiao_runtime_abi::*;

    let observed = Rc::new(Cell::new(false));
    let provider_calls = observed.clone();
    with_profiles(
        move |_| {
            provider_calls.set(true);
            None
        },
        || {
            let mut alias = native::testing::owned_value(&string("tutorial")).unwrap();
            let mut out = XiaoValue::int(42);
            let ms = XiaoValue::int(3000);
            let status = unsafe {
                let status = xiao_runtime_db_postgres_connect(&alias, &ms, &mut out, MASK);
                xiao_runtime_error_clear();
                xiao_runtime_value_release_strong(&mut alias);
                status
            };
            assert_eq!(status, XiaoAbiStatus::RuntimeError.code());
            assert_eq!(unsafe { out.payload.i64_value }, 42);
        },
    );
    assert!(!observed.get());
}

#[test]
fn abi_uses_the_controlled_grant() {
    use xiao_runtime_abi::*;

    extern "C" fn open_close() -> i32 {
        let Ok(value) = V::new_string("tutorial") else {
            return -1;
        };
        let Ok(mut alias) = native::testing::owned_value(&value) else {
            return -1;
        };
        let mut conn = XiaoValue::int(42);
        let mut out = XiaoValue::none();
        let ms = XiaoValue::int(2000);
        unsafe {
            let status = xiao_runtime_db_postgres_connect(&alias, &ms, &mut conn, MASK);
            xiao_runtime_value_release_strong(&mut alias);
            if status != 0 {
                if conn.tag != XiaoValueTag::Int || conn.payload.i64_value != 42 {
                    return -1;
                }
                let mut err = XiaoValue::none();
                let mut code = XiaoAbiBytes {
                    ptr: std::ptr::null(),
                    len: 0,
                };
                let expected = b"X06-RUNTIME-026";
                let denied = xiao_runtime_error_take(&mut err) == 0
                    && xiao_runtime_error_code(&err, &mut code) == 0
                    && code.len == expected.len()
                    && !code.ptr.is_null()
                    && std::slice::from_raw_parts(code.ptr, code.len) == expected;
                xiao_runtime_value_release_strong(&mut err);
                return if denied { status } else { -1 };
            }
            let status = xiao_runtime_db_postgres_close(&conn, &ms, &mut out, MASK);
            xiao_runtime_value_release_strong(&mut conn);
            status
        }
    }

    let run = |grant| unsafe {
        xiao_runtime_env_run_injected(Some(open_close), std::ptr::null(), 0, grant)
    };
    serve(terminate, || {
        assert_eq!(run(MASK & !0x200), XiaoAbiStatus::RuntimeError.code());
        assert_eq!(run(MASK), 0);
    });
}

#[test]
/// A release rolls back and resets the wire before reuse on another thread.
fn pooled_session_resets_before_reuse() {
    serve(
        |p| {
            command(p, b"BEGIN\0", b'T');
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'1', &[]);
            send(p, b't', b"\0\0");
            send(p, b'n', &[]);
            send(p, b'Z', b"T");
            command(p, b"ROLLBACK\0", b'I');
            command(p, b"DISCARD ALL\0", b'I');
            receive(p, b'S');
            send(p, b'Z', b"I");
            command(p, b"DISCARD ALL\0", b'I');
            assert!(!matches!(p.read(&mut [0]), Ok(1)));
        },
        || {
            let request = DbHost::global().request(MASK).unwrap();
            let owner = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
            let other = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
            let pool = owner
                .pool_open("fixture-pool", "tutorial", Some(1), MASK, None, || Ok(()))
                .unwrap();
            let first = owner.acquire(&pool, MASK, None, None, || Ok(())).unwrap();
            assert_eq!(
                other
                    .acquire(&pool, MASK, None, None, || Ok(()))
                    .unwrap_err()
                    .code(),
                "DB_POOL_BUSY"
            );
            let ms = V::Int(1500);
            let tx = call(&owner, DbPostgresBegin, &[&first, &ms]).unwrap();
            let stmt = call(
                &owner,
                DbPostgresTxPrepare,
                &[&tx, &string("DELETE FROM fixtures"), &ms],
            )
            .unwrap();
            owner.release(&first, MASK, None, None, || Ok(())).unwrap();
            assert_eq!(
                call(&owner, DbPostgresExec, &[&stmt, &ms])
                    .unwrap_err()
                    .code(),
                "X06-RUNTIME-025"
            );
            let (profile, _) = profile("tutorial").unwrap();
            std::thread::spawn(move || {
                with_versioned_profiles(
                    move |_| Some(fixture_profile(&profile, 1)),
                    || {
                        let context =
                            PgContext::with_request(Arc::new(TimeContext::host()), request);
                        let proxy = context
                            .pool_attach("fixture-pool", "tutorial", MASK, None, || Ok(()))
                            .unwrap();
                        let second = context
                            .acquire_proxy(&proxy, MASK, None, None, || Ok(()))
                            .unwrap();
                        let ms = V::Int(1500);
                        assert_eq!(
                            call(&context, DbPostgresPing, &[&second, &ms]),
                            Ok(V::Bool(true))
                        );
                        context
                            .release(&second, MASK, None, None, || Ok(()))
                            .unwrap();
                    },
                )
            })
            .join()
            .unwrap();
            owner
                .pool_close(&pool, MASK, None, None, || Ok(()))
                .unwrap();
        },
    );
}

/// Recreate a thread-local fixture profile with the specified credential generation.
fn fixture_profile(profile: &Profile, generation: u64) -> VersionedProfile {
    VersionedProfile {
        profile: Profile {
            host: profile.host.clone(),
            peer: profile.peer,
            database: profile.database.clone(),
            user: profile.user.clone(),
            password: profile.password.clone(),
        },
        credential_generation: generation,
        tls_policy: 1,
    }
}

#[test]
/// Rotation closes the old pool generation and invalidates its attachments.
fn pool_rotation_retires_idle_and_old_proxy() {
    use xiao_runtime_db::PoolStatus;

    serve(
        |p| {
            command(p, b"DISCARD ALL\0", b'I');
            assert!(!matches!(p.read(&mut [0]), Ok(1)));
        },
        || {
            let (profile, _) = profile("tutorial").unwrap();
            let owner = context();
            let pool = owner
                .pool_open("pg", "tutorial", Some(1), MASK, None, || Ok(()))
                .unwrap();
            let proxy = owner
                .pool_attach("pg", "tutorial", MASK, None, || Ok(()))
                .unwrap();
            let conn = owner.acquire(&pool, MASK, None, None, || Ok(())).unwrap();
            owner.release(&conn, MASK, None, None, || Ok(())).unwrap();
            with_versioned_profiles(
                move |_| Some(fixture_profile(&profile, 2)),
                || {
                    assert_eq!(
                        owner
                            .acquire_proxy(&proxy, MASK, None, None, || Ok(()))
                            .unwrap_err()
                            .code(),
                        "DB_TARGET_DENIED"
                    );
                    assert_eq!(pool.status(), PoolStatus::Closed);
                    let replacement = owner
                        .pool_open("pg", "tutorial", Some(1), MASK, None, || Ok(()))
                        .unwrap();
                    assert_eq!(
                        owner
                            .acquire_proxy(&proxy, MASK, None, None, || Ok(()))
                            .unwrap_err()
                            .code(),
                        "DB_POOL_CLOSED"
                    );
                    owner
                        .pool_close(&replacement, MASK, None, None, || Ok(()))
                        .unwrap();
                },
            );
        },
    );
}

#[test]
/// Canceled and timed-out waiters release their tickets and a failed reset evicts the socket.
fn pg_pool_cancel_timeout_and_failed_reset_release_capacity() {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use xiao_runtime_db::Error;

    serve(
        |p| {
            assert_eq!(receive(p, b'Q'), b"DISCARD ALL\0");
            send(p, b'C', b"unexpected\0");
            assert!(!matches!(p.read(&mut [0]), Ok(1)));
        },
        || {
            let request = DbHost::global().request(MASK).unwrap();
            let owner = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
            let pool = owner
                .pool_open("pg", "tutorial", Some(1), MASK, None, || Ok(()))
                .unwrap();
            let conn = owner.acquire(&pool, MASK, None, None, || Ok(())).unwrap();
            let (profile, _) = profile("tutorial").unwrap();
            std::thread::spawn(move || {
                with_versioned_profiles(
                    move |_| Some(fixture_profile(&profile, 1)),
                    || {
                        let context =
                            PgContext::with_request(Arc::new(TimeContext::host()), request);
                        let proxy = context
                            .pool_attach("pg", "tutorial", MASK, None, || Ok(()))
                            .unwrap();
                        let checks = AtomicUsize::new(0);
                        let canceled = context.acquire_proxy(&proxy, MASK, None, None, || {
                            if checks.fetch_add(1, Ordering::Relaxed) >= 6 {
                                return Err(Error::Cancelled.into());
                            }
                            Ok(())
                        });
                        assert_eq!(canceled.unwrap_err().code(), "X06-RUNTIME-027");
                        assert_eq!(
                            context
                                .acquire_proxy(&proxy, MASK, Some(70), None, || Ok(()))
                                .unwrap_err()
                                .code(),
                            "DB_POOL_TIMEOUT"
                        );
                    },
                )
            })
            .join()
            .unwrap();
            assert_eq!(
                owner
                    .release(&conn, MASK, None, None, || Ok(()))
                    .unwrap_err()
                    .code(),
                "DB_PROTOCOL"
            );
            assert_eq!(
                call(&owner, DbPostgresPing, &[&conn, &V::Int(500)])
                    .unwrap_err()
                    .code(),
                "X06-RUNTIME-025"
            );
            owner
                .pool_close(&pool, MASK, None, None, || Ok(()))
                .unwrap();
        },
    );
}

#[test]
/// Both direct connection and pool registration honor an injected grant before profile lookup.
fn shared_grant_is_checked_before_reading_a_profile() {
    let request = DbHost::global().request(0x200).unwrap();
    let context = PgContext::with_request(Arc::new(TimeContext::host()), request);
    with_profiles(
        |_| panic!("authorization must precede profile lookup"),
        || {
            assert_eq!(
                call(
                    &context,
                    DbPostgresConnect,
                    &[&string("tutorial"), &V::Int(100)]
                )
                .unwrap_err()
                .code(),
                "X06-RUNTIME-026"
            );
            assert_eq!(
                context
                    .pool_open("pg", "tutorial", None, MASK, None, || Ok(()))
                    .err()
                    .unwrap()
                    .code(),
                "X06-RUNTIME-026"
            );
        },
    );
}

#[test]
/// Direct PostgreSQL, a PostgreSQL pool and SQLite compete for the eight request slots.
fn shared_connection_limit_applies_to_a_pool_next_to_direct_pg() {
    use xiao_runtime_db::Driver;

    serve(terminate, || {
        let request = DbHost::global().request(MASK).unwrap();
        let sqlite: Vec<_> = (0..7)
            .map(|_| request.connection(Driver::Sqlite, None).unwrap())
            .collect();
        let direct = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
        let owner = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
        let conn = connect(&direct);
        let pool = owner
            .pool_open("pg", "tutorial", Some(1), MASK, None, || Ok(()))
            .unwrap();
        assert_eq!(
            owner
                .acquire(&pool, MASK, None, None, || Ok(()))
                .unwrap_err()
                .code(),
            "DB_LIMIT"
        );
        call(&direct, DbPostgresClose, &[&conn, &V::Int(1500)]).unwrap();
        assert!(request.connection(Driver::Postgres, None).is_ok());
        drop(sqlite);
    });
}

#[test]
/// Reject a valid frame length at the memory boundary before waiting for the payload.
fn incoming_frame_memory_is_reserved_before_the_body_is_read() {
    use xiao_runtime_db::Driver;

    serve(
        |p| {
            receive(p, b'S');
            p.write_all(b"D\0\x0f\xff\xff").unwrap();
            p.flush().unwrap();
            assert!(!matches!(p.read(&mut [0]), Ok(1)));
        },
        || {
            let request = DbHost::global().request(MASK).unwrap();
            let context = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
            let conn = connect(&context);
            let mut held = request.memory(Driver::Postgres);
            held.grow(15 * 1024 * 1024).unwrap();
            assert_eq!(
                call(&context, DbPostgresPing, &[&conn, &V::Int(1500)])
                    .unwrap_err()
                    .code(),
                "DB_LIMIT_EXCEEDED"
            );
            drop(held);
            assert!(
                request
                    .memory(Driver::Postgres)
                    .grow(16 * 1024 * 1024)
                    .is_ok()
            );
        },
    );
}

#[test]
/// Lost autocommit DML confirmation invalidates the connection without replay.
fn unknown_implicit_commit_evicts_without_replay() {
    serve(
        |p| {
            receive(p, b'P');
            receive(p, b'D');
            receive(p, b'S');
            send(p, b'1', &[]);
            send(p, b't', b"\0\0");
            send(p, b'n', &[]);
            send(p, b'Z', b"I");
            receive(p, b'B');
            receive(p, b'D');
            receive(p, b'H');
            send(p, b'2', &[]);
            send(p, b'n', &[]);
            receive(p, b'E');
            receive(p, b'S');
        },
        || {
            let context = context();
            let conn = connect(&context);
            let ms = V::Int(1500);
            let stmt = call(
                &context,
                DbPostgresPrepare,
                &[&conn, &string("DELETE FROM fixtures"), &ms],
            )
            .unwrap();
            assert_eq!(
                call(&context, DbPostgresExec, &[&stmt, &ms])
                    .unwrap_err()
                    .code(),
                "DB_OUTCOME_UNKNOWN"
            );
            assert_eq!(
                call(&context, DbPostgresPing, &[&conn, &ms])
                    .unwrap_err()
                    .code(),
                "X06-RUNTIME-025"
            );
        },
    );
}

#[test]
/// A late in-flight lease keeps charging the request after the pool's drain cutoff.
fn pg_drain_revokes_in_flight_lease_and_charges_until_socket_drops() {
    use std::sync::{
        atomic::{AtomicBool, Ordering},
        mpsc,
    };
    use xiao_runtime_db::{Driver, PoolStatus};

    let ping_received = Arc::new(AtomicBool::new(false));
    let received_on_server = ping_received.clone();
    serve(
        move |p| {
            receive(p, b'S');
            received_on_server.store(true, Ordering::Release);
            assert!(!matches!(p.read(&mut [0]), Ok(1)));
        },
        || {
            let request = DbHost::global().request(MASK).unwrap();
            let held: Vec<_> = (0..7)
                .map(|_| request.connection(Driver::Sqlite, None).unwrap())
                .collect();
            let owner = PgContext::with_request(Arc::new(TimeContext::host()), request.clone());
            let pool = owner
                .pool_open("pg", "tutorial", Some(1), MASK, None, || Ok(()))
                .unwrap();
            let worker_request = request.clone();
            let (profile, _) = profile("tutorial").unwrap();
            let (entered, wait_for_worker) = mpsc::channel();
            let (resume, resume_worker) = mpsc::channel();
            let worker = std::thread::spawn(move || {
                with_versioned_profiles(
                    move |_| Some(fixture_profile(&profile, 1)),
                    || {
                        let context =
                            PgContext::with_request(Arc::new(TimeContext::host()), worker_request);
                        let proxy = context
                            .pool_attach("pg", "tutorial", MASK, None, || Ok(()))
                            .unwrap();
                        let conn = context
                            .acquire_proxy(&proxy, MASK, None, None, || Ok(()))
                            .unwrap();
                        let mut blocked = false;
                        let error = context
                            .execute(DbPostgresPing, &[&conn, &V::Int(1800)], MASK, || {
                                if !blocked && ping_received.load(Ordering::Acquire) {
                                    blocked = true;
                                    entered.send(()).unwrap();
                                    resume_worker.recv_timeout(Duration::from_secs(2)).unwrap();
                                }
                                Ok::<_, ()>(())
                            })
                            .unwrap_err();
                        assert!(
                            matches!(error, Failure::Runtime(error) if error.code() == "DB_POOL_CLOSED")
                        );
                    },
                );
            });
            wait_for_worker
                .recv_timeout(Duration::from_secs(2))
                .unwrap();
            assert_eq!(
                owner
                    .pool_close(&pool, MASK, Some(40), None, || Ok(()))
                    .unwrap_err()
                    .code(),
                "DB_CLOSE_TIMEOUT"
            );
            assert_eq!(pool.status(), PoolStatus::Draining);
            assert!(request.connection(Driver::Postgres, None).is_err());
            resume.send(()).unwrap();
            worker.join().unwrap();
            assert_eq!(pool.status(), PoolStatus::Closed);
            assert!(request.connection(Driver::Postgres, None).is_ok());
            drop(held);
        },
    );
}
