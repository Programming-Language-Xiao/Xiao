"""Exercise the macOS R8 roots contract without building or running a macOS CLI."""

import importlib.util
import json
import os
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path, PurePosixPath
from unittest.mock import patch

sys.dont_write_bytecode = True

import yaml

from finalize import collect
from roots_contract import (ARCHIVE_FILES, ASSETS, BATCH, CANDIDATE_LOG, CANDIDATES, CASES,
                            CONTEXT_ENV, CORE_BUILD_PREFIX, CORE_LOGS, DENIED, DOMAIN, FILE_LIMIT,
                            FIXED, HEAD, HERE, LOG_LIMIT, ORDER, PRELOAD, PROFILES, PUSH_BRANCH, RECIPE,
                            REPO, REPOSITORY, ROOT_PREFIX, RSS_INTERVAL, RUNTIME, SCHEMA, SOURCE,
                            STEPS, TRUSTED_FIELDS, WORKFLOW, candidate, cli_argv, common_overrides, core_path,
                            core_record, fingerprint, fixture_paths, inventory, json_bytes, load,
                            parse_json, progress, request_id, require, require_lf,
                            require_unoptimized, sha, sha_bytes, write)

STEP_RUNS = {
    "initialize": "441312e90451941cf4470322ec3e744cea71aa6faba79c7a92b4a1e82820f0b3",
    "snapshot": "e9feee67e56a374265a3e92e0f15d23d1e95f513639367a94bf8945def2927f8",
    "prepare": "23c8c2b035e4ba6cd8995d3a0af09ad7c35d240355af603d7dca8781070d071d",
    "build": "0c5103f099b4bed58f25ec203ce740e0daeceaa0a37ca4598bd76ab0792045b6",
    "probe": "776caf36db33751f4c9762799388ec234f3090f60a308614dea772d2a42d0887",
    "cleanup": "26c4d47b77390f0778a02bf66f352aff4838d52a3a9e1a5c2bde466220a5c04d",
    "verify": "848afcf8f11bfbdb40d02ca9608d06b6193ed4aa6ec3f5b2c57e8527fbe8c7d7",
    "finalize": "d83de5b38443e609b86aba85c0359a61be2d9ea4db2c80cb0b1fcec20574863f",
}
PUSH = {"branches": [PUSH_BRANCH], "paths": [WORKFLOW, *(f"{ASSETS}/{name}" for name in (
    "prepare-macos-roots.py", "probe-macos-roots.py", "verify-macos-roots.py",
    "roots_contract.py", "finalize.py", PRELOAD))]}
MAC_ROOT = PurePosixPath(f"/Users/runner/work/_temp/{ROOT_PREFIX}90001-1.AbCd00")
MACHO = bytes.fromhex("cffaedfe0c0000010000000002000000") + bytes(16)


def script(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def reject(action, expected):
    try:
        action()
    except ValueError as error:
        require(expected in str(error), f"expected {expected!r}, got {error}")
    else:
        raise ValueError(f"accepted counterexample: {expected}")


def run(argv, **kwargs):
    return subprocess.run(argv, capture_output=True, timeout=120, **kwargs)


def accepted(result):
    require(result.returncode == 0, f"expected exit 0: {result.args}\n{result.stderr!r}")
    return result


def refused(result, needle):
    require(result.returncode != 0 and needle.encode() in result.stderr,
            f"expected failure {needle!r}: {result.args}\n{result.stderr!r}")


def workflow_yaml(text):
    class UniqueLoader(yaml.BaseLoader):
        def construct_mapping(self, node, deep=False):
            result = {}
            for key_node, value_node in node.value:
                key = self.construct_object(key_node, deep=True)
                require(key not in result, f"duplicate workflow key: {key}")
                result[key] = self.construct_object(value_node, deep=True)
            return result

    return yaml.load(text, Loader=UniqueLoader)


def check_workflow(text):
    workflow = workflow_yaml(text)
    require(workflow["on"] in ({"workflow_dispatch": "", "push": PUSH}, {"workflow_dispatch": ""}),
            "workflow triggers")
    require(set(workflow) == {"on", "jobs", "name", "permissions", "concurrency"}
            and workflow["name"] == "OLLVM 23 macOS arm64 R8 search roots probe"
            and workflow["permissions"] == {"contents": "read"}
            and workflow["concurrency"] == {"group": "ollvm-macos-r8-roots-${{ github.ref }}",
                                             "cancel-in-progress": "false"}, "workflow settings")
    require(set(workflow["jobs"]) == {"macos-r8-roots-arm64"}, "workflow jobs")
    job = workflow["jobs"]["macos-r8-roots-arm64"]
    require(set(job) == {"runs-on", "timeout-minutes", "env", "steps"}
            and job["runs-on"] == "macos-15" and job["timeout-minutes"] == "120"
            and job["env"] == {"CARGO_BUILD_JOBS": "2", "CARGO_INCREMENTAL": "0",
                               "PYTHONDONTWRITEBYTECODE": "1", "R8_SCRIPTS": ASSETS}, "runner settings")

    steps = job["steps"]
    actions = {
        0: {"uses": "actions/checkout@v7", "with": {"fetch-depth": "1", "persist-credentials": "true"}},
        2: {"uses": "dtolnay/rust-toolchain@1.96.0"},
        3: {"uses": "oven-sh/setup-bun@v2", "with": {"bun-version": "1.4.5"}},
        11: {"uses": "actions/upload-artifact@v6", "if": "${{ always() && steps.finalize.outputs.ready == 'true' }}",
             "with": {"name": "ollvm-macos-r8-roots-${{ github.run_id }}-${{ github.run_attempt }}",
                      "path": "${{ env.R8_ROOT }}/upload", "if-no-files-found": "error", "retention-days": "30"}},
    }
    require(len(steps) == len(actions) + len(STEP_RUNS), "workflow step count")
    for index, expected in actions.items():
        require(steps[index] == expected, f"workflow action: {expected['uses']}")
    timeouts = dict(zip((*STEPS, "finalize"), ("5", "32", "40", "25", "3", "3", "3"), strict=True))
    scripts = [step for index, step in enumerate(steps) if index not in actions]
    for step, (phase, digest) in zip(scripts, STEP_RUNS.items(), strict=True):
        contract = {"id": phase, "shell": "bash"}
        if phase in timeouts:
            contract["timeout-minutes"] = timeouts[phase]
        if phase in ("cleanup", "finalize"):
            contract["if"] = "${{ always() && env.R8_ROOT != '' }}"
        if phase == "finalize":
            contract["env"] = {f"{key.upper()}_OUTCOME": "${{ steps." + key + ".outcome }}" for key in STEPS}
        require({key: value for key, value in step.items() if key not in ("name", "run")} == contract
                and isinstance(step.get("name"), str), f"{phase}: workflow step metadata")
        require(sha_bytes(step["run"].encode()) == digest, f"{phase}: workflow shell commands")
    return scripts


def check_workflow_cases():
    data = (REPO / WORKFLOW).read_bytes()
    require_lf(data, WORKFLOW)
    text = data.decode("utf-8")
    for step in check_workflow(text):
        accepted(run(["bash", "-n"], input=step["run"].encode()))
    for original, replacement, expected in (
        (f"      - {PUSH_BRANCH}\n", "      - main\n", "workflow triggers"),
        ("    paths:\n", "    paths:\n      - '**'\n", "workflow triggers"),
        ("  workflow_dispatch:\n", "", "workflow triggers"),
        ("runs-on: macos-15", "runs-on: macos-15-intel", "runner settings"),
        ("timeout-minutes: 120", "timeout-minutes: 119", "runner settings"),
        ("  contents: read", "  contents: write", "workflow settings"),
        ("  contents: read", "  contents: read\n  contents: read", "duplicate workflow key"),
        ("actions/upload-artifact@v6", "actions/upload-artifact@v5", "workflow action"),
        ("${{ env.R8_ROOT }}/upload", "${{ env.R8_ROOT }}/receipt", "workflow action"),
        ("always() && steps.finalize.outputs.ready == 'true'", "success()", "workflow action"),
        ('      R8_SCRIPTS: ' + ASSETS, '      R8_SCRIPTS: .', "runner settings"),
        ('            --output "$receipt/verification.json"', '            --output "$receipt/wrong.json"',
         "verify: workflow shell commands"),
    ):
        if expected == "workflow triggers" and "push" not in workflow_yaml(text)["on"]:
            if original != "  workflow_dispatch:\n":
                continue
        require(original in text, f"missing workflow mutation target: {original!r}")
        reject(lambda: check_workflow(text.replace(original, replacement, 1)), expected)
    on = workflow_yaml(text)["on"]
    if "push" in on:
        dispatch = text[:text.index("  # Remove the push")] + text[text.index("\npermissions:"):]
        check_workflow(dispatch)


def ci_context(event="push", branch=PUSH_BRANCH):
    ref = "refs/heads/" + branch
    return {"sha": "12" * 20, "ref": ref, "event": event, "repository": REPOSITORY,
            "run_id": "90001", "run_attempt": "1", "workflow_ref": f"{REPOSITORY}/{WORKFLOW}@{ref}",
            "workflow_sha": "12" * 20, "runner": {"os": "macOS", "arch": "ARM64"}}


def env_for(ci, **outcomes):
    return {CONTEXT_ENV[key]: ci[key] for key in CONTEXT_ENV} | {
        "RUNNER_OS": ci["runner"]["os"], "RUNNER_ARCH": ci["runner"]["arch"],
        **{f"{step.upper()}_OUTCOME": outcomes.get(step, "success") for step in STEPS}}


def archive_verify(verify, bundle, ci=ci_context()):
    return verify.verify_archive(bundle, REPO, sha(bundle / "index.json"), {key: ci[key] for key in TRUSTED_FIELDS})


def replace(path, old, new):
    data = path.read_bytes()
    require(old in data, f"missing test input: {path.name}: {old!r}")
    path.write_bytes(data.replace(old, new, 1))


def edit(path, change):
    data = load(path)
    change(data)
    write(path, data)


def break_archive(bundle, name, change):
    edit(bundle / name, change)
    edit(bundle / "index.json", lambda index: index.update({name: fingerprint((bundle / name).read_bytes())}))


def fixture(root, verifier):
    # Read the pinned historical material shapes and SDK inventory from Git.
    # The new summary, logs, metadata and Mach-O bytes below are synthetic.
    old = HERE.with_name("r8-macos-inventory").relative_to(REPO).as_posix() + "/macos-v1"

    def prior(name):
        return inventory.git_blob(REPO, f"{old}/{name}", HEAD)

    receipt = root / "receipt"
    (receipt / "setup").mkdir(parents=True)
    (receipt / "cases").mkdir()
    work = MAC_ROOT / "work"
    old_work = parse_json(prior("summary.json"))["work"]

    def translated(name):
        return prior(name).replace(str(PurePosixPath(old_work).parent).encode(), str(MAC_ROOT).encode())

    _, source, guard = verifier.pinned_source(REPO)
    write(receipt / SOURCE, source)
    write(receipt / ORDER, guard)
    (receipt / "setup/snapshot.log").write_bytes(b"Extracted pinned snapshot\n")
    for name in (FIXED, "setup/host.json", "setup/linker-identity.json", "setup/source-identity.json",
                 "setup/fixed-runtime-formula-closure.json", "setup/brew-dependency-scope.json",
                 "setup/prepare.log", "setup/bun-install.log", "setup/runtime-build.log"):
        (receipt / name).write_bytes(translated(name))
    fixed = load(receipt / FIXED)
    fixed_digest = sha(receipt / FIXED)
    edit(receipt / "setup/host.json", lambda host: host.update(manifest_sha256=fixed_digest))
    rustc = (f"{verifier.checks.RUSTC_VERSION}\nbinary: rustc\ncommit-hash: {verifier.checks.RUSTC_COMMIT}\n"
             "commit-date: 2026-05-25\nhost: aarch64-apple-darwin\nrelease: 1.96.0\nLLVM version: 22.1.2\n")
    (receipt / "setup/tools.txt").write_bytes(prior("setup/tools.txt").replace(
        (verifier.checks.RUSTC_VERSION + "\n").encode(), rustc.encode()))

    manifests = {profile: json_bytes(candidate(fixed, work, profile)) for profile in PROFILES}
    cores, preparation = {}, []
    for profile, other in (("64", "65"), ("65", "64")):
        payload = manifests[profile]
        (receipt / CANDIDATES[profile]).write_bytes(payload)
        preparation.append(f"roots-{profile} {sha_bytes(payload)}\n")
        path = root / f"xiao-core-{profile}"
        path.write_bytes(MACHO + payload)
        cores[profile] = core_record(path, payload, manifests[other])
        reject(lambda: core_record(path, manifests[other], payload), "matching embedded manifest")
        record = {"source_commit": HEAD, "profile": profile, "path": str(core_path(work, profile)),
                  "core": cores[profile], "rustc_verbose": rustc}
        (receipt / CORE_LOGS[profile]).write_bytes(translated("setup/core-build.log") +
                                                   (CORE_BUILD_PREFIX + json.dumps(record) + "\n").encode())
    (receipt / CANDIDATE_LOG).write_bytes("".join(preparation).encode())

    identity = parse_json(prior("identity.json"))
    link = identity["runtime_link_inputs"]
    link["sdk_crt_search_inputs"] = [{"files": []}] * 63 + link["sdk_crt_search_inputs"][-1:]
    identity["core_sha256"] = cores["64"]["sha256"]
    payload = json.dumps(identity, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
    key = sha_bytes(payload)
    exe = sha_bytes(MACHO + payload)
    (receipt / "identity.json").write_bytes(payload)
    write(receipt / "success.json", {"domain": DOMAIN, "key": key, "identity": identity,
                                     "success": True, "exe_sha256": exe, "map_sha256": None})
    runtime = {"sha256": link["archives"][0]["sha256"], "bytes": 4096, "arch": "arm64"}
    write(receipt / RUNTIME, runtime)
    write(receipt / "cleanup.json", {"work": str(work), "removed": True})

    cache_key = f"{DOMAIN}/{key}"
    files = {f"{cache_key}/artifact": exe, f"{cache_key}/success.json": sha(receipt / "success.json")}
    tick = 1_800_000_000_000_000_000
    exe_size = 4096 + len(payload)

    def node(kind, inode, size=None):
        return {"type": kind, "inode": inode, "mtime_ns": tick, "ctime_ns": tick} | (
            {"bytes": size} if size is not None else {})

    state = {"exe_sha256": exe, "identity_sha256": key, "residue": [],
             "cache_dirs": [DOMAIN, cache_key], "cache_files": files,
             "cache_metadata": {name: node("directory", index)
                                for index, name in enumerate((".", DOMAIN, cache_key), 1)} | {
                 f"{cache_key}/artifact": node("file", 4, exe_size),
                 f"{cache_key}/success.json": node("file", 5, (receipt / "success.json").stat().st_size)}}
    previous = verifier.checks.EMPTY | {"exe": None, "cache_metadata": {}}
    records = []
    for (case, profile), old_case in zip(CASES.items(), ("baseline-miss", "baseline-hit", "inventory-entries"), strict=True):
        req = request_id(work, case)
        response = parse_json(prior(f"cases/{old_case}.stdout.log")) | {"request_id": req}
        if case != "roots-65":
            value = parse_json(response["value"]["value"]) | {"identity_sha256": key}
            response["value"]["value"] = json.dumps(value)
        prefix = receipt / "cases" / case
        prefix.with_suffix(".stdout.log").write_bytes((json.dumps(response) + "\n").encode())
        prefix.with_suffix(".stderr.log").write_bytes(b"")
        prefix.with_suffix(".run.stdout.log").write_bytes(b"1\n")
        prefix.with_suffix(".run.stderr.log").write_bytes(b"")
        write(prefix.with_suffix(".rss.json"), [1024, 2048])
        reject_case = case == "roots-65"
        fixture_state = {"empty_roots": int(profile) - 1, "parent_mode": 0o700}
        after = state | {"exe": node("file", 6 if case == "roots-64" else 7, exe_size)}
        records.append({
            "case": case, "profile": profile, "root_count": int(profile), "core_path": str(core_path(work, profile)),
            "core_sha256": cores[profile]["sha256"], "request_id": req,
            "fixture_before": fixture_state, "fixture_after": fixture_state, "fixture_seconds": 0.01,
            "guard": {"path": str(fixture_paths(work, profile)[0]), "sealed_mode": 0, "restored_mode": 0o700,
                      "before_cli": DENIED, "after_cli": DENIED} if reject_case else None,
            "before": previous, "after": after, "exit": 2 if reject_case else 0, "seconds": 2.0,
            "rss_samples": 2, "rss_peak_bytes": 2048, "timed_out": False, "run_exit": 0,
        })
        previous = after
    tools = {row["role"]: row for row in fixed["files"]}
    write(receipt / "summary.json", {
        "schema_version": SCHEMA, "batch": BATCH, "complete": True, "system": "Darwin", "arch": "arm64",
        "work": str(work), "sdk": load(receipt / "setup/host.json")["sdk"], "argv": cli_argv("/Users/runner/bin/bun", work),
        "overrides": common_overrides(work, tools), "cores": cores, "request_preload_sha256": sha(HERE / PRELOAD),
        "runtime": runtime, "fixed_manifest_sha256": fixed_digest, "records": records,
        "rss": {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL, "lower_bound": True},
    })
    (receipt / "probe.log").write_bytes(b"".join(map(progress, records)))
    return receipt


def verify_and_pack(root, verify, ci):
    receipt = root / "receipt"
    result = verify.verify(receipt, REPO, ci)
    write(receipt / "verification.json", result)
    (receipt / "verify.log").write_bytes(json_bytes(result))
    collect(root, REPO, env_for(ci))
    bundle = root / "upload"
    require(archive_verify(verify, bundle, ci) == result, "roundtrip verifier result")
    require(set(load(bundle / "index.json")) == set(ARCHIVE_FILES)
            and all(path.stat().st_size < FILE_LIMIT for path in bundle.rglob("*") if path.is_file()),
            "archive whitelist and size")
    return bundle, result


def check_snapshot_source(root, verify, receipt, ci):
    checked_out = root / "extracted-source"
    setup = root / "extracted-receipt/setup"
    checked_out.mkdir()
    setup.mkdir(parents=True)
    prepare = script("prepare-macos-roots")
    prepare.snapshot(REPO, checked_out, setup.parent)
    require(load(setup.parent / SOURCE) == load(receipt / SOURCE)
            and load(setup.parent / ORDER) == load(receipt / ORDER), "canonical Git snapshot and root guard")

    # A shallow Actions checkout only fetches the pinned product commit.
    check_output = subprocess.check_output
    recipe_reads = []

    def shallow(argv, *args, **kwargs):
        if argv[:2] == ["git", "show"]:
            require(argv[2].startswith(HEAD + ":"), f"unfetched snapshot revision: {argv[2]}")
            if f":{RECIPE}/" in argv[2]:
                recipe_reads.append(argv[2])
        return check_output(argv, *args, **kwargs)

    verify.pinned_source.cache_clear()
    with patch.object(subprocess, "check_output", side_effect=shallow):
        require(verify.verify(receipt, REPO, ci)["complete"] is True, "shallow receipt verification")
    require(recipe_reads, "recipe was not verified from the pinned product commit")


def copy_receipt(root, receipt, name):
    base = root / name
    shutil.copytree(receipt, base / "receipt")
    return base


def check_raw_cases(root, receipt, verify, ci):
    summary = "summary.json"

    def row_edit(index, change):
        return lambda data: change(data["records"][index])

    cases = (
        (summary, lambda data: data.update(schema_version=2), "capture summary schema"),
        (summary, lambda data: data.update(schema_version=True), "capture summary schema"),
        (summary, lambda data: data["cores"]["65"].update(bytes=True), "core format, size"),
        (summary, lambda data: data["cores"]["65"].update(embedded_manifest_sha256="a" * 64), "embedded candidate digest"),
        (summary, lambda data: data["argv"].append("--emit-llvm"), "actual Bun CLI build arguments"),
        (summary, row_edit(2, lambda row: row.update(core_path=str(core_path(MAC_ROOT / "work", "64")))), "roots-65: case binding"),
        (summary, row_edit(2, lambda row: row["guard"]["after_cli"].update(stat_errno=None)), "sealed fixture access control"),
        (summary, row_edit(0, lambda row: row["fixture_before"].update(empty_roots=62)), "empty fixture roots"),
        (summary, row_edit(0, lambda row: row["after"]["exe"].update(ctime_ns="1800000000000000000")), "inode or timestamps"),
        (summary, row_edit(0, lambda row: row["after"]["exe"].update(inode=True)), "inode or timestamps"),
        (summary, row_edit(1, lambda row: row["after"]["exe"].update(inode=6, mtime_ns=1_800_000_000_000_000_001)),
         "hit did not republish EXE"),
        (summary, row_edit(1, lambda row: row["after"]["cache_metadata"]["."].update(mtime_ns=2)), "hit changed cache metadata"),
        (summary, row_edit(2, lambda row: row["after"]["exe"].update(inode=8)), "rejection changed EXE/cache metadata"),
        (summary, row_edit(2, lambda row: row["after"].update(residue=["tmp/stray.bc"])), "staging changed"),
        (ORDER, lambda data: data["inputs"]["lines"].update(guard=300), "pinned root guard and source order"),
        (CANDIDATES["65"], lambda data: data["link_directories"].pop(0), "candidate must only prepend"),
        (CANDIDATES["64"], lambda data: data["link_directories"].reverse(), "candidate must only prepend"),
        (CANDIDATES["64"], lambda data: data["link_directories"].__setitem__(1, data["link_directories"][0]),
         "candidate must only prepend"),
        (CANDIDATES["64"], lambda data: data.update(llvm="0"), "candidate must only prepend"),
        (FIXED, lambda data: data.update(llvm="0"), "fixed observer manifest identity"),
        ("cleanup.json", lambda data: data.update(removed=False), "runner work cleanup"),
        ("identity.json", lambda data: data["runtime_link_inputs"]["sdk_crt_search_inputs"].pop(0), "SDK inventory roots"),
        ("identity.json", lambda data: data["runtime_link_inputs"]["sdk_crt_search_inputs"][-1]["files"][0].update(name="../escape"),
         "SDK inventory name"),
    )
    trial = copy_receipt(root, receipt, "raw-counterexamples") / "receipt"
    for name, change, expected in cases:
        edit(trial / name, change)
        reject(lambda: verify.verify(trial, REPO, ci), expected)
        shutil.copyfile(receipt / name, trial / name)

    for name, data, expected in (
        ("cases/roots-65.stderr.log", b"unexpected stderr\n", "nonempty CLI stderr"),
        ("cases/roots-65.run.stdout.log", b"0\n", "EXE run streams"),
        ("probe.log", b"wrong stage\n", "probe.log contradicts"),
        (CORE_LOGS["65"], (receipt / CORE_LOGS["64"]).read_bytes(), "Cargo log core digest"),
        ("setup/snapshot.log", b"ordinary\r\n", "CRLF in receipt"),
        ("setup/snapshot.log", b"ordinary\rprogress\n", "CR in receipt"),
        (summary, b'{"a":1,"a":2}\n', "duplicate JSON key"),
        ("cases/roots-65.stdout.log", b'{"error":{"phase":"a","phase":"b"}}\n', "duplicate JSON key"),
        ("cases/roots-65.stdout.log", b'{"seconds":1e999}\n', "Out of range float"),
    ):
        (trial / name).write_bytes(data)
        reject(lambda: verify.verify(trial, REPO, ci), expected)
        shutil.copyfile(receipt / name, trial / name)

    raw = trial / "cases/roots-65.stdout.log"
    replace(raw, b"identity-resource-budget", b"identity-directory-depth")
    reject(lambda: verify.verify(trial, REPO, ci), "rejection structure")
    shutil.copyfile(receipt / raw.relative_to(trial), raw)
    hit = trial / "cases/roots-64-hit.stdout.log"
    replace(hit, b"roots-64-hit", b"roots-64")
    reject(lambda: verify.verify(trial, REPO, ci), "request ID")


def check_logs(root, receipt, verify, ci):
    # Cover both sides of the block boundary in the inherited complete-log scan.
    prefix, suffix = b" Finished \x60dev\x60 profile [", b"] target(s) in a moment\n"
    block = inventory.LOG_BLOCK

    def progress_line(size):
        return prefix + b"x" * (size - len(prefix) - len(suffix)) + suffix

    long_progress = progress_line(block + 256)
    large = copy_receipt(root, receipt, "large-logs")
    log = large / "receipt" / CORE_LOGS["65"]
    original = log.read_bytes()
    ordinary = b"progress\n" * 8_000
    log.write_bytes(ordinary + progress_line(block) + progress_line(block + 1) + long_progress + original + ordinary)
    bundle, result = verify_and_pack(large, verify, ci)
    data = log.read_bytes()
    entry = result["log_excerpts"][CORE_LOGS["65"]]
    require(entry["bytes"] == len(data) and entry["sha256"] == sha_bytes(data)
            and len(entry["records"]) == 3 and all(offset > inventory.LOG_BLOCK for offset, _ in entry["records"])
            and (bundle / CORE_LOGS["65"]).stat().st_size < FILE_LIMIT, "full log and middle record offsets")
    broken_ledger = root / "broken-ledger"
    shutil.copytree(bundle, broken_ledger)
    break_archive(broken_ledger, "ci.json", lambda meta: meta["log_excerpts"][CORE_LOGS["65"]].update(full_scan_passed=False))
    reject(lambda: archive_verify(verify, broken_ledger, ci), "invalid excerpt ledger")

    for n, (name, extra, expected) in enumerate((
        (CORE_LOGS["64"], b" " * (LOG_LIMIT + 10) + b"error[E9999]: hidden in the full log\n", "error diagnostic"),
        (CORE_LOGS["65"], long_progress.replace(b"a moment", b"1s"), "oversized semantic log line"),
        ("setup/runtime-build.log", b" Finished \x60release\x60 profile [optimized] target(s) in 2s\n",
         "duplicate semantic log record"),
    )):
        trial = copy_receipt(root, receipt, f"bad-cargo-{n}") / "receipt"
        (trial / name).write_bytes(ordinary + extra + ordinary + (trial / name).read_bytes())
        reject(lambda: verify.verify(trial, REPO, ci), expected)


def check_archives(root, receipt, verify, ci):
    good = copy_receipt(root, receipt, "success")
    (good / "receipt/setup/extra.txt").write_bytes(b"excluded\n")
    bundle, _ = verify_and_pack(good, verify, ci)
    require(not (bundle / "setup/extra.txt").exists(), "unlisted diagnostic leaked")
    reject(lambda: verify.verify_archive(bundle, REPO, "0" * 64, {key: ci[key] for key in TRUSTED_FIELDS}),
           "trusted archive index digest")
    cmd = [sys.executable, "-B", str(HERE / "verify-macos-roots.py"), "--repo", str(REPO), "--receipt", str(bundle)]
    refused(run(cmd), "archive verification requires a trusted index")
    trusted = [arg for key in TRUSTED_FIELDS for arg in ("--trusted-" + key.replace("_", "-"), ci[key])]
    result = accepted(run([*cmd, "--trusted-index-sha256", sha(bundle / "index.json"), *trusted]))
    require(parse_json(result.stdout)["complete"] is True, "archive verification CLI")
    reject(lambda: archive_verify(verify, bundle, ci | {"run_attempt": "2"}), "trusted CI run context")
    for index, (name, change, expected) in enumerate((
        ("ci.json", lambda meta: meta.update(workflow_ref="other/workflow@refs/heads/main"), "CI workflow ref"),
        ("ci.json", lambda meta: meta.update(workflow_sha="34" * 20), "CI commit or workflow SHA"),
        ("ci.json", lambda meta: meta["runner"].update(arch="X64"), "CI repository or runner"),
        ("ci.json", lambda meta: meta.update(repository="wrong/Xiao"), "CI repository or runner"),
        ("ci.json", lambda meta: meta.update(omitted={"probe.log": "ValueError"}), "CI batch or completeness"),
        ("verification.json", lambda data: data.update(exe_sha256="0" * 64), "CI verification receipt"),
    )):
        trial = root / f"bad-archive-{index}"
        shutil.copytree(bundle, trial)
        break_archive(trial, name, change)
        reject(lambda: archive_verify(verify, trial, ci), expected)
    (bundle / "extra").mkdir()
    reject(lambda: archive_verify(verify, bundle, ci), "unexpected artifact path")

    for event, branch, message in (("push", "main", "CI event or push branch"),
                                   ("workflow_dispatch", "bad..branch", "CI branch ref")):
        reject(lambda: verify.verify(receipt, REPO, ci_context(event, branch)), message)
    require(verify.verify(receipt, REPO, ci_context("workflow_dispatch", "recheck/roots"))["complete"] is True,
            "manual dispatch ref")

    write(receipt / "verification.json", verify.verify(receipt, REPO, ci))
    (receipt / "verify.log").write_bytes((receipt / "verification.json").read_bytes())
    stale = copy_receipt(root, receipt, "changed-after-verification")
    with (stale / "receipt/setup/snapshot.log").open("ab") as log:
        log.write(b"changed after verification\n")
    reject(lambda: collect(stale, REPO, env_for(ci)), "verified contents differ")
    require(load(stale / "upload/ci.json")["pack_error"] is True, "package failure receipt")
    reject(lambda: archive_verify(verify, stale / "upload", ci), "incomplete CI run")

    failed = copy_receipt(root, receipt, "failed")
    raw = failed / "receipt"
    small = b"error: ordinary diagnostic\r\nprogress\r"
    (raw / "cases/roots-65.stderr.log").write_bytes(small)
    (raw / "setup/prepare.log").write_bytes(small * LOG_LIMIT)
    (raw / "summary.json").write_bytes(b" " * FILE_LIMIT)
    (raw / "unlisted.log").write_bytes(b"ignored")
    collect(failed, REPO, env_for(ci, build="failure", probe="skipped", verify="skipped"))
    upload = failed / "upload"
    meta = load(upload / "ci.json")
    require((upload / "cases/roots-65.stderr.log").read_bytes() == small
            and meta["outcomes"]["build"] == "failure" and "summary.json" in meta["omitted"]
            and meta["log_excerpts"]["setup/prepare.log"]["full_scan_passed"] is False
            and not (upload / "unlisted.log").exists(), "failure diagnostics")
    reject(lambda: archive_verify(verify, upload, ci), "incomplete CI run")


def check_cleanup(root, ci):
    isolated = root / MAC_ROOT.name
    work = isolated / "work"
    (work / "roots").mkdir(parents=True)
    (isolated / "receipt").mkdir()
    sentinel = root / "sentinel"
    sentinel.mkdir()
    (sentinel / "keep").write_bytes(b"outside")
    env = os.environ | env_for(ci) | {"RUNNER_TEMP": str(root)}
    cmd = [sys.executable, "-B", str(HERE / "finalize.py"), "cleanup", "--root", str(isolated)]
    refused(run(cmd, env=env | {"RUNNER_TEMP": str(sentinel)}), "unsafe runner root")
    refused(run(cmd, env=env | {"GITHUB_RUN_ATTEMPT": "2"}), "unsafe runner root")
    accepted(run(cmd, env=env))
    require(not work.exists() and (sentinel / "keep").is_file()
            and load(isolated / "receipt/cleanup.json")["removed"] is True, "cleanup scope")
    accepted(run(cmd, env=env))
    if os.name == "nt":
        accepted(run(["cmd.exe", "/d", "/c", "mklink", "/J", str(work), str(sentinel)]))
    else:
        work.symlink_to(sentinel, target_is_directory=True)
    refused(run(cmd, env=env), "unsafe work directory")
    require((sentinel / "keep").read_bytes() == b"outside", "cleanup followed external link")
    work.rmdir() if os.name == "nt" else work.unlink()


def check_entrypoints(root):
    for name in ("check-contracts.py", "prepare-macos-roots.py", "probe-macos-roots.py",
                 "verify-macos-roots.py", "finalize.py"):
        for flag in ("-O", "-OO"):
            refused(run([sys.executable, "-B", flag, str(HERE / name), "--help"]), "without optimization")
    if os.name == "nt":
        refused(run([sys.executable, "-B", str(HERE / "probe-macos-roots.py"), "--root", str(root)]),
                "unprivileged Darwin arm64")


def main():
    require_unoptimized()
    check_workflow_cases()
    for path in (*[p for p in HERE.iterdir() if p.is_file()], REPO / WORKFLOW):
        data = path.read_bytes()
        require_lf(data, path)
        require(len(data) < FILE_LIMIT and data.endswith(b"\n"), f"{path}: LF and size")
    verify = script("verify-macos-roots")
    ci = ci_context()
    with tempfile.TemporaryDirectory(prefix="23c-roots-contract-") as temporary:
        root = Path(temporary)
        receipt = fixture(root, verify)
        check_snapshot_source(root, verify, receipt, ci)
        check_raw_cases(root, receipt, verify, ci)
        check_logs(root, receipt, verify, ci)
        check_archives(root, receipt, verify, ci)
        check_cleanup(root, ci)
        check_entrypoints(root)
    print("23C-R8-MACOS-ROOTS contract passed (synthetic receipts, no macOS CLI run)")


if __name__ == "__main__":
    main()
