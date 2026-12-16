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
/// 验证严格零候选的 substitution budget_limited 记录被接受且不计入变换数。
#[test]
fn zero_candidate_budget_limited_substitution_is_accepted_without_credit() {
    let config =
        ObfuscationConfig::from_value(json!({"schema_version":1,"passes":["sub"],"seed":"1"}))
            .unwrap();
    let transformed = json!({"id":"substitution","status":"ran","changed":true,"actual_changed":true,"eligible":true,"eligible_sites":2,"transformations":2,"observation_reason":"","budget_limited":false});
    let zero = json!({"id":"substitution","status":"ran","changed":false,"actual_changed":false,"eligible":false,"eligible_sites":0,"transformations":0,"observation_reason":"no_eligible_sites","budget_limited":true});
    let report = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"xiao_entry","declaration":false,"passes":[transformed]},{"name":"xiao_application_main","declaration":false,"passes":[zero.clone()]}]});
    let required = ["xiao_entry".to_owned(), "xiao_application_main".to_owned()];
    let summary = changed_report(&report, &config, &required).unwrap();
    assert_eq!(
        summary["passes"][0]["changed_functions"],
        json!(["xiao_entry"])
    );
    let records = summary["passes"][0]["functions"].as_array().unwrap();
    assert_eq!(
        records[1],
        json!({"function":"xiao_application_main","eligible":false,"changed":false,"transformations":0,"reason":"no_eligible_sites"})
    );
    assert_eq!(
        records
            .iter()
            .map(|record| record["transformations"].as_u64().unwrap())
            .sum::<u64>(),
        2
    );
    // A zero-candidate function alone satisfies no changed requirement.
    let only_zero = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"xiao_application_main","declaration":false,"passes":[zero]}]});
    assert!(matches!(
        changed_report(&only_zero, &config, &["xiao_application_main".to_owned()]),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-008",
            stage: "zero-changed"
        })
    ));
}

/// 验证有候选、有变换或字段畸形的 budget_limited 记录仍失败关闭。
#[test]
fn budget_limited_rejects_candidates_transforms_and_malformed_records() {
    let config =
        ObfuscationConfig::from_value(json!({"schema_version":1,"passes":["sub"],"seed":"1"}))
            .unwrap();
    let required = ["user".to_owned()];
    let report_with = |entry: Value| json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"user","declaration":false,"passes":[entry]}]});
    // A genuine throttled run with eligible candidates/transformations stays rejected.
    let throttled = json!({"id":"substitution","status":"ran","changed":true,"actual_changed":true,"eligible":true,"eligible_sites":1,"transformations":1,"observation_reason":"","budget_limited":true});
    assert!(matches!(
        changed_report(&report_with(throttled), &config, &required),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-007",
            stage: "pass-budget-throttled"
        })
    ));
    let zero = json!({"id":"substitution","status":"ran","changed":false,"actual_changed":false,"eligible":false,"eligible_sites":0,"transformations":0,"observation_reason":"no_eligible_sites","budget_limited":true});
    // The strict zero-candidate record passes the budget gate but cannot satisfy changed coverage.
    assert!(matches!(
        changed_report(&report_with(zero.clone()), &config, &required),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-008",
            stage: "zero-changed"
        })
    ));
    type Mutation = (&'static str, Box<dyn Fn(&mut Value)>);
    let mutations: Vec<Mutation> = vec![
        (
            "eligible_sites>0",
            Box::new(|entry| entry["eligible_sites"] = json!(1)),
        ),
        (
            "eligible_sites string",
            Box::new(|entry| entry["eligible_sites"] = json!("0")),
        ),
        (
            "eligible_sites missing",
            Box::new(|entry| {
                entry.as_object_mut().unwrap().remove("eligible_sites");
            }),
        ),
        (
            "eligible true",
            Box::new(|entry| entry["eligible"] = json!(true)),
        ),
        (
            "eligible missing",
            Box::new(|entry| {
                entry.as_object_mut().unwrap().remove("eligible");
            }),
        ),
        (
            "transformations>0",
            Box::new(|entry| {
                entry["transformations"] = json!(1);
                entry["actual_changed"] = json!(true);
            }),
        ),
        (
            "transformations string",
            Box::new(|entry| entry["transformations"] = json!("0")),
        ),
        (
            "transformations missing",
            Box::new(|entry| {
                entry.as_object_mut().unwrap().remove("transformations");
            }),
        ),
        (
            "other reason",
            Box::new(|entry| entry["observation_reason"] = json!("budget_exhausted")),
        ),
        (
            "reason missing",
            Box::new(|entry| {
                entry.as_object_mut().unwrap().remove("observation_reason");
            }),
        ),
        (
            "status skipped",
            Box::new(|entry| {
                entry["status"] = json!("skipped");
                entry["skip_reason"] = json!("too few blocks");
            }),
        ),
        (
            "eligible with site but no transform",
            Box::new(|entry| {
                entry["eligible"] = json!(true);
                entry["eligible_sites"] = json!(1);
            }),
        ),
    ];
    for (name, mutate) in mutations {
        let mut entry = zero.clone();
        mutate(&mut entry);
        let result = changed_report(&report_with(entry), &config, &required);
        assert!(
            matches!(
                result,
                Err(CodegenError::Obfuscation {
                    code: "X11-CLI-OBF-007",
                    stage: "pass-budget-throttled"
                })
            ),
            "{name}: {result:?}"
        );
    }
    for limited in [json!("true"), json!(1), json!(null)] {
        let mut entry = zero.clone();
        entry["budget_limited"] = limited;
        assert!(matches!(
            changed_report(&report_with(entry), &config, &required),
            Err(CodegenError::Obfuscation {
                code: "X11-CLI-OBF-008",
                stage: "inconsistent-transformation-record"
            })
        ));
    }
    let mut inconsistent = zero;
    inconsistent["actual_changed"] = json!(true);
    assert!(matches!(
        changed_report(&report_with(inconsistent), &config, &required),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-008",
            stage: "inconsistent-transformation-record"
        })
    ));
}

/// 验证 flattening 仅接受 too few/too many blocks 结构跳过且不计入变换数。
#[test]
fn flattening_structural_skips_accept_too_few_and_too_many_blocks_without_credit() {
    let config =
        ObfuscationConfig::from_value(json!({"schema_version":1,"passes":["fla"],"seed":"1"}))
            .unwrap();
    let ran = json!({"id":"flattening","status":"ran","changed":true,"actual_changed":true,"eligible":true,"eligible_sites":1,"transformations":1,"observation_reason":"","budget_limited":false});
    let skipped = |reason: &str| json!({"id":"flattening","status":"skipped","skip_reason":reason,"observation_reason":reason,"changed":false,"actual_changed":false,"eligible":false,"eligible_sites":0,"transformations":0,"budget_limited":false});
    let report = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"xiao_entry","declaration":false,"passes":[ran]},{"name":"small","declaration":false,"passes":[skipped("too few blocks")]},{"name":"fused","declaration":false,"passes":[skipped("too many blocks")]}]});
    let required = [
        "xiao_entry".to_owned(),
        "small".to_owned(),
        "fused".to_owned(),
    ];
    let summary = changed_report(&report, &config, &required).unwrap();
    assert_eq!(
        summary["passes"][0]["changed_functions"],
        json!(["xiao_entry"])
    );
    let records = summary["passes"][0]["functions"].as_array().unwrap();
    assert_eq!(records[1]["skipped"], "too few blocks");
    assert_eq!(records[2]["skipped"], "too many blocks");
    assert_eq!(records[2]["transformations"], 0);
    assert_eq!(records[2]["changed"], false);
    assert_eq!(
        records
            .iter()
            .map(|record| record["transformations"].as_u64().unwrap())
            .sum::<u64>(),
        1
    );
    // Structural skips never satisfy changed coverage on their own.
    let only_skipped = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"fused","declaration":false,"passes":[skipped("too many blocks")]}]});
    assert!(matches!(
        changed_report(&only_skipped, &config, &["fused".to_owned()]),
        Err(CodegenError::Obfuscation {
            code: "X11-CLI-OBF-008",
            stage: "zero-changed"
        })
    ));
    // The same reason outside flattening or other flattening reasons stays fail-closed.
    for (pass_name, pass_id, reason) in [
        ("bcf", "bcf", "too many blocks"),
        ("fla", "flattening", "no candidates"),
    ] {
        let entry = json!({"id":pass_id,"status":"skipped","skip_reason":reason,"observation_reason":reason,"changed":false,"actual_changed":false,"eligible":false,"eligible_sites":0,"transformations":0,"budget_limited":false});
        let report = json!({"schema":"llvm_obfuscator.obf_map","functions":[{"name":"user","declaration":false,"passes":[entry]}]});
        let config = ObfuscationConfig::from_value(
            json!({"schema_version":1,"passes":[pass_name],"seed":"1"}),
        )
        .unwrap();
        assert!(matches!(
            changed_report(&report, &config, &["user".to_owned()]),
            Err(CodegenError::Obfuscation {
                code: "X11-CLI-OBF-008",
                stage: "unsupported-skip"
            })
        ));
    }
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
