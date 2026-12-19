"""Replay receipt tampering/counterexample cases against verify.py in temporary copies."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import shlex
import shutil
import subprocess
import sys
import tempfile

sys.dont_write_bytecode = True

HERE = Path(__file__).resolve().parent


def save_json(path, value):
    path.write_bytes((json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))


def reindex(receipt, summary, name):
    summary["artifacts"][name] = hashlib.sha256((receipt / name).read_bytes()).hexdigest()


def wrong_archive_and_stage(_, summary, rows):
    summary["snapshot"]["archive_sha256"] = "0" * 64
    rows["inventory-bytes"]["stage"] = "link-text-size"


def wrong_candidate_root(receipt, summary, _):
    path = receipt / "candidate-windows.json"
    candidate = json.loads(path.read_bytes())
    candidate["link_directories"][0] = summary["run_dir"] + "/other-fixture"
    path.write_bytes((json.dumps(candidate, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    summary["candidate_manifest_sha256"] = digest
    summary["snapshot"]["candidate_manifest_raw_sha256"] = digest
    summary["snapshot"]["candidate_manifest_lf_sha256"] = digest
    reindex(receipt, summary, path.name)


def wrong_candidate_field(receipt, summary, _):
    path = receipt / "candidate-windows.json"
    candidate = json.loads(path.read_bytes())
    candidate["extra_field"] = True
    path.write_bytes((json.dumps(candidate, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))
    digest = hashlib.sha256(path.read_bytes()).hexdigest()
    summary["candidate_manifest_sha256"] = digest
    summary["snapshot"]["candidate_manifest_raw_sha256"] = digest
    summary["snapshot"]["candidate_manifest_lf_sha256"] = digest
    reindex(receipt, summary, path.name)


def wrong_stage(_, __, rows):
    rows["inventory-depth"]["stage"] = "identity-resource-budget"


def nonempty_stderr(receipt, summary, _):
    path = receipt / "inventory-entries.stderr.log"
    path.write_bytes(b"unexpected CLI stderr\n")
    reindex(receipt, summary, path.name)


def changed_stdout(receipt, summary, _):
    path = receipt / "baseline-miss.stdout.log"
    original = path.read_bytes()
    changed = original.replace(b'\\"cache_hit\\":false', b'\\"cache_hit\\":true', 1)
    if original == changed:
        raise RuntimeError("CLI baseline stdout token was not modified")
    path.write_bytes(changed)
    reindex(receipt, summary, path.name)


def changed_hit_stdout(receipt, summary, _):
    path = receipt / "baseline-hit.stdout.log"
    original = path.read_bytes()
    changed = original.replace(b'\\"published\\":true', b'\\"published\\":false', 1)
    if original == changed:
        raise RuntimeError("CLI hit stdout token was not modified")
    path.write_bytes(changed)
    reindex(receipt, summary, path.name)


def changed_identity(receipt, summary, _):
    path = receipt / "baseline-miss.identity.json"
    original = path.read_bytes()
    changed = original.replace(b'"optimization":0', b'"optimization":1', 1)
    if original == changed:
        raise RuntimeError("identity was not modified")
    path.write_bytes(changed)
    reindex(receipt, summary, path.name)


def changed_cache_receipt(receipt, summary, _):
    path = receipt / "baseline-miss.success.json"
    original = path.read_bytes()
    changed = original.replace(b'"map_sha256":null', b'"map_sha256":"x"', 1)
    if original == changed:
        raise RuntimeError("cache receipt was not modified")
    path.write_bytes(changed)
    reindex(receipt, summary, path.name)


def wrong_fixture_sha(receipt, summary, rows):
    path = receipt / "inventory-entries.fixture.json"
    fixture = json.loads(path.read_bytes())
    fixture["entries_sha256"] = "0" * 64
    save_json(path, fixture)
    rows["inventory-entries"]["fixture"] = fixture
    reindex(receipt, summary, path.name)


def wrong_fixed_roots(receipt, summary, _):
    path = receipt / "fixed-roots.json"
    fixed = json.loads(path.read_bytes())
    fixed[0]["entries"].pop()
    save_json(path, fixed)
    reindex(receipt, summary, path.name)


def wrong_fixed_root_name(receipt, summary, _):
    path = receipt / "fixed-roots.json"
    fixed = json.loads(path.read_bytes())
    entry = fixed[0]["entries"][0]
    if entry["bytes"] is None:
        raise RuntimeError("expected a file entry first")
    entry["name"] = "renamed-fixed-entry.dll"
    fixed[0]["entries"].sort(key=lambda item: item["name"])
    save_json(path, fixed)
    reindex(receipt, summary, path.name)


def wrong_summary_fixed_totals(_, summary, __):
    summary["fixed_totals"]["bytes"] += 1


def elapsed_zero(_, __, rows):
    rows["baseline-hit"]["elapsed_seconds"] = 0


def rejection_cache_mtime(_, __, rows):
    state = rows["inventory-entries"]["after"]["cache_files"]
    first = sorted(state)[0]
    state[first]["mtime_ns"] += 1


def protected_identity(_, __, rows):
    rows["inventory-bytes"]["protected_identity_sha256"] = "0" * 64


def gate_log(receipt, _, __):
    path = receipt / "check-docs.log"
    text = path.read_text(encoding="utf-8").replace("通过", "未通过")
    path.write_bytes(text.encode("utf-8"))


def stray_file(receipt, _, __):
    (receipt / "stray.log").write_bytes(b"stray\n")


def missing_artifact(receipt, _, __):
    (receipt / "baseline-hit.run.stdout.log").unlink()


def unindexed_artifact(_, summary, __):
    summary["artifacts"].pop("baseline-hit.run.stdout.log")


def crlf_log(receipt, _, __):
    path = receipt / "inventory-depth.stdout.log"
    path.write_bytes(path.read_bytes() + b"\r\n")


def cleanup_flag(receipt, summary, _):
    cleanup = json.loads((receipt / "cleanup.json").read_bytes())
    cleanup["removed"] = False
    save_json(receipt / "cleanup.json", cleanup)
    summary["cleanup"] = cleanup
    reindex(receipt, summary, "cleanup.json")


def cleanup_mismatch(receipt, summary, _):
    cleanup = json.loads((receipt / "cleanup.json").read_bytes())
    cleanup["note"] = "tampered"
    save_json(receipt / "cleanup.json", cleanup)
    reindex(receipt, summary, "cleanup.json")


def build_log_header(receipt, summary, _):
    path = receipt / "windows-core-build.log"
    original = path.read_bytes()
    changed = original.replace(b"exit 0\ncore_sha256", b"exit 1\ncore_sha256", 1)
    if original == changed:
        raise RuntimeError("build log header was not modified")
    path.write_bytes(changed)
    reindex(receipt, summary, path.name)


def summary_complete(_, summary, __):
    summary["complete"] = False


def write_payload_copy(receipt):
    pass


def replay(base, label, mutate, expected, diagnosis="", optimize=False):
    receipt = base / label
    receipt.mkdir()
    for path in sorted(HERE.iterdir()):
        if path.is_file():
            shutil.copyfile(path, receipt / path.name)
    summary = json.loads((receipt / "summary.json").read_bytes())
    rows = {row["case"]: row for row in summary["records"]}
    mutate(receipt, summary, rows)
    save_json(receipt / "summary.json", summary)
    command = [sys.executable, "-B", *(["-O"] if optimize else []),
               str(HERE / "verify.py"), "--receipt", str(receipt)]
    if sys.platform != "win32":
        command.append("--skip-git-status")
    quote = subprocess.list2cmdline if os.name == "nt" else shlex.join
    print(f"\n{label}\n+ {quote(command)}", flush=True)
    result = subprocess.run(command, capture_output=True, text=True, encoding="utf-8",
                            timeout=300, cwd=str(HERE))
    print(f"exit={result.returncode}")
    if result.stdout:
        print(result.stdout, end="")
    if result.stderr:
        print(result.stderr, end="")
    if expected == 0:
        passed = result.returncode == 0 and result.stdout.strip() and \
            json.loads(result.stdout)["status"] == "ok"
    else:
        passed = (result.returncode == expected and result.stdout == ""
                  and diagnosis in result.stderr)
    if not passed:
        raise SystemExit(f"{label}: unexpected verification result")


def main():
    if not __debug__ or sys.flags.optimize:
        raise SystemExit("verify-regressions.py requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    scenarios = [
        ("valid-copy", lambda *_: None, 0, ""),
        ("optimized-receipt", wrong_archive_and_stage, 1,
         "verification requires Python without optimization", True),
        ("bad-archive-and-stage", wrong_archive_and_stage, 1, "source archive SHA-256 mismatch"),
        ("candidate-fixture-root", wrong_candidate_root, 1,
         "candidate manifest differs from expected fixture-root prepend"),
        ("candidate-extra-field", wrong_candidate_field, 1,
         "candidate manifest changed fields"),
        ("wrong-rejection-stage", wrong_stage, 1,
         "inventory-depth: rejection exit/code/stage mismatch"),
        ("nonempty-cli-stderr", nonempty_stderr, 1, "inventory-entries: CLI stderr must be empty"),
        ("miss-token-cache-hit-flipped", changed_stdout, 1,
         "baseline-miss: CLI publication token mismatch"),
        ("hit-token-published-flipped", changed_hit_stdout, 1,
         "baseline-hit: CLI publication token mismatch"),
        ("identity-file-digest", changed_identity, 1,
         "baseline-miss: identity file SHA-256 mismatch"),
        ("cache-success-json", changed_cache_receipt, 1,
         "baseline-miss: cached success.json mismatch"),
        ("fixture-entries-sha", wrong_fixture_sha, 1,
         "inventory-entries: fixture entries SHA-256 mismatch"),
        ("fixed-root-missing-entry", wrong_fixed_roots, 1,
         "fixed-root totals mismatch"),
        ("fixed-root-renamed-entry", wrong_fixed_root_name, 1,
         "baseline-miss: identity root 1 names differ from fixed inventory"),
        ("summary-fixed-totals", wrong_summary_fixed_totals, 1,
         "summary fixed_totals mismatch"),
        ("elapsed-zero", elapsed_zero, 1, "baseline-hit: invalid elapsed_seconds"),
        ("rejection-cache-mtime", rejection_cache_mtime, 1,
         "inventory-entries: rejection changed EXE or cache state"),
        ("protected-identity", protected_identity, 1,
         "inventory-bytes: protected embedded identity mismatch"),
        ("gate-log-marker", gate_log, 1, "gate log lacks expected pass lines: check-docs.log"),
        ("stray-evidence-file", stray_file, 1, "unexpected evidence files: ['stray.log']"),
        ("missing-indexed-artifact", missing_artifact, 1,
         "indexed artifact missing: baseline-hit.run.stdout.log"),
        ("unindexed-artifact", unindexed_artifact, 1, "artifact index set mismatch"),
        ("crlf-in-log", crlf_log, 1, "CR byte found in evidence file: inventory-depth.stdout.log"),
        ("cleanup-removed-false", cleanup_flag, 1, "cleanup flag not true: removed"),
        ("cleanup-mismatch", cleanup_mismatch, 1, "cleanup.json differs from summary cleanup"),
        ("build-log-header", build_log_header, 1, "build log header mismatch"),
        ("summary-incomplete", summary_complete, 1, "summary complete is not true"),
    ]
    temp_parent = Path("D:/Temp") if os.name == "nt" and Path("D:/Temp").is_dir() else None
    with tempfile.TemporaryDirectory(prefix="xiao-r8-win-regressions-", dir=temp_parent) as temporary:
        for scenario in scenarios:
            replay(Path(temporary), *scenario)
    print(f"\n{len(scenarios)} cases met their expected results; temporary receipts removed")


if __name__ == "__main__":
    main()
