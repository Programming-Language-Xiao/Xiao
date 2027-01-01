//! 宿主文件的末段限制，以及同目录暂存、清理和提交。

use std::fs::{File, Metadata};
use std::io;
use std::path::Path;
use std::sync::atomic::{AtomicU32, Ordering};

use super::budget::{Call, bound};
use super::{Error, Failure, Result};
use crate::operation_control::fatal_cleanup;
use crate::{RuntimeError, RuntimeResult};

#[cfg(any(target_os = "linux", target_os = "macos"))]
#[path = "host_unix.rs"]
/// Linux 与 macOS 的目录描述符实现。
mod platform;
#[cfg(windows)]
#[path = "host_windows.rs"]
/// Windows 的目录句柄实现。
mod platform;
#[cfg(not(any(target_os = "linux", target_os = "macos", windows)))]
#[path = "host_disabled.rs"]
/// 缺少目标能力时返回宿主拒绝。
mod platform;

/// 当前进程选择排他暂存名时使用的递增计数。
static NEXT_TEMP: AtomicU32 = AtomicU32::new(0);
/// 使用 B3 宿主文件路径的 UTF-8 上限。
const HOST_PATH_BYTES: usize = 4_096;

#[cfg(test)]
/// 暂存创建后触发根控制并返回首次删除遇到的模拟错误。
type StageRemovalFailure = Box<dyn FnOnce() -> io::Error>;

#[cfg(test)]
thread_local! {
    static STAGE_REMOVAL_FAILURE: std::cell::RefCell<Option<StageRemovalFailure>> = const { std::cell::RefCell::new(None) };
}

#[cfg(test)]
/// 为当前测试线程的下一次暂存设置一次性删除失败。
pub(crate) fn fail_next_stage_removal(inject: impl FnOnce() -> io::Error + 'static) {
    assert!(
        STAGE_REMOVAL_FAILURE
            .replace(Some(Box::new(inject)))
            .is_none()
    );
}

#[cfg(test)]
#[path = "tests/faults.rs"]
pub(super) mod faults;

/// 宿主错误仅保留系统编号或标准类别，避免附带宿主自定义文本。
fn sanitized(error: io::Error) -> io::Error {
    error.raw_os_error().map_or_else(
        || io::Error::from(error.kind()),
        io::Error::from_raw_os_error,
    )
}

/// 交给共享文件系统错误通道生成诊断。
pub(super) fn io_error(operation: &str, error: io::Error) -> RuntimeError {
    crate::filesystem::io_error(operation, sanitized(error))
}

/// 按宿主路径模型保留相对目录和路径拼写。
pub(super) fn path(text: &str) -> RuntimeResult<&Path> {
    bound(text.len(), HOST_PATH_BYTES, "宿主路径字节")?;
    if text.is_empty() || text.contains('\0') {
        return Err(Error::InvalidArgument.into());
    }
    Ok(Path::new(text))
}

/// 移交给校验末段的宿主输入原语。
pub(super) fn open_input(path: &Path) -> io::Result<File> {
    #[cfg(test)]
    faults::check(faults::Step::OpenInput)?;
    platform::open_input(path)
}

/// 根据打开对象的元数据与平台规则验普通文件。
pub(super) fn ordinary_file<C>(
    file: &File,
    metadata: &Metadata,
    call: &mut Call<'_, '_, C>,
) -> Result<bool, C> {
    if !metadata.is_file() {
        return Ok(false);
    }
    call.host(|| platform::ordinary_file(file, metadata))
}

/// 同时持有输出句柄和用于清理、发布的目录锚。
struct Stage {
    directory: File,
    file: File,
    temp: String,
    pending: bool,
    #[cfg(test)]
    first_remove_error: Option<io::Error>,
}

impl Stage {
    /// 仅在提交前清理暂存目录项。
    fn remove(&mut self) -> io::Result<()> {
        if self.pending {
            #[cfg(test)]
            if let Some(error) = self.first_remove_error.take() {
                return Err(error);
            }
            #[cfg(test)]
            faults::check(faults::Step::Discard)?;
            platform::discard(&self.directory, &self.file, &self.temp)?;
            self.pending = false;
        }
        Ok(())
    }
}

impl Drop for Stage {
    /// 栈展开时回收尚未发布的暂存。
    fn drop(&mut self) {
        let _ = self.remove();
    }
}

/// 已校验的显式目标，由父目录和一个末段组成。
pub(super) struct Destination<'a> {
    parent: &'a Path,
    name: &'a str,
}

/// 解析一条显式目标路径，检查末段后交给宿主打开。
pub(super) fn destination(destination: &str) -> RuntimeResult<Destination<'_>> {
    let target = path(destination)?;
    let last = destination
        .rsplit(std::path::is_separator)
        .next()
        .unwrap_or_default();
    if matches!(last, "" | "." | "..") {
        return Err(Error::InvalidArgument.into());
    }
    let target_name = target
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or(Error::InvalidArgument)?;
    platform::check_destination(target_name)?;
    let parent = target
        .parent()
        .filter(|parent| !parent.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    Ok(Destination {
        parent,
        name: target_name,
    })
}

/// 排他暂存并在最后检查点之后原子发布，失败附带原清理错误。
pub(super) fn staged<'m, C>(
    target: Destination<'_>,
    call: &mut Call<'_, 'm, C>,
    build: impl FnOnce(&mut File, &mut Call<'_, 'm, C>) -> Result<(), C>,
) -> Result<(), C> {
    let Destination {
        parent,
        name: target_name,
    } = target;
    let directory = call
        .host(|| platform::open_directory(parent))?
        .map_err(|error| io_error("打开归档目标父目录", error))?;
    for _ in 0..64 {
        // 8.3 名称避免 Windows 为暂存生成可与目标同名的短别名。
        let nonce = NEXT_TEMP
            .fetch_add(1, Ordering::Relaxed)
            .wrapping_add(std::process::id().rotate_left(12));
        let temp = format!("X{:07X}.TMP", nonce & 0x0fff_ffff);
        if temp.eq_ignore_ascii_case(target_name) {
            continue;
        }
        call.check()?;
        let file = match platform::create(&directory, &temp) {
            Ok(file) => file,
            Err(error) => {
                call.check()?;
                if error.kind() == io::ErrorKind::AlreadyExists {
                    continue;
                }
                return Err(io_error("排他创建归档暂存", error).into());
            }
        };
        let mut stage = Stage {
            directory,
            file,
            temp,
            pending: true,
            #[cfg(test)]
            first_remove_error: None,
        };
        #[cfg(test)]
        if let Some(inject) = STAGE_REMOVAL_FAILURE.take() {
            stage.first_remove_error = Some(inject());
        }
        let result = (|| {
            call.check()?;
            build(&mut stage.file, call)?;
            call.host(|| {
                #[cfg(test)]
                faults::check(faults::Step::Sync)?;
                stage.file.sync_all()
            })?
            .map_err(|error| io_error("清刷归档暂存", error))?;
            call.check()?;
            platform::publish(&stage.directory, &stage.file, &stage.temp, target_name).map_err(
                |error| {
                    crate::filesystem::rename_error("原子发布归档文件", sanitized(error), false)
                },
            )?;
            stage.pending = false;
            Ok(())
        })();
        return result.map_err(|failure| match stage.remove() {
            Ok(()) => failure,
            Err(error) => {
                let cleanup = io_error("清理归档暂存", error);
                match failure {
                    Failure::Runtime(mut primary) => {
                        primary.push_suppressed(cleanup);
                        Failure::Runtime(primary)
                    }
                    Failure::Interrupted(control) => {
                        Failure::InterruptedWithCleanup(control, cleanup)
                    }
                    Failure::Fatal(mut primary) => {
                        primary.push_suppressed(fatal_cleanup(&cleanup));
                        Failure::Fatal(primary)
                    }
                    other => other,
                }
            }
        });
    }
    Err(io_error("排他创建归档暂存", io::ErrorKind::AlreadyExists.into()).into())
}
