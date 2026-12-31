//! 以父目录描述符为锚执行 *at 文件操作。

use std::ffi::CString;
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::fs::OpenOptionsExt;
use std::path::Path;

/// 非跟随地打开末段，非阻塞标志避免打开 FIFO 时等待写端。
pub(super) fn open_input(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
}

/// 共享层用打开描述符的元数据确认普通文件。
pub(super) fn ordinary_file(_file: &File, _metadata: &Metadata) -> bool {
    true
}

/// 打开一个目录对象，供后续相对文件系统操作持有。
pub(super) fn open_directory(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(libc::O_DIRECTORY | libc::O_NONBLOCK)
        .open(path)
}

/// Unix 末段沿共享宿主路径规则。
pub(super) fn check_destination(_name: &str) -> crate::RuntimeResult<()> {
    Ok(())
}

/// 在目录描述符相对位置排他创建私有文件。
pub(super) fn create(directory: &File, name: &str) -> io::Result<File> {
    let name = CString::new(name)?;
    // SAFETY: 目录描述符与结尾为 NUL 的名称在调用期间有效。
    let fd = unsafe {
        libc::openat(
            directory.as_raw_fd(),
            name.as_ptr(),
            libc::O_CREAT | libc::O_EXCL | libc::O_NOFOLLOW | libc::O_CLOEXEC | libc::O_WRONLY,
            0o600,
        )
    };
    if fd < 0 {
        return Err(io::Error::last_os_error());
    }
    // SAFETY: 排他打开返回一个归调用方拥有的新描述符。
    Ok(unsafe { File::from_raw_fd(fd) })
}

/// 一次宿主调用完成以同一父目录为锚的不覆盖重命名。
pub(super) fn publish(
    directory: &File,
    _file: &File,
    source: &str,
    target: &str,
) -> io::Result<()> {
    let source = CString::new(source)?;
    let target = CString::new(target)?;
    let parent = directory.as_raw_fd();
    // SAFETY: 两个路径均为相对目录描述符的单个 NUL 结尾名称。
    let status = unsafe {
        #[cfg(target_os = "linux")]
        {
            libc::syscall(
                libc::SYS_renameat2,
                parent,
                source.as_ptr(),
                parent,
                target.as_ptr(),
                libc::RENAME_NOREPLACE,
            )
        }
        #[cfg(target_os = "macos")]
        {
            libc::renameatx_np(
                parent,
                source.as_ptr(),
                parent,
                target.as_ptr(),
                libc::RENAME_EXCL,
            )
        }
    };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}

/// 以相同目录描述符删除本次暂存名。
pub(super) fn discard(directory: &File, _file: &File, name: &str) -> io::Result<()> {
    let name = CString::new(name)?;
    // SAFETY: 不解析末段，名称指向锚定目录内的文件目录项。
    let status = unsafe { libc::unlinkat(directory.as_raw_fd(), name.as_ptr(), 0) };
    if status == 0 {
        Ok(())
    } else {
        Err(io::Error::last_os_error())
    }
}
