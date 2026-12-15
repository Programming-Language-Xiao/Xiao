//! Approved 23C trusted-local candidate limits; not a release authorization.
use super::{Result, failure};
use std::io::Read;
use std::process::{Command, Output, Stdio};
use std::time::{Duration, Instant};

pub(crate) const RSS_BYTES: u64 = 1024 * 1024 * 1024;
pub(crate) const IR_BYTES: u64 = 64 * 1024 * 1024;
pub(crate) const IR_GROWTH_MAX: usize = 128;
pub(super) const BUDGET_POLICY: &str = "23c-128x-64MiB-300s-1GiB-v1";

pub(super) fn check_ir_size(input_bytes: usize, final_bytes: usize) -> Result<()> {
    if final_bytes as u64 > IR_BYTES || final_bytes > input_bytes.saturating_mul(IR_GROWTH_MAX) {
        return Err(failure(7, "ir-growth-or-size"));
    }
    Ok(())
}

#[cfg(test)]
mod ir_size_tests {
    use super::*;
    #[test]
    fn approved_growth_preserves_hard_cap_and_failure_boundary() {
        assert!(check_ir_size(1024, 128 * 1024).is_ok());
        assert!(matches!(
            check_ir_size(1024, 128 * 1024 + 1),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "ir-growth-or-size"
            })
        ));
        assert!(check_ir_size(IR_BYTES as usize, IR_BYTES as usize).is_ok());
        assert!(check_ir_size(IR_BYTES as usize, IR_BYTES as usize + 1).is_err());
        assert!(check_ir_size(usize::MAX, IR_BYTES as usize + 1).is_err());
    }
}

fn capture(mut reader: impl Read) -> Vec<u8> {
    let mut saved = Vec::new();
    let mut buffer = [0; 8192];
    while let Ok(count) = reader.read(&mut buffer) {
        if count == 0 {
            break;
        }
        let keep = count.min(65536usize.saturating_sub(saved.len()));
        saved.extend_from_slice(&buffer[..keep]);
    }
    saved
}

#[cfg(windows)]
struct Job(windows_sys::Win32::Foundation::HANDLE);
#[cfg(windows)]
impl Drop for Job {
    fn drop(&mut self) {
        unsafe {
            windows_sys::Win32::Foundation::CloseHandle(self.0);
        }
    }
}
#[cfg(windows)]
fn job(child: &std::process::Child) -> Result<Job> {
    use std::os::windows::io::AsRawHandle;
    use windows_sys::Win32::System::JobObjects::*;
    unsafe {
        let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
        if handle.is_null() {
            return Err(failure(7, "budget-job-create"));
        }
        let job = Job(handle);
        let mut limits: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
        limits.BasicLimitInformation.LimitFlags =
            JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE | JOB_OBJECT_LIMIT_JOB_MEMORY;
        limits.JobMemoryLimit = RSS_BYTES as usize;
        if SetInformationJobObject(
            handle,
            JobObjectExtendedLimitInformation,
            &limits as *const _ as *const _,
            std::mem::size_of_val(&limits) as u32,
        ) == 0
            || AssignProcessToJobObject(handle, child.as_raw_handle()) == 0
        {
            return Err(failure(7, "budget-job-assign"));
        }
        Ok(job)
    }
}

#[cfg(target_os = "linux")]
fn rss(pid: u32) -> u64 {
    // Sum resident memory of the isolated process group, including clang/linker children.
    let Ok(entries) = std::fs::read_dir("/proc") else {
        return u64::MAX;
    };
    entries
        .filter_map(|e| e.ok())
        .filter_map(|entry| {
            let stat = std::fs::read_to_string(entry.path().join("stat")).ok()?;
            let fields = stat
                .rsplit_once(')')?
                .1
                .split_whitespace()
                .collect::<Vec<_>>();
            if fields.get(2)?.parse::<u32>().ok()? != pid {
                return None;
            }
            let status = std::fs::read_to_string(entry.path().join("status")).ok()?;
            status.lines().find_map(|line| {
                line.strip_prefix("VmRSS:")
                    .and_then(|s| s.split_whitespace().next()?.parse::<u64>().ok())
                    .map(|n| n * 1024)
            })
        })
        .sum()
}

/// Execute a tool without unbounded output buffers; kill/reap its tree on timeout/limit.
pub(crate) fn run(command: &mut Command, deadline: Instant, stage: &'static str) -> Result<Output> {
    if Instant::now() >= deadline {
        return Err(failure(7, "build-time"));
    }
    #[cfg(unix)]
    {
        use std::os::unix::process::CommandExt;
        command.process_group(0);
    }
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        command.creation_flags(windows_sys::Win32::System::Threading::CREATE_SUSPENDED);
    }
    command.stdout(Stdio::piped()).stderr(Stdio::piped());
    let mut child = command.spawn().map_err(|_| failure(2, stage))?;
    #[cfg(windows)]
    let job = match job(&child) {
        Ok(job) => job,
        Err(error) => {
            let _ = child.kill();
            let _ = child.wait();
            return Err(error);
        }
    };
    #[cfg(windows)]
    {
        use std::os::windows::io::AsRawHandle;
        #[link(name = "ntdll")]
        unsafe extern "system" {
            fn NtResumeProcess(process: windows_sys::Win32::Foundation::HANDLE) -> i32;
        }
        if unsafe { NtResumeProcess(child.as_raw_handle()) } < 0 {
            let _ = child.kill();
            let _ = child.wait();
            return Err(failure(7, "budget-process-resume"));
        }
    }
    let stdout = child.stdout.take().ok_or_else(|| failure(5, stage))?;
    let stderr = child.stderr.take().ok_or_else(|| failure(5, stage))?;
    std::thread::scope(|scope| {
        let out = scope.spawn(|| capture(stdout));
        let err = scope.spawn(|| capture(stderr));
        let status = loop {
            let mut exceeded = Instant::now() >= deadline;
            if let Some(directory) = command.get_current_dir() {
                if let Ok(entries) = std::fs::read_dir(directory) {
                    exceeded |= entries.filter_map(|e| e.ok()).any(|entry| {
                        entry
                            .path()
                            .extension()
                            .is_some_and(|e| e == "ll" || e == "bc")
                            && entry.metadata().map_or(true, |m| m.len() > IR_BYTES)
                    });
                }
            }
            #[cfg(target_os = "linux")]
            {
                exceeded |= rss(child.id()) > RSS_BYTES;
            }
            #[cfg(target_os = "macos")]
            {
                // ps reports resident KiB. Include every descendant in our isolated group;
                // a failed monitor is a resource-policy failure, never an unlimited run.
                let measured = Command::new("/bin/ps")
                    .args(["-axo", "pgid=,rss="])
                    .env_clear()
                    .output()
                    .ok()
                    .filter(|o| o.status.success())
                    .and_then(|o| String::from_utf8(o.stdout).ok())
                    .and_then(|text| group_rss(&text, child.id()));
                exceeded |= measured.is_none_or(|bytes| bytes > RSS_BYTES);
            }
            #[cfg(windows)]
            unsafe {
                use windows_sys::Win32::System::JobObjects::*;
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                if QueryInformationJobObject(
                    job.0,
                    JobObjectExtendedLimitInformation,
                    &mut info as *mut _ as *mut _,
                    std::mem::size_of_val(&info) as u32,
                    std::ptr::null_mut(),
                ) == 0
                {
                    exceeded = true;
                } else {
                    exceeded |= info.PeakJobMemoryUsed >= RSS_BYTES as usize;
                }
            }
            if exceeded {
                #[cfg(windows)]
                unsafe {
                    windows_sys::Win32::System::JobObjects::TerminateJobObject(job.0, 1);
                }
                #[cfg(unix)]
                unsafe {
                    libc::kill(-(child.id() as i32), libc::SIGKILL);
                }
                let _ = child.kill();
                let _ = child.wait();
                break Err(failure(7, "time-or-memory-budget"));
            }
            match child.try_wait() {
                Ok(Some(status)) => break Ok(status),
                Ok(None) => std::thread::sleep(Duration::from_millis(10)),
                Err(_) => {
                    let _ = child.kill();
                    let _ = child.wait();
                    break Err(failure(5, stage));
                }
            }
        };
        // A tool may exit while descendants still own pipes. Reap/terminate the
        // isolated group before joining readers, including on ordinary failure.
        #[cfg(windows)]
        unsafe {
            windows_sys::Win32::System::JobObjects::TerminateJobObject(job.0, 1);
        }
        #[cfg(unix)]
        unsafe {
            libc::kill(-(child.id() as i32), libc::SIGKILL);
        }
        let stdout = out.join().map_err(|_| failure(5, stage))?;
        let stderr = err.join().map_err(|_| failure(5, stage))?;
        let status = status?;
        #[cfg(windows)]
        if status
            .code()
            .is_some_and(|n| matches!(n as u32, 0xc0000017 | 0xc000009a | 0xc000012d))
        {
            return Err(failure(7, "memory-budget"));
        }
        Ok(Output {
            status,
            stdout,
            stderr,
        })
    })
}

#[cfg(any(target_os = "macos", test))]
fn group_rss(text: &str, group: u32) -> Option<u64> {
    let mut total = 0u64;
    for line in text.lines().filter(|line| !line.trim().is_empty()) {
        let mut fields = line.split_whitespace();
        let id = fields.next()?.parse::<u32>().ok()?;
        let kib = fields.next()?.parse::<u64>().ok()?;
        if id == group {
            total = total.checked_add(kib.checked_mul(1024)?)?;
        }
    }
    Some(total)
}

#[cfg(test)]
mod monitor_tests {
    #[test]
    fn group_measurement_sums_children_and_rejects_bad_output() {
        assert_eq!(super::group_rss(" 12 10\n12 20\n13 999\n", 12), Some(30720));
        assert_eq!(super::group_rss("12 unavailable", 12), None);
    }
}
