//! 缺少目录锚定或末段检查原语的目标上关闭文件功能。

use std::fs::{File, Metadata};
use std::io;
use std::path::Path;

/// 宿主缺少经接入的非跟随打开入口。
pub(super) fn open_input(_path: &Path) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

/// 此平台无法确认打开对象符合普通文件契约。
pub(super) fn ordinary_file(_file: &File, _metadata: &Metadata) -> bool {
    false
}

/// 宿主缺少可用的安全目录锚。
pub(super) fn open_directory(_path: &Path) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

/// 沿共享的末段语法校验，宿主操作会报告不支持。
pub(super) fn check_destination(_name: &str) -> crate::RuntimeResult<()> {
    Ok(())
}

/// 宿主缺少以目录锚排他创建文件的入口。
pub(super) fn create(_directory: &File, _name: &str) -> io::Result<File> {
    Err(io::ErrorKind::Unsupported.into())
}

/// 宿主缺少无覆盖原子发布入口。
pub(super) fn publish(
    _directory: &File,
    _file: &File,
    _source: &str,
    _target: &str,
) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}

/// 此平台没有可删除的归档暂存。
pub(super) fn discard(_directory: &File, _file: &File, _name: &str) -> io::Result<()> {
    Err(io::ErrorKind::Unsupported.into())
}
