//! 24：统一前端、协议、VM 和归档的指令边界。

use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use xiao_driver::{DriverRequest, FrontendCompiler, FrontendRequest, FrontendVmDriver};
use xiao_types::TYPE_DIRECTIVE_CODE;

static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// 每项测试使用独立临时目录。
fn temp_root() -> PathBuf {
    let root = std::env::temp_dir().join(format!(
        "xiao-24-{}-{}",
        std::process::id(),
        SEQUENCE.fetch_add(1, Ordering::Relaxed)
    ));
    fs::create_dir(&root).unwrap();
    root
}

/// 提取前端错误，保证测试并非靠后端拒绝冒充过滤正确。
fn errors(source: &str) -> Vec<String> {
    FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap_err()
        .diagnostics()
        .iter()
        .map(|d| d.code().to_owned())
        .collect()
}

/// 同一个未调用函数的推断错误由声明指令明确接纳。
const ACCEPTED: &str = "# @expect-type-error\ndef unused(value) -> int\n    return 1\nprint(24)\n";

/// 文件级豁免允许未推断参数，且不结算无目标或未命中的逐行指令。
const NOCHAK_ACCEPTED: &str = "# @nochak\ndef unused(value) -> int\n    return 1\n# @expect-type-error\nprint(24)\n# @ignore-type\n";

#[test]
/// 成功命中的 expect 不再留下失败诊断，VM 仍执行已通过程序。
fn accepted_expectation_reaches_vm() {
    let request = FrontendRequest::from_text(ACCEPTED);
    let artifact = FrontendCompiler::new().compile(&request).unwrap();
    assert!(!artifact.diagnostics().iter().any(|d| d.is_error()));
    let result = FrontendVmDriver::new().run_artifact(&artifact, &DriverRequest::new(request));
    assert!(result.is_success(), "{result:?}");
    let stdout = result
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| match event {
            xiao_vm::VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<String>();
    assert_eq!(stdout, "24\n");
}

#[test]
/// 无法解析时保留词法/语法错误，不结算 expect。
fn lexical_and_parse_errors_are_never_suppressed() {
    for statement in ["print(\n", "print(\"unterminated\n", "?\n"] {
        let result = errors(&format!("# @expect-type-error\n{statement}"));
        assert!(!result.is_empty());
        assert!(!result.iter().any(|code| code == TYPE_DIRECTIVE_CODE));
        assert!(
            result
                .iter()
                .any(|code| code.contains("LEX") || code.contains("PARSE")),
            "{result:?}"
        );
    }
}

#[test]
/// 同码并发消费错误不可过滤，也不能满足 expect。
fn concurrency_capability_errors_sharing_call_code_are_protected() {
    let prefix = "from std.concurrent import runtime_create, spawn, join\ndef work() -> int\n    return 1\nrt = runtime_create()\nthread = spawn(rt, work)\njoin(thread)\n";
    for directive in ["ignore-type", "expect-type-error"] {
        let result = errors(&format!("{prefix}# @{directive}\njoin(thread)\n"));
        assert!(
            result.iter().any(|code| code == "X04-TYPE-002"),
            "{result:?}"
        );
        assert_eq!(
            result.iter().any(|code| code == TYPE_DIRECTIVE_CODE),
            directive == "expect-type-error"
        );
    }
}

#[test]
/// X04 复用的并发参数限额仍报错；expect 不把限额视为类型命中。
fn concurrency_argument_limit_is_not_a_type_error() {
    let parameters = (0..(xiao_types::MAX_BOUNDARY_ARGUMENTS + 1))
        .map(|i| format!("int p{i}"))
        .collect::<Vec<_>>()
        .join(", ");
    let values = vec!["1"; xiao_types::MAX_BOUNDARY_ARGUMENTS + 1].join(", ");
    let source = format!(
        "from std.concurrent import runtime_create, spawn\ndef work({parameters}) -> int\n    return 1\nrt = runtime_create()\n# @expect-type-error\nthread = spawn(rt, work, {values})\n"
    );
    let result = errors(&source);
    assert!(
        result.iter().any(|code| code == "X04-TYPE-002"),
        "{result:?}"
    );
    assert!(
        result.iter().any(|code| code == TYPE_DIRECTIVE_CODE),
        "{result:?}"
    );
}

#[test]
/// 运行时异常不因合法节点上的 ignore 而消失。
fn runtime_errors_are_unchanged() {
    let body = "raise ArithmeticError(code = \"batch24\")\n";
    let plain = FrontendVmDriver::new().run(&DriverRequest::new(FrontendRequest::from_text(body)));
    let ignored = FrontendVmDriver::new().run(&DriverRequest::new(FrontendRequest::from_text(
        format!("# @ignore-type\n{body}"),
    )));
    assert!(!plain.is_success());
    assert!(!ignored.is_success());
    assert_eq!(
        plain.as_executed().unwrap().report().unwrap().code,
        ignored.as_executed().unwrap().report().unwrap().code
    );
}

#[test]
/// 已接受归档可重复重放；拒绝源码不能产生归档或改变旧归档身份。
fn archive_replay_keeps_acceptance_identity() {
    let root = temp_root();
    let input = root.join("main.xiao");
    fs::write(&input, ACCEPTED).unwrap();
    let mut request = xiao_driver::ArchiveBuildRequest::new(&input);
    request.cache_root = Some(root.join("cache"));
    let built =
        xiao_driver::build_archive(&request, &xiao_driver::CancellationToken::new()).unwrap();
    let bytes = fs::read(&built.output).unwrap();
    fs::write(&input, "# @expect-type-error\nprint(24)\n").unwrap();
    request.output = Some(root.join("rejected.xar"));
    assert!(xiao_driver::build_archive(&request, &xiao_driver::CancellationToken::new()).is_err());
    assert!(!request.output.as_ref().unwrap().exists());
    assert_eq!(fs::read(&built.output).unwrap(), bytes);
    for _ in 0..2 {
        let result = xiao_driver::run_archive(&bytes, xiao_xar::XarRunOptions::default()).unwrap();
        assert!(
            matches!(result.result, xiao_vm::RunResult::Success),
            "{result:?}"
        );
    }
    fs::remove_dir_all(root).unwrap();
}

/// 使用 CLI 同一生产协议入口并经过 JSON 帧编解码。
fn json_response(source: &str) -> serde_json::Value {
    let request = xiao_driver::ProtocolRequest::Run {
        request_id: "batch24".to_owned(),
        protocol_version: xiao_driver::PROTOCOL_VERSION,
        core_version: xiao_driver::CORE_VERSION,
        language_version: "0.1.0".to_owned(),
        runtime_version: "0.1.0".to_owned(),
        locale: Some("zh-CN".to_owned()),
        target: xiao_driver::ProtocolTarget::host(),
        optimization: Default::default(),
        source: xiao_driver::SourceIdentity {
            module: "main".to_owned(),
            path: None,
            text: source.to_owned(),
        },
        options: xiao_driver::RunOptions::default(),
    };
    let frame = xiao_driver::encode_frame(&request).unwrap();
    let decoded = xiao_driver::decode_frame(&frame[xiao_driver::FRAME_LENGTH_BYTES..]).unwrap();
    serde_json::to_value(xiao_driver::dispatch(decoded)).unwrap()
}

#[test]
/// JSON 只发布最终诊断，未使用项保留独立身份、error 和原始字节 span。
fn json_reports_directive_span_and_filters_matched_errors() {
    let response = json_response("# @expect-type-error\r\nprint(24)\r\n");
    assert_eq!(response["exit_code"], 1, "{response}");
    let diagnostics = response["diagnostics"].as_array().unwrap();
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0]["code"], TYPE_DIRECTIVE_CODE);
    assert_eq!(diagnostics[0]["severity"], "error");
    assert_eq!(diagnostics[0]["message_id"], "x24.type.unused_directive");
    assert_eq!(diagnostics[0]["span"]["start"], 0);
    assert_eq!(diagnostics[0]["span"]["end"], "# @expect-type-error".len());
    assert_eq!(diagnostics[0]["params"]["reason"]["value"], "no_type_error");
    let response = json_response(ACCEPTED);
    assert_eq!(response["exit_code"], 0, "{response}");
    assert!(response["diagnostics"].as_array().unwrap().is_empty());
}

#[test]
/// 原生入口在寻找工具链之前得到与 VM 相同的前端拒绝身份。
fn native_and_vm_reject_the_same_source() {
    use xiao_codegen_llvm::{TargetDescription, Toolchain};
    use xiao_driver::{DriverOutcome, FrontendNativeDriver, NativeBuildRequest, NativeDriverError};
    for source in [
        "# @expect-type-error\nprint(24)\n",
        "# @ignore-type\nmissing\n",
    ] {
        let frontend = FrontendRequest::from_text(source);
        let vm = FrontendVmDriver::new().run(&DriverRequest::new(frontend.clone()));
        let DriverOutcome::Frontend(vm) = vm else {
            panic!("{vm:?}")
        };
        let native = NativeBuildRequest::new(
            frontend,
            TargetDescription::host(),
            Toolchain::new("missing-clang-for-frontend-test"),
            "unused-batch24-output",
        );
        let native = FrontendNativeDriver::new().build(&native).unwrap_err();
        let NativeDriverError::Frontend(native) = native else {
            panic!("{native:?}")
        };
        assert_eq!(vm.diagnostics(), native.diagnostics());
    }
}

#[test]
#[ignore = "requires XIAO_CLANG, XIAO_LLVM_AS, XIAO_LLC and XIAO_RUNTIME_LIBRARY"]
/// 真实 LLVM/链接/原生进程验证，不以降低成功替代执行证据。
fn accepted_expectation_runs_natively() {
    use xiao_codegen_llvm::{TargetDescription, Toolchain};
    use xiao_driver::{FrontendNativeDriver, NativeBuildRequest};
    let required = |name| PathBuf::from(std::env::var_os(name).expect(name));
    let target = TargetDescription::host();
    let toolchain = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap();
    let root = temp_root();
    for (index, source) in [ACCEPTED, NOCHAK_ACCEPTED].iter().enumerate() {
        let request = NativeBuildRequest::new(
            FrontendRequest::from_text(*source),
            target.clone(),
            toolchain.clone(),
            root.join(format!(
                "main-{index}{}",
                if cfg!(windows) { ".exe" } else { "" }
            )),
        );
        let result = FrontendNativeDriver::new()
            .run_application(
                &request,
                &xiao_driver::RunOptions {
                    timeout_ms: Some(120_000),
                    ..Default::default()
                },
                std::iter::empty::<&str>(),
            )
            .unwrap();
        assert_eq!(result.status, Some(0), "{result:?}");
        assert_eq!(result.stdout, "24\n");
        assert!(result.stderr.is_empty(), "{result:?}");
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
/// 生产协议与 VM 均只观察过滤后的文件级静态诊断。
fn nochak_vm_and_json_keep_execution_and_line_precedence() {
    let response = json_response(NOCHAK_ACCEPTED);
    assert_eq!(response["exit_code"], 0, "{response}");
    assert!(response["diagnostics"].as_array().unwrap().is_empty());
    let result = FrontendVmDriver::new().run(&DriverRequest::new(FrontendRequest::from_text(
        NOCHAK_ACCEPTED,
    )));
    assert!(result.is_success(), "{result:?}");
    let stdout = result
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| match event {
            xiao_vm::VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<String>();
    assert_eq!(stdout, "24\n");
    for body in ["missing\n", "1 + \"bad\"\n", "{[1]}\n"] {
        let response = json_response(&format!("# @nochak\n{body}"));
        // 后续 IR 可拒绝不合法值，但静态类型诊断不再发布。
        let diagnostics = response["diagnostics"].as_array().unwrap();
        assert!(
            !diagnostics.iter().any(|d| {
                let code = d["code"].as_str().unwrap();
                code.starts_with("X02-TYPE-")
                    || code.starts_with("X03-TYPE-")
                    || code.starts_with("X04-TYPE-")
            }),
            "{response}"
        );
    }
}

#[test]
/// 文件级豁免不会隐藏 lexer/parser 或实际 VM 运行时报告。
fn nochak_preserves_syntax_runtime_and_capability_errors() {
    for body in ["print(\n", "print(\"unterminated\n", "?\n"] {
        let baseline = errors(body);
        assert_eq!(errors(&format!("# @nochak\n{body}")), baseline);
    }
    let body = "raise ArithmeticError(code = \"nochak-runtime\")\n";
    let plain = FrontendVmDriver::new().run(&DriverRequest::new(FrontendRequest::from_text(body)));
    let nochak = FrontendVmDriver::new().run(&DriverRequest::new(FrontendRequest::from_text(
        format!("# @nochak\n{body}"),
    )));
    assert!(!plain.is_success());
    assert_eq!(nochak.code(), plain.code());
    for source in [
        "print(24)\n",
        "# @nochak\n# @expect-type-error\nprint(24)\n",
    ] {
        let mut request = DriverRequest::new(FrontendRequest::from_text(source));
        request.capabilities = 0;
        let result = FrontendVmDriver::new().run(&request);
        assert!(!result.is_success(), "{result:?}");
        assert_ne!(result.code(), Some(TYPE_DIRECTIVE_CODE));
    }
    let source = "from std.concurrent import runtime_create, spawn, join\ndef work() -> int\n    return 1\nrt = runtime_create()\nthread = spawn(rt, work)\njoin(thread)\n# @expect-type-error\njoin(thread)\n";
    let result = errors(&format!("# @nochak\n{source}"));
    assert!(
        result.iter().any(|code| code == "X04-TYPE-002"),
        "{result:?}"
    );
    assert!(!result.iter().any(|code| code == TYPE_DIRECTIVE_CODE));
}

#[test]
/// 文件级豁免不能影响类型之后的生命周期检查。
fn nochak_preserves_lifetime_rejection() {
    let source = "from std.concurrent import runtime_create, shared_mut, spawn\ndef work(shared_mut<int> value) -> int\n    return 1\nrt = runtime_create()\nvalue = shared_mut(1)\nthread = spawn(rt, work, value)\n";
    let result = errors(&format!("# @nochak\n{source}"));
    assert!(
        result.iter().any(|code| code == "X06-LIFETIME-008"),
        "{result:?}"
    );
}

#[test]
/// 生成后的归档无需源码重放，文件指令不能关闭归档的能力预检。
fn nochak_archive_replays_without_source_and_keeps_capability_checks() {
    let root = temp_root();
    let input = root.join("main.xiao");
    fs::write(&input, NOCHAK_ACCEPTED).unwrap();
    let mut request = xiao_driver::ArchiveBuildRequest::new(&input);
    request.cache_root = Some(root.join("cache"));
    let built =
        xiao_driver::build_archive(&request, &xiao_driver::CancellationToken::new()).unwrap();
    let bytes = fs::read(&built.output).unwrap();
    fs::remove_file(&input).unwrap();
    for _ in 0..2 {
        let result = xiao_driver::run_archive(&bytes, xiao_xar::XarRunOptions::default()).unwrap();
        assert!(result.result.is_success(), "{result:?}");
    }
    let result = xiao_driver::run_archive(
        &bytes,
        xiao_xar::XarRunOptions {
            capabilities: 0,
            ..Default::default()
        },
    );
    assert!(result.is_err(), "{result:?}");
    fs::remove_dir_all(root).unwrap();
}
