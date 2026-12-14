//! Strict system linker-script/TAPI content identity, without search directives.
use super::failure;
use crate::Result;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

#[cfg(test)]
/// Test convenience entry point using the same production recursive limits.
pub(super) fn bind(
    path: &Path,
    directories: &[PathBuf],
    deadline: std::time::Instant,
) -> Result<Value> {
    let mut budget = super::identity_budget::Budget {
        deadline,
        nodes: 0,
        bytes: 0,
        max_nodes: 4096,
        max_bytes: 512 * 1024 * 1024,
    };
    bind_budget(path, directories, &mut budget)
}

/// Bind one actual input while sharing the complete link identity's cumulative budget.
pub(super) fn bind_budget(
    path: &Path,
    directories: &[PathBuf],
    budget: &mut super::identity_budget::Budget,
) -> Result<Value> {
    visit(
        path,
        directories,
        &mut std::collections::BTreeSet::new(),
        0,
        budget,
    )
}
fn visit(
    path: &Path,
    directories: &[PathBuf],
    active: &mut std::collections::BTreeSet<PathBuf>,
    depth: usize,
    budget: &mut super::identity_budget::Budget,
) -> Result<Value> {
    budget.node()?;
    if depth >= 32 {
        return Err(failure(3, "link-script-depth"));
    }
    if !path.is_absolute() {
        return Err(failure(3, "relative-link-input"));
    }
    let canonical = std::fs::canonicalize(path).map_err(|_| failure(3, "link-input-read"))?;
    super::inputs::require_immutable(path)?;
    if !active.insert(canonical.clone()) {
        return Err(failure(3, "link-script-cycle"));
    }
    let bytes = budget.read(path)?;
    let mut references = Vec::new();
    let mut residual = None;
    if bytes.starts_with(b"--- !tapi-tbd")
        || bytes
            .iter()
            .skip_while(|b| b.is_ascii_whitespace())
            .copied()
            .take(13)
            .collect::<Vec<_>>()
            .starts_with(b"--- !tapi-tbd")
    {
        validate_tapi(&bytes)?;
        residual = Some(
            "TAPI install-name system dylib not hashed; relies on OS and trusted local assumption",
        );
    } else if bytes.starts_with(b"\x7fELF") || bytes.starts_with(b"!<arch>\n") {
        super::tools::reject_native(path)?;
    } else if let Ok(text) = std::str::from_utf8(&bytes) {
        for reference in script_references(text)? {
            let target = if let Some(name) = reference.strip_prefix("-l") {
                super::inputs::resolve_library(name, directories)?
            } else if reference.starts_with('/') {
                PathBuf::from(&reference)
            } else {
                resolve_filename(&reference, directories)?
            };
            references.push(visit(&target, directories, active, depth + 1, budget)?);
        }
    } else {
        super::tools::reject_native(path)?;
    }
    active.remove(&canonical);
    Ok(json!({"sha256":super::digest(&bytes),"references":references,"residual":residual}))
}

fn validate_tapi(bytes: &[u8]) -> Result<()> {
    let fail = || failure(3, "indirect-or-unknown-link-input");
    if bytes.len() > 8 * 1024 * 1024 || bytes.contains(&0) {
        return Err(fail());
    }
    let text = std::str::from_utf8(bytes).map_err(|_| fail())?;
    if text.lines().find(|line| !line.trim().is_empty()) != Some("--- !tapi-tbd") {
        return Err(fail());
    }
    let version = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("tbd-version:"))
        .any(|v| !v.trim().is_empty() && v.trim().bytes().all(|b| b.is_ascii_digit()));
    let install = text
        .lines()
        .filter_map(|line| line.trim().strip_prefix("install-name:"))
        .any(|v| {
            let p = v.trim().trim_matches(['\'', '"']);
            p.starts_with('/') && p.ends_with(".dylib") && !p.chars().any(char::is_whitespace)
        });
    if !version || !install {
        return Err(fail());
    }
    Ok(())
}

fn resolve_filename(name: &str, directories: &[PathBuf]) -> Result<PathBuf> {
    let mut found = std::collections::BTreeSet::new();
    for directory in directories {
        let path = directory.join(name);
        if path.is_file() {
            found.insert(
                std::fs::canonicalize(path).map_err(|_| failure(3, "link-script-resolve"))?,
            );
        }
    }
    if found.len() != 1 {
        return Err(failure(3, "link-script-missing-or-ambiguous"));
    }
    found
        .into_iter()
        .next()
        .ok_or_else(|| failure(3, "link-script-resolve"))
}

fn script_references(text: &str) -> Result<Vec<String>> {
    let mut clean = String::new();
    let mut rest = text;
    while let Some(start) = rest.find("/*") {
        clean.push_str(&rest[..start]);
        let tail = &rest[start + 2..];
        let end = tail
            .find("*/")
            .ok_or_else(|| failure(3, "link-script-comment"))?;
        rest = &tail[end + 2..];
    }
    clean.push_str(rest);
    let spaced = clean.replace('(', " ( ").replace(')', " ) ");
    let tokens = spaced.split_whitespace().collect::<Vec<_>>();
    let mut at = 0;
    // The real WSL libc/libm scripts declare this literal target before GROUP.
    if tokens.first() == Some(&"OUTPUT_FORMAT") {
        if tokens.get(1..4) != Some(&["(", "elf64-x86-64", ")"][..]) {
            return Err(failure(3, "link-script-format"));
        }
        at = 4;
    }
    fn group(tokens: &[&str], at: &mut usize, paths: &mut Vec<String>, nested: bool) -> Result<()> {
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
            let token = *tokens
                .get(*at)
                .ok_or_else(|| failure(3, "link-script-grammar"))?;
            if token == "AS_NEEDED" {
                if nested {
                    return Err(failure(3, "link-script-nesting"));
                }
                if paths.len() > 4096 {
                    return Err(failure(3, "link-script-depth"));
                }
                group(tokens, at, paths, true)?;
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
                paths.push(token.to_owned());
                *at += 1;
            }
        }
        *at += 1;
        Ok(())
    }
    let mut paths = Vec::new();
    group(&tokens, &mut at, &mut paths, false)?;
    if at != tokens.len() || paths.is_empty() {
        return Err(failure(3, "link-script-trailing-or-empty"));
    }
    Ok(paths)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn recursive_identity_obeys_global_node_byte_and_deadline_budgets() {
        let root =
            std::env::temp_dir().join(format!("xiao-script-global-budget-{}", std::process::id()));
        std::fs::create_dir_all(&root).unwrap();
        std::fs::write(root.join("shared.so"), b"\x7fELF\xff").unwrap();
        let script = root.join("group.so");
        std::fs::write(&script, "GROUP ( shared.so shared.so shared.so )").unwrap();
        let budget = || super::super::identity_budget::Budget {
            deadline: std::time::Instant::now() + std::time::Duration::from_secs(5),
            nodes: 0,
            bytes: 0,
            max_nodes: 3,
            max_bytes: 1000,
        };
        assert!(bind_budget(&script, std::slice::from_ref(&root), &mut budget()).is_err());
        let mut small = budget();
        small.max_nodes = 100;
        small.max_bytes = 4;
        assert!(bind_budget(&script, std::slice::from_ref(&root), &mut small).is_err());
        let mut expired = budget();
        expired.deadline = std::time::Instant::now();
        assert!(bind_budget(&script, std::slice::from_ref(&root), &mut expired).is_err());
        std::fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn tapi_schema_is_bounded_and_rejects_prefix_only_or_binary_stubs() {
        assert!(
            validate_tapi(
                b"--- !tapi-tbd\ntbd-version: 4\ninstall-name: '/usr/lib/libSystem.B.dylib'\n"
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
                    stage: "indirect-or-unknown-link-input",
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
        assert!(bind(&script, &dirs).is_err());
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
            "--- !tapi-tbd\ntbd-version: 4\ninstall-name: /usr/lib/libSystem.B.dylib\n",
        )
        .unwrap();
        assert!(bind(&tbd, std::slice::from_ref(&root)).unwrap()["residual"].is_string());
        std::fs::remove_dir_all(root).unwrap();
    }
}
