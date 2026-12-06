//! B6 三模块的语言承载、归档与原生产物。

use std::{fs, time::Duration};

use serde_json::Value;
use xiao_driver::{CancellationToken, DriverRequest, FrontendVmDriver, RunControl};

#[path = "support/value_slot_carrier.rs"]
mod carrier;
use carrier::*;

#[path = "20o_b6_carrier/isolation.rs"]
mod isolation;
#[path = "support/value_slot_carrier_products.rs"]
mod products;
#[path = "20o_b6_carrier/types.rs"]
mod types;

/// 同一份断言样本覆盖 12 个新增入口和 B1 格式化。
const SOURCE: &str = include_str!("20o_b6_carrier/tools.xiao");
/// 样本中的规范模块及其加载顺序。
const MODULES: [&str; 3] = ["stdlib.regex", "stdlib.compression", "stdlib.fmt"];
/// 回执与隔离进程使用的批次身份。
const BATCH: &str = "B6C";

/// 冻结 JSON、IR 包装、两种 TAC 编码、静态拒绝和官方模块隔离。
#[test]
fn carrier_types_ir_tac() {
    isolated(BATCH, "carrier_types_ir_tac", |root| {
        types::check();
        isolation::check(root);
        println!("{BATCH} 12 项冻结签名、编号、双宽度 TAC 和双导入隔离通过");
    });
}

/// 冷写、热命中及独立回放两类便携产物。
#[test]
fn carrier_replays_xiaoc_and_xar() {
    isolated(BATCH, "carrier_replays_xiaoc_and_xar", products::replay);
}

/// 验证能力 0、未捕获错误和根取消优先级，受控失败后重新运行。
#[test]
fn carrier_capabilities_and_run_control() {
    isolated(BATCH, "carrier_capabilities_and_run_control", |root| {
        for (name, body, code) in [
            (
                "regex-pattern",
                "rx.compile(\"[\")",
                "REGEX_INVALID_PATTERN",
            ),
            (
                "regex-replacement",
                "rx.replace_all(rx.compile(\"a\"), \"b\", \"$\")",
                "REGEX_INVALID_REPLACEMENT",
            ),
            (
                "compression-level",
                "codec.gzip_compress([], 10)",
                "COMPRESSION_INVALID_LEVEL",
            ),
            (
                "compression-byte",
                "codec.zlib_compress([-1], 0)",
                "COMPRESSION_INVALID_BYTE",
            ),
            (
                "fmt-template",
                "fmt.format_text(\"{0}\", \"text\")",
                "FMT_INVALID_TEMPLATE",
            ),
            (
                "fmt-spec",
                "fmt.format_float(\"{:.18f}\", 1.0)",
                "FMT_INVALID_SPEC",
            ),
            (
                "fmt-width",
                "fmt.format_integer(\"{:65537d}\", 1)",
                "FMT_LIMIT_EXCEEDED",
            ),
        ] {
            let source = format!(
                "import std.regex as rx\nimport stdlib.compression as codec\nimport std.fmt as fmt\n{body}\n"
            );
            let result = run_source(&source, None, 0);
            assert_eq!(result["exit_code"], 3, "{result}");
            assert_eq!(result["report"]["code"], code, "{result}");
            write_json(&root.join(format!("{name}.json")), &result);
        }
        let path = root.join("main.xiao");
        fs::write(&path, SOURCE).unwrap();
        let run = |control| {
            FrontendVmDriver::new().run(
                &DriverRequest::new(request(&path))
                    .with_capabilities(0)
                    .unwrap()
                    .with_control(control),
            )
        };
        let cancelled = CancellationToken::new();
        cancelled.cancel();
        let deadline = RunControl::new().with_timeout(Duration::ZERO);
        for (control, code) in [
            (
                deadline.clone().with_cancellation(cancelled),
                "X09-DRIVER-001",
            ),
            (deadline, "X09-DRIVER-002"),
        ] {
            let result = run(control);
            assert_eq!(result.code(), Some(code));
            assert_eq!(result.exit_code().as_process_code(), 2);
            assert!(result.as_executed().is_none());
        }
        assert!(run(RunControl::new()).is_success());
        println!("{BATCH} 零能力、三模块错误类别、取消优先及重试通过");
    });
}

/// 列出 O0/O3 真实链接的 12 个入口，并经生产验证器复查映像。
#[test]
#[ignore = "需要显式 LLVM 工具链与本批发布 Runtime"]
fn carrier_native_matches_vm() {
    isolated(BATCH, "carrier_native_matches_vm", |root| {
        products::native(root);
        let freeze: Value = serde_json::from_str(types::FREEZE).unwrap();
        for (label, _) in sources() {
            for level in [0, 3] {
                let path = root.join(label).join(format!("o{level}-verification.json"));
                let receipt: Value = serde_json::from_slice(&fs::read(path).unwrap()).unwrap();
                let symbols = receipt["symbols"].as_array().unwrap();
                for module in freeze["modules"].as_array().unwrap() {
                    for function in module["functions"].as_array().unwrap() {
                        assert!(symbols.contains(&function["c_symbol"]), "{receipt}");
                    }
                }
            }
        }
    });
}

/// 对调所有短写和全写，覆盖两种导入方向。
fn sources() -> [(&'static str, String); 2] {
    [
        ("short", SOURCE.to_owned()),
        (
            "full",
            SOURCE
                .replace("stdlib.", "%full%.")
                .replace("std.", "stdlib.")
                .replace("%full%.", "std."),
        ),
    ]
}
