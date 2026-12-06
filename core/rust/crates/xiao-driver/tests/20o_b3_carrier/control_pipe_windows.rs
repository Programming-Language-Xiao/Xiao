//! 让同一 C 批 Windows 日志产物遇到断管和可观测的短写。

use super::{NATIVE_ENVIRONMENT_NONCE_ENV, NONCE, Product, assert_call, write_json};
use serde_json::json;
use std::ffi::c_void;
use std::fs::{self, File};
use std::io::{Read, Write};
use std::os::windows::io::{AsRawHandle, FromRawHandle};
use std::path::Path;
use std::process::Stdio;
use std::ptr::null_mut;
use std::thread;
use std::time::{Duration, Instant};
use xiao_runtime_abi::native_control::{CANCEL_ENV, CONTROL_PREFIX, DEADLINE_ENV, monotonic_ns};

/// Windows 探针使用的匿名管道容量。
const PIPE_SIZE: usize = 4096;
/// 日志包装函数内应报告的 intrinsic 源码。
const CALL: &str = "os_log_write(level, message, target)";
/// 首条封存日志的独立黄金。
const FIRST_RECORD: &[u8] = b"1970-01-01T00:00:00.000Z INFO task started\n";

#[link(name = "kernel32")]
unsafe extern "system" {
    /// 创建一对具备有限缓冲区的匿名管道句柄。
    fn CreatePipe(
        read: *mut *mut c_void,
        write: *mut *mut c_void,
        attributes: *mut c_void,
        size: u32,
    ) -> i32;
    /// 只观察可读字节数，保留管道原有内容。
    fn PeekNamedPipe(
        handle: *mut c_void,
        buffer: *mut c_void,
        size: u32,
        read: *mut u32,
        available: *mut u32,
        remaining: *mut u32,
    ) -> i32;
}

/// 返回分别拥有两端句柄的文件对象。
fn pipe() -> (File, File) {
    let (mut reader, mut writer) = (null_mut(), null_mut());
    // SAFETY: Win32 在成功时返回一对新句柄。两份 File 各接管一份句柄。
    assert_ne!(
        unsafe { CreatePipe(&mut reader, &mut writer, null_mut(), PIPE_SIZE as u32) },
        0
    );
    unsafe { (File::from_raw_handle(reader), File::from_raw_handle(writer)) }
}

/// 读取当前可用字节数作为真实写入屏障。
fn available(reader: &File) -> usize {
    let mut bytes = 0;
    // SAFETY: reader 持有有效的读管道，只有 bytes 作为输出参数。
    let status = unsafe {
        PeekNamedPipe(
            reader.as_raw_handle(),
            null_mut(),
            0,
            null_mut(),
            &mut bytes,
            null_mut(),
        )
    };
    assert_ne!(status, 0, "{}", std::io::Error::last_os_error());
    bytes as usize
}

/// 运行正常、断管、取消、截止和操作期限场景。
pub(super) fn check(root: &Path, product: &Product, level: u8) {
    let mut normal = product.run(root, "log-success", level);
    let output = normal.command.output().unwrap();
    normal.record(&output);
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stderr.is_empty());
    assert_eq!(
        output.stdout,
        [
            FIRST_RECORD,
            b"X06-RUNTIME-012\n1970-01-01T00:00:00.000Z ERROR task stopped\n"
        ]
        .concat()
    );
    normal.releases();

    let mut broken = product.run(root, "log-broken", level);
    let (reader, writer) = pipe();
    drop(reader);
    broken.command.stdout(Stdio::from(writer));
    let output = broken.command.output().unwrap();
    broken.record(&output);
    assert_eq!(output.status.code(), Some(3), "{output:?}");
    assert_call(&output.stderr, "LOG_OUTPUT_FAILED", "log", "write", CALL);
    let recoverable_trace = broken.releases();

    for (label, code, room, exit) in [
        ("log-cancel", "X09-DRIVER-001", 7, 2),
        ("log-run-deadline", "X09-DRIVER-002", 0, 2),
        ("log-operation-deadline", "LOG_TIMEOUT", 7, 3),
    ] {
        let mut probe = product.run(root, label, level);
        let (mut reader, mut writer) = pipe();
        let preload = vec![b'p'; PIPE_SIZE - room];
        writer.write_all(&preload).unwrap();
        let cancel_path = probe.directory.join("cancel");
        probe
            .command
            .stdout(Stdio::from(writer))
            .stderr(Stdio::piped());
        if exit == 2 {
            probe
                .command
                .arg(format!("{CONTROL_PREFIX}{NONCE}"))
                .env(NATIVE_ENVIRONMENT_NONCE_ENV, NONCE);
        }
        if label == "log-cancel" {
            probe.command.env(CANCEL_ENV, &cancel_path);
        }
        if label == "log-run-deadline" {
            probe.command.env(
                DEADLINE_ENV,
                (monotonic_ns().unwrap() + 2_000_000_000).to_string(),
            );
        }
        let started = Instant::now();
        let mut child = probe.command.spawn().unwrap();
        // 父进程关闭自己的写端，子进程退出后读到 EOF。
        probe.command.stdout(Stdio::null());
        if label == "log-cancel" {
            let ready = Instant::now() + Duration::from_secs(5);
            while available(&reader) != PIPE_SIZE && Instant::now() < ready {
                thread::sleep(Duration::from_millis(1));
            }
            let filled = available(&reader);
            fs::write(&cancel_path, b"cancel").unwrap();
            assert_eq!(filled, PIPE_SIZE, "取消前应已交付日志前缀");
        }
        while child.try_wait().unwrap().is_none() {
            if started.elapsed() > Duration::from_secs(20) {
                child.kill().unwrap();
                break;
            }
            thread::sleep(Duration::from_millis(5));
        }
        let mut output = child.wait_with_output().unwrap();
        let elapsed = started.elapsed();
        reader.read_to_end(&mut output.stdout).unwrap();
        probe.record(&output);
        write_json(
            &probe.directory.join("pipe.json"),
            &json!({
                "prefill": preload.len(), "log_bytes": output.stdout.get(preload.len()..),
                "elapsed_ms": elapsed.as_millis(),
            }),
        );
        assert_eq!(output.status.code(), Some(exit), "{output:?}");
        assert_call(&output.stderr, code, "log", "write", CALL);
        assert_eq!(
            output.stdout,
            [preload.as_slice(), &FIRST_RECORD[..room]].concat()
        );
        if code == "LOG_TIMEOUT" {
            assert!(elapsed >= Duration::from_secs(10), "{elapsed:?}");
        }
        let trace = probe.releases();
        if exit == 2 {
            let released: Vec<_> = trace
                .lines()
                .map(|line| line.split_once('\t').unwrap().1)
                .collect();
            let expected = [1, 2, 3, 3, 2, 1, 1, 2, 3].map(|id| format!("{id}\tstrong_release"));
            assert_eq!(released, expected, "{trace}");
        } else {
            assert_eq!(trace, recoverable_trace);
        }
        println!("B3-6D 原生 O{level} {label} exit={exit} {code} 日志字节={room} 耗时={elapsed:?}");
    }
}
