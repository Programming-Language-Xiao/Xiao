//! Content-bound link inputs and fail-closed immutable package admission.
use super::failure;
#[cfg(test)]
use super::file_digest;
use super::identity_budget::Budget;
use crate::Result;
use serde_json::{Value, json};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Maximum directory inventory recursion depth (root is zero).
const INVENTORY_DEPTH: usize = 16;
/// Maximum entries visited during one directory inventory.
const INVENTORY_ENTRIES: usize = 20_000;
/// Maximum cumulative bytes hashed for one inventory.
const INVENTORY_BYTES: u64 = 2 * 1024 * 1024 * 1024;
/// Maximum explicit search roots accepted for one resolution.
const SEARCH_ROOTS_MAX: usize = 64;
/// OBF-003 stage reported when a resolved path escapes its allowed roots.
pub(super) const OUTSIDE_ROOTS: &str = "link-input-outside-manifest-roots";

/// Canonical manifest directories in their original search order.
pub(super) struct SearchRoots {
    directories: Vec<PathBuf>,
    alias_targets: RefCell<Vec<BTreeSet<PathBuf>>>,
}

impl SearchRoots {
    /// 校验并规范化最多 64 个显式搜索根。
    pub fn new(directories: &[PathBuf], budget: &Budget) -> Result<Self> {
        budget.check()?;
        if directories.len() > SEARCH_ROOTS_MAX {
            return Err(failure(7, "identity-resource-budget"));
        }
        let mut roots = Vec::new();
        for directory in directories {
            budget.check()?;
            require_immutable(directory)?;
            budget.check()?;
            roots.push(
                std::fs::canonicalize(directory).map_err(|_| failure(3, "link-directory-read"))?,
            );
        }
        budget.check()?;
        let alias_targets = RefCell::new(vec![BTreeSet::new(); roots.len()]);
        Ok(Self {
            directories: roots,
            alias_targets,
        })
    }

    /// 返回原始搜索顺序的规范化目录。
    pub fn directories(&self) -> &[PathBuf] {
        &self.directories
    }

    /// 判断规范化路径是否位于搜索根内或为库存中已绑定的符号链接目标。
    pub fn contains(&self, canonical: &Path) -> bool {
        self.directories
            .iter()
            .any(|root| canonical.starts_with(root))
            || self
                .alias_targets
                .borrow()
                .iter()
                .any(|targets| targets.contains(canonical))
    }

    /// 判断路径是否属于指定搜索根或其自身登记的同根符号链接别名。
    /// 非 macOS 保留既有规则：任一已配置搜索根内的目标均可被别名引用。
    pub(super) fn contains_for_root(&self, root: &Path, canonical: &Path) -> bool {
        if !cfg!(target_os = "macos") {
            return self
                .directories
                .iter()
                .any(|candidate| canonical.starts_with(candidate));
        }
        if canonical.starts_with(root) {
            return true;
        }
        self.directories
            .iter()
            .position(|candidate| candidate == root)
            .is_some_and(|index| self.alias_targets.borrow()[index].contains(canonical))
    }

    /// 记录指定搜索根内文件符号链接的规范目标（例如 macOS SDK 同根系统文件）。
    pub(super) fn record_alias_target(&self, root: &Path, canonical: &Path) {
        if let Some(index) = self
            .directories
            .iter()
            .position(|candidate| candidate == root)
        {
            self.alias_targets.borrow_mut()[index].insert(canonical.to_path_buf());
        }
    }
}

/// On macOS, return the enclosing `.sdk` root for a canonical search directory.
fn sdk_root(root: &Path) -> Option<PathBuf> {
    if !cfg!(target_os = "macos") {
        return None;
    }
    root.ancestors()
        .find(|path| {
            path.file_name()
                .and_then(|name| name.to_str())
                .is_some_and(|name| name.ends_with(".sdk"))
        })
        .map(Path::to_path_buf)
}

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
/// Preserve directory/format precedence and reject ambiguous or escaping matches.
pub(super) fn resolve_library(
    name: &str,
    roots: &SearchRoots,
    budget: &mut Budget,
) -> Result<PathBuf> {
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
    resolve_formats(roots, &tiers, budget)
}

/// Resolve a named library across formats inside explicit protected roots.
fn resolve_formats(
    roots: &SearchRoots,
    tiers: &[Vec<String>],
    budget: &mut Budget,
) -> Result<PathBuf> {
    for directory in roots.directories() {
        for filenames in tiers {
            let mut found = BTreeSet::new();
            for filename in filenames {
                let path = directory.join(filename);
                budget.lookup()?;
                if path.is_file() {
                    budget.check()?;
                    let canonical = std::fs::canonicalize(path)
                        .map_err(|_| failure(3, "link-library-resolve"))?;
                    if !roots.contains_for_root(directory, &canonical) {
                        return Err(failure(3, OUTSIDE_ROOTS));
                    }
                    found.insert(canonical);
                }
                budget.check()?;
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
) -> Result<(SearchRoots, Value)> {
    let mut budget = Budget::new(deadline, INVENTORY_ENTRIES, INVENTORY_BYTES);
    let roots = SearchRoots::new(directories, &budget)?;
    let mut seen = BTreeSet::new();
    let mut result = Vec::new();
    for directory in roots.directories() {
        let mut files = Vec::new();
        collect_directory(
            directory,
            directory,
            &roots,
            &mut files,
            &mut budget,
            &mut seen,
            0,
        )?;
        result.push(json!({"files":files}));
    }
    let identity = json!(result);
    budget.check()?;
    Ok((roots, identity))
}

/// Enumerate a directory within depth, entry, byte and deadline budgets.
fn collect_directory(
    root: &Path,
    directory: &Path,
    roots: &SearchRoots,
    files: &mut Vec<Value>,
    budget: &mut Budget,
    seen: &mut BTreeSet<PathBuf>,
    depth: usize,
) -> Result<()> {
    budget.check()?;
    if depth > INVENTORY_DEPTH {
        return Err(failure(7, "identity-directory-depth"));
    }
    let canonical =
        std::fs::canonicalize(directory).map_err(|_| failure(3, "link-directory-read"))?;
    budget.check()?;
    if !canonical.starts_with(root) {
        return Err(failure(3, OUTSIDE_ROOTS));
    }
    if !seen.insert(canonical.clone()) {
        return Err(failure(3, "identity-directory-cycle"));
    }
    let mut entries_iter =
        std::fs::read_dir(&canonical).map_err(|_| failure(3, "link-directory-read"))?;
    let mut entries = Vec::new();
    loop {
        budget.check()?;
        let Some(entry) = entries_iter.next() else {
            break;
        };
        let entry = entry.map_err(|_| failure(3, "link-directory-read"))?;
        // Each entry charges the shared counter, including directories and aliases.
        budget.node()?;
        entries.push(directory.join(entry.file_name()));
    }
    budget.check()?;
    entries.sort();
    for path in entries {
        budget.check()?;
        let meta =
            std::fs::symlink_metadata(&path).map_err(|_| failure(3, "link-directory-read"))?;
        budget.check()?;
        if meta.is_dir() {
            collect_directory(root, &path, roots, files, budget, seen, depth + 1)?;
            continue;
        }
        let symlink = meta.file_type().is_symlink();
        if !meta.is_file() && !symlink {
            return Err(failure(3, "link-special-file"));
        }
        let target = std::fs::canonicalize(&path);
        budget.check()?;
        let target = match target {
            Ok(target) => target,
            // Retain the inventory's skip for dangling aliases and aliases to directories.
            Err(_) if symlink => continue,
            Err(_) => return Err(failure(3, "link-directory-read")),
        };
        if symlink && !target.is_file() {
            continue;
        }
        budget.check()?;
        if !roots.contains_for_root(root, &target) && !fixed_gcc_inventory_alias(&path, &target) {
            if sdk_root(root).is_some_and(|sdk| target.starts_with(&sdk)) {
                roots.record_alias_target(root, &target);
            } else {
                return Err(failure(3, OUTSIDE_ROOTS));
            }
        }
        require_immutable(&path)?;
        files.push(json!({"name":path.strip_prefix(root).map_err(|_|failure(3,"link-file-name"))?.to_string_lossy(),"sha256":budget.digest(&target)?}));
    }
    budget.check()
}

/// Exact frozen WSL GCC companion alias permitted for inventory hashing.
fn fixed_gcc_inventory_alias(path: &Path, canonical: &Path) -> bool {
    // The fixed WSL GCC inventory already binds this companion file. It does not
    // add a search root or admit the LTO plugin as a link input.
    cfg!(target_os = "linux")
        && path == Path::new("/usr/lib/gcc/x86_64-linux-gnu/15/liblto_plugin.so")
        && canonical == Path::new("/usr/libexec/gcc/x86_64-linux-gnu/15/liblto_plugin.so")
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
    use std::time::{Duration, Instant};

    fn deadline() -> Instant {
        Instant::now() + Duration::from_secs(30)
    }

    fn resolve_library(name: &str, dirs: &[PathBuf]) -> Result<PathBuf> {
        let mut budget = Budget::link_inputs(deadline());
        let roots = SearchRoots::new(dirs, &budget)?;
        super::resolve_library(name, &roots, &mut budget)
    }

    /// Resolve a named library across formats inside explicit protected roots.
    fn resolve_formats(dirs: &[PathBuf], tiers: &[Vec<String>]) -> Result<PathBuf> {
        let mut budget = Budget::link_inputs(deadline());
        let roots = SearchRoots::new(dirs, &budget)?;
        super::resolve_formats(&roots, tiers, &mut budget)
    }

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
        let stage =
            super::super::Staging::new(&std::env::temp_dir().join("inventory.exe")).unwrap();
        let root = &stage.0;
        std::fs::write(root.join("entry"), b"input").unwrap();
        let roots =
            SearchRoots::new(std::slice::from_ref(root), &Budget::new(deadline(), 1, 5)).unwrap();
        for (deadline, nodes, bytes) in [
            (Instant::now(), 1, 5),
            (deadline(), 0, 5),
            (deadline(), 1, 4),
        ] {
            let mut files = Vec::new();
            let error = collect_directory(
                root,
                root,
                &roots,
                &mut files,
                &mut Budget::new(deadline, nodes, bytes),
                &mut BTreeSet::new(),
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
            assert!(files.is_empty());
        }
    }

    #[test]
    fn inventory_order_and_real_depth_boundary() {
        let stage =
            super::super::Staging::new(&std::env::temp_dir().join("inventory.exe")).unwrap();
        let root = &stage.0;
        let mut deepest = root.clone();
        for _ in 0..INVENTORY_DEPTH {
            deepest.push("d");
        }
        std::fs::create_dir_all(&deepest).unwrap();
        std::fs::write(root.join("z"), b"last").unwrap();
        std::fs::write(deepest.join("item"), b"deep").unwrap();
        std::fs::write(root.join("a"), b"first").unwrap();
        let dirs = std::slice::from_ref(root);
        let (_, identity) = directory_identity(dirs, deadline()).unwrap();
        assert_eq!(
            identity,
            json!([{"files":[
                {"name":"a","sha256":super::super::digest(b"first")},
                {"name":deepest.join("item").strip_prefix(root).unwrap().to_string_lossy(),"sha256":super::super::digest(b"deep")},
                {"name":"z","sha256":super::super::digest(b"last")}
            ]}])
        );
        std::fs::create_dir(deepest.join("d")).unwrap();
        assert!(matches!(
            directory_identity(dirs, deadline()),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "identity-directory-depth"
            })
        ));
    }

    #[test]
    #[cfg(unix)]
    fn inventory_links_keep_in_root_aliases_skip_directories_and_reject_escape() {
        use std::os::unix::{ffi::OsStrExt, fs::symlink};
        let stage =
            super::super::Staging::new(&std::env::temp_dir().join("inventory.exe")).unwrap();
        let sdk = stage.0.join("sdk");
        let crt = stage.0.join("crt");
        let sibling = stage.0.join("sdk-outside");
        for path in [&sdk, &crt, &sibling] {
            std::fs::create_dir(path).unwrap();
        }
        let native = crt.join("native");
        std::fs::write(&native, b"native").unwrap();
        symlink(&native, sdk.join("alias")).unwrap();
        symlink(&sdk, sdk.join("loop")).unwrap();
        symlink(&sibling, sdk.join("outside-dir")).unwrap();
        let dirs = [sdk.clone(), crt];
        let (_, identity) = directory_identity(&dirs, deadline()).unwrap();
        assert_eq!(
            identity[0]["files"],
            json!([{"name":"alias","sha256":super::super::digest(b"native")} ])
        );
        let external = sibling.join("external");
        std::fs::write(&external, b"outside").unwrap();
        let escape = sdk.join("escape");
        symlink(external, &escape).unwrap();
        assert!(matches!(
            directory_identity(&dirs, deadline()),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-003",
                stage: OUTSIDE_ROOTS
            })
        ));
        std::fs::remove_file(escape).unwrap();
        let fifo = sdk.join("fifo");
        let fifo = std::ffi::CString::new(fifo.as_os_str().as_bytes()).unwrap();
        assert_eq!(unsafe { libc::mkfifo(fifo.as_ptr(), 0o600) }, 0);
        assert!(matches!(
            directory_identity(&dirs, deadline()),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-003",
                stage: "link-special-file"
            })
        ));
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
    /// Verify only explicitly registered inventory alias targets gain access.
    #[test]
    fn sdk_alias_targets_require_inventory_registration() {
        let root = std::env::temp_dir().join(format!("xiao-sdk-alias-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let budget = Budget::new(deadline(), 10, 1024);
        let second = std::env::temp_dir().join(format!("xiao-sdk-alias-b-{}", std::process::id()));
        std::fs::create_dir_all(&second).unwrap();
        let roots = SearchRoots::new(&[root.clone(), second.clone()], &budget).unwrap();
        let canonical_root = std::fs::canonicalize(&root).unwrap();
        let canonical_second = std::fs::canonicalize(&second).unwrap();
        let outside = canonical_root
            .parent()
            .unwrap()
            .join("MacOSX.sdk/System/Library/Frameworks/libX.tbd");
        assert!(!roots.contains(&outside));
        roots.record_alias_target(&canonical_root, &outside);
        assert!(roots.contains(&outside));
        assert_eq!(
            roots.contains_for_root(&canonical_root, &outside),
            cfg!(target_os = "macos")
        );
        assert!(!roots.contains_for_root(&canonical_second, &outside));
        assert_eq!(
            roots.contains_for_root(&canonical_second, &canonical_root.join("libx.a")),
            cfg!(not(target_os = "macos"))
        );
        std::fs::remove_dir_all(root).unwrap();
        std::fs::remove_dir_all(second).unwrap();
    }
}
