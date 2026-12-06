//! B7-6A 冻结教程和语言承载的产品 VM 入口。

use std::{
    fs,
    path::Path,
    process::{Command, Stdio},
    sync::atomic::{AtomicUsize, Ordering},
};

use serde_json::Value;
use xiao_artifacts::Digest256;
use xiao_bytecode::{OperandWidth, encode_with_width, lower_program, verify_production};
use xiao_driver::{
    CORE_VERSION, DriverRequest, FrontendCompiler, FrontendRequest, FrontendVmDriver,
    PROTOCOL_VERSION, ProtocolRequest, ProtocolTarget, RunOptions, SourceIdentity, read_frame,
    write_frame,
};
use xiao_intrinsics::{AbiBinding, DeclarationStatus, IntrinsicId, VmBinding, by_id};
use xiao_ir::{IrArrayShape, IrExpressionKind, IrStatementKind, IrType};
use xiao_package::{CacheLayout, ENVIRONMENT_METADATA_FILE, source_directory_digest};

/// 冻结原件相对于仓库根的路径。
const FREEZE: &str = "docs/DevDocs/assets/20o-b7/entry-20261204-b7-0";

/// 测试从工作区根读取冻结件。
fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(4)
        .unwrap()
}

/// 解码权威 JSON。
fn frozen(name: &str) -> Value {
    serde_json::from_slice(&fs::read(root().join(FREEZE).join(name)).unwrap()).unwrap()
}

/// 保留最后一个换行的围栏正文。
fn block<'a>(page: &'a str, kind: &str) -> &'a str {
    let opening = format!("\x60\x60\x60{kind}\n");
    let (_, body) = page.split_once(&opening).unwrap();
    let (text, _) = body.split_once("\n\x60\x60\x60").unwrap();
    &body[..text.len() + 1]
}

/// 核对按 UTF-8 与 LF 冻结的摘要。
fn assert_bytes(bytes: &[u8], hash: &Value) {
    assert_eq!(Digest256::of_bytes(bytes).as_hex(), hash.as_str().unwrap());
}

/// 执行生产协议并捕获实际的进程标准错误。
fn run_core(source: &str, capabilities: Option<u64>, library: Option<&Path>) -> (Value, Vec<u8>) {
    run_core_with_home(source, capabilities, library, None)
}

/// 按需注入测试独占的标准库根和包缓存。
fn run_core_with_home(
    source: &str,
    capabilities: Option<u64>,
    library: Option<&Path>,
    home: Option<&Path>,
) -> (Value, Vec<u8>) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_xiao-core"));
    if let Some(library) = library {
        command.env("XIAO_STDLIB_ROOT", library);
    }
    if let Some(home) = home {
        command.env("XIAO_HOME", home).env_remove("XIAO_ACTIVE_ENV");
    }
    let mut child = command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    let mut stdin = child.stdin.take().unwrap();
    write_frame(
        &mut stdin,
        &ProtocolRequest::Hello {
            request_id: "hello".into(),
            protocol_version: PROTOCOL_VERSION,
            core_version: CORE_VERSION,
        },
    )
    .unwrap();
    let options = RunOptions {
        capabilities: capabilities.unwrap_or(xiao_intrinsics::DEFAULT_CAPABILITY_MASK),
        ..RunOptions::default()
    };
    write_frame(
        &mut stdin,
        &ProtocolRequest::Run {
            request_id: "b7".into(),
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
            options,
        },
    )
    .unwrap();
    drop(stdin);
    let output = child.wait_with_output().unwrap();
    assert!(output.status.success(), "{output:?}");
    let mut stream = output.stdout.as_slice();
    let hello: Value = serde_json::from_slice(&read_frame(&mut stream).unwrap().unwrap()).unwrap();
    assert_eq!(hello["accepted"], true, "{hello}");
    let response = serde_json::from_slice(&read_frame(&mut stream).unwrap().unwrap()).unwrap();
    assert!(stream.is_empty());
    (response, output.stderr)
}

/// 用户程序的标准输出由 VM 事件承载。
fn stdout(response: &Value) -> String {
    response["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "intrinsic_output")
        .map(|event| event["data"]["text"].as_str().unwrap())
        .collect()
}

/// 从冻结 Markdown 提取原件，执行双导入并逐字核对输出。
fn tutorial(module: &str) {
    let manifest = frozen("tutorials.json");
    let entry = manifest["tutorials"]
        .as_array()
        .unwrap()
        .iter()
        .find(|row| row["module"] == format!("stdlib.{module}"))
        .unwrap();
    let page = fs::read_to_string(root().join(FREEZE).join(entry["draft"].as_str().unwrap()))
        .unwrap()
        .replace("\r\n", "\n");
    let source = block(&page, "xiao");
    let golden = block(&page, "text");
    assert_bytes(golden.as_bytes(), &entry["stdout"]["sha256"]);
    assert_eq!(
        golden.len() as u64,
        entry["stdout"]["bytes"].as_u64().unwrap()
    );
    assert_bytes(b"", &entry["stderr"]["sha256"]);
    assert_eq!(entry["stderr"]["bytes"], 0);
    assert_eq!(entry["exit"], 0);
    for (alias, source) in [
        ("std", source.to_owned()),
        ("stdlib", source.replace("import std.", "import stdlib.")),
    ] {
        assert_bytes(source.as_bytes(), &entry["code"][alias]);
        let frontend = FrontendRequest::from_text(&source);
        let checked = FrontendCompiler::new()
            .compile(&frontend)
            .unwrap_or_else(|error| panic!("{module} {alias}: {error:?}"));
        let tac = lower_program(checked.ir());
        verify_production(checked.ir(), &tac).unwrap();
        let (response, stderr) = run_core(&source, entry["capability_mask"].as_u64(), None);
        assert_eq!(response["exit_code"], 0, "{module} {alias}: {response}");
        assert!(response["report"].is_null(), "{response}");
        assert!(stderr.is_empty(), "{module} {alias}: {stderr:?}");
        let events = response["events"].as_array().unwrap();
        let identity = format!("stdlib.{module}");
        assert_eq!(
            events
                .iter()
                .filter(|event| {
                    event["kind"] == "module_loaded" && event["data"]["module"] == identity
                })
                .count(),
            1,
            "{events:?}"
        );
        let output = stdout(&response);
        assert_eq!(output.as_bytes(), golden.as_bytes(), "{module} {alias}");
        println!("{identity} {alias} exit=0 stdout={} stderr=0", output.len());
    }
}

#[test]
/// 双导入执行 SHA-256 教程。
fn b7_hash_tutorial_vm() {
    tutorial("hash");
}

#[test]
/// 双导入执行 HMAC 签名及核验教程。
fn b7_hmac_tutorial_vm() {
    tutorial("hmac");
}

#[test]
/// 双导入执行随机秘密和长度教程。
fn b7_csprng_tutorial_vm() {
    tutorial("csprng");
}

#[test]
/// 双导入执行两种 nonce 模式教程。
fn b7_aead_tutorial_vm() {
    tutorial("aead");
}

#[test]
/// 双导入执行无网络 TLS 启动教程。
fn b7_tls_tutorial_vm() {
    tutorial("tls");
}

/// 把冻结签名使用的 IR 类型还原成表内拼写。
fn spelling(ty: &IrType) -> &str {
    match ty {
        IrType::Scalar { name } => name,
        IrType::Array {
            shape: IrArrayShape::Homogeneous { element, .. },
        } => {
            assert_eq!(spelling(element), "int");
            "int[]"
        }
        IrType::Secret => "Secret",
        IrType::AeadKey => "AeadKey",
        IrType::TlsSession => "TlsSession",
        IrType::None => "none",
        _ => panic!("非冻结类型 {ty:?}"),
    }
}

/// 逐项核对类型、包装 IR 与 TAC 数字入口。
#[test]
fn b7_types_ir_tac() {
    let fixture = frozen("freeze.json");
    let frontend = FrontendCompiler::new().compile(&FrontendRequest::from_text(
        "import std.hash\nimport stdlib.hmac\nimport std.csprng\nimport stdlib.aead\nimport std.tls\n\
         def secret_identity(Secret value) -> Secret\n    return value\n\
         def key_identity(AeadKey value) -> AeadKey\n    return value\n\
         def session_identity(TlsSession value) -> TlsSession\n    return value\n"
    )).unwrap_or_else(|error| panic!("{error:?}"));
    let mut ids = 138..=159;
    for module in fixture["modules"].as_array().unwrap() {
        let name = module["name"].as_str().unwrap();
        let ir = frontend
            .ir
            .modules
            .iter()
            .find(|module| module.name == name)
            .unwrap();
        let mut exports = Vec::new();
        for function in module["functions"].as_array().unwrap() {
            let export = function["name"].as_str().unwrap();
            exports.push(export);
            let id = ids.next().unwrap();
            assert_eq!(id, function["intrinsic_id"].as_u64().unwrap() as u32);
            let declaration = by_id(IntrinsicId::new(id).unwrap()).unwrap();
            assert_eq!(declaration.status, DeclarationStatus::Active);
            let VmBinding::Crypto(operation) = declaration.vm_binding else {
                panic!("错误的 VM 入口 {declaration:?}");
            };
            assert_eq!(declaration.abi_binding, AbiBinding::Crypto(operation));
            assert_eq!(
                declaration.capability.bit().unwrap_or(0),
                function["capability_mask_proposal"].as_u64().unwrap()
            );
            assert_eq!(operation.module(), name);
            assert_eq!(operation.symbol(), function["abi_symbol"]);
            assert_eq!(serde_json::json!(operation.effects()), function["effects"]);
            assert_eq!(
                serde_json::json!(operation.errors_in_order()),
                function["errors_in_order"]
            );
            let wrapper = ir.body.iter().find(|statement| {
                matches!(&statement.kind, IrStatementKind::Function { name, .. } if name.text == export)
            }).unwrap();
            let IrStatementKind::Function {
                parameters,
                return_type,
                body,
                ..
            } = &wrapper.kind
            else {
                unreachable!();
            };
            assert_eq!(spelling(return_type), function["returns"]["type"]);
            assert_eq!(
                parameters.len(),
                function["parameters"].as_array().unwrap().len()
            );
            for (parameter, original) in parameters
                .iter()
                .zip(function["parameters"].as_array().unwrap())
            {
                assert_eq!(parameter.name.text, original["name"]);
                assert_eq!(spelling(&parameter.ty), original["type"]);
            }
            assert_eq!(body.len(), 1);
            let value = match &body[0].kind {
                IrStatementKind::Return { value: Some(value) }
                | IrStatementKind::Expression { value } => value,
                other => panic!("错误的包装 {other:?}"),
            };
            assert_eq!(value.ty, *return_type);
            assert!(
                matches!(&value.kind, IrExpressionKind::IntrinsicCall { id: actual, arguments }
                if *actual == id && arguments.len() == parameters.len())
            );
        }
        exports.sort_unstable();
        assert_eq!(
            ir.symbols
                .iter()
                .map(|symbol| symbol.name.as_str())
                .collect::<Vec<_>>(),
            exports
        );
        let mut wrapper = frontend.ir.clone();
        wrapper.body.clone_from(&ir.body);
        wrapper.ownership = Default::default();
        let tac = lower_program(&wrapper);
        assert_eq!(
            tac.signatures
                .iter()
                .filter(|sig| sig.intrinsic_id().is_some())
                .count(),
            exports.len()
        );
    }
    assert!(ids.next().is_none());
    assert_eq!(
        by_id(IntrinsicId::new(100).unwrap()).unwrap().status,
        DeclarationStatus::Tombstone
    );
    let program = lower_program(frontend.ir());
    verify_production(frontend.ir(), &program).unwrap();
    for width in [OperandWidth::Leb128, OperandWidth::FixedU16] {
        assert_eq!(
            encode_with_width(&program, width)
                .unwrap()
                .decode()
                .unwrap(),
            program
        );
    }
    for expected in [IrType::Secret, IrType::AeadKey, IrType::TlsSession] {
        assert!(program.signatures.iter().any(|sig| {
            sig.return_type == expected && sig.parameter_types == [expected.clone()]
        }));
    }
    println!("22 项编号、签名和包装；25～27 类型的两种宽度往返");
}

/// 缺位在标量验证和宿主入口之前拒绝，联合能力依冻结顺序处理。
#[test]
fn b7_driver_capabilities() {
    for (library, call, capabilities, missing) in [
        ("csprng", "m.read(0)", None, "crypto"),
        ("csprng", "m.read(0)", Some(0xff), "crypto"),
        ("aead", "m.new_key(\"invalid\")", Some(0), "crypto"),
        ("tls", "m.client(\"invalid\", \"\", 0)", Some(0), "clock"),
        (
            "tls",
            "m.client(\"invalid\", \"\", 0)",
            Some(0x100),
            "clock",
        ),
        ("tls", "m.client(\"invalid\", \"\", 0)", Some(2), "crypto"),
    ] {
        let source = format!("import std.{library} as m\n{call}\n");
        let (response, stderr) = run_core(&source, capabilities, None);
        assert!(stderr.is_empty());
        assert_eq!(response["exit_code"], 3, "{response}");
        assert_eq!(response["report"]["code"], "X06-RUNTIME-026", "{response}");
        assert!(
            response["report"]["context"]["capability"]
                .to_string()
                .contains(missing),
            "{response}"
        );
        assert!(stdout(&response).is_empty());
    }
    let source =
        "from std.csprng import read, destroy\nsecret = read(count = 1)\ndestroy(secret)\n";
    for mask in [0x100, 0x180, 0x1ff] {
        let (response, stderr) = run_core(source, Some(mask), None);
        assert_eq!(response["exit_code"], 0, "{response}");
        assert!(stderr.is_empty());
    }
    let (response, stderr) = run_core(source, Some(0x200), None);
    assert_eq!(response["exit_code"], 2, "{response}");
    assert_eq!(response["error"]["code"], "X11-PROTOCOL-002", "{response}");
    assert!(response["events"].as_array().is_none_or(Vec::is_empty));
    assert!(stderr.is_empty());
}

/// 逐类型拒绝向可显示、可序列化、可保存或可并发的槽逃逸。
#[test]
fn b7_handle_type_boundaries() {
    /// 各负例共用的模块签名。
    const PRELUDE: &str = concat!(
        "import std.csprng as random\nimport std.aead as cipher\nimport std.tls as tls\n",
        "import std.log as log\nfrom std.concurrent import runtime_create, spawn\n",
    );
    for (kind, initializer) in [
        ("Secret", "random.read(1)"),
        ("AeadKey", "cipher.new_key(\"auto\")"),
        ("TlsSession", "tls.client(\"example.com\", \"\", 1000)"),
    ] {
        for (category, body) in [
            ("常量", format!("const {kind} frozen = {initializer}\n")),
            ("数组", "items = [value]\n".to_owned()),
            ("元组", "items = (value, 0)\n".to_owned()),
            ("字典值", "items = {key = value}\n".to_owned()),
            (
                "字典键",
                "items = {key = 1}\nresult = items[value]\n".to_owned(),
            ),
            ("集合", "items = {value}\n".to_owned()),
            (
                "动态实参",
                "def consume(*args) -> none\n    return\nconsume(value)\n".to_owned(),
            ),
            ("相等", "same = value == value\n".to_owned()),
            ("显示", "print(value)\n".to_owned()),
            ("格式化", "text = str(value)\n".to_owned()),
            ("日志", "log.write(\"info\", value, \"\")\n".to_owned()),
            ("错误参数", "failure = Error(message = value)\n".to_owned()),
            ("外层槽", format!("def f() -> {kind}\n    return value\n")),
            (
                "跨线程",
                format!(
                    "def use({kind} input) -> int\n    return 1\nrt = runtime_create()\nthread = spawn(rt, use, value)\n"
                ),
            ),
            ("构造", format!("forged = {kind}(1)\n")),
        ] {
            let source = format!("{PRELUDE}value = {initializer}\n{body}");
            let outcome = FrontendVmDriver::new()
                .run(&DriverRequest::new(FrontendRequest::from_text(source)));
            assert_eq!(
                outcome.exit_code().as_process_code(),
                1,
                "{kind} {category}: {outcome:?}"
            );
            assert!(outcome.as_executed().is_none());
        }
    }
}

/// 运行剩余 TLS 操作并验证别名销毁和槽复用。
#[test]
fn b7_handle_lifecycle_vm() {
    let source = r#"import std.csprng as rng
import stdlib.aead as aead
import std.tls as tls

def transfer(Secret value) -> Secret
    return value

secret = rng.read(1)
alias = transfer(secret)
rng.destroy(secret)
replacement = rng.read(2)
rng.destroy(alias)
try
    rng.size(alias)
catch error as Error
    print(error_code(error))
print(rng.size(replacement))

key = aead.new_key("caller")
key_alias = key
nonce = [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1]
frame = aead.seal_with_nonce(key, nonce, [42], [])
try
    aead.seal_with_nonce(key_alias, nonce, [42], [])
catch error as Error
    print(error_code(error))
aead.destroy(key_alias)
try
    aead.open(key, frame, [])
catch error as Error
    print(error_code(error))
aead.destroy(key)

session = tls.client("example.com", "", 120000)
other = session
print(tls.feed(other, []))
print(tls.remaining_ms(other) > 0)
try
    tls.read(other, 1)
catch error as Error
    print(error_code(error))
try
    tls.write(session, [42])
catch error as Error
    print(error_code(error))
try
    tls.finish(other)
catch error as Error
    print(error_code(error))
try
    tls.eof(session)
catch error as Error
    print(error_code(error))
print(tls.state(other))
tls.destroy(other)
tls.destroy(session)
try
    tls.state(session)
catch error as Error
    print(error_code(error))
"#;
    let (response, stderr) = run_core(source, Some(0x122), None);
    assert_eq!(response["exit_code"], 0, "{response}");
    assert!(stderr.is_empty());
    assert_eq!(
        stdout(&response),
        concat!(
            "X06-RUNTIME-025\n2\nAEAD_NONCE_ORDER\nX06-RUNTIME-025\n",
            "handshaking\ntrue\nTLS_STATE\nTLS_STATE\nTLS_STATE\nTLS_FAILED\nfailed\nX06-RUNTIME-025\n",
        ),
    );
}

/// 每个测试进程的独立目录序号。
static NEXT_DIR: AtomicUsize = AtomicUsize::new(0);

/// 逐导出核对两种拼写、三种导入方式、真实源码移除和同名包。
#[test]
fn b7_dual_imports_and_isolation() {
    let sequence = NEXT_DIR.fetch_add(1, Ordering::Relaxed);
    let directory = std::env::temp_dir().join(format!("xiao_b7_{}_{sequence}", std::process::id()));
    let library = directory.join("stdlib");
    let home = directory.join("home");
    fs::create_dir_all(&library).unwrap();
    let contract = frozen("freeze.json");
    let mut checked = 0;
    for module in contract["modules"].as_array().unwrap() {
        let name = module["name"]
            .as_str()
            .unwrap()
            .strip_prefix("stdlib.")
            .unwrap();
        let path = library.join(format!("{name}.xiao"));
        let original =
            fs::read_to_string(root().join("stdlib").join(path.file_name().unwrap())).unwrap();
        for entry in module["functions"].as_array().unwrap() {
            let export = entry["name"].as_str().unwrap();
            let start = original.find(&format!("def {export}(")).unwrap();
            let end = original[start + 1..]
                .find("\ndef ")
                .map_or(original.len(), |n| start + n + 2);
            let removed = format!("{}{}", &original[..start], &original[end..]);
            for (contents, code) in [
                (Some(original.as_str()), None),
                (Some(removed.as_str()), Some("X05-MODULE-005")),
                (None, Some("X05-MODULE-004")),
            ] {
                if let Some(contents) = contents {
                    fs::write(&path, contents).unwrap();
                } else {
                    fs::remove_file(&path).unwrap();
                }
                for alias in ["std", "stdlib"] {
                    let import = format!("{alias}.{name}");
                    for source in [
                        format!("import {import} as m\nop = m.{export}\n"),
                        format!("from {import} import {export} as op\n"),
                        format!("from {import} import {export}\n"),
                    ] {
                        let (result, stderr) =
                            run_core_with_home(&source, Some(0), Some(&library), Some(&home));
                        assert!(stderr.is_empty());
                        assert_eq!(
                            result["exit_code"],
                            i32::from(code.is_some()),
                            "{source}: {result}"
                        );
                        if let Some(code) = code {
                            assert!(
                                result["diagnostics"]
                                    .as_array()
                                    .unwrap()
                                    .iter()
                                    .any(|item| item["code"] == code),
                                "{source}: {result}"
                            );
                            assert!(result["events"].as_array().unwrap().is_empty());
                        }
                        checked += 1;
                    }
                }
            }
        }
        fs::write(path, original).unwrap();
    }
    check_same_name_packages(&directory, &library, &home);
    println!("{checked} 项导入及移除，另有混合拼写与五个普通包模块");
}

/// 使用独立包缓存证实普通模块只取各自定义。
fn check_same_name_packages(directory: &Path, library: &Path, home: &Path) {
    let package = directory.join("package");
    fs::create_dir(&package).unwrap();
    let mut source = concat!(
        "import std.hash as a\nfrom stdlib import hash as b\n",
        "print(a.hex_digest(\"sha256\", [97]) == b.hex_digest(\"sha256\", [97]))\n"
    )
    .to_owned();
    for (module, function) in [
        ("hash", "digest"),
        ("hmac", "sign"),
        ("csprng", "read"),
        ("aead", "new_key"),
        ("tls", "client"),
    ] {
        fs::write(
            package.join(format!("{module}.xiao")),
            format!("def {function}() -> int\n    return 99\n"),
        )
        .unwrap();
        source.push_str(&format!("print(b7pkg.{module}.{function}())\n"));
    }
    let digest = source_directory_digest(&package).unwrap();
    let layout = CacheLayout::from_xiao_home(Some(home), directory).unwrap();
    let object = layout.source_object_path(&digest).unwrap();
    fs::create_dir_all(&object).unwrap();
    for file in fs::read_dir(&package).unwrap() {
        let file = file.unwrap();
        fs::copy(file.path(), object.join(file.file_name())).unwrap();
    }
    let environment = layout.global_environment_path("global").unwrap();
    fs::create_dir_all(&environment).unwrap();
    fs::write(environment.join(ENVIRONMENT_METADATA_FILE), serde_json::to_vec_pretty(&serde_json::json!({
        "metadata_version":2,"logical_name":"global","directory_name":environment.file_name().unwrap().to_str().unwrap(),
        "config_fingerprint":"config","toolchain_fingerprint":"toolchain","target_fingerprint":"target","environment_fingerprint":"environment",
        "lockfile_summary":null,"package_mappings":[{"package":{"name":"b7pkg","version":"1.0.0",
            "source":{"source_id":"path:/b7pkg","alias":null,"display_name":"b7pkg"}},
            "object":{"digest":digest,"object_kind":"source"}}],
    })).unwrap()).unwrap();
    let (result, stderr) = run_core_with_home(
        &source,
        Some(xiao_intrinsics::CAPABILITY_STDOUT),
        Some(library),
        Some(home),
    );
    assert!(stderr.is_empty());
    assert_eq!(result["exit_code"], 0, "{result}");
    assert_eq!(stdout(&result), "true\n99\n99\n99\n99\n99\n");
    let loaded: Vec<_> = result["events"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|event| event["kind"] == "module_loaded")
        .map(|event| event["data"]["module"].as_str().unwrap())
        .collect();
    assert_eq!(
        loaded.iter().filter(|name| **name == "stdlib.hash").count(),
        1
    );
    assert_eq!(
        loaded
            .iter()
            .filter(|name| name.starts_with("package:b7pkg."))
            .count(),
        5
    );
}
