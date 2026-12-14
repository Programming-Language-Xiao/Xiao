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
    let filenames = if cfg!(windows) {
        vec![format!("{name}.lib")]
    } else if cfg!(target_os = "macos") {
        vec![
            format!("lib{name}.a"),
            format!("lib{name}.dylib"),
            format!("lib{name}.tbd"),
        ]
    } else {
        vec![format!("lib{name}.a"), format!("lib{name}.so")]
    };
    let mut found = std::collections::BTreeSet::new();
    for directory in directories {
        for filename in &filenames {
            let path = directory.join(filename);
            if path.is_file() {
                found.insert(
                    std::fs::canonicalize(path).map_err(|_| failure(3, "link-library-resolve"))?,
                );
            }
        }
    }
    if found.len() != 1 {
        return Err(failure(3, "unresolved-or-ambiguous-link-library"));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| failure(3, "link-library-resolve"))
}

/// Bind the entire explicit SDK/CRT library search inventory, including implicit defaults.
pub(super) fn directory_identity(directories: &[PathBuf]) -> Result<Value> {
    let mut result = Vec::new();
    for directory in directories {
        require_immutable(directory)?;
        let mut entries = std::fs::read_dir(directory)
            .map_err(|_| failure(3, "link-directory-read"))?
            .map(|entry| entry.map(|e| e.path()))
            .collect::<std::io::Result<Vec<_>>>()
            .map_err(|_| failure(3, "link-directory-read"))?;
        entries.sort();
        let mut files = Vec::new();
        for path in entries {
            // Nested search roots need an explicit package manifest, not a hidden scan.
            if path.is_dir() {
                return Err(failure(3, "nested-link-directory-unbound"));
            }
            require_immutable(&path)?;
            files.push(json!({"name":path.file_name().and_then(|s|s.to_str()).ok_or_else(||failure(3,"link-file-name"))?,"sha256":file_digest(&path)?}));
        }
        result.push(json!({"files":files}));
    }
    Ok(json!(result))
}

#[cfg(test)]
mod tests {
    use super::*;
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
