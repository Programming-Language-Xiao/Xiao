//! Test-only capture harness injected into a clean 91fb71a4 archive.
use std::{fs, path::PathBuf};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendRequest, build_archive,
};

#[test]
fn capture_old_baseline() {
    let out = PathBuf::from(std::env::var_os("XIAO_25_MACOS_BASELINE_DIR").unwrap());
    fs::create_dir_all(&out).unwrap();
    for (name, source) in [
        (
            "plain",
            "def f(int x) -> int\n    return x + 1\nprint(f(2))\n",
        ),
        (
            "table",
            "[T]\n    def f(self) -> int\n        return 7\nprint(T.f())\n",
        ),
    ] {
        let artifact = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap();
        let tac = xiao_bytecode::lower_program(&artifact.ir);
        for (ext, bytes) in [
            ("ir.json", serde_json::to_vec(&artifact.ir).unwrap()),
            ("tac.txt", format!("{tac:?}").into_bytes()),
            (
                "bytecode",
                xiao_bytecode::encode(&tac, xiao_bytecode::EncodeOptions::default())
                    .unwrap()
                    .bytes,
            ),
            (
                "xiaoc",
                xiao_bytecode::encode_xiaoc(&tac, xiao_bytecode::XiaocMetadata::default()).unwrap(),
            ),
        ] {
            fs::write(out.join(format!("{name}.{ext}")), bytes).unwrap();
        }
        let project =
            PathBuf::from("/tmp/xiao-25-default-off-baseline").join(format!("{name}-project"));
        fs::create_dir_all(&project).unwrap();
        let input = project.join("main.xiao");
        fs::write(&input, source).unwrap();
        let cache = out.join(format!("capture-cache-{name}"));
        assert!(!cache.exists(), "capture requires a fresh output directory");
        let mut request = ArchiveBuildRequest::new(input);
        request.cache_root = Some(cache.clone());
        let archive = build_archive(&request, &CancellationToken::new()).unwrap();
        fs::copy(archive.output, out.join(format!("{name}.xar"))).unwrap();
        fs::copy(
            cache.join("global.index.pb"),
            out.join(format!("{name}.cache-index.pb")),
        )
        .unwrap();
    }
}

#[test]
#[ignore = "requires explicit native toolchain"]
fn capture_old_native() {
    use xiao_codegen_llvm::{
        BuildRequest, CodegenOptions, NativeBuild, TargetDescription, Toolchain,
    };
    let out = PathBuf::from(std::env::var_os("XIAO_25_MACOS_NATIVE_BASELINE_DIR").unwrap());
    fs::create_dir_all(&out).unwrap();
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
        let ir = FrontendCompiler::new()
            .compile(&FrontendRequest::from_text(source))
            .unwrap()
            .ir;
        let toolchain = Toolchain::new(std::env::var_os("XIAO_CLANG").unwrap())
            .with_llvm_as(std::env::var_os("XIAO_LLVM_AS").unwrap())
            .with_llc(std::env::var_os("XIAO_LLC").unwrap())
            .with_runtime_library(std::env::var_os("XIAO_RUNTIME_LIBRARY").unwrap())
            .probe_native_static_libraries("rustc", &TargetDescription::host())
            .unwrap();
        let build = NativeBuild::new()
            .build(
                &BuildRequest::new(
                    ir,
                    TargetDescription::host(),
                    toolchain,
                    out.join(format!("{name}.bin")),
                )
                .with_options(CodegenOptions::for_target(TargetDescription::host())),
            )
            .unwrap();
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
