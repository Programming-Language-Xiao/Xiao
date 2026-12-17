"""Verify 23C-R8-INVENTORY receipts, raw CLI logs and evidence constraints."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

HEAD = "75a65a71c3036551084cb21d97235655bc19ec03"
MAX_ENTRIES = 20_000
MAX_DEPTH = 16
MAX_BYTES = 2 * 1024 * 1024 * 1024
EVIDENCE_LIMIT = 1024 * 1024
BUILD_BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
EXPECTED_REJECTIONS = {
    "inventory-entries": "identity-resource-budget",
    "inventory-depth": "identity-directory-depth",
    "inventory-bytes": "identity-resource-budget",
}


def sha256(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def check_receipt(script_dir):
    root = script_dir.parents[5]
    summary = load_json(script_dir / "summary.json")
    assert summary["schema_version"] == 1
    assert summary["batch"] == "23C-R8-INVENTORY"
    assert summary["head"] == HEAD
    assert summary["snapshot"]["head"] == HEAD
    assert summary["snapshot"]["scope"] == "git archive HEAD -- .cargo/config.toml core/rust stdlib"
    archive = subprocess.run(
        ["git", "-C", str(root), "-c", "core.autocrlf=false", "-c", "core.eol=lf",
         "archive", "--format=tar", HEAD, "--",
         ".cargo/config.toml", "core/rust", "stdlib"],
        capture_output=True, check=True, timeout=180,
    ).stdout
    canonical_archive_sha = hashlib.sha256(archive).hexdigest()
    crlf_archive = subprocess.run(
        ["git", "-C", str(root), "-c", "core.autocrlf=true",
         "archive", "--format=tar", HEAD, "--",
         ".cargo/config.toml", "core/rust", "stdlib"],
        capture_output=True, check=True, timeout=180,
    ).stdout
    crlf_archive_sha = hashlib.sha256(crlf_archive).hexdigest()
    snap = summary["snapshot"]
    if "archive_sha256_canonical_lf" in snap:
        assert snap["archive_sha256_canonical_lf"] == canonical_archive_sha
        assert snap["archive_sha256"] == canonical_archive_sha
        assert snap.get("archive_sha256_original_crlf") == crlf_archive_sha
    else:
        # Legacy original receipt recorded only the CRLF archive digest and
        # must not be mixed with modern canonical/original fields.
        assert set(snap) == {"head", "scope", "archive_sha256"}, snap.keys()
        assert snap["archive_sha256"] == crlf_archive_sha
    assert summary["platform"] == "WSL Linux x86_64"
    assert summary["complete"] is True
    assert summary["fixed_materials_unchanged"] is True
    assert summary["budget_policy"] == BUILD_BUDGET_POLICY

    manifest_path = root / "core/rust/crates/xiao-codegen-llvm/src/obfuscation/linux.json"
    manifest = load_json(manifest_path)
    manifest_bytes = manifest_path.read_bytes()
    manifest_lf = manifest_bytes.replace(b"\r\n", b"\n")
    manifest_raw_sha = hashlib.sha256(manifest_bytes).hexdigest()
    manifest_lf_sha = hashlib.sha256(manifest_lf).hexdigest()
    manifest_crlf_sha = hashlib.sha256(manifest_lf.replace(b"\n", b"\r\n")).hexdigest()
    assert summary["fixed_manifest_sha256"] in (manifest_raw_sha, manifest_lf_sha, manifest_crlf_sha)
    assert summary.get("fixed_manifest_sha256_canonical_lf", manifest_lf_sha) == manifest_lf_sha
    source = root / "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
    assert summary["source_sha256"] == sha256(source)
    assert summary["materials_sha256"] == {
        item["path"]: item["sha256"] for item in manifest["files"]
    }

    candidate_path = script_dir / summary["candidate_manifest"]
    assert candidate_path.is_file()
    assert summary["candidate_manifest_sha256"] == sha256(candidate_path)
    candidate = load_json(candidate_path)
    changed = [
        key
        for key in sorted(set(manifest) | set(candidate))
        if manifest.get(key) != candidate.get(key)
    ]
    assert changed == ["link_directories"], changed
    fixture_root = summary["manifest_diff"]["prepended_fixture_root"]
    assert fixture_root == f"{summary['work_root']}/fixture-root"
    assert candidate["link_directories"] == [
        fixture_root,
        *manifest["link_directories"],
    ]
    assert summary["manifest_diff"]["only_field"] == "link_directories"
    assert summary["manifest_diff"]["original"] == manifest["link_directories"]
    assert summary["manifest_diff"]["candidate"] == candidate["link_directories"]
    assert summary["work_root"].startswith("/root/xiao-r8-inventory-")
    assert "/root/xiao-r8-inventory-" not in str(script_dir).replace("\\", "/")

    limits = summary["limits"]
    assert limits["inventory_search_roots"] == 64
    assert limits["inventory_entries"] == MAX_ENTRIES
    assert limits["inventory_depth_root_zero"] == MAX_DEPTH
    assert limits["inventory_bytes"] == MAX_BYTES
    assert limits["build_budget_policy"] == BUILD_BUDGET_POLICY
    rss = summary["rss_sampling"]
    assert rss["lower_bound"] is True and rss["interval_ms"] > 0
    assert rss["method"] and rss["note"]

    build_log = (script_dir / "wsl-core-build.log").read_text(encoding="utf-8")
    assert f"HEAD {HEAD}" in build_log
    assert "exit 0" in build_log
    match = re.search(r"core_sha256 ([0-9a-f]{64})", build_log)
    assert match and match.group(1) == summary["core_sha256"]
    assert summary["core_build"]["exit"] == 0
    assert summary["core_build"]["elapsed_seconds"] > 0
    assert summary["core_build"]["log"] == "wsl-core-build.log"

    rows = {row["case"]: row for row in summary["records"]}
    assert len(rows) == len(summary["records"])
    assert set(rows) == {"baseline-miss", "baseline-hit", *EXPECTED_REJECTIONS}

    expected_argv = [
        "/root/23b2-tools/bun-linux-x64/bun",
        "/mnt/d/project/Xiao/Xiao/cli/ts/src/main.ts",
        "build",
        f"{summary['work_root']}/cli/sub-iterator.xiao",
        "-o",
        f"{summary['work_root']}/cli/sub-iterator",
        "-O0",
        "-sub",
        "--obf-seed",
        "1",
        "--json",
    ]
    expected_overrides = {
        "XIAO_CORE_PATH": f"{summary['work_root']}/candidate-core",
        "XIAO_RUNTIME_LIBRARY": summary["runtime_path"],
    }
    for case, row in rows.items():
        assert row["argv"] == expected_argv, case
        assert row["overrides"] == expected_overrides, case

    def check_raw_logs(case):
        for suffix in (".stdout.log", ".stderr.log", ".run.stdout.log", ".run.stderr.log"):
            path = script_dir / f"{case}{suffix}"
            assert path.is_file(), path
            assert path.stat().st_size < EVIDENCE_LIMIT, path
        assert (script_dir / f"{case}.stderr.log").read_bytes() == b"", (
            case,
            "non-empty CLI stderr log",
        )
        response = load_json(script_dir / f"{case}.stdout.log")
        run = rows[case].get("run") or rows[case].get("old_exe_run")
        assert run is not None, case
        assert (script_dir / f"{case}.run.stdout.log").read_bytes() == bytes.fromhex(
            run["stdout_hex"]
        ), case
        assert (script_dir / f"{case}.run.stderr.log").read_bytes() == bytes.fromhex(
            run["stderr_hex"]
        ), case
        return response

    miss = rows["baseline-miss"]
    assert miss["exit"] == 0 and miss["status"] == "success"
    assert miss["cache_hit"] is False
    assert miss["run"] == {"exit": 0, "stdout_hex": "310a", "stderr_hex": ""}
    assert miss["elapsed_seconds"] > 0
    assert miss["rss_sampled_peak_bytes"] > 0 and miss["rss_samples"] > 0
    response = check_raw_logs("baseline-miss")
    assert response["exit_code"] == 0 and response["type"] == "result"
    published = json.loads(response["value"]["value"])
    assert published["published"] is True and published["cache_hit"] is False
    assert published["identity_sha256"] == miss["identity_sha256"]
    assert re.fullmatch(r"[0-9a-f]{64}", miss["exe_sha256"])

    hit = rows["baseline-hit"]
    assert hit["exit"] == 0 and hit["status"] == "success"
    assert hit["cache_hit"] is True
    assert hit["run"] == miss["run"]
    assert hit["identity_sha256"] == miss["identity_sha256"]
    assert hit["exe_sha256"] == miss["exe_sha256"]
    assert hit["identity_matches_baseline"] is True and hit["cache_unchanged"] is True
    assert hit["elapsed_seconds"] > 0
    assert hit["rss_sampled_peak_bytes"] > 0 and hit["rss_samples"] > 0
    response = check_raw_logs("baseline-hit")
    assert response["exit_code"] == 0 and response["type"] == "result"
    published_hit = json.loads(response["value"]["value"])
    assert published_hit["published"] is True and published_hit["cache_hit"] is True
    assert published_hit["identity_sha256"] == hit["identity_sha256"]

    identity = load_json(script_dir / "baseline-miss.identity.json")
    identity_hit = load_json(script_dir / "baseline-hit.identity.json")
    assert identity == identity_hit
    canonical_identity = json.dumps(identity, sort_keys=True, separators=(",", ":"))
    identity_sha = hashlib.sha256(canonical_identity.encode("utf-8")).hexdigest()
    assert identity_sha == miss["identity_sha256"] == hit["identity_sha256"]
    cache_keys = set(summary["baseline_cache_files"])
    assert cache_keys == {f"{identity_sha}/success.json", f"{identity_sha}/artifact"}
    record = {"domain": identity["domain"], "key": identity_sha, "exe_sha256": miss["exe_sha256"],
              "identity": identity, "success": True, "map_sha256": None}
    record_sha = hashlib.sha256(json.dumps(record, sort_keys=True, separators=(",", ":")).encode()).hexdigest()
    assert summary["baseline_cache_files"][f"{identity_sha}/success.json"] == record_sha
    assert summary["baseline_cache_files"][f"{identity_sha}/artifact"] == miss["exe_sha256"]
    assert identity["domain"] == "xiao.obfuscation.v1"
    assert identity["config"] == {"passes": ["sub"], "schema_version": 1, "seed": "1"}
    assert identity["optimization"] == 0
    assert identity["budget_policy"] == BUILD_BUDGET_POLICY
    assert identity["core_sha256"] == summary["core_sha256"]
    assert identity["source_sha256"] == summary["source_sha256"]
    assert any(
        item["role"] == "plugin" and item["sha256"] == summary["plugin_sha256"]
        for item in identity["tools"]["files"]
    )
    roots = identity["runtime_link_inputs"]["sdk_crt_search_inputs"]
    counts = [len(root["files"]) for root in roots]
    assert counts == summary["inventory"]["files_per_root"], counts
    assert counts[0] == 0, counts
    assert counts[1:] == summary["inventory"]["fixed_files_per_root"]
    assert len(counts) == len(summary["inventory"]["roots"]) == 3
    assert all(count > 0 for count in counts[1:])
    assert identity["runtime_link_inputs"]["archives"], "runtime archive identity missing"
    assert summary["baseline_cache_files"], "baseline success cache snapshot empty"

    for case, stage in EXPECTED_REJECTIONS.items():
        row = rows[case]
        assert row["status"] == "rejected", row
        assert (row["exit"], row["code"], row["stage"]) == (2, "X11-CLI-OBF-007", stage), row
        assert row["fixture"]["expected_stage"] == stage
        assert row["old_exe_sha256_before"] == miss["exe_sha256"]
        assert row["old_exe_sha256_after"] == miss["exe_sha256"]
        assert row["old_exe_run"] == miss["run"]
        assert row["cache_unchanged"] is True
        assert row["no_ir"] is True and row["no_new_ir_or_bc"] is True
        assert row["staging_clean"] is True
        assert row["elapsed_seconds"] > 0
        assert row["rss_sampled_peak_bytes"] > 0 and row["rss_samples"] > 0
        assert abs(row["rss_sampled_peak_kib"] - row["rss_sampled_peak_bytes"] / 1024) < 1
        response = check_raw_logs(case)
        assert response["exit_code"] == 2 and response["type"] == "error"
        assert response["error"]["code"] == "X11-CLI-OBF-007"
        assert response["error"]["phase"] == stage

    entries = rows["inventory-entries"]["fixture"]
    assert entries["kind"] == "flat-empty-entries"
    assert entries["entries"] == MAX_ENTRIES + 1 == 20001
    assert entries["directories"] == 0 and entries["root_depth"] == 0
    assert entries["max_entries"] == MAX_ENTRIES

    depth = rows["inventory-depth"]["fixture"]
    assert depth["kind"] == "nested-directories"
    assert depth["nested_directories"] == MAX_DEPTH + 1 == 17
    assert depth["deepest_depth"] == 17 and depth["root_depth"] == 0
    assert depth["max_depth"] == MAX_DEPTH
    assert len(Path(depth["deepest_relative"]).parts) == 17

    sparse = rows["inventory-bytes"]["fixture"]
    assert sparse["kind"] == "sparse-file"
    assert sparse["file_bytes"] == MAX_BYTES + 1
    assert sparse["max_bytes"] == MAX_BYTES
    assert sparse["allocated_bytes"] < 1024 * 1024
    assert sparse["root_depth"] == 0

    cleanup = load_json(script_dir / "cleanup.json")
    assert cleanup == summary["cleanup"]
    assert cleanup["removed"] is True
    assert cleanup["fixture_root_removed"] is True
    assert cleanup["candidate_core_removed"] is True
    assert cleanup["leftover_temp_directories"] == []

    evidence_files = [path for path in script_dir.rglob("*") if path.is_file()]
    for path in evidence_files:
        assert path.stat().st_size < EVIDENCE_LIMIT, (path, path.stat().st_size)
    assert not list(script_dir.rglob("__pycache__")), "unexpected __pycache__ in evidence"
    for required in (
        "probe.py",
        "verify.py",
        "README.md",
        "commands.md",
        "summary.json",
        "cleanup.json",
        "candidate-linux.json",
        "wsl-core-build.log",
        "check-docs.log",
        "check-usedocs.log",
        "check-layout.log",
        "diff-check.log",
        "python-syntax-windows.log",
        "python-syntax-wsl.log",
    ):
        assert (script_dir / required).is_file(), required
    for gate in ("check-docs.log", "check-usedocs.log", "check-layout.log"):
        text = (script_dir / gate).read_text(encoding="utf-8")
        assert "通过" in text, (gate, text)

    if Path(summary["runtime_path"]).is_file():
        assert sha256(Path(summary["runtime_path"])) == summary["runtime_sha256"]
    for item in manifest["files"]:
        path = Path(item["path"])
        if path.is_file():
            assert sha256(path) == item["sha256"], path

    return summary, identity, root


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--skip-git-status", action="store_true")
    args = parser.parse_args()
    script_dir = Path(__file__).resolve().parent
    summary, identity, root = check_receipt(script_dir)

    git = shutil.which("git")
    git_check = "skipped-missing-git"
    if git and not args.skip_git_status:

        def run_git(arguments, timeout=20):
            try:
                return subprocess.run(
                    [git, "-C", str(root), *arguments],
                    capture_output=True,
                    text=True,
                    check=True,
                    timeout=timeout,
                ).stdout
            except subprocess.TimeoutExpired:
                return None

        head = run_git(["rev-parse", "HEAD"])
        assert head is not None, head
        diff_result = run_git(
            ["diff", "--quiet", HEAD, "--", ".cargo/config.toml", "core/rust", "stdlib", "cli/ts",
             "package.json", "bun.lock", "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"],
            timeout=120,
        )
        assert diff_result is not None, "git diff timed out"
        tracked = run_git(["status", "--porcelain", "--untracked-files=no"])
        if tracked is None:
            git_check = "head-ok-status-skipped-timeout"
        else:
            assert not tracked.strip(), tracked
            changed = run_git(
                [
                    "status",
                    "--porcelain",
                    "--",
                    "docs/DevDocs/assets/23c/entry-20261215",
                ]
            )
            assert changed is not None, "git status timed out on 23c evidence path"
            lines = [line for line in changed.splitlines() if line.strip()]
            allowed = "?? docs/DevDocs/assets/23c/entry-20261215/r8-inventory/"
            assert all(line.startswith(allowed) for line in lines), lines
            git_check = "head-and-clean-tracked-and-only-r8-inventory-untracked"
    elif args.skip_git_status:
        git_check = "skipped-by-flag"

    evidence_files = [path for path in script_dir.rglob("*") if path.is_file()]
    for path in evidence_files:
        assert path.stat().st_size < EVIDENCE_LIMIT, (path, path.stat().st_size)
    largest = max(evidence_files, key=lambda path: path.stat().st_size)
    print(
        json.dumps(
            {
                "status": "ok",
                "head": HEAD,
                "evidence_files": len(evidence_files),
                "largest_evidence_file": str(largest.relative_to(script_dir)),
                "largest_evidence_file_bytes": largest.stat().st_size,
                "git_check": git_check,
                "core_sha256": summary["core_sha256"],
                "identity_core_sha256": identity["core_sha256"],
            },
            ensure_ascii=False,
        )
    )


if __name__ == "__main__":
    main()
