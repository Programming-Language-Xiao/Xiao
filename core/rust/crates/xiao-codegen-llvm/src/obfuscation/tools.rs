//! Compiled observer-v1 manifests derived from fixed 23A tools and observed source.
use super::identity_budget::Budget;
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
    #[serde(default)]
    link_inputs: Vec<PathBuf>,
    #[serde(default)]
    http_link_inputs: Vec<PathBuf>,
    #[serde(default)]
    link_inputs_before: Vec<PathBuf>,
    #[serde(default)]
    link_inputs_after: Vec<PathBuf>,
}
/// A preflight-verified opt/plugin pair.
pub(super) struct Tools {
    opt: PathBuf,
    /// 固定 observer 清单中已核验内容摘要的插件路径，仅供隔离 opt 进程加载。
    pub plugin: PathBuf,
    /// 已核验摘要的目标链接器路径，传给 clang 的显式链接器参数，不回退 PATH 搜索。
    pub linker: PathBuf,
    /// 固定清单登记的目标原生库搜索目录，按清单顺序用于对象链接，不作为插件加载路径。
    pub link_directories: Vec<PathBuf>,
    /// 不含安装绝对路径的工具、依赖、源码补丁与策略身份，纳入内嵌产物身份和缓存键。
    pub identity: Value,
    /// Explicit startup/default-library files from the fixed platform plan.
    pub link_inputs: Vec<PathBuf>,
    /// Content-bound system inputs used only by modules selecting HTTP.
    pub http_link_inputs: Vec<PathBuf>,
    /// Content-bound startup inputs placed before Runtime/native libraries.
    pub link_inputs_before: Vec<PathBuf>,
    /// Content-bound termination inputs placed after every native library.
    pub link_inputs_after: Vec<PathBuf>,
    deadline: std::time::Instant,
    checked_files: Vec<(PathBuf, String)>,
}
impl Tools {
    fn recheck(&self) -> Result<()> {
        for (path, digest) in &self.checked_files {
            super::inputs::require_immutable(path)?;
            if file_digest(path)? != *digest {
                return Err(failure(3, "tool-changed-before-or-after-execution"));
            }
        }
        Ok(())
    }
    /// No shell, inherited user PATH, preload hooks or third-party output in diagnostics.
    pub fn run(&self, cwd: &Path, args: &[&str], number: usize, stage: &'static str) -> Result<()> {
        self.recheck()?;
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
        self.recheck()?;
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
    let mut checked_files = Vec::new();
    for f in &manifest.files {
        let path = if f.role == "opt" {
            &opt
        } else if f.role == "clang" {
            &request.toolchain.clang
        } else {
            &f.path
        };
        super::inputs::require_immutable(path)?;
        if file_digest(path)? != f.sha256 {
            return Err(failure(3, "dependency-digest"));
        }
        files.push(json!({"role":f.role,"sha256":f.sha256,"path_protection":super::inputs::protection_status(path)}));
        checked_files.push((path.clone(), f.sha256.clone()));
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
        link_inputs: manifest.link_inputs.clone(),
        http_link_inputs: manifest.http_link_inputs.clone(),
        link_inputs_before: manifest.link_inputs_before.clone(),
        link_inputs_after: manifest.link_inputs_after.clone(),
        checked_files,
        deadline: plan.deadline,
        opt,
        plugin,
        linker: find("linker")?.path.clone(),
        link_directories: manifest.link_directories.clone(),
        identity: json!({"environment_assumption":"23b-trusted-local-r3-accepted-v1","path_protection":"best-effort-not-immutable-execution-proof","manifest_variant":manifest.manifest_variant,"parameters_version":manifest.parameters_version,"llvm":manifest.llvm,"host":manifest.host,
        "source_commit":manifest.source_commit,"source_tree":manifest.source_tree,
        "source_manifest_sha256":manifest.source_manifest_sha256,"patches":manifest.patches,"applied_content_tree_sha256":manifest.applied_content_tree_sha256,"abi":manifest.abi,"files":files,"budget":super::process::BUDGET_POLICY}),
    })
}
/// Ordered link inputs; unreadable file identities never become cache sentinels.
pub(super) fn link_identity(
    request: &BuildRequest,
    module: &LlvmModule,
    tools: &Tools,
) -> Result<(Value, Vec<String>)> {
    let directories = &tools.link_directories;
    let deadline = tools.deadline;
    if directories.is_empty() {
        return Err(failure(3, "implicit-sdk-search-unbound"));
    }
    let (roots, search_identity) = super::inputs::directory_identity(directories, deadline)?;
    let mut script_budget = Budget::link_inputs(deadline);
    let mut archives = Vec::new();
    if module.uses_runtime {
        script_budget.check()?;
        let path = request
            .toolchain
            .runtime_library
            .as_deref()
            .ok_or_else(|| failure(3, "runtime-missing"))?;
        if !path.is_absolute() {
            return Err(failure(3, "runtime-path"));
        }
        super::inputs::require_immutable(path)?;
        if module.runtime_components.iter().any(|p| p == "http") {
            script_budget.check()?;
            let http = request
                .toolchain
                .http_library_path(path, request.options.target.object_format);
            super::inputs::require_immutable(&http)?;

            archives.push(super::link_text::bind_budget(
                &http,
                &roots,
                &mut script_budget,
            )?);
        }

        archives.push(super::link_text::bind_budget(
            path,
            &roots,
            &mut script_budget,
        )?);
    }
    let mut native = Vec::new();
    let mut resolved_args = Vec::new();
    for arg in &request.toolchain.native_static_libraries {
        script_budget.check()?;
        let path = Path::new(arg);
        if path.is_absolute() || path.is_file() {
            if !path.is_absolute() {
                return Err(failure(3, "relative-link-input"));
            }
            super::inputs::require_immutable(path)?;
            native.push(
                json!({"input":super::link_text::bind_budget(path,&roots,&mut script_budget)?}),
            );
            resolved_args.push(path.to_string_lossy().into_owned());
        } else {
            let name = super::inputs::library_name(arg)?;
            let resolved = super::inputs::resolve_library(name, &roots, &mut script_budget)?;
            super::inputs::require_immutable(&resolved)?;
            native.push(
                json!({"argument":arg,"input":super::link_text::bind_budget(&resolved,&roots,&mut script_budget)?}),
            );
            resolved_args.push(resolved.to_string_lossy().into_owned());
        }
    }
    for path in &tools.link_inputs {
        script_budget.check()?;
        super::inputs::require_immutable(path)?;
        native.push(
            json!({"explicit_plan_input":super::link_text::bind_budget(path,&roots,&mut script_budget)?}),
        );
        resolved_args.push(path.to_string_lossy().into_owned());
    }
    let mut http_inputs = Vec::new();
    if module.runtime_components.iter().any(|p| p == "http") {
        for path in &tools.http_link_inputs {
            script_budget.check()?;
            if !path.is_absolute() {
                return Err(failure(3, "relative-link-input"));
            }
            super::inputs::require_immutable(path)?;
            http_inputs.push(super::link_text::bind_budget(
                path,
                &roots,
                &mut script_budget,
            )?);
            resolved_args.push(path.to_string_lossy().into_owned());
        }
    }
    let before_identity = tools
        .link_inputs_before
        .iter()
        .map(|p| super::link_text::bind_budget(p, &roots, &mut script_budget))
        .collect::<Result<Vec<_>>>()?;
    let after_identity = tools
        .link_inputs_after
        .iter()
        .map(|p| super::link_text::bind_budget(p, &roots, &mut script_budget))
        .collect::<Result<Vec<_>>>()?;
    let mut identity = json!({"before":before_identity,"after":after_identity,"archives":archives,"native":native,"sdk_crt_search_inputs":search_identity,"components":module.runtime_components});
    if module.runtime_components.iter().any(|p| p == "http") {
        identity["http_inputs"] = json!(http_inputs);
    }
    script_budget.check()?;
    Ok((identity, resolved_args))
}

#[cfg(test)]
fn reject_lto(path: &Path) -> Result<()> {
    super::link_text::bind(
        path,
        &[],
        std::time::Instant::now() + std::time::Duration::from_secs(30),
    )
    .map(|_| ())
}

pub(super) fn reject_native(bytes: &[u8], budget: &Budget) -> Result<()> {
    budget.check()?;
    let bitcode =
        |b: &[u8]| b.starts_with(b"BC\xc0\xde") || b.starts_with(&[0xde, 0xc0, 0x17, 0x0b]);
    if bitcode(bytes) {
        return Err(failure(9, "lto-input"));
    }
    if !bytes.starts_with(b"!<arch>\n") {
        // Linker scripts, thin archives and text stubs can reference files not
        // represented by this digest. Admit only self-contained native formats.
        let native = bytes.starts_with(b"\x7fELF")
            || bytes.starts_with(b"MZ")
            || bytes.starts_with(&[0x64, 0x86])
            || bytes.starts_with(&[0x64, 0xaa])
            || [
                [0xcf, 0xfa, 0xed, 0xfe],
                [0xfe, 0xed, 0xfa, 0xcf],
                [0xca, 0xfe, 0xba, 0xbe],
                [0xbe, 0xba, 0xfe, 0xca],
            ]
            .iter()
            .any(|magic| bytes.starts_with(magic));
        return if native {
            Ok(())
        } else {
            Err(failure(3, "indirect-or-unknown-link-input"))
        };
    }
    let mut at = 8usize;
    while at < bytes.len() {
        budget.check()?;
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
    fn http_inputs_are_conditional_ordered_content_bound_and_fail_closed() {
        let root =
            super::super::Staging::new(&std::env::temp_dir().join("xiao-http-inputs.exe")).unwrap();
        let search = root.0.join("sdk");
        std::fs::create_dir(&search).unwrap();
        let runtime = root.0.join("runtime.a");
        let http = root.0.join("http.a");
        let first = root.0.join("first.lib");
        let second = root.0.join("second.lib");
        for path in [&runtime, &http, &first, &second] {
            std::fs::write(path, b"!<arch>\n").unwrap();
        }
        let program = xiao_ir::IrProgram::new(
            xiao_ir::IrEntryMode::Script,
            vec![],
            xiao_ir::IrSpan::new(0, 0),
        );
        let request = BuildRequest::new(
            program,
            crate::TargetDescription::host(),
            crate::Toolchain::new("unused")
                .with_runtime_library(&runtime)
                .with_runtime_http_library(&http),
            root.0.join("unused.exe"),
        );
        let mut module = crate::lower_program(&request.program, &request.options).unwrap();
        module.uses_runtime = true;
        module.runtime_components = vec!["value".to_owned()];
        let mut tools = Tools {
            opt: PathBuf::new(),
            plugin: PathBuf::new(),
            linker: PathBuf::new(),
            link_directories: vec![search],
            link_inputs: vec![],
            http_link_inputs: vec![],
            link_inputs_before: vec![],
            link_inputs_after: vec![],
            identity: Value::Null,
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(30),
            checked_files: vec![],
        };
        let plain = link_identity(&request, &module, &tools).unwrap();
        tools.http_link_inputs = vec![root.0.join("missing.lib"), PathBuf::from("relative.lib")];
        assert_eq!(link_identity(&request, &module, &tools).unwrap(), plain);
        assert!(plain.0.get("http_inputs").is_none());
        module.runtime_components.push("http".to_owned());
        assert!(link_identity(&request, &module, &tools).is_err());
        tools.http_link_inputs = vec![first.clone(), second.clone()];
        let bound = link_identity(&request, &module, &tools).unwrap();
        assert_eq!(bound.1, [first.to_string_lossy(), second.to_string_lossy()]);
        assert_eq!(bound.0["http_inputs"].as_array().unwrap().len(), 2);
        std::fs::write(&first, b"\x7fELFchanged").unwrap();
        assert_ne!(link_identity(&request, &module, &tools).unwrap().0, bound.0);
        for rejected in [b"BC\xc0\xde".as_slice(), b"INPUT(-lmissing)", b"unknown"] {
            std::fs::write(&first, rejected).unwrap();
            assert!(link_identity(&request, &module, &tools).is_err());
        }
        tools.http_link_inputs = vec![PathBuf::from("relative.lib")];
        assert!(matches!(
            link_identity(&request, &module, &tools),
            Err(crate::CodegenError::Obfuscation {
                stage: "relative-link-input",
                ..
            })
        ));
    }
    #[test]
    fn linux_startup_manifest_orders_before_and_after_inputs() {
        let manifest: Manifest = serde_json::from_str(include_str!("linux.json")).unwrap();
        assert_eq!(
            manifest
                .link_inputs_before
                .iter()
                .map(|p| p.file_name().unwrap().to_str().unwrap())
                .collect::<Vec<_>>(),
            ["Scrt1.o", "crti.o", "crtbeginS.o"]
        );
        assert_eq!(
            manifest
                .link_inputs_after
                .iter()
                .map(|p| p.file_name().unwrap().to_str().unwrap())
                .collect::<Vec<_>>(),
            ["crtendS.o", "crtn.o"]
        );
        assert!(manifest.link_inputs.is_empty());
        // Windows retains the exact successful extra-library plan; startup brackets default empty.
        let windows: Manifest = serde_json::from_str(include_str!("windows.json")).unwrap();
        assert!(windows.link_inputs_before.is_empty() && windows.link_inputs_after.is_empty());
        assert!(!windows.link_inputs.is_empty());
    }
    #[test]
    fn trusted_local_policy_still_rejects_observed_file_replacement_before_execution() {
        let root =
            super::super::Staging::new(&std::env::temp_dir().join("xiao-obf-trusted-hash.exe"))
                .unwrap();
        let file = root.0.join("plugin");
        std::fs::write(&file, b"fixed").unwrap();
        let expected = file_digest(&file).unwrap();
        let tools = Tools {
            opt: root.0.join("must-not-execute"),
            plugin: file.clone(),
            linker: PathBuf::new(),
            link_directories: vec![],
            link_inputs: vec![],
            http_link_inputs: vec![],
            link_inputs_before: vec![],
            link_inputs_after: vec![],
            identity: Value::Null,
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(5),
            checked_files: vec![(file.clone(), expected)],
        };
        assert!(tools.recheck().is_ok());
        std::fs::write(&file, b"replaced").unwrap();
        assert!(matches!(
            tools.run(&root.0, &[], 4, "must-not-start"),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-003",
                stage: "tool-changed-before-or-after-execution"
            })
        ));
    }
    #[test]
    fn linker_scripts_and_thin_archives_cannot_hide_unbound_inputs() {
        let root = std::env::temp_dir().join(format!("xiao-link-indirect-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("libtest.so");
        for bytes in [
            b"GROUP ( /mutable/lib.so )".as_slice(),
            b"!<thin>\n".as_slice(),
            b"unrecognized text input".as_slice(),
        ] {
            std::fs::write(&path, bytes).unwrap();
            assert!(reject_lto(&path).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }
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
            checked_files: vec![],
            plugin: PathBuf::new(),
            linker: PathBuf::new(),
            link_directories: vec![],
            link_inputs: vec![],
            http_link_inputs: vec![],
            link_inputs_before: vec![],
            link_inputs_after: vec![],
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
            checked_files: vec![],
            plugin: PathBuf::new(),
            linker: PathBuf::new(),
            link_directories: vec![],
            link_inputs: vec![],
            http_link_inputs: vec![],
            link_inputs_before: vec![],
            link_inputs_after: vec![],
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
