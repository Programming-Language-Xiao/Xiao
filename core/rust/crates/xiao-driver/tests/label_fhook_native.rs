//! 25-1B-2：原生基线、真实执行与标语义。
use std::{fs, path::PathBuf};
use xiao_codegen_llvm::{BuildRequest, CodegenOptions, NativeBuild, TargetDescription, Toolchain};
use xiao_driver::{FrontendCompiler, FrontendRequest};
fn evidence() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/DevDocs/assets/25-label-fhook/entry-20261216")
}
fn toolchain() -> Toolchain {
    Toolchain::new(std::env::var_os("XIAO_CLANG").unwrap())
        .with_llvm_as(std::env::var_os("XIAO_LLVM_AS").unwrap())
        .with_llc(std::env::var_os("XIAO_LLC").unwrap())
        .with_runtime_library(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap())
        .probe_native_static_libraries(
            std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()),
            &TargetDescription::host(),
        )
        .unwrap()
}
#[test]
#[ignore = "requires native toolchain"]
/// Capture only before implementation, then compare exact LLVM/identity and normalized executable bytes.
fn native_default_off_baseline() {
    let root = if cfg!(target_os = "macos") {
        PathBuf::from(
            std::env::var_os("XIAO_25_MACOS_NATIVE_BASELINE_DIR")
                .expect("macOS native baseline must be captured from 91fb71a4"),
        )
    } else {
        evidence().join(if cfg!(windows) {
            "windows-baseline"
        } else {
            "linux-baseline"
        })
    };
    fs::create_dir_all(&root).unwrap();
    for (name, source) in [
        (
            "scalar",
            "def f(int n) -> int\n    return n + 1\nprint(f(2))\n",
        ),
        (
            "table",
            "[T]\n    def f(self) -> int\n        return 7\nprint(T.f())\n",
        ),
    ] {
        let artifact = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap();
        let options = CodegenOptions::for_target(TargetDescription::host());
        let output = root.join(format!(
            "{name}.{}",
            if cfg!(windows) { "exe" } else { "bin" }
        ));
        let build = NativeBuild::new()
            .build(
                &BuildRequest::new(
                    artifact.ir.clone(),
                    TargetDescription::host(),
                    toolchain(),
                    &output,
                )
                .with_options(options),
            )
            .unwrap();
        let capture = std::env::var_os("XIAO_25_CAPTURE_NATIVE").is_some();
        let identity = format!(
            "{}\n{:?}\n{:?}",
            build.module.codegen_fingerprint, build.native_metadata, build.toolchain_fingerprint
        );
        for (ext, data) in [
            ("ll", build.module.text.as_bytes()),
            ("identity", identity.as_bytes()),
        ] {
            let path = root.join(format!("{name}.{ext}"));
            if capture {
                fs::write(path, data).unwrap();
            } else {
                assert_eq!(fs::read(path).unwrap(), data);
            }
        }
        let baseline_ir = root.join(format!("{name}.ll"));
        let baseline_object = root.join(format!("{name}.compare.obj"));
        let current_object = baseline_object.clone();
        let current_ir = root.join(format!("{name}.current.ll"));
        fs::write(&current_ir, &build.module.text).unwrap();
        let stable_input = root.join("object-input.ll");
        let mut before_object = Vec::new();
        for (input, output) in [
            (&baseline_ir, &baseline_object),
            (&current_ir, &current_object),
        ] {
            fs::write(&stable_input, fs::read(input).unwrap()).unwrap();
            let result = std::process::Command::new(std::env::var_os("XIAO_CLANG").unwrap())
                .arg("-c")
                .arg("-O0")
                .arg("-x")
                .arg("ir")
                .arg(&stable_input)
                .arg("-o")
                .arg(output)
                .output()
                .unwrap();
            assert!(
                result.status.success(),
                "{}",
                String::from_utf8_lossy(&result.stderr)
            );
            if input == &baseline_ir {
                before_object = fs::read(output).unwrap();
            }
        }
        let report = xiao_codegen_llvm::compare_artifact_bytes(
            &before_object,
            &fs::read(current_object).unwrap(),
            TargetDescription::host().object_format,
            &[],
        );
        assert!(report.passed(), "{report:?}");
        let baseline_executable = output.clone();
        let current_executable_bytes = fs::read(&output).unwrap();
        let toolchain = toolchain();
        let baseline_text = fs::read_to_string(&baseline_ir).unwrap();
        if build.module.uses_runtime {
            toolchain
                .compile_with_runtime_components_at_level(
                    &baseline_text,
                    &TargetDescription::host(),
                    &baseline_executable,
                    None,
                    &build.module.runtime_components,
                    0,
                )
                .unwrap();
        } else {
            toolchain
                .compile_without_runtime_at_level(
                    &baseline_text,
                    &TargetDescription::host(),
                    &baseline_executable,
                    0,
                )
                .unwrap();
        }
        let baseline_bytes = fs::read(&baseline_executable).unwrap();
        let current_bytes = current_executable_bytes;
        fs::write(
            root.join(format!("{name}.baseline.generated")),
            &baseline_bytes,
        )
        .unwrap();
        fs::write(
            root.join(format!("{name}.current.generated")),
            &current_bytes,
        )
        .unwrap();
        fs::write(&output, &current_bytes).unwrap();
        let report = xiao_codegen_llvm::compare_artifact_bytes(
            &baseline_bytes,
            &current_bytes,
            TargetDescription::host().object_format,
            &[],
        );
        assert!(report.passed(), "{name}: {report:?}");
        fs::write(
            root.join(format!("{name}.exe-compare.txt")),
            format!("{report:?}; fixed LLVM input basename xiao-native-input.ll\n"),
        )
        .unwrap();
        let result = xiao_codegen_llvm::NativeRun::new(&build).run().unwrap();
        assert_eq!(result.status, Some(0));
        println!("baseline {name}: {:?}", result);
    }
}

#[test]
#[ignore = "requires native toolchain"]
/// 实际执行比较，保留生成 IR 和每次运行的 stdout/stderr/退出码。
fn native_hooks_execution() {
    let root = evidence().join(std::env::consts::OS);
    fs::create_dir_all(&root).unwrap();
    let cases = [
        (
            "scalar",
            "# @fhook.moni()\n# @fhook.freq()\ndef f(int n) -> int\n    if n > 0\n        return f(n - 1)\n    return \\#freq(f())\nprint(\\#moni(f()))\nprint(\\#freq(f()))\nprint(f(2))\nprint(f(0))\nprint(\\#moni(f()))\n",
            "false\n0\n3\n4\ntrue\n",
        ),
        (
            "table",
            "[T]\n    # @fhook.moni(`处理`())\n    # @fhook.freq(`处理`())\n    def `处理`(self) -> int\n        return \\#freq(`处理`())\nprint(\\#freq(T.`处理`()))\nprint(T.`处理`())\nprint(T.`处理`())\nprint(\\#moni(T.`处理`()))\n",
            "0\n1\n2\ntrue\n",
        ),
        (
            "error",
            "# @fhook.moni()\n# @fhook.freq()\ndef f(int n) -> int\n    return 10 // n\ntry\n    f(0)\ncatch e as Error\n    print(\\#moni(f()))\n    print(\\#freq(f()))\n",
            "true\n1\n",
        ),
        (
            "concurrent",
            "from std.concurrent import current_runtime, spawn, join\n# @fhook.moni()\n# @fhook.freq()\ndef f(int n) -> int\n    return n\nrt = current_runtime()\na = spawn(rt, f, 1)\nb = spawn(rt, f, 2)\nprint(join(a))\nprint(join(b))\nprint(\\#moni(f()))\nprint(\\#freq(f()))\n",
            "1\n2\ntrue\n2\n",
        ),
    ];
    for (name, source, expected) in cases {
        for level in 0..=3 {
            let request = FrontendRequest::from_text(source);
            let artifact = FrontendCompiler::new().compile(&request).unwrap();
            let vm = xiao_driver::FrontendVmDriver::new()
                .run_artifact(&artifact, &xiao_driver::DriverRequest::new(request));
            assert!(vm.is_success(), "{vm:?}");
            let vm_output: String = vm
                .as_executed()
                .unwrap()
                .events()
                .iter()
                .filter_map(|event| match event {
                    xiao_vm::VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                    _ => None,
                })
                .collect();
            assert_eq!(vm_output, expected);
            let mut options = CodegenOptions::for_target(TargetDescription::host());
            options.optimization_level = level;
            let output = root.join(format!(
                "{name}-{level}.{}",
                if cfg!(windows) { "exe" } else { "bin" }
            ));
            let build = NativeBuild::new()
                .build(
                    &BuildRequest::new(
                        artifact.ir,
                        TargetDescription::host(),
                        toolchain(),
                        &output,
                    )
                    .with_options(options)
                    .with_llvm_ir_output(root.join(format!("{name}-{level}.ll"))),
                )
                .unwrap();
            let result = xiao_codegen_llvm::NativeRun::new(&build).run().unwrap();
            println!("{name} O{level}: {result:?}");
            fs::write(
                root.join(format!("{name}-{level}.run.txt")),
                format!("{result:?}"),
            )
            .unwrap();
            assert_eq!(result.status, Some(0));
            assert_eq!(result.stdout, expected);
            assert!(result.stderr.is_empty());
            assert!(build.module.text.contains("load atomic i64"));
            assert!(build.module.text.contains("cmpxchg"));
        }
    }
}

#[test]
#[ignore = "requires native toolchain"]
/// 项目模块初始化中的调用与导入别名共享声明状态，模块同名函数不与入口冲突。
fn native_module_hooks() {
    let root = evidence().join(format!("{}-module", std::env::consts::OS));
    fs::create_dir_all(&root).unwrap();
    fs::write(
        root.join("dep.xiao"),
        "# @fhook.moni()\n# @fhook.freq()\ndef f() -> int\n    return \\#freq(f())\nprint(f())\n",
    )
    .unwrap();
    let input = root.join("main.xiao");
    fs::write(&input,"import dep as m\nprint(\\#moni(m.f()))\nprint(\\#freq(m.f()))\nprint(m.f())\nprint(\\#freq(m.f()))\n").unwrap();
    let mut request = FrontendRequest::from_file(&input).unwrap();
    request.context.project_root = Some(root.clone());
    let artifact = FrontendCompiler::new().compile(&request).unwrap();
    for level in 0..=3 {
        let mut options = CodegenOptions::for_target(TargetDescription::host());
        options.optimization_level = level;
        let request = BuildRequest::new(
            artifact.ir.clone(),
            TargetDescription::host(),
            toolchain(),
            root.join(format!(
                "module-{level}.{}",
                if cfg!(windows) { "exe" } else { "bin" }
            )),
        )
        .with_options(options)
        .with_llvm_ir_output(root.join(format!("module-{level}.ll")));
        let build = NativeBuild::new().build(&request).unwrap();
        let result = xiao_codegen_llvm::NativeRun::new(&build).run().unwrap();
        println!("module O{level}: {result:?}");
        assert_eq!(result.status, Some(0));
        assert_eq!(result.stdout, "1\ntrue\n1\n2\n2\n");
    }
}

#[test]
#[ignore = "requires native toolchain"]
/// 原始 LLVM 经 always-inline/O3 后真实运行；上界 CAS 不写回绕值。
fn native_inline_and_overflow() {
    let root = evidence().join(format!("{}-inline", std::env::consts::OS));
    fs::create_dir_all(&root).unwrap();
    let source = "# @fhook.moni()\n# @fhook.freq()\ndef f(int n) -> int\n    return n + 1\nprint(f(1))\nprint(f(2))\nprint(\\#freq(f()))\n";
    let ir = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap()
        .ir;
    let module = xiao_codegen_llvm::lower_program(
        &ir,
        &CodegenOptions::for_target(TargetDescription::host()),
    )
    .unwrap();
    let text = module
        .text
        .lines()
        .map(|line| {
            if line.starts_with("define ") && line.contains("@xiao_fn_") {
                line.replacen(" {", " alwaysinline {", 1)
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n");
    let input = root.join("inline-input.ll");
    let optimized = root.join("inline-optimized.ll");
    fs::write(&input, &text).unwrap();
    let opt = std::env::var_os("XIAO_OPT")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let clang = std::env::var_os("XIAO_CLANG")
                .expect("set XIAO_OPT or XIAO_CLANG to locate LLVM opt");
            PathBuf::from(clang).with_file_name(if cfg!(windows) { "opt.exe" } else { "opt" })
        });
    let status = std::process::Command::new(&opt)
        .args(["-S", "-passes=always-inline,default<O3>"])
        .arg(&input)
        .arg("-o")
        .arg(&optimized)
        .output()
        .unwrap_or_else(|error| {
            panic!(
                "failed to run LLVM opt at {}: {error}. Set XIAO_OPT or install opt alongside clang.",
                opt.display()
            )
        });
    assert!(
        status.status.success(),
        "{}",
        String::from_utf8_lossy(&status.stderr)
    );
    let optimized_text = fs::read_to_string(&optimized).unwrap();
    assert!(
        !optimized_text
            .lines()
            .any(|line| line.contains("call") && line.contains("@xiao_fn_"))
    );
    assert!(optimized_text.contains("cmpxchg"));
    let exe = root.join(if cfg!(windows) {
        "inline.exe"
    } else {
        "inline.bin"
    });
    toolchain()
        .compile_with_runtime_components_at_level(
            &optimized_text,
            &TargetDescription::host(),
            &exe,
            None,
            &module.runtime_components,
            3,
        )
        .unwrap();
    let result = std::process::Command::new(&exe).output().unwrap();
    assert!(result.status.success());
    assert_eq!(String::from_utf8_lossy(&result.stdout), "2\n3\n2\n");
    println!(
        "forced-inline: {:?} {}",
        result.status.code(),
        String::from_utf8_lossy(&result.stdout)
    );
    let source = "# @fhook.freq()\ndef f() -> int\n    return 1\ntry\n    f()\ncatch e as Error\n    print(error_code(e))\n    print(\\#freq(f()))\n";
    let ir = FrontendCompiler::new()
        .compile(&FrontendRequest::from_text(source))
        .unwrap()
        .ir;
    let module = xiao_codegen_llvm::lower_program(
        &ir,
        &CodegenOptions::for_target(TargetDescription::host()),
    )
    .unwrap();
    let text = module.text.replace(
        "internal global i64 0, align 8",
        "internal global i64 9223372036854775807, align 8",
    );
    fs::write(root.join("overflow.ll"), &text).unwrap();
    let exe = root.join(if cfg!(windows) {
        "overflow.exe"
    } else {
        "overflow.bin"
    });
    toolchain()
        .compile_with_runtime_components_at_level(
            &text,
            &TargetDescription::host(),
            &exe,
            None,
            &module.runtime_components,
            3,
        )
        .unwrap();
    let result = std::process::Command::new(exe).output().unwrap();
    let stdout = String::from_utf8_lossy(&result.stdout);
    println!(
        "overflow: {:?} {} {}",
        result.status.code(),
        stdout,
        String::from_utf8_lossy(&result.stderr)
    );
    assert!(result.status.success());
    assert!(stdout.ends_with("9223372036854775807\n"));
    assert!(stdout.contains(xiao_runtime::RuntimeError::numeric_overflow("int 运算溢出").code()));
}

#[test]
#[ignore = "requires native toolchain"]
/// 不加标/加标使用相同调用参数处理；已有不支持形式应一致拒绝。
fn native_call_transparency() {
    let root = evidence().join(format!("{}-transparency", std::env::consts::OS));
    fs::create_dir_all(&root).unwrap();
    for (index,source) in [
        "def f(int n = 7) -> int\n    return n\nprint(f())\nprint(f(n = 9))\n",
        "def f(int x, int y = 3) -> int\n    return x + y\nprint(f(y = 4, x = 2))\n",
        "def f(*values) -> int\n    return len(values)\nprint(f(1,2))\n",
        "def f(**values) -> int\n    return len(values)\nprint(f(a = 1))\n",
        "# @nochak\ndef f(int n) -> int\n    return n + 1\ncallback = f\ntry\n    print(callback(\"bad\"))\ncatch e as Error\n    print(error_code(e))\n",
    ].into_iter().enumerate() {
        let marked=source.replacen("def f","# @fhook.moni()\n# @fhook.freq()\ndef f",1);
        let mut results=Vec::new();
        for (marked,source) in [(false,source.to_owned()),(true,marked)] {
            let ir=FrontendCompiler::new().compile(&FrontendRequest::from_text(source)).unwrap().ir;
            let request=BuildRequest::new(ir,TargetDescription::host(),toolchain(),root.join(format!("{index}-{marked}.{}",if cfg!(windows){"exe"}else{"bin"})));
            match NativeBuild::new().build(&request) {
                Ok(build)=>{let run=xiao_codegen_llvm::NativeRun::new(&build).run().unwrap();results.push(Ok((run.status,run.stdout,run.stderr)));}
                Err(xiao_codegen_llvm::CodegenError::Unsupported{feature,..})=>results.push(Err(feature)),
                Err(xiao_codegen_llvm::CodegenError::InvalidIr{message})=>results.push(Err(message.split('（').next().unwrap_or(&message).to_owned())),
                Err(error)=>panic!("{index} {marked}: {error:?}"),
            }
        }
        println!("transparent {index}: {results:?}");
        let semantic=|result:&Result<(Option<i32>,String,String),String>|match result {Ok(value)=>format!("ok:{value:?}"),Err(message)=>format!("error:{}",message.split('（').next().unwrap_or(message))};
        assert_eq!(semantic(&results[0]),semantic(&results[1]));
    }
}

#[test]
/// 不依赖本地工具链验证原子契约、声明隔离及有标身份变化。
fn native_hook_ir_contract() {
    let compile = |source: &str| {
        FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap()
            .ir
    };
    let plain = compile("def f() -> int\n    return 1\nprint(f())\n");
    let marked = compile(
        "# @fhook.moni()\n# @fhook.freq()\ndef f() -> int\n    return 1\nprint(f())\nprint(\\#moni(f()))\nprint(\\#freq(f()))\n",
    );
    let options = CodegenOptions::for_target(TargetDescription::host());
    let plain = xiao_codegen_llvm::lower_program(&plain, &options).unwrap();
    let marked = xiao_codegen_llvm::lower_program(&marked, &options).unwrap();
    assert!(!plain.text.contains("@xiao.hook."));
    assert!(marked.text.contains("store atomic i64 1"));
    assert!(marked.text.contains("load atomic i64"));
    assert!(marked.text.contains("cmpxchg"));
    assert!(marked.text.contains("monotonic monotonic"));
    assert_ne!(plain.codegen_fingerprint, marked.codegen_fingerprint);
    let slots = marked
        .text
        .lines()
        .filter(|line| line.contains(" = internal global i64 0"))
        .collect::<Vec<_>>();
    assert_eq!(slots.len(), 2);
    assert_ne!(slots[0], slots[1]);
}
