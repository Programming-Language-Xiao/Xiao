//! Preflight for trusted local directories. This is not a sandbox VFS.

use std::fs::{self, OpenOptions};
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use xiao_runtime_db::Error;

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

/// Resolve a trusted local file path, validate journal sidecars and create the file only when requested.
pub(super) fn file(input: &str, create: bool, readonly: bool) -> Result<PathBuf, Error> {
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
    let absolute = std::path::absolute(path).map_err(|_| Error::Open)?;
    let text = absolute.to_str().ok_or(Error::Invalid)?;
    if text.len() > 4096 {
        return Err(Error::Invalid);
    }
    if ["-wal", "-shm", "-journal"]
        .iter()
        .any(|suffix| text.to_ascii_lowercase().ends_with(suffix))
    {
        return Err(Error::Invalid);
    }
    for parent in absolute.ancestors().skip(1) {
        if !metadata(parent)?.is_some_and(|m| m.is_dir()) {
            return Err(Error::Open);
        }
    }
    for suffix in ["-wal", "-shm", "-journal"] {
        if metadata(Path::new(&format!("{text}{suffix}")))?
            .is_some_and(|meta| !meta.is_file() || suffix != "-journal" || readonly)
        {
            return Err(Error::Unsupported);
        }
    }
    match metadata(&absolute)? {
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
            options.open(&absolute).map_err(|_| Error::Open)?;
        }
    }
    Ok(absolute)
}
