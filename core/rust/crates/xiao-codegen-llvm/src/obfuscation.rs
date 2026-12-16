//! 23B-1 isolated native obfuscation; no Runtime ABI changes.

use crate::{
    BuildRequest, CodegenError, LlvmModule, NativeArtifact, NativeBuild, ObjectFormat, Result,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

mod identity_budget;
mod inputs;
/// Strict clang link-plan decoding and explicit linker search-path normalization.
pub(crate) mod link_plan;
mod link_text;
pub(crate) mod process;
#[cfg(test)]
mod tests;
mod tools;
/// Shared protected-package admission for the isolated machine backend.
pub(crate) use inputs::require_immutable as require_immutable_tool;

/// Independent native identity and cache domain.
pub const DOMAIN: &str = "xiao.obfuscation.v1";
const MAGIC: &[u8] = b"XIAO-OBF-V1\0";
static SEQUENCE: AtomicU64 = AtomicU64::new(0);

/// Wire configuration; seed is never converted through floating point.
#[derive(Clone, Deserialize, Serialize, Eq, PartialEq)]
#[serde(deny_unknown_fields)]
pub struct ObfuscationConfig {
    /// Configuration version.
    pub schema_version: u8,
    /// Canonical pass names.
    pub passes: Vec<String>,
    /// Nonzero uint64 decimal string.
    pub seed: String,
}
impl std::fmt::Debug for ObfuscationConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ObfuscationConfig")
            .field("passes", &self.passes)
            .finish_non_exhaustive()
    }
}
impl ObfuscationConfig {
    /// Validate untrusted protocol data without including it in diagnostics.
    pub fn from_value(value: Value) -> Result<Self> {
        let config: Self = serde_json::from_value(value).map_err(|_| failure(1, "config"))?;
        config.normalize()
    }
    /// Validate direct library calls as well as protocol requests.
    pub fn normalize(mut self) -> Result<Self> {
        if self.schema_version != 1
            || self.passes.is_empty()
            || self
                .passes
                .iter()
                .any(|p| !["sub", "bcf", "fla"].contains(&p.as_str()))
            || self.seed.is_empty()
            || !self.seed.bytes().all(|b| b.is_ascii_digit())
        {
            return Err(failure(1, "config"));
        }
        let seed = self.seed.parse::<u64>().map_err(|_| failure(1, "seed"))?;
        if seed == 0 {
            return Err(failure(1, "seed"));
        }
        self.seed = seed.to_string();
        self.passes = ["sub", "bcf", "fla"]
            .into_iter()
            .filter(|p| self.passes.iter().any(|s| s == p))
            .map(str::to_owned)
            .collect();
        Ok(self)
    }
}

/// Explicit build-time injection; this module never reads XIAO_OPT.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ObfuscationBuild {
    /// Validated again before any tool executes.
    pub config: ObfuscationConfig,
    /// Explicit opt override; absence selects the compiled fixed manifest entry.
    pub opt: Option<PathBuf>,
    /// Entry source content digest supplied by the frontend driver.
    pub source_sha256: String,
    /// Shared deadline for preparation, opt, backend, linker and publication.
    pub deadline: std::time::Instant,
}

pub(crate) fn failure(number: usize, stage: &'static str) -> CodegenError {
    const CODES: [&str; 10] = [
        "X11-CLI-OBF-001",
        "X11-CLI-OBF-002",
        "X11-CLI-OBF-003",
        "X11-CLI-OBF-004",
        "X11-CLI-OBF-005",
        "X11-CLI-OBF-006",
        "X11-CLI-OBF-007",
        "X11-CLI-OBF-008",
        "X11-CLI-OBF-009",
        "X11-CLI-OBF-010",
    ];
    CodegenError::Obfuscation {
        code: CODES[number - 1],
        stage,
    }
}
/// SHA256 over content, not paths.
pub fn digest(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}
fn file_digest(path: &Path) -> Result<String> {
    fs::read(path)
        .map(|bytes| digest(&bytes))
        .map_err(|_| failure(3, "content-identity"))
}
fn canonical_ir(text: &str) -> String {
    text.lines()
        .filter(|line| !line.starts_with("; ModuleID ="))
        .map(|line| {
            if line.starts_with("source_filename =") {
                "source_filename = \"xiao-obfuscation\""
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
        + "\n"
}

fn definitions(text: &str) -> Vec<String> {
    text.lines()
        .filter(|line| line.starts_with("define "))
        .filter_map(|line| {
            line.split_once('@')?
                .1
                .split_once('(')
                .map(|(name, _)| name.trim_matches('"').to_owned())
        })
        .collect()
}

// The generated process startup shim is not user code. Keep it outside obf-all.
fn isolate_startup(text: &str) -> Result<(String, String)> {
    let mut input = String::new();
    let mut startup = String::new();
    let mut inside = false;
    for line in text.lines() {
        if line.starts_with("define ") && line.contains(" @main(") {
            if !startup.is_empty() {
                return Err(failure(8, "duplicate-startup"));
            }
            inside = true;
        }
        let target = if inside { &mut startup } else { &mut input };
        target.push_str(line);
        target.push('\n');
        if inside && line == "}" {
            inside = false;
        }
    }
    if inside {
        return Err(failure(6, "startup-boundary"));
    }
    Ok((input, startup))
}

/// Every required function and selected pass needs an explicit, counted record.
/// The fixed 23A report lacks these counts and is deliberately rejected.
fn changed_report(
    report: &Value,
    config: &ObfuscationConfig,
    required: &[String],
) -> Result<Value> {
    if report["schema"] != "llvm_obfuscator.obf_map" {
        return Err(failure(8, "report-schema"));
    }
    let functions = report["functions"]
        .as_array()
        .ok_or_else(|| failure(8, "function-report"))?;
    let mut summary = Vec::new();
    for pass in &config.passes {
        let id = match pass.as_str() {
            "sub" => "substitution",
            "fla" => "flattening",
            _ => "bcf",
        };
        let mut changed = Vec::new();
        let mut records = Vec::new();
        for name in required {
            let matches = functions
                .iter()
                .filter(|f| f["name"] == *name)
                .collect::<Vec<_>>();
            if matches.len() != 1 || matches[0]["declaration"] != false {
                return Err(failure(8, "function-coverage"));
            }
            let function = matches[0];
            if function["skip_reason"]
                .as_str()
                .is_some_and(|reason| reason.to_lowercase().contains("budget"))
            {
                return Err(failure(7, "upstream-budget-skip"));
            }
            let Some(passes) = function["passes"].as_array() else {
                return Err(failure(8, "function-report"));
            };
            let entries = passes.iter().filter(|p| p["id"] == id).collect::<Vec<_>>();
            if entries.len() != 1 {
                return Err(failure(8, "pass-coverage"));
            }
            for entry in entries {
                // Small budgets also set budget_limited on functions with no eligible sites;
                // accept only that strictly zero-candidate observation, never a skipped candidate.
                let zero_candidate = entry["status"] == "ran"
                    && entry["eligible"] == false
                    && entry["eligible_sites"].as_u64() == Some(0)
                    && entry["transformations"].as_u64() == Some(0)
                    && entry["observation_reason"] == "no_eligible_sites";
                if entry["budget_limited"] == true && !zero_candidate {
                    return Err(failure(7, "pass-budget-throttled"));
                }
                if entry
                    .get("budget_limited")
                    .is_some_and(|limited| limited.as_bool().is_none())
                {
                    return Err(failure(8, "inconsistent-transformation-record"));
                }
                if entry["status"] == "skipped" {
                    let reason = entry["skip_reason"].as_str().unwrap_or("");
                    if reason.to_lowercase().contains("budget") {
                        return Err(failure(7, "upstream-budget-skip"));
                    }
                    // Only the frozen structural non-applicability is accepted.
                    if id != "flattening" || !matches!(reason, "too few blocks" | "too many blocks")
                    {
                        return Err(failure(8, "unsupported-skip"));
                    }
                    records.push(json!({"function":name,"eligible":false,"changed":false,"skipped":reason,"transformations":0}));
                } else if entry["status"] == "ran" {
                    let count = entry["transformations"]
                        .as_u64()
                        .ok_or_else(|| failure(8, "transformation-count-unavailable"))?;
                    if entry["actual_changed"] != (count > 0)
                        || (count > 0 && entry["eligible"] != true)
                        || entry["eligible"].as_bool().is_none()
                        || (entry["eligible"] == false
                            && entry["observation_reason"] != "no_eligible_sites")
                    {
                        return Err(failure(8, "inconsistent-transformation-record"));
                    }
                    if count > 0 {
                        changed.push(name.clone());
                    }
                    records.push(json!({"function":name,"eligible":entry["eligible"],"changed":count > 0,"transformations":count,"reason":entry["observation_reason"]}));
                } else {
                    return Err(failure(8, "pass-status"));
                }
            }
        }
        changed.sort();
        changed.dedup();
        if changed.is_empty() {
            return Err(failure(8, "zero-changed"));
        }
        summary.push(json!({"pass":pass,"changed_functions":changed,"functions":records}));
    }
    Ok(json!({"check":"23b-counted-coverage-v1","passes":summary}))
}

/// Read the independent embedded identity; None means an old/unobfuscated EXE.
pub fn read_identity(path: &Path) -> Result<Option<Value>> {
    let bytes = fs::read(path).map_err(|_| failure(10, "identity-read"))?;
    read_identity_bytes(&bytes)
}
fn read_identity_bytes(bytes: &[u8]) -> Result<Option<Value>> {
    let positions = bytes
        .windows(MAGIC.len())
        .enumerate()
        .filter(|(_, w)| *w == MAGIC)
        .map(|(i, _)| i)
        .collect::<Vec<_>>();
    if positions.is_empty() {
        return Ok(None);
    }
    if positions.len() != 1 {
        return Err(failure(10, "identity-duplicate"));
    }
    let start = positions[0] + MAGIC.len();
    let length = bytes
        .get(start..start + 8)
        .ok_or_else(|| failure(10, "identity-length"))?;
    let length = usize::try_from(u64::from_le_bytes(
        length
            .try_into()
            .map_err(|_| failure(10, "identity-length"))?,
    ))
    .map_err(|_| failure(10, "identity-length"))?;
    let start = start + 8;
    let end = start
        .checked_add(length)
        .ok_or_else(|| failure(10, "identity-length"))?;
    let payload = bytes
        .get(start..end)
        .ok_or_else(|| failure(10, "identity-truncated"))?;
    if bytes.get(end..end + 64) != Some(digest(payload).as_bytes()) {
        return Err(failure(10, "identity-digest"));
    }
    let value: Value = serde_json::from_slice(payload).map_err(|_| failure(10, "identity-json"))?;
    if value["domain"] != DOMAIN {
        return Err(failure(10, "identity-domain"));
    }
    Ok(Some(value))
}
fn identity_ir(identity: &Value, format: ObjectFormat) -> Result<String> {
    let payload = serde_json::to_vec(identity).map_err(|_| failure(10, "identity-encode"))?;
    let mut bytes = MAGIC.to_vec();
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(&payload);
    bytes.extend_from_slice(digest(&payload).as_bytes());
    let section = match format {
        ObjectFormat::Coff => ".xiaoobf",
        ObjectFormat::Elf => ".xiao.obf",
        ObjectFormat::MachO => "__DATA,__xiao_obf",
    };
    let literal = bytes
        .iter()
        .map(|b| format!("\\{b:02X}"))
        .collect::<String>();
    Ok(format!(
        "\n@xiao_obfuscation_identity = constant [{} x i8] c\"{}\", section \"{}\", align 1\n",
        bytes.len(),
        literal,
        section
    ))
}

struct Staging(PathBuf);
impl Staging {
    fn new(output: &Path) -> Result<Self> {
        let parent = output
            .parent()
            .filter(|p| !p.as_os_str().is_empty())
            .unwrap_or(Path::new("."));
        fs::create_dir_all(parent).map_err(|_| failure(10, "staging"))?;
        for _ in 0..32 {
            let path = parent.join(format!(
                ".xiao-obf-{}-{}",
                std::process::id(),
                SEQUENCE.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => {
                    return Ok(Self(
                        fs::canonicalize(path).map_err(|_| failure(10, "staging"))?,
                    ));
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(_) => return Err(failure(10, "staging")),
            }
        }
        Err(failure(10, "staging"))
    }
}
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn publish(staged: &Path, output: &Path) -> Result<Vec<u8>> {
    let bytes = fs::read(staged).map_err(|_| failure(10, "artifact-read"))?;
    fs::OpenOptions::new()
        .write(true)
        .open(staged)
        .and_then(|file| file.sync_all())
        .map_err(|_| failure(10, "artifact-flush"))?;
    // Never predelete the destination. Windows rename uses replace-existing semantics.
    fs::rename(staged, output).map_err(|_| failure(10, "atomic-publish"))?;
    Ok(bytes)
}

fn reject_auxiliary_output(path: Option<&Path>) -> Result<()> {
    if path.is_some() {
        return Err(failure(9, "auxiliary-output-unsupported"));
    }
    Ok(())
}

pub(crate) fn build(
    builder: &NativeBuild,
    request: &BuildRequest,
    mut module: LlvmModule,
) -> Result<NativeArtifact> {
    let plan = request
        .toolchain
        .obfuscation
        .as_ref()
        .ok_or_else(|| failure(1, "config"))?;
    let config = plan.config.clone().normalize()?;
    reject_auxiliary_output(request.llvm_ir_output.as_deref())?;
    if plan.source_sha256.len() != 64 || !plan.source_sha256.bytes().all(|b| b.is_ascii_hexdigit())
    {
        return Err(failure(3, "source-identity"));
    }
    if request.options.debug_startup.is_some() {
        return Err(failure(9, "debug-multifile"));
    }
    let tools = tools::preflight(request, plan)?;
    let staging = Staging::new(&request.output)?;
    let (input, startup) =
        isolate_startup(&canonical_ir(&super::build::native_link_text(&module)))?;
    let original_required = definitions(&input);
    if input.len() as u64 > process::IR_BYTES {
        return Err(failure(7, "input-ir-size"));
    }
    fs::write(staging.0.join("input.ll"), &input).map_err(|_| failure(10, "staging"))?;
    tools.run(
        &staging.0,
        &["-passes=verify", "-disable-output", "input.ll"],
        6,
        "input-verify",
    )?;
    tools.run(
        &staging.0,
        &[
            &format!("-passes=default<O{}>", request.options.optimization_level),
            "-S",
            "input.ll",
            "-o",
            "optimized.ll",
        ],
        6,
        "default-optimization",
    )?;
    let spec = config
        .passes
        .iter()
        .map(|p| match p.as_str() {
            "sub" => "substitution(loop=1)",
            "bcf" => "bcf(prob=100,loop=1)",
            _ => "flattening(minBlocks=2)",
        })
        .collect::<Vec<_>>()
        .join(",");
    let order = config
        .passes
        .iter()
        .map(|p| match p.as_str() {
            "sub" => "substitution",
            "fla" => "flattening",
            _ => "bcf",
        })
        .collect::<Vec<_>>()
        .join(",");
    tools.run(
        &staging.0,
        &[
            &format!("-load-pass-plugin={}", tools.plugin.display()),
            "-passes=obfuscation,verify",
            &format!("-obf-all={spec}"),
            &format!("-obf-pipeline-ordering={order}"),
            &format!("-obf-seed={}", config.seed),
            &format!("-obf-ir-budget-multiplier={}", process::IR_GROWTH_MAX),
            "-obf-deterministic",
            "-obf-verify",
            "-obf-report-json=report.json",
            "-S",
            "optimized.ll",
            "-o",
            "obfuscated.ll",
        ],
        4,
        "obfuscation",
    )?;
    tools.run(
        &staging.0,
        &["-passes=verify", "-disable-output", "obfuscated.ll"],
        6,
        "output-verify",
    )?;
    let report: Value = serde_json::from_slice(
        &fs::read(staging.0.join("report.json")).map_err(|_| failure(8, "report-read"))?,
    )
    .map_err(|_| failure(8, "report-json"))?;
    let optimized = fs::read_to_string(staging.0.join("optimized.ll"))
        .map_err(|_| failure(8, "optimized-read"))?;
    let required = definitions(&optimized);
    let removed = original_required
        .iter()
        .filter(|name| !required.contains(name))
        .map(|name| json!({"function":name,"reason":"removed-by-default-optimization"}))
        .collect::<Vec<_>>();
    let changed = changed_report(&report, &config, &required)?;
    let final_ir = canonical_ir(
        &fs::read_to_string(staging.0.join("obfuscated.ll"))
            .map_err(|_| failure(6, "output-read"))?,
    ) + &startup;
    process::check_ir_size(input.len(), final_ir.len())?;
    let (link_identity, resolved_link_args) = tools::link_identity(request, &module, &tools)?;
    let identity = json!({"domain":DOMAIN,"pipeline":"verify-default-sub-bcf-fla-verify-backend-no-ir-no-lto-v1", "parameters_version":1,
        "config":config, "tools":tools.identity, "codegen":crate::CODEGEN_VERSION,
        "source_sha256":plan.source_sha256,"core_sha256":file_digest(&std::env::current_exe().map_err(|_| failure(3,"core-identity"))?)?,
        "target":request.options.target.fingerprint_fields(), "optimization":request.options.optimization_level,
        "source_ir_sha256":digest(input.as_bytes()),"startup_sha256":digest(startup.as_bytes()),"excluded_startup":["main"],"optimization_removed":removed,"final_ir_sha256":digest(final_ir.as_bytes()), "report":changed,
        "rustc_version":request.toolchain.versions.rustc,"runtime_link_inputs":link_identity,"budget_policy":process::BUDGET_POLICY});
    let key = digest(&serde_json::to_vec(&identity).map_err(|_| failure(10, "identity-encode"))?);
    module.text = final_ir.clone() + &identity_ir(&identity, request.options.target.object_format)?;
    fs::write(staging.0.join("embedded.ll"), &module.text)
        .map_err(|_| failure(10, "identity-ir-stage"))?;
    tools.run(
        &staging.0,
        &["-passes=verify", "-disable-output", "embedded.ll"],
        6,
        "embedded-verify",
    )?;
    let mut staged = request.clone();
    staged.output = staging.0.join(if cfg!(windows) {
        "artifact.exe"
    } else {
        "artifact"
    });
    staged.llvm_ir_output = None;
    staged.toolchain.obfuscation = None;
    staged.toolchain.obfuscated_backend = true;
    staged.toolchain.native_static_libraries = resolved_link_args;
    staged.toolchain.obfuscated_link_inputs_before = tools.link_inputs_before.clone();
    staged.toolchain.obfuscated_link_inputs_after = tools.link_inputs_after.clone();
    staged.toolchain.obfuscation_deadline = Some(plan.deadline);
    staged.toolchain.obfuscated_linker = Some(tools.linker.clone());
    staged.toolchain.obfuscated_link_directories = tools.link_directories.clone();
    let cache = request
        .output
        .parent()
        .unwrap_or(Path::new("."))
        .join(".xiao-cache")
        .join(DOMAIN)
        .join(&key);
    if cache.exists() {
        let record: Value = serde_json::from_slice(
            &fs::read(cache.join("success.json")).map_err(|_| failure(10, "cache-record"))?,
        )
        .map_err(|_| failure(10, "cache-record"))?;
        let cached = cache.join("artifact");
        if record["success"] != true
            || record["domain"] != DOMAIN
            || record["key"] != key
            || record["identity"] != identity
            || record["exe_sha256"] != file_digest(&cached)?
            || read_identity(&cached)? != Some(identity.clone())
        {
            return Err(failure(10, "cache-identity"));
        }
        let map = if record["map_sha256"].is_string() {
            let path = cache.join("artifact.map");
            if record["map_sha256"] != file_digest(&path)? {
                return Err(failure(10, "cache-map"));
            }
            Some(path)
        } else {
            None
        };
        staged.toolchain.cached_obfuscated = Some((cached, map));
    }
    let mut artifact = builder.link_module(&staged, module)?;
    if read_identity(&artifact.executable)? != Some(identity.clone()) {
        return Err(failure(10, "identity-readback"));
    }
    // Recheck all pinned files before publication. Tools must reside in a controlled directory.
    tools::preflight(request, plan)?;
    if tools::link_identity(request, &artifact.module, &tools)?.0 != link_identity {
        return Err(failure(3, "link-input-changed"));
    }
    if std::time::Instant::now() >= plan.deadline {
        return Err(failure(7, "build-time"));
    }
    // Capture this build's bytes before publication; a concurrent publisher may replace
    // the public path as soon as the rename completes.
    let executable_permissions = fs::metadata(&artifact.executable)
        .map_err(|_| failure(10, "artifact-permissions"))?
        .permissions();
    let published_bytes = publish(&artifact.executable, &request.output)?;
    artifact.executable = request.output.clone();
    // Immutable cache entry; success record is part of one atomic directory publication.
    let cache_result = (|| -> Result<()> {
        if !cache.exists() {
            let pending = staging.0.join("cache-entry");
            fs::create_dir(&pending).map_err(|_| failure(10, "published-cache-stage"))?;
            let bytes = published_bytes;
            let map = staged.output.with_extension("exe.map");
            let map_digest = if map.is_file() {
                fs::copy(&map, pending.join("artifact.map"))
                    .map_err(|_| failure(10, "published-cache-map"))?;
                Some(file_digest(&map)?)
            } else {
                None
            };
            let record = json!({"domain":DOMAIN,"key":key,"exe_sha256":digest(&bytes),"identity":identity,"success":true,"map_sha256":map_digest});
            fs::write(pending.join("artifact"), bytes)
                .map_err(|_| failure(10, "published-cache-write"))?;
            fs::set_permissions(pending.join("artifact"), executable_permissions)
                .map_err(|_| failure(10, "published-cache-permissions"))?;
            fs::write(
                pending.join("success.json"),
                serde_json::to_vec(&record).map_err(|_| failure(10, "published-cache-record"))?,
            )
            .map_err(|_| failure(10, "published-cache-write"))?;
            if let Some(parent) = cache.parent() {
                fs::create_dir_all(parent).map_err(|_| failure(10, "published-cache-directory"))?;
            }
            // A concurrent complete immutable entry may win; never overwrite it.
            if fs::rename(&pending, &cache).is_err() && !cache.is_dir() {
                return Err(failure(10, "published-cache-publish"));
            }
        }
        Ok(())
    })();
    // Cache population is optional after the EXE transaction has committed.
    let _ = cache_result;
    artifact.toolchain_fingerprint = crate::ToolchainFingerprint::obfuscated(&key);
    artifact.obfuscation_identity = Some(identity);
    artifact.obfuscation_cache_hit = staged.toolchain.cached_obfuscated.is_some();
    Ok(artifact)
}
