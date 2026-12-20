"""Verify the raw and published R8 exact-byte receipts."""

import argparse
import base64
from collections import Counter
import copy
from functools import cache
import hashlib
from pathlib import Path
import re
import subprocess
import sys
import zlib

from framework import ASSET, BATCH, HEAD, HERE, PREVIOUS, REPO, checks, prepare
import probe

checks.RECEIPT_PATH = PREVIOUS  # keep the r8-inputs reference measurements at their original path

CAPTURE_SHA256 = "b3348c2198be460f734177625f88ff1ef069622dbe8038e56e42eb02898b3284"
CAPTURE_CORE = (
    "e66fe2385065f35571c9c9b24e66b3f3fd825f043819dd0d774c075bc15040c3",
    97460912, "4bcea00329d6808eaa129fdf8c9fa40ad4f1ed6cb49edf348d7fbad3c7df0616",
)
PADDING_PREFIX = (448, "c949137f988d0f4d0c0711cf284918eca8d081aa55c47d059a7b45f2ba09ebcb")
# ELF byte length and gzip+base64 byte length, including the final LF.
ELF_SIZES = {
    "b91247a8a7209e4e1872ad1af9e3eeb3dea5c1e746b049a29557f25d87766a95": (7689176, 2885201),
    "c1f9fb6e8621deda20b4e73d573781763063992ad18124b08b8d50156d1c87b6": (7689592, 2885241),
}
SUPPORT = set(prepare.CAPTURE_SUPPORT)
PUBLICATION_SUPPORT = {"README.md", "commands.md", "verify.py", "verify-regressions.py"}
GATES = checks.GATES
DOMAIN = probe.common.DOMAIN
positive = checks.positive
require = prepare.require
sha = prepare.sha
parse = prepare.unique_json
canonical = checks.canonical


def same(actual, expected, label):
    checks.same(actual, expected, label)
    if isinstance(actual, (dict, list, tuple, int, float)):
        require(canonical(actual) == canonical(expected), f"{label}: value types differ")


def artifact_names():
    return ({"candidate-linux.json", "cargo.log", "padding-prefix.o.b64", "native-prefix.o.b64",
             "fixture-script.ld", "cleanup.json", "baseline.identity.json", "baseline.success.json",
             "exact.identity.json", "exact.success.json"}
            | {f"{case}.{suffix}" for case in probe.CASES for suffix in probe.STREAMS}
            | {f"{case}.trace.gz.b64" for case in probe.TRACED})


def capture_digest(summary):
    captured = copy.deepcopy(summary)
    captured["artifacts"].pop("validation.json", None)
    captured["supporting_artifacts"] = {name: captured["supporting_artifacts"][name] for name in SUPPORT}
    return sha(canonical(captured))


def verify_indexes(files, summary, raw):
    artifacts = artifact_names() | (set() if raw else {"validation.json"})
    support = SUPPORT if raw else SUPPORT | PUBLICATION_SUPPORT
    same(set(summary["artifacts"]), artifacts, "artifact index")
    same(set(summary["supporting_artifacts"]), support, "support index")
    same(set(files), artifacts | support | {"summary.json"}, "receipt file set")
    for name, digest in (summary["artifacts"] | summary["supporting_artifacts"]).items():
        require(checks.digest_hex(digest) and sha(files[name]) == digest, f"{name}: indexed digest differs")
    for name in support:
        require(files[name] == (HERE / name).read_bytes(), f"{name}: differs from trusted checkout")


def verify_checkout(skip_status):
    checkout = prepare.git("rev-parse", "HEAD").decode().strip()
    checks.check_production_commit(checkout)
    program, repo = prepare.checkout_git_location()
    location = {"program": program, "repo": repo}
    prepare.git("-c", "core.safecrlf=false", "diff", "--quiet", "--no-ext-diff", checkout, "--",
                *prepare.PRODUCTION_INPUTS, **location)
    original = prepare.repo_blob(prepare.MANIFEST)
    require((REPO / prepare.MANIFEST).read_bytes() in (original, original.replace(b"\n", b"\r\n")),
            "working-tree manifest differs from the pinned blob")
    if skip_status:
        return "not_run"
    lines = prepare.git("--no-optional-locks", "status", "--porcelain=v1", "--untracked-files=normal",
                        "--no-renames", **location).decode().splitlines()
    unexpected = [line for line in lines if line != "?? .codex-tmp/"
                  and not line[3:].startswith(f"{ASSET}/")
                  and not (line.startswith(" M ") and line[3:] in checks.REVIEW_FILES)]
    require(not unexpected, f"unexpected checkout status: {unexpected}")
    return "ok"


@cache
def pinned_sources():
    source = prepare.repo_blob(prepare.SOURCE)
    blobs = {path: prepare.repo_blob(path) for path in probe.SOURCE_FILES}
    backend = prepare.repo_blob("core/rust/crates/xiao-codegen-llvm/src/build.rs")
    return sha(source), {path: sha(raw) for path, raw in blobs.items()}, {
        Path(path).name: raw.decode() for path, raw in blobs.items()
    }, backend.decode(), probe.cli_snapshot(), prepare.repo_blob("bun.lock")


def verify_sources(summary):
    source_sha, blobs, by_name, backend, cli_archive, lock = pinned_sources()
    same((summary["source_path"], summary["source_sha256"]), (prepare.SOURCE, source_sha), "Xiao source")
    same(summary["source_blobs"], blobs, "product source digests")
    checks.ordered(by_name["tools.rs"], ("super::inputs::directory_identity(directories, deadline)?",
                   "let mut script_budget = Budget::link_inputs(deadline);", "if module.uses_runtime",
                   "for arg in &request.toolchain.native_static_libraries",
                   "let before_identity", "let after_identity"), "identity budget order")
    checks.ordered(by_name["identity_budget.rs"], ("metadata.len() > self.max_bytes - self.bytes",
                   "let mut file = File::open(path)", "opened.len() > self.max_bytes - self.bytes",
                   "if remaining == 0", "let mut probe = [0u8; 1]", "self.bytes += n as u64"),
                   "read and EOF budget order")
    checks.ordered(by_name["link_text.rs"], ("let (bytes, sha256) = budget.read", "drop(bytes)",
                   "for reference in paths", "references.push(visit("), "script reference order")
    checks.ordered(by_name["obfuscation.rs"], ("let (link_identity, resolved_link_args) = tools::link_identity",
                   "if cache.exists()", "let mut artifact = builder.link_module",
                   "if tools::link_identity(request, &artifact.module, &tools)?",
                   "let published_bytes = publish"), "link and publication order")
    require(".map(runtime_fingerprint)" in by_name["toolchain.rs"]
            and re.search(r"fn runtime_fingerprint\([^)]*\) -> String \{\s*match fs::read\(path\)",
                          by_name["toolchain.rs"])
            and "let fingerprint = request.toolchain.fingerprint_with_components(" in backend,
            "unbudgeted backend Runtime fingerprint source differs")
    same(summary["cli_archive"], cli_archive, "canonical CLI snapshot")
    deps = summary["cli_dependencies"]
    same(set(deps), set(probe.CLI_PACKAGES), "CLI dependency set")
    for name, version in probe.CLI_PACKAGES.items():
        row = deps[name]
        require(f'"{name}@{version}"'.encode() in lock, "Bun lock dependency differs")
        same(row, {"origin": f"node_modules/.bun/{name}@{version}/node_modules/{name}", "version": version,
                   "bytes": row["bytes"], "files": row["files"], "sha256": row["sha256"]}, "CLI dependency record")
        require(positive(row["bytes"]) and positive(row["files"]) and checks.digest_hex(row["sha256"]),
                "CLI dependency tree digest or count differs")


def prefix_bytes(files, name):
    encoded = files[name]
    raw = base64.b64decode(encoded.strip(), validate=True)
    require(base64.b64encode(raw) + b"\n" == encoded and prepare.elf_x64(raw)
            and int.from_bytes(raw[16:18], "little") == 1 and len(raw) < 4096,
            f"{name}: expected the canonical encoding of a native relocatable ELF")
    return raw


@cache
def sparse_digest(prefix, size):
    digest = hashlib.sha256(prefix)
    remaining = size - len(prefix)
    zeros = bytes(1024**2)
    while remaining:
        block = min(remaining, len(zeros))
        digest.update(zeros[:block])
        remaining -= block
    return digest.hexdigest()


def verify_fixtures(files, summary, manifest):
    run = summary["run_dir"]
    plan = probe.budget_plan(run, manifest, summary["prepare"], summary["fixed_materials"])
    same(summary["budget_plan"], plan, "budget composition")
    require(plan["graph_bytes"] == prepare.LIMIT and plan["inventory_bytes"] < prepare.INVENTORY_LIMIT
            and plan["graph_nodes"] == 15, "exact total or inventory budget differs")
    same(files["fixture-script.ld"], probe.SCRIPT, "fixture script bytes")
    small = prefix_bytes(files, "padding-prefix.o.b64")
    old = prefix_bytes(files, "native-prefix.o.b64")
    same((len(old), sha(old)), checks.EXTRA_MATERIALS[prepare.NATIVE_PREFIX], "fixed native prefix")
    same((len(small), sha(small)), PADDING_PREFIX, "fixed clang padding prefix")
    require(b".note.GNU-stack\0" in small and b"_start\0" not in small, "padding object's section or symbols differ")
    commands = summary["padding_compile"]
    clang = next(row["path"] for row in manifest["files"] if row["role"] == "clang")
    same(commands, {"argv": [clang, "-target", prepare.RUST_TARGET, "-c", "-x", "assembler",
                             "padding.s", "-o", "padding.o"],
                    "cwd": f"{run}/scratch", "exit": 0, "elapsed_ns": commands["elapsed_ns"],
                    "stdout": "", "stderr": "", "assembly": probe.ASSEMBLY.decode()}, "padding compiler invocation")
    require(positive(commands["elapsed_ns"]) and commands["elapsed_ns"] <= probe.common.WARMUP_TIMEOUT * 10**9,
            "padding compile elapsed time differs")
    script, runtime, padding = plan["graph"][:3]
    runtime_hash = checks.EXTRA_MATERIALS[prepare.RUNTIME][1]
    sparsed = lambda item, prefix: item | {"allocated_bytes": 4096, "sha256": sparse_digest(prefix, item["bytes"]),
                                           "prefix_sha256": sha(prefix), "first_data": 0, "first_hole": 4096,
                                           "tail_is_hole": True}
    exact = [script | {"allocated_bytes": 4096, "sha256": sha(probe.SCRIPT)},
             runtime | {"allocated_bytes": runtime["bytes"] + (-runtime["bytes"] % 4096), "sha256": runtime_hash},
             sparsed(padding, small)]
    over = [sparsed({"path": f"{run}/cli/fla-over.o", "bytes": prepare.LIMIT + 1}, old)]
    for row in summary["records"]:
        case = row["case"]
        fixtures = exact if case in probe.EXACT else over if case == "fla-over" else []
        actual = row["fixtures_before"]
        same(actual, row["fixtures_after"], f"{case} fixture stability")
        same(len(actual), len(fixtures), f"{case} fixture count")
        for record, expected in zip(actual, fixtures):
            require(positive(record["mtime_ns"]) and checks.source_epoch_ns() <= record["mtime_ns"]
                    <= row["epoch_start_ns"], f"{case} fixture mtime differs")
            same(record, expected | {"mode": 0o444, "mtime_ns": record["mtime_ns"]}, f"{case} fixture metadata")
    same(summary["records"][2]["fixtures_before"], summary["records"][3]["fixtures_before"],
         "exact miss and hit fixture chain")
    return plan, old, exact


def verify_identities(files, summary, manifest, candidate, build, old, exact):
    base_payload, base, base_sha = checks.check_identity(files, summary, manifest, candidate, build, old)
    old_base = parse(checks.blob(f"{PREVIOUS}/baseline.identity.json"))
    same(base, old_base | {"core_sha256": build["core"]["sha256"]}, "full baseline identity")
    identity = copy.deepcopy(base)
    links = identity["runtime_link_inputs"]
    script, runtime, padding = exact
    tree = lambda row: {"sha256": row["sha256"], "references": [], "residual": None}
    links["archives"] = [tree(script) | {"references": [tree(runtime), tree(padding)]}]
    entries = links["sdk_crt_search_inputs"][0]["files"]
    entries.extend({"name": Path(row["path"]).name, "sha256": row["sha256"]} for row in (runtime, padding))
    entries.sort(key=lambda row: row["name"])
    payload = canonical(identity)
    same(files["exact.identity.json"], payload + b"\n", "full exact ELF identity")
    success = parse(files["exact.success.json"])
    exe_sha = success["exe_sha256"]
    require(checks.digest_hex(exe_sha) and exe_sha != base_sha, "exact and baseline ELF digest binding differs")
    same(files["exact.success.json"], canonical({"domain": DOMAIN, "exe_sha256": exe_sha, "identity": identity,
                  "key": sha(payload), "map_sha256": None, "success": True}) + b"\n", "exact success cache record")
    return {"baseline": (base_payload, base_sha), "exact": (payload, exe_sha)}


def verify_measurement(row, traced, run):
    elapsed, start, end, rss = (row[key] for key in ("elapsed_ns", "epoch_start_ns", "epoch_end_ns", "rss"))
    sleep = probe.common.POLL_NS
    require(positive(elapsed) and elapsed <= probe.common.CLI_TIMEOUT * 10**9
            and positive(start) and positive(end) and checks.source_epoch_ns() <= start <= end
            and abs(end - start - elapsed) <= sleep, "CLI elapsed time or epoch window differs")
    same(set(rss), {"core_peak_kib", "core_pid", "core_tids", "first_sample_ns", "last_sample_ns",
                    "processes", "samples", "sleep_ns", "traced", "tree_peak_kib"}, "RSS fields")
    first, last, samples = (rss[key] for key in ("first_sample_ns", "last_sample_ns", "samples"))
    require(rss["traced"] is traced and rss["sleep_ns"] == sleep and positive(samples)
            and type(first) is type(last) is int and 0 <= first <= last <= elapsed
            and samples <= elapsed // sleep + 2 and last - first >= (samples - 1) * sleep, "RSS sampling window differs")
    processes = rss["processes"]
    pid_samples, pid_peaks, process_keys = Counter(), {}, set()
    for process in processes:
        same(set(process), {"pid", "image", "samples", "peak_kib"}, "RSS process fields")
        pid, image, polls, peak = (process[key] for key in ("pid", "image", "samples", "peak_kib"))
        require(positive(pid) and positive(polls) and positive(peak) and image.startswith("/")
                and (pid, image) not in process_keys, "RSS process record differs")
        process_keys.add((pid, image))
        pid_samples[pid] += polls
        pid_peaks[pid] = max(peak, pid_peaks.get(pid, 0))
    require(processes and max(pid_samples.values()) <= samples, "RSS process samples exceed polls")
    core = [process for process in processes if process["image"] == probe.common.core_path(run)]
    require(len(core) == 1 and type(rss["core_pid"]) is int
            and (core[0]["pid"], core[0]["peak_kib"]) == (rss["core_pid"], rss["core_peak_kib"]),
            "one sampled candidate core is required")
    tids = rss["core_tids"]
    require(all(positive(tid) for tid in tids) and tids == sorted(set(tids)) and rss["core_pid"] in tids
            and not (set(tids) - {rss["core_pid"]}).intersection(pid_samples), "sampled core thread set differs")
    require(positive(rss["tree_peak_kib"]) and positive(rss["core_peak_kib"])
            and max(pid_peaks.values()) <= rss["tree_peak_kib"] <= sum(pid_peaks.values())
            and any(process["image"] == prepare.BUN for process in processes), "sampled tree RSS or Bun process differs")


def verify_snapshot(files, state, group, identities, creation_windows, latest):
    payload, exe_sha = identities[group]
    key = sha(payload)
    min_exe = 64 + len(probe.common.MAGIC) + 8 + len(payload) + 64
    checks.check_snapshot(state, key, exe_sha, min_exe)
    exe = state["exe"]
    if exe is None:
        same(state["cache"], {}, "cache without a published ELF")
        return
    if exe_sha in ELF_SIZES:
        same(exe["bytes"], ELF_SIZES[exe_sha][0], "known published ELF size")
    earliest = creation_windows["baseline"][0]
    require(earliest <= exe["mtime_ns"] <= latest, "published ELF mtime outside case window")
    cache = state["cache"]
    groups = ("baseline", "exact") if group == "exact" else ("baseline",)
    entries = {f"{DOMAIN}/{sha(identities[name][0])}": creation_windows[name] for name in groups}
    directories = {DOMAIN, *entries}
    leaves = ("artifact", "success.json")
    same(set(cache), directories | {f"{entry}/{leaf}" for entry in entries for leaf in leaves}, "cache path set")
    for directory in sorted(directories):
        same(set(cache[directory]), {"mode", "mtime_ns"}, f"cache directory fields: {directory}")
    namespace_start, namespace_end = creation_windows[group]
    require(namespace_start <= cache[DOMAIN]["mtime_ns"] <= min(namespace_end, latest),
            f"cache namespace mtime outside creating miss window: {group}")
    for entry, (created, completed) in entries.items():
        for leaf in leaves:
            name = f"{entry}/{leaf}"
            label = "artifact" if leaf == "artifact" else "success"
            same(set(cache[name]), {"mode", "mtime_ns", "bytes", "sha256"}, f"cache {label} regular-file fields")
        for name in (entry, *(f"{entry}/{leaf}" for leaf in leaves)):
            mtime = cache[name]["mtime_ns"]
            require(positive(mtime) and created <= mtime <= min(completed, latest),
                    f"cache mtime outside case window for the creating miss: {name}")
    cache_key = f"{DOMAIN}/{key}"
    artifact = cache[f"{cache_key}/artifact"]
    same((artifact["bytes"], artifact["sha256"], artifact["mode"]),
         (exe["bytes"], exe_sha, exe["mode"]), "cached and published ELF metadata")
    success = files[f"{group}.success.json"][:-1]
    record = cache[f"{cache_key}/success.json"]
    same((record["sha256"], record["bytes"]), (sha(success), len(success)), "cache success metadata")


def verify_case(files, row, manifest, plan, run, identities, creation_windows):
    case, start, end = (row[key] for key in ("case", "epoch_start_ns", "epoch_end_ns"))
    same(set(row), {"case", "argv", "launched_argv", "cwd", "env", "request_id", "exit", "code", "stage",
                    "cache_hit", "traced", "trace", "stdout", "stderr", "elapsed_ns", "epoch_start_ns",
                    "epoch_end_ns", "rss", "before", "after", "fixtures_before", "fixtures_after",
                    "publication", "run"}, f"{case} fields")
    work = f"{run}/cli"
    argv, launched, env, paths = probe.case_command(run, case, manifest, plan)
    same((row["argv"], row["launched_argv"], row["env"], row["cwd"]), (argv, launched, env, work), f"{case} launch")
    traced = bool(paths)
    require(row["traced"] is traced and (row["trace"] is not None) is traced, f"{case} trace flag differs")
    verify_measurement(row, traced, run)
    stdout, stderr = (files[f"{case}.{suffix}"] for suffix in probe.STREAMS[:2])
    stderr_expected = ""
    if case in probe.EXACT:
        linker = paths[1]
        alias = linker.rsplit("/", 1)[0] + "/lld"
        stderr_expected = (f'{run}/scratch/strace/usr/bin/strace: Requested path "{linker}" '
                           f'resolved into "{alias}"\n')
    require(row["stdout"] == stdout.decode() and row["stderr"] == stderr.decode() == stderr_expected
            and stdout.count(b"\n") == 1 and stdout.endswith(b"\n"), f"{case} CLI streams differ")
    req = probe.common.request_id(run, case)
    same(row["request_id"], req, f"{case} request ID")
    want_run = {"argv": [f"{work}/sub-iterator"], "cwd": work, "exit": 0,
                "elapsed_ns": row["run"]["elapsed_ns"], "stdout_hex": "310a", "stderr_hex": ""}
    same(row["run"], want_run, f"{case} ELF run")
    require(positive(row["run"]["elapsed_ns"]) and row["run"]["elapsed_ns"] <= 15 * 10**9
            and files[f"{case}.run.stdout.log"] == b"1\n" and files[f"{case}.run.stderr.log"] == b"",
            f"{case} ELF runtime output differs")
    group = "exact" if case in probe.TRACED else "baseline"
    payload, exe_sha = identities[group]
    key = sha(payload)
    old_group = "baseline" if case == "exact-512mib" else group
    before, after = row["before"], row["after"]
    verify_snapshot(files, before, old_group, identities, creation_windows, start)
    if case == "fla-over":
        same(after["residue"], [], "snapshot residue")
        msg = "混淆构建失败；本次未报告发布成功"
        same(parse(stdout), {"type": "error", "request_id": req, "exit_code": 2, "report": None,
                              "error": {"code": probe.common.ERROR_CODE, "phase": probe.common.STAGE,
                                        "text": msg, "message": msg, "message_id": "x11.driver.native_build",
                                        "next_step": None, "details": {}}}, f"{case} refusal JSON")
        same((row["exit"], row["code"], row["stage"], row["cache_hit"], row["publication"]),
             (2, probe.common.ERROR_CODE, probe.common.STAGE, None, None), f"{case} refusal fields")
        same(after, before, f"{case} old ELF, identity, cache and residue protection")
        return
    verify_snapshot(files, after, group, identities, creation_windows, end)
    hit = case.endswith("-hit")
    require(row["cache_hit"] is hit and type(row["exit"]) is int and row["exit"] == 0
            and row["code"] is row["stage"] is None,
            f"{case} exit or success status differs")
    publication = {"cache_hit": hit, "domain": DOMAIN, "identity_sha256": key, "parameters_version": 1,
                   "passes": ["sub"], "pipeline": parse(payload)["pipeline"], "published": True}
    same(parse(stdout), {"type": "result", "request_id": req, "exit_code": 0, "exit_name": "success",
                         "operation": "build", "diagnostics": [], "report": None, "events": [], "metrics": None,
                         "value": {"kind": "obfuscation", "value": canonical(publication).decode()}, "artifact": None},
         f"{case} publish JSON")
    exe = after["exe"]
    require(start <= exe["mtime_ns"] <= end, f"{case} publication mtime differs")
    recorded = row["publication"]
    same(recorded, {"bytes": exe["bytes"], "sha256": exe_sha, "identity_sha256": key,
                    "gzip_base64_bytes": recorded["gzip_base64_bytes"]}, f"{case} ELF readback")
    require(type(recorded["gzip_base64_bytes"]) is int
            and prepare.MAX_EVIDENCE < recorded["gzip_base64_bytes"] <= 2 * exe["bytes"],
            f"{case} omitted large ELF size differs")
    if hit:
        same(after["cache"], before["cache"], f"{case} immutable hit cache")
        same(exe, before["exe"] | {"mtime_ns": exe["mtime_ns"]}, f"{case} republished ELF")
        require(exe["mtime_ns"] > before["exe"]["mtime_ns"], f"{case} did not republish the ELF")
    if case == "exact-512mib":
        for name, meta in before["cache"].items():
            if name != DOMAIN:
                same(after["cache"][name], meta, "preexisting baseline cache entry")
        require(after["cache"][DOMAIN]["mtime_ns"] > before["cache"][DOMAIN]["mtime_ns"],
                "cache namespace directory mtime did not advance when adding the exact entry")


def executable_event(executions, targets):
    require(len(executions) == 1, "candidate or linker execve count differs")
    event = executions[0]
    paths = "|".join(re.escape(target) for target in sorted(targets))
    require(event["syscall"] == "execve" and event["result"] == "0" and re.fullmatch(
        rf'"(?:{paths})", \[\.\.\.\], 0x[0-9a-f]+ /\* [0-9]+ vars? \*/', event["args"]),
        "candidate or linker execve differs")
    return event


def verify_fixture_mode(event, mode):
    # The shared checker has already validated the statx call, type, size and mask syntax.
    fields = checks.statx_top_level_fields(checks.STATX_ARGS.fullmatch(event["args"])["fields"])
    mode_bit = checks.STATX_FLAGS["STATX_MODE"]
    require(any((checks.STATX_FLAGS[flag] if flag in checks.STATX_FLAGS else int(flag, 16)) & mode_bit
                for flag in fields["stx_mask"].split("|")), "fixture statx mask must include STATX_MODE")
    same(fields["stx_mode"], f"S_IFREG|{mode:04o}", "fixture statx permissions")


def verify_reads(events, plan, cwd, fixture_modes):
    """Account for each descriptor in strict inventory/graph order and charge each read result."""
    paths = {item["path"]: item["bytes"] for item in plan["graph"]}
    sequenced = sorted(events, key=lambda event: event["start"])
    pending = {path: [] for path in paths}
    following = {}
    transactions = []
    script = plan["graph"][0]
    fingerprint_index = len(plan["inventory"]) + len(plan["graph"])
    for event in sequenced:
        filtered = event["paths"] & paths.keys()
        require(len(filtered) == 1, "core trace event path is ambiguous")
        path = next(iter(filtered))
        if checks.is_path_metadata(event):
            if event["syscall"] == "statx" and event["args"].startswith("AT_FDCWD"):
                follows = checks.check_fixture_statx(event, path, cwd, paths[path])
                if path in fixture_modes:
                    verify_fixture_mode(event, fixture_modes[path])
                if follows:
                    following[path] = event
            continue
        chain = pending[path]
        chain.append(event)
        if event["syscall"] == "close":
            size = paths[path]
            opened, closed = checks.check_fixture_reads(chain, path, cwd, size, path, "charged read bytes differ")
            if path in fixture_modes:
                verify_fixture_mode(chain[1], fixture_modes[path])
            metadata = following.pop(path, None)
            if len(transactions) == fingerprint_index:
                require(path == script["path"] and metadata is None
                        and [int(call["args"].rsplit(", ", 1)[1]) for call in chain[2:-1]] == [script["bytes"], 32],
                        "backend Runtime fingerprint read differs")
            else:
                require(metadata is not None and metadata["end"] < opened["start"]
                        and metadata["tid"] == opened["tid"], f"pre-open following length witness differs: {path}")
                require(not transactions or transactions[-1][2]["end"] < metadata["start"],
                        f"pre-open following statx precedes prior close: {path}")
            transactions.append((path, opened, closed, chain[2:-1]))
            pending[path] = []
    require(not any(pending.values()), "unclosed core input descriptor")
    expected = [plan["inventory"], plan["graph"]] * 2
    fingerprint = transactions.pop(fingerprint_index)
    same([path for path, *_ in transactions],
         [entry["path"] for phase in expected for entry in phase], "inventory and graph open order")
    require(len({item[1]["tid"] for item in transactions}) == 1, "inventory and graph run on different core threads")
    require(all(previous[2]["end"] <= after[1]["start"] for previous, after in zip(transactions, transactions[1:])),
            "core input descriptor lifetimes overlap")
    phases = []
    first = 0
    for index, entries in enumerate(expected):
        budget = prepare.INVENTORY_LIMIT if index % 2 == 0 else prepare.LIMIT
        rows = transactions[first:first + len(entries)]
        consumed, reads = 0, 0
        for _, _, _, calls in rows:
            for event in calls:
                requested = int(event["args"].rsplit(", ", 1)[1])
                require(requested == min(65536, budget - consumed) or (requested == 1 and consumed == budget),
                        "read request disagrees with remaining budget or one-byte EOF probe")
                consumed += int(event["result"])
                reads += 1
        eof = rows[-1][3][-1]
        if index % 2:
            require(consumed == prepare.LIMIT and eof["args"].endswith(", 1") and eof["result"] == "0",
                    "exact graph lacks a one-byte EOF probe at zero remaining budget")
        else:
            same(consumed, plan["inventory_bytes"], "inventory read bytes")
        phases.append({"bytes": consumed, "read_calls": reads, "inputs": len(rows),
                       "first_open_ns": rows[0][1]["start"], "last_close_ns": rows[-1][2]["end"]})
        first += len(entries)
    fingerprint_row = {"bytes": script["bytes"], "read_calls": len(fingerprint[3]),
                       "first_open_ns": fingerprint[1]["start"], "last_close_ns": fingerprint[2]["end"]}
    require(phases[1]["last_close_ns"] <= fingerprint_row["first_open_ns"]
            <= fingerprint_row["last_close_ns"] <= phases[2]["first_open_ns"]
            and fingerprint[1]["tid"] == transactions[0][1]["tid"], "backend Runtime fingerprint window differs")
    return phases, fingerprint_row


def verify_core_statx(events, target, cwd, size, exec_start):
    following = False
    for event in events:
        if event["syscall"] != "statx" or target not in event["paths"]:
            continue
        descriptor = re.match(r"([0-9]+)<", event["args"])
        if descriptor:
            checks.check_fixture_statx(event, target, cwd, size, descriptor[1])
        else:
            require(checks.check_fixture_statx(event, target, cwd, size), "candidate core following statx required")
            following |= event["end"] <= exec_start
    require(following, "candidate core following statx missing before execve")


def verify_trace(files, row, manifest, plan, run, core_size):
    case, cwd, rss = (row[key] for key in ("case", "cwd", "rss"))
    _, _, _, filters = probe.case_command(run, case, manifest, plan)
    linkers = {filters[1], filters[1].rsplit("/", 1)[0] + "/lld"} if case in probe.EXACT else set()
    events = checks.read_trace_events(files, row, set(filters) | linkers)
    executions = [event for event in events if event["syscall"] in ("execve", "execveat")]
    core = executable_event([event for event in executions if filters[0] in event["paths"]], {filters[0]})
    require(core["tid"] == rss["core_pid"] and core["end"] <= row["epoch_start_ns"] + rss["last_sample_ns"],
            "candidate execve differs from sampled core")
    verify_core_statx(events, filters[0], cwd, core_size, core["start"])
    tids = set(rss["core_tids"])
    paths = set(filters[2:] if case in probe.EXACT else filters[1:])
    fixture_modes = {item["path"]: item["mode"] for item in row["fixtures_before"]}
    core_events, noncore_events = [], []
    for event in events:
        if not event["paths"] & paths:
            continue
        if event["tid"] in tids:
            require(event["start"] >= max(core["end"], row["epoch_start_ns"] + rss["first_sample_ns"]),
                    "core input call precedes execve or sampling")
            core_events.append(event)
        else:
            noncore_events.append(event)
    result = {"events": len(events), "tids": len({event["tid"] for event in events})}
    if case == "fla-over":
        require(all(checks.is_path_metadata(event) for event in core_events + noncore_events)
                and all(event["end"] <= core["start"] for event in noncore_events),
                "over-limit Runtime was opened or accessed by an unexpected thread")
        require(checks.fixture_metadata(core_events, filters[1], cwd, prepare.LIMIT + 1),
                "over-limit Runtime following statx witness missing")
        for event in core_events:
            if event["syscall"] == "statx":
                verify_fixture_mode(event, fixture_modes[filters[1]])
        return result | {"metadata_only": True, "fixture_bytes_read": 0}
    clang = next(entry["path"] for entry in manifest["files"] if entry["role"] == "clang")
    crt = set(manifest["link_inputs_before"] + manifest["link_inputs_after"])
    sampled = {(process["pid"], process["image"]) for process in rss["processes"]}
    preflight, link_calls = [], []
    for event in noncore_events:
        if event["end"] > core["start"]:
            link_calls.append(event)
            continue
        if plan["graph"][0]["path"] in event["paths"]:
            require(checks.is_path_metadata(event), "Bun opened the Runtime script during discovery")
        else:
            pid = event["tid"]
            require(bool(event["paths"] & paths) and (event["paths"] & paths) <= crt
                    and ((pid, clang) in sampled and checks.is_path_metadata(event)
                         or (pid, "/usr/bin/x86_64-linux-gnu-ld.bfd") in sampled
                         and event["syscall"] in checks.READ_CALLS | checks.OPEN_CALLS |
                         checks.PATH_METADATA_CALLS | checks.AT_METADATA_CALLS | {"fstat", "close"}),
                    "unexpected non-core startup input access before core execution")
            if event["syscall"] in checks.OPEN_CALLS:
                require("O_RDONLY" in event["args"] and "O_RDWR" not in event["args"],
                        "startup input discovery open is not read-only")
        preflight.append(event)
    phases, fingerprint = verify_reads(core_events, plan, cwd, fixture_modes)
    linker_execs = [event for event in executions if event["paths"] & linkers]
    linker_pids = {pid for pid, image in sampled if image in linkers}
    if case == probe.EXACT[0]:
        linker = executable_event(linker_execs, linkers)
        require(linker["tid"] in linker_pids, "fixed linker execution was not sampled")
        require(phases[1]["last_close_ns"] <= linker["start"] < phases[2]["first_open_ns"],
                "fixed linker does not run between the two identity computations")
        padding = plan["graph"][2]
        linker_calls = [event for event in link_calls if event["tid"] == linker["tid"]]
        preview_calls = [event for event in link_calls if event["tid"] != linker["tid"]]
        require(preview_calls and all((event["tid"], clang) in sampled and checks.is_path_metadata(event)
                    and phases[1]["last_close_ns"] <= event["start"] <= event["end"] <= linker["start"]
                    for event in preview_calls), "non-core Clang link preview input call differs")
        require(all(linker["end"] <= event["start"] and event["end"] <= fingerprint["first_open_ns"]
                    for event in linker_calls), "non-core input call does not belong to the fixed linker window")
        calls = [event for event in linker_calls if padding["path"] in event["paths"]]
        same([event["syscall"] for event in calls], ["access", "openat", "fstat", "mmap", "close"],
             "fixed linker padding descriptor lifecycle")
        access, opened, stat, mapped, closed = calls
        descriptor = opened["result"]
        require(access["args"] == f'"{padding["path"]}", F_OK' and access["result"] == "0"
                and re.fullmatch(rf"[0-9]+<{re.escape(padding['path'])}>", descriptor)
                and opened["args"].endswith(f', "{padding["path"]}", O_RDONLY|O_CLOEXEC')
                and stat["args"].startswith(descriptor + ", {st_mode=S_IFREG|0444, st_size="
                                            + str(padding["bytes"]) + ",") and stat["result"] == "0"
                and mapped["args"] == (f"NULL, {padding['bytes']}, PROT_READ, MAP_PRIVATE|MAP_NORESERVE, "
                                       f"{descriptor}, 0") and re.fullmatch(r"0x[0-9a-f]+", mapped["result"])
                and closed["args"] == descriptor and closed["result"] == "0",
                "fixed linker padding mmap witness differs")
    else:
        require(not linker_execs and not linker_pids and not link_calls,
                "cache hit unexpectedly accessed link inputs outside core")
    return result | {"passes": phases, "runtime_fingerprint": fingerprint,
                     "fixed_linker": bool(linker_execs), "preflight_calls": len(preflight)}


def verify_validation(files):
    report = parse(files["validation.json"])
    same(set(report), {"commands", "git_status", "head"}, "validation fields")
    same(report["head"], HEAD, "gate HEAD")
    same(report["git_status"], ["?? .codex-tmp/", f"?? {ASSET}/"], "gate status")
    same(set(report["commands"]), set(GATES), "gate set")
    for name, command in GATES.items():
        docs = name.startswith("check:")
        same(report["commands"][name], {"argv": command, "exit": int(name == "new-evidence-diff-check"),
                                       "stdout": "通过：未发现 A0 规则问题。\n" if docs else "",
                                       "stderr": f"$ bun tools/repo-check/src/cli.ts {name.split(':')[1]}\n" if docs else ""},
             f"{name} gate")


def verify_rustc_version(build, warmup):
    prepared = build["version_probes"]["rustc"]["stdout"]
    require(prepared.splitlines().count(f"host: {prepare.RUST_TARGET}") == 1,
            "prepared rustc host differs from the x86_64 candidate")
    same(prepared.partition("\n")[0] + "\n", warmup["rustc"]["stdout"], "prepared and warmup rustc version")
    recorded = checks.archived_capture()["prepare"]["build"]["version_probes"]["rustc"]["stdout"]
    same(prepared, recorded, "fixed rustc -vV output")


def verify_receipt(receipt, *, raw=False, offline=False, skip_status=False):
    require(__debug__, "verification requires Python without optimization")
    files = checks.read_receipt(receipt)
    summary = parse(files["summary.json"])
    same(set(summary), {"schema_version", "batch", "complete", "head", "checkout_head", "checkout_path",
                        "branch", "platform", "platform_family", "kernel", "distribution", "python", "bun_path",
                        "bun", "run_dir", "archive", "cli_archive", "cli_dependencies", "prepare", "core_after",
                        "fixed_materials", "warmup", "warmup_env", "padding_compile", "fixture_source",
                        "source_path", "source_sha256", "source_blobs", "limits", "budget_policy", "measurement",
                        "budget_plan", "records", "not_run", "cleanup", "artifacts", "supporting_artifacts"},
         "summary fields")
    require(len(files["summary.json"]) > 0 and sum(map(len, files.values())) < prepare.MAX_EVIDENCE,
            "receipt must total less than 1 MiB")
    same([summary[key] for key in ("schema_version", "batch", "head", "checkout_head", "branch", "complete")],
         [probe.SCHEMA, BATCH, HEAD, HEAD, "codex/23a-ollvm-probe", True], "schema, batch, checkout and completion")
    run = summary["run_dir"]
    prepare.check_run_name(run)
    if raw:
        same(summary["checkout_path"], checks.checkout_wsl_path(), "raw trusted checkout path")
    require(summary["platform_family"] == "wsl-linux-x86_64" and summary["platform"].startswith("Linux-")
            and "microsoft" in summary["kernel"].lower() and "wsl2" in summary["kernel"].lower()
            and "Ubuntu 26.04" in summary["distribution"] and re.fullmatch(r"\d+\.\d+\.\d+", summary["python"])
            and summary["bun"] == "1.4.5" and summary["bun_path"] == prepare.BUN, "WSL environment differs")
    verify_indexes(files, summary, raw)
    git_state = verify_checkout(skip_status)
    same(summary["not_run"], probe.NOT_RUN, "not_run")
    same(summary["limits"], probe.common.LIMITS, "resource limits")
    same(summary["measurement"], probe.common.MEASUREMENT, "measurement")
    same(summary["budget_policy"], probe.common.BUDGET_POLICY, "build budget policy")
    manifest, build, candidate = checks.check_build(files, summary)
    same(summary["core_after"], build["core"], "post-capture candidate core")
    if build["core"]["sha256"] == CAPTURE_CORE[0]:
        same((build["core"]["bytes"], sha(candidate)), CAPTURE_CORE[1:], "known candidate core size and manifest")
    checks.check_fixed(summary, manifest, candidate, summary["prepare"]["inventory_base_bytes"])
    checks.check_warmup(summary, manifest)
    verify_rustc_version(build, summary["warmup"])
    verify_sources(summary)
    same([row["case"] for row in summary["records"]], list(probe.CASES), "CLI case order")
    plan, old, exact = verify_fixtures(files, summary, manifest)
    identities = verify_identities(files, summary, manifest, candidate, build, old, exact)
    rows = summary["records"]
    same(rows[0]["before"], {"exe": None, "cache": {}, "residue": []}, "initial state")
    for last, row in zip(rows, rows[1:]):
        same(last["after"], row["before"], "publication state chain")
        require(last["epoch_end_ns"] <= row["epoch_start_ns"], "case epoch windows overlap")
    traces = {}
    elf_sizes = ELF_SIZES.copy()
    creation_windows = {group: (miss["epoch_start_ns"], miss["epoch_end_ns"])
                        for group, miss in (("baseline", rows[0]), ("exact", rows[2]))}
    for row in rows:
        verify_case(files, row, manifest, plan, run, identities, creation_windows)
        if row["publication"] is not None:
            elf = row["publication"]
            sizes = elf["bytes"], elf["gzip_base64_bytes"]
            same(sizes, elf_sizes.setdefault(elf["sha256"], sizes), "ELF length and gzip+base64 size for the same SHA-256")
        if row["traced"]:
            traces[row["case"]] = verify_trace(files, row, manifest, plan, run, build["core"]["bytes"])
    checks.check_cleanup(files, summary)
    if not raw:
        verify_validation(files)
        same(capture_digest(summary), CAPTURE_SHA256, "trusted published capture digest")
    live = checks.check_live(summary, offline)
    if live["status"] == "ok":
        same(probe.cli_dependencies(), summary["cli_dependencies"], "live CLI dependency trees")
        linker = Path(next(row["path"] for row in manifest["files"] if row["role"] == "linker"))
        same(linker.resolve(), linker.with_name("lld"), "live fixed linker alias")
        live["cli_dependency_trees_hashed"] = len(summary["cli_dependencies"])
    return {"status": "ok", "batch": BATCH, "mode": "raw-capture" if raw else "publication",
            "head": HEAD, "cases": len(rows), "artifacts_hashed": len(summary["artifacts"]),
            "support_hashed": len(summary["supporting_artifacts"]), "receipt_bytes": sum(map(len, files.values())),
            "parse_bytes_per_exact_graph": plan["graph_bytes"], "traces": traces,
            "core_sha256": build["core"]["sha256"], "identity_sha256": sha(identities["exact"][0]),
            "exe_sha256": identities["exact"][1], "git_worktree": git_state, "live": live}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    parser.add_argument("--raw-capture", action="store_true")
    parser.add_argument("--offline-only", action="store_true")
    parser.add_argument("--skip-git-status", action="store_true")
    args = parser.parse_args()
    result = verify_receipt(args.receipt.absolute(), raw=args.raw_capture,
                            offline=args.offline_only, skip_status=args.skip_git_status)
    print(prepare.json_bytes(result).decode(), end="")


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, ArithmeticError, IndexError, zlib.error,
            subprocess.SubprocessError) as error:
        sys.exit(f"verify: {error}")
