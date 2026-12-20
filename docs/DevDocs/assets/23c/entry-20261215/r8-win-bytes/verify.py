"""Verify the Windows byte-boundary receipts and live fixed inputs."""

import argparse
import copy
import hashlib
from functools import cache
import io
import json
import math
import os
from pathlib import Path, PureWindowsPath
import re
import subprocess
import sys
import tarfile

sys.dont_write_bytecode = True

from prepare import (
    BATCH, HEAD, HERE, MANIFEST, REPO, RUN_NAME, archive_args, build_script, candidate_bytes,
    check_input_commit, git, load_previous, previous, prior, require, sha, unique_json,
)
from probe import (
    ARTIFACT, BLOCK, BUILD_COMMAND, BUILD_LOG, BYTE_LIMIT, CANDIDATE, CASES, CLEANUP_PATHS,
    DOMAIN, EXACT, EXPECTED_ERRORS, FIXED_TOTALS, NOT_RUN, PRELOAD, READ_SOURCES, REQUEST_ENV,
    SOURCE, SPARSE, SUPPORT, build_log_header, check_fixture, fixed_inventory,
    inventory_totals, request_id,
)

CAPTURE_SHA256 = "72aa6e28de691531e721b7ed67883a26f18aa7d45a5d85151434543d7f924058"
EVIDENCE_HEAD = "ba08eea73c8231f88e8c30c8ce74d5a6e754cbe0"
DOCS = {"README.md", "commands.md"}
PUBLISHED_SUPPORT = set(SUPPORT) | DOCS | {"verify.py", "verify-regressions.py"}
RECEIPT_PATH = HERE.relative_to(REPO).as_posix()
REVIEW_PATH = "docs/DevDocs/assets/23b/entry-20261213/review"
REVIEW_FILES = {f"{REVIEW_PATH}/{name}" for name in ("README.md", "review.json")}
INVENTORY_PATH = previous.INVENTORY_PATH
# DOS header, PE signature, COFF header, PE32+ fixed optional header and one section header.
PE32_PLUS_MIN_HEADERS = 64 + 4 + 20 + 112 + 40
CARGO_BUILD_TIMEOUT_SECONDS = 2_400  # prepare.py's process.wait timeout
BUILD_WRAPPER_ALLOWANCE_SECONDS = 30  # cmd, vcvars and tool version probes
FIXTURE_SIZE_MEASUREMENT = {
    "bytes": "Logical file length used by the cumulative inventory byte budget.",
    "allocation_bytes": "GetCompressedFileSizeW returned 1 B for z-tail.bin.",
    "tail_file_standard_info_allocation_size": "not_run in the original capture",
}
GATES = {
    "check:docs": "bun run check:docs",
    "check:usedocs": "bun run check:usedocs",
    "check:layout": "bun run check:layout",
    "diff-check": "git diff --check",
    "new-evidence-diff-check": "git -c core.safecrlf=false diff --no-index --check -- /dev/null <file>",
    "py_compile": "python -B - (py_compile with temporary cfile paths on D:)",
    "py_compile-wsl": "python3 -B - (py_compile with temporary cfile paths on D:)",
}


def load_roots_verifier():
    """Bind the pinned verifier's imports to its own prepare and probe modules."""
    saved = {name: sys.modules.get(name) for name in ("prepare", "probe")}
    try:
        sys.modules["prepare"] = previous
        roots_probe = load_previous("r8-win-roots", "probe.py")
        sys.modules["probe"] = roots_probe
        return load_previous("r8-win-roots", "verify.py")
    finally:
        for name, value in saved.items():
            if value is None:
                sys.modules.pop(name, None)
            else:
                sys.modules[name] = value


base = load_roots_verifier()
same = base.same
positive = base.positive
windows = base.windows
read_receipt = base.read_receipt


@cache
def blob(path, commit=HEAD):
    return git(REPO, "show", f"{commit}:{path}")


def artifact_names():
    names = {ARTIFACT, CANDIDATE, BUILD_COMMAND, BUILD_LOG, "fixed-roots.json", "cleanup.json"}
    for case in CASES:
        names.update(f"{case}.{suffix}" for suffix in (
            "fixture.json", "stdout.log", "stderr.log", "run.stdout.log", "run.stderr.log", "identity.json",
        ))
        if case not in EXPECTED_ERRORS:
            names.add(f"{case}.success.json")
    return names


def check_indexes(files, summary, publication):
    expected = artifact_names() | ({"validation.json"} if publication else set())
    support = PUBLISHED_SUPPORT if publication else set(SUPPORT)
    same(sorted(summary["artifacts"]), sorted(expected), "artifact index set")
    same(sorted(summary["supporting_artifacts"]), sorted(support), "support index set")
    same(sorted(files), sorted(expected | support | {"summary.json"}), "receipt file set")
    for index in ("artifacts", "supporting_artifacts"):
        for name, digest in summary[index].items():
            require(sha(files[name]) == digest, f"{name}: digest differs")
    for name in support:
        require(files[name] == (HERE / name).read_bytes() and files[name].endswith(b"\n"),
                f"{name}: differs from the trusted checkout")


def check_git(skip_git_status=False):
    checkout = git(REPO, "rev-parse", "HEAD").decode().strip()
    check_input_commit(checkout)
    if skip_git_status:
        return "not_run"
    git(REPO, "-c", "core.safecrlf=false", "diff", "--quiet", "--no-ext-diff", checkout, "--", *prior.PRODUCTION_INPUTS)
    lines = git(REPO, "status", "--porcelain=v1", "--untracked-files=normal", "--no-renames").decode().splitlines()
    unexpected = [line for line in lines
                  if line != "?? .codex-tmp/" and not line[3:].startswith(f"{RECEIPT_PATH}/")
                  and not (line.startswith(" M ") and line[3:] in REVIEW_FILES)]
    require(not unexpected, f"unexpected Git status entries: {unexpected}")
    return "ok"


def check_build(files, summary):
    run, build = summary["run_dir"], summary["build"]
    original, archive_raw = blob(MANIFEST), git(REPO, *archive_args())
    same(summary["archive"], {"argv": archive_args(), "sha256": sha(archive_raw), "line_endings": "LF"}, "Git archive")
    with tarfile.open(fileobj=io.BytesIO(archive_raw)) as archive:
        require(archive.extractfile(MANIFEST).read() == original, "archive manifest differs")
        source_files = sum(member.isfile() for member in archive)
    candidate = candidate_bytes(original, run)
    require(files[CANDIDATE] == candidate, "candidate manifest bytes differ")
    require(summary["original_manifest_sha256"] == sha(original)
            and summary["worktree_manifest_sha256"] in {sha(original), sha(original.replace(b"\n", b"\r\n"))}
            and (REPO / MANIFEST).read_bytes() in {original, original.replace(b"\n", b"\r\n")},
            "canonical or working-tree manifest differs")
    command = build["command"]
    require(isinstance(command, list) and len(command) == 4
            and PureWindowsPath(command[0]).is_absolute()
            and PureWindowsPath(command[0]).name.lower() == "cmd.exe"
            and command[1:] == ["/d", "/c", windows(f"{run}/build.cmd")], "Cargo launcher differs")
    elapsed = build["elapsed_seconds"]
    require(type(elapsed) in (int, float) and 0 < elapsed < math.inf and base.digest(build["core_sha256"]),
            "invalid Cargo duration or core digest")
    require(type(build["core_bytes"]) is int and build["core_bytes"] >= PE32_PLUS_MIN_HEADERS + len(candidate),
            "candidate core size cannot hold PE32+ headers and the embedded manifest")
    same(build, {
        "checkout_head": HEAD, "archive_sha256": sha(archive_raw), "snapshot_files_checked": source_files,
        "manifest_sha256": sha(candidate), "command": command, "argv": prior.CARGO_ARGS,
        "cwd": f"{run}/source", "target_dir": f"{run}/target", "target_mode": "isolated",
        "reused_target": False, "cargo_profile_dev_opt_level": 1, "cargo_build_jobs": 2, "exit": 0,
        "elapsed_seconds": elapsed, "core_path": f"{run}/target/debug/xiao-core.exe",
        "core_sha256": build["core_sha256"], "core_bytes": build["core_bytes"],
        "core_machine": 0x8664, "embedded_manifest_matches": True,
    }, "candidate build")
    require(files[BUILD_COMMAND] == build_script(run, sha(archive_raw), sha(candidate)), "Cargo command bytes differ")
    header, separator, output = files[BUILD_LOG].partition(b"\n")
    require(separator and header + separator == build_log_header(build), "Cargo log header differs")
    text = output.decode("utf-8")
    lines = text.splitlines()
    markers = [f"source_head {HEAD}", "candidate_roots 5", f"snapshot_sha256 {sha(archive_raw)}",
               f"candidate_manifest_sha256 {sha(candidate)}"]
    require(lines[:4] == markers and all(lines.count(marker) == 1 for marker in markers), "Cargo log binding differs")
    same(prior.parse_build_log(text), base.SDK, "Cargo toolchain")
    initialized = "[vcvarsall.bat] Environment initialized for: 'x64'"
    require(lines.count(initialized) == 1, "Cargo vcvars x64 initialization differs")
    msvc = PureWindowsPath(previous.VCVARS.as_posix()).parents[2]
    tool_dir = msvc / "Tools" / "MSVC" / base.SDK["vctools"] / "bin" / "Hostx64" / "x64"
    positions = [lines.index(initialized)]
    for tool in ("link.exe", "cl.exe"):
        path = str(tool_dir / tool)
        require(lines.count(path) == 1, f"Cargo MSVC {tool} path differs")
        positions.append(lines.index(path))
    require(positions == sorted(positions), "Cargo vcvars and MSVC tool order differs")
    require(lines.count("Cargo target: " + windows(f"{run}/target")) == 1
            and lines.count("host: x86_64-pc-windows-msvc") == 1, "Cargo target or host differs")
    require([line.strip() for line in lines if line.lstrip().startswith("cargo_exit")] == ["cargo_exit 0"]
            and lines[-1] == "cargo_exit 0", "Cargo exit markers differ")
    finished = [line for line in lines if line.lstrip().startswith("Finished ")]
    require(finished == [lines[-2]], "Cargo completion differs")
    completion = re.fullmatch(
        r"\s*Finished \x60dev\x60 profile \[optimized \+ debuginfo\] target\(s\) in "
        r"(?:(?P<minutes>[1-9][0-9]?)m (?P<remainder>[0-5]?[0-9])"
        r"|(?P<seconds>[0-9]{1,2}(?:\.[0-9]{1,2})?))s",
        finished[0],
    )
    require(completion is not None, "Cargo completion duration format differs")
    minutes = int(completion["minutes"] or 0)
    seconds = completion["remainder"] or completion["seconds"]
    cargo_seconds = minutes * 60 + float(seconds)
    require(0 < cargo_seconds <= (CARGO_BUILD_TIMEOUT_SECONDS if minutes else 60),
            "Cargo completion duration out of range")
    # Cargo prints whole seconds for minutes, and prepare rounds its outer timer to milliseconds.
    decimal_places = len(seconds.partition(".")[2])
    rounding = 10 ** -decimal_places + 0.001
    require(cargo_seconds - rounding <= elapsed <= cargo_seconds + rounding + BUILD_WRAPPER_ALLOWANCE_SECONDS,
            f"Cargo wall time differs from completion duration: {elapsed} s vs {cargo_seconds:g} s")
    compiled = []
    for line in lines:
        if line.lstrip().startswith("Compiling xiao-"):
            match = re.fullmatch(r"\s*Compiling (xiao-[\w-]+) v\S+ \((.+)\)", line)
            require(match is not None, "invalid Cargo compilation record")
            crate, path = match.groups()
            require(path == windows(f"{run}/source/core/rust/crates/{crate}"), "Cargo source path differs")
            compiled.append(crate)
    require(compiled.count("xiao-codegen-llvm") == compiled.count("xiao-driver") == 1,
            "required candidate crates were not compiled")
    return unique_json(original), build


def check_fixed(files, summary, manifest):
    fixed = unique_json(files["fixed-roots.json"])
    same(fixed, unique_json(blob(f"{INVENTORY_PATH}/fixed-roots.json")), "historical fixed-root inventory")
    same([row["root"] for row in fixed], manifest["link_directories"], "fixed-root order")
    same([row["totals"] for row in fixed], [prior.totals(row["entries"]) for row in fixed], "per-root totals")
    same(summary["fixed_totals"], inventory_totals(fixed), "recomputed fixed totals")
    same(summary["fixed_totals"], FIXED_TOTALS, "fixed totals")
    materials = {windows(row["path"]): row["sha256"] for row in manifest["files"]}
    require(len(materials) == len(manifest["files"]) == 95, "fixed-material set differs")
    same(summary["materials_sha256"], materials, "fixed-material digests")
    return fixed


def ordered(text, markers, label):
    offsets = [text.index(marker) for marker in markers]
    require(offsets == sorted(set(offsets)), f"{label}: source order differs")


def check_source(summary):
    sources = {path: blob(path) for path in READ_SOURCES}
    same(summary["read_evidence"], {
        "method": "source-order+process-io+last-byte-lock", "block_bytes": BLOCK,
        "sources": {path: sha(data) for path, data in sources.items()},
    }, "read-source binding")
    budget, inputs, tools, obfuscation = [sources[path].decode("utf-8") for path in READ_SOURCES]
    require("const BLOCK_BYTES: usize = 64 * 1024;" in budget
            and "const INVENTORY_BYTES: u64 = 2 * 1024 * 1024 * 1024;" in inputs, "byte limit or block changed")
    hash_file = budget.split("fn hash_file(", 1)[1].split("#[cfg(test)]", 1)[0]
    ordered(hash_file, [
        "let metadata = std::fs::metadata(path)", "if metadata.len() > self.max_bytes - self.bytes",
        "let mut file = File::open(path)", "if opened.len() > self.max_bytes - self.bytes",
        "let mut hash = Sha256::new()", "let remaining = (self.max_bytes - self.bytes).min(BLOCK_BYTES as u64)",
        "if remaining == 0", "let mut probe = [0u8; 1]", ".read(&mut probe)", "if read == 0",
        ".read(&mut block[..remaining])", "self.bytes += n as u64", "hash.update(&block[..n])",
    ], "streaming hash")
    directory = inputs.split("pub(super) fn directory_identity(", 1)[1].split("fn collect_directory", 1)[0]
    ordered(directory, ["let mut budget = Budget::new", "SearchRoots::new", "for directory in roots.directories()",
                        "collect_directory("], "shared inventory budget")
    collect = inputs.split("fn collect_directory(", 1)[1].split("fn fixed_gcc_inventory_alias", 1)[0]
    ordered(collect, ["budget.node()?", "entries.sort()", "for path in entries", "budget.digest(&target)?"],
            "sorted file hashing")
    link = tools.split("pub(super) fn link_identity(", 1)[1]
    ordered(link, ["super::inputs::directory_identity(directories, deadline)?", "if module.uses_runtime"],
            "inventory before Runtime")
    require(obfuscation.count("tools::link_identity(") == 2, "expected two link-identity calls")
    ordered(obfuscation, ["let (link_identity, resolved_link_args) = tools::link_identity(",
                         "if tools::link_identity(request, &artifact.module, &tools)?.0 != link_identity",
                         "let published_bytes = publish("], "two inventories before publication")
    require(EXACT == 1_192_409_508 and EXACT + FIXED_TOTALS["bytes"] == BYTE_LIMIT, "exact fixture arithmetic")


def check_warmup(summary, manifest):
    logs, run = summary["warmup"], summary["run_dir"]
    tools = {row["role"]: windows(row["path"]) for row in manifest["files"]}
    versions = (*prior.TOOL_ENV, "linker", "rustc")
    same(sorted(logs), sorted((*versions, "clang-probe-compile", "clang-probe-link", "rustc-native-static-libs")),
         "warmup record set")
    launcher, native = summary["build"]["command"][0], logs["rustc-native-static-libs"]
    require(isinstance(native["argv"], list) and native["argv"], "warmup rustc arguments missing")
    rustc = native["argv"][0]
    rust_path = PureWindowsPath(rustc)
    require(rust_path.is_absolute() and rust_path.name.lower() == "rustc.exe" and ".." not in rust_path.parts
            and not any(char in rustc for char in '"\r\n'), "warmup rustc executable differs")
    for name, row in logs.items():
        require(positive(row["elapsed_seconds"]), f"{name}: warmup timing differs")
        same(sorted(row), sorted(("argv", "cwd", "exit", "elapsed_seconds", "stdout", "stderr")), f"{name} warmup fields")
        require(type(row["exit"]) is int and row["exit"] == 0, f"{name}: warmup exit differs")
        if name in versions:
            exe = rustc if name == "rustc" else tools[name]
            same(row["argv"], f'{launcher} /d /c call "{exe}" --version', f"{name} version command")
            require(row["cwd"] == f"{run}/tmp" and row["stderr"] == "", f"{name}: version cwd or stderr differs")
            require(prior.tool_version(row["stdout"]) == (base.SDK["rustc"] if name == "rustc" else base.SDK["clang"]),
                    f"{name}: warmup version differs")
        elif name.startswith("clang-probe-"):
            mode = name.removeprefix("clang-probe-")
            args = ["-c", "probe.c", "-o", "probe.obj"] if mode == "compile" else ["probe.c", "-o", "probe.exe"]
            same(row["argv"], [tools["clang"], "-target", "x86_64-pc-windows-msvc", "-x", "c", *args],
                 f"{name} full command")
            require(row["cwd"] == f"{run}/tmp/warmup-clang" and row["stdout"] == row["stderr"] == "",
                    f"{name}: cwd or output differs")
    same(native["argv"], [rustc, "--crate-type=staticlib", "--print=native-static-libs",
         "--target=x86_64-pc-windows-msvc", "-o", windows(f"{run}/tmp/warmup-rust/probe.lib"),
         windows(f"{run}/tmp/warmup-rust/probe.rs")], "native-static-libs full command")
    require(native["cwd"] == f"{run}/tmp/warmup-rust" and native["stdout"] == ""
            and len(re.findall(r"(?m)^note: native-static-libs: \S.+", native["stderr"])) == 1,
            "native-static-libs cwd or marker differs")


def check_fixtures(files, summary):
    observed = []
    run = summary["run_dir"]
    for case in CASES:
        value = unique_json(files[f"{case}.fixture.json"])
        same(sorted(value), sorted(("case", "root", "before", "after", "lock")), f"{case} fixture fields")
        require(value["case"] == case and value["root"] == f"{run}/fixture", f"{case}: fixture root differs")
        same(value["before"], value["after"], f"{case} before/after fixture")
        entries = value["before"]
        check_fixture(case, entries)
        for entry in entries:
            same(sorted(entry), sorted(("name", "bytes", "allocation_bytes", "attributes", "volume", "file_id", "mtime_ns")),
                 f"{case} fixture metadata fields")
            require(all(positive(entry[key], int) for key in ("attributes", "volume", "file_id", "mtime_ns")),
                    f"{case}: fixture metadata counters differ")
        if case == "bytes-over-locked":
            offset = BYTE_LIMIT - 1
            success = {"offset": offset, "ok": True, "winerror": 0, "read_bytes": 1, "data_hex": "00"}
            same(value["lock"], {
                "file": f"{run}/fixture/{SPARSE}", "offset": offset, "length": 1, "lock_flags": 3,
                "before_lock": success, "preceding_byte": success | {"offset": offset - 1},
                "while_locked": {"offset": offset, "ok": False, "winerror": 33, "read_bytes": 0, "data_hex": ""},
                "after_unlock": success,
            }, "last-byte lock witness")
        else:
            require(value["lock"] is None, f"{case}: unexpected lock")
        observed.append(entries)
    same(observed[0], observed[1], "exact fixture stability across cache hit")
    same(observed[2], observed[3], "over fixture stability across lock control")


@cache
def zero_digest(length):
    digest = hashlib.sha256()
    block = b"\x00" * (1024 * 1024)
    for _ in range(length // len(block)):
        digest.update(block)
    digest.update(block[:length % len(block)])
    return digest.hexdigest()


def check_identity(files, summary, fixed):
    artifact, payload, machine = base.check_artifact({"artifact-64.exe.gz.b64": files[ARTIFACT]})
    identity = unique_json(payload)
    archived = unique_json(blob(prior.ARCHIVED_IDENTITY))
    roots = archived["runtime_link_inputs"]["sdk_crt_search_inputs"]
    require(len(roots) == 4, "historical identity root count differs")
    expected = archived | {"core_sha256": summary["build"]["core_sha256"],
                           "runtime_link_inputs": archived["runtime_link_inputs"] | {
                               "sdk_crt_search_inputs": [{"files": [{"name": SPARSE, "sha256": zero_digest(EXACT)}]}, *roots],
                           }}
    same(identity, expected, "full identity, fixture digest and fixed-root identities")
    require(payload == prior.canonical(identity), "noncanonical embedded identity")
    for root, row in zip(roots, fixed):
        names = sorted(entry["name"].replace("\\", "/") for entry in root["files"])
        same(names, [entry["name"] for entry in row["entries"] if entry["bytes"] is not None], "fixed identity names")
    return artifact, payload, machine, identity


def check_case(files, summary, manifest, row, artifact, payload, machine, identity):
    case, run, checkout, bun = row["case"], summary["run_dir"], summary["checkout_path"], summary["bun_path"]
    work = f"{run}/cli"
    key, exe_sha, build = sha(payload), sha(artifact), summary["build"]
    req_id, core = request_id(run, case), windows(build["core_path"])
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    same(row["candidate_core"], {"sha256": build["core_sha256"], "bytes": build["core_bytes"],
         "machine": 0x8664, "manifest_sha256": build["manifest_sha256"]}, f"{case} candidate core")
    require(row["cwd"] == work and row["request_id"] == req_id, f"{case}: cwd or request ID differs")
    same(row["argv"], [bun, "--preload", windows(f"{checkout}/{PRELOAD}"), windows(f"{checkout}/{prior.CLI}"),
                       *prior.BUILD_ARGS], f"{case} Bun argv")
    same(row["environment"], {
        **{name: tools[role] for role, name in prior.TOOL_ENV.items()},
        "XIAO_RUNTIME_LIBRARY": windows(prior.RUNTIME.as_posix()), "XIAO_HOME": windows(f"{work}/home"),
        "TEMP": windows(f"{run}/tmp"), "TMP": windows(f"{run}/tmp"), "NO_COLOR": "1",
        "RUSTUP_TOOLCHAIN": prior.TOOLCHAIN, "path_prefix": windows(prior.LLVM.as_posix() + "/bin"),
        "XIAO_CORE_PATH": core, REQUEST_ENV: req_id,
    }, f"{case} environment")
    base.check_resources(row, bun, core, None)
    resources = row["resources"]
    # Allow one extra sample for the first unslept iteration and elapsed-time rounding.
    max_samples = math.ceil(row["elapsed_seconds"] * 1000 / resources["sleep_ms"]) + 1
    require(resources["samples"] <= max_samples, f"{case}: sample count exceeds elapsed time and sleep interval")
    core_rows = [proc for proc in resources["processes"] if proc["exe"].lower() == "xiao-core.exe"]
    require(len(core_rows) == 1, f"{case}: expected one observed core")
    minimum = {"bytes-exact": 2 * BYTE_LIMIT, "bytes-exact-hit": 2 * BYTE_LIMIT,
               "bytes-over": BYTE_LIMIT, "bytes-over-locked": BYTE_LIMIT - BLOCK}[case]
    require(core_rows[0]["read_transfer_bytes"] >= minimum
            and core_rows[0]["read_operations"] >= math.ceil(minimum / BLOCK), f"{case}: core read witness too small")
    require(files[f"{case}.identity.json"] == payload and row["identity_sha256"] == key
            and row["exe_sha256"] == exe_sha and row["exe_machine"] == machine, f"{case}: EXE/identity differs")
    require(row["identity_sha256_before"] == (None if case == "bytes-exact" else key), f"{case}: prior identity differs")
    same(row["run"], {"argv": [windows(f"{work}/{prior.OUTPUT_NAME}")], "exit": 0,
                     "stdout_hex": "310a", "stderr_hex": ""}, f"{case} executable run")
    require(files[f"{case}.run.stdout.log"] == b"1\n" and files[f"{case}.run.stderr.log"] == b"",
            f"{case}: executable stdout/stderr differs")
    stdout = files[f"{case}.stdout.log"]
    require(stdout.endswith(b"\n") and stdout.count(b"\n") == 1 and files[f"{case}.stderr.log"] == b"",
            f"{case}: expected one JSON line and empty stderr")
    response = unique_json(stdout)
    if case in EXPECTED_ERRORS:
        error = unique_json(blob(f"{INVENTORY_PATH}/inventory-entries.stdout.log"))
        code, stage = EXPECTED_ERRORS[case][1:]
        error["request_id"], error["error"]["code"], error["error"]["phase"] = req_id, code, stage
        same(response, error, f"{case} CLI rejection")
        same([row["exit"], row["code"], row["stage"]], list(EXPECTED_ERRORS[case]), f"{case} rejection")
        require(row["status"] == "rejected" and row["protected_identity_sha256"] == key
                and row["cache_unchanged"] is row["exe_unchanged"] is row["no_ir_or_staging"] is True
                and "cache_hit" not in row, f"{case}: rejection protection differs")
    else:
        hit = case == "bytes-exact-hit"
        same([row["exit"], row["code"], row["stage"]], [0, None, None], f"{case} result")
        require(row["status"] == "success" and row["cache_hit"] is hit, f"{case}: success flags differ")
        value = response["value"]["value"]
        same(response, {"type": "result", "request_id": req_id, "operation": "build", "exit_code": 0,
             "exit_name": "success", "diagnostics": [], "report": None, "events": [], "metrics": None,
             "value": {"kind": "obfuscation", "value": value}, "artifact": None}, f"{case} CLI result")
        same(unique_json(value), {"cache_hit": hit, "domain": DOMAIN, "identity_sha256": key,
             "parameters_version": 1, "passes": ["sub"], "pipeline": identity["pipeline"], "published": True},
             f"{case} publication token")
        cache = prior.canonical({"domain": DOMAIN, "key": key, "exe_sha256": exe_sha,
                                 "identity": identity, "success": True, "map_sha256": None})
        require(files[f"{case}.success.json"] == cache, f"{case}: success cache bytes differ")
    state = row["after"]
    cache = prior.canonical({"domain": DOMAIN, "key": key, "exe_sha256": exe_sha,
                             "identity": identity, "success": True, "map_sha256": None})
    wanted = {f"{key}/artifact": artifact, f"{key}/success.json": cache}
    same(sorted(state["cache_files"]), sorted(wanted), f"{case} cached file set")
    for name, data in wanted.items():
        metadata = state["cache_files"][name]
        require(positive(metadata["mtime_ns"], int), f"{case}: cache mtime missing")
        same(metadata, {"sha256": sha(data), "bytes": len(data), "mtime_ns": metadata["mtime_ns"]},
             f"{case} cache metadata")
    require(positive(state["exe_mtime_ns"], int) and not row["before"]["ir_and_staging"], f"{case}: mtime or prior IR")
    same(state, {"exe_sha256": exe_sha, "exe_bytes": len(artifact), "exe_mtime_ns": state["exe_mtime_ns"],
         "cache_directories": [key], "cache_files": state["cache_files"], "ir_and_staging": []}, f"{case} post-state")


def check_cleanup(files, summary):
    run = summary["run_dir"]
    expected = {"run_dir": run, "removed": True, "paths": {
        name: {"path": f"{run}/{rel}", "removed": True} for name, rel in CLEANUP_PATHS.items()
    }, "leftovers": [], "shared_target": None}
    same(unique_json(files["cleanup.json"]), expected, "cleanup receipt")
    same(summary["cleanup"], expected, "cleanup summary")


def check_live(summary, manifest, fixed, identity):
    if os.name != "nt":
        return {"status": "not_run", "reason": "Windows paths, allocation and cleanup checks require Windows"}
    require(not Path(summary["run_dir"]).exists(), "isolated run directory remains")
    same(fixed_inventory(manifest), fixed, "live fixed-root inventory")
    same(prior.materials_sha256(manifest), summary["materials_sha256"], "live fixed materials")
    require(prior.file_sha(prior.RUNTIME) == prior.RUNTIME_SHA and
            prior.file_sha(REPO / SOURCE) == summary["source_sha256"], "live Runtime or source differs")
    for inventory, root in zip(fixed, identity["runtime_link_inputs"]["sdk_crt_search_inputs"][1:]):
        for row in root["files"]:
            path = Path(inventory["root"]) / row["name"]
            require(prior.file_sha(path) == row["sha256"], f"live fixed file differs: {path}")
    return {"status": "ok", "fixed_files_hashed": 665, "materials_hashed": 95, "cleanup_verified": True}


def check_validation(files):
    report = unique_json(files["validation.json"])
    same(sorted(report), ["commands", "git_status", "head"], "validation fields")
    require(report["head"] == HEAD, "validation HEAD differs")
    same(report["git_status"], ["?? .codex-tmp/", f"?? {RECEIPT_PATH}/"], "validation Git status")
    same(sorted(report["commands"]), sorted(GATES), "validation command set")
    for name, command in GATES.items():
        row = report["commands"][name]
        exit_code = 1 if name == "new-evidence-diff-check" else 0
        same(row, {"argv": command, "exit": exit_code, "stdout": row["stdout"], "stderr": row["stderr"]},
             f"{name} gate")
        if name.startswith("check:"):
            require(row["stdout"] == "通过：未发现 A0 规则问题。\n"
                    and row["stderr"] == f"$ bun tools/repo-check/src/cli.ts {name.split(':')[1]}\n", f"{name}: gate output")
        else:
            require(row["stdout"] == row["stderr"] == "", f"{name}: unexpected gate output")


def check_receipt(receipt, skip_git_status=False, offline_only=False, raw_capture=False):
    require(__debug__, "verification requires Python without optimization")
    files = read_receipt(receipt)
    summary = unique_json(files["summary.json"])
    if summary.get("batch") in {"23C-R8-WIN-INVENTORY", "23C-R8-WIN-ROOTS"}:
        require(not raw_capture and not offline_only, "capture flags apply to byte receipts")
        working_tree = check_git(skip_git_status)
        result = base.check_receipt(receipt, skip_git_status=True)
        return result | {"wrapper_git_worktree": working_tree}
    same([summary["schema_version"], summary["batch"], summary["head"], summary["checkout_head"],
          summary["branch"], summary["complete"]],
         [2, BATCH, HEAD, HEAD, prior.BRANCH, True], "schema, batch, HEAD, branch or completion")
    run = summary["run_dir"]
    require(re.fullmatch(r"D:/Temp/" + RUN_NAME, run), "invalid isolated D: path")
    checkout_path, bun = PureWindowsPath(summary["checkout_path"]), PureWindowsPath(summary["bun_path"])
    require(checkout_path.is_absolute() and ".." not in checkout_path.parts
            and bun.is_absolute() and bun.name.lower() == "bun.exe" and ".." not in bun.parts, "invalid checkout or Bun path")
    require(summary["platform_family"] == "windows-x86_64" and summary["platform"].startswith("Windows-")
            and re.fullmatch(r"\d+\.\d+\.\d+", summary["python"])
            and re.fullmatch(r"\d+\.\d+\.\d+", summary["bun"]), "invalid Windows environment")
    publication = not raw_capture
    check_indexes(files, summary, publication)
    working_tree = check_git(skip_git_status)
    same(summary["limits"], prior.LIMITS, "limits")
    same(summary["not_run"], NOT_RUN, "not_run")
    require(summary["budget_policy"] == prior.BUDGET_POLICY and summary["fixed_inputs_unchanged"] is True
            and summary["source_path"] == SOURCE and summary["source_sha256"] == sha(blob(SOURCE))
            and summary["runtime_path"] == windows(prior.RUNTIME.as_posix())
            and summary["runtime_sha256"] == prior.RUNTIME_SHA, "fixed input binding differs")
    manifest, build = check_build(files, summary)
    fixed = check_fixed(files, summary, manifest)
    check_source(summary)
    check_warmup(summary, manifest)
    check_fixtures(files, summary)
    artifact, payload, machine, identity = check_identity(files, summary, fixed)
    rows = summary["records"]
    require([row["case"] for row in rows] == list(CASES), "CLI case set or order differs")
    for row in rows:
        check_case(files, summary, manifest, row, artifact, payload, machine, identity)
    miss, hit, over, locked = rows
    same(miss["before"], base.STATE, "clean miss state")
    same(hit["before"], miss["after"], "miss-to-hit state")
    require(hit["after"]["exe_mtime_ns"] > miss["after"]["exe_mtime_ns"], "cache hit EXE mtime must advance")
    same(hit["after"]["cache_files"], miss["after"]["cache_files"], "cache hit byte/mtime preservation")
    same(hit["after"], over["before"], "hit-to-over state")
    same(over["before"], over["after"], "over protection")
    same(over["after"], locked["before"], "over-to-lock state")
    same(locked["before"], locked["after"], "lock protection")
    check_cleanup(files, summary)
    original_capture = unique_json(blob(f"{RECEIPT_PATH}/summary.json", EVIDENCE_HEAD))
    if publication:
        check_validation(files)
        same(summary["fixture_size_measurement"], FIXTURE_SIZE_MEASUREMENT, "fixture size measurement")
        captured = copy.deepcopy(summary)
        captured["artifacts"].pop("validation.json")
        captured.pop("fixture_size_measurement")
        captured["supporting_artifacts"] = {name: original_capture["supporting_artifacts"][name] for name in SUPPORT}
        require(sha(prior.canonical(captured)) == CAPTURE_SHA256, "published capture differs from the trusted capture digest")
    archived_build = original_capture["build"]
    if build["core_sha256"] == archived_build["core_sha256"]:
        fields = ("core_bytes", "core_machine", "manifest_sha256")
        same([build[name] for name in fields], [archived_build[name] for name in fields], "known core metadata")
    live = ({"status": "not_run", "reason": "offline-only requested"} if offline_only
            else check_live(summary, manifest, fixed, identity))
    return {
        "status": "ok", "batch": BATCH, "head": HEAD, "cases": len(rows), "mode": "publication" if publication else "raw-capture",
        "artifacts_hashed": len(summary["artifacts"]), "supporting_artifacts_hashed": len(summary["supporting_artifacts"]),
        "archive_sha256": summary["archive"]["sha256"], "core_sha256": build["core_sha256"],
        "identity_sha256": sha(payload), "exe_sha256": sha(artifact), "fixed_totals": FIXED_TOTALS,
        "git_worktree": working_tree, "offline": {"status": "ok"}, "live": live,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    parser.add_argument("--skip-git-status", action="store_true")
    parser.add_argument("--offline-only", action="store_true")
    parser.add_argument("--raw-capture", action="store_true")
    args = parser.parse_args()
    try:
        result = check_receipt(args.receipt.resolve(), args.skip_git_status, args.offline_only, args.raw_capture)
    except (ValueError, RuntimeError, OSError, KeyError, IndexError, TypeError, EOFError, subprocess.SubprocessError) as error:
        raise SystemExit(f"verification failed: {error}") from error
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
