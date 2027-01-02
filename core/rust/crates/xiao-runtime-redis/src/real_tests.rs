//! Opt-in tests for the pinned Redis servers installed by db:services verify.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{Shutdown, SocketAddr, TcpListener, TcpStream};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Barrier};
use std::thread;
use std::time::{Duration, Instant};

use xiao_intrinsics::{CAPABILITY_DATABASE, RedisOperation as Op};
use xiao_runtime::data_intrinsics::Failure as ExecutionFailure;
use xiao_runtime::{RuntimeCancellation, RuntimeError, RuntimeValue as V, StringHandle};
use xiao_runtime_db::{Driver, Error, PoolStatus, Resource};

use crate::dispatch::tests::{AUTHORIZED as MASK, WAIT, accept, byte_args, read_command};
use crate::{DbHost, Failure, RedisContext, RedisControl, RedisProfile, with_profiles};

const PORT: i64 = 16379;
const TLS_PORT: u16 = 16380;
const CONTROL: RedisControl<'_> = RedisControl {
    deadline: None,
    wake: None,
};

/// Observe process residency and open descriptors while overlapping the fixed-peer workers.
fn process_resources() -> Option<(u64, usize)> {
    #[cfg(target_os = "linux")]
    {
        let status = std::fs::read_to_string("/proc/self/status").ok()?;
        let resident = status
            .lines()
            .find_map(|line| line.strip_prefix("VmRSS:"))?
            .split_whitespace()
            .next()?
            .parse::<u64>()
            .ok()?
            .checked_mul(1024)?;
        let descriptors = std::fs::read_dir("/proc/self/fd").ok()?.count();
        Some((resident, descriptors))
    }
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        /// Layout returned by Windows PSAPI for current and peak working set.
        struct Counters {
            cb: u32,
            faults: u32,
            peak: usize,
            current: usize,
            other: [usize; 6],
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
            fn GetProcessHandleCount(process: *mut std::ffi::c_void, count: *mut u32) -> i32;
        }
        #[link(name = "psapi")]
        unsafe extern "system" {
            fn GetProcessMemoryInfo(
                process: *mut std::ffi::c_void,
                counters: *mut Counters,
                size: u32,
            ) -> i32;
        }
        let process = unsafe { GetCurrentProcess() };
        let mut counters = Counters {
            cb: std::mem::size_of::<Counters>() as u32,
            faults: 0,
            peak: 0,
            current: 0,
            other: [0; 6],
        };
        let observed = unsafe {
            GetProcessMemoryInfo(
                process,
                &mut counters,
                std::mem::size_of::<Counters>() as u32,
            )
        };
        let mut handles = 0;
        let handles_observed = unsafe { GetProcessHandleCount(process, &mut handles) };
        if observed == 0 || handles_observed == 0 {
            return None;
        }
        Some((counters.current as u64, handles as usize))
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows")))]
    {
        None
    }
}

fn string(s: &str) -> V {
    V::Str(StringHandle::new(s).unwrap())
}

fn invoke(context: &RedisContext, op: Op, args: &[&V]) -> Result<V, RuntimeError> {
    context
        .execute(op, args, MASK, None, || Ok::<_, ()>(()))
        .map_err(|error| match error {
            Failure::Runtime(error) => error,
            Failure::Interrupted(()) => unreachable!("no interruption requested"),
        })
}

fn connect(context: &RedisContext, port: i64) -> V {
    invoke(
        context,
        Op::RedisConnectLocal,
        &[
            &string("127.0.0.1"),
            &V::Int(port),
            &V::Int(0),
            &V::Int(2000),
        ],
    )
    .unwrap()
}

/// Return the classified error when the Redis connection limit is exhausted.
fn connect_failure(context: &RedisContext, port: i64) -> RuntimeError {
    invoke(
        context,
        Op::RedisConnectLocal,
        &[
            &string("127.0.0.1"),
            &V::Int(port),
            &V::Int(0),
            &V::Int(1000),
        ],
    )
    .unwrap_err()
}

fn command(
    context: &RedisContext,
    conn: &V,
    verb: &str,
    args: &[&[u8]],
) -> Result<V, RuntimeError> {
    invoke(
        context,
        Op::RedisCommand,
        &[conn, &string(verb), &byte_args(args), &V::Int(1000)],
    )
}

fn scalar(context: &RedisContext, result: V) -> i64 {
    let value = invoke(context, Op::RedisFetchInt, &[&result, &V::Int(0)]).unwrap();
    invoke(context, Op::RedisResultClose, &[&result]).unwrap();
    let V::Int(value) = value else {
        panic!("expected a Redis integer")
    };
    value
}

fn bytes(context: &RedisContext, result: &V, index: i64) -> Vec<u8> {
    let V::Array(values) = invoke(context, Op::RedisFetchBytes, &[result, &V::Int(index)]).unwrap()
    else {
        panic!("expected Redis bytes")
    };
    values
        .with_elements(|values| {
            values
                .iter()
                .map(|value| {
                    let V::Int(value) = value else {
                        panic!("expected a byte")
                    };
                    u8::try_from(*value).unwrap()
                })
                .collect()
        })
        .unwrap()
}

fn ping(context: &RedisContext, conn: &V) -> Result<V, RuntimeError> {
    invoke(context, Op::RedisPing, &[conn, &V::Int(1000)])
}

fn upstream() -> BufReader<TcpStream> {
    let addr: SocketAddr = format!("127.0.0.1:{PORT}").parse().unwrap();
    let socket = TcpStream::connect_timeout(&addr, WAIT).unwrap();
    socket.set_read_timeout(Some(WAIT)).unwrap();
    socket.set_write_timeout(Some(WAIT)).unwrap();
    BufReader::new(socket)
}

#[test]
#[ignore = "requires Docker db:services verify"]
fn real_redis_commands_and_shared_pool_limits() {
    let request = DbHost::global().request(MASK).unwrap();
    let context = RedisContext::for_request(request.clone());
    assert_eq!(
        invoke(
            &context,
            Op::RedisConnectLocal,
            &[
                &string("127.0.0.1"),
                &V::Int(PORT),
                &V::Int(1),
                &V::Int(1000)
            ],
        )
        .unwrap_err()
        .code(),
        "DB_CONFIG"
    );
    let conn = connect(&context, PORT);
    let key = b"xiao:binary:\x00\r\n\xff";
    let empty = b"xiao:empty";
    let counter = b"xiao:counter";
    let value = b"\x00\xff\r\n data\x80";
    assert!(matches!(ping(&context, &conn).unwrap(), V::Bool(true)));
    for (driver, limit) in [
        (Driver::Redis, 16 * 1024 * 1024),
        (Driver::Sqlite, xiao_runtime_db::REQUEST_MEMORY),
    ] {
        let mut memory = request.memory(driver);
        memory.grow(limit).unwrap();
        assert_eq!(
            command(&context, &conn, "GET", &[key]).unwrap_err().code(),
            "DB_LIMIT"
        );
    }
    let pong = command(&context, &conn, "PING", &[]).unwrap();
    assert_eq!(bytes(&context, &pong, 0), b"PONG");
    invoke(&context, Op::RedisResultClose, &[&pong]).unwrap();
    for (key, value) in [
        (key.as_slice(), value.as_slice()),
        (empty.as_slice(), b"".as_slice()),
    ] {
        let saved = command(&context, &conn, "SET", &[key, value]).unwrap();
        assert_eq!(bytes(&context, &saved, 0), b"OK");
        invoke(&context, Op::RedisResultClose, &[&saved]).unwrap();
    }
    let result = command(&context, &conn, "GET", &[key]).unwrap();
    assert_eq!(bytes(&context, &result, 0), value);
    invoke(&context, Op::RedisResultClose, &[&result]).unwrap();
    let bulk = vec![0xff; 64 * 1024];
    command(&context, &conn, "SET", &[b"xiao:large", &bulk]).unwrap();
    let result = command(&context, &conn, "GET", &[b"xiao:large"]).unwrap();
    assert_eq!(bytes(&context, &result, 0), bulk);
    invoke(&context, Op::RedisResultClose, &[&result]).unwrap();
    assert_eq!(
        command(&context, &conn, "SET", &[key, &vec![0; 64 * 1024 + 1]])
            .unwrap_err()
            .code(),
        "DB_LIMIT_EXCEEDED"
    );

    assert_eq!(
        scalar(
            &context,
            command(&context, &conn, "EXISTS", &[key, b"xiao:missing", empty]).unwrap()
        ),
        2
    );
    let many = command(&context, &conn, "MGET", &[key, b"xiao:missing", empty]).unwrap();
    assert!(matches!(
        invoke(&context, Op::RedisCount, &[&many]).unwrap(),
        V::Int(3)
    ));
    assert_eq!(bytes(&context, &many, 0), value);
    assert_eq!(bytes(&context, &many, 2), b"");
    let kind = invoke(&context, Op::RedisKind, &[&many, &V::Int(1)]).unwrap();
    assert!(matches!(kind, V::Str(value) if value.with_str(|s| s == "nil").unwrap()));
    assert_eq!(
        command(&context, &conn, "MGET", &[key, empty, empty, key])
            .unwrap_err()
            .code(),
        "DB_LIMIT_EXCEEDED"
    );
    assert_eq!(
        scalar(
            &context,
            command(&context, &conn, "INCR", &[counter]).unwrap()
        ),
        1
    );
    assert_eq!(
        scalar(
            &context,
            command(&context, &conn, "INCR", &[counter]).unwrap()
        ),
        2
    );
    assert_eq!(
        scalar(
            &context,
            command(&context, &conn, "EXPIRE", &[counter, b"1"]).unwrap()
        ),
        1
    );
    assert!((0..=1).contains(&scalar(
        &context,
        command(&context, &conn, "TTL", &[counter]).unwrap()
    )));
    let end = Instant::now() + WAIT;
    while scalar(
        &context,
        command(&context, &conn, "TTL", &[counter]).unwrap(),
    ) != -2
    {
        assert!(Instant::now() < end, "Redis key did not expire");
        thread::sleep(Duration::from_millis(40));
    }
    assert_eq!(
        scalar(
            &context,
            command(&context, &conn, "DEL", &[key, empty]).unwrap()
        ),
        2
    );

    // Use the fixture driver to create a list. LPUSH remains outside the production whitelist.
    let mut raw = upstream();
    raw.get_mut()
        .write_all(b"*3\r\n$5\r\nLPUSH\r\n$9\r\nxiao:list\r\n$1\r\n1\r\n")
        .unwrap();
    let mut reply = String::new();
    raw.read_line(&mut reply).unwrap();
    assert_eq!(reply, ":1\r\n");
    let error = command(&context, &conn, "GET", &[b"xiao:list"]).unwrap_err();
    assert_eq!(error.code(), "DB_WRONGTYPE");
    assert!(!format!("{error:?}").contains("xiao:list"));
    assert!(matches!(ping(&context, &conn).unwrap(), V::Bool(true)));

    let other_result = request.reserve(Driver::Sqlite, Resource::Result).unwrap();
    let held: Vec<_> = (0..6)
        .map(|_| command(&context, &conn, "PING", &[]).unwrap())
        .collect();
    assert_eq!(
        command(&context, &conn, "PING", &[]).unwrap_err().code(),
        "DB_LIMIT_EXCEEDED"
    );
    drop((held, other_result));
    command(&context, &conn, "PING", &[]).unwrap();
    invoke(&context, Op::RedisClose, &[&conn]).unwrap();
    assert_eq!(bytes(&context, &many, 0), value);

    let pool = context
        .pool_open_local("fixture", "127.0.0.1", PORT, Some(1), MASK, CONTROL)
        .unwrap();
    let attached = context.pool_attach("fixture", MASK, CONTROL).unwrap();
    let lease = context.acquire(&pool, None, MASK, CONTROL).unwrap();
    assert_eq!(
        context
            .acquire_proxy(&attached, None, MASK, CONTROL)
            .unwrap_err()
            .code(),
        "DB_POOL_BUSY"
    );
    let connections: Vec<_> = (0..3).map(|_| connect(&context, PORT)).collect();
    let error = invoke(
        &context,
        Op::RedisConnectLocal,
        &[
            &string("127.0.0.1"),
            &V::Int(PORT),
            &V::Int(0),
            &V::Int(1000),
        ],
    )
    .unwrap_err();
    assert_eq!(error.code(), "DB_LIMIT_EXCEEDED");
    assert_eq!(
        context
            .release(&lease, None, CAPABILITY_DATABASE, CONTROL)
            .unwrap_err()
            .code(),
        "X06-RUNTIME-026"
    );
    context.release(&lease, None, MASK, CONTROL).unwrap();
    assert_eq!(
        ping(&context, &lease).unwrap_err().code(),
        "X06-RUNTIME-025"
    );
    let lease = context
        .acquire_proxy(&attached, None, MASK, CONTROL)
        .unwrap();
    assert!(matches!(ping(&context, &lease).unwrap(), V::Bool(true)));
    context.pool_close(&pool, None, MASK, CONTROL).unwrap();
    context.pool_close(&pool, None, MASK, CONTROL).unwrap();
    assert_eq!(pool.status(), PoolStatus::Closed);
    assert_eq!(
        ping(&context, &lease).unwrap_err().code(),
        "X06-RUNTIME-025"
    );
    let replacement = context
        .pool_open_local("fixture", "127.0.0.1", PORT, Some(1), MASK, CONTROL)
        .unwrap();
    assert_eq!(
        context
            .acquire_proxy(&attached, None, MASK, CONTROL)
            .unwrap_err()
            .code(),
        "DB_POOL_CLOSED"
    );
    context.acquire(&replacement, None, MASK, CONTROL).unwrap();
    drop(connections);
}

#[test]
#[ignore = "requires Docker db:services verify"]
/// Measure repeated binary pool traffic and observe process resources during load.
fn real_redis_sustained_binary_pool_load_releases_memory_and_sockets() {
    /// Number of concurrently attached pool workers.
    const WORKERS: usize = 4;
    /// Completed read/write pairs per worker.
    const ITERATIONS: usize = 512;
    /// Binary payload bytes transferred in each read and write.
    const VALUE_BYTES: usize = 16 * 1024;

    let request = DbHost::global().request(MASK).unwrap();
    let context = RedisContext::for_request(request.clone());
    let pool = context
        .pool_open_local(
            "sustained-load",
            "127.0.0.1",
            PORT,
            Some(WORKERS),
            MASK,
            CONTROL,
        )
        .unwrap();
    let warmup = connect(&context, PORT);
    invoke(&context, Op::RedisClose, &[&warmup]).unwrap();
    let baseline = process_resources();
    let dns: Vec<_> = (0..4)
        .map(|_| request.reserve(Driver::Postgres, Resource::Dns).unwrap())
        .collect();
    assert!(matches!(
        request.reserve(Driver::Redis, Resource::Dns),
        Err(Error::Limit)
    ));
    let barrier = Arc::new(Barrier::new(WORKERS));
    let started = Instant::now();
    let workers: Vec<_> = (0..WORKERS)
        .map(|worker| {
            let request = request.clone();
            let barrier = barrier.clone();
            thread::spawn(move || {
                let context = RedisContext::for_request(request);
                let proxy = context
                    .pool_attach("sustained-load", MASK, CONTROL)
                    .unwrap();
                let mut sqlite_hold = context.0.db.memory(Driver::Sqlite);
                sqlite_hold.grow(3 * 1024 * 1024).unwrap();
                let mut redis_hold = context.0.db.memory(Driver::Redis);
                redis_hold.grow(2 * 1024 * 1024).unwrap();
                barrier.wait();
                let mut denied_sqlite = context.0.db.memory(Driver::Sqlite);
                assert_eq!(denied_sqlite.grow(13 * 1024 * 1024), Err(Error::Limit));
                let mut denied_redis = context.0.db.memory(Driver::Redis);
                assert_eq!(denied_redis.grow(9 * 1024 * 1024), Err(Error::Limit));
                let value: Vec<_> = (0..VALUE_BYTES)
                    .map(|index| ((index * 131 + worker * 17) & 255) as u8)
                    .collect();
                for iteration in 0..ITERATIONS {
                    let lease = context
                        .acquire_proxy(&proxy, Some(5000), MASK, CONTROL)
                        .unwrap();
                    let key = format!("xiao:load:{worker}:{iteration}").into_bytes();
                    let saved = command(&context, &lease, "SET", &[&key, &value]).unwrap();
                    invoke(&context, Op::RedisResultClose, &[&saved]).unwrap();
                    let result = command(&context, &lease, "GET", &[&key]).unwrap();
                    assert_eq!(bytes(&context, &result, 0), value);
                    invoke(&context, Op::RedisResultClose, &[&result]).unwrap();
                    context.release(&lease, None, MASK, CONTROL).unwrap();
                    thread::sleep(Duration::from_millis(5));
                }
                ITERATIONS
            })
        })
        .collect();
    let goal = WORKERS * ITERATIONS;
    let mut peak = baseline;
    while workers.iter().any(|worker| !worker.is_finished()) {
        if let Some(sample) = process_resources() {
            peak = Some(peak.map_or(sample, |prior: (u64, usize)| {
                (prior.0.max(sample.0), prior.1.max(sample.1))
            }));
        }
        assert!(
            started.elapsed() < Duration::from_secs(60),
            "Redis workers did not finish in time"
        );
        thread::sleep(Duration::from_millis(10));
    }
    let completed: usize = workers
        .into_iter()
        .map(|worker| worker.join().unwrap())
        .sum();
    assert_eq!(completed, goal);
    context.pool_close(&pool, None, MASK, CONTROL).unwrap();
    drop(pool);
    let after = process_resources();
    if let (Some((baseline_rss, baseline_handles)), Some((peak_rss, peak_handles))) =
        (baseline, peak)
    {
        let rss_growth = peak_rss.saturating_sub(baseline_rss);
        let final_handles = after.unwrap().1;
        eprintln!(
            "redis-stress workers={WORKERS} commands={} value_bytes={VALUE_BYTES} iterations={completed} rss_baseline={baseline_rss} rss_peak={peak_rss} rss_growth={rss_growth} descriptors_or_handles={baseline_handles}/{peak_handles}/{final_handles} elapsed_ms={}",
            goal * 2,
            started.elapsed().as_millis()
        );
        if cfg!(target_os = "linux") {
            assert!(peak_handles <= baseline_handles + WORKERS);
        }
        assert!(rss_growth <= 64 * 1024 * 1024);
        assert_eq!(final_handles, baseline_handles);
    }

    drop(dns);
    let _dns: Vec<_> = (0..4)
        .map(|_| request.reserve(Driver::Redis, Resource::Dns).unwrap())
        .collect();

    let mut sqlite = request.memory(Driver::Sqlite);
    sqlite.grow(16 * 1024 * 1024).unwrap();
    let mut redis_memory = request.memory(Driver::Redis);
    redis_memory.grow(16 * 1024 * 1024).unwrap();
    assert_eq!(sqlite.grow(1), Err(Error::Limit));
    assert_eq!(redis_memory.grow(1), Err(Error::Limit));
    drop(sqlite);
    drop(redis_memory);
    let mut redis_memory = request.memory(Driver::Redis);
    redis_memory.grow(16 * 1024 * 1024).unwrap();
    // Release the full-budget probe before testing connection admission.
    drop(redis_memory);

    let connections: Vec<_> = (0..WORKERS).map(|_| connect(&context, PORT)).collect();
    assert_eq!(connect_failure(&context, PORT).code(), "DB_LIMIT_EXCEEDED");
    for connection in &connections {
        invoke(&context, Op::RedisClose, &[connection]).unwrap();
    }
    assert_eq!(
        process_resources().map(|sample| sample.1),
        after.map(|sample| sample.1)
    );
}

#[derive(Clone, Copy)]
enum Cut {
    Disconnect,
    Timeout,
    Cancel,
    ReadTimeout,
}

#[test]
#[ignore = "requires Docker db:services verify"]
fn real_redis_lost_reply_never_replays_a_write() {
    let observer = RedisContext::default();
    let observed = connect(&observer, PORT);
    for (cut, verb, key, expected_reply) in [
        (Cut::Disconnect, "SET", "xiao:set-disconnect", "+OK\r\n"),
        (Cut::Disconnect, "INCR", "xiao:incr-disconnect", ":1\r\n"),
        (Cut::Timeout, "INCR", "xiao:timeout", ":1\r\n"),
        (Cut::Cancel, "INCR", "xiao:cancel", ":1\r\n"),
        (Cut::ReadTimeout, "GET", "xiao:read-timeout", "\x24-1\r\n"),
    ] {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let port = i64::from(listener.local_addr().unwrap().port());
        let token = RuntimeCancellation::default();
        let peer_token = token.clone();
        let arguments = [key.as_bytes(), b"fixture-write".as_slice()];
        let args = if verb == "SET" {
            &arguments[..]
        } else {
            &arguments[..1]
        };
        let request: Vec<_> = std::iter::once(verb.as_bytes())
            .chain(args.iter().copied())
            .map(<[u8]>::to_vec)
            .collect();
        let peer = thread::spawn(move || {
            let mut client = accept(&listener);
            let mut redis = upstream();
            assert_eq!(read_command(&mut client), [b"PING".to_vec()]);
            redis.get_mut().write_all(b"*1\r\n$4\r\nPING\r\n").unwrap();
            let mut reply = String::new();
            redis.read_line(&mut reply).unwrap();
            assert_eq!(reply, "+PONG\r\n");
            client.get_mut().write_all(reply.as_bytes()).unwrap();

            assert_eq!(read_command(&mut client), request);
            write!(redis.get_mut(), "*{}\r\n", request.len()).unwrap();
            for item in &request {
                write!(redis.get_mut(), "${}\r\n", item.len()).unwrap();
                redis.get_mut().write_all(item).unwrap();
                redis.get_mut().write_all(b"\r\n").unwrap();
            }
            reply.clear();
            redis.read_line(&mut reply).unwrap();
            assert_eq!(reply, expected_reply);
            if matches!(cut, Cut::Disconnect) {
                client.get_mut().shutdown(Shutdown::Write).unwrap();
            }
            if matches!(cut, Cut::Cancel) {
                peer_token.cancel();
            }
            assert_eq!(
                client.read(&mut [0]).unwrap(),
                0,
                "client replayed on the old socket"
            );
            assert!(
                matches!(listener.accept(), Err(error) if error.kind() == std::io::ErrorKind::WouldBlock),
                "client automatically reconnected"
            );
        });
        let context = RedisContext::default();
        let pool = context
            .pool_open_local("fault", "127.0.0.1", port, Some(1), MASK, CONTROL)
            .unwrap();
        let conn = context.acquire(&pool, None, MASK, CONTROL).unwrap();
        let ms = if matches!(cut, Cut::Timeout | Cut::ReadTimeout) {
            400
        } else {
            2000
        };
        let result = context.execute_controlled(
            Op::RedisCommand,
            &[&conn, &string(verb), &byte_args(args), &V::Int(ms)],
            MASK,
            RedisControl {
                deadline: None,
                wake: Some(&token),
            },
            || {
                if token.is_cancelled() {
                    Err(73)
                } else {
                    Ok(())
                }
            },
        );
        match cut {
            Cut::Cancel => assert!(
                matches!(result, Err(ExecutionFailure::InterruptedWithCleanup(73, error)) if error.code() == "DB_OUTCOME_UNKNOWN")
            ),
            Cut::Timeout | Cut::Disconnect => assert!(
                matches!(result, Err(ExecutionFailure::Runtime(error)) if error.code() == "DB_OUTCOME_UNKNOWN")
            ),
            Cut::ReadTimeout => assert!(
                matches!(result, Err(ExecutionFailure::Runtime(error)) if error.code() == "DB_TIMEOUT")
            ),
        }
        assert_eq!(ping(&context, &conn).unwrap_err().code(), "X06-RUNTIME-025");
        peer.join().unwrap();
        context.pool_close(&pool, None, MASK, CONTROL).unwrap();
        if verb != "GET" {
            let actual = command(&observer, &observed, "GET", &[key.as_bytes()]).unwrap();
            let expected: &[u8] = if verb == "SET" {
                b"fixture-write"
            } else {
                b"1"
            };
            assert_eq!(bytes(&observer, &actual, 0), expected);
        }
    }
}

#[test]
#[ignore = "requires XIAO_DB_SERVICES_REDIS_TLS=1 and Docker db:services verify"]
fn real_redis_tls_auth_acl_and_credential_generation() {
    let der = std::fs::read(
        std::env::var_os("XIAO_DB_REDIS_ROOT_DER").expect("enable the Redis TLS fixture"),
    )
    .unwrap();
    let mut roots = rustls::RootCertStore::empty();
    roots
        .add(rustls::pki_types::CertificateDer::from(der))
        .unwrap();
    let peer = SocketAddr::from(([127, 0, 0, 1], TLS_PORT));
    let request = DbHost::global().request(MASK).unwrap();
    let context = RedisContext::for_request(request);
    let calls = Arc::new(AtomicUsize::new(0));
    let supplied = calls.clone();
    let mut profile = RedisProfile::password("Redis.Xiao.Test", peer, move |buffer| {
        supplied.fetch_add(1, Ordering::Relaxed);
        let password = b"xiao_redis_fixture_password";
        buffer[..password.len()].copy_from_slice(password);
        Some(password.len())
    })
    .unwrap();

    let attempt = |profile: RedisProfile| {
        with_profiles(
            move |name| (name == "fixture").then(|| profile.clone()),
            || {
                invoke(
                    &context,
                    Op::RedisConnect,
                    &[&string("fixture"), &V::Int(2000)],
                )
            },
        )
    };
    assert_eq!(attempt(profile.clone()).unwrap_err().code(), "DB_TLS");
    assert_eq!(calls.load(Ordering::Relaxed), 0);
    let mut wrong_host = RedisProfile::new("wrong.xiao.test", peer).unwrap();
    wrong_host.test_roots = Some(roots.clone());
    assert_eq!(attempt(wrong_host).unwrap_err().code(), "DB_TLS");
    let mut no_auth = RedisProfile::new("redis.xiao.test", peer).unwrap();
    no_auth.test_roots = Some(roots.clone());
    assert_eq!(attempt(no_auth).unwrap_err().code(), "DB_AUTH");
    profile.test_roots = Some(roots.clone());
    let conn = attempt(profile.clone()).unwrap();
    let saved = command(&context, &conn, "SET", &[b"xiao:acl", b"verified"]).unwrap();
    assert_eq!(bytes(&context, &saved, 0), b"OK");
    invoke(&context, Op::RedisClose, &[&conn]).unwrap();

    let pool = context
        .pool_open("tls", &profile, Some(1), MASK, CONTROL)
        .unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 1);
    let lease = context.acquire(&pool, None, MASK, CONTROL).unwrap();
    context.release(&lease, None, MASK, CONTROL).unwrap();
    let lease = context.acquire(&pool, None, MASK, CONTROL).unwrap();
    for _ in 0..128 {
        assert!(matches!(ping(&context, &lease).unwrap(), V::Bool(true)));
    }
    assert_eq!(calls.load(Ordering::Relaxed), 2);
    assert_eq!(
        ping(&context, &lease).unwrap_err().code(),
        "X06-RUNTIME-025"
    );
    let next = context.acquire(&pool, None, MASK, CONTROL).unwrap();
    assert_eq!(calls.load(Ordering::Relaxed), 3);
    context.release(&next, None, MASK, CONTROL).unwrap();
    profile.revoke();
    assert_eq!(
        context
            .acquire(&pool, None, MASK, CONTROL)
            .unwrap_err()
            .code(),
        "DB_CONFIG"
    );
    assert_eq!(pool.status(), PoolStatus::Closed);

    let acl = |password: &'static [u8]| {
        let mut profile = RedisProfile::acl("redis.xiao.test", peer, "readonly", move |buffer| {
            buffer[..password.len()].copy_from_slice(password);
            Some(password.len())
        })
        .unwrap();
        profile.test_roots = Some(roots.clone());
        profile
    };
    let error = attempt(acl(b"invalid-fixture-secret")).unwrap_err();
    assert_eq!(error.code(), "DB_AUTH");
    assert!(!format!("{error:?}").contains("invalid-fixture-secret"));
    let conn = attempt(acl(b"xiao_redis_acl_password")).unwrap();
    let result = command(&context, &conn, "GET", &[b"xiao:acl"]).unwrap();
    assert_eq!(bytes(&context, &result, 0), b"verified");
    let error = command(&context, &conn, "SET", &[b"xiao:acl", b"never-written"]).unwrap_err();
    assert_eq!(error.code(), "DB_ACCESS_DENIED");
    assert!(!format!("{error:?}").contains("xiao:acl"));
    assert_eq!(ping(&context, &conn).unwrap_err().code(), "X06-RUNTIME-025");

    let active = acl(b"xiao_redis_acl_password");
    let conn = attempt(active.clone()).unwrap();
    active.revoke();
    assert_eq!(ping(&context, &conn).unwrap_err().code(), "DB_CONFIG");
    assert_eq!(ping(&context, &conn).unwrap_err().code(), "X06-RUNTIME-025");
    let replacement = attempt(acl(b"xiao_redis_acl_password")).unwrap();
    assert!(matches!(
        ping(&context, &replacement).unwrap(),
        V::Bool(true)
    ));
    invoke(&context, Op::RedisClose, &[&replacement]).unwrap();
}
