"""Verify the WSL R8 link-input receipts offline and against live fixed inputs."""

import argparse
import base64
from collections import Counter
import copy
from functools import cache
import gzip
import io
import json
import math
import os
from pathlib import Path, PurePosixPath
import platform
import re
import subprocess
import sys
import tarfile
import zlib

sys.dont_write_bytecode = True

from prepare import (
    ARCHIVE_ARGS, BATCH, BUILD_TIMEOUT, BUN, CAPTURE_SUPPORT, CARGO, CLI, CLEANUP_PATHS,
    HEAD, HERE, INVENTORY_LIMIT, LIMIT, LOADER, MANIFEST, MAX_EVIDENCE, NATIVE_INPUTS,
    NATIVE_PREFIX, PRODUCTION_INPUTS, REPO, RUN_PATTERN, RUNTIME, RUSTC, SOURCE, STRACE_LIBS,
    STRACE_VERSION_PREFIX, VERSION_TIMEOUT, candidate_manifest, canonical_archive, checkout_git_location,
    elf_x64, file_sha, git, require, sha, unique_json,
)
from probe import (
    BUDGET_POLICY, BUILD_ARGS, CASES, CLI_TIMEOUT, DOMAIN, ERROR_CODE, FIXTURE_SPEC,
    LEAF_NAME, LIMITS, MAGIC, MAX_DECODED, MEASUREMENT, NATIVE_STATIC_LIBS, NOT_RUN, POLL_NS,
    PRELOAD, REJECTIONS, REQUEST_ENV, SCRIPT, SOURCE_FILES, STAGE, TRACE_SYSCALLS,
    WARMUP_TIMEOUT, fixture_paths, request_id,
)

CAPTURE_SHA256 = "768f4f091c29ab79b873edf9c2328c4b583bdc786fe4546168d517e5e65d60ec"
EVIDENCE_HEAD = "b82b30757d536f2513cb6d63311022c724440404"
KNOWN_CORE = {
    "core_sha256": "29841038e774243b515b53bea0294abeea2b8d935a29a63023fc3c50a3650f50",
    "core_bytes": 97461928,
    "manifest_sha256": "1b6c9ac3cd225dfea8e33a9c08b5fc56e822d7fe7eddc449d47ec77679dd8180",
}
RECEIPT_PATH = HERE.relative_to(REPO).as_posix()
REVIEW_PATH = "docs/DevDocs/assets/23b/entry-20261213/review"
REVIEW_FILES = {f"{REVIEW_PATH}/{name}" for name in ("README.md", "review.json")}
DOCS = {"README.md", "commands.md"}
PUBLISHED_SUPPORT = set(CAPTURE_SUPPORT) | DOCS | {"verify.py", "verify-regressions.py"}
NATIVE_STATIC_LIB_NAMES = ("gcc_s", "util", "rt", "pthread", "m", "dl", "c")
NATIVE_INPUT_RECORDS = {
    "libc.so": (2190608, "84039e504775f21108120293af37094656c586ae974c9b9b13aae26463e4a476",
                "/usr/lib/x86_64-linux-gnu/libc.so.6"),
    "libdl.a": (8, "f0a17a43c74d2fe5474fa2fd29c8f14799e777d7d75a2cc4d11c20a6e7b161c5",
                "/usr/lib/x86_64-linux-gnu/libdl.a"),
    "libgcc_s.so": (187120, "e898b75d98406c52d1297317440c172d435f2f2d8edfe0cc067681a990923343",
                    "/usr/lib/x86_64-linux-gnu/libgcc_s.so.1"),
    "libm.so": (1198376, "5b6e6e88a31ee02d3b4587bdfe7a116a4cb21b941b1b3af09d03ff59b2212cb0",
                "/usr/lib/x86_64-linux-gnu/libm.so.6"),
    "libpthread.a": (8, "f0a17a43c74d2fe5474fa2fd29c8f14799e777d7d75a2cc4d11c20a6e7b161c5",
                     "/usr/lib/x86_64-linux-gnu/libpthread.a"),
    "librt.a": (8, "f0a17a43c74d2fe5474fa2fd29c8f14799e777d7d75a2cc4d11c20a6e7b161c5",
                "/usr/lib/x86_64-linux-gnu/librt.a"),
    "libutil.a": (8, "f0a17a43c74d2fe5474fa2fd29c8f14799e777d7d75a2cc4d11c20a6e7b161c5",
                  "/usr/lib/x86_64-linux-gnu/libutil.a"),
}
EXTRA_MATERIALS = {
    BUN: (107394952, "f05d28a3862f4b84395c7fa32480b835dd47482e80b7e7a49a115227f0c06083"),
    RUNTIME: (52644464, "1ea926fa7d80e8a469b5b6f38f41a02f3f6545c04df85ce5682d114498cbabc9"),
    NATIVE_PREFIX: (1656, "75c40260f996747732aeaac415985947403f7992916bc5d35465e1f9e6c93082"),
    "/usr/lib/x86_64-linux-gnu/crti.o": (1192, "077ccb6c68db1794da3ee262c4a16a3c6f8e902845dd0829110ad4b7065e5aa3"),
    "/usr/lib/gcc/x86_64-linux-gnu/15/crtbeginS.o": (2744, "178f90d86c9bf8c3bf0746e288bed4af492c4b65397d54caf386a9b807d8e2c5"),
    "/usr/lib/gcc/x86_64-linux-gnu/15/crtendS.o": (1160, "b4b7d9001893f0baf4ebfbe12df8d5cf0dd7f69643a5caae04d956d1a443b246"),
    "/usr/lib/x86_64-linux-gnu/crtn.o": (760, "a2266079f95b84ccc2162ebbf279bcd78858a748aa1882e0bdb912316c76a58f"),
}
STRACE_REQUIRED_LIBS = {"libunwind-ptrace.so.0", "libunwind-x86_64.so.8", "libunwind.so.8"}
GATES = {
    "check:docs": "bun run check:docs",
    "check:usedocs": "bun run check:usedocs",
    "check:layout": "bun run check:layout",
    "diff-check": "git diff --check",
    "new-evidence-diff-check": "git -c core.safecrlf=false diff --no-index --check -- /dev/null <file>",
    "py_compile": "python -B - (py_compile with temporary cfile paths on D:)",
    "py_compile-wsl": "python3 -B - (py_compile with temporary cfile paths on D:)",
}
SAFE_NAME = re.compile(r"^[A-Za-z0-9._+-]+$")
HEX64 = re.compile(r"^[0-9a-f]{64}$")
TRACE_TIMESTAMP = r"[0-9]+\.[0-9]{6}"
TRACE_LINE = re.compile(rf"([0-9]+) ({TRACE_TIMESTAMP}) ([a-z0-9_]+)\((.*)\) = (.*) <({TRACE_TIMESTAMP})>")
TRACE_DETACHED = re.compile(rf"([0-9]+) ({TRACE_TIMESTAMP}) \?\?\?\( <detached \.\.\.>")
# Linux statx result masks, including the groups printed by strace.
STATX_FLAGS = {
    "STATX_TYPE": 0x1, "STATX_MODE": 0x2, "STATX_NLINK": 0x4, "STATX_UID": 0x8,
    "STATX_GID": 0x10, "STATX_ATIME": 0x20, "STATX_MTIME": 0x40, "STATX_CTIME": 0x80,
    "STATX_INO": 0x100, "STATX_SIZE": 0x200, "STATX_BLOCKS": 0x400, "STATX_BTIME": 0x800,
    "STATX_BASIC_STATS": 0x7ff, "STATX_ALL": 0xfff, "STATX_MNT_ID": 0x1000,
    "STATX_DIOALIGN": 0x2000, "STATX_MNT_ID_UNIQUE": 0x4000, "STATX_SUBVOL": 0x8000,
    "STATX_WRITE_ATOMIC": 0x10000, "STATX_DIO_READ_ALIGN": 0x20000,
}
STATX_ARGS = re.compile(r'(?P<base>AT_FDCWD|[0-9]+)(?:<(?P<base_path>/[^>]+)>)?, '
                        r'"(?P<path>[^"]*)", (?P<flags>[^,]+), [^,]+, \{(?P<fields>.*)\}')
STATX_FIELD_TOKENS = re.compile(r""" "(?:\\.|[^"\\])*" | '(?:\\.|[^'\\])*' | [\[\](){},'"] """, re.X)
OPEN_CALLS = {"open", "openat", "openat2"}
READ_CALLS = {"read", "pread64", "readv", "preadv", "preadv2", "mmap", "sendfile", "copy_file_range", "splice"}
PATH_METADATA_CALLS = {"stat", "lstat", "access", "readlink"}
AT_METADATA_CALLS = {"statx", "newfstatat", "faccessat", "faccessat2", "readlinkat"}


def canonical(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"),
                      allow_nan=False).encode("utf-8")


def same(left, right, label):
    require(left == right, f"{label} differs: {left!r} != {right!r}")


def positive(value, kind=int):
    return type(value) is kind and value > 0


def digest_hex(value):
    return isinstance(value, str) and HEX64.fullmatch(value) is not None


@cache
def blob(path, commit=HEAD):
    return git("show", f"{commit}:{path}")


@cache
def archived_capture():
    return unique_json(blob(f"{RECEIPT_PATH}/summary.json", EVIDENCE_HEAD))


@cache
def source_epoch_ns():
    return int(git("show", "-s", "--format=%ct", HEAD).strip()) * 10**9


@cache
def source_archive():
    return git(*ARCHIVE_ARGS)


def read_receipt(receipt):
    require(receipt.is_absolute() and receipt.parent.resolve() == receipt.parent
            and not receipt.is_symlink() and receipt.resolve() == receipt, "invalid receipt path")
    require(receipt.is_dir(), "receipt is not a directory")
    files = {}
    for path in sorted(receipt.iterdir()):
        require(path.is_file() and not path.is_symlink(), f"receipt contains a non-file entry: {path.name}")
        data = path.read_bytes()
        require(len(data) < MAX_EVIDENCE, f"{path.name}: must be smaller than 1 MiB")
        require(b"\r" not in data, f"{path.name}: line endings must be LF")
        data.decode("utf-8")
        require(not data or data.endswith(b"\n"), f"{path.name}: missing final LF")
        files[path.name] = data
    require("summary.json" in files, "missing summary.json")
    return files


def artifact_names():
    names = {"candidate-linux.json", "cargo.log", "native-prefix.o.b64",
             "baseline.identity.json", "baseline.success.json", "cleanup.json"}
    for case in CASES:
        names.update(f"{case}.{suffix}" for suffix in ("stdout.log", "stderr.log",
                                                       "run.stdout.log", "run.stderr.log"))
    for case in REJECTIONS:
        names.add(f"{case}.trace.gz.b64")
    return names


def check_indexes(files, summary, publication):
    expected = artifact_names() | ({"validation.json"} if publication else set())
    support = PUBLISHED_SUPPORT if publication else set(CAPTURE_SUPPORT)
    same(sorted(summary["artifacts"]), sorted(expected), "artifact index set")
    same(sorted(summary["supporting_artifacts"]), sorted(support), "support index set")
    same(sorted(files), sorted(expected | support | {"summary.json"}), "receipt file set")
    for index in ("artifacts", "supporting_artifacts"):
        for name, digest in summary[index].items():
            require(digest_hex(digest), f"{name}: invalid digest")
            require(sha(files[name]) == digest, f"{name}: digest differs")
    for name in support:
        require(files[name] == (HERE / name).read_bytes() and files[name].endswith(b"\n"),
                f"{name}: differs from the trusted checkout")


@cache
def check_production_commit(checkout):
    git("diff", "--quiet", "--no-ext-diff", HEAD, checkout, "--", *PRODUCTION_INPUTS)


def check_git(skip_git_status=False):
    checkout = git("rev-parse", "HEAD").decode().strip()
    check_production_commit(checkout)
    if skip_git_status:
        return "not_run"
    program, repo = checkout_git_location()
    location = {"program": program, "repo": repo}
    git("-c", "core.safecrlf=false", "diff", "--quiet", "--no-ext-diff", checkout, "--", *PRODUCTION_INPUTS, **location)
    lines = git("--no-optional-locks", "status", "--porcelain=v1", "--untracked-files=normal",
                "--no-renames", **location).decode().splitlines()
    unexpected = [line for line in lines if line != "?? .codex-tmp/"
                  and not line[3:].startswith(f"{RECEIPT_PATH}/")
                  and not (line.startswith(" M ") and line[3:] in REVIEW_FILES)]
    require(not unexpected, f"unexpected checkout status: {unexpected}")
    original = blob(MANIFEST)
    worktree = (REPO / MANIFEST).read_bytes()
    require(worktree in {original, original.replace(b"\n", b"\r\n")},
            "working-tree manifest differs from canonical HEAD blob")
    return "ok"


def checkout_wsl_path():
    if os.name == "nt":
        require(re.fullmatch(r"[A-Za-z]:", REPO.drive), "raw checkout must map to a WSL drive path")
        return f"/mnt/{REPO.drive[0].lower()}{REPO.as_posix()[2:]}"
    return REPO.as_posix()


def fixed_material_header(build):
    return canonical({"batch": BATCH, "source_head": HEAD, "build": build}) + b"\n"


def check_strace(prep, summary):
    run = summary["run_dir"]
    strace = prep["strace"]
    require(isinstance(strace, dict) and sorted(strace) == ["files", "source_root", "version"],
            "strace preparation record fields")
    source = PurePosixPath(strace["source_root"])
    require(source.is_absolute() and ".." not in source.parts and source.as_posix() == strace["source_root"],
            "strace source root differs")
    archived = archived_capture()["prepare"]["strace"]
    reference = {
        row["path"].split("/scratch/strace/", 1)[1]: row for row in archived["files"]
    }
    rows = strace["files"]
    require(isinstance(rows, list) and rows, "strace staged file list missing")
    seen = set()
    origins = {}
    libs = set()
    for row in rows:
        require(isinstance(row, dict) and sorted(row) == ["bytes", "origin", "path", "sha256"],
                "strace staged file fields")
        path = row["path"]
        prefix = f"{run}/scratch/strace/"
        require(isinstance(path, str) and path.startswith(prefix) and ".." not in PurePosixPath(path).parts,
                "strace staged path differs")
        relative = path[len(prefix):]
        if relative == "usr/bin/strace":
            pass
        elif relative.startswith(STRACE_LIBS + "/"):
            name = relative[len(STRACE_LIBS) + 1:]
            require(SAFE_NAME.fullmatch(name) is not None, "strace library name differs")
            libs.add(name)
        else:
            raise ValueError(f"unexpected strace staged path: {path}")
        require(path not in seen, "duplicate strace staged path")
        seen.add(path)
        origin = row["origin"]
        require(isinstance(origin, str) and origin.startswith("/") and ".." not in PurePosixPath(origin).parts,
                "strace origin path differs")
        require(positive(row["bytes"]) and digest_hex(row["sha256"]), "strace staged file metadata")
        if origin in origins:
            same(origins[origin], (row["bytes"], row["sha256"]), "strace alias content")
        origins[origin] = (row["bytes"], row["sha256"])
        require(relative in reference, f"unexpected strace staged path: {path}")
        original = reference[relative]
        expected_origin = source / PurePosixPath(original["origin"]).relative_to(archived["source_root"])
        same(origin, expected_origin.as_posix(), "strace staged origin")
        same((row["bytes"], row["sha256"]), (original["bytes"], original["sha256"]), "fixed strace staged bytes")
    require(f"{run}/scratch/strace/usr/bin/strace" in seen, "strace binary was not staged")
    require(STRACE_REQUIRED_LIBS <= libs, "strace required libraries were not staged")
    same(seen, {prefix + relative for relative in reference}, "fixed strace staged file set")
    expected_loader = [LOADER, "--library-path", f"{run}/scratch/strace/{STRACE_LIBS}",
                       f"{run}/scratch/strace/usr/bin/strace", "-V"]
    version = strace["version"]
    same(sorted(version), ["argv", "cwd", "elapsed_ns", "exit", "stderr", "stdout"], "strace version fields")
    same(version["argv"], expected_loader, "strace version command")
    require(version["cwd"] == f"{run}/scratch" and version["exit"] == 0
            and positive(version["elapsed_ns"]) and version["elapsed_ns"] <= VERSION_TIMEOUT * 10**9,
            "strace version probe record")
    require(version["stdout"].startswith(STRACE_VERSION_PREFIX + "\n")
            and version["stderr"] == "", "strace version output")


def check_build(files, summary):
    run = summary["run_dir"]
    require(isinstance(run, str) and re.fullmatch(RUN_PATTERN, run) is not None,
            "invalid isolated run path")
    prep = summary["prepare"]
    same(prep["batch"], BATCH, "prepared batch")
    same(prep["checkout_head"], HEAD, "prepared checkout")
    same(prep["run_dir"], run, "prepared run directory")
    original = blob(MANIFEST)
    archive_raw = source_archive()
    with tarfile.open(fileobj=io.BytesIO(archive_raw), mode="r:") as archive:
        archived_manifest, file_count = canonical_archive(archive)
    same(archived_manifest, original, "canonical archive manifest")
    expected_archive = {"argv": list(ARCHIVE_ARGS), "sha256": sha(archive_raw),
                        "bytes": len(archive_raw), "files": file_count, "line_endings": "LF"}
    same(prep["archive"], expected_archive, "prepared archive")
    same(summary["archive"], expected_archive, "Git archive")
    candidate = candidate_manifest(original, run)
    same(files["candidate-linux.json"], candidate, "candidate manifest bytes")
    require(prep["original_manifest_sha256"] == sha(original)
            and prep["candidate_manifest_sha256"] == sha(candidate), "prepared manifest hashes")
    expected_private = {
        name: {"path": f"{run}/link-root/{name}", "bytes": size, "sha256": digest, "origin": origin}
        for name, (size, digest, origin) in NATIVE_INPUT_RECORDS.items()
    }
    same(prep["private_root"], expected_private, "prepared search inventory")
    base = sum(row["bytes"] for row in expected_private.values())
    require(prep["inventory_base_bytes"] == base, "inventory base bytes")
    check_strace(prep, summary)
    build = prep["build"]
    expected_env = {
        "HOME": "/root", "PATH": "/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin",
        "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TMPDIR": f"{run}/scratch",
        "CARGO_TARGET_DIR": f"{run}/target", "CARGO_PROFILE_DEV_OPT_LEVEL": "1",
        "CARGO_BUILD_JOBS": "2", "CARGO_TERM_COLOR": "never", "RUSTC": RUSTC,
    }
    same(build["env"], expected_env, "candidate build environment")
    same(build["argv"], [CARGO, "build", "--locked", "--offline", "--manifest-path",
                         f"{run}/source/core/rust/Cargo.toml", "-p", "xiao-driver",
                         "--bin", "xiao-core", "-j", "2"], "candidate build argument list")
    same(build["cwd"], f"{run}/source", "candidate build cwd")
    require(build["exit"] == 0, "candidate build did not exit 0")
    require(type(build["elapsed_ns"]) is int and 0 < build["elapsed_ns"] <= BUILD_TIMEOUT * 10**9,
            "Cargo wall time must be positive and at most 2400 s")
    require(build["target_mode"] == "isolated" and build["reused_target"] is False
            and build["profile"] == "dev" and build["opt_level"] == 1 and build["jobs"] == 2,
            "candidate build target or profile differs")
    probes = build["version_probes"]
    require(isinstance(probes, dict) and sorted(probes) == ["cargo", "rustc"], "version probe set")
    for name, argv in (("cargo", [CARGO, "--version"]), ("rustc", [RUSTC, "-vV"])):
        row = probes[name]
        same(sorted(row), ["argv", "cwd", "elapsed_ns", "exit", "stderr", "stdout"], f"{name} version fields")
        same(row["argv"], argv, f"{name} version command")
        require(row["cwd"] == f"{run}/source" and row["exit"] == 0
                and positive(row["elapsed_ns"]) and row["elapsed_ns"] <= VERSION_TIMEOUT * 10**9
                and row["stderr"] == "", f"{name} version probe record")
    require(probes["cargo"]["stdout"].startswith("cargo 1.96.0"), "Cargo version output differs")
    require("rustc 1.96.0" in probes["rustc"]["stdout"]
            and "release: 1.96.0" in probes["rustc"]["stdout"], "Rust version output differs")
    core = build["core"]
    same(core, {"path": f"{run}/target/debug/xiao-core", "bytes": core["bytes"],
                "sha256": core["sha256"], "elf_class": 64, "elf_machine": 62,
                "embedded_manifest_matches": True}, "candidate core record")
    require(positive(core["bytes"]) and digest_hex(core["sha256"])
            and core["bytes"] >= 64 + len(candidate),
            "candidate core size cannot hold ELF headers and the embedded manifest")
    if core["sha256"] == KNOWN_CORE["core_sha256"]:
        same([core["bytes"], prep["candidate_manifest_sha256"]],
             [KNOWN_CORE["core_bytes"], KNOWN_CORE["manifest_sha256"]], "known core metadata")
    log = files["cargo.log"]
    target = "`dev`"
    header = (f"source_head {HEAD}\narchive_sha256 {sha(archive_raw)}\n"
              f"candidate_manifest_sha256 {sha(candidate)}\ntarget_dir {run}/target\n").encode()
    require(log.startswith(header), "Cargo log header differs")
    full_lines = log.decode("utf-8").splitlines()
    markers = [f"source_head {HEAD}", f"archive_sha256 {sha(archive_raw)}",
               f"candidate_manifest_sha256 {sha(candidate)}", f"target_dir {run}/target"]
    require(full_lines[:4] == markers and all(full_lines.count(marker) == 1 for marker in markers)
            and sum(line.strip().startswith("cargo_exit") for line in full_lines) == 1,
            "Cargo log binding differs")
    text = log[len(header):].decode("utf-8")
    require(text.endswith("cargo_exit 0\n"), "Cargo exit marker differs")
    lines = text.splitlines()
    finished = [line for line in lines if line.lstrip().startswith("Finished ")]
    require(len(finished) == 1, "Cargo completion line differs")
    completion = re.fullmatch(
        r"\s*Finished " + target + r" profile \[optimized \+ debuginfo\] target\(s\) in "
        r"(?:(?P<minutes>[1-9][0-9]?)m (?P<remainder>[0-5]?[0-9])"
        r"|(?P<seconds>[0-9]{1,2}(?:\.([0-9]{1,2}))?))s",
        finished[0],
    )
    require(completion is not None, "Cargo completion duration format differs")
    minutes = int(completion["minutes"] or 0)
    seconds = completion["remainder"] or completion["seconds"]
    cargo_seconds = minutes * 60 + float(seconds)
    require(0 < cargo_seconds <= (BUILD_TIMEOUT if minutes else 60),
            "Cargo completion duration out of range")
    decimals = len(seconds.partition(".")[2])
    rounding = 10 ** -decimals + 1e-6
    elapsed_seconds = build["elapsed_ns"] / 10**9
    require(cargo_seconds - rounding <= elapsed_seconds,
            f"Cargo wall time differs from completion duration: {elapsed_seconds} s vs {cargo_seconds:g} s")
    compiled = []
    for line in lines:
        if line.lstrip().startswith("Compiling xiao-"):
            match = re.fullmatch(r"\s*Compiling (xiao-[\w-]+) v\S+ \((.+)\)", line)
            require(match is not None, "invalid Cargo compilation record")
            crate, path = match.groups()
            require(path == f"{run}/source/core/rust/crates/{crate}", "Cargo source path differs")
            compiled.append(crate)
    require(compiled.count("xiao-codegen-llvm") == 1 and compiled.count("xiao-driver") == 1,
            "required candidate crates were not compiled")
    return unique_json(original), build, candidate


def check_fixed(summary, manifest, candidate, base):
    fixed = summary["fixed_materials"]
    require(isinstance(fixed, list) and len(fixed) == len(manifest["files"]) + len(EXTRA_MATERIALS),
            "fixed material count differs")
    index = 0
    for row in manifest["files"]:
        recorded = fixed[index]
        require(isinstance(recorded, dict) and sorted(recorded) == ["bytes", "path", "sha256"],
                "fixed material fields")
        require(recorded["path"] == row["path"] and recorded["sha256"] == row["sha256"]
                and positive(recorded["bytes"]), "fixed manifest material differs")
        index += 1
    for path, (size, digest) in EXTRA_MATERIALS.items():
        recorded = fixed[index]
        same(recorded, {"path": path, "bytes": size, "sha256": digest}, "fixed material")
        index += 1


def ordered(text, markers, label):
    offsets = [text.index(marker) for marker in markers]
    require(offsets == sorted(set(offsets)), f"{label}: source order differs")


def check_source(summary, manifest, candidate, prefix_bytes):
    sources = {path: blob(path) for path in SOURCE_FILES}
    same(summary["source_blobs"], {path: sha(data) for path, data in sources.items()},
         "read-source binding")
    same(summary["read_evidence"], {
        "method": "source-order+path-filtered-strace+prepare-metadata-check",
        "block_bytes": 64 * 1024,
        "sources": {path: sha(data) for path, data in sources.items()},
    }, "read evidence")
    obfuscation, budget, inputs, link_text, tools = [
        sources[path].decode("utf-8") for path in SOURCE_FILES]
    require("const BLOCK_BYTES: usize = 64 * 1024;" in budget
            and "const MAX_LOOKUPS: usize = 65_536;" in budget, "budget block or lookup changed")
    hash_file = budget.split("fn hash_file(", 1)[1].split("#[cfg(test)]", 1)[0]
    ordered(hash_file, [
        "let metadata = std::fs::metadata(path)", "if metadata.len() > self.max_bytes - self.bytes",
        "return Err(failure(7, RESOURCE_STAGE))", "let mut file = File::open(path)",
        "if opened.len() > self.max_bytes - self.bytes",
        "let mut hash = Sha256::new()", "let remaining = (self.max_bytes - self.bytes).min(BLOCK_BYTES as u64)",
        "if remaining == 0", "let mut probe = [0u8; 1]", ".read(&mut probe)", "if read == 0",
        ".read(&mut block[..remaining])", "self.bytes += n as u64", "hash.update(&block[..n])",
    ], "streaming hash")
    require("const INVENTORY_BYTES: u64 = 2 * 1024 * 1024 * 1024;" in inputs
            and "const INVENTORY_ENTRIES: usize = 20_000;" in inputs, "inventory byte limit changed")
    directory = inputs.split("pub(super) fn directory_identity(", 1)[1].split("fn collect_directory", 1)[0]
    ordered(directory, ["let mut budget = Budget::new", "SearchRoots::new",
                        "for directory in roots.directories()", "collect_directory("],
            "shared inventory budget")
    collect = inputs.split("fn collect_directory(", 1)[1].split("fn fixed_gcc_inventory_alias", 1)[0]
    ordered(collect, ["budget.node()?", "entries.sort()", "for path in entries",
                      "budget.digest(&target)?"], "sorted file hashing")
    require("const MAX_TOKENS: usize = 16_384;" in link_text
            and "const MAX_REFERENCES: usize = 4096;" in link_text
            and "const TEXT_BYTES: usize = 1024 * 1024;" in link_text, "link script limits changed")
    bind = link_text.split("pub(super) fn bind_budget(", 1)[1].split("fn visit(", 1)[0]
    ordered(bind, ["budget.node()?", "visit(path, roots"], "script entry budget")
    visit = link_text.split("fn visit(", 1)[1].split("fn check_explicit_path", 1)[0]
    ordered(visit, ["let (bytes, sha256) = budget.read(&canonical, tbd_hint)?",
                    "script_references(text", "for reference in paths", "budget.node()?",
                    "let target = if let Some(name) = reference.strip_prefix(\"-l\")",
                    "visit(&target, roots, active, depth + 1, budget)?"], "script recursion budget")
    link = tools.split("pub(super) fn link_identity(", 1)[1]
    ordered(link, ["super::inputs::directory_identity(directories, deadline)?",
                   "let mut script_budget = Budget::link_inputs(deadline)",
                   "if module.uses_runtime", "super::link_text::bind_budget(",
                   "for arg in &request.toolchain.native_static_libraries",
                   "for path in &tools.link_inputs", "link_inputs_before",
                   "link_inputs_after"], "inventory before Runtime graph")
    require(obfuscation.count("tools::link_identity(") == 2, "expected two link-identity calls")
    ordered(obfuscation, ["let (link_identity, resolved_link_args) = tools::link_identity(",
                         "if tools::link_identity(request, &artifact.module, &tools)?.0 != link_identity",
                         "let published_bytes = publish("], "two inventories before publication")
    same(summary["fixture_source"], {"path": NATIVE_PREFIX, "sha256": sha(prefix_bytes),
                                     "bytes": len(prefix_bytes)}, "fixture source")
    same(summary["fixture_spec"], FIXTURE_SPEC, "fixture spec")
    require(FIXTURE_SPEC["sparse_bytes"] == LIMIT + 1 and FIXTURE_SPEC["script_bytes"] == len(SCRIPT),
            "fixture arithmetic")
    require(summary["source_path"] == SOURCE and summary["source_sha256"] == sha(blob(SOURCE)),
            "source binding differs")


def check_warmup(summary, manifest):
    logs, run = summary["warmup"], summary["run_dir"]
    paths = {row["role"]: row["path"] for row in manifest["files"]}
    scratch = f"{run}/scratch"
    expected = {
        "bun": [BUN, "--version"],
        **{name: [paths[name], "--version"] for name in ("clang", "llvm-as", "llc", "opt", "linker")},
        "rustc": [RUSTC, "--version"],
        "strace": [LOADER, "--library-path", f"{scratch}/strace/{STRACE_LIBS}",
                   f"{scratch}/strace/usr/bin/strace", "--version"],
        "clang-compile": [paths["clang"], "-target", "x86_64-unknown-linux-gnu", "-x", "c",
                          "-c", "warm.c", "-o", "warm.o"],
        "clang-link": [paths["clang"], "-target", "x86_64-unknown-linux-gnu", "-x", "c",
                       "warm.c", "-o", "warm"],
        "rustc-native-static-libs": [RUSTC, "--crate-type=staticlib", "--print=native-static-libs",
                                     "--target=x86_64-unknown-linux-gnu", "-o", "warm.a", "warm.rs"],
    }
    same(sorted(logs), sorted(expected), "warmup record set")
    for name, argv in expected.items():
        row = logs[name]
        same(sorted(row), ["argv", "cwd", "elapsed_ns", "exit", "stderr", "stdout"], f"{name} warmup fields")
        same(row["argv"], argv, f"{name} full command")
        require(row["cwd"] == scratch and row["exit"] == 0
                and positive(row["elapsed_ns"]) and row["elapsed_ns"] <= WARMUP_TIMEOUT * 10**9,
                f"{name}: warmup record differs")
        require("\r" not in row["stdout"] + row["stderr"], f"{name}: warmup output is not LF")
    same(logs["bun"]["stdout"], "1.4.5\n", "Bun warmup version")
    require(logs["clang"]["stdout"].startswith("clang version 23.1.7 ")
            and "Target: x86_64-unknown-linux-gnu" in logs["clang"]["stdout"], "clang warmup version")
    for name in ("llvm-as", "llc", "opt"):
        require(logs[name]["stdout"].startswith("LLVM (http://llvm.org/):\n")
                and "LLVM version 23.1.7" in logs[name]["stdout"], f"{name} warmup version")
    require(logs["linker"]["stdout"].startswith("LLD 23.1.7 "), "linker warmup version")
    require(logs["rustc"]["stdout"].startswith("rustc 1.96.0 (ac68faa20 2026-05-25)"),
            "rustc warmup version")
    require(logs["strace"]["stdout"].startswith(STRACE_VERSION_PREFIX + "\n"), "strace warmup version")
    prepared_strace = summary["prepare"]["strace"]["version"]
    same(logs["strace"]["stdout"], prepared_strace["stdout"], "strace full version observations")
    same(prepared_strace["stdout"], archived_capture()["prepare"]["strace"]["version"]["stdout"],
         "fixed strace full version output")
    for name in ("bun", "clang", "llvm-as", "llc", "opt", "linker", "rustc", "strace"):
        require(logs[name]["stderr"] == "", f"{name}: unexpected version stderr")
    for name in ("clang-compile", "clang-link"):
        require(logs[name]["stdout"] == "" and logs[name]["stderr"] == "", f"{name}: unexpected output")
    require(logs["rustc-native-static-libs"]["stdout"] == ""
            and re.findall(r"(?m)^note: native-static-libs: \S.*$",
                           logs["rustc-native-static-libs"]["stderr"]) == [NATIVE_STATIC_LIBS.decode()],
            "rustc-native-static-libs marker differs")
    same(summary["warmup_env"], {
        "HOME": "/root", "PATH": "/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin",
        "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TMPDIR": scratch, "NO_COLOR": "1",
        "XIAO_HOME": f"{run}/cli/home", "XIAO_CORE_PATH": f"{run}/target/debug/xiao-core",
        "XIAO_CLANG": paths["clang"], "XIAO_LLVM_AS": paths["llvm-as"], "XIAO_LLC": paths["llc"],
        "XIAO_OPT": paths["opt"], "XIAO_RUSTC": RUSTC,
    }, "warmup environment")


def decode_identity(files):
    encoded = files["baseline.identity.json"]
    require(encoded.endswith(b"\n") and encoded.count(b"\n") == 1, "baseline identity line differs")
    payload = encoded[:-1]
    identity = unique_json(payload)
    require(payload == canonical(identity), "noncanonical baseline identity")
    return payload, identity


def check_identity(files, summary, manifest, candidate, build, prefix_bytes):
    payload, identity = decode_identity(files)
    key = sha(payload)
    require(identity["domain"] == DOMAIN and identity["budget_policy"] == BUDGET_POLICY
            and identity["parameters_version"] == 1, "identity domain or policy differs")
    require(identity["source_sha256"] == summary["source_sha256"]
            and identity["core_sha256"] == build["core"]["sha256"], "identity source/core binding differs")
    same(identity["config"], {"schema_version": 1, "passes": ["sub"], "seed": "1"}, "identity config")
    require(identity["optimization"] == 0 and identity["excluded_startup"] == ["main"]
            and identity["optimization_removed"] == [], "identity optimization or startup differs")
    same(identity["codegen"], 33, "identity codegen version")
    same(identity["pipeline"], "verify-default-sub-bcf-fla-verify-backend-no-ir-no-lto-v1",
         "identity pipeline")
    same(identity["target"], "triple=x86_64-unknown-linux-gnu;pointer_width=64;endian=Little;format=Elf",
         "identity target")
    same(identity["rustc_version"], "rustc 1.96.0 (ac68faa20 2026-05-25)", "identity rustc version")
    same(identity["source_ir_sha256"], "7f7b2c3997ce2ca6367eb8a5b824e493fe950a5ff4517d44eb21e75b0adc4103",
         "identity source IR hash")
    same(identity["startup_sha256"], "785b06c075a0ac567889fd566b2d38d45bbe455b471b5a9408e5487008ae854b",
         "identity startup hash")
    same(identity["final_ir_sha256"], "1fe67cb9442b9ab4338ec591af4e36b41090015f5c6a596fd091b5f01959aef2",
         "identity final IR hash")
    same(identity["report"], {
        "check": "23b-counted-coverage-v1",
        "passes": [{"changed_functions": ["xiao_entry"],
                    "functions": [{"changed": True, "eligible": True, "function": "xiao_entry",
                                   "reason": "", "transformations": 1}], "pass": "sub"}],
    }, "identity report")
    tools = identity["tools"]
    same(tools["manifest_variant"], "23b-observer-v1", "identity manifest variant")
    same(tools["parameters_version"], 1, "identity parameters version")
    same(tools["llvm"], "23.1.7", "identity LLVM version")
    same(tools["host"], "linux-x86_64", "identity host")
    same(tools["budget"], "23c-128x-64MiB-300s-1GiB-v1", "identity build budget")
    same(tools["environment_assumption"], "23b-trusted-local-r3-accepted-v1", "identity environment assumption")
    same(tools["path_protection"], "best-effort-not-immutable-execution-proof", "identity path protection")
    same(tools["patches"], ["f54a85cd868fb7717d25e1a6ca3d8bac07d86aeefbcb05634dd78cc321ae6c2b",
                            "59848628553611302b3f3517b2670538698e99ebe2517389e9d236c1f8e5e329"],
         "identity patches")
    same(len(tools["files"]), len(manifest["files"]), "identity material count")
    for row, expected in zip(tools["files"], manifest["files"]):
        require(row["role"] == expected["role"] and row["sha256"] == expected["sha256"]
                and row["path_protection"] == "proof-unavailable-or-writable-trusted-local-assumption",
                "identity material differs")
    links = identity["runtime_link_inputs"]
    names = ["libc.so", "libdl.a", "libgcc_s.so", "libm.so", "libpthread.a", "librt.a", "libutil.a"]
    expected_search = {"files": [{"name": name, "sha256": NATIVE_INPUT_RECORDS[name][1]} for name in names]}
    same(links["sdk_crt_search_inputs"], [expected_search], "identity search inventory")
    same(links["archives"], [{"sha256": EXTRA_MATERIALS[RUNTIME][1], "references": [], "residual": None}],
         "identity runtime archive")
    expected_native = []
    for name in NATIVE_STATIC_LIB_NAMES:
        filename = f"lib{name}.so" if f"lib{name}.so" in NATIVE_INPUT_RECORDS else f"lib{name}.a"
        expected_native.append({"argument": f"-l{name}",
                                "input": {"sha256": NATIVE_INPUT_RECORDS[filename][1],
                                          "references": [], "residual": None}})
    same(links["native"], expected_native, "identity native libraries")
    expected_before = [{"sha256": EXTRA_MATERIALS[path][1], "references": [], "residual": None}
                       for path in manifest["link_inputs_before"]]
    expected_after = [{"sha256": EXTRA_MATERIALS[path][1], "references": [], "residual": None}
                      for path in manifest["link_inputs_after"]]
    same(links["before"], expected_before, "identity before inputs")
    same(links["after"], expected_after, "identity after inputs")
    same(links["components"], ["containers", "rc", "value", "weak"], "identity runtime components")
    success = unique_json(files["baseline.success.json"])
    same(sorted(success), ["domain", "exe_sha256", "identity", "key", "map_sha256", "success"],
         "baseline success cache fields")
    require(success["domain"] == DOMAIN and success["key"] == key
            and digest_hex(success["exe_sha256"]) and success["identity"] == identity
            and success["success"] is True and success["map_sha256"] is None,
            "baseline success cache record differs")
    exe_sha = success["exe_sha256"]
    expected_success = canonical({
        "domain": DOMAIN, "key": key, "exe_sha256": exe_sha, "identity": identity,
        "success": True, "map_sha256": None,
    }) + b"\n"
    same(files["baseline.success.json"], expected_success, "baseline success cache bytes")
    same(summary["fixture_source"], {"path": NATIVE_PREFIX, "sha256": sha(prefix_bytes),
                                     "bytes": len(prefix_bytes)}, "fixture prefix")
    return payload, identity, exe_sha


def check_snapshot(value, identity_key, exe_sha, min_exe_bytes):
    same(sorted(value), ["cache", "exe", "residue"], "snapshot fields")
    same(value["residue"], [], "snapshot residue")
    exe = value["exe"]
    if exe is not None:
        same(sorted(exe), ["bytes", "identity_sha256", "mode", "mtime_ns", "sha256"], "snapshot EXE fields")
        require(exe["sha256"] == exe_sha and positive(exe["bytes"])
                and exe["identity_sha256"] == identity_key and positive(exe["mtime_ns"])
                and exe["mode"] == 0o755, "snapshot EXE differs")
        require(exe["bytes"] >= min_exe_bytes, "snapshot EXE too short for ELF and embedded identity")
        archived_exe = archived_capture()["records"][0]["after"]["exe"]
        if exe_sha == archived_exe["sha256"]:
            same(exe["bytes"], archived_exe["bytes"], "known EXE size")
    for name, row in value["cache"].items():
        require(isinstance(name, str) and ".." not in Path(name).parts, "cache key differs")
        if "mode" in row and "mtime_ns" in row and len(row) == 2:
            require(row["mode"] == 0o755 and positive(row["mtime_ns"]), "cache directory metadata differs")
        else:
            same(sorted(row), ["bytes", "mode", "mtime_ns", "sha256"], f"cache file fields: {name}")
            require(positive(row["bytes"]) and digest_hex(row["sha256"])
                    and row["mtime_ns"] > 0 and row["mode"] in (0o644, 0o755),
                    "cache file metadata differs")
            if name == f"{DOMAIN}/{identity_key}/artifact":
                require(exe is not None and row["sha256"] == exe_sha and row["bytes"] == exe["bytes"],
                        "success cache metadata differs")


def trace_time_ns(value):
    seconds, micros = value.split(".")
    return int(seconds) * 10**9 + int(micros) * 1_000


def read_trace_events(files, row, filters):
    case = row["case"]
    data = files[f"{case}.trace.gz.b64"]
    require(data.endswith(b"\n") and data.count(b"\n") == 1, "trace evidence line differs")
    compressed = base64.b64decode(data.strip(), validate=True)
    require(base64.b64encode(compressed) + b"\n" == data, "trace evidence line differs")
    with gzip.GzipFile(fileobj=io.BytesIO(compressed)) as stream:
        raw = stream.read(MAX_DECODED + 1)
    require(0 < len(raw) <= MAX_DECODED and raw.endswith(b"\n") and b"\r" not in raw,
            "trace size or line endings differ")
    canonical_gz = gzip.compress(raw, compresslevel=9, mtime=0)
    # gzip.compress may use a different OS byte across platforms.
    require(compressed[:9] == canonical_gz[:9] and compressed[10:] == canonical_gz[10:]
            and compressed[9] in (canonical_gz[9], 0xFF, 0x03),
            "trace evidence bytes are not canonical gzip+base64")
    meta = row["trace"]
    same(sorted(meta), ["lines", "raw_bytes", "sha256"], "trace metadata fields")
    same(meta, {"raw_bytes": len(raw), "sha256": sha(raw), "lines": raw.count(b"\n")}, "trace metadata")
    events, last_end = [], {}
    detached_tids = set()
    syscalls = set(TRACE_SYSCALLS.split(","))
    for line in raw.decode("utf-8").splitlines():
        require("<unfinished" not in line and "resumed>" not in line,
                "trace contains an unrecombined syscall line")
        detached = TRACE_DETACHED.fullmatch(line)
        if detached:
            tid, stamp = detached.groups()
            duration = "0.000000"
        else:
            match = TRACE_LINE.fullmatch(line)
            require(match is not None, "unparsed trace line")
            tid, stamp, syscall, args, result, duration = match.groups()
            require(syscall in syscalls, "unexpected traced syscall")
        tid, start = int(tid), trace_time_ns(stamp)
        end = start + trace_time_ns(duration)
        require(tid > 0 and row["epoch_start_ns"] <= start <= end <= row["epoch_end_ns"],
                "trace event outside the recorded case time window")
        require(tid not in detached_tids, f"trace record after detached marker for TID {tid}")
        require(start >= last_end.get(tid, 0),
                "trace syscall start precedes prior completion in one thread")
        last_end[tid] = end
        if detached:
            detached_tids.add(tid)
            continue
        paths = paths_of(args) | paths_of(result)
        require(paths & filters, "trace syscall does not refer to a filtered path")
        events.append({"tid": tid, "start": start, "end": end, "syscall": syscall,
                       "args": args, "result": result, "paths": paths})
    return events


def statx_top_level_fields(text):
    fields = {}
    closing = []
    pairs = {"{": "}", "[": "]", "(": ")"}
    start = 0
    for match in STATX_FIELD_TOKENS.finditer(text + ","):
        token = match[0]
        require(token not in ('"', "'"), "unterminated quoted statx metadata")
        if token in pairs:
            closing.append(pairs[token])
        elif token in ("}", "]", ")"):
            require(closing and closing.pop() == token, "unbalanced statx metadata")
        elif token == "," and not closing:
            end = match.start()
            field = text[start:end].strip()
            start = end + 1
            if field == "..." and end == len(text):
                continue
            name, separator, value = field.partition("=")
            require(separator and re.fullmatch(r"[a-zA-Z_][a-zA-Z0-9_]*", name) and value,
                    "invalid top-level statx field")
            require(name not in fields, f"duplicate top-level statx field: {name}")
            fields[name] = value.strip()
    require(not closing, "unbalanced statx metadata")
    return fields


def check_fixture_statx(event, path, cwd, size, fd=None):
    call = STATX_ARGS.fullmatch(event["args"])
    require(event["result"] == "0" and call is not None, "fixture statx did not return successful metadata")
    flags = call["flags"]
    if fd is None:
        require(call["base"] == "AT_FDCWD" and call["base_path"] in (None, cwd) and call["path"] == path
                and flags in ("AT_STATX_SYNC_AS_STAT", "AT_STATX_SYNC_AS_STAT|AT_SYMLINK_NOFOLLOW"),
                "fixture statx pathname or flags differ")
    else:
        require(call["base"] == fd and call["base_path"] == path and call["path"] == ""
                and flags == "AT_STATX_SYNC_AS_STAT|AT_EMPTY_PATH",
                "fixture fd metadata differs from the open descriptor")
    fields = statx_top_level_fields(call["fields"])
    require("stx_mask" in fields, "fixture statx must return one stx_mask at the top level")
    mask = 0
    for flag in fields["stx_mask"].split("|"):
        if flag in STATX_FLAGS:
            mask |= STATX_FLAGS[flag]
        else:
            require(re.fullmatch(r"0x[0-9a-fA-F]{1,8}", flag), "invalid fixture statx mask")
            mask |= int(flag, 16)
    require(mask & 0x201 == 0x201, "fixture statx mask must include STATX_TYPE and STATX_SIZE")
    require(re.fullmatch(r"S_IFREG(?:\|0[0-7]{3})?", fields.get("stx_mode", "")),
            "fixture statx did not return regular file metadata")
    require(fields.get("stx_size") == str(size),
            "fixture statx size differs from the exact logical length")
    return flags == "AT_STATX_SYNC_AS_STAT"


def fixture_metadata(events, path, cwd, size):
    return [event for event in events if event["syscall"] == "statx"
            and event["args"].startswith("AT_FDCWD") and check_fixture_statx(event, path, cwd, size)]


def is_path_metadata(event):
    return (event["syscall"] in PATH_METADATA_CALLS
            or event["syscall"] in AT_METADATA_CALLS and event["args"].startswith("AT_FDCWD"))


def check_fixture_reads(events, path, cwd, size, label, size_diagnosis):
    operations = [event for event in events if not is_path_metadata(event)]
    opens = [event for event in operations if event["syscall"] in OPEN_CALLS]
    require(len(opens) == 1, f"{label} open count differs")
    opening = opens[0]
    fd = re.fullmatch(rf"([0-9]+)<{re.escape(path)}>", opening["result"])
    require(opening["syscall"] == "openat" and fd is not None and re.fullmatch(
        rf'AT_FDCWD(?:<{re.escape(cwd)}>)?, "{re.escape(path)}", O_RDONLY\|O_CLOEXEC', opening["args"]),
        f"{label}: expected a successful read-only openat")
    require(len(operations) >= 4 and operations[0] is opening and operations[-1]["syscall"] == "close"
            and all(event["tid"] == opening["tid"] for event in operations),
            f"{label}: fixture descriptor lifecycle differs")
    descriptor = f"{fd[1]}<{path}>"
    closing = operations[-1]
    require(closing["args"] == descriptor and closing["result"] == "0", f"{label}: fixture close differs")
    metadata = operations[1]
    require(metadata["syscall"] == "statx", f"{label}: open descriptor metadata missing")
    check_fixture_statx(metadata, path, cwd, size, fd[1])

    offset = 0
    reads = operations[2:-1]
    read_args = re.compile(rf'{re.escape(descriptor)}, ""(?:\.\.\.)?, ([0-9]+)')
    for index, event in enumerate(reads):
        args = read_args.fullmatch(event["args"])
        require(event["syscall"] == "read" and args is not None
                and re.fullmatch(r"[0-9]+", event["result"]), f"{label}: read does not use the open descriptor")
        requested, returned = int(args[1]), int(event["result"])
        require(0 < requested <= 64 * 1024 and returned <= requested,
                f"{label}: read result exceeds the requested length")
        if index == len(reads) - 1:
            require(returned == 0 and offset == size, size_diagnosis)
        else:
            require(returned > 0 and offset + returned <= size, size_diagnosis)
        offset += returned
    return opening, closing


def check_trace_rows(files, summary, row):
    run, case, cwd = summary["run_dir"], row["case"], row["cwd"]
    core = f"{run}/target/debug/xiao-core"
    fixtures = fixture_paths(run, case)
    events = read_trace_events(files, row, {core, *fixtures})
    executions = [event for event in events if event["syscall"] in ("execve", "execveat")]
    require(len(executions) == 1 and executions[0]["syscall"] == "execve" and executions[0]["result"] == "0"
            and re.fullmatch(rf'"{re.escape(core)}", \[\.\.\.\], 0x[0-9a-f]+ /\* [0-9]+ vars? \*/',
                             executions[0]["args"]), "candidate core execve is missing or ambiguous in trace")
    execution = executions[0]
    rss = row["rss"]
    require(execution["tid"] == rss["core_pid"], "candidate core execve does not match the sampled core PID")
    require(execution["end"] <= row["epoch_start_ns"] + rss["last_sample_ns"],
            "candidate core execve is after the RSS sampling window")
    core_tids = set(rss["core_tids"])
    core_events = []
    for event in events:
        if not event["paths"].intersection(fixtures):
            continue
        if event["tid"] in core_tids:
            require(event["start"] >= max(execution["end"], row["epoch_start_ns"] + rss["first_sample_ns"]),
                    "candidate fixture call precedes core execution or the RSS sampling window")
            core_events.append(event)
        else:
            require(event["end"] <= execution["start"] and is_path_metadata(event),
                    "fixture event does not belong to a sampled core thread")
    if case == "standalone-over":
        fixture = fixtures[0]
        require(not any(event["syscall"] in OPEN_CALLS for event in core_events),
                "standalone fixture was opened instead of rejected by metadata")
        require(not any(event["syscall"] in READ_CALLS for event in core_events), "standalone fixture was read")
        require(all(is_path_metadata(event) for event in core_events),
                "unexpected standalone fixture access")
        require(fixture_metadata(core_events, fixture, cwd, LIMIT + 1),
                "standalone fixture metadata length rejection witness missing")
    else:
        script, leaf = fixtures
        script_events = [event for event in core_events if script in event["paths"]]
        leaf_events = [event for event in core_events if leaf in event["paths"]]
        require(script_events and leaf_events, "script or leaf fixture absent from trace")
        script_open, script_close = check_fixture_reads(
            script_events, script, cwd, len(SCRIPT), "script", "script read bytes differ")
        require(all(event["end"] <= script_open["start"] for event in leaf_events if event["syscall"] in READ_CALLS),
                "leaf reads occurred during script expansion")
        leaf_open, leaf_close = check_fixture_reads(
            leaf_events, leaf, cwd, LIMIT + 1, "inventory leaf", "inventory leaf read size differs")
        require(leaf_close["end"] <= script_open["start"],
                "search inventory did not finish reading the leaf before script expansion")
        script_stats = fixture_metadata(script_events, script, cwd, len(SCRIPT))
        leaf_stats = fixture_metadata(leaf_events, leaf, cwd, LIMIT + 1)
        require(any(event["end"] <= leaf_open["start"] for event in leaf_stats)
                and any(event["end"] <= script_open["start"] for event in script_stats),
                "following metadata checks before fixture opens are missing")
        require(any(event["start"] >= script_close["end"] for event in leaf_stats),
                "script expansion length-check metadata witness missing")
    return {"events": len(events), "tids": len({event["tid"] for event in events})}


def paths_of(text):
    found = {match for match in re.findall(r'"([^"]*)"', text) if match.startswith("/")}
    found.update(match for match in re.findall(r"<(/[^>]*)>", text))
    return found


def check_case(files, summary, manifest, row, payload, identity, exe_sha, candidate):
    run, case = summary["run_dir"], row["case"]
    work, scratch = f"{run}/cli", f"{run}/scratch"
    key = sha(payload)
    paths = {item["role"]: item["path"] for item in manifest["files"]}
    expected_keys = {"case", "argv", "launched_argv", "cwd", "env", "exit", "code", "stage",
                     "request_id", "traced", "stdout", "stderr", "status", "cache_hit", "elapsed_ns",
                     "epoch_start_ns", "epoch_end_ns", "rss", "fixtures_before", "fixtures_after",
                     "inventory_logical_bytes", "before", "after", "identity_sha256_before",
                     "identity_sha256", "exe_sha256_before", "exe_sha256", "candidate_core",
                     "trace", "run"}
    if case in REJECTIONS:
        expected_keys |= {"protected", "cache_unchanged", "exe_unchanged", "no_ir_or_staging"}
    same(sorted(row), sorted(expected_keys), f"{case} record fields")
    fixtures = fixture_paths(run, case)
    req_id = request_id(run, case)
    require(row["cwd"] == work and row["request_id"] == req_id, f"{case}: cwd or request ID differs")
    checkout = summary["checkout_path"]
    same(row["argv"], [BUN, "--preload", f"{checkout}/{PRELOAD}", f"{checkout}/{CLI}", *BUILD_ARGS],
         f"{case} Bun argv")
    same(row["traced"], bool(fixtures), f"{case} trace flag")
    if fixtures:
        filters = [arg for path in [f"{run}/target/debug/xiao-core", *fixtures] for arg in ["-P", path]]
        expected_launched = [
            LOADER, "--library-path", f"{scratch}/strace/{STRACE_LIBS}", f"{scratch}/strace/usr/bin/strace",
            "-ff", "-qq", "-ttt", "-T", "-s", "0", "-y", "-e", f"trace={TRACE_SYSCALLS}",
            "-e", "signal=none", *filters, "-o", f"{scratch}/{case}.trace", *row["argv"],
        ]
    else:
        expected_launched = row["argv"]
    same(row["launched_argv"], expected_launched, f"{case} traced argv")
    expected_runtime = fixtures[0] if fixtures else RUNTIME
    same(row["env"], {
        "HOME": "/root", "PATH": "/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin",
        "LANG": "C.UTF-8", "LC_ALL": "C.UTF-8", "TMPDIR": scratch, "NO_COLOR": "1",
        "XIAO_HOME": f"{work}/home", "XIAO_CORE_PATH": f"{run}/target/debug/xiao-core",
        "XIAO_CLANG": paths["clang"], "XIAO_LLVM_AS": paths["llvm-as"], "XIAO_LLC": paths["llc"],
        "XIAO_OPT": paths["opt"], "XIAO_RUSTC": RUSTC,
        "XIAO_RUNTIME_LIBRARY": expected_runtime, REQUEST_ENV: req_id,
    }, f"{case} environment")
    same(row["candidate_core"], candidate, f"{case} candidate core")
    require(positive(row["elapsed_ns"]) and row["elapsed_ns"] <= CLI_TIMEOUT * 10**9, f"{case}: elapsed time differs")
    start, end = row["epoch_start_ns"], row["epoch_end_ns"]
    require(positive(start) and positive(end) and source_epoch_ns() <= start <= end
            and abs(end - start - row["elapsed_ns"]) <= POLL_NS,
            f"{case}: epoch timing differs")
    resources = row["rss"]
    same(sorted(resources), ["core_peak_kib", "core_pid", "core_tids", "first_sample_ns",
                             "last_sample_ns", "processes", "samples", "sleep_ns", "traced",
                             "tree_peak_kib"], f"{case} RSS fields")
    require(resources["sleep_ns"] == POLL_NS and resources["traced"] is bool(fixtures),
            f"{case}: RSS method differs")
    require(positive(resources["samples"]) and resources["samples"] <= row["elapsed_ns"] // POLL_NS + 2,
            f"{case}: RSS sample count exceeds elapsed time and sleep interval")
    first_sample, last_sample = resources["first_sample_ns"], resources["last_sample_ns"]
    require(type(first_sample) is int and type(last_sample) is int
            and 0 <= first_sample <= last_sample <= row["elapsed_ns"],
            f"{case}: invalid RSS sample timing")
    require(last_sample - first_sample >= (resources["samples"] - 1) * POLL_NS,
            f"{case}: sample count exceeds RSS sample window")
    require(positive(resources["tree_peak_kib"]) and positive(resources["core_peak_kib"])
            and resources["tree_peak_kib"] >= resources["core_peak_kib"], f"{case}: RSS peak differs")
    processes = resources["processes"]
    require(processes, f"{case}: process RSS rows missing")
    for process in processes:
        same(sorted(process), ["image", "peak_kib", "pid", "samples"], f"{case} process RSS fields")
        require(positive(process["pid"]) and positive(process["samples"]) and positive(process["peak_kib"])
                and isinstance(process["image"], str) and process["image"].startswith("/"),
                f"{case}: process RSS metadata differs")
    process_keys = {(process["pid"], process["image"]) for process in processes}
    require(len(process_keys) == len(processes), f"{case}: duplicate RSS process record")
    samples_by_pid = Counter()
    peaks_by_pid = {}
    for process in processes:
        pid = process["pid"]
        samples_by_pid[pid] += process["samples"]
        peaks_by_pid[pid] = max(peaks_by_pid.get(pid, 0), process["peak_kib"])
    require(max(samples_by_pid.values()) <= resources["samples"], f"{case}: process samples exceed RSS polls")
    core_rows = [process for process in processes
                 if process["image"] == f"{run}/target/debug/xiao-core"]
    require(len(core_rows) == 1 and core_rows[0]["pid"] == resources["core_pid"]
            and core_rows[0]["peak_kib"] == resources["core_peak_kib"],
            f"{case}: expected one observed candidate core")
    require(resources["tree_peak_kib"] >= max(peaks_by_pid.values()),
            f"{case}: tree RSS peak below a process peak")
    require(resources["tree_peak_kib"] <= sum(peaks_by_pid.values()),
            f"{case}: tree RSS peak exceeds sum of process peaks by PID")
    tids = resources["core_tids"]
    require(isinstance(tids, list) and all(positive(tid) for tid in tids)
            and tids == sorted(set(tids)) and resources["core_pid"] in tids
            and not (set(tids) - {resources["core_pid"]}).intersection(samples_by_pid),
            f"{case}: core thread list differs")
    require(any(process["image"] == BUN for process in processes), f"{case}: Bun process missing")
    stdout = files[f"{case}.stdout.log"]
    stderr = files[f"{case}.stderr.log"]
    require(row["stdout"] == stdout.decode() and row["stderr"] == stderr.decode(), f"{case}: row streams differ")
    require(stderr == b"" and stdout.count(b"\n") == 1 and stdout.endswith(b"\n"),
            f"{case}: expected one JSON line and empty stderr")
    response = unique_json(stdout)
    same(response["request_id"], req_id, f"{case} request ID")
    same(response["exit_code"], row["exit"], f"{case} response exit")
    run_log = files[f"{case}.run.stdout.log"]
    run_err = files[f"{case}.run.stderr.log"]
    require(run_log == b"1\n" and run_err == b"", f"{case}: executable stdout/stderr differs")
    same(row["run"], {"argv": [f"{work}/sub-iterator"], "cwd": work, "exit": 0,
                      "stdout_hex": "310a", "stderr_hex": "",
                      "elapsed_ns": row["run"]["elapsed_ns"]}, f"{case} executable run")
    require(positive(row["run"]["elapsed_ns"]) and row["run"]["elapsed_ns"] <= 15 * 10**9,
            f"{case}: executable run timing differs")
    min_exe_bytes = 64 + len(MAGIC) + 8 + len(payload) + 64
    check_snapshot(row["before"], key, exe_sha, min_exe_bytes)
    check_snapshot(row["after"], key, exe_sha, min_exe_bytes)
    if row["before"]["exe"] is not None:
        require(source_epoch_ns() <= row["before"]["exe"]["mtime_ns"] <= start, f"{case}: prior EXE mtime differs")
    cache_names = {"xiao.obfuscation.v1", f"xiao.obfuscation.v1/{key}",
                   f"xiao.obfuscation.v1/{key}/artifact", f"xiao.obfuscation.v1/{key}/success.json"}
    if case == "baseline-miss":
        same(row["before"], {"exe": None, "cache": {}, "residue": []}, f"{case}: clean miss state")
        require(row["identity_sha256_before"] is None and row["exe_sha256_before"] is None,
                f"{case}: prior identity differs")
        require(set(row["after"]["cache"]) == cache_names, f"{case}: unexpected cache files")
    else:
        require(row["before"]["exe"] is not None
                and row["identity_sha256_before"] == key and row["exe_sha256_before"] == exe_sha
                and set(row["before"]["cache"]) == cache_names,
                f"{case}: prior identity differs")
    require(row["identity_sha256"] == key and row["exe_sha256"] == exe_sha, f"{case}: EXE/identity differs")
    if case in REJECTIONS:
        same(sorted(response), ["error", "exit_code", "report", "request_id", "type"],
             f"{case} CLI rejection fields")
        same(sorted(response["error"]), ["code", "details", "message", "message_id", "next_step",
                                         "phase", "text"], f"{case} CLI rejection error fields")
        same(response, {
            "type": "error", "request_id": req_id,
            "error": {"code": ERROR_CODE, "message_id": "x11.driver.native_build",
                      "message": "混淆构建失败；本次未报告发布成功",
                      "text": "混淆构建失败；本次未报告发布成功",
                      "phase": STAGE, "next_step": None, "details": {}},
            "report": None, "exit_code": 2,
        }, f"{case} CLI rejection")
        require(row["exit"] == 2 and row["code"] == ERROR_CODE and row["stage"] == STAGE,
                f"{case}: rejection differs")
        same(row["before"], row["after"], f"{case}: publication or success cache changed")
        require(row["status"] == "rejected" and row["cache_hit"] is None
                and row["protected"] is row["cache_unchanged"] is row["exe_unchanged"]
                is row["no_ir_or_staging"] is True, f"{case}: rejection protection differs")
        same(row["fixtures_before"], row["fixtures_after"], f"{case} before/after fixture")
        trace = check_trace_rows(files, summary, row)
        return {"trace": trace}
    same(sorted(response), ["artifact", "diagnostics", "events", "exit_code", "exit_name",
                           "metrics", "operation", "report", "request_id", "type", "value"],
         f"{case} CLI result fields")
    require(row["exit"] == 0 and row["code"] is None and row["stage"] is None
            and response["type"] == "result" and response["operation"] == "build"
            and response["exit_code"] == 0 and response["exit_name"] == "success"
            and response["diagnostics"] == [] and response["report"] is None
            and response["events"] == [] and response["metrics"] is None
            and response["artifact"] is None and sorted(response["value"]) == ["kind", "value"]
            and response["value"]["kind"] == "obfuscation",
            f"{case}: result differs")
    hit = case == "baseline-hit"
    require(row["status"] == "success" and row["cache_hit"] is hit, f"{case}: success flags differ")
    publication_value = response["value"]["value"]
    require(isinstance(publication_value, str), f"{case}: publication value is not encoded JSON")
    publication = unique_json(publication_value)
    expected_publication = {"cache_hit": hit, "domain": DOMAIN, "identity_sha256": key,
                            "parameters_version": 1, "passes": ["sub"],
                            "pipeline": identity["pipeline"], "published": True}
    same(publication, expected_publication, f"{case} publication token")
    same(publication_value, canonical(expected_publication).decode(), f"{case} publication encoding")
    if hit:
        require(row["before"]["cache"] == row["after"]["cache"]
                and row["before"]["exe"]["sha256"] == row["after"]["exe"]["sha256"]
                and row["before"]["exe"]["bytes"] == row["after"]["exe"]["bytes"]
                and row["before"]["exe"]["mode"] == row["after"]["exe"]["mode"]
                and row["after"]["exe"]["mtime_ns"] > row["before"]["exe"]["mtime_ns"],
                f"{case}: cache hit changed the publication or cache")
    require(start <= row["after"]["exe"]["mtime_ns"] <= end, f"{case}: published EXE mtime is outside the case window")
    require(set(row["after"]["cache"]) == cache_names, f"{case}: unexpected cache files")
    artifact_row = row["after"]["cache"][f"xiao.obfuscation.v1/{key}/artifact"]
    success_row = row["after"]["cache"][f"xiao.obfuscation.v1/{key}/success.json"]
    raw_success = files["baseline.success.json"][:-1]
    require(artifact_row["sha256"] == exe_sha
            and artifact_row["bytes"] == row["after"]["exe"]["bytes"]
            and success_row["sha256"] == sha(raw_success)
            and success_row["bytes"] == len(raw_success),
            f"{case}: success cache metadata differs")
    return {}


def check_fixture_rows(summary, manifest, base):
    run = summary["run_dir"]
    for row in summary["records"]:
        case = row["case"]
        fixtures = fixture_paths(run, case)
        values = row["fixtures_before"]
        require(values == row["fixtures_after"], f"{case}: fixture changed")
        require(len(values) == len(fixtures), f"{case}: fixture count differs")
        for value, path in zip(values, fixtures):
            require(value["path"] == path, f"{case}: fixture path differs")
            if Path(path).name == "referenced-input.a":
                same(sorted(value), ["allocated_bytes", "bytes", "mode", "mtime_ns", "path", "sha256"],
                     "script fixture fields")
                require(value["bytes"] == len(SCRIPT) and value["sha256"] == sha(SCRIPT)
                        and value["mode"] == 0o444 and value["mtime_ns"] > 0
                        and 0 < value["allocated_bytes"] <= 1 << 20, f"{case}: script fixture metadata differs")
            elif path.endswith(LEAF_NAME) or path.endswith("standalone-over.o"):
                same(sorted(value), ["allocated_bytes", "bytes", "first_data", "first_hole",
                                     "mode", "mtime_ns", "path", "prefix_sha256", "tail_is_hole"],
                     "sparse fixture fields")
                require(value["bytes"] == LIMIT + 1 and value["mode"] == 0o444
                        and value["mtime_ns"] > 0 and value["prefix_sha256"] == summary["fixture_source"]["sha256"]
                        and value["first_data"] == 0 and 0 < value["first_hole"] < LIMIT + 1
                        and value["tail_is_hole"] is True
                        and 0 < value["allocated_bytes"] <= 1 << 20,
                        f"{case}: sparse fixture metadata differs")
            else:
                raise ValueError(f"unexpected fixture path: {path}")
            require(source_epoch_ns() <= value["mtime_ns"] <= row["epoch_start_ns"],
                    f"{case}: fixture timestamp is outside the preparation window")
        expected_inventory = base + (LIMIT + 1 if case == "script-over" else 0)
        require(row["inventory_logical_bytes"] == expected_inventory
                and expected_inventory < INVENTORY_LIMIT, f"{case}: inventory logical bytes differ")


def check_cleanup(files, summary):
    run = summary["run_dir"]
    expected = {
        "run_dir": run, "removed": True,
        "paths": {name: {"path": f"{run}/{rel}", "removed": True}
                  for name, rel in CLEANUP_PATHS.items()},
        "leftovers": [], "shared_target": None,
    }
    same(unique_json(files["cleanup.json"]), expected, "cleanup receipt")
    same(summary["cleanup"], expected, "cleanup summary")


def check_validation(files):
    report = unique_json(files["validation.json"])
    same(sorted(report), ["commands", "git_status", "head"], "validation fields")
    same(report["head"], HEAD, "validation HEAD")
    same(report["git_status"], ["?? .codex-tmp/", f"?? {RECEIPT_PATH}/"], "validation Git status")
    same(sorted(report["commands"]), sorted(GATES), "validation command set")
    for name, command in GATES.items():
        row = report["commands"][name]
        same(sorted(row), ["argv", "exit", "stderr", "stdout"], f"{name} gate fields")
        same(row["argv"], command, f"{name} gate command")
        exit_code = 1 if name == "new-evidence-diff-check" else 0
        require(type(row["exit"]) is int and row["exit"] == exit_code, f"{name} gate exit differs")
        if name.startswith("check:"):
            require(row["stdout"] == "通过：未发现 A0 规则问题。\n"
                    and row["stderr"] == f"$ bun tools/repo-check/src/cli.ts {name.split(':')[1]}\n",
                    f"{name}: gate output differs")
        else:
            require(row["stdout"] == row["stderr"] == "", f"{name}: unexpected gate output")


def check_live(summary, offline_only):
    if offline_only:
        return {"status": "not_run", "reason": "offline-only requested"}
    if not (os.name == "posix" and platform.system() == "Linux"
            and "microsoft" in platform.release().lower()):
        return {"status": "not_run", "reason": "live WSL path and material checks require WSL"}
    run = summary["run_dir"]
    require(not os.path.lexists(run), "isolated run directory remains")
    require(all(not os.path.lexists(f"{run}/{rel}") for rel in CLEANUP_PATHS.values()), "run cleanup incomplete")
    for row in summary["fixed_materials"]:
        path = Path(row["path"])
        require(path.is_file() and file_sha(path) == row["sha256"]
                and path.stat().st_size == row["bytes"], f"live fixed material differs: {path}")
    for row in summary["prepare"]["private_root"].values():
        origin = Path(row["origin"])
        require(origin.is_file() and file_sha(origin) == row["sha256"]
                and origin.stat().st_size == row["bytes"], f"live native origin differs: {origin}")
    return {"status": "ok", "fixed_materials_hashed": len(summary["fixed_materials"]),
            "native_origins_hashed": len(summary["prepare"]["private_root"]), "run_removed": True}


def capture_digest(summary):
    captured = copy.deepcopy(summary)
    captured["artifacts"].pop("validation.json", None)
    # Current script copies were already bound to the trusted checkout. Rebuild the historical capture.
    original_support = archived_capture()["supporting_artifacts"]
    captured["supporting_artifacts"] = {
        name: original_support[name] for name in CAPTURE_SUPPORT}
    return sha(canonical(captured))


def check_receipt(receipt, skip_git_status=False, offline_only=False, raw_capture=False):
    require(__debug__, "verification requires Python without optimization")
    files = read_receipt(receipt)
    summary = unique_json(files["summary.json"])
    publication = not raw_capture
    same([summary["schema_version"], summary["batch"], summary["head"], summary["checkout_head"],
          summary["branch"], summary["complete"]],
         [2, BATCH, HEAD, HEAD, "codex/23a-ollvm-probe", True],
         "schema, batch, HEAD, branch or completion")
    run = summary["run_dir"]
    require(isinstance(run, str) and re.fullmatch(RUN_PATTERN, run) is not None,
            "invalid isolated run path")
    expected_checkout = archived_capture()["checkout_path"] if publication else checkout_wsl_path()
    same(summary["checkout_path"], expected_checkout, "checkout path")
    same(summary["platform_family"], "wsl-linux-x86_64", "platform family")
    require(isinstance(summary["platform"], str) and summary["platform"].startswith("Linux-")
            and "microsoft" in summary["kernel"].lower() and "wsl2" in summary["kernel"].lower()
            and "Ubuntu 26.04" in (summary["distribution"] or "")
            and re.fullmatch(r"\d+\.\d+\.\d+", summary["python"]) is not None
            and summary["bun"] == "1.4.5" and summary["bun_path"] == BUN,
            "invalid WSL environment")
    check_indexes(files, summary, publication)
    working_tree = check_git(skip_git_status)
    same(summary["limits"], LIMITS, "limits")
    same(summary["budget_policy"], BUDGET_POLICY, "budget policy")
    same(summary["measurement"], MEASUREMENT, "measurement")
    same(summary["not_run"], NOT_RUN, "not_run")
    manifest, build, candidate = check_build(files, summary)
    same(summary.get("core_after"), build["core"], "post-capture core metadata")
    check_fixed(summary, manifest, candidate, summary["prepare"]["inventory_base_bytes"])
    encoded_prefix = files["native-prefix.o.b64"]
    require(encoded_prefix.endswith(b"\n") and encoded_prefix.count(b"\n") == 1,
            "native fixture prefix line differs")
    prefix_bytes = base64.b64decode(encoded_prefix.strip(), validate=True)
    require(base64.b64encode(prefix_bytes) + b"\n" == encoded_prefix, "native prefix encoding differs")
    require(len(prefix_bytes) == EXTRA_MATERIALS[NATIVE_PREFIX][0]
            and sha(prefix_bytes) == EXTRA_MATERIALS[NATIVE_PREFIX][1],
            "native fixture prefix bytes differ")
    check_source(summary, manifest, candidate, prefix_bytes)
    check_warmup(summary, manifest)
    payload, identity, exe_sha = check_identity(files, summary, manifest, candidate, build, prefix_bytes)
    candidate_core = {"sha256": build["core"]["sha256"], "bytes": build["core"]["bytes"],
                      "manifest_sha256": summary["prepare"]["candidate_manifest_sha256"]}
    rows = summary["records"]
    require([row["case"] for row in rows] == list(CASES), "CLI case set or order differs")
    traces = {}
    for row in rows:
        result = check_case(files, summary, manifest, row, payload, identity, exe_sha, candidate_core)
        if "trace" in result:
            traces[row["case"]] = result["trace"]
    require(all(before["epoch_end_ns"] <= after["epoch_start_ns"] for before, after in zip(rows, rows[1:])),
            "CLI case time windows overlap or are out of order")
    check_fixture_rows(summary, manifest, summary["prepare"]["inventory_base_bytes"])
    miss, hit, over, script = rows
    same(miss["before"], {"exe": None, "cache": {}, "residue": []}, "clean miss state")
    same(hit["before"], miss["after"], "miss-to-hit state")
    same(over["before"], hit["after"], "hit-to-over state")
    same(script["before"], over["after"], "over-to-script state")
    check_cleanup(files, summary)
    if publication:
        check_validation(files)
        require(capture_digest(summary) == CAPTURE_SHA256,
                "published capture differs from the trusted capture digest")
    live = check_live(summary, offline_only)
    return {
        "status": "ok", "batch": BATCH, "head": HEAD, "cases": len(rows),
        "mode": "publication" if publication else "raw-capture",
        "artifacts_hashed": len(summary["artifacts"]),
        "supporting_artifacts_hashed": len(summary["supporting_artifacts"]),
        "archive_sha256": summary["archive"]["sha256"], "core_sha256": build["core"]["sha256"],
        "identity_sha256": sha(payload), "exe_sha256": exe_sha,
        "trace_events": traces, "git_worktree": working_tree,
        "offline": {"status": "ok"}, "live": live,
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
    except (ValueError, RuntimeError, OSError, KeyError, IndexError, TypeError, EOFError, zlib.error,
            subprocess.SubprocessError) as error:
        raise SystemExit(f"verification failed: {error}") from error
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
