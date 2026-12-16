//! 25-1B-1：真实前端、VM 和无源码归档的函数状态语义。
use xiao_driver::{DriverRequest, FrontendCompiler, FrontendRequest, FrontendVmDriver};
use xiao_vm::VmEvent;
/// 执行真实前端产物并收集输出。
fn run(source: &str) -> String {
    let request = FrontendRequest::from_text(source);
    let artifact = FrontendCompiler::new().compile(&request).unwrap();
    let result = FrontendVmDriver::new().run_artifact(&artifact, &DriverRequest::new(request));
    assert!(result.is_success(), "{result:?}");
    result
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|event| match event {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect()
}

#[test]
/// UseDocs 示例真实经前端与 VM 执行；输出同时作为文档证据。
fn documentation_examples_run() {
    use std::path::PathBuf;
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/DevDocs/assets/25-label-fhook/entry-20261216/examples");
    let page =
        std::fs::read_to_string(root.join("../../../../../UseDocs/language/functions/labels.md"))
            .unwrap()
            .replace("\r\n", "\n");
    for (name, expected) in [
        ("moni-freq.xiao", "false\n0\n17\n17\ntrue\n5\n"),
        ("table-shared-state.xiao", "false\n0\n1\n2\ntrue\n2\n"),
    ] {
        let source = std::fs::read_to_string(root.join(name)).unwrap();
        assert!(
            page.contains(&format!(
                "```xiao\n{}\n```",
                source.replace("\r\n", "\n").trim_end()
            )),
            "UseDocs 示例与执行文件不一致：{name}"
        );
        let output = run(&source);
        assert_eq!(output, expected, "{name}");
        println!("example {name}: exit=0 stdout={output:?} stderr=\"\"");
    }
}
#[test]
/// 初值、函数体入口、重复调用、递归、函数值和新 VM 独立。
fn entry_and_calls() {
    let source = "# @fhook.moni()\n# @fhook.freq()\ndef f(int n) -> int\n    if n > 0\n        return f(n - 1)\n    print(\\#moni(f()))\n    return \\#freq(f())\nprint(\\#moni(f()))\nprint(\\#freq(f()))\nprint(f(2))\ncallback = f\nprint(callback(0))\nprint(\\#freq(f()))\n";
    let first = run(source);
    assert_eq!(run(source), first);
    assert_eq!(first, "false\n0\ntrue\n3\ntrue\n4\n4\n");
}
#[test]
/// 表方法按声明共享计数，反引号名与两族并存。
fn table_and_backtick() {
    let source = "[T]\n    # @fhook.moni(`处理`())\n    # @fhook.freq(`处理`())\n    def `处理`(self) -> int\n        return \\#freq(`处理`())\nprint(\\#freq(T.`处理`()))\nprint(T.`处理`())\nprint(T.`处理`())\nprint(\\#moni(T.`处理`()))\n";
    assert_eq!(run(source), "0\n1\n2\ntrue\n");
}
#[test]
/// 状态仅来自字节码；归档重放不包含或读取源码。
fn archive_replay() {
    use std::fs;
    use xiao_driver::{ArchiveBuildRequest, CancellationToken, build_archive};
    let root = std::env::temp_dir().join(format!("xiao-25-archive-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let input = root.join("main.xiao");
    fs::write(
        &input,
        "# @fhook.freq()\ndef f() -> int\n    return \\#freq(f())\nprint(f())\nprint(f())\n",
    )
    .unwrap();
    let mut request = ArchiveBuildRequest::new(&input);
    request.cache_root = Some(root.join("cache"));
    let artifact = build_archive(&request, &CancellationToken::new()).unwrap();
    let bytes = fs::read(artifact.output).unwrap();
    fs::remove_file(input).unwrap();
    for _ in 0..2 {
        let result = xiao_xar::run_archive(&bytes, xiao_xar::XarRunOptions::default()).unwrap();
        assert!(result.result.is_success(), "{result:?}");
        let output: String = result
            .events
            .iter()
            .filter_map(|event| match event {
                VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(output, "1\n2\n");
    }
}

#[test]
/// 项目导入按模块声明身份解析，读取初值不依赖模块用户语句初始化。
fn project_import() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("xiao-25-module-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("dep.xiao"),
        "# @fhook.moni()\n# @fhook.freq()\ndef f() -> int\n    return \\#freq(f())\n",
    )
    .unwrap();
    let source = "import dep as m\nprint(\\#moni(m.f()))\nprint(\\#freq(m.f()))\nprint(m.f())\nprint(m.f())\nprint(\\#freq(m.f()))\n";
    let input = root.join("main.xiao");
    fs::write(&input, source).unwrap();
    let mut request = FrontendRequest::from_file(&input).unwrap();
    request.context.project_root = Some(root.clone());
    let artifact = FrontendCompiler::new().compile(&request).unwrap();
    let result = FrontendVmDriver::new().run_artifact(&artifact, &DriverRequest::new(request));
    assert!(result.is_success(), "{result:?}");
    let output: String = result
        .as_executed()
        .unwrap()
        .events()
        .iter()
        .filter_map(|e| match e {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(output, "false\n0\n1\n2\n2\n");
    let mut request = xiao_driver::ArchiveBuildRequest::new(&input);
    request.cache_root = Some(root.join("cache"));
    let archive =
        xiao_driver::build_archive(&request, &xiao_driver::CancellationToken::new()).unwrap();
    let bytes = fs::read(archive.output).unwrap();
    fs::remove_file(input).unwrap();
    fs::remove_file(root.join("dep.xiao")).unwrap();
    let replay = xiao_xar::run_archive(&bytes, xiao_xar::XarRunOptions::default()).unwrap();
    assert!(replay.result.is_success(), "{replay:?}");
    let replay_output: String = replay
        .events
        .iter()
        .filter_map(|event| match event {
            VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(output, replay_output);
    fs::remove_dir_all(root).unwrap();
}
#[test]
/// 异常发生在函数体之后不撤销状态，参数绑定拒绝不更新。
fn errors_and_rejected_arguments() {
    let source = "# @fhook.moni()\n# @fhook.freq()\ndef f(int n) -> int\n    return 10 // n\ntry\n    f(0)\ncatch e as Error\n    print(\\#moni(f()))\n    print(\\#freq(f()))\n";
    assert_eq!(run(source), "true\n1\n");
}

#[test]
/// 线程与任务子 VM 共享声明原子槽，独立 run 仍从零开始。
fn concurrent_calls() {
    let source = "from std.concurrent import current_runtime, spawn, join, pool_create, submit, wait, shutdown\n# @fhook.moni()\n# @fhook.freq()\ndef worker(int n) -> int\n    return n\nrt = current_runtime()\na = spawn(rt, worker, 1)\nb = spawn(rt, worker, 2)\nprint(join(a))\nprint(join(b))\np = pool_create(rt, 2)\nc = submit(p, worker, 3)\nd = submit(p, worker, 4)\nprint(wait(c))\nprint(wait(d))\nshutdown(p)\nprint(\\#moni(worker()))\nprint(\\#freq(worker()))\n";
    assert_eq!(run(source), "1\n2\n3\n4\ntrue\n4\n");
}

#[test]
/// 两宽度往返、未知族、只读类型与入口位置破坏均在执行前拒绝。
fn encoded_contract_and_corruption() {
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(
            "# @fhook.freq()\ndef f() -> int\n    return 1\nprint(\\#freq(f()))\n",
        ))
        .unwrap();
    let tac = xiao_bytecode::lower_program(&artifact.ir);
    for width in [
        xiao_bytecode::OperandWidth::Leb128,
        xiao_bytecode::OperandWidth::FixedU16,
    ] {
        let encoded = xiao_bytecode::encode(&tac, width).unwrap();
        let decoded = xiao_bytecode::decode(&encoded.bytes).unwrap();
        assert_eq!(decoded, tac);
    }
    let mut bad = tac.clone();
    let entry = bad.functions[1]
        .blocks
        .iter_mut()
        .flat_map(|b| &mut b.instructions)
        .find(|i| matches!(i.op, xiao_bytecode::TacOp::HookEnter { .. }))
        .unwrap();
    entry.op = xiao_bytecode::TacOp::HookEnter { kind: 255 };
    assert!(xiao_bytecode::encode(&bad, xiao_bytecode::EncodeOptions::default()).is_err());
    let mut bad = tac.clone();
    let duplicate = bad.functions[1].blocks[0]
        .instructions
        .iter()
        .find(|i| matches!(i.op, xiao_bytecode::TacOp::HookEnter { .. }))
        .unwrap()
        .clone();
    bad.functions[1].blocks[0].instructions.push(duplicate);
    assert!(xiao_bytecode::encode(&bad, xiao_bytecode::EncodeOptions::default()).is_err());
    let mut bytes =
        xiao_bytecode::encode_xiaoc(&tac, xiao_bytecode::XiaocMetadata::default()).unwrap();
    let end = bytes.len() - 1;
    bytes[end] ^= 0xff;
    assert!(xiao_bytecode::decode_xiaoc(&bytes).is_err());
}

#[test]
/// 标进入缓存身份，O0-O3 归档保持更新/读取；相同模块重放仍从零开始。
fn optimization_and_archive_identity() {
    use std::fs;
    use xiao_driver::{ArchiveBuildRequest, CancellationToken, build_archive};
    let root = std::env::temp_dir().join(format!("xiao-25-levels-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let input = root.join("main.xiao");
    let source = "# @nochak\n# @fhook.moni()\n# @fhook.freq()\ndef f() -> int\n    return \\#freq(f())\nprint(\\#moni(f()))\nprint(f())\nprint(f())\n";
    let mut identities = Vec::new();
    for level in [
        xiao_optimizer::OptimizationLevel::O0,
        xiao_optimizer::OptimizationLevel::O1,
        xiao_optimizer::OptimizationLevel::O2,
        xiao_optimizer::OptimizationLevel::O3,
    ] {
        fs::write(&input, source).unwrap();
        let mut request = ArchiveBuildRequest::new(&input);
        request.cache_root = Some(root.join("cache"));
        request.optimization_level = level;
        let artifact = build_archive(&request, &CancellationToken::new()).unwrap();
        let bytes = fs::read(&artifact.output).unwrap();
        identities.push(bytes.clone());
        let result = xiao_xar::run_archive(&bytes, xiao_xar::XarRunOptions::default()).unwrap();
        assert!(result.result.is_success(), "{result:?}");
        let output: String = result
            .events
            .iter()
            .filter_map(|e| match e {
                VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(output, "false\n1\n2\n");
    }
    fs::write(&input, "def f() -> int\n    return 1\nprint(f())\n").unwrap();
    let mut request = ArchiveBuildRequest::new(&input);
    request.cache_root = Some(root.join("cache"));
    let plain = build_archive(&request, &CancellationToken::new()).unwrap();
    let plain = fs::read(plain.output).unwrap();
    assert!(identities.iter().all(|bytes| bytes != &plain));
    fs::remove_dir_all(root).unwrap();
}

#[test]
/// 两个表实例访问同一方法声明，计数不是实例字段。
fn table_instances_share_declaration() {
    assert_eq!(
        run(
            "[[T]]\n    # @fhook.freq()\n    def f(self) -> int\n        return \\#freq(f())\na = new T()\nb = new T()\nprint(a.f())\nprint(b.f())\nprint(\\#freq(T.f()))\n"
        ),
        "1\n2\n2\n"
    );
}

#[test]
/// 默认/关键字/变长/数值提升和动态错误必须与无标程序完全一致。
fn labels_preserve_call_semantics() {
    let cases = [
        "def f(int n = 7) -> int\n    return n\nprint(f())\nprint(f(n = 9))\n",
        "def f(int x, int y = 3) -> int\n    return x + y\nprint(f(y = 4, x = 2))\n",
        "def f(*values) -> int\n    return len(values)\nprint(f(1, 2, 3))\n",
        "def f(**values) -> int\n    return len(values)\nprint(f(a = 1, b = 2))\n",
        "# @nochak\ndef f(float n) -> float\n    return n + 0.5\nprint(f(2))\n",
        "# @nochak\ndef f(int n) -> int\n    return n + 1\ncallback = f\ntry\n    print(callback(\"bad\"))\ncatch e as Error\n    print(error_code(e))\n",
    ];
    fn raw_output(source: &str) -> String {
        let artifact = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap();
        let tac = xiao_bytecode::lower_program(&artifact.ir);
        let mut vm = xiao_vm::Vm::<xiao_vm::StackCarrier, xiao_vm::RecordingSink>::new(
            &tac,
            xiao_vm::VmOptions::default(),
            xiao_vm::RecordingSink::default(),
        );
        let result = vm.run();
        assert!(result.is_success(), "{source}: {result:?}");
        vm.into_sink()
            .events()
            .iter()
            .filter_map(|event| match event {
                VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                _ => None,
            })
            .collect()
    }
    for plain in cases {
        let marked = plain.replacen("def f", "# @fhook.moni()\n# @fhook.freq()\ndef f", 1);
        assert_eq!(raw_output(plain), raw_output(&marked), "{plain}");
        let accepted = |source: &str| {
            let request = FrontendRequest::from_text(source);
            let artifact = FrontendCompiler::new().compile(&request).unwrap();
            FrontendVmDriver::new()
                .run_artifact(&artifact, &DriverRequest::new(request))
                .is_success()
        };
        assert_eq!(
            accepted(plain),
            accepted(&marked),
            "production acceptance: {plain}"
        );
        let marked = format!("{marked}print(\\#moni(f()))\nprint(\\#freq(f()))\n");
        let output = raw_output(&marked);
        assert!(
            output.ends_with(if plain.matches("print(f(").count() == 2 {
                "true\n2\n"
            } else {
                "true\n1\n"
            }),
            "{plain}: {output}"
        );
    }
}

#[test]
/// 未初始化模块读取执行普通初始化一次，初始化中的函数调用计入状态。
fn hook_read_obeys_module_initialization() {
    #[derive(Debug)]
    struct Loader {
        program: xiao_bytecode::TacProgram,
        loads: std::cell::Cell<usize>,
    }
    impl xiao_vm::ModuleLoader for Loader {
        fn contains(&self, identity: &str) -> bool {
            identity == "project:dep"
        }
        fn compile(&self, _: &str) -> Result<Option<xiao_vm::CompiledModule>, String> {
            Err("load only".to_owned())
        }
        fn load(&self, identity: &str) -> Result<Option<xiao_vm::ExecutableModule>, String> {
            assert_eq!(identity, "project:dep");
            self.loads.set(self.loads.get() + 1);
            Ok(Some(xiao_vm::ExecutableModule {
                program: self.program.clone(),
                source_name: "dep".to_owned(),
                instance_tables: Default::default(),
            }))
        }
        fn environment(&self, _: &str) -> Option<&str> {
            None
        }
    }
    let compile = |source: &str| {
        FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap()
    };
    for (source, success, output) in [
        (
            "# @fhook.freq()\ndef f() -> int\n    return \\#freq(f())\nprint(f())\n",
            true,
            "1\n1\n1\n",
        ),
        (
            "# @fhook.freq()\ndef f() -> int\n    return 1\nraise Error()\n",
            false,
            "",
        ),
    ] {
        let dep = compile(source);
        let dep = xiao_bytecode::lower_program(&dep.ir);
        let target = dep.functions[1].span;
        let loader = Loader {
            program: dep,
            loads: std::cell::Cell::new(0),
        };
        let root = compile("print(0)\nprint(0)\n");
        let mut root = xiao_bytecode::lower_program(&root.ir);
        for instruction in root.functions[0]
            .blocks
            .iter_mut()
            .flat_map(|block| &mut block.instructions)
        {
            if matches!(instruction.op, xiao_bytecode::TacOp::LoadConst(_)) {
                instruction.op = xiao_bytecode::TacOp::HookRead {
                    function: target,
                    module: Some("dep".to_owned()),
                    kind: 1,
                };
            }
        }
        let mut vm = xiao_vm::Vm::<xiao_vm::StackCarrier, xiao_vm::RecordingSink>::new(
            &root,
            xiao_vm::VmOptions::default(),
            Default::default(),
        )
        .with_module_loader(&loader);
        assert_eq!(vm.run().is_success(), success);
        let events = vm.into_sink();
        let actual: String = events
            .events()
            .iter()
            .filter_map(|event| match event {
                VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        assert_eq!(actual, output);
        assert_eq!(loader.loads.get(), 1);
    }
}

#[test]
/// 优化保留无用读取和入口副作用，编码及活跃性保留读取定义。
fn hook_effects_survive_tac_optimization() {
    let artifact=FrontendCompiler::new().compile(&FrontendRequest::from_text("# @fhook.moni()\n# @fhook.freq()\ndef f() -> int\n    return 1\n\\#moni(f())\n\\#freq(f())\nf()\n")).unwrap();
    let tac = xiao_bytecode::lower_program(&artifact.ir);
    let hooks = |program: &xiao_bytecode::TacProgram| {
        program
            .functions
            .iter()
            .flat_map(|f| &f.blocks)
            .flat_map(|b| &b.instructions)
            .filter(|i| {
                matches!(
                    i.op,
                    xiao_bytecode::TacOp::HookEnter { .. } | xiao_bytecode::TacOp::HookRead { .. }
                )
            })
            .map(|i| i.op.clone())
            .collect::<Vec<_>>()
    };
    for level in [
        xiao_optimizer::OptimizationLevel::O0,
        xiao_optimizer::OptimizationLevel::O1,
        xiao_optimizer::OptimizationLevel::O2,
        xiao_optimizer::OptimizationLevel::O3,
    ] {
        let optimized = xiao_bytecode::optimize_bytecode_checked(
            &artifact.ir,
            &tac,
            xiao_optimizer::OptimizationConfig::baseline("portable").with_level(level),
        )
        .unwrap();
        assert_eq!(hooks(&tac), hooks(&optimized.program));
        for function in &optimized.program.functions {
            let live = xiao_bytecode::analyze_liveness(function, &optimized.program.plans);
            for instruction in function.blocks.iter().flat_map(|block| &block.instructions) {
                if matches!(instruction.op, xiao_bytecode::TacOp::HookRead { .. }) {
                    assert!(
                        live.intervals
                            .iter()
                            .any(|interval| Some(interval.register) == instruction.dst)
                    );
                }
            }
        }
    }
    let mut deleted = tac.clone();
    for block in &mut deleted.functions[1].blocks {
        block.instructions.retain(|instruction| {
            !matches!(instruction.op, xiao_bytecode::TacOp::HookEnter { .. })
        });
    }
    assert!(xiao_bytecode::verify_production(&artifact.ir, &deleted).is_err());
    let mut moved = tac.clone();
    let block = &mut moved.functions[1].blocks[0];
    let index = block
        .instructions
        .iter()
        .position(|i| matches!(i.op, xiao_bytecode::TacOp::HookEnter { .. }))
        .unwrap();
    let hook = block.instructions.remove(index);
    let end = block.instructions.len() - 1;
    block.instructions.insert(end, hook);
    assert!(xiao_bytecode::hooks::validate(&moved).is_err());
    assert!(xiao_bytecode::encode(&moved, xiao_bytecode::EncodeOptions::default()).is_err());
}

#[test]
/// 对照 IR 形参位置，禁止把原有参数检查移到入口更新之后。
fn parameter_checks_precede_hooks() {
    let artifact = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(
            "# @fhook.freq()\ndef f(int n) -> int\n    return n\nf(1)\n",
        ))
        .unwrap();
    let mut tac = xiao_bytecode::lower_program(&artifact.ir);
    let xiao_ir::IrStatementKind::Function { parameters, .. } = &artifact.ir.body[0].kind else {
        panic!("function")
    };
    let check = xiao_bytecode::TacInstr::new(
        xiao_bytecode::TacOp::Check {
            kind: "numeric_range".to_owned(),
            value: tac.functions[1].parameters[0],
            on_failure: tac.functions[1].entry,
            expected: None,
        },
        parameters[0].name.span,
    );
    let block = &mut tac.functions[1].blocks[0];
    let hook = block
        .instructions
        .iter()
        .position(|instruction| matches!(instruction.op, xiao_bytecode::TacOp::HookEnter { .. }))
        .unwrap();
    block.instructions.insert(hook + 1, check);
    assert!(xiao_bytecode::hooks::validate_declarations(&artifact.ir, &tac).is_err());
}
