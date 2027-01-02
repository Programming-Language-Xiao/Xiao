//! Redis tutorial through the production VM, portable carriers and native linker.

#![cfg(feature = "db-redis")]

use std::fs;
use std::io::{self, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::PathBuf;
use std::thread;
use std::time::{Duration, Instant};

use serde_json::{Value, json};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, FrontendCompiler, FrontendRequest,
    PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunOptions, SourceIdentity, build_archive,
    dispatch,
};
use xiao_intrinsics::{
    CAPABILITY_CLOCK as CLOCK, CAPABILITY_CRYPTO as CRYPTO, CAPABILITY_DATABASE as DB,
    CAPABILITY_NETWORK as NET, CAPABILITY_PROCESS as PROCESS, CAPABILITY_STDOUT as STDOUT,
};

const REDIS: u64 = DB | NET | CLOCK | CRYPTO;
const MASK: u64 = REDIS | PROCESS | STDOUT;
const SOURCE: &str = include_str!("../../../../../tests/fixtures/docs/db/redis/client.xiao.txt");
const GOLDEN: &str = include_str!("../../../../../tests/fixtures/docs/db/redis/client.stdout");
const WAIT: Duration = Duration::from_secs(20);

struct Sandbox(PathBuf);

impl Sandbox {
    fn new(name: &str) -> Self {
        let directory =
            std::env::temp_dir().join(format!("xiao-redis-test-{name}-{}", std::process::id()));
        fs::create_dir(&directory).unwrap();
        Self(directory)
    }
}

impl Drop for Sandbox {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn fixture<T>(client: impl FnOnce(u16) -> T) -> T {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    listener.set_nonblocking(true).unwrap();
    let peer = thread::spawn(move || {
        let deadline = Instant::now() + WAIT;
        let socket = loop {
            match listener.accept() {
                Ok((socket, _)) => break socket,
                Err(error)
                    if error.kind() == io::ErrorKind::WouldBlock && Instant::now() < deadline =>
                {
                    thread::sleep(Duration::from_millis(5));
                }
                Err(error) => panic!("Redis fixture accept failed: {error}"),
            }
        };
        socket.set_nonblocking(false).unwrap();
        socket.set_read_timeout(Some(WAIT)).unwrap();
        socket.set_write_timeout(Some(WAIT)).unwrap();
        serve(socket);
    });
    let value = client(port);
    peer.join().unwrap();
    value
}

fn serve(mut socket: TcpStream) {
    for (command, reply) in [
        (b"*1\r\n$4\r\nPING\r\n".as_slice(), b"+PONG\r\n".as_slice()),
        (
            b"*3\r\n$3\r\nSET\r\n$2\r\nk\0\r\n$0\r\n\r\n".as_slice(),
            b"+OK\r\n".as_slice(),
        ),
        (
            b"*2\r\n$3\r\nGET\r\n$2\r\nk\0\r\n".as_slice(),
            b"$0\r\n\r\n".as_slice(),
        ),
        (
            b"*2\r\n$3\r\nDEL\r\n$2\r\nk\0\r\n".as_slice(),
            b":1\r\n".as_slice(),
        ),
        (
            b"*2\r\n$3\r\nGET\r\n$2\r\nk\0\r\n".as_slice(),
            b"$-1\r\n".as_slice(),
        ),
    ] {
        let mut bytes = vec![0; command.len()];
        socket.read_exact(&mut bytes).unwrap();
        assert_eq!(bytes, command);
        socket.write_all(reply).unwrap();
    }
    assert_eq!(
        socket.read(&mut [0]).unwrap(),
        0,
        "client did not close the socket"
    );
}

fn options(mask: u64, port: u16) -> RunOptions {
    RunOptions {
        capabilities: mask,
        arguments: Some(xiao_driver::protocol::RunArguments {
            program_name: "redis-test".into(),
            argv: vec![port.to_string()],
        }),
        timeout_ms: Some(15_000),
        ..RunOptions::default()
    }
}

fn source_run(source: &str, mask: u64, port: u16) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: "redis-run".into(),
        protocol_version: PROTOCOL_VERSION,
        core_version: CORE_VERSION,
        language_version: "0.1.0".into(),
        runtime_version: "0.1.0".into(),
        locale: None,
        target: ProtocolTarget::host(),
        optimization: Default::default(),
        source: SourceIdentity {
            module: "main".into(),
            path: None,
            text: source.into(),
        },
        options: options(mask, port),
    }))
    .unwrap()
}

fn stdout(response: &Value) -> String {
    response["events"]
        .as_array()
        .into_iter()
        .flatten()
        .filter(|event| event["kind"] == "intrinsic_output")
        .map(|event| event["data"]["text"].as_str().unwrap())
        .collect()
}

fn assert_tutorial(response: Value) {
    assert_eq!(response["exit_code"], 0, "{response}");
    assert_eq!(stdout(&response), GOLDEN.replace("\r\n", "\n"));
    assert!(response["report"].is_null());
}

#[test]
fn redis_tutorial_vm_both_imports_and_private_intrinsics() {
    for namespace in ["std", "stdlib"] {
        let source = SOURCE.replacen("std.db.redis", &format!("{namespace}.db.redis"), 1);
        assert_tutorial(fixture(|port| source_run(&source, MASK, port)));
    }
    for (mask, name) in [
        (0, "database"),
        (xiao_intrinsics::DEFAULT_CAPABILITY_MASK, "database"),
        (DB, "network"),
        (DB | NET, "clock"),
        (DB | NET | CLOCK, "crypto"),
    ] {
        let response = source_run(SOURCE, mask | PROCESS | STDOUT, 1);
        assert_eq!(response["report"]["code"], "X06-RUNTIME-026", "{response}");
        assert_eq!(
            response["report"]["context"]["capability"]["value"], name,
            "{response}"
        );
        assert!(stdout(&response).is_empty());
    }
    let direct = FrontendCompiler::new().compile(&FrontendRequest::from_text(
        "redis_connect_local(\"127.0.0.1\", 1, 0, 1000)\n",
    ));
    assert!(direct.is_err());
}

#[cfg(feature = "db-sqlite")]
#[test]
fn redis_child_vm_and_sqlite_parent_share_connection_admission() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    listener.set_nonblocking(true).unwrap();
    let port = listener.local_addr().unwrap().port();
    let mut source = format!(
        r#"import std.db.redis as redis
import std.db.sqlite as sqlite
from std.concurrent import current_runtime, spawn, join
def worker() -> int
    c = redis.connect_local("127.0.0.1", {port}, 0, 1000)
    redis.close(c)
    return 7
rt = current_runtime()
"#,
    );
    for i in 0..8 {
        source.push_str(&format!("db{i} = sqlite.open_memory(1000)\n"));
    }
    source.push_str("task = spawn(rt, worker)\nprint(join(task))\n");
    let response = source_run(&source, MASK, port);
    assert_ne!(response["exit_code"], 0, "{response}");
    assert!(
        response["report"].to_string().contains("DB_LIMIT_EXCEEDED"),
        "{response}"
    );
    assert!(matches!(listener.accept(), Err(error) if error.kind() == io::ErrorKind::WouldBlock));
}

#[test]
fn redis_carriers_record_and_enforce_capabilities() {
    let sandbox = Sandbox::new("archive");
    let source = sandbox.0.join("main.xiao");
    fs::write(&source, SOURCE).unwrap();
    let mut request = ArchiveBuildRequest::new(&source);
    request.cache_root = Some(sandbox.0.join("cache"));
    let built = build_archive(&request, &CancellationToken::new()).unwrap();
    assert_eq!(built.index.required_capabilities, MASK);
    assert!(
        built
            .index
            .stdlib_modules
            .iter()
            .any(|module| module == "stdlib.db.redis")
    );
    let archive = xiao_xar::decode_xar(&fs::read(&built.output).unwrap()).unwrap();
    let entry = built
        .index
        .entries
        .iter()
        .find(|entry| entry.logical_path == built.index.entry)
        .unwrap();
    let bytecode = archive
        .read_object(entry.object_kind, entry.digest)
        .unwrap();
    let file = xiao_bytecode::decode_xiaoc(&bytecode).unwrap();
    assert_eq!(file.metadata.required_capabilities().unwrap(), Some(MASK));
    assert!(
        file.metadata
            .dependencies
            .contains(&xiao_codegen_llvm::database_dependency_fingerprint(
                xiao_intrinsics::DATABASE_COMPONENTS
                    .into_iter()
                    .find(|component| component.name == "redis")
                    .unwrap()
            ))
    );
    for fingerprint in [None, Some("redis-dependencies:sha256=invalid")] {
        let mut metadata = file.metadata.clone();
        if let Some(fingerprint) = fingerprint {
            metadata
                .dependencies
                .retain(|entry| !entry.starts_with("redis-dependencies:"));
            metadata.dependencies.push(fingerprint.to_owned());
        } else {
            metadata.dependencies.clear();
        }
        let encoded = xiao_bytecode::encode_xiaoc(&file.program, metadata);
        if fingerprint.is_none() {
            assert!(encoded.is_err());
            continue;
        }
        let rejected_bytecode = encoded.unwrap();
        let rejected_path = sandbox.0.join("invalid.xiaoc");
        fs::write(&rejected_path, &rejected_bytecode).unwrap();
        let request = json!({
            "type": "run_xiaoc", "request_id": "redis-rejected", "path": rejected_path,
            "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
            "options": options(MASK, 1),
        });
        let rejected =
            serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap();
        assert_eq!(rejected["exit_code"], 2, "{rejected}");
        assert_eq!(rejected["error"]["code"], "X11-XIAOC-001", "{rejected}");
        assert!(rejected["events"].as_array().is_none_or(Vec::is_empty));

        let mut index = built.index.clone();
        index.entries.clear();
        let mut rejected_archive = xiao_xar::XarBuilder::new(index);
        rejected_archive
            .add_xiaoc(
                &entry.logical_path,
                &entry.module,
                &entry.target,
                &rejected_bytecode,
                Default::default(),
            )
            .unwrap();
        assert!(matches!(
            rejected_archive.build(),
            Err(xiao_xar::XarError::Artifact(
                xiao_artifacts::ArtifactError::ArchiveVersionIncompatible(_)
            ))
        ));
    }
    let standalone = sandbox.0.join("main.xiaoc");
    fs::write(&standalone, bytecode).unwrap();
    fs::remove_file(source).unwrap();

    for (carrier, path) in [("run_xiaoc", standalone), ("run_archive", built.output)] {
        let replay = |mask, port| {
            let request = json!({
                "type": carrier, "request_id": "redis-replay", "path": path,
                "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
                "options": options(mask, port),
            });
            serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
        };
        for bit in [DB, NET, CLOCK, CRYPTO] {
            let denied = replay(MASK & !bit, 1);
            assert_eq!(denied["exit_code"], 2, "{denied}");
            assert_eq!(denied["error"]["code"], "X06-RUNTIME-026", "{denied}");
            assert!(denied["events"].as_array().is_none_or(Vec::is_empty));
        }
        assert_tutorial(fixture(|port| replay(MASK, port)));
    }
}

#[test]
#[ignore = "requires clang and matching core and Redis static archives"]
fn redis_tutorial_native() {
    run_native_tutorial(None, "", "", &[]);
}

#[test]
#[ignore = "requires clang and matching core and Redis static archives"]
/// Build O0 and O3 native programs that prove profile and peer errors remain safe.
fn redis_native_profile_and_target_rejection() {
    use xiao_codegen_llvm::{ArtifactVerification, CodegenOptions, NativeRun, TargetDescription};
    use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};

    let sandbox = Sandbox::new("native-rejections");
    let handled_source = r#"import std.db.redis as redis
try
    conn = redis.connect("missing", 1000)
    redis.close(conn)
catch missing_profile as Error
    print(error_code(missing_profile))
try
    conn = redis.connect_local("192.0.2.1", 16379, 0, 1000)
    redis.close(conn)
catch refused_peer as Error
    print(error_code(refused_peer))
"#;
    let uncaught_source = r#"import std.db.redis as redis
conn = redis.connect("missing", 1000)
redis.close(conn)
"#;
    let target = TargetDescription::host();
    let tools = redis_toolchain(&target);

    for level in [0, 3] {
        for (name, source) in [("handled", handled_source), ("unhandled", uncaught_source)] {
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(source),
                target.clone(),
                tools.clone(),
                sandbox.0.join(format!(
                    "rejections-{name}-{level}{}",
                    std::env::consts::EXE_SUFFIX
                )),
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(MASK)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            );
            let built = FrontendNativeDriver::new().build(&request).unwrap().native;
            assert_eq!(
                built
                    .native_metadata
                    .as_ref()
                    .unwrap()
                    .required_capabilities,
                REDIS
            );
            assert_eq!(
                built.artifact_runtime.verification,
                ArtifactVerification::Complete
            );
            let native = NativeRun::new(&built);
            let result = native
                .run_with_control(
                    [] as [&str; 0],
                    None,
                    Some(Instant::now() + WAIT),
                    None,
                    true,
                )
                .unwrap();
            if name == "handled" {
                assert_eq!(result.status, Some(0), "{result:?}");
                assert_eq!(result.stdout, "DB_CONFIG\nDB_TARGET_DENIED\n");
                assert!(result.stderr.is_empty(), "{result:?}");
            } else {
                assert_eq!(result.status, Some(3), "{result:?}");
                assert!(result.stdout.is_empty(), "{result:?}");
                assert!(result.stderr.contains("DB_CONFIG"), "{result:?}");
                assert!(!result.stderr.contains("missing"), "{result:?}");
            }
        }
    }
}

#[test]
#[ignore = "requires clang and matching core, Redis and HTTP static archives"]
fn redis_and_http_native() {
    let http = std::env::var_os("XIAO_HTTP_RUNTIME_LIBRARY").expect("XIAO_HTTP_RUNTIME_LIBRARY");
    run_native_tutorial(Some(http.into()), "", "", &[]);
}

#[cfg(all(feature = "db-sqlite", feature = "db-postgres", feature = "db-mysql"))]
const OTHER_DATABASES: &str = r#"import std.db.sqlite as sqlite
import std.db.postgres as postgres
import std.db.mysql as mysql
sqlite_conn = sqlite.open_memory(1000)
print(sqlite.ping(sqlite_conn, 1000))
sqlite.close(sqlite_conn, 1000)
try
    pg_conn = postgres.connect("missing", 1000)
    postgres.close(pg_conn, 1000)
catch pg_error as Error
    print(error_code(pg_error))
try
    mysql_conn = mysql.connect("missing", 1000)
    mysql.close(mysql_conn)
catch mysql_error as Error
    print(error_code(mysql_error))
"#;

#[cfg(all(feature = "db-sqlite", feature = "db-postgres", feature = "db-mysql"))]
const OTHER_DATABASES_OUTPUT: &str = "true\nDB_CONFIG\nDB_CONFIG\n";

#[cfg(all(feature = "db-sqlite", feature = "db-postgres", feature = "db-mysql"))]
#[test]
#[ignore = "requires clang and the combined production component archives"]
fn all_databases_and_http_native() {
    let http = std::env::var_os("XIAO_HTTP_RUNTIME_LIBRARY").expect("XIAO_HTTP_RUNTIME_LIBRARY");
    run_native_tutorial(
        Some(http.into()),
        OTHER_DATABASES,
        OTHER_DATABASES_OUTPUT,
        &["sqlite", "postgres", "mysql"],
    );
}

#[cfg(all(feature = "db-sqlite", feature = "db-postgres", feature = "db-mysql"))]
#[test]
fn all_databases_and_http_portable() {
    let sandbox = Sandbox::new("all-portable");
    let source = sandbox.0.join("main.xiao");
    fs::write(&source, format!("import std.http as http\nclient = http.client_open()\n{SOURCE}\nhttp.client_close(client)\n{OTHER_DATABASES}")).unwrap();
    let mut request = ArchiveBuildRequest::new(&source);
    request.cache_root = Some(sandbox.0.join("cache"));
    let built = build_archive(&request, &CancellationToken::new()).unwrap();
    assert_eq!(built.index.required_capabilities, MASK);
    assert!(
        built
            .index
            .stdlib_modules
            .iter()
            .any(|module| module == "stdlib.http")
    );
    for db in xiao_intrinsics::DATABASE_COMPONENTS {
        assert!(
            built
                .index
                .stdlib_modules
                .iter()
                .any(|module| module == db.module)
        );
    }
    let archive = xiao_xar::decode_xar(&fs::read(&built.output).unwrap()).unwrap();
    let entry = built
        .index
        .entries
        .iter()
        .find(|entry| entry.logical_path == built.index.entry)
        .unwrap();
    let bytecode = archive
        .read_object(entry.object_kind, entry.digest)
        .unwrap();
    let file = xiao_bytecode::decode_xiaoc(&bytecode).unwrap();
    for db in xiao_intrinsics::DATABASE_COMPONENTS {
        assert!(db.has_fingerprint(&file.metadata.dependencies));
        let mut incomplete = file.metadata.clone();
        incomplete
            .dependencies
            .retain(|entry| !entry.starts_with(db.fingerprint_prefix));
        assert!(xiao_bytecode::encode_xiaoc(&file.program, incomplete).is_err());
    }
    fs::remove_file(source).unwrap();
    let standalone = sandbox.0.join("main.xiaoc");
    fs::write(&standalone, bytecode).unwrap();
    for (carrier, path) in [("run_xiaoc", standalone), ("run_archive", built.output)] {
        let response = fixture(|port| {
            // 回放需要按需编译 HTTP 和四个数据库模块。
            let options = RunOptions {
                timeout_ms: Some(15_000),
                ..options(MASK, port)
            };
            let request = json!({
                "type": carrier, "request_id": "db-joint", "path": path,
                "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
                "options": options,
            });
            serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
        });
        assert_eq!(response["exit_code"], 0, "{response}");
        assert_eq!(
            stdout(&response),
            format!("{}{OTHER_DATABASES_OUTPUT}", GOLDEN.replace("\r\n", "\n"))
        );
    }
}

fn run_native_tutorial(
    http_library: Option<PathBuf>,
    additional_source: &str,
    additional_output: &str,
    components: &[&str],
) {
    use xiao_codegen_llvm::{ArtifactVerification, CodegenOptions, NativeRun, TargetDescription};
    use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};

    let uses_http = http_library.is_some();
    let sandbox = Sandbox::new(if !components.is_empty() {
        "native-all"
    } else if uses_http {
        "native-http"
    } else {
        "native"
    });
    let target = TargetDescription::host();
    let mut tools = redis_toolchain(&target);
    if let Some(component) = http_library {
        tools = tools.with_runtime_http_library(component);
    }
    for (level, namespace) in [(0, "std"), (3, "stdlib")] {
        let source = SOURCE.replacen("std.db.redis", &format!("{namespace}.db.redis"), 1);
        let source = if uses_http {
            format!(
                "import std.http as http\nclient = http.client_open()\n{source}\nhttp.client_close(client)\n{additional_source}"
            )
        } else {
            source
        };
        let request = NativeBuildRequest::new(
            FrontendRequest::from_text(source),
            target.clone(),
            tools.clone(),
            sandbox
                .0
                .join(format!("client-{level}{}", std::env::consts::EXE_SUFFIX)),
        )
        .with_codegen_options(
            CodegenOptions::for_target(target.clone())
                .with_capabilities(MASK)
                .unwrap()
                .with_optimization_level(level)
                .unwrap(),
        );
        let built = FrontendNativeDriver::new().build(&request).unwrap().native;
        assert_eq!(built.native_metadata.unwrap().required_capabilities, REDIS);
        assert!(
            built
                .module
                .runtime_components
                .iter()
                .any(|component| component == "redis")
        );
        assert_eq!(
            built
                .module
                .runtime_components
                .iter()
                .any(|component| component == "http"),
            uses_http,
        );
        for component in components {
            assert!(
                built
                    .artifact_runtime
                    .observed_components
                    .iter()
                    .any(|name| name == component)
            );
        }
        assert_eq!(
            built.artifact_runtime.verification,
            ArtifactVerification::Complete
        );
        let native = NativeRun {
            executable: built.executable,
        };
        let result = fixture(|port| {
            native
                .run_with_control(
                    [port.to_string()],
                    None,
                    Some(Instant::now() + WAIT),
                    None,
                    true,
                )
                .unwrap()
        });
        assert_eq!(result.status, Some(0), "{result:?}");
        assert_eq!(
            result.stdout,
            format!("{}{additional_output}", GOLDEN.replace("\r\n", "\n"))
        );
        assert!(result.stderr.is_empty(), "{result:?}");
    }
}

/// Select the explicitly supplied production archives for the native suites.
fn redis_toolchain(target: &xiao_codegen_llvm::TargetDescription) -> xiao_codegen_llvm::Toolchain {
    let tools = xiao_codegen_llvm::Toolchain::new(
        std::env::var_os("XIAO_CLANG").unwrap_or_else(|| "clang".into()),
    )
    .with_runtime_library(PathBuf::from(
        std::env::var_os("XIAO_RUNTIME_LIBRARY").expect("XIAO_RUNTIME_LIBRARY"),
    ))
    .probe_native_static_libraries("rustc", target)
    .unwrap();
    if let Some(component) = std::env::var_os("XIAO_REDIS_RUNTIME_LIBRARY") {
        tools.with_runtime_redis_library(component)
    } else {
        tools
    }
}
