//! B4C 的静态类型、借读、字节码回放与运行控制。

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

use serde_json::{Value, json};
use xiao_artifacts::{ArtifactStore, Digest256, ObjectKind};
use xiao_bytecode::{
    OperandWidth, decode_xiaoc, encode_with_width, lower_program, verify_production,
};
use xiao_driver::{
    ArchiveBuildRequest, CORE_VERSION, CancellationToken, DriverRequest, FrontendCompiler,
    FrontendContext, FrontendRequest, FrontendVmDriver, PROTOCOL_VERSION, ProtocolRequest,
    ProtocolTarget, RunControl, RunOptions, SourceIdentity, build_archive, dispatch,
};
use xiao_intrinsics::{DeclarationStatus, IntrinsicId, VmBinding, by_id};
use xiao_ir::{IrExpressionKind, IrStatementKind, IrType};
use xiao_package::CacheLayout;
use xiao_runtime_abi::ABI_ENCODED_VERSION;

#[path = "20o_b4_carrier/isolation.rs"]
mod isolation;
#[path = "20o_b4_carrier/native.rs"]
mod native;

const TASK: &str = "XIAO_B4C_TASK";
const SOURCE: &str = include_str!("20o_b4_carrier/data.xiao");
const FREEZE: &str =
    include_str!("../../../../../docs/DevDocs/assets/20o-b4/entry-20261201-b4-0/freeze.json");

/// 对账冻结导出、静态 IR、两种 TAC 编码及源级隔离。
#[test]
fn carrier_types_ir_tac() {
    isolated("carrier_types_ir_tac", |root| {
        let frontend = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(SOURCE))
            .unwrap();
        let freeze: Value = serde_json::from_str(FREEZE).unwrap();
        let mut expected_names = [Vec::new(), Vec::new()];
        for (offset, entry) in freeze["signatures"].as_array().unwrap().iter().enumerate() {
            let identity = entry["module"].as_str().unwrap();
            let name = entry["name"].as_str().unwrap();
            expected_names[usize::from(identity == "stdlib.toml")].push(name);
            let id = 64 + offset as u32;
            let decl = by_id(IntrinsicId::new(id).unwrap()).unwrap();
            let VmBinding::Data(operation) = decl.vm_binding else {
                panic!("{decl:?}")
            };
            assert_eq!(operation.module(), identity);
            assert_eq!(decl.capability.bit(), None);
            assert_eq!(
                operation.symbol(),
                format!(
                    "xiao_runtime_{}_{name}",
                    identity.strip_prefix("stdlib.").unwrap()
                )
            );
            let module = frontend
                .ir
                .modules
                .iter()
                .find(|m| m.name == identity)
                .unwrap();
            let wrapper = module.body.iter().find(|stmt| matches!(&stmt.kind, IrStatementKind::Function { name: function, .. } if function.text == name)).unwrap();
            let IrStatementKind::Function {
                parameters,
                return_type,
                body,
                ..
            } = &wrapper.kind
            else {
                unreachable!()
            };
            let signature = format!(
                "{name}({}) -> {}",
                parameters
                    .iter()
                    .map(|p| format!("{} {}", spelling(&p.ty), p.name.text))
                    .collect::<Vec<_>>()
                    .join(", "),
                spelling(return_type)
            );
            assert_eq!(entry["signature"], signature);
            let [statement] = body.as_slice() else {
                panic!("{body:?}")
            };
            let IrStatementKind::Return { value: Some(value) } = &statement.kind else {
                panic!("{body:?}")
            };
            let IrExpressionKind::IntrinsicCall {
                id: actual,
                arguments,
            } = &value.kind
            else {
                panic!("{value:?}")
            };
            assert_eq!(*actual, id);
            assert_eq!(&value.ty, return_type);
            assert_eq!(arguments.len(), parameters.len());
            for (argument, parameter) in arguments.iter().zip(parameters) {
                assert_eq!(argument.kind, "positional");
                assert_eq!(argument.value.ty, parameter.ty);
                assert!(
                    matches!(&argument.value.kind, IrExpressionKind::Name { name } if name.text == parameter.name.text)
                );
            }
            let mut wrapper_ir = frontend.ir.clone();
            wrapper_ir.body = module.body.clone();
            wrapper_ir.ownership = Default::default();
            let program = lower_program(&wrapper_ir);
            assert!(
                program
                    .signatures
                    .iter()
                    .any(|sig| sig.intrinsic_id() == Some(id))
            );
        }
        for (identity, expected) in ["stdlib.json", "stdlib.toml"]
            .into_iter()
            .zip(&mut expected_names)
        {
            expected.sort_unstable();
            let module = frontend
                .ir
                .modules
                .iter()
                .find(|m| m.name == identity)
                .unwrap();
            assert_eq!(
                module
                    .symbols
                    .iter()
                    .map(|s| s.name.as_str())
                    .collect::<Vec<_>>(),
                *expected
            );
        }
        assert_eq!(
            by_id(IntrinsicId::new(100).unwrap()).unwrap().status,
            DeclarationStatus::Tombstone
        );
        let program = lower_program(&frontend.ir);
        verify_production(&frontend.ir, &program).unwrap();
        for width in [OperandWidth::Leb128, OperandWidth::FixedU16] {
            assert_eq!(
                encode_with_width(&program, width)
                    .unwrap()
                    .decode()
                    .unwrap(),
                program
            );
        }
        let typed = program
            .signatures
            .iter()
            .find(|sig| sig.return_type == IrType::JsonValue)
            .unwrap();
        assert_eq!(typed.parameter_types, [IrType::JsonValue]);
        for tail in [
            "stringify(1)\n",
            "stringify()\n",
            "stringify(other = new_null())\n",
            "print(new_null())\n",
            "x = new_null()\nprint(x == x)\n",
            "x = [new_null()]\n",
            "x = (new_null(), 1)\n",
            "x = {a = new_null()}\n",
            "array_push([], new_null())\n",
            "def f(*args) -> int\n    return 1\nx = f(new_null())\n",
            "def f(**kwargs) -> int\n    return 1\nx = f(value = new_null())\n",
            "def f<T>(T value) -> T\n    return value\nx = f(new_null())\n",
            "def f<T>(T value) -> T\n    return value\nalias = f\nx = alias(new_null())\n",
            "def f(value) -> none\n    x = [value]\n    stringify(value)\nf(new_null())\n",
            "def f(value) -> none\n    print(value)\n    stringify(value)\nf(new_null())\n",
            "[[Holder]]\n    def init(self, *args) -> none\n        return\nx = new Holder(new_null())\n",
            "def f([json_value] values) -> none\n    return\n",
            "const json_value x = new_null()\n",
            "json_parse(\"null\")\n",
        ] {
            let result = run_source(
                &format!("from std.json import new_null, stringify\n{tail}"),
                None,
                options(0),
            );
            assert_eq!(result["exit_code"], 1, "{tail}: {result}");
            assert_eq!(result["events"].as_array().map_or(0, Vec::len), 0);
            if tail.starts_with("stringify") {
                assert!(
                    result["diagnostics"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .any(|d| d["code"] == "X04-TYPE-002"),
                    "{result}"
                );
            }
        }
        let inferred = run_source(
            "from std.json import new_null, stringify\ndef same(value)\n    return value\nstr answer = stringify(same(new_null()))\n",
            None,
            options(0),
        );
        assert_execution(&inferred, &["stdlib.json"], "");
        isolation::check(root);
        println!("B4C 26 项导出、编号 64～89、墓碑 100、静态签名、双宽度 TAC 与隔离通过");
    });
}

/// 验证源重建、缓存命中、删除应用源码后的归档及字节码回放。
#[test]
fn carrier_replays_xiaoc_and_xar() {
    isolated("carrier_replays_xiaoc_and_xar", |root| {
        for (label, text) in sources() {
            let directory = root.join(label);
            fs::create_dir(&directory).unwrap();
            let path = directory.join("main.xiao");
            fs::write(&path, &text).unwrap();
            let frontend = FrontendCompiler::new().compile(&request(&path)).unwrap();
            let mut program = lower_program(&frontend.ir);
            verify_production(&frontend.ir, &program).unwrap();
            fs::write(
                directory.join("frontend.json"),
                frontend.ir.to_json().unwrap(),
            )
            .unwrap();
            let xiaoc = path.with_extension("xiaoc");
            let cold = run_source(&text, Some(&path), options(0));
            let warm = run_source(&text, Some(&path), options(0));
            assert_eq!(cold["cache"]["status"], "written", "{cold}");
            assert_eq!(warm["cache"]["status"], "hit", "{warm}");
            assert_eq!(cold["cache"]["digest"], warm["cache"]["digest"]);
            let digest = Digest256::parse(warm["cache"]["digest"].as_str().unwrap()).unwrap();
            let store =
                ArtifactStore::open(CacheLayout::from_environment().unwrap().cache_root()).unwrap();
            let bytes = store.read_checked(ObjectKind::Xiaoc, digest, None).unwrap();
            fs::write(&xiaoc, &bytes).unwrap();
            let decoded = decode_xiaoc(&bytes).unwrap();
            let target = ProtocolTarget::host().triple;
            assert_eq!(decoded.program.abi.target, target);
            program.abi.target = target;
            assert_eq!(decoded.program, program);
            assert_eq!(decoded.header.runtime_abi_min as u64, ABI_ENCODED_VERSION);
            assert_eq!(decoded.header.runtime_abi_max as u64, ABI_ENCODED_VERSION);
            let deps = &decoded.metadata.dependencies;
            assert_eq!(deps.len(), 5, "{deps:?}");
            assert!(deps.contains(&format!("generator:{}", xiao_codegen_llvm::CODEGEN_VERSION)));
            for prefix in [
                "intrinsics:sha256=",
                "stdlib.json:sha256=",
                "stdlib.toml:sha256=",
            ] {
                assert!(
                    deps.iter().any(|identity| identity.starts_with(prefix)),
                    "{deps:?}"
                );
            }
            let mut archive = ArchiveBuildRequest::new(&path);
            archive.cache_root = Some(directory.join("cache"));
            let first = build_archive(&archive, &CancellationToken::new()).unwrap();
            let second = build_archive(&archive, &CancellationToken::new()).unwrap();
            assert!(first.modules.iter().all(|module| !module.hit));
            assert!(second.modules.iter().all(|module| module.hit));
            assert_eq!(first.digest, second.digest);
            let index = &second.index;
            assert_eq!(
                (
                    index.schema_major,
                    index.schema_minor,
                    index.generator_version
                ),
                (1, 1, Some(xiao_codegen_llvm::CODEGEN_VERSION))
            );
            assert_eq!(
                (index.runtime_abi_min, index.runtime_abi_max),
                (ABI_ENCODED_VERSION, ABI_ENCODED_VERSION)
            );
            assert_eq!(index.stdlib_modules, ["stdlib.json", "stdlib.toml"]);
            assert_eq!(index.stdlib_interface_version, 1);
            assert_eq!(index.required_capabilities, 0);
            let archive_bytes = fs::read(&second.output).unwrap();
            let archived = xiao_xar::decode_xar(&archive_bytes).unwrap();
            let entry = decode_xiaoc(&archived.read_entry().unwrap()).unwrap();
            assert_eq!(&entry.metadata.dependencies, deps);
            let old = xiao_xar::XarRunOptions {
                runtime_abi: xiao_runtime_abi::encoded_abi_version(1, 21),
                capabilities: 0,
                ..Default::default()
            };
            let error = xiao_xar::run_archive_with_event_observer(&archive_bytes, old, |_| {
                panic!("ABI 预检失败时产生了运行事件")
            })
            .unwrap_err();
            assert_eq!(error.code(), "X17-XAR-007");
            write_json(&directory.join("xiaoc-dependencies.json"), &json!(deps));
            write_json(
                &directory.join("archive-index.json"),
                &json!({
                    "schema": [index.schema_major, index.schema_minor],
                    "generator": index.generator_version,
                    "runtime_abi": [index.runtime_abi_min, index.runtime_abi_max],
                    "stdlib_interface": index.stdlib_interface_version,
                    "stdlib_modules": index.stdlib_modules,
                    "required_capabilities": index.required_capabilities,
                    "entries": index.entries.iter().map(|entry| json!({
                        "module": entry.module, "path": entry.logical_path,
                        "length": entry.length, "sha256": entry.digest.as_hex()
                    })).collect::<Vec<_>>()
                }),
            );
            fs::rename(&path, directory.join("source.txt")).unwrap();
            for (name, result) in [
                ("vm-cold", cold),
                ("vm-warm", warm),
                ("xiaoc", replay(&xiaoc)),
                ("xar", replay(&second.output)),
            ] {
                assert_execution(&result, &["stdlib.json", "stdlib.toml"], "");
                write_json(&directory.join(format!("{name}.json")), &result);
            }
            println!(
                "B4C {label} 索引 1.1 能力 0 删源回放 xiaoc={} xar={}",
                Digest256::of_bytes(&bytes),
                second.digest
            );
        }
    });
}

/// 检查诊断位置、能力零、根运行中断及恢复。
#[test]
fn carrier_capabilities_and_run_control() {
    isolated("carrier_capabilities_and_run_control", |root| {
        for (name, text, code, offset) in [
            (
                "json-syntax",
                "from std.json import parse\nparse(\"[1,?]\")\n",
                "JSON_SYNTAX",
                3,
            ),
            (
                "toml-datetime",
                "from stdlib.toml import parse\nparse(\"x = 2026-12-01\")\n",
                "TOML_UNSUPPORTED_DATETIME",
                4,
            ),
        ] {
            let result = run_source(text, None, options(0));
            assert_eq!(result["exit_code"], 3, "{result}");
            assert_eq!(result["report"]["code"], code, "{result}");
            for (key, expected) in [("byte_offset", offset), ("line", 1), ("column", offset + 1)] {
                assert_eq!(
                    result["report"]["params"][key]["value"], expected,
                    "{result}"
                );
            }
            write_json(&root.join(format!("{name}.json")), &result);
        }
        let path = root.join("main.xiao");
        fs::write(&path, SOURCE).unwrap();
        let run = |control| {
            let request = DriverRequest::new(request(&path))
                .with_capabilities(0)
                .unwrap()
                .with_control(control);
            FrontendVmDriver::new().run(&request)
        };
        let token = CancellationToken::new();
        token.cancel();
        let expired = RunControl::new().with_timeout(Duration::ZERO);
        for (result, code) in [
            (
                run(expired.clone().with_cancellation(token)),
                "X09-DRIVER-001",
            ),
            (run(expired), "X09-DRIVER-002"),
        ] {
            assert_eq!(result.exit_code().as_process_code(), 2);
            assert_eq!(result.code(), Some(code));
            assert!(result.as_executed().is_none());
        }
        assert!(run(RunControl::new()).is_success());
        println!("B4C 授权 0、字节位置、取消优先及重试通过");
    });
}

/// 构建两个真实优化档并验证映像、链接映射和进程结果。
#[test]
#[ignore = "需要显式 LLVM 工具链与本批发布 Runtime"]
fn carrier_native_matches_vm() {
    isolated("carrier_native_matches_vm", native::check);
}

/// 以独立子进程隔离官方源码、包缓存和产物目录。
fn isolated(name: &str, check: impl FnOnce(&Path)) {
    if let Some(task) = std::env::var_os(TASK) {
        check(Path::new(&task));
        return;
    }
    let keep = std::env::var_os("XIAO_B4C_EVIDENCE");
    let base = keep.as_ref().map_or_else(std::env::temp_dir, PathBuf::from);
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let root = std::path::absolute(base)
        .unwrap()
        .join(format!("b4c-{name}-{}-{stamp}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let stdlib = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
        .join("stdlib");
    let output = Command::new(std::env::current_exe().unwrap())
        .args([name, "--exact", "--include-ignored", "--nocapture"])
        .env(TASK, &root)
        .env("XIAO_HOME", root.join("home"))
        .env("XIAO_STDLIB_ROOT", stdlib)
        .env_remove("XIAO_ACTIVE_ENV")
        .current_dir(&root)
        .output()
        .unwrap();
    println!("B4C {}", root.display());
    for line in String::from_utf8_lossy(&output.stdout)
        .lines()
        .filter(|line| line.starts_with("B4C"))
    {
        println!("{line}");
    }
    assert!(
        output.status.success() && output.stderr.is_empty(),
        "{:?} {}",
        output.status,
        String::from_utf8_lossy(&output.stderr)
    );
    if keep.is_none() {
        fs::remove_dir_all(root).unwrap();
    }
}

/// 交换两种导入拼写，保留同一语义向量。
fn sources() -> [(&'static str, String); 2] {
    [
        ("short-json", SOURCE.to_owned()),
        (
            "short-toml",
            SOURCE
                .replace("stdlib.", "%full%.")
                .replace("std.", "stdlib.")
                .replace("%full%.", "std."),
        ),
    ]
}

/// 返回类型签名的稳定源码拼写。
fn spelling(ty: &IrType) -> &str {
    match ty {
        IrType::JsonValue => "json_value",
        IrType::Scalar { name } => name,
        _ => panic!("{ty:?}"),
    }
}

/// 初始化文件项目上下文。
fn request(path: &Path) -> FrontendRequest {
    let mut context = FrontendContext::host();
    context.project_root = Some(path.parent().unwrap().to_path_buf());
    FrontendRequest::from_file(path)
        .unwrap()
        .with_context(context)
}

/// 保留本组所有模块、释放及错误事件。
fn options(capabilities: u64) -> RunOptions {
    RunOptions {
        capabilities,
        event_capacity: 4096,
        ..Default::default()
    }
}

/// 通过生产协议执行源码。
fn run_source(source: &str, path: Option<&Path>, options: RunOptions) -> Value {
    serde_json::to_value(dispatch(ProtocolRequest::Run {
        request_id: "b4c-source".into(),
        protocol_version: PROTOCOL_VERSION,
        core_version: CORE_VERSION,
        language_version: "0.1.0".into(),
        runtime_version: "0.1.0".into(),
        locale: None,
        target: ProtocolTarget::host(),
        optimization: Default::default(),
        source: SourceIdentity {
            module: "main".into(),
            path: path.map(|path| path.display().to_string()),
            text: source.into(),
        },
        options,
    }))
    .unwrap()
}

/// 通过生产协议回放便携对象或归档。
fn replay(path: &Path) -> Value {
    let request = json!({
        "type": if path.extension().unwrap() == "xar" { "run_archive" } else { "run_xiaoc" },
        "request_id": "b4c-replay", "protocol_version": PROTOCOL_VERSION, "core_version": CORE_VERSION,
        "path": path, "options": options(0),
    });
    serde_json::to_value(dispatch(serde_json::from_value(request).unwrap())).unwrap()
}

/// 核对用户输出及入口之外的规范加载序列。
fn assert_execution(result: &Value, modules: &[&str], stdout: &str) {
    assert_eq!(result["exit_code"], 0, "{result}");
    assert_eq!(result["metrics"]["dropped_events"], 0);
    let events = result["events"].as_array().unwrap();
    let output: String = events
        .iter()
        .filter(|e| e["kind"] == "intrinsic_output")
        .map(|e| e["data"]["text"].as_str().unwrap())
        .collect();
    assert_eq!(output, stdout);
    let loaded: Vec<_> = events
        .iter()
        .filter(|e| e["kind"] == "module_loaded")
        .map(|e| e["data"]["module"].as_str().unwrap())
        .skip(1)
        .collect();
    assert_eq!(loaded, modules);
}

/// 保存原始运行回执。
fn write_json(path: &Path, value: &Value) {
    fs::write(path, serde_json::to_vec_pretty(value).unwrap()).unwrap();
}
