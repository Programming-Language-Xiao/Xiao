"""Verify R8 CLI receipts offline and check the live fixed inventory on WSL."""

import argparse
from collections import Counter
from decimal import Decimal
import gzip
import hashlib
from itertools import pairwise
import json
import platform
from pathlib import Path, PurePosixPath
import re
import runpy
import subprocess
import sys
from typing import NamedTuple

sys.dont_write_bytecode = True

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
OLD = HERE.parent / "r8-inventory"
PROBE = runpy.run_path(str(HERE / "probe.py"))
HEAD, MANIFEST, SOURCE, CLI, BUN, RUSTC = (
    PROBE[key] for key in ("HEAD", "MANIFEST", "SOURCE", "CLI", "BUN", "RUSTC")
)
RUNTIME = PROBE["RUNTIME"].as_posix()
ARCHIVED_RECEIPT = "c9aa38fdfcb667c0741a1eaf813b6ed7dfe59993"
FIXED_ROOTS = ["/usr/lib/x86_64-linux-gnu", "/usr/lib/gcc/x86_64-linux-gnu/15"]
ARCHIVED_CHECKOUT = "/mnt/d/project/Xiao/Xiao"
ARCHIVED_TRACER = "/root/xiao-r8-admit-strace-93x/usr/bin/strace"
LOADER = "/lib64/ld-linux-x86-64.so.2"

DOMAIN = "xiao.obfuscation.v1"
BYTES = 2**31
CAP = 2**20
LIMIT = 65_536
OK = (0, None, None)
OVER = (2, "X11-CLI-OBF-007", "identity-resource-budget")
MISSING = (2, "X11-CLI-OBF-003", "unresolved-or-ambiguous-link-library")
EXPECTED = {
    "roots-64": OK,
    "roots-64-hit": OK,
    "bytes-over": OVER,
    "entries-20000": OK,
    "depth-16": OK,
    "bytes-exact": OK,
    "lookups-all-missing": MISSING,
    "lookups-65536": OK,
    "lookups-over": OVER,
    "roots-65": OVER,
}
TRACES = {
    "bytes-over": ("bytes", 2),
    "bytes-exact": ("bytes", 1),
    "lookups-all-missing": ("lookup", 1),
    "lookups-65536": ("lookup", 7),
    "lookups-over": ("lookup", 4),
    "roots-65": ("roots", 1),
}
PROBE_FILES = ("summary.json", "baseline-miss.identity.json", "verify.py")
ORDINARY_LIBS = ("gcc_s", "util", "rt", "pthread", "m", "dl", "c")
EMPTY = hashlib.sha256(b"").hexdigest()
EMPTY_AR = hashlib.sha256(PROBE["ARCHIVE"]).hexdigest()
EMPTY_AR_BYTES = len(PROBE["ARCHIVE"])

# Linux UAPI masks from linux/stat.h, including the names strace uses for groups.
STATX_FLAGS = {
    "STATX_TYPE": 0x00001,
    "STATX_MODE": 0x00002,
    "STATX_NLINK": 0x00004,
    "STATX_UID": 0x00008,
    "STATX_GID": 0x00010,
    "STATX_ATIME": 0x00020,
    "STATX_MTIME": 0x00040,
    "STATX_CTIME": 0x00080,
    "STATX_INO": 0x00100,
    "STATX_SIZE": 0x00200,
    "STATX_BLOCKS": 0x00400,
    "STATX_BASIC_STATS": 0x007FF,
    "STATX_BTIME": 0x00800,
    "STATX_ALL": 0x00FFF,
    "STATX_MNT_ID": 0x01000,
    "STATX_DIOALIGN": 0x02000,
    "STATX_MNT_ID_UNIQUE": 0x04000,
    "STATX_SUBVOL": 0x08000,
    "STATX_WRITE_ATOMIC": 0x10000,
    "STATX_DIO_READ_ALIGN": 0x20000,
}
TRACE_TIMESTAMP = r"[0-9]+\.[0-9]{6}"


class SparseRead(NamedTuple):
    line: int
    started: Decimal
    completed: Decimal
    requested: int
    returned: int


def require(condition, message):
    if not condition:
        raise ValueError(message)


def frozen_git(*args):
    return subprocess.check_output(["git", "-C", REPO, *args], timeout=180)


def archived(name):
    return frozen_git("show", f"{ARCHIVED_RECEIPT}:{HERE.relative_to(REPO).as_posix()}/{name}")


def digest(value):
    return hashlib.sha256(value).hexdigest()


def sha256(path):
    with path.open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def lf(data):
    return data.replace(b"\r\n", b"\n")


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode()


def load(path):
    return json.loads(path.read_bytes())


def raw(path):
    data = path.read_bytes()
    return gzip.decompress(data) if path.suffix == ".gz" else data


def sha_zeros(n):
    h = hashlib.sha256()
    block = bytes(CAP)
    whole, tail = divmod(n, CAP)
    for _ in range(whole):
        h.update(block)
    h.update(block[:tail])
    return h.hexdigest()


def check_fixed(receipt, summary):
    archive = frozen_git("-c", "core.autocrlf=false", "-c", "core.eol=lf", "archive",
                         "--format=tar", HEAD, "--", ".cargo/config.toml", "core/rust", "stdlib")
    require(digest(archive) == summary["archive_sha256"], "source archive SHA-256 mismatch")
    manifest_bytes = frozen_git("show", f"{HEAD}:{MANIFEST}")
    manifest = json.loads(manifest_bytes)
    assert lf((REPO / MANIFEST).read_bytes()) == manifest_bytes
    require(manifest["llvm"] == "23.1.7" and manifest["link_directories"] == FIXED_ROOTS,
            "fixed manifest LLVM version or search roots mismatch")
    assert summary["fixed_manifest_sha256"] == digest(manifest_bytes)
    assert summary["materials_sha256"] == {v["path"]: v["sha256"] for v in manifest["files"]}
    assert list(summary["prior_evidence"]) == list(PROBE_FILES)
    for name in PROBE_FILES:
        data = lf((OLD / name).read_bytes())
        pinned = lf(frozen_git("show", f"{HEAD}:{OLD.relative_to(REPO).as_posix()}/{name}"))
        assert data == pinned and digest(data) == summary["prior_evidence"][name], name
    prior, old_identity, _ = runpy.run_path(str(OLD / "verify.py"))["check_receipt"](OLD)
    for key in ("runtime_path", "runtime_sha256", "source_sha256", "materials_sha256"):
        assert summary[key] == prior[key], key
    assert summary["source"] == SOURCE
    assert digest(frozen_git("show", f"{HEAD}:{SOURCE}")) == summary["source_sha256"]
    assert digest((REPO / SOURCE).read_bytes()) == summary["source_sha256"]
    assert summary["fixed_materials_unchanged"] is True

    # The archived metadata binds directory names, skipped aliases, canonical
    # targets and sizes even when the Linux filesystem is unavailable.
    metadata_path = receipt / "fixed-inventory.json"
    metadata = metadata_path.read_bytes()
    require(metadata == archived(metadata_path.name),
            "fixed inventory differs from the archived paths, entries or sizes")
    inventory = json.loads(metadata)
    fixed = inventory["roots"]
    old_link = old_identity["runtime_link_inputs"]
    require([r["root"] for r in fixed] == FIXED_ROOTS, "fixed inventory roots mismatch")
    assert [len(r["files"]) for r in fixed] == [2328, 226]
    charged = 0
    byte_count = 0
    for r, old_root in zip(fixed, old_link["sdk_crt_search_inputs"][-2:], strict=True):
        assert {item[0] for item in r["files"]} == {item["name"] for item in old_root["files"]}
        paths = [*(item[0] for item in r["files"]), *r["directories"], *r["skipped_aliases"]]
        assert len(paths) == len(set(paths))
        assert all(not PurePosixPath(name).is_absolute() and
                   ".." not in PurePosixPath(name).parts for name in paths)
        assert all(type(size) is int and size >= 0 for _, _, size in r["files"])
        charged += len(paths)
        byte_count += sum(item[2] for item in r["files"])
    assert summary["fixed_inventory"] == {"nodes": charged, "bytes": byte_count, "files": [2328, 226]}
    for name, text in inventory["scripts"].items():
        original, = (item for item in old_link["native"] if item["argument"] == f"-l{name}")
        assert digest(text.encode()) == original["input"]["sha256"]
    assert set(inventory["scripts"]) == {"gcc_s", "m", "c"}
    identity_bytes = archived("roots-64.identity.json")
    expected_fixed = json.loads(identity_bytes)["runtime_link_inputs"]["sdk_crt_search_inputs"][1:3]
    for record, identity_root in zip(fixed, expected_fixed, strict=True):
        traversal_names = sorted((item[0] for item in record["files"]),
                                 key=lambda name: PurePosixPath(name).parts)
        require([item["name"] for item in identity_root["files"]] == traversal_names,
                f"fixed inventory traversal order mismatch: {record['root']}")

    return manifest, fixed, old_identity, expected_fixed


def check_live_inventory(fixed, expected_fixed, summary):
    if platform.system() != "Linux" or "microsoft" not in platform.release().lower():
        return {"status": "not_run", "reason": "requires WSL Linux x86_64 fixed roots"}
    require(platform.machine() == "x86_64", "fixed roots require WSL Linux x86_64")
    for path, expected in summary["materials_sha256"].items():
        require(sha256(Path(path)) == expected, f"fixed material SHA-256 mismatch: {path}")
    require(sha256(Path(RUNTIME)) == summary["runtime_sha256"], "fixed Runtime SHA-256 mismatch")
    stats = dict(roots=len(FIXED_ROOTS), files_hashed=0, directories=0, skipped_aliases=0, bytes=0)
    for root, recorded, identity_root in zip(FIXED_ROOTS, fixed, expected_fixed, strict=True):
        actual = PROBE["inventory"](Path(root))
        require(actual == recorded, f"fixed root metadata or entries changed: {root}")
        stats["directories"] += len(actual["directories"])
        stats["skipped_aliases"] += len(actual["skipped_aliases"])
        expected_hashes = {item["name"]: item["sha256"] for item in identity_root["files"]}
        for relative, resolved, size in actual["files"]:
            path = Path(root) / relative
            require(str(path.resolve(strict=True)) == resolved and path.stat().st_size == size,
                    f"fixed file path or size changed: {path}")
            require(sha256(path) == expected_hashes[relative], f"fixed file SHA-256 mismatch: {path}")
            stats["files_hashed"] += 1
            stats["bytes"] += size
    nodes = stats["files_hashed"] + stats["directories"] + stats["skipped_aliases"]
    return {"status": "ok", **stats, "nodes": nodes}


def check_candidates(receipt, summary, manifest):
    root = PurePosixPath(summary["work_root"])
    require(root.parent == PurePosixPath("/root") and root.name.startswith("xiao-r8-admit-"),
            "invalid probe work root")
    fixtures = [str(root / f"fixture-{i:02}") for i in range(63)]
    dirs = [fixtures[0], *FIXED_ROOTS, *fixtures[1:62]]
    assert set(summary["candidates"]) == {"64", "65"}
    for profile, roots in (("64", dirs), ("65", [*dirs, fixtures[62]])):
        c = summary["candidates"][profile]
        assert c["manifest"] == f"linux-{profile}.json" and c["log"] == f"cargo-{profile}.log"
        manifest_path = receipt / c["manifest"]
        require(sha256(manifest_path) == c["manifest_sha256"], f"candidate {profile} manifest SHA-256 mismatch")
        require(load(manifest_path) == dict(manifest, link_directories=roots),
                f"candidate {profile} manifest differs from the expected fixed roots or fields")
        assert len(set(roots)) == len(roots) == int(profile)
        assert c["core_path"] == str(root / f"core-{profile}")
        assert c["exit"] == 0 and c["elapsed_seconds"] > 0
        assert c["cwd"] == str(root / "xiao")
        assert c["argv"] == ["cargo", "build", "--locked", "--offline", "--manifest-path",
                             str(root / "xiao/core/rust/Cargo.toml"), "-p", "xiao-driver",
                             "--bin", "xiao-core", "-j", "2"]
        cargo = (receipt / c["log"]).read_bytes().splitlines()
        assert any(b"Finished " in line for line in cargo) and json.loads(cargo[-1]) == c
    assert summary["candidates"]["64"]["core_sha256"] != summary["candidates"]["65"]["core_sha256"]
    cleanup = load(receipt / "cleanup.json")
    assert cleanup == {"work_root": str(root), "removed": True,
                       "shared_target": "/root/23c6-build/target", "shared_target_reused": True}
    for path in (Path(cleanup["work_root"]),):
        assert not path.exists(), path
    return root, dirs


def check_success(receipt, summary, row, message, old_identity, expected_fixed):
    name = row["case"]
    assert message["type"] == "result" and message["exit_name"] == "success"
    assert message["operation"] == "build" and message["diagnostics"] == []
    assert message["value"]["kind"] == "obfuscation"
    hit = name == "roots-64-hit"
    token = json.loads(message["value"]["value"])
    identity_path = receipt / row["identity_file"]
    assert identity_path.name in {f"{name}.identity.json", f"{name}.identity.json.gz"}
    payload = raw(identity_path)
    key = digest(payload)
    ident = json.loads(payload)
    require(canonical(ident) == payload, f"{name}: identity is not canonical JSON")
    require(token == {"cache_hit": hit, "domain": DOMAIN, "identity_sha256": key,
                      "parameters_version": 1, "passes": ["sub"], "pipeline": ident["pipeline"],
                      "published": True}, f"{name}: CLI publication or identity SHA-256 mismatch")
    require(row["cache_hit"] is hit and row["after"]["identity_sha256"] == key,
            f"{name}: recorded cache event or identity SHA-256 mismatch")
    require(ident["core_sha256"] == summary["candidates"]["64"]["core_sha256"] and
            ident["source_sha256"] == summary["source_sha256"], f"{name}: core or source identity mismatch")
    for field in ("domain", "config", "budget_policy", "tools", "target", "optimization",
                  "pipeline", "source_ir_sha256", "startup_sha256", "report", "final_ir_sha256"):
        assert ident[field] == old_identity[field], (name, field)
    link = ident["runtime_link_inputs"]
    is_lookup = name == "lookups-65536"
    old_link = old_identity["runtime_link_inputs"]
    for field in ("components", "archives", "before", "after"):
        assert link[field] == old_link[field], (name, field)
    assert len(link["sdk_crt_search_inputs"]) == 64
    inventory = [{f["name"]: f["sha256"] for f in item["files"]} for item in
                 link["sdk_crt_search_inputs"]]
    require(link["sdk_crt_search_inputs"][1:3] == expected_fixed,
            f"{name}: fixed root names, order or SHA-256 differ from the archived identity")
    assert (link["native"][:-1] if is_lookup else link["native"]) == (
        old_link["native"][:-1] if is_lookup else old_link["native"])

    exe = row["after"]["exe_sha256"]
    entry = {"domain": DOMAIN, "key": key, "identity": ident, "exe_sha256": exe,
             "success": True, "map_sha256": None}
    expected_cache = {f"{key}/artifact": exe, f"{key}/success.json": digest(canonical(entry))}
    before = row["before"]["cache"]
    if hit:
        require(row["before"] == row["after"] and expected_cache == before, f"{name}: cache hit changed state")
    else:
        require(key + "/artifact" not in before and row["after"]["cache"] == before | expected_cache,
                f"{name}: published cache contents mismatch")
    return (inventory, link)


def trace_lines(receipt, summary, row):
    trace = row["trace"]
    name = row["case"]
    files = trace["files"]
    lines = b"".join(raw(receipt / f) for f in files).decode("utf-8").splitlines()
    assert len(lines) == trace["retained_lines"] and trace["core_pid"] > 0
    assert not any("<unfinished" in line or "resumed>" in line for line in lines)
    core = summary["candidates"][row["candidate"]]["core_path"]
    require(sum(f'execve("{core}",' in line and " = 0" in line for line in lines) == 1,
            f"{name}: candidate core exec witness mismatch")
    return lines


def check_read_metadata(lines, row, path, size, *, eof_read=None):
    case = row["case"]
    escaped = re.escape(path)
    cwd = re.escape(row["cwd"])
    pathname = rf'AT_FDCWD(?:<{cwd}>)?, "{escaped}"'
    descriptor = rf'[0-9]+<{escaped}>, ""'
    target = rf"(?:(?P<pathname>{pathname})|{descriptor}), "
    flags = r"(?P<flags>[A-Z0-9_|]+)"
    fields = r"\{(?P<fields>[^{}]*)\}"
    success = rf"\)\s+= 0 <{TRACE_TIMESTAMP}>"
    metadata = {
        "statx": re.compile(target + flags + r", [^,]+, " + fields + success),
        "newfstatat": re.compile(target + fields + ", " + flags + success),
    }
    call = re.compile(rf"(?P<time>{TRACE_TIMESTAMP})\s+(?P<syscall>statx|newfstatat)\((?P<args>.*)")
    witnessed = False
    for number, line in enumerate(lines, 1):
        if f'"{path}"' not in line and f"<{path}>" not in line:
            continue
        match = call.fullmatch(line)
        if not match:
            continue
        location = f"{case}: trace line {number} ({path})"
        syscall = match["syscall"]
        result = metadata[syscall].fullmatch(match["args"])
        require(result is not None, f"{location}: expected successful {syscall} metadata (return 0)")
        check_metadata_size(result["fields"], syscall, size, location)
        flags = result["flags"].split("|")
        require((result["pathname"] is None) == ("AT_EMPTY_PATH" in flags),
                f"{location}: metadata pathname and AT_EMPTY_PATH disagree")
        if eof_read is not None:
            require(number > eof_read.line, f"{location}: tail metadata appears before the EOF read in the trace")
            require(Decimal(match["time"]) > eof_read.completed,
                    f"{location}: tail metadata must start after EOF read completion ({eof_read.completed})")
        if eof_read is None or (result["pathname"] and "AT_SYMLINK_NOFOLLOW" not in flags):
            witnessed = True
    purpose = "metadata" if eof_read is None else "followed metadata after EOF read completion"
    require(witnessed, f"{case}: {path} has no successful {purpose}")


def check_reads(lines, row, size):
    fixture = row["fixture"]
    path = fixture["sparse"]["path"]
    block = 65_536
    assert fixture["sparse"]["st_size"] == size and fixture["sparse"]["st_blocks"] == 0
    calls = []
    read_call = re.compile(rf"({TRACE_TIMESTAMP})\s+read\([0-9]+<{re.escape(path)}>, (.*)")
    read_result = re.compile(rf'""(?:\.\.\.)?, ([0-9]+)\)\s+= ([0-9]+) <({TRACE_TIMESTAMP})>')
    for number, line in enumerate(lines, 1):
        call = read_call.fullmatch(line)
        if call:
            result = read_result.fullmatch(call[2])
            require(result is not None, f"{row['case']}: trace line {number}: expected successful sparse read")
            started = Decimal(call[1])
            requested, returned, duration = result.groups()
            # strace -ttt logs entry time and -T retains elapsed time on merged lines.
            calls.append(SparseRead(number, started, started + Decimal(duration), int(requested), int(returned)))
    whole, tail = divmod(size, block)
    read_sizes = [(block, block)] * whole + ([(tail, tail)] if tail else []) + [(1, 0)]
    passes = 1 if row["case"] == "bytes-over" else 2
    require([(call.requested, call.returned) for call in calls] == read_sizes * passes,
            f"{row['case']}: read size, order or EOF probe mismatch")
    for previous, current in pairwise(calls):
        if current.started < previous.completed:
            raise ValueError(
                f"{row['case']}: trace line {current.line}: sparse read starts at {current.started} "
                f"before previous read on line {previous.line} completes at {previous.completed}"
            )
    proof = []
    for start in range(0, len(calls), len(read_sizes)):
        group = calls[start:start+len(read_sizes)]
        eof_read = group[-1]
        proof.append({"read_bytes": sum(call.returned for call in group),
                      "read_calls": len(group), "first_read_unix": str(group[0].started),
                      "eof_probe_unix": str(eof_read.started),
                      "eof_probe_completed_unix": str(eof_read.completed),
                      "observed_span_seconds": float(eof_read.started - group[0].started)})
    check_read_metadata(lines, row, path, size)
    if passes == 1:
        after = fixture["tail"]["path"]
        assert fixture["tail"]["st_size"] == 1
        check_read_metadata(lines, row, after, 1, eof_read=calls[-1])
        require(not any(after in line and re.search(r"\b(openat|read)\(", line) for line in lines),
                f"{row['case']}: tail file was opened or read")
    return proof


def check_statx_mask(fields, location, required_flags):
    masks = re.findall(r"(?:^|,)\s*stx_mask\s*=\s*([^,]*)", fields)
    require(len(masks) == 1, f"{location}: statx success requires a single stx_mask field")
    mask = 0
    for flag in masks[0].split("|"):
        flag = flag.strip()
        if flag in STATX_FLAGS:
            mask |= STATX_FLAGS[flag]
        else:
            require(re.fullmatch(r"0x[0-9a-fA-F]{1,8}", flag), f"{location}: invalid stx_mask flag {flag!r}")
            mask |= int(flag, 16)
    require(all(mask & STATX_FLAGS[flag] == STATX_FLAGS[flag] for flag in required_flags),
            f"{location}: stx_mask must include {' and '.join(required_flags)}")


def check_metadata_size(fields, syscall, size, location, *, require_type=False):
    size_field = "stx_size" if syscall == "statx" else "st_size"
    if syscall == "statx":
        required = ("STATX_TYPE", "STATX_SIZE") if require_type else ("STATX_SIZE",)
        check_statx_mask(fields, location, required)
    sizes = re.findall(rf"(?:^|,)\s*{size_field}=([^,]*)", fields)
    require(sizes == [str(size)], f"{location}: {syscall} success requires {size_field}={size}")


def check_lookup_metadata(buffer, syscall, location):
    # strace uses stx_* for statx and st_* for newfstatat.
    prefix = "stx" if syscall == "statx" else "st"
    fields = buffer[1:-1]
    modes = re.findall(rf"(?:^|,)\s*{prefix}_mode=([^,]*)", fields)
    require(len(modes) == 1 and re.fullmatch(r"S_IFREG(?:\|0[0-7]{0,4})?", modes[0]),
            f"{location}: {syscall} success requires regular file metadata ({prefix}_mode=S_IFREG)")
    check_metadata_size(fields, syscall, EMPTY_AR_BYTES, location, require_type=True)


def lookup_witnesses(lines, row, core, expected_results):
    name = row["case"]
    call = re.compile(
        r"(?P<timestamp>[0-9]+\.[0-9]{6})\s+(?P<syscall>[a-z][a-z0-9_]*)\((?P<args>.*)\)"
        r"\s+= (?P<result>0|-1 ENOENT \([^()]*\)) <[0-9]+\.[0-9]{6}>"
    )
    cwd = re.escape(row["cwd"])
    pathname = rf'AT_FDCWD(?:<{cwd}>)?, "(?P<path>[^"\\]+)", '
    buffer = r"(?P<buffer>\{[^{}]*\}|0x[0-9a-f]+)"
    metadata = {
        "statx": re.compile(pathname +
                            r"(?P<flags>AT_STATX_SYNC_AS_STAT(?:\|AT_SYMLINK_NOFOLLOW)?), STATX_ALL, " + buffer),
        "newfstatat": re.compile(pathname + buffer + r", (?P<flags>0|AT_SYMLINK_NOFOLLOW)"),
    }
    exec_args = re.compile(rf'"{re.escape(core)}", \[\.\.\.\], 0x[0-9a-f]+ /\* [0-9]+ vars? \*/')
    named = []
    pending_nofollow = None
    for number, line in enumerate(lines, 1):
        location = f"{name}: lookup trace line {number}"
        match = call.fullmatch(line)
        require(match is not None, f"{location}: malformed syscall")
        timestamp = Decimal(match["timestamp"])
        syscall = match["syscall"]
        success = match["result"] == "0"
        if number == 1:
            require(syscall == "execve" and success and exec_args.fullmatch(match["args"]),
                    f"{location}: expected successful candidate core execve")
            execve_time = previous_time = timestamp
            continue
        require(timestamp >= execve_time, f"{location}: timestamp precedes candidate core execve")
        require(timestamp >= previous_time, f"{location}: timestamp moved backwards")
        previous_time = timestamp
        require(syscall in metadata, f"{location}: unexpected lookup syscall {syscall}")
        args = metadata[syscall].fullmatch(match["args"])
        require(args is not None, f"{location}: unexpected {syscall} arguments")
        path = args["path"]
        require(expected_results.get(path) is success and args["buffer"].startswith("{") == success,
                f"{location}: unexpected lookup pathname or result: {path}")
        if success:
            check_lookup_metadata(args["buffer"], syscall, location)
        require(pending_nofollow in (None, path), f"{location}: missing metadata follow-up")
        if args["flags"].endswith("AT_SYMLINK_NOFOLLOW"):
            require(success, f"{location}: unexpected nofollow failure")
            pending_nofollow = path
            continue
        pending_nofollow = None
        item = (path, success)
        if not success or not named or named[-1] != item:
            named.append(item)
    require(pending_nofollow is None, f"{name}: missing final metadata follow-up")
    return named


def check_lookups(rows, receipt, summary, dirs, fixed, lookup_link, lookup_inventory):
    fixed_names = {r["root"]: {file[0] for file in r["files"]} for r in fixed}

    def attempts(name):
        filenames = [(root, f"lib{name}.{ext}") for root in dirs for ext in ("so", "a")]
        return next(i for i, (root, f) in enumerate(filenames, 1)
                    if f in fixed_names.get(root, set()) or (root == dirs[0] and f == "libc.so"))

    base = {"gcc_s_filename": 64, "gcc_s_lgcc": attempts("gcc"),
            "runtime_ancestors": len(PurePosixPath(summary["runtime_path"]).parents),
            **{name: attempts(name) for name in ORDINARY_LIBS}}
    assert summary["lookup_base"] == base
    repeats, pad = divmod(LIMIT - sum(base.values()), 128)
    assert 0 < repeats < 512 and 0 < pad < 128
    pad_names = [f"{d}/libxiao_r8_admit_pad.{ext}" for d in dirs for ext in ("so", "a")][:pad]
    hit_names = [f"{d}/libxiao_r8_admit_hit.{ext}" for d in dirs for ext in ("so", "a")]
    all_missing = [f"{d}/libxiao_r8_admit_missing.{ext}" for d in dirs for ext in ("so", "a")]
    script_values = {}
    probe_counts = {}
    for name in ("lookups-all-missing", "lookups-65536", "lookups-over"):
        row = rows[name]
        f = row["fixture"]
        control = name == "lookups-all-missing"
        over = name == "lookups-over"
        tokens = ["-lxiao_r8_admit_missing"] * 513 if control else (
            ["-lxiao_r8_admit_hit"] * repeats + ["-lxiao_r8_admit_pad"] +
            (["-lxiao_r8_admit_missing"] if over else []))
        script = "INPUT ( " + dirs[1] + "/libc.so " + " ".join(tokens) + " )\n"
        assert f["script_path"] == dirs[0] + "/libc.so"
        assert f["script_text"] == script
        assert f["script_tokens"] == len(tokens) + 4 < 16_384 and len(tokens) + 1 < 4096
        assert f["script_bytes"] == len(script.encode()) < CAP
        assert (f["late_hits"], f["padding_hits"], f["missing_refs"]) == (
            (0, 0, 513) if control else (repeats, 1, int(over)))
        assert f["pad_root"] + "/" + f["pad_archive"] == pad_names[-1]
        require(f["empty_archive_bytes"] == EMPTY_AR_BYTES, f"{name}: wrong fixture archive size")
        script_values[name] = digest(script.encode())
        hit_tier = [(p, p == hit_names[-1]) for p in hit_names]
        pad_tier = [(p, p == pad_names[-1]) for p in pad_names]
        # Each directory_identity pass hashes the existing pad/hit archives
        # before resolution probes start, yielding two success metadata calls.
        inventory_tier = [(pad_names[-1], True), (hit_names[-1], True)]
        probes_tier = hit_tier * repeats + pad_tier
        if control:
            raw_expected = inventory_tier + [(p, False) for p in all_missing]
        elif over:
            raw_expected = inventory_tier + probes_tier
        else:
            raw_expected = inventory_tier + probes_tier + inventory_tier + probes_tier
        # The named parser collapses consecutive identical successful metadata
        # probes (for example the pad archive hashed at the end of a pass and
        # again at the start of the next directory_identity pass).
        expected = []
        for item in raw_expected:
            if item[1] and expected and expected[-1] == item:
                continue
            expected.append(item)
        core = summary["candidates"][row["candidate"]]["core_path"]
        named = lookup_witnesses(trace_lines(receipt, summary, row), row, core, dict(raw_expected))
        require(named == expected, f"{name}: lookup path, order or result mismatch ({len(named)} probes)")
        probe_counts[name] = len(named)
    wrap = lookup_link["native"][-1]
    assert wrap["argument"] == "-lc" and wrap["input"]["sha256"] == script_values["lookups-65536"]
    refs = wrap["input"]["references"]
    assert len(refs) == repeats + 2
    old_c = load(OLD / "baseline-miss.identity.json")["runtime_link_inputs"]["native"][-1]["input"]
    assert refs[0] == old_c and refs[1:] == [{"references": [], "residual": None,
                                             "sha256": EMPTY_AR}] * (repeats + 1)
    expected = {dirs[0] + "/libc.so": script_values["lookups-65536"],
                hit_names[-1]: EMPTY_AR, pad_names[-1]: EMPTY_AR}
    actual = {d + "/" + name: sha for i, d in enumerate(dirs) if i not in (1, 2)
              for name, sha in lookup_inventory[i].items()}
    assert actual == expected
    return {"ordinary_per_evaluation": sum(base.values()), "late_hits": repeats, "padding": pad,
            "named_syscall_witnesses": probe_counts}


def posix_absolute(value):
    path = PurePosixPath(value)
    return path.is_absolute() and ".." not in path.parts and str(path) == value


def check_commands(summary, manifest, root, dirs):
    work = root / "cli"
    require(summary["runtime_path"] == RUNTIME, "fixed Runtime path mismatch")
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    expected_env = {"XIAO_RUNTIME_LIBRARY": RUNTIME, "XIAO_RUSTC": RUSTC,
                    "XIAO_CLANG": tools["clang"], "XIAO_LLVM_AS": tools["llvm-as"],
                    "XIAO_LLC": tools["llc"], "XIAO_OPT": tools["opt"],
                    "XIAO_HOME": str(work / "home"), "NO_COLOR": "1"}
    require(summary["cli_env"] == expected_env, "CLI environment overrides mismatch")
    if summary["schema_version"] == 1:
        checkout = ARCHIVED_CHECKOUT
        tracer = [LOADER, "--library-path",
                  "/root/xiao-r8-admit-strace-93x/usr/lib/x86_64-linux-gnu", ARCHIVED_TRACER]
    else:
        checkout = summary["checkout_path"]
        tracer = summary["trace_command"]
        require((len(tracer) == 1 or
                 (len(tracer) == 4 and tracer[:2] == [LOADER, "--library-path"] and
                  posix_absolute(tracer[2]))) and posix_absolute(tracer[-1]) and
                PurePosixPath(tracer[-1]).name == "strace", "invalid strace executable or loader prefix")
    require(posix_absolute(checkout), "invalid probe checkout path")
    cli = [BUN, f"{checkout}/{CLI}", "build", "sub-iterator.xiao", "-o", "sub-iterator",
           "-O0", "-sub", "--obf-seed", "1", "--json"]
    filters = {"bytes-over": [dirs[0] + "/a-sparse.bin", dirs[0] + "/z-over.bin"],
               "bytes-exact": [dirs[-1] + "/sparse-at-budget.bin"], "roots-65": [dirs[0]]}
    for row in summary["records"]:
        name = row["case"]
        profile = "65" if name == "roots-65" else "64"
        require(row["candidate"] == profile and row["cwd"] == str(work) and row["argv"] == cli,
                f"{name}: CLI argv, candidate or working directory mismatch")
        if summary["schema_version"] == 2:
            require(row["core_path"] == summary["candidates"][profile]["core_path"],
                    f"{name}: XIAO_CORE_PATH mismatch")
        if name not in TRACES:
            require("trace_argv" not in row and "trace" not in row, f"{name}: unexpected trace")
            continue
        syscalls = "execve,statx,newfstatat"
        path_args = []
        if name in filters:
            syscalls += ",read,openat,close,readlink,readlinkat,getdents64"
            core = summary["candidates"][profile]["core_path"]
            path_args = [arg for path in [core, *filters[name]] for arg in ("-P", path)]
        expected = [*tracer, "-f", "-qq", "-ttt", "-T", "-s", "0", "-y", "-o",
                    str(root / f"raw-{name}"), "-e", f"trace={syscalls}", *path_args, *cli]
        require(row["trace_argv"] == expected, f"{name}: trace argv or -P filter mismatch")


def check_artifacts(receipt, summary):
    index = summary["artifacts"]
    expected_traces = set()
    expected_files = {"cleanup.json", "fixed-inventory.json", "cargo-64.log", "cargo-65.log",
                      "linux-64.json", "linux-65.json"}
    for row in summary["records"]:
        name = row["case"]
        expected_files.update({f"{name}.stdout.log", f"{name}.stderr.log"})
        if EXPECTED[name] == OK:
            identity = row["identity_file"]
            require(identity in {f"{name}.identity.json", f"{name}.identity.json.gz"},
                    f"{name}: invalid identity filename")
            expected_files.add(identity)
        if name in TRACES:
            mode, count = TRACES[name]
            files = [f"{name}.trace-{i:02}.log.gz" for i in range(count)]
            require(row["trace"]["mode"] == mode and row["trace"]["files"] == files,
                    f"{name}: trace record mode or shard count mismatch")
            expected_traces.update(files)
    actual_traces = {path.name for path in receipt.glob("*.trace-*.log.gz")}
    indexed_traces = {name for name in index if re.fullmatch(r".+\.trace-.+\.log\.gz", name)}
    require(actual_traces == indexed_traces == expected_traces,
            "trace shard coverage mismatch between disk, artifact index and case records")
    require(set(index) == expected_files | expected_traces, "artifact index file set mismatch")
    for name, sha in index.items():
        require(sha256(receipt / name) == sha, f"{name}: indexed SHA-256 mismatch")
    return len(index)


def cli_message(receipt, summary, row):
    name = row["case"]
    stdout = (receipt / f"{name}.stdout.log").read_bytes()
    stderr = (receipt / f"{name}.stderr.log").read_bytes()
    require(stderr == b"", f"{name}: CLI stderr must be empty")
    if summary["schema_version"] == 1:
        require("cli_streams" not in row, f"{name}: unexpected inline streams in schema 1")
        require(stdout == archived(f"{name}.stdout.log"), f"{name}: archived CLI stdout differs")
    else:
        require(row["cli_streams"] == {"stdout_hex": stdout.hex(), "stderr_hex": stderr.hex()},
                f"{name}: inline CLI streams differ from the raw logs")
    return json.loads(stdout)


def check_receipt(receipt):
    require(not sys.flags.optimize, "verification requires Python without optimization")
    summary = load(receipt / "summary.json")
    require((summary["batch"], summary["head"], summary["platform"]) ==
            ("23C-R8-ADMIT", HEAD, "WSL Linux x86_64") and summary["schema_version"] in (1, 2),
            "invalid receipt schema, batch, source head or platform")
    PROBE["check_checkout_head"](summary["checkout_head"])
    require(summary["complete"] is True and summary["release_authorized"] is False,
            "receipt completion or release authorization mismatch")
    assert set(summary["not_run"]) == {"fla", "macos_cli", "windows_cli"}
    assert all(summary["not_run"].values())
    assert summary["rss_sampling"]["lower_bound"] is True and summary["rss_sampling"]["sleep_ms"] == 25
    for path in receipt.iterdir():
        require(path.is_file() and not path.is_symlink() and path.stat().st_size < CAP,
                f"unsafe receipt entry or size: {path}")
    require([row["case"] for row in summary["records"]] == list(EXPECTED), "case set or order mismatch")
    rows = {row["case"]: row for row in summary["records"]}
    hashed = check_artifacts(receipt, summary)
    messages = {name: cli_message(receipt, summary, row) for name, row in rows.items()}
    manifest, fixed, old_identity, expected_fixed = check_fixed(receipt, summary)
    root, dirs = check_candidates(receipt, summary, manifest)
    check_commands(summary, manifest, root, dirs)
    after = {"exe_sha256": None, "cache": {}, "temps": [], "identity_sha256": None}
    outputs = {}
    for name, row in rows.items():
        assert row["fla"] == "not_run" and 0 < row["elapsed_seconds"] < 300
        assert 0 < row["core_rss_peak_kib"] <= row["rss_peak_kib"] and row["rss_samples"] > 0
        code = (row["exit"], row["code"], row["stage"])
        require(code == EXPECTED[name], f"{name}: CLI exit, error code or stage mismatch: {code}")
        message = messages[name]
        require(message["exit_code"] == row["exit"], f"{name}: CLI exit mismatch")
        require(row["run"] == {"argv": [str(root / "cli/sub-iterator")], "exit": 0,
                              "stdout_hex": "310a", "stderr_hex": ""}, f"{name}: EXE runtime output mismatch")
        require(row["before"] == after and row["after"]["temps"] == [],
                f"{name}: prior state mismatch or new staging files")
        after = row["after"]
        assert re.fullmatch(r"[0-9a-f]{64}", after["exe_sha256"])
        assert re.fullmatch(r"[0-9a-f]{64}", after["identity_sha256"])
        if code == OK:
            assert row["status"] == "success"
            outputs[name] = check_success(receipt, summary, row, message, old_identity, expected_fixed)
        else:
            require(row["status"] == "rejected" and message["type"] == "error" and
                    (message["error"]["code"], message["error"]["phase"]) == code[1:],
                    f"{name}: CLI error code or phase mismatch")
            require(row["before"] == after and after["cache"], f"{name}: rejection changed prior outputs")
            assert "identity_file" not in row and "cache_hit" not in row

    for name, count in (("roots-64", 64), ("roots-64-hit", 64), ("roots-65", 65)):
        assert rows[name]["fixture"] == {"roots": count, "empty_fixture_roots": count-2}
    assert all(not f for i, f in enumerate(outputs["roots-64"][0]) if i not in (1, 2))
    root_trace = trace_lines(receipt, summary, rows["roots-65"])
    assert not any(dirs[0] in line for line in root_trace)

    entries = rows["entries-20000"]["fixture"]
    assert entries["fixed_entries"] == summary["fixed_inventory"]["nodes"]
    assert entries["fixed_entries"] + entries["fixture_entries"] == 20_000
    assert outputs["entries-20000"][0][0] == {f"e{i:05}": EMPTY for i in range(entries["fixture_entries"])}
    depth = rows["depth-16"]["fixture"]
    leaf = "/".join([*(f"d{i:02}" for i in range(1, 17)), "leaf"])
    assert depth == {"root": dirs[0], "depth": 16, "leaf": leaf}
    assert outputs["depth-16"][0][0] == {leaf: EMPTY}

    over, exact = rows["bytes-over"], rows["bytes-exact"]
    assert over["fixture"]["fixed_bytes_before"] == 0
    assert over["fixture"]["sparse"]["path"] == dirs[0] + "/a-sparse.bin"
    assert over["fixture"]["tail"]["path"] == dirs[0] + "/z-over.bin"
    before = summary["fixed_inventory"]["bytes"]
    assert exact["fixture"]["fixed_bytes_before"] == before and 0 < before < BYTES
    assert exact["fixture"]["sparse"]["path"] == dirs[-1] + "/sparse-at-budget.bin"
    assert outputs["bytes-exact"][0][-1] == {"sparse-at-budget.bin": sha_zeros(BYTES-before)}
    for name, (inventory, _) in outputs.items():
        extras = [i for i, item in enumerate(inventory) if item and i not in (1, 2)]
        if name in ("entries-20000", "depth-16"):
            assert extras == [0]
        elif name == "bytes-exact":
            assert extras == [63]
    read_proof = {
        over["case"]: check_reads(trace_lines(receipt, summary, over), over, BYTES),
        exact["case"]: check_reads(trace_lines(receipt, summary, exact), exact, BYTES-before),
    }
    lookup_inventory, lookup_link = outputs["lookups-65536"]
    lookup_proof = check_lookups(rows, receipt, summary, dirs, fixed, lookup_link, lookup_inventory)
    disk = check_live_inventory(fixed, expected_fixed, summary)
    return {"status": "ok", "cases": len(rows), "byte_reads": read_proof,
            "lookup_probes": lookup_proof, "receipt_files_hashed": hashed,
            "trace_files_hashed": sum(count for _, count in TRACES.values()),
            "checkout_head": summary["checkout_head"],
            "fixed_inventory": {"offline": "ok", "live": disk}}


def main():
    if sys.flags.optimize:
        raise SystemExit("verification requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    args = parser.parse_args()
    for py in (HERE / "probe.py", HERE / "verify.py"):
        assert b"\r" not in py.read_bytes() and py.read_bytes().endswith(b"\n"), py
    try:
        result = check_receipt(args.receipt.resolve())
    except (ValueError, OSError) as error:
        raise SystemExit(f"verification failed: {error}") from error
    print(json.dumps(result, ensure_ascii=False))


if __name__ == "__main__":
    main()
