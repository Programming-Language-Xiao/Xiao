"""Check the macOS workflow and receipt contract using disposable copies."""

import importlib.util
import json
import os
import shlex
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path, PurePosixPath

sys.dont_write_bytecode = True

import yaml

from finalize import cleanup, collect
from r8_contract import (CANDIDATE, CASES, CORE_BUILD_PREFIX, DOMAIN, EXCERPT_MARKER, FILE_LIMIT, FIXED,
                         HEAD, LOG_LIMIT, MAX_BYTES, MAX_DEPTH, MAX_ENTRIES, MAX_LOOKUPS, MAX_ROOTS,
                         PRELOAD, SCHEMA, STEPS, core_record, git_blob, json_bytes, load, parse_json,
                         request_id, require, require_unoptimized, sha, sha_bytes, write)

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
ASSETS = HERE.relative_to(REPO).as_posix()
WORKFLOW = ".github/workflows/ollvm-macos-r8.yml"
ORIGINAL = HERE / "macos-v1"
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
    require(all(token in handoff for token in ("仅保留 \x60workflow_dispatch\x60", "\x60main\x60 尚无",
                                                "暂不可用", "经授权", "临时 \x60push\x60"))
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


def fixture(root, verify):
    receipt = root / "receipt"
    shutil.copytree(ORIGINAL, receipt)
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
            state["exe"] = {"type": "file", "bytes": exe_size, "mtime_ns": mtime + 2 if published else mtime}
            state["cache_metadata"] = {
                name: {"type": "directory", "mtime_ns": mtime} for name in [".", *state["cache_dirs"]]
            } | {
                name: {"type": "file", "mtime_ns": mtime, "bytes": exe_size if name.endswith("artifact")
                       else (receipt / "success.json").stat().st_size} for name in state["cache_files"]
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


def check_archive_cases(root, verify):
    expected = verify.verify_archive(ORIGINAL, REPO)
    require(verify.verify(ORIGINAL, REPO) == expected, "raw historical receipt differs")
    for key, value in (("repository", "invalid/repository"), ("sha", "0" * 40), ("run_id", "000"),
                       ("run_attempt", "999"), ("source_commit", "0" * 40), ("event", "workflow_dispatch"),
                       ("ref", "refs/heads/main"), ("runner", {"os": "macOS", "arch": "X64"}),
                       ("outcomes", dict.fromkeys(STEPS, "failure")), ("omitted_oversize", {"summary.json": FILE_LIMIT}),
                       ("log_excerpts", {CORE_LOG: FILE_LIMIT})):
        target = root / f"ci-{key}"
        shutil.copytree(ORIGINAL, target)
        edit(target, "ci.json", lambda ci: ci.update({key: value}))
        reindex(target, "ci.json")
        rejects(f"C116 CI {key} with rebuilt index", lambda: verify.verify_archive(target, REPO), "CI")
    target = root / "ci-duplicate"
    shutil.copytree(ORIGINAL, target)
    path = target / "ci.json"
    path.write_bytes(path.read_bytes().replace(b'  "run_id":', b'  "run_id": "000",\n  "run_id":'))
    reindex(target, "ci.json")
    rejects("C116 duplicate CI key", lambda: verify.verify_archive(target, REPO), "duplicate JSON key")
    target = root / "index-tamper"
    shutil.copytree(ORIGINAL, target)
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
    shutil.copytree(ORIGINAL, target)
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


def check_raw_cases(root, verify, current):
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
        ("C115 wrong source tar", ORIGINAL, lambda p: edit(p, "setup/source.json",
            lambda src: src.update(archive_sha256="0" * 64)), "pinned Git archive"),
        ("C117 LLD resolved path", ORIGINAL, lambda p: link(p, "resolved_path", "/tmp/lld"), "fixed LLD"),
        ("C117 LLD bottle digest", ORIGINAL, lambda p: edit(p, "setup/linker-identity.json",
            lambda obj: obj["source"].update(bottle_sha256="0" * 64)), "fixed LLD"),
        ("C117 host LLVM bottle digest", ORIGINAL, lambda p: edit(p, "setup/host.json",
            lambda obj: obj["bottle"].update(sha256="0" * 64)), "fixed host LLVM bottle"),
        ("C117 changed rustc commit", ORIGINAL, lambda p: replace_bytes(p, "setup/tools.txt", b"ac68faa20", b"deadbeef0"), "prepared rustc"),
        ("C117 changed rustc host", current, lambda p: replace_bytes(p, "setup/tools.txt",
            b"host: aarch64-apple-darwin", b"host: x86_64-apple-darwin"), "prepared rustc full commit or host"),
        ("C117 rustc build record disagrees", current, lambda p: replace_bytes(p, CORE_LOG,
            b"host: aarch64-apple-darwin", b"host: x86_64-apple-darwin"), "core build digest, size, candidate or rustc"),
        ("C117 duplicate manifest key", ORIGINAL, lambda p: replace_bytes(p, FIXED,
            b'  "llvm":', b'  "llvm": "wrong",\n  "llvm":'), "duplicate JSON key"),
        ("C117 omitted sdk-config/dependencies", current, remove_materials, "fixed material roles"),
        ("C117 historical coordinated core digest", ORIGINAL, change_core, "archived core and candidate digest"),
        ("C117 new coordinated core digest", current, change_core, "core build digest, size"),
        ("C117 impossible core size", current, lambda p: edit(p, "summary.json", lambda s: s["core"].update(bytes=1)), "core format or size"),
        ("C117 edited core size", current, lambda p: edit(p, "summary.json", lambda s: s["core"].update(bytes=s["core"]["bytes"] + 1)),
            "core build digest, size"),
        ("C117 32-bit big-endian ELF identity", current, lambda p: rewrite_identity(p, load(p / "summary.json"),
            lambda identity: identity.update(target="triple=aarch64-apple-darwin;pointer_width=32;endian=Big;format=Elf")),
            "EXE identity target"),
        ("C117 shortened SDK inventory", ORIGINAL, lambda p: sdk_record(p, True), "1030 files"),
        ("C117 illegal SDK inventory record at correct count", ORIGINAL, sdk_record, "invalid SDK inventory file record"),
        ("C118 swapped historical rejections", ORIGINAL, swap_rejections, "CLI request ID"),
        ("C118 swapped new rejections and recorded IDs", current, lambda p: swap_rejections(p, True), "recorded request ID"),
        ("C118 wrong diagnostic stage", ORIGINAL, lambda p: rewrite_response(p, "inventory-depth",
            lambda response: response["error"].update(phase="identity-resource-budget")), "rejection structure"),
        ("C118 nonempty CLI stderr", ORIGINAL, lambda p: (p / "cases/inventory-entries.stderr.log").write_bytes(b"unexpected\n"),
            "nonempty CLI stderr"),
        ("C118 wrong operation", ORIGINAL, lambda p: rewrite_response(p, "baseline-hit",
            lambda response: response.update(operation="parse")), "result structure"),
        ("C118 wrong domain", current, lambda p: publication(p, domain="other"), "obfuscation publication"),
        ("C118 wrong pipeline", current, lambda p: publication(p, pipeline="other"), "obfuscation publication"),
        ("C118 rejection with publication", current, lambda p: rewrite_response(p, "inventory-depth",
            lambda response: response.update(report={"published": True})), "rejection structure"),
        ("C118 probe progress contradicts receipt", ORIGINAL, lambda p: replace_bytes(p, "probe.log", b"baseline-hit 0", b"baseline-hit 2"),
            "probe.log contradicts"),
        ("C118 verify stdout contradicts receipt", ORIGINAL, lambda p: replace_bytes(p, "verify.log", b'"complete": true', b'"complete": false'),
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
        trials.append((f"changed {key}: {value}", ORIGINAL,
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
    git("read-tree", ARCHIVE_COMMIT)
    names = git("ls-tree", "-rz", "--name-only", ARCHIVE_COMMIT, "--", f"{ASSETS}/macos-v1/")
    files = names.decode().rstrip("\0").split("\0")
    require(len(files) == 49, "fixed archived file count")
    git("checkout-index", "--force", "-z", "--stdin", input=names)
    suspect = target / ASSETS / "macos-v1"
    require(b"\r\n" in (suspect / "index.json").read_bytes() and cli(suspect, target).returncode == 1,
            "C120 autocrlf pre-fix control did not fail")
    shutil.copyfile(HERE / ".gitattributes", target / ASSETS / ".gitattributes")
    git("checkout-index", "--force", "-z", "--stdin", input=names)
    for name in files:
        require((target / name).read_bytes() == git_blob(REPO, name, ARCHIVE_COMMIT), name)
    result = cli(suspect, target)
    require(result.returncode == 0 and parse_json(result.stdout)["complete"] is True, result.stderr.decode(errors="replace"))
    print("C120 core.autocrlf=true: pre-fix exit 1; 49 byte-identical files and archive exit 0 with attributes")


def check_excerpts(root, receipt, verify):
    capture = root / "long-build"
    raw = capture / "receipt"
    shutil.copytree(receipt, raw)
    path = raw / CORE_LOG
    before = path.read_bytes()
    pad = FILE_LIMIT - len(before)
    require(pad > 1, "fixture already oversized")
    split = before.index(CORE_BUILD_PREFIX.encode())
    path.write_bytes(before[:split] + b"p" * (pad - 1) + b"\n" + before[split:])
    result = cli(raw, REPO, "--raw", "--output", str(raw / "verification.json"))
    require(result.returncode == 0, result.stderr.decode(errors="replace"))
    (raw / "verify.log").write_bytes(result.stdout.replace(b"\r\n", b"\n"))
    proof = parse_json(result.stdout)
    entry = proof["log_excerpts"][CORE_LOG]
    require(entry["bytes"] == FILE_LIMIT and entry["sha256"] == sha(path), "raw log ledger")
    env = {f"{phase.upper()}_OUTCOME": "success" for phase in STEPS}
    env.update(GITHUB_SHA="1" * 40, GITHUB_EVENT_NAME="workflow_dispatch", GITHUB_REF=verify.ARCHIVE_RUN["ref"],
               GITHUB_REPOSITORY=verify.ARCHIVE_RUN["repository"], GITHUB_RUN_ID="90001", GITHUB_RUN_ATTEMPT="1",
               RUNNER_OS="macOS", RUNNER_ARCH="ARM64")
    (raw / "unbound.log").write_bytes(b"this file must not be archived\n")
    collect(capture, env)
    bundle = capture / "upload"
    index_digest = sha(bundle / "index.json")
    require(verify.verify_archive(bundle, REPO, index_digest) == proof and not (bundle / "unbound.log").exists(),
            "packaged result differs from raw verification")
    require((bundle / CORE_LOG).stat().st_size == LOG_LIMIT + len(EXCERPT_MARKER), "log excerpt size")
    print(f"C122 {FILE_LIMIT}-byte raw log: exit 0; {LOG_LIMIT + len(EXCERPT_MARKER)}-byte verified archive excerpt")

    for kind, message in (("size", "invalid excerpt ledger"), ("original digest", "CI verification receipt"),
                          ("marker", "invalid excerpt length or marker"), ("missing ledger", "unindexed log excerpt")):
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

    partial = root / "partial"
    (partial / "receipt/setup").mkdir(parents=True)
    (partial / "receipt/summary.json").write_bytes(b"x" * FILE_LIMIT)
    env.update(BUILD_OUTCOME="failure", PROBE_OUTCOME="skipped", VERIFY_OUTCOME="skipped")
    collect(partial, env)
    ci = load(partial / "upload/ci.json")
    require(ci["outcomes"]["build"] == "failure" and ci["omitted_oversize"] == {"summary.json": FILE_LIMIT},
            "partial CI packing")
    rejects("partial CI as successful evidence", lambda: verify.verify_archive(partial / "upload", REPO), "unindexed")


def check_echo(root, verify_step):
    env = os.environ | {"R8_SCRIPTS": HERE.as_posix(), "GITHUB_WORKSPACE": REPO.as_posix(), "GITHUB_SHA": "test-sha"}
    setup = 'git() { test "$#" = 4 && test "$1 $2 $3 $4" = "diff --exit-code test-sha --"; }\n'
    setup += 'python3() { ' + shlex.quote(Path(sys.executable).as_posix()) + ' -B "$@"; }\n'
    for name, body in (("old", verify_step.replace('cat "$receipt/verify.log" || true', 'cat "$receipt/verify.log"')),
                       ("fixed", verify_step)):
        scratch = root / f"echo-{name}"
        raw = scratch / "receipt"
        shutil.copytree(ORIGINAL, raw)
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
    def touch(summary, case, node, *, kind=None, delta=0):
        state = summary["records"][case]["after"]
        item = state["exe"] if node == "exe" else next(
            item for path, item in state["cache_metadata"].items() if path.endswith("/success.json"))
        if kind is not None:
            item["type"] = kind
        item["mtime_ns"] += delta

    for index, (label, change, message) in enumerate((
        ("reject EXE mtime", lambda s: touch(s, -1, "exe", delta=10**9), "rejection changed EXE/cache metadata"),
        ("reject EXE symlink", lambda s: touch(s, -1, "exe", kind="symlink"), "invalid node type"),
        ("reject cache mtime", lambda s: touch(s, -1, "cache", delta=10**9), "rejection changed EXE/cache metadata"),
        ("reject cache directory in place of file", lambda s: touch(s, -1, "cache", kind="directory"), "invalid node type"),
        ("hit EXE unchanged mtime", lambda s: touch(s, 1, "exe", delta=-2), "cache hit did not republish"),
        ("hit EXE earlier mtime", lambda s: touch(s, 1, "exe", delta=-3), "cache hit did not republish"),
        ("hit cache mtime", lambda s: touch(s, 1, "cache", delta=10**9), "cache hit changed cache metadata"),
    )):
        target = root / f"state-{index}"
        shutil.copytree(receipt, target)
        edit(target, "summary.json", change)
        rejects(f"C124 {label}", lambda: verify.verify(target, REPO), message)

    probe = script("probe-macos-r8")
    cli_dir = root / "state-disk"
    cache_dir = cli_dir / ".xiao-cache"
    cache_dir.mkdir(parents=True)
    output = cli_dir / "sub-iterator"
    payload = (receipt / "identity.json").read_bytes()
    binary = MACHO_HEADER + probe.MAGIC + len(payload).to_bytes(8, "little") + payload + sha_bytes(payload).encode()
    output.write_bytes(binary)
    (cache_dir / "artifact").write_bytes(binary)
    first, _ = probe.state(cli_dir, output)
    replacement = cli_dir / "replacement"
    replacement.write_bytes(binary)
    stamp = output.stat().st_mtime_ns + 10**9
    os.utime(replacement, ns=(stamp, stamp))
    replacement.replace(output)
    second, _ = probe.state(cli_dir, output)
    require(second["exe_sha256"] == first["exe_sha256"] and second["exe"]["mtime_ns"] > first["exe"]["mtime_ns"]
            and second != first, "C124 same-byte replacement was not visible")
    print("C124 same-byte EXE replacement changed real snapshot mtime")
    for path in (output, cache_dir / "artifact"):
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


def main():
    require_unoptimized()
    verify = script("verify-macos-r8")
    workflow = (REPO / WORKFLOW).read_text(encoding="utf-8")
    verify_step, shell_steps = check_workflow(workflow)
    check_workflow_regressions(workflow, shell_steps)
    with tempfile.TemporaryDirectory(prefix="r8-macos-contract-") as temporary:
        root = Path(temporary).resolve()
        current = fixture(root / "synthetic", verify)
        require(verify.verify(current, REPO)["complete"] is True, "new raw control failed")
        check_archive_cases(root, verify)
        check_raw_cases(root, verify, current)
        check_autocrlf(root)
        check_excerpts(root, current, verify)
        check_echo(root, verify_step)
        check_snapshots(root, current, verify)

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
