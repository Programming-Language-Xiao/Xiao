//! 文件流式调用的 64 MiB 峰值驻留、并发峰值与进程私有预算实测。

use std::io::{Read, Write};
use std::sync::Arc;
use std::time::Instant;

use super::*;
use budget::MIB;

/// 单个 64 MiB 成员及并发测试使用的共享归档成员大小。
const LARGE_MEMBER: usize = 64 * MIB;
/// 并发文件调用数量。
const CONCURRENT_CALLS: usize = 4;
/// 每个并发调用提取的成员大小；调试构建下 Deflate 仍须在 10 秒文件期限内。
const CONCURRENT_MEMBER: usize = 4 * MIB;

/// 读取当前进程驻留字节与历史峰值字节。
///
/// Windows 取 `PROCESS_MEMORY_COUNTERS` 的 `WorkingSetSize`/`PeakWorkingSetSize`；
/// Linux 取 `/proc/self/status` 的 `VmRSS`/`VmHWM`；macOS 取 `task_info` 驻留量与
/// `getrusage(RUSAGE_SELF).ru_maxrss`（字节）。读取失败直接让测量用例失败，不回退估算。
fn resident() -> (u64, u64) {
    #[cfg(target_os = "linux")]
    {
        let status = fs::read_to_string("/proc/self/status").expect("/proc/self/status");
        let value = |name: &str| -> u64 {
            status
                .lines()
                .find_map(|line| line.strip_prefix(name))
                .and_then(|line| line.split_whitespace().next())
                .expect(name)
                .parse()
                .expect(name)
        };
        (value("VmRSS:") * 1024, value("VmHWM:") * 1024)
    }
    #[cfg(target_os = "windows")]
    {
        #[repr(C)]
        struct Counters {
            cb: u32,
            faults: u32,
            peak: usize,
            current: usize,
            other: [usize; 6],
        }
        #[link(name = "kernel32")]
        unsafe extern "system" {
            fn GetCurrentProcess() -> *mut std::ffi::c_void;
        }
        #[link(name = "psapi")]
        unsafe extern "system" {
            fn GetProcessMemoryInfo(
                process: *mut std::ffi::c_void,
                counters: *mut Counters,
                size: u32,
            ) -> i32;
        }
        let mut counters = Counters {
            cb: std::mem::size_of::<Counters>() as u32,
            faults: 0,
            peak: 0,
            current: 0,
            other: [0; 6],
        };
        let ok = unsafe {
            GetProcessMemoryInfo(
                GetCurrentProcess(),
                &mut counters,
                std::mem::size_of::<Counters>() as u32,
            )
        };
        assert_ne!(ok, 0, "GetProcessMemoryInfo 失败");
        (counters.current as u64, counters.peak as u64)
    }
    #[cfg(target_os = "macos")]
    {
        #[repr(C)]
        struct BasicInfo {
            virtual_size: u64,
            resident_size: u64,
            resident_size_max: u64,
            times: [i32; 4],
            policy: i32,
            suspend_count: i32,
        }
        unsafe extern "C" {
            static mach_task_self_: u32;
            fn task_info(task: u32, flavor: i32, info: *mut i32, count: *mut u32) -> i32;
        }
        let mut info = BasicInfo {
            virtual_size: 0,
            resident_size: 0,
            resident_size_max: 0,
            times: [0; 4],
            policy: 0,
            suspend_count: 0,
        };
        let mut count = (std::mem::size_of::<BasicInfo>() / 4) as u32;
        let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
        let ok = unsafe {
            task_info(
                mach_task_self_,
                20,
                (&mut info as *mut BasicInfo).cast(),
                &mut count,
            )
        };
        let used = unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) };
        assert!(ok == 0 && used == 0, "macOS 驻留内存读取失败");
        let peak = u64::try_from(unsafe { usage.assume_init() }.ru_maxrss).expect("ru_maxrss");
        (info.resident_size, peak)
    }
    #[cfg(not(any(target_os = "linux", target_os = "windows", target_os = "macos")))]
    {
        panic!("该目标没有驻留内存测量实现")
    }
}

/// 固定种子 xorshift 流；`stride` 指定每多少个字节保留一个随机字节。
///
/// 64 MiB 峰值用 Store 直通避免调试构建下 Deflate 超过 10 秒文件期限；并发用例用
/// 每 4 字节 1 个随机字节的 Deflate 数据，使压缩后小于原文且展开比在限额内。
struct Pattern {
    state: u64,
    stride: usize,
}

impl Pattern {
    const SEED: u64 = 0x9e37_79b9_7f4a_7c15;

    fn new(stride: usize) -> Self {
        assert!(stride == 1 || stride == 4);
        Self {
            state: Self::SEED,
            stride,
        }
    }

    fn fill(&mut self, out: &mut [u8]) {
        assert_eq!(out.len() % self.stride, 0);
        for group in out.chunks_mut(self.stride) {
            self.state ^= self.state << 13;
            self.state ^= self.state >> 7;
            self.state ^= self.state << 17;
            group[0] = (self.state >> 24) as u8;
            for slot in &mut group[1..] {
                *slot = 0;
            }
        }
    }
}

/// 写出确定内容，同时计算期望 CRC32。
fn write_pattern(path: &Path, bytes: usize, stride: usize) -> u32 {
    let mut file = fs::File::create(path).unwrap();
    let mut chunk = vec![0u8; 64 * 1_024];
    let mut pattern = Pattern::new(stride);
    let mut hasher = crc32fast::Hasher::new();
    let mut written = 0;
    while written < bytes {
        let count = (bytes - written).min(chunk.len());
        pattern.fill(&mut chunk[..count]);
        file.write_all(&chunk[..count]).unwrap();
        hasher.update(&chunk[..count]);
        written += count;
    }
    file.sync_all().unwrap();
    hasher.finalize()
}

/// 分块读取文件并逐字节核对长度与内容，避免测试自身把整个文件读入内存。
fn check_pattern(path: &Path, bytes: usize, expected: u32, stride: usize) {
    let mut file = fs::File::open(path).unwrap();
    assert_eq!(file.metadata().unwrap().len(), bytes as u64);
    let mut chunk = vec![0u8; 64 * 1_024];
    let mut expected_chunk = vec![0u8; 64 * 1_024];
    let mut pattern = Pattern::new(stride);
    let mut hasher = crc32fast::Hasher::new();
    let mut total = 0;
    loop {
        let count = file.read(&mut chunk).unwrap();
        if count == 0 {
            break;
        }
        pattern.fill(&mut expected_chunk[..count]);
        assert_eq!(
            chunk[..count],
            expected_chunk[..count],
            "偏移 {total} 内容不符"
        );
        hasher.update(&chunk[..count]);
        total += count;
    }
    assert_eq!(total, bytes);
    assert_eq!(hasher.finalize(), expected);
}

/// 工具链实际写出的归档路径与期望 CRC。
struct Prepared {
    crc: u32,
    archive: PathBuf,
    source: PathBuf,
    stride: usize,
}

/// 组装一份共享归档，返回期望 CRC、归档路径和源路径。
fn prepare_archive(scratch: &Scratch, size: usize, method: &str, stride: usize) -> Prepared {
    let source = scratch.0.join("source.bin");
    let archive = scratch.0.join("source.zip");
    let crc = write_pattern(&source, size, stride);
    let files = dict([("big.bin", path_value(&source))]);
    call(
        ArchiveWriteFile,
        CAPABILITY_FILESYSTEM,
        &[&text("zip"), &files, &text(method), &path_value(&archive)],
    )
    .unwrap();
    if method == "deflate" {
        assert!(fs::metadata(&archive).unwrap().len() < size as u64);
    }
    assert_eq!(
        array_names(
            call(
                ArchiveListFile,
                CAPABILITY_FILESYSTEM,
                &[&text("zip"), &path_value(&archive)]
            )
            .unwrap()
        ),
        ["big.bin"]
    );
    Prepared {
        crc,
        archive,
        source,
        stride,
    }
}

#[test]
#[ignore = "64 MiB streaming RSS measurement; runs with --include-ignored"]
/// 64 MiB 成员以 Store 流式写出并提取，记录实际 OS 峰值驻留与私有预算。
fn streaming_64_mib_member_peak_resident() {
    let scratch = Scratch::new();
    let (current, baseline_peak) = resident();
    let started = Instant::now();
    let prepared = prepare_archive(&scratch, LARGE_MEMBER, "store", 1);
    let (_after_write_current, after_write_peak) = resident();
    let output = scratch.0.join("output.bin");
    call(
        ArchiveExtractFile,
        CAPABILITY_FILESYSTEM,
        &[
            &text("zip"),
            &path_value(&prepared.archive),
            &text("big.bin"),
            &path_value(&output),
        ],
    )
    .unwrap();
    let (after_current, after_peak) = resident();
    check_pattern(&output, LARGE_MEMBER, prepared.crc, prepared.stride);
    // 源文件与提取副本都应留在临时目录内，测试不额外载入 64 MiB 内容。
    assert_eq!(
        fs::metadata(&prepared.source).unwrap().len(),
        LARGE_MEMBER as u64
    );
    eprintln!(
        "archive-rss member=64MiB baseline_current={current} baseline_peak={baseline_peak} \
         after_write_peak={after_write_peak} after_extract_peak={after_peak} \
         after_current={after_current} write_delta={} total_delta={} elapsed_ms={}",
        after_write_peak.saturating_sub(baseline_peak),
        after_peak.saturating_sub(baseline_peak),
        started.elapsed().as_millis()
    );
    assert!(after_peak >= baseline_peak, "峰值驻留不应下降");
    assert!(after_peak >= after_write_peak, "提取阶段应刷新峰值");
    // 流式缓冲、编码器和解码器状态均有界；4,096 字节片与 1 MiB 状态不足 32 MiB。
    assert!(
        after_peak.saturating_sub(baseline_peak) <= 32 * MIB as u64,
        "64 MiB 流式操作峰值增量超预期：baseline={baseline_peak}, peak={after_peak}"
    );
}

#[test]
#[ignore = "concurrent RSS measurement; runs with --include-ignored"]
/// 四个文件调用并发提取 4 MiB Deflate 成员（合计 16 MiB），OS 峰值增量与进程预算均在界内。
fn concurrent_file_calls_peak_resident() {
    let scratch = Scratch::new();
    let prepared = prepare_archive(&scratch, CONCURRENT_MEMBER, "deflate", 4);
    let output_paths: Vec<PathBuf> = (0..CONCURRENT_CALLS)
        .map(|i| scratch.0.join(format!("out-{i}.bin")))
        .collect();
    let (_, baseline_peak) = resident();
    let started = Instant::now();
    let shared_archive = Arc::new(prepared.archive);
    let shared_crc = Arc::new(prepared.crc);
    let stride = prepared.stride;
    std::thread::scope(|scope| {
        let mut workers = Vec::new();
        for output in &output_paths {
            let archive = Arc::clone(&shared_archive);
            workers.push(scope.spawn(move || {
                call(
                    ArchiveExtractFile,
                    CAPABILITY_FILESYSTEM,
                    &[
                        &text("zip"),
                        &path_value(&archive),
                        &text("big.bin"),
                        &path_value(output),
                    ],
                )
                .unwrap();
            }));
        }
        for worker in workers {
            worker.join().unwrap();
        }
    });
    let (current, peak) = resident();
    for output in &output_paths {
        check_pattern(output, CONCURRENT_MEMBER, *shared_crc, stride);
    }
    eprintln!(
        "archive-rss concurrent={CONCURRENT_CALLS} member=4MiB baseline_peak={baseline_peak} \
         peak={peak} current={current} delta={} elapsed_ms={}",
        peak.saturating_sub(baseline_peak),
        started.elapsed().as_millis()
    );
    assert!(
        peak.saturating_sub(baseline_peak) <= 32 * MIB as u64,
        "并发文件调用峰值增量超预期：baseline={baseline_peak}, peak={peak}"
    );
}

#[test]
/// 进程级 256 MiB 归档私有预算对所有调用共享；子进程隔离排除并发测试干扰。
fn process_private_budget_is_shared_by_calls() {
    if std::env::var_os("XIAO_ARCHIVE_BUDGET_CHILD").is_some() {
        let limit = budget::process_private_limit();
        assert_eq!(limit, 256 * MIB);
        let memory_limit = Limits::MEMORY.private;
        let file_limit = Limits::FILE.private;
        assert_eq!(memory_limit, 128 * MIB);
        assert_eq!(file_limit, 16 * MIB);

        // 两次内存模式调用各占 128 MiB，第三字节申请失败。
        let first = Memory::new(memory_limit);
        let second = Memory::new(memory_limit);
        let held_first = first.reserve(memory_limit).unwrap();
        let held_second = second.reserve(memory_limit).unwrap();
        let third = Memory::new(file_limit);
        let error = third.reserve(1).err().unwrap();
        assert_eq!(error.code(), "ARCHIVE_LIMIT_EXCEEDED", "{error:?}");
        assert!(error.message().contains("进程归档私有内存"), "{error:?}");
        drop(held_second);
        assert!(third.reserve(1).is_ok());
        drop(held_first);

        // 16 个文件模式调用恰好填满 256 MiB，第 17 个调用即使只申请 1 字节也被拒绝。
        let calls: Vec<Memory> = (0..=16).map(|_| Memory::new(file_limit)).collect();
        let mut held = Vec::new();
        for memory in &calls[..16] {
            held.push(memory.reserve(file_limit).unwrap());
        }
        let error = calls[16].reserve(1).err().unwrap();
        assert_eq!(error.code(), "ARCHIVE_LIMIT_EXCEEDED", "{error:?}");
        drop(held);
        assert!(calls[16].reserve(file_limit).is_ok());
        eprintln!(
            "archive-rss process_private_limit={limit} calls_held={} partial_rejected=true",
            16 * file_limit
        );
        return;
    }

    let exe = std::env::current_exe().unwrap();
    let output = std::process::Command::new(exe)
        .args([
            "--exact",
            "archive::tests::measure::process_private_budget_is_shared_by_calls",
            "--nocapture",
            "--test-threads=1",
        ])
        .env("XIAO_ARCHIVE_BUDGET_CHILD", "1")
        .env("RUST_TEST_THREADS", "1")
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        output.status.success()
            && (stdout.contains("process_private_limit=268435456")
                || stderr.contains("process_private_limit=268435456")),
        "子进程预算验证失败：status={:?}\nstdout:\n{stdout}\nstderr:\n{stderr}",
        output.status
    );
    eprintln!(
        "archive-rss process_private_budget=256MiB calls_held=268435456 partial_rejected=true"
    );
}
