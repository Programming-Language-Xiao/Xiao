//! Content-bound link inputs and fail-closed immutable package admission.
use super::failure;
#[cfg(test)]
use super::file_digest;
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
    resolve_formats(directories, &tiers)
}

fn resolve_formats(directories: &[PathBuf], tiers: &[Vec<String>]) -> Result<PathBuf> {
    for directory in directories {
        for filenames in tiers {
            let mut found = std::collections::BTreeSet::new();
            for filename in filenames {
                let path = directory.join(filename);
                if path.is_file() {
                    found.insert(
                        std::fs::canonicalize(path)
                            .map_err(|_| failure(3, "link-library-resolve"))?,
                    );
                }
            }
            if found.len() > 1 {
                return Err(failure(3, "unresolved-or-ambiguous-link-library"));
            }
            if let Some(path) = found.into_iter().next() {
                return Ok(path);
            }
        }
    }
    Err(failure(3, "unresolved-or-ambiguous-link-library"))
}

/// Bind the entire explicit SDK/CRT library search inventory, including implicit defaults.
pub(super) fn directory_identity(
    directories: &[PathBuf],
    deadline: std::time::Instant,
) -> Result<Value> {
    let mut budget = super::identity_budget::Budget {
        deadline,
        nodes: 0,
        bytes: 0,
        max_nodes: 20000,
        max_bytes: 2 * 1024 * 1024 * 1024,
    };
    let mut seen = std::collections::BTreeSet::new();
    let mut result = Vec::new();
    for directory in directories {
        require_immutable(directory)?;
        let mut files = Vec::new();
        collect_directory(directory, directory, &mut files, &mut budget, &mut seen, 0)?;
        result.push(json!({"files":files}));
    }
    Ok(json!(result))
}

fn collect_directory(
    root: &Path,
    directory: &Path,
    files: &mut Vec<Value>,
    budget: &mut super::identity_budget::Budget,
    seen: &mut std::collections::BTreeSet<PathBuf>,
    depth: usize,
) -> Result<()> {
    budget.check()?;
    if depth > 16 {
        return Err(failure(7, "identity-directory-depth"));
    }
    if !seen
        .insert(std::fs::canonicalize(directory).map_err(|_| failure(3, "link-directory-read"))?)
    {
        return Err(failure(3, "identity-directory-cycle"));
    }
    let mut entries = Vec::new();
    for entry in std::fs::read_dir(directory).map_err(|_| failure(3, "link-directory-read"))? {
        let entry = entry.map_err(|_| failure(3, "link-directory-read"))?;
        budget.node()?;
        entries.push(entry.path());
    }
    entries.sort();
    for path in entries {
        let meta =
            std::fs::symlink_metadata(&path).map_err(|_| failure(3, "link-directory-read"))?;
        if meta.is_dir() {
            collect_directory(root, &path, files, budget, seen, depth + 1)?;
        } else if path.is_file() {
            require_immutable(&path)?;
            files.push(json!({"name":path.strip_prefix(root).map_err(|_|failure(3,"link-file-name"))?.to_string_lossy(),"sha256":budget.digest(&path)?}));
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
    fn per_directory_archive_shadows_later_shared_and_same_tier_conflict_rejects() {
        let root =
            std::env::temp_dir().join(format!("xiao-directory-choice-{}", std::process::id()));
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(a.join("libreview.a"), b"archive").unwrap();
        std::fs::write(b.join("libreview.so"), b"shared").unwrap();
        let dirs = vec![a.clone(), b];
        let tiers = vec![
            vec!["libreview.so".to_owned()],
            vec!["libreview.a".to_owned()],
        ];
        assert_eq!(
            resolve_formats(&dirs, &tiers).unwrap(),
            std::fs::canonicalize(a.join("libreview.a")).unwrap()
        );
        std::fs::write(a.join("libreview.so"), b"local shared").unwrap();
        assert_eq!(
            resolve_formats(&dirs, &tiers).unwrap(),
            std::fs::canonicalize(a.join("libreview.so")).unwrap()
        );
        std::fs::write(a.join("libreview.dylib"), b"mach").unwrap();
        std::fs::write(a.join("libreview.tbd"), b"stub").unwrap();
        assert!(
            resolve_formats(
                &dirs,
                &[vec![
                    "libreview.dylib".to_owned(),
                    "libreview.tbd".to_owned()
                ]]
            )
            .is_err()
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    #[cfg(target_os = "linux")]
    #[ignore = "requires fixed LLVM 23.1.7 toolchain"]
    fn pinned_lld_trace_matches_first_directory_archive_selection() {
        use std::process::Command;
        let sdk = Path::new("/root/23fix-sdk/LLVM-23.1.7-Linux-X64/bin");
        assert!(
            sdk.join("ld.lld").is_file(),
            "fixed lld required for this Linux probe"
        );
        let root = std::env::temp_dir().join(format!("xiao-r6-lld-{}", std::process::id()));
        let a = root.join("a");
        let b = root.join("b");
        std::fs::create_dir_all(&a).unwrap();
        std::fs::create_dir_all(&b).unwrap();
        std::fs::write(root.join("item.c"), "int review_symbol(void) {return 1;}\n").unwrap();
        let run = |tool: &str, args: Vec<String>| {
            let output = Command::new(sdk.join(tool))
                .args(&args)
                .env_remove("LIBRARY_PATH")
                .output()
                .unwrap();
            assert!(output.status.success(), "{output:?}");
            String::from_utf8(output.stdout).unwrap()
        };
        run(
            "clang",
            vec![
                "-c".into(),
                root.join("item.c").display().to_string(),
                "-o".into(),
                root.join("item.o").display().to_string(),
            ],
        );
        run(
            "llvm-ar",
            vec![
                "rcs".into(),
                a.join("libreview.a").display().to_string(),
                root.join("item.o").display().to_string(),
            ],
        );
        run(
            "ld.lld",
            vec![
                "-shared".into(),
                root.join("item.o").display().to_string(),
                "-o".into(),
                b.join("libreview.so").display().to_string(),
            ],
        );
        std::fs::write(root.join("script.so"), "GROUP ( -lreview )\n").unwrap();
        let selected = resolve_library("review", &[a.clone(), b.clone()]).unwrap();
        let trace = run(
            "ld.lld",
            vec![
                "-shared".into(),
                "--trace".into(),
                "-u".into(),
                "review_symbol".into(),
                root.join("script.so").display().to_string(),
                format!("-L{}", a.display()),
                format!("-L{}", b.display()),
                "-o".into(),
                root.join("out.so").display().to_string(),
            ],
        );
        println!("binder_selected={}\nlld_trace={trace}", selected.display());
        assert_eq!(
            selected,
            std::fs::canonicalize(a.join("libreview.a")).unwrap()
        );
        assert!(trace.contains(&selected.display().to_string()));
        assert!(!trace.contains(&b.join("libreview.so").display().to_string()));
        // Match the production env_clear/explicit -L contract. clang may append
        // defaults, but none may precede the fixed search roots.
        let driver = Command::new(sdk.join("clang"))
            .env_clear()
            .env("PATH", "/usr/bin:/bin")
            .args(["-###", "-shared", "-nostdlib"])
            .arg(format!("--ld-path={}", sdk.join("ld.lld").display()))
            .arg(root.join("script.so"))
            .arg(format!("-L{}", a.display()))
            .arg(format!("-L{}", b.display()))
            .arg("-o")
            .arg(root.join("out-driver.so"))
            .output()
            .unwrap();
        assert!(driver.status.success());
        let driver_text = String::from_utf8(driver.stderr).unwrap();
        println!("clean_clang_driver={driver_text}");
        let command = driver_text
            .lines()
            .find(|line| line.contains("ld.lld"))
            .unwrap();
        let first_search = command.find("\"-L").unwrap() + 1;
        assert!(command[first_search..].starts_with(&format!("-L{}", a.display())));
        assert!(
            command.find(&format!("-L{}", a.display())).unwrap()
                < command.find(&format!("-L{}", b.display())).unwrap()
        );
        let mut final_args = super::super::link_plan::arguments(
            &driver_text,
            &sdk.join("ld.lld"),
            &[a.clone(), b.clone()],
            crate::ObjectFormat::Elf,
        )
        .unwrap();
        assert_eq!(
            final_args
                .iter()
                .filter(|arg| arg.starts_with("-L"))
                .count(),
            2
        );
        final_args.extend([
            "--trace".to_owned(),
            "-u".to_owned(),
            "review_symbol".to_owned(),
        ]);
        let final_trace = run("ld.lld", final_args);
        println!("normalized_linker_trace={final_trace}");
        assert!(final_trace.contains(&selected.display().to_string()));
        assert!(!final_trace.contains(&b.join("libreview.so").display().to_string()));
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn inventory_enumeration_preserves_budget_diagnostic() {
        let root =
            std::env::temp_dir().join(format!("xiao-inventory-diagnostic-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("entry"), b"input").unwrap();
        for expired in [false, true] {
            let mut budget = super::super::identity_budget::Budget {
                deadline: if expired {
                    std::time::Instant::now()
                } else {
                    std::time::Instant::now() + std::time::Duration::from_secs(5)
                },
                nodes: 0,
                bytes: 0,
                max_nodes: 0,
                max_bytes: 100,
            };
            let error = collect_directory(
                &root,
                &root,
                &mut vec![],
                &mut budget,
                &mut std::collections::BTreeSet::new(),
                0,
            )
            .unwrap_err();
            assert!(
                matches!(
                    error,
                    crate::CodegenError::Obfuscation {
                        code: "X11-CLI-OBF-007",
                        stage: "identity-resource-budget",
                        ..
                    }
                ),
                "{error:?}"
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn inventory_small_limits_depth_timeout_and_symlink_directory_skip() {
        let root =
            std::env::temp_dir().join(format!("xiao-inventory-bounds-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("file"), b"123").unwrap();
        let budget = || super::super::identity_budget::Budget {
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(5),
            nodes: 0,
            bytes: 0,
            max_nodes: 1,
            max_bytes: 2,
        };
        assert!(
            collect_directory(
                &root,
                &root,
                &mut vec![],
                &mut budget(),
                &mut std::collections::BTreeSet::new(),
                0
            )
            .is_err()
        );
        let mut expired = budget();
        expired.deadline = std::time::Instant::now();
        assert!(
            collect_directory(
                &root,
                &root,
                &mut vec![],
                &mut expired,
                &mut std::collections::BTreeSet::new(),
                0
            )
            .is_err()
        );
        assert!(
            collect_directory(
                &root,
                &root,
                &mut vec![],
                &mut budget(),
                &mut std::collections::BTreeSet::new(),
                17
            )
            .is_err()
        );
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&root, root.join("loop")).unwrap();
            let mut b = budget();
            b.max_nodes = 10;
            b.max_bytes = 100;
            let mut files = vec![];
            collect_directory(
                &root,
                &root,
                &mut files,
                &mut b,
                &mut std::collections::BTreeSet::new(),
                0,
            )
            .unwrap();
            assert_eq!(files.len(), 1);
            let fifo = root.join("fifo");
            let name = std::ffi::CString::new(fifo.to_str().unwrap()).unwrap();
            assert_eq!(unsafe { libc::mkfifo(name.as_ptr(), 0o600) }, 0);
            assert!(
                collect_directory(
                    &root,
                    &root,
                    &mut vec![],
                    &mut b,
                    &mut std::collections::BTreeSet::new(),
                    0
                )
                .is_err()
            );
        }
        std::fs::remove_dir_all(root).unwrap();
    }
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
        assert_eq!(
            resolve_library("demo", &[a.clone(), b]).unwrap(),
            std::fs::canonicalize(a.join(shared)).unwrap()
        );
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
        assert_eq!(
            resolve_library("demo", &[a.clone(), b]).unwrap(),
            std::fs::canonicalize(a.join(filename)).unwrap()
        );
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
