//! MySQL draft: explicit component, portable artifacts and local TLS peer.
use serde_json::Value;
use xiao_driver::{
    CORE_VERSION, PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunOptions, SourceIdentity,
    dispatch,
};
const SOURCE: &str = include_str!("../../../../../tests/fixtures/docs/db/mysql/client.xiao.txt");
const MASK: u64 = 0x32a;

fn run(source: &str, capabilities: u64) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: "mysql".into(),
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
            ..RunOptions::default()
        },
    }))
    .unwrap()
}

#[test]
fn private_operations_are_not_user_intrinsics() {
    let value = run("mysql_connect(\"example\", 2000)\n", MASK);
    assert_ne!(value["exit_code"], 0, "{value}");
    assert!(!value.to_string().contains("DB_CONFIG"));
}

#[cfg(not(feature = "db-mysql"))]
#[test]
fn disabled_component_rejects_import() {
    assert!(
        xiao_driver::FrontendCompiler::new()
            .compile(&xiao_driver::FrontendRequest::from_text(SOURCE))
            .is_err()
    );
    let value = run(SOURCE, MASK);
    assert_ne!(value["exit_code"], 0, "{value}");
    assert!(!value.to_string().contains("DB_CONFIG"));

    let artifact = xiao_driver::FrontendCompiler::new()
        .compile(&xiao_driver::FrontendRequest::from_text("print(1)\n"))
        .unwrap();
    let program = xiao_bytecode::lower_program(artifact.ir());
    let mut metadata = xiao_bytecode::XiaocMetadata::default();
    metadata.set_required_capabilities(0);
    metadata
        .dependencies
        .push(xiao_codegen_llvm::database_dependency_fingerprint(
            xiao_intrinsics::DATABASE_COMPONENTS
                .into_iter()
                .find(|component| component.name == "mysql")
                .unwrap(),
        ));
    let bytes = xiao_bytecode::encode_xiaoc(&program, metadata).unwrap();
    assert!(matches!(
        xiao_vm::run_xiaoc(&bytes, Default::default()),
        Err(xiao_bytecode::XiaocError::InvalidMetadata(message)) if message.contains("MySQL")
    ));
}

#[cfg(feature = "db-mysql")]
#[test]
fn preflight() {
    for (mask, code) in [
        (0x7f, "X06-RUNTIME-026"),
        (0x200, "X06-RUNTIME-026"),
        (0x208, "X06-RUNTIME-026"),
        (0x20a, "X06-RUNTIME-026"),
        (MASK, "DB_CONFIG"),
    ] {
        let value = run(SOURCE, mask);
        assert_eq!(value["report"]["code"], code, "{value}");
    }
}

#[cfg(feature = "db-mysql")]
#[test]
fn namespace_and_qualified_imports() {
    for (import, connect) in [
        ("import std.db.mysql", "std.db.mysql.connect"),
        ("from std.db import mysql", "mysql.connect"),
        ("import std.db as db", "db.mysql.connect"),
        ("import std as root", "root.db.mysql.connect"),
        ("from std.db.mysql import connect", "connect"),
    ] {
        let value = run(&format!("{import}\n{connect}(\"example\", 2000)\n"), MASK);
        assert_eq!(value["report"]["code"], "DB_CONFIG", "{import}: {value}");
    }
}

#[cfg(feature = "mysql-evidence")]
fn success(value: &Value) {
    assert_eq!(value["exit_code"], 0, "{value}");
    let output: String = value["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|e| e["kind"] == "intrinsic_output")
        .map(|e| e["data"]["text"].as_str().unwrap())
        .collect();
    assert_eq!(
        output,
        include_str!("../../../../../tests/fixtures/docs/db/mysql/client.stdout.txt")
            .replace("\r\n", "\n")
    );
    assert!(!value.to_string().contains("fixture-only-secret"));
}

#[cfg(feature = "mysql-evidence")]
#[test]
fn vm_end_to_end() {
    for alias in ["std", "stdlib"] {
        let source = SOURCE.replace("std.db", &format!("{alias}.db"));
        xiao_runtime_mysql::fixture::with_loopback(|| success(&run(&source, MASK)));
    }
}

#[cfg(feature = "mysql-evidence")]
#[test]
fn portable_replay() {
    use std::fs;
    use xiao_driver::{ArchiveBuildRequest, CancellationToken, build_archive};
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("xiao-mysql-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let source = root.join("main.xiao");
    fs::write(&source, SOURCE).unwrap();
    let mut request = ArchiveBuildRequest::new(&source);
    request.cache_root = Some(root.join("cache"));
    let built = build_archive(&request, &CancellationToken::new()).unwrap();
    assert_eq!(built.index.stdlib_modules, ["stdlib.db.mysql"]);
    assert_eq!(built.index.required_capabilities, MASK);
    let archive_bytes = fs::read(&built.output).unwrap();
    let archive = xiao_xar::decode_xar(&archive_bytes).unwrap();
    let entry = built
        .index
        .entries
        .iter()
        .find(|entry| entry.logical_path == built.index.entry)
        .unwrap();
    let bytes = archive
        .read_object(entry.object_kind, entry.digest)
        .unwrap();
    let credential = b"fixture-only-secret";
    for artifact in [&archive_bytes[..], &bytes[..]] {
        assert!(
            !artifact
                .windows(credential.len())
                .any(|window| window == credential)
        );
    }
    let file = xiao_bytecode::decode_xiaoc(&bytes).unwrap();
    assert_eq!(file.metadata.required_capabilities().unwrap(), Some(MASK));
    assert!(
        !file
            .metadata
            .dependencies
            .iter()
            .any(|d| d.starts_with("http-dependencies:"))
    );
    for prefixes in [
        &["mysql-dependencies:"][..],
        &["required_capabilities:"],
        &["mysql-dependencies:", "required_capabilities:"],
    ] {
        let mut incomplete = file.metadata.clone();
        incomplete
            .dependencies
            .retain(|d| !prefixes.iter().any(|prefix| d.starts_with(prefix)));
        assert!(xiao_bytecode::encode_xiaoc(&file.program, incomplete).is_err());
    }
    let bytecode = root.join("entry.xiaoc");
    let wrong = root.join("wrong-mysql-dependency.xiaoc");
    let mut metadata = file.metadata.clone();
    metadata
        .dependencies
        .retain(|d| !d.starts_with("mysql-dependencies:"));
    metadata
        .dependencies
        .push(format!("mysql-dependencies:sha256={}", "0".repeat(64)));
    fs::write(
        &wrong,
        xiao_bytecode::encode_xiaoc(&file.program, metadata).unwrap(),
    )
    .unwrap();
    let denied = dispatch(
        serde_json::from_value(serde_json::json!({
            "type":"run_xiaoc", "request_id":"mysql", "path":wrong,
            "core_version":CORE_VERSION, "protocol_version":PROTOCOL_VERSION,
            "options":RunOptions{capabilities:MASK,..RunOptions::default()}
        }))
        .unwrap(),
    );
    let denied = serde_json::to_value(denied).unwrap();
    assert_eq!(denied["error"]["code"], "X11-XIAOC-001", "{denied}");
    assert!(denied["events"].as_array().is_none_or(Vec::is_empty));
    fs::write(&bytecode, bytes).unwrap();
    fs::remove_file(&source).unwrap();
    for (path, operation) in [(&bytecode, "run_xiaoc"), (&built.output, "run_archive")] {
        let replay = |capabilities| {
            let request = serde_json::json!({"type":operation,"request_id":"mysql","path":path,
                "core_version":CORE_VERSION,"protocol_version":PROTOCOL_VERSION,
                "options":RunOptions{capabilities,..RunOptions::default()}});
            serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
        };
        for bit in [0x200, 8, 2, 0x100] {
            let denied = replay(MASK & !bit);
            assert_eq!(denied["error"]["code"], "X06-RUNTIME-026", "{denied}");
            assert!(denied["events"].as_array().is_none_or(Vec::is_empty));
        }
        if operation == "run_archive" {
            let denied = replay(0);
            assert_eq!(denied["error"]["code"], "X06-RUNTIME-026", "{denied}");
            assert!(
                denied["error"]["message"]
                    .as_str()
                    .unwrap()
                    .contains("database, network, clock, crypto"),
                "{denied}"
            );
        }
        xiao_runtime_mysql::fixture::with_loopback(|| success(&replay(MASK)));
    }
    assert_eq!(root.canonicalize().unwrap(), root);
    fs::remove_dir_all(root).unwrap();
}

#[cfg(feature = "db-mysql")]
#[test]
fn lowering() {
    use xiao_codegen_llvm::{CodegenOptions, TargetDescription, lower_program};
    use xiao_driver::{FrontendCompiler, FrontendRequest};
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(SOURCE))
        .unwrap();
    let lower = |mask| {
        lower_program(
            artifact.ir(),
            &CodegenOptions::for_target(TargetDescription::host())
                .with_capabilities(mask)
                .unwrap(),
        )
    };
    let module = lower(MASK).unwrap();
    assert!(module.runtime_components.iter().any(|c| c == "mysql"));
    assert!(!module.runtime_components.iter().any(|c| c == "http"));
    assert!(module.text.contains("@xiao_runtime_mysql_connect(ptr"));
    assert!(module.text.contains("i32 8, label %mysql.error"));
    for (import, connect) in [
        ("import std.db.mysql", "std.db.mysql.connect"),
        ("from std.db import mysql", "mysql.connect"),
        ("from std.db.mysql import connect", "connect"),
    ] {
        let artifact = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(format!(
                "{import}\n{connect}(\"example\", 2000)\n"
            )))
            .unwrap();
        let module = lower_program(
            artifact.ir(),
            &CodegenOptions::for_target(TargetDescription::host())
                .with_capabilities(MASK)
                .unwrap(),
        )
        .unwrap_or_else(|error| panic!("{import}: {error}"));
        assert!(module.runtime_components.iter().any(|c| c == "mysql"));
    }
    for bit in [0x200, 8, 2, 0x100] {
        assert!(
            lower(MASK & !bit)
                .unwrap_err()
                .to_string()
                .contains("X06-RUNTIME-026")
        );
    }
    if let Some(path) = std::env::var_os("XIAO_LLVM_AS") {
        xiao_codegen_llvm::Toolchain::new("clang")
            .with_llvm_as(path)
            .validate_llvm_ir(&module.text, &TargetDescription::host())
            .unwrap();
    }
}

#[cfg(feature = "db-mysql")]
#[test]
#[ignore = "requires paired production static archives and host LLVM"]
fn native_no_profile() {
    use xiao_codegen_llvm::{
        ArtifactVerification, CodegenOptions, NativeRun, TargetDescription, Toolchain,
    };
    use xiao_driver::{FrontendNativeDriver, FrontendRequest, NativeBuildRequest};
    let target = TargetDescription::host();
    let mut tools = Toolchain::new("clang")
        .with_llvm_as("llvm-as")
        .with_llc("llc")
        .with_runtime_library(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap())
        .with_runtime_mysql_library(std::env::var_os("XIAO_MYSQL_LIBRARY").unwrap())
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let http_library = std::env::var_os("XIAO_HTTP_LIBRARY");
    let mysql_source = "import std.db.mysql as mysql\ntry\n    c = mysql.connect(\"example\", 3000)\n    mysql.close(c)\ncatch e as Error\n    print(error_code(e))\n";
    let http_source = "import std.http as http\nh = http.client_open()\nhttp.client_close(h)\n";
    let mut cases = vec![("mysql", mysql_source.to_owned(), false, true, "DB_CONFIG\n")];
    if let Some(http_library) = http_library {
        tools = tools.with_runtime_http_library(http_library);
        cases.extend([
            ("core", "print(1)\n".to_owned(), false, false, "1\n"),
            ("http", http_source.to_owned(), true, false, ""),
            (
                "both",
                format!("{http_source}{mysql_source}"),
                true,
                true,
                "DB_CONFIG\n",
            ),
        ]);
    }
    let root = std::env::temp_dir()
        .canonicalize()
        .unwrap()
        .join(format!("xiao-mysql-native-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    for (name, source, http, mysql, expected) in cases {
        for level in [0, 3] {
            let output = root.join(format!("{name}-{level}{}", std::env::consts::EXE_SUFFIX));
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(&source),
                target.clone(),
                tools.clone(),
                output,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_optimization_level(level)
                    .unwrap()
                    .with_capabilities(MASK)
                    .unwrap(),
            );
            let artifact = FrontendNativeDriver::new().build(&request).unwrap().native;
            let composition = &artifact.artifact_runtime;
            if http || mysql {
                assert_eq!(composition.verification, ArtifactVerification::Complete);
            }
            for (component, expected) in [("http", http), ("mysql", mysql)] {
                assert_eq!(
                    composition
                        .observed_components
                        .iter()
                        .any(|c| c == component),
                    expected
                );
                assert_eq!(
                    composition
                        .declared_components
                        .iter()
                        .any(|c| c == component),
                    expected
                );
            }
            if mysql {
                assert_eq!(
                    artifact
                        .native_metadata
                        .as_ref()
                        .unwrap()
                        .required_capabilities
                        & 0x30a,
                    0x30a
                );
            }
            let result = NativeRun::new(&artifact).run().unwrap();
            assert_eq!(
                result.status,
                Some(0),
                "{name} -O{level}: {}",
                result.stderr
            );
            assert_eq!(result.stdout, expected);
            assert!(result.stderr.is_empty());
        }
    }
    assert_eq!(root.canonicalize().unwrap(), root);
    std::fs::remove_dir_all(root).unwrap();
}
