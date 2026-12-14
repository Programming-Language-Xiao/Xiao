//! Strict system linker-script/TAPI content identity, without search directives.
use super::failure;
use crate::Result;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub(super) fn bind(path: &Path, directories: &[PathBuf]) -> Result<Value> {
    visit(path, directories, &mut std::collections::BTreeSet::new(), 0)
}
fn visit(
    path: &Path,
    directories: &[PathBuf],
    active: &mut std::collections::BTreeSet<PathBuf>,
    depth: usize,
) -> Result<Value> {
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
    let bytes = std::fs::read(path).map_err(|_| failure(3, "link-input-read"))?;
    let mut references = Vec::new();
    let mut residual = None;
    if bytes.starts_with(b"--- !tapi-tbd") {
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
            references.push(visit(&target, directories, active, depth + 1)?);
        }
    } else {
        super::tools::reject_native(path)?;
    }
    active.remove(&canonical);
    Ok(json!({"sha256":super::digest(&bytes),"references":references,"residual":residual}))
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
            "--- !tapi-tbd\ninstall-name: /usr/lib/libSystem.B.dylib\n",
        )
        .unwrap();
        assert!(bind(&tbd, std::slice::from_ref(&root)).unwrap()["residual"].is_string());
        std::fs::remove_dir_all(root).unwrap();
    }
}
