"""Verify the raw runner receipt or a downloaded macOS arm64 search-root artifact."""

import argparse
import json
import os
import re
import subprocess
import sys
from decimal import Decimal
from functools import cache
from pathlib import Path, PurePosixPath

sys.dont_write_bytecode = True

from roots_contract import (ARCHIVE_FILES, BATCH, BUILD_MINUTES, CANDIDATE_LOG, CANDIDATES, CASES, CLI_TIMEOUT,
                            CONTEXT_ENV, CORE_BUILD_PREFIX, CORE_LOGS, DATA, DENIED, DOMAIN,
                            FIXED, HEAD, HERE, JOB_MINUTES, LOGS, LOG_LIMIT, MANIFEST, MIN_RUNTIME_BYTES, NINJA_PROGRESS,
                            OBSERVER_GIT_RECORDS, ORDER, PATCH_PATHS, RECIPE,
                            PIPELINE, POLICY, PRELOAD, PROFILES, REPO, REPOSITORY, RSS_INTERVAL, RUNTIME,
                            RUNTIME_PREFIX, SCHEMA, SOURCE, STEPS, TARGET, TRUSTED_FIELDS,
                            archive_ci, bounded, check_context, check_manifest, checked_records, cli_argv,
                            common_overrides, context,
                            core_path, expected_source, extra_record, fingerprint, fixture_paths, git_blob, guard_source,
                            inventory, inventory_module, is_absolute_path, is_sha, json_bytes, load,
                            matches_run, parse_json, possible_record_prefix, progress, receipt_file, reject_keys, request_id,
                            require, require_lf, require_unoptimized, runner_root, scan_log, semantic_name, sha, sha_bytes, write)

checks = inventory_module("verify-macos-r8.py", "r8_inventory_verify")
# The runner fetches only this batch's commit. Read reused recipe inputs from it.
checks.git_blob = git_blob
checks.checked_log_records = checked_records
same = checks.same
STRUCTURED_LOGS = {"setup/tools.txt", CANDIDATE_LOG, "probe.log"}
FIRST_RUNTIME_LOG_SHA256 = "9e75509030af6da088ff293c012e7dd75743bfa4bbf2125c70bf3f4ed980f240"


@cache
def pinned_source(repo):
    template = parse_json(git_blob(repo, MANIFEST))
    source, archive_size, inputs = expected_source(repo)
    require([inputs[path] for path in PATCH_PATHS] == [fingerprint(git_blob(repo, path)) for path in PATCH_PATHS]
            and [inputs[path]["sha256"] for path in PATCH_PATHS] == template["patches"], "pinned observer patches")
    for listing in (f"{RECIPE}/source-files.json", f"{inventory.UPSTREAM}/source/files.json"):
        for item in parse_json(git_blob(repo, listing)):
            name = item["path"]
            inputs[f"{listing}:{name}"] = {"sha256": item["sha256"], "bytes": item["bytes"],
                                           "format": "PNG" if name.endswith(".png") else "text"}
    guard = guard_source(repo)
    return template, source, guard, inputs, archive_size


def check_artifact(receipt, trusted_index):
    raw_index = bounded(receipt / "index.json")
    require(is_sha(trusted_index) and sha_bytes(raw_index) == trusted_index, "trusted archive index digest")
    index = parse_json(raw_index)
    require(isinstance(index, dict) and "ci.json" in index, "archive index")
    same(index["ci.json"], fingerprint(bounded(receipt / "ci.json")), "artifact digest: ci.json")
    ci = load(receipt / "ci.json")
    require(isinstance(ci, dict) and set(ci) == {*CONTEXT_ENV, "runner", "batch", "source_commit",
            "outcomes", "omitted", "pack_error", "log_excerpts"}, "archive CI fields")
    require(ci["outcomes"] == dict.fromkeys(STEPS, "success") and ci["pack_error"] is False,
            f"incomplete CI run: {ci['outcomes']}")
    require(ci["batch"] == BATCH and ci["source_commit"] == HEAD and ci["omitted"] == {}
            and isinstance(ci["log_excerpts"], dict), "archive CI batch or completeness")
    expected = {*ARCHIVE_FILES, "index.json", "cases", "setup"}
    actual = {path.name for path in receipt.iterdir()}
    for folder in ("cases", "setup"):
        path = receipt / folder
        require(path.is_dir() and not path.is_symlink() and not path.is_junction(),
                f"unsafe archive directory: {path}")
        actual.update(child.relative_to(receipt).as_posix() for child in path.iterdir())
    require(set(index) == set(ARCHIVE_FILES) and actual == expected, "missing, unindexed or unexpected artifact path")
    for name, meta in index.items():
        if name != "ci.json":
            same(meta, fingerprint(bounded(receipt / name)), f"artifact digest: {name}")
    return ci, index | {"index.json": fingerprint(raw_index)}


def read_log_excerpt(name, data, entry):
    require(isinstance(entry, dict), f"{name}: invalid excerpt ledger")
    checks.check_excerpt_ledger(name, data, {key: value for key, value in entry.items() if key != "gap"})
    block, marker = inventory.LOG_BLOCK, inventory.EXCERPT_MARKER
    head, frame, tail = data.partition(marker)
    require(frame and data.count(marker) == 1 and len(head) <= block,
            f"{name}: invalid excerpt marker")
    size = entry["bytes"]
    gap_size = size - LOG_LIMIT
    if gap_size <= inventory.LOG_PREFIX_LIMIT:
        require("gap" in entry, f"{name}: missing excerpt gap")
        gap = entry["gap"]
        require(isinstance(gap, str) and len(gap) == gap_size * 2 and re.fullmatch(r"[0-9a-f]+", gap)
                and len(head) == len(tail) == block, f"{name}: invalid excerpt gap")
        raw = head + bytes.fromhex(gap) + tail
        require(sha_bytes(raw) == entry["sha256"], f"{name}: excerpt gap differs from original log")
        require_lf(raw, name)
        reject_keys(raw, name)
        spans = ((0, raw),)
    else:
        require(len(head) == block or not head or head.endswith(b"\n"), f"{name}: invalid excerpt head boundary")
        require("gap" not in entry and len(tail) <= block + 1 and (not tail or tail.startswith(b"\n")),
                f"{name}: invalid excerpt tail boundary")
        spans = ((0, head), (size - len(tail), tail))

    lines = checks.check_excerpt_records(name, entry["records"], size, spans, legacy=False)
    ledger = {offset: text.encode() for offset, text in entry["records"]}
    for offset, chunk in spans:
        eof = offset + len(chunk) == size
        for line in chunk.splitlines(keepends=True):
            if not eof and not line.endswith(b"\n"):
                full = ledger.get(offset)
                if full is None:
                    require(not possible_record_prefix(name, line), f"{name}: unbound record or error at excerpt head cut")
                    break
                require(len(full) > len(line) and full.startswith(line), f"{name}: invalid record across excerpt head cut")
                line = full
            clean = inventory.COLOR.sub(b"", line)
            require(inventory.LOG_ERROR.match(clean) is None, f"{name}: error diagnostic in log excerpt")
            if inventory.log_record_kind(name, clean) or extra_record(name, clean):
                require(ledger.get(offset) == line, f"{name}: semantic log record missing from excerpt ledger")
            offset += len(line)
    return lines


def read_logs(receipt, archived_excerpts):
    logs, excerpts, digests = {}, {}, {}
    if archived_excerpts is not None:
        require(set(archived_excerpts) <= set(LOGS) - STRUCTURED_LOGS, "unexpected log excerpt ledger entry")
    for name in LOGS:
        path = receipt / name
        receipt_file(path)
        kind = semantic_name(name)
        if name in STRUCTURED_LOGS or archived_excerpts is not None:
            require(path.stat().st_size <= LOG_LIMIT + (len(inventory.EXCERPT_MARKER) + 1
                    if archived_excerpts is not None and name in archived_excerpts else 0),
                    f"{name}: oversized structured or unindexed log")
        if archived_excerpts is not None and name in archived_excerpts:
            data = bounded(path)
            entry = archived_excerpts[name]
            logs[name] = read_log_excerpt(kind, data, entry)
        else:
            data, entry, _ = scan_log(path, kind, successful=True)
            require(entry is None or archived_excerpts is None, f"{name}: unindexed log excerpt")
            logs[name] = read_log_excerpt(kind, data, entry) if entry else data
        if entry is not None:
            excerpts[name] = entry
        digests[name] = fingerprint(data, entry)
    return logs, excerpts, digests


def check_source_logs(logs, receipt, work, fixed, clang, plugin):
    snapshot = [line.decode().split() for line in inventory.COLOR.sub(b"", logs["setup/snapshot.log"]).splitlines()
                if extra_record("setup/snapshot.log", line)]
    require(not snapshot or snapshot == [["From", f"https://github.com/{REPOSITORY}"],
            ["*", "branch", HEAD, "->", "FETCH_HEAD"]], "snapshot fetch origin or commit")
    commit = fixed["source_commit"]
    name = "setup/prepare.log"
    prepare = [line.lstrip(b" \t") for line in inventory.COLOR.sub(b"", logs[name]).splitlines()]
    git_rows = [(i, line.decode().split()) for i, line in enumerate(prepare) if line.startswith(OBSERVER_GIT_RECORDS)]
    require(len(git_rows) == 6, "observer fetch and checkout count")
    for offset, source in ((0, "https://github.com/und3ath/xollvm"), (3, str(work / "prepare-work/fixed-source"))):
        origin, fetch, checkout = (line for _, line in git_rows[offset:offset + 3])
        require(origin == ["From", source] and fetch == ["*", "branch", commit, "->", "FETCH_HEAD"]
                and checkout[:4] == ["HEAD", "is", "now", "at"] and len(checkout) >= 5
                and len(checkout[4]) >= 7 and commit.startswith(checkout[4]), "observer fetch or checkout")
    positions = {kind: i for i, line in enumerate(prepare)
                 if (kind := inventory.log_record_kind(name, line)) is not None}
    builds = [(i, match, line[match.end():]) for i, line in enumerate(prepare) if (match := NINJA_PROGRESS.match(line))]
    first_build = builds[0][0] if builds else -1
    require(positions["startup"] < git_rows[0][0] <= git_rows[-1][0] < positions["observer"]
            < positions["clang"] < positions["clang++"] < positions["clang path"]
            < positions["clang++ path"] < first_build, "observer source/build record order")
    _, progress, target = builds[-1]
    links = [action for _, _, action in builds if action.startswith(b"Linking CXX shared module Obfuscator.")]
    require(links == [target] and target == f"Linking CXX shared module {PurePosixPath(plugin).name}".encode()
            and progress[1] == progress[2] == builds[0][1][2] and int(progress[1]) > 0,
            "observer Ninja plugin build completion")
    record = parse_json(prepare[positions["observer"]])
    patches = [{"path": name, "archived_sha256": digest, "lf_application_sha256": digest}
        for name, digest in zip(map(os.path.basename, PATCH_PATHS), fixed["patches"], strict=True)]
    same(record, {
        "commit": commit, "patches": patches, "strict_apply": True, "ignore_whitespace": False,
        "checkout": "git init; core.autocrlf=false; core.eol=lf; fetch fixed commit; checkout --detach FETCH_HEAD",
        "lf_tree_sha256": "33ee3d779686e2b990aa184ae548b53a61de541bc01e4f84777bfb0e627babeb",
        "final_materialization": "explicit CRLF for unchanged files including CMake, LF for six observation files; "
                                 "after strict LF patch application",
        "final_identity": load(receipt / "setup/source-identity.json"),
    }, "observer materialization or source identity")
    compiler_dir = PurePosixPath(clang).parent
    for lang, kind in (("C", "clang"), ("CXX", "clang++")):
        require(prepare[positions[kind]] == f"-- The {lang} compiler identification is Clang {fixed['llvm']}".encode(),
                f"observer {lang} Clang version")
        prefix = f"-- Check for working {lang} compiler: ".encode()
        path, _, status = prepare[positions[kind + " path"]].removeprefix(prefix).rpartition(b" - ")
        require(path == str(compiler_dir / kind).encode() and status in (b"skipped", b"works"),
                f"observer {lang} Clang compiler path")


def check_build_log(log, work, package, profile):
    cleaned = inventory.COLOR.sub(b"", log)
    packages = ("xiao-codegen-llvm", package) if package == "xiao-driver" else (package,)
    position = 0
    for crate in packages:
        path = work / "source/core/rust/crates" / crate
        line = f"Compiling {crate} v0.1.0 ({path})".encode()
        compiled = re.search(rb"^[ \t]+" + re.escape(line) + rb"$", cleaned[position:], re.M)
        require(compiled is not None, f"{crate}: Cargo source or version")
        position += compiled.end()
    finished = list(re.finditer(rb"^[ \t]*" + inventory.CARGO_FINISH, cleaned, re.M))
    require(len(finished) == 1 and finished[0]["profile"] == profile.encode()
            and position <= finished[0].start(), f"{package}: Cargo source or completion ({profile})")
    elapsed = finished[0][0].split(inventory.CARGO_ELAPSED_SEPARATOR)[-1].decode()
    seconds = sum(Decimal(part[:-1]) * {"h": 3600, "m": 60, "s": 1}[part[-1]] for part in elapsed.split())
    require(0 < seconds <= BUILD_MINUTES * 60, f"{package}: Cargo time budget")
    return cleaned, finished[0].end(), seconds


def check_inputs(receipt, repo, summary, work, logs):
    template, source, guard, _, _ = pinned_source(repo)
    same(load(receipt / SOURCE), source, "pinned Git archive or source digest")
    same(load(receipt / ORDER), guard, "pinned root guard and source order")
    fixed = load(receipt / FIXED)
    require(is_absolute_path(summary["sdk"]), "SDK canonical path")
    sdk = PurePosixPath(summary["sdk"])
    candidates = {profile: load(receipt / name) for profile, name in CANDIDATES.items()}
    for profile, proposed in candidates.items():
        check_manifest(template, fixed, proposed, work, profile, sdk)
    tools, rustc = checks.check_toolchain(receipt, repo, summary, work, fixed, logs, legacy=False)
    check_source_logs(logs, receipt, work, fixed, tools["clang"]["path"], tools["plugin"]["path"])
    startup = checks.check_startup(logs, sdk, fixed)
    require(isinstance(summary["cores"], dict) and set(summary["cores"]) == set(PROFILES), "candidate core profiles")
    preparation = []
    cargo_seconds = 0
    for profile, proposed in candidates.items():
        path = receipt / CANDIDATES[profile]
        payload = path.read_bytes()
        require(payload == json_bytes(proposed), f"roots-{profile}: candidate manifest encoding")
        digest = sha_bytes(payload)
        preparation.append(f"roots-{profile} {digest}\n")
        core = summary["cores"][profile]
        require(set(core) == {"sha256", "bytes", "format", "embedded_manifest_sha256"}
                and type(core["bytes"]) is int and core["bytes"] >= 32 + len(payload)
                and core["format"] == "Mach-O arm64" and is_sha(core["sha256"])
                and core["embedded_manifest_sha256"] == digest, f"roots-{profile}: core format, size or embedded candidate digest")
        log, finished, seconds = check_build_log(logs[CORE_LOGS[profile]], work, "xiao-driver", "dev")
        cargo_seconds += seconds
        marker = CORE_BUILD_PREFIX.encode()
        record = checks.log_json(log, marker, CORE_LOGS[profile])
        require(log.index(marker) >= finished, f"roots-{profile}: core record precedes Cargo completion")
        same(record, {"source_commit": HEAD, "profile": profile, "path": str(core_path(work, profile)),
                      "core": core, "rustc_verbose": "\n".join(rustc) + "\n"},
             f"roots-{profile}: Cargo log core digest, size, candidate or rustc")
    require(summary["cores"]["64"]["sha256"] != summary["cores"]["65"]["sha256"], "candidate core digests must differ")
    require(logs[CANDIDATE_LOG] == "".join(preparation).encode(), "candidate.log contradicts the manifest digests")

    log, finished, seconds = check_build_log(logs["setup/runtime-build.log"], work, "xiao-runtime", "release")
    require(cargo_seconds + seconds <= min(BUILD_MINUTES, JOB_MINUTES) * 60, "total Cargo time budget")
    runtime = load(receipt / RUNTIME)
    require(set(runtime) == {"sha256", "bytes", "arch"} and is_sha(runtime["sha256"])
            and type(runtime["bytes"]) is int and runtime["bytes"] >= MIN_RUNTIME_BYTES
            and runtime["bytes"] % 2 == 0 and runtime["arch"] == "arm64", "native Runtime archive")
    require(all(runtime["sha256"] != core["sha256"] for core in summary["cores"].values()),
            "expected distinct core and Runtime digests")
    same(summary["runtime"], runtime, "Runtime record differs from probe input")
    if sha_bytes(logs["setup/runtime-build.log"]) == FIRST_RUNTIME_LOG_SHA256:
        # The original run has no inline record. Bind only that exact log to its reviewed Runtime.
        built = {"sha256": "2a5eaca06dc0a89a9941f17bda0619d014a5d80dc9e67d2f886ff303221f5d64",
                 "bytes": 35_613_080, "arch": "arm64"}
    else:
        marker = RUNTIME_PREFIX.encode()
        built = checks.log_json(log, marker, "setup/runtime-build.log: Runtime build record")
        require(log.index(marker) >= finished, "Runtime build record precedes Cargo completion")
    same(runtime, built, "Runtime build record differs from Runtime receipt")
    bun_log = logs["setup/bun-install.log"]
    require(bun_log.startswith(b"bun install v1.4.5 ") and re.search(rb"^\d+ packages? installed \[", bun_log, re.M),
            "locked Bun installation log")
    bun = summary["argv"][0]
    require(is_absolute_path(bun) and PurePosixPath(bun).name == "bun", "Bun executable path")
    same(summary["argv"], cli_argv(bun, work), "actual Bun CLI build arguments")
    same(summary["overrides"], common_overrides(work, tools), "isolated CLI toolchain overrides")
    require(summary["request_preload_sha256"] == sha(HERE / PRELOAD), "Bun request preload digest")
    return source, candidates["64"], startup, guard


def baseline_state(receipt, summary, source, manifest, startup):
    path = receipt / "identity.json"
    payload = path.read_bytes()
    key, identity = sha_bytes(payload), parse_json(payload)
    fixed_fields = {
        "domain": DOMAIN, "target": TARGET, "pipeline": PIPELINE, "rustc_version": checks.RUSTC_VERSION,
        "config": {"passes": ["sub"], "schema_version": 1, "seed": "1"}, "optimization": 0,
        "budget_policy": POLICY, "parameters_version": 1, "codegen": 33, "excluded_startup": ["main"],
        "optimization_removed": [], "core_sha256": summary["cores"]["64"]["sha256"], "source_sha256": source["sample_sha256"],
    }
    other = {"source_ir_sha256", "final_ir_sha256", "startup_sha256", "runtime_link_inputs", "tools", "report"}
    require(set(identity) == set(fixed_fields) | other, "embedded identity fields")
    same({name: identity[name] for name in fixed_fields}, fixed_fields, "identity target, compiler or build inputs")
    for name in ("source_ir_sha256", "final_ir_sha256", "startup_sha256"):
        require(is_sha(identity[name]), f"embedded identity {name}")
    transforms = identity["report"]["passes"][0]["functions"][0]["transformations"]
    require(type(transforms) is int and transforms > 0, "embedded sub pass transformations")
    same(identity["report"], {"check": "23b-counted-coverage-v1", "passes": [{
        "pass": "sub", "changed_functions": ["xiao_entry"], "functions": [
            {"changed": True, "eligible": True, "function": "xiao_entry", "reason": "", "transformations": transforms}],
    }]}, "embedded sub pass coverage")

    manifest_keys = ("manifest_variant", "parameters_version", "llvm", "host", "source_commit",
                     "source_tree", "source_manifest_sha256", "patches", "applied_content_tree_sha256", "abi")
    same(identity["tools"], {
        **{name: manifest[name] for name in manifest_keys}, "budget": POLICY,
        "environment_assumption": "23b-trusted-local-r3-accepted-v1",
        "path_protection": "best-effort-not-immutable-execution-proof",
        "files": [{"role": row["role"], "sha256": row["sha256"],
                   "path_protection": "proof-unavailable-or-writable-trusted-local-assumption"}
                  for row in manifest["files"]],
    }, "embedded compiler tools and fixed materials")
    link = identity["runtime_link_inputs"]
    roots = link["sdk_crt_search_inputs"]
    require(isinstance(roots, list) and len(roots) == len(manifest["link_directories"]) == 64
            and roots[:-1] == [{"files": []}] * 63, "SDK inventory roots for the 64-root candidate")
    # The inventory batch has the same original empty root and SDK root as this pair.
    checks.check_sdk(link | {"sdk_crt_search_inputs": roots[-2:]},
                     manifest | {"link_directories": manifest["link_directories"][-2:]},
                     startup, summary["runtime"]["sha256"], legacy=False)
    files = {item["name"]: item["sha256"] for item in roots[-1]["files"]}
    same({name: files[name] for name in ("crt1.o", "crti.o", "crtn.o") if name in files},
         startup, "SDK startup probe and inventory disagree")
    require(("libresolv.tbd" in files) == bool(manifest["http_link_inputs"]), "SDK libresolv.tbd and HTTP inputs")
    for name in checks.NATIVE_LIBRARIES:
        # Equal digests can be aliases. A different dylib at the same tier cannot be one.
        dylib = files.get(f"lib{name}.dylib")
        require(dylib is None or dylib == files[f"lib{name}.tbd"], f"ambiguous SDK library: -l{name}")

    success_file = receipt / "success.json"
    success = load(success_file)
    exe = success["exe_sha256"]
    require(is_sha(exe), "success EXE digest")
    same(success, {"domain": DOMAIN, "success": True, "key": key, "identity": identity,
                   "exe_sha256": exe, "map_sha256": None}, "cache success record and embedded identity")
    cache_path = f"{DOMAIN}/{key}"
    return {"exe_sha256": exe, "identity_sha256": key, "residue": [],
            "cache_dirs": [DOMAIN, cache_path], "cache_files": {
                f"{cache_path}/artifact": exe, f"{cache_path}/success.json": sha(success_file)}}


def check_cases(receipt, summary, work, baseline, guard, logs):
    records = summary["records"]
    require(isinstance(records, list) and [row["case"] for row in records] == list(CASES),
            "missing, duplicate or reordered CLI cases")
    previous = checks.EMPTY | {"exe": None, "cache_metadata": {}}
    success_bytes, identity_bytes = ((receipt / name).stat().st_size for name in ("success.json", "identity.json"))
    for row in records:
        case = row["case"]
        profile = CASES[case]
        rejected = case == "roots-65"
        req = request_id(work, case)
        prefix = receipt / "cases" / case
        require(set(row) == {"case", "profile", "root_count", "core_path", "core_sha256", "request_id", "guard",
                             "fixture_before", "fixture_after", "fixture_seconds", "before", "after",
                             "exit", "timed_out", "seconds", "rss_samples", "rss_peak_bytes", "run_exit"},
                f"{case}: case fields")
        same({name: row[name] for name in ("profile", "root_count", "core_path", "core_sha256", "request_id")},
             {"profile": profile, "root_count": int(profile), "core_path": str(core_path(work, profile)),
              "core_sha256": summary["cores"][profile]["sha256"], "request_id": req}, f"{case}: case binding")
        fixture = {"empty_roots": int(profile) - 1, "parent_mode": 0o700}
        same(row["fixture_before"], fixture, f"{case}: empty fixture roots before CLI")
        same(row["fixture_after"], fixture, f"{case}: empty fixture roots after CLI")
        same(row["guard"], {"path": str(fixture_paths(work, profile)[0]), "sealed_mode": 0,
                            "before_cli": DENIED, "after_cli": DENIED, "restored_mode": 0o700} if rejected else None,
             f"{case}: sealed fixture access control")

        same(row["before"], previous, f"{case}: prior EXE, identity, cache or staging state")
        after, before = row["after"], row["before"]
        checks.check_snapshot(after, baseline, success_bytes, identity_bytes, case, has_inode=True)
        nodes = [after["exe"], *after["cache_metadata"].values()]
        require(len({node["inode"] for node in nodes}) == len(nodes), f"{case}: expected distinct snapshot inodes")
        if rejected:
            same(after, before, f"{case}: rejection changed EXE/cache metadata")
        elif case == "roots-64-hit":
            same(after["cache_metadata"], before["cache_metadata"], f"{case}: hit changed cache metadata")
            require(after["exe"]["bytes"] == before["exe"]["bytes"]
                    and after["exe"]["inode"] != before["exe"]["inode"], f"{case}: hit did not republish EXE")
        previous = after

        require(type(row["fixture_seconds"]) in (int, float) and 0 <= row["fixture_seconds"] <= CLI_TIMEOUT
                and type(row["seconds"]) in (int, float) and 0 < row["seconds"] <= CLI_TIMEOUT
                and row["timed_out"] is False, f"{case}: fixture or CLI timing")
        samples = load(prefix.with_suffix(".rss.json"))
        require(isinstance(samples, list) and samples
                and all(type(rss) is int and rss > 0 and rss % 1024 == 0 for rss in samples)
                and type(row["rss_samples"]) is int and row["rss_samples"] == len(samples) <= 1 + row["seconds"] / RSS_INTERVAL
                and type(row["rss_peak_bytes"]) is int and row["rss_peak_bytes"] == max(samples), f"{case}: RSS samples or peak")
        require(type(row["run_exit"]) is int and row["run_exit"] == 0
                and prefix.with_suffix(".run.stdout.log").read_bytes() == b"1\n"
                and prefix.with_suffix(".run.stderr.log").read_bytes() == b"", f"{case}: EXE run streams or exit")
        require(prefix.with_suffix(".stderr.log").read_bytes() == b"", f"{case}: nonempty CLI stderr")
        response_case = "baseline-hit" if case == "roots-64-hit" else case
        raw_response = prefix.with_suffix(".stdout.log").read_bytes()
        response = parse_json(raw_response)
        if not rejected:
            parse_json(response["value"]["value"])
        checks.check_response(raw_response, row | {"case": response_case}, guard["phase"] if rejected else None,
                              req, baseline)
    require(logs["probe.log"] == b"".join(map(progress, records)), "probe.log contradicts the CLI cases")


def check_material_digests(summary, files, source, archive_size):
    by_digest = {}

    def add(name, material, file_format):
        signature = material["bytes"], file_format
        previous_name, previous = by_digest.setdefault(material["sha256"], (name, signature))
        require(previous == signature, f"{name} and {previous_name}: material digest has conflicting size or format")

    for name, material in files.items():
        add(name, material, material.get("format", "text"))
    add("source.tar", {"bytes": archive_size, "sha256": source["archive_sha256"]}, "tar")
    add(PRELOAD, fingerprint((HERE / PRELOAD).read_bytes()), "text")
    for profile, core in summary["cores"].items():
        add(f"core {profile}", core, core["format"])
    add("Runtime", summary["runtime"], "arm64 ar")
    for row in summary["records"]:
        state = row["after"]
        add(f"{row['case']} EXE", state["exe"] | {"sha256": state["exe_sha256"]}, "Mach-O arm64")
        for name, digest in state["cache_files"].items():
            add(name, state["cache_metadata"][name] | {"sha256": digest},
                "Mach-O arm64" if name.endswith("/artifact") else "text")


def verify(receipt, repo, ci, *, archived_excerpts=None, artifact_files=None):
    require(receipt.is_dir() and not receipt.is_symlink() and not receipt.is_junction(), "unsafe receipt directory")
    check_context(ci, repo)
    files = {name: fingerprint(bounded(receipt / name)) for name in DATA}
    summary = load(receipt / "summary.json")
    require(set(summary) == {"schema_version", "batch", "complete", "system", "arch", "work", "sdk",
                            "argv", "overrides", "cores", "request_preload_sha256", "runtime", "fixed_manifest_sha256",
                            "rss", "records"} and type(summary["schema_version"]) is int and summary["schema_version"] == SCHEMA,
            "capture summary schema")
    require(summary["batch"] == BATCH and summary["complete"] is True
            and (summary["system"], summary["arch"]) == ("Darwin", "arm64"), "macOS arm64 probe incomplete")
    same(summary["rss"], {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL,
                          "lower_bound": True}, "RSS sampling contract")
    require(is_absolute_path(summary["work"]), "isolated work path")
    work = PurePosixPath(summary["work"])
    require(work.name == "work" and matches_run(work.parent.name, ci), "isolated work path or CI run binding")
    same(load(receipt / "cleanup.json"), {"work": str(work), "removed": True}, "runner work cleanup")
    logs, excerpts, raw_logs = read_logs(receipt, archived_excerpts)
    source, manifest, startup, guard = check_inputs(receipt, repo, summary, work, logs)
    baseline = baseline_state(receipt, summary, source, manifest, startup)
    check_cases(receipt, summary, work, baseline, guard, logs)
    _, _, _, source_files, archive_size = pinned_source(repo)
    if artifact_files is None:
        projected = archive_ci(ci, dict.fromkeys(STEPS, "success"), {}, excerpts)
        artifact_files = {"ci.json": fingerprint(json_bytes(projected))}
    packaged = {f"archive:{name}": meta for name, meta in artifact_files.items()}
    check_material_digests(summary, files | raw_logs | source_files | packaged, source, archive_size)
    return {"batch": BATCH, "source_commit": HEAD, "schema_version": SCHEMA,
            "complete": True, "context": ci, "cases": list(CASES),
            "identity_sha256": baseline["identity_sha256"], "exe_sha256": baseline["exe_sha256"],
            "raw_files": files | raw_logs, "log_excerpts": excerpts}


def verify_archive(receipt, repo, trusted_index, trusted_context):
    require(receipt.is_dir() and not receipt.is_symlink() and not receipt.is_junction(), "unsafe receipt directory")
    require(set(trusted_context) == set(TRUSTED_FIELDS) and all(trusted_context.values()),
            "missing trusted CI context")
    ci, files = check_artifact(receipt, trusted_index)
    same({key: ci[key] for key in trusted_context}, trusted_context, "trusted CI run context")
    result = verify(receipt, repo, {key: ci[key] for key in (*CONTEXT_ENV, "runner")},
                    archived_excerpts=ci["log_excerpts"], artifact_files=files)
    same(load(receipt / "verification.json"), result, "CI verification receipt")
    same(parse_json(bounded(receipt / "verify.log")), result, "verify.log contradicts verification result")
    return result


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", type=Path, default=REPO)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--raw", action="store_true")
    parser.add_argument("--output", type=Path)
    parser.add_argument("--trusted-index-sha256")
    for field in TRUSTED_FIELDS:
        parser.add_argument("--trusted-" + field.replace("_", "-"))
    args = parser.parse_args()
    repo = args.repo.resolve(strict=True)
    trusted_context = {field: getattr(args, "trusted_" + field) for field in TRUSTED_FIELDS}
    if args.raw:
        require(args.trusted_index_sha256 is None and not any(value is not None for value in trusted_context.values()),
                "trusted archive arguments require an archive")
        root = runner_root(args.receipt.parent)
        require(args.receipt.name == "receipt", "expected the raw runner receipt")
        work = root / "work"
        require(not os.path.lexists(work)
                and parse_json(bounded(root / "receipt/summary.json"))["work"] == str(work),
                "raw runner work path or cleanup")
        result = verify(root / "receipt", repo, context(os.environ))
        if args.output is not None:
            require(args.output.resolve() == root / "receipt/verification.json" and not args.output.is_symlink(),
                    "expected the runner verification path")
            write(args.output, result)
    else:
        require(args.output is None and args.trusted_index_sha256 and all(trusted_context.values()),
                "archive verification requires a trusted index, run ID, attempt, SHA, ref and event")
        result = verify_archive(args.receipt, repo, args.trusted_index_sha256, trusted_context)
    sys.stdout.buffer.write(json_bytes(result))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError, subprocess.SubprocessError) as error:
        sys.exit(f"verify-macos-roots: {error}")
