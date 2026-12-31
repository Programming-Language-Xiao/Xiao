//! Windows 上以目录句柄解析暂存名，以文件句柄完成发布与清理。

use std::ffi::c_void;
use std::fs::{File, Metadata, OpenOptions};
use std::io;
use std::mem::{offset_of, size_of};
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::os::windows::io::{AsRawHandle, FromRawHandle, RawHandle};
use std::path::Path;
use std::ptr;

/// Win32 打开末段重解析项本身的标志。
const OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// Win32 允许打开目录句柄的标志。
const BACKUP_SEMANTICS: u32 = 0x0200_0000;
/// 打开对象是重解析点时设置的文件属性。
const ATTRIBUTE_REPARSE_POINT: u32 = 0x400;
/// 用 GetFileType 确认普通磁盘对象的返回值。
const FILE_TYPE_DISK: u32 = 1;
/// 同步句柄要求的等待权限。
const SYNCHRONIZE: u32 = 0x0010_0000;
/// 重命名或删除已打开暂存文件所需的访问权。
const DELETE: u32 = 0x0001_0000;
/// 以已打开句柄写入与清刷暂存所需的通用权限。
const GENERIC_WRITE: u32 = 0x4000_0000;
/// 允许相对父目录创建新文件。
const FILE_ADD_FILE: u32 = 0x0002;
/// 允许解析父目录内相对名称。
const FILE_TRAVERSE: u32 = 0x0020;
/// 允许按句柄验证目录属性。
const FILE_READ_ATTRIBUTES: u32 = 0x0080;
/// 按 Windows 常规大小写语义解析暂存名称。
const OBJ_CASE_INSENSITIVE: u32 = 0x40;
/// NT 排他创建 disposition，已有同名文件时失败。
const FILE_CREATE: u32 = 2;
/// NT 句柄采用同步 I/O，满足标准库 File 的使用前提。
const FILE_SYNCHRONOUS_IO_NONALERT: u32 = 0x20;
/// 要求暂存对象是文件。
const FILE_NON_DIRECTORY_FILE: u32 = 0x40;
/// NT 创建时禁止跟随末段重解析点。
const FILE_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
/// 暂存文件使用普通属性。
const FILE_ATTRIBUTE_NORMAL: u32 = 0x80;
/// NT 句柄相对重命名信息类。
const FILE_RENAME_INFORMATION: u32 = 10;
/// NT 句柄相对删除信息类。
const FILE_DISPOSITION_INFORMATION: u32 = 13;

#[repr(C)]
/// NT 借用的 UTF-16 末段名称。
struct UnicodeString {
    length: u16,
    maximum_length: u16,
    buffer: *const u16,
}

#[repr(C)]
/// NT 对象属性，使用父目录句柄作为解析根。
struct ObjectAttributes {
    length: u32,
    root_directory: RawHandle,
    object_name: *const UnicodeString,
    attributes: u32,
    security_descriptor: *const c_void,
    security_quality_of_service: *const c_void,
}

#[repr(C)]
#[derive(Default)]
/// NT 同步 I/O 状态与信息返回区。
struct IoStatus {
    status_or_pointer: usize,
    information: usize,
}

#[repr(C)]
/// 固定有界缓冲中的 FILE_RENAME_INFORMATION。
struct RenameInformation {
    replace_if_exists: u8,
    root_directory: RawHandle,
    name_bytes: u32,
    name: [u16; 4_096],
}

#[link(name = "ntdll")]
unsafe extern "system" {
    fn NtCreateFile(
        handle: *mut RawHandle,
        access: u32,
        attributes: *const ObjectAttributes,
        status: *mut IoStatus,
        allocation_size: *const i64,
        file_attributes: u32,
        share_access: u32,
        disposition: u32,
        options: u32,
        ea_buffer: *const c_void,
        ea_length: u32,
    ) -> i32;
    fn NtSetInformationFile(
        handle: RawHandle,
        status: *mut IoStatus,
        information: *const c_void,
        length: u32,
        file_information_class: u32,
    ) -> i32;
    fn RtlNtStatusToDosError(status: i32) -> u32;
}

#[link(name = "kernel32")]
unsafe extern "system" {
    fn GetFileType(file: RawHandle) -> u32;
}

/// 将失败 NTSTATUS 转换为可由已有 FS 通道报告的宿主错误。
fn status_result(status: i32) -> io::Result<()> {
    if status >= 0 {
        return Ok(());
    }
    // SAFETY: NTSTATUS 按值传入，接口不解引用调用者存储。
    Err(io::Error::from_raw_os_error(
        unsafe { RtlNtStatusToDosError(status) } as i32,
    ))
}

/// 打开末段对象自身，以便在同一文件句柄上拒绝重解析点。
pub(super) fn open_input(path: &Path) -> io::Result<File> {
    OpenOptions::new()
        .read(true)
        .custom_flags(OPEN_REPARSE_POINT)
        .open(path)
}

/// 结合 NT 对象类型和文件属性核对普通磁盘文件。
pub(super) fn ordinary_file(file: &File, metadata: &Metadata) -> bool {
    // SAFETY: File 在调用完成前保有句柄。
    let file_type = unsafe { GetFileType(file.as_raw_handle()) };
    file_type == FILE_TYPE_DISK && metadata.file_attributes() & ATTRIBUTE_REPARSE_POINT == 0
}

/// 保持目录句柄，将暂存和提交绑定到该目录对象。
pub(super) fn open_directory(path: &Path) -> io::Result<File> {
    let file = OpenOptions::new()
        .access_mode(SYNCHRONIZE | FILE_ADD_FILE | FILE_TRAVERSE | FILE_READ_ATTRIBUTES)
        .custom_flags(BACKUP_SEMANTICS)
        .open(path)?;
    if !file.metadata()?.is_dir() {
        return Err(io::ErrorKind::NotADirectory.into());
    }
    Ok(file)
}

/// 要求目标能由 NT 单段名称和 Win32 常规路径表达。
pub(super) fn check_destination(name: &str) -> crate::RuntimeResult<()> {
    // NT 相对文件名必须是一个目录项，拒绝 DOS 会改写的名称以及流名。
    super::super::path::validate_component(name).map_err(|_| super::Error::InvalidArgument.into())
}

/// 以 NT 相对名称排他创建带写入和删除权限的暂存句柄。
pub(super) fn create(directory: &File, name: &str) -> io::Result<File> {
    let mut buffer = [0; 12];
    for (slot, word) in buffer.iter_mut().zip(name.encode_utf16()) {
        *slot = word;
    }
    debug_assert_eq!(name.len(), buffer.len());
    let length = size_of::<[u16; 12]>() as u16;
    let object_name = UnicodeString {
        length,
        maximum_length: length,
        buffer: buffer.as_ptr(),
    };
    let attributes = ObjectAttributes {
        length: size_of::<ObjectAttributes>() as u32,
        root_directory: directory.as_raw_handle(),
        object_name: &object_name,
        attributes: OBJ_CASE_INSENSITIVE,
        security_descriptor: ptr::null(),
        security_quality_of_service: ptr::null(),
    };
    let mut handle = ptr::null_mut();
    let mut status = IoStatus::default();
    // SAFETY: 名称是单个目录项。同步打开期间目录和输入/输出缓冲区均有效。
    status_result(unsafe {
        NtCreateFile(
            &mut handle,
            SYNCHRONIZE | DELETE | GENERIC_WRITE,
            &attributes,
            &mut status,
            ptr::null(),
            FILE_ATTRIBUTE_NORMAL,
            0,
            FILE_CREATE,
            FILE_NON_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_NONALERT | FILE_OPEN_REPARSE_POINT,
            ptr::null(),
            0,
        )
    })?;
    // SAFETY: 成功返回的同步句柄由调用方独占，转换转交其关闭责任。
    Ok(unsafe { File::from_raw_handle(handle) })
}

/// 通过暂存句柄与目标目录句柄执行一次无覆盖发布。
pub(super) fn publish(
    directory: &File,
    file: &File,
    _source: &str,
    target: &str,
) -> io::Result<()> {
    let mut rename = RenameInformation {
        replace_if_exists: 0,
        root_directory: directory.as_raw_handle(),
        name_bytes: 0,
        name: [0; 4_096],
    };
    for (slot, word) in rename.name.iter_mut().zip(target.encode_utf16()) {
        *slot = word;
        rename.name_bytes += 2;
    }
    let length = (offset_of!(RenameInformation, name) as u32 + rename.name_bytes).max(24);
    let mut status = IoStatus::default();
    // SAFETY: 两个句柄有效。使用单个相对目录项，ReplaceIfExists 为 false。
    status_result(unsafe {
        NtSetInformationFile(
            file.as_raw_handle(),
            &mut status,
            ptr::from_ref(&rename).cast(),
            length,
            FILE_RENAME_INFORMATION,
        )
    })
}

/// 以暂存句柄设置删除，关闭时完成回收。
pub(super) fn discard(_directory: &File, file: &File, _name: &str) -> io::Result<()> {
    let mut status = IoStatus::default();
    let delete: u8 = 1;
    // SAFETY: FILE_DISPOSITION_INFORMATION 接收一个 BOOLEAN，删除绑定于暂存句柄。
    status_result(unsafe {
        NtSetInformationFile(
            file.as_raw_handle(),
            &mut status,
            ptr::from_ref(&delete).cast(),
            1,
            FILE_DISPOSITION_INFORMATION,
        )
    })
}
