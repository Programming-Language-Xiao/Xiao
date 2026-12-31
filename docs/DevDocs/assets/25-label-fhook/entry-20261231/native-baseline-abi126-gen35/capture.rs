//! Capture-only harness for the generator 35 integration commit 7cf6c12f.
use std::{fs, path::PathBuf};
use xiao_codegen_llvm::{
    BuildRequest, CodegenOptions, NativeBuild, NativeRun, TargetDescription, Toolchain,
};
use xiao_driver::{FrontendCompiler, FrontendRequest};

#[test]
fn capture_native_abi126() {
    assert_eq!(xiao_runtime_abi::ABI_ENCODED_VERSION, 0x0001_001a);
    let out = PathBuf::from(std::env::var_os("XIAO_25_NATIVE_CAPTURE_DIR").unwrap());
    fs::create_dir(&out).expect("native capture requires a new output directory");
    let target = TargetDescription::host();
    let toolchain = Toolchain::new(std::env::var_os("XIAO_CLANG").unwrap())
        .with_llvm_as(std::env::var_os("XIAO_LLVM_AS").unwrap())
        .with_llc(std::env::var_os("XIAO_LLC").unwrap())
        .with_runtime_library(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap())
        .probe_native_static_libraries(
            std::env::var_os("RUSTC").unwrap_or_else(|| "rustc".into()),
            &target,
        )
        .unwrap();
    for (name, source, expected) in [
        (
            "scalar",
            "def f(int n) -> int\n    return n + 1\nprint(f(2))\n",
            "3\n",
        ),
        (
            "table",
            "[T]\n    def f(self) -> int\n        return 7\nprint(T.f())\n",
            "7\n",
        ),
    ] {
        let ir = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap()
            .ir;
        let extension = if cfg!(windows) { "exe" } else { "bin" };
        let build = NativeBuild::new()
            .build(
                &BuildRequest::new(
                    ir,
                    target.clone(),
                    toolchain.clone(),
                    out.join(format!("{name}.{extension}")),
                )
                .with_options(CodegenOptions::for_target(target.clone())),
            )
            .unwrap();
        let result = NativeRun::new(&build).run().unwrap();
        assert_eq!(result.status, Some(0), "{name}: {result:?}");
        assert_eq!(result.stdout, expected, "{name}");
        assert!(result.stderr.is_empty(), "{name}: {result:?}");
        println!("captured {name}: {result:?}");
        fs::write(out.join(format!("{name}.ll")), &build.module.text).unwrap();
        fs::write(
            out.join(format!("{name}.identity")),
            format!(
                "{}\n{:?}\n{:?}",
                build.module.codegen_fingerprint,
                build.native_metadata,
                build.toolchain_fingerprint
            ),
        )
        .unwrap();
    }
}
