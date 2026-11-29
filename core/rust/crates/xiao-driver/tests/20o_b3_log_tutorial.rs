//! B3-5D 冻结 log 教程的生产 VM 和原生精确入口。

use std::fs;

use xiao_artifacts::Digest256;
use xiao_driver::{DriverRequest, FrontendNativeDriver, FrontendRequest, FrontendVmDriver};
use xiao_intrinsics::{CAPABILITY_CLOCK, CAPABILITY_STDOUT};
use xiao_runtime::time::TimeContext;
use xiao_vm::VmEvent;

/// 原生构建、输出捕获与产物验证。
#[path = "support/b3_log_native.rs"]
mod native;

/// B3-0E 源码，使用 std.log 导入。
const SOURCE: &str = include_str!("../../../../../tests/fixtures/docs/log/tutorial.xiao");
/// 注入两个后端的合成墙钟。
const INPUT: &str = include_str!("../../../../../tests/fixtures/docs/log/tutorial.input.json");
/// 独立的 UTF-8/LF 黄金输出。
const GOLDEN: &[u8] = include_bytes!("../../../../../tests/fixtures/docs/log/tutorial.stdout");
/// clock 和 stdout 的联合能力掩码。
const MASK: u64 = CAPABILITY_CLOCK | CAPABILITY_STDOUT;

/// 复核冻结字节并仅修改第一条模块导入。
fn fixtures() -> (i64, [(&'static str, String); 2]) {
    let alias = SOURCE.replacen("from std.log import ", "from stdlib.log import ", 1);
    for (bytes, size, sha256) in [
        (
            SOURCE.as_bytes(),
            264,
            "d7ec578f5f0177355a04f054831a5d1aac1b7ab0c24757e05f494992eedf5a8b",
        ),
        (
            INPUT.as_bytes(),
            41,
            "30cf24e7a51b3e75a7ccda7f6448818dcbd4acb0b84e939e9e7083eeb019f129",
        ),
        (
            GOLDEN,
            103,
            "267d7726181b9bd4d38d57e4edd26f853ba09ed8aa400db46b589b3c73c27146",
        ),
        (
            alias.as_bytes(),
            267,
            "8e8097c106c0719b7cc568e6afc09c40c3dae0facc539a8f596dae6a02f01195",
        ),
    ] {
        assert_eq!(bytes.len(), size);
        assert_eq!(Digest256::of_bytes(bytes).as_hex(), sha256);
        assert!(std::str::from_utf8(bytes).is_ok());
        assert!(!bytes.contains(&b'\r') && bytes.ends_with(b"\n"));
    }
    let input: serde_json::Value = serde_json::from_str(INPUT).unwrap();
    let wall = input["wall_clock_unix_ms"].as_i64().unwrap();
    assert_eq!(wall, 946_684_800_000);
    assert_eq!(MASK, 0x22);
    (wall, [("std", SOURCE.to_owned()), ("stdlib", alias)])
}

/// 两条导入经生产 VM 捕获，断言退出码、诊断和黄金字节。
#[test]
fn log_tutorial_matches_vm_golden() {
    let (wall, sources) = fixtures();
    let root = std::env::var_os("XIAO_B3_LOG_TEST_ROOT").map(|_| native::case_dir("vm"));
    for (alias, source) in sources {
        let request = DriverRequest::new(FrontendRequest::from_text(&source))
            .with_capabilities(MASK)
            .unwrap();
        let result =
            TimeContext::fixed(wall, 0).with_vm_clock(|| FrontendVmDriver::new().run(&request));
        let exit = result.exit_code().as_process_code();
        assert_eq!(exit, 0, "{alias}: {result:?}");
        let execution = result.as_executed().unwrap();
        assert!(execution.report().is_none());
        let events = execution.events();
        assert!(events.iter().any(|event| matches!(
            event,
            VmEvent::ModuleLoaded { module } if module == "stdlib.log"
        )));
        let stdout: String = events
            .iter()
            .filter_map(|event| match event {
                VmEvent::IntrinsicOutput { text } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        if let Some(root) = &root {
            fs::write(root.join(format!("{alias}.xiao")), &source).unwrap();
            fs::write(root.join(format!("{alias}.stdout")), &stdout).unwrap();
        }
        assert_eq!(stdout.as_bytes(), GOLDEN, "{alias}");
        println!("log VM {alias}.log → stdlib.log，退出 {exit}，{stdout:?}");
    }
}

/// 两条导入各在 O0/O3 链接固定 Runtime，并在两组时区设置下捕获输出。
#[test]
#[ignore = "需要显式 LLVM 工具链和启用 test-failpoints 的固定时钟 Runtime"]
fn log_tutorial_matches_native_golden() {
    let (wall, sources) = fixtures();
    let root = native::case_dir("tutorial");
    let driver = FrontendNativeDriver::new();
    for (alias, source) in sources {
        for level in [0, 3] {
            let name = format!("{alias}-o{level}");
            let task = root.join(&name);
            fs::create_dir(&task).unwrap();
            let build = native::request(&task, &name, &source, MASK, level, true);
            let result = driver
                .build(&build)
                .unwrap_or_else(|error| panic!("{name}: {error}"));
            assert!(
                result
                    .frontend
                    .ir()
                    .modules
                    .iter()
                    .any(|module| module.name == "stdlib.log")
            );
            let artifact = result.native;
            for (timezone, label) in [("UTC0", ""), ("JST-9", "jst.")] {
                let trace = task.join(format!("{name}.{label}release.tsv"));
                let output = native::run_captured(&artifact, &trace, label, Some(wall), timezone);
                assert_eq!(
                    output.status.code(),
                    Some(0),
                    "{name} {timezone}: {output:?}"
                );
                assert_eq!(output.stdout, GOLDEN, "{name} {timezone}");
                assert!(output.stderr.is_empty(), "{name} {timezone}: {output:?}");
                native::assert_released(&trace);
                println!(
                    "log 原生 {name} TZ={timezone} 退出 0，stdout {} 字节，stderr 0 字节",
                    output.stdout.len()
                );
            }
            native::record(&build, &artifact, Some(0));
        }
    }
}
