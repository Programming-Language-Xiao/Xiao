"""Replay valid captures and reindexed counterexamples through the link-input verifier."""

import argparse
import base64
import copy
from contextlib import redirect_stdout
import gzip
from io import StringIO
import json
import math
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
from unittest.mock import patch
from uuid import uuid4

sys.dont_write_bytecode = True

import verify
import prepare
import probe
from prepare import BATCH, HEAD, HERE, MANIFEST, MAX_EVIDENCE, REPO, require, sha, unique_json
from probe import CASES, LIMIT, REJECTIONS, SCRIPT

WRITE_EXCEPTIONS = (ValueError, RuntimeError, OSError, KeyError, IndexError, TypeError, EOFError,
                    subprocess.SubprocessError)


def write_json(path, value):
    path.write_bytes(json.dumps(value, ensure_ascii=True, sort_keys=True, indent=2,
                                allow_nan=False).encode("utf-8") + b"\n")


def summary_of(root):
    return unique_json((root / "summary.json").read_bytes())


def write_summary(root, summary):
    write_json(root / "summary.json", summary)


def reseal(root, name):
    if name == "summary.json":
        return
    summary = summary_of(root)
    data = (root / name).read_bytes()
    if name in summary["artifacts"]:
        summary["artifacts"][name] = sha(data)
    elif name in summary["supporting_artifacts"]:
        summary["supporting_artifacts"][name] = sha(data)
    else:
        raise RuntimeError(f"unindexed file: {name}")
    write_summary(root, summary)


def change_summary(root, path, value):
    summary = summary_of(root)
    cursor = summary
    for key in path[:-1]:
        cursor = cursor[key]
    cursor[path[-1]] = copy.deepcopy(value)
    write_summary(root, summary)


def change_json_file(root, name, path, value):
    record = unique_json((root / name).read_bytes())
    cursor = record
    for key in path[:-1]:
        cursor = cursor[key]
    cursor[path[-1]] = copy.deepcopy(value)
    write_json(root / name, record)
    reseal(root, name)


def change_bytes(root, name, update, reseal_file=True):
    path = root / name
    original = path.read_bytes()
    modified = update(original)
    require(modified != original, f"{name}: ineffective mutation")
    path.write_bytes(modified)
    if reseal_file:
        reseal(root, name)


def change_row(root, case, path, value, both=False):
    summary = summary_of(root)
    row = next(row for row in summary["records"] if row["case"] == case)
    target = row
    for key in path[:-1]:
        target = target[key]
    target[path[-1]] = copy.deepcopy(value)
    if both:
        summary = summary_of(root)
        row = next(row for row in summary["records"] if row["case"] == case)
        target = row["before"]
        for key in path[:-1]:
            target = target[key]
        target[path[-1]] = copy.deepcopy(value)
    write_summary(root, summary)


def change_fixture(root, case, index, field, value, both=True):
    summary = summary_of(root)
    row = next(row for row in summary["records"] if row["case"] == case)
    sides = ("fixtures_before", "fixtures_after") if both else ("fixtures_before",)
    for side in sides:
        row[side][index][field] = copy.deepcopy(value)
    write_summary(root, summary)


def change_stdout_raw(root, case, update):
    name = f"{case}.stdout.log"
    original = (root / name).read_bytes()
    data = update(original)
    require(data != original, "ineffective stdout mutation")
    (root / name).write_bytes(data)
    summary = summary_of(root)
    row = next(row for row in summary["records"] if row["case"] == case)
    row["stdout"] = data.decode("utf-8")
    summary["artifacts"][name] = sha(data)
    write_summary(root, summary)


def change_stdout(root, case, mutate):
    name = f"{case}.stdout.log"
    raw = (root / name).read_bytes()
    response = unique_json(raw)
    mutate(response)
    text = json.dumps(response, ensure_ascii=False, separators=(",", ":"), allow_nan=False) + "\n"
    data = text.encode("utf-8")
    (root / name).write_bytes(data)
    summary = summary_of(root)
    row = next(row for row in summary["records"] if row["case"] == case)
    row["stdout"] = text
    summary["artifacts"][name] = sha(data)
    write_summary(root, summary)


def change_publication(root, case, mutate):
    def outer(response):
        publication = unique_json(response["value"]["value"])
        mutate(publication)
        response["value"]["value"] = verify.canonical(publication).decode("utf-8")
    change_stdout(root, case, outer)


def change_error(root, case, mutate):
    change_stdout(root, case, lambda response: mutate(response["error"]))


def change_identity(root, path, value):
    raw = (root / "baseline.identity.json").read_bytes()
    require(raw.endswith(b"\n"), "identity newline")
    identity = unique_json(raw[:-1])
    cursor = identity
    for key in path[:-1]:
        cursor = cursor[key]
    cursor[path[-1]] = copy.deepcopy(value)
    data = verify.canonical(identity) + b"\n"
    (root / "baseline.identity.json").write_bytes(data)
    reseal(root, "baseline.identity.json")


def change_success(root, path, value):
    raw = (root / "baseline.success.json").read_bytes()
    success = unique_json(raw[:-1])
    cursor = success
    for key in path[:-1]:
        cursor = cursor[key]
    cursor[path[-1]] = copy.deepcopy(value)
    data = verify.canonical(success) + b"\n"
    (root / "baseline.success.json").write_bytes(data)
    reseal(root, "baseline.success.json")


def change_trace(root, case, transform, update_meta=True):
    name = f"{case}.trace.gz.b64"
    original = (root / name).read_bytes()
    raw = gzip.decompress(base64.b64decode(original.strip(), validate=True))
    modified = transform(raw)
    require(modified != raw, f"{case}: ineffective trace mutation")
    encoded = base64.b64encode(gzip.compress(modified, compresslevel=9, mtime=0)) + b"\n"
    (root / name).write_bytes(encoded)
    if update_meta:
        summary = summary_of(root)
        row = next(row for row in summary["records"] if row["case"] == case)
        row["trace"] = {"lines": modified.count(b"\n"), "raw_bytes": len(modified),
                        "sha256": sha(modified)}
        summary["artifacts"][name] = sha(encoded)
        write_summary(root, summary)
    else:
        reseal(root, name)


def append_fixture_call(root, case, call):
    row = next(row for row in summary_of(root)["records"] if row["case"] == case)

    def transform(raw):
        tid, stamp, *_ = raw.splitlines()[-1].split()
        start = verify.trace_time_ns(stamp.decode()) + 500_000
        require(start < row["epoch_end_ns"], "no room for injected last syscall")
        seconds, nanos = divmod(start, 10**9)
        path = row["fixtures_before"][-1]["path"]
        return raw + f"{tid.decode()} {seconds}.{nanos // 1_000:06d} {call.format(path=path)} <0.000100>\n".encode()

    change_trace(root, case, transform)


def remove_trace_lines(predicate):
    def transform(raw):
        lines = [line for line in raw.splitlines(keepends=True) if not predicate(line.decode("utf-8"))]
        return b"".join(lines)
    return transform


def replace_trace(old, new):
    def transform(raw):
        require(old in raw, f"trace pattern missing: {old!r}")
        return raw.replace(old, new)
    return transform


def remove_file(root, name):
    (root / name).unlink()
    summary = summary_of(root)
    if name in summary["artifacts"]:
        summary["artifacts"].pop(name)
    elif name in summary["supporting_artifacts"]:
        summary["supporting_artifacts"].pop(name)
    else:
        raise RuntimeError(f"unindexed file: {name}")
    write_summary(root, summary)


def raw_copy(root):
    summary = summary_of(root)
    for name in set(summary["supporting_artifacts"]) - set(prepare.CAPTURE_SUPPORT):
        (root / name).unlink()
        summary["supporting_artifacts"].pop(name)
    (root / "validation.json").unlink()
    summary["artifacts"].pop("validation.json")
    write_summary(root, summary)


def stray_file(root):
    (root / "extra.log").write_bytes(b"unbound\n")


def indexed_stray_file(root):
    stray_file(root)
    summary = summary_of(root)
    summary["artifacts"]["extra.log"] = sha(b"unbound\n")
    write_summary(root, summary)


def shrink_tree_peak(root):
    summary = summary_of(root)
    resources = summary["records"][0]["rss"]
    resources["tree_peak_kib"] = resources["core_peak_kib"] - 1
    write_summary(root, summary)


def remove_summary_key(root, path):
    summary = summary_of(root)
    cursor = summary
    for key in path[:-1]:
        cursor = cursor[key]
    cursor.pop(path[-1])
    write_summary(root, summary)


def remove_validation_gate(root):
    apply_json_edit(root, "validation.json", lambda rows: rows["commands"].pop("check:docs"))


def raise_process_peak(root):
    summary = summary_of(root)
    resources = summary["records"][0]["rss"]
    noncore = next(row for row in resources["processes"]
                   if row["image"] != f"{summary['run_dir']}/target/debug/xiao-core")
    noncore["peak_kib"] = resources["tree_peak_kib"] + 1
    write_summary(root, summary)


def change_core_image(root):
    summary = summary_of(root)
    resources = summary["records"][0]["rss"]
    core = next(row for row in resources["processes"]
                if row["image"] == f"{summary['run_dir']}/target/debug/xiao-core")
    core["image"] = "/bin/true"
    write_summary(root, summary)


def remove_all_bun(root):
    summary = summary_of(root)
    resources = summary["records"][0]["rss"]
    for row in resources["processes"]:
        if row["image"] == verify.BUN:
            row["image"] = "/bin/true"
    write_summary(root, summary)


def change_fixture_count(root):
    summary = summary_of(root)
    row = next(row for row in summary["records"] if row["case"] == "baseline-miss")
    row["fixtures_before"] = [{"path": "x"}]
    row["fixtures_after"] = [{"path": "x"}]
    write_summary(root, summary)


def change_two_stdout_lines(root):
    name = "baseline-miss.stdout.log"
    original = (root / name).read_bytes()
    change_stdout_raw(root, "baseline-miss", lambda data: data + original)


def change_hit_mtime(root):
    summary = summary_of(root)
    miss, hit = summary["records"][:2]
    hit["after"]["exe"]["mtime_ns"] = miss["after"]["exe"]["mtime_ns"]
    write_summary(root, summary)


def change_rejection_fixture(root):
    summary = summary_of(root)
    row = next(row for row in summary["records"] if row["case"] == "standalone-over")
    row["fixtures_after"][0]["mtime_ns"] += 1
    write_summary(root, summary)


def duplicate_key_summary(root):
    path = root / "summary.json"
    data = path.read_bytes()
    require(b'"schema_version": 2' in data, "schema marker missing")
    path.write_bytes(data.replace(b'"schema_version": 2',
                                  b'"schema_version": 2, "schema_version": 2', 1))


def invalid_identity_line(root):
    path = root / "baseline.identity.json"
    data = path.read_bytes()
    path.write_bytes(data[:-1] + b" \n")
    reseal(root, "baseline.identity.json")


def success_space(root):
    path = root / "baseline.success.json"
    data = path.read_bytes()
    path.write_bytes(data[:-1] + b" \n")
    reseal(root, "baseline.success.json")


def build_log_replace(old, new):
    return lambda data: data.replace(old, new, 1)


def drop_build_log_line(predicate):
    return lambda data: b"".join(line for line in data.splitlines(keepends=True)
                                 if not predicate(line))


def insert_build_log_marker(data):
    marker = b"archive_sha256 " + summary_of_marker(data) + b"\n"
    return data.replace(b"cargo_exit 0\n", marker + b"cargo_exit 0\n", 1)


def summary_of_marker(data):
    for line in data.splitlines():
        if line.startswith(b"archive_sha256 "):
            return line.split(b" ", 1)[1]
    raise RuntimeError("archive marker missing")


def apply_json_edit(root, name, edit):
    record = unique_json((root / name).read_bytes())
    edit(record)
    write_json(root / name, record)
    reseal(root, name)


def tests(summary):
    manifest = unique_json((HERE / "candidate-linux.json").read_bytes())
    identity = unique_json((HERE / "baseline.identity.json").read_bytes()[:-1])
    key = summary["records"][0]["identity_sha256"]
    request_ids = {case: verify.request_id(summary["run_dir"], case) for case in CASES}
    result = [
        ("duplicate-json", duplicate_key_summary, "duplicate JSON key"),
        ("head", lambda root: change_summary(root, ("head",), "0" * 40), "schema, batch, HEAD, branch or completion"),
        ("checkout-head", lambda root: change_summary(root, ("checkout_head",), "0" * 40), "schema, batch, HEAD, branch or completion"),
        ("schema-format1", lambda root: change_summary(root, ("schema_version",), 1), "schema, batch, HEAD, branch or completion"),
        ("incomplete", lambda root: change_summary(root, ("complete",), False), "schema, batch, HEAD, branch or completion"),
        ("branch", lambda root: change_summary(root, ("branch",), "main"), "schema, batch, HEAD, branch or completion"),
        ("checkout-path", lambda root: change_summary(root, ("checkout_path",), "D:/other"), "checkout path"),
        ("platform-family", lambda root: change_summary(root, ("platform_family",), "windows-x86_64"), "platform family"),
        ("platform-env", lambda root: change_summary(root, ("platform",), "Windows-10"), "invalid WSL environment"),
        ("bun-version", lambda root: change_summary(root, ("bun",), "9.9.9"), "invalid WSL environment"),
        ("kernel", lambda root: change_summary(root, ("kernel",), "6.8.0-generic"), "invalid WSL environment"),
        ("run-dir", lambda root: change_summary(root, ("run_dir",), "D:/Temp/xiao-r8-inputs-00000000"), "invalid isolated run path"),
        ("limits", lambda root: change_summary(root, ("limits", "link_input_bytes"), LIMIT + 1), "limits"),
        ("budget-policy", lambda root: change_summary(root, ("budget_policy",), "other"), "budget policy"),
        ("measurement", lambda root: change_summary(root, ("measurement", "rss"), "upper bound"), "measurement"),
        ("not-run", lambda root: change_summary(root, ("not_run", "fla"), "passed"), "not_run"),
        ("unbound-log", stray_file, "receipt file set"),
        ("indexed-extra-log", indexed_stray_file, "artifact index set"),
        ("missing-artifact", lambda root: remove_file(root, "native-prefix.o.b64"), "artifact index set"),
        ("missing-trace", lambda root: remove_file(root, "script-over.trace.gz.b64"), "artifact index set"),
        ("support-index-extra", lambda root: change_summary(root, ("supporting_artifacts", "extra.log"), "0" * 64), "support index set"),
        ("crlf", lambda root: change_bytes(root, "baseline-miss.stderr.log", lambda _: b"x\r\n", False), "line endings must be LF"),
        ("one-mib", lambda root: change_bytes(root, "baseline-miss.stderr.log", lambda _: b"x" * MAX_EVIDENCE, False), "must be smaller than 1 MiB"),
        ("missing-final-lf", lambda root: change_bytes(root, "baseline-miss.stderr.log", lambda _: b"x", False), "missing final LF"),
        ("non-utf8", lambda root: change_bytes(root, "baseline-miss.stderr.log", lambda _: b"\xff\n", False), "codec can't decode"),
        ("candidate-format", lambda root: change_bytes(root, "candidate-linux.json", lambda raw: b" " + raw), "candidate manifest bytes"),
        ("candidate-order", lambda root: change_bytes(root, "candidate-linux.json",
            lambda raw: json.dumps(unique_json(raw) | {"link_directories": ["/wrong"]}, indent=2).encode() + b"\n"), "candidate manifest bytes"),
        ("candidate-tool", lambda root: change_json_file(root, "candidate-linux.json", ("files", 0, "sha256"), "0" * 64), "candidate manifest bytes"),
        ("archive-digest", lambda root: change_summary(root, ("archive", "sha256"), "0" * 64), "Git archive"),
        ("archive-bytes", lambda root: change_summary(root, ("archive", "bytes"), 1), "Git archive"),
        ("prepared-archive", lambda root: change_summary(root, ("prepare", "archive", "files"), 893), "prepared archive"),
        ("prepared-manifest-hash", lambda root: change_summary(root, ("prepare", "candidate_manifest_sha256"), "0" * 64), "prepared manifest hashes"),
        ("private-root", lambda root: change_summary(root, ("prepare", "private_root", "libc.so", "sha256"), "0" * 64), "prepared search inventory"),
        ("inventory-base", lambda root: change_summary(root, ("prepare", "inventory_base_bytes"), 1), "inventory base bytes"),
        ("strace-path", lambda root: change_summary(root, ("prepare", "strace", "files", 0, "path"), "/tmp/strace"), "strace staged path differs"),
        ("strace-alias", lambda root: change_summary(root, ("prepare", "strace", "files", 2, "sha256"), "0" * 64), "strace alias content"),
        ("strace-missing-lib", lambda root: change_summary(root, ("prepare", "strace", "files"), [
            row for row in summary["prepare"]["strace"]["files"] if not row["path"].endswith("/libunwind.so.8")]), "strace required libraries were not staged"),
        ("strace-version-output", lambda root: change_summary(root, ("prepare", "strace", "version", "stdout"), "other\n"), "strace version output"),
        ("strace-version-argv", lambda root: change_summary(root, ("prepare", "strace", "version", "argv", 0), "/bin/true"), "strace version command"),
        ("strace-version-time", lambda root: change_summary(root, ("prepare", "strace", "version", "elapsed_ns"), 0), "strace version probe record"),
        ("build-env", lambda root: change_summary(root, ("prepare", "build", "env", "PATH"), "/usr/bin"), "candidate build environment"),
        ("build-argv", lambda root: change_summary(root, ("prepare", "build", "argv", 3), "--frozen"), "candidate build argument list"),
        ("build-cwd", lambda root: change_summary(root, ("prepare", "build", "cwd"), "/tmp"), "candidate build cwd"),
        ("build-exit", lambda root: change_summary(root, ("prepare", "build", "exit"), 1), "candidate build did not exit 0"),
        ("build-elapsed-zero", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 0), "Cargo wall time must be positive and at most 2400 s"),
        ("build-elapsed-over", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 2400 * 10**9 + 400_000), "Cargo wall time must be positive and at most 2400 s"),
        ("build-elapsed-short", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 10**9), "Cargo wall time differs from completion duration"),
        ("build-target-mode", lambda root: change_summary(root, ("prepare", "build", "target_mode"), "shared"), "candidate build target or profile differs"),
        ("build-reused-target", lambda root: change_summary(root, ("prepare", "build", "reused_target"), True), "candidate build target or profile differs"),
        ("build-profile", lambda root: change_summary(root, ("prepare", "build", "profile"), "release"), "candidate build target or profile differs"),
        ("cargo-version-output", lambda root: change_summary(root, ("prepare", "build", "version_probes", "cargo", "stdout"), "cargo 0.0.0\n"), "Cargo version output differs"),
        ("rustc-version-output", lambda root: change_summary(root, ("prepare", "build", "version_probes", "rustc", "stdout"), "rustc 0.0.0\n"), "Rust version output differs"),
        ("version-probe-argv", lambda root: change_summary(root, ("prepare", "build", "version_probes", "cargo", "argv", 0), "/bin/true"), "cargo version command"),
        ("version-probe-zero", lambda root: change_summary(root, ("prepare", "build", "version_probes", "cargo", "elapsed_ns"), 0), "cargo version probe record"),
        ("cargo-log-header", lambda root: change_bytes(root, "cargo.log", build_log_replace(b"source_head " + HEAD.encode(), b"source_head " + b"0" * 40)), "Cargo log header differs"),
        ("cargo-log-marker", lambda root: change_bytes(root, "cargo.log", insert_build_log_marker), "Cargo log binding differs"),
        ("cargo-exit-marker", lambda root: change_bytes(root, "cargo.log", lambda data: data.replace(b"cargo_exit 0\n", b"cargo_exit 1\n")), "Cargo exit marker differs"),
        ("cargo-malformed-time", lambda root: change_bytes(root, "cargo.log", build_log_replace(b"in 5m 09s", b"in not-a-duration")), "Cargo completion duration format differs"),
        ("cargo-seconds-overflow", lambda root: change_bytes(root, "cargo.log", build_log_replace(b"in 5m 09s", b"in 5m 60s")), "Cargo completion duration format differs"),
        ("cargo-duration-range", lambda root: change_bytes(root, "cargo.log", build_log_replace(b"in 5m 09s", b"in 40m 1s")), "Cargo completion duration out of range"),
        ("cargo-zero-time", lambda root: change_bytes(root, "cargo.log", build_log_replace(b"in 5m 09s", b"in 0.00s")), "Cargo completion duration out of range"),
        ("cargo-missing-crate", lambda root: change_bytes(root, "cargo.log", drop_build_log_line(lambda line: b"Compiling xiao-codegen-llvm" in line)), "required candidate crates were not compiled"),
        ("cargo-source-path", lambda root: change_bytes(root, "cargo.log", lambda data: data.replace(
            f"({summary['run_dir']}/source/core/rust/crates/xiao-driver)".encode(),
            f"({summary['run_dir']}/source/core/rust/crates/xiao-unknown)".encode(), 1)), "Cargo source path differs"),
        ("core-record-machine", lambda root: change_summary(root, ("prepare", "build", "core", "elf_machine"), 3), "candidate core record"),
        ("core-record-embedded", lambda root: change_summary(root, ("prepare", "build", "core", "embedded_manifest_matches"), False), "candidate core record"),
        ("core-size-one", lambda root: change_summary(root, ("prepare", "build", "core", "bytes"), 1), "candidate core size cannot hold ELF headers and the embedded manifest"),
        ("known-core-size", lambda root: change_summary(root, ("prepare", "build", "core", "bytes"), summary["prepare"]["build"]["core"]["bytes"] + 512), "known core metadata"),
        ("fixed-material-count", lambda root: change_summary(root, ("fixed_materials",), summary["fixed_materials"][:-1]), "fixed material count differs"),
        ("fixed-manifest-material", lambda root: change_summary(root, ("fixed_materials", 0, "sha256"), "0" * 64), "fixed manifest material differs"),
        ("fixed-extra-material", lambda root: change_summary(root, ("fixed_materials", len(manifest["files"]), "sha256"), "0" * 64), "fixed material"),
        ("fixed-extra-bytes", lambda root: change_summary(root, ("fixed_materials", len(manifest["files"]), "bytes"), 1), "fixed material"),
        ("prefix-bytes", lambda root: change_bytes(root, "native-prefix.o.b64", lambda _: base64.b64encode(b"bad") + b"\n"), "native fixture prefix bytes differ"),
        ("source-blobs", lambda root: change_summary(root, ("source_blobs", next(iter(summary["source_blobs"]))), "0" * 64), "read-source binding"),
        ("read-evidence", lambda root: change_summary(root, ("read_evidence", "block_bytes"), 32768), "read evidence"),
        ("source-sha", lambda root: change_summary(root, ("source_sha256",), "0" * 64), "source binding differs"),
        ("fixture-spec", lambda root: change_summary(root, ("fixture_spec", "sparse_bytes"), LIMIT), "fixture spec"),
        ("fixture-source", lambda root: change_summary(root, ("fixture_source", "sha256"), "0" * 64), "fixture source"),
        ("warmup-missing", lambda root: remove_summary_key(root, ("warmup", "bun")), "warmup record set"),
        ("warmup-bun-version", lambda root: change_summary(root, ("warmup", "bun", "stdout"), "9.9.9\n"), "Bun warmup version"),
        ("warmup-clang-version", lambda root: change_summary(root, ("warmup", "clang", "stdout"), "clang version 0.0.0\n"), "clang warmup version"),
        ("warmup-llvm-version", lambda root: change_summary(root, ("warmup", "llvm-as", "stdout"), "LLVM (http://llvm.org/):\n  LLVM version 0.0.0\n"), "llvm-as warmup version"),
        ("warmup-linker-version", lambda root: change_summary(root, ("warmup", "linker", "stdout"), "LLD 0.0.0\n"), "linker warmup version"),
        ("warmup-rustc-version", lambda root: change_summary(root, ("warmup", "rustc", "stdout"), "rustc 0.0.0\n"), "rustc warmup version"),
        ("warmup-strace-version", lambda root: change_summary(root, ("warmup", "strace", "stdout"), "strace -- version 0.0\n"), "strace warmup version"),
        ("warmup-marker", lambda root: change_summary(root, ("warmup", "rustc-native-static-libs", "stderr"), ""), "native-static-libs marker differs"),
        ("warmup-argv", lambda root: change_summary(root, ("warmup", "rustc-native-static-libs", "argv", 2), "--version"), "rustc-native-static-libs full command"),
        ("warmup-cwd", lambda root: change_summary(root, ("warmup", "rustc", "cwd"), "/tmp"), "warmup record differs"),
        ("warmup-elapsed", lambda root: change_summary(root, ("warmup", "rustc", "elapsed_ns"), 0), "warmup record differs"),
        ("warmup-compile-argv", lambda root: change_summary(root, ("warmup", "clang-compile", "argv", 4), "c++"), "clang-compile full command"),
        ("warmup-stderr", lambda root: change_summary(root, ("warmup", "clang", "stderr"), "noise\n"), "unexpected version stderr"),
        ("warmup-env", lambda root: change_summary(root, ("warmup_env", "PATH"), "/usr/bin"), "warmup environment"),
        ("identity-noncanonical", invalid_identity_line, "noncanonical baseline identity"),
        ("identity-domain", lambda root: change_identity(root, ("domain",), "other"), "identity domain or policy differs"),
        ("identity-source", lambda root: change_identity(root, ("source_sha256",), "0" * 64), "identity source/core binding differs"),
        ("identity-core", lambda root: change_identity(root, ("core_sha256",), "0" * 64), "identity source/core binding differs"),
        ("identity-config", lambda root: change_identity(root, ("config", "passes"), ["fla"]), "identity config"),
        ("identity-optimization", lambda root: change_identity(root, ("optimization",), 1), "identity optimization or startup differs"),
        ("identity-codegen", lambda root: change_identity(root, ("codegen",), 1), "identity codegen version"),
        ("identity-pipeline", lambda root: change_identity(root, ("pipeline",), "other"), "identity pipeline"),
        ("identity-target", lambda root: change_identity(root, ("target",), "other"), "identity target"),
        ("identity-rustc", lambda root: change_identity(root, ("rustc_version",), "rustc 0.0.0"), "identity rustc version"),
        ("identity-source-ir", lambda root: change_identity(root, ("source_ir_sha256",), "0" * 64), "identity source IR hash"),
        ("identity-startup", lambda root: change_identity(root, ("startup_sha256",), "0" * 64), "identity startup hash"),
        ("identity-final-ir", lambda root: change_identity(root, ("final_ir_sha256",), "0" * 64), "identity final IR hash"),
        ("identity-report", lambda root: change_identity(root, ("report", "check"), "other"), "identity report"),
        ("identity-path-protection", lambda root: change_identity(root, ("tools", "path_protection"), "other"), "identity path protection"),
        ("identity-tool-file", lambda root: change_identity(root, ("tools", "files", 0, "sha256"), "0" * 64), "identity material differs"),
        ("identity-search", lambda root: change_identity(root, ("runtime_link_inputs", "sdk_crt_search_inputs", 0, "files", 0, "sha256"), "0" * 64), "identity search inventory"),
        ("identity-archive", lambda root: change_identity(root, ("runtime_link_inputs", "archives", 0, "sha256"), "0" * 64), "identity runtime archive"),
        ("identity-native", lambda root: change_identity(root, ("runtime_link_inputs", "native", 0, "argument"), "-lother"), "identity native libraries"),
        ("identity-before", lambda root: change_identity(root, ("runtime_link_inputs", "before", 0, "sha256"), "0" * 64), "identity before inputs"),
        ("identity-after", lambda root: change_identity(root, ("runtime_link_inputs", "after", 0, "sha256"), "0" * 64), "identity after inputs"),
        ("identity-components", lambda root: change_identity(root, ("runtime_link_inputs", "components"), ["runtime"]), "identity runtime components"),
        ("success-record", lambda root: change_success(root, ("success",), False), "baseline success cache record differs"),
        ("success-bytes", success_space, "baseline success cache bytes"),
        ("case-order", lambda root: change_summary(root, ("records",), list(reversed(summary["records"]))), "CLI case set or order differs"),
        ("row-extra-field", lambda root: change_row(root, "baseline-miss", ("extra",), 1), "record fields"),
        ("row-argv", lambda root: change_row(root, "baseline-miss", ("argv", 0), "/bin/true"), "Bun argv"),
        ("row-env", lambda root: change_row(root, "baseline-miss", ("env", "TMPDIR"), "/tmp"), "environment"),
        ("row-cwd", lambda root: change_row(root, "baseline-miss", ("cwd",), "/tmp"), "cwd or request ID differs"),
        ("row-request-id", lambda root: change_row(root, "baseline-miss", ("request_id",), "x"), "cwd or request ID differs"),
        ("row-traced", lambda root: change_row(root, "baseline-miss", ("traced",), True), "trace flag"),
        ("row-launched", lambda root: change_row(root, "baseline-miss", ("launched_argv",), ["/bin/true"]), "traced argv"),
        ("row-traced-argv", lambda root: change_row(root, "standalone-over", ("launched_argv", 0), "/bin/true"), "traced argv"),
        ("row-candidate-core", lambda root: change_row(root, "baseline-miss", ("candidate_core", "bytes"), 1), "candidate core"),
        ("row-elapsed-zero", lambda root: change_row(root, "baseline-miss", ("elapsed_ns",), 0), "elapsed time differs"),
        ("row-elapsed-over", lambda root: change_row(root, "baseline-miss", ("elapsed_ns",), probe.CLI_TIMEOUT * 10**9 + 1), "elapsed time differs"),
        ("row-epoch", lambda root: change_row(root, "baseline-miss", ("epoch_start_ns",), summary["records"][0]["epoch_end_ns"] + 1), "epoch timing differs"),
        ("rss-missing-field", lambda root: change_row(root, "baseline-miss", ("rss", "extra"), 1), "RSS fields"),
        ("rss-sleep", lambda root: change_row(root, "baseline-miss", ("rss", "sleep_ns"), 1), "RSS method differs"),
        ("rss-samples-zero", lambda root: change_row(root, "baseline-miss", ("rss", "samples"), 0), "RSS sample count exceeds elapsed time and sleep interval"),
        ("rss-samples-huge", lambda root: change_row(root, "baseline-miss", ("rss", "samples"), 1_000_000), "RSS sample count exceeds elapsed time and sleep interval"),
        ("rss-last-sample", lambda root: change_row(root, "baseline-miss", ("rss", "last_sample_ns"), summary["records"][0]["elapsed_ns"] + 1), "invalid RSS sample timing"),
        ("rss-tree-below-core", lambda root: change_row(root, "baseline-miss", ("rss", "tree_peak_kib"), summary["records"][0]["rss"]["core_peak_kib"] - 1), "RSS peak differs"),
        ("rss-process-field", lambda root: change_row(root, "baseline-miss", ("rss", "processes", 0, "extra"), 1), "process RSS fields"),
        ("rss-process-image", lambda root: change_row(root, "baseline-miss", ("rss", "processes", 0, "image"), "relative"), "process RSS metadata differs"),
        ("rss-core-image", change_core_image, "expected one observed candidate core"),
        ("rss-bun-missing", remove_all_bun, "Bun process missing"),
        ("rss-core-pid", lambda root: change_row(root, "baseline-miss", ("rss", "core_pid"), 1), "expected one observed candidate core"),
        ("rss-core-tids", lambda root: change_row(root, "baseline-miss", ("rss", "core_tids"), [999, 1]), "core thread list differs"),
        ("rss-tree-peak", raise_process_peak, "tree RSS peak below a process peak"),
        ("rss-tree-shrink", shrink_tree_peak, "RSS peak differs"),
        ("row-streams", lambda root: change_bytes(root, "baseline-miss.stdout.log", lambda _: b"{}\n"), "row streams differ"),
        ("row-stderr", lambda root: (change_bytes(root, "baseline-miss.stderr.log", lambda _: b"x\n"), change_summary(root, ("records", 0, "stderr"), "x\n")), "expected one JSON line and empty stderr"),
        ("row-two-lines", change_two_stdout_lines, "expected one JSON line and empty stderr"),
        ("response-request-id", lambda root: change_stdout(root, "baseline-miss", lambda r: r.__setitem__("request_id", "x")), "request ID"),
        ("response-exit-code", lambda root: change_stdout(root, "baseline-miss", lambda r: r.__setitem__("exit_code", 2)), "response exit"),
        ("rejection-phase", lambda root: change_error(root, "standalone-over", lambda e: e.__setitem__("phase", "other")), "CLI rejection"),
        ("rejection-code", lambda root: change_error(root, "standalone-over", lambda e: e.__setitem__("code", "X11-CLI-OBF-003")), "CLI rejection"),
        ("rejection-field", lambda root: change_error(root, "standalone-over", lambda e: e.__setitem__("extra", 1)), "CLI rejection error fields"),
        ("rejection-row-code", lambda root: change_row(root, "standalone-over", ("code",), "other"), "rejection differs"),
        ("rejection-protected-flag", lambda root: change_row(root, "standalone-over", ("protected",), False), "rejection protection differs"),
        ("rejection-after-change", lambda root: change_row(root, "standalone-over", ("after", "exe", "mtime_ns"), summary["records"][2]["after"]["exe"]["mtime_ns"] + 1), "publication or success cache changed"),
        ("result-type", lambda root: change_stdout(root, "baseline-miss", lambda r: r.__setitem__("type", "error")), "result differs"),
        ("result-extra-field", lambda root: change_stdout(root, "baseline-miss", lambda r: r.__setitem__("extra", 1)), "CLI result fields"),
        ("publication-token", lambda root: change_publication(root, "baseline-miss", lambda p: p.__setitem__("identity_sha256", "0" * 64)), "publication token"),
        ("publication-encoding", lambda root: change_stdout(root, "baseline-miss", lambda r: r["value"].__setitem__("value", r["value"]["value"].replace(",", ", ", 1))), "publication encoding"),
        ("result-exit-name", lambda root: change_stdout(root, "baseline-miss", lambda r: r.__setitem__("exit_name", "other")), "result differs"),
        ("run-argv", lambda root: change_row(root, "baseline-miss", ("run", "argv"), ["/bin/true"]), "executable run"),
        ("run-exit", lambda root: change_row(root, "baseline-miss", ("run", "exit"), 1), "executable run"),
        ("run-elapsed", lambda root: change_row(root, "baseline-miss", ("run", "elapsed_ns"), 0), "executable run timing differs"),
        ("run-stdout-log", lambda root: change_bytes(root, "baseline-miss.run.stdout.log", lambda _: b"2\n"), "executable stdout/stderr differs"),
        ("run-stderr-log", lambda root: change_bytes(root, "baseline-miss.run.stderr.log", lambda _: b"x\n"), "executable stdout/stderr differs"),
        ("snapshot-fields", lambda root: change_row(root, "baseline-miss", ("after", "extra"), 1), "snapshot fields"),
        ("snapshot-residue", lambda root: change_row(root, "baseline-miss", ("after", "residue"), ["x.ll"]), "snapshot residue"),
        ("snapshot-exe-sha", lambda root: change_row(root, "baseline-miss", ("after", "exe", "sha256"), "0" * 64), "snapshot EXE differs"),
        ("snapshot-exe-mode", lambda root: change_row(root, "baseline-miss", ("after", "exe", "mode"), 0o644), "snapshot EXE differs"),
        ("snapshot-cache-mode", lambda root: change_row(root, "baseline-miss", ("after", "cache", "xiao.obfuscation.v1", "mode"), 0o700), "cache directory metadata differs"),
        ("snapshot-cache-extra", lambda root: change_row(root, "baseline-miss", ("after", "cache", "xiao.obfuscation.v1/extra"), {"bytes": 1, "mode": 0o644, "mtime_ns": 1, "sha256": "0" * 64}), "unexpected cache files"),
        ("snapshot-cache-metadata", lambda root: change_row(root, "baseline-miss", ("after", "cache", f"xiao.obfuscation.v1/{key}/artifact", "bytes"), 1), "success cache metadata differs"),
        ("snapshot-hit-mtime", change_hit_mtime, "cache hit changed the publication or cache"),
        ("row-identity-sha", lambda root: change_row(root, "standalone-over", ("identity_sha256",), "0" * 64), "EXE/identity differs"),
        ("row-exe-sha-before", lambda root: change_row(root, "standalone-over", ("exe_sha256_before",), "0" * 64), "prior identity differs"),
        ("row-identity-before-miss", lambda root: change_row(root, "baseline-miss", ("identity_sha256_before",), key), "prior identity differs"),
        ("fixture-changed", change_rejection_fixture, "before/after fixture"),
        ("fixture-path", lambda root: change_fixture(root, "standalone-over", 0, "path", "/tmp/x"), "fixture path differs"),
        ("fixture-sparse-bytes", lambda root: change_fixture(root, "standalone-over", 0, "bytes", LIMIT), "sparse fixture metadata differs"),
        ("fixture-sparse-allocated", lambda root: change_fixture(root, "standalone-over", 0, "allocated_bytes", 0), "sparse fixture metadata differs"),
        ("fixture-sparse-prefix", lambda root: change_fixture(root, "standalone-over", 0, "prefix_sha256", "0" * 64), "sparse fixture metadata differs"),
        ("fixture-sparse-hole", lambda root: change_fixture(root, "standalone-over", 0, "first_hole", LIMIT + 1), "sparse fixture metadata differs"),
        ("fixture-sparse-tail", lambda root: change_fixture(root, "script-over", 1, "tail_is_hole", False), "sparse fixture metadata differs"),
        ("fixture-script-bytes", lambda root: change_fixture(root, "script-over", 0, "bytes", 24), "script fixture metadata differs"),
        ("fixture-script-sha", lambda root: change_fixture(root, "script-over", 0, "sha256", "0" * 64), "script fixture metadata differs"),
        ("fixture-script-mode", lambda root: change_fixture(root, "script-over", 0, "mode", 0o644), "script fixture metadata differs"),
        ("fixture-count", change_fixture_count, "fixture count differs"),
        ("inventory-logical", lambda root: change_row(root, "script-over", ("inventory_logical_bytes",), 1), "inventory logical bytes differ"),
        ("cleanup-removed", lambda root: change_json_file(root, "cleanup.json", ("removed",), False), "cleanup receipt"),
        ("cleanup-path", lambda root: change_json_file(root, "cleanup.json", ("paths", "target", "path"), "/tmp/x"), "cleanup receipt"),
        ("cleanup-leftovers", lambda root: change_json_file(root, "cleanup.json", ("leftovers",), ["x"]), "cleanup receipt"),
        ("cleanup-summary", lambda root: change_summary(root, ("cleanup", "removed"), False), "cleanup summary"),
        ("trace-evidence-line", lambda root: change_bytes(root, "standalone-over.trace.gz.b64", lambda data: data + b"\n"), "trace evidence line differs"),
        ("trace-noncanonical-gzip", lambda root: change_bytes(root, "standalone-over.trace.gz.b64", lambda data: base64.b64encode(
            gzip.compress(gzip.decompress(base64.b64decode(data.strip())), compresslevel=9, mtime=1)) + b"\n"),
            "trace evidence bytes are not canonical gzip+base64"),
        ("trace-meta", lambda root: change_row(root, "standalone-over", ("trace", "raw_bytes"), 1), "trace metadata"),
        ("trace-unparsed", lambda root: change_trace(root, "standalone-over", lambda raw: b"garbage\n" + raw), "unparsed trace line"),
        ("trace-unfinished", lambda root: change_trace(root, "standalone-over", replace_trace(b"<0.000", b"<unfinished ...> <0.000")), "unrecombined syscall line"),
        ("trace-syscall", lambda root: change_trace(root, "script-over", replace_trace(b" close(", b" write(")), "unexpected traced syscall"),
        ("trace-standalone-open", lambda root: append_fixture_call(root, "standalone-over",
            'openat(AT_FDCWD, "{path}", O_RDONLY|O_CLOEXEC) = 3<{path}>'), "standalone fixture was opened"),
        ("trace-standalone-read", lambda root: append_fixture_call(root, "standalone-over",
            'read(3<{path}>, "", 1) = 1'), "standalone fixture was read"),
        ("trace-standalone-size", lambda root: change_trace(root, "standalone-over", replace_trace(str(LIMIT + 1).encode(), str(LIMIT).encode())), "fixture statx size differs"),
        ("trace-core-missing", lambda root: change_trace(root, "standalone-over", remove_trace_lines(lambda line: " execve(" in line)), "candidate core execve is missing"),
        ("trace-script-open-count", lambda root: change_trace(root, "script-over", remove_trace_lines(
            lambda line: "openat(" in line and "referenced-input.a" in line)), "script open count differs"),
        ("trace-leaf-open-count", lambda root: change_trace(root, "script-over", remove_trace_lines(
            lambda line: "openat(" in line and "r8-leaf-over.o" in line)), "inventory leaf open count differs"),
        ("trace-leaf-read-size", lambda root: change_trace(root, "script-over",
            lambda raw: b"".join((line.replace(b") = 1 <", b") = 2 <", 1)
                                  if b"r8-leaf-over.o" in line and b") = 1 <" in line else line)
                                  for line in raw.splitlines(keepends=True))),
            "inventory leaf read size differs"),
        ("trace-script-read-size", lambda root: change_trace(root, "script-over",
            replace_trace(b"referenced-input.a>, \"\"..., 65536) = 25 <", b"referenced-input.a>, \"\"..., 65536) = 24 <")),
            "script read bytes differ"),
        ("trace-leaf-read-late", lambda root: append_fixture_call(root, "script-over", 'read(4<{path}>, "", 1) = 0'),
            "leaf reads occurred during script expansion"),
        ("trace-expansion-witness", lambda root: change_trace(root, "script-over",
            lambda raw: raw.replace(f"stx_size={LIMIT + 1}".encode(), f"stx_size={LIMIT}".encode())),
            "fixture statx size differs"),
        ("validation-missing", lambda root: remove_file(root, "validation.json"), "artifact index set"),
        ("validation-gate-output", lambda root: change_json_file(root, "validation.json", ("commands", "check:docs", "stdout"), "bad\n"), "check:docs: gate output differs"),
        ("validation-gate-exit", lambda root: change_json_file(root, "validation.json", ("commands", "new-evidence-diff-check", "exit"), 0), "new-evidence-diff-check gate exit differs"),
        ("validation-gate-set", remove_validation_gate, "validation command set"),
        ("validation-git-status", lambda root: change_json_file(root, "validation.json", ("git_status",), []), "validation Git status"),
        ("validation-head", lambda root: change_json_file(root, "validation.json", ("head",), "0" * 40), "validation HEAD"),
        ("validation-stderr", lambda root: change_json_file(root, "validation.json", ("commands", "diff-check", "stderr"), "warn\n"), "diff-check: unexpected gate output"),
        ("trusted-README", lambda root: change_bytes(root, "README.md", lambda raw: raw + b"extra\n"), "trusted checkout"),
        ("trusted-commands", lambda root: change_bytes(root, "commands.md", lambda raw: raw + b"extra\n"), "trusted checkout"),
        ("trusted-verify", lambda root: change_bytes(root, "verify.py", lambda raw: raw + b"\n"), "trusted checkout"),
        ("trusted-regressions", lambda root: change_bytes(root, "verify-regressions.py", lambda raw: raw + b"\n"), "trusted checkout"),
        ("trusted-prepare", lambda root: change_bytes(root, "prepare.py", lambda raw: raw + b"\n"), "trusted checkout"),
        ("trusted-probe", lambda root: change_bytes(root, "probe.py", lambda raw: raw + b"\n"), "trusted checkout"),
        ("trusted-preload", lambda root: change_bytes(root, "request-id.ts", lambda raw: raw + b"\n"), "trusted checkout"),
        ("support-digest", lambda root: change_bytes(root, "README.md", lambda raw: raw + b"extra\n", reseal_file=False), "README.md: digest differs"),
        ("support-index-missing", lambda root: change_summary(root, ("supporting_artifacts",), {
            name: digest for name, digest in summary["supporting_artifacts"].items() if name != "README.md"}),
            "support index set"),
    ]
    return result


def raw_tests():
    return [
        ("raw-one-mib", lambda root: change_bytes(root, "baseline-miss.stderr.log", lambda _: b"x" * MAX_EVIDENCE, False), "must be smaller than 1 MiB"),
        ("raw-crlf", lambda root: change_bytes(root, "baseline-miss.stdout.log", lambda data: data.replace(b"\n", b"\r\n", 1), False), "line endings must be LF"),
        ("raw-fixture-size", lambda root: change_fixture(root, "script-over", 0, "bytes", 1), "script fixture metadata differs"),
        ("raw-trace-open", lambda root: append_fixture_call(root, "standalone-over",
            'openat(AT_FDCWD, "{path}", O_RDONLY|O_CLOEXEC) = 3<{path}>'), "standalone fixture was opened"),
        ("raw-trace-leaf-late", lambda root: append_fixture_call(root, "script-over", 'read(4<{path}>, "", 1) = 0'),
            "leaf reads occurred during script expansion"),
        ("raw-elapsed-over", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 2400 * 10**9 + 1), "Cargo wall time must be positive and at most 2400 s"),
        ("raw-elapsed-exact", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 2400 * 10**9), None),
        ("raw-cargo-slow-wrapper", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 885_002_000_000), None),
        ("raw-cargo-over-wrapper", lambda root: change_summary(root, ("prepare", "build", "elapsed_ns"), 2399_999_600_000), None),
    ]


def relocate_checkout(root, path):
    summary = summary_of(root)
    old = summary["checkout_path"]
    summary["checkout_path"] = path
    for row in summary["records"]:
        for field in ("argv", "launched_argv"):
            row[field] = [path + arg[len(old):] if arg.startswith(old + "/") else arg for arg in row[field]]
    write_summary(root, summary)


def edit_trace_line(raw, select, update):
    rows = raw.splitlines(keepends=True)
    positions = [index for index, row in enumerate(rows) if select(row)]
    require(positions, "no matching trace line")
    index = positions[-1]
    rows[index] = update(rows[index])
    return b"".join(rows)


def follow_statx_line(line):
    return (b" statx(AT_FDCWD" in line and b"stx_size=536870913" in line
            and b", AT_STATX_SYNC_AS_STAT, " in line)


def edit_length_witness(root, case, old, new):
    def transform(raw):
        lines = raw.splitlines(keepends=True)
        cutoff = next(index for index, line in enumerate(lines) if
                      (b" execve(" in line if case == "standalone-over"
                       else b" close(" in line and b"referenced-input.a>" in line))
        return b"".join(line.replace(old, new, 1) if index > cutoff and follow_statx_line(line) else line
                        for index, line in enumerate(lines))

    change_trace(root, case, transform)


def change_trace_thread(root, worker):
    case = "standalone-over"
    rss = summary_of(root)["records"][2]["rss"]
    unrelated = str(max(rss["core_tids"]) + 10_000).encode()
    select = follow_statx_line if worker else lambda line: b" execve(" in line
    change_trace(root, case, lambda raw: edit_trace_line(raw, select, lambda line: unrelated + b" " + line.split(b" ", 1)[1]))


def shift_case_window(root):
    summary = summary_of(root)
    row = summary["records"][2]
    row["epoch_end_ns"] -= row["epoch_start_ns"] - 1
    row["epoch_start_ns"] = 1
    write_summary(root, summary)


def first_leaf_reads(raw):
    rows = raw.splitlines(keepends=True)
    positions = [index for index, row in enumerate(rows) if b" read(" in row and b"r8-leaf-over.o>" in row]
    require(len(positions) >= 2, "missing leaf read witnesses")
    return rows, positions[:2]


def swap_leaf_reads(raw):
    rows, (first, second) = first_leaf_reads(raw)
    rows[first], rows[second] = rows[second], rows[first]
    return b"".join(rows)


def overlap_leaf_reads(raw):
    rows, (first, second) = first_leaf_reads(raw)
    start = verify.trace_time_ns(rows[first].split()[1].decode())
    following = verify.trace_time_ns(rows[second].split()[1].decode())
    micros = (following - start) // 1_000 + 5
    duration = f" <{micros // 1_000_000}.{micros % 1_000_000:06d}>\n".encode()
    rows[first] = rows[first].rsplit(b" <", 1)[0] + duration
    return b"".join(rows)


def change_exe_sizes(root, size):
    summary = summary_of(root)
    for row in summary["records"]:
        artifact = f"{probe.DOMAIN}/{row['identity_sha256']}/artifact"
        for snapshot in (row["before"], row["after"]):
            if snapshot["exe"] is not None:
                snapshot["exe"]["bytes"] = snapshot["cache"][artifact]["bytes"] = size
    write_summary(root, summary)


def separate_version_budgets(root):
    summary = summary_of(root)
    build = summary["prepare"]["build"]
    build["elapsed_ns"] = prepare.BUILD_TIMEOUT * 10**9
    for row in build["version_probes"].values():
        row["elapsed_ns"] = prepare.VERSION_TIMEOUT * 10**9
    write_summary(root, summary)


def review29_raw_tests(summary):
    miss = summary["records"][0]
    strace_banner = summary["prepare"]["strace"]["version"]["stdout"].splitlines()[0] + "\n"
    return [
        ("C83-unbound-checkout", lambda d: relocate_checkout(d, "/tmp/unrelated-checkout"), "checkout path"),
        ("C83-cli-other-checkout", lambda d: change_row(d, "standalone-over", ("argv", 2), "/tmp/request-id.ts"),
         "Bun argv"),
        ("C83-traced-cli-other-checkout", lambda d: change_row(d, "standalone-over", ("launched_argv",),
         [arg.replace(summary["checkout_path"], "/tmp/unrelated-checkout") for arg in summary["records"][2]["launched_argv"]]),
         "traced argv"),
        ("C84-standalone-size-substring", lambda d: edit_length_witness(d, "standalone-over",
         b"stx_size=536870913", b"stx_size=1536870913"), "fixture statx size differs"),
        ("C84-script-directory", lambda d: edit_length_witness(d, "script-over",
         b"stx_mode=S_IFREG", b"stx_mode=S_IFDIR"), "regular file metadata"),
        ("C84-statx-failed", lambda d: edit_length_witness(d, "standalone-over", b" = 0 <", b" = 1 <"),
         "did not return successful metadata"),
        ("C85-execve-outside-sampled-pid", lambda d: change_trace_thread(d, worker=False), "sampled core PID"),
        ("C85-fixture-outside-core-threads", lambda d: change_trace_thread(d, worker=True), "sampled core thread"),
        ("C85-epoch-plus-one", shift_case_window, "epoch timing differs"),
        ("C85-epoch-duration-mismatch", lambda d: change_row(d, "script-over", ("epoch_end_ns",),
          summary["records"][3]["epoch_end_ns"] + 10**9), "epoch timing differs"),
        ("C85-trace-outside-case-window", lambda d: change_trace(d, "standalone-over",
         lambda raw: edit_trace_line(raw, lambda line: b" execve(" in line,
                                    lambda line: re.sub(rb"^[0-9]+ [0-9]+\.[0-9]+ ", b"1233 1.000000 ", line))),
         "trace event outside the recorded case time window"),
        ("C86-read-request-too-small", lambda d: change_trace(d, "script-over", lambda raw:
         raw.replace(b'65536) = 65536', b'1) = 65536', 1)), "read result exceeds the requested length"),
        ("C86-read-unopened-fd", lambda d: change_trace(d, "script-over", lambda raw:
         edit_trace_line(raw, lambda line: b" read(" in line and b"r8-leaf-over.o>" in line,
                         lambda line: line.replace(b"read(4<", b"read(77<", 1))), "open descriptor"),
        ("C86-statx-unopened-fd", lambda d: change_trace(d, "script-over", lambda raw:
         raw.replace(b" statx(4<", b" statx(77<", 1)), "fd metadata differs from the open descriptor"),
        ("C86-standalone-unopened-fstat", lambda d: append_fixture_call(d, "standalone-over",
         "fstat(3<{path}>, {{st_mode=S_IFREG|0444, st_size=536870913, ...}}) = 0"),
         "unexpected standalone fixture access"),
        ("C86-early-eof", lambda d: change_trace(d, "script-over", lambda raw:
         edit_trace_line(raw, lambda line: b" read(" in line and b"r8-leaf-over.o>" in line and b") = 1 <" in line,
                         lambda line: line.replace(b'""...', b'""').replace(b") = 1 <", b") = 0 <"))),
         "inventory leaf read size differs"),
        ("C86-swapped-same-thread-reads", lambda d: change_trace(d, "script-over", swap_leaf_reads),
         "start precedes prior completion"),
        ("C86-overlap-five-microseconds", lambda d: change_trace(d, "script-over", overlap_leaf_reads),
         "start precedes prior completion"),
        ("C87-core-after-digest", lambda d: change_summary(d, ("core_after", "sha256"), "0" * 64),
         "post-capture core metadata"),
        ("C87-core-after-missing", lambda d: remove_summary_key(d, ("core_after",)), "post-capture core metadata"),
        ("C88-one-byte-elf-and-cache", lambda d: change_exe_sizes(d, 1), "too short for ELF and embedded identity"),
        ("C88-known-exe-length", lambda d: change_exe_sizes(d, miss["after"]["exe"]["bytes"] + 1), "known EXE size"),
        ("C89-one-byte-strace", lambda d: change_summary(d, ("prepare", "strace", "files", 0), {
            **summary["prepare"]["strace"]["files"][0], "bytes": 1, "sha256": sha(b"x")}), "fixed strace staged bytes"),
        ("C89-strace-source-root", lambda d: change_summary(d, ("prepare", "strace", "source_root"), "/tmp/wrong-strace"),
         "strace staged origin"),
        ("C89-strace-prepare-banner-only", lambda d: change_summary(d, ("prepare", "strace", "version", "stdout"),
         strace_banner), "strace full version observations"),
        ("C90-rss-tree-over-sum", lambda d: change_row(d, "baseline-miss", ("rss", "tree_peak_kib"),
         1 + sum(row["peak_kib"] for row in miss["rss"]["processes"])), "tree RSS peak exceeds sum of process peaks"),
        ("C90-rss-process-exceeds-polls", lambda d: change_row(d, "baseline-miss", ("rss", "processes", 0, "samples"),
         miss["rss"]["samples"] + 1), "process samples exceed RSS polls"),
        ("C91-cargo-version-timeout", lambda d: change_summary(d, ("prepare", "build", "version_probes", "cargo", "elapsed_ns"),
         prepare.VERSION_TIMEOUT * 10**9 + 1), "cargo version probe record"),
        ("C91-rustc-version-timeout", lambda d: change_summary(d, ("prepare", "build", "version_probes", "rustc", "elapsed_ns"),
         prepare.VERSION_TIMEOUT * 10**9 + 1), "rustc version probe record"),
        ("C91-separate-cargo-and-version-limits", separate_version_budgets, None),
        *[(f"C84-{case}-statx-{label}", lambda d, case=case, old=old, new=new:
           edit_length_witness(d, case, old, new), diagnosis) for case in REJECTIONS
          for label, old, new, diagnosis in (
              ("mask", b"STATX_ALL|STATX_MNT_ID", b"STATX_INO", "mask must include STATX_TYPE and STATX_SIZE"),
              ("nofollow", b", AT_STATX_SYNC_AS_STAT, ", b", AT_STATX_SYNC_AS_STAT|AT_SYMLINK_NOFOLLOW, ",
               "metadata length rejection witness missing" if case == "standalone-over"
               else "script expansion length-check metadata witness missing"),
          )],
    ]


def detach_fixture_thread(raw, *, terminal):
    def insert_marker(line):
        tid, stamp, *_ = line.split()
        start = verify.trace_time_ns(stamp.decode())
        if terminal:
            duration = line.rsplit(b" <", 1)[1].removesuffix(b">\n")
            mark = start + verify.trace_time_ns(duration.decode()) + 1_000
        else:
            mark = start - 1_000
        seconds, nanos = divmod(mark, 10**9)
        marker = tid + f" {seconds}.{nanos // 1_000:06d} ???( <detached ...>\n".encode()
        return line + marker if terminal else marker + line

    return edit_trace_line(raw, follow_statx_line, insert_marker)


def review30_raw_tests():
    cases = []
    for case in REJECTIONS:
        for field, value, diagnosis in (
            ("size", b"536870913", "fixture statx size differs"),
            ("mask", b"STATX_ALL|STATX_MNT_ID", "fixture statx must return one stx_mask"),
        ):
            top = b"stx_" + field.encode() + b"=" + value
            nested = b"stx_atime={tv_sec=0, " + top + b", tv_nsec=0}"
            cases.append((f"C84-{case}-nested-{field}", lambda d, case=case, top=top, nested=nested:
                          edit_length_witness(d, case, top, nested), diagnosis))
        cases.append((f"C93-{case}-statx-after-detach", lambda d, case=case: change_trace(
            d, case, lambda raw: detach_fixture_thread(raw, terminal=False)), "trace record after detached marker"))
    cases.extend([
        ("C84-nested-mode", lambda d: edit_length_witness(d, "standalone-over",
         b"stx_mode=S_IFREG|0444", b"stx_atime={tv_sec=0, stx_mode=S_IFREG|0444, tv_nsec=0}"),
         "regular file metadata"),
        ("C84-unbalanced-statx-fields", lambda d: edit_length_witness(d, "standalone-over",
         b"stx_size=536870913", b"stx_atime={tv_sec=0], stx_size=536870913"), "unbalanced statx metadata"),
        ("C84-top-level-size-with-nested-timestamp", lambda d: edit_length_witness(d, "standalone-over",
         b"stx_size=536870913", b"stx_atime={tv_sec=0, tv_nsec=0}, stx_size=536870913"), None),
        ("C90-rss-at-pid-maximum-sum", lambda d: change_row(d, "baseline-hit", ("rss", "tree_peak_kib"), 583_704), None),
        ("C90-rss-one-kib-over-pid-maximum-sum", lambda d: change_row(d, "baseline-hit",
         ("rss", "tree_peak_kib"), 583_705), "tree RSS peak exceeds sum of process peaks"),
        ("C93-terminal-detach", lambda d: change_trace(d, "standalone-over",
         lambda raw: detach_fixture_thread(raw, terminal=True)), None),
        ("C93-duplicate-detach", lambda d: change_trace(d, "standalone-over",
         lambda raw: detach_fixture_thread(detach_fixture_thread(raw, terminal=True), terminal=True)),
         "trace record after detached marker"),
    ])
    return cases


def check_reproduction_scratch(commands):
    templates = re.findall(r"(?m)^scratch=\$\(mktemp -d (/[a-zA-Z0-9._/-]+X{6,})\)$", commands)
    require(len(templates) == 1, "expected one documented scratch template")
    require(not templates[0].startswith("/root/xiao-r8-inputs-"),
            "reproduction scratch matches the legacy run glob")
    return templates[0]


def check_cleanup_entry(parent):
    if not (os.name == "posix" and platform.system() == "Linux"
            and "microsoft" in platform.release().lower()):
        return []
    passed = []
    base = Path("/root")
    for case in ("nonempty-receipt", "capture-failure", "prepare-clean-run"):
        run = base / f"xiao-r8-inputs-{uuid4().hex[:8]}"
        receipt = parent / f"{case}-receipt"
        receipt.mkdir()
        keep = receipt / "keep.txt"
        keep.write_bytes(b"pre-existing receipt\n")
        try:
            run.mkdir(mode=0o700)
            (run / prepare.MARKER).write_bytes(f"{BATCH}\n{run}\n".encode())
            if case == "nonempty-receipt":
                try:
                    probe.run_probe(run, receipt)
                except ValueError as error:
                    require("receipt directory must exist and be empty" in str(error), str(error))
                else:
                    raise RuntimeError("nonempty receipt was accepted")
                require(not run.exists() and sorted(path.name for path in receipt.iterdir()) == ["keep.txt"]
                        and keep.read_bytes() == b"pre-existing receipt\n",
                        "nonempty receipt cleanup or preservation failed")
            elif case == "capture-failure":
                keep.unlink()
                original = probe.capture
                def fail(*_):
                    raise RuntimeError("injected capture failure")
                probe.capture = fail
                try:
                    try:
                        probe.run_probe(run, receipt)
                    except RuntimeError as error:
                        require("injected capture failure" in str(error), str(error))
                    else:
                        raise RuntimeError("injected capture failure was accepted")
                finally:
                    probe.capture = original
                require(not run.exists()
                        and sorted(path.name for path in receipt.iterdir()) == ["cleanup.json"]
                        and unique_json((receipt / "cleanup.json").read_bytes())["removed"] is True,
                        "failed capture cleanup or receipt state failed")
            else:
                keep.unlink()
                (run / "source").mkdir()
                (run / "source" / "item").write_bytes(b"x")
                record = prepare.clean_run(run)
                require(record["removed"] is True and record["leftovers"] == []
                        and all(row["removed"] for row in record["paths"].values()) and not run.exists(),
                        "prepare cleanup record failed")
            passed.append(case)
        finally:
            if run.exists():
                shutil.rmtree(run)
            if receipt.exists():
                shutil.rmtree(receipt)
    return passed


def check_parallel_run(summary):
    if not (os.name == "posix" and "microsoft" in platform.release().lower()):
        return []
    runs = []
    try:
        for _ in range(2):
            run = Path("/root") / f"xiao-r8-inputs-{uuid4().hex[:8]}"
            run.mkdir(mode=0o700)
            runs.append(run)
            (run / prepare.MARKER).write_bytes(f"{BATCH}\n{run}\n".encode())
        first, active = runs
        sentinel = active / "active"
        sentinel.touch()
        record = prepare.clean_run(first)
        require(record["removed"] is True and not record["leftovers"] and not first.exists()
                and sentinel.is_file(), "cleanup affected a parallel run")
        require(verify.check_live(summary, False)["status"] == "ok", "parallel run blocked archived live check")
        try:
            verify.check_live(summary | {"run_dir": str(active)}, False)
        except ValueError as error:
            require("isolated run directory remains" in str(error), f"unexpected live rejection: {error}")
        else:
            raise RuntimeError("live check accepted its own active run")
        return ["C92-parallel-cleanup-and-live", "C92-live-rejects-own-run"]
    finally:
        for run in runs:
            if run.exists():
                prepare.clean_run(run)


def check_relocated_checkout(receipt, parent):
    with tempfile.TemporaryDirectory(prefix="xiao-r8-inputs-lf-",
                                     dir=parent if os.name == "nt" else None) as temporary:
        checkout = Path(temporary).resolve() / "checkout"
        subprocess.run(["git", "clone", "--quiet", "--shared", "--no-checkout", "--config", "core.autocrlf=false",
                        "--config", "core.eol=lf", "--", str(REPO), str(checkout)], check=True, timeout=180)
        git = ["git", "-C", str(checkout)]
        subprocess.run([*git, "sparse-checkout", "set", "--no-cone", "--",
                        *("/" + path for path in prepare.PRODUCTION_INPUTS)], check=True, timeout=180)
        subprocess.run([*git, "checkout", "--quiet", "--detach", HEAD], check=True, timeout=180)
        scripts = checkout / prepare.ASSET_PATH
        scripts.mkdir(parents=True)
        for name in (*prepare.CAPTURE_SUPPORT, "verify.py"):
            shutil.copyfile(HERE / name, scripts / name)
        wsl_path = checkout.as_posix()
        if os.name == "nt":
            wsl_path = f"/mnt/{checkout.drive[0].lower()}{wsl_path[2:]}"
        relocate_checkout(receipt, wsl_path)
        command = [sys.executable, "-B", str(scripts / "verify.py"), "--receipt", str(receipt),
                   "--raw-capture", "--offline-only"]
        result = subprocess.run(command, cwd=checkout, capture_output=True, timeout=240)
        require(result.returncode == 0 and unique_json(result.stdout)["git_worktree"] == "ok",
                f"relocated raw checkout verification failed: {result.stdout!r} {result.stderr!r}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--receipt", type=Path, default=HERE)
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("verify-regressions.py requires Python without optimization")
    source = args.receipt.resolve()
    summary = unique_json((source / "summary.json").read_bytes())
    temp_parent = Path("D:/Temp") if os.name == "nt" else Path("/mnt/d/Temp")
    temp_parent.mkdir(parents=True, exist_ok=True)
    passed = []
    with tempfile.TemporaryDirectory(prefix="xiao-r8-inputs-regress-", dir=temp_parent) as temporary:
        parent = Path(temporary)
        root = parent / "receipt"

        def reset():
            if root.exists():
                shutil.rmtree(root)
            shutil.copytree(source, root, copy_function=shutil.copyfile)

        def verify_receipt(raw=False):
            return verify.check_receipt(root, skip_git_status=True, offline_only=True, raw_capture=raw)

        reset()
        require(verify_receipt()["status"] == "ok", "positive publication failed")
        passed.append("valid-publication-copy")
        try:
            verify_receipt(raw=True)
        except WRITE_EXCEPTIONS as error:
            require("artifact index set" in str(error), f"publication/raw mode rejection differs: {error}")
        else:
            raise RuntimeError("publication files were accepted with the raw-capture flag")
        passed.append("publication-files-rejected-in-raw-mode")

        raw_copy(root)
        require(verify_receipt(raw=True)["status"] == "ok", "positive raw capture failed")
        passed.append("valid-same-path-raw")
        change_summary(root, ("warmup", "rustc", "elapsed_ns"),
                       summary["warmup"]["rustc"]["elapsed_ns"] + 100_000_000)
        require(verify_receipt(raw=True)["status"] == "ok", "fresh raw measurement was rejected")
        passed.append("same-path-fresh-raw-measurement")

        reset()
        raw_copy(root)
        try:
            verify_receipt(raw=False)
        except WRITE_EXCEPTIONS as error:
            require("artifact index set" in str(error), f"raw/ publication rejection differs: {error}")
        else:
            raise RuntimeError("raw capture was accepted as a publication")
        passed.append("raw-files-rejected-in-publication-mode")

        for label, mutate, diagnosis in tests(summary):
            reset()
            mutate(root)
            try:
                verify_receipt()
            except WRITE_EXCEPTIONS as error:
                require(diagnosis in str(error), f"{label}: wrong rejection: {error}")
            else:
                raise RuntimeError(f"{label}: tampered receipt was accepted")
            passed.append(label)

        raw_labels = {"raw-one-mib", "raw-crlf", "raw-fixture-size", "raw-trace-open",
                      "raw-trace-leaf-late", "raw-elapsed-over", "raw-elapsed-exact",
                      "raw-cargo-slow-wrapper", "raw-cargo-over-wrapper"}
        for label, mutate, diagnosis in tests(summary):
            if label not in {"fixture-sparse-bytes", "trace-standalone-open", "trace-leaf-read-late",
                             "trace-evidence-line", "success-record"}:
                continue
            reset()
            raw_copy(root)
            mutate(root)
            if label == "success-record":
                # Raw capture does not bind supporting docs, but the success record is still checked.
                pass
            try:
                verify_receipt(raw=True)
            except WRITE_EXCEPTIONS as error:
                require(diagnosis in str(error), f"raw-{label}: wrong rejection: {error}")
            else:
                raise RuntimeError(f"raw-{label}: tampered receipt was accepted")
            passed.append("raw-" + label)

        for label, mutate, diagnosis in raw_tests() + review29_raw_tests(summary) + review30_raw_tests():
            reset()
            raw_copy(root)
            mutate(root)
            if diagnosis is None:
                require(verify_receipt(raw=True)["status"] == "ok",
                        f"{label}: expected raw success")
            else:
                try:
                    verify_receipt(raw=True)
                except WRITE_EXCEPTIONS as error:
                    require(diagnosis in str(error), f"{label}: wrong rejection: {error}")
                else:
                    raise RuntimeError(f"{label}: tampered raw receipt was accepted")
            passed.append(label)

        reset()
        change_summary(root, ("warmup", "rustc", "elapsed_ns"),
                       summary["warmup"]["rustc"]["elapsed_ns"] + 100_000_000)
        try:
            verify_receipt()
        except WRITE_EXCEPTIONS as error:
            require("trusted capture digest" in str(error), f"capture digest rejection differs: {error}")
        else:
            raise RuntimeError("published capture digest drift was accepted")
        passed.append("capture-digest")

        reset()
        raw_copy(root)
        check_relocated_checkout(root, parent)
        passed.append("C83-relocated-raw-checkout")

        commands = (HERE / "commands.md").read_text(encoding="utf-8")
        template = check_reproduction_scratch(commands)
        passed.append("C83-documented-reproduction-scratch")
        legacy_commands = commands.replace(f"scratch=$(mktemp -d {template})",
                                           "scratch=$(mktemp -d /root/xiao-r8-inputs-repro-XXXXXXXX)", 1)
        try:
            check_reproduction_scratch(legacy_commands)
        except ValueError as error:
            require("matches the legacy run glob" in str(error), f"unexpected scratch rejection: {error}")
        else:
            raise RuntimeError("legacy reproduction scratch was accepted")
        passed.append("C83-legacy-scratch-prefix-rejected")

        command = [sys.executable, "-B", str(HERE / "verify.py"), "--receipt", str(source),
                   "--offline-only", "--skip-git-status"]
        result = subprocess.run(command, cwd=REPO, capture_output=True, timeout=240)
        require(result.returncode == 0
                and unique_json(result.stdout)["status"] == "ok"
                and unique_json(result.stdout)["artifacts_hashed"] == len(summary["artifacts"])
                and unique_json(result.stdout)["supporting_artifacts_hashed"] == len(summary["supporting_artifacts"]),
                f"normal CLI verification failed: {result.stdout!r} {result.stderr!r}")
        passed.append("normal-cli-entry")
        result = subprocess.run([sys.executable, "-B", "-O", *command[2:]], cwd=REPO,
                                capture_output=True, timeout=120)
        require(result.returncode != 0 and b"without optimization" in result.stderr,
                "optimized verifier accepted")
        passed.append("python-O-rejected")
        result = subprocess.run([sys.executable, "-B", "-O", str(HERE / "verify-regressions.py"),
                                 "--receipt", str(source)], cwd=REPO, capture_output=True, timeout=120)
        require(result.returncode != 0 and b"without optimization" in result.stderr,
                "optimized regressions accepted")
        passed.append("regressions-python-O-rejected")
        passed.extend(check_cleanup_entry(parent))
        passed.extend(check_parallel_run(summary))
    require(not Path(temporary).exists(), "regression temporary directory remains")
    print(json.dumps({"status": "ok", "cases": len(passed), "checks": passed,
                      "temporary_removed": True, "platform": sys.platform},
                     ensure_ascii=False, sort_keys=True))


if __name__ == "__main__":
    main()
