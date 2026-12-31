//! Standalone baseline capture in an isolated git archive.
use std::{fs, path::PathBuf};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendRequest, build_archive,
};

#[test]
fn capture_abi_baseline() {
    let out = PathBuf::from(std::env::var_os("XIAO_ABI126_CAPTURE_OUT").unwrap());
    fs::create_dir_all(&out).unwrap();
    assert!(
        fs::read_dir(&out).unwrap().next().is_none(),
        "capture requires an empty output directory"
    );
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
        let project = if cfg!(windows) {
            PathBuf::from(std::env::var_os("XIAO_ABI126_WINDOWS_FIXTURES").unwrap())
        } else {
            PathBuf::from("/tmp/xiao-25-default-off-baseline")
        }
        .join(format!("{name}-project"));
        let input = project.join("main.xiao");
        if cfg!(windows) {
            assert_eq!(fs::read(&input).unwrap(), source.as_bytes());
        } else {
            fs::create_dir_all(&project).unwrap();
            fs::write(&input, source).unwrap();
        }
        let cache = out.join(format!("capture-cache-{name}"));
        let mut request = ArchiveBuildRequest::new(input);
        request.cache_root = Some(cache.clone());
        request.output = Some(out.join(format!("{name}.xar")));
        let archive = build_archive(&request, &CancellationToken::new()).unwrap();
        let bytes = fs::read(&archive.output).unwrap();
        assert!(
            xiao_xar::run_archive(&bytes, xiao_xar::XarRunOptions::default())
                .unwrap()
                .result
                .is_success()
        );
        fs::copy(
            cache.join("global.index.pb"),
            out.join(format!("{name}.cache-index.pb")),
        )
        .unwrap();
    }
}
