//! 25-1B-1：无标程序与 91fb71a4 基线逐字节比较。
use std::{fs, path::PathBuf};
use xiao_driver::{
    ArchiveBuildRequest, CancellationToken, FrontendCompiler, FrontendRequest, build_archive,
};
#[test]
/// 正常运行只能比较已冻结的基线字节，不提供重新捕获开关。
fn default_off_bytes_match_baseline() {
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../../../docs/DevDocs/assets/25-label-fhook/entry-20261215/b1-baseline");
    let platform_root = match std::env::consts::OS {
        "windows" => root.join("windows"),
        "linux" => root.join("posix"),
        "macos" => std::env::var_os("XIAO_25_MACOS_BASELINE_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| root.join("macos")),
        other => panic!("25 baseline unsupported platform: {other}"),
    };
    assert!(
        platform_root.is_dir(),
        "missing platform baseline: {}; macOS requires XIAO_25_MACOS_BASELINE_DIR captured from 91fb71a4",
        platform_root.display()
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
        let request = FrontendRequest::from_text(source);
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
            assert_eq!(fs::read(&path).unwrap(), data, "{name}.{extension}");
            if cfg!(target_os = "macos") {
                assert_eq!(
                    fs::read(platform_root.join(format!("{name}.{extension}"))).unwrap(),
                    data,
                    "macOS old/current {name}.{extension}"
                );
            }
        }
        // Cache keys include source paths; all POSIX hosts use this fixed fixture path.
        let project = if cfg!(unix) {
            PathBuf::from("/tmp/xiao-25-default-off-baseline").join(format!("{name}-project"))
        } else {
            root.join(format!("{name}-project"))
        };
        let fresh_cache = std::env::temp_dir().join(format!(
            "xiao-25-baseline-cache-{}-{name}",
            std::process::id()
        ));
        fs::create_dir_all(&project).unwrap();
        let input = project.join("main.xiao");
        fs::write(&input, source).unwrap();
        let mut request = ArchiveBuildRequest::new(&input);
        request.cache_root = Some(fresh_cache.clone());
        let archive = build_archive(&request, &CancellationToken::new()).unwrap();
        let data = fs::read(archive.output).unwrap();
        assert_eq!(
            fs::read(platform_root.join(format!("{name}.cache-index.pb"))).unwrap(),
            fs::read(fresh_cache.join("global.index.pb")).unwrap(),
            "{name} cache index"
        );
        let path = platform_root.join(format!("{name}.xar"));
        let original = fs::read(path).unwrap();
        assert_eq!(original, data, "{name}.xar");
        assert!(
            xiao_xar::run_archive(&original, xiao_xar::XarRunOptions::default())
                .unwrap()
                .result
                .is_success()
        );
        fs::remove_dir_all(&fresh_cache).unwrap();
    }
}
