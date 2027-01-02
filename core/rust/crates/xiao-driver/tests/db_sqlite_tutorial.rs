//! SQLite VM, capability and optional native tutorial tests.

use serde_json::Value;
use std::path::PathBuf;
use xiao_driver::protocol::RunArguments;
use xiao_driver::{
    CORE_VERSION, PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunOptions, SourceIdentity,
    dispatch,
};

const MEMORY: &str = include_str!("../../../../../tests/fixtures/docs/db/sqlite/memory.xiao.txt");
#[cfg(feature = "db-sqlite")]
const FILE: &str = include_str!("../../../../../tests/fixtures/docs/db/sqlite/client.xiao.txt");
#[cfg(feature = "db-sqlite")]
const MEMORY_OUT: &str = include_str!("../../../../../tests/fixtures/docs/db/sqlite/memory.stdout");
#[cfg(feature = "db-sqlite")]
const FILE_OUT: &str = include_str!("../../../../../tests/fixtures/docs/db/sqlite/client.stdout");
#[cfg(feature = "db-sqlite")]
const SAVEPOINT: &str =
    include_str!("../../../../../tests/fixtures/docs/db/sqlite/savepoint.xiao.txt");
#[cfg(feature = "db-sqlite")]
const SAVEPOINT_OUT: &str =
    include_str!("../../../../../tests/fixtures/docs/db/sqlite/savepoint.stdout");

fn run(source: &str, capabilities: u64, path: Option<PathBuf>) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: "sqlite".into(),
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
            arguments: path.map(|p| RunArguments {
                program_name: "sqlite".into(),
                argv: vec![p.to_str().unwrap().into()],
            }),
            ..Default::default()
        },
    }))
    .unwrap()
}

#[cfg(not(feature = "db-sqlite"))]
#[test]
fn disabled_component_cannot_open_a_database() {
    assert_ne!(run(MEMORY, 0x3ff, None)["exit_code"], 0);
}

#[cfg(feature = "db-sqlite")]
#[test]
fn sqlite_vm_golden() {
    for (source, expected, mask) in [(MEMORY, MEMORY_OUT, 0x220), (FILE, FILE_OUT, 0x225)] {
        for prefix in ["std", "stdlib"] {
            let source = source.replace("std.db.sqlite", &format!("{prefix}.db.sqlite"));
            let dir = std::env::temp_dir()
                .join(format!("xiao-sqlite-vm-{}-{prefix}", std::process::id()));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join("example.sqlite");
            let response = run(&source, mask, Some(path.clone()));
            if path.exists() {
                std::fs::remove_file(path).unwrap();
            }
            std::fs::remove_dir(dir).unwrap();
            assert_eq!(response["exit_code"], 0, "{}", response["report"]);
            let text: String = response["events"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|event| event["kind"] == "intrinsic_output")
                .map(|event| event["data"]["text"].as_str().unwrap())
                .collect();
            assert_eq!(text, expected.replace("\r\n", "\n"));
        }
    }
}

#[cfg(feature = "db-sqlite")]
#[test]
/// Replay the savepoint tutorial using both public SQLite module identities.
fn sqlite_vm_savepoint_golden() {
    for prefix in ["std", "stdlib"] {
        let source = SAVEPOINT.replace("std.db.sqlite", &format!("{prefix}.db.sqlite"));
        let response = run(&source, 0x220, None);
        assert_eq!(response["exit_code"], 0, "{}", response["report"]);
        let text: String = response["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|event| event["kind"] == "intrinsic_output")
            .map(|event| event["data"]["text"].as_str().unwrap())
            .collect();
        assert_eq!(text, SAVEPOINT_OUT.replace("\r\n", "\n"));
    }
}

#[cfg(feature = "db-sqlite")]
#[test]
fn sqlite_vm_permissions() {
    let source = "import std.db.sqlite as sq\nsq.connect(\"file:forbidden\", \"ro\", 0)\n";
    for (mask, missing) in [
        (0, "database"),
        (1, "database"),
        (0x7f, "database"),
        (0x200, "filesystem"),
    ] {
        let response = run(source, mask, None);
        assert_eq!(response["report"]["code"], "X06-RUNTIME-026", "{response}");
        assert!(
            response["report"].to_string().contains(missing),
            "{response}"
        );
        assert!(!response["report"].to_string().contains("forbidden"));
    }
    assert_eq!(
        run(
            "import std.db.sqlite as sq\nsq.close(sq.connect(\":memory:\", \"memory\", 3000), 500)\n",
            0x200,
            None
        )["exit_code"],
        0
    );
}

#[cfg(feature = "db-sqlite")]
#[test]
/// The parent and a child task use one SQLite quota while keeping their handles local.
fn sqlite_vm_child_shares_the_parent_connection_limit() {
    let mut source = String::from(
        r#"import std.db.sqlite as sq
from std.concurrent import current_runtime, spawn, join
def worker() -> int
    db = sq.open_memory(1000)
    sq.close(db, 500)
    return 7
rt = current_runtime()
"#,
    );
    for i in 0..8 {
        source.push_str(&format!("db{i} = sq.open_memory(1000)\n"));
    }
    let mut full = source.clone();
    full.push_str("task = spawn(rt, worker)\nprint(join(task))\n");
    let response = run(&full, 0x220, None);
    assert_ne!(response["exit_code"], 0, "{response}");
    assert!(
        response["report"].to_string().contains("DB_LIMIT"),
        "{response}"
    );

    source.push_str("sq.close(db0, 500)\ntask = spawn(rt, worker)\nprint(join(task))\n");
    let response = run(&source, 0x220, None);
    assert_eq!(response["exit_code"], 0, "{response}");
}

#[cfg(feature = "db-sqlite")]
#[test]
fn sqlite_namespace_imports_compile_for_vm_and_native() {
    use xiao_codegen_llvm::{CodegenOptions, TargetDescription, lower_program};
    use xiao_driver::{FrontendCompiler, FrontendRequest};

    for (import, prefix) in [
        ("import std.db.sqlite", "std.db.sqlite"),
        ("import stdlib.db.sqlite", "stdlib.db.sqlite"),
        ("from std.db import sqlite as sq", "sq"),
    ] {
        let source =
            format!("{import}\nconn = {prefix}.open_memory(1000)\n{prefix}.close(conn, 1000)\n");
        let response = run(&source, 0x200, None);
        assert_eq!(response["exit_code"], 0, "{response}");
        let frontend = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(&source))
            .unwrap();
        let options = CodegenOptions::for_target(TargetDescription::host())
            .with_capabilities(0x200)
            .unwrap();
        let module = lower_program(&frontend.ir, &options).unwrap();
        assert!(
            module
                .runtime_components
                .iter()
                .any(|name| name == "sqlite")
        );
    }
}

#[cfg(feature = "db-sqlite")]
#[test]
/// Replay the memory, file and savepoint tutorials after removing their Xiao sources.
fn sqlite_portable_replay() {
    portable_replay("memory", MEMORY, MEMORY_OUT, 0x220);
    portable_replay("file", FILE, FILE_OUT, 0x225);
    portable_replay("savepoint", SAVEPOINT, SAVEPOINT_OUT, 0x220);
}

#[cfg(feature = "db-sqlite")]
fn portable_replay(name: &str, code: &str, golden: &str, mask: u64) {
    use std::fs;
    use xiao_driver::{ArchiveBuildRequest, CancellationToken, build_archive};
    let dir =
        std::env::temp_dir().join(format!("xiao-sqlite-archive-{}-{name}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let source = dir.join("main.xiao");
    fs::write(&source, code).unwrap();
    let mut request = ArchiveBuildRequest::new(&source);
    request.cache_root = Some(dir.join("cache"));
    let build = build_archive(&request, &CancellationToken::new()).unwrap();
    assert!(
        build
            .index
            .stdlib_modules
            .iter()
            .any(|module| module == "stdlib.db.sqlite")
    );
    assert_eq!(build.index.required_capabilities, mask);
    let archive = xiao_xar::decode_xar(&fs::read(&build.output).unwrap()).unwrap();
    let entry = build
        .index
        .entries
        .iter()
        .find(|e| e.logical_path == build.index.entry)
        .unwrap();
    let bytes = archive
        .read_object(entry.object_kind, entry.digest)
        .unwrap();
    let mut file = xiao_bytecode::decode_xiaoc(&bytes).unwrap();
    assert_eq!(file.metadata.required_capabilities().unwrap(), Some(mask));
    let deps = &mut file.metadata.dependencies;
    assert!(
        deps.contains(&xiao_codegen_llvm::database_dependency_fingerprint(
            xiao_intrinsics::DATABASE_COMPONENTS
                .into_iter()
                .find(|component| component.name == "sqlite")
                .unwrap()
        ))
    );
    assert!(!deps.iter().any(|d| d.starts_with("http-dependencies:")));
    deps.retain(|d| !d.starts_with("required_capabilities:"));
    assert!(xiao_bytecode::encode_xiaoc(&file.program, file.metadata.clone()).is_err());
    file.metadata
        .dependencies
        .retain(|d| !d.starts_with("sqlite-dependencies:"));
    assert!(!xiao_codegen_llvm::database_dependencies_match(
        xiao_intrinsics::DATABASE_COMPONENTS
            .into_iter()
            .find(|component| component.name == "sqlite")
            .unwrap(),
        &file.metadata.dependencies
    ));
    let bytecode = dir.join("entry.xiaoc");
    fs::write(&bytecode, bytes).unwrap();
    fs::remove_file(source).unwrap();
    for (path, op) in [(&bytecode, "run_xiaoc"), (&build.output, "run_archive")] {
        let db_path = dir.join(format!("{op}.db"));
        let mut cases = vec![(mask & !0x201, Some("database"))];
        if mask & 1 != 0 {
            cases.push((mask & !1, Some("filesystem")));
        }
        cases.push((mask, None));
        for (capabilities, missing) in cases {
            let request = serde_json::json!({
                "type": op, "request_id": "sqlite-replay", "path": path,
                "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
                "options": RunOptions {
                    capabilities,
                    arguments: Some(RunArguments {
                        program_name: "sqlite-replay".into(),
                        argv: vec![db_path.to_str().unwrap().into()],
                    }),
                    ..Default::default()
                },
            });
            let response =
                serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap();
            if let Some(missing) = missing {
                assert_eq!(response["error"]["code"], "X06-RUNTIME-026", "{response}");
                assert!(
                    response["error"].to_string().contains(missing),
                    "{response}"
                );
                assert!(response["events"].as_array().is_none_or(Vec::is_empty));
                assert!(!db_path.exists());
            } else {
                assert_eq!(response["exit_code"], 0, "{response}");
                let output: String = response["events"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|e| e["kind"] == "intrinsic_output")
                    .map(|e| e["data"]["text"].as_str().unwrap())
                    .collect();
                assert_eq!(output, golden.replace("\r\n", "\n"));
                assert_eq!(db_path.exists(), name == "file");
            }
        }
    }
    fs::remove_dir_all(dir).unwrap();
}

#[cfg(feature = "db-sqlite")]
#[test]
#[ignore = "Requires host LLVM and sibling core/SQLite static libraries"]
/// Execute paired O0/O3 memory, file and savepoint fixtures against the static Runtime.
fn sqlite_native_golden() {
    use xiao_codegen_llvm::{ArtifactVerification, CodegenOptions, TargetDescription, Toolchain};
    use xiao_driver::{FrontendNativeDriver, FrontendRequest, NativeBuildRequest};
    let target = TargetDescription::host();
    let debug = std::env::current_exe()
        .unwrap()
        .parent()
        .unwrap()
        .parent()
        .unwrap()
        .to_owned();
    let core = if cfg!(windows) {
        "xiao_runtime.lib"
    } else {
        "libxiao_runtime.a"
    };
    let tools = Toolchain::new("clang")
        .with_llvm_as("llvm-as")
        .with_llc("llc")
        .with_runtime_library(
            std::env::var_os("XIAO_RUNTIME_LIBRARY")
                .map_or_else(|| debug.join(core), PathBuf::from),
        )
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let driver = FrontendNativeDriver::new();
    let root = std::env::temp_dir().join(format!("xiao-sqlite-native-{}", std::process::id()));
    std::fs::create_dir(&root).unwrap();
    let cases = [
        ("std-memory", MEMORY.to_owned(), MEMORY_OUT, 0x220),
        (
            "stdlib-memory",
            MEMORY.replace("std.db.sqlite", "stdlib.db.sqlite"),
            MEMORY_OUT,
            0x220,
        ),
        ("file", FILE.to_owned(), FILE_OUT, 0x225),
        ("savepoint", SAVEPOINT.to_owned(), SAVEPOINT_OUT, 0x220),
    ];
    for (name, source, expected, mask) in &cases {
        for level in [0, 3] {
            let dir = root.join(format!("{name}-o{level}"));
            std::fs::create_dir(&dir).unwrap();
            let path = dir.join("example.sqlite");
            let exe = dir.join(format!("example{}", std::env::consts::EXE_SUFFIX));
            let request = NativeBuildRequest::new(
                FrontendRequest::from_text(source.clone()),
                target.clone(),
                tools.clone(),
                &exe,
            )
            .with_codegen_options(
                CodegenOptions::for_target(target.clone())
                    .with_capabilities(*mask)
                    .unwrap()
                    .with_optimization_level(level)
                    .unwrap(),
            );
            let mut denied_masks = vec![(*mask & !0x201, "database")];
            if *name == "file" {
                denied_masks.push((*mask & !1, "filesystem"));
            }
            for (capabilities, missing) in denied_masks {
                let denied = driver
                    .run_application(
                        &request,
                        &RunOptions {
                            capabilities,
                            ..Default::default()
                        },
                        [&path],
                    )
                    .unwrap();
                assert_eq!(denied.status, Some(2));
                assert!(
                    denied.stderr.contains("X06-RUNTIME-026"),
                    "{}",
                    denied.stderr
                );
                assert!(denied.stderr.contains(missing), "{}", denied.stderr);
                assert!(denied.stdout.is_empty());
                assert!(!exe.exists() && !path.exists());
            }

            let built = driver.build(&request).unwrap();
            let native = &built.native;
            let composition = &native.artifact_runtime;
            assert_eq!(composition.verification, ArtifactVerification::Complete);
            assert!(
                composition
                    .declared_components
                    .iter()
                    .any(|c| c == "sqlite")
            );
            assert!(
                composition
                    .observed_components
                    .iter()
                    .any(|c| c == "sqlite")
            );
            assert!(
                !composition
                    .dependencies
                    .iter()
                    .any(|d| d.to_ascii_lowercase().contains("sqlite3"))
            );
            assert_eq!(
                native
                    .native_metadata
                    .as_ref()
                    .unwrap()
                    .required_capabilities,
                *mask & 0x201
            );
            let result = xiao_codegen_llvm::NativeRun::new(native)
                .run_with_control([&path], None, None, None, true)
                .unwrap();
            assert_eq!(result.status, Some(0), "{}", result.stderr);
            assert_eq!(result.stderr, "");
            assert_eq!(result.stdout, expected.replace("\r\n", "\n"));
        }
    }
    let core_only = NativeBuildRequest::new(
        FrontendRequest::from_text("import std.db.sqlite as sq\nprint(7)\n"),
        target,
        tools,
        root.join(format!("core-only{}", std::env::consts::EXE_SUFFIX)),
    );
    let native = driver.build(&core_only).unwrap().native;
    assert!(
        !native
            .module
            .runtime_components
            .iter()
            .any(|c| c == "sqlite")
    );
    assert!(
        !native
            .artifact_runtime
            .observed_components
            .iter()
            .any(|c| c == "sqlite")
    );
    let result = xiao_codegen_llvm::NativeRun::new(&native)
        .run_with_control([] as [&str; 0], None, None, None, false)
        .unwrap();
    assert_eq!(result.status, Some(0), "{}", result.stderr);
    assert_eq!(result.stdout, "7\n");
    std::fs::remove_dir_all(&root).unwrap();
}
