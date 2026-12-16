#!/usr/bin/env python3
"""复核 23C-IR-GROWTH-64M 证据目录：真实 CLI 结果、独立诊断、校准摘要、清理与文件约束。"""

import hashlib
import importlib.util
import json
import pathlib
import subprocess
import sys

sys.dont_write_bytecode = True

ROOT = pathlib.Path(__file__).resolve().parent
IR_BYTES = 64 * 1024 * 1024
IR_GROWTH_MAX = 128
MIN_INPUT_BYTES = 512 * 1024
MAX_INPUT_BYTES = 4 * 1024 * 1024
MAX_EVIDENCE_FILE_BYTES = 1024 * 1024
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"


def load_json(path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def load_generator():
    path = ROOT / "gen-branchy-xiao.py"
    spec = importlib.util.spec_from_file_location("gen_branchy_xiao_verify", path)
    mod = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(mod)
    return path, mod


def check_platform(name):
    directory = ROOT / name
    checks = []

    def check(label, condition, detail=None):
        checks.append({"check": label, "passed": bool(condition), "detail": detail})

    probe_path = directory / "probe.json"
    cleanup_path = directory / "cleanup.json"
    if not probe_path.is_file():
        check("probe_json_exists", False, str(probe_path))
        return {"platform": name, "passed": False, "checks": checks}, None
    probe = load_json(probe_path)
    check("platform_matches", probe.get("platform") == name, probe.get("platform"))
    check("probe_passed", probe.get("passed") is True, probe.get("failed_assertions"))
    check("budget_policy_recorded", probe.get("budget_policy") == BUDGET_POLICY, probe.get("budget_policy"))
    check("ir_limit_recorded", probe.get("ir_limit_bytes") == IR_BYTES, probe.get("ir_limit_bytes"))
    check("growth_max_recorded", probe.get("growth_max") == IR_GROWTH_MAX, probe.get("growth_max"))

    gen = probe.get("generator", {})
    params = gen.get("parameters", {})
    check(
        "generator_defaults",
        params
        == {
            "blocks": 22,
            "pads": 1,
            "tweak_chars": 6944,
            "pad_shape": 5,
            "pad_name": "pad0",
        },
        params,
    )
    check(
        "generator_source_consistent",
        gen.get("bytes") == gen.get("source", {}).get("bytes")
        and gen.get("sha256") == gen.get("source", {}).get("sha256"),
    )
    check(
        "generator_script_digest_recorded",
        gen.get("generator_script", {}).get("sha256")
        == sha256_bytes((ROOT / "gen-branchy-xiao.py").read_bytes()),
    )

    ir = probe.get("ir_size_analysis", {})
    input_bytes = ir.get("obf_input_bytes")
    plain_bytes = ir.get("plain_ir_text_bytes")
    startup_bytes = ir.get("startup_main_bytes")
    check("plain_ir_under_64mib", isinstance(plain_bytes, int) and plain_bytes <= IR_BYTES, plain_bytes)
    check(
        "input_in_suggested_range",
        isinstance(input_bytes, int) and MIN_INPUT_BYTES <= input_bytes <= MAX_INPUT_BYTES,
        input_bytes,
    )
    check("input_under_64mib", isinstance(input_bytes, int) and input_bytes <= IR_BYTES, input_bytes)
    check("canonical_matches_plain", ir.get("canonical_ir_matches_plain_bytes") is True)
    check(
        "input_plus_startup_equals_plain",
        isinstance(input_bytes, int)
        and isinstance(startup_bytes, int)
        and input_bytes + startup_bytes == plain_bytes,
    )

    diag = probe.get("independent_diag", {})
    final_ir = diag.get("final_ir", {})
    report = diag.get("report") or {}
    raw = diag.get("raw_obfuscated", {})
    lineending = diag.get("lineending_and_guard_analysis", {})
    final_bytes = final_ir.get("bytes")
    growth_ratio = final_ir.get("growth_ratio")
    check("diag_passed", diag.get("passed") is True, diag.get("failed_assertions"))
    check(
        "diag_input_matches_plain_analysis",
        diag.get("input", {}).get("bytes") == input_bytes,
        {"diag": diag.get("input", {}).get("bytes"), "plain_analysis": input_bytes},
    )
    check(
        "diag_startup_matches_plain_analysis",
        diag.get("startup", {}).get("bytes") == startup_bytes,
        {"diag": diag.get("startup", {}).get("bytes"), "plain_analysis": startup_bytes},
    )
    check(
        "diag_final_over_64mib",
        isinstance(final_bytes, int) and final_bytes > IR_BYTES,
        final_bytes,
    )
    check(
        "diag_ratio_le_128",
        isinstance(growth_ratio, (int, float))
        and growth_ratio > 1
        and growth_ratio <= IR_GROWTH_MAX,
        growth_ratio,
    )
    check(
        "diag_not_128x_branch",
        final_ir.get("over_128x") is False
        and isinstance(input_bytes, int)
        and final_bytes <= input_bytes * IR_GROWTH_MAX,
        {"final": final_bytes, "input_times_128": final_ir.get("input_times_128")},
    )
    check(
        "diag_report_clean",
        report.get("clean_for_product") is True
        and report.get("functions_total") == 46
        and report.get("required_functions_total") == 46
        and report.get("budget_limited_count") == 0
        and report.get("skipped_count") == 0
        and report.get("function_skip_count") == 0,
        {k: report.get(k) for k in ["functions_total", "required_functions_total", "budget_limited_count", "skipped_count", "clean_for_product"]},
    )
    passes = report.get("passes", {})
    check(
        "diag_all_passes_changed",
        all(
            passes.get(pid, {}).get("transformed_count", 0) > 0
            and passes.get(pid, {}).get("records") == 46
            for pid in ["substitution", "bcf", "flattening"]
        ),
        {pid: (passes.get(pid, {}).get("transformed_count"), passes.get(pid, {}).get("transformations_total")) for pid in ["substitution", "bcf", "flattening"]},
    )

    cal = probe.get("calibration", {})
    actual_identity = cal.get("actual_identity") or {}
    cal_diag = cal.get("diag") or {}
    check("calibration_passed", cal.get("passed") is True, cal.get("failed_assertions"))
    check(
        "calibration_hashes_match_product_identity",
        cal.get("hashes_match") is True
        and actual_identity.get("source_ir_sha256") == cal_diag.get("input", {}).get("sha256")
        and actual_identity.get("startup_sha256") == cal_diag.get("startup", {}).get("sha256")
        and actual_identity.get("final_ir_sha256") == cal_diag.get("final_ir", {}).get("sha256"),
        actual_identity,
    )

    obf = probe.get("obf_build", {})
    response = obf.get("response_summary", {})
    check("obf_exit_2", obf.get("exit") == 2, obf.get("exit"))
    check("obf_no_timeout", obf.get("timed_out") is False)
    check("obf_code_007", response.get("code") == "X11-CLI-OBF-007", response.get("code"))
    check("obf_not_003", response.get("code") != "X11-CLI-OBF-003", response.get("code"))
    check("obf_response_exit_code", response.get("exit_code") == 2, response.get("exit_code"))
    check("obf_not_input_ir_size", response.get("phase") != "input-ir-size", response.get("phase"))
    check("obf_not_pass_budget", response.get("phase") != "pass-budget-throttled", response.get("phase"))
    check(
        "all_probe_assertions",
        all(obf.get("assertions", {}).values()) and bool(obf.get("assertions")),
        obf.get("assertions"),
    )
    check("no_new_entries", obf.get("new_entries") == [] and obf.get("removed_entries") == [])
    check("no_new_ir", obf.get("new_ir_files") == [])
    check("no_staging_residue", obf.get("staging_residue") == [])
    cache = obf.get("cache", {})
    check(
        "no_success_cache",
        cache.get("entries_before") == []
        and cache.get("entries_after") == []
        and cache.get("exists_after") is False
        and cache.get("exists_before") is False,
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
    check(
        "old_exe_runs_after",
        obf.get("old_run_before") == obf.get("old_run_after")
        and obf.get("old_run_after", {}).get("returncode") == 0
        and obf.get("old_run_after", {}).get("stdout_text") == "7\n",
        obf.get("old_run_after"),
    )
    check(
        "obf_final_and_ratio_match_diag",
        obf.get("final_ir_bytes") == final_bytes
        and obf.get("growth_ratio") == growth_ratio,
        {"final": obf.get("final_ir_bytes"), "ratio": obf.get("growth_ratio")},
    )
    rss_peak = obf.get("rss", {}).get("peak_rss_bytes", 0)
    check("product_peak_rss_below_1gib", 0 < rss_peak < 1024 * 1024 * 1024, rss_peak)
    check("product_wall_below_300s", 0 < obf.get("wall_seconds", 0) < 300, obf.get("wall_seconds"))

    if name == "wsl":
        check("verdict_wsl", probe.get("verdict") == "rejected_ir_growth_or_size_final_over_64mib_ratio_le_128", probe.get("verdict"))
        check("stage_ir_growth_or_size", response.get("phase") == "ir-growth-or-size", response.get("phase"))
        check("raw_obf_at_or_below_limit", raw.get("bytes", IR_BYTES + 1) <= IR_BYTES, raw.get("bytes"))
        check("lone_lf_only", raw.get("crlf_count") == 0, raw.get("crlf_count"))
        check(
            "canonical_window_feasible",
            lineending.get("raw_le_64mib_and_final_over_64mib_feasible") is True
            and lineending.get("raw_le_64mib_and_final_over_64mib_window_bytes") == 123,
            lineending,
        )
        check(
            "final_window_consistent",
            raw.get("bytes", 0) - lineending.get("raw_minus_canonical_bytes", 0) + startup_bytes
            == final_bytes,
            {"raw": raw.get("bytes"), "delta": lineending.get("raw_minus_canonical_bytes"), "startup": startup_bytes, "final": final_bytes},
        )
    else:
        check("verdict_windows", probe.get("verdict") == "rejected_time_or_memory_budget_preempted_by_ll_size_guard", probe.get("verdict"))
        check("stage_time_or_memory_budget", response.get("phase") in ("time-or-memory-budget", "memory-budget"), response.get("phase"))
        check("raw_obf_over_64mib", raw.get("bytes", 0) > IR_BYTES, raw.get("bytes"))
        check("crlf_renderer", raw.get("crlf_count") == raw.get("line_count") and raw.get("crlf_count", 0) > 0, raw.get("crlf_count"))
        check(
            "canonical_window_infeasible",
            lineending.get("raw_le_64mib_and_final_over_64mib_feasible") is False
            and lineending.get("raw_le_64mib_and_final_over_64mib_window_bytes", 0) < 0,
            lineending,
        )
        check(
            "final_window_consistent",
            raw.get("bytes", 0) - lineending.get("raw_minus_canonical_bytes", 0) + startup_bytes
            == final_bytes,
            {"raw": raw.get("bytes"), "delta": lineending.get("raw_minus_canonical_bytes"), "startup": startup_bytes, "final": final_bytes},
        )
    check("obf_stdout_log_present", (directory / obf.get("stdout", {}).get("saved_log", "")).is_file())
    check("diag_json_present", (directory / "diag.json").is_file())
    check("calibration_diag_json_present", (directory / "calibration-diag.json").is_file())

    if not cleanup_path.is_file():
        check("cleanup_json_exists", False, str(cleanup_path))
    else:
        cleanup = load_json(cleanup_path)
        check(
            "cleanup_recorded",
            cleanup.get("removed_files", 0) > 0
            and cleanup.get("bytes_removed", 0) > 0
            and cleanup.get("records")
            and "repository path" not in cleanup.get("scope", ""),
            {"removed_files": cleanup.get("removed_files"), "bytes_removed": cleanup.get("bytes_removed")},
        )
        check(
            "cleanup_work_absent_windows",
            not pathlib.Path(cleanup.get("work", "")).exists() if name == "windows" else True,
            cleanup.get("work"),
        )

    platform_result = {
        "platform": name,
        "verdict": probe.get("verdict"),
        "passed": all(c["passed"] for c in checks),
        "checks": checks,
    }
    return platform_result, probe


def main():
    generator_path, generator = load_generator()
    expected_source = generator.build_source(22, 1, 6944, 5, "pad0")
    expected_sha = sha256_bytes(expected_source)

    checks = []

    def check(label, condition, detail=None):
        checks.append({"check": label, "passed": bool(condition), "detail": detail})

    platforms = {}
    probes = {}
    for name in ["windows", "wsl"]:
        result, probe = check_platform(name)
        platforms[name] = result
        probes[name] = probe
        check(f"{name}_platform_passed", result["passed"], [c for c in result["checks"] if not c["passed"]])

    check(
        "generator_reproduces_tuned_source",
        len(expected_source) == 13081 and expected_sha == "cbf5f522bd6a1b4ef263dfb159b9a417cf2773594fa9c58d525eceab8e3d7583",
        {"bytes": len(expected_source), "sha256": expected_sha},
    )
    for name, probe in probes.items():
        if probe:
            gen = probe.get("generator", {})
            check(
                f"{name}_generator_matches_reproduction",
                gen.get("bytes") == len(expected_source) and gen.get("sha256") == expected_sha,
                {"probe": gen.get("sha256"), "reproduced": expected_sha},
            )

    # 旧证据与产品树未改：仅新目录为 untracked；git diff 对跟踪文件为空
    git_diff = subprocess.run(
        ["git", "diff", "--name-only", "--", "docs/DevDocs/assets/23c"],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    check("no_tracked_evidence_diff", git_diff.returncode == 0 and git_diff.stdout.strip() == "", git_diff.stdout)
    old_status = subprocess.run(
        [
            "git",
            "status",
            "--porcelain",
            "--",
            "docs/DevDocs/assets/23c/entry-20261215/ir-64m",
            "docs/DevDocs/assets/23c/entry-20261215/threshold-128",
        ],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    check("old_23c_evidence_unchanged", old_status.returncode == 0 and old_status.stdout.strip() == "", old_status.stdout)

    # 证据目录文件约束
    files = [p for p in ROOT.rglob("*") if p.is_file()]
    rel_files = sorted(str(p.relative_to(ROOT)) for p in files)
    oversized = [
        {"path": str(p.relative_to(ROOT)), "bytes": p.stat().st_size}
        for p in files
        if p.stat().st_size >= MAX_EVIDENCE_FILE_BYTES
    ]
    check("all_files_under_1mib", oversized == [], oversized)
    check("no_pycache_or_pyc", not any("__pycache__" in rel or rel.endswith(".pyc") for rel in rel_files), rel_files)
    check("no_cmd_files", not any(rel.lower().endswith(".cmd") for rel in rel_files), rel_files)
    forbidden_large_ext = {
        ".xiao", ".ll", ".bc", ".o", ".obj", ".exe", ".lib", ".a", ".so", ".dll", ".gz"
    }
    large_ext = [
        rel for rel in rel_files if pathlib.Path(rel).suffix.lower() in forbidden_large_ext
    ]
    check("no_large_artifact_extensions_committed", large_ext == [], large_ext)
    docs_log = ROOT / "docs-check.log"
    check("docs_check_log_present", docs_log.is_file() and docs_log.stat().st_size > 0)

    verify = {
        "schema": "23c-ir-growth-64m-verify-v1",
        "target": "input IR<=64MiB obfuscated to final IR>64MiB with ratio<=128x triggering X11-CLI-OBF-007/ir-growth-or-size",
        "ir_limit_bytes": IR_BYTES,
        "growth_max": IR_GROWTH_MAX,
        "checks": checks,
        "platforms": platforms,
        "passed": all(c["passed"] for c in checks),
    }
    (ROOT / "verify.json").write_text(
        json.dumps(verify, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )

    # 聚合 summary.json
    platform_summary = {}
    for name in ["windows", "wsl"]:
        probe = probes.get(name)
        if not probe:
            continue
        di = probe["independent_diag"]
        obf = probe["obf_build"]
        cl = load_json(ROOT / name / "cleanup.json") if (ROOT / name / "cleanup.json").is_file() else {}
        platform_summary[name] = {
            "probe_passed": probe.get("passed"),
            "verdict": probe.get("verdict"),
            "target_triggered": obf.get("target_triggered"),
            "source_bytes": probe["generator"]["bytes"],
            "source_sha256": probe["generator"]["sha256"],
            "plain_ir_bytes": probe["ir_size_analysis"]["plain_ir_text_bytes"],
            "obf_input_bytes": probe["ir_size_analysis"]["obf_input_bytes"],
            "startup_main_bytes": probe["ir_size_analysis"]["startup_main_bytes"],
            "diag_raw_obfuscated_bytes": di["raw_obfuscated"]["bytes"],
            "diag_raw_lines": di["raw_obfuscated"]["line_count"],
            "diag_raw_crlf": di["raw_obfuscated"]["crlf_count"],
            "diag_canonical_obfuscated_bytes": di["canonical_obfuscated"]["bytes"],
            "diag_final_ir_bytes": di["final_ir"]["bytes"],
            "diag_final_ir_over_limit_bytes": di["final_ir"]["over_limit_bytes"],
            "diag_growth_ratio": di["final_ir"]["growth_ratio"],
            "diag_input_times_128": di["final_ir"]["input_times_128"],
            "diag_over_128x": di["final_ir"]["over_128x"],
            "diag_report_clean": di["report"]["clean_for_product"],
            "diag_pass_transformations": {
                k: v["transformations_total"] for k, v in di["report"]["passes"].items()
            },
            "diag_pass_transformed_functions": {
                k: v["transformed_count"] for k, v in di["report"]["passes"].items()
            },
            "diag_plugin_wall_seconds": di["plugin_opt"]["wall_seconds"],
            "diag_plugin_peak_rss_bytes": di["plugin_opt"]["rss"]["peak_rss_bytes"],
            "lineending_window_bytes": di["lineending_and_guard_analysis"]["raw_le_64mib_and_final_over_64mib_window_bytes"],
            "lineending_window_feasible": di["lineending_and_guard_analysis"]["raw_le_64mib_and_final_over_64mib_feasible"],
            "actual_obf_exit": obf["exit"],
            "actual_obf_code": obf["response_summary"]["code"],
            "actual_obf_stage": obf["response_summary"]["phase"],
            "actual_obf_wall_seconds": obf["wall_seconds"],
            "actual_obf_peak_rss_bytes": obf["rss"]["peak_rss_bytes"],
            "actual_old_exe_bytes": obf["old_exe_before"]["bytes"],
            "actual_old_exe_sha256": obf["old_exe_before"]["sha256"],
            "actual_old_exe_runs_after": obf["old_run_after"]["returncode"] == 0
            and obf["old_run_after"]["stdout_text"] == "7\n",
            "actual_no_new_entries": obf["new_entries"] == [] and obf["removed_entries"] == [],
            "actual_no_new_ir": obf["new_ir_files"] == [],
            "actual_no_staging_residue": obf["staging_residue"] == [],
            "actual_no_success_cache": obf["cache"]["entries_before"] == []
            and obf["cache"]["entries_after"] == [],
            "calibration_hashes_match": probe["calibration"]["hashes_match"],
            "cleanup_files": cl.get("removed_files"),
            "cleanup_bytes": cl.get("bytes_removed"),
        }
    summary = {
        "schema": "23c-ir-growth-64m-summary-v1",
        "verdict": (
            "wsl_rejected_ir_growth_or_size_final_over_64mib_ratio_le_128; "
            "windows_rejected_time_or_memory_budget_preempted_by_ll_size_guard"
        ),
        "target_statement": (
            "input IR<=64MiB, obfuscated final IR>64MiB, ratio<=128x (excludes only-128x branch); "
            "wsl reached product check_ir_size ir-growth-or-size (final>64MiB size branch); "
            "windows product .ll>64MiB guard returned time-or-memory-budget before check_ir_size, "
            "so windows did not trigger ir-growth-or-size; independent opt diagnostic still measured final>64MiB ratio<=128x"
        ),
        "ir_limit_bytes": IR_BYTES,
        "growth_max": IR_GROWTH_MAX,
        "budget_policy": BUDGET_POLICY,
        "generator": {
            "script": "gen-branchy-xiao.py",
            "script_sha256": sha256_bytes(generator_path.read_bytes()),
            "parameters": probe_defaults(probes),
            "source_bytes": len(expected_source),
            "source_sha256": expected_sha,
            "shape": (
                "22 pairs of branch-rich mix{i}/step{i} functions + pad0 + small xiao_entry for-loop calling mix0 + "
                "print(total) + print(<tweak>) 1-byte-granularity literal; unused functions are still compiled and obfuscated"
            ),
        },
        "platforms": platform_summary,
        "windows_wsl_differences": {
            "input_ir_bytes": {"windows": platform_summary.get("windows", {}).get("obf_input_bytes"), "wsl": platform_summary.get("wsl", {}).get("obf_input_bytes")},
            "diag_final_ir_bytes": {"windows": platform_summary.get("windows", {}).get("diag_final_ir_bytes"), "wsl": platform_summary.get("wsl", {}).get("diag_final_ir_bytes")},
            "diag_growth_ratio": {"windows": platform_summary.get("windows", {}).get("diag_growth_ratio"), "wsl": platform_summary.get("wsl", {}).get("diag_growth_ratio")},
            "lineendings": "Windows fixed opt writes CRLF on every line; canonical_ir strips CR, so raw-canonical=755486 > startup 143, making raw<=64MiB && final>64MiB impossible and raw>64MiB trips process.rs .ll-size guard; Linux/WSL writes LF, raw-canonical=20 < startup 143 gives a 123-byte feasible window",
        },
        "uncovered": [
            "macOS not run (no local macOS toolchain/host)",
            "Windows actual CLI did not reach check_ir_size/ir-growth-or-size (time-or-memory-budget guard preempted); only independent replay measured final>64MiB and ratio<=128x",
            "the sample uses one 6944-byte trailing string literal as a transparent 1-byte size-tuning knob (input+finals both contain it; measured code-only WSL shape5 growth is already ~102x)",
            "single real CLI run per platform; RSS is 50ms polling lower bound, not instantaneous hard-peak proof",
            "no independent review, release signoff, or product limit/plugin/manifest/SDK/runtime change",
        ],
    }
    (ROOT / "summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(json.dumps({"passed": verify["passed"], "failed_checks": [c for c in checks if not c["passed"]], "files": len(rel_files)}, ensure_ascii=False, indent=2))
    if not verify["passed"]:
        sys.exit(1)


def probe_defaults(probes):
    for probe in probes.values():
        if probe:
            return probe.get("generator", {}).get("parameters")
    return None


if __name__ == "__main__":
    main()
