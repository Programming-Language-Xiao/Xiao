"""Independently verify raw macOS R8 receipts or a trusted downloaded artifact."""

import argparse
import json
import re
import subprocess
import sys
from functools import cache
from pathlib import Path, PurePosixPath

sys.dont_write_bytecode = True

from r8_contract import (BATCH, CANDIDATE, CARGO_FINISH, CASES, CLI_FLAGS, CLI_TIMEOUT, COLOR, CORE_BUILD_PREFIX,
                         DATA, DOMAIN, EXCERPT_MARKER, EXPECTED_CODE, FILE_LIMIT, FIXED, HEAD,
                         LOG_BLOCK, LOG_ERROR, LOG_LIMIT, LOGS, MANIFEST, MAX_BYTES, MAX_DEPTH,
                         MAX_ENTRIES, MTIME_SCHEMA, PIPELINE, POLICY, PRELOAD, RECIPE, RSS_INTERVAL, SAMPLE,
                         SCHEMA, SETUP_LOGS, STEPS, STRUCTURED_LOGS, TARGET, TOOL_OVERRIDES, UPSTREAM,
                         archive_sha, check_manifests, checked_log_records, git_blob, is_absolute_path,
                         is_sha, json_bytes, load, parse_json, reject_keys, request_id, require, require_lf,
                         require_unoptimized, scan_log, sha, sha_bytes, write)

HERE = Path(__file__).resolve().parent
CI_FIELDS = {
    "batch": BATCH, "source_commit": HEAD, "repository": "Programming-Language-Xiao/Xiao",
    "runner": {"os": "macOS", "arch": "ARM64"}, "outcomes": dict.fromkeys(STEPS, "success"),
    "omitted_oversize": {},
}
ARCHIVE_RUN = {
    **CI_FIELDS, "sha": "d817fddd836274e110779697784c89a6f34b88ae",
    "ref": "refs/heads/codex/23a-ollvm-probe", "event": "push", "run_id": "50727279833",
    "run_attempt": "1", "log_excerpts": {},
}
ARCHIVE_INDEX_SHA256 = "a32595d02106ea9b708e36c5d4ea137087ecf43a3669ef527c326ebc40e67a03"
LEGACY_WORK = "/Users/runner/work/_temp/23c-r8-macos-50727279833-1.4Og1XU/work"
# The first build log ends at Cargo's completion line. Its core digest and
# candidate manifest are associated with that build by the trusted archive.
LEGACY_CORE = {
    "sha256": "aea852fdc80aeadf3e22923cad9add2d19beb664133ae1d36fab6d3f37302fba",
    "format": "Mach-O arm64",
    "embedded_manifest_sha256": "6f37effade9a07d692558ee28c6837921f3255562a9576cc179f7b9ff32f653d",
}
LEGACY_REQUEST_IDS = dict(zip(CASES, (
    "build-mxwrv2ob-6sskgs8j", "build-mxwrvg23-bt1oo388", "build-mxwrvtx5-uwkajx42",
    "build-mxwrw3ee-75mdmavy", "build-mxwrwbnx-sb039cv7",
), strict=True))
RUSTC_VERSION = "rustc 1.96.0 (ac68faa20 2026-05-25)"
RUSTC_COMMIT = "ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96"
NATIVE_LIBRARIES = ("System", "c", "m")
EMPTY = {"exe_sha256": None, "identity_sha256": None, "cache_dirs": [], "cache_files": {}, "residue": []}


def same(actual, expected, label):
    require(json.dumps(actual, sort_keys=True) == json.dumps(expected, sort_keys=True), label)


def regular(path):
    require(path.is_file() and not path.is_symlink() and not path.parent.is_symlink(),
            f"not a regular receipt file: {path}")


def bounded(path):
    regular(path)
    require(path.stat().st_size < FILE_LIMIT, f"receipt file size: {path}")
    data = path.read_bytes()
    require_lf(data, path)
    reject_keys(data, path)
    return data


def check_artifact(receipt):
    require(receipt.is_dir() and not receipt.is_symlink(), "receipt must be a directory")
    raw_index = bounded(receipt / "index.json")
    index = parse_json(raw_index)
    expected = {*DATA, *LOGS, "verification.json", "ci.json"}
    files = {path.relative_to(receipt).as_posix() for path in receipt.rglob("*")
             if not path.is_dir() or path.is_symlink()}
    require(isinstance(index, dict) and "ci.json" in index and set(index) <= expected
            and files == set(index) | {"index.json"},
            "missing, unindexed or unexpected artifact file")
    ci_data = bounded(receipt / "ci.json")
    same(index["ci.json"], {"bytes": len(ci_data), "sha256": sha_bytes(ci_data)}, "artifact digest: ci.json")
    ci = parse_json(ci_data)
    require(isinstance(ci, dict) and set(ci) == set(ARCHIVE_RUN), "CI fields")
    require(ci["outcomes"] == CI_FIELDS["outcomes"], f"incomplete CI run: {ci['outcomes']}")
    same({key: ci[key] for key in CI_FIELDS}, CI_FIELDS, "CI repository, source, runner or step outcomes")
    require(isinstance(ci["log_excerpts"], dict), "CI log excerpt ledger")
    require(set(index) == expected, "missing, unindexed or unexpected artifact file")
    for name, meta in index.items():
        if name == "ci.json":
            continue
        data = bounded(receipt / name)
        same(meta, {"bytes": len(data), "sha256": sha_bytes(data)}, f"artifact digest: {name}")
    return ci, sha_bytes(raw_index)


def check_excerpt_ledger(name, data, entry):
    require(isinstance(entry, dict) and set(entry) == {
        "bytes", "sha256", "excerpt_sha256", "full_scan_passed", "records",
    } and type(entry["bytes"]) is int and entry["bytes"] > LOG_LIMIT and is_sha(entry["sha256"])
            and entry["excerpt_sha256"] == sha_bytes(data) and entry["full_scan_passed"] is True
            and isinstance(entry["records"], list), f"{name}: invalid excerpt ledger")


def check_excerpt(name, data, entry, legacy):
    check_excerpt_ledger(name, data, entry)
    require(len(data) == LOG_LIMIT + len(EXCERPT_MARKER)
            and data[LOG_BLOCK:LOG_BLOCK + len(EXCERPT_MARKER)] == EXCERPT_MARKER
            and data.count(EXCERPT_MARKER) == 1, f"{name}: invalid excerpt length or marker")
    size = entry["bytes"]
    head, tail = data[:LOG_BLOCK], data[-LOG_BLOCK:]
    visible = (head.rpartition(b"\n")[0], tail.partition(b"\n")[2])
    require(not any(LOG_ERROR.search(COLOR.sub(b"", part)) for part in visible),
            f"{name}: error diagnostic in log excerpt")
    return check_excerpt_records(name, entry["records"], size, ((0, head), (size - LOG_BLOCK, tail)), legacy)


def check_excerpt_records(name, records, size, spans, legacy):
    end = 0
    for record in records:
        require(isinstance(record, list) and len(record) == 2 and type(record[0]) is int
                and isinstance(record[1], str), f"{name}: invalid semantic log record")
        offset, text = record
        line = text.encode("utf-8")
        require_lf(line, name)
        end_of_line = offset + len(line)
        require(end <= offset < end_of_line <= size and len(line) <= LOG_BLOCK and
                b"\n" not in line.removesuffix(b"\n") and (line.endswith(b"\n") or end_of_line == size),
                f"{name}: invalid semantic log record offset or length")
        for start, part in spans:
            left, right = max(offset, start), min(end_of_line, start + len(part))
            if left < right:
                require(part[left - start:right - start] == line[left - offset:right - offset],
                        f"{name}: semantic log record differs from visible excerpt")
            if start < offset <= start + len(part):
                require(part[offset - start - 1:offset - start] == b"\n",
                        f"{name}: semantic log record starts inside a line")
        end = end_of_line
    return checked_log_records(name, records, legacy)


def read_logs(receipt, archived_excerpts, legacy):
    logs, excerpts = {}, {}
    if archived_excerpts is not None:
        require(set(archived_excerpts) <= set(SETUP_LOGS) - set(STRUCTURED_LOGS), "unexpected log excerpt ledger entry")
    for name in LOGS:
        path = receipt / name
        # Raw verification runs before its own output has been written.
        if archived_excerpts is None and name == "verify.log" and not path.exists() and not path.is_symlink():
            logs[name] = b""
            continue
        regular(path)
        if archived_excerpts is not None and name in archived_excerpts:
            logs[name] = check_excerpt(name, bounded(path), archived_excerpts[name], legacy)
            continue
        if archived_excerpts is not None:
            require(path.stat().st_size <= LOG_LIMIT, f"{name}: unindexed log excerpt")
        logs[name], entry, records = scan_log(path, name, successful=True, legacy=legacy)
        if entry is not None:
            require(archived_excerpts is None, f"{name}: unindexed log excerpt")
            excerpts[name] = entry
            logs[name] = checked_log_records(name, records, legacy)
    return logs, excerpts if archived_excerpts is None else archived_excerpts


@cache
def pinned_source(repo):
    template = git_blob(repo, MANIFEST)
    return parse_json(template), {
        "commit": HEAD, "archive_sha256": archive_sha(repo),
        "template_sha256": sha_bytes(template), "sample_sha256": sha_bytes(git_blob(repo, SAMPLE)),
    }


def log_json(log, prefix, label):
    matches = [line[len(prefix):] for line in log.splitlines() if line.startswith(prefix)]
    require(len(matches) == 1, f"{label}: expected one {prefix!r} record")
    return parse_json(matches[0])


def check_toolchain(receipt, repo, summary, work, fixed, logs, legacy):
    host = load(receipt / "setup/host.json")
    require(set(host) == {"manifest_sha256", "sdk", "uname", "os", "xcode", "llvm_config", "bottle"}
            and host["sdk"] == summary["sdk"] and host["uname"].startswith("Darwin ")
            and host["uname"].endswith(" arm64")
            and host["manifest_sha256"] == summary["fixed_manifest_sha256"] == sha(receipt / FIXED),
            "host, SDK or fixed manifest digest")
    closure = git_blob(repo, f"{RECIPE}/macos-formula-closure.json")
    require((receipt / "setup/fixed-runtime-formula-closure.json").read_bytes() == closure, "fixed formula closure bytes")
    formulae = parse_json(closure)["formulae"]
    same(load(receipt / "setup/brew-dependency-scope.json"), {
        "runtime_formula_closure_verified": True, "build_test_formula_closure_verified": False,
        "frozen_closure_sha256": sha_bytes(closure), "checked_formulae": sorted(formulae),
        "boundary": "Runtime dependency edges recursively traversed and pinned; no runtime metadata auto-acceptance or install fallback.",
    }, "formula closure scope")
    llvm = parse_json(git_blob(repo, f"{UPSTREAM}/macos/brew-llvm.json"))["formulae"][0]
    same(host["bottle"], llvm["bottle"]["stable"]["files"]["arm64_sequoia"], "fixed host LLVM bottle")
    lld = parse_json(git_blob(repo, f"{RECIPE}/macos-lld-source.json"))
    cell = PurePosixPath(host["bottle"]["cellar"])
    llvm_root = cell / "llvm/23.1.7_1"
    lld_root = cell / "lld/23.1.7"
    require(host["llvm_config"].split()[0] == f"-I{llvm_root}/include", "llvm-config include path")
    tools = {row["role"]: row for row in fixed["files"] if row["role"] != "dependency"}
    linker = load(receipt / "setup/linker-identity.json")
    same(linker, {
        "path": str(lld_root / "bin/ld64.lld"), "resolved_path": str(lld_root / "bin/lld"),
        "sha256": tools["linker"]["sha256"], "version": "Homebrew LLD 23.1.7", "source": lld,
    }, "fixed LLD path, digest or bottle source")
    require(linker["path"] == tools["linker"]["path"], "LLD manifest path")
    frozen = parse_json(git_blob(repo, f"{RECIPE}/manifest-history/macos-before-fix3.json"))
    require(all(tools[row["role"]] == row for row in frozen["files"] if row["role"] != "plugin"),
            "fixed LLVM tool or SDK configuration material")
    expected_deps = {
        str(llvm_root / name) for name in ("lib/libLLVM.23.1.dylib", "lib/libclang-cpp.23.1.dylib")
    } | {
        str(lld_root / f"lib/liblld{name}.23.1.dylib")
        for name in ("ELF", "MachO", "MinGW", "Wasm", "COFF", "Common")
    } | {
        str(cell / "z3/5.5.0/lib/libz3.5.5.0.0.dylib"), str(cell / "zstd/1.6.0/lib/libzstd.1.6.0.dylib")
    }
    require({row["path"] for row in fixed["files"] if row["role"] == "dependency"} == expected_deps,
            "fixed Homebrew dependency paths")
    require(tools["plugin"]["path"] in {str(work / "prepare-work/plugin-build" / name)
                                        for name in ("Obfuscator.dylib", "Obfuscator.so")}, "fixed plugin path")
    same(tools["formula-closure"], {
        "role": "formula-closure", "path": str(work.parent / "receipt/setup/fixed-runtime-formula-closure.json"),
        "sha256": sha_bytes(closure),
    }, "fixed formula closure material")
    same(load(receipt / "setup/source-identity.json"),
         parse_json(git_blob(repo, f"{RECIPE}/source-identity.json")), "fixed observer source identity")

    versions = logs["setup/tools.txt"].decode().splitlines()
    host_lines = ["Darwin/arm64", *host["os"].splitlines(), *host["xcode"].splitlines(), host["sdk"]]
    require(versions[:len(host_lines)] == host_lines, "prepared host and SDK versions")
    rustc, cargo, bun, python = versions[len(host_lines):-3], *versions[-3:]
    require(rustc and rustc[0] == RUSTC_VERSION and cargo.startswith("cargo 1.96.0 ")
            and bun == "bun 1.4.5" and re.fullmatch(r"Python 3\.\d+\.\d+", python),
            "prepared rustc, Cargo, Bun or Python version")
    if legacy:
        require(rustc == [RUSTC_VERSION], "archived rustc version")
    else:
        fields = dict(line.split(": ", 1) for line in rustc[1:])
        require(len(rustc) == 7 and set(fields) == {"binary", "commit-hash", "commit-date", "host", "release", "LLVM version"}
                and fields["commit-hash"] == RUSTC_COMMIT
                and fields["commit-date"] == "2026-05-25" and fields["binary"] == "rustc"
                and fields["host"] == "aarch64-apple-darwin" and fields["release"] == "1.96.0"
                and re.fullmatch(r"\d+\.\d+\.\d+", fields["LLVM version"]), "prepared rustc full commit or host")
    return tools, rustc


def check_build_logs(logs, work, summary, rustc, legacy):
    for name, package, profile in (("core", "xiao-driver", "dev"), ("runtime", "xiao-runtime", "release")):
        log = COLOR.sub(b"", logs[f"setup/{name}-build.log"])
        path = str(work / "source/core/rust/crates" / package).encode()
        required = rb"^ +Compiling " + package.encode() + rb" v[^\s]+ \(" + re.escape(path) + rb"\)$"
        compiled = re.search(required, log, re.M)
        completed = list(re.finditer(rb"^[ \t]*" + CARGO_FINISH, log, re.M))
        require(compiled is not None and len(completed) == 1 and completed[0]["profile"] == profile.encode()
                and compiled.end() <= completed[0].start()
                and re.search(rb"^ *error(?:\[|:)", log, re.M) is None, f"{name} Cargo source or completion")
        if name == "core" and not legacy:
            record = log_json(log, CORE_BUILD_PREFIX.encode(), "core build log")
            require(log.index(CORE_BUILD_PREFIX.encode()) >= completed[0].end(), "core record before Cargo completion")
            same(record, {"source_commit": HEAD, "core": summary["core"], "rustc_verbose": "\n".join(rustc) + "\n"},
                 "core build digest, size, candidate or rustc mismatch")
    bun = logs["setup/bun-install.log"]
    require(bun.startswith(b"bun install v1.4.5 ") and re.search(rb"^\d+ packages? installed \[", bun, re.M),
            "locked Bun installation log")


def check_startup(logs, sdk, fixed):
    record = log_json(logs["setup/prepare.log"], b"SDK startup object probe: ", "prepare SDK")
    require(set(record) == {"sdk", "probes", "link_inputs_before", "link_inputs_after"}
            and record["sdk"] == str(sdk) and len(record["probes"]) == 3, "SDK startup probe fields")
    found = {"link_inputs_before": [], "link_inputs_after": []}
    digests = {}
    for row, (name, placement) in zip(record["probes"], (
        ("crt1.o", "link_inputs_before"), ("crti.o", "link_inputs_before"), ("crtn.o", "link_inputs_after"),
    ), strict=True):
        path = str(sdk / "usr/lib" / name)
        require(set(row) == {"path", "placement", "exists", "sha256"} and row["path"] == path
                and row["placement"] == placement and type(row["exists"]) is bool
                and (is_sha(row["sha256"]) if row["exists"] else row["sha256"] is None),
                "SDK startup probe entry")
        if row["exists"]:
            found[placement].append(path)
            digests[name] = row["sha256"]
    for key, paths in found.items():
        require(record[key] == fixed[key] == paths, "SDK startup placement mismatch")
    return digests


def check_inputs(receipt, repo, summary, work, logs, legacy):
    source = load(receipt / "setup/source.json")
    template, expected_source = pinned_source(repo)
    same(source, expected_source, "pinned Git archive or source digest")
    fixed, candidate = load(receipt / FIXED), load(receipt / CANDIDATE)
    sdk = PurePosixPath(summary["sdk"])
    check_manifests(template, fixed, candidate, work / "fixture", sdk)
    manifest_bytes = (receipt / CANDIDATE).read_bytes()
    require(manifest_bytes == json_bytes(candidate), "candidate manifest encoding")
    core = summary["core"]
    if legacy:
        same(core, LEGACY_CORE, "archived core and candidate digest")
    else:
        require(set(core) == {"sha256", "bytes", "format", "embedded_manifest_sha256"}
                and type(core["bytes"]) is int and core["bytes"] >= 32 + len(manifest_bytes)
                and core["format"] == "Mach-O arm64" and is_sha(core["sha256"]), "core format or size")
    require(core["embedded_manifest_sha256"] == sha_bytes(manifest_bytes), "candidate core embedded manifest digest")
    tools, rustc = check_toolchain(receipt, repo, summary, work, fixed, logs, legacy)
    check_build_logs(logs, work, summary, rustc, legacy)
    startup = check_startup(logs, sdk, fixed)

    cli = work / "cli"
    same(summary["overrides"], {
        **{key: tools[role]["path"] for role, key in TOOL_OVERRIDES.items()},
        "XIAO_CORE_PATH": str(work / "target/debug/xiao-core"),
        "XIAO_RUNTIME_LIBRARY": str(work / "target/release/libxiao_runtime.a"),
        "XIAO_STDLIB_ROOT": str(work / "source/stdlib"), "XIAO_HOME": str(cli / "home"),
        "XIAO_GLOBAL_CONFIG": str(cli / "home/config.xiao"), "TMPDIR": str(cli / "tmp"),
    }, "CLI overrides must select the isolated core and pinned material")
    bun = summary["argv"][0]
    require(is_absolute_path(bun) and PurePosixPath(bun).name == "bun", "Bun executable path")
    preload = []
    if not legacy:
        require(summary["request_preload_sha256"] == sha(HERE / "request-id.ts"), "Bun request preload digest")
        preload = ["--preload", str(work / "source" / PRELOAD)]
    same(summary["argv"], [bun, *preload, str(work / "source/cli/ts/src/main.ts"), "build",
                           str(cli / "sub-iterator.xiao"), "-o", str(cli / "sub-iterator"), *CLI_FLAGS],
         "expected the actual Bun CLI build")
    return source, candidate, startup


def check_sdk(link, manifest, startup, runtime, legacy):
    roots = link["sdk_crt_search_inputs"]
    require(isinstance(roots, list) and len(roots) == len(manifest["link_directories"]) == 2
            and roots[0] == {"files": []} and set(roots[1]) == {"files"}, "SDK inventory roots")
    files = roots[1]["files"]
    require(isinstance(files, list) and 0 < len(files) <= MAX_ENTRIES, "SDK inventory file count")
    if legacy:
        require(len(files) == 1030, "archived SDK inventory must contain 1030 files")
    inventory = {}
    for item in files:
        require(isinstance(item, dict) and set(item) == {"name", "sha256"} and is_sha(item["sha256"]),
                "invalid SDK inventory file record")
        name = item["name"]
        require(isinstance(name, str) and "\\" not in name and not any(ord(char) < 32 for char in name)
                and all(part not in ("", ".", "..") for part in name.split("/")) and name.count("/") <= MAX_DEPTH
                and name not in inventory,
                f"invalid or duplicate SDK inventory name: {name!r}")
        inventory[name] = item["sha256"]
    require(list(inventory) == sorted(inventory, key=lambda name: name.split("/")), "SDK inventory order")
    require(not any(parent.as_posix() in inventory for name in inventory for parent in PurePosixPath(name).parents),
            "SDK inventory file also used as a directory")
    require(all(inventory.get(name) == digest for name, digest in startup.items()), "SDK startup digest mismatch")

    def material(digest, residual=None):
        require(is_sha(digest), "missing SDK or Runtime link input digest")
        return {"sha256": digest, "references": [], "residual": residual}

    expected = {
        "sdk_crt_search_inputs": roots, "components": ["containers", "rc", "value", "weak"],
        "archives": [material(runtime)],
        "native": [{"argument": f"-l{name}", "input": material(inventory.get(f"lib{name}.tbd"),
                    "TAPI install-name system dylib not hashed; relies on OS and trusted local assumption")}
                   for name in NATIVE_LIBRARIES],
    }
    for side in ("before", "after"):
        expected[side] = [material(startup.get(PurePosixPath(path).name)) for path in manifest[f"link_inputs_{side}"]]
    same(link, expected, "Runtime, native or startup identity")


def baseline_state(receipt, summary, source, manifest, startup, legacy):
    payload = (receipt / "identity.json").read_bytes()
    key, identity = sha_bytes(payload), parse_json(payload)
    fields = {
        "domain": DOMAIN, "target": TARGET, "pipeline": PIPELINE, "rustc_version": RUSTC_VERSION,
        "config": {"passes": ["sub"], "schema_version": 1, "seed": "1"},
        "optimization": 0, "budget_policy": POLICY, "parameters_version": 1,
        "core_sha256": summary["core"]["sha256"], "source_sha256": source["sample_sha256"],
    }
    same({name: identity[name] for name in fields}, fields, "EXE identity target, compiler or build inputs")
    for name in ("source_ir_sha256", "final_ir_sha256", "startup_sha256"):
        require(is_sha(identity[name]), f"EXE identity {name}")
    manifest_keys = ("manifest_variant", "parameters_version", "llvm", "host", "source_commit",
                     "source_tree", "source_manifest_sha256", "patches", "applied_content_tree_sha256", "abi")
    same(identity["tools"], {
        **{name: manifest[name] for name in manifest_keys}, "budget": POLICY,
        "environment_assumption": "23b-trusted-local-r3-accepted-v1",
        "path_protection": "best-effort-not-immutable-execution-proof",
        "files": [{"role": row["role"], "sha256": row["sha256"],
                   "path_protection": "proof-unavailable-or-writable-trusted-local-assumption"}
                  for row in manifest["files"]],
    }, "EXE identity compiler tools and fixed materials")
    check_sdk(identity["runtime_link_inputs"], manifest, startup, summary["runtime_sha256"], legacy)

    success_path = receipt / "success.json"
    success = load(success_path)
    require(is_sha(success["exe_sha256"]), "success EXE digest")
    same(success, {"domain": DOMAIN, "success": True, "key": key, "identity": identity,
                   "exe_sha256": success["exe_sha256"], "map_sha256": None}, "success record and identity")
    cache_path = f"{DOMAIN}/{key}"
    return {"exe_sha256": success["exe_sha256"], "identity_sha256": key, "residue": [],
            "cache_dirs": [DOMAIN, cache_path], "cache_files": {
                f"{cache_path}/success.json": sha(success_path), f"{cache_path}/artifact": success["exe_sha256"],
            }}


def check_snapshot(snapshot, baseline, success_bytes, identity_bytes, case, has_inode):
    exe, cache = snapshot["exe"], snapshot["cache_metadata"]
    same({k: v for k, v in snapshot.items() if k not in ("exe", "cache_metadata")}, baseline,
         f"{case}: EXE, identity, cache or staging changed")
    require(set(cache) == {".", *baseline["cache_dirs"], *baseline["cache_files"]}, f"{case}: cache metadata paths")
    for name, info in [(None, exe), *cache.items()]:
        is_file = name is None or name in baseline["cache_files"]
        timestamps = ("inode", "ctime_ns", "mtime_ns") if has_inode else ("mtime_ns",)
        fields = {"type", *timestamps}
        require(isinstance(info, dict) and set(info) == (fields | {"bytes"} if is_file else fields)
                and info["type"] == ("file" if is_file else "directory")
                and all(type(info[key]) is int and info[key] > 0 for key in timestamps),
                f"{case}: invalid node type, inode or timestamps: {name}")
        if is_file:
            require(type(info["bytes"]) is int and info["bytes"] > 0, f"{case}: invalid file size")
    for name in baseline["cache_files"]:
        size = success_bytes if name.endswith("/success.json") else exe["bytes"]
        require(cache[name]["bytes"] == size, f"{case}: cache file size")
    require(exe["bytes"] >= 32 + len(b"XIAO-OBF-V1\0") + 8 + identity_bytes + 64,
            f"{case}: Mach-O output size")


def check_response(raw, row, stage, request, baseline):
    require(raw.endswith(b"\n") and raw.count(b"\n") == 1, "CLI response must be one JSON line")
    response = parse_json(raw)
    common = {"request_id": request, "report": None}
    case = row["case"]
    if stage is None:
        require(type(row["exit"]) is int and row["exit"] == 0, f"{case}: CLI exit")
        value = response["value"]["value"]
        require(isinstance(value, str), f"{case}: obfuscation value")
        same(response, common | {
            "type": "result", "operation": "build", "exit_code": 0, "exit_name": "success",
            "diagnostics": [], "events": [], "metrics": None, "artifact": None,
            "value": {"kind": "obfuscation", "value": value},
        }, f"{case}: CLI request ID or result structure")
        same(parse_json(value), {
            "cache_hit": case == "baseline-hit", "domain": DOMAIN, "pipeline": PIPELINE, "parameters_version": 1,
            "identity_sha256": baseline["identity_sha256"], "passes": ["sub"], "published": True,
        }, f"{case}: obfuscation publication")
    else:
        require(type(row["exit"]) is int and row["exit"] == 2 and row["seconds"] < 300,
                f"{case}: CLI exit or product deadline")
        message = "混淆构建失败；本次未报告发布成功"
        same(response, common | {
            "type": "error", "exit_code": 2,
            "error": {"code": EXPECTED_CODE, "phase": stage, "message_id": "x11.driver.native_build",
                      "message": message, "text": message, "next_step": None, "details": {}},
        }, f"{case}: CLI request ID or rejection structure")


def check_cases(receipt, summary, baseline, logs, schema):
    rows = summary["records"]
    require([row["case"] for row in rows] == list(CASES), "missing or duplicate case")
    legacy = schema is None
    # Both published schema 2 layouts exist. Infer which one the first
    # published snapshot uses, and require that layout throughout the receipt.
    has_inode = schema == SCHEMA or (
        schema == MTIME_SCHEMA and "inode" in rows[0]["after"]["exe"]
    )
    previous = EMPTY if legacy else EMPTY | {"exe": None, "cache_metadata": {}}
    success_bytes = (receipt / "success.json").stat().st_size
    identity_bytes = (receipt / "identity.json").stat().st_size
    progress = []
    for row in rows:
        case = row["case"]
        stage = CASES[case]
        expected_fields = {"case", "fixture", "fixture_seconds", "before", "after", "fixture_empty_after",
                           "exit", "timed_out", "seconds", "rss_samples", "rss_peak_bytes", "run_exit"}
        require(set(row) == (expected_fields if legacy else expected_fields | {"request_id"}), f"{case}: case fields")
        prefix = receipt / "cases" / case
        expected = {
            "inventory-entries": (MAX_ENTRIES + 1, 0, 0, 0),
            "inventory-depth": (0, MAX_DEPTH + 1, MAX_DEPTH + 1, 0),
            "inventory-bytes": (1, 0, 0, MAX_BYTES + 1),
        }.get(case, (0, 0, 0, 0))
        fixture = row["fixture"]
        same(fixture, dict(zip(("files", "directories", "depth", "logical_bytes"), expected))
             | {"allocated_bytes": fixture["allocated_bytes"]}, f"{case}: fixture dimensions")
        require(type(fixture["allocated_bytes"]) is int and 0 <= fixture["allocated_bytes"] < FILE_LIMIT
                and type(row["fixture_seconds"]) in (int, float) and row["fixture_seconds"] >= 0
                and row["fixture_empty_after"] is True, f"{case}: sparse allocation, fixture timing or cleanup")
        same(row["before"], previous, f"{case}: prior state")
        if legacy:
            same(row["after"], baseline, f"{case}: EXE, identity, cache or staging changed")
        else:
            check_snapshot(row["after"], baseline, success_bytes, identity_bytes, case, has_inode)
            if stage is not None:
                same(row["after"], row["before"], f"{case}: rejection changed EXE/cache metadata")
            elif case == "baseline-hit":
                same(row["after"]["cache_metadata"], row["before"]["cache_metadata"], "cache hit changed cache metadata")
                before, after = row["before"]["exe"], row["after"]["exe"]
                replaced = (after["inode"] != before["inode"] if has_inode
                            else after["mtime_ns"] > before["mtime_ns"])
                require(after["bytes"] == before["bytes"] and replaced,
                        "cache hit did not republish EXE")
        previous = row["after"]

        require(row["timed_out"] is False and type(row["seconds"]) in (int, float)
                and 0 < row["seconds"] <= CLI_TIMEOUT, f"{case}: CLI timing")
        samples = load(prefix.with_suffix(".rss.json"))
        require(isinstance(samples, list) and samples
                and all(type(rss) is int and rss > 0 and rss % 1024 == 0 for rss in samples)
                and type(row["rss_samples"]) is int and row["rss_samples"] == len(samples) <= 1 + row["seconds"] / RSS_INTERVAL
                and type(row["rss_peak_bytes"]) is int and row["rss_peak_bytes"] == max(samples),
                f"{case}: RSS samples or peak")
        require(type(row["run_exit"]) is int and row["run_exit"] == 0
                and prefix.with_suffix(".run.stdout.log").read_bytes() == b"1\n"
                and prefix.with_suffix(".run.stderr.log").read_bytes() == b"", f"{case}: EXE run streams or exit")
        require(prefix.with_suffix(".stderr.log").read_bytes() == b"", f"{case}: nonempty CLI stderr")
        request = LEGACY_REQUEST_IDS[case] if legacy else request_id(summary["work"], case)
        if not legacy:
            require(row["request_id"] == request, f"{case}: recorded request ID")
        check_response(prefix.with_suffix(".stdout.log").read_bytes(), row, stage, request, baseline)
        progress.append(f"{case} {row['exit']} {row['seconds']} {row['rss_peak_bytes']}"
                        + ("" if legacy else f" {request}"))
    require(logs["probe.log"] == ("\n".join(progress) + "\n").encode(), "probe.log contradicts case records")


def verify(receipt, repo, *, archived_excerpts=None):
    require(receipt.is_dir() and not receipt.is_symlink(), "receipt must be a directory")
    for name in DATA:
        bounded(receipt / name)
    summary = load(receipt / "summary.json")
    fields = {"batch", "complete", "system", "arch", "work", "sdk", "argv", "overrides", "core",
              "runtime_sha256", "fixed_manifest_sha256", "rss", "records"}
    schema = summary.get("schema_version")
    legacy = "schema_version" not in summary
    if legacy:
        require(set(summary) == fields and summary["work"] == LEGACY_WORK, "archived summary or run path")
    else:
        require(set(summary) == fields | {"schema_version", "request_preload_sha256"}
                and type(schema) is int and schema in (MTIME_SCHEMA, SCHEMA),
                "capture summary schema")
    require(summary["batch"] == BATCH and summary["complete"] is True
            and (summary["system"], summary["arch"]) == ("Darwin", "arm64"), "macOS arm64 probe incomplete")
    same(summary["rss"], {"source": "/bin/ps pid,ppid,rss", "sleep_seconds": RSS_INTERVAL,
                          "lower_bound": True}, "RSS sampling contract")
    require(is_absolute_path(summary["work"]), "isolated work path")
    work = PurePosixPath(summary["work"])
    require(work.name == "work" and work.parent.name.startswith("23c-r8-macos-"), "isolated work path")
    same(load(receipt / "cleanup.json"), {"work": str(work), "removed": True}, "runner work cleanup")
    logs, excerpts = read_logs(receipt, archived_excerpts, legacy)
    source, manifest, startup = check_inputs(receipt, repo, summary, work, logs, legacy)
    baseline = baseline_state(receipt, summary, source, manifest, startup, legacy)
    check_cases(receipt, summary, baseline, logs, schema)
    result = {"batch": BATCH, "source_commit": HEAD, "complete": True, "cases": list(CASES),
              "identity_sha256": baseline["identity_sha256"], "exe_sha256": baseline["exe_sha256"]}
    if excerpts:
        result["log_excerpts"] = excerpts
    recorded = receipt / "verification.json"
    if recorded.exists() or recorded.is_symlink():
        same(parse_json(bounded(recorded)), result, "CI verification receipt")
    if archived_excerpts is not None or logs["verify.log"] or recorded.exists():
        same(parse_json(logs["verify.log"]), result, "verify.log contradicts verification result")
    return result


def verify_archive(receipt, repo, trusted_index=None):
    ci, index_digest = check_artifact(receipt)
    if trusted_index is None:
        same(ci, ARCHIVE_RUN, "trusted CI run or excerpt ledger")
        require(index_digest == ARCHIVE_INDEX_SHA256, "trusted archive index digest")
    else:
        require(is_sha(trusted_index) and index_digest == trusted_index, "trusted archive index digest")
        require(ci["run_id"] != ARCHIVE_RUN["run_id"] and ci["sha"] != ARCHIVE_RUN["sha"]
                and re.fullmatch(r"[1-9][0-9]*", ci["run_id"]) and re.fullmatch(r"[1-9][0-9]*", ci["run_attempt"])
                and re.fullmatch(r"[0-9a-f]{40}", ci["sha"]) and ci["sha"] != "0" * 40
                and ci["event"] in ("workflow_dispatch", "push"),
                "new CI run context")
        ref = ci["ref"]
        branch = ref.removeprefix("refs/heads/") if isinstance(ref, str) else ""
        require(isinstance(ref, str) and ref.startswith("refs/heads/")
                and branch not in ("", "HEAD") and not branch.startswith("-")
                and "\0" not in ref and subprocess.run(["git", "check-ref-format", ref], cwd=repo, timeout=30,
                                                        capture_output=True).returncode == 0, "invalid CI branch ref")
        summary = load(receipt / "summary.json")
        require(summary.get("schema_version") in (MTIME_SCHEMA, SCHEMA)
                and re.fullmatch(rf"23c-r8-macos-{ci['run_id']}-{ci['run_attempt']}\.[A-Za-z0-9]+",
                                 PurePosixPath(summary["work"]).parent.name), "capture schema or CI run path")
    return verify(receipt, repo, archived_excerpts=ci["log_excerpts"])


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, required=True)
    parser.add_argument("--repo", type=Path, default=HERE.parents[5])
    parser.add_argument("--raw", action="store_true", help="verify the runner receipt before packaging")
    parser.add_argument("--trusted-index-sha256", help="independently verified index digest for a new CI artifact")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    if args.raw:
        require(args.trusted_index_sha256 is None, "--trusted-index-sha256 requires an archive")
        result = verify(args.receipt, args.repo.resolve())
    else:
        result = verify_archive(args.receipt, args.repo.resolve(), args.trusted_index_sha256)
    if args.output is not None:
        write(args.output, result)
    sys.stdout.buffer.write((json.dumps(result) + "\n").encode("utf-8"))


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, TypeError, IndexError, AttributeError, subprocess.SubprocessError) as error:
        sys.exit(f"verify-macos-r8: {error}")
