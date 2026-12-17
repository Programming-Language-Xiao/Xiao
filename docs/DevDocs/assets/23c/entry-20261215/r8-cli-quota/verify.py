"""Verify 23C-R8-CLI-QUOTA platform receipts, raw CLI logs, and evidence constraints."""

import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

HEAD = "2de362305763df19662ba2cabe1a72983e55537d"
MAX_INPUT_BYTES = 512 * 1024 * 1024
MAX_INPUT_NODES = 4096
MAX_SCRIPT_TOKENS = 16384
MAX_SCRIPT_REFERENCES = 4096
EVIDENCE_LIMIT = 1024 * 1024
EXPECTED_REJECTIONS = {
    "input-bytes": "identity-resource-budget",
    "graph-nodes": "identity-resource-budget",
    "script-tokens": "link-script-token-budget",
}
EXPECTED_INVENTORY_NOT_RUN = {
    "inventory-search-roots",
    "inventory-entries",
    "inventory-depth",
    "inventory-bytes",
}


def sha256(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def check_platform(root, name, platform_dir):
    summary = load_json(platform_dir / "summary.json")
    assert summary["schema_version"] == 1
    assert summary["batch"] == "23C-R8-CLI-QUOTA"
    assert summary["complete"] is True
    assert summary["temporary_directory_removed"] is True
    assert summary["leftover_temp_directories"] == []

    build_log = (platform_dir.parent / f"{name}-core-build.log").read_text(encoding="utf-8")
    assert HEAD in build_log, f"{name} build log does not record HEAD {HEAD}"
    match = re.search(r"core sha256 ([0-9a-f]{64})", build_log)
    assert match, f"{name} build log lacks core sha256"
    assert match.group(1) == summary["core_sha256"], (name, match.group(1), summary["core_sha256"])

    manifest_name = "windows.json" if name == "windows" else "linux.json"
    manifest = root / "core/rust/crates/xiao-codegen-llvm/src/obfuscation" / manifest_name
    assert summary["manifest_sha256"] == sha256(manifest)
    source = root / "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
    assert summary["source_sha256"] == sha256(source)

    limits = summary["limits"]
    assert limits["inventory_search_roots"] == 64
    assert limits["inventory_entries"] == 20000
    assert limits["inventory_depth_root_zero"] == 16
    assert limits["inventory_bytes"] == 2 * 1024 * 1024 * 1024
    assert limits["link_input_nodes"] == MAX_INPUT_NODES
    assert limits["link_input_bytes"] == MAX_INPUT_BYTES
    assert limits["script_tokens"] == MAX_SCRIPT_TOKENS
    assert limits["script_references"] == MAX_SCRIPT_REFERENCES
    assert limits["build_budget_policy"] == "23c-128x-64MiB-300s-1GiB-v1"

    rss = summary["rss_sampling"]
    assert rss["lower_bound"] is True and rss["interval_ms"] > 0
    assert rss["method"] and rss["note"]

    rows = {row["case"]: row for row in summary["records"]}
    assert len(rows) == len(summary["records"])
    assert set(rows) == {"baseline-miss", "baseline-hit", *EXPECTED_REJECTIONS}

    def check_raw_logs(case):
        for suffix in (".stdout.log", ".stderr.log", ".run.stdout.log", ".run.stderr.log"):
            path = platform_dir / f"{case}{suffix}"
            assert path.is_file(), path
            assert path.stat().st_size < EVIDENCE_LIMIT, path
        assert (platform_dir / f"{case}.stderr.log").read_bytes() == b"", (case, "non-empty CLI stderr log")
        row = rows[case]
        if "run" in row and "old_exe_run" in row:
            assert row["run"] == row["old_exe_run"], (case, "run/old_exe_run mismatch", row["run"], row["old_exe_run"])
        run = row.get("run") or row.get("old_exe_run")
        assert run is not None, case
        assert (platform_dir / f"{case}.run.stdout.log").read_bytes() == bytes.fromhex(run["stdout_hex"]), case
        assert (platform_dir / f"{case}.run.stderr.log").read_bytes() == bytes.fromhex(run["stderr_hex"]), case
        response = load_json(platform_dir / f"{case}.stdout.log")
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

    identity = load_json(platform_dir / "baseline-miss.identity.json")
    identity_hit = load_json(platform_dir / "baseline-hit.identity.json")
    assert identity == identity_hit
    assert identity["domain"] == "xiao.obfuscation.v1"
    assert identity["config"] == {"passes": ["sub"], "schema_version": 1, "seed": "1"}
    assert identity["optimization"] == 0
    assert identity["budget_policy"] == limits["build_budget_policy"]
    assert identity["core_sha256"] == summary["core_sha256"]
    assert identity["source_sha256"] == summary["source_sha256"]
    roots = identity["runtime_link_inputs"]["sdk_crt_search_inputs"]
    counts = [len(item["files"]) for item in roots]
    assert counts == summary["inventory"]["files_per_root"]
    assert all(count > 0 for count in counts)
    assert len(counts) == len(summary["inventory"]["roots"])
    assert identity["runtime_link_inputs"]["archives"], "runtime archive identity missing"
    assert summary["baseline_cache_files"], "baseline success cache snapshot empty"

    not_run = {item["quota"]: item for item in summary["inventory"]["not_run"]}
    assert set(not_run) == EXPECTED_INVENTORY_NOT_RUN
    for item in not_run.values():
        assert item["limit"] > 0 and item["reason"].strip()

    for case, stage in EXPECTED_REJECTIONS.items():
        row = rows[case]
        assert row["status"] == "rejected"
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

    input_bytes = rows["input-bytes"]["fixture"]
    assert input_bytes["kind"] == "repeated-large-leaf-references"
    leaf_bytes = input_bytes["leaf_bytes"]
    refs = input_bytes["references"]
    assert refs == MAX_INPUT_BYTES // leaf_bytes + 1
    assert input_bytes["accepted_references"] == refs - 1
    assert input_bytes["accepted_bytes"] == (refs - 1) * leaf_bytes
    assert input_bytes["accepted_bytes"] <= MAX_INPUT_BYTES < input_bytes["accepted_bytes"] + leaf_bytes
    assert input_bytes["expected_nodes"] == 1 + refs <= MAX_INPUT_NODES
    assert 0 < input_bytes["fixture_bytes"] < EVIDENCE_LIMIT

    graph = rows["graph-nodes"]["fixture"]
    assert graph["kind"] == "repeated-small-leaf-references"
    assert graph["references"] == MAX_INPUT_NODES
    assert graph["root_nodes"] == 1
    assert graph["expected_expanded_nodes"] == MAX_INPUT_NODES + 1 == 4097
    assert graph["max_nodes"] == MAX_INPUT_NODES
    assert 0 < graph["fixture_bytes"] < EVIDENCE_LIMIT

    tokens = rows["script-tokens"]["fixture"]
    assert tokens["kind"] == "tokenized-script"
    assert tokens["tokens_in_fixture"] == MAX_SCRIPT_TOKENS + 3 == 16387
    assert tokens["references_in_fixture"] == MAX_SCRIPT_TOKENS
    assert tokens["max_tokens"] == MAX_SCRIPT_TOKENS
    assert 0 < tokens["fixture_bytes"] < EVIDENCE_LIMIT

    return summary, identity


def main():
    script_dir = Path(__file__).resolve().parent
    root = script_dir.parents[5]
    assert (root / "cli/ts/src/main.ts").is_file(), root

    results = {}
    platforms = {}
    for name, platform_dir in (("windows", script_dir / "windows"), ("wsl", script_dir / "wsl")):
        summary, identity = check_platform(root, name, platform_dir)
        results[name] = summary
        platforms[name] = dict(
            summary=summary,
            identity=identity,
        )

    top = load_json(script_dir / "summary.json")
    assert top["schema_version"] == 1 and top["batch"] == "23C-R8-CLI-QUOTA"
    assert top["head"] == HEAD
    for name in ("windows", "wsl"):
        entry = top["platforms"][name]
        summary = results[name]
        assert entry["probe"] == f"{name}/summary.json"
        assert entry["core_sha256"] == summary["core_sha256"]
        assert entry["inventory_files_per_root"] == summary["inventory"]["files_per_root"]
        assert entry["cache_hits"] == [False, True]
        expected = {
            row["case"]: (row["exit"], row["code"], row["stage"])
            for row in summary["records"]
            if row["status"] == "rejected"
        }
        observed = {item["case"]: (item["exit"], item["code"], item["stage"]) for item in entry["rejected"]}
        assert observed == expected, (name, observed, expected)
        assert entry["temporary_directory_removed"] is True
        assert entry["leftover_temp_directories"] == []
    assert top["rss_sampling"]["lower_bound"] is True
    for check_name, check in top["checks"].items():
        assert check["exit"] == 0, (check_name, check)
        log = check.get("log")
        if log:
            assert (script_dir / log).is_file(), log
            assert (script_dir / log).stat().st_size < EVIDENCE_LIMIT, log

    evidence_files = [path for path in script_dir.rglob("*") if path.is_file()]
    for path in evidence_files:
        assert path.stat().st_size < EVIDENCE_LIMIT, (path, path.stat().st_size)
    assert not list(script_dir.rglob("__pycache__")), "unexpected __pycache__ in evidence directory"
    for required in ("probe.py", "verify.py", "README.md", "commands.md", "summary.json"):
        assert (script_dir / required).is_file(), required

    git = shutil.which("git")
    git_check = "skipped-missing-git"
    if git:
        def run_git(arguments, timeout=15):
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
        current = head.strip()
        try:
            ancestor = run_git(["merge-base", "--is-ancestor", HEAD, current])
        except subprocess.CalledProcessError:
            ancestor = None
        assert current == HEAD or ancestor is not None, (current, HEAD)
        tracked = run_git(["status", "--porcelain", "--untracked-files=no"])
        if tracked is None:
            git_check = "head-ok-status-skipped-timeout"
        else:
            assert not tracked.strip(), tracked
            old = run_git(
                [
                    "status",
                    "--porcelain",
                    "--",
                    "docs/DevDocs/assets/23c/entry-20261215/r8-bounds",
                ]
            )
            assert old is not None, "git status timed out on r8-bounds path"
            assert not old.strip(), old
            git_check = "head-and-clean-tracked-and-r8-bounds-unchanged"

    largest = max(evidence_files, key=lambda path: path.stat().st_size)
    print(
        json.dumps(
            {
                "status": "ok",
                "head": HEAD,
                "platforms": ["windows", "wsl"],
                "evidence_files": len(evidence_files),
                "largest_evidence_file": str(largest.relative_to(script_dir)),
                "largest_evidence_file_bytes": largest.stat().st_size,
                "git_check": git_check,
            },
            ensure_ascii=False,
        )
    )


if __name__ == "__main__":
    main()
