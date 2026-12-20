"""Replay receipt counterexamples through REVIEW-19 in temporary copies."""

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
from uuid import uuid4

sys.dont_write_bytecode = True

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
EVIDENCE_HEAD = "d9ef20cb9f247f40165d615f0a172bb1bb79af4c"
CHANGED_INPUT_HEAD = "2e620d96eda67ad84ffadf9f42f412ade4ad9a1c"


def save_json(path, value):
    path.write_bytes((json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))


def reindex(receipt, summary, name):
    summary["artifacts"][name] = hashlib.sha256((receipt / name).read_bytes()).hexdigest()


def replace_once(path, before, after):
    original = path.read_bytes()
    if original.count(before) != 1:
        raise RuntimeError(f"expected one mutation location in {path.name}")
    path.write_bytes(original.replace(before, after, 1))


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


def change_candidate_bytes(receipt, summary, before, after):
    name = "candidate-windows.json"
    replace_once(receipt / name, before, after)
    reindex(receipt, summary, name)
    value = summary["artifacts"][name]
    summary["candidate_manifest_sha256"] = value
    summary["snapshot"].update(candidate_manifest_raw_sha256=value, candidate_manifest_lf_sha256=value)


def wrong_build_command(receipt, summary, _):
    name = "build-command.txt"
    replace_once(receipt / name, b"--bin xiao-core -j 2", b"--bin other-core -j 8")
    reindex(receipt, summary, name)


def wrong_build_vctools(receipt, summary, _):
    name = "windows-core-build.log"
    replace_once(receipt / name, b"VCToolsVersion=14.52.37025\n", b"VCToolsVersion=99.00.00000\n")
    reindex(receipt, summary, name)


def wrong_fixed_directories(receipt, summary, _):
    name = "fixed-roots.json"
    path = receipt / name
    fixed = json.loads(path.read_bytes())
    directories = [entry for entry in fixed[0]["entries"] if entry["bytes"] is None]
    if len(directories) != 3:
        raise RuntimeError("expected three MSVC directories")
    for entry in directories:
        entry["name"] = "renamed-" + entry["name"]
    fixed[0]["entries"].sort(key=lambda entry: entry["name"])
    save_json(path, fixed)
    reindex(receipt, summary, name)


def wrong_cache_length(_, __, rows):
    for case, row in rows.items():
        if case != "entries-depth-admit":
            for state in ("before", "after"):
                for name, metadata in row[state]["cache_files"].items():
                    if name.endswith("/success.json"):
                        metadata["bytes"] = 1


def stray_rejected_identity(receipt, _, __):
    shutil.copyfile(receipt / "baseline-miss.identity.json", receipt / "inventory-bytes.identity.json")


def wrong_receipt_script(receipt, summary, _):
    name = "prepare.py"
    path = receipt / name
    path.write_bytes(path.read_bytes() + b"\n# changed receipt copy\n")
    summary["supporting_artifacts"][name] = hashlib.sha256(path.read_bytes()).hexdigest()


def wrong_archived_regression_log(receipt, summary, _):
    name = "verify-regressions-windows.log"
    path = receipt / name
    path.write_bytes(b"regressions failed\n")
    summary["supporting_artifacts"][name] = hashlib.sha256(path.read_bytes()).hexdigest()


def swapped_cli_stdout(receipt, summary, _):
    entries, sizes = "inventory-entries.stdout.log", "inventory-bytes.stdout.log"
    a, b = (receipt / entries).read_bytes(), (receipt / sizes).read_bytes()
    (receipt / entries).write_bytes(b)
    (receipt / sizes).write_bytes(a)
    reindex(receipt, summary, entries)
    reindex(receipt, summary, sizes)


def extra_exe_argument(_, __, rows):
    rows["baseline-hit"]["run"]["argv"].append("--unexpected")


def published_rejection(receipt, summary, _):
    name = "inventory-bytes.stdout.log"
    replace_once(receipt / name, b'"report":null', b'"report":{"published":true}')
    reindex(receipt, summary, name)


def wrong_disk_manifest_hash(_, summary, __):
    summary["snapshot"]["original_manifest_disk_sha256"] = "0" * 64


def wrong_cleanup_path(receipt, summary, _):
    summary["cleanup"]["snapshot"] = summary["run_dir"] + "/wrong-source"
    save_json(receipt / "cleanup.json", summary["cleanup"])
    reindex(receipt, summary, "cleanup.json")


def missing_bun_process(_, __, rows):
    resource = rows["baseline-miss"]["resources"]
    resource["processes"] = [proc for proc in resource["processes"] if proc["pid"] != resource["bun_pid"]]


def changed_process_sample(_, __, rows):
    rows["baseline-miss"]["resources"]["processes"][0]["read_operations"] += 1


def outside_candidate(receipt, summary, rows, *, absolute):
    name = "candidate-windows.json"
    original = receipt / name
    outside = receipt.parent / (receipt.name + "-external")
    outside.mkdir()
    correct = outside / name
    shutil.copyfile(original, correct)
    original.write_bytes(original.read_bytes() + b"\n")
    reindex(receipt, summary, name)
    summary["candidate_manifest"] = str(correct) if absolute else f"../{outside.name}/{name}"


def rewritten_fix16_logs(receipt, summary, _):
    from verify import FIX16_LOGS

    for name in FIX16_LOGS:
        data = b"validation failed\n"
        (receipt / name).write_bytes(data)
        summary["supporting_artifacts"][name] = hashlib.sha256(data).hexdigest()


def remove_supporting_files(receipt, summary, names):
    for name in names:
        (receipt / name).unlink()
        del summary["supporting_artifacts"][name]


def removed_fix16_logs(receipt, summary, _):
    from verify import FIX16_LOGS

    remove_supporting_files(receipt, summary, FIX16_LOGS)


def removed_fix17_logs(receipt, summary, _):
    from verify import FIX17_LOGS

    remove_supporting_files(receipt, summary, FIX17_LOGS)


def rewrite_supporting_file(receipt, summary, name):
    data = (receipt / name).read_bytes() + b"\n# validation failed\n"
    (receipt / name).write_bytes(data)
    summary["supporting_artifacts"][name] = hashlib.sha256(data).hexdigest()


def rewrite_fix17_log(receipt, summary, name):
    data = b"validation failed\n"
    (receipt / name).write_bytes(data)
    summary["supporting_artifacts"][name] = hashlib.sha256(data).hexdigest()


def synthetic_fresh_receipt(receipt, summary, rows):
    """Exercise format 2 against a temporary copy without claiming a new CLI run."""
    from probe import RECEIPT_SCRIPTS, REQUEST_ID_ENV, REQUEST_PRELOAD, case_request_id

    old_name = summary["run_dir"].rsplit("/", 1)[1]
    new_name = f"xiao-r8-win-inventory-{uuid4().hex[:8]}"
    updated = json.loads(json.dumps(summary).replace(old_name, new_name))
    summary.update(updated, schema_version=2, checkout_head=EVIDENCE_HEAD)
    for name in ("candidate-windows.json", "build-command.txt", "windows-core-build.log", "cleanup.json"):
        path = receipt / name
        original = path.read_bytes()
        changed = original.replace(old_name.encode(), new_name.encode())
        if changed == original:
            raise RuntimeError(f"no capture path in {name}")
        path.write_bytes(changed)
        reindex(receipt, summary, name)
    digest = summary["artifacts"]["candidate-windows.json"]
    summary["candidate_manifest_sha256"] = digest
    summary["snapshot"].update(candidate_manifest_raw_sha256=digest, candidate_manifest_lf_sha256=digest)
    for name in set(summary["supporting_artifacts"]) - set(RECEIPT_SCRIPTS):
        (receipt / name).unlink()
        del summary["supporting_artifacts"][name]
    summary["scripts"] = {name: summary["supporting_artifacts"][name] for name in ("probe.py", "prepare.py")}
    rows.update((row["case"], row) for row in summary["records"])
    for case, row in rows.items():
        name = f"{case}.stdout.log"
        response = json.loads((receipt / name).read_bytes())
        request_id = case_request_id(summary["run_dir"], case)
        replace_once(receipt / name, response["request_id"].encode(), request_id.encode())
        reindex(receipt, summary, name)
        row["argv"][1:1] = ["--preload", summary["checkout_path"] + "/" + REQUEST_PRELOAD]
        row["request_id"] = request_id
        row["environment"][REQUEST_ID_ENV] = request_id
        row["resources"]["process_count"] = len(row["resources"]["processes"])


def swapped_fresh_stdout(receipt, summary, rows):
    synthetic_fresh_receipt(receipt, summary, rows)
    swapped_cli_stdout(receipt, summary, rows)


def swapped_fresh_stdout_and_id(receipt, summary, rows):
    swapped_fresh_stdout(receipt, summary, rows)
    entries, sizes = rows["inventory-entries"], rows["inventory-bytes"]
    entries["request_id"], sizes["request_id"] = sizes["request_id"], entries["request_id"]


def replaced_historical_manifest_digest(_, summary, __):
    snapshot = summary["snapshot"]
    snapshot["original_manifest_disk_sha256"] = snapshot["original_manifest_sha256"]


def replay(base, label, mutate, expected, diagnosis="", optimize=False, *, verifier=HERE / "verify.py"):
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
               str(verifier), "--receipt", str(receipt)]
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


def check_clean_lf_checkout(base):
    from probe import MANIFEST, PRODUCTION_INPUTS, check_checkout, git

    checkout = base / "lf-checkout"
    git(REPO, "clone", "--quiet", "--shared", "--no-checkout", "--", str(REPO), str(checkout))
    git(checkout, "config", "core.autocrlf", "false")
    git(checkout, "config", "core.eol", "lf")
    evidence = HERE.relative_to(REPO)
    patterns = ["/" + path for path in PRODUCTION_INPUTS]
    git(checkout, "sparse-checkout", "set", "--no-cone", "--", *patterns, "/" + evidence.as_posix())
    git(checkout, "checkout", "--quiet", "--detach", EVIDENCE_HEAD)
    if git(checkout, "status", "--short") or b"\r" in (checkout / MANIFEST).read_bytes():
        raise RuntimeError("expected a clean checkout with an LF manifest")
    if check_checkout(checkout) != EVIDENCE_HEAD:
        raise RuntimeError("prepare/probe input guard rejected the released evidence commit")
    print("\nC61-probe-checkout-guard\naccepted clean LF evidence checkout " + EVIDENCE_HEAD, flush=True)
    script_dir = checkout / evidence
    from probe import RECEIPT_SCRIPTS

    for name in RECEIPT_SCRIPTS:
        shutil.copyfile(HERE / name, script_dir / name)
    replay(base, "C61-equivalent-clean-lf-checkout",
           lambda _, s, __: s.update(checkout_head=EVIDENCE_HEAD), 0, verifier=script_dir / "verify.py")
    check_fresh_checkout_scripts(base, checkout, script_dir)


def check_fresh_checkout_scripts(base, checkout, script_dir):
    from probe import check_checkout

    verifier = script_dir / "verify.py"
    replay(base, "C67-original-format2-trusted-checkout", synthetic_fresh_receipt, 0, verifier=verifier)

    def matching_script(receipt, summary, rows):
        synthetic_fresh_receipt(receipt, summary, rows)
        shutil.copyfile(trusted_script, receipt / name)
        digest = hashlib.sha256(trusted_script.read_bytes()).hexdigest()
        summary["supporting_artifacts"][name] = digest
        if name in summary["scripts"]:
            summary["scripts"][name] = digest

    def stale_digest(receipt, summary, rows):
        synthetic_fresh_receipt(receipt, summary, rows)
        # Keep the receipt's original digest while making its bytes match the checkout.
        shutil.copyfile(trusted_script, receipt / name)

    def historical_copy(receipt, summary, rows):
        shutil.copyfile(trusted_script, receipt / name)
        summary["supporting_artifacts"][name] = hashlib.sha256(trusted_script.read_bytes()).hexdigest()

    for name, historical_error in (
        ("prepare.py", "supporting file differs from 497c232c: prepare.py"),
        ("verify-regressions.py", "pinned supporting file SHA-256 mismatch: verify-regressions.py"),
    ):
        trusted_script = script_dir / name
        original = trusted_script.read_bytes()
        trusted_script.write_bytes(original + b"\n# REVIEW-19 trusted checkout consistency control\n")
        try:
            if check_checkout(checkout) != EVIDENCE_HEAD:
                raise RuntimeError(f"input guard rejected trusted checkout change: {name}")
            print(f"\nC67-input-guard-{name}\naccepted trusted checkout script change", flush=True)
            replay(base, f"C67-consistent-format2-{name}", matching_script, 0, verifier=verifier)
            replay(base, f"C67-checkout-mismatch-{name}", synthetic_fresh_receipt, 1,
                   f"receipt script SHA-256 mismatch: {name}", verifier=verifier)
            replay(base, f"C67-digest-mismatch-{name}", stale_digest, 1,
                   f"receipt script SHA-256 mismatch: {name}", verifier=verifier)
            replay(base, f"C67-format1-still-pinned-{name}", historical_copy, 1,
                   historical_error, verifier=verifier)
        finally:
            trusted_script.write_bytes(original)


def check_preflight_cleanup(base):
    label = "C62-probe-preflight-cleanup"
    run = (Path("D:/Temp") if os.name == "nt" else base) / f"xiao-r8-win-inventory-{uuid4().hex[:8]}"
    run = run.resolve()
    if run.parent != (Path("D:/Temp") if os.name == "nt" else base).resolve():
        raise RuntimeError(f"unexpected cleanup test root: {run}")
    run.mkdir()
    receipt = base / label
    receipt.mkdir()
    marker = receipt / "keep.txt"
    marker.write_bytes(b"preexisting receipt\n")
    if os.name == "nt":
        command = [sys.executable, "-B", str(HERE / "probe.py"), "--run-dir", str(run), "--receipt", str(receipt)]
    else:
        code = ("from pathlib import Path; import sys; from probe import run_probe; "
                "run_probe(Path(sys.argv[1]), Path(sys.argv[2]))")
        command = [sys.executable, "-B", "-c", code, str(run), str(receipt)]
    quote = subprocess.list2cmdline if os.name == "nt" else shlex.join
    print(f"\n{label}\n+ {quote(command)}", flush=True)
    try:
        result = subprocess.run(command, capture_output=True, text=True, encoding="utf-8", cwd=HERE, timeout=60)
        print(f"exit={result.returncode}")
        if (result.returncode != 1 or "receipt directory must exist and be empty" not in result.stderr
                or run.exists() or list(receipt.iterdir()) != [marker] or marker.read_bytes() != b"preexisting receipt\n"):
            raise RuntimeError(f"preflight did not reject and clean up the test run: {result.stderr}")
        print("preflight rejected the existing receipt; run_dir_absent=true; receipt intact")
    finally:
        if run.exists():
            shutil.rmtree(run)


def main():
    if not __debug__ or sys.flags.optimize:
        raise SystemExit("verify-regressions.py requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.parse_args()
    from verify import FIX17_LOGS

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
        ("C55-duplicate-link-directories",
         lambda r, s, _: change_candidate_bytes(r, s, b'  "link_directories": [\n',
                                                b'  "link_directories": [],\n  "link_directories": [\n'),
         1, "duplicate JSON key: link_directories"),
        ("C55-noncanonical-candidate-bytes",
         lambda r, s, _: change_candidate_bytes(r, s, b'  "link_directories": [\n',
                                                b'  "link_directories":  [\n'),
         1, "candidate manifest bytes differ"),
        ("C56-build-target-and-jobs", wrong_build_command, 1, "build-command.txt differs"),
        ("C56-raw-build-vctools", wrong_build_vctools, 1, "build output VCToolsVersion= mismatch"),
        ("C57-renamed-msvc-directories", wrong_fixed_directories, 1, "fixed-root missing parent directory"),
        ("C58-cache-receipt-one-byte", wrong_cache_length, 1, "cache success.json byte length mismatch"),
        ("C59-unindexed-rejection-identity", stray_rejected_identity, 1, "unexpected evidence files"),
        ("C59-modified-prepare-copy", wrong_receipt_script, 1, "receipt script SHA-256 mismatch: prepare.py"),
        ("C59-failed-archived-regression-log", wrong_archived_regression_log, 1, "archived validation log differs"),
        ("C60-swapped-cli-stdout", swapped_cli_stdout, 1, "CLI stdout differs from the archived request"),
        ("C60-swapped-fresh-cli-stdout", swapped_fresh_stdout, 1, "CLI response does not match the recorded request"),
        ("C60-extra-exe-argument", extra_exe_argument, 1, "executable run record mismatch"),
        ("C60-published-rejection", published_rejection, 1, "inventory-bytes: error response mismatch"),
        ("C61-checkout-production-diff", lambda _, s, __: s.update(checkout_head=CHANGED_INPUT_HEAD), 1,
         "differs in production inputs"),
        ("C61-invalid-historical-disk-manifest-hash", wrong_disk_manifest_hash, 1,
         "original manifest disk SHA-256 mismatch"),
        ("C61-synthetic-fresh-receipt", synthetic_fresh_receipt, 0),
        ("C62-wrong-cleanup-snapshot", wrong_cleanup_path, 1, "cleanup path snapshot mismatch"),
        ("C63-missing-bun-pid", missing_bun_process, 1, "Bun PID is missing"),
        ("C63-modified-process-sample", changed_process_sample, 1, "sampled process evidence differs"),
        ("C63-empty-not-run", lambda _, s, __: s.update(not_run={}), 1, "summary not_run keys or explanations mismatch"),
        ("C55-absolute-external-candidate", lambda r, s, rows: outside_candidate(r, s, rows, absolute=True),
         1, "candidate manifest must name candidate-windows.json inside the receipt"),
        ("C55-parent-external-candidate", lambda r, s, rows: outside_candidate(r, s, rows, absolute=False),
         1, "candidate manifest must name candidate-windows.json inside the receipt"),
        ("C59-rewritten-fix16-logs-with-new-digests", rewritten_fix16_logs, 1, "FIX16 log differs from a0a101b4"),
        ("C59-removed-fix16-logs-and-digests", removed_fix16_logs, 1, "archived supporting artifacts index set mismatch"),
        ("C59-removed-one-fix16-log-and-digest",
         lambda r, s, _: remove_supporting_files(r, s, ("verify-fix16-gates.log",)),
         1, "archived supporting artifacts index set mismatch"),
        ("C59-removed-fix17-logs-and-digests", removed_fix17_logs, 1, "archived supporting artifacts index set mismatch"),
        ("C59-removed-supporting-doc-and-digest", lambda r, s, _: remove_supporting_files(r, s, ("commands.md",)),
         1, "archived supporting artifacts index set mismatch"),
        ("C60-swapped-fresh-stdout-and-request-ids", swapped_fresh_stdout_and_id,
         1, "inventory-entries: CLI response does not match the recorded request for this case"),
        ("C61-historical-disk-manifest-sha-replaced-with-lf", replaced_historical_manifest_digest,
         1, "historical manifest disk SHA-256 differs from the archived receipt"),
        ("C65-removed-one-fix17-log-and-digest",
         lambda r, s, _: remove_supporting_files(r, s, ("verify-fix17-wsl.log",)),
         1, "archived supporting artifacts index set mismatch"),
    ]
    scenarios.extend(
        (f"C65-reindexed-{name}", lambda r, s, _, log=name: rewrite_fix17_log(r, s, log),
         1, f"FIX17 log differs from 497c232c: {name}")
        for name in sorted(FIX17_LOGS)
    )
    scenarios.extend(
        (f"C65-reindexed-{name}", lambda r, s, _, file=name: rewrite_supporting_file(r, s, file),
         1, f"{'receipt script' if name == 'verify.py' else 'pinned supporting file'} SHA-256 mismatch: {name}")
        for name in ("README.md", "commands.md", "verify.py")
    )
    temp_parent = Path("D:/Temp") if os.name == "nt" and Path("D:/Temp").is_dir() else None
    with tempfile.TemporaryDirectory(prefix="xiao-r8-win-regressions-", dir=temp_parent) as temporary:
        base = Path(temporary).resolve()
        for scenario in scenarios:
            replay(base, *scenario)
        check_clean_lf_checkout(base)
        check_preflight_cleanup(base)
    print(f"\n{len(scenarios) + 11} cases met their expected results; temporary receipts removed")


if __name__ == "__main__":
    main()
