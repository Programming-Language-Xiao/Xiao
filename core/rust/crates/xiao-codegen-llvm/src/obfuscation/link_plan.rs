//! Parse clang's quoted -### command without a shell; erase implicit search roots.
use super::failure;
use crate::{ObjectFormat, Result};
use std::path::{Path, PathBuf};

/// Retain one pinned linker command and replace every search path with manifest order.
pub(crate) fn arguments(
    text: &str,
    linker: &Path,
    directories: &[PathBuf],
    format: ObjectFormat,
) -> Result<Vec<String>> {
    let mut plans = Vec::new();
    for line in text
        .lines()
        .filter(|line| line.trim_start().starts_with('"'))
    {
        let args = quoted_tokens(line)?;
        if args.is_empty() {
            continue;
        }
        let selected = PathBuf::from(&args[0]);
        // Windows clang prints lld-link without its .exe suffix in -###.
        let selected = if cfg!(windows) && selected.extension().is_none() {
            selected.with_extension("exe")
        } else {
            selected
        };
        if std::fs::canonicalize(selected).ok() != std::fs::canonicalize(linker).ok() {
            return Err(failure(3, "unexpected-driver-link-command"));
        }
        plans.push(args);
    }
    if plans.len() != 1 {
        return Err(failure(3, "ambiguous-driver-link-plan"));
    }
    let mut result = Vec::new();
    let mut skip = false;
    for arg in plans.remove(0).into_iter().skip(1) {
        if skip {
            skip = false;
            continue;
        }
        let lower = arg.to_ascii_lowercase();
        if arg == "-L" {
            skip = true;
            continue;
        }
        if arg.starts_with("-L") || lower.starts_with("/libpath:") || lower.starts_with("-libpath:")
        {
            continue;
        }
        let searched_library = !Path::new(&arg).is_absolute()
            && ([".lib", ".a", ".so", ".dylib", ".tbd"]
                .iter()
                .any(|suffix| lower.ends_with(suffix))
                || lower.contains(".so."));
        if arg.starts_with('@')
            || arg.starts_with("-l")
            || arg.starts_with("-F")
            || arg.starts_with("-iframework")
            || arg == "-framework"
            || lower.starts_with("/defaultlib:")
            || lower.starts_with("-defaultlib:")
            || searched_library
        {
            return Err(failure(3, "unbound-driver-link-search"));
        }
        result.push(arg);
    }
    if skip {
        return Err(failure(3, "incomplete-driver-link-plan"));
    }
    let mut fixed = directories
        .iter()
        .map(|p| {
            if format == ObjectFormat::Coff {
                format!("/libpath:{}", p.display())
            } else {
                format!("-L{}", p.display())
            }
        })
        .collect::<Vec<_>>();
    fixed.extend(result);
    Ok(fixed)
}
fn quoted_tokens(line: &str) -> Result<Vec<String>> {
    let mut chars = line.chars().peekable();
    let mut tokens = Vec::new();
    loop {
        while chars.peek().is_some_and(|c| c.is_whitespace()) {
            chars.next();
        }
        if chars.peek().is_none() {
            break;
        }
        if chars.next() != Some('"') {
            return Err(failure(3, "unquoted-driver-link-plan"));
        }
        let mut token = String::new();
        let mut closed = false;
        while let Some(c) = chars.next() {
            match c {
                '"' => {
                    closed = true;
                    break;
                }
                '\\' => {
                    let next = chars
                        .next()
                        .ok_or_else(|| failure(3, "driver-link-escape"))?;
                    if next != '\\' && next != '"' {
                        return Err(failure(3, "driver-link-escape"));
                    }
                    token.push(next);
                }
                _ => token.push(c),
            }
        }
        if !closed || chars.peek().is_some_and(|c| !c.is_whitespace()) {
            return Err(failure(3, "malformed-driver-link-plan"));
        }
        tokens.push(token);
    }
    Ok(tokens)
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn quote_parser_and_search_filter_keep_only_explicit_order() {
        let linker = std::env::current_exe().unwrap();
        let escaped = linker.to_string_lossy().replace('\\', "\\\\");
        let text = format!(
            " \"{escaped}\" \"-Limplicit\" \"-L\" \"other\" \"/libpath:hidden\" \"input.o\" \"-o\" \"out\""
        );
        assert_eq!(
            arguments(
                &text,
                &linker,
                &[PathBuf::from("first"), PathBuf::from("second")],
                ObjectFormat::Elf
            )
            .unwrap(),
            ["-Lfirst", "-Lsecond", "input.o", "-o", "out"]
        );
        assert!(quoted_tokens("\"tool\" unquoted").is_err());
        assert!(quoted_tokens("\"unfinished").is_err());
    }
    #[test]
    fn search_inputs_and_multiple_or_compiler_commands_fail_closed() {
        let linker = std::env::current_exe().unwrap();
        let escaped = linker.to_string_lossy().replace('\\', "\\\\");
        for input in [
            "-lfoo",
            "foo.lib",
            "foo.a",
            "foo.so",
            "foo.so.1",
            "foo.dylib",
            "foo.tbd",
            "-iframework",
            "-Felsewhere",
            "-framework",
            "@response",
            "/defaultlib:foo",
        ] {
            let plan = format!("\"{escaped}\" \"{input}\"");
            assert!(
                arguments(&plan, &linker, &[], ObjectFormat::Elf).is_err(),
                "{input}"
            );
        }
        let plan = format!("\"{escaped}\" \"{escaped}\" \"--gc-sections\"");
        assert!(arguments(&plan, &linker, &[], ObjectFormat::Elf).is_ok());
        assert!(arguments(&format!("{plan}\n{plan}"), &linker, &[], ObjectFormat::Elf).is_err());
        assert!(
            arguments(
                "\"/unknown/clang\" \"-cc1\"",
                &linker,
                &[],
                ObjectFormat::Elf
            )
            .is_err()
        );
    }
}
