//! PostgreSQL module discovery, capability and native lowering contracts.
#![cfg(feature = "db-postgres")]
use serde_json::Value;
use std::{fs, path::Path};
#[cfg(feature = "pg-evidence")]
use std::{thread, time::Duration};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, FrontendCompiler, FrontendRequest,
    PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunOptions, SourceIdentity, build_archive,
    dispatch,
};

const SOURCE: &str = include_str!("../../../../../tests/fixtures/docs/db/postgres/client.xiao.txt");
const GRANTED: u64 = 0x32a;

#[test]
#[cfg(feature = "pg-evidence")]
fn tutorial_round_trip() {
    for alias in ["std", "stdlib"] {
        let source = SOURCE.replace("import std.", &format!("import {alias}."));
        xiao_runtime_postgres::fixture::tutorial(|| {
            assert_tutorial_output(&run(&source, GRANTED));
        });
    }
}

#[test]
#[cfg(feature = "pg-evidence")]
fn root_cancellation_reports_unknown_commit_without_replay() {
    xiao_runtime_postgres::fixture::with_unconfirmed_commit(|commit_received, disconnect| {
        let cancellation = CancellationToken::new();
        let notifier = cancellation.clone();
        let notification = thread::spawn(move || {
            // Frontend and standard-library compilation precede the VM session.
            commit_received
                .recv_timeout(Duration::from_secs(30))
                .expect("the server must receive COMMIT before root cancellation");
            notifier.cancel();
            disconnect
                .send(())
                .expect("the server is waiting to discard the unconfirmed session");
        });
        let request = xiao_driver::DriverRequest::new(FrontendRequest::from_text(
            "import std.db.postgres as pg\nconn = pg.connect(\"tutorial\", 2000)\ntx = pg.begin(conn, 2000)\npg.commit(tx, 2000)\n",
        ))
        .with_capabilities(GRANTED)
        .unwrap()
        .with_cancellation(cancellation);
        let outcome = xiao_driver::run(&request);
        assert_eq!(outcome.code(), Some("X09-DRIVER-001"), "{outcome:?}");
        let report = match &outcome {
            xiao_driver::DriverOutcome::Rejected(error) => error.report().unwrap(),
            other => panic!("expected the original root cancellation, got {other:?}"),
        };
        assert_eq!(report.code, "X09-DRIVER-001", "{report:?}");
        let unknown: Vec<_> = report
            .suppressed
            .iter()
            .filter(|diagnostic| diagnostic.code == "DB_OUTCOME_UNKNOWN")
            .collect();
        assert_eq!(unknown.len(), 1, "{report:?}");
        notification.join().unwrap();
    });
}

#[test]
#[cfg(feature = "pg-evidence")]
fn deadline_reports_unknown_commit_without_replay() {
    let source = "import std.db.postgres as pg\nconn = pg.connect(\"tutorial\", 2000)\ntx = pg.begin(conn, 2000)\npg.commit(tx, 30000)\n";
    // Compile before the deadline window so the request deadline expires during COMMIT, not parsing.
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap();
    xiao_runtime_postgres::fixture::with_unconfirmed_commit(|commit_received, disconnect| {
        let request = xiao_driver::DriverRequest::new(FrontendRequest::from_text(source))
            .with_capabilities(GRANTED)
            .unwrap()
            .with_timeout(Duration::from_millis(4000));
        let mut driver = xiao_driver::FrontendVmDriver::new();
        let outcome = driver.run_artifact(&artifact, &request);
        commit_received
            .recv_timeout(Duration::from_secs(2))
            .expect("the server must receive COMMIT before the deadline");
        disconnect
            .send(())
            .expect("the server is waiting to discard the unconfirmed session");
        assert_eq!(outcome.code(), Some("X09-DRIVER-002"), "{outcome:?}");
        let report = match &outcome {
            xiao_driver::DriverOutcome::Rejected(error) => error.report().unwrap(),
            other => panic!("expected the original root deadline, got {other:?}"),
        };
        assert_eq!(report.code, "X09-DRIVER-002", "{report:?}");
        let unknown: Vec<_> = report
            .suppressed
            .iter()
            .filter(|diagnostic| diagnostic.code == "DB_OUTCOME_UNKNOWN")
            .collect();
        assert_eq!(unknown.len(), 1, "{report:?}");
    });
}

#[cfg(feature = "pg-evidence")]
fn assert_tutorial_output(result: &Value) {
    assert_eq!(result["exit_code"], 0, "{result}");
    let text: String = result["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "intrinsic_output")
        .map(|e| e["data"]["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        text,
        include_str!("../../../../../tests/fixtures/docs/db/postgres/client.stdout")
            .replace("\r\n", "\n")
    );
}

fn run(source: &str, capabilities: u64) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: "pg-test".into(),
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
        options: RunOptions {
            capabilities,
            ..Default::default()
        },
    }))
    .unwrap()
}

#[test]
fn vm_imports_and_denials() {
    for alias in ["std", "stdlib"] {
        let source = SOURCE.replace("import std.", &format!("import {alias}."));
        for (mask, code) in [(0x7f, "X06-RUNTIME-026"), (GRANTED, "DB_CONFIG")] {
            let result = run(&source, mask);
            assert_eq!(result["report"]["code"], code, "{result}");
            assert_eq!(result["exit_code"], 3);
        }
    }
    assert_eq!(
        run("db_postgres_connect(\"tutorial\", 5000)\n", GRANTED)["exit_code"],
        1
    );
}

#[test]
fn native_and_tac() {
    let program = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(SOURCE))
        .unwrap();
    let ir = program.ir();
    let tac = xiao_bytecode::lower_program(ir);
    xiao_bytecode::verify_production(ir, &tac).unwrap();
    for opt in [0, 3] {
        let options = xiao_codegen_llvm::CodegenOptions {
            capabilities: GRANTED,
            optimization_level: opt,
            ..Default::default()
        };
        let module = xiao_codegen_llvm::lower_program(ir, &options).unwrap();
        assert!(
            module
                .text
                .contains("call i32 @xiao_runtime_db_postgres_query")
        );
        assert!(
            module
                .runtime_components
                .iter()
                .any(|name| name == "postgres")
        );
        assert!(xiao_codegen_llvm::lower_program(ir, &Default::default()).is_err());
    }
}

#[test]
#[ignore = "requires paired PostgreSQL static archives and host LLVM"]
fn native_no_profile() {
    use xiao_codegen_llvm::{
        ArtifactVerification, CodegenOptions, NativeRun, TargetDescription, Toolchain,
    };
    use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};

    let target = TargetDescription::host();
    let tools = Toolchain::new("clang")
        .with_llvm_as("llvm-as")
        .with_llc("llc")
        .with_runtime_library(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap())
        .with_runtime_postgres_library(std::env::var_os("XIAO_POSTGRES_LIBRARY").unwrap())
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let source = "import std.db.postgres as pg\ntry\n    conn = pg.connect(\"missing\", 3000)\n    pg.close(conn, 3000)\ncatch e as Error\n    print(error_code(e))\n";
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("xiao-pg-native-{}", std::process::id()));
    fs::create_dir(&root).unwrap();

    for level in [0, 3] {
        let output = root.join(format!("pg-{level}{}", std::env::consts::EXE_SUFFIX));
        let request = NativeBuildRequest::new(
            FrontendRequest::from_text(source),
            target.clone(),
            tools.clone(),
            output,
        )
        .with_codegen_options(
            CodegenOptions::for_target(target.clone())
                .with_optimization_level(level)
                .unwrap()
                .with_capabilities(GRANTED)
                .unwrap(),
        );
        let artifact = FrontendNativeDriver::new().build(&request).unwrap().native;
        let composition = &artifact.artifact_runtime;
        assert_eq!(composition.verification, ArtifactVerification::Complete);
        assert!(
            composition
                .observed_components
                .iter()
                .any(|component| component == "postgres")
        );
        assert!(
            composition
                .declared_components
                .iter()
                .any(|component| component == "postgres")
        );
        assert_eq!(
            artifact
                .native_metadata
                .as_ref()
                .unwrap()
                .required_capabilities
                & 0x30a,
            0x30a
        );

        let result = NativeRun::new(&artifact).run().unwrap();
        assert_eq!(result.status, Some(0), "-O{level}: {}", result.stderr);
        assert_eq!(result.stdout, "DB_CONFIG\n");
        assert!(result.stderr.is_empty());
    }

    assert_eq!(root.canonicalize().unwrap(), root);
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn portable_carrier_requires_database_grant_and_dependencies() {
    let temp = std::env::temp_dir().canonicalize().unwrap();
    let root = temp.join(format!("xiao-26-postgres-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    struct Cleanup<'a>(&'a Path, &'a Path);
    impl Drop for Cleanup<'_> {
        fn drop(&mut self) {
            if let Ok(root) = self.0.canonicalize()
                && root.parent() == Some(self.1)
                && root.file_name() == self.0.file_name()
            {
                let _ = fs::remove_dir_all(root);
            }
        }
    }
    let _cleanup = Cleanup(&root, &temp);
    let source = root.join("main.xiao");
    fs::write(&source, SOURCE).unwrap();
    let mut request = ArchiveBuildRequest::new(&source);
    request.cache_root = Some(root.join("cache"));
    let built = build_archive(&request, &CancellationToken::new()).unwrap();
    assert_eq!(built.index.required_capabilities, GRANTED);
    assert!(
        built
            .index
            .stdlib_modules
            .iter()
            .any(|name| name == "stdlib.db.postgres")
    );

    let archive = xiao_xar::decode_xar(&fs::read(&built.output).unwrap()).unwrap();
    let entry = built
        .index
        .entries
        .iter()
        .find(|entry| entry.logical_path == built.index.entry)
        .unwrap();
    let bytes = archive
        .read_object(entry.object_kind, entry.digest)
        .unwrap();
    let file = xiao_bytecode::decode_xiaoc(&bytes).unwrap();
    assert_eq!(
        file.metadata.required_capabilities().unwrap(),
        Some(GRANTED)
    );
    let fingerprint = xiao_codegen_llvm::database_dependency_fingerprint(
        xiao_intrinsics::DATABASE_COMPONENTS
            .into_iter()
            .find(|component| component.name == "postgres")
            .unwrap(),
    );
    assert!(file.metadata.dependencies.contains(&fingerprint));
    let xiaoc = root.join("entry.xiaoc");
    fs::write(&xiaoc, &bytes).unwrap();
    fs::remove_file(source).unwrap();

    let replay = |path: &Path, operation: &str, capabilities| {
        let request = serde_json::json!({
            "type": operation, "path": path, "request_id": "pg-carrier-test",
            "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
            "options": RunOptions { capabilities, ..Default::default() },
        });
        serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
    };
    for (path, op) in [(&xiaoc, "run_xiaoc"), (&built.output, "run_archive")] {
        let denied = replay(path, op, GRANTED & !xiao_intrinsics::CAPABILITY_DATABASE);
        assert_eq!(denied["exit_code"], 2, "{denied}");
        assert_eq!(denied["error"]["code"], "X06-RUNTIME-026", "{denied}");
        #[cfg(feature = "pg-evidence")]
        xiao_runtime_postgres::fixture::tutorial(|| {
            assert_tutorial_output(&replay(path, op, GRANTED));
        });
    }

    let mut metadata = file.metadata;
    metadata.dependencies.retain(|item| item != &fingerprint);
    assert!(xiao_bytecode::encode_xiaoc(&file.program, metadata.clone()).is_err());
    metadata
        .dependencies
        .push("postgres-dependencies:sha256=stale".to_owned());
    let stale = xiao_bytecode::encode_xiaoc(&file.program, metadata).unwrap();
    fs::write(&xiaoc, &stale).unwrap();
    let rejected = replay(&xiaoc, "run_xiaoc", GRANTED);
    assert_eq!(rejected["error"]["code"], "X11-XIAOC-001", "{rejected}");
    let object = xiao_xar::XarObject::from_bytes(entry.object_kind, stale);
    let mut invalid = built.index.clone();
    assert_eq!(invalid.entries.len(), 1);
    invalid.entries[0].digest = object.digest;
    assert!(xiao_xar::encode_xar(&invalid, &[object]).is_err());
}
