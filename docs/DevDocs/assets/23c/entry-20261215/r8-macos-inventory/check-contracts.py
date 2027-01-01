"""Check the macOS workflow and receipt contract using disposable copies."""

import importlib.util
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
import tracemalloc
from pathlib import Path, PurePosixPath

sys.dont_write_bytecode = True

import yaml

from contract_fixtures import check_fixed_inputs, historical_receipt
from finalize import cleanup, collect
from r8_contract import (CANDIDATE, CASES, CORE_BUILD_PREFIX, DOMAIN, EXCERPT_MARKER, FILE_LIMIT, FIXED,
                         HEAD, LOG_BLOCK, LOG_LIMIT, MAX_BYTES, MAX_DEPTH, MAX_ENTRIES, MAX_LOOKUPS,
                         MAX_ROOTS, MTIME_SCHEMA, PRELOAD, SCHEMA, STEPS, core_record, git_blob, json_bytes, load, parse_json,
                         request_id, require, require_unoptimized, sha, sha_bytes, write)

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
ASSETS = HERE.relative_to(REPO).as_posix()
WORKFLOW = ".github/workflows/ollvm-macos-r8.yml"
ARCHIVE_COMMIT = "76e6153f2dd60239eadc31eef362fb14a5e6922a"
CORE_LOG = "setup/core-build.log"
SCRIPT_SHA256 = {
    "initialize": "231fac9c27873aac1ea266f5e9f2d58462ae64c6aa5d33c58c518d28fdc8b035",
    "snapshot": "38db374bb1d83e5b9957338e09994cd17b975e4b9836f5043d30880175f26ab9",
    "prepare": "23c8c2b035e4ba6cd8995d3a0af09ad7c35d240355af603d7dca8781070d071d",
    "build": "69c9e7f88f6524cd3e17ac707199ade8f2cabd3a536c20c564dcaf4a32d74c82",
    "probe": "2950aa0783f930e92c322d0dbc8284a49a1b65a8cbcd045d94c31195fd73017f",
    "cleanup": "26c4d47b77390f0778a02bf66f352aff4838d52a3a9e1a5c2bde466220a5c04d",
    "verify": "1aca906bc760232513a325ebdf7c28cd4771a4c9edf6ca845ab0eb75537f1318",
    "finalize": "3ec61bf1c144ca85de90017f9b44c7d01a42a69ef58aab7d74ed6acadbe41b18",
}
MACHO_HEADER = bytes.fromhex("cffaedfe0c0000010000000002000000") + bytes(16)


def script(name):
    spec = importlib.util.spec_from_file_location(name, HERE / f"{name}.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def workflow_yaml(text):
    class UniqueLoader(yaml.BaseLoader):
        def construct_mapping(self, node, deep=False):
            result = {}
            for key_node, value_node in node.value:
                key = self.construct_object(key_node, deep=deep)
                require(key not in result, f"duplicate workflow key: {key}")
                result[key] = self.construct_object(value_node, deep=deep)
            return result

    return yaml.load(text, Loader=UniqueLoader)


def check_workflow(text):
    workflow = workflow_yaml(text)
    require(workflow["on"] == {"workflow_dispatch": ""}, "workflow must be dispatch-only")
    require(set(workflow) == {"name", "on", "permissions", "concurrency", "jobs"}
            and workflow["permissions"] == {"contents": "read"}
            and workflow["concurrency"] == {
                "group": "ollvm-macos-r8-\x24{{ github.ref }}", "cancel-in-progress": "false"},
            "workflow permissions or execution settings")
    require(set(workflow["jobs"]) == {"macos-r8-arm64"}, "workflow jobs")
    job = workflow["jobs"]["macos-r8-arm64"]
    env = {"CARGO_BUILD_JOBS": "2", "CARGO_INCREMENTAL": "0", "PYTHONDONTWRITEBYTECODE": "1",
           "R8_SCRIPTS": ASSETS}
    require(set(job) == {"runs-on", "timeout-minutes", "env", "steps"}
            and job["runs-on"] == "macos-15" and job["timeout-minutes"] == "120" and job["env"] == env,
            "runner, timeout or environment")

    steps = job["steps"]
    actions = {
        0: {"uses": "actions/checkout@v7", "with": {"fetch-depth": "1", "persist-credentials": "true"}},
        2: {"uses": "dtolnay/rust-toolchain@1.96.0"},
        3: {"uses": "oven-sh/setup-bun@v2", "with": {"bun-version": "1.4.5"}},
        11: {"uses": "actions/upload-artifact@v6", "if": "\x24{{ always() && steps.finalize.outcome == 'success' }}",
             "with": {"name": "ollvm-macos-r8-\x24{{ github.run_id }}-\x24{{ github.run_attempt }}",
                      "path": "\x24{{ env.R8_ROOT }}/upload", "if-no-files-found": "error", "retention-days": "30"}},
    }
    require(len(steps) == len(SCRIPT_SHA256) + len(actions), "workflow step count")
    for index, expected in actions.items():
        require(steps[index] == expected, f"workflow action {expected['uses']}")
    shell_steps = [step for index, step in enumerate(steps) if index not in actions]
    timeouts = dict(zip((*STEPS, "finalize"), ("5", "32", "34", "35", "3", "3", "3"), strict=True))
    for step, (phase, digest) in zip(shell_steps, SCRIPT_SHA256.items(), strict=True):
        expected = {"shell": "bash"}
        if phase != "initialize":
            expected.update({"id": phase, "timeout-minutes": timeouts[phase]})
        if phase in ("cleanup", "finalize"):
            expected["if"] = "\x24{{ always() && env.R8_ROOT != '' }}"
        if phase == "finalize":
            expected["env"] = {f"{key.upper()}_OUTCOME": "\x24{{ steps." + key + ".outcome }}" for key in STEPS}
        require({key: value for key, value in step.items() if key not in ("name", "run")} == expected,
                f"{phase}: workflow step metadata")
        require(sha_bytes(step["run"].encode()) == digest, f"{phase}: workflow shell commands")
    return next(step["run"] for step in shell_steps if step.get("id") == "verify"), shell_steps


def check_source():
    inputs = "core/rust/crates/xiao-codegen-llvm/src/obfuscation"
    source = git_blob(REPO, f"{inputs}/inputs.rs").decode()
    for value in (f"INVENTORY_ENTRIES: usize = {MAX_ENTRIES:_}", f"INVENTORY_DEPTH: usize = {MAX_DEPTH}",
                  "INVENTORY_BYTES: u64 = 2 * 1024 * 1024 * 1024", f"SEARCH_ROOTS_MAX: usize = {MAX_ROOTS}"):
        require(value in source, value)
    budget = git_blob(REPO, f"{inputs}/identity_budget.rs").decode()
    require(f"MAX_LOOKUPS: usize = {MAX_LOOKUPS:_}" in budget and MAX_BYTES == 2_147_483_648, "lookup or byte limit")
    require(budget.index("if metadata.len() > self.max_bytes - self.bytes") < budget.index("File::open(path)"),
            "byte limit must precede opening the input")


def check_handoff(text):
    handoff = text.split("## 自检与交接\n", 1)[1]
    require(all(token in handoff for token in ("仅保留 \x60workflow_dispatch\x60", "默认分支 \x60main\x60",
                                                "经授权", "\x60release_authorized=false\x60"))
            and "提交并推送 \x60codex/23a-ollvm-probe\x60 后触发" not in handoff, "dispatch handoff")


def rejects(label, action, message):
    try:
        action()
    except ValueError as error:
        require(message in str(error), f"{label}: expected {message!r}, got {error}")
    else:
        raise ValueError(f"accepted {label}")
    print(f"rejected {label}")


def checked(argv, **kwargs):
    return subprocess.run(argv, capture_output=True, timeout=120, **kwargs)


def cli(verify_receipt, repo=REPO, *options, optimize=None):
    return checked([sys.executable, "-B", *([optimize] if optimize else []),
                    str(HERE / "verify-macos-r8.py"), "--repo", str(repo), "--receipt", str(verify_receipt), *options])


def reindex(receipt, *names):
    index_file = receipt / "index.json"
    index = load(index_file)
    for name in names:
        path = receipt / name
        index[name] = {"bytes": path.stat().st_size, "sha256": sha(path)}
    write(index_file, index)


def edit(receipt, name, change):
    path = receipt / name
    value = load(path)
    change(value)
    write(path, value)


def rewrite_response(receipt, case, change):
    path = receipt / "cases" / f"{case}.stdout.log"
    response = load(path)
    change(response)
    path.write_bytes((json.dumps(response, ensure_ascii=False, separators=(",", ":")) + "\n").encode())


def rewrite_identity(receipt, summary, change):
    identity = load(receipt / "identity.json")
    change(identity)
    payload = json.dumps(identity, sort_keys=True, separators=(",", ":"), ensure_ascii=False).encode()
    (receipt / "identity.json").write_bytes(payload)
    old_success = load(receipt / "success.json")
    old_key, key = old_success["key"], sha_bytes(payload)
    write(receipt / "success.json", old_success | {"identity": identity, "key": key})
    cache_root = f"{DOMAIN}/{key}"
    for row in summary["records"]:
        for side in ("before", "after"):
            state = row[side]
            if state["identity_sha256"] is not None:
                state.update(identity_sha256=key, cache_dirs=[DOMAIN, cache_root], cache_files={
                    f"{cache_root}/artifact": old_success["exe_sha256"],
                    f"{cache_root}/success.json": sha(receipt / "success.json"),
                })
                if "cache_metadata" in state:
                    state["cache_metadata"] = {name.replace(old_key, key): info
                                               for name, info in state["cache_metadata"].items()}
                    state["cache_metadata"][f"{cache_root}/success.json"]["bytes"] = (receipt / "success.json").stat().st_size
        if row["case"].startswith("baseline-"):
            def update_result(response):
                value = parse_json(response["value"]["value"])
                response["value"]["value"] = json.dumps(value | {"identity_sha256": key})
            rewrite_response(receipt, row["case"], update_result)
    write(receipt / "summary.json", summary)


def fixture(root, verify, original):
    receipt = root / "receipt"
    shutil.copytree(original, receipt)
    for name in ("index.json", "ci.json", "verify.log", "verification.json"):
        (receipt / name).unlink()
    summary = load(receipt / "summary.json")
    previous = summary["work"]
    work = str(PurePosixPath(previous).parent.with_name("23c-r8-macos-90001-1.AbCd00") / "work")
    for name in (FIXED, CANDIDATE, "setup/prepare.log", CORE_LOG, "setup/runtime-build.log"):
        file = receipt / name
        file.write_bytes(file.read_bytes().replace(str(PurePosixPath(previous).parent).encode(),
                                                  str(PurePosixPath(work).parent).encode()))
    summary = parse_json(json_bytes(summary).replace(previous.encode(), work.encode()))
    summary["fixed_manifest_sha256"] = sha(receipt / FIXED)
    edit(receipt, "setup/host.json", lambda host: host.update(manifest_sha256=summary["fixed_manifest_sha256"]))
    write(receipt / "cleanup.json", {"work": work, "removed": True})
    rustc = (f"{verify.RUSTC_VERSION}\nbinary: rustc\ncommit-hash: {verify.RUSTC_COMMIT}\n"
             "commit-date: 2026-05-25\nhost: aarch64-apple-darwin\nrelease: 1.96.0\nLLVM version: 22.1.2\n")
    tools = receipt / "setup/tools.txt"
    tools.write_bytes(tools.read_bytes().replace((verify.RUSTC_VERSION + "\n").encode(), rustc.encode()))
    core = root / "xiao-core"
    candidate = (receipt / CANDIDATE).read_bytes()
    core.write_bytes(MACHO_HEADER + candidate)
    summary.update(schema_version=SCHEMA, core=core_record(core, candidate),
                   request_preload_sha256=sha(HERE / "request-id.ts"))
    summary["argv"][1:1] = ["--preload", f"{work}/source/{PRELOAD}"]
    build_log = receipt / CORE_LOG
    build_log.write_bytes(build_log.read_bytes() + CORE_BUILD_PREFIX.encode() + json.dumps({
        "source_commit": HEAD, "core": summary["core"], "rustc_verbose": rustc,
    }).encode() + b"\n")
    rewrite_identity(receipt, summary, lambda identity: identity.update(core_sha256=summary["core"]["sha256"]))

    mtime = 1_797_800_000_000_000_000
    exe_size = 4096 + (receipt / "identity.json").stat().st_size
    progress = []
    for index, row in enumerate(summary["records"]):
        case = row["case"]
        row["request_id"] = req = request_id(work, case)
        rewrite_response(receipt, case, lambda response: response.update(request_id=req))
        for side in ("before", "after"):
            state = row[side]
            if state["exe_sha256"] is None:
                state.update(exe=None, cache_metadata={})
                continue
            published = index > 1 or (index == 1 and side == "after")
            state["exe"] = {"type": "file", "bytes": exe_size, "inode": 201 if published else 200,
                            "ctime_ns": mtime + 2 if published else mtime,
                            "mtime_ns": mtime + 2 if published else mtime}
            state["cache_metadata"] = {
                name: {"type": "directory", "inode": 100 + i, "mtime_ns": mtime, "ctime_ns": mtime}
                for i, name in enumerate([".", *state["cache_dirs"]])
            } | {
                name: {"type": "file", "inode": 110 + i, "mtime_ns": mtime, "ctime_ns": mtime,
                       "bytes": exe_size if name.endswith("artifact") else (receipt / "success.json").stat().st_size}
                for i, name in enumerate(state["cache_files"])
            }
        progress.append(f"{case} {row['exit']} {row['seconds']} {row['rss_peak_bytes']} {req}")
    (receipt / "probe.log").write_bytes(("\n".join(progress) + "\n").encode())
    write(receipt / "summary.json", summary)
    return receipt


def check_workflow_regressions(text, shell_steps):
    for step in shell_steps:
        result = checked(["bash", "-n"], input=step["run"].encode())
        require(result.returncode == 0, result.stderr.decode(errors="replace"))
    check_source()
    check_handoff((HERE / "README.md").read_text(encoding="utf-8"))
    old = git_blob(REPO, f"{ASSETS}/README.md", ARCHIVE_COMMIT).decode()
    rejects("C121 historical push handoff", lambda: check_handoff(old), "dispatch handoff")
    push = git_blob(REPO, WORKFLOW, "d817fddd").decode().split("on:\n", 1)[1].split("\npermissions:", 1)[0]
    historical = text.replace("on:\n  workflow_dispatch:\n", f"on:\n{push}", 1)
    rejects("C119 historical push trigger", lambda: check_workflow(historical), "dispatch-only")
    for phase, old_command, new_command in (
        ("snapshot", "prepare-macos-r8.py\" snapshot", "prepare-macos-r8.py\" candidate"),
        ("prepare", 'python3 "$source/$recipe"', 'true "$source/$recipe"'),
        ("build", "bun install --frozen-lockfile", "bun install"),
        ("probe", 'python3 "$R8_SCRIPTS/probe-macos-r8.py"', 'true "$R8_SCRIPTS/probe-macos-r8.py"'),
        ("verify", 'python3 "$R8_SCRIPTS/verify-macos-r8.py"', 'true "$R8_SCRIPTS/verify-macos-r8.py"'),
        ("cleanup", 'python3 "$R8_SCRIPTS/finalize.py" cleanup', 'true "$R8_SCRIPTS/finalize.py" cleanup'),
        ("finalize", 'python3 "$R8_SCRIPTS/finalize.py" collect', 'true "$R8_SCRIPTS/finalize.py" collect'),
        ("verify", 'cat "$receipt/verify.log" || true', 'cat "$receipt/verify.log"'),
        ("upload", "if-no-files-found: error", "if-no-files-found: ignore"),
    ):
        require(old_command in text, f"workflow mutation did not apply: {phase}")
        rejects(f"C119/C123 {phase} command drift",
                lambda: check_workflow(text.replace(old_command, new_command, 1)), phase)
    duplicate = text.replace("  workflow_dispatch:\n", "  workflow_dispatch:\n  workflow_dispatch:\n", 1)
    rejects("C119 duplicate trigger", lambda: check_workflow(duplicate), "duplicate workflow key")


def check_archive_cases(root, verify, original):
    expected = verify.verify_archive(original, REPO)
    require(verify.verify(original, REPO) == expected, "raw historical receipt differs")
    for key, value in (("repository", "invalid/repository"), ("sha", "0" * 40), ("run_id", "000"),
                       ("run_attempt", "999"), ("source_commit", "0" * 40), ("event", "workflow_dispatch"),
                       ("ref", "refs/heads/main"), ("runner", {"os": "macOS", "arch": "X64"}),
                       ("outcomes", dict.fromkeys(STEPS, "failure")), ("omitted_oversize", {"summary.json": FILE_LIMIT}),
                       ("log_excerpts", {CORE_LOG: FILE_LIMIT})):
        target = root / f"ci-{key}"
        shutil.copytree(original, target)
        edit(target, "ci.json", lambda ci: ci.update({key: value}))
        reindex(target, "ci.json")
        rejects(f"C116 CI {key} with rebuilt index", lambda: verify.verify_archive(target, REPO), "CI")
    target = root / "ci-duplicate"
    shutil.copytree(original, target)
    path = target / "ci.json"
    path.write_bytes(path.read_bytes().replace(b'  "run_id":', b'  "run_id": "000",\n  "run_id":'))
    reindex(target, "ci.json")
    rejects("C116 duplicate CI key", lambda: verify.verify_archive(target, REPO), "duplicate JSON key")
    target = root / "index-tamper"
    shutil.copytree(original, target)
    path = target / "verify.log"
    path.write_bytes(path.read_bytes() + b"\n")
    rejects("changed artifact without reindex", lambda: verify.verify_archive(target, REPO), "artifact digest")
    reindex(target, "verify.log")
    rejects("C116 changed artifact with rebuilt index", lambda: verify.verify_archive(target, REPO), "trusted archive index")
    (target / "extra.log").write_bytes(b"extra\n")
    rejects("unindexed file", lambda: verify.verify_archive(target, REPO), "unindexed")
    (target / "index.json").unlink()
    result = cli(target)
    require(result.returncode == 1 and not result.stdout, "missing artifact index was accepted")

    target = root / "optimized"
    shutil.copytree(original, target)
    edit(target, "setup/source.json", lambda source: source.update(archive_sha256="0" * 64))
    rewrite_response(target, "inventory-depth", lambda response: response["error"].update(phase="bad"))
    edit(target, "summary.json", lambda s: s["records"][-1]["after"].update(residue=["pending.ll"]))
    for option in ("-O", "-OO"):
        for mode in ((), ("--raw",)):
            result = cli(target, REPO, *mode, optimize=option)
            require(result.returncode == 1 and not result.stdout and b"without optimization" in result.stderr,
                    f"{option} {mode} bypassed CLI verification")
        result = checked([sys.executable, "-B", option, str(HERE / "check-contracts.py")])
        require(result.returncode == 1 and not result.stdout and b"without optimization" in result.stderr,
                f"{option} bypassed the contract")
        print(f"rejected C115 {option} archive, raw and contract")


def swap_rejections(receipt, swap_recorded=False):
    first, last = (receipt / f"cases/inventory-{kind}.stdout.log" for kind in ("entries", "bytes"))
    left, right = first.read_bytes(), last.read_bytes()
    first.write_bytes(right)
    last.write_bytes(left)
    if swap_recorded:
        def swap(summary):
            first, last = summary["records"][2], summary["records"][-1]
            first["request_id"], last["request_id"] = last["request_id"], first["request_id"]
        edit(receipt, "summary.json", swap)


def remove_materials(receipt):
    roles = {"sdk-config", "dependency"}
    for name in (FIXED, CANDIDATE):
        edit(receipt, name, lambda manifest: manifest.update(files=[
            item for item in manifest["files"] if item["role"] not in roles]))
    edit(receipt, "setup/host.json", lambda host: host.update(manifest_sha256=sha(receipt / FIXED)))
    summary = load(receipt / "summary.json")
    summary["fixed_manifest_sha256"] = sha(receipt / FIXED)
    summary["core"]["embedded_manifest_sha256"] = sha(receipt / CANDIDATE)
    rewrite_identity(receipt, summary, lambda identity: identity["tools"].update(files=[
        item for item in identity["tools"]["files"] if item["role"] not in roles]))


def change_core(receipt):
    summary = load(receipt / "summary.json")
    summary["core"]["sha256"] = "1" * 64
    rewrite_identity(receipt, summary, lambda identity: identity.update(core_sha256="1" * 64))


def replace_bytes(receipt, name, old, new):
    path = receipt / name
    data = path.read_bytes()
    require(old in data, f"mutation did not apply: {name}")
    path.write_bytes(data.replace(old, new, 1))


def check_raw_cases(root, verify, current, original):
    def link(receipt, key, value):
        edit(receipt, "setup/linker-identity.json", lambda item: item.update({key: value}))

    def publication(receipt, **fields):
        def mutate(response):
            value = parse_json(response["value"]["value"])
            response["value"]["value"] = json.dumps(value | fields)
        rewrite_response(receipt, "baseline-miss", mutate)

    def sdk_record(receipt, shorten=False):
        def mutate(identity):
            files = identity["runtime_link_inputs"]["sdk_crt_search_inputs"][1]["files"]
            files[0 if shorten else 2:len(files) if shorten else 3] = ["../invalid"]
        rewrite_identity(receipt, load(receipt / "summary.json"), mutate)

    trials = [
        ("C115 wrong source tar", original, lambda p: edit(p, "setup/source.json",
            lambda src: src.update(archive_sha256="0" * 64)), "pinned Git archive"),
        ("C117 LLD resolved path", original, lambda p: link(p, "resolved_path", "/tmp/lld"), "fixed LLD"),
        ("C117 LLD bottle digest", original, lambda p: edit(p, "setup/linker-identity.json",
            lambda obj: obj["source"].update(bottle_sha256="0" * 64)), "fixed LLD"),
        ("C117 host LLVM bottle digest", original, lambda p: edit(p, "setup/host.json",
            lambda obj: obj["bottle"].update(sha256="0" * 64)), "fixed host LLVM bottle"),
        ("C117 changed rustc commit", original, lambda p: replace_bytes(p, "setup/tools.txt", b"ac68faa20", b"deadbeef0"), "prepared rustc"),
        ("C117 changed rustc host", current, lambda p: replace_bytes(p, "setup/tools.txt",
            b"host: aarch64-apple-darwin", b"host: x86_64-apple-darwin"), "prepared rustc full commit or host"),
        ("C117 rustc build record disagrees", current, lambda p: replace_bytes(p, CORE_LOG,
            b"host: aarch64-apple-darwin", b"host: x86_64-apple-darwin"), "core build digest, size, candidate or rustc"),
        ("C117 duplicate manifest key", original, lambda p: replace_bytes(p, FIXED,
            b'  "llvm":', b'  "llvm": "wrong",\n  "llvm":'), "duplicate JSON key"),
        ("C117 omitted sdk-config/dependencies", current, remove_materials, "fixed material roles"),
        ("C117 historical coordinated core digest", original, change_core, "archived core and candidate digest"),
        ("C117 new coordinated core digest", current, change_core, "core build digest, size"),
        ("C117 impossible core size", current, lambda p: edit(p, "summary.json", lambda s: s["core"].update(bytes=1)), "core format or size"),
        ("C117 edited core size", current, lambda p: edit(p, "summary.json", lambda s: s["core"].update(bytes=s["core"]["bytes"] + 1)),
            "core build digest, size"),
        ("C117 32-bit big-endian ELF identity", current, lambda p: rewrite_identity(p, load(p / "summary.json"),
            lambda identity: identity.update(target="triple=aarch64-apple-darwin;pointer_width=32;endian=Big;format=Elf")),
            "EXE identity target"),
        ("C117 shortened SDK inventory", original, lambda p: sdk_record(p, True), "1030 files"),
        ("C117 illegal SDK inventory record at correct count", original, sdk_record, "invalid SDK inventory file record"),
        ("C118 swapped historical rejections", original, swap_rejections, "CLI request ID"),
        ("C118 swapped new rejections and recorded IDs", current, lambda p: swap_rejections(p, True), "recorded request ID"),
        ("C118 wrong diagnostic stage", original, lambda p: rewrite_response(p, "inventory-depth",
            lambda response: response["error"].update(phase="identity-resource-budget")), "rejection structure"),
        ("C118 nonempty CLI stderr", original, lambda p: (p / "cases/inventory-entries.stderr.log").write_bytes(b"unexpected\n"),
            "nonempty CLI stderr"),
        ("C118 wrong operation", original, lambda p: rewrite_response(p, "baseline-hit",
            lambda response: response.update(operation="parse")), "result structure"),
        ("C118 wrong domain", current, lambda p: publication(p, domain="other"), "obfuscation publication"),
        ("C118 wrong pipeline", current, lambda p: publication(p, pipeline="other"), "obfuscation publication"),
        ("C118 rejection with publication", current, lambda p: rewrite_response(p, "inventory-depth",
            lambda response: response.update(report={"published": True})), "rejection structure"),
        ("C118 probe progress contradicts receipt", original, lambda p: replace_bytes(p, "probe.log", b"baseline-hit 0", b"baseline-hit 2"),
            "probe.log contradicts"),
        ("C118 verify stdout contradicts receipt", original, lambda p: replace_bytes(p, "verify.log", b'"complete": true', b'"complete": false'),
            "verify.log contradicts"),
        ("wrong sparse allocation", current, lambda p: edit(p, "summary.json",
            lambda s: s["records"][-1]["fixture"].update(allocated_bytes=FILE_LIMIT)), "sparse allocation"),
        ("wrong RSS peak", current, lambda p: edit(p, "summary.json",
            lambda s: s["records"][-1].update(rss_peak_bytes=8192)), "RSS samples or peak"),
        ("missing cleanup", current, lambda p: edit(p, "cleanup.json", lambda c: c.update(removed=False)), "runner work cleanup"),
        ("wrong executable stderr", current, lambda p: (p / "cases/inventory-depth.run.stderr.log").write_bytes(b"unexpected\n"),
            "EXE run streams"),
        ("candidate material drift", current, lambda p: edit(p, CANDIDATE, lambda c: c["files"].pop()), "candidate must only prepend"),
    ]
    for key, value in (("exe_sha256", "a" * 64), ("identity_sha256", "b" * 64), ("cache_files", {}),
                       ("residue", ["tmp/input.ll"]), ("residue", [".xiao-obf-pending"])):
        trials.append((f"changed {key}: {value}", original,
                       lambda p, k=key, v=value: edit(p, "summary.json", lambda s: s["records"][-1]["after"].update({k: v})),
                       "EXE, identity, cache or staging changed"))
    for index, (label, base, mutate, message) in enumerate(trials):
        target = root / f"raw-{index}"
        shutil.copytree(base, target)
        mutate(target)
        rejects(label, lambda: verify.verify(target, REPO), message)


def check_autocrlf(root):
    target = root / "autocrlf-checkout"
    result = checked(["git", "clone", "--quiet", "--shared", "--no-checkout", str(REPO), str(target)])
    require(result.returncode == 0, result.stderr.decode(errors="replace"))
    def git(*args, **kwargs):
        result = checked(["git", "-C", str(target), *args], **kwargs)
        require(result.returncode == 0, result.stderr.decode(errors="replace"))
        return result.stdout

    git("config", "core.autocrlf", "true")
    git("config", "core.safecrlf", "false")
    git("sparse-checkout", "set", "--no-cone", f"/{ASSETS}/")
    git("switch", "--quiet", "--detach", ARCHIVE_COMMIT)
    files = git("ls-files", "-z", "--", f"{ASSETS}/macos-v1").decode().rstrip("\0").split("\0")
    require(len(files) == 49, "fixed archived file count")
    suspect = target / ASSETS / "macos-v1"
    require(b"\r\n" in (suspect / "index.json").read_bytes(), "C120 old checkout must contain CRLF")
    git("switch", "--quiet", "--detach", "54c7629f")
    upgraded = cli(suspect, target)
    require(upgraded.returncode == 1 and b"CRLF in receipt" in upgraded.stderr and b"README.md" in upgraded.stderr,
            "C126 upgraded autocrlf checkout did not report the refresh hint")

    readme = (HERE / "README.md").read_text(encoding="utf-8")
    refresh = [shlex.split(line) for line in readme.splitlines()
               if line.startswith(("git diff --cached", "git diff --exit-code", "git rm --cached",
                                   "git restore --source=HEAD", "git ls-files --eol --"))]
    require(len(refresh) == 5, "README receipt refresh commands")
    sample = suspect / "setup/source.json"
    original = sample.read_bytes()
    sample.write_bytes(original + b"edited evidence\n")
    result = checked(["git", "-C", str(target), *refresh[1][1:]])
    require(result.returncode == 1, "README refresh guard accepted changed evidence content")
    sample.write_bytes(original)
    for _, *args in refresh:
        eol = git(*args)
    require(sum(b"w/lf" in line or b"w/none" in line for line in eol.splitlines()) == 49
            and b"w/crlf" not in eol, "README refresh left CRLF")
    for name in files:
        require((target / name).read_bytes() == git_blob(REPO, name, ARCHIVE_COMMIT), name)
    result = cli(suspect, target)
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr.decode(errors="replace"))
    print("C126 core.autocrlf=true upgrade: exit 1 with refresh hint; README refresh restored 49 original files, exit 0")
    fresh = root / "fresh-files"
    fresh.mkdir()
    names = b"\0".join(name.encode() for name in files) + b"\0"
    git("checkout-index", f"--prefix={fresh.as_posix()}/", "-z", "--stdin", input=names)
    require(all((fresh / name).read_bytes() == (target / name).read_bytes() for name in files)
            and cli(fresh / ASSETS / "macos-v1", target).returncode == 0,
            "C120 checkout with attributes")


def archive_env(verify, ref="refs/heads/main"):
    return {**{f"{phase.upper()}_OUTCOME": "success" for phase in STEPS},
            "GITHUB_SHA": "1" * 40, "GITHUB_EVENT_NAME": "workflow_dispatch", "GITHUB_REF": ref,
            "GITHUB_REPOSITORY": verify.ARCHIVE_RUN["repository"], "GITHUB_RUN_ID": "90001",
            "GITHUB_RUN_ATTEMPT": "1", "RUNNER_OS": "macOS", "RUNNER_ARCH": "ARM64"}


def pack_verified(root, verify):
    receipt = root / "receipt"
    result = verify.verify(receipt, REPO)
    write(receipt / "verification.json", result)
    write(receipt / "verify.log", result)
    collect(root, archive_env(verify))
    return root / "upload"


def check_schema_compatibility(root, receipt, original):
    revision = "54c7629f"
    scripts = root / "parent" / ASSETS
    scripts.mkdir(parents=True)
    for name in ("check-contracts.py", "r8_contract.py", "verify-macos-r8.py", "finalize.py", "request-id.ts"):
        (scripts / name).write_bytes(git_blob(REPO, f"{ASSETS}/{name}", revision))
    shutil.copytree(original, scripts / "macos-v1")
    prior = root / "parent-capture"
    generate = """
from pathlib import Path
import os
import runpy
import sys

scripts, capture, repo = map(Path, sys.argv[1:])
sys.path.insert(0, str(scripts))
checks = runpy.run_path(str(scripts / "check-contracts.py"))
verify = checks["script"]("verify-macos-r8")
receipt = checks["fixture"](capture, verify)
proof = verify.verify(receipt, repo)
checks["write"](receipt / "verify.log", proof)
checks["write"](receipt / "verification.json", proof)
checks["collect"](capture, os.environ)
bundle = capture / "upload"
checks["require"](verify.verify_archive(bundle, repo, checks["sha"](bundle / "index.json")) == proof,
                  "parent archive verification")
"""
    verify = script("verify-macos-r8")
    result = checked([sys.executable, "-B", "-c", generate, str(scripts), str(prior), str(REPO)],
                     env=os.environ | archive_env(verify, verify.ARCHIVE_RUN["ref"]))
    require(result.returncode == 0, f"parent fixture: {result.stderr!r}")
    old = prior / "receipt"
    summary = load(old / "summary.json")
    require(summary["schema_version"] == MTIME_SCHEMA
            and set(summary["records"][0]["after"]["exe"]) == {"type", "bytes", "mtime_ns"},
            "expected parent schema 2 without inode/ctime")
    bundle = prior / "upload"
    for target, options in ((old, ["--raw"]), (bundle, ["--trusted-index-sha256", sha(bundle / "index.json")])):
        result = cli(target, REPO, *options)
        require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True,
                f"parent schema 2 {options[0]}: {result.stderr!r}")
    print("C131 54c7629f schema 2 without inode/ctime: parent and current raw/verified archive exit 0")

    edit(old, "summary.json", lambda summary: summary.update(schema_version=SCHEMA))
    result = cli(old, REPO, "--raw")
    require(result.returncode == 1 and b"invalid node type, inode or timestamps" in result.stderr,
            "schema 3 accepted schema 2 metadata")
    print("rejected C131 schema 3 missing inode/ctime")

    late = root / "schema-2-with-inode"
    late_raw = late / "receipt"
    shutil.copytree(receipt, late_raw)
    edit(late_raw, "summary.json", lambda summary: summary.update(schema_version=MTIME_SCHEMA))
    bundle = pack_verified(late, verify)
    result = cli(bundle, REPO, "--trusted-index-sha256", sha(bundle / "index.json"))
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
    print("C131 schema 2 with inode/ctime: raw and verified archive exit 0")


def check_log_line_endings(root, receipt, verify):
    capture = root / "log-line-endings"
    raw = capture / "receipt"
    shutil.copytree(receipt, raw)
    bundle = pack_verified(capture, verify)
    name = "setup/snapshot.log"
    original = (raw / name).read_bytes()
    require(original.count(b"\n") >= 2, "expected multiline snapshot log")
    for label, replacement in (("CRLF", b"\r\n"), ("bare CR", b"\r")):
        invalid = original.replace(b"\n", replacement, 1)
        failed = root / f"line-ending-{label}"
        failed_raw = failed / "receipt"
        shutil.copytree(raw, failed_raw)
        (failed_raw / name).write_bytes(invalid)
        result = cli(failed_raw, REPO, "--raw")
        require(result.returncode == 1 and not result.stdout and b"expected LF" in result.stderr,
                f"{label} raw log: {result.stderr!r}")
        rejects(f"C132 {label} during packing", lambda: collect(failed, archive_env(verify)), "expected LF")
        require(not (failed / "upload").exists(), "invalid log was packed")
        failed_archive = failed / "altered-archive"
        shutil.copytree(bundle, failed_archive)
        (failed_archive / name).write_bytes(invalid)
        reindex(failed_archive, name)
        result = cli(failed_archive, REPO, "--trusted-index-sha256", sha(failed_archive / "index.json"))
        require(result.returncode == 1 and not result.stdout and b"expected LF" in result.stderr,
                f"{label} archived log: {result.stderr!r}")
        print(f"C132 {label} in snapshot.log: raw and archive exit 1, packing rejected")


def check_failed_diagnostics(root, receipt, verify):
    pack = [sys.executable, "-B", str(HERE / "finalize.py"), "collect", "--root"]
    env = os.environ | archive_env(verify) | {"RUNNER_TEMP": str(root)}
    failure = {"BUILD_OUTCOME": "failure", "PROBE_OUTCOME": "skipped", "VERIFY_OUTCOME": "skipped"}
    for label, diagnostic in (
        ("CRLF", b"Compiling xiao-driver\r\nerror: build failed\r\n"),
        ("bare-CR", b"progress 50%\rprogress 90%\rerror: build failed\n"),
    ):
        failed = root / f"23c-r8-macos-failed-{label}"
        (failed / "receipt/setup").mkdir(parents=True)
        (failed / "receipt" / CORE_LOG).write_bytes(diagnostic)
        result = checked([*pack, str(failed)], env=env | failure)
        require(result.returncode == 0, f"{label} failed-run packaging: {result.stderr!r}")
        bundle = failed / "upload"
        require((bundle / CORE_LOG).read_bytes() == diagnostic, f"{label} diagnostic bytes changed")
        require(load(bundle / "index.json")[CORE_LOG] == {"bytes": len(diagnostic), "sha256": sha_bytes(diagnostic)},
                "diagnostic log index")
        outcomes = {step: (env | failure)[f"{step.upper()}_OUTCOME"] for step in STEPS}
        require(load(bundle / "ci.json")["outcomes"] == outcomes, "diagnostic step statuses")
        result = cli(bundle, REPO, "--trusted-index-sha256", sha(bundle / "index.json"))
        require(result.returncode == 1 and not result.stdout and b"incomplete CI run" in result.stderr
                and b"'build': 'failure'" in result.stderr and b"'verify': 'skipped'" in result.stderr,
                f"{label} failed-run archive: {result.stderr!r}")
        print(f"C134 {label} diagnostic: collect exit 0, bytes/status preserved, archive exit 1")

        successful = root / f"23c-r8-macos-success-{label}"
        shutil.copytree(receipt, successful / "receipt")
        (successful / "receipt" / CORE_LOG).write_bytes(diagnostic)
        result = checked([*pack, str(successful)], env=env)
        require(result.returncode == 1 and b"expected LF" in result.stderr and not (successful / "upload").exists(),
                f"{label} successful-run packaging: {result.stderr!r}")
        print(f"C134 {label} with successful steps: collect exit 1")


def check_cargo_finish_lines(root, receipt, verify):
    capture = root / "cargo-finish"
    raw = capture / "receipt"
    shutil.copytree(receipt, raw)
    progress = (b" Finished \x60linking native helper\x60\n"
                b" Finished \x60dev\x60 profile [copying] target(s) in a moment\n")
    logs = (CORE_LOG, "setup/runtime-build.log")
    for name in logs:
        path = raw / name
        path.write_bytes(progress + path.read_bytes())
    result = cli(raw, REPO, "--raw")
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
    bundle = pack_verified(capture, verify)
    result = cli(bundle, REPO, "--trusted-index-sha256", sha(bundle / "index.json"))
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
    print("C135 ordinary Finished lines: raw, pack and archive passed")

    for name in logs:
        path = raw / name
        original = path.read_bytes()
        completion, = (line for line in original.splitlines(keepends=True)
                       if b"Finished" in line and b" target(s) in " in line and line.rstrip().endswith(b"s"))
        padding = b"x" * (LOG_BLOCK + 256 - len(completion))
        oversized = completion.replace(b"profile [", b"profile [" + padding, 1)
        require(len(oversized) == LOG_BLOCK + 256, "expected a Cargo completion spanning two chunks")
        for extra, diagnostic in (
            (completion, "duplicate semantic log record: finished"),
            (oversized, "oversized semantic log line"),
        ):
            duplicated = original.replace(completion, completion + extra, 1)
            path.write_bytes(duplicated)
            result = cli(raw, REPO, "--raw")
            require(result.returncode == 1 and not result.stdout and diagnostic.encode() in result.stderr,
                    f"{name} duplicate Cargo completion in raw log: {result.stderr!r}")
            rejects(f"C135/C136 {len(extra)}-byte duplicate Cargo completion during packing: {name}",
                    lambda: collect(capture, archive_env(verify)), diagnostic)
            (bundle / name).write_bytes(duplicated)
            reindex(bundle, name)
            result = cli(bundle, REPO, "--trusted-index-sha256", sha(bundle / "index.json"))
            require(result.returncode == 1 and not result.stdout and diagnostic.encode() in result.stderr,
                    f"{name} duplicate Cargo completion in archive: {result.stderr!r}")
        path.write_bytes(original)
        (bundle / name).write_bytes(original)
        reindex(bundle, name)
        print(f"C135 duplicate Cargo completion in {name}: raw and archive exit 1")


def check_cargo_finish_boundary(root, receipt, verify):
    for size, pad_inside_profile in ((LOG_BLOCK, False), (LOG_BLOCK + 1, False), (LOG_BLOCK + 256, True)):
        capture = root / f"cargo-boundary-{size}-{pad_inside_profile}"
        raw = capture / "receipt"
        shutil.copytree(receipt, raw)
        for name, profile in ((CORE_LOG, b"dev"), ("setup/runtime-build.log", b"release")):
            start = b" Finished \x60" + profile + b"\x60 profile [copying"
            end = b"] target(s) in a moment"
            padding = b"x" * (size - len(start) - len(end) - 1)
            line = start + (padding + end if pad_inside_profile else end + padding) + b"\n"
            require(len(line) == size, "Cargo progress line size")
            path = raw / name
            path.write_bytes(line + path.read_bytes())
            require(path.stat().st_size < LOG_LIMIT, "expected full log in archive")
        result = cli(raw, REPO, "--raw")
        require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
        bundle = pack_verified(capture, verify)
        result = cli(bundle, REPO, "--trusted-index-sha256", sha(bundle / "index.json"))
        require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
        placement = "in profile details" if pad_inside_profile else "after elapsed text"
        print(f"C136 {size}-byte Finished progress padded {placement}: core/runtime raw, pack and archive passed")


def check_long_lines(root, receipt, verify):
    capture = root / "long-progress"
    raw = capture / "receipt"
    shutil.copytree(receipt, raw)
    log = raw / CORE_LOG
    original = log.read_bytes()
    progress = b" " * LOG_BLOCK + b"ordinary compiler progress\n"
    continued = b"\t " * LOG_BLOCK + b"Finished copying build inputs\n"
    log.write_bytes(progress + continued + original)
    result = cli(raw, REPO, "--raw")
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
    bundle = pack_verified(capture, verify)
    result = cli(bundle, REPO, "--trusted-index-sha256", sha(bundle / "index.json"))
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr)
    print(f"C133 long indented progress ({len(progress)} and {len(continued)} B): raw, pack and archive passed")

    for label, data, message in (
        ("split-error", b" " * LOG_BLOCK + b"\x1b[31merror:\x1b[0m " + b"x" * LOG_BLOCK + b"\n" + original,
         "error diagnostic in full log"),
        ("continued-error", b" " * (2 * LOG_BLOCK) + b"error[E0308]: long indented diagnostic\n" + original,
         "error diagnostic in full log"),
        ("long-semantic-record", b" " * LOG_BLOCK + b"Compiling xiao-driver v0.1.0 (...)\n" + original,
         "oversized semantic log line"),
        ("missing-compile", progress + b"".join(line for line in original.splitlines(keepends=True)
                                                if not (b"Compiling" in line and b"xiao-driver v" in line)),
         "semantic log records"),
    ):
        failed = root / label
        failed_raw = failed / "receipt"
        shutil.copytree(receipt, failed_raw)
        (failed_raw / CORE_LOG).write_bytes(data)
        result = cli(failed_raw, REPO, "--raw", "--output", str(failed_raw / "verification.json"))
        require(result.returncode == 1 and not result.stdout and message.encode() in result.stderr
                and not (failed_raw / "verification.json").exists(), f"C133 {label}: {result.stderr!r}")
        rejects(f"C133 {label} during packing", lambda: collect(failed, archive_env(verify)), message)
        print(f"C133 {label}: raw exit 1")


def check_archive_refs(root, bundle):
    for index, (ref, expected) in enumerate((
        ("refs/heads/main", 0), ("refs/heads/r8/recapture", 0), ("refs/tags/recapture", 1),
        ("refs/heads/r8//recapture", 1), ("refs/heads/bad..branch", 1), ("refs/heads/-branch", 1),
        ("refs/heads/HEAD", 1),
    )):
        target = root / f"branch-{index}"
        shutil.copytree(bundle, target)
        edit(target, "ci.json", lambda ci: ci.update(ref=ref))
        reindex(target, "ci.json")
        result = cli(target, REPO, "--trusted-index-sha256", sha(target / "index.json"))
        require(result.returncode == expected and (parse_json(result.stdout)["complete"] is True if expected == 0
                else not result.stdout and b"invalid CI branch ref" in result.stderr), f"{ref}: {result.stderr!r}")
        print(f"C127 {ref}: archive exit {result.returncode}")


def large_build_log(path, raw, size, *, middle_compile=False, middle_error=False, omit_compile=False):
    lines = raw.splitlines(keepends=True)
    compiled = [line for line in lines if b"Compiling" in line and b"xiao-driver v" in line]
    require(len(compiled) == 1, "unique compile fixture")
    index = lines.index(compiled[0])
    if middle_compile or omit_compile:
        lines.pop(index)
    else:
        index += 1
    head, tail = b"".join(lines[:index]), b"".join(lines[index:])
    block = b"p" * (64 * 1024)

    def pad(out, end):
        remaining = end - out.tell() - 1
        require(remaining >= 0, "oversized log fixture records")
        while remaining:
            length = min(len(block), remaining)
            out.write(block[:length])
            remaining -= length
        out.write(b"\n")

    with path.open("wb") as out:
        out.write(head)
        pad(out, size // 2)
        if middle_compile:
            out.write(compiled[0])
        if middle_error:
            out.write(b"\x1b[31merror:\x1b[0m synthetic failure in the middle of Cargo output\n")
        pad(out, size - len(tail))
        out.write(tail)
    require(path.stat().st_size == size, "long log fixture size")


def allocation_peak(action):
    tracemalloc.start()
    try:
        result = action()
        return result, tracemalloc.get_traced_memory()[1]
    finally:
        tracemalloc.stop()


def check_excerpts(root, receipt, verify):
    capture = root / "long-build"
    raw = capture / "receipt"
    shutil.copytree(receipt, raw)
    path = raw / CORE_LOG
    before = path.read_bytes()
    large_build_log(path, before, FILE_LIMIT, middle_compile=True)
    result = cli(raw, REPO, "--raw", "--output", str(raw / "verification.json"))
    require(result.returncode == 0, result.stderr.decode(errors="replace"))
    (raw / "verify.log").write_bytes(result.stdout.replace(b"\r\n", b"\n"))
    proof = parse_json(result.stdout)
    entry = proof["log_excerpts"][CORE_LOG]
    require(entry["bytes"] == FILE_LIMIT and entry["sha256"] == sha(path) and entry["full_scan_passed"] is True
            and entry["records"][0][0] == FILE_LIMIT // 2 and "Compiling" in entry["records"][0][1], "raw log ledger")
    env = archive_env(verify)
    (raw / "unbound.log").write_bytes(b"this file must not be archived\n")
    collect(capture, env)
    bundle = capture / "upload"
    index_digest = sha(bundle / "index.json")
    require(verify.verify_archive(bundle, REPO, index_digest) == proof and not (bundle / "unbound.log").exists(),
            "packaged result differs from raw verification")
    excerpt_size = LOG_LIMIT + len(EXCERPT_MARKER)
    require((bundle / CORE_LOG).stat().st_size == excerpt_size
            and b"Compiling " + b"xiao-driver" not in verify.COLOR.sub(b"", (bundle / CORE_LOG).read_bytes()),
            "compile line must only occur in the omitted middle")
    print(f"C122/C125 {FILE_LIMIT}-byte raw log, required line in middle: raw and archive exit 0, excerpt={excerpt_size} B")
    check_archive_refs(root, bundle)

    for kind, message in (("size", "invalid excerpt ledger"), ("original digest", "CI verification receipt"),
                          ("marker", "invalid excerpt length or marker"), ("missing ledger", "unindexed log excerpt"),
                          ("not scanned", "invalid excerpt ledger"), ("missing record", "semantic log records"),
                          ("shifted visible record", "differs from visible excerpt")):
        target = root / f"excerpt-{kind}"
        shutil.copytree(bundle, target)
        ci = load(target / "ci.json")
        record = ci["log_excerpts"][CORE_LOG]
        if kind == "size":
            record["bytes"] = LOG_LIMIT
        elif kind == "original digest":
            record["sha256"] = "f" * 64
        elif kind == "missing ledger":
            ci["log_excerpts"].clear()
        elif kind == "not scanned":
            record["full_scan_passed"] = False
        elif kind == "missing record":
            record["records"].pop(0)
        elif kind == "shifted visible record":
            record["records"][-2][0] -= 1
        else:
            replace_bytes(target, CORE_LOG, EXCERPT_MARKER, b" " * len(EXCERPT_MARKER))
            record["excerpt_sha256"] = sha(target / CORE_LOG)
        write(target / "ci.json", ci)
        reindex(target, "ci.json", CORE_LOG)
        rejects(f"C122 forged excerpt {kind}", lambda: verify.verify_archive(target, REPO, sha(target / "index.json")), message)
        rejects(f"C116 reindexed excerpt {kind}", lambda: verify.verify_archive(target, REPO, index_digest), "trusted archive index")
    path.write_bytes(path.read_bytes() + b"changed after verification\n")
    rejects("C122 changed raw log between verify and collect", lambda: collect(capture, env), "verified log excerpts differ")
    path.write_bytes(b"-----BEGIN TEST PRIVATE KEY-----\n" + b"x" * FILE_LIMIT)
    rejects("private key in selected log", lambda: collect(capture, env), "private key")
    path.write_bytes(before + EXCERPT_MARKER)
    rejects("C122 excerpt marker in raw log", lambda: verify.verify(raw, REPO), "unexpected excerpt marker")

    for label, options, message in (
        ("middle error", {"middle_error": True}, "error diagnostic in full log"),
        ("missing compile line", {"omit_compile": True}, "semantic log records"),
    ):
        failed = root / label.replace(" ", "-")
        failed_raw = failed / "receipt"
        shutil.copytree(receipt, failed_raw)
        large_build_log(failed_raw / CORE_LOG, before, FILE_LIMIT, **options)
        result = cli(failed_raw, REPO, "--raw", "--output", str(failed_raw / "verification.json"))
        require(result.returncode == 1 and not result.stdout and message.encode() in result.stderr
                and not (failed_raw / "verification.json").exists(), f"{label}: {result.stderr!r}")
        write(failed_raw / "verification.json", proof)
        (failed_raw / "verify.log").write_bytes(json_bytes(proof))
        rejects(f"C125 {label} during successful packaging", lambda: collect(failed, env), message)
        require(not (failed / "upload").exists(), "failed packaging produced a successful artifact")
        (failed_raw / "verification.json").unlink()
        (failed_raw / "verify.log").write_bytes(result.stderr.replace(b"\r\n", b"\n"))
        collect(failed, env | {"VERIFY_OUTCOME": "failure"})
        failed_bundle = failed / "upload"
        # Even reindexing the failed artifact with a fabricated success outcome
        # cannot turn an unverified excerpt into a successful receipt.
        edit(failed_bundle, "ci.json", lambda ci: ci["outcomes"].update(verify="success"))
        write(failed_bundle / "verification.json", proof)
        reindex(failed_bundle, "ci.json", "verification.json")
        rejects(f"C125 {label} in archive without full scan", lambda: verify.verify_archive(
            failed_bundle, REPO, sha(failed_bundle / "index.json")), "invalid excerpt ledger")
        print(f"C125 {label}: raw exit 1")

    large = root / "32mib-build"
    large_raw = large / "receipt"
    shutil.copytree(receipt, large_raw)
    large_build_log(large_raw / CORE_LOG, before, 32 * FILE_LIMIT, middle_compile=True)
    result, raw_peak = allocation_peak(lambda: verify.verify(large_raw, REPO))
    require(result["complete"] is True and result["log_excerpts"][CORE_LOG]["bytes"] == 32 * FILE_LIMIT,
            "large log was not verified in full")
    write(large_raw / "verification.json", result)
    (large_raw / "verify.log").write_bytes(json_bytes(result))
    _, pack_peak = allocation_peak(lambda: collect(large, env))
    require(max(raw_peak, pack_peak) < 4 * FILE_LIMIT, f"C129 Python allocation peaks: {raw_peak}/{pack_peak} B")
    large_bundle = large / "upload"
    require((large_bundle / CORE_LOG).stat().st_size == excerpt_size
            and verify.verify_archive(large_bundle, REPO, sha(large_bundle / "index.json")) == result,
            "32 MiB archive verification")
    print(f"C129 32 MiB log: Python tracemalloc peaks raw={raw_peak} B pack={pack_peak} B, excerpt={excerpt_size} B")

    partial = root / "partial"
    (partial / "receipt/setup").mkdir(parents=True)
    (partial / "receipt/summary.json").write_bytes(b"x" * FILE_LIMIT)
    env.update(BUILD_OUTCOME="failure", PROBE_OUTCOME="skipped", VERIFY_OUTCOME="skipped")
    collect(partial, env)
    ci = load(partial / "upload/ci.json")
    require(ci["outcomes"]["build"] == "failure" and ci["omitted_oversize"] == {"summary.json": FILE_LIMIT},
            "partial CI packing")
    rejects("partial CI as successful evidence", lambda: verify.verify_archive(partial / "upload", REPO), "incomplete CI run")


def check_echo(root, verify_step, original):
    env = os.environ | {"R8_SCRIPTS": HERE.as_posix(), "GITHUB_WORKSPACE": REPO.as_posix(), "GITHUB_SHA": "test-sha"}
    setup = 'git() { test "$#" = 4 && test "$1 $2 $3 $4" = "diff --exit-code test-sha --"; }\n'
    setup += 'python3() { ' + shlex.quote(Path(sys.executable).as_posix()) + ' -B "$@"; }\n'
    for name, body in (("old", verify_step.replace('cat "$receipt/verify.log" || true', 'cat "$receipt/verify.log"')),
                       ("fixed", verify_step)):
        scratch = root / f"echo-{name}"
        raw = scratch / "receipt"
        shutil.copytree(original, raw)
        (raw / "verification.json").unlink()
        with subprocess.Popen(["bash", "-c", setup + body], stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                              env=env | {"R8_ROOT": scratch.as_posix()}) as process:
            process.stdout.close()
            exit_code = process.wait(timeout=60)
            diagnostic = process.stderr.read()
        require(load(raw / "verification.json")["complete"] is True and load(raw / "verify.log")["complete"] is True,
                f"verifier did not finish: {diagnostic!r}")
        require((exit_code == 0) == (name == "fixed"), f"{name}: unexpected echo status {exit_code}: {diagnostic!r}")
        print(f"C123 {name} workflow echo with closed stdout: verify complete=true, shell exit {exit_code}")


def check_snapshots(root, receipt, verify):
    def touch(summary, case, node, *, kind=None, field="mtime_ns", delta=0):
        state = summary["records"][case]["after"]
        item = state["exe"] if node == "exe" else next(
            item for path, item in state["cache_metadata"].items() if path.endswith("/success.json"))
        if kind is not None:
            item["type"] = kind
        item[field] += delta

    for index, (label, change, message) in enumerate((
        ("reject EXE mtime", lambda s: touch(s, -1, "exe", delta=10**9), "rejection changed EXE/cache metadata"),
        ("reject EXE symlink", lambda s: touch(s, -1, "exe", kind="symlink"), "invalid node type"),
        ("reject same-byte EXE replacement", lambda s: touch(s, -1, "exe", field="inode", delta=1), "rejection changed EXE/cache metadata"),
        ("reject cache mtime", lambda s: touch(s, -1, "cache", delta=10**9), "rejection changed EXE/cache metadata"),
        ("reject same-byte cache replacement", lambda s: touch(s, -1, "cache", field="inode", delta=1), "rejection changed EXE/cache metadata"),
        ("reject cache ctime", lambda s: touch(s, -1, "cache", field="ctime_ns", delta=1), "rejection changed EXE/cache metadata"),
        ("reject cache directory in place of file", lambda s: touch(s, -1, "cache", kind="directory"), "invalid node type"),
        ("hit cache mtime", lambda s: touch(s, 1, "cache", delta=10**9), "cache hit changed cache metadata"),
    )):
        target = root / f"state-{index}"
        shutil.copytree(receipt, target)
        edit(target, "summary.json", change)
        rejects(f"C124 {label}", lambda: verify.verify(target, REPO), message)

    hit = root / "hit-with-preserved-mtime"
    hit_receipt = hit / "receipt"
    shutil.copytree(receipt, hit_receipt)
    summary = load(hit_receipt / "summary.json")
    success = load(hit_receipt / "success.json")
    probe = script("probe-macos-r8")
    cli_dir = root / "state-disk"
    cache_dir = cli_dir / ".xiao-cache" / DOMAIN / success["key"]
    cache_dir.mkdir(parents=True)
    output = cli_dir / "sub-iterator"
    payload = (receipt / "identity.json").read_bytes()
    binary = MACHO_HEADER + probe.MAGIC + len(payload).to_bytes(8, "little") + payload + sha_bytes(payload).encode()
    output.write_bytes(binary)
    timestamp = 1_797_800_000_000_000_000
    os.utime(output, ns=(timestamp, timestamp))
    artifact = cache_dir / "artifact"
    shutil.copy2(output, artifact)
    write(hit_receipt / "success.json", success | {"exe_sha256": sha_bytes(binary)})
    shutil.copyfile(hit_receipt / "success.json", cache_dir / "success.json")
    first, _ = probe.state(cli_dir, output)
    replacement = cli_dir / "replacement"
    shutil.copy2(artifact, replacement)
    replacement.replace(output)
    second, _ = probe.state(cli_dir, output)
    require(second["exe_sha256"] == first["exe_sha256"] and second["exe"]["mtime_ns"] == first["exe"]["mtime_ns"]
            and second["exe"]["inode"] != first["exe"]["inode"] and second != first, "C128 replacement metadata")
    rows = summary["records"]

    def record_hit(before, after):
        rows[0]["after"] = rows[1]["before"] = before
        rows[1]["after"] = after
        for row in rows[2:]:
            row["before"] = row["after"] = after
        write(hit_receipt / "summary.json", summary)

    record_hit(first, second)
    result = cli(hit_receipt, REPO, "--raw")
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True,
            f"C128 preserved-mtime hit not verified: {result.stderr!r}")
    print("C124/C128 same-byte copy and rename: mtime preserved, inode changed, raw hit exit 0")
    bundle = pack_verified(hit, verify)
    stamp = second["exe"]["mtime_ns"] + 2 * 10**9
    os.utime(output, ns=(stamp, stamp))
    touched, _ = probe.state(cli_dir, output)
    require(touched["exe"]["inode"] == second["exe"]["inode"]
            and touched["exe"]["mtime_ns"] > second["exe"]["mtime_ns"]
            and touched["exe_sha256"] == second["exe_sha256"]
            and touched["cache_metadata"] == second["cache_metadata"], "C124 mtime-only fixture")
    record_hit(second, touched)
    for target, options in ((hit_receipt, ["--raw"]), (bundle, ["--trusted-index-sha256"])):
        if target == bundle:
            shutil.copyfile(hit_receipt / "summary.json", bundle / "summary.json")
            reindex(bundle, "summary.json")
            options.append(sha(bundle / "index.json"))
        result = cli(target, REPO, *options)
        require(result.returncode == 1 and not result.stdout and b"cache hit did not republish EXE" in result.stderr,
                f"C124 mtime-only {options[0]}: {result.stderr!r}")
    print("C124 only advance EXE mtime by 2 s: inode unchanged, raw and verified archive exit 1")
    record_hit(second, second)
    rejects("C124 hit without EXE replacement", lambda: verify.verify(hit_receipt, REPO), "cache hit did not republish")

    record_hit(first, second)
    shutil.copy2(artifact, replacement)
    replacement.replace(output)
    replaced, _ = probe.state(cli_dir, output)
    require(replaced["exe_sha256"] == second["exe_sha256"] and replaced["exe"]["mtime_ns"] == second["exe"]["mtime_ns"]
            and replaced["exe"]["inode"] != second["exe"]["inode"], "C128 preserved-mtime rejection fixture")
    rows[-1]["after"] = replaced
    write(hit_receipt / "summary.json", summary)
    result = cli(hit_receipt, REPO, "--raw")
    require(result.returncode == 1 and not result.stdout and b"rejection changed EXE/cache metadata" in result.stderr,
            f"C128 rejection replacement: {result.stderr!r}")
    print("C128 same-byte copy and rename during rejection: raw exit 1")
    shutil.copy2(artifact, replacement)
    stamp = output.stat().st_mtime_ns + 10**9
    os.utime(replacement, ns=(stamp, stamp))
    replacement.replace(output)
    third, _ = probe.state(cli_dir, output)
    require(third["exe_sha256"] == second["exe_sha256"] and third["exe"]["mtime_ns"] > second["exe"]["mtime_ns"]
            and third != second, "C124 same-byte replacement was not visible")
    for path in (output, artifact):
        old = root / f"symlink-target-{path.name}"
        path.rename(old)
        try:
            try:
                path.symlink_to(old)
            except OSError as error:
                if os.name != "nt" or error.winerror != 1314:
                    raise
                print("C124 Windows real symlink not_run: creation privilege required")
                continue
            rejects(f"C124 real symlink {path.name}", lambda: probe.state(cli_dir, output), "regular")
        finally:
            if path.is_symlink():
                path.unlink()
            old.rename(path)


def check_sdk_count(root, receipt, verify, original):
    target = root / "sdk-size"
    shutil.copytree(receipt, target)
    def inventory(identity):
        return identity["runtime_link_inputs"]["sdk_crt_search_inputs"][1]["files"]

    entry = {"name": "zz-review-44.tbd", "sha256": sha_bytes(b"SDK inventory fixture")}
    rewrite_identity(target, load(target / "summary.json"), lambda identity: inventory(identity).append(entry))
    require(verify.verify(target, REPO)["complete"] is True, "valid SDK inventory growth")
    print(f"C130 schema {SCHEMA} SDK: 1031 valid ordered files passed")
    for label, change, message in (
        ("path traversal", lambda rows: rows[-1].update(name="../invalid"), "invalid or duplicate SDK inventory name"),
        ("out of order", lambda rows: rows.insert(0, rows.pop()), "SDK inventory order"),
        ("invalid digest", lambda rows: rows[-1].update(sha256="invalid"), "invalid SDK inventory file record"),
    ):
        trial = root / f"sdk-{label}"
        shutil.copytree(target, trial)
        rewrite_identity(trial, load(trial / "summary.json"), lambda identity: change(inventory(identity)))
        rejects(f"C130 SDK {label}", lambda: verify.verify(trial, REPO), message)
    historical = root / "legacy-sdk-size"
    shutil.copytree(original, historical)
    rewrite_identity(historical, load(historical / "summary.json"), lambda identity: inventory(identity).append(entry))
    rejects("C130 legacy count change", lambda: verify.verify(historical, REPO), "1030 files")


def main():
    require_unoptimized()
    verify = script("verify-macos-r8")
    workflow = (REPO / WORKFLOW).read_text(encoding="utf-8")
    verify_step, shell_steps = check_workflow(workflow)
    check_workflow_regressions(workflow, shell_steps)
    check_fixed_inputs(REPO, HEAD)
    with tempfile.TemporaryDirectory(prefix="r8-macos-contract-") as temporary:
        root = Path(temporary).resolve()
        original = historical_receipt(REPO, ASSETS, ARCHIVE_COMMIT, root / "macos-v1")
        current = fixture(root / "synthetic", verify, original)
        require(verify.verify(current, REPO)["complete"] is True, "new raw control failed")
        check_archive_cases(root, verify, original)
        check_raw_cases(root, verify, current, original)
        check_autocrlf(root)
        check_excerpts(root, current, verify)
        check_echo(root, verify_step, original)
        check_snapshots(root, current, verify)
        check_sdk_count(root, current, verify, original)
        check_schema_compatibility(root, current, original)
        check_log_line_endings(root, current, verify)
        check_failed_diagnostics(root, current, verify)
        check_cargo_finish_lines(root, current, verify)
        check_cargo_finish_boundary(root, current, verify)
        check_long_lines(root, current, verify)

        owned = root / "owned"
        (owned / "work").mkdir(parents=True)
        (owned / "receipt").mkdir()
        parallel = root / "parallel"
        parallel.mkdir()
        cleanup(owned)
        cleanup(owned)
        require(load(owned / "receipt/cleanup.json")["removed"] and parallel.is_dir(), "isolated cleanup")
    require(not root.exists(), "temporary contract test directory remains")
    print("23C-R8 macOS workflow and receipt contract passed")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, IndexError, yaml.YAMLError, subprocess.SubprocessError) as error:
        sys.exit(f"check-contracts: {error}")
