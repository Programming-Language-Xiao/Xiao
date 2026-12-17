#!/usr/bin/env python3
"""复核 23C-WIN-IR-GROWTH 证据目录：真实 CLI 128× 命中、独立诊断、调参、清理与文件约束。"""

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
MAX_INPUT_BYTES = IR_BYTES // IR_GROWTH_MAX - 1
MIN_INPUT_BYTES = 64 * 1024
MAX_EVIDENCE_FILE_BYTES = 1024 * 1024
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
TUNED_FUNCTIONS = 26
EXPECTED_SOURCE_BYTES = 1927
EXPECTED_SOURCE_SHA256 = "5e4df2cc851fbf494de33af9be7bb6fcd7ae9d3f5d832d1aa7711e1c1fd4a594"


def load_json(path):
    return json.loads(pathlib.Path(path).read_text(encoding="utf-8"))


def sha256_bytes(data):
    return hashlib.sha256(data).hexdigest()


def main():
    checks = []

    def check(label, condition, detail=None):
        checks.append({"check": label, "passed": bool(condition), "detail": detail})

    # ---- 生成器复现 ----
    gen_path = ROOT / "gen-expand-xiao.py"
    spec = importlib.util.spec_from_file_location("gen_expand_xiao_verify", gen_path)
    generator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(generator)
    reproduced = generator.build_source(TUNED_FUNCTIONS)
    reproduced_sha = sha256_bytes(reproduced)
    check(
        "generator_reproduces_tuned_source",
        len(reproduced) == EXPECTED_SOURCE_BYTES and reproduced_sha == EXPECTED_SOURCE_SHA256,
        {"bytes": len(reproduced), "sha256": reproduced_sha},
    )

    # ---- probe.json ----
    probe_path = ROOT / "windows" / "probe.json"
    check("probe_json_exists", probe_path.is_file(), str(probe_path))
    probe = load_json(probe_path) if probe_path.is_file() else {}
    check("platform_windows", probe.get("platform") == "windows", probe.get("platform"))
    check("probe_schema", probe.get("schema") == "23c-ir-growth-win-probe-v1", probe.get("schema"))
    check("probe_passed", probe.get("passed") is True, probe.get("failed_assertions"))
    check("probe_failed_assertions_empty", probe.get("failed_assertions") == [], probe.get("failed_assertions"))
    check("budget_policy_recorded", probe.get("budget_policy") == BUDGET_POLICY, probe.get("budget_policy"))
    check("ir_limit_recorded", probe.get("ir_limit_bytes") == IR_BYTES, probe.get("ir_limit_bytes"))
    check("growth_max_recorded", probe.get("growth_max") == IR_GROWTH_MAX, probe.get("growth_max"))
    check(
        "verdict_target_hit",
        probe.get("verdict") == "rejected_ir_growth_or_size_growth_over_128x_below_64mib",
        probe.get("verdict"),
    )
    check(
        "windows_crlf_conclusion_recorded",
        "time-or-memory-budget" in (probe.get("windows_crlf_conclusion") or "")
        and "128" in (probe.get("windows_crlf_conclusion") or ""),
    )

    gen = probe.get("generator", {})
    check("generator_params", gen.get("parameters") == {"functions": TUNED_FUNCTIONS}, gen.get("parameters"))
    check(
        "generator_source_consistent",
        gen.get("bytes") == len(reproduced)
        and gen.get("sha256") == reproduced_sha
        and gen.get("source", {}).get("bytes") == len(reproduced)
        and gen.get("source", {}).get("sha256") == reproduced_sha,
        {"bytes": gen.get("bytes"), "sha256": gen.get("sha256")},
    )
    check(
        "generator_script_digest_recorded",
        gen.get("generator_script", {}).get("sha256") == sha256_bytes(gen_path.read_bytes()),
    )

    # ---- plain IR / input ----
    ir = probe.get("ir_size_analysis", {})
    input_bytes = ir.get("obf_input_bytes")
    plain_bytes = ir.get("plain_ir_text_bytes")
    startup_bytes = ir.get("startup_main_bytes")
    check("plain_ir_under_64mib", isinstance(plain_bytes, int) and plain_bytes <= IR_BYTES, plain_bytes)
    check(
        "input_in_small_range",
        isinstance(input_bytes, int) and MIN_INPUT_BYTES <= input_bytes <= MAX_INPUT_BYTES,
        {"input_bytes": input_bytes, "min": MIN_INPUT_BYTES, "max": MAX_INPUT_BYTES},
    )
    check("input_under_64mib", isinstance(input_bytes, int) and input_bytes <= IR_BYTES, input_bytes)
    check("canonical_matches_plain", ir.get("canonical_ir_matches_plain_bytes") is True)
    check(
        "input_plus_startup_equals_plain",
        isinstance(input_bytes, int)
        and isinstance(startup_bytes, int)
        and input_bytes + startup_bytes == plain_bytes,
    )

    # ---- 独立 opt 诊断 ----
    diag = probe.get("independent_diag", {})
    final_ir = diag.get("final_ir", {})
    raw = diag.get("raw_obfuscated", {})
    canonical = diag.get("canonical_obfuscated", {})
    report = diag.get("report") or {}
    passes = report.get("passes", {})
    analysis = diag.get("size_and_lineending_analysis", {})
    final_bytes = final_ir.get("bytes")
    input_times_128 = final_ir.get("input_times_128")
    growth_ratio = final_ir.get("growth_ratio")
    raw_bytes = raw.get("bytes")
    canonical_bytes = canonical.get("bytes")
    check("diag_schema_scope", "exact product opt/plugin flags" in (diag.get("scope") or ""))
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
        "diag_final_over_128x",
        isinstance(final_bytes, int)
        and isinstance(input_bytes, int)
        and final_bytes > input_bytes * IR_GROWTH_MAX
        and final_ir.get("over_128x") is True,
        {"final": final_bytes, "input_times_128": input_times_128, "ratio": growth_ratio},
    )
    check(
        "diag_growth_ratio_gt_128",
        isinstance(growth_ratio, (int, float)) and growth_ratio > IR_GROWTH_MAX,
        growth_ratio,
    )
    check(
        "diag_final_le_64mib",
        isinstance(final_bytes, int) and final_bytes <= IR_BYTES and final_ir.get("over_64mib") is False,
        {"final": final_bytes, "limit": IR_BYTES},
    )
    check(
        "diag_raw_le_64mib",
        isinstance(raw_bytes, int) and raw_bytes <= IR_BYTES,
        raw_bytes,
    )
    check(
        "diag_canonical_le_64mib",
        isinstance(canonical_bytes, int) and canonical_bytes <= IR_BYTES,
        canonical_bytes,
    )
    check(
        "diag_only_128x_branch",
        isinstance(final_bytes, int)
        and isinstance(input_times_128, int)
        and isinstance(raw_bytes, int)
        and final_bytes > input_times_128
        and final_bytes <= IR_BYTES
        and raw_bytes <= IR_BYTES,
        {"final": final_bytes, "input_times_128": input_times_128, "raw": raw_bytes},
    )
    check(
        "diag_raw_crlf_renderer",
        raw.get("crlf_count") == raw.get("line_count")
        and raw.get("crlf_count", 0) > 0
        and raw.get("lone_lf_count") == 0,
        {"crlf": raw.get("crlf_count"), "lines": raw.get("line_count")},
    )
    check(
        "diag_crlf_delta_consistent",
        isinstance(raw_bytes, int)
        and isinstance(canonical_bytes, int)
        and isinstance(startup_bytes, int)
        and raw_bytes - canonical_bytes == analysis.get("raw_minus_canonical_bytes")
        and canonical_bytes + startup_bytes == final_bytes
        and analysis.get("raw_minus_canonical_bytes", 0) > 0,
        {
            "raw_minus_canonical": analysis.get("raw_minus_canonical_bytes"),
            "canonical_plus_startup": canonical_bytes + startup_bytes if isinstance(canonical_bytes, int) and isinstance(startup_bytes, int) else None,
            "final": final_bytes,
        },
    )
    check(
        "diag_all_under_64mib_flags",
        analysis.get("raw_le_64mib") is True
        and analysis.get("canonical_le_64mib") is True
        and analysis.get("final_le_64mib") is True,
        {
            "raw_le_64mib": analysis.get("raw_le_64mib"),
            "canonical_le_64mib": analysis.get("canonical_le_64mib"),
            "final_le_64mib": analysis.get("final_le_64mib"),
        },
    )
    check(
        "diag_report_clean",
        report.get("clean_for_product") is True
        and report.get("functions_total") == TUNED_FUNCTIONS + 1
        and report.get("required_functions_total") == TUNED_FUNCTIONS + 1
        and report.get("budget_limited_count") == 0
        and report.get("skipped_count") == 0
        and report.get("function_skip_count") == 0,
        {
            k: report.get(k)
            for k in [
                "functions_total",
                "required_functions_total",
                "budget_limited_count",
                "skipped_count",
                "function_skip_count",
                "clean_for_product",
            ]
        },
    )
    check(
        "diag_all_passes_changed",
        all(
            passes.get(pid, {}).get("transformed_count", 0) > 0
            and passes.get(pid, {}).get("records") == TUNED_FUNCTIONS + 1
            for pid in ["substitution", "bcf", "flattening"]
        ),
        {
            pid: (passes.get(pid, {}).get("transformed_count"), passes.get(pid, {}).get("transformations_total"))
            for pid in ["substitution", "bcf", "flattening"]
        },
    )

    # ---- 校准 identity ----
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

    # ---- 实际 CLI 目标命中与保护 ----
    obf = probe.get("obf_build", {})
    response = obf.get("response_summary", {})
    check("obf_exit_2", obf.get("exit") == 2, obf.get("exit"))
    check("obf_no_timeout", obf.get("timed_out") is False)
    check("obf_code_007", response.get("code") == "X11-CLI-OBF-007", response.get("code"))
    check("obf_not_003", response.get("code") != "X11-CLI-OBF-003", response.get("code"))
    check("obf_response_exit_code_2", response.get("exit_code") == 2, response.get("exit_code"))
    check("obf_stage_ir_growth_or_size", response.get("phase") == "ir-growth-or-size", response.get("phase"))
    check("obf_not_input_ir_size", response.get("phase") != "input-ir-size", response.get("phase"))
    check(
        "obf_not_time_or_memory_budget",
        response.get("phase") not in ("time-or-memory-budget", "memory-budget"),
        response.get("phase"),
    )
    check("obf_not_pass_budget", response.get("phase") != "pass-budget-throttled", response.get("phase"))
    check("obf_not_upstream_budget_skip", response.get("phase") != "upstream-budget-skip", response.get("phase"))
    check(
        "obf_not_obf_008_zero_changed",
        response.get("code") != "X11-CLI-OBF-008"
        and response.get("phase") not in ("zero-changed", "unsupported-skip"),
        response,
    )
    check(
        "all_probe_assertions",
        all(obf.get("assertions", {}).values()) and bool(obf.get("assertions")),
        obf.get("assertions"),
    )
    check("target_triggered", obf.get("target_triggered") is True)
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
        obf.get("final_ir_bytes") == final_bytes and obf.get("growth_ratio") == growth_ratio,
        {"final": obf.get("final_ir_bytes"), "ratio": obf.get("growth_ratio")},
    )
    rss_peak = obf.get("rss", {}).get("peak_rss_bytes", 0)
    check("product_peak_rss_below_1gib", 0 < rss_peak < 1024 * 1024 * 1024, rss_peak)
    check("product_wall_below_300s", 0 < obf.get("wall_seconds", 0) < 300, obf.get("wall_seconds"))

    # ---- 产物日志与清理 ----
    check("obf_stdout_log_present", (ROOT / "windows" / obf.get("stdout", {}).get("saved_log", "")).is_file())
    check("diag_json_present", (ROOT / "windows" / "diag.json").is_file())
    check("calibration_diag_json_present", (ROOT / "windows" / "calibration-diag.json").is_file())
    cleanup_path = ROOT / "windows" / "cleanup.json"
    if cleanup_path.is_file():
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
            "cleanup_work_absent",
            not pathlib.Path(cleanup.get("work", "")).exists(),
            cleanup.get("work"),
        )
    else:
        cleanup = {}
        check("cleanup_json_exists", False, str(cleanup_path))

    # ---- 调参记录 ----
    tuning_path = ROOT / "tuning.json"
    check("tuning_json_exists", tuning_path.is_file(), str(tuning_path))
    tuning = load_json(tuning_path) if tuning_path.is_file() else {}
    selected = tuning.get("selected_case") or {}
    check(
        "tuning_selected_matches_probe",
        tuning.get("selected_functions") == TUNED_FUNCTIONS
        and selected.get("functions") == TUNED_FUNCTIONS
        and selected.get("input_bytes") == input_bytes
        and selected.get("final_bytes") == final_bytes
        and selected.get("ratio") == growth_ratio
        and selected.get("source_bytes") == len(reproduced)
        and selected.get("source_sha256") == reproduced_sha,
        {
            "functions": selected.get("functions"),
            "input": selected.get("input_bytes"),
            "final": selected.get("final_bytes"),
            "ratio": selected.get("ratio"),
        },
    )
    cases = tuning.get("cases") or []
    check(
        "tuning_cases_clean_and_sized",
        len(cases) >= 3
        and [c.get("functions") for c in cases] == [4, 8, 12, 20, 24, 26]
        and all(
            c.get("report_clean") is True
            and c.get("raw_le_64mib") is True
            and c.get("canonical_le_64mib") is True
            and c.get("final_le_64mib") is True
            and c.get("diag_passed") is True
            for c in cases
        ),
        [c.get("functions") for c in cases],
    )
    check(
        "tuning_ratio_grows_with_functions",
        all(
            cases[i]["ratio"] < cases[i + 1]["ratio"]
            for i in range(len(cases) - 1)
        ),
        [c.get("ratio") for c in cases],
    )
    check(
        "tuning_temp_work_removed",
        tuning.get("temp_work", {}).get("removed") is True
        and not pathlib.Path(tuning.get("temp_work", {}).get("path", "")).exists(),
        tuning.get("temp_work"),
    )

    # ---- git 状态：旧证据与产品树未改 ----
    git_diff = subprocess.run(
        ["git", "diff", "--name-only"], cwd=str(ROOT), capture_output=True, text=True
    )
    git_cached = subprocess.run(
        ["git", "diff", "--cached", "--name-only"], cwd=str(ROOT), capture_output=True, text=True
    )
    check(
        "no_tracked_repo_diff",
        git_diff.returncode == 0
        and git_diff.stdout.strip() == ""
        and git_cached.returncode == 0
        and git_cached.stdout.strip() == "",
        {"unstaged": git_diff.stdout, "staged": git_cached.stdout},
    )
    old_status = subprocess.run(
        [
            "git",
            "status",
            "--porcelain",
            "--",
            "docs/DevDocs/assets/23c/entry-20261215/ir-growth-64m",
            "docs/DevDocs/assets/23c/entry-20261215/ir-64m",
            "docs/DevDocs/assets/23c/entry-20261215/threshold-128",
        ],
        cwd=str(ROOT),
        capture_output=True,
        text=True,
    )
    check(
        "old_23c_evidence_unchanged",
        old_status.returncode == 0 and old_status.stdout.strip() == "",
        old_status.stdout,
    )

    # ---- 证据目录文件约束 ----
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
    forbidden_large_ext = {".xiao", ".ll", ".bc", ".o", ".obj", ".exe", ".lib", ".a", ".so", ".dll", ".gz"}
    large_ext = [rel for rel in rel_files if pathlib.Path(rel).suffix.lower() in forbidden_large_ext]
    check("no_large_artifact_extensions_committed", large_ext == [], large_ext)
    check("readme_present", (ROOT / "README.md").is_file())
    docs_log = ROOT / "docs-check.log"
    check("docs_check_log_present", docs_log.is_file() and docs_log.stat().st_size > 0)
    if docs_log.is_file():
        docs_text = docs_log.read_text(encoding="utf-8", errors="replace")
        check(
            "docs_gates_all_exit_0",
            all(section in docs_text for section in ["===== docs =====", "===== usedocs =====", "===== layout ====="])
            and docs_text.count("exit=0") >= 3,
            docs_text,
        )

    verify = {
        "schema": "23c-ir-growth-win-verify-v1",
        "target": (
            "Windows actual Bun CLI -O0 -fla -bcf -sub --obf-seed 1 hits exit2 X11-CLI-OBF-007 "
            "stage ir-growth-or-size via final > input*128 with raw/canonical/final <=64MiB"
        ),
        "ir_limit_bytes": IR_BYTES,
        "growth_max": IR_GROWTH_MAX,
        "checks": checks,
        "passed": all(c["passed"] for c in checks),
    }
    (ROOT / "verify.json").write_text(json.dumps(verify, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")

    # ---- 聚合 summary.json ----
    summary = {
        "schema": "23c-ir-growth-win-summary-v1",
        "verdict": probe.get("verdict"),
        "target_statement": (
            "Windows 实际 Bun CLI 在 raw/canonical/final 均 <64MiB、input 较小（<64MiB/128）时，"
            "由 final > input*128 触发 process::check_ir_size 的 128× 分支，返回 exit2 "
            "X11-CLI-OBF-007/ir-growth-or-size；不是 size/input-ir-size/time-or-memory-budget/OBF-003/"
            "pass-budget-throttled/OBF-008。"
        ),
        "ir_limit_bytes": IR_BYTES,
        "growth_max": IR_GROWTH_MAX,
        "budget_policy": BUDGET_POLICY,
        "generator": {
            "script": "gen-expand-xiao.py",
            "script_sha256": sha256_bytes(gen_path.read_bytes()),
            "parameters": gen.get("parameters"),
            "source_bytes": len(reproduced),
            "source_sha256": reproduced_sha,
            "shape": (
                "26 deterministic expand{i}(int x): `if x > i return x; return 0` functions + "
                "small xiao_entry for-loop integer accumulation + print(total); unused functions are still "
                "compiled and obfuscated; function count is the deterministic growth-ratio knob"
            ),
        },
        "tuning": {
            "file": "tuning.json",
            "selected_functions": tuning.get("selected_functions"),
            "cases": [
                {
                    "functions": c.get("functions"),
                    "input_bytes": c.get("input_bytes"),
                    "raw_bytes": c.get("raw_bytes"),
                    "canonical_bytes": c.get("canonical_bytes"),
                    "final_bytes": c.get("final_bytes"),
                    "ratio": c.get("ratio"),
                    "report_clean": c.get("report_clean"),
                }
                for c in cases
            ],
        },
        "windows": {
            "probe_passed": probe.get("passed"),
            "verdict": probe.get("verdict"),
            "target_triggered": obf.get("target_triggered"),
            "source_bytes": gen.get("bytes"),
            "source_sha256": gen.get("sha256"),
            "plain_ir_bytes": plain_bytes,
            "obf_input_bytes": input_bytes,
            "startup_main_bytes": startup_bytes,
            "diag_input_sha256": diag.get("input", {}).get("sha256"),
            "diag_optimized_bytes": diag.get("optimized", {}).get("bytes"),
            "diag_raw_obfuscated_bytes": raw_bytes,
            "diag_raw_lines": raw.get("line_count"),
            "diag_raw_crlf": raw.get("crlf_count"),
            "diag_raw_minus_canonical_bytes": analysis.get("raw_minus_canonical_bytes"),
            "diag_canonical_obfuscated_bytes": canonical_bytes,
            "diag_final_ir_bytes": final_bytes,
            "diag_final_margin_below_64mib_bytes": IR_BYTES - final_bytes
            if isinstance(final_bytes, int)
            else None,
            "diag_growth_ratio": growth_ratio,
            "diag_input_times_128": input_times_128,
            "diag_margin_over_128x_threshold_bytes": final_bytes - input_times_128
            if isinstance(final_bytes, int) and isinstance(input_times_128, int)
            else None,
            "diag_over_128x": final_ir.get("over_128x"),
            "diag_final_le_64mib": isinstance(final_bytes, int) and final_bytes <= IR_BYTES,
            "diag_raw_le_64mib": isinstance(raw_bytes, int) and raw_bytes <= IR_BYTES,
            "diag_canonical_le_64mib": isinstance(canonical_bytes, int) and canonical_bytes <= IR_BYTES,
            "diag_only_128x_branch": (
                isinstance(final_bytes, int)
                and isinstance(input_times_128, int)
                and isinstance(raw_bytes, int)
                and final_bytes > input_times_128
                and final_bytes <= IR_BYTES
                and raw_bytes <= IR_BYTES
            ),
            "diag_report_clean": report.get("clean_for_product"),
            "diag_functions_total": report.get("functions_total"),
            "diag_pass_transformations": {
                k: v.get("transformations_total") for k, v in passes.items()
            },
            "diag_pass_transformed_functions": {
                k: v.get("transformed_count") for k, v in passes.items()
            },
            "diag_plugin_wall_seconds": diag.get("plugin_opt", {}).get("wall_seconds"),
            "diag_plugin_peak_rss_bytes": diag.get("plugin_opt", {}).get("rss", {}).get("peak_rss_bytes"),
            "actual_obf_exit": obf.get("exit"),
            "actual_obf_code": response.get("code"),
            "actual_obf_stage": response.get("phase"),
            "actual_obf_wall_seconds": obf.get("wall_seconds"),
            "actual_obf_peak_rss_bytes": obf.get("rss", {}).get("peak_rss_bytes"),
            "actual_old_exe_bytes": old_before.get("bytes"),
            "actual_old_exe_sha256": old_before.get("sha256"),
            "actual_old_exe_runs_after": obf.get("old_run_after", {}).get("returncode") == 0
            and obf.get("old_run_after", {}).get("stdout_text") == "7\n",
            "actual_no_new_entries": obf.get("new_entries") == [] and obf.get("removed_entries") == [],
            "actual_no_new_ir": obf.get("new_ir_files") == [],
            "actual_no_staging_residue": obf.get("staging_residue") == [],
            "actual_no_success_cache": cache.get("entries_before") == []
            and cache.get("entries_after") == []
            and cache.get("exists_before") is False
            and cache.get("exists_after") is False,
            "calibration_hashes_match": cal.get("hashes_match"),
            "cleanup_files": cleanup.get("removed_files"),
            "cleanup_bytes": cleanup.get("bytes_removed"),
        },
        "windows_crlf_conclusion": (
            "本批固定 Windows opt 输出 CRLF/样本观察：final>64MiB 通常伴随 raw>64MiB 并可能先触发 "
            "process.rs 的 .ll 大小守卫 time-or-memory-budget（不外推其它工具链/行尾/时序）；本批只主张 "
            "raw/canonical/final 均 <64MiB 时由 final > input*128 触发 ir-growth-or-size（128× 分支），"
            "不声称 Windows 触发 size 分支；历史 probe 旧全称措辞以本限域结论与 ERRATA.md 为准。"
        ),
        "uncovered": [
            "本批仅运行 Windows；WSL/macOS 未在本批重跑（WSL 之前的 ir-growth-64m 结果仍为 final>64MiB 的 size 分支证据）",
            "本批固定 Windows opt 输出 CRLF/样本观察：final>64MiB 通常伴随 raw>64MiB 并可能先触发 process.rs 的 .ll 大小守卫 time-or-memory-budget（不外推其它工具链/行尾/时序）；本批只主张 raw/canonical/final 均 <64MiB 时的 128× 分支命中，不声称 Windows 触发了 size 分支",
            "源码为确定性合成的 26 个小型分支函数（未从顶层调用的函数仍被编译并施加全部 pass），用于放大固定 pass 膨胀；不是伪造 IR/绕过测量，生成器与实际 CLI/独立诊断全量记录 SHA 与参数",
            "每平台单次实际 CLI 运行；RSS 为 50ms 轮询的进程树下界（Windows WorkingSetSize），短命子进程可能漏采，不是瞬时硬峰值证明",
            "独立 opt 诊断只用于测量与校准（校准样本已确认产品 identity 摘要逐字节一致）；产品拒绝不写出成功 identity/IR，主样本 final/ratio 为诊断值",
            "未做独立复审、发布签收或性能基准；未改产品限额/插件/清单/SDK/Runtime/ABI/权限/根 README",
        ],
    }
    (ROOT / "summary.json").write_text(
        json.dumps(summary, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    print(
        json.dumps(
            {
                "passed": verify["passed"],
                "failed_checks": [c for c in checks if not c["passed"]],
                "files": len(rel_files),
            },
            ensure_ascii=False,
            indent=2,
        )
    )
    if not verify["passed"]:
        sys.exit(1)


if __name__ == "__main__":
    main()
