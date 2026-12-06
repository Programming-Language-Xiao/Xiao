//! 从 C 批封存的原生产物直接运行新的宿主故障场景。

use super::write_json;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output, Stdio};
use std::time::Instant;
use xiao_artifacts::Digest256;
use xiao_codegen_llvm::NativeRun;
use xiao_runtime_abi::{NATIVE_ENVIRONMENT_NONCE_ENV, NATIVE_ENVIRONMENT_STDIN_PREFIX};

/// 由 C 批封存程序生成的逐件产品清单。
const SEALED: &str = include_str!(
    "../../../../../../docs/DevDocs/assets/20o-b3/entry-20261130-b3-6/logs/c/native-products.json"
);
/// C 批环境教程读取的合成环境键。
const HOST_ENV: &str = "XIAO_B3_TUTORIAL_VALUE";
/// 独占测试进程用于启动协议的合成握手值。
const NONCE: &str = "0123456789abcdef0123456789abcdef";
/// 原生释放事件的输出路径变量。
const TRACE_ENV: &str = "XIAO_RUNTIME_RELEASE_TRACE_PATH";

/// 已校验摘要的可执行文件、生成文本和产品回执。
struct Product {
    binary: PathBuf,
    llvm: String,
    receipt: Value,
}

impl Product {
    /// 按优化档绑定原生文件、Runtime、生成器和链接映射。
    fn sealed(base: &Path, case: &str, mode: &str, level: u8) -> Self {
        let directory = base.join(case).join(format!("{mode}-o{level}"));
        let binary = directory.join(format!("carrier{}", std::env::consts::EXE_SUFFIX));
        let receipt: Value =
            serde_json::from_slice(&fs::read(directory.join("verification.json")).unwrap())
                .unwrap();
        let source = fs::read_to_string(base.join(case).join("main.xiao")).unwrap();
        let llvm = fs::read_to_string(directory.join("carrier.ll")).unwrap();
        let seal: Value = serde_json::from_str(SEALED).unwrap();
        let row = seal[std::env::consts::OS]
            .as_array()
            .unwrap()
            .iter()
            .find(|item| {
                item["case"] == case
                    && item["optimization"] == level
                    && item["runtime_mode"] == mode
            })
            .unwrap();
        let digest = |bytes: &[u8]| Digest256::of_bytes(bytes).as_hex();
        assert_eq!(receipt["verification"], "complete");
        assert_eq!(receipt["declared"], receipt["observed"]);
        assert_eq!(receipt["declared"], row["declared"]);
        assert_eq!(receipt["unclassified"], json!([]));
        assert_eq!(receipt["generator"], 28);
        assert_eq!(receipt["runtime_abi"], 0x0001_0014);
        assert_eq!(receipt["stdlib_interface"], 1);
        assert_eq!(receipt["runtime"], row["runtime"]);
        assert_eq!(
            receipt["toolchain_fingerprint"],
            row["toolchain_fingerprint"]
        );
        assert_eq!(receipt["binary"]["sha256"], row["binary"]);
        assert_eq!(
            receipt["binary"]["sha256"],
            digest(&fs::read(&binary).unwrap())
        );
        assert_eq!(receipt["source"]["sha256"], digest(source.as_bytes()));
        assert_eq!(receipt["llvm"]["sha256"], row["llvm"]);
        assert_eq!(receipt["llvm"]["sha256"], digest(llvm.as_bytes()));
        if cfg!(windows) {
            assert_eq!(receipt["object_format"], "coff");
            let map = fs::read(directory.join("carrier.exe.map")).unwrap();
            assert_eq!(receipt["map"], row["map"]);
            assert_eq!(receipt["map"]["sha256"], digest(&map));
            assert_eq!(receipt["map"]["artifact_sha256"], row["binary"]);
        }
        Self {
            binary,
            llvm,
            receipt,
        }
    }

    /// 为已有产品准备隔离的 cwd、环境和释放记录。
    fn run(&self, root: &Path, case: &str, level: u8) -> Probe {
        let directory = root.join(format!("{case}-o{level}"));
        fs::create_dir_all(directory.join("demo")).unwrap();
        write_json(&directory.join("product.json"), &self.receipt);
        let mut command = Command::new(&self.binary);
        command
            .current_dir(&directory)
            .env_clear()
            .env(HOST_ENV, "host")
            .env("XIAO_B3_CARRIER_VALUE", "外部-D")
            .env("XIAO_TEST_TIME_WALL_CLOCK_UNIX_MS", "0")
            .env("XIAO_TEST_TIME_MONOTONIC_NS", "0")
            .env(TRACE_ENV, directory.join("release.tsv"));
        Probe { directory, command }
    }
}

/// 核对原生诊断保留的标准库帧和 intrinsic span。
fn assert_call(stderr: &[u8], code: &str, module: &str, function: &str, call: &str) {
    let path = super::super::repository().join(format!("stdlib/{module}.xiao"));
    let source = fs::read_to_string(path).unwrap();
    let start = source.find(call).unwrap();
    let end = start + call.len();
    let stderr = std::str::from_utf8(stderr).unwrap();
    assert!(stderr.contains(&format!("code={code} ")), "{stderr}");
    assert!(
        stderr.contains(&format!("at stdlib.{module}::{function} (User)")),
        "{stderr}"
    );
    assert!(
        stderr.contains(&format!("span={start}..{end}")),
        "{call} {start}..{end}: {stderr}"
    );
}

/// 一份独占进程命令及原始输出目录。
struct Probe {
    directory: PathBuf,
    command: Command,
}

impl Probe {
    /// 保存实际进程参数、退出状态、输出和文件。
    fn record(&self, output: &Output) {
        fs::write(self.directory.join("stdout"), &output.stdout).unwrap();
        fs::write(self.directory.join("stderr"), &output.stderr).unwrap();
        let files: BTreeMap<_, _> = fs::read_dir(self.directory.join("demo"))
            .unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (
                    entry.file_name().into_string().unwrap(),
                    fs::read_to_string(entry.path()).unwrap(),
                )
            })
            .collect();
        write_json(
            &self.directory.join("run.json"),
            &json!({
                "program": self.command.get_program().to_str().unwrap(), "cwd": self.directory,
                "argv": self.command.get_args().map(|arg| arg.to_str().unwrap()).collect::<Vec<_>>(),
                "environment": self.command.get_envs().map(|(key, value)| (key.to_str().unwrap(), value.and_then(|value| value.to_str()))).collect::<BTreeMap<_, _>>(),
                "exit": output.status.code(), "files": files,
            }),
        );
    }

    /// 检查启动失败发生在输出、文件和释放记录生成前。
    fn expect_entry_rejection(&mut self, code: &str, stdin: Option<&[u8]>) {
        let output = match stdin {
            Some(payload) => {
                self.command
                    .arg(format!("{NATIVE_ENVIRONMENT_STDIN_PREFIX}{NONCE}"))
                    .env(NATIVE_ENVIRONMENT_NONCE_ENV, NONCE)
                    .stdin(Stdio::piped())
                    .stdout(Stdio::piped())
                    .stderr(Stdio::piped());
                fs::write(self.directory.join("stdin"), payload).unwrap();
                let mut process = self.command.spawn().unwrap();
                process.stdin.take().unwrap().write_all(payload).unwrap();
                process.wait_with_output().unwrap()
            }
            None => self.command.output().unwrap(),
        };
        self.record(&output);
        assert_eq!(output.status.code(), Some(2), "{output:?}");
        assert!(
            std::str::from_utf8(&output.stderr)
                .unwrap()
                .starts_with(code),
            "{output:?}"
        );
        assert!(output.stdout.is_empty());
        assert!(!self.directory.join("release.tsv").exists());
        assert!(
            fs::read_dir(self.directory.join("demo"))
                .unwrap()
                .next()
                .is_none()
        );
    }

    /// 核对原生释放记录的连续序号和对象身份。
    fn releases(&self) -> String {
        let trace = fs::read_to_string(self.directory.join("release.tsv")).unwrap();
        assert!(!trace.is_empty());
        for (index, event) in trace.lines().enumerate() {
            let parts: Vec<_> = event.split('\t').collect();
            assert_eq!(parts.len(), 3, "{event}");
            assert_eq!(parts[0].parse::<usize>().unwrap(), index, "{event}");
            assert!(parts[1].parse::<u64>().unwrap() > 0, "{event}");
            assert!(!parts[2].is_empty(), "{event}");
        }
        trace
    }
}

/// 复跑原生快照、已有提交和六模块组合。
fn check_entries(root: &Path, base: &Path, level: u8) {
    let args = Product::sealed(base, "args-std", "release", level);
    let mut probe = args.run(root, "argv-limit", level);
    probe.command.arg("x".repeat(4097));
    probe.expect_entry_rejection("X09-DRIVER-005", None);

    let env = Product::sealed(base, "env-std", "release", level);
    let mut probe = env.run(root, "env-invalid", level);
    probe.expect_entry_rejection("X09-DRIVER-006", Some(br#"[["bad=name","value"]]"#));
    let mut probe = env.run(root, "env-limit", level);
    let payload = serde_json::to_vec(&[(HOST_ENV, "a".repeat(65_537))]).unwrap();
    probe.expect_entry_rejection("X09-DRIVER-007", Some(&payload));

    let fs_product = Product::sealed(base, "fs-std", "release", level);
    let mut probe = fs_product.run(root, "fs-partial", level);
    let demo = probe.directory.join("demo");
    fs::write(demo.join("a.txt"), b"existing").unwrap();
    let output = probe.command.output().unwrap();
    probe.record(&output);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert!(output.stdout.is_empty());
    assert_call(
        &output.stderr,
        "FS_EXISTS",
        "fs",
        "write_text",
        "os_fs_write_text(path, text, overwrite)",
    );
    assert_eq!(fs::read(demo.join("z.txt")).unwrap(), b"hello");
    assert_eq!(fs::read(demo.join("a.txt")).unwrap(), b"existing");
    assert_eq!(fs::read_dir(&demo).unwrap().count(), 2);
    probe.releases();

    let mixed = Product::sealed(base, "mixed", "fixed", level);
    let mut probe = mixed.run(root, "mixed", level);
    probe.command.args(["D-新输入", "", "--", "--"]);
    let output = probe.command.output().unwrap();
    probe.record(&output);
    assert_eq!(output.status.code(), Some(0), "{output:?}");
    assert!(output.stderr.is_empty());
    assert_eq!(output.stdout, "1970-01-01T00:00:00.000Z\ntrue\ntrue\ngroup\n[D-新输入]\n[]\ngroup\n[--]\nfinal.txt\n7\nenv=[外部-D]\nenv=[local]\ntrue\n1970-01-01T00:00:00.000Z INFO 六模块\n".as_bytes());
    assert!(
        fs::read_dir(probe.directory.join("demo"))
            .unwrap()
            .next()
            .is_none()
    );
    probe.releases();

    let run = NativeRun {
        executable: mixed.binary.clone(),
    };
    let cancelled: &dyn Fn() -> bool = &|| true;
    for (phase, cancelled, code) in [
        ("cancel", Some(cancelled), "X09-DRIVER-001"),
        ("deadline", None, "X09-DRIVER-002"),
    ] {
        let control = run
            .run_with_control(["D"], None, Some(Instant::now()), cancelled, true)
            .unwrap();
        write_json(
            &root.join(format!("native-pre-{phase}-o{level}.json")),
            &json!({
                "exit": control.status, "stdout": control.stdout, "stderr": control.stderr,
            }),
        );
        assert_eq!(control.status, Some(2));
        assert!(control.stdout.is_empty() && control.stderr.starts_with(code));
    }
}

/// 在两个 ABI 结果分派之前都应归还三个实参槽。
fn assert_log_input_release(product: &Product) {
    let prefix = "call i32 @xiao_runtime_log_write(";
    let mut count = 0;
    let mut lines = product.llvm.lines();
    while let Some(line) = lines.next() {
        let Some((_, arguments)) = line.split_once(prefix) else {
            continue;
        };
        let arguments: Vec<_> = arguments.trim_end_matches(')').split(", ").collect();
        assert_eq!(arguments.len(), 4);
        assert_eq!(arguments[3], "i64 34");
        for slot in arguments[..3].iter().rev() {
            assert_eq!(
                lines.next().unwrap().trim(),
                format!("call void @xiao_runtime_value_release_strong({slot})")
            );
        }
        assert!(lines.next().unwrap().trim_start().starts_with("switch i32"));
        count += 1;
    }
    assert_eq!(count, 1);
}

#[cfg(windows)]
#[path = "control_pipe_windows.rs"]
/// Windows 真实管道的日志故障探针。
mod pipe;

/// 分别复跑两个优化档的 C 批封存产物。
pub(super) fn check(root: &Path, base: &Path) {
    let native = root.join("native");
    fs::create_dir(&native).unwrap();
    for level in [0, 3] {
        check_entries(&native, base, level);
        let log = Product::sealed(base, "log-std", "fixed", level);
        assert_log_input_release(&log);
        #[cfg(windows)]
        pipe::check(&native, &log, level);
        println!("B3-6D C 批原生 O{level} 摘要和宿主回执已对账");
    }
}
