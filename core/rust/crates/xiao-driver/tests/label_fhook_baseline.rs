//! 无标程序与 ABI 1.26 审查后追加的 25-1B-1 基线逐字节比较。
use std::{fs, path::PathBuf};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendRequest, build_archive,
};
#[test]
/// 正常运行只能比较已冻结的基线字节，不提供重新捕获开关。
fn default_off_bytes_match_baseline() {
    let evidence = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/DevDocs/assets/25-label-fhook");
    let root = evidence.join("entry-20261230/b1-baseline-abi126");
    let platform_root = match std::env::consts::OS {
        "windows" => root.join("windows"),
        "linux" => root.join("posix"),
        "macos" => std::env::var_os("XIAO_25_MACOS_BASELINE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("macos")),
        other => panic!("ABI 1.26 baseline unsupported platform: {other}"),
    };
    assert!(
        platform_root.is_dir(),
        "missing ABI 1.26 platform baseline at {} (macOS requires XIAO_25_MACOS_BASELINE_DIR captured from 43d7b8f6)",
        platform_root.display()
    );

    for name in ["plain", "table"] {
        let project_name = format!("{name}-project");
        let source = fs::read_to_string(root.join(&project_name).join("main.xiao")).unwrap();
        let request = FrontendRequest::from_text(source.as_str());
        let artifact = FrontendCompiler::new().compile(&request).unwrap();
        let tac = xiao_bytecode::lower_program(&artifact.ir);
        let bytes = xiao_bytecode::encode(&tac, xiao_bytecode::EncodeOptions::default())
            .unwrap()
            .bytes;
        let xiaoc =
            xiao_bytecode::encode_xiaoc(&tac, xiao_bytecode::XiaocMetadata::default()).unwrap();
        for (extension, data) in [
            ("ir.json", serde_json::to_vec(&artifact.ir).unwrap()),
            ("tac.txt", format!("{tac:?}").into_bytes()),
            ("bytecode", bytes),
            ("xiaoc", xiaoc),
        ] {
            let path = root.join(format!("{name}.{extension}"));
            assert_eq!(
                fs::read(&path).unwrap(),
                data,
                "ABI 1.26 baseline {name}.{extension}"
            );
            if cfg!(target_os = "macos") {
                assert_eq!(
                    fs::read(platform_root.join(format!("{name}.{extension}"))).unwrap(),
                    data,
                    "macOS ABI 1.26 baseline {name}.{extension}"
                );
            }
        }
        // Cache keys include source paths. Windows reads its original fixture in place.
        let input = if cfg!(unix) {
            let project = PathBuf::from("/tmp/xiao-25-default-off-baseline").join(&project_name);
            fs::create_dir_all(&project).unwrap();
            let input = project.join("main.xiao");
            fs::write(&input, &source).unwrap();
            input
        } else {
            let fixtures = std::env::var_os("XIAO_25_WINDOWS_BASELINE_FIXTURES")
                .map(PathBuf::from)
                .unwrap_or_else(|| evidence.join("entry-20261215/b1-baseline"));
            let input = fixtures.join(&project_name).join("main.xiao");
            assert_eq!(
                fs::read(&input).unwrap(),
                source.as_bytes(),
                "ABI 1.26 baseline {name} Windows fixture"
            );
            input
        };
        let scratch = std::env::temp_dir().join(format!(
            "xiao-25-baseline-cache-{}-{name}",
            std::process::id()
        ));
        fs::create_dir_all(&scratch).unwrap();
        let fresh_cache = scratch.join("cache");
        let mut request = ArchiveBuildRequest::new(&input);
        request.output = Some(scratch.join("main.xar"));
        request.cache_root = Some(fresh_cache.clone());
        let archive = build_archive(&request, &CancellationToken::new()).unwrap();
        let data = fs::read(archive.output).unwrap();
        assert_eq!(
            fs::read(platform_root.join(format!("{name}.cache-index.pb"))).unwrap(),
            fs::read(fresh_cache.join("global.index.pb")).unwrap(),
            "ABI 1.26 baseline {name} cache index"
        );
        let path = platform_root.join(format!("{name}.xar"));
        let original = fs::read(path).unwrap();
        assert_eq!(original, data, "ABI 1.26 baseline {name}.xar");
        assert!(
            xiao_xar::run_archive(&original, xiao_xar::XarRunOptions::default())
                .unwrap()
                .result
                .is_success()
        );
        fs::remove_dir_all(&scratch).unwrap();
    }
}
