//! 无标程序的生成器 35 冻结字节与生成器 34 归档回放回归。
use std::{fs, path::PathBuf};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendRequest, build_archive,
};
#[test]
/// 正常运行只能比较已冻结的基线字节，不提供重新捕获开关。
fn default_off_bytes_match_baseline() {
    let evidence = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/DevDocs/assets/25-label-fhook");
    let root = evidence.join("entry-20261231/b1-baseline-gen35");
    let platform_root = match std::env::consts::OS {
        "windows" => root.join("windows"),
        "linux" => root.join("posix"),
        "macos" => std::env::var_os("XIAO_25_MACOS_BASELINE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("macos")),
        other => panic!("generator 35 baseline unsupported platform: {other}"),
    };
    assert!(
        platform_root.is_dir(),
        "missing generator 35 platform baseline at {} (macOS requires its frozen generator 35 files in XIAO_25_MACOS_BASELINE_DIR)",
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
                "generator 35 baseline {name}.{extension}"
            );
            if cfg!(target_os = "macos") {
                assert_eq!(
                    fs::read(platform_root.join(format!("{name}.{extension}"))).unwrap(),
                    data,
                    "macOS ABI 1.26 baseline generator 35 {name}.{extension}"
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
            let fixture_root = std::env::var_os("XIAO_25_WINDOWS_BASELINE_FIXTURES")
                .map(PathBuf::from)
                .unwrap_or_else(|| evidence.join("entry-20261215/b1-baseline"));
            let input = fixture_root.join(&project_name).join("main.xiao");
            assert_eq!(
                fs::read(&input).unwrap(),
                source.as_bytes(),
                "generator 35 baseline {name} Windows fixture"
            );
            input
        };
        let scratch = std::env::temp_dir().join(format!(
            "xiao-25-baseline-cache-{}-{name}",
            std::process::id()
        ));
        fs::create_dir(&scratch).unwrap();
        let fresh_cache = scratch.join("cache");
        let mut request = ArchiveBuildRequest::new(&input);
        request.output = Some(scratch.join("main.xar"));
        request.cache_root = Some(fresh_cache.clone());
        let archive = build_archive(&request, &CancellationToken::new()).unwrap();
        let data = fs::read(archive.output).unwrap();
        assert_eq!(
            fs::read(platform_root.join(format!("{name}.cache-index.pb"))).unwrap(),
            fs::read(fresh_cache.join("global.index.pb")).unwrap(),
            "generator 35 baseline {name} cache index for {}",
            input.display()
        );
        let path = platform_root.join(format!("{name}.xar"));
        let original = fs::read(path).unwrap();
        assert_eq!(original, data, "generator 35 baseline {name}.xar");
        assert_eq!(
            xiao_xar::decode_xar(&original)
                .unwrap()
                .index()
                .generator_version,
            Some(35)
        );
        assert!(
            xiao_xar::run_archive(&original, xiao_xar::XarRunOptions::default())
                .unwrap()
                .result
                .is_success()
        );
        fs::remove_dir_all(&scratch).unwrap();
    }
}

#[test]
/// 既有生成器 34 的无标归档仍能按原字节回放。
fn generator_34_archives_still_replay() {
    let frozen = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/DevDocs/assets/25-label-fhook/entry-20261230/b1-baseline-abi126");
    for platform in ["windows", "posix"] {
        for name in ["plain", "table"] {
            let path = frozen.join(platform).join(format!("{name}.xar"));
            let bytes = fs::read(&path).unwrap();
            assert_eq!(
                xiao_xar::decode_xar(&bytes)
                    .unwrap()
                    .index()
                    .generator_version,
                Some(34)
            );
            assert!(
                xiao_xar::run_archive(&bytes, xiao_xar::XarRunOptions::default())
                    .unwrap()
                    .result
                    .is_success(),
                "generator 34 replay {}",
                path.display()
            );
        }
    }
}
