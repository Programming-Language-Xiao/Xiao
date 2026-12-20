"""Verify 23C-R8-WIN-INVENTORY receipts, raw CLI logs, identities and cache.

Offline checks always run.  Live re-enumeration/re-hashing of the fixed Windows
roots, pinned materials, Runtime and removal of the temporary run directory run
only on Windows; on WSL/non-Windows they are reported as explicit not_run.
"""

import argparse
import base64
import gzip
import hashlib
import io
import json
import platform
from pathlib import Path, PurePosixPath, PureWindowsPath
import re
import shutil
import stat
import subprocess
import sys
import tarfile

sys.dont_write_bytecode = True

from prepare import VCVARS, build_script
from probe import (
    NOT_RUN,
    PRODUCTION_INPUTS,
    RECEIPT_SCRIPTS,
    REQUEST_ID_ENV,
    REQUEST_PRELOAD,
    RUN_NAME,
    candidate_manifest_bytes,
    check_input_commit,
    case_request_id,
)

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
HEAD = "23fb94a53fcea5f853c281175b1baee39d0b54e9"
EVIDENCE_COMMIT = "d9ef20cb9f247f40165d615f0a172bb1bb79af4c"
FIX16_COMMIT = "a0a101b4511b7b2db4f96f5bcee5cf0381cd0dc8"
FIX17_COMMIT = "497c232cbb6090162534fa579fe0c99039d10982"
BRANCH = "codex/23a-ollvm-probe"
MANIFEST = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json"
SOURCE = "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
CLI = "cli/ts/src/main.ts"
ARCHIVE_PATHS = [".cargo/config.toml", "core/rust", "stdlib"]
ARCHIVE_GIT_CONFIG = ["-c", "core.autocrlf=false", "-c", "core.eol=lf"]
TOOLCHAIN = "1.96.0-x86_64-pc-windows-msvc"
CARGO_ARGS = [
    "cargo", f"+{TOOLCHAIN}", "build", "--locked", "--offline",
    "--manifest-path", "core/rust/Cargo.toml", "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2",
]
BUILD_ARGS = ["build", "sub-iterator.xiao", "-o", "sub-iterator", "-O0", "-sub", "--obf-seed", "1", "--json"]
OUTPUT_NAME = "sub-iterator"
LLVM_DIR = "D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc"
RUNTIME = "D:/Temp/23c2b-fixture-windows/xiao_runtime.lib"
RUNTIME_SHA = "4c9e131d28e99b0145936381257a99653ad3a8547a2dd24aae7364f9e9e31cb7"
ARCHIVED_IDENTITY = "docs/DevDocs/assets/23c/entry-20261215/r8-revalidate-v2/windows-cli-retry/candidate.identity.json"
ARCHIVED_IDENTITY_SHA = "5ae6a47b1c475eef05f828fcb89c71fe80ccffc60452815fafe3a773896c788e"
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
LIMITS = {"roots": 64, "nodes": 20_000, "depth": 16, "bytes": 2**31}
REJECTIONS = {
    "inventory-entries": "identity-resource-budget",
    "inventory-depth": "identity-directory-depth",
    "inventory-bytes": "identity-resource-budget",
}
CASE_ORDER = [
    "baseline-miss", "baseline-hit", "inventory-entries", "inventory-depth",
    "inventory-bytes", "entries-depth-admit",
]
SUCCESS_CASES = {"baseline-miss", "baseline-hit", "entries-depth-admit"}
FIXED_FILES_PER_ROOT = [162, 8, 480, 15]
FIXED_TOTALS = {"nodes": 668, "files": 665, "directories": 3, "bytes": 955_074_140, "depth": 1}
SPARSE_NAME = "sparse-2gib-plus-1.bin"
EVIDENCE_LIMIT = 1024 * 1024
EMPTY_SHA = hashlib.sha256(b"").hexdigest()
TOOL_ENV = {"clang": "XIAO_CLANG", "llvm-as": "XIAO_LLVM_AS", "llc": "XIAO_LLC", "opt": "XIAO_OPT"}
PATH_ENV_KEYS = {
    "XIAO_CORE_PATH", "XIAO_RUNTIME_LIBRARY", "XIAO_CLANG", "XIAO_LLVM_AS", "XIAO_LLC",
    "XIAO_OPT", "TEMP", "TMP", "XIAO_HOME", "path_prefix",
}
ARCHIVED_LOGS = {
    "check-docs.log", "check-usedocs.log", "check-layout.log", "diff-check.log",
    "git-head.log", "git-status.log", "python-syntax-windows.log", "python-syntax-wsl.log",
    "verify-windows.log", "verify-wsl.log",
    "verify-regressions-windows.log", "verify-regressions-wsl.log",
}
ARCHIVED_SUPPORT = ARCHIVED_LOGS | set(RECEIPT_SCRIPTS) | {".gitattributes", "README.md", "commands.md"}
FIX16_LOGS = {
    "verify-fix16-windows.log", "verify-fix16-wsl.log", "verify-fix16-gates.log",
    "verify-fix16-regressions-windows.log", "verify-fix16-regressions-wsl.log",
}
FIX17_LOGS = {
    "verify-fix17-windows.log", "verify-fix17-wsl.log", "verify-fix17-gates.log",
    "verify-fix17-regressions-windows.log", "verify-fix17-regressions-wsl.log",
}
FIX17_SUPPORT = {".gitattributes", "probe.py", "prepare.py", "request-id.ts"}
# Pin format 1 supporting files independently of the receipt. The running
# verifier is the reference for its own copy, so it needs no recursive digest.
PINNED_SUPPORT_SHA256 = {
    "README.md": "a393e39e3035b9507bb1aef5f57e862ec5732c26a7b02e6ac008e530b544692a",
    "commands.md": "aecc9e0f9c1381f573b3839d91a95ac5d19dde9156f3d533851c66a8b78caa8f",
    "verify-regressions.py": "d0c8a39f3d3a04e4a52a82622b09adddf4b52abadb79a1f7139d13f85b9ab4c4",
}
REVIEW_FILES = {
    "docs/DevDocs/assets/23b/entry-20261213/review/README.md",
    "docs/DevDocs/assets/23b/entry-20261213/review/review.json",
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def sha256(path):
    with Path(path).open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def lf(data):
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def norm(value):
    return value.replace("\\", "/")


def unique_json(data):
    def unique_object(pairs):
        value = {}
        for key, entry in pairs:
            require(key not in value, f"duplicate JSON key: {key}")
            value[key] = entry
        return value

    return json.loads(data, object_pairs_hook=unique_object)


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def decode_payload(files, name):
    data = files[name]
    if name.endswith(".gz.b64"):
        return gzip.decompress(base64.b64decode(data))
    return data


def git(repo, *argv, timeout=240):
    result = subprocess.run(["git", "-C", str(repo), *argv], capture_output=True, timeout=timeout)
    require(result.returncode == 0, f"git {' '.join(argv[:6])} failed: "
            f"{result.stderr.decode('utf-8', 'replace')[:200]}")
    return result.stdout


def archived_evidence(name, commit=EVIDENCE_COMMIT):
    return git(REPO, "show", f"{commit}:{HERE.relative_to(REPO).as_posix()}/{name}")


def totals(entries):
    sizes = [entry["bytes"] for entry in entries if entry["bytes"] is not None]
    directories = [entry["name"] for entry in entries if entry["bytes"] is None]
    return {"nodes": len(entries), "files": len(sizes), "directories": len(directories),
            "bytes": sum(sizes), "depth": max((name.count("/") + 1 for name in directories), default=0)}


def inventory_sha(entries):
    return sha(json.dumps(entries, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def windows_inventory(root):
    import os
    import stat as stat_module

    root = Path(root)
    require(root.is_dir() and not root.lstat().st_file_attributes & stat_module.FILE_ATTRIBUTE_REPARSE_POINT,
            f"not an ordinary directory: {root}")
    entries = []
    for parent, directories, files in os.walk(root):
        for name in directories + files:
            path = Path(parent) / name
            metadata = path.lstat()
            require(not metadata.st_file_attributes & stat_module.FILE_ATTRIBUTE_REPARSE_POINT,
                    f"reparse point in fixed root: {path}")
            require(stat_module.S_ISDIR(metadata.st_mode) or stat_module.S_ISREG(metadata.st_mode),
                    f"special file in fixed root: {path}")
            rel = path.relative_to(root).as_posix()
            entries.append({"name": rel,
                            "bytes": metadata.st_size if stat_module.S_ISREG(metadata.st_mode) else None})
    return sorted(entries, key=lambda entry: entry["name"])


def read_receipt_files(receipt):
    root = receipt.resolve(strict=True)
    require(root.is_dir(), f"invalid receipt directory: {receipt}")
    files = {}
    for path in root.iterdir():
        name = path.name
        require(not any(char in name for char in "/\\:"), f"invalid receipt filename: {name}")
        metadata = path.lstat()
        require(stat.S_ISREG(metadata.st_mode)
                and not getattr(metadata, "st_file_attributes", 0) & stat.FILE_ATTRIBUTE_REPARSE_POINT
                and path.resolve(strict=True).parent == root, f"unexpected entry in receipt: {name}")
        require(metadata.st_size < EVIDENCE_LIMIT, f"evidence file too large: {name} ({metadata.st_size})")
        with path.open("rb") as stream:
            data = stream.read(EVIDENCE_LIMIT)
        require(len(data) < EVIDENCE_LIMIT, f"evidence file too large: {name} ({len(data)})")
        require(b"\r" not in data, f"CR byte found in evidence file: {name}")
        files[name] = data
    return files


def check_artifacts_and_files(files, summary, historical):
    expected_artifacts = {"candidate-windows.json", "fixed-roots.json", "build-command.txt",
                          "windows-core-build.log", "cleanup.json"}
    for record in summary.get("records", []):
        case = record["case"]
        for suffix in (".fixture.json", ".stdout.log", ".stderr.log",
                       ".run.stdout.log", ".run.stderr.log"):
            expected_artifacts.add(case + suffix)
        if case in SUCCESS_CASES:
            for key, suffix in (("identity_file", ".identity.json"), ("cache_receipt", ".success.json")):
                name = record.get(key)
                require(name in (case + suffix, case + suffix + ".gz.b64"), f"{case}: invalid {key} filename")
                expected_artifacts.add(name)
    index = summary.get("artifacts")
    require(isinstance(index, dict), "summary artifacts index missing")
    require(set(index) == expected_artifacts,
            f"artifact index set mismatch: missing={sorted(expected_artifacts - set(index))} "
            f"extra={sorted(set(index) - expected_artifacts)}")
    supporting = summary.get("supporting_artifacts")
    require(isinstance(supporting, dict), "supporting artifacts index missing")
    support_names = set(supporting)
    if historical:
        require(support_names == ARCHIVED_SUPPORT | FIX16_LOGS | FIX17_LOGS,
                "archived supporting artifacts index set mismatch")
    else:
        require(support_names == set(RECEIPT_SCRIPTS), "capture supporting artifacts index set mismatch")
    allowed = {"summary.json"} | set(index) | support_names
    unexpected = set(files) - allowed
    require(not unexpected, f"unexpected evidence files: {sorted(unexpected)}")
    missing = support_names - set(files)
    require(not missing, f"missing required evidence files: {sorted(missing)}")
    for name, digest_value in index.items():
        require(name in files, f"indexed artifact missing: {name}")
        require(sha(files[name]) == digest_value, f"artifact SHA-256 mismatch: {name}")
    expected_scripts = (historical["scripts"] if historical else
                        {name: supporting[name] for name in ("probe.py", "prepare.py")})
    require(summary.get("scripts") == expected_scripts, "recorded capture script SHA-256 values mismatch")
    for name in RECEIPT_SCRIPTS:
        require(sha(files[name]) == supporting[name] == sha256(HERE / name),
                f"receipt script SHA-256 mismatch: {name}")
    if historical is None:
        return

    for name in sorted(FIX17_SUPPORT & support_names):
        require(files[name] == archived_evidence(name, FIX17_COMMIT),
                f"supporting file differs from {FIX17_COMMIT[:8]}: {name}")
    for name, expected_sha in PINNED_SUPPORT_SHA256.items():
        if name in support_names:
            require(sha(files[name]) == expected_sha, f"pinned supporting file SHA-256 mismatch: {name}")
    for name, kind in (("check-docs.log", "docs"), ("check-usedocs.log", "usedocs"),
                       ("check-layout.log", "layout")):
        lines = files[name].decode("utf-8").splitlines()
        require(lines == [f"$ bun tools/repo-check/src/cli.ts {kind}", "通过：未发现 A0 规则问题。"],
                f"gate log lacks expected pass lines: {name}")
    require(files["diff-check.log"] == b"", "diff-check.log is not empty")
    for name in ("python-syntax-windows.log", "python-syntax-wsl.log"):
        require(files[name] == b"", f"{name} is not empty")
    head_log = files["git-head.log"].decode("utf-8")
    require(head_log.strip() == HEAD and head_log.endswith("\n"), "git-head.log does not record HEAD")
    status_log = files["git-status.log"].decode("utf-8")
    for line in status_log.splitlines():
        if line.strip():
            require(allowed_status_line(line),
                    f"git-status.log contains unexpected line: {line!r}")
    for name in sorted(ARCHIVED_LOGS):
        require(files[name] == archived_evidence(name),
                f"archived validation log differs from {EVIDENCE_COMMIT[:8]}: {name}")
    for name in sorted(FIX16_LOGS):
        require(files[name] == archived_evidence(name, FIX16_COMMIT),
                f"FIX16 log differs from {FIX16_COMMIT[:8]}: {name}")
    for name in sorted(FIX17_LOGS):
        require(files[name] == archived_evidence(name, FIX17_COMMIT),
                f"FIX17 log differs from {FIX17_COMMIT[:8]}: {name}")
    for name in sorted(support_names - set(RECEIPT_SCRIPTS)):
        require(sha(files[name]) == supporting[name], f"supporting artifact SHA-256 mismatch: {name}")


def allowed_status_line(line):
    """Allow untracked/staged evidence-dir entries and the pre-existing .codex-tmp/."""
    if line == "?? .codex-tmp/":
        return True
    if len(line) >= 4 and line[2] == " ":
        status, path = line[:2], line[3:]
        if all(char in " MADRCU?!" for char in status) and path.startswith(
                "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/"):
            return True
    return False


def check_git(summary, skip_git_status):
    git_bin = shutil.which("git")
    require(git_bin, "git executable not found")
    head = git(REPO, "rev-parse", "HEAD").decode().strip()
    check_input_commit(REPO, head, "current HEAD")
    if summary.get("checkout_head") != head:
        check_input_commit(REPO, summary.get("checkout_head"), "recorded checkout_head")
    if skip_git_status:
        return "input-commits-ok-worktree-status-and-diff-skipped"
    diff = subprocess.run(
        ["git", "-C", str(REPO), "-c", "core.safecrlf=false", "diff", "--quiet",
         "--no-ext-diff", head, "--", *PRODUCTION_INPUTS],
        capture_output=True, timeout=240,
    )
    require(diff.returncode == 0, "production inputs differ from working tree")
    status = git(REPO, "status", "--short").decode("utf-8", "replace")
    lines = [line for line in status.splitlines() if line.strip()]
    for line in lines:
        require(allowed_status_line(line) or (line.startswith(" M ") and line[3:] in REVIEW_FILES),
                f"git status contains unexpected change: {line!r}")
    return "input-commits-and-working-tree-ok"


def check_snapshot_and_manifest(files, summary, historical):
    archive = git(REPO, *ARCHIVE_GIT_CONFIG, "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS)
    archive_sha = sha(archive)
    manifest_bytes = git(REPO, "show", f"{HEAD}:{MANIFEST}")
    crlf_manifest = manifest_bytes.replace(b"\n", b"\r\n")
    require((REPO / MANIFEST).read_bytes() in (manifest_bytes, crlf_manifest),
            "repository manifest differs from HEAD")
    manifest = unique_json(manifest_bytes)
    snapshot = summary.get("snapshot", {})
    require(snapshot.get("head") == HEAD, "snapshot head mismatch")
    require(snapshot.get("archive_sha256") == archive_sha
            and snapshot.get("archive_sha256_canonical_lf") == archive_sha,
            "source archive SHA-256 mismatch")
    with tarfile.open(fileobj=io.BytesIO(archive)) as tar:
        archive_files = sum(1 for member in tar.getmembers() if member.isfile())
    require(snapshot.get("source_files_checked") == archive_files,
            f"archive file count mismatch: {snapshot.get('source_files_checked')} != {archive_files}")
    crlf_archive = git(REPO, "-c", "core.autocrlf=true", "archive", "--format=tar",
                       HEAD, "--", *ARCHIVE_PATHS)
    require(snapshot.get("archive_sha256_original_crlf") == sha(crlf_archive),
            "original CRLF archive SHA-256 mismatch")
    require(snapshot.get("original_manifest_sha256") == sha(manifest_bytes),
            "original manifest LF SHA-256 mismatch")
    disk_digest = snapshot.get("original_manifest_disk_sha256")
    require(disk_digest in (sha(manifest_bytes), sha(crlf_manifest)),
            "original manifest disk SHA-256 mismatch")
    if historical:
        require(disk_digest == historical["snapshot"]["original_manifest_disk_sha256"],
                "historical manifest disk SHA-256 differs from the archived receipt")
    require(snapshot.get("line_endings") == "LF", "snapshot line endings must be LF")
    require(summary.get("fixed_manifest_sha256") == sha(manifest_bytes),
            "fixed manifest SHA-256 mismatch")
    require(manifest.get("llvm") == "23.1.7" and manifest.get("host") == "windows-x86_64",
            "fixed manifest LLVM/host mismatch")
    fixed_roots = manifest.get("link_directories")
    require(len(fixed_roots) == 4 and len(set(fixed_roots)) == 4,
            f"expected 4 distinct fixed link_directories, found {len(fixed_roots)}")
    require(summary.get("candidate_manifest") == "candidate-windows.json",
            "candidate manifest must name candidate-windows.json inside the receipt")
    candidate_bytes = files["candidate-windows.json"]
    require(sha(candidate_bytes) == summary.get("candidate_manifest_sha256")
            == snapshot.get("candidate_manifest_raw_sha256"),
            "candidate manifest SHA-256 mismatch")
    require(sha(lf(candidate_bytes)) == snapshot.get("candidate_manifest_lf_sha256"),
            "candidate manifest LF SHA-256 mismatch")
    candidate = unique_json(candidate_bytes)
    run_dir = summary.get("run_dir", "")
    fixture_root = run_dir + "/fixture"
    expected_candidate = dict(manifest, link_directories=[fixture_root, *fixed_roots])
    changed = sorted(key for key in set(manifest) | set(candidate) if manifest.get(key) != candidate.get(key))
    require(changed == ["link_directories"], f"candidate manifest changed fields: {changed}")
    require(candidate == expected_candidate, "candidate manifest differs from expected fixture-root prepend")
    require(candidate_bytes == candidate_manifest_bytes(manifest_bytes, fixture_root),
            "candidate manifest bytes differ from pinned manifest with the fixture-root line inserted")
    manifest_diff = summary.get("manifest_diff", {})
    require(manifest_diff.get("only_field") == "link_directories"
            and manifest_diff.get("original") == fixed_roots
            and manifest_diff.get("candidate") == candidate["link_directories"]
            and manifest_diff.get("prepended_fixture_root") == fixture_root,
            "manifest_diff summary mismatch")
    require(summary.get("inventory", {}).get("roots") == candidate["link_directories"],
            "summary inventory roots mismatch")
    return manifest, candidate, fixed_roots, archive_sha


def check_fixed_roots(files, summary, fixed_roots):
    fixed = json.loads(files["fixed-roots.json"])
    require(isinstance(fixed, list) and len(fixed) == len(fixed_roots),
            "fixed-roots.json root list mismatch")
    combined = {"nodes": 0, "files": 0, "directories": 0, "bytes": 0, "depth": 0}
    files_per_root = []
    for item, root in zip(fixed, fixed_roots, strict=True):
        require(set(item) == {"root", "entries", "totals"} and item["root"] == root,
                f"fixed-roots.json root mismatch: {item.get('root')!r}")
        entries = item["entries"]
        require(isinstance(entries, list) and entries == sorted(entries, key=lambda entry: entry["name"]),
                f"fixed-roots entries not sorted: {root}")
        names = [entry["name"] for entry in entries]
        require(len(names) == len({name.casefold() for name in names}), f"duplicate fixed-root entry: {root}")
        directories = {PurePosixPath(entry["name"]) for entry in entries if entry["bytes"] is None}
        for entry in entries:
            require(set(entry) == {"name", "bytes"}, f"invalid fixed-root entry: {entry}")
            name = entry["name"]
            pure = PurePosixPath(name)
            require(not PureWindowsPath(name).anchor and "\\" not in name and pure.parts
                    and ".." not in pure.parts and pure.as_posix() == name, f"unsafe fixed name: {name}")
            require(pure.parent == PurePosixPath(".") or pure.parent in directories,
                    f"fixed-root missing parent directory: {root}/{name}")
            require(entry["bytes"] is None or (type(entry["bytes"]) is int and entry["bytes"] >= 0),
                    f"invalid fixed-root size: {entry}")
        recalculated = totals(entries)
        require(item["totals"] == recalculated, f"fixed-root totals mismatch: {root}")
        files_per_root.append(recalculated["files"])
        for key in ("nodes", "files", "directories", "bytes"):
            combined[key] += recalculated[key]
        combined["depth"] = max(combined["depth"], recalculated["depth"])
    require(files_per_root == FIXED_FILES_PER_ROOT,
            f"fixed root file counts mismatch: {files_per_root}")
    require(combined == FIXED_TOTALS,
            f"fixed root totals mismatch: {combined} != {FIXED_TOTALS}")
    require(summary.get("fixed_totals") == FIXED_TOTALS, "summary fixed_totals mismatch")
    inventory = summary.get("inventory", {})
    require(inventory.get("fixed_files_per_root") == FIXED_FILES_PER_ROOT,
            "summary fixed_files_per_root mismatch")
    require(inventory.get("files_per_root") == [0, *FIXED_FILES_PER_ROOT],
            "summary files_per_root mismatch")
    fixed_inventory = summary.get("fixed_inventory", {})
    require(fixed_inventory.get("file") == "fixed-roots.json"
            and fixed_inventory.get("files_per_root") == FIXED_FILES_PER_ROOT
            and fixed_inventory.get("totals") == FIXED_TOTALS,
            "summary fixed_inventory block mismatch")
    return fixed


def check_build_output(raw, run_dir, fields, warmup):
    lines = raw.splitlines()
    vc_bin = (PureWindowsPath(VCVARS.as_posix()).parents[2] / "Tools" / "MSVC" /
              fields["toolchain_vctools"] / "bin" / "Hostx64" / "x64")
    require(lines[0] == f"source_head {HEAD}" and lines[-1] == "cargo_exit 0",
            "build output source HEAD or cargo exit mismatch")
    expected = (
        ("source_head ", f"source_head {HEAD}"),
        ("[vcvarsall.bat]", "[vcvarsall.bat] Environment initialized for: 'x64'"),
        ("VCToolsVersion=", f"VCToolsVersion={fields['toolchain_vctools']}"),
        ("WindowsSDKVersion=", "WindowsSDKVersion=" + fields["toolchain_windows_sdk"] + "\\"),
        ("Cargo target: ", f"Cargo target: {PureWindowsPath(run_dir) / 'target'}"),
        ("clang version ", warmup["clang"]["first_line"]),
        ("Target: ", "Target: x86_64-pc-windows-msvc"),
        ("InstalledDir: ", f"InstalledDir: {PureWindowsPath(LLVM_DIR) / 'bin'}"),
        ("rustc ", fields["toolchain_rustc"]),
        ("commit-hash: ", "commit-hash: ac68faa20c58cbccd01ee7208bf3b6e93a7d7f96"),
        ("host: ", "host: x86_64-pc-windows-msvc"),
        ("release: ", "release: 1.96.0"),
        ("LLVM version: ", "LLVM version: 22.1.2"),
        ("cargo_exit ", "cargo_exit 0"),
    )
    for prefix, value in expected:
        require([line for line in lines if line.startswith(prefix)] == [value],
                f"build output {prefix.strip()} mismatch")
    require(lines.count("23.1.7") == 1, "build output llvm-config version mismatch")
    require(str(vc_bin / "link.exe") in lines and str(vc_bin / "cl.exe") in lines,
            "build output MSVC linker/compiler paths mismatch")
    require(sum(bool(re.fullmatch(r"\s+Finished .+ profile \[optimized \+ debuginfo\] target\(s\) in .+", line))
                for line in lines) == 1, "build output lacks successful Cargo completion")
    require("Compiling xiao-codegen-llvm" in raw or "Fresh xiao-codegen-llvm" in raw,
            "build output does not mention xiao-codegen-llvm")


def check_inputs_and_build(files, summary, manifest, historical):
    materials = {}
    for item in manifest["files"]:
        materials[item["path"]] = item["sha256"]
    require(len(manifest["files"]) == 95 and len(materials) == 95, "manifest fixed material list mismatch")
    recorded_materials = summary.get("materials_sha256", {})
    require(isinstance(recorded_materials, dict) and len(recorded_materials) == len(materials)
            and {norm(key): value for key, value in recorded_materials.items()} == materials,
            "materials_sha256 mapping mismatch")
    require(summary.get("fixed_materials_unchanged") is True, "fixed_materials_unchanged must be true")
    source = git(REPO, "show", f"{HEAD}:{SOURCE}")
    require((REPO / SOURCE).read_bytes() == source, "source file differs from HEAD")
    require(summary.get("source_sha256") == sha(source), "source SHA-256 mismatch")
    require(summary.get("source_path") == SOURCE, "source path mismatch")
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    plugin_hashes = [item["sha256"] for item in manifest["files"] if item["role"] == "plugin"]
    require(len(plugin_hashes) == 1 and summary.get("plugin_sha256") == plugin_hashes[0],
            "plugin SHA-256 mismatch")
    require(norm(summary.get("runtime_path", "")) == RUNTIME, "runtime path mismatch")
    require(summary.get("runtime_sha256") == RUNTIME_SHA, "runtime SHA-256 mismatch")
    require(summary.get("bun_path", "").lower().endswith("bun.exe"), "bun path mismatch")
    require(summary.get("bun") == "1.4.5", "unexpected bun version")

    build = summary.get("build", {})
    require(build.get("exit") == 0, "candidate build exit is not 0")
    require(isinstance(build.get("elapsed_seconds"), (int, float)) and build["elapsed_seconds"] > 0,
            "invalid build elapsed time")
    require(build.get("argv") == CARGO_ARGS, "build argv mismatch")
    run_dir = summary["run_dir"]
    command = build.get("command")
    require(isinstance(command, list) and len(command) == 4
            and PureWindowsPath(command[0]).is_absolute()
            and PureWindowsPath(command[0]).name.lower() == "cmd.exe"
            and command[1:3] == ["/d", "/c"] and norm(command[3]) == run_dir + "/build.cmd",
            "build wrapper argv mismatch")
    require(norm(build.get("cwd", "")) == run_dir + "/source", "build cwd mismatch")
    require(norm(build.get("target_dir", "")) == run_dir + "/target", "build target_dir mismatch")
    require(build.get("target_mode") == "isolated", "build target_mode must be isolated")
    require(build.get("target_reused_from_incomplete_attempt") is False,
            "build target must not be reused from an incomplete attempt")
    require(build.get("cargo_profile_dev_opt_level") == 1 and build.get("cargo_build_jobs") == 2,
            "build cargo profile/jobs mismatch")
    require(build.get("log") == "windows-core-build.log", "build log name mismatch")
    require(build.get("output_name") == OUTPUT_NAME, "build output_name mismatch")
    core_sha = summary.get("core_sha256")
    require(re.fullmatch(r"[0-9a-f]{64}", core_sha or ""), "invalid core SHA-256")
    require(build.get("core_sha256") == core_sha and build.get("core_machine") == 0x8664,
            "build core identity mismatch")
    require(type(build.get("core_bytes")) is int and build["core_bytes"] > 0, "invalid core size")

    log_bytes = files["windows-core-build.log"]
    log_text = log_bytes.decode("utf-8")
    header, sep, raw = log_text.partition("--- build output (LF-normalized) ---\n")
    require(sep and raw, "build log header separator missing")
    lines = header.splitlines()
    expected_lines = [
        "batch 23C-R8-WIN-INVENTORY",
        f"source_head {HEAD}",
        f"branch {BRANCH}",
        f"build_argv {json.dumps(CARGO_ARGS)}",
        f"build_cwd {run_dir}/source",
        f"target_dir {run_dir}/target",
        "target_mode isolated",
        "target_reused_from_incomplete_attempt false",
        f"elapsed_seconds {build['elapsed_seconds']}",
        "exit 0",
        f"core_sha256 {core_sha}",
        "core_machine 0x8664",
    ]
    require(lines[:len(expected_lines)] == expected_lines,
            f"build log header mismatch: {lines[:len(expected_lines)]}")
    fields = {}
    for line in lines[len(expected_lines):]:
        key, _, value = line.partition(" ")
        fields[key] = value
    require(len(lines) == len(expected_lines) + 4
            and set(fields) == {"toolchain_vctools", "toolchain_windows_sdk",
                                "toolchain_clang", "toolchain_rustc"}, f"build log toolchain header keys: {fields}")
    toolchain = summary.get("toolchain", {})
    require(toolchain.get("llvm") == "23.1.7" and toolchain.get("clang") == fields["toolchain_clang"],
            "toolchain clang mismatch")
    require(toolchain.get("vctools") == fields["toolchain_vctools"],
            "toolchain VC tools mismatch")
    require(toolchain.get("windows_sdk") == fields["toolchain_windows_sdk"],
            "toolchain Windows SDK mismatch")
    require(toolchain.get("rustc") == fields["toolchain_rustc"]
            == "rustc 1.96.0 (ac68faa20 2026-05-25)",
            "toolchain rustc mismatch")
    require(toolchain.get("bun") == summary.get("bun")
            and toolchain.get("python") == summary.get("python"), "toolchain bun/python mismatch")
    require(fields["toolchain_clang"] == "23.1.7", "clang must be 23.1.7")
    require(fields["toolchain_vctools"] == "14.52.37025", "unexpected VC tools version")
    require(fields["toolchain_windows_sdk"] == "10.0.28000.0", "unexpected Windows SDK version")
    warmup = summary.get("warmup", {})
    for key in ("clang", "llvm-as", "llc", "opt", "linker", "rustc", "clang-probe-compile",
                "clang-probe-link", "rustc-native-static-libs"):
        record = warmup.get(key)
        require(isinstance(record, dict) and record.get("exit") == 0
                and isinstance(record.get("elapsed_seconds"), (int, float))
                and record["elapsed_seconds"] > 0, f"warmup record invalid: {key}")
    require(all(warmup[key]["version"] == "23.1.7" for key in ("clang", "llvm-as", "llc", "opt", "linker")),
            "warmup LLVM tool version mismatch")
    require(warmup["clang"]["first_line"].startswith("clang version 23.1.7 "), "warmup clang output mismatch")
    require(warmup["rustc"]["version"] == toolchain["rustc"], "warmup rustc version mismatch")
    require(toolchain.get("llc") == "23.1.7" and toolchain.get("opt") == "23.1.7"
            and toolchain.get("linker") == "23.1.7", "summary toolchain LLVM tools mismatch")
    command_bytes = files["build-command.txt"]
    require(command_bytes == lf(build_script(run_dir)), "build-command.txt differs from expected build script")
    check_build_output(raw, run_dir, fields, warmup)
    if historical:
        require(sha(log_bytes) == historical["artifacts"]["windows-core-build.log"],
                "raw build log differs from the archived execution")
        require(sha(command_bytes) == historical["artifacts"]["build-command.txt"],
                "build command differs from the archived execution")
    return tools


def check_historical(summary, manifest):
    archived_bytes = git(REPO, "show", f"{HEAD}:{ARCHIVED_IDENTITY}")
    archived = json.loads(archived_bytes)
    require(sha(canonical(archived)) == ARCHIVED_IDENTITY_SHA,
            "archived Windows identity SHA-256 mismatch")
    ref = summary.get("historical_reference", {})
    require(ref == {
        "path": ARCHIVED_IDENTITY, "commit": HEAD, "sha256": ARCHIVED_IDENTITY_SHA,
        "file_sha256": sha(archived_bytes),
        "fixed_roots_equal": True, "tools_equal": True,
        "fixed_files_per_root": FIXED_FILES_PER_ROOT,
        "note": ("Baseline identity fixed roots and tools match the archived Windows candidate "
                 "identity from r8-revalidate-v2 at HEAD; offline tamper/drift reference."),
    }, "historical_reference summary mismatch")
    mapped = [(item["role"], item["sha256"]) for item in manifest["files"]]
    recorded = [(item["role"], item["sha256"]) for item in archived["tools"]["files"]]
    require(mapped == recorded and len(mapped) == 95,
            "archived tools.files does not match fixed manifest order/digests")
    require(all(item.get("path_protection") == "proof-unavailable-or-writable-trusted-local-assumption"
                for item in archived["tools"]["files"]), "unexpected archived path_protection")
    return archived


def check_state(value, label):
    require(isinstance(value, dict) and set(value) == {"exe_sha256", "cache_files", "ir_and_staging"},
            f"{label}: state shape mismatch")
    require(value["exe_sha256"] is None or re.fullmatch(r"[0-9a-f]{64}", value["exe_sha256"]),
            f"{label}: invalid exe SHA-256")
    require(value["ir_and_staging"] == [], f"{label}: IR or staging leftovers")
    require(isinstance(value["cache_files"], dict), f"{label}: cache_files not a dict")
    for name, meta in value["cache_files"].items():
        require(re.fullmatch(r"[0-9a-f]{64}/(?:success\.json|artifact)", name),
                f"{label}: unexpected cache entry name {name}")
        require(isinstance(meta, dict) and set(meta) == {"sha256", "bytes", "mtime_ns"},
                f"{label}: cache metadata shape mismatch for {name}")
        require(re.fullmatch(r"[0-9a-f]{64}", meta["sha256"]),
                f"{label}: invalid cache SHA-256 for {name}")
        require(type(meta["bytes"]) is int and meta["bytes"] > 0,
                f"{label}: invalid cache size for {name}")
        require(type(meta["mtime_ns"]) is int and meta["mtime_ns"] > 0,
                f"{label}: invalid cache mtime for {name}")


def expected_fixture_entries(case, fixed_nodes):
    if case in ("baseline-miss", "baseline-hit"):
        return []
    if case == "inventory-entries":
        return [{"name": f"empty-{index:05}.bin", "bytes": 0}
                for index in range(LIMITS["nodes"] + 1)]
    if case == "inventory-depth":
        names = ["/".join(f"d{level:02d}" for level in range(1, depth + 1))
                 for depth in range(1, LIMITS["depth"] + 2)]
        return [{"name": name, "bytes": None} for name in names]
    if case == "inventory-bytes":
        return [{"name": SPARSE_NAME, "bytes": LIMITS["bytes"] + 1}]
    empty_files = LIMITS["nodes"] - fixed_nodes - LIMITS["depth"]
    names = ["/".join(f"d{level:02d}" for level in range(1, depth + 1))
             for depth in range(1, LIMITS["depth"] + 1)]
    entries = [{"name": name, "bytes": None} for name in names]
    entries.extend({"name": f"empty-{index:05}.bin", "bytes": 0} for index in range(empty_files))
    return entries


def check_fixture(files, case, row, fixed_nodes):
    fixture = json.loads(files[f"{case}.fixture.json"])
    require(fixture == row.get("fixture"), f"{case}: fixture file differs from summary record")
    entries = sorted(expected_fixture_entries(case, fixed_nodes), key=lambda entry: entry["name"])
    calc_totals = totals(entries)
    for key, value in calc_totals.items():
        require(fixture.get(key) == value, f"{case}: fixture {key} {fixture.get(key)} != {value}")
    require(fixture.get("entries_sha256") == inventory_sha(entries),
            f"{case}: fixture entries SHA-256 mismatch")
    if case in ("baseline-miss", "baseline-hit"):
        require(set(fixture) == {"nodes", "files", "directories", "bytes", "depth", "entries_sha256"},
                f"{case}: unexpected baseline fixture fields")
    elif case == "inventory-entries":
        require(fixture == {**calc_totals, "entries_sha256": inventory_sha(entries),
                            "expected_stage": REJECTIONS[case], "entries": LIMITS["nodes"] + 1,
                            "max_entries": LIMITS["nodes"], "root_depth": 0},
                f"{case}: fixture metadata mismatch")
    elif case == "inventory-depth":
        deepest = "/".join(f"d{level:02d}" for level in range(1, LIMITS["depth"] + 2))
        require(fixture == {**calc_totals, "entries_sha256": inventory_sha(entries),
                            "expected_stage": REJECTIONS[case], "nested_directories": 17,
                            "deepest_depth": 17, "root_depth": 0, "max_depth": LIMITS["depth"],
                            "deepest_relative": deepest},
                f"{case}: fixture metadata mismatch")
    elif case == "inventory-bytes":
        require(fixture.get("expected_stage") == REJECTIONS[case] and fixture.get("root_depth") == 0,
                f"{case}: fixture stage/root metadata mismatch")
        require(set(fixture) == {"nodes", "files", "directories", "bytes", "depth",
                                 "entries_sha256", "sparse", "expected_stage", "root_depth"},
                f"{case}: unexpected fixture fields")
        sparse = fixture["sparse"]
        require(sparse.get("name") == SPARSE_NAME
                and sparse.get("st_size") == LIMITS["bytes"] + 1
                and sparse.get("allocated_bytes") == 0
                and sparse.get("lock_length") == LIMITS["bytes"] + 1
                and sparse.get("witness_read_winerror") == 33
                and sparse.get("witness_read_bytes") == 0
                and sparse.get("max_bytes") == LIMITS["bytes"]
                and type(sparse.get("file_attributes")) is int
                and sparse["file_attributes"] & 0x200,
                f"{case}: sparse fixture metadata mismatch: {sparse}")
    elif case == "entries-depth-admit":
        empty_files = LIMITS["nodes"] - fixed_nodes - LIMITS["depth"]
        require(fixture == {**calc_totals, "entries_sha256": inventory_sha(entries),
                            "nested_directories": LIMITS["depth"], "deepest_depth": LIMITS["depth"],
                            "root_depth": 0, "max_entries": LIMITS["nodes"],
                            "max_depth": LIMITS["depth"], "empty_files": empty_files,
                            "fixed_entries": fixed_nodes},
                f"{case}: fixture metadata mismatch")


def check_resources(case, row, bun, live_capture):
    resources = row.get("resources")
    require(isinstance(resources, dict), f"{case}: resources missing")
    require(resources.get("sleep_ms") == 25.0, f"{case}: RSS interval mismatch")
    require(type(resources.get("samples")) is int and resources["samples"] > 0,
            f"{case}: no RSS samples")
    require(type(resources.get("tree_sampled_peak_bytes")) is int
            and resources["tree_sampled_peak_bytes"] > 0, f"{case}: invalid RSS peak")
    bun_pid = resources.get("bun_pid")
    require(type(bun_pid) is int and bun_pid > 0,
            f"{case}: invalid bun pid")
    require(type(resources.get("observed_read_transfer_bytes")) is int
            and resources["observed_read_transfer_bytes"] >= 0, f"{case}: invalid read transfer counter")
    processes = resources.get("processes")
    require(isinstance(processes, list) and processes, f"{case}: process list empty")
    pids = {}
    for proc in processes:
        require(isinstance(proc, dict) and type(proc.get("pid")) is int and proc["pid"] > 0
                and isinstance(proc.get("exe"), str) and proc["exe"]
                and set(proc) <= {"pid", "exe", "peak_working_set_bytes", "read_operations", "read_transfer_bytes"}
                and ("read_operations" in proc) == ("read_transfer_bytes" in proc),
                f"{case}: invalid process record")
        require(proc["pid"] not in pids, f"{case}: duplicate observed PID {proc['pid']}")
        pids[proc["pid"]] = PureWindowsPath(proc["exe"]).name.lower()
        for key in ("peak_working_set_bytes", "read_operations", "read_transfer_bytes"):
            if key in proc:
                require(type(proc[key]) is int and proc[key] >= 0,
                        f"{case}: invalid process counter {key}")
    require(pids.get(bun_pid) == PureWindowsPath(bun).name.lower(),
            f"{case}: Bun PID is missing or has the wrong executable")
    require(list(pids) == sorted(pids), f"{case}: process list PID order mismatch")
    if live_capture:
        require(resources.get("process_count") == len(pids), f"{case}: process count mismatch")
    require(sum(proc.get("read_transfer_bytes", 0) for proc in processes) ==
            resources["observed_read_transfer_bytes"], f"{case}: process read counters differ from their aggregate")
    require(resources["tree_sampled_peak_bytes"] <= sum(proc.get("peak_working_set_bytes", 0) for proc in processes),
            f"{case}: sampled tree peak exceeds the observed process peaks")
    if case not in REJECTIONS:
        require("xiao-core.exe" in pids.values(),
                f"{case}: candidate core process was not observed")
    require(0 < row["elapsed_seconds"] < 380, f"{case}: invalid elapsed_seconds")


def check_case(files, summary, row, rows, manifest, fixed, archived, baseline, fixed_nodes):
    case = row["case"]
    manifest_tools = {item["role"]: item["path"] for item in manifest["files"]}
    run_dir = summary["run_dir"]
    expected_cwd = run_dir + ("/cli-admit" if case == "entries-depth-admit" else "/cli")
    require(norm(row.get("cwd", "")) == expected_cwd, f"{case}: cwd mismatch")
    checkout = norm(summary["checkout_path"])
    expected_argv = [summary["bun_path"]]
    expected_request = None
    if summary["schema_version"] == 2:
        expected_argv += ["--preload", checkout + "/" + REQUEST_PRELOAD]
        expected_request = case_request_id(run_dir, case)
    expected_argv += [checkout + "/" + CLI, *BUILD_ARGS]
    require(list(map(norm, row["argv"])) == list(map(norm, expected_argv)), f"{case}: CLI argv mismatch")
    expected_overrides = {
        "XIAO_CORE_PATH": run_dir + "/target/debug/xiao-core.exe",
        "XIAO_RUNTIME_LIBRARY": RUNTIME,
        **{key: manifest_tools[role] for role, key in TOOL_ENV.items()},
    }
    expected_env = {
        **expected_overrides,
        "TEMP": run_dir + "/tmp", "TMP": run_dir + "/tmp", "NO_COLOR": "1",
        "RUSTUP_TOOLCHAIN": TOOLCHAIN, "XIAO_HOME": expected_cwd + "/home",
        "path_prefix": LLVM_DIR + "/bin",
    }
    if expected_request is not None:
        expected_env[REQUEST_ID_ENV] = expected_request
    actual_env = row.get("environment")
    require(isinstance(actual_env, dict) and set(actual_env) == set(expected_env),
            f"{case}: environment key mismatch")
    for key, expected_value in expected_env.items():
        actual_value = actual_env[key]
        if key in PATH_ENV_KEYS:
            require(norm(actual_value) == norm(expected_value),
                    f"{case}: environment {key} mismatch: {actual_value} != {expected_value}")
        else:
            require(actual_value == expected_value, f"{case}: environment {key} mismatch")

    check_state(row["before"], f"{case} before")
    check_state(row["after"], f"{case} after")
    check_fixture(files, case, row, fixed_nodes)
    check_resources(case, row, summary["bun_path"], summary["schema_version"] == 2)
    require(0 < row["elapsed_seconds"], f"{case}: elapsed must be positive")

    stdout_bytes = files[f"{case}.stdout.log"]
    stderr_bytes = files[f"{case}.stderr.log"]
    require(stderr_bytes == b"", f"{case}: CLI stderr must be empty")
    response = unique_json(stdout_bytes)
    request_id = response.get("request_id")
    if expected_request is None:
        require(isinstance(request_id, str) and re.fullmatch(r"build-[a-z0-9]+-[a-z0-9]+", request_id),
                f"{case}: invalid CLI request ID")
    else:
        require(request_id == row.get("request_id") == expected_request,
                f"{case}: CLI response does not match the recorded request for this case")
    require(response.get("exit_code") == row["exit"], f"{case}: CLI exit mismatch")
    run = row.get("run")
    require(isinstance(run, dict) and set(run) == {"argv", "exit", "stdout_hex", "stderr_hex"},
            f"{case}: run record shape mismatch")
    require(isinstance(run["argv"], list) and len(run["argv"]) == 1
            and norm(run["argv"][0]) == expected_cwd + "/" + OUTPUT_NAME and run["exit"] == 0
            and run["stdout_hex"] == "310a" and run["stderr_hex"] == "",
            f"{case}: executable run record mismatch")
    require(files[f"{case}.run.stdout.log"] == bytes.fromhex(run["stdout_hex"]),
            f"{case}: run stdout log mismatch")
    require(files[f"{case}.run.stderr.log"] == bytes.fromhex(run["stderr_hex"]),
            f"{case}: run stderr log mismatch")

    if case in REJECTIONS:
        expected_stage = REJECTIONS[case]
        require(row.get("status") == "rejected", f"{case}: status must be rejected")
        require((row["exit"], row.get("code"), row.get("stage")) == (2, "X11-CLI-OBF-007", expected_stage),
                f"{case}: rejection exit/code/stage mismatch")
        error = response.get("error")
        require(set(response) == {"type", "request_id", "error", "report", "exit_code"}
                and response.get("type") == "error" and response["report"] is None
                and isinstance(error, dict)
                and set(error) == {"code", "message_id", "message", "text", "phase", "next_step", "details"}
                and error["code"] == "X11-CLI-OBF-007" and error["phase"] == expected_stage
                and error["message_id"] == "x11.driver.native_build"
                and isinstance(error["message"], str) and error["message"].strip()
                and error["text"] == error["message"] and error["next_step"] is None and error["details"] == {},
                f"{case}: error response mismatch")
        require("identity_file" not in row and "cache_hit" not in row and "cache_receipt" not in row,
                f"{case}: rejection record has success fields")
        require(row["before"] == row["after"] == baseline["after"],
                f"{case}: rejection changed EXE or cache state")
        require(row.get("old_exe_sha256_before") == row.get("old_exe_sha256_after")
                == baseline["exe_sha256"] == row["after"]["exe_sha256"],
                f"{case}: old EXE SHA-256 not preserved")
        require(row.get("old_exe_run") == row.get("run") == rows["baseline-miss"]["run"],
                f"{case}: old EXE run output not preserved")
        require(row.get("cache_unchanged") is True and row.get("no_new_ir_or_bc") is True
                and row.get("staging_clean") is True, f"{case}: protection flags mismatch")
        require(row.get("protected_identity_sha256") == baseline["identity_sha256"],
                f"{case}: protected embedded identity mismatch")
        return request_id

    require(case in SUCCESS_CASES, f"unexpected case: {case}")
    require(row.get("status") == "success", f"{case}: status must be success")
    require((row["exit"], row.get("code"), row.get("stage")) == (0, None, None),
            f"{case}: success exit/code/stage mismatch")
    require(response.get("type") == "result" and response.get("operation") == "build"
            and response.get("exit_code") == 0 and response.get("exit_name") == "success"
            and response.get("diagnostics") == []
            and response.get("value", {}).get("kind") == "obfuscation",
            f"{case}: result response shape mismatch")
    hit = case == "baseline-hit"
    token = json.loads(response["value"]["value"])
    payload = decode_payload(files, row["identity_file"])
    identity_key = sha(payload)
    require(identity_key == row["identity_sha256"], f"{case}: identity file SHA-256 mismatch")
    identity = json.loads(payload)
    require(canonical(identity) == payload, f"{case}: identity is not canonical JSON")
    expected_token = {
        "cache_hit": hit, "domain": "xiao.obfuscation.v1", "identity_sha256": identity_key,
        "parameters_version": 1, "passes": ["sub"], "pipeline": identity["pipeline"], "published": True,
    }
    require(token == expected_token, f"{case}: CLI publication token mismatch")
    require(row.get("cache_hit") is hit, f"{case}: recorded cache_hit mismatch")

    require(identity["core_sha256"] == summary["core_sha256"]
            and identity["source_sha256"] == summary["source_sha256"],
            f"{case}: identity core/source mismatch")
    require(identity["rustc_version"] == summary["toolchain"]["rustc"],
            f"{case}: identity rustc version mismatch")
    for field in identity:
        if field in ("core_sha256", "runtime_link_inputs"):
            continue
        require(identity[field] == archived[field], f"{case}: identity field {field} differs from archived")
    require(set(identity) == set(archived), f"{case}: identity field set differs from archived")
    link = identity["runtime_link_inputs"]
    archived_link = archived["runtime_link_inputs"]
    require(set(link) == set(archived_link), f"{case}: runtime_link_inputs keys mismatch")
    for field in ("components", "archives", "before", "after", "native"):
        require(link[field] == archived_link[field], f"{case}: runtime_link_inputs.{field} mismatch")
    require(len(link["archives"]) == 1 and link["archives"][0]["sha256"] == RUNTIME_SHA,
            f"{case}: runtime archive not bound in identity")
    require(identity["tools"] == archived["tools"], f"{case}: identity tools differ from archived")

    roots = link["sdk_crt_search_inputs"]
    require(isinstance(roots, list) and len(roots) == 5, f"{case}: identity root count mismatch")
    require(roots[1:] == archived_link["sdk_crt_search_inputs"],
            f"{case}: fixed roots identity differs from archived identity")
    for root_index, (identity_root, fixed_item) in enumerate(zip(roots[1:], fixed), 1):
        names = [entry["name"].replace("\\", "/") for entry in identity_root["files"]]
        fixed_names = [entry["name"] for entry in fixed_item["entries"] if entry["bytes"] is not None]
        require(set(names) == set(fixed_names) and len(names) == len(fixed_names),
                f"{case}: identity root {root_index} names differ from fixed inventory")
        require(len(names) == FIXED_FILES_PER_ROOT[root_index - 1],
                f"{case}: identity root {root_index} file count mismatch")
    if case == "entries-depth-admit":
        empty_files = LIMITS["nodes"] - fixed_nodes - LIMITS["depth"]
        expected_names = [f"empty-{index:05}.bin" for index in range(empty_files)]
        root0 = roots[0]["files"]
        require([entry["name"] for entry in root0] == expected_names,
                f"{case}: fixture root names/order mismatch")
        require(all(entry["sha256"] == EMPTY_SHA for entry in root0),
                f"{case}: fixture root files are not empty")
        require(fixed_nodes + len(root0) + LIMITS["depth"] == LIMITS["nodes"],
                f"{case}: allowed total node count is not exactly 20,000")
    else:
        require(roots[0]["files"] == [], f"{case}: fixture root must be empty")

    exe_sha = row.get("exe_sha256")
    require(re.fullmatch(r"[0-9a-f]{64}", exe_sha or "") and row.get("exe_machine") == 0x8664,
            f"{case}: exe SHA/machine mismatch")
    require(row["after"]["exe_sha256"] == exe_sha, f"{case}: after EXE SHA mismatch")
    key = identity_key
    expected_cache_keys = {f"{key}/success.json", f"{key}/artifact"}
    require(set(row["after"]["cache_files"]) == expected_cache_keys,
            f"{case}: cache file set mismatch")
    require(row["after"]["cache_files"][f"{key}/artifact"]["sha256"] == exe_sha,
            f"{case}: cache artifact differs from EXE")
    cache_payload = decode_payload(files, row["cache_receipt"])
    expected_record = {"domain": "xiao.obfuscation.v1", "key": key, "exe_sha256": exe_sha,
                       "identity": identity, "success": True, "map_sha256": None}
    require(cache_payload == canonical(expected_record), f"{case}: cached success.json mismatch")
    cache_state = row["after"]["cache_files"][f"{key}/success.json"]
    require(len(cache_payload) == cache_state["bytes"], f"{case}: cache success.json byte length mismatch")
    require(sha(cache_payload) == cache_state["sha256"],
            f"{case}: cache success.json digest mismatch")
    require(row.get("cache_receipt_path") == f"{key}/success.json"
            and row.get("cache_artifact_path") == f"{key}/artifact",
            f"{case}: cache receipt paths mismatch")

    if case == "baseline-miss":
        require(row["before"]["exe_sha256"] is None and row["before"]["cache_files"] == {},
                f"{case}: work dir not clean before baseline")
        require(summary.get("baseline_cache_files") ==
                {name: meta["sha256"] for name, meta in row["after"]["cache_files"].items()},
                "baseline_cache_files summary mismatch")
    elif case == "baseline-hit":
        require(row["before"] == row["after"] == rows["baseline-miss"]["after"],
                f"{case}: cache hit changed EXE/cache state")
        require(row["identity_sha256"] == rows["baseline-miss"]["identity_sha256"]
                and row["exe_sha256"] == rows["baseline-miss"]["exe_sha256"]
                and identity == baseline["identity"],
                f"{case}: cache hit changed identity/EXE")
        require(row.get("identity_matches_baseline") is True and row.get("cache_unchanged") is True,
                f"{case}: baseline match flags mismatch")
    elif case == "entries-depth-admit":
        require(row["before"]["exe_sha256"] is None and row["before"]["cache_files"] == {},
                f"{case}: admit work dir not clean before run")
        require(row.get("identity_matches_baseline") is False,
                f"{case}: admit identity must differ from baseline")
    return request_id


def check_cleanup(files, summary):
    cleanup = json.loads(files["cleanup.json"])
    require(cleanup == summary.get("cleanup"), "cleanup.json differs from summary cleanup")
    run_dir = summary["run_dir"]
    require(cleanup.get("run_dir") == run_dir, "cleanup run_dir mismatch")
    paths = {
        "fixture_root": "fixture", "candidate_core": "target/debug/xiao-core.exe",
        "snapshot": "source", "isolated_cargo_target_dir": "target", "build_work_dir": "source",
        "cli_work_dir": "cli", "cli_admit_work_dir": "cli-admit",
    }
    for key, relative in paths.items():
        require(norm(cleanup.get(key, "")) == f"{run_dir}/{relative}", f"cleanup path {key} mismatch")
    require(cleanup.get("shared_cargo_target_dir") is None and cleanup.get("shared_target_reused") is False,
            "cleanup shared target fields mismatch")
    for key in ("removed", "fixture_root_removed", "candidate_core_removed", "snapshot_removed",
                "target_removed", "cli_work_removed", "cli_admit_work_removed"):
        require(cleanup.get(key) is True, f"cleanup flag not true: {key}")
    require(cleanup.get("leftover_temp_directories") == [], "cleanup leftover_temp_directories not empty")
    require(isinstance(cleanup.get("note"), str) and cleanup["note"], "cleanup note missing")
    return cleanup


def check_live(summary, manifest, fixed, baseline_identity, cleanup):
    if sys.platform != "win32":
        return {"status": "not_run",
                "reason": "Windows fixed roots, manifest materials, Runtime and run-dir removal "
                          "cannot be verified from this non-Windows host; missing is not treated as pass"}
    run_dir = Path(summary["run_dir"])
    require(not run_dir.exists(), f"temporary run dir still exists: {run_dir}")
    for key in ("fixture_root", "candidate_core", "snapshot", "isolated_cargo_target_dir",
                "cli_work_dir", "cli_admit_work_dir"):
        require(not Path(cleanup[key]).exists(), f"cleanup path still exists: {cleanup[key]}")
    fixed_roots = manifest["link_directories"]
    identity_roots = baseline_identity["runtime_link_inputs"]["sdk_crt_search_inputs"][1:]
    stats = {"roots": len(fixed_roots), "files_hashed": 0, "directories": 0, "nodes": 0, "bytes": 0}
    for root, recorded, identity_root in zip(fixed_roots, fixed, identity_roots, strict=True):
        actual = windows_inventory(Path(root))
        require(actual == recorded["entries"], f"fixed root metadata or entries changed: {root}")
        expected_hashes = {item["name"].replace("\\", "/"): item["sha256"]
                           for item in identity_root["files"]}
        require(set(expected_hashes) == {entry["name"] for entry in actual if entry["bytes"] is not None},
                f"fixed identity names differ from live inventory: {root}")
        for entry in actual:
            if entry["bytes"] is None:
                stats["directories"] += 1
                continue
            path = Path(root) / entry["name"]
            require(path.stat().st_size == entry["bytes"], f"fixed file size changed: {path}")
            require(sha256(path) == expected_hashes[entry["name"]], f"fixed file SHA-256 mismatch: {path}")
            stats["files_hashed"] += 1
            stats["bytes"] += entry["bytes"]
        stats["nodes"] += len(actual)
    for item in manifest["files"]:
        path = Path(item["path"])
        require(path.is_file() and sha256(path) == item["sha256"], f"fixed material SHA-256 mismatch: {path}")
    require(sha256(Path(RUNTIME)) == RUNTIME_SHA, "fixed Runtime SHA-256 mismatch")
    require(sha256(REPO / SOURCE) == summary["source_sha256"], "working source SHA-256 mismatch")
    require(lf((REPO / MANIFEST).read_bytes()) == git(REPO, "show", f"{HEAD}:{MANIFEST}"),
            "working manifest differs from HEAD")
    other_runs = sorted(path.name for path in Path("D:/Temp").iterdir()
                        if re.fullmatch(RUN_NAME, path.name)
                        and path.name != run_dir.name)
    return {"status": "ok", **stats, "materials_hashed": len(manifest["files"]),
            "runtime_sha256": RUNTIME_SHA, "run_dir_absent": True,
            "other_temp_run_dirs": other_runs}


def check_receipt(receipt, skip_git_status=False):
    require(not sys.flags.optimize, "verification requires Python without optimization")
    files = read_receipt_files(receipt)
    summary = unique_json(files["summary.json"])
    schema = summary.get("schema_version")
    require(type(schema) is int and schema in (1, 2), "summary schema_version mismatch")
    original = json.loads(archived_evidence("summary.json"))
    historical = original if summary.get("run_dir") == original["run_dir"] else None
    require((schema == 1) == (historical is not None), "summary schema does not match the archived or fresh run")
    require((summary.get("batch"), summary.get("head"), summary.get("branch"))
            == ("23C-R8-WIN-INVENTORY", HEAD, BRANCH), "summary batch/head/branch mismatch")
    require(summary.get("platform_family") == "windows-x86_64", "summary platform_family mismatch")
    checkout_path = summary.get("checkout_path", "")
    require(PureWindowsPath(checkout_path).is_absolute() and ".." not in PureWindowsPath(checkout_path).parts,
            "summary checkout_path mismatch")
    require(summary.get("complete") is True, "summary complete is not true")
    require(summary.get("budget_policy") == BUDGET_POLICY, "summary budget_policy mismatch")
    require(summary.get("limits") == LIMITS, "summary limits mismatch")
    require(summary.get("not_run") == NOT_RUN, "summary not_run keys or explanations mismatch")
    sampling = summary.get("rss_sampling", {})
    require(sampling.get("sleep_ms") == 25.0 and "lower bound" in sampling.get("limits", ""),
            "summary RSS sampling interval or lower-bound description mismatch")
    require(summary.get("python") == platform.python_version() or re.fullmatch(r"3\.\d+\.\d+", summary.get("python", "")),
            "summary python version mismatch")
    run_dir = summary.get("run_dir", "")
    require(re.fullmatch(r"D:/Temp/" + RUN_NAME, run_dir),
            f"invalid run_dir: {run_dir}")
    records = summary.get("records")
    require(isinstance(records, list) and [record["case"] for record in records] == CASE_ORDER,
            "case set or order mismatch")
    check_artifacts_and_files(files, summary, historical)
    git_check = check_git(summary, skip_git_status)
    manifest, _, fixed_roots, archive_sha = check_snapshot_and_manifest(files, summary, historical)
    fixed = check_fixed_roots(files, summary, fixed_roots)
    check_inputs_and_build(files, summary, manifest, historical)
    archived = check_historical(summary, manifest)

    rows = {record["case"]: record for record in records}
    archived_rows = {record["case"]: record for record in historical["records"]} if historical else {}
    cleanup = check_cleanup(files, summary)
    fixed_nodes = FIXED_TOTALS["nodes"]
    baseline = {}
    request_ids = set()
    for record in records:
        if record["case"] == "baseline-miss":
            payload = decode_payload(files, record["identity_file"])
            baseline = {"identity": json.loads(payload),
                        "identity_sha256": record["identity_sha256"],
                        "exe_sha256": record["exe_sha256"],
                        "after": record["after"]}
        request_id = check_case(files, summary, record, rows, manifest, fixed, archived, baseline, fixed_nodes)
        case = record["case"]
        require(request_id not in request_ids, f"{case}: repeated CLI request ID")
        request_ids.add(request_id)
        if historical:
            name = f"{case}.stdout.log"
            require(sha(files[name]) == historical["artifacts"][name],
                    f"{case}: CLI stdout differs from the archived request")
            require(record["resources"] == archived_rows[case]["resources"],
                    f"{case}: sampled process evidence differs from the archived record")
    require(rows["baseline-miss"]["after"]["exe_sha256"] is not None, "baseline EXE missing")
    require(rows["baseline-hit"]["before"] == rows["baseline-hit"]["after"]
            == rows["baseline-miss"]["after"], "baseline hit state drift")
    for case in REJECTIONS:
        require(rows[case]["before"] == rows[case]["after"] == rows["baseline-miss"]["after"],
                f"{case}: rejection state differs from baseline")
    live = check_live(summary, manifest, fixed, baseline["identity"], cleanup)
    return {
        "status": "ok",
        "head": HEAD,
        "batch": summary["batch"],
        "cases": len(records),
        "artifacts_hashed": len(summary["artifacts"]),
        "supporting_artifacts_hashed": len(summary["supporting_artifacts"]),
        "archive_sha256": archive_sha,
        "core_sha256": summary["core_sha256"],
        "identity_core_sha256": baseline["identity"]["core_sha256"],
        "baseline_identity_sha256": rows["baseline-miss"]["identity_sha256"],
        "baseline_exe_sha256": rows["baseline-miss"]["exe_sha256"],
        "fixed_totals": FIXED_TOTALS,
        "git_check": git_check,
        "offline": {"status": "ok"},
        "live": live,
    }


def main():
    if sys.flags.optimize:
        raise SystemExit("verification requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    parser.add_argument("--skip-git-status", action="store_true")
    args = parser.parse_args()
    for script in RECEIPT_SCRIPTS:
        path = HERE / script
        if path.is_file():
            data = path.read_bytes()
            require(b"\r" not in data and data.endswith(b"\n"), f"script must be LF and newline-terminated: {script}")
    try:
        result = check_receipt(args.receipt.resolve(), args.skip_git_status)
    except (ValueError, OSError, KeyError, TypeError, json.JSONDecodeError) as error:
        raise SystemExit(f"verification failed: {error}") from error
    print(json.dumps(result, ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
