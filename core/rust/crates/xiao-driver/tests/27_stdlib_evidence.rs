//! Draft stdlib portable carriers, capability boundaries and workload measurements.

use std::{fs, time::Instant};

use xiao_artifacts::{ArtifactStore, Digest256, ObjectKind};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, DriverRequest, FrontendCompiler, FrontendRequest,
    FrontendVmDriver, build_archive,
};
use xiao_optimizer::OptimizationLevel;
use xiao_package::CacheLayout;

#[allow(dead_code)]
#[path = "support/value_slot_carrier.rs"]
mod carrier;
#[path = "../examples/perf/memory.rs"]
mod memory;
#[path = "support/stdlib_evidence_native.rs"]
mod native;

const BATCH: &str = "STDLIB27";
const PROGRAMS: [(&str, &str, &[&str]); 5] = [
    (
        "statistics",
        r#"values = [1e16, -1e16, 5e-324]
if m.sum_float(values) != 5e-324 or m.min_float(values) != -1e16 or m.max_float(values) != 1e16
    raise Error(code = "BAD_REDUCTION")
if str(m.sum_float([])) != "0" or str(m.max_float([-1.0, -0.0])) != "0"
    raise Error(code = "BAD_ZERO")
"#,
        &["stdlib.statistics"],
    ),
    (
        "complex",
        r#"point = m.div([1.0e308, 0.0], [1.0e100, 1.0e-240])
if m.imag(point) >= 0.0 or m.arg([1.0, 5e-324]) != 5e-324
    raise Error(code = "BAD_COMPLEX")
"#,
        &["stdlib.complex"],
    ),
    (
        "linalg",
        r#"matrix = m.make(2, 2, [1.0, 2.9999999999999996, 49.0, 147.0])
solution = m.solve(matrix, [matrix[3], 147.0])
if solution[0] != 0.0 or solution[1] != 1.0
    raise Error(code = "BAD_SOLUTION")
"#,
        &["stdlib.linalg"],
    ),
    (
        "unicode",
        r#"if m.category(chr(93856)) != "Lu" or m.lower("ΟΣ") != "οσ" or m.upper("ﬃß") != "FFISS"
    raise Error(code = "BAD_UNICODE")
"#,
        &["stdlib.unicode"],
    ),
    (
        "yaml",
        r#"m.parse("key: [雪, 1, true, null]")
rejected = false
try
    m.parse("{key: !custom 1}")
catch failure as TypeError
    rejected = error_code(failure) == "JSON_SYNTAX"
if not rejected
    raise Error(code = "BAD_YAML_REJECTION")
"#,
        &["stdlib.json", "stdlib.yaml"],
    ),
];

/// Verify cold write, warm hit, canonical dependencies and replay after deleting the app.
#[test]
fn draft_portable_carriers() {
    carrier::isolated(BATCH, "draft_portable_carriers", |root| {
        let layout = CacheLayout::from_environment().unwrap();
        let store = ArtifactStore::open(layout.cache_root()).unwrap();
        for (module, body, modules) in PROGRAMS {
            for prefix in ["std", "stdlib"] {
                let case = root.join(format!("{prefix}-{module}"));
                fs::create_dir(&case).unwrap();
                let source = format!("import {prefix}.{module} as m\n{body}");
                let input = case.join("main.xiao");
                fs::write(&input, &source).unwrap();
                let denied = carrier::run_source(&format!("{source}\nprint(0)\n"), None, 0);
                assert_eq!(denied["exit_code"], 3, "{denied}");
                assert_eq!(
                    denied["report"]["code"],
                    xiao_diagnostics::CAPABILITY_UNAVAILABLE_CODE,
                    "{denied}"
                );

                let cold = carrier::run_source(&source, Some(&input), 0);
                let warm = carrier::run_source(&source, Some(&input), 0);
                assert_eq!(cold["cache"]["status"], "written", "{cold}");
                assert_eq!(warm["cache"]["status"], "hit", "{warm}");
                assert_eq!(cold["cache"]["digest"], warm["cache"]["digest"]);
                let digest = Digest256::parse(warm["cache"]["digest"].as_str().unwrap()).unwrap();
                let bytes = store.read_checked(ObjectKind::Xiaoc, digest, None).unwrap();
                let xiaoc_path = input.with_extension("xiaoc");
                fs::write(&xiaoc_path, &bytes).unwrap();
                let file = xiao_bytecode::decode_xiaoc(&bytes).unwrap();

                let mut request = ArchiveBuildRequest::new(&input);
                request.cache_root = Some(case.join("archive-cache"));
                let first = build_archive(&request, &CancellationToken::new()).unwrap();
                let second = build_archive(&request, &CancellationToken::new()).unwrap();
                assert!(!first.modules.is_empty());
                assert!(first.modules.iter().all(|m| !m.hit));
                assert!(second.modules.iter().all(|m| m.hit));
                assert_eq!(first.digest, second.digest);
                assert_eq!(second.index.stdlib_modules, modules);
                assert_eq!(second.index.required_capabilities, 0);
                assert_eq!(second.index.generator_version, Some(35));
                assert_eq!(second.index.stdlib_interface_version, 1);
                assert_eq!(
                    second.index.runtime_abi_min,
                    xiao_runtime_abi::ABI_ENCODED_VERSION
                );
                assert_eq!(second.index.runtime_abi_min, second.index.runtime_abi_max);
                assert!(
                    second
                        .index
                        .entries
                        .iter()
                        .all(|item| !item.module.starts_with("stdlib."))
                );
                let archive = xiao_xar::decode_xar(&fs::read(&second.output).unwrap()).unwrap();
                let entry = xiao_bytecode::decode_xiaoc(&archive.read_entry().unwrap()).unwrap();
                for id in modules.iter().copied().chain(["intrinsics"]) {
                    let prefix = format!("{id}:sha256=");
                    for metadata in [&file.metadata, &entry.metadata] {
                        assert!(
                            metadata.dependencies.iter().any(|d| d.starts_with(&prefix)),
                            "{module}: {metadata:?}"
                        );
                    }
                }

                fs::remove_file(input).unwrap();
                for (name, result) in [
                    ("vm-cold", cold),
                    ("vm-warm", warm),
                    ("xiaoc", carrier::run_artifact(&xiaoc_path, "run_xiaoc")),
                    ("xar", carrier::run_artifact(&second.output, "run_archive")),
                ] {
                    assert_eq!(result["exit_code"], 0, "{module} {name}: {result}");
                    assert_eq!(result["metrics"]["dropped_events"], 0, "{result}");
                    let mut loaded = Vec::new();
                    for event in result["events"].as_array().unwrap() {
                        assert_ne!(event["kind"], "intrinsic_output", "{result}");
                        if event["kind"] == "module_loaded" {
                            let id = event["data"]["module"].as_str().unwrap();
                            if id.starts_with("stdlib.") {
                                loaded.push(id);
                            }
                        }
                    }
                    loaded.sort_unstable();
                    assert_eq!(loaded, modules, "{module} {name}: {result}");
                    carrier::write_json(&case.join(format!("{name}.json")), &result);
                }
                println!(
                    "{BATCH} {prefix}.{module} cold/hot and source-free .xiaoc/.xar: {digest} {}",
                    second.digest
                );
            }
        }
    });
}

/// The same zero-capability workload goes through VM and an executable at each opt level.
#[test]
#[ignore = "requires explicit LLVM tools and this worktree's release Runtime"]
fn draft_native_zero_capabilities() {
    let native = native::NativeEvidence::new();
    for (module, body, _) in PROGRAMS {
        for prefix in ["std", "stdlib"] {
            let source = format!("import {prefix}.{module} as m\n{body}");
            let frontend = FrontendRequest::from_text(&source);
            let artifact = FrontendCompiler::new().compile(&frontend).unwrap();
            for level in [OptimizationLevel::O0, OptimizationLevel::O3] {
                let request = DriverRequest::new(frontend.clone())
                    .with_optimization_level(level)
                    .with_capabilities(0)
                    .unwrap();
                let outcome = FrontendVmDriver::new().run_artifact(&artifact, &request);
                assert!(
                    outcome.is_success() && outcome.report().is_none(),
                    "{module} {level:?}: {outcome:?}"
                );
                let executable =
                    native.build(&format!("{prefix}-{module}"), &source, level.as_u8(), 0);
                native::NativeEvidence::check(&executable, b"");
            }
            println!("{BATCH} {prefix}.{module} VM and LLVM O0/O3, capabilities=0");
        }
    }
}

/// Low-cost workload samples. Build time is excluded; VM lowering and native launch are included.
#[test]
#[ignore = "workload measurements; use a release test profile and explicit LLVM tools"]
fn draft_workload_samples() {
    let native = native::NativeEvidence::new();
    for (module, sizes) in [
        ("statistics", [4095, 8191]),
        ("complex", [32, 64]),
        ("linalg", [16, 32]),
        ("unicode", [4096, 8192]),
        ("yaml", [2048, 4096]),
    ] {
        for size in sizes {
            let source = workload(module, size);
            let frontend = FrontendRequest::from_text(&source);
            let artifact = FrontendCompiler::new().compile(&frontend).unwrap();
            for level in [OptimizationLevel::O0, OptimizationLevel::O3] {
                let request = DriverRequest::new(frontend.clone())
                    .with_optimization_level(level)
                    .with_capabilities(0)
                    .unwrap();
                let run_vm = || {
                    let outcome = FrontendVmDriver::new().run_artifact(&artifact, &request);
                    assert!(
                        outcome.is_success() && outcome.report().is_none(),
                        "{module} {size} {level:?}: {outcome:?}"
                    );
                };
                let (vm_ms, peak) = (sample(run_vm), memory::resident().1);
                let executable =
                    native.build(&format!("{module}-{size}"), &source, level.as_u8(), 0);
                let native_ms = sample(|| native::NativeEvidence::check(&executable, b""));
                println!(
                    "{BATCH} workload {module} {size} {level:?} VM_ms={vm_ms:.3} native_ms={native_ms:.3} test_process_peak_bytes={peak}"
                );
            }
        }
    }
}

fn sample(run: impl Fn()) -> f64 {
    run();
    let mut samples = std::array::from_fn::<_, 3, _>(|_| {
        let start = Instant::now();
        run();
        start.elapsed().as_secs_f64() * 1000.0
    });
    samples.sort_by(f64::total_cmp);
    samples[1]
}

/// Compare a normal factor with a subnormal one and exercise the existing lfloat budget.
#[test]
#[ignore = "release exact-elimination measurements; requires explicit LLVM tools"]
fn linalg_exact_path_samples() {
    let native = native::NativeEvidence::new();
    for (case, source) in [
        ("normal-32", inverse_sample("2.2250738585072014e-308")),
        ("subnormal-32", inverse_sample("5e-324")),
        ("exact-budget", LINALG_BUDGET_PROGRAM.to_owned()),
    ] {
        let frontend = FrontendRequest::from_text(&source);
        let artifact = FrontendCompiler::new().compile(&frontend).unwrap();
        for level in [OptimizationLevel::O0, OptimizationLevel::O3] {
            let request = DriverRequest::new(frontend.clone())
                .with_optimization_level(level)
                .with_capabilities(0)
                .unwrap();
            let start = Instant::now();
            let outcome = FrontendVmDriver::new().run_artifact(&artifact, &request);
            let vm_ms = start.elapsed().as_secs_f64() * 1000.0;
            assert!(
                outcome.is_success() && outcome.report().is_none(),
                "{case} {level:?}: {outcome:?}"
            );
            let executable = native.build(case, &source, level.as_u8(), 0);
            let start = Instant::now();
            native::NativeEvidence::check(&executable, b"");
            let native_ms = start.elapsed().as_secs_f64() * 1000.0;
            println!("{BATCH} linalg {case} {level:?} VM_ms={vm_ms:.3} native_ms={native_ms:.3}");
        }
    }
}

fn inverse_sample(entry: &str) -> String {
    format!(
        r#"import std.linalg as m
a = m.identity(32)
a[34] = {entry}
inv = m.inverse(a)
expected = m.identity(32)
expected[34] = -{entry}
i = 0
while i < len(expected)
    if inv[i] != expected[i]
        raise Error(code = "BAD_INVERSE")
    i = i + 1
if a[34] != {entry}
    raise Error(code = "INPUT_CHANGED")
"#
    )
}

// With d=2^-1022, the largest diagonal update multiplies d^(n-2) by itself.
// n=24 fits the 32,768-digit lfloat coefficient limit. n=25 crosses it.
const LINALG_BUDGET_PROGRAM: &str = r#"import std.linalg as m
def matrix(int size) -> [float]
    a = m.identity(size)
    a[2 + size] = 5e-324
    i = 1
    while i < size
        a[2 + i * (size + 1)] = 2.2250738585072014e-308
        i = i + 1
    return a

if m.det(matrix(24)) != 0.0
    raise Error(code = "EXPECTED_DETERMINANT_UNDERFLOW")
large = matrix(25)
try
    m.det(large)
    raise Error(code = "EXPECTED_NUMERIC_BUDGET")
catch failure as ResourceError
    if error_code(failure) != "X06-RUNTIME-033"
        raise Error(code = "WRONG_NUMERIC_BUDGET")
if large[27] != 5e-324 or large[28] != 2.2250738585072014e-308
    raise Error(code = "INPUT_CHANGED")
"#;

fn workload(module: &str, size: usize) -> String {
    let body = match module {
        "statistics" => format!(
            "values = [1.0]\nwhile len(values) < {size}\n    array_push(values, 1.0)\nif m.sum_float(values) != {size}.0 or m.min_float(values) != 1.0 or m.max_float(values) != 1.0\n    raise Error()\n"
        ),
        "complex" => format!(
            "i = 0\nwhile i < {size}\n    if m.real(m.div([1.0e308, 0.0], [1.0e100, 1.0e-240])) <= 0.0\n        raise Error()\n    i = i + 1\n"
        ),
        "linalg" => format!(
            "matrix = m.scale(m.identity({size}), {size}.0)\ni = 0\nwhile i < {size} * {size}\n    if i % ({size} + 1) != 0\n        matrix[2 + i] = 1.0\n    i = i + 1\ninv = m.inverse(matrix)\nif m.norm(m.sub(m.mul(matrix, inv), m.identity({size}))) > 1e-12\n    raise Error()\n"
        ),
        "unicode" => format!(
            "if m.upper(\"{}\") != \"{}\"\n    raise Error()\n",
            "ß".repeat(size),
            "SS".repeat(size)
        ),
        "yaml" => format!(
            "import std.json as j\nvalue = m.parse(\"[{}0]\")\nif j.array_len(value) != {size}\n    raise Error()\n",
            "0,".repeat(size - 1)
        ),
        _ => unreachable!("unknown workload {module}"),
    };
    format!("import std.{module} as m\n{body}")
}
