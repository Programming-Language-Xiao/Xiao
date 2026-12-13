//! Compiled observer-v1 manifests derived from fixed 23A tools and observed source.
use super::{ObfuscationBuild, failure, file_digest};
use crate::{BuildRequest, LlvmModule, Result};
use serde::Deserialize;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::process::Command;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    role: String,
    path: PathBuf,
    sha256: String,
}
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Manifest {
    manifest_variant: String,
    parameters_version: u8,
    build_state: String,
    schema_version: u8,
    llvm: String,
    host: String,
    source_commit: String,
    source_tree: String,
    source_manifest_sha256: String,
    patches: Vec<String>,
    #[serde(default)]
    applied_content_tree_sha256: String,
    abi: String,
    files: Vec<File>,
    #[serde(default)]
    link_directories: Vec<PathBuf>,
}
/// A preflight-verified opt/plugin pair.
pub(super) struct Tools {
    opt: PathBuf,
    pub plugin: PathBuf,
    pub linker: PathBuf,
    pub link_directories: Vec<PathBuf>,
    pub identity: Value,
    deadline: std::time::Instant,
}
impl Tools {
    /// No shell, inherited user PATH, preload hooks or third-party output in diagnostics.
    pub fn run(&self, cwd: &Path, args: &[&str], number: usize, stage: &'static str) -> Result<()> {
        let mut command = Command::new(&self.opt);
        command.args(args).current_dir(cwd).env_clear();
        let directory = self
            .opt
            .parent()
            .ok_or_else(|| failure(3, "opt-directory"))?;
        #[cfg(windows)]
        {
            // Registered system directory, not an inherited DLL search path.
            let system = Path::new("C:/Windows");
            command
                .env("SystemRoot", system)
                .env("WINDIR", system)
                .env(
                    "PATH",
                    format!("{};C:/Windows/System32", directory.display()),
                )
                .env("TEMP", cwd)
                .env("TMP", cwd);
        }
        #[cfg(not(windows))]
        command
            .env("PATH", directory)
            .env("LANG", "C")
            .env("HOME", cwd)
            .env("TMPDIR", cwd);
        let result = super::process::run(&mut command, self.deadline, stage)?;
        if !result.status.success() {
            if result.status.code().is_none() || result.status.code().is_some_and(|n| n < 0) {
                return Err(failure(5, stage));
            }
            return Err(failure(number, stage));
        }
        Ok(())
    }
}
/// Match the exact compiled manifest and all recorded dependency content.
pub(super) fn preflight(request: &BuildRequest, plan: &ObfuscationBuild) -> Result<Tools> {
    let raw = if cfg!(all(target_os = "windows", target_arch = "x86_64")) {
        include_str!("windows.json")
    } else if cfg!(all(target_os = "linux", target_arch = "x86_64")) {
        include_str!("linux.json")
    } else if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        include_str!("macos.json")
    } else {
        return Err(failure(3, "unsupported-host"));
    };
    let manifest: Manifest = serde_json::from_str(raw).map_err(|_| failure(3, "fixed-manifest"))?;
    if manifest.schema_version != 1
        || manifest.manifest_variant != "23b-observer-v1"
        || manifest.parameters_version != 1
        || manifest.build_state != "ready"
        || manifest.source_manifest_sha256
            != "7df20a09919dd8ad86fdc7f5bbcf6deebbfb54d9630d2a7620241aaa79e28c3e"
        || manifest.applied_content_tree_sha256
            != "4f5272bc396043942f33bb77617eb16d595a5b57ca01aa01e5c002d12014d3dc"
        || manifest.patches
            != [
                "f54a85cd868fb7717d25e1a6ca3d8bac07d86aeefbcb05634dd78cc321ae6c2b",
                "59848628553611302b3f3517b2670538698e99ebe2517389e9d236c1f8e5e329",
            ]
        || manifest.llvm != "23.1.7"
        || manifest.source_commit != "fd20aaf2f8a14097b16552c0f8d7422cbe6105f1"
        || manifest.source_tree != "c18e4bc9fc2b770f7957dbbedddb15b32c7910ed"
        || request.options.target != crate::TargetDescription::host()
    {
        return Err(failure(3, "fixed-manifest-target"));
    }
    let find = |role: &str| {
        manifest
            .files
            .iter()
            .find(|f| f.role == role)
            .ok_or_else(|| failure(3, "manifest-role"))
    };
    let opt_file = find("opt")?;
    let opt = plan.opt.clone().unwrap_or_else(|| opt_file.path.clone());
    if opt.as_os_str().is_empty() || !opt.is_absolute() {
        return Err(failure(2, "opt-path"));
    }
    let plugin = find("plugin")?.path.clone();
    if !opt.is_file() || !plugin.is_file() {
        return Err(failure(2, "missing-tool"));
    }
    if std::fs::canonicalize(opt.parent().ok_or_else(|| failure(3, "opt-directory"))?).ok()
        != std::fs::canonicalize(
            opt_file
                .path
                .parent()
                .ok_or_else(|| failure(3, "opt-directory"))?,
        )
        .ok()
    {
        return Err(failure(3, "opt-dependency-directory"));
    }
    if file_digest(&opt)? != opt_file.sha256
        || file_digest(&request.toolchain.clang)? != find("clang")?.sha256
    {
        return Err(failure(3, "tool-digest"));
    }
    let mut files = Vec::new();
    for f in &manifest.files {
        let path = if f.role == "opt" {
            &opt
        } else if f.role == "clang" {
            &request.toolchain.clang
        } else {
            &f.path
        };
        if file_digest(path)? != f.sha256 {
            return Err(failure(3, "dependency-digest"));
        }
        files.push(json!({"role":f.role,"sha256":f.sha256}));
    }
    if let Some(path) = &request.toolchain.llvm_as {
        if file_digest(path)? != find("llvm-as")?.sha256 {
            return Err(failure(3, "verifier-digest"));
        }
    }
    if request
        .toolchain
        .native_static_libraries
        .iter()
        .any(|arg| arg.to_ascii_lowercase().contains("lto") || arg.starts_with('@'))
    {
        return Err(failure(9, "lto-or-response-file"));
    }
    Ok(Tools {
        deadline: plan.deadline,
        opt,
        plugin,
        linker: find("linker")?.path.clone(),
        link_directories: manifest.link_directories.clone(),
        identity: json!({"manifest_variant":manifest.manifest_variant,"parameters_version":manifest.parameters_version,"llvm":manifest.llvm,"host":manifest.host,
        "source_commit":manifest.source_commit,"source_tree":manifest.source_tree,
        "source_manifest_sha256":manifest.source_manifest_sha256,"patches":manifest.patches,"applied_content_tree_sha256":manifest.applied_content_tree_sha256,"abi":manifest.abi,"files":files,"budget":"23b-candidate-50x-64MiB-300s-1GiB-v1"}),
    })
}
/// Ordered link inputs; unreadable file identities never become cache sentinels.
pub(super) fn link_identity(request: &BuildRequest, module: &LlvmModule) -> Result<Value> {
    let mut archives = Vec::new();
    if module.uses_runtime {
        let path = request
            .toolchain
            .runtime_library
            .as_deref()
            .ok_or_else(|| failure(3, "runtime-missing"))?;
        if !path.is_absolute() {
            return Err(failure(3, "runtime-path"));
        }
        if module.runtime_components.iter().any(|p| p == "http") {
            let http = request
                .toolchain
                .http_library_path(path, request.options.target.object_format);
            reject_lto(&http)?;
            archives.push(file_digest(&http)?);
        }
        reject_lto(path)?;
        archives.push(file_digest(path)?);
    }
    let mut native = Vec::new();
    for arg in &request.toolchain.native_static_libraries {
        let path = Path::new(arg);
        if path.is_absolute() || path.is_file() {
            reject_lto(path)?;
            native.push(json!({"file_sha256":file_digest(path)?}));
        } else {
            // Preserve semantic order and duplicates; library names are not paths.
            if !arg.starts_with("-l")
                || !arg[2..]
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"_+.-".contains(&b))
            {
                return Err(failure(3, "link-input-path"));
            }
            native.push(json!({"argument":arg}));
        }
    }
    Ok(json!({"archives":archives,"native":native,"components":module.runtime_components}))
}

fn reject_lto(path: &Path) -> Result<()> {
    let bytes = std::fs::read(path).map_err(|_| failure(3, "link-input-read"))?;
    let bitcode =
        |b: &[u8]| b.starts_with(b"BC\xc0\xde") || b.starts_with(&[0xde, 0xc0, 0x17, 0x0b]);
    if bitcode(&bytes) {
        return Err(failure(9, "lto-input"));
    }
    if !bytes.starts_with(b"!<arch>\n") {
        return Ok(());
    }
    let mut at = 8usize;
    while at < bytes.len() {
        let header = bytes
            .get(at..at + 60)
            .ok_or_else(|| failure(3, "archive-header"))?;
        let size = std::str::from_utf8(&header[48..58])
            .ok()
            .and_then(|s| s.trim().parse::<usize>().ok())
            .ok_or_else(|| failure(3, "archive-size"))?;
        let start = at + 60;
        let member = bytes
            .get(
                start
                    ..start
                        .checked_add(size)
                        .ok_or_else(|| failure(3, "archive-size"))?,
            )
            .ok_or_else(|| failure(3, "archive-member"))?;
        let name_size = if header.starts_with(b"#1/") {
            std::str::from_utf8(&header[3..16])
                .ok()
                .and_then(|s| s.trim().parse::<usize>().ok())
                .ok_or_else(|| failure(3, "archive-name"))?
        } else {
            0
        };
        if bitcode(
            member
                .get(name_size..)
                .ok_or_else(|| failure(3, "archive-name"))?,
        ) {
            return Err(failure(9, "lto-archive-member"));
        }
        at = start + size + (size % 2);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn real_opt_invalid_ir_and_missing_registration_fail_closed() {
        let raw = if cfg!(target_os = "macos") {
            include_str!("macos.json")
        } else if cfg!(windows) {
            include_str!("windows.json")
        } else {
            include_str!("linux.json")
        };
        let manifest: Manifest = serde_json::from_str(raw).unwrap();
        if manifest.build_state != "ready" {
            return;
        }
        let opt = manifest
            .files
            .iter()
            .find(|f| f.role == "opt")
            .unwrap()
            .path
            .clone();
        if !opt.is_file() {
            return;
        }
        let tools = Tools {
            opt,
            plugin: PathBuf::new(),
            linker: PathBuf::new(),
            link_directories: vec![],
            identity: Value::Null,
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(20),
        };
        let root = super::super::Staging::new(&std::env::temp_dir().join("xiao-obf-injection.exe"))
            .unwrap();
        std::fs::write(
            root.0.join("invalid.ll"),
            "define void @bad() { ret i32 1 }\n",
        )
        .unwrap();
        assert!(matches!(
            tools.run(
                &root.0,
                &["-passes=verify", "-disable-output", "invalid.ll"],
                6,
                "invalid-ir-injection"
            ),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-006",
                ..
            })
        ));
        std::fs::write(
            root.0.join("valid.ll"),
            "define i32 @main() { ret i32 0 }\n",
        )
        .unwrap();
        assert!(matches!(
            tools.run(
                &root.0,
                &[
                    "-load-pass-plugin=missing-plugin",
                    "-passes=obfuscation,verify",
                    "-disable-output",
                    "valid.ll"
                ],
                4,
                "registration-injection"
            ),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-004",
                ..
            })
        ));
        assert!(!root.0.join("artifact.exe").exists());
    }
    #[test]
    fn isolated_crashing_process_maps_to_pass_crash() {
        let tools = Tools {
            opt: std::env::current_exe().unwrap(),
            plugin: PathBuf::new(),
            linker: PathBuf::new(),
            link_directories: vec![],
            identity: Value::Null,
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(20),
        };
        let root =
            super::super::Staging::new(&std::env::temp_dir().join("xiao-obf-crash.exe")).unwrap();
        assert!(matches!(
            tools.run(
                &root.0,
                &["--exact", "obfuscation::tests::crash_fixture", "--ignored"],
                4,
                "crash-injection"
            ),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-005",
                ..
            })
        ));
    }
}
