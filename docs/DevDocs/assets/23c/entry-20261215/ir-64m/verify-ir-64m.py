#!/usr/bin/env python3
"""复核 23C-64M 证据目录：断言真实 CLI 拒绝、旧产物/缓存/半成品与文件大小约束。"""

import hashlib
import json
import pathlib
import subprocess
import sys

IR_BYTES = 64 * 1024 * 1024
MAX_EVIDENCE_FILE_BYTES = 1024 * 1024
PLATFORM_STATEMENTS = {"windows": 27000, "wsl": 29400}
PREFIX = "x = 0\n"
REPEATED_STATEMENT = "x = x + 1\n"


def load_json(path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def check_platform(root, name):
    directory = root / name
    checks = []

    def check(label, condition, detail=None):
        checks.append(
            {
                "check": label,
                "passed": bool(condition),
                "detail": detail,
            }
        )

    probe_path = directory / "probe.json"
    cleanup_path = directory / "cleanup.json"
    if not probe_path.is_file():
        check("probe_json_exists", False, str(probe_path))
        return {"platform": name, "passed": False, "checks": checks}
    probe = load_json(probe_path)
    check("platform_matches", probe.get("platform") == name, probe.get("platform"))
    check("probe_passed", probe.get("passed") is True, probe.get("failed_assertions"))
    check("verdict", probe.get("verdict") == "rejected_input_ir_size", probe.get("verdict"))
    check("budget_policy_recorded", probe.get("budget_policy") == "23c-128x-64MiB-300s-1GiB-v1", probe.get("budget_policy"))

    ir = probe.get("ir_size_analysis", {})
    plain_bytes = ir.get("plain_ir_text_bytes")
    input_bytes = ir.get("obf_input_bytes")
    check("plain_ir_over_64mib", isinstance(plain_bytes, int) and plain_bytes > IR_BYTES, plain_bytes)
    check("obf_input_over_64mib", isinstance(input_bytes, int) and input_bytes > IR_BYTES, input_bytes)
    check(
        "plain_ir_just_over_limit",
        isinstance(plain_bytes, int) and 0 < plain_bytes - IR_BYTES < 1024 * 1024,
        plain_bytes - IR_BYTES if isinstance(plain_bytes, int) else None,
    )
    check(
        "obf_input_just_over_limit",
        isinstance(input_bytes, int) and 0 < input_bytes - IR_BYTES < 1024 * 1024,
        input_bytes - IR_BYTES if isinstance(input_bytes, int) else None,
    )
    check("canonical_matches_plain", ir.get("canonical_ir_matches_plain_bytes") is True)
    check(
        "input_plus_startup_equals_plain",
        isinstance(input_bytes, int)
        and isinstance(ir.get("startup_main_bytes"), int)
        and input_bytes + ir["startup_main_bytes"] == plain_bytes,
    )
    check("final_ir_not_produced", ir.get("final_ir_bytes") is None, ir.get("final_ir_bytes"))
    check("growth_ratio_not_applicable", ir.get("growth_ratio") is None, ir.get("growth_ratio"))

    generator = probe.get("generator", {})
    expected_statements = PLATFORM_STATEMENTS.get(name)
    expected_source = (PREFIX + REPEATED_STATEMENT * (expected_statements or 0)).encode("utf-8")
    check("generator_statements", generator.get("statements") == expected_statements, generator.get("statements"))
    check(
        "generator_source_consistent",
        generator.get("source_bytes") == generator.get("source", {}).get("bytes")
        and generator.get("source_sha256") == generator.get("source", {}).get("sha256"),
    )
    check(
        "generator_reproduced_deterministically",
        generator.get("source_bytes") == len(expected_source)
        and generator.get("source_sha256") == hashlib.sha256(expected_source).hexdigest(),
        {
            "expected_bytes": len(expected_source),
            "actual_bytes": generator.get("source_bytes"),
            "expected_sha256": hashlib.sha256(expected_source).hexdigest(),
            "actual_sha256": generator.get("source_sha256"),
        },
    )

    obf = probe.get("obf_build", {})
    response = obf.get("response_summary", {})
    check("obf_exit_2", obf.get("exit") == 2, obf.get("exit"))
    check("obf_no_timeout", obf.get("timed_out") is False)
    check("obf_code_007", response.get("code") == "X11-CLI-OBF-007", response.get("code"))
    check("obf_not_003", response.get("code") != "X11-CLI-OBF-003", response.get("code"))
    check("obf_stage_input_ir_size", response.get("phase") == "input-ir-size", response.get("phase"))
    check("obf_not_growth_stage", response.get("phase") != "ir-growth-or-size", response.get("phase"))
    check("obf_not_budget_stage", response.get("phase") != "time-or-memory-budget", response.get("phase"))
    check("obf_response_exit_code", response.get("exit_code") == 2, response.get("exit_code"))

    assertions = obf.get("assertions", {})
    check("all_probe_assertions", all(assertions.values()) and len(assertions) > 0, assertions)
    check("no_new_entries", obf.get("new_entries") == [] and obf.get("removed_entries") == [])
    check("no_new_ir", obf.get("new_ir_files") == [])
    check("no_staging_residue", obf.get("staging_residue") == [])
    cache = obf.get("cache", {})
    check(
        "no_success_cache",
        cache.get("entries_before") == []
        and cache.get("entries_after") == []
        and cache.get("exists_after") is False,
        cache,
    )
    old_before = obf.get("old_exe_before", {})
    old_after = obf.get("old_exe_after", {})
    check(
        "old_exe_bytes_and_sha_preserved",
        old_before.get("bytes") == old_after.get("bytes")
        and old_before.get("sha256") == old_after.get("sha256")
        and isinstance(old_before.get("bytes"), int)
        and old_before.get("bytes") > 0,
        {"before": old_before, "after": old_after},
    )
    old_run_before = obf.get("old_run_before", {})
    old_run_after = obf.get("old_run_after", {})
    check(
        "old_exe_runs_after",
        old_run_before == old_run_after
        and old_run_after.get("returncode") == 0
        and old_run_after.get("stdout_text") == "7\n",
        old_run_after,
    )

    stdout_log = directory / obf.get("stdout", {}).get("saved_log", "")
    check("obf_stdout_log_present", stdout_log.is_file())
    if stdout_log.is_file():
        parsed = load_json(stdout_log)
        error = parsed.get("error", {})
        check(
            "obf_stdout_log_matches_summary",
            parsed.get("type") == "error"
            and error.get("code") == response.get("code")
            and error.get("phase") == response.get("phase"),
            {"code": error.get("code"), "phase": error.get("phase")},
        )
        check("obf_stdout_log_small", stdout_log.stat().st_size < MAX_EVIDENCE_FILE_BYTES)
    plain_stdout = probe.get("plain_build", {}).get("stdout", {})
    check(
        "plain_stdout_preview_only",
        plain_stdout.get("truncated") is True
        and plain_stdout.get("saved_bytes", 0) <= 2048,
        {"bytes": plain_stdout.get("bytes"), "saved_bytes": plain_stdout.get("saved_bytes")},
    )

    sentinel = probe.get("sentinel", {})
    check(
        "sentinel_runs",
        sentinel.get("run", {}).get("returncode") == 0
        and sentinel.get("run", {}).get("stdout_text") == "7\n",
    )
    check("plain_build_exit_0", probe.get("plain_build", {}).get("exit") == 0)

    if cleanup_path.is_file():
        cleanup = load_json(cleanup_path)
        removed_paths = [row["path"] for row in cleanup.get("records", [])]
        check(
            "cleanup_removed_large_artifacts",
            cleanup.get("bytes_removed", 0) >= (plain_bytes or 0)
            and any(path.endswith(".xiao") for path in removed_paths)
            and any(path.endswith("plain.ll") for path in removed_paths)
            and any(path.endswith("old.exe") or path.endswith("/old") for path in removed_paths),
            {"bytes_removed": cleanup.get("bytes_removed"), "removed_files": cleanup.get("removed_files")},
        )
    else:
        check("cleanup_json_exists", False, str(cleanup_path))

    return {
        "platform": name,
        "passed": all(item["passed"] for item in checks),
        "checks": checks,
        "probe": probe,
        "cleanup": load_json(cleanup_path) if cleanup_path.is_file() else None,
    }


def main():
    root = pathlib.Path(__file__).resolve().parent
    platforms = ["windows", "wsl"]
    results = {name: check_platform(root, name) for name in platforms}
    checks = []
    checks.append(
        {
            "check": "both_platforms_passed",
            "passed": all(results[name]["passed"] for name in platforms),
            "detail": {name: results[name]["passed"] for name in platforms},
        }
    )
    source_shas = [
        results[name].get("probe", {}).get("generator", {}).get("source_sha256")
        for name in platforms
    ]
    checks.append(
        {
            "check": "platform_parameters_and_sources_recorded",
            "passed": all(shas is not None for shas in source_shas)
            and all(
                results[name].get("probe", {}).get("generator", {}).get("statements")
                == PLATFORM_STATEMENTS[name]
                for name in platforms
            ),
            "detail": {name: results[name].get("probe", {}).get("generator", {}).get("statements") for name in platforms},
        }
    )

    # 证据目录只保留小文本；大源码/IR/EXE 不进仓库。
    walk = []
    large = []
    forbidden = []
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        rel = str(path.relative_to(root))
        size = path.stat().st_size
        walk.append({"path": rel, "bytes": size})
        if size >= MAX_EVIDENCE_FILE_BYTES:
            large.append({"path": rel, "bytes": size})
        if path.suffix.lower() in (".xiao", ".ll", ".bc", ".exe", ".lib", ".dll", ".so"):
            forbidden.append(rel)
        if "__pycache__" in path.parts:
            forbidden.append(rel)
    checks.append({"check": "evidence_files_under_1mib", "passed": not large, "detail": large})
    checks.append({"check": "no_large_artifacts_or_pycache_in_evidence", "passed": not forbidden, "detail": forbidden})

    repo = root.parents[5]
    try:
        diff = subprocess.run(
            ["git", "-C", str(repo), "diff", "--name-only", "HEAD", "--", "docs/DevDocs/assets/23c"],
            capture_output=True,
            text=True,
            timeout=60,
        )
        status = subprocess.run(
            ["git", "-C", str(repo), "status", "--porcelain", "--", "docs/DevDocs/assets/23c/entry-20261215"],
            capture_output=True,
            text=True,
            timeout=60,
        )
        allowed_prefix = "?? docs/DevDocs/assets/23c/entry-20261215/ir-64m/"
        unexpected_status = [
            line for line in status.stdout.splitlines() if line and not line.startswith(allowed_prefix)
        ]
        checks.append(
            {
                "check": "old_23c_evidence_unmodified",
                "passed": diff.returncode == 0 and diff.stdout.strip() == "" and not unexpected_status,
                "detail": {"diff": diff.stdout.strip(), "unexpected_status": unexpected_status},
            }
        )
    except Exception as exc:  # pragma: no cover
        checks.append({"check": "old_23c_evidence_unmodified", "passed": False, "detail": f"{type(exc).__name__}: {exc}"})

    passed = all(item["passed"] for item in checks) and all(r["passed"] for r in results.values())
    verify_doc = {
        "schema": "23c-ir-64m-verify-v1",
        "passed": passed,
        "checks": checks,
        "platform_checks": {name: results[name]["checks"] for name in platforms},
    }
    (root / "verify.json").write_text(json.dumps(verify_doc, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    summary_platforms = {}
    for name in platforms:
        probe = results[name]["probe"]
        obf = probe["obf_build"]
        ir = probe["ir_size_analysis"]
        cleanup = results[name]["cleanup"] or {}
        summary_platforms[name] = {
            "passed": results[name]["passed"],
            "source_bytes": probe["generator"]["source"]["bytes"],
            "source_sha256": probe["generator"]["source"]["sha256"],
            "statements": probe["generator"]["statements"],
            "plain_ir_bytes": ir["plain_ir_text_bytes"],
            "plain_ir_margin_bytes": ir["plain_margin_bytes"],
            "obf_input_bytes": ir["obf_input_bytes"],
            "obf_input_margin_bytes": ir["obf_input_margin_bytes"],
            "startup_main_bytes": ir["startup_main_bytes"],
            "plain_wall_seconds": probe["plain_build"]["wall_seconds"],
            "plain_peak_rss_bytes": probe["plain_build"]["rss"]["peak_rss_bytes"],
            "obf_wall_seconds": obf["wall_seconds"],
            "obf_peak_rss_bytes": obf["rss"]["peak_rss_bytes"],
            "obf_exit": obf["exit"],
            "obf_code": obf["response_summary"]["code"],
            "obf_stage": obf["response_summary"]["phase"],
            "final_ir_bytes": None,
            "growth_ratio": None,
            "old_exe_bytes": obf["old_exe_after"]["bytes"],
            "old_exe_sha256": obf["old_exe_after"]["sha256"],
            "old_exe_runs_after": obf["old_run_after"]["returncode"] == 0,
            "no_new_ir": obf["new_ir_files"] == [],
            "no_success_cache": obf["cache"]["entries_after"] == [],
            "no_staging_residue": obf["staging_residue"] == [],
            "cleanup_bytes_removed": cleanup.get("bytes_removed"),
            "cleanup_removed_files": cleanup.get("removed_files"),
        }
    summary = {
        "schema": "23c-ir-64m-summary-v1",
        "verdict": "rejected_input_ir_size_on_all_platforms" if passed else "verification_failed",
        "ir_limit_bytes": IR_BYTES,
        "budget_policy": "23c-128x-64MiB-300s-1GiB-v1",
        "generator": {
            "script": "gen-huge-xiao.py",
            "shape": "x = 0 followed by N lines of x = x + 1 (deterministic LF UTF-8)",
            "statements_by_platform": PLATFORM_STATEMENTS,
            "source": {
                name: {
                    "bytes": summary_platforms[name]["source_bytes"],
                    "sha256": summary_platforms[name]["source_sha256"],
                }
                for name in platforms
            },
            "wsl_calibration_note": "same 27000-statement source gave plain IR 61591826 bytes on WSL (below 64MiB); tuned WSL to 29400 so both platforms land just over 64MiB",
        },
        "platforms": summary_platforms,
        "verify": {"passed": passed, "details": "verify.json"},
        "notes": [
            "actual Bun CLI build; plain -O0 --emit-llvm measured; -fla --obf-seed 1 rejected at input-ir-size",
            "input size computed from actual plain CLI IR via product canonical_ir+isolate_startup semantics",
            "rejection occurs before default optimization/obf plugin/growth check/backend/link; final IR and growth ratio are null",
            "RSS is 50ms-polled process-tree sum lower bound, not an instantaneous hard-peak proof",
            "large source/IR/EXE cleaned from isolated temp work dirs; candidate core/runtime/SDK/manifest/plugin untouched",
        ],
    }
    (root / "summary.json").write_text(json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({"passed": passed, "platforms": {k: v["passed"] for k, v in results.items()}, "summary": summary_platforms}, indent=2, ensure_ascii=False))
    if not passed:
        sys.exit(1)


if __name__ == "__main__":
    main()
