//! Opt-in PostgreSQL service interoperability checks.
//!
//! The test requires a pinned loopback DSN, an isolated CA and a TLS server name.
#![cfg(feature = "pg-evidence")]

use std::{
    fs::File,
    io::Read,
    net::{IpAddr, SocketAddr},
    sync::Arc,
};

use rustls::{
    RootCertStore,
    pki_types::{CertificateDer, pem::PemObject},
};
use xiao_intrinsics::PostgresOperation::*;
use xiao_runtime::{RuntimeValue as V, time::TimeContext};
use xiao_runtime_postgres::{
    Failure, PgContext, Profile, VersionedProfile, fixture::with_service_roots,
    with_versioned_profiles,
};
use zeroize::Zeroizing;

/// Construct a runtime string for the host operation.
fn value(text: &str) -> V {
    V::new_string(text).expect("test string")
}

/// Expose the driver error for the service assertions.
fn call(
    context: &PgContext,
    operation: xiao_intrinsics::PostgresOperation,
    args: &[&V],
) -> xiao_runtime::RuntimeResult<V> {
    context
        .execute(operation, args, 0x30a, || Ok::<_, ()>(()))
        .map_err(|failure| match failure {
            Failure::Runtime(error) => error,
            Failure::Interrupted(()) => panic!("real service test was interrupted"),
        })
}

/// Parse the loopback fixture arguments without printing the DSN.
fn profile_from_env() -> Option<Profile> {
    let dsn = Zeroizing::new(std::env::var("XIAO_DB_POSTGRES_DSN").ok()?);
    if dsn.len() > 2048 {
        return None;
    }
    let rest = dsn
        .strip_prefix("postgresql://")
        .or_else(|| dsn.strip_prefix("postgres://"))?;
    let (authority, database) = rest.split_once('/')?;
    let (credentials, host_port) = authority.rsplit_once('@')?;
    let (user, password) = credentials.split_once(':')?;
    if password.is_empty() {
        return None;
    }
    let (host, port) = host_port.rsplit_once(':')?;
    let ip = host
        .trim_start_matches('[')
        .trim_end_matches(']')
        .parse::<IpAddr>()
        .ok()?;
    if !ip.to_canonical().is_loopback() {
        return None;
    }
    let port = port.parse::<u16>().ok()?;
    Some(Profile {
        host: std::env::var("XIAO_DB_POSTGRES_TLS_SERVER_NAME").ok()?,
        peer: SocketAddr::new(ip, port),
        user: user.to_owned(),
        database: database.to_owned(),
        password: Zeroizing::new(password.as_bytes().to_vec()),
    })
}

/// Load the isolated fixture CA into the trust store used by the test scope.
fn roots_from_env() -> RootCertStore {
    /// Upper bound on the fixture PEM file before parsing.
    const MAX_PEM: u64 = 64 * 1024;
    let path = std::env::var_os("XIAO_DB_POSTGRES_CA_FILE").expect("fixture CA is required");
    let file = File::open(path).unwrap_or_else(|_| panic!("cannot open fixture CA"));
    let mut pem = Vec::new();
    file.take(MAX_PEM + 1)
        .read_to_end(&mut pem)
        .unwrap_or_else(|_| panic!("cannot read fixture CA"));
    assert!(pem.len() as u64 <= MAX_PEM, "fixture CA file is too large");
    let mut roots = RootCertStore::empty();
    for cert in CertificateDer::pem_slice_iter(&pem) {
        let cert = cert.unwrap_or_else(|_| panic!("invalid fixture CA PEM"));
        roots
            .add(cert)
            .unwrap_or_else(|_| panic!("invalid fixture CA certificate"));
    }
    assert!(!roots.is_empty(), "no fixture CA certificate");
    roots
}

/// Supply the same peer and role with either its correct or deliberately incorrect credential.
fn with_profile<T>(profile: &Profile, wrong_password: bool, run: impl FnOnce() -> T) -> T {
    with_profile_host(profile, &profile.host, wrong_password, run)
}

/// Supply a profile with an intentionally selected server name or credential.
fn with_profile_host<T>(
    profile: &Profile,
    host: &str,
    wrong_password: bool,
    run: impl FnOnce() -> T,
) -> T {
    let profile = Profile {
        host: host.to_owned(),
        peer: profile.peer,
        user: profile.user.clone(),
        database: profile.database.clone(),
        password: if wrong_password {
            let mut password = profile.password.clone();
            password[0] = if password[0] == b'!' { b'?' } else { b'!' };
            password
        } else {
            profile.password.clone()
        },
    };
    with_versioned_profiles(
        move |alias| {
            (alias == "real").then(|| VersionedProfile {
                profile: Profile {
                    host: profile.host.clone(),
                    peer: profile.peer,
                    user: profile.user.clone(),
                    database: profile.database.clone(),
                    password: profile.password.clone(),
                },
                credential_generation: if wrong_password { 2 } else { 1 },
                tls_policy: 1,
            })
        },
        run,
    )
}

#[test]
#[ignore = "requires an isolated TLS PostgreSQL service and XIAO_DB_POSTGRES_* configuration"]
/// Check verified TLS, SCRAM, binary binding, errors and pooled reuse against PostgreSQL.
fn real_service_connects_binds_transactions_and_maps_errors() {
    let profile =
        profile_from_env().expect("a loopback PostgreSQL DSN and TLS server name are required");
    let roots = roots_from_env();
    let context = PgContext::new(Arc::new(TimeContext::host()));
    let ms = V::Int(2_000);
    let alias = value("real");
    with_profile(&profile, false, || {
        let untrusted = call(&context, DbPostgresConnect, &[&alias, &ms]).unwrap_err();
        assert_eq!(untrusted.code(), "DB_TLS_FAILED");
    });
    with_service_roots(profile.host.clone(), profile.peer, roots.clone(), || {
        with_service_roots(
            "wrong.postgres.xiao.test".into(),
            profile.peer,
            roots,
            || {
                with_profile_host(&profile, "wrong.postgres.xiao.test", false, || {
                    let error = call(&context, DbPostgresConnect, &[&alias, &ms]).unwrap_err();
                    assert_eq!(error.code(), "DB_TLS_FAILED");
                });
            },
        );
        with_profile(&profile, true, || {
            let error = call(&context, DbPostgresConnect, &[&alias, &ms]).unwrap_err();
            assert_eq!(error.code(), "DB_AUTH_FAILED");
        });
        with_profile(&profile, false, || {
            let connection = call(&context, DbPostgresConnect, &[&alias, &ms]).unwrap();
            assert_eq!(
                call(&context, DbPostgresPing, &[&connection, &ms]),
                Ok(V::Bool(true))
            );

            let transaction = call(&context, DbPostgresBegin, &[&connection, &ms]).unwrap();
            let statement = call(
                &context,
                DbPostgresTxPrepare,
                &[&transaction, &value("SELECT $1::int8"), &ms],
            )
            .unwrap();
            call(
                &context,
                DbPostgresBindInt,
                &[&statement, &V::Int(1), &V::Int(42)],
            )
            .unwrap();
            let result = call(&context, DbPostgresQuery, &[&statement, &ms]).unwrap();
            assert_eq!(
                call(&context, DbPostgresRowCount, &[&result]),
                Ok(V::Int(1))
            );
            assert_eq!(
                call(&context, DbPostgresStep, &[&result]),
                Ok(V::Bool(true))
            );
            assert_eq!(
                call(&context, DbPostgresFetchInt, &[&result, &V::Int(0)]),
                Ok(V::Int(42))
            );
            call(&context, DbPostgresResultClose, &[&result]).unwrap();
            call(&context, DbPostgresStmtClose, &[&statement, &ms]).unwrap();
            call(&context, DbPostgresRollback, &[&transaction, &ms]).unwrap();

            let transaction = call(&context, DbPostgresBegin, &[&connection, &ms]).unwrap();
            let statement = call(
                &context,
                DbPostgresTxPrepare,
                &[&transaction, &value("SELECT $1::int8"), &ms],
            )
            .unwrap();
            call(
                &context,
                DbPostgresBindInt,
                &[&statement, &V::Int(1), &V::Int(7)],
            )
            .unwrap();
            let result = call(&context, DbPostgresQuery, &[&statement, &ms]).unwrap();
            assert_eq!(
                call(&context, DbPostgresStep, &[&result]),
                Ok(V::Bool(true))
            );
            assert_eq!(
                call(&context, DbPostgresFetchInt, &[&result, &V::Int(0)]),
                Ok(V::Int(7))
            );
            call(&context, DbPostgresResultClose, &[&result]).unwrap();
            call(&context, DbPostgresStmtClose, &[&statement, &ms]).unwrap();
            call(&context, DbPostgresCommit, &[&transaction, &ms]).unwrap();
            assert_eq!(
                call(&context, DbPostgresPing, &[&connection, &ms]),
                Ok(V::Bool(true))
            );

            let error = call(
                &context,
                DbPostgresPrepare,
                &[&connection, &value("SELECT no_such_column"), &ms],
            )
            .unwrap_err();
            assert_eq!(error.code(), "DB_UNDEFINED_COLUMN");
            let error = call(
                &context,
                DbPostgresPrepare,
                &[
                    &connection,
                    &value("SELECT $1::int8 FROM xiao_missing_table"),
                    &ms,
                ],
            )
            .unwrap_err();
            assert_eq!(error.code(), "DB_UNDEFINED_TABLE");
            call(&context, DbPostgresClose, &[&connection, &ms]).unwrap();

            let pool = context
                .pool_open("real", "real", Some(1), 0x30a, None, || Ok(()))
                .unwrap();
            let first = context
                .acquire(&pool, 0x30a, Some(2000), None, || Ok(()))
                .unwrap();
            let _tx = call(&context, DbPostgresBegin, &[&first, &ms]).unwrap();
            context
                .release(&first, 0x30a, None, None, || Ok(()))
                .unwrap();
            let second = context
                .acquire(&pool, 0x30a, Some(2000), None, || Ok(()))
                .unwrap();
            assert_eq!(
                call(&context, DbPostgresPing, &[&second, &ms]),
                Ok(V::Bool(true))
            );
            context
                .pool_close(&pool, 0x30a, None, None, || Ok(()))
                .unwrap();
        });
    });
}
