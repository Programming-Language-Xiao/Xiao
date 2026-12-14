//! Content-bound link inputs and fail-closed immutable package admission.
use super::{failure, file_digest};
use crate::Result;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

/// Inspect protected-package ownership without weakening missing-path failures.
/// Proof limitations are accepted only under the recorded trusted local 23B assumption.
pub(crate) fn require_immutable(path: &Path) -> Result<()> {
    // Even accepted proof limitations cannot turn missing/unreadable inputs into success.
    std::fs::canonicalize(path).map_err(|_| failure(3, "immutable-input-path"))?;
    match protected_path_proof(path) {
        Ok(()) => Ok(()),
        Err(crate::CodegenError::Obfuscation {
            stage: "mutable-tool-or-link-input" | "immutable-package-proof-unavailable",
            ..
        }) => Ok(()),
        Err(error) => Err(error),
    }
}

/// Best-effort permission proof retained for diagnostics and controlled package deployment.
fn protected_path_proof(path: &Path) -> Result<()> {
    #[cfg(target_os = "linux")]
    {
        if unsafe { libc::getuid() != libc::geteuid() } {
            return Err(failure(3, "setuid-package-proof-unavailable"));
        }
        use std::os::unix::ffi::OsStrExt;
        use std::os::unix::fs::MetadataExt;
        let resolved =
            std::fs::canonicalize(path).map_err(|_| failure(3, "immutable-input-path"))?;
        for ancestor in path.ancestors().chain(resolved.ancestors()) {
            let metadata = std::fs::symlink_metadata(ancestor)
                .map_err(|_| failure(3, "immutable-input-parent"))?;
            // Only root-owned, non-group/world-writable packages; a caller able to
            // write/chmod as root or through an ACL cannot establish this guarantee.
            let name = std::ffi::CString::new(ancestor.as_os_str().as_bytes())
                .map_err(|_| failure(3, "immutable-input-path"))?;
            if metadata.uid() != 0
                || metadata.mode() & 0o022 != 0
                || unsafe { libc::access(name.as_ptr(), libc::W_OK) } == 0
            {
                return Err(failure(3, "mutable-tool-or-link-input"));
            }
        }
        Ok(())
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = path;
        Err(failure(3, "immutable-package-proof-unavailable"))
    }
}

/// Record whether the best-effort ownership proof succeeded, without exposing paths.
pub(super) fn protection_status(path: &Path) -> &'static str {
    if protected_path_proof(path).is_ok() {
        "protected-path-proof-passed"
    } else {
        "proof-unavailable-or-writable-trusted-local-assumption"
    }
}

/// Resolve a named library only inside the explicit, protected search directories.
/// Ambiguous matches and linker scripts cannot be treated as content-bound inputs.
pub(super) fn resolve_library(name: &str, directories: &[PathBuf]) -> Result<PathBuf> {
    if name.is_empty()
        || !name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"_+.-".contains(&b))
    {
        return Err(failure(3, "link-library-name"));
    }
    let tiers = if cfg!(windows) {
        vec![vec![format!("{name}.lib")]]
    } else if cfg!(target_os = "macos") {
        vec![
            vec![format!("lib{name}.dylib"), format!("lib{name}.tbd")],
            vec![format!("lib{name}.a")],
        ]
    } else {
        vec![vec![format!("lib{name}.so")], vec![format!("lib{name}.a")]]
    };
    for filenames in tiers {
        let mut found = std::collections::BTreeSet::new();
        for directory in directories {
            for filename in &filenames {
                let path = directory.join(filename);
                if path.is_file() {
                    found.insert(
                        std::fs::canonicalize(path)
                            .map_err(|_| failure(3, "link-library-resolve"))?,
                    );
                }
            }
        }
        if found.len() > 1 {
            return Err(failure(3, "unresolved-or-ambiguous-link-library"));
        }
        if let Some(path) = found.into_iter().next() {
            return Ok(path);
        }
    }
    Err(failure(3, "unresolved-or-ambiguous-link-library"))
}

/// Bind the entire explicit SDK/CRT library search inventory, including implicit defaults.
pub(super) fn directory_identity(directories: &[PathBuf]) -> Result<Value> {
    let mut result = Vec::new();
    for directory in directories {
        require_immutable(directory)?;
        let mut files = Vec::new();
        collect_directory(directory, directory, &mut files)?;
        result.push(json!({"files":files}));
    }
    Ok(json!(result))
}

fn collect_directory(root: &Path, directory: &Path, files: &mut Vec<Value>) -> Result<()> {
    let mut entries = std::fs::read_dir(directory)
        .map_err(|_| failure(3, "link-directory-read"))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<Vec<_>>>()
        .map_err(|_| failure(3, "link-directory-read"))?;
    entries.sort();
    for path in entries {
        let meta =
            std::fs::symlink_metadata(&path).map_err(|_| failure(3, "link-directory-read"))?;
        if meta.is_dir() {
            collect_directory(root, &path, files)?;
        } else if path.is_file() {
            require_immutable(&path)?;
            files.push(json!({"name":path.strip_prefix(root).map_err(|_|failure(3,"link-file-name"))?.to_string_lossy(),"sha256":file_digest(&path)?}));
        } else if !meta.file_type().is_symlink() {
            return Err(failure(3, "link-special-file"));
        }
        // Symlink directories are not implicit library search roots; resolved library
        // files are independently hashed. Do not recursively follow directory cycles.
    }
    Ok(())
}

/// Normalize only the frozen Unix and MSVC library token forms.
pub(super) fn library_name(argument: &str) -> Result<&str> {
    let lower = argument.to_ascii_lowercase();
    let name = if lower.starts_with("/defaultlib:") {
        &argument[12..]
    } else if let Some(name) = argument.strip_prefix("-l") {
        name
    } else if lower.ends_with(".lib") {
        argument
    } else {
        return Err(failure(3, "link-input-path"));
    };
    Ok(if name.to_ascii_lowercase().ends_with(".lib") {
        &name[..name.len() - 4]
    } else {
        name
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn msvc_directives_and_unix_names_normalize_without_accepting_unknown_flags() {
        assert_eq!(library_name("kernel32.lib").unwrap(), "kernel32");
        assert_eq!(library_name("/defaultlib:msvcrt").unwrap(), "msvcrt");
        assert_eq!(library_name("/DEFAULTLIB:MSVCRT.lib").unwrap(), "MSVCRT");
        assert_eq!(library_name("-lgcc_s").unwrap(), "gcc_s");
        assert!(library_name("/nodefaultlib:x").is_err());
        assert!(library_name("-Wl,other").is_err());
    }
    #[test]
    #[cfg(unix)]
    fn shared_library_precedes_archive_and_equal_priority_duplicates_reject() {
        let root = std::env::temp_dir().join(format!("xiao-link-priority-{}", std::process::id()));
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let shared = if cfg!(target_os = "macos") {
            "libdemo.tbd"
        } else {
            "libdemo.so"
        };
        std::fs::write(a.join("libdemo.a"), b"archive").unwrap();
        std::fs::write(a.join(shared), b"shared").unwrap();
        assert_eq!(
            resolve_library("demo", std::slice::from_ref(&a)).unwrap(),
            std::fs::canonicalize(a.join(shared)).unwrap()
        );
        std::fs::write(b.join(shared), b"other").unwrap();
        assert!(resolve_library("demo", &[a, b]).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn named_library_requires_one_content_path_and_changes_digest() {
        let root = std::env::temp_dir().join(format!("xiao-link-identity-{}", std::process::id()));
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let filename = if cfg!(windows) {
            "demo.lib"
        } else {
            "libdemo.a"
        };
        assert!(resolve_library("demo", std::slice::from_ref(&a)).is_err());
        std::fs::write(a.join(filename), b"first").unwrap();
        let path = resolve_library("demo", std::slice::from_ref(&a)).unwrap();
        let first = file_digest(&path).unwrap();
        std::fs::write(a.join(filename), b"second").unwrap();
        assert_ne!(first, file_digest(&path).unwrap());
        std::fs::write(b.join(filename), b"second").unwrap();
        assert!(resolve_library("demo", &[a, b]).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn trusted_local_assumption_accepts_proof_limitations_but_not_missing_paths() {
        let path = std::env::temp_dir().join(format!("xiao-mutable-tool-{}", std::process::id()));
        std::fs::write(&path, b"tool").unwrap();
        assert!(protected_path_proof(&path).is_err());
        assert!(require_immutable(&path).is_ok());
        std::fs::remove_file(path).unwrap();
        assert!(
            require_immutable(&std::env::temp_dir().join("missing-23b-trusted-input")).is_err()
        );
    }
}
