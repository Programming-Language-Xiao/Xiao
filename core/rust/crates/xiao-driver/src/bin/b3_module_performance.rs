//! B3～B6 普通发布采样的构建入口与生产 VM 子进程。

#[path = "../../examples/numeric_perf/memory.rs"]
mod memory;
#[path = "env_perf/modules.rs"]
mod modules;

use std::fs;
use std::io::{self, BufRead, Write};
use std::path::{Path, PathBuf};
use std::time::Instant;

use serde_json::{Value, json};
use xiao_artifacts::Digest256;
use xiao_codegen_llvm::{
    ArtifactVerification, BuildRequest, CodegenOptions, NativeBuild, ObjectFormat,
    TargetDescription, Toolchain,
};
use xiao_driver::{FrontendCompiler, FrontendRequest};
use xiao_vm::{ArgumentsSnapshot, RunResult, VmEvent, VmOptions};

const HELP: &str = "b3_module_performance build DIR MASK WORKER [PROJECT] | vm BYTECODE MASK MODULES [PROGRAM ARG ...]\n\
    由 tools/gates/b3-module-performance.py 构建并采样普通 release。";

fn required(name: &str) -> PathBuf {
    std::env::var_os(name)
        .unwrap_or_else(|| panic!("缺少 {name}"))
        .into()
}

fn file_info(path: &Path) -> Value {
    let bytes = fs::read(path).unwrap_or_else(|error| panic!("{} {error}", path.display()));
    json!({"path": path.file_name().unwrap().to_str().unwrap(), "bytes": bytes.len(),
           "sha256": Digest256::of_bytes(&bytes).as_hex()})
}

fn build(root: &Path, mask: u64, worker: &Path, project: &str) {
    let source = root.join("workload.xiao");
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text_at(
            fs::read_to_string(&source).unwrap(),
            &source,
        ))
        .unwrap();
    let bytecode = xiao_bytecode::encode_xiaoc(
        &xiao_bytecode::lower_program(&artifact.ir),
        xiao_bytecode::XiaocMetadata::new(project),
    )
    .unwrap();
    fs::write(root.join("workload.xiaoc"), bytecode).unwrap();
    let target = TargetDescription::host();
    assert_eq!(target.triple, std::env::var("XIAO_TARGET_TRIPLE").unwrap());
    let runtime = required("XIAO_RUNTIME_LIBRARY");
    let mut tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(&runtime)
        .probe_native_static_libraries(required("RUSTC"), &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    if let Some(http) = std::env::var_os("XIAO_B8_PERF_HTTP_ARCHIVE") {
        tools = tools.with_runtime_http_library(PathBuf::from(http));
    }
    tools
        .native_static_libraries
        .push(worker.to_str().unwrap().to_owned());
    if cfg!(windows) {
        tools.native_static_libraries.push("-lpsapi".into());
    }
    let mut success = true;
    for level in [0, 3] {
        let mut tools = tools.clone();
        let name = format!("o{level}{}", std::env::consts::EXE_SUFFIX);
        let exe = root.join(&name);
        let map = root.join(format!("{name}.map"));
        if target.object_format != ObjectFormat::Coff {
            let flag = if target.object_format == ObjectFormat::Elf {
                "-Map"
            } else {
                "-map"
            };
            tools.native_static_libraries.extend([
                "-Xlinker".into(),
                flag.into(),
                "-Xlinker".into(),
                map.to_str().unwrap().into(),
            ]);
        }
        let options = CodegenOptions::for_target(target.clone())
            .with_optimization_level(level)
            .unwrap()
            .with_capabilities(mask)
            .unwrap();
        let ir = root.join(format!("o{level}.ll"));
        let request = BuildRequest::new(artifact.ir.clone(), target.clone(), tools, &exe)
            .with_options(options)
            .with_llvm_ir_output(&ir);
        let built = match NativeBuild::new().build(&request) {
            Ok(built) => built,
            Err(error) => {
                eprintln!("{name}: {error:?}");
                success = false;
                continue;
            }
        };
        let evidence = &built.artifact_runtime;
        assert_eq!(evidence.verification, ArtifactVerification::Complete);
        assert_eq!(evidence.declared_components, evidence.observed_components);
        assert!(evidence.unclassified_runtime_symbols.is_empty());
        let binary = file_info(&exe);
        let map_info = file_info(&map);
        if target.object_format == ObjectFormat::Coff {
            let coff = evidence.coff_link_identity.as_ref().unwrap();
            assert_eq!(coff.map_path, map);
            assert_eq!(coff.map_sha256, map_info["sha256"]);
            assert_eq!(coff.artifact_sha256, binary["sha256"]);
        }
        let receipt = json!({
            "target": target.triple, "optimization": built.optimization_level, "capabilities": mask,
            "verification": evidence.verification.as_str(), "format": evidence.object_format.as_str(),
            "declared": evidence.declared_components, "observed": evidence.observed_components,
            "unclassified": evidence.unclassified_runtime_symbols, "symbols": evidence.runtime_symbols,
            "metadata": built.native_metadata, "toolchain_fingerprint": built.toolchain_fingerprint.to_string(),
            "binary": binary, "map": map_info, "ir": file_info(&ir),
        });
        fs::write(
            root.join(format!("o{level}.json")),
            serde_json::to_vec_pretty(&receipt).unwrap(),
        )
        .unwrap();
    }
    if !success {
        std::process::exit(1);
    }
}

fn emit(stream: &mut impl Write, value: Value) {
    writeln!(stream, "{value}").unwrap();
    stream.flush().unwrap();
}

fn vm_worker(args: &[String]) {
    let bytecode = fs::read(&args[0]).unwrap();
    let mask = args[1].parse().unwrap();
    let modules = args[2].split(',').map(|name| match name {
        "time" => "stdlib.time",
        "args" => "stdlib.args",
        "cli" => "stdlib.cli",
        "fs" => "stdlib.fs",
        "os" => "stdlib.os",
        "json" => "stdlib.json",
        "toml" => "stdlib.toml",
        "decimal" => "stdlib.decimal",
        "fractions" => "stdlib.fractions",
        "statistics" => "stdlib.statistics",
        "random" => "stdlib.random",
        "regex" => "stdlib.regex",
        "compression" => "stdlib.compression",
        "fmt" => "stdlib.fmt",
        "hash" => "stdlib.hash",
        "hmac" => "stdlib.hmac",
        "csprng" => "stdlib.csprng",
        "aead" => "stdlib.aead",
        "tls" => "stdlib.tls",
        "http" => "stdlib.http",
        _ => panic!("未知模块 {name}"),
    });
    let loader = modules::VmModules::prepare(modules);
    let snapshot = args
        .get(3)
        .map(|name| ArgumentsSnapshot::new(name.clone(), args[4..].to_vec()).unwrap());
    let mut output = io::stdout().lock();
    let mut protocol = io::stderr().lock();
    emit(
        &mut protocol,
        json!({"event": "baseline", "pid": std::process::id(), "memory": memory::resident().unwrap()}),
    );
    for line in io::stdin().lock().lines() {
        let repeats: usize = line.unwrap().parse().unwrap();
        if repeats == 0 {
            break;
        }
        let start = Instant::now();
        for _ in 0..repeats {
            let run = || {
                xiao_vm::run_xiaoc_production_with_arguments(
                    &bytecode,
                    VmOptions::default(),
                    256,
                    None,
                    mask,
                    Some(&loader),
                    xiao_bytecode::SUPPORTED_REQUIRED_FEATURES,
                    snapshot.clone(),
                )
            };
            #[cfg(feature = "b8-evidence")]
            let outcome = if std::env::var_os("XIAO_B8_TEST_LOOPBACK_TLS").is_some() {
                xiao_runtime_http::b8_evidence::with_loopback(true, |_| {}, run)
            } else {
                run()
            };
            #[cfg(not(feature = "b8-evidence"))]
            let outcome = run();
            let outcome = outcome.unwrap();
            assert!(
                matches!(outcome.result, RunResult::Success),
                "{:?}",
                outcome.result
            );
            for event in outcome.events {
                if let VmEvent::IntrinsicOutput { text } = event {
                    output.write_all(text.as_bytes()).unwrap();
                    if !text.ends_with('\n') {
                        output.write_all(b"\n").unwrap();
                    }
                }
            }
            output.flush().unwrap();
        }
        let elapsed = start.elapsed();
        emit(
            &mut protocol,
            json!({"event": "sample", "repeats": repeats,
             "seconds": elapsed.as_secs_f64(), "memory": memory::resident().unwrap()}),
        );
    }
}

#[cfg(feature = "b8-evidence")]
/// 运行一个进程外的冻结 TLS 对端，避免将对端内存计入采样进程。
fn tls_peer(size: usize) {
    use std::net::{Ipv4Addr, TcpListener};
    use std::time::Duration;

    assert!(matches!(size, 4096 | 8192 | 16384));
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0)).unwrap();
    println!("{}", listener.local_addr().unwrap().port());
    io::stdout().flush().unwrap();
    let (socket, _) = listener.accept().unwrap();
    socket
        .set_read_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    socket
        .set_write_timeout(Some(Duration::from_secs(8)))
        .unwrap();
    let mut response =
        format!("HTTP/1.1 200 OK\r\nContent-Length: {size}\r\nConnection: close\r\n\r\n")
            .into_bytes();
    response.resize(response.len() + size, 73);
    let request = xiao_runtime_http::b8_evidence::serve_tls(socket, &response).unwrap();
    assert!(request.starts_with(b"GET /sample HTTP/1.1\r\n"));
}

fn main() {
    assert!(
        !xiao_runtime::test_failpoints_enabled(),
        "普通发布采样须关闭 test-failpoints"
    );
    if cfg!(debug_assertions) {
        panic!("采样需要 release 构建");
    }
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [flag] if flag == "--help" => println!("{HELP}"),
        [flag, root, mask, worker, rest @ ..] if flag == "build" && rest.len() <= 1 => {
            let project = rest.first().map_or("b3-7c", String::as_str);
            build(
                Path::new(root),
                mask.parse().unwrap(),
                Path::new(worker),
                project,
            );
        }
        [flag, rest @ ..] if flag == "vm" && rest.len() >= 3 => vm_worker(rest),
        #[cfg(feature = "b8-evidence")]
        [flag, size] if flag == "b8-tls-peer" => tls_peer(size.parse().unwrap()),
        _ => panic!("{HELP}"),
    }
}
