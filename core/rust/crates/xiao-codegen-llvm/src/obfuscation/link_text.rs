//! Strict system linker-script/TAPI content identity, without search directives.
use super::failure;
use super::identity_budget::Budget;
use super::inputs::{OUTSIDE_ROOTS, SearchRoots};
use crate::Result;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

/// Maximum script expansion depth shared per identity resolution.
const MAX_DEPTH: usize = 32;
/// Maximum tokens accepted in one linker script or TAPI document.
const MAX_TOKENS: usize = 16_384;
/// Maximum references accepted in one linker script or TAPI document.
const MAX_REFERENCES: usize = 4096;

#[cfg(test)]
/// Test convenience entry point using the same production recursive limits.
pub(super) fn bind(
    path: &Path,
    directories: &[PathBuf],
    deadline: std::time::Instant,
) -> Result<Value> {
    let mut budget = Budget::link_inputs(deadline);
    let roots = SearchRoots::new(directories, &budget)?;
    bind_budget(path, &roots, &mut budget)
}

/// Bind one actual input while sharing the complete link identity's cumulative budget.
pub(super) fn bind_budget(path: &Path, roots: &SearchRoots, budget: &mut Budget) -> Result<Value> {
    budget.node()?;
    visit(path, roots, &mut BTreeSet::new(), 0, budget)
}

/// Expand a script or native input while charging the shared graph budget.
fn visit(
    path: &Path,
    roots: &SearchRoots,
    active: &mut BTreeSet<PathBuf>,
    depth: usize,
    budget: &mut Budget,
) -> Result<Value> {
    budget.check()?;
    if !path.is_absolute() {
        return Err(failure(3, "relative-link-input"));
    }
    let canonical = std::fs::canonicalize(path).map_err(|_| failure(3, "link-input-read"))?;
    budget.check()?;
    let tbd_hint = path.extension().is_some_and(|e| e == "tbd");
    let inside = roots.contains(&canonical);
    if !inside {
        if tbd_hint {
            return Err(failure(3, "tapi-outside-manifest-roots"));
        }
        if depth != 0 {
            return Err(failure(3, OUTSIDE_ROOTS));
        }
        check_explicit_path(path, &canonical, roots, budget)?;
    }
    super::inputs::require_immutable(path)?;
    if !active.insert(canonical.clone()) {
        return Err(failure(3, "link-script-cycle"));
    }
    let (bytes, sha256) = budget.read(&canonical, tbd_hint)?;
    let mut residual = None;
    let is_tbd = tbd_hint
        || bytes
            .iter()
            .position(|b| !b.is_ascii_whitespace())
            .is_some_and(|at| bytes[at..].starts_with(b"--- !tapi-tbd"));
    let paths = if is_tbd {
        if !inside {
            return Err(failure(3, "tapi-outside-manifest-roots"));
        }
        validate_tapi(&bytes, budget)?;
        residual = Some(
            "TAPI install-name system dylib not hashed; relies on OS and trusted local assumption",
        );
        Vec::new()
    } else if native_magic(&bytes) {
        super::tools::reject_native(&bytes, budget)?;
        Vec::new()
    } else if let Ok(text) = std::str::from_utf8(&bytes) {
        script_references(text, budget)?
    } else {
        return Err(failure(3, "link-input-unknown-format"));
    };
    // Retain reference names and digest, not parent bytes, across recursion.
    drop(bytes);
    let mut references = Vec::new();
    for reference in paths {
        // Expand repeated edges in order for identity compatibility, but charge
        // each occurrence before resolving it or allocating its identity.
        budget.node()?;
        if depth + 1 >= MAX_DEPTH {
            return Err(failure(3, "link-script-depth"));
        }
        let target = if let Some(name) = reference.strip_prefix("-l") {
            super::inputs::resolve_library(name, roots, budget)?
        } else if reference.starts_with('/') {
            PathBuf::from(&reference)
        } else {
            resolve_filename(&reference, roots, budget)?
        };
        references.push(visit(&target, roots, active, depth + 1, budget)?);
    }
    active.remove(&canonical);
    let identity = json!({"sha256":sha256,"references":references,"residual":residual});
    budget.check()?;
    Ok(identity)
}

/// Reject explicit link inputs whose canonical path escapes allowed roots.
fn check_explicit_path(
    path: &Path,
    canonical: &Path,
    roots: &SearchRoots,
    budget: &mut Budget,
) -> Result<()> {
    // Runtime/HTTP archives and explicit native inputs may live outside SDK/CRT
    // roots. Allow their own directory, but reject a redirect from a search root.
    for (index, ancestor) in path.ancestors().skip(1).enumerate() {
        budget.lookup()?;
        let ancestor =
            std::fs::canonicalize(ancestor).map_err(|_| failure(3, "link-input-read"))?;
        budget.check()?;
        if roots.contains(&ancestor) || (index == 0 && !canonical.starts_with(ancestor)) {
            return Err(failure(3, OUTSIDE_ROOTS));
        }
    }
    Ok(())
}

/// Text input cap, independent of the cumulative native input budget.
pub(super) const TEXT_BYTES: usize = 1024 * 1024;

/// Native/bitcode containers; bitcode is subsequently rejected by native validation.
pub(super) fn native_magic(bytes: &[u8]) -> bool {
    [
        b"\x7fELF".as_slice(),
        b"!<arch>\n",
        b"MZ",
        &[0x64, 0x86],
        &[0x64, 0xaa],
        &[0xcf, 0xfa, 0xed, 0xfe],
        &[0xfe, 0xed, 0xfa, 0xcf],
        &[0xca, 0xfe, 0xba, 0xbe],
        &[0xbe, 0xba, 0xfe, 0xca],
        b"BC\xc0\xde",
        &[0xde, 0xc0, 0x17, 0x0b],
    ]
    .iter()
    .any(|m| bytes.starts_with(m))
}

/// Validate every TAPI document in the bounded text.
fn validate_tapi(bytes: &[u8], budget: &Budget) -> Result<()> {
    budget.check()?;
    if bytes.len() > TEXT_BYTES || bytes.contains(&0) {
        return Err(failure(3, "tapi-text-size-or-nul"));
    }
    let text = std::str::from_utf8(bytes).map_err(|_| failure(3, "tapi-utf8"))?;
    if text.lines().find(|line| !line.trim().is_empty()) != Some("--- !tapi-tbd") {
        return Err(failure(3, "tapi-schema"));
    }
    let mut start = None;
    for (offset, line) in text.split_inclusive('\n').scan(0usize, |at, line| {
        let offset = *at;
        *at += line.len();
        Some((offset, line.trim_end_matches(['\r', '\n'])))
    }) {
        if line == "--- !tapi-tbd" {
            budget.check()?;
            if let Some(start) = start {
                validate_tapi_document(&text[start..offset], budget)?;
            }
            start = Some(offset);
        }
    }
    validate_tapi_document(
        &text[start.ok_or_else(|| failure(3, "tapi-schema"))?..],
        budget,
    )?;
    budget.check()
}

/// Validate one TAPI document schema, targets and install-name.
fn validate_tapi_document(text: &str, budget: &Budget) -> Result<()> {
    budget.check()?;
    // Limited top-level SDK schema; no arbitrary YAML interpretation.
    let field = |name: &str, stage: &'static str| -> Result<&str> {
        let mut fields = text.lines().filter_map(|line| line.strip_prefix(name));
        let value = fields.next().ok_or_else(|| failure(3, stage))?;
        if fields.next().is_some() {
            return Err(failure(3, "tapi-field-duplicate"));
        }
        Ok(value.trim())
    };
    let version = field("tbd-version:", "tapi-version")?;
    if version.is_empty() || !version.bytes().all(|b| b.is_ascii_digit()) {
        return Err(failure(3, "tapi-version"));
    }
    let install = field("install-name:", "tapi-install")?.trim_matches(['\'', '"']);
    if !(install.starts_with("/usr/lib/") || install.starts_with("/System/Library/"))
        || !install.ends_with(".dylib")
        || install.chars().any(char::is_whitespace)
        || install.split('/').any(|p| p == ".." || p == ".")
    {
        return Err(failure(3, "tapi-install"));
    }
    let targets = field("targets:", "tapi-targets")?;
    if !targets.starts_with('[') {
        return Err(failure(3, "tapi-targets-syntax"));
    }
    let line = text
        .lines()
        .find(|line| line.starts_with("targets:"))
        .ok_or_else(|| failure(3, "tapi-targets-syntax"))?;
    let offset = line.as_ptr() as usize - text.as_ptr() as usize + "targets:".len();
    let tail = text[offset..].trim_start();
    let end = tail
        .find(']')
        .ok_or_else(|| failure(3, "tapi-targets-syntax"))?;
    if !tail[end + 1..]
        .lines()
        .next()
        .unwrap_or("")
        .trim()
        .is_empty()
    {
        return Err(failure(3, "tapi-targets-syntax"));
    }
    let host = match std::env::consts::ARCH {
        "aarch64" => "arm64",
        a => a,
    };
    let mut matches_host = false;
    for target in tail[1..end].split(',') {
        budget.check()?;
        let target = target.trim();
        if target.is_empty()
            || !target
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_' || b == b'.')
        {
            return Err(failure(3, "tapi-target-token"));
        }
        if target.strip_prefix(host) == Some("-macos") {
            matches_host = true;
        }
    }
    if !matches_host {
        return Err(failure(3, "tapi-target-host"));
    }
    Ok(())
}

/// Resolve a script filename inside protected search roots.
fn resolve_filename(name: &str, roots: &SearchRoots, budget: &mut Budget) -> Result<PathBuf> {
    let mut found = BTreeSet::new();
    for directory in roots.directories() {
        let path = directory.join(name);
        budget.lookup()?;
        if path.is_file() {
            budget.check()?;
            let canonical =
                std::fs::canonicalize(path).map_err(|_| failure(3, "link-script-resolve"))?;
            if !roots.contains_for_root(directory, &canonical) {
                return Err(failure(3, OUTSIDE_ROOTS));
            }
            found.insert(canonical);
        }
        budget.check()?;
    }
    if found.len() != 1 {
        return Err(failure(3, "link-script-missing-or-ambiguous"));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| failure(3, "link-script-resolve"))
}

/// Extract bounded linker-script references without executing commands.
fn script_references(text: &str, budget: &Budget) -> Result<Vec<String>> {
    // Borrow tokens directly from the bounded text; no clean/spaced copies.
    let mut tokens = Vec::new();
    let mut rest = text;
    while !rest.is_empty() {
        budget.check()?;
        rest = rest.trim_start();
        if rest.is_empty() {
            break;
        }
        if let Some(tail) = rest.strip_prefix("/*") {
            let end = tail
                .find("*/")
                .ok_or_else(|| failure(3, "link-script-comment"))?;
            rest = &tail[end + 2..];
            continue;
        }
        let end = if rest.starts_with(['(', ')']) {
            1
        } else {
            rest.char_indices()
                .find(|(_, c)| c.is_whitespace() || *c == '(' || *c == ')')
                .map_or(rest.len(), |(i, _)| i)
        };
        tokens.push(&rest[..end]);
        if tokens.len() > MAX_TOKENS {
            return Err(failure(7, "link-script-token-budget"));
        }
        rest = &rest[end..];
    }
    let mut at = 0;
    // The real WSL libc/libm scripts declare this literal target before GROUP.
    if tokens.first() == Some(&"OUTPUT_FORMAT") {
        if tokens.get(1..4) != Some(&["(", "elf64-x86-64", ")"][..]) {
            return Err(failure(3, "link-script-format"));
        }
        at = 4;
    }
    fn group(
        tokens: &[&str],
        at: &mut usize,
        paths: &mut Vec<String>,
        nested: bool,
        budget: &Budget,
    ) -> Result<()> {
        budget.check()?;
        let keyword = *tokens
            .get(*at)
            .ok_or_else(|| failure(3, "link-script-grammar"))?;
        if (!nested && keyword != "GROUP" && keyword != "INPUT")
            || (nested && keyword != "AS_NEEDED")
        {
            return Err(failure(3, "link-script-directive"));
        }
        *at += 1;
        if tokens.get(*at) != Some(&"(") {
            return Err(failure(3, "link-script-grammar"));
        }
        *at += 1;
        while tokens.get(*at) != Some(&")") {
            budget.check()?;
            let token = *tokens
                .get(*at)
                .ok_or_else(|| failure(3, "link-script-grammar"))?;
            if token == "AS_NEEDED" {
                if nested {
                    return Err(failure(3, "link-script-nesting"));
                }
                if paths.len() > MAX_REFERENCES {
                    return Err(failure(3, "link-script-depth"));
                }
                group(tokens, at, paths, true, budget)?;
            } else {
                let valid = if let Some(name) = token.strip_prefix("-l") {
                    !name.is_empty()
                        && name
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_+.-".contains(&b))
                } else if token.starts_with('/') {
                    token
                        .bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"/_+.-".contains(&b))
                } else {
                    !token.starts_with('-')
                        && token != "."
                        && token != ".."
                        && token
                            .bytes()
                            .all(|b| b.is_ascii_alphanumeric() || b"_+.-".contains(&b))
                };
                if !valid {
                    return Err(failure(3, "link-script-relative-or-unknown"));
                }
                if paths.len() >= MAX_REFERENCES {
                    return Err(failure(7, "identity-resource-budget"));
                }
                paths.push(token.to_owned());
                *at += 1;
            }
        }
        *at += 1;
        Ok(())
    }
    let mut paths = Vec::new();
    group(&tokens, &mut at, &mut paths, false, budget)?;
    budget.check()?;
    if at != tokens.len() || paths.is_empty() {
        return Err(failure(3, "link-script-trailing-or-empty"));
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, Instant};

    fn fixture_budget(nodes: usize, bytes: u64) -> Budget {
        Budget::new(Instant::now() + Duration::from_secs(30), nodes, bytes)
    }

    /// Validate every TAPI document in the bounded text.
    fn validate_tapi(bytes: &[u8]) -> Result<()> {
        super::validate_tapi(bytes, &fixture_budget(1, TEXT_BYTES as u64))
    }

    /// Extract bounded linker-script references without executing commands.
    fn script_references(text: &str) -> Result<Vec<String>> {
        super::script_references(text, &fixture_budget(1, TEXT_BYTES as u64))
    }

    #[test]
    fn recursive_identity_obeys_global_node_byte_and_deadline_budgets() {
        let stage =
            super::super::Staging::new(&std::env::temp_dir().join("script-budget.exe")).unwrap();
        let root = &stage.0;
        std::fs::write(root.join("shared.so"), b"\x7fELF\xff").unwrap();
        let script = root.join("group.so");
        let source = b"GROUP ( shared.so shared.so shared.so )";
        std::fs::write(&script, source).unwrap();
        let mut budget = fixture_budget(4, source.len() as u64 + 15);
        let roots = SearchRoots::new(std::slice::from_ref(root), &budget).unwrap();
        let bound = bind_budget(&script, &roots, &mut budget).unwrap();
        let references = bound["references"].as_array().unwrap();
        assert_eq!(references.len(), 3);
        assert!(
            references
                .iter()
                .all(|entry| entry["sha256"] == super::super::digest(b"\x7fELF\xff"))
        );
        assert_eq!((budget.nodes, budget.bytes), (4, source.len() as u64 + 15));
        assert!(matches!(
            bind_budget(&script, &roots, &mut budget),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "identity-resource-budget"
            })
        ));

        let mut expired = fixture_budget(4, 1_000);
        expired.deadline = Instant::now();
        for mut limited in [
            fixture_budget(3, 1_000),
            fixture_budget(4, source.len() as u64 + 14),
            expired,
        ] {
            assert!(matches!(
                bind_budget(&script, &roots, &mut limited),
                Err(crate::CodegenError::Obfuscation {
                    code: "X11-CLI-OBF-007",
                    stage: "identity-resource-budget"
                })
            ));
        }

        // An over-budget edge must not reach the resolver even if its target is missing.
        std::fs::write(&script, "GROUP ( shared.so shared.so missing.so )").unwrap();
        assert!(matches!(
            bind_budget(&script, &roots, &mut fixture_budget(3, 1_000)),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "identity-resource-budget"
            })
        ));

        // A fan-out graph represented by few files still charges each expanded occurrence.
        for depth in 0..12 {
            let next = if depth == 11 {
                "shared.so".to_owned()
            } else {
                format!("d{}", depth + 1)
            };
            std::fs::write(
                root.join(format!("d{depth}")),
                format!("GROUP ( {next} {next} )"),
            )
            .unwrap();
        }
        assert!(matches!(
            bind_budget(
                &root.join("d0"),
                &roots,
                &mut Budget::link_inputs(Instant::now() + Duration::from_secs(30))
            ),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "identity-resource-budget"
            })
        ));
    }
    #[test]
    fn tapi_schema_is_bounded_and_rejects_prefix_only_or_binary_stubs() {
        assert!(
            validate_tapi(
                b"--- !tapi-tbd\ntbd-version: 4\ntargets: [ x86_64-macos, arm64-macos ]\ninstall-name: '/usr/lib/libSystem.B.dylib'\n"
            )
            .is_ok()
        );
        for bytes in [
            b"--- !tapi-tbdNOT_A_SCHEMA\ntbd-version: 4\ninstall-name: /usr/lib/a.dylib".as_slice(),
            b"--- !tapi-tbd\ntbd-version: 4",
            b"--- !tapi-tbd\ninstall-name: /usr/lib/a.dylib",
            b"--- !tapi-tbd\0",
            b"--- !tapi-tbd\xff",
        ] {
            assert!(matches!(
                validate_tapi(bytes),
                Err(crate::CodegenError::Obfuscation {
                    code: "X11-CLI-OBF-003",
                    ..
                })
            ));
        }
        assert!(validate_tapi(&vec![b' '; 8 * 1024 * 1024 + 1]).is_err());
    }
    fn bind(path: &Path, dirs: &[PathBuf]) -> Result<Value> {
        super::bind(
            path,
            dirs,
            std::time::Instant::now() + std::time::Duration::from_secs(30),
        )
    }
    #[test]
    fn tapi_rejections_report_specific_stages_without_changing_admission() {
        let valid = "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64-macos, x86_64-macos ]\ninstall-name: /usr/lib/libSystem.B.dylib\n";
        for (text, expected) in [
            (
                valid.replace("tbd-version: 4", "tbd-version: bad"),
                "tapi-version",
            ),
            (valid.replace("/usr/lib/", "/external/"), "tapi-install"),
            (
                valid.replace("arm64-macos, x86_64-macos", "bad/target"),
                "tapi-target-token",
            ),
            (
                valid.replace("arm64-macos, x86_64-macos", "riscv64-macos"),
                "tapi-target-host",
            ),
            (format!("{valid}tbd-version: 4\n"), "tapi-field-duplicate"),
            (valid.replace("]", ""), "tapi-targets-syntax"),
            (valid.replace("--- !tapi-tbd", "--- wrong"), "tapi-schema"),
        ] {
            assert!(
                matches!(validate_tapi(text.as_bytes()), Err(crate::CodegenError::Obfuscation {code: "X11-CLI-OBF-003", stage, ..}) if stage == expected),
                "{expected}"
            );
        }
        for (bytes, expected) in [
            (b"\xff".as_slice(), "tapi-utf8"),
            (b"\0", "tapi-text-size-or-nul"),
        ] {
            assert!(
                matches!(validate_tapi(bytes), Err(crate::CodegenError::Obfuscation {stage, ..}) if stage == expected)
            );
        }
    }
    #[test]
    fn tapi_multi_document_subset_checks_every_document() {
        let first = "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64e.x1-macos, arm64-macos, x86_64-macos ]\ninstall-name: /usr/lib/libSystem.B.dylib\nexports:\n  - targets: [ arm64-macos ]\n    install-name: /usr/lib/nested.dylib\n";
        let next = "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64e.x2-macos, arm64-macos, x86_64-macos ]\ninstall-name: /usr/lib/system/libfoo.dylib\n";
        assert!(validate_tapi(format!("{first}{next}{next}").as_bytes()).is_ok());
        assert!(
            validate_tapi(
                first
                    .replace("/usr/lib/libSystem.B.dylib", "/usr/lib/libresolv.9.dylib")
                    .as_bytes()
            )
            .is_ok()
        );
        assert!(
            validate_tapi(
                first
                    .replace("/usr/lib/libSystem.B.dylib", "/usr/lib/libc++.1.dylib")
                    .as_bytes()
            )
            .is_ok()
        );
        for invalid in [
            format!(
                "{}{next}",
                first.replace("arm64-macos, x86_64-macos", "riscv64-macos")
            ),
            format!(
                "{}{next}",
                first.replace("/usr/lib/libSystem.B.dylib", "/external/libSystem.dylib")
            ),
            format!("{first}install-name: /usr/lib/duplicate.dylib\n{next}"),
            format!(
                "{first}{}",
                next.replace("tbd-version: 4", "tbd-version: invalid")
            ),
            format!("{first}{}", next.replace("arm64e.x2-macos", "bad/target")),
            format!(
                "{first}{}",
                next.replace("arm64e.x2-macos, arm64-macos, x86_64-macos", "")
            ),
            format!("{first}--- !tapi-tbd\n"),
            format!("unexpected\n{first}"),
        ] {
            assert!(validate_tapi(invalid.as_bytes()).is_err());
        }
    }
    #[test]
    fn tapi_nested_keys_are_not_top_level_duplicates() {
        let valid = "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64e.x1-macos, arm64-macos, x86_64-macos ]\ninstall-name: /usr/lib/libSystem.B.dylib\n";
        let nested = format!(
            "{valid}exports:\n  - targets: [ arm64-macos ]\n    targets: [ arm64-macos ]\n    install-name: /usr/lib/nested.dylib\n    tbd-version: 4\n"
        );
        assert!(validate_tapi(nested.as_bytes()).is_ok());
        for (text, expected) in [
            (
                format!("{valid}install-name: /usr/lib/second.dylib\n"),
                "tapi-field-duplicate",
            ),
            (
                valid.replace("install-name:", "  install-name:"),
                "tapi-install",
            ),
            (valid.replace("targets:", "  targets:"), "tapi-targets"),
            (
                valid.replace("tbd-version:", "  tbd-version:"),
                "tapi-version",
            ),
            (
                valid.replace("install-name: /usr/lib/libSystem.B.dylib\n", ""),
                "tapi-install",
            ),
        ] {
            assert!(
                matches!(validate_tapi(text.as_bytes()), Err(crate::CodegenError::Obfuscation {code: "X11-CLI-OBF-003", stage, ..}) if stage == expected),
                "{expected}"
            );
        }
    }
    #[test]
    fn tapi_dotted_arch_suffixes_preserve_host_match_and_token_rejection() {
        let stub = "--- !tapi-tbd\ntbd-version: 4\ntargets: [ arm64e.x1-macos, arm64e.x2-macos, arm64-macos, x86_64-macos ]\ninstall-name: /usr/lib/system/libsystem_c.dylib\n";
        assert!(validate_tapi(stub.as_bytes()).is_ok());
        assert!(
            validate_tapi(
                stub.replace(
                    "/usr/lib/system/libsystem_c.dylib",
                    "/System/Library/Frameworks/Test.dylib"
                )
                .as_bytes()
            )
            .is_ok()
        );
        for token in [
            "arm64e x1-macos",
            "arm64e/x1-macos",
            "arm64e$x1-macos",
            "\"arm64e.x1-macos\"",
            "arm64e\u{0001}x1-macos",
        ] {
            assert!(
                validate_tapi(stub.replace("arm64e.x1-macos", token).as_bytes()).is_err(),
                "{token:?}"
            );
        }
        assert!(
            validate_tapi(
                stub.replace("arm64-macos, x86_64-macos", "riscv64-macos")
                    .as_bytes()
            )
            .is_err()
        );
    }
    #[test]
    fn tapi_requires_manifest_root_and_host_system_structure() {
        let root = std::env::temp_dir().join(format!("xiao-tapi-roots-{}", std::process::id()));
        let inside = root.join("sdk");
        std::fs::create_dir_all(&inside).unwrap();
        let valid = "--- !tapi-tbd\ntbd-version: 4\ntargets: [ x86_64-macos, arm64-macos ]\ninstall-name: /usr/lib/libSystem.B.dylib\n";
        let stub = inside.join("system.tbd");
        std::fs::write(&stub, valid).unwrap();
        assert!(bind(&stub, std::slice::from_ref(&inside)).is_ok());
        assert!(bind(&stub, &[]).is_err());
        let outside = root.join("external.tbd");
        std::fs::write(&outside, valid).unwrap();
        assert!(bind(&outside, std::slice::from_ref(&inside)).is_err());
        for invalid in [
            valid.replace("x86_64-macos, arm64-macos", "riscv64-macos"),
            valid.replace("/usr/lib/", "/external/"),
            valid.replace("/usr/lib/", "/usr/lib/../"),
            valid.replace("tbd-version: 4", "tbd-version: nope"),
            format!("{valid}tbd-version: 4\n"),
        ] {
            std::fs::write(&stub, invalid).unwrap();
            assert!(bind(&stub, std::slice::from_ref(&inside)).is_err());
        }
        #[cfg(unix)]
        {
            let link = inside.join("escape.tbd");
            std::os::unix::fs::symlink(&outside, &link).unwrap();
            assert!(bind(&link, std::slice::from_ref(&inside)).is_err());
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn text_cap_tokens_and_native_single_read_accounting() {
        let root =
            std::env::temp_dir().join(format!("xiao-link-text-bounds-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let path = root.join("input");
        std::fs::write(&path, vec![b' '; TEXT_BYTES + 1]).unwrap();
        assert!(matches!(
            bind(&path, &[]),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "link-text-size",
                ..
            })
        ));
        assert!(matches!(
            script_references(&"( ".repeat(MAX_TOKENS + 1)),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "link-script-token-budget"
            })
        ));
        assert!(matches!(
            script_references(&format!(
                "INPUT ( {} )",
                "lib.so ".repeat(MAX_REFERENCES + 1)
            )),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-007",
                stage: "identity-resource-budget"
            })
        ));
        let data = b"\x7fELF\xff";
        std::fs::write(&path, data).unwrap();
        let mut budget = fixture_budget(10, data.len() as u64);
        let roots = SearchRoots::new(&[], &budget).unwrap();
        bind_budget(&path, &roots, &mut budget).unwrap();
        assert_eq!(budget.bytes, data.len() as u64);
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[ignore = "isolated RSS fixture; run explicitly and measure process peak"]
    fn identity_memory_fixture() {
        let root = std::env::temp_dir().join(format!("xiao-link-rss-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        for n in 0..24 {
            let text = if n == 23 {
                "GROUP ( native.so )".to_owned()
            } else {
                format!("GROUP ( level{} )", n + 1)
            };
            let mut padded = String::with_capacity(TEXT_BYTES);
            padded.push_str("/*");
            padded.extend(std::iter::repeat_n('x', TEXT_BYTES - text.len() - 4));
            padded.push_str("*/");
            padded.push_str(&text);
            std::fs::write(root.join(format!("level{n}")), padded).unwrap();
        }
        let native = root.join("native.so");
        let mut bytes = vec![0u8; 32 * 1024 * 1024];
        bytes[..4].copy_from_slice(b"\x7fELF");
        std::fs::write(&native, &bytes).unwrap();
        drop(bytes);
        let identity = bind(&root.join("level0"), std::slice::from_ref(&root)).unwrap();
        std::hint::black_box(identity);
        println!(
            "text_depth=24 text_bytes_each={} native_bytes={} parent_bytes_released_before_recursion=true",
            TEXT_BYTES,
            32 * 1024 * 1024
        );
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn relative_names_library_tokens_cycles_and_depth_are_bound_or_rejected() {
        let root = std::env::temp_dir().join(format!("xiao-gcc-script-{}", std::process::id()));
        let other = root.join("other");
        std::fs::create_dir_all(&other).unwrap();
        let script = root.join("libgcc_s.so");
        let elf = root.join("libgcc_s.so.1");
        let archive = root.join(if cfg!(windows) { "gcc.lib" } else { "libgcc.a" });
        std::fs::write(&script, "GROUP ( libgcc_s.so.1 -lgcc )").unwrap();
        std::fs::write(&elf, b"\x7fELF\xff").unwrap();
        std::fs::write(&archive, b"!<arch>\n").unwrap();
        let dirs = vec![root.clone()];
        let first = bind(&script, &dirs).unwrap();
        assert_eq!(first["references"].as_array().unwrap().len(), 2);
        std::fs::write(&elf, b"\x7fELF\xfe").unwrap();
        assert_ne!(first, bind(&script, &dirs).unwrap());
        std::fs::copy(&elf, other.join("libgcc_s.so.1")).unwrap();
        assert!(bind(&script, &[root.clone(), other]).is_err());
        std::fs::remove_file(&elf).unwrap();
        assert!(bind(&script, &dirs).is_err());
        std::fs::write(&script, "GROUP ( libgcc_s.so )").unwrap();
        assert!(matches!(
            bind(&script, &dirs),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-003",
                stage: "link-script-cycle"
            })
        ));
        for n in 0..34 {
            std::fs::write(
                root.join(format!("depth{n}")),
                if n == 33 {
                    "GROUP ( libgcc_s.so.1 )".to_owned()
                } else {
                    format!("GROUP ( depth{} )", n + 1)
                },
            )
            .unwrap();
        }
        assert!(matches!(
            bind(&root.join("depth0"), &dirs),
            Err(crate::CodegenError::Obfuscation {
                code: "X11-CLI-OBF-003",
                stage: "link-script-depth",
                ..
            })
        ));
        for text in [
            "SEARCH_DIR ( /tmp )",
            "OUTPUT ( x )",
            "TARGET ( elf )",
            "INCLUDE file",
            "PROVIDE ( x = 1 )",
            "GROUP ( -l:foo )",
            "GROUP ( ../lib.so )",
            "GROUP ( lib*.so )",
            "GROUP ( $LIB )",
            "GROUP ( x=1 )",
            "random text",
        ] {
            assert!(script_references(text).is_err(), "{text}");
        }
        std::fs::remove_dir_all(root).unwrap();
    }

    #[test]
    #[cfg(unix)]
    fn link_references_and_explicit_aliases_cannot_escape_roots() {
        use std::os::unix::fs::symlink;
        let stage =
            super::super::Staging::new(&std::env::temp_dir().join("script-escape.exe")).unwrap();
        let sdk = stage.0.join("sdk");
        let external = stage.0.join("sdk-outside");
        std::fs::create_dir(&sdk).unwrap();
        std::fs::create_dir(&external).unwrap();
        let native = external.join("native.so");
        std::fs::write(&native, b"\x7fELF\xff").unwrap();
        symlink(&native, sdk.join("libescape.so")).unwrap();
        symlink(&external, sdk.join("escaped-dir")).unwrap();
        let dirs = std::slice::from_ref(&sdk);
        // Explicit native input outside the SDK remains supported.
        assert!(bind(&native, dirs).is_ok());
        symlink("native.so", external.join("local-alias.so")).unwrap();
        assert!(bind(&external.join("local-alias.so"), dirs).is_ok());
        let escapes = |result| {
            assert!(matches!(
                result,
                Err(crate::CodegenError::Obfuscation {
                    code: "X11-CLI-OBF-003",
                    stage: OUTSIDE_ROOTS
                })
            ));
        };
        escapes(bind(&sdk.join("libescape.so"), dirs));
        escapes(bind(&sdk.join("escaped-dir/native.so"), dirs));
        let script = sdk.join("script.so");
        for token in [
            "libescape.so",
            "-lescape",
            &native.to_string_lossy(),
            &sdk.join("escaped-dir/native.so").to_string_lossy(),
        ] {
            std::fs::write(&script, format!("GROUP ( {token} )")).unwrap();
            escapes(bind(&script, dirs));
        }
        let in_root = sdk.join("inside.so");
        std::fs::write(&in_root, b"\x7fELF\xff").unwrap();
        symlink("inside.so", sdk.join("alias.so")).unwrap();
        std::fs::write(&script, "GROUP ( alias.so )").unwrap();
        assert_eq!(
            bind(&script, dirs).unwrap()["references"][0],
            bind(&in_root, dirs).unwrap()
        );
    }
    #[test]
    fn strict_scripts_and_tapi_bind_actual_reference_contents() {
        let root = std::env::temp_dir().join(format!("xiao-link-script-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        let elf = root.join("lib.so");
        std::fs::write(&elf, b"\x7fELF\xff").unwrap();
        let script = root.join("script.so");
        std::fs::write(
            &script,
            format!(
                "/* system */ GROUP ( {} AS_NEEDED ( {} ) )",
                elf.display(),
                elf.display()
            ),
        )
        .unwrap();
        // Windows paths are not in the allowed GNU absolute-path grammar.
        if cfg!(unix) {
            let before = bind(&script, std::slice::from_ref(&root)).unwrap();
            std::fs::write(&elf, b"\x7fELF\xfe").unwrap();
            assert_ne!(before, bind(&script, std::slice::from_ref(&root)).unwrap());
        }
        assert!(script_references("GROUP ( -l:libc.so )").is_err());
        assert!(script_references("random text").is_err());
        assert!(script_references("SEARCH_DIR ( /tmp )").is_err());
        let tbd = root.join("lib.tbd");
        std::fs::write(
            &tbd,
            "--- !tapi-tbd\ntbd-version: 4\ntargets: [ x86_64-macos, arm64-macos ]\ninstall-name: /usr/lib/libSystem.B.dylib\n",
        )
        .unwrap();
        assert!(bind(&tbd, std::slice::from_ref(&root)).unwrap()["residual"].is_string());
        std::fs::remove_dir_all(root).unwrap();
    }
}
