//! PostgreSQL module discovery, capability and native lowering contracts.
#![cfg(feature = "db-postgres")]
use serde_json::Value;
use std::{fs, path::Path};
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
