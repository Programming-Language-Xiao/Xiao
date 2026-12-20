"""Capture the actual Bun CLI miss, hit and search-root rejection on Windows."""

import argparse
from base64 import encodebytes
import ctypes as ct
from ctypes import wintypes as wt
import gzip
import os
from pathlib import Path
import platform
import shutil
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True

from prepare import (
    BATCH, COUNTS, HEAD, HERE, INVENTORY_PATH, LLVM, MANIFEST, REPO, RUNTIME,
    RUNTIME_SHA, SOURCE, TOOLCHAIN, archive_args, build_script, candidate_bytes,
    check_checkout, check_snapshot, core_path, decode_build_log, file_sha, fixture_paths,
    git, inventory_probe as prior, lf, require, run_path, sha, unique_json, write_json,
)

CASES = {"roots-64": 64, "roots-64-hit": 64, "roots-65": 65}
SUPPORT = (".gitattributes", "prepare.py", "probe.py", "verify.py", "verify-regressions.py", "request-id.ts")
REQUEST_ENV = "XIAO_R8_WIN_ROOTS_REQUEST_ID"
PRELOAD = (HERE / "request-id.ts").relative_to(REPO).as_posix()
PRIOR_HEAD = "23fb94a53fcea5f853c281175b1baee39d0b54e9"
REFERENCE = prior.ARCHIVED_IDENTITY
INPUTS = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs"
DOMAIN = "xiao.obfuscation.v1"
FIXED_TOTALS = {"nodes": 668, "files": 665, "directories": 3, "bytes": 955_074_140, "depth": 1}
REJECTION = (2, "X11-CLI-OBF-007", "identity-resource-budget")
NOT_RUN = {
    "path-specific-windows-file-trace": "No path-specific kernel trace was collected; guard order is verified from pinned source.",
    "fla": "The actual CLI runs use -sub only.",
    "entries-depth-at-64-roots": "Only the fixed 668-node inventory and empty added roots were exercised.",
    "lookup-budget": "No lookup-count boundary or deliberate missing-library case in this batch.",
    "rss-hard-ceiling": "Working-set polling yields a lower bound.",
    "blocking-io-interruption": "No blocked filesystem syscall fixture in this batch.",
}
TRACE_EVIDENCE = {
    "mode": "pinned-source-and-cli",
    "path_trace": "not_run",
    "scope": "The SearchRoots::new length guard precedes root permission checks, canonicalization and the SDK/CRT search inventory within the core. Other CLI, toolchain or Runtime preflight I/O may occur.",
}


def request_id(run, case):
    return f"build-{str(run).rsplit('-', 1)[-1]}-{case}"


def clean_output(data):
    result = lf(data)
    result.decode("utf-8")
    return result


def capture_file(receipt, filename, data):
    require(len(data) < prior.EVIDENCE_LIMIT and b"\r" not in data, f"invalid evidence bytes: {filename}")
    (receipt / filename).write_bytes(data)


def snapshot_state(work, scratch):
    status = prior.state(work, scratch)
    exe = work / prior.OUTPUT_NAME
    cache = work / f".xiao-cache/{DOMAIN}"
    status["exe_bytes"] = exe.stat().st_size if exe.is_file() else None
    status["exe_mtime_ns"] = exe.stat().st_mtime_ns if exe.is_file() else None
    status["cache_directories"] = sorted(
        path.relative_to(cache).as_posix() for path in cache.rglob("*") if path.is_dir()
    )
    return status


class Sampler(prior.Sampler):
    """Record the full image path for each observed candidate core."""

    def __init__(self, pid):
        super().__init__(pid)
        self.query_image = prior.api(
            ct.WinDLL("kernel32", use_last_error=True), "QueryFullProcessImageNameW",
            wt.BOOL, wt.HANDLE, wt.DWORD, wt.LPWSTR, ct.POINTER(wt.DWORD),
        )

    def counters(self, pid):
        handle, row = self.processes[pid]
        if row["exe"].lower() == "xiao-core.exe" and "image" not in row:
            image = ct.create_unicode_buffer(32768)
            size = wt.DWORD(len(image))
            if self.query_image(handle, 0, image, ct.byref(size)):
                row["image"] = str(Path(image.value))
        return super().counters(pid)


def measured_cli(argv, work, env):
    with tempfile.TemporaryFile(dir=env["TEMP"]) as stdout, tempfile.TemporaryFile(dir=env["TEMP"]) as stderr:
        started = time.monotonic()
        process = subprocess.Popen(argv, cwd=work, env=env, stdout=stdout, stderr=stderr)
        sampler = None
        try:
            sampler = Sampler(process.pid)
            while process.poll() is None:
                sampler.sample()
                if time.monotonic() - started > 380:
                    raise TimeoutError(argv)
                time.sleep(prior.RSS_INTERVAL)
            elapsed = round(time.monotonic() - started, 3)
            resources = sampler.finish()
        finally:
            if process.poll() is None:
                subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True, timeout=15)
                process.wait(timeout=15)
            if sampler is not None:
                sampler.close_all()
        stdout.seek(0)
        stderr.seek(0)
        return process.returncode, elapsed, resources, clean_output(stdout.read()), clean_output(stderr.read())


def verify_pe(data):
    machine = prior.exe_machine(data)
    offset = int.from_bytes(data[60:64], "little")
    require(machine == 0x8664 and data[offset + 24:offset + 26] == b"\x0b\x02", "expected PE32+ x86_64")
    return machine


def inspect_core(core, candidate):
    data = core.read_bytes()
    require(data.count(candidate) == 1, f"{core}: embedded candidate manifest mismatch")
    return {"sha256": sha(data), "bytes": len(data), "machine": verify_pe(data), "manifest_sha256": sha(candidate)}


def inspect_fixtures(run, count):
    observed = []
    expected = fixture_paths(run.as_posix(), count)
    parent = run / "fixtures" / f"roots-{count}"
    require(sorted(path.as_posix() for path in parent.iterdir()) == expected, f"roots-{count}: fixture set differs")
    for path in expected:
        entries = prior.inventory(Path(path))
        require(entries == [], f"fixture is not an ordinary empty directory: {path}")
        observed.append({"path": path, "entries": entries})
    return observed


def fixed_inventory(manifest):
    fixed = []
    for root in manifest["link_directories"]:
        entries = prior.inventory(Path(root))
        fixed.append({"root": root, "entries": entries, "totals": prior.totals(entries)})
    return fixed


def inventory_totals(fixed):
    return {name: sum(root["totals"][name] for root in fixed)
            for name in ("nodes", "files", "directories", "bytes")} | {
        "depth": max(root["totals"]["depth"] for root in fixed),
    }


def build_log_header(build):
    return prior.canonical({"batch": BATCH, "source_head": HEAD, "build": build}) + b"\n"


def stage_builds(run, receipt, original, checkout):
    prepared = unique_json((run / "builds.json").read_bytes())
    archive = run / "source.tar"
    archive_bytes = git(REPO, *archive_args())
    require(prepared["checkout_head"] == checkout and prepared["archive_sha256"] == sha(archive_bytes)
            and archive.read_bytes() == archive_bytes, "prepared checkout or LF archive differs")
    builds = prepared["builds"]
    require([build["roots"] for build in builds] == list(COUNTS), "prepared candidate set differs")
    manifests = {}
    for build in builds:
        count = build["roots"]
        filename = f"candidate-windows-{count}.json"
        candidate = (run / filename).read_bytes()
        require(candidate == candidate_bytes(original, fixture_paths(run.as_posix(), count)),
                f"roots-{count}: candidate bytes differ")
        core = inspect_core(core_path(run, count), candidate)
        require(build["exit"] == 0 and build["core_sha256"] == core["sha256"]
                and build["core_machine"] == core["machine"] and build["core_bytes"] == core["bytes"]
                and build["manifest_sha256"] == core["manifest_sha256"], f"roots-{count}: build differs")
        command = (run / f"build-{count}.cmd").read_bytes()
        require(command == build_script(run.as_posix(), count), f"roots-{count}: build command differs")
        output = decode_build_log((run / f"core-{count}.raw.log").read_bytes())
        capture_file(receipt, filename, candidate)
        capture_file(receipt, build["build_command"], command)
        capture_file(receipt, build["log"], build_log_header(build) + output)
        manifests[count] = candidate
    require(check_snapshot(run, archive, manifests[65], original) == builds[1]["snapshot_files_checked"],
            "final snapshot does not match the archive plus roots-65 manifest")
    return builds, manifests, sha(archive_bytes)


def cli_environment(run, work, manifest):
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    overrides = {name: tools[role] for role, name in prior.TOOL_ENV.items()} | {
        "XIAO_RUNTIME_LIBRARY": str(RUNTIME),
        "XIAO_HOME": str(work / "home"),
        "TEMP": str(run / "tmp"),
        "TMP": str(run / "tmp"),
        "NO_COLOR": "1",
        "RUSTUP_TOOLCHAIN": TOOLCHAIN,
    }
    env = {key: value for key, value in os.environ.items() if not key.upper().startswith("XIAO_")}
    env.update(overrides)
    prefix = str(LLVM / "bin")
    env["PATH"] = prefix + os.pathsep + env["PATH"]
    return env, overrides | {"path_prefix": prefix}


def capture_case(case, run, receipt, work, env, overrides, bun, candidate, source_sha):
    count = CASES[case]
    core = core_path(run, count)
    exe = work / prior.OUTPUT_NAME
    scratch = run / "tmp"
    token_id = request_id(run, case)
    env_values = {"XIAO_CORE_PATH": str(core), REQUEST_ENV: token_id}
    case_env = env | env_values
    fixture_before = inspect_fixtures(run, count)
    exe_before = sha(prior.embedded(exe.read_bytes())) if exe.is_file() else None
    before = snapshot_state(work, scratch)
    core_before = inspect_core(core, candidate)
    argv = [bun, "--preload", str(REPO / PRELOAD), str(REPO / prior.CLI), *prior.BUILD_ARGS]
    exit_code, elapsed, resources, stdout, stderr = measured_cli(argv, work, case_env)
    capture_file(receipt, f"{case}.stdout.log", stdout)
    capture_file(receipt, f"{case}.stderr.log", stderr)

    fixture_after = inspect_fixtures(run, count)
    require(fixture_before == fixture_after, f"{case}: fixture directories changed")
    write_json(receipt / f"{case}.fixture.json", {
        "case": case, "root_count": count, "fixed_count": 4,
        "before": fixture_before, "after": fixture_after,
    })
    after = snapshot_state(work, scratch)
    require(core_before == inspect_core(core, candidate), f"{case}: candidate core changed")
    require({row.get("image") for row in resources["processes"] if row["exe"].lower() == "xiao-core.exe"}
            == {str(core)}, f"{case}: did not observe the expected full core image path")
    require(not stderr and len(stdout.splitlines()) == 1, f"{case}: expected one JSON line and empty stderr")
    response = unique_json(stdout)
    require(response["request_id"] == token_id and response["exit_code"] == exit_code, f"{case}: response mismatch")
    require(not before["ir_and_staging"] and not after["ir_and_staging"], f"{case}: IR/staging residue")
    require(exe.is_file(), f"{case}: output EXE missing")
    data = exe.read_bytes()
    payload = prior.embedded(data)
    identity = unique_json(payload)
    key = sha(payload)
    exe_sha = sha(data)
    require(after["exe_sha256"] == exe_sha, f"{case}: EXE changed during observation")
    require(identity["source_sha256"] == source_sha, f"{case}: unexpected source identity")
    machine = verify_pe(data)
    if case == "roots-64":
        capture_file(receipt, "artifact-64.exe.gz.b64", encodebytes(gzip.compress(data, mtime=0)))
    capture_file(receipt, f"{case}.identity.json", payload)
    execution = subprocess.run([str(exe)], cwd=work, env=case_env, capture_output=True, timeout=15)
    stdout_run = clean_output(execution.stdout)
    stderr_run = clean_output(execution.stderr)
    capture_file(receipt, f"{case}.run.stdout.log", stdout_run)
    capture_file(receipt, f"{case}.run.stderr.log", stderr_run)
    require((execution.returncode, stdout_run, stderr_run) == (0, b"1\n", b""), f"{case}: EXE execution differs")
    row = {
        "case": case, "candidate_roots": count, "candidate_core": core_before, "argv": argv, "cwd": work.as_posix(),
        "environment": overrides | env_values, "request_id": token_id, "exit": exit_code, "elapsed_seconds": elapsed,
        "resources": resources, "before": before, "after": after, "identity_sha256_before": exe_before,
        "identity_sha256": key, "exe_sha256": exe_sha, "exe_machine": machine,
        "run": {"argv": [str(exe)], "exit": execution.returncode,
                "stdout_hex": execution.stdout.hex(), "stderr_hex": execution.stderr.hex()},
    }

    if case == "roots-65":
        error = response["error"]
        code, stage = error["code"], error["phase"]
        require(response["type"] == "error" and (exit_code, code, stage) == REJECTION,
                f"{case}: rejection response differs: {response}")
        require(before == after and exe_before == key, f"{case}: rejection changed the prior EXE/cache/identity")
        row.update(status="rejected", code=code, stage=stage, cache_unchanged=True, exe_unchanged=True,
                   protected_identity_sha256=key, no_ir_or_staging=True)
    else:
        require(exit_code == 0 and response["type"] == "result", f"{case}: expected CLI success: {response}")
        token = unique_json(response["value"]["value"])
        hit = case == "roots-64-hit"
        require(token["published"] is True and token["cache_hit"] is hit and token["identity_sha256"] == key,
                f"{case}: publication token differs")
        require(identity["core_sha256"] == core_before["sha256"], f"{case}: identity core differs")
        cache = work / f".xiao-cache/{DOMAIN}" / key
        cache_payload = (cache / "success.json").read_bytes()
        require(cache_payload == prior.canonical({
            "domain": DOMAIN, "key": key, "exe_sha256": exe_sha,
            "identity": identity, "success": True, "map_sha256": None,
        }), f"{case}: cached success.json differs")
        require((cache / "artifact").read_bytes() == data, f"{case}: cached artifact bytes differ")
        capture_file(receipt, f"{case}.success.json", cache_payload)
        row.update(status="success", code=None, stage=None, cache_hit=hit)
    print(f"{case}: exit {exit_code}, {elapsed} s, {row['status']}", flush=True)
    return row


def cleanup_run(run):
    paths = {
        "fixtures": run / "fixtures", "snapshot": run / "source", "archive": run / "source.tar",
        "candidate_core_64": core_path(run, 64), "candidate_core_65": core_path(run, 65),
        "isolated_target": run / "target", "cli_work": run / "cli", "scratch": run / "tmp",
    }
    prior.remove_tree(run_path(run))
    return {
        "run_dir": run.as_posix(),
        "removed": not run.exists(),
        "paths": {name: {"path": path.as_posix(), "removed": not path.exists()} for name, path in paths.items()},
        "leftovers": sorted(path.name for path in run.iterdir()) if run.exists() else [],
        "shared_target": None,
    }


def capture(run, receipt):
    checkout = check_checkout()
    original = git(REPO, "show", f"{HEAD}:{MANIFEST}")
    manifest = unique_json(original)
    source = git(REPO, "show", f"{HEAD}:{SOURCE}")
    source_sha = sha(source)
    materials = prior.materials_sha256(manifest)
    require(file_sha(RUNTIME) == RUNTIME_SHA, "runtime differs")
    builds, candidates, archive_sha = stage_builds(run, receipt, original, checkout)
    fixed = fixed_inventory(manifest)
    require(inventory_totals(fixed) == FIXED_TOTALS, "fixed root inventory drift")
    write_json(receipt / "fixed-roots.json", fixed)

    work = run / "cli"
    work.mkdir()
    (work / "home").mkdir()
    (work / Path(SOURCE).name).write_bytes(source)
    env, overrides = cli_environment(run, work, manifest)
    bun = shutil.which("bun")
    require(bun is not None, "bun not found")
    bun_version = subprocess.check_output([bun, "--version"], env=env, timeout=15).decode().strip()
    warmup = prior.warmup_tools(env, run / "tmp", manifest)
    records = []
    for case, count in CASES.items():
        records.append(capture_case(case, run, receipt, work, env, overrides, bun, candidates[count], source_sha))
    miss, hit, reject = records
    require(miss["after"] == hit["before"] and hit["after"] == reject["before"] == reject["after"],
            "case state chain differs")
    require(miss["after"]["cache_files"] == hit["after"]["cache_files"]
            and miss["exe_sha256"] == hit["exe_sha256"] == reject["exe_sha256"]
            and miss["identity_sha256"] == hit["identity_sha256"] == reject["identity_sha256"],
            "cache hit or rejection changed artifact content")
    require(fixed_inventory(manifest) == fixed and prior.materials_sha256(manifest) == materials,
            "fixed inventory or materials changed during capture")
    require(file_sha(RUNTIME) == RUNTIME_SHA and check_checkout() == checkout, "capture inputs changed")

    archived = git(REPO, "show", f"{PRIOR_HEAD}:{REFERENCE}")
    inputs = git(REPO, "show", f"{HEAD}:{INPUTS}")
    return {
        "schema_version": 2, "batch": BATCH, "complete": True, "head": HEAD, "checkout_head": checkout,
        "branch": git(REPO, "branch", "--show-current").decode().strip(), "checkout_path": REPO.as_posix(),
        "platform": platform.platform(), "platform_family": "windows-x86_64", "python": platform.python_version(),
        "bun_path": bun, "bun": bun_version, "run_dir": run.as_posix(),
        "archive": {"argv": archive_args(), "sha256": archive_sha, "line_endings": "LF"},
        "original_manifest_sha256": sha(original),
        "worktree_manifest_sha256": file_sha(REPO / MANIFEST),
        "fixed_totals": FIXED_TOTALS, "materials_sha256": materials, "fixed_inputs_unchanged": True,
        "source_path": SOURCE, "source_sha256": source_sha, "runtime_path": str(RUNTIME), "runtime_sha256": RUNTIME_SHA,
        "inventory_probe_sha256": file_sha(REPO / INVENTORY_PATH / "probe.py"),
        "historical_identity": {"path": REFERENCE, "commit": PRIOR_HEAD, "sha256": sha(archived)},
        "limits": prior.LIMITS, "budget_policy": prior.BUDGET_POLICY, "builds": builds, "records": records,
        "warmup": warmup, "guard": TRACE_EVIDENCE | {"source": INPUTS, "source_sha256": sha(inputs)},
        "not_run": NOT_RUN,
    }


def run_probe(run, receipt):
    require(receipt != run and run not in receipt.parents, "receipt must be outside the isolated run directory")
    require(run.is_dir(), "run directory missing")
    empty_receipt = receipt.is_dir() and not any(receipt.iterdir())
    summary = None
    try:
        require(empty_receipt, f"receipt must exist and be empty: {receipt}")
        summary = capture(run, receipt)
    finally:
        cleanup = cleanup_run(run)
        if empty_receipt:
            write_json(receipt / "cleanup.json", cleanup)
    require(cleanup["removed"] and not cleanup["leftovers"] and all(row["removed"] for row in cleanup["paths"].values()),
            "run cleanup incomplete")
    summary["cleanup"] = cleanup
    summary["artifacts"] = {path.name: file_sha(path) for path in sorted(receipt.iterdir())}
    summary["supporting_artifacts"] = {}
    for name in SUPPORT:
        raw = (HERE / name).read_bytes()
        capture_file(receipt, name, raw)
        summary["supporting_artifacts"][name] = sha(raw)
    write_json(receipt / "summary.json", summary)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", required=True, type=Path)
    parser.add_argument("--receipt", required=True, type=Path)
    args = parser.parse_args()
    require(__debug__, "probe.py requires Python without optimization")
    require(os.name == "nt" and platform.machine().upper() == "AMD64", "Windows x64 required")
    run_probe(run_path(args.run_dir), args.receipt.resolve())


if __name__ == "__main__":
    main()
