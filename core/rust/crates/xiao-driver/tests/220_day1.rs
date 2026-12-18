//! Batch 220 aggregate import contract.
use xiao_driver::{FrontendCompiler, FrontendRequest};

#[test]
fn all_frozen_aliases_compile() {
    let mut source = String::from("import day1\n");
    for (_, alias) in xiao_syntax::day1::modules() {
        source.push_str(&format!("{alias}\n"));
    }
    FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap();
}

#[test]
fn conflicts_and_forms() {
    for source in [
        "import day1\nimport std.http as http\n",
        "import http\nimport day1\n",
        "import day1, day1\n",
        "http = 1\nimport day1\n",
        "import day1\njson = 1\n",
    ] {
        let error = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap_err();
        assert!(
            error.diagnostics.iter().any(|d| d.code() == "X05-DAY1-002"),
            "{error:?}"
        );
    }
    for source in [
        "import day1 as api\n",
        "import day1.http\n",
        "from day1 import http\n",
        "import std.http as day1\n",
    ] {
        let error = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap_err();
        assert!(
            error.diagnostics.iter().any(|d| d.code() == "X05-DAY1-001"),
            "{error:?}"
        );
    }
}

#[test]
fn unused_imports_have_empty_runtime_closure() {
    let explicit: String = xiao_syntax::day1::modules()
        .map(|(m, a)| format!("import std.{m} as {a}\n"))
        .collect();
    for source in [
        "print(42)\n".to_owned(),
        "import day1\nprint(42)\n".to_owned(),
        format!("{explicit}print(42)\n"),
    ] {
        let artifact = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(&source))
            .unwrap();
        assert!(!xiao_codegen_llvm::program_imports_http(&artifact.ir));
        assert!(
            !artifact
                .ir
                .body
                .iter()
                .any(|s| matches!(s.kind, xiao_ir::IrStatementKind::Import { .. })),
            "{:#?}",
            artifact.ir.body
        );
        let options = xiao_codegen_llvm::CodegenOptions::for_target(
            xiao_codegen_llvm::TargetDescription::host(),
        );
        let native = xiao_codegen_llvm::lower_program(&artifact.ir, &options).unwrap();
        assert!(
            !native
                .runtime_components
                .iter()
                .any(|c| matches!(c.as_str(), "http" | "crypto"))
        );
        let request = xiao_driver::DriverRequest::new(FrontendRequest::from_text(source));
        let outcome = xiao_driver::FrontendVmDriver::new().run(&request);
        assert!(outcome.is_success(), "{outcome:?}");
    }
}

#[test]
fn platform_and_nonverified_rejections() {
    let mut request = FrontendRequest::from_text("import day1\n");
    request.context.target = "i686-pc-windows-msvc".into();
    let error = FrontendCompiler::new().compile(&request).unwrap_err();
    assert!(error.diagnostics.iter().any(|d| d.code() == "X05-DAY1-004"));
    for alias in ["dict", "os", "process", "day1"] {
        let error = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(format!(
                "import day1\n{alias}.missing()\n"
            )))
            .unwrap_err();
        assert!(error.has_errors());
    }
}

#[test]
fn archive_closure_and_cache() {
    use std::fs;
    use xiao_driver::{ArchiveBuildRequest, CancellationToken, build_archive};
    let root = std::env::temp_dir().join(format!("xiao-220-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let source = root.join("main.xiao");
    for (body, expected, module) in [
        ("print(42)", xiao_intrinsics::CAPABILITY_STDOUT, None),
        (
            "print(hash.hex_digest(\"sha256\", []))",
            xiao_intrinsics::CAPABILITY_STDOUT,
            Some("stdlib.hash"),
        ),
        (
            "session = tls.client(\"example.com\", \"\", 5000)\nprint(tls.state(session))\ntls.destroy(session)",
            xiao_intrinsics::CAPABILITY_STDOUT
                | xiao_intrinsics::CAPABILITY_CLOCK
                | xiao_intrinsics::CAPABILITY_CRYPTO,
            Some("stdlib.tls"),
        ),
        (
            "c = http.client_open()\nhttp.client_close(c)",
            xiao_intrinsics::CAPABILITY_NETWORK,
            Some("stdlib.http"),
        ),
        (
            "c = http.client_open()\ntry\n    http.request_tls(c, \"GET\", \"\", [], [], 1)\ncatch e as Error\n    print(error_code(e))\nfinally\n    http.client_close(c)",
            xiao_intrinsics::CAPABILITY_NETWORK
                | xiao_intrinsics::CAPABILITY_CLOCK
                | xiao_intrinsics::CAPABILITY_CRYPTO
                | xiao_intrinsics::CAPABILITY_STDOUT,
            Some("stdlib.http"),
        ),
    ] {
        fs::write(&source, format!("import day1\n{body}\n")).unwrap();
        let mut request = ArchiveBuildRequest::new(&source);
        request.cache_root = Some(root.join("cache"));
        let cold = build_archive(&request, &CancellationToken::new()).unwrap();
        let hot = build_archive(&request, &CancellationToken::new()).unwrap();
        assert_eq!(cold.digest, hot.digest);
        assert!(hot.modules.iter().all(|entry| entry.hit));
        assert_eq!(hot.index.required_capabilities, expected);
        assert_eq!(
            hot.index.stdlib_modules,
            module.into_iter().map(str::to_owned).collect::<Vec<_>>()
        );
        let archive = xiao_xar::decode_xar(&fs::read(&hot.output).unwrap()).unwrap();
        let object = xiao_bytecode::decode_xiaoc(&archive.read_entry().unwrap()).unwrap();
        fs::remove_file(&source).unwrap();
        let replay = serde_json::json!({
            "type": "run_archive", "request_id": "220-replay", "path": hot.output,
            "protocol_version": xiao_driver::PROTOCOL_VERSION, "core_version": xiao_driver::CORE_VERSION,
            "options": xiao_driver::RunOptions { capabilities: expected, ..Default::default() },
        });
        let replay = serde_json::to_value(xiao_driver::dispatch(
            serde_json::from_value(replay).unwrap(),
        ))
        .unwrap();
        assert_eq!(replay["exit_code"], 0, "{replay}");
        assert!(
            object
                .metadata
                .dependencies
                .iter()
                .any(|d| d.starts_with("day1:sha256="))
        );
    }
}

#[cfg(windows)]
#[test]
#[ignore = "requires explicit LLVM and a built Windows core Runtime"]
fn native_executable_import_table() {
    use std::{
        fs,
        path::{Path, PathBuf},
        process::Command,
    };
    use xiao_codegen_llvm::{TargetDescription, Toolchain};
    use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};
    let target = TargetDescription::host();
    let bin = |key| PathBuf::from(std::env::var_os(key).expect(key));
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let runtime = std::env::var_os("XIAO_RUNTIME_LIBRARY")
        .map(PathBuf::from)
        .unwrap_or_else(|| root.join("core/rust/target/debug/xiao_runtime.lib"));
    let clang = bin("XIAO_CLANG");
    let readobj = clang.with_file_name("llvm-readobj.exe");
    let tools = Toolchain::new(clang)
        .with_llvm_as(bin("XIAO_LLVM_AS"))
        .with_llc(bin("XIAO_LLC"))
        .with_runtime_library(runtime)
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let directory = std::env::temp_dir().join(format!("xiao-220-native-{}", std::process::id()));
    fs::create_dir_all(&directory).unwrap();
    let output = directory.join("day1.exe");
    let request = NativeBuildRequest::new(
        FrontendRequest::from_text("import day1\nprint(42)\n"),
        target,
        tools,
        &output,
    );
    let built = FrontendNativeDriver::new().build(&request).unwrap();
    assert!(
        !built
            .native
            .module
            .runtime_components
            .iter()
            .any(|c| matches!(c.as_str(), "http" | "crypto"))
    );
    let run = Command::new(&output).output().unwrap();
    assert!(run.status.success(), "{run:?}");
    assert_eq!(String::from_utf8(run.stdout).unwrap().trim(), "42");
    let readobj = if readobj.is_file() {
        readobj.as_path()
    } else {
        Path::new("llvm-readobj.exe")
    };
    let imports = Command::new(readobj)
        .arg("--coff-imports")
        .arg(&output)
        .output()
        .unwrap();
    assert!(imports.status.success());
    let table = String::from_utf8(imports.stdout).unwrap();
    assert!(!table.to_uppercase().contains("WS2_32"), "{table}");
    assert!(!table.to_uppercase().contains("IPHLPAPI"), "{table}");
    println!("220 Windows native output=42 imports exclude WS2_32/IPHLPAPI");
}

#[test]
fn frozen_registry_coverage_and_equivalence() {
    use std::{collections::BTreeSet, fs, path::Path, time::Instant};
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap();
    let registry: serde_json::Value =
        serde_json::from_slice(&fs::read(root.join("docs/module-registry.json")).unwrap()).unwrap();
    let mut covered = BTreeSet::new();
    for line in xiao_syntax::day1::MANIFEST
        .lines()
        .filter(|line| !line.starts_with('#'))
    {
        let columns: Vec<_> = line.split('\t').collect();
        assert_eq!(columns[0], columns[1]);
        for id in columns[4].split(',') {
            assert!(
                registry["modules"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .any(|m| m["id"] == id && m["status"] == "verified")
            );
            covered.insert(id.to_owned());
        }
    }
    let expected: BTreeSet<_> = registry["modules"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["id"].as_str().unwrap().starts_with("stdlib.") && m["status"] == "verified")
        .map(|m| m["id"].as_str().unwrap().to_owned())
        .collect();
    assert_eq!(
        covered, expected,
        "registry changes require explicit freeze review"
    );
    let authoritative_modules: BTreeSet<String> = expected
        .iter()
        .flat_map(|id| {
            match id.as_str() {
                "stdlib.xiao-standard-library-first-modules" => vec!["text", "path"],
                "stdlib.xiao-standard-library-set" => vec!["set"],
                "stdlib.xiao-standard-library-concurrent" => vec!["concurrent"],
                "stdlib.fmt.template" => vec!["fmt"],
                _ => vec![id.strip_prefix("stdlib.").unwrap()],
            }
            .into_iter()
            .map(str::to_owned)
        })
        .collect();
    let actual_modules: BTreeSet<String> = xiao_syntax::day1::modules()
        .map(|(module, _)| module.to_owned())
        .collect();
    assert_eq!(authoritative_modules, actual_modules);
    assert_eq!(
        actual_modules.len(),
        xiao_syntax::day1::modules().count(),
        "duplicate module rows"
    );
    let explicit: String = xiao_syntax::day1::modules()
        .map(|(m, a)| format!("import std.{m} as {a}\n"))
        .collect();
    let start = Instant::now();
    let aggregate = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text("import day1\nprint(42)\n"))
        .unwrap();
    let aggregate_time = start.elapsed();
    let start = Instant::now();
    let explicit = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(format!(
            "{explicit}print(42)\n"
        )))
        .unwrap();
    println!(
        "220 compile aggregate={aggregate_time:?} explicit={:?}; indexed modules={}/{}",
        start.elapsed(),
        aggregate.ir.modules.len(),
        explicit.ir.modules.len()
    );
    assert_eq!(aggregate.ir.modules, explicit.ir.modules);
    assert_eq!(aggregate.ir.import_fingerprints.len(), 1);
    assert!(explicit.ir.import_fingerprints.is_empty());
    let options =
        xiao_codegen_llvm::CodegenOptions::for_target(xiao_codegen_llvm::TargetDescription::host());
    let native = xiao_codegen_llvm::lower_program(&aggregate.ir, &options).unwrap();
    let mut changed = aggregate.ir.clone();
    changed.import_fingerprints.push("day1:changed".into());
    assert_ne!(
        native.codegen_fingerprint,
        xiao_codegen_llvm::lower_program(&changed, &options)
            .unwrap()
            .codegen_fingerprint
    );
}

#[test]
fn reserved_project_and_source_spans() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("xiao-220-reserved-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(root.join("day1.xiao"), "def value()\n    return 1\n").unwrap();
    let mut request = FrontendRequest::from_text_at("import day1\n", root.join("main.xiao"));
    request.context.project_root = Some(root);
    let error = FrontendCompiler::new().compile(&request).unwrap_err();
    let diagnostic = error
        .diagnostics
        .iter()
        .find(|d| d.code() == "X05-DAY1-003")
        .unwrap();
    assert_eq!(diagnostic.span().unwrap().start(), 7);
    let source = "import day1\nimport std.http as http\n";
    let error = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap_err();
    let diagnostic = error
        .diagnostics
        .iter()
        .find(|d| d.code() == "X05-DAY1-002")
        .unwrap();
    assert_eq!(
        diagnostic.span().unwrap().start(),
        source.rfind("http").unwrap()
    );
}

#[test]
fn usedocs_example_matches_vm() {
    let source = include_str!("../../../../../tests/fixtures/docs/http/day1.xiao");
    let expected = include_str!("../../../../../tests/fixtures/docs/http/day1.stdout");
    let outcome = xiao_driver::FrontendVmDriver::new().run(&xiao_driver::DriverRequest::new(
        FrontendRequest::from_text(source),
    ));
    assert!(outcome.is_success(), "{outcome:?}");
    let output: String = outcome
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| {
            if let xiao_vm::VmEvent::IntrinsicOutput { text } = event {
                Some(text.as_str())
            } else {
                None
            }
        })
        .collect();
    assert_eq!(output.replace("\r\n", "\n"), expected.replace("\r\n", "\n"));
}
