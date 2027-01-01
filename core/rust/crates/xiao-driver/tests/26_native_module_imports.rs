//! 官方模块静态绑定及依赖闭包的 VM / LLVM 差分回归。

use std::fs;
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

use xiao_codegen_llvm::{CodegenError, CodegenOptions, TargetDescription, Toolchain};
use xiao_driver::{
    DriverRequest, FrontendCompiler, FrontendNativeDriver, FrontendRequest, FrontendVmDriver,
    NativeBuildRequest,
};
use xiao_intrinsics::CAPABILITY_STDOUT;
use xiao_optimizer::OptimizationLevel;
use xiao_vm::VmEvent;

const YAML: &str = include_str!("../../../../../tests/fixtures/docs/yaml/tutorial.xiao");
const YAML_STDOUT: &str = include_str!("../../../../../tests/fixtures/docs/yaml/tutorial.stdout");
const COMPLEX: &str = include_str!("../../../../../tests/fixtures/docs/complex/tutorial.xiao");
const COMPLEX_STDOUT: &str =
    include_str!("../../../../../tests/fixtures/docs/complex/tutorial.stdout");
const LINALG: &str = include_str!("../../../../../tests/fixtures/docs/linalg/tutorial.xiao");
const LINALG_STDOUT: &str =
    include_str!("../../../../../tests/fixtures/docs/linalg/tutorial.stdout");
const TEXT: &str = r#"import std.text as t

def has_prefix(str text, str needle) -> bool
    return t.find(text, needle) == 0
def has_suffix(str text, str needle) -> bool
    return t.length(needle) <= t.length(text) and t.slice(text, t.length(text) - t.length(needle), t.length(text)) == needle

print(has_prefix("小雪.txt", "小雪"))
print(has_suffix("小雪.txt", ".txt"))
"#;

/// 含选择导入、调用方别名冲突、局部导入以及纯 Xiao / 直接 JSON 对照。
fn cases() -> Vec<(&'static str, String, &'static str)> {
    let yaml_from = YAML
        .replacen("import std.yaml as yaml", "from std.yaml import parse", 1)
        .replace("yaml.parse(", "parse(");
    let mut cases = vec![
        ("yaml-std", YAML.to_owned(), YAML_STDOUT),
        (
            "yaml-stdlib",
            YAML.replace("std.yaml", "stdlib.yaml"),
            YAML_STDOUT,
        ),
        ("yaml-select-std", yaml_from.clone(), YAML_STDOUT),
        (
            "yaml-select-stdlib",
            yaml_from.replace("std.yaml", "stdlib.yaml"),
            YAML_STDOUT,
        ),
        (
            "yaml-alias-collision",
            YAML.replacen(
                "import std.json as json\n",
                "import std.json as json\nimport std.toml as data\n",
                1,
            ) + "print(json.stringify(data.parse(\"value = 1\")))\n",
            concat!(
                include_str!("../../../../../tests/fixtures/docs/yaml/tutorial.stdout"),
                "{\"value\":1}\n"
            ),
        ),
        (
            "yaml-only-local-import",
            r#"def show(str text) -> none
    from stdlib.yaml import parse as read
    try
        read(text)
        print("ok")
    catch failure as TypeError
        print(error_code(failure))
show("name: '雪'")
show("name: one\n'name': two")
"#
            .to_owned(),
            "ok\nJSON_DUPLICATE_KEY\n",
        ),
        (
            "yaml-block-shadowing",
            r#"import std.yaml
from stdlib import yaml as data
from stdlib.yaml import parse as read
import std.json as json
if true
    import std.toml as data
    from std.toml import parse as read
    print(json.stringify(data.parse("answer = 1")))
    print(json.stringify(read("answer = 2")))
print(json.stringify(data.parse("answer: 3")))
print(json.stringify((read)("answer: 4")))
print(json.stringify((std.yaml.parse)("answer: 5")))
"#
            .to_owned(),
            "{\"answer\":1}\n{\"answer\":2}\n{\"answer\":3}\n{\"answer\":4}\n{\"answer\":5}\n",
        ),
        ("pure-xiao", "print(8 * 5 + 2)\n".to_owned(), "42\n"),
        (
            "direct-json",
            "import std.json as data\nprint(data.stringify(data.new_string(\"雪\")))\n".to_owned(),
            "\"雪\"\n",
        ),
        ("complex-std", COMPLEX.to_owned(), COMPLEX_STDOUT),
        (
            "complex-stdlib",
            COMPLEX.replace("std.complex", "stdlib.complex"),
            COMPLEX_STDOUT,
        ),
        ("linalg-std", LINALG.to_owned(), LINALG_STDOUT),
        (
            "linalg-stdlib",
            LINALG.replace("std.linalg", "stdlib.linalg"),
            LINALG_STDOUT,
        ),
        ("text-std", TEXT.to_owned(), "true\ntrue\n"),
        (
            "text-stdlib",
            TEXT.replace("std.text", "stdlib.text"),
            "true\ntrue\n",
        ),
    ];
    for (short, full, module, source, golden) in [
        (
            "complex-boundary-std",
            "complex-boundary-stdlib",
            "complex",
            include_str!("../../../../../tests/fixtures/docs/complex/boundary.xiao"),
            include_str!("../../../../../tests/fixtures/docs/complex/boundary.stdout"),
        ),
        (
            "linalg-boundary-std",
            "linalg-boundary-stdlib",
            "linalg",
            include_str!("../../../../../tests/fixtures/docs/linalg/boundary.xiao"),
            include_str!("../../../../../tests/fixtures/docs/linalg/boundary.stdout"),
        ),
    ] {
        cases.push((
            short,
            source.replace(&format!("stdlib.{module}"), &format!("std.{module}")),
            golden,
        ));
        cases.push((full, source.to_owned(), golden));
    }
    cases
}

/// 每次测试在同一档位使用相同的原生目标和 stdout 能力。
fn options(target: &TargetDescription, level: OptimizationLevel) -> CodegenOptions {
    CodegenOptions::for_target(target.clone())
        .with_capabilities(CAPABILITY_STDOUT)
        .unwrap()
        .with_optimization_level(level.as_u8())
        .unwrap()
}

#[test]
fn module_imports_lower_to_llvm() {
    let target = TargetDescription::host();
    for (name, source, _) in cases() {
        let frontend = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        for level in [OptimizationLevel::O0, OptimizationLevel::O3] {
            xiao_codegen_llvm::lower_program(frontend.ir(), &options(&target, level))
                .unwrap_or_else(|error| panic!("{name} {level:?}: {error:?}"));
        }
    }
}

#[test]
/// Direct calls must not expose uninitialized slots as module or function values.
fn dynamic_import_values_are_rejected() {
    let target = TargetDescription::host();
    for (source, expected) in [
        (
            "from stdlib.yaml import parse as read\nprint(read)\n",
            "静态绑定 read 的动态值",
        ),
        (
            "import std.yaml as yaml\nprint(yaml)\n",
            "静态绑定 yaml 的动态值",
        ),
        (
            "import std.yaml as yaml\nprint(yaml.parse)\n",
            "模块函数 stdlib.yaml.parse 的动态值",
        ),
        (
            "from stdlib.yaml import parse as read\nimport std.toml as data\nread = data.parse\nread(\"answer = 42\")\n",
            "动态覆盖静态绑定 read",
        ),
    ] {
        let frontend = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap();
        for level in [OptimizationLevel::O0, OptimizationLevel::O3] {
            let error = xiao_codegen_llvm::lower_program(frontend.ir(), &options(&target, level))
                .unwrap_err();
            assert!(
                matches!(error, CodegenError::Unsupported { ref feature, span: Some(_) } if feature == expected),
                "{level:?}: {error:?}"
            );
        }
    }
}

#[test]
/// Compare both optimization levels through the production linker and runtime.
#[ignore = "requires explicit LLVM, target and runtime library"]
fn module_imports_native_match_vm() {
    let target = TargetDescription::host();
    assert_eq!(std::env::var("XIAO_TARGET_TRIPLE").unwrap(), target.triple);
    let required = |key: &str| std::env::var_os(key).expect(key);
    let tools = Toolchain::new(required("XIAO_CLANG"))
        .with_llvm_as(required("XIAO_LLVM_AS"))
        .with_llc(required("XIAO_LLC"))
        .with_runtime_library(required("XIAO_RUNTIME_LIBRARY"))
        .probe_native_static_libraries("rustc", &target)
        .unwrap()
        .probe_versions()
        .unwrap();
    let stamp = SystemTime::now().duration_since(UNIX_EPOCH).unwrap();
    let root = std::env::temp_dir().canonicalize().unwrap().join(format!(
        "xiao-26-native-module-imports-{}-{}",
        std::process::id(),
        stamp.as_nanos()
    ));
    for (name, source, golden) in cases() {
        let request = FrontendRequest::from_text(source);
        let frontend = FrontendCompiler::new()
            .compile(&request)
            .unwrap_or_else(|error| panic!("{name}: {error:?}"));
        for level in [OptimizationLevel::O0, OptimizationLevel::O3] {
            let vm_request = DriverRequest::new(request.clone())
                .with_capabilities(CAPABILITY_STDOUT)
                .unwrap()
                .with_optimization_level(level)
                .with_event_capacity(1024);
            let vm = FrontendVmDriver::new().run_artifact(&frontend, &vm_request);
            let exit = vm.exit_code().as_process_code();
            assert_eq!(exit, 0, "{name} {level:?}: {vm:?}");
            assert!(vm.report().is_none(), "{name} {level:?}: {vm:?}");
            let stdout = vm
                .as_executed()
                .unwrap()
                .events()
                .iter()
                .filter_map(|event| {
                    if let VmEvent::IntrinsicOutput { text } = event {
                        Some(text.as_str())
                    } else {
                        None
                    }
                })
                .collect::<String>();
            assert_eq!(stdout.as_bytes(), golden.as_bytes(), "{name} {level:?}");

            let task = root.join(format!("{name}-{level:?}"));
            fs::create_dir_all(&task).unwrap();
            let exe = task.join(format!("program{}", std::env::consts::EXE_SUFFIX));
            let build =
                NativeBuildRequest::new(request.clone(), target.clone(), tools.clone(), &exe)
                    .with_codegen_options(options(&target, level));
            FrontendNativeDriver::new()
                .build_artifact(&frontend, &build)
                .unwrap_or_else(|error| panic!("{name} {level:?}: {error:?}"));
            let output = Command::new(exe)
                .current_dir(&task)
                .env_clear()
                .output()
                .unwrap();
            assert_eq!(
                output.status.code(),
                Some(i32::from(exit)),
                "{name} {level:?}: {output:?}"
            );
            assert_eq!(output.stderr, b"", "{name} {level:?}: {output:?}");
            assert_eq!(output.stdout, stdout.as_bytes(), "{name} {level:?}");
        }
    }
    fs::remove_dir_all(root).unwrap();
}
