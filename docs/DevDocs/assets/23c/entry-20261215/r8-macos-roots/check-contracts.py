"""Exercise the macOS R8 roots contract without building or running a macOS CLI."""

import importlib.util
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
from functools import cache
from pathlib import Path, PurePosixPath
from unittest.mock import patch

sys.dont_write_bytecode = True

import yaml

from finalize import collect
from roots_contract import (ARCHIVE_FILES, ASSETS, BATCH, BUILD_MINUTES, CANDIDATE_LOG, CANDIDATES, CASES,
                            CONTEXT_ENV, CORE_BUILD_PREFIX, CORE_LOGS, DENIED, DOMAIN, FILE_LIMIT,
                            FIXED, HEAD, HERE, INVENTORY, JOB_MINUTES, LOG_LIMIT, MANIFEST, ORDER, PATCH_PATHS,
                            PRELOAD, PROFILES,
                            PUSH_BRANCH, RECIPE, REPO, REPOSITORY, REQUEST_ENV, ROOT_PREFIX, RSS_INTERVAL,
                            RUNTIME, SAMPLE, SCHEMA, SOURCE,
                            STEPS, TRUSTED_FIELDS, WORKFLOW, candidate, cli_argv, common_overrides, core_path,
                            core_record, extra_record, fingerprint, fixture_paths, git_blob, inventory, json_bytes, load,
                            parse_json, progress, request_id, require, require_lf,
                            require_unoptimized, sha, sha_bytes, write)

sys.path.append(str(INVENTORY))
from contract_fixtures import check_fixed_inputs, historical_receipt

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
FIRST_RUN_COMMIT = "7f7bd905e45d61c11045d215d5ce86fd1d075512"
ARCHIVE_COMMIT = "6127f8e1ae7c76cbc5c1e19458e835914b9fa0bd"
MAC_ROOT = PurePosixPath(f"/Users/runner/work/_temp/{ROOT_PREFIX}90001-1.AbCd00")
MACHO = bytes.fromhex("cffaedfe0c0000010000000002000000") + bytes(16)


def script(name, mutation=None):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    if mutation is None:
        spec.loader.exec_module(module)
    else:
        source = Path(spec.origin).read_text(encoding="utf-8")
        old, new = mutation
        require(source.count(old) == 1, f"missing or ambiguous mutation target: {old}")
        exec(compile(source.replace(old, new), spec.origin, "exec"), module.__dict__)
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
    require(workflow["on"] == {"workflow_dispatch": ""}, "workflow triggers")
    require(set(workflow) == {"on", "jobs", "name", "permissions", "concurrency"}
            and workflow["name"] == "OLLVM 23 macOS arm64 R8 search roots probe"
            and workflow["permissions"] == {"contents": "read"}
            and workflow["concurrency"] == {"group": "ollvm-macos-r8-roots-${{ github.ref }}",
                                             "cancel-in-progress": "false"}, "workflow settings")
    require(set(workflow["jobs"]) == {"macos-r8-roots-arm64"}, "workflow jobs")
    job = workflow["jobs"]["macos-r8-roots-arm64"]
    require(set(job) == {"runs-on", "timeout-minutes", "env", "steps"}
            and job["runs-on"] == "macos-15" and job["timeout-minutes"] == str(JOB_MINUTES)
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
    timeouts = dict(zip((*STEPS, "finalize"), ("5", "32", str(BUILD_MINUTES), "25", "3", "3", "3"), strict=True))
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


def workflow_text(data):
    # Git can expand the YAML to CRLF on Windows. Never normalize receipt bytes.
    if b"\r\n" in data:
        require(data.count(b"\r\n") == data.count(b"\n"), "mixed workflow line endings")
        data = data.replace(b"\r\n", b"\n")
    require_lf(data, WORKFLOW)
    require(len(data) < FILE_LIMIT and data.endswith(b"\n"), "workflow LF and size")
    return data.decode("utf-8")


def check_workflow_cases():
    text = workflow_text((REPO / WORKFLOW).read_bytes())
    require(workflow_text(text.replace("\n", "\r\n").encode()) == text, "workflow CRLF checkout")
    reject(lambda: workflow_text(b"one\r\ntwo\n"), "mixed workflow")
    reject(lambda: workflow_text(b"one\rtwo\n"), "CR in receipt")
    for step in check_workflow(text):
        accepted(run(["bash", "-n"], input=step["run"].encode()))
    historical = workflow_text(inventory.git_blob(REPO, WORKFLOW, FIRST_RUN_COMMIT))
    reject(lambda: check_workflow(historical), "workflow triggers")
    for original, replacement, expected in (
        ("  workflow_dispatch:\n", "", "workflow triggers"),
        ("runs-on: macos-15", "runs-on: macos-15-intel", "runner settings"),
        ("timeout-minutes: 120", "timeout-minutes: 119", "runner settings"),
        ("timeout-minutes: 40", "timeout-minutes: 41", "build: workflow step metadata"),
        ("  contents: read", "  contents: write", "workflow settings"),
        ("  contents: read", "  contents: read\n  contents: read", "duplicate workflow key"),
        ("actions/upload-artifact@v6", "actions/upload-artifact@v5", "workflow action"),
        ("${{ env.R8_ROOT }}/upload", "${{ env.R8_ROOT }}/receipt", "workflow action"),
        ("always() && steps.finalize.outputs.ready == 'true'", "success()", "workflow action"),
        ('      R8_SCRIPTS: ' + ASSETS, '      R8_SCRIPTS: .', "runner settings"),
        ('            --output "$receipt/verification.json"', '            --output "$receipt/wrong.json"',
         "verify: workflow shell commands"),
    ):
        require(original in text, f"missing workflow mutation target: {original!r}")
        reject(lambda: check_workflow(text.replace(original, replacement, 1)), expected)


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


@cache
def prior(name):
    old = HERE.with_name("r8-macos-inventory").relative_to(REPO).as_posix() + "/macos-v1"
    return inventory.git_blob(REPO, f"{old}/{name}", HEAD)


def fixture(root, verifier, *, manifest_change=None, sdk_change=None):
    # Read the pinned historical material shapes and SDK inventory from Git.
    # The new summary, logs, metadata and Mach-O bytes below are synthetic.
    receipt = root / "receipt"
    (receipt / "setup").mkdir(parents=True)
    (receipt / "cases").mkdir()
    work = MAC_ROOT / "work"
    old_work = parse_json(prior("summary.json"))["work"]

    def translated(name):
        return prior(name).replace(str(PurePosixPath(old_work).parent).encode(), str(MAC_ROOT).encode())

    _, source, guard, _, _ = verifier.pinned_source(REPO)
    write(receipt / SOURCE, source)
    write(receipt / ORDER, guard)
    (receipt / "setup/snapshot.log").write_bytes(b"")  # The source commit already exists locally.
    for name in (FIXED, "setup/host.json", "setup/linker-identity.json", "setup/source-identity.json",
                 "setup/fixed-runtime-formula-closure.json", "setup/brew-dependency-scope.json",
                 "setup/prepare.log", "setup/bun-install.log", "setup/runtime-build.log"):
        (receipt / name).write_bytes(translated(name))
    if manifest_change:
        edit(receipt / FIXED, manifest_change)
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
    if sdk_change:
        files = link["sdk_crt_search_inputs"][-1]["files"]
        sdk_change(files)
        files.sort(key=lambda item: item["name"].split("/"))
    identity["core_sha256"] = cores["64"]["sha256"]
    identity["tools"]["parameters_version"] = fixed["parameters_version"]
    payload = json.dumps(identity, ensure_ascii=False, sort_keys=True, separators=(",", ":")).encode()
    key = sha_bytes(payload)
    exe = sha_bytes(MACHO + payload)
    (receipt / "identity.json").write_bytes(payload)
    write(receipt / "success.json", {"domain": DOMAIN, "key": key, "identity": identity,
                                     "success": True, "exe_sha256": exe, "map_sha256": None})
    runtime = {"sha256": link["archives"][0]["sha256"], "bytes": 4096, "arch": "arm64"}
    write(receipt / RUNTIME, runtime)
    with (receipt / "setup/runtime-build.log").open("ab") as log:
        log.write(("R8 Runtime build: " + json.dumps(runtime) + "\n").encode())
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
        (CANDIDATES["64"], lambda data: data.update(schema_version=True), "manifest version"),
        (CANDIDATES["65"], lambda data: data.update(parameters_version=1.0), "manifest version"),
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


def check_manifests_and_sdk(root, verify, ci):
    # Generate all dependent digests, case responses and cache metadata from the changed inputs.
    for key in ("schema_version", "parameters_version"):
        for index, value in enumerate((True, 1.0, -1, 256, 2)):
            trial = fixture(root / f"{key}-{index}", verify, manifest_change=lambda data: data.update({key: value}))
            reject(lambda: verify.verify(trial, REPO, ci), "manifest version")

    def add(name):
        return lambda files: files.append({"name": name, "sha256": "a" * 64})

    def remove_resolv(files):
        files.remove(next(item for item in files if item["name"] == "libresolv.tbd"))

    for index, (manifest_change, sdk_change, expected) in enumerate((
        (None, add("crti.o"), "startup probe and inventory"),
        (None, add("crtn.o"), "startup probe and inventory"),
        (None, remove_resolv, "libresolv.tbd"),
        (lambda data: data.update(http_link_inputs=[]), None, "libresolv.tbd"),
        (None, add("libc.dylib"), "ambiguous SDK library"),
    )):
        trial = fixture(root / f"sdk-{index}", verify, manifest_change=manifest_change, sdk_change=sdk_change)
        reject(lambda: verify.verify(trial, REPO, ci), expected)
    extra = root / "legal-sdk"
    fixture(extra, verify, sdk_change=add("libc.a"))
    verify_and_pack(extra, verify, ci)
    absent = root / "no-resolv"
    fixture(absent, verify, manifest_change=lambda data: data.update(http_link_inputs=[]), sdk_change=remove_resolv)
    verify_and_pack(absent, verify, ci)


def check_materials_and_nodes(root, receipt, verify, ci):
    trial = copy_receipt(root, receipt, "material-alias") / "receipt"
    summary = load(trial / "summary.json")
    old = summary["cores"]["65"]["sha256"].encode()
    for name in ("summary.json", "probe.log", CORE_LOGS["65"]):
        path = trial / name
        path.write_bytes(path.read_bytes().replace(old, summary["runtime"]["sha256"].encode()))
    reject(lambda: verify.verify(trial, REPO, ci), "distinct core and Runtime")
    for size, expected in ((9, "native Runtime archive"), (4098, "Runtime build record")):
        trial = copy_receipt(root, receipt, f"runtime-{size}") / "receipt"
        edit(trial / RUNTIME, lambda data: data.update(bytes=size))
        edit(trial / "summary.json", lambda data: data["runtime"].update(bytes=size))
        reject(lambda: verify.verify(trial, REPO, ci), expected)
    trial = copy_receipt(root, receipt, "missing-runtime-record") / "receipt"
    log = trial / "setup/runtime-build.log"
    log.write_bytes(log.read_bytes().split(b"R8 Runtime build: ")[0])
    reject(lambda: verify.verify(trial, REPO, ci), "Runtime build record")

    for target in ("exe", "artifact"):
        trial = copy_receipt(root, receipt, "inode-" + target) / "receipt"
        summary = load(trial / "summary.json")
        for row in summary["records"]:
            for state in (row["before"], row["after"]):
                cache = state["cache_metadata"]
                if not cache:
                    continue
                key = state["cache_dirs"][-1]
                if target == "artifact":
                    cache[key + "/artifact"]["inode"] = cache[key + "/success.json"]["inode"]
                elif state["exe"]["inode"] == 7:
                    state["exe"]["inode"] = cache[key + "/success.json"]["inode"]
        write(trial / "summary.json", summary)
        reject(lambda: verify.verify(trial, REPO, ci), "distinct snapshot inodes")


def check_source_and_build_logs(root, receipt, verify, ci):
    trial = copy_receipt(root, receipt, "source-and-build") / "receipt"
    fetch = f"From https://github.com/{REPOSITORY}\n * branch              {HEAD} -> FETCH_HEAD\n".encode()
    (trial / "setup/snapshot.log").write_bytes(fetch)
    require(verify.verify(trial, REPO, ci)["complete"], "pinned fetch")
    fixed = load(trial / FIXED)
    for name, old, new, expected in (
        ("setup/snapshot.log", HEAD.encode(), b"1" * 40, "snapshot fetch"),
        ("setup/prepare.log", fixed["applied_content_tree_sha256"].encode(), b"a" * 64, "observer materialization"),
        ("setup/prepare.log", fixed["source_commit"].encode(), b"a" * 40, "observer fetch"),
        ("setup/prepare.log", b"Clang 23.1.7", b"Clang 23.1.8", "Clang version"),
        ("setup/prepare.log", b"CXX compiler identification is Clang 23", b"CXX compiler identification is Clang 22",
         "Clang version"),
        (CORE_LOGS["64"], b"xiao-driver v0.1.0", b"xiao-driver v0.1.1", "Cargo source"),
        (CORE_LOGS["65"], b"xiao-codegen-llvm v0.1.0", b"other v0.1.0", "semantic log records"),
        ("setup/runtime-build.log", b"xiao-runtime v0.1.0", b"xiao-runtime v0.2.0", "Cargo source"),
        (CORE_LOGS["65"], b"1m 30s", b"41m 1s", "Cargo time budget"),
        (CORE_LOGS["65"], b"1m 30s", b"39m 1s", "Cargo time budget"),
    ):
        path = trial / name
        original = path.read_bytes()
        replace(path, old, new)
        reject(lambda: verify.verify(trial, REPO, ci), expected)
        path.write_bytes(original)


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
    for name in ("setup/prepare.log", "setup/runtime-build.log"):
        path = large / "receipt" / name
        path.write_bytes(ordinary + path.read_bytes() + ordinary)
    log.write_bytes(ordinary + progress_line(block) + progress_line(block + 1) + long_progress + original + ordinary)
    bundle, result = verify_and_pack(large, verify, ci)
    data = log.read_bytes()
    entry = result["log_excerpts"][CORE_LOGS["65"]]
    require(entry["bytes"] == len(data) and entry["sha256"] == sha_bytes(data)
            and len(entry["records"]) == 4 and all(offset > inventory.LOG_BLOCK for offset, _ in entry["records"])
            and (bundle / CORE_LOGS["65"]).stat().st_size < FILE_LIMIT, "full log and middle record offsets")
    broken_ledger = root / "broken-ledger"
    shutil.copytree(bundle, broken_ledger)
    break_archive(broken_ledger, "ci.json", lambda meta: meta["log_excerpts"][CORE_LOGS["65"]].update(full_scan_passed=False))
    reject(lambda: archive_verify(verify, broken_ledger, ci), "invalid excerpt ledger")

    def corrupt_fetch(meta):
        records = meta["log_excerpts"]["setup/prepare.log"]["records"]
        row = next(row for row in records if "-> FETCH_HEAD" in row[1])
        row[1] = row[1].replace(load(receipt / FIXED)["source_commit"], "1" * 40)

    broken_fetch = root / "broken-fetch"
    shutil.copytree(bundle, broken_fetch)
    break_archive(broken_fetch, "ci.json", corrupt_fetch)
    reject(lambda: archive_verify(verify, broken_fetch, ci), "observer fetch")

    for n, (name, extra, expected) in enumerate((
        (CORE_LOGS["64"], b" " * (LOG_LIMIT + 10) + b"error[E9999]: hidden in the full log\n", "error diagnostic"),
        (CORE_LOGS["65"], long_progress.replace(b"a moment", b"1s"), "oversized semantic log line"),
        ("setup/runtime-build.log", b" Finished \x60release\x60 profile [optimized] target(s) in 2s\n",
         "duplicate semantic log record"),
    )):
        trial = copy_receipt(root, receipt, f"bad-cargo-{n}") / "receipt"
        (trial / name).write_bytes(ordinary + extra + ordinary + (trial / name).read_bytes())
        reject(lambda: verify.verify(trial, REPO, ci), expected)


def check_review_receipts(root, verify, original):
    original_index = "58e210b271c0890d04155a075d9ab10b4537e29cbf192584046bd1070a4879f6"
    original_result = load(original / "verification.json")
    ci = original_result["context"]
    trusted = {key: ci[key] for key in TRUSTED_FIELDS}
    require(verify.verify(original, REPO, ci) == original_result
            and verify.verify_archive(original, REPO, original_index, trusted) == original_result,
            "first-run receipt changed")

    def counterexample(label, changes, expected, scan_error=None, *, forge_excerpt=None, pack_error=None):
        trial = copy_receipt(root, original, label)
        receipt = trial / "receipt"
        result = load(receipt / "verification.json")
        archived = {}
        for name, data in changes.items():
            (receipt / name).write_bytes(data)
            result["raw_files"][name] = fingerprint(data)
            if len(data) > LOG_LIMIT:
                # Build the test archive even when the full raw scan fails.
                select = extra_record if name == prepare else lambda _name, _line: False
                with patch.object(inventory, "LOG_ERROR", re.compile(rb"(?!)")):
                    clip, entry, records = inventory.scan_log(receipt / name, name, successful=True,
                                                              additional_record=select)
                if name == snapshot:
                    for line in fetch.splitlines(keepends=True):
                        if line in data:
                            records.append([data.index(line), line.decode()])
                elif name == runtime_log:
                    records.append([data.index(record), record.decode()])
                entry["records"] = sorted(records)
                if forge_excerpt is not None:
                    clip = forge_excerpt(data, clip, entry)
                    entry["excerpt_sha256"] = sha_bytes(clip)
                result["log_excerpts"][name] = entry
                archived[name] = clip

        for name in ("verification.json", "verify.log"):
            write(receipt / name, result)
        reject(lambda: verify.verify(receipt, REPO, ci), scan_error or expected)
        reject(lambda: collect(trial, REPO, env_for(ci)), pack_error or scan_error or expected)
        diagnostic = trial / "upload"
        require(load(diagnostic / "ci.json")["pack_error"] is True, "failed receipt packaging")
        reject(lambda: archive_verify(verify, diagnostic, ci), "incomplete CI run")

        for name, data in archived.items():
            (receipt / name).write_bytes(data)
        edit(receipt / "ci.json", lambda meta: meta.update(log_excerpts=result["log_excerpts"]))
        write(receipt / "index.json", {name: fingerprint((receipt / name).read_bytes()) for name in ARCHIVE_FILES})
        reject(lambda: archive_verify(verify, receipt, ci), expected)
        reject(lambda: verify.verify_archive(receipt, REPO, original_index, trusted), "trusted archive index digest")
        print(f"rejected {label}: raw, collect and test-index archive")

    snapshot = "setup/snapshot.log"
    prepare = "setup/prepare.log"
    prep_bytes = (original / prepare).read_bytes()
    git_rows = tuple(line for line in prep_bytes.splitlines(keepends=True)
                     if line.lstrip().startswith((b"From ", b"* branch ", b"HEAD is now at ")))
    require(len(git_rows) == 6, "observer fixture Git rows")
    late = b"".join(line for line in prep_bytes.splitlines(keepends=True) if line not in git_rows) + b"".join(git_rows)
    counterexample("fatal-fetch", {snapshot: b"fatal: fetch failed\n"}, "error diagnostic")
    counterexample("late-observer", {prepare: late}, "observer source/build record order")
    for tool in (b"clang", b"clang++"):
        original_path = b"/opt/homebrew/Cellar/llvm/23.1.7_1/bin/" + tool + b" - skipped"
        require(original_path in prep_bytes, "CMake fixture compiler path")
        counterexample("cmake-" + tool.decode(), {prepare: prep_bytes.replace(original_path,
                       b"/usr/bin/" + tool + b" - skipped", 1)}, "Clang compiler path")

    alias = copy_receipt(root, original, "original-material-alias")
    state = load(original / "summary.json")["records"][0]["after"]
    artifact = next(path for path in state["cache_files"] if path.endswith("/artifact"))
    require(state["exe_sha256"] == state["cache_files"][artifact]
            and state["exe"]["bytes"] == state["cache_metadata"][artifact]["bytes"], "EXE and cache alias fixture")
    bundle, _ = verify_and_pack(alias, verify, ci)
    generated_ci = (bundle / "ci.json").read_bytes()
    require(len(generated_ci) == 797 and generated_ci == (original / "ci.json").read_bytes()
            and load(bundle / "index.json")["ci.json"] == fingerprint(generated_ci), "generated CI material fixture")
    print("accepted original EXE/cache alias and generated CI index: raw, collect and test-index archive")

    core = load(original / "summary.json")["cores"]["65"]
    patches = [git_blob(REPO, path) for path in PATCH_PATHS]
    require(len(patches[1]) == 7900 and list(map(sha_bytes, patches)) == load(original / FIXED)["patches"],
            "pinned patch fixtures")
    observer_files = parse_json(git_blob(REPO, f"{RECIPE}/source-files.json"))
    for name, digest, size in (
        ("exe", original_result["exe_sha256"], None),
        ("candidate", sha(original / CANDIDATES["65"]), None),
        ("fixed-manifest", sha(original / FIXED), None),
        ("success-json", sha(original / "success.json"), None),
        ("same-size-json", sha(original / "identity.json"), (original / "identity.json").stat().st_size),
        ("cmake-patch", sha_bytes(patches[0]), None),
        ("observer-patch", sha_bytes(patches[1]), None),
        ("pinned-lockfile", sha_bytes(git_blob(REPO, "bun.lock")), None),
        ("observer-file", observer_files[0]["sha256"], None),
        ("observer-png", next(row["sha256"] for row in observer_files if row["path"].endswith(".png")), None),
        ("generated-ci", sha_bytes(generated_ci), None),
    ):
        changes = {}
        for path in ("summary.json", "probe.log", CORE_LOGS["65"]):
            data = (original / path).read_bytes().replace(core["sha256"].encode(), digest.encode())
            if size is not None and path == "summary.json":
                changed = parse_json(data)
                changed["cores"]["65"]["bytes"] = size
                data = json_bytes(changed)
            elif size is not None and path == CORE_LOGS["65"]:
                data = data.replace(f'"bytes": {core["bytes"]}'.encode(), f'"bytes": {size}'.encode(), 1)
            changes[path] = data
        counterexample("core-as-" + name, changes, "material digest has conflicting size or format")

    runtime_log = "setup/runtime-build.log"
    inline = b"R8 Runtime build: "
    runtime = load(original / RUNTIME)
    record = inline + json.dumps(runtime).encode() + b"\n"
    conflict = inline + json.dumps(runtime | {"bytes": runtime["bytes"] + 2}).encode() + b"\n"
    cargo = (original / runtime_log).read_bytes()
    fetch = (original / snapshot).read_bytes()
    bad_branch = b" " * (inventory.LOG_BLOCK + 1) + b"* branch " + b"f" * 40 + b" -> FETCH_HEAD\n"

    def padded(data, size):
        lines, rest = divmod(LOG_LIMIT - len(data), len(b"progress\n"))
        require(lines >= 0, "log boundary fixture length")
        return b"\n" * (rest + size - LOG_LIMIT) + b"progress\n" * lines + data

    for size in (LOG_LIMIT, LOG_LIMIT + 1):
        for label, suffix in (("colored", b"\x1b[0m" + conflict), ("plain", conflict)):
            counterexample(f"duplicate-{label}-{size}", {runtime_log: padded(cargo + record + suffix, size)},
                           "Runtime build record" if size == LOG_LIMIT else "semantic log record missing from excerpt ledger",
                           "Runtime build record")
        counterexample(f"long-branch-{size}", {snapshot: padded(fetch + bad_branch, size)},
                       "oversized semantic log line" if size == LOG_LIMIT else "semantic log record missing from excerpt ledger",
                       "oversized semantic log line")
        valid = copy_receipt(root, original, f"colored-runtime-{size}")
        path = valid / "receipt" / runtime_log
        colored = b"\x1b[0m" + record
        data = padded(cargo + colored, size)
        path.write_bytes(data)
        _, result = verify_and_pack(valid, verify, ci)
        if size > LOG_LIMIT:
            entry = result["log_excerpts"][runtime_log]
            require([data.index(colored), colored.decode()] in entry["records"], "Runtime log record bytes or offset")

    # A cut can expose record-like text that is within a single ordinary line.
    block = inventory.LOG_BLOCK
    continuation = bad_branch.lstrip(b" ")
    tail = continuation + b"\n" * (block - len(continuation))
    for size in (LOG_LIMIT, LOG_LIMIT + 1, 131593, 131700, LOG_LIMIT + block):
        valid = copy_receipt(root, original, f"progress-tail-{size}")
        progress = b"progress ".ljust(size - block - len(fetch), b"x")
        (valid / "receipt" / snapshot).write_bytes(fetch + progress + tail)
        bundle, _ = verify_and_pack(valid, verify, ci)
        if size == LOG_LIMIT + 1:
            break_archive(bundle, "ci.json", lambda meta: meta["log_excerpts"][snapshot].update(gap="0a"))
            reject(lambda: archive_verify(verify, bundle, ci), "excerpt gap differs from original log")

    from_row, branch = fetch.splitlines(keepends=True)
    head = fetch.ljust(block, b"\n")
    limit = inventory.LOG_PREFIX_LIMIT
    stale_ledger = "verified contents differ"
    no_gap = head + b"fatal: fetch failed\n".ljust(block + 1, b"\n")

    def omit_gap(_data, clip, entry):
        del entry["gap"]
        return clip

    counterexample("missing-gap-131073", {snapshot: no_gap}, "missing excerpt gap", "error diagnostic",
                   forge_excerpt=omit_gap)

    tail = branch.ljust(block, b"\n")
    fake_origin = b"\n" * (block + limit) + tail

    def insert_origin(_data, clip, entry):
        entry["records"].insert(0, [block, from_row.decode()])
        return clip

    counterexample("fake-origin-131136", {snapshot: fake_origin}, "record differs from visible excerpt",
                   "snapshot fetch origin or commit", forge_excerpt=insert_origin, pack_error=stale_ledger)

    wrong_tail = head + b"\n" * (limit + 1) + continuation.ljust(block, b"\n")

    def fake_prefix(data, _clip, entry):
        entry["tail_prefix"] = b"unrelated progress".hex()
        return data[:block] + inventory.EXCERPT_MARKER + data[-block:]

    counterexample("fake-tail-prefix-131137", {snapshot: wrong_tail}, "invalid excerpt ledger",
                   "snapshot fetch origin or commit", forge_excerpt=fake_prefix, pack_error=stale_ledger)
    counterexample("unanchored-tail-131137", {snapshot: wrong_tail}, "invalid excerpt tail boundary",
                   "snapshot fetch origin or commit", forge_excerpt=lambda raw, _clip, _entry:
                   raw[:block] + inventory.EXCERPT_MARKER + raw[-block:], pack_error=stale_ledger)
    counterexample("framed-conflicting-branch-131137", {snapshot: wrong_tail},
                   "semantic log record missing from excerpt ledger", "snapshot fetch origin or commit",
                   pack_error=stale_ledger)

    for gap in (limit, limit + 1):
        valid = copy_receipt(root, original, f"gap-origin-{gap}")
        data = b"\n" * block + from_row.ljust(gap, b"\n") + tail
        (valid / "receipt" / snapshot).write_bytes(data)
        bundle, result = verify_and_pack(valid, verify, ci)
        entry = result["log_excerpts"][snapshot]
        require([block, from_row.decode()] in entry["records"] and
                [block + gap, branch.decode()] in entry["records"], "intact fetch offsets across excerpt")
        clipped_tail = (bundle / snapshot).read_bytes()[block + len(inventory.EXCERPT_MARKER):]
        require(clipped_tail == (b"\n" + tail if gap > limit else tail), "aligned tail retains its preceding LF")

    link = b"[54/54] Linking CXX shared module Obfuscator.dylib\n"
    stopped = b"ninja: build stopped: subcommand failed.\n"
    cut_size = 131700

    def across_head(line, shown, *, before=b"", after=b"\n" * block):
        head = before.ljust(block - shown, b"\n")
        gap = cut_size - len(head) - len(line) - len(after)
        require(len(head) == block - shown and 0 < shown < len(line) and gap > 0, "head-cut fixture length")
        return head + line + b"\n" * gap + after

    wrong_branch = branch.replace(HEAD.encode(), b"0" * 40)
    counterexample("head-cut-branch-131700", {snapshot: across_head(wrong_branch, 35, before=fetch)},
                   "unbound record or error at excerpt head cut", "snapshot fetch origin or commit", pack_error=stale_ledger)
    prep_records = b"".join(line for line in prep_bytes.splitlines(keepends=True)
                            if inventory.log_record_kind(prepare, line) or extra_record(prepare, line))
    for label, line, shown in (("ninja", stopped, 18), ("colored-ninja", b"\x1b[31m" + stopped, 3)):
        data = across_head(line, shown, after=prep_records.ljust(block, b"\n"))
        counterexample(f"head-cut-{label}-131700", {prepare: data}, "unbound record or error at excerpt head cut",
                       "error diagnostic in full log")

    for label, line, shown in (("matching-branch", branch, 35), ("ordinary-ambiguous", b"Fetching completed.\n", 1)):
        trial = copy_receipt(root, original, f"head-cut-{label}")
        before = from_row if line == branch else fetch
        data = across_head(line, shown, before=before)
        (trial / "receipt" / snapshot).write_bytes(data)
        bundle, result = verify_and_pack(trial, verify, ci)
        head = (bundle / snapshot).read_bytes().partition(inventory.EXCERPT_MARKER)[0]
        offset = block - shown
        entry = result["log_excerpts"][snapshot]
        require(entry["bytes"] == cut_size and entry["sha256"] == sha_bytes(data), "head-cut original log fingerprint")
        if line == branch:
            require(head == data[:block] and [offset, line.decode()] in entry["records"], "head-cut original row and offset")
        else:
            require(head == data[:offset] and head.endswith(b"\n"), "ambiguous ordinary line uses an LF boundary")

    require(prep_bytes.count(link) == 1, "observer plugin completion fixture")
    failed = prep_bytes.replace(link, stopped)
    counterexample("ninja-failed", {prepare: failed}, "error diagnostic")
    counterexample("ninja-failed-131585", {prepare: padded(failed, 131585)}, "error diagnostic")
    for label, edited in (("missing-plugin-link", prep_bytes.replace(link, b"")),
                          ("wrong-plugin-link", prep_bytes.replace(link, link.replace(b".dylib", b".so"))),
                          ("unfinished-ninja-count", prep_bytes.replace(link, link.replace(b"54/54", b"54/55"))),
                          ("duplicate-plugin-link", prep_bytes + link)):
        counterexample(label, {prepare: edited}, "Ninja plugin build completion")
    hidden_failure = b"progress\n" * 8000 + failed + b"progress\n" * 8000
    counterexample("ninja-failed-in-omitted-middle", {prepare: hidden_failure}, "Ninja plugin build completion",
                   "error diagnostic")
    valid = copy_receipt(root, original, "ninja-complete-131585")
    (valid / "receipt" / prepare).write_bytes(padded(prep_bytes, 131585))
    verify_and_pack(valid, verify, ci)
    print("accepted matching Runtime, anchored fetch rows, head-cut controls and Ninja completion: raw, collect and archive")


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
    require(verify.verify(receipt, REPO, ci_context("workflow_dispatch", "main"))["complete"] is True,
            "default branch dispatch ref")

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


def check_calls(root, receipt, prepare, probe, *, replace_tmp=False):
    """Run the build and probe entry functions up to their macOS process boundaries."""
    work, setup = root / "work", root / "receipt"
    source, target = work / "source", work / "target"
    manifest, sample = source / MANIFEST, source / SAMPLE
    for path in (manifest, sample, target / "debug/xiao-core", target / "release/libxiao_runtime.a"):
        path.parent.mkdir(parents=True, exist_ok=True)
    (work / "roots").mkdir(mode=0o700)
    (setup / "setup").mkdir(parents=True)
    for name in (FIXED, CANDIDATE_LOG, *CANDIDATES.values()):
        shutil.copyfile(receipt / name, setup / name)
    shutil.copyfile(setup / FIXED, manifest)
    sample.write_bytes(b"sample")
    write(setup / SOURCE, {"sample_sha256": sha(sample)})
    builds = []

    def build_process(argv, **kwargs):
        require(kwargs["cwd"] == source and kwargs["env"]["CARGO_TARGET_DIR"] == str(target)
                and kwargs["check"], "build isolation")
        builds.append((argv, sha(manifest)))
        if "xiao-driver" in argv:
            binary = target / "debug/xiao-core"
            binary.write_bytes(MACHO + manifest.read_bytes())
            binary.chmod(0o700)
        if "xiao-runtime" in argv:
            (target / "release/libxiao_runtime.a").write_bytes(b"!<arch>\n" + bytes(4088))
        os.utime(manifest, (1, 1))  # Model elapsed compilation time on coarse clocks.

    with patch.object(subprocess, "run", side_effect=build_process), patch.object(
            subprocess, "check_output", side_effect=["rustc\n", "arm64\n"]):
        prepare.build(REPO, work, setup)
    cargo = ["cargo", "build", "--locked", "--manifest-path", "core/rust/Cargo.toml"]
    driver = cargo + ["--config", "profile.dev.package.sha2.opt-level=3",
                      "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2"]
    fixed = sha(setup / FIXED)
    require(builds == [(["bun", "install", "--frozen-lockfile"], fixed),
                       (driver, sha(setup / CANDIDATES["64"])), (driver, sha(setup / CANDIDATES["65"])),
                       (cargo + ["--release", "-p", "xiao-runtime", "--lib", "-j", "2"], fixed)],
            "actual Bun or Cargo invocation")
    require((setup / "setup/runtime-build.log").read_bytes().startswith(b"R8 Runtime build: "),
            "missing inline Runtime build record")

    # Simulate the Darwin permission boundary even under Windows or UID 0.
    events = []
    parent = work / "roots"
    original = parent.stat().st_mode & 0o777
    first = parent / "00"
    cli = work / "cli"
    tools = {item["role"]: item["path"] for item in load(setup / FIXED)["files"]}
    ambient = os.environ | {"TMPDIR": str(work), "XIAO_HOME": str(work), "XIAO_UNEXPECTED": "ambient"}
    expected_env = {key: value for key, value in ambient.items() if not key.startswith("XIAO_")} | {
        "TMPDIR": str(cli / "tmp"), "XIAO_HOME": str(cli / "home"),
        "XIAO_GLOBAL_CONFIG": str(cli / "home/config.xiao"),
        "XIAO_STDLIB_ROOT": str(source / "stdlib"),
        "XIAO_RUNTIME_LIBRARY": str(target / "release/libxiao_runtime.a"),
        "XIAO_CLANG": tools["clang"], "XIAO_LLVM_AS": tools["llvm-as"],
        "XIAO_LLC": tools["llc"], "XIAO_OPT": tools["opt"],
        "XIAO_R8_MACOS_ROOTS_SOURCE": str(source), "NO_COLOR": "1",
        "PATH": str(Path(tools["opt"]).parent) + os.pathsep + ambient["PATH"],
    }

    def check_env(env, case):
        actual = {key: value for key, value in env.items() if key != "XIAO_CORE_PATH"}
        require(actual == expected_env | {REQUEST_ENV: request_id(work, case)}, "actual CLI or EXE overrides")

    def guarded(operation):
        def access(path, *args, **kwargs):
            if path == first:
                events.append((operation.__name__, path))
                raise PermissionError(DENIED["stat_errno"], "sealed")
            return operation(path, *args, **kwargs)
        return access

    def cli_process(prefix, argv, cli, env):
        case = prefix.name
        events.append(("CLI", case, env["XIAO_CORE_PATH"]))
        check_env(env, case)
        require(cli == work / "cli" and argv == [
            "bun", "--preload", str(work / "request-id.ts"), str(source / "cli/ts/src/main.ts"),
            "build", "sub-iterator.xiao", "-o", "sub-iterator", "-O0", "-sub", "--obf-seed", "1", "--json",
        ], "actual CLI arguments")
        if case != "roots-65":
            payload = b"{}"
            key = sha_bytes(payload)
            binary = MACHO + probe.inventory_probe.MAGIC + len(payload).to_bytes(8, "little") + payload + key.encode()
            (cli / "sub-iterator").write_bytes(binary)
            entry = cli / ".xiao-cache" / DOMAIN / key
            entry.mkdir(parents=True, exist_ok=True)
            (entry / "success.json").write_bytes(payload)
            (entry / "artifact").write_bytes(binary)
        if replace_tmp:
            tmp = Path(env["TMPDIR"])
            (tmp / "a.bc").touch()
            tmp.rename(work / "moved-tmp")
            tmp.mkdir()
        return {"exit": 2 if case == "roots-65" else 0, "seconds": 1, "timed_out": False, "rss_peak_bytes": 1024}

    exe_cases = []

    def exe_process(argv, *, cwd, env, stdout, stderr, timeout):
        case = Path(stdout.name).name.removesuffix(".run.stdout.log")
        prefix = setup / "cases" / case
        require(argv == [cli / "sub-iterator"] and cwd == cli and timeout == 15
                and Path(stdout.name) == prefix.with_suffix(".run.stdout.log")
                and Path(stderr.name) == prefix.with_suffix(".run.stderr.log"), "actual EXE invocation")
        check_env(env, case)
        require(env["XIAO_CORE_PATH"] == str(work / "cores" / CASES[case] / "xiao-core"),
                "actual CLI core selection or access control")
        exe_cases.append(case)
        stdout.write(b"1\n")
        return subprocess.CompletedProcess(argv, 0)

    with (patch.object(subprocess, "check_output", side_effect=[str(source), "arm64\n"]),
          patch.object(subprocess, "run", side_effect=exe_process),
          patch.dict(os.environ, ambient, clear=True),
          patch.object(shutil, "which", return_value="bun"),
          patch.object(probe.inventory_probe, "check_materials"),
          patch.object(probe.inventory_probe, "cli_run", side_effect=cli_process),
          patch.object(probe, "inspect_roots", return_value={}),
          patch.object(os, "stat", guarded(os.stat)),
          patch.object(os, "scandir", guarded(os.scandir)),
          patch.object(Path, "chmod", autospec=True, side_effect=lambda p, mode: events.append((p, mode))),
          patch.object(sys, "stdout")):
        probe.probe(root)
    require(exe_cases == list(CASES) and all(
        (setup / "cases" / f"{case}.run.stdout.log").read_bytes() == b"1\n" for case in CASES),
        "actual EXE invocation or stdout")
    core64, core65 = (str(work / "cores" / profile / "xiao-core") for profile in ("64", "65"))
    denied = [("stat", first), ("scandir", first)]
    require(events == [("CLI", "roots-64", core64), ("CLI", "roots-64-hit", core64),
                       (parent, 0), *denied, ("CLI", "roots-65", core65), *denied, (parent, original)],
            "actual CLI core selection or access control")


def check_call_cases(root, receipt):
    prepare, probe = "prepare-macos-roots", "probe-macos-roots"
    check_calls(root / "calls", receipt, script(prepare), script(probe))
    replaced = root / "probe-replaced-tmp"
    reject(lambda: check_calls(replaced, receipt, script(prepare), script(probe), replace_tmp=True),
           "CLI temporary directory identity changed")
    require((replaced / "work/moved-tmp/a.bc").is_file() and not load(replaced / "receipt/summary.json")["complete"],
            "probe must leave a failed receipt after TMPDIR replacement")
    for index, change in enumerate((('"--locked", ', ''), (', "--frozen-lockfile"', ''))):
        reject(lambda: check_calls(root / f"build-{index}", receipt, script(prepare, change), script(probe)),
               "actual Bun or Cargo invocation")
    for index, change in enumerate((
        ('"XIAO_CORE_PATH": str(core)', '"XIAO_CORE_PATH": str(core_path(work, "64"))'),
        ("parent.chmod(0)", "parent.chmod(0o700)"),
    )):
        reject(lambda: check_calls(root / f"probe-{index}", receipt, script(prepare), script(probe, change)),
               "actual CLI core selection or access control")
    for label, change, expected in (
        ("tmpdir", ('REQUEST_ENV: req}', 'REQUEST_ENV: req, "TMPDIR": str(work)}'), "actual CLI or EXE overrides"),
        ("exe", ('subprocess.run([output],', 'subprocess.run(["true"],'), "actual EXE invocation"),
        ("no-exe", ("subprocess.run([output], cwd=cli, env=case_env, stdout=stdout, stderr=stderr,\n"
                    "                                                 timeout=15).returncode", "0"),
         "actual EXE invocation or stdout"),
    ):
        reject(lambda: check_calls(root / f"probe-{label}", receipt, script(prepare), script(probe, change)), expected)


def check_residue_scan(root):
    probe = script("probe-macos-roots")
    cli = root / "scan"
    tmp = cli / "tmp"
    tmp.mkdir(parents=True, mode=0o700)
    allocated = probe.tmp_identity(tmp, tmp.lstat())
    output = cli / "sub-iterator"

    def state():
        return probe.state(cli, output, allocated)[0]

    require(state()["residue"] == [], "stable empty TMPDIR")
    for name in ("x.ll", "x.bc", ".xiao-obf-stage"):
        (tmp / name).touch()
    require(len(state()["residue"]) == 3, "missing staging files")
    scandir = os.scandir

    def denied(path):
        if Path(path) == tmp:
            raise PermissionError("denied cli/tmp")
        return scandir(path)

    with patch.object(os, "scandir", side_effect=denied):
        try:
            state()
        except PermissionError as error:
            require("denied cli/tmp" in str(error), "expected traversal error")
        else:
            raise ValueError("accepted unreadable cli/tmp as empty")

    if os.name == "posix" and os.geteuid() != 0:
        tmp.chmod(0o000)
        try:
            state()
        except PermissionError as error:
            require(error.errno == DENIED["scandir_errno"], "expected filesystem permission error")
        else:
            raise ValueError("accepted actual unreadable cli/tmp as empty")
        finally:
            tmp.chmod(0o700)
        require(len(state()["residue"]) == 3, "expected staging files after restoring permissions")

    real = root / "real-tmp"
    tmp.rename(real)
    try:
        tmp.symlink_to(real, target_is_directory=True)
    except OSError as error:
        if os.name != "nt" or error.winerror != 1314:
            raise
        accepted(run(["cmd.exe", "/d", "/c", "mklink", "/J", str(tmp), str(real)]))
    try:
        require((tmp / "x.bc").is_file() and real.stat().st_dev == cli.stat().st_dev,
                "same-device temporary-directory replacement")
        reject(state, "CLI temporary directory")
    finally:
        tmp.rmdir() if tmp.is_junction() else tmp.unlink()
    reject(state, "CLI temporary directory")
    tmp.touch()
    reject(state, "CLI temporary directory")
    tmp.unlink()
    real.rename(tmp)
    for path in tmp.iterdir():
        path.unlink()
    require(state()["residue"] == [], "restored stable empty TMPDIR")
    (tmp / "a.bc").touch()
    moved = root / "moved-tmp"
    tmp.rename(moved)
    tmp.mkdir()
    info = tmp.lstat()
    require((moved / "a.bc").is_file() and info.st_dev == allocated[0] and info.st_ino != allocated[1]
            and not any(tmp.iterdir()), "same-device TMPDIR inode replacement fixture")
    reject(state, "CLI temporary directory identity changed")
    print("accepted stable TMPDIR and rejected same-device TMPDIR replacement")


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


def check_handoff():
    url = f"https://github.com/{REPOSITORY}/actions/runs/50807949487"

    def validate(text):
        first, _, future = text.partition("## 后续重采条件")
        require(f"]({url})" in first and "已移除" in first and "workflow_dispatch" in first
                and all(token in future for token in ("C121", "默认分支 \x60main\x60", "\x60workflow_dispatch\x60",
                                                        "经授权", "\x60release_authorized=false\x60", "run URL")),
                "first run or recollection handoff")

    readme = (HERE / "README.md").read_text(encoding="utf-8")
    validate(readme)
    validate((HERE / "commands.md").read_text(encoding="utf-8"))
    reject(lambda: validate(readme.replace(url, "")), "first run")
    reject(lambda: validate(readme.partition("## 后续重采条件")[0]), "recollection handoff")


def main():
    require_unoptimized()
    check_workflow_cases()
    check_handoff()
    check_fixed_inputs(REPO, HEAD)
    for path in (p for p in HERE.iterdir() if p.is_file()):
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
        check_manifests_and_sdk(root, verify, ci)
        check_materials_and_nodes(root, receipt, verify, ci)
        check_source_and_build_logs(root, receipt, verify, ci)
        check_logs(root, receipt, verify, ci)
        original = historical_receipt(REPO, ASSETS, ARCHIVE_COMMIT, root / "macos-v1")
        check_review_receipts(root, verify, original)
        check_archives(root, receipt, verify, ci)
        check_residue_scan(root)
        check_call_cases(root, receipt)
        check_cleanup(root, ci)
        check_entrypoints(root)
    print("23C-R8-MACOS-ROOTS contract passed (REVIEW-49 through REVIEW-52, no new macOS CLI run)")


if __name__ == "__main__":
    main()
