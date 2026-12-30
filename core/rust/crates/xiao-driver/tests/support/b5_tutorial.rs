//! 从 UseDocs 提取 B5 示例，核对冻结字节并构造两种导入。

use std::fs;
use std::path::{Path, PathBuf};

use serde_json::Value;
use xiao_intrinsics::CAPABILITY_STDOUT;

use crate::tutorial_execution::Tutorial;
pub(super) use crate::tutorial_execution::{file_identity, write_json};

/// 当前精确入口的证据目录。
pub(super) fn evidence_root() -> Option<PathBuf> {
    std::env::var_os("XIAO_B5_TUTORIAL_EVIDENCE").map(PathBuf::from)
}

/// 读取指定标记后的唯一围栏，保留其中所有字节。
fn block<'a>(page: &'a str, marker: &str, language: &str) -> &'a str {
    let start = format!("<!-- {marker} -->\n```{language}\n");
    assert_eq!(page.matches(&start).count(), 1, "{marker}");
    let (_, rest) = page.split_once(&start).unwrap();
    let (contents, _) = rest.split_once("\n```\n").expect("缺少结束围栏");
    &rest[..contents.len() + 1]
}

/// 核对页面、正式夹具与 B5-0 冻结原件。
fn check_bytes(repo: &Path, freeze: &Path, case: &Value, kind: &str, actual: &[u8]) {
    let frozen = fs::read(freeze.join(case[kind].as_str().unwrap())).unwrap();
    let installed = fs::read(repo.join(case[format!("install_{kind}")].as_str().unwrap())).unwrap();
    assert_eq!(installed, frozen, "{kind}: 正式夹具与冻结原件不符");
    assert_eq!(actual, frozen, "{kind}: 页面与冻结原件不符");
}

impl Tutorial {
    /// 归约示例未进入 B5-0 冻结清单，单独对账源码与输出，不替换原教程。
    pub(super) fn statistics_reductions() -> Self {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(4)
            .unwrap();
        let page = fs::read_to_string(repo.join("docs/UseDocs/library/statistics.md")).unwrap();
        let fixtures = repo.join("tests/fixtures/docs/statistics");
        let source = block(&page, "statistics-reductions-example", "xiao");
        let golden = block(&page, "statistics-reductions-stdout", "text").as_bytes();
        assert_eq!(
            source,
            fs::read_to_string(fixtures.join("reductions.xiao")).unwrap()
        );
        assert_eq!(
            golden,
            fs::read(fixtures.join("reductions.stdout")).unwrap()
        );
        let swapped = source.replacen("import std.statistics ", "import stdlib.statistics ", 1);
        assert_ne!(source, swapped);
        Self {
            sources: [("as-written", source.to_owned()), ("swapped", swapped)],
            modules: vec!["stdlib.statistics".into()],
            golden: golden.to_vec(),
            capabilities: CAPABILITY_STDOUT,
        }
    }

    /// 从指定页面取出全文，另一变体只替换冻结清单所列的导入路径。
    pub(super) fn load(module: &str, test: &str, backend: &str) -> Self {
        let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(4)
            .unwrap();
        let freeze = repo.join("docs/DevDocs/assets/20o-b5/entry-20261202-b5-0");
        let manifest: Value =
            serde_json::from_slice(&fs::read(freeze.join("tutorials.json")).unwrap()).unwrap();
        let canonical = format!("stdlib.{module}");
        let case = manifest["examples"]
            .as_array()
            .unwrap()
            .iter()
            .find(|case| case["module"] == canonical)
            .unwrap();
        assert_eq!(case[format!("{backend}_exact")], test);
        assert_eq!(manifest["exit_code"], 0);
        assert_eq!(manifest["stderr_utf8"], "");

        let page =
            fs::read_to_string(repo.join(format!("docs/UseDocs/library/{module}.md"))).unwrap();
        let source = block(&page, "b5-executable-example", "xiao");
        let golden = block(&page, "b5-expected-stdout", "text").as_bytes();
        check_bytes(repo, &freeze, case, "source", source.as_bytes());
        check_bytes(repo, &freeze, case, "stdout", golden);
        let short = case["imports"]["std"].as_array().unwrap();
        let full = case["imports"]["stdlib"].as_array().unwrap();
        assert_eq!(case["native_profiles"], serde_json::json!(["O0", "O3"]));
        assert_eq!(short.len(), full.len());
        let mut swapped = source.to_owned();
        let mut modules = Vec::new();
        for (short, full) in short.iter().zip(full) {
            let (short, full) = (short.as_str().unwrap(), full.as_str().unwrap());
            let (short_import, full_import) =
                (format!("import {short} as "), format!("import {full} as "));
            assert_eq!(
                source
                    .lines()
                    .filter(|line| line.starts_with(&short_import))
                    .count(),
                1
            );
            swapped = swapped.replacen(&short_import, &full_import, 1);
            modules.push(full.to_owned());
        }
        Self {
            sources: [("as-written", source.to_owned()), ("swapped", swapped)],
            modules,
            golden: golden.to_vec(),
            capabilities: CAPABILITY_STDOUT,
        }
    }
}
