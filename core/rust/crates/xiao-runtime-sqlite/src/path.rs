//! Preflight for trusted local directories. This is not a sandbox VFS.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use xiao_runtime_db::{Error, FileIdentity};

/// Read metadata for a regular path, rejecting symlinks and Windows reparse points.
fn metadata(path: &Path) -> Result<Option<fs::Metadata>, Error> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err(Error::Denied);
                }
            }
            if meta.is_symlink() {
                return Err(Error::Denied);
            }
            Ok(Some(meta))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(_) => Err(Error::Open),
    }
}

/// Reject reserved device names, trailing dots or spaces, and disallowed path characters.
fn valid_name(name: &str) -> bool {
    let base = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end()
        .to_ascii_uppercase();
    !name.ends_with([' ', '.'])
        && !name.contains([':', '?', '*', '|', '"', '<', '>', '\\'])
        && !name.chars().any(char::is_control)
        && !matches!(
            base.as_str(),
            "CON" | "AUX" | "PRN" | "NUL" | "CONIN$" | "CONOUT$"
        )
        && !base
            .strip_prefix("COM")
            .or_else(|| base.strip_prefix("LPT"))
            .is_some_and(|suffix| {
                (suffix.len() == 1 && suffix.as_bytes()[0].is_ascii_digit())
                    || matches!(suffix, "\u{b9}" | "\u{b2}" | "\u{b3}")
            })
}

/// Validate path syntax without resolving the working directory or touching the filesystem.
pub(super) fn validate(input: &str) -> Result<&Path, Error> {
    let path = Path::new(input);
    if input.is_empty()
        || input.len() > 4096
        || input.contains('\0')
        || input.starts_with("//")
        || input.starts_with("\\\\")
        || input.ends_with(['/', '\\'])
        || path.file_name().is_none()
    {
        return Err(Error::Invalid);
    }
    for component in path.components() {
        match component {
            Component::Prefix(prefix)
                if !path.is_absolute() || !matches!(prefix.kind(), std::path::Prefix::Disk(_)) =>
            {
                return Err(Error::Invalid);
            }
            Component::ParentDir => return Err(Error::Invalid),
            Component::Normal(name) if !valid_name(name.to_str().ok_or(Error::Invalid)?) => {
                return Err(Error::Invalid);
            }
            _ => {}
        }
    }
    if path.has_root() && !path.is_absolute() {
        return Err(Error::Invalid);
    }
    Ok(path)
}

/// Resolve a trusted local file path, validate journal sidecars and create the file only when requested.
pub(super) struct OpenedPath {
    /// Normalized path passed to SQLite.
    pub(super) path: PathBuf,
    /// Whether this call created a previously absent file.
    pub(super) created: bool,
}

/// Resolve a trusted local file path, validate journal sidecars and create the file only when requested.
pub(super) fn file(input: &str, create: bool, readonly: bool) -> Result<OpenedPath, Error> {
    let path = validate(input)?;
    let absolute = std::path::absolute(path).map_err(|_| Error::Open)?;
    for parent in absolute.ancestors().skip(1) {
        if !metadata(parent)?.is_some_and(|m| m.is_dir()) {
            return Err(Error::Open);
        }
    }
    let existing = metadata(&absolute)?;
    #[cfg(windows)]
    let absolute = match &existing {
        Some(meta) if meta.is_file() => canonical_path(&absolute)?,
        None if create => canonical_path(absolute.parent().ok_or(Error::Invalid)?)?
            .join(absolute.file_name().ok_or(Error::Invalid)?),
        _ => absolute,
    };
    check_sidecars(&absolute, readonly)?;
    let mut created = false;
    match existing {
        Some(meta) if !meta.is_file() => return Err(Error::Denied),
        Some(meta) if (1..20).contains(&meta.len()) => return Err(Error::Corrupt),
        Some(_) => {}
        None if !create => return Err(Error::Open),
        None => {
            let mut options = OpenOptions::new();
            options.write(true).create_new(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.mode(0o600);
            }
            match options.open(&absolute) {
                Ok(_) => created = true,
                Err(error) if error.kind() == ErrorKind::AlreadyExists => {
                    if !metadata(&absolute)?.is_some_and(|meta| meta.is_file()) {
                        return Err(Error::Open);
                    }
                    #[cfg(windows)]
                    {
                        let actual = canonical_path(&absolute)?;
                        check_sidecars(&actual, readonly)?;
                        return Ok(OpenedPath {
                            path: actual,
                            created: false,
                        });
                    }
                }
                Err(_) => return Err(Error::Open),
            }
        }
    }
    Ok(OpenedPath {
        path: absolute,
        created,
    })
}

/// Check the sidecars of the spelling actually used by SQLite.
fn check_sidecars(path: &Path, readonly: bool) -> Result<(), Error> {
    let text = path.to_str().ok_or(Error::Invalid)?;
    validate(text)?;
    let lower = text.to_ascii_lowercase();
    for suffix in ["-wal", "-shm", "-journal"] {
        if lower.ends_with(suffix) {
            return Err(Error::Invalid);
        }
        if metadata(Path::new(&format!("{text}{suffix}")))?
            .is_some_and(|meta| !meta.is_file() || suffix != "-journal" || readonly)
        {
            return Err(Error::Unsupported);
        }
    }
    Ok(())
}

/// Use the normalized Windows file name so a DOS short-name alias cannot pick a different journal.
#[cfg(windows)]
fn canonical_path(path: &Path) -> Result<PathBuf, Error> {
    let canonical = fs::canonicalize(path).map_err(|_| Error::Open)?;
    if !matches!(canonical.components().next(), Some(Component::Prefix(prefix))
        if matches!(prefix.kind(), std::path::Prefix::VerbatimDisk(_)))
    {
        return Err(Error::Denied);
    }
    let text = canonical.to_str().ok_or(Error::Invalid)?;
    Ok(PathBuf::from(
        text.strip_prefix("\\\\?\\").ok_or(Error::Internal)?,
    ))
}

/// Read SQLite's accounting identity without opening a second SQLite connection.
#[cfg(unix)]
pub(super) fn identity(path: &Path) -> Result<FileIdentity, Error> {
    use std::os::unix::fs::MetadataExt;
    let meta = metadata(path)?
        .filter(fs::Metadata::is_file)
        .ok_or(Error::Open)?;
    // Distinct hard-link paths would give one database different journal names.
    if meta.nlink() != 1 {
        return Err(Error::Denied);
    }
    Ok(FileIdentity {
        volume: meta.dev(),
        file: u128::from(meta.ino()),
    })
}

/// Obtain the ID via an attributes-only Windows handle that shares read, write and delete access.
#[cfg(windows)]
pub(super) fn identity(path: &Path) -> Result<FileIdentity, Error> {
    use std::os::windows::{fs::OpenOptionsExt, io::AsRawHandle};

    if !metadata(path)?.is_some_and(|meta| meta.is_file()) {
        return Err(Error::Open);
    }
    let file = OpenOptions::new()
        .access_mode(0)
        .share_mode(7)
        .custom_flags(0x0020_0000)
        .open(path)
        .map_err(|_| Error::Open)?;
    opened_identity(file.as_raw_handle())
}

/// Obtain the full Windows volume/file ID from the live handle for accounting and open verification.
#[cfg(windows)]
pub(super) fn opened_identity(
    handle: std::os::windows::io::RawHandle,
) -> Result<FileIdentity, Error> {
    use std::ffi::c_void;
    use std::mem::MaybeUninit;

    /// Win32 FILE_ID_INFO with its full 128-bit file identifier.
    #[repr(C)]
    struct FileIdInfo {
        volume: u64,
        file: [u8; 16],
    }
    /// Win32 FILE_STANDARD_INFO, including the directory and hard-link count.
    #[repr(C)]
    struct FileStandardInfo {
        allocation_size: i64,
        end_of_file: i64,
        links: u32,
        delete_pending: u8,
        directory: u8,
    }
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetFileInformationByHandleEx(
            handle: *mut c_void,
            class: i32,
            data: *mut c_void,
            size: u32,
        ) -> i32;
    }
    /// Query one file information class and require Win32 to populate the whole structure.
    unsafe fn read<T>(handle: *mut c_void, class: i32) -> Result<T, Error> {
        let mut info = MaybeUninit::<T>::uninit();
        // SAFETY: the caller pairs the Win32 class with the corresponding repr(C) struct.
        let ok = unsafe {
            GetFileInformationByHandleEx(
                handle,
                class,
                info.as_mut_ptr().cast(),
                size_of::<T>() as u32,
            )
        };
        if ok == 0 {
            return Err(Error::Open);
        }
        // SAFETY: a successful call fills the selected structure.
        Ok(unsafe { info.assume_init() })
    }
    // SAFETY: both classes use the matching layout declared above and the handle is live.
    let standard: FileStandardInfo = unsafe { read(handle, 1) }?;
    if standard.links != 1 || standard.directory != 0 || standard.delete_pending != 0 {
        return Err(Error::Denied);
    }
    // SAFETY: class 18 is FileIdInfo.
    let id: FileIdInfo = unsafe { read(handle, 18) }?;
    Ok(FileIdentity {
        volume: id.volume,
        file: u128::from_le_bytes(id.file),
    })
}

/// File pools require an operating system identity supported by this component.
#[cfg(not(any(unix, windows)))]
pub(super) fn identity(_: &Path) -> Result<FileIdentity, Error> {
    Err(Error::Unsupported)
}
