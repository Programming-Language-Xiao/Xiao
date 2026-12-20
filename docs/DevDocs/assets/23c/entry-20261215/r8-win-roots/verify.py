"""Verify the Windows root-boundary receipt offline and recheck live inputs on Windows."""

import argparse
import base64
import gzip
import io
import json
import math
import os
from pathlib import Path, PureWindowsPath
import re
import stat
import subprocess
import sys
import tarfile

sys.dont_write_bytecode = True

from prepare import (
    BATCH, CARGO_ARGS, COUNTS, HEAD, HERE, INVENTORY_PATH, LLVM, MANIFEST, REPO, RUNTIME,
    RUNTIME_SHA, RUN_NAME, SOURCE, TOOLCHAIN, archive_args, build_script, candidate_bytes,
    fixture_paths, git, require, sha, unique_json,
)
from probe import (
    CASES, DOMAIN, FIXED_TOTALS, INPUTS, NOT_RUN, PRELOAD, PRIOR_HEAD, REFERENCE,
    REJECTION, REQUEST_ENV, SUPPORT, TRACE_EVIDENCE, build_log_header,
    fixed_inventory, inventory_totals, prior, request_id, verify_pe,
)

DOCS = {"README.md", "commands.md"}
EVIDENCE_HEAD = "d10240ba1fb6c00d41f6691df1b319679f329432"
REVIEW_PATH = "docs/DevDocs/assets/23b/entry-20261213/review"
REVIEW_FILES = {f"{REVIEW_PATH}/{name}" for name in ("README.md", "review.json")}
GATES = {
    "check:docs": "bun run check:docs",
    "check:usedocs": "bun run check:usedocs",
    "check:layout": "bun run check:layout",
    "diff-check": "git diff --check",
    "new-evidence-diff-check": "git diff --no-index --check",
    "py_compile": "python -B - (py_compile with temporary cfile paths on D:)",
}
RECEIPT_PATH = HERE.relative_to(REPO).as_posix()
SDK = {"vctools": "14.52.37025", "windows_sdk": "10.0.28000.0", "clang": "23.1.7",
       "rustc": "rustc 1.96.0 (ac68faa20 2026-05-25)"}
STATE = {"exe_sha256": None, "exe_bytes": None, "exe_mtime_ns": None, "cache_directories": [],
         "cache_files": {}, "ir_and_staging": []}


def same(actual, expected, label):
    require(prior.canonical(actual) == prior.canonical(expected), f"{label} differs")


def digest(value):
    return isinstance(value, str) and re.fullmatch(r"[0-9a-f]{64}", value) is not None


def positive(value, kind=None):
    return type(value) in ((int, float) if kind is None else (kind,)) and 0 < value and math.isfinite(value)


def windows(value):
    return str(PureWindowsPath(value))


def git_blob(path, commit=HEAD):
    return git(REPO, "show", f"{commit}:{path}")


def read_receipt(receipt):
    root = receipt.resolve(strict=True)
    require(root.is_dir(), f"invalid receipt directory: {root}")
    files = {}
    for path in root.iterdir():
        name = path.name
        info = path.lstat()
        require(not any(char in name for char in "/\\:") and stat.S_ISREG(info.st_mode)
                and not getattr(info, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT
                and path.resolve(strict=True).parent == root, f"invalid receipt entry: {name}")
        require(info.st_size < prior.EVIDENCE_LIMIT, f"evidence file must be smaller than 1 MiB: {name}")
        with path.open("rb") as handle:
            raw = handle.read(prior.EVIDENCE_LIMIT)
        require(len(raw) < prior.EVIDENCE_LIMIT and b"\r" not in raw, f"size or line endings differ: {name}")
        raw.decode("utf-8")
        files[name] = raw
    return files


def check_indexes(files, summary, publication):
    expected = {"cleanup.json", "fixed-roots.json", "artifact-64.exe.gz.b64"}
    for count in COUNTS:
        expected.update({f"candidate-windows-{count}.json", f"build-command-{count}.txt",
                         f"windows-core-{count}-build.log"})
    for case in CASES:
        expected.update(f"{case}.{suffix}" for suffix in (
            "fixture.json", "stdout.log", "stderr.log", "run.stdout.log", "run.stderr.log", "identity.json"
        ))
        if CASES[case] == 64:
            expected.add(f"{case}.success.json")
    if publication:
        expected.add("validation.json")
    supporting = set(SUPPORT) | (DOCS if publication else set())
    require(set(summary["artifacts"]) == expected, "artifact index set differs")
    require(set(summary["supporting_artifacts"]) == supporting, "support index set differs")
    require(set(files) == expected | supporting | {"summary.json"}, "unexpected or missing receipt file")
    for index in ("artifacts", "supporting_artifacts"):
        for name, expected_sha in summary[index].items():
            require(sha(files[name]) == expected_sha, f"{name}: digest differs")
    for name in sorted(supporting):
        require(files[name] == (HERE / name).read_bytes() and files[name].endswith(b"\n"),
                f"{name}: differs from the running trusted checkout")


def check_git(summary, skip_git_status):
    checkout = git(REPO, "rev-parse", "HEAD").decode().strip()
    for head in (PRIOR_HEAD, checkout, summary["checkout_head"]):
        require(isinstance(head, str) and re.fullmatch(r"[0-9a-f]{40}", head), "invalid checkout commit")
        require(git(REPO, "rev-parse", "--verify", f"{head}^{{commit}}").decode().strip() == head,
                "checkout revision is not a commit")
        git(REPO, "diff", "--quiet", "--no-ext-diff", HEAD, head, "--", *prior.PRODUCTION_INPUTS)
    if skip_git_status:
        return "not_run"
    git(REPO, "-c", "core.safecrlf=false", "diff", "--quiet", "--no-ext-diff", checkout, "--", *prior.PRODUCTION_INPUTS)
    status = git(REPO, "status", "--porcelain=v1", "--untracked-files=normal", "--no-renames").decode().splitlines()
    unexpected = [line for line in status
                  if line != "?? .codex-tmp/" and not line[3:].startswith(f"{RECEIPT_PATH}/")
                  and not (line.startswith(" M ") and line[3:] in REVIEW_FILES)]
    require(not unexpected, f"unexpected git status entries: {unexpected}")
    return "ok"


def check_build(files, run, original, count, build, source_files, archived_build):
    require(positive(build["elapsed_seconds"]) and positive(build["core_bytes"], int)
            and digest(build["core_sha256"]), f"roots-{count}: invalid build duration or core")
    command = build["command"]
    require(isinstance(command, list) and len(command) == 4
            and PureWindowsPath(command[0]).is_absolute()
            and PureWindowsPath(command[0]).name.lower() == "cmd.exe"
            and command[1:] == ["/d", "/c", windows(f"{run}/build-{count}.cmd")], "Cargo launch differs")
    name = f"candidate-windows-{count}.json"
    candidate = files[name]
    require(candidate == candidate_bytes(original, fixture_paths(run, count)),
            f"roots-{count}: candidate manifest bytes differ")
    same(build, {
        "roots": count, "exit": 0, "elapsed_seconds": build["elapsed_seconds"], "command": command, "argv": CARGO_ARGS,
        "cwd": f"{run}/source", "target_dir": f"{run}/target", "target_mode": "isolated",
        "reused_isolated_target": count == 65, "cargo_profile_dev_opt_level": 1, "cargo_build_jobs": 2,
        "manifest": name, "manifest_sha256": sha(candidate), "snapshot_files_checked": source_files,
        "core_path": f"{run}/cores/roots-{count}/xiao-core.exe", "core_sha256": build["core_sha256"],
        "core_bytes": build["core_bytes"], "core_machine": 0x8664, "embedded_manifest_matches": True,
        "build_command": f"build-command-{count}.txt", "log": f"windows-core-{count}-build.log",
    }, f"roots-{count} build")
    require(files[build["build_command"]] == build_script(run, count), f"roots-{count}: build command differs")
    log = files[build["log"]]
    header, separator, raw = log.partition(b"\n")
    require(separator and header + separator == build_log_header(build), f"roots-{count}: build log header differs")
    text = raw.decode("utf-8")
    same(prior.parse_build_log(text), SDK, f"roots-{count} toolchain")
    markers = [
        f"source_head {HEAD}", f"candidate_roots {count}", f"Cargo target: {windows(run + '/target')}",
        "23.1.7", "host: x86_64-pc-windows-msvc",
    ]
    lines = text.splitlines()
    require(lines[:2] == markers[:2] and all(lines.count(marker) == 1 for marker in markers),
            f"roots-{count}: build log markers differ")
    exit_line = f"cargo_exit {build['exit']}"
    require([line.strip() for line in lines if line.lstrip().startswith("cargo_exit")] == [exit_line]
            and lines[-1] == exit_line, f"roots-{count}: Cargo exit records differ")
    finished = [line for line in lines if line.lstrip().startswith("Finished ")]
    require(finished == [lines[-2]]
            and re.fullmatch(r"\s*Finished `dev` profile \[optimized \+ debuginfo\] target\(s\) in .+", lines[-2]),
            f"roots-{count}: Cargo completion differs")
    compiled = []
    for line in lines:
        if line.lstrip().startswith("Compiling xiao-"):
            match = re.fullmatch(r"\s*Compiling (xiao-[\w-]+) v\S+ \((.+)\)", line)
            require(match is not None, f"roots-{count}: invalid Cargo compilation record")
            crate, path = match.groups()
            require(path == windows(f"{build['cwd']}/core/rust/crates/{crate}"),
                    f"roots-{count}: Cargo source path differs for {crate}")
            compiled.append(crate)
    for crate in ("xiao-codegen-llvm", "xiao-driver"):
        require(compiled.count(crate) == 1, f"roots-{count}: Cargo did not recompile {crate}")
    if archived_build is not None:
        fields = ("core_sha256", "core_bytes")
        same([build[key] for key in fields], [archived_build[key] for key in fields],
             f"roots-{count} archived core SHA-256 and size")
        require(log == git_blob(f"{RECEIPT_PATH}/{build['log']}", EVIDENCE_HEAD),
                f"roots-{count}: build log differs from the Git archive")
    return build


def check_guard(summary):
    source = git_blob(INPUTS)
    text = source.decode("utf-8")
    constructor = text.split("pub fn new(directories: &[PathBuf], budget: &Budget)", 1)[1].split("Ok(Self", 1)[0]
    directory_id = text.split("pub(super) fn directory_identity(", 1)[1].split("fn collect_directory", 1)[0]
    markers = ("if directories.len() > SEARCH_ROOTS_MAX", 'return Err(failure(7, "identity-resource-budget"))',
               "for directory in directories", "require_immutable(directory)?", "std::fs::canonicalize(directory)")
    offsets = [constructor.index(marker) for marker in markers]
    require(offsets == sorted(set(offsets)) and "const SEARCH_ROOTS_MAX: usize = 64;" in text,
            "length guard changed relative to directory access")
    require(directory_id.index("SearchRoots::new(directories, &budget)?") < directory_id.index("collect_directory("),
            "inventory starts before the root length guard")
    tools_source = git_blob(INPUTS.replace("inputs.rs", "tools.rs")).decode("utf-8")
    link_id = tools_source.split("pub(super) fn link_identity(", 1)[1].split("let mut native", 1)[0]
    require(link_id.index("super::inputs::directory_identity(directories, deadline)?")
            < link_id.index("if module.uses_runtime"), "core link identity order changed")
    same(summary["guard"], TRACE_EVIDENCE | {"source": INPUTS, "source_sha256": sha(source)}, "guard evidence")


def check_fixed(files, summary, manifest):
    current = unique_json(files["fixed-roots.json"])
    reference = unique_json(git_blob(f"{INVENTORY_PATH}/fixed-roots.json"))
    same(current, reference, "historical fixed-root inventory")
    roots = manifest["link_directories"]
    same([row["root"] for row in current], roots, "fixed-root order")
    same([row["totals"] for row in current], [prior.totals(row["entries"]) for row in current],
         "recomputed per-root inventory totals")
    same(summary["fixed_totals"], inventory_totals(current), "recomputed fixed-root totals")
    same(summary["fixed_totals"], FIXED_TOTALS, "fixed-root totals")
    materials = {windows(row["path"]): row["sha256"] for row in manifest["files"]}
    require(len(materials) == len(manifest["files"]) == 95, "fixed-material set differs")
    same(summary["materials_sha256"], materials, "fixed materials")
    archived = git_blob(REFERENCE, PRIOR_HEAD)
    same(summary["historical_identity"], {"path": REFERENCE, "commit": PRIOR_HEAD, "sha256": sha(archived)},
         "historical identity anchor")
    return current, unique_json(archived)


def check_warmup(summary, manifest):
    logs = summary["warmup"]
    tools = {row["role"]: row["path"] for row in manifest["files"]}
    launcher = summary["builds"][0]["command"][0]
    first_lines = {
        "clang": "clang version 23.1.7 ",
        "llvm-as": "LLVM (http://llvm.org/):",
        "llc": "LLVM (http://llvm.org/):",
        "opt": "LLVM (http://llvm.org/):",
        "linker": "LLD 23.1.7 ",
    }
    versioned = tuple(first_lines)
    require(set(logs) == {*versioned, "rustc", "clang-probe-compile", "clang-probe-link", "rustc-native-static-libs"},
            "warmup record set differs")
    for name, row in logs.items():
        require(type(row["exit"]) is int and row["exit"] == 0 and positive(row["elapsed_seconds"]),
                f"{name}: warmup timing or exit")
        if name in versioned:
            require(row["version"] == SDK["clang"] and row["first_line"].startswith(first_lines[name])
                    and row["argv"] == f'{launcher} /d /c call "{windows(tools[name])}" --version',
                    f"{name}: warmup command or version differs")
    require(logs["rustc"]["version"] == SDK["rustc"]
            and prior.tool_version(logs["rustc"]["first_line"]) == SDK["rustc"], "warmup rustc version")
    for mode in ("compile", "link"):
        require(logs[f"clang-probe-{mode}"]["version"] == "probe", "warmup clang probe marker")
    native = logs["rustc-native-static-libs"]
    argv = native["argv"]
    require(isinstance(argv, list) and argv and isinstance(argv[0], str), "warmup rustc native-static-libs argv differs")
    rustc = PureWindowsPath(argv[0])
    require(rustc.is_absolute() and rustc.name.lower() == "rustc.exe" and ".." not in rustc.parts
            and not any(char in argv[0] for char in '"\r\n'), "warmup rustc executable differs")
    require(logs["rustc"]["argv"] == f'{launcher} /d /c call "{rustc}" --version',
            "warmup rustc version command differs")
    same(argv[1:], [
        "--crate-type=staticlib", "--print=native-static-libs", "--target=x86_64-pc-windows-msvc",
        "-o", windows(f"{summary['run_dir']}/tmp/warmup-rust/probe.lib"),
        windows(f"{summary['run_dir']}/tmp/warmup-rust/probe.rs"),
    ], "warmup rustc native-static-libs arguments")
    require(native["version"] == "native-static-libs-warmup", "warmup rustc native-static-libs marker differs")


def check_resources(row, bun, core, archived_resources):
    case = row["case"]
    data = row["resources"]
    require(positive(row["elapsed_seconds"]) and row["elapsed_seconds"] < 381
            and positive(data["samples"], int) and positive(data["tree_sampled_peak_bytes"], int)
            and data["sleep_ms"] == 25, f"{case}: invalid measurement")
    processes = data["processes"]
    pids = [proc["pid"] for proc in processes]
    require(len(pids) == data["process_count"] and pids == sorted(set(pids))
            and all(positive(pid, int) for pid in pids), f"{case}: sampled process count or PIDs differ")
    for proc in processes:
        require(isinstance(proc["exe"], str) and proc["exe"]
                and PureWindowsPath(proc["exe"]).name == proc["exe"]
                and set(proc) <= {"pid", "exe", "image", "peak_working_set_bytes", "read_operations", "read_transfer_bytes"},
                f"{case}: malformed process row")
        for counter in ("peak_working_set_bytes", "read_operations", "read_transfer_bytes"):
            value = proc.get(counter, 0)
            require(type(value) is int and value >= 0, f"{case}: invalid process counter")
    require(data["observed_read_transfer_bytes"] == sum(proc.get("read_transfer_bytes", 0) for proc in processes),
            f"{case}: process I/O sum differs")
    require(any(proc["pid"] == data["bun_pid"] and proc["exe"].lower() == PureWindowsPath(bun).name.lower()
                for proc in processes), f"{case}: Bun process missing")
    core_images = [proc.get("image") for proc in processes if proc["exe"].lower() == "xiao-core.exe"]
    require(core_images and set(core_images) == {core}, f"{case}: recorded core image differs")
    require(data["tree_sampled_peak_bytes"] <= sum(proc.get("peak_working_set_bytes", 0) for proc in processes),
            f"{case}: tree sampled peak exceeds sum of process peaks")
    if archived_resources is not None:
        same(data, archived_resources, f"{case} archived resource sampling")


def check_artifact(files):
    encoded = files["artifact-64.exe.gz.b64"]
    compressed = base64.b64decode(b"".join(encoded.splitlines()), validate=True)
    require(encoded == base64.encodebytes(compressed), "EXE base64 encoding differs")
    with gzip.GzipFile(fileobj=io.BytesIO(compressed)) as stream:
        data = stream.read(16 * prior.EVIDENCE_LIMIT)
    require(len(data) < 16 * prior.EVIDENCE_LIMIT, "EXE exceeds unpacking limit")
    machine = verify_pe(data)
    raw = prior.embedded(data)
    return data, raw, machine


def check_identity(raw, archived, fixed, builds, summary):
    identity = unique_json(raw)
    require(raw == prior.canonical(identity), "identity is not canonical JSON")
    expected = archived | {"core_sha256": builds[64]["core_sha256"]}
    roots = archived["runtime_link_inputs"]["sdk_crt_search_inputs"]
    require(len(roots) == 4, "historical fixed identity must contain four roots")
    expected["runtime_link_inputs"] = archived["runtime_link_inputs"] | {
        "sdk_crt_search_inputs": [*roots, *({"files": []} for _ in range(60))],
    }
    same(identity, expected, "identity, fixed root digests and empty root count")
    for root, row in zip(roots, fixed):
        names = [entry["name"].replace("\\", "/") for entry in root["files"]]
        expected_names = [entry["name"] for entry in row["entries"] if entry["bytes"] is not None]
        require(sorted(names) == expected_names, f"inventory names differ: {row['root']}")
    require(identity["source_sha256"] == summary["source_sha256"]
            and identity["budget_policy"] == prior.BUDGET_POLICY
            and identity["runtime_link_inputs"]["archives"][0]["sha256"] == RUNTIME_SHA, "identity input binding differs")
    return identity


def check_case(files, summary, manifest, builds, case, row, artifact, raw_identity, machine, identity,
               archived_resources):
    run, checkout, bun = summary["run_dir"], summary["checkout_path"], summary["bun_path"]
    work = f"{run}/cli"
    count = CASES[case]
    build = builds[count]
    core = windows(build["core_path"])
    key, exe_sha = sha(raw_identity), sha(artifact)
    req_id = request_id(run, case)
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    same(row["candidate_roots"], count, f"{case} candidate count")
    same(row["candidate_core"], {
        "sha256": build["core_sha256"], "bytes": build["core_bytes"], "machine": 0x8664,
        "manifest_sha256": build["manifest_sha256"],
    }, f"{case} candidate core")
    require(row["cwd"] == work and row["request_id"] == req_id, f"{case}: cwd or request ID differs")
    same(row["argv"], [bun, "--preload", windows(f"{checkout}/{PRELOAD}"), windows(f"{checkout}/{prior.CLI}"),
                       *prior.BUILD_ARGS], f"{case} Bun argv")
    same(row["environment"], {
        **{name: tools[role] for role, name in prior.TOOL_ENV.items()},
        "XIAO_RUNTIME_LIBRARY": windows(RUNTIME.as_posix()), "XIAO_HOME": windows(f"{work}/home"),
        "TEMP": windows(f"{run}/tmp"), "TMP": windows(f"{run}/tmp"), "NO_COLOR": "1",
        "RUSTUP_TOOLCHAIN": TOOLCHAIN, "path_prefix": windows(LLVM.as_posix() + "/bin"),
        "XIAO_CORE_PATH": core, REQUEST_ENV: req_id,
    }, f"{case} environment")
    check_resources(row, bun, core, archived_resources)

    fixtures = [{"path": path, "entries": []} for path in fixture_paths(run, count)]
    same(unique_json(files[f"{case}.fixture.json"]), {"case": case, "root_count": count, "fixed_count": 4,
         "before": fixtures, "after": fixtures}, f"{case} empty fixtures")
    require(files[f"{case}.identity.json"] == raw_identity, f"{case}: embedded/preserved identity bytes differ")
    same(row["identity_sha256"], key, f"{case} identity hash")
    require(row["exe_sha256"] == exe_sha and row["exe_machine"] == machine, f"{case}: EXE hash or PE differs")
    run_record = row["run"]
    same(run_record, {"argv": [windows(f"{work}/{prior.OUTPUT_NAME}")], "exit": 0,
         "stdout_hex": "310a", "stderr_hex": ""}, f"{case} program run")
    require(files[f"{case}.run.stdout.log"] == b"1\n" and files[f"{case}.run.stderr.log"] == b"",
            f"{case}: program stdout/stderr differs")
    require(row["identity_sha256_before"] == (None if case == "roots-64" else key),
            f"{case}: prior embedded identity differs")
    require(not row["before"]["ir_and_staging"] and not row["after"]["ir_and_staging"],
            f"{case}: IR or staging residue")

    stdout = files[f"{case}.stdout.log"]
    require(stdout.endswith(b"\n") and stdout.count(b"\n") == 1 and files[f"{case}.stderr.log"] == b"",
            f"{case}: expected one JSON stdout line and empty stderr")
    response = unique_json(stdout)
    if case == "roots-65":
        archived_error = unique_json(git_blob(f"{INVENTORY_PATH}/inventory-entries.stdout.log"))
        same(response, archived_error | {"request_id": req_id}, f"{case} CLI rejection")
        same([row["exit"], row["code"], row["stage"]], list(REJECTION), f"{case} rejection exit/code/stage")
        require(row["status"] == "rejected" and row["protected_identity_sha256"] == key
                and row["cache_unchanged"] is True and row["exe_unchanged"] is True and row["no_ir_or_staging"] is True,
                f"{case}: rejection protection flags differ")
        require("cache_hit" not in row, f"{case}: rejection reports a cache hit")
    else:
        hit = case == "roots-64-hit"
        same([row["exit"], row["code"], row["stage"]], [0, None, None], f"{case} success exit/code/stage")
        require(row["status"] == "success" and row["cache_hit"] is hit, f"{case}: success flags differ")
        value = response["value"]["value"]
        same(response, {"type": "result", "request_id": req_id, "operation": "build", "exit_code": 0,
             "exit_name": "success", "diagnostics": [], "report": None, "events": [], "metrics": None,
             "value": {"kind": "obfuscation", "value": value}, "artifact": None}, f"{case} CLI result")
        same(unique_json(value), {
            "cache_hit": hit, "domain": DOMAIN, "identity_sha256": key, "parameters_version": 1,
            "passes": ["sub"], "pipeline": identity["pipeline"], "published": True,
        }, f"{case} CLI publication token")
        expected_cache = prior.canonical({"domain": DOMAIN, "key": key, "exe_sha256": exe_sha,
                                         "identity": identity, "success": True, "map_sha256": None})
        require(files[f"{case}.success.json"] == expected_cache, f"{case}: cache success.json bytes differ")
        cache_files = row["after"]["cache_files"]
        wanted = {f"{key}/success.json": expected_cache, f"{key}/artifact": artifact}
        require(set(cache_files) == set(wanted), f"{case}: unexpected cache files")
        for name, payload in wanted.items():
            metadata = cache_files[name]
            require(positive(metadata["mtime_ns"], int), f"{case}: cache mtime missing")
            same(metadata, {"sha256": sha(payload), "bytes": len(payload), "mtime_ns": metadata["mtime_ns"]},
                 f"{case} cache {name}")
    state = row["after"]
    require(positive(state["exe_mtime_ns"], int), f"{case}: EXE mtime missing")
    same(state, {"exe_sha256": exe_sha, "exe_bytes": len(artifact), "exe_mtime_ns": state["exe_mtime_ns"],
         "cache_files": state["cache_files"], "cache_directories": [key], "ir_and_staging": []}, f"{case} EXE/cache state")


def check_cleanup(files, summary):
    run = summary["run_dir"]
    paths = {"fixtures": "fixtures", "snapshot": "source", "archive": "source.tar",
             "candidate_core_64": "cores/roots-64/xiao-core.exe", "candidate_core_65": "cores/roots-65/xiao-core.exe",
             "isolated_target": "target", "cli_work": "cli", "scratch": "tmp"}
    expected = {"run_dir": run, "removed": True, "paths": {
        name: {"path": f"{run}/{rel}", "removed": True} for name, rel in paths.items()
    }, "leftovers": [], "shared_target": None}
    same(unique_json(files["cleanup.json"]), expected, "cleanup receipt")
    same(summary["cleanup"], expected, "cleanup summary")


def check_live(summary, manifest, fixed, identity):
    if os.name != "nt":
        return {"status": "not_run", "reason": "Windows-only live path and digest checks"}
    require(not Path(summary["run_dir"]).exists(), "isolated run directory still exists")
    same(fixed_inventory(manifest), fixed, "live fixed inventory")
    same(prior.materials_sha256(manifest), summary["materials_sha256"], "live fixed materials")
    require(prior.file_sha(RUNTIME) == RUNTIME_SHA, "live Runtime SHA-256 differs")
    require(prior.file_sha(REPO / SOURCE) == summary["source_sha256"], "live source SHA-256 differs")
    for fixed_root, root_identity in zip(fixed, identity["runtime_link_inputs"]["sdk_crt_search_inputs"]):
        for record in root_identity["files"]:
            path = Path(fixed_root["root"]) / record["name"]
            require(prior.file_sha(path) == record["sha256"], f"live fixed-root file SHA-256 differs: {path}")
    return {"status": "ok", "fixed_files_hashed": FIXED_TOTALS["files"], "materials_hashed": 95, "cleanup_verified": True}


def check_validation(files):
    report = unique_json(files["validation.json"])
    require(report["head"] == HEAD, "validation Git head differs")
    same(report["git_status"], ["?? .codex-tmp/", f"?? {RECEIPT_PATH}/"], "validation Git status")
    require(set(report["commands"]) == set(GATES), "validation command set differs")
    for name, command in GATES.items():
        row = report["commands"][name]
        same(row, {"argv": command, "exit": 0, "stdout": row["stdout"], "stderr": row["stderr"]},
             f"{name} validation")
        if name.startswith("check:"):
            require(row["stdout"] == "通过：未发现 A0 规则问题。\n", f"{name} validation output")
            require(row["stderr"] == f"$ bun tools/repo-check/src/cli.ts {name.split(':')[1]}\n",
                    f"{name} validation stderr")
        else:
            require(row["stdout"] == row["stderr"] == "", f"{name}: unexpected validation output")


def check_receipt(receipt, skip_git_status=False, offline_only=False, raw_capture=False):
    require(__debug__, "verification requires Python without optimization")
    files = read_receipt(receipt)
    summary = unique_json(files["summary.json"])
    if summary.get("batch") == "23C-R8-WIN-INVENTORY":
        old = REPO / INVENTORY_PATH
        for name in ("verify.py", "prepare.py", "probe.py", "verify-regressions.py", "request-id.ts"):
            require((old / name).read_bytes() == git_blob(f"{INVENTORY_PATH}/{name}"),
                    f"legacy verifier input differs from trusted Git: {name}")
        require(not offline_only and not raw_capture, "capture flags apply to roots receipts")
        argv = [sys.executable, "-B", str(old / "verify.py"), "--receipt", str(receipt)]
        if skip_git_status:
            argv.append("--skip-git-status")
        return unique_json(subprocess.check_output(argv, cwd=REPO, timeout=420))
    same([summary["schema_version"], summary["batch"], summary["head"], summary["branch"], summary["complete"]],
         [2, BATCH, HEAD, prior.BRANCH, True], "schema, batch, head, branch or completion")
    run = summary["run_dir"]
    require(re.fullmatch(r"D:/Temp/" + RUN_NAME, run), "invalid D: run directory")
    checkout_path = PureWindowsPath(summary["checkout_path"])
    bun_path = PureWindowsPath(summary["bun_path"])
    require(checkout_path.is_absolute() and ".." not in checkout_path.parts
            and bun_path.is_absolute() and bun_path.name.lower() == "bun.exe", "invalid checkout or Bun executable path")
    require(summary["platform_family"] == "windows-x86_64" and summary["platform"].startswith("Windows-")
            and re.fullmatch(r"\d+\.\d+\.\d+", summary["python"]) and re.fullmatch(r"\d+\.\d+\.\d+", summary["bun"]),
            "Windows platform or interpreter versions differ")
    publication = not raw_capture
    check_indexes(files, summary, publication)
    working_tree = check_git(summary, skip_git_status)
    historical = unique_json(git_blob(f"{RECEIPT_PATH}/summary.json", EVIDENCE_HEAD))
    if raw_capture and run != historical["run_dir"]:
        historical = None
    archive = git(REPO, *archive_args())
    same(summary["archive"], {"argv": archive_args(), "sha256": sha(archive), "line_endings": "LF"}, "Git archive")
    original = git_blob(MANIFEST)
    with tarfile.open(fileobj=io.BytesIO(archive)) as source_archive:
        require(source_archive.extractfile(MANIFEST).read() == original, "archive manifest differs from Git")
        source_files = sum(member.isfile() for member in source_archive)
    require(summary["original_manifest_sha256"] == sha(original)
            and summary["worktree_manifest_sha256"] in {sha(original), sha(original.replace(b"\n", b"\r\n"))}
            and (REPO / MANIFEST).read_bytes() in {original, original.replace(b"\n", b"\r\n")},
            "original or working-tree manifest bytes differ")
    same(summary["limits"], prior.LIMITS, "limits")
    same(summary["not_run"], NOT_RUN, "not_run")
    require(summary["budget_policy"] == prior.BUDGET_POLICY and summary["fixed_inputs_unchanged"] is True
            and summary["source_path"] == SOURCE and summary["source_sha256"] == sha(git_blob(SOURCE))
            and summary["runtime_path"] == windows(RUNTIME.as_posix()) and summary["runtime_sha256"] == RUNTIME_SHA
            and summary["inventory_probe_sha256"] == sha(git_blob(f"{INVENTORY_PATH}/probe.py")), "fixed input binding differs")
    manifest = unique_json(original)
    fixed, archived = check_fixed(files, summary, manifest)
    check_guard(summary)

    require([build["roots"] for build in summary["builds"]] == list(COUNTS), "candidate build order differs")
    archived_builds = {build["roots"]: build for build in historical["builds"]} if historical else {}
    builds = {count: check_build(files, run, original, count, build, source_files, archived_builds.get(count))
              for count, build in zip(COUNTS, summary["builds"])}
    require(builds[64]["core_sha256"] != builds[65]["core_sha256"], "candidate core hashes must differ")
    check_warmup(summary, manifest)
    if historical:
        same(summary["warmup"], historical["warmup"], "archived toolchain warmup")
    artifact, raw_identity, machine = check_artifact(files)
    identity = check_identity(raw_identity, archived, fixed, builds, summary)
    rows = summary["records"]
    require([row["case"] for row in rows] == list(CASES), "CLI case order differs")
    archived_resources = {row["case"]: row["resources"] for row in historical["records"]} if historical else {}
    for case, row in zip(CASES, rows):
        check_case(files, summary, manifest, builds, case, row, artifact, raw_identity, machine, identity,
                   archived_resources.get(case))
    miss, hit, reject = rows
    same(miss["before"], STATE, "clean miss state")
    same(hit["before"], miss["after"], "miss to hit state")
    require(hit["after"]["exe_mtime_ns"] > miss["after"]["exe_mtime_ns"], "hit EXE mtime must advance")
    same(hit["after"]["cache_files"], hit["before"]["cache_files"], "cache hit file and mtime preservation")
    same(reject["before"], hit["after"], "hit to rejection state")
    same(reject["after"], reject["before"], "rejection EXE/cache byte and mtime preservation")
    check_cleanup(files, summary)
    if publication:
        check_validation(files)
    live = ({"status": "not_run", "reason": "offline-only requested"} if offline_only
            else check_live(summary, manifest, fixed, identity))
    return {
        "status": "ok", "batch": BATCH, "head": HEAD, "cases": len(rows), "artifacts_hashed": len(summary["artifacts"]),
        "supporting_artifacts_hashed": len(summary["supporting_artifacts"]), "archive_sha256": sha(archive),
        "identity_sha256": sha(raw_identity), "exe_sha256": sha(artifact), "fixed_totals": FIXED_TOTALS,
        "git_worktree": working_tree, "offline": {"status": "ok"}, "live": live,
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    parser.add_argument("--skip-git-status", action="store_true")
    parser.add_argument("--offline-only", action="store_true")
    parser.add_argument("--raw-capture", action="store_true", help="verify only the files produced by probe.py")
    args = parser.parse_args()
    try:
        result = check_receipt(args.receipt.resolve(), args.skip_git_status, args.offline_only, args.raw_capture)
    except (RuntimeError, ValueError, OSError, KeyError, IndexError, TypeError, EOFError, subprocess.SubprocessError) as error:
        raise SystemExit(f"verification failed: {error}") from error
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
