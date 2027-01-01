//! 归档静态组件的符号归类与缺失拒绝回归。

use super::components_for_symbols;
use super::tests::{pe_fixture, verify_fixture};
use crate::{ArtifactVerification, TargetDescription};

#[test]
/// 归档符号归入 archive 组件；声明的静态组件缺失时拒绝。
fn archive_runtime_symbols_map_and_missing_component_is_rejected() {
    let symbols: Vec<String> = [
        "list_bytes",
        "read_bytes",
        "write_bytes",
        "list_file",
        "extract_file",
        "write_file",
    ]
    .map(|name| format!("xiao_runtime_archive_{name}"))
    .to_vec();
    assert_eq!(components_for_symbols(&symbols), vec!["archive"]);
    let bytes = pe_fixture(&["xiao_runtime_archive_list_bytes"]);
    let target = TargetDescription::windows_x86_64();
    let ok = verify_fixture("pe-archive", &bytes, &target, &["archive"], false).unwrap();
    assert_eq!(ok.observed_components, vec!["archive"]);
    assert_eq!(ok.verification, ArtifactVerification::Complete);
    let missing = verify_fixture(
        "pe-archive-missing",
        &bytes,
        &target,
        &["archive", "containers"],
        false,
    )
    .expect_err("缺少声明的静态组件必须拒绝");
    assert!(
        missing
            .to_string()
            .contains("未观察到 IR 层登记的 Runtime 组件：containers")
    );
}
