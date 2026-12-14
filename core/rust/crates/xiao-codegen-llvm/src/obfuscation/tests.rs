//! Boundary tests require no external LLVM installation.
use super::*;

#[test]
fn auxiliary_ir_is_rejected_without_touching_existing_or_unwritable_targets() {
    let root = std::env::temp_dir().join(format!("xiao-obf-no-aux-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let old = root.join("old.exe");
    fs::write(&old, b"old executable").unwrap();
    let directory = root.join("directory.ll");
    fs::create_dir(&directory).unwrap();
    let readonly = root.join("readonly.ll");
    fs::write(&readonly, b"old IR").unwrap();
    let original_permissions = fs::metadata(&readonly).unwrap().permissions();
    let mut permissions = original_permissions.clone();
    permissions.set_readonly(true);
    fs::set_permissions(&readonly, permissions).unwrap();
    for path in [&directory, &readonly, &root.join("absent-parent/output.ll")] {
        assert!(matches!(
            reject_auxiliary_output(Some(path)),
            Err(CodegenError::Obfuscation {
                code: "X11-CLI-OBF-009",
                ..
            })
        ));
    }
    assert_eq!(fs::read(&old).unwrap(), b"old executable");
    assert_eq!(fs::read(&readonly).unwrap(), b"old IR");
    assert!(directory.is_dir());
    #[cfg(windows)]
    {
        fs::set_permissions(&readonly, original_permissions).unwrap();
    }
    fs::remove_dir_all(root).unwrap();
}

#[test]
#[ignore = "only launched by the isolated crash mapping test"]
fn crash_fixture() {
    std::process::abort();
}

#[test]
#[ignore = "only launched as an isolated process by budget tests"]
fn budget_fixture() {
    match std::env::var("XIAO_OBF_TEST_WORKLOAD").as_deref() {
        Ok("sleep") => std::thread::sleep(std::time::Duration::from_secs(30)),
        Ok("memory") => {
            let mut pages = Vec::new();
            for _ in 0..1200 {
                let mut page = vec![0u8; 1024 * 1024];
                for byte in page.iter_mut().step_by(4096) {
                    *byte = 1;
                }
                pages.push(page);
            }
            // Keep the over-limit working set active long enough for RSS sampling,
            // including macOS under memory pressure; do not just retain cold pages.
            let hold_until = std::time::Instant::now() + std::time::Duration::from_secs(8);
            while std::time::Instant::now() < hold_until {
                for page in &mut pages {
                    for byte in page.iter_mut().step_by(4096) {
                        *byte = std::hint::black_box(*byte).wrapping_add(1);
                    }
                    std::hint::black_box(&mut *page);
                }
                std::hint::black_box(&pages);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
            std::hint::black_box(&pages);
        }
        _ => panic!("fixture must be explicitly selected"),
    }
}

#[test]
fn process_budget_terminates_and_reaps_timeout_and_memory() {
    for mode in ["sleep", "memory"] {
        let mut command = std::process::Command::new(std::env::current_exe().unwrap());
        command
            .args([
                "--exact",
                "obfuscation::tests::budget_fixture",
                "--ignored",
                "--nocapture",
            ])
            .env("XIAO_OBF_TEST_WORKLOAD", mode);
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_millis(if mode == "sleep" { 100 } else { 20000 });
        let result = process::run(&mut command, deadline, "test-budget");
        assert!(
            matches!(
                result,
                Err(CodegenError::Obfuscation {
                    code: "X11-CLI-OBF-007",
                    ..
                })
            ),
            "{mode}: {result:?}"
        );
    }
}

#[test]
fn startup_is_not_sent_to_obfuscation_and_definition_ids_are_stable() {
    let text = "define void @xiao_entry() {\n  ret void\n}\ndefine i32 @main() {\n  call void @xiao_entry()\n  ret i32 0\n}\n";
    let (user, startup) = isolate_startup(text).unwrap();
    assert_eq!(definitions(&user), ["xiao_entry"]);
    assert_eq!(definitions(&startup), ["main"]);
    assert_eq!(user + &startup, text);
}

#[test]
fn config_is_lossless_normalized_and_redacted() {
    let config = ObfuscationConfig::from_value(json!({"schema_version":1,"passes":["fla","sub","sub","bcf"],"seed":"18446744073709551615"})).unwrap();
    assert_eq!(config.passes, ["sub", "bcf", "fla"]);
    assert_eq!(config.seed, u64::MAX.to_string());
    assert!(!format!("{config:?}").contains(&config.seed));
    for seed in [
        json!(0),
        json!("0"),
        json!("-1"),
        json!("18446744073709551616"),
        json!("1.0"),
        json!(" 1"),
        json!("١"),
    ] {
        assert!(
            ObfuscationConfig::from_value(json!({"schema_version":1,"passes":["sub"],"seed":seed}))
                .is_err()
        );
    }
    for value in [
        json!({"schema_version":2,"passes":["sub"],"seed":"1"}),
        json!({"schema_version":1,"passes":[],"seed":"1"}),
        json!({"schema_version":1,"passes":["other"],"seed":"1"}),
    ] {
        assert!(ObfuscationConfig::from_value(value).is_err());
    }
}
#[test]
fn each_requested_pass_must_report_changed() {
    let config = ObfuscationConfig::from_value(
        json!({"schema_version":1,"passes":["sub","fla"],"seed":"1"}),
    )
    .unwrap();
    let mut report = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"user","declaration":false,"passes":[{"id":"substitution","status":"ran","changed":true},{"id":"flattening","status":"ran","changed":false}]}]});
    assert!(changed_report(&report, &config, &["user".to_owned()]).is_err());
    report["functions"][0]["passes"][1]["changed"] = json!(true);
    // An upstream Changed bit alone is insufficient, even when every bit is true.
    assert!(changed_report(&report, &config, &["user".to_owned()]).is_err());
    for entry in report["functions"][0]["passes"].as_array_mut().unwrap() {
        entry["transformations"] = json!(1);
        entry["eligible"] = json!(true);
        entry["actual_changed"] = json!(true);
    }
    assert!(changed_report(&report, &config, &["user".to_owned()]).is_ok());
    report["functions"][0]["passes"][1] =
        json!({"id":"flattening","status":"skipped","skip_reason":"budget exceeded"});
    assert!(matches!(
        changed_report(&report, &config, &["user".to_owned()]),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-007",
            ..
        })
    ));
}
#[test]
fn missing_duplicate_and_unsupported_records_fail_closed() {
    let config =
        ObfuscationConfig::from_value(json!({"schema_version":1,"passes":["bcf"],"seed":"1"}))
            .unwrap();
    let entry = json!({"id":"bcf","status":"ran","changed":true,"actual_changed":true,"eligible":true,"transformations":1});
    let report = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"user","declaration":false,"passes":[entry.clone()]}]});
    assert!(changed_report(&report, &config, &["missing".to_owned()]).is_err());
    let mut invalid = report.clone();
    invalid["functions"][0]["passes"] = json!([entry.clone(), entry]);
    assert!(changed_report(&invalid, &config, &["user".to_owned()]).is_err());
    invalid = report.clone();
    invalid["functions"][0]["passes"][0] =
        json!({"id":"bcf","status":"skipped","skip_reason":"unsupported"});
    assert!(changed_report(&invalid, &config, &["user".to_owned()]).is_err());
    invalid = report;
    invalid["functions"][0]["passes"][0]["budget_limited"] = json!(true);
    assert!(matches!(
        changed_report(&invalid, &config, &["user".to_owned()]),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-007",
            ..
        })
    ));
}
#[test]
fn embedded_identity_is_framed_and_integrity_checked() {
    let value = json!({"domain":DOMAIN,"config":{"seed":"1"}});
    let payload = serde_json::to_vec(&value).unwrap();
    let mut bytes = MAGIC.to_vec();
    bytes.extend_from_slice(&(payload.len() as u64).to_le_bytes());
    bytes.extend_from_slice(&payload);
    bytes.extend_from_slice(digest(&payload).as_bytes());
    assert_eq!(read_identity_bytes(&bytes).unwrap(), Some(value));
    assert_eq!(read_identity_bytes(b"old executable").unwrap(), None);
    bytes[MAGIC.len() + 8] ^= 1;
    assert!(read_identity_bytes(&bytes).is_err());
    assert!(read_identity_bytes(MAGIC).is_err());
}
#[test]
fn staging_failure_preserves_existing_executable() {
    let root = std::env::temp_dir().join(format!("xiao-obf-test-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let output = root.join("old.exe");
    fs::write(&output, b"old").unwrap();
    {
        let stage = Staging::new(&output).unwrap();
        fs::write(stage.0.join("partial"), b"partial").unwrap();
    }
    assert_eq!(fs::read(&output).unwrap(), b"old");
    fs::remove_dir_all(&root).unwrap();
}

#[test]
fn atomic_publish_replaces_whole_file_and_failures_preserve_old_bytes() {
    let root = std::env::temp_dir().join(format!("xiao-obf-publish-{}", std::process::id()));
    fs::create_dir_all(&root).unwrap();
    let output = root.join("old.exe");
    fs::write(&output, b"old executable").unwrap();
    assert!(publish(&root.join("absent"), &output).is_err());
    assert_eq!(fs::read(&output).unwrap(), b"old executable");
    let staging = Staging::new(&output).unwrap();
    let staged = staging.0.join("new.exe");
    fs::write(&staged, b"new executable").unwrap();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&output)
            .unwrap();
        assert!(matches!(
            publish(&staged, &output),
            Err(CodegenError::Obfuscation {
                code: "X11-CLI-OBF-010",
                ..
            })
        ));
        drop(locked);
        assert_eq!(fs::read(&output).unwrap(), b"old executable");
        assert!(staged.exists());
    }
    assert_eq!(publish(&staged, &output).unwrap(), b"new executable");
    assert_eq!(fs::read(&output).unwrap(), b"new executable");
    assert!(!staged.exists());
    drop(staging);
    fs::remove_dir_all(root).unwrap();
}
