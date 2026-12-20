"""Capture real WSL Bun CLI responses and path-filtered file access evidence."""

import argparse
import base64
from collections import defaultdict
import errno
import gzip
import io
import json
import os
from pathlib import Path
import platform
import re
import shutil
import signal
import stat
import subprocess
import sys
import tarfile
import time

sys.dont_write_bytecode = True

from prepare import (
    ARCHIVE_ARGS, ASSET_PATH, BATCH, BUN, CAPTURE_SUPPORT, CLI, HEAD, HERE,
    INVENTORY_LIMIT, LIMIT, LOADER, MANIFEST, MAX_EVIDENCE, NATIVE_INPUTS, NATIVE_PREFIX,
    REPO, RUNTIME, RUST_TARGET, RUSTC, SOURCE, candidate_manifest, canonical_archive,
    check_checkout, clean_run, command_env, elf_x64, file_record, file_sha, git,
    json_bytes, owned_run, repo_blob, require, run_logged, sha, unique_json,
)

DOMAIN = "xiao.obfuscation.v1"
MAGIC = b"XIAO-OBF-V1\0"
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
BUILD_ARGS = ("build", "sub-iterator.xiao", "-o", "sub-iterator", "-O0", "-sub", "--obf-seed", "1", "--json")
CASES = ("baseline-miss", "baseline-hit", "standalone-over", "script-over")
REJECTIONS = CASES[2:]
ERROR_CODE = "X11-CLI-OBF-007"
STAGE = "identity-resource-budget"
CLI_TIMEOUT = 380
WARMUP_TIMEOUT = 60
POLL_NS = 25_000_000
MAX_DECODED = 4 * MAX_EVIDENCE
LEAF_NAME = "r8-leaf-over.o"
SCRIPT = f"INPUT ( {LEAF_NAME} )\n".encode()
PRELOAD = f"{ASSET_PATH}/request-id.ts"
REQUEST_ENV = "XIAO_R8_INPUTS_REQUEST_ID"
TRACE_SYSCALLS = ("execve,execveat,stat,statx,lstat,fstat,newfstatat,access,faccessat,faccessat2,"
                  "readlink,readlinkat,open,openat,openat2,close,read,pread64,readv,preadv2,"
                  "mmap,sendfile,copy_file_range,splice")
WARMUP_C = b"int main(void) { return 0; }\n"
WARMUP_RS = b"pub fn xiao_native_library_probe() {}\n"
NATIVE_STATIC_LIBS = b"note: native-static-libs: -lgcc_s -lutil -lrt -lpthread -lm -ldl -lc"
NOT_RUN = {
    "exact_512_mib": "Optional allowed-side case. The 512 MiB link-input budget also includes the Runtime, "
                     "native static libraries and startup objects, so an exactly 512 MiB standalone success "
                     "cannot be built without changing the product or manifest layout.",
    "fla": "Only the requested -sub entry point was exercised.",
    "windows_macos_cli": "The candidate and traces were collected on WSL x86_64.",
    "rss_hard_limit": "Polling measures a peak lower bound, not a hard ceiling.",
}
SOURCE_FILES = (
    f"{Path(MANIFEST).parent.as_posix()}.rs",
    *(f"{Path(MANIFEST).parent.as_posix()}/{name}.rs"
      for name in ("identity_budget", "inputs", "link_text", "tools")),
)
FIXTURE_SPEC = {
    "leaf_name": LEAF_NAME,
    "script_text": SCRIPT.decode(),
    "script_bytes": len(SCRIPT),
    "sparse_bytes": LIMIT + 1,
    "standalone": "cli/standalone-over.o",
    "script": "cli/referenced-input.a",
    "leaf": f"link-root/{LEAF_NAME}",
    "prefix_path": NATIVE_PREFIX,
}
LIMITS = {
    "link_input_bytes": LIMIT,
    "link_input_nodes": 4096,
    "inventory_bytes": INVENTORY_LIMIT,
    "inventory_entries": 20000,
    "inventory_depth": 16,
    "lookups": 65536,
    "text_bytes": 1024 * 1024,
    "script_tokens": 16384,
    "script_references": 4096,
    "script_depth": 32,
}
MEASUREMENT = {
    "bytes": "Logical st_size; cumulative budgets use logical lengths.",
    "allocated": "Sparse fixture allocation recorded as st_blocks * 512 on the WSL filesystem.",
    "timing": "Monotonic wall time around the actual Bun CLI process; includes toolchain discovery and "
              "obfuscation; traced runs include strace overhead.",
    "rss": "Polled /proc/<pid>/status VmRSS across the CLI process tree every 25 ms sleep; lower bound. "
           "Traced runs exclude the strace root process from the tree total.",
    "rss_limit": "not measured; polled RSS is a lower bound, not a ceiling",
}


def core_path(run):
    return f"{run}/target/debug/xiao-core"


def work_path(run):
    return f"{run}/cli"


def tracer(run):
    root = f"{run}/scratch/strace/usr"
    return [LOADER, "--library-path", f"{root}/lib/x86_64-linux-gnu", f"{root}/bin/strace"]


def fixture_paths(run, case):
    work = work_path(run)
    if case == "standalone-over":
        return [f"{work}/standalone-over.o"]
    if case == "script-over":
        return [f"{work}/referenced-input.a", f"{run}/link-root/{LEAF_NAME}"]
    return []


def request_id(run, case):
    return f"build-{str(run)[-8:]}-{case}"


def tool_environment(run, manifest):
    paths = {row["role"]: row["path"] for row in manifest["files"]}
    return command_env(run) | {
        "NO_COLOR": "1", "XIAO_HOME": f"{work_path(run)}/home", "XIAO_CORE_PATH": core_path(run),
        "XIAO_CLANG": paths["clang"], "XIAO_LLVM_AS": paths["llvm-as"], "XIAO_LLC": paths["llc"],
        "XIAO_OPT": paths["opt"], "XIAO_RUSTC": RUSTC,
    }


def cli_command(run, case, repo, manifest):
    fixtures = fixture_paths(run, case)
    argv = [BUN, "--preload", f"{repo}/{PRELOAD}", f"{repo}/{CLI}", *BUILD_ARGS]
    env = tool_environment(run, manifest) | {
        REQUEST_ENV: request_id(run, case),
        "XIAO_RUNTIME_LIBRARY": fixtures[0] if fixtures else RUNTIME,
    }
    launched = argv
    if fixtures:
        filters = [arg for path in [core_path(run), *fixtures] for arg in ["-P", path]]
        launched = [*tracer(run), "-ff", "-qq", "-ttt", "-T", "-s", "0", "-y",
                    "-e", f"trace={TRACE_SYSCALLS}", "-e", "signal=none", *filters,
                    "-o", f"{run}/scratch/{case}.trace", *argv]
    return argv, launched, env


def warmup_plan(run, manifest):
    paths = {row["role"]: row["path"] for row in manifest["files"]}
    scratch = f"{run}/scratch"
    clang = paths["clang"]
    return {
        "bun": ([BUN, "--version"], scratch),
        **{name: ([paths[name], "--version"], scratch) for name in ("clang", "llvm-as", "llc", "opt", "linker")},
        "rustc": ([RUSTC, "--version"], scratch),
        "strace": ([*tracer(run), "--version"], scratch),
        "clang-compile": ([clang, "-target", RUST_TARGET, "-x", "c", "-c", "warm.c", "-o", "warm.o"], scratch),
        "clang-link": ([clang, "-target", RUST_TARGET, "-x", "c", "warm.c", "-o", "warm"], scratch),
        "rustc-native-static-libs": (
            [RUSTC, "--crate-type=staticlib", "--print=native-static-libs", f"--target={RUST_TARGET}",
             "-o", "warm.a", "warm.rs"], scratch),
    }


def rust_json(value):
    return json.dumps(value, ensure_ascii=False, sort_keys=True, separators=(",", ":"), allow_nan=False).encode("utf-8")


def embedded(data):
    require(elf_x64(data) and data.count(MAGIC) == 1, "expected one identity in an x86_64 ELF")
    offset = data.index(MAGIC) + len(MAGIC)
    size = int.from_bytes(data[offset:offset + 8], "little")
    content = data[offset + 8:offset + 8 + size]
    require(0 < size < MAX_EVIDENCE and len(content) == size, "invalid ELF identity length")
    require(rust_json(unique_json(content)) == content, "noncanonical embedded identity")
    return content


def encoded(data):
    return base64.b64encode(gzip.compress(data, compresslevel=9, mtime=0)) + b"\n"


def file_state(path):
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1, f"not an independent regular file: {path}")
    return {"bytes": info.st_size, "sha256": file_sha(path), "mtime_ns": info.st_mtime_ns,
            "mode": stat.S_IMODE(info.st_mode)}


def snapshot(work, scratch):
    residue = sorted(str(path) for root in (work, scratch) for path in root.rglob("*")
                     if path.name.startswith(".xiao-obf-") or path.suffix in (".ll", ".bc"))
    require(not residue, f"unexpected IR/BC/staging residue: {residue}")
    output = work / "sub-iterator"
    exe = file_state(output) | {"identity_sha256": sha(embedded(output.read_bytes()))} if output.exists() else None
    cache_root = work / ".xiao-cache"
    cache = {}
    for path in sorted(cache_root.rglob("*")):
        info = path.lstat()
        key = path.relative_to(cache_root).as_posix()
        cache[key] = ({"mode": stat.S_IMODE(info.st_mode), "mtime_ns": info.st_mtime_ns}
                      if stat.S_ISDIR(info.st_mode) else file_state(path))
    return {"exe": exe, "cache": cache, "residue": residue}


def create_sparse(path, prefix):
    with path.open("xb") as stream:
        stream.write(prefix)
        stream.truncate(LIMIT + 1)
        stream.flush()
        os.fsync(stream.fileno())
    path.chmod(0o444)


def fixture_state(path, prefix):
    path = Path(path)
    if path.name == "referenced-input.a":
        require(path.read_bytes() == SCRIPT, "script bytes differ")
        info = path.lstat()
        require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1
                and stat.S_IMODE(info.st_mode) == 0o444, "wrong script file metadata")
        return file_state(path) | {"path": str(path), "allocated_bytes": info.st_blocks * 512}
    info = path.lstat()
    require(stat.S_ISREG(info.st_mode) and info.st_nlink == 1 and info.st_size == LIMIT + 1
            and stat.S_IMODE(info.st_mode) == 0o444, "wrong sparse file metadata")
    with path.open("rb") as stream:
        require(stream.read(len(prefix)) == prefix, "sparse object prefix differs")
        fd = stream.fileno()
        data = os.lseek(fd, 0, os.SEEK_DATA)
        hole = os.lseek(fd, 0, os.SEEK_HOLE)
        try:
            os.lseek(fd, hole, os.SEEK_DATA)
        except OSError as error:
            require(error.errno == errno.ENXIO, "could not verify the trailing hole")
        else:
            raise ValueError("unexpected extent after the first hole")
    require(data == 0 and 0 < hole < LIMIT + 1, "unexpected sparse extent layout")
    return {"path": str(path), "bytes": info.st_size, "allocated_bytes": info.st_blocks * 512,
            "mtime_ns": info.st_mtime_ns, "mode": stat.S_IMODE(info.st_mode),
            "prefix_sha256": sha(prefix), "first_data": data, "first_hole": hole, "tail_is_hole": True}


def root_inventory(run):
    root = run / "link-root"
    require({path.name for path in root.iterdir()} == set(NATIVE_INPUTS), "unexpected base search inventory")
    return {name: file_record(root / name) | {"origin": f"/usr/lib/x86_64-linux-gnu/{origin}"}
            for name, origin in NATIVE_INPUTS.items()}


def materials(manifest):
    records = [file_record(row["path"]) for row in manifest["files"]]
    require([row["sha256"] for row in records] == [row["sha256"] for row in manifest["files"]],
            "fixed manifest materials differ")
    return records + [file_record(path) for path in (BUN, RUNTIME, NATIVE_PREFIX,
                                                     *manifest["link_inputs_before"][1:], *manifest["link_inputs_after"])]


def verify_build_on_disk(run):
    prep = unique_json((run / "prepare.json").read_bytes())
    require(prep["run_dir"] == str(run) and prep["checkout_head"] == HEAD and prep["batch"] == BATCH
            and prep["build"]["exit"] == 0, "prepared candidate metadata does not match")
    archive_raw = (run / "source.tar").read_bytes()
    require(archive_raw == git(*ARCHIVE_ARGS), "prepared tar differs from canonical HEAD archive")
    with tarfile.open(fileobj=io.BytesIO(archive_raw), mode="r:") as archive:
        original, files = canonical_archive(archive)
        require(prep["archive"] == {"argv": list(ARCHIVE_ARGS), "sha256": sha(archive_raw),
                                    "bytes": len(archive_raw), "files": files, "line_endings": "LF"},
                "prepared archive record differs")
        candidate = candidate_manifest(original, str(run))
        expected_files = {member.name: member for member in archive.getmembers() if member.isfile()}
        for name, member in expected_files.items():
            path = run / "source" / name
            expected = candidate if name == MANIFEST else archive.extractfile(member).read()
            require(path.is_file() and path.resolve() == path and path.read_bytes() == expected,
                    f"snapshot input differs: {name}")
        actual_files = {path.relative_to(run / "source").as_posix() for path in (run / "source").rglob("*")
                        if not path.is_dir() or path.is_symlink()}
        require(actual_files == set(expected_files), "unexpected file in the isolated source tree")
    require(prep["original_manifest_sha256"] == sha(original)
            and prep["candidate_manifest_sha256"] == sha(candidate), "prepared manifest hashes differ")
    require(root_inventory(run) == prep["private_root"], "prepared search inventory differs")
    verify_core_on_disk(run, prep, candidate)
    return prep, candidate


def verify_core_on_disk(run, prep, candidate):
    core = Path(core_path(run))
    data = core.read_bytes()
    record = {"path": str(core), "bytes": len(data), "sha256": sha(data),
              "elf_class": 64, "elf_machine": 62, "embedded_manifest_matches": True}
    require(core.resolve() == core and elf_x64(data) and len(data) >= 64 + len(candidate)
            and data.count(candidate) == 1 and record == prep["build"]["core"],
            "prepared core differs")
    return record


def warmup(run, manifest):
    scratch = run / "scratch"
    (scratch / "warm.c").write_bytes(WARMUP_C)
    (scratch / "warm.rs").write_bytes(WARMUP_RS)
    logs = {}
    try:
        for name, (argv, cwd) in warmup_plan(run, manifest).items():
            result, row = run_logged(argv, cwd, tool_environment(run, manifest), WARMUP_TIMEOUT)
            require(row["exit"] == 0, f"warmup failed: {name}: {result.stderr!r}")
            logs[name] = row | {"stdout": result.stdout.decode(), "stderr": result.stderr.decode()}
        require(elf_x64((scratch / "warm").read_bytes()) and (scratch / "warm.a").is_file(),
                "warmup outputs differ")
        markers = re.findall(r"(?m)^note: native-static-libs: \S.*$", logs["rustc-native-static-libs"]["stderr"])
        require(markers == [NATIVE_STATIC_LIBS.decode()], "native-static-libs marker differs")
    finally:
        for name in ("warm.c", "warm.rs", "warm.o", "warm", "warm.a"):
            (scratch / name).unlink(missing_ok=True)
    return logs


class Sampler:
    """Poll process RSS and the threads of the observed candidate core."""

    def __init__(self):
        self.samples = 0
        self.peak = 0
        self.first = None
        self.last = None
        self.processes = {}
        self.core_threads = defaultdict(set)

    def sample(self, root, core, exclude_root, start):
        now = time.monotonic_ns() - start
        if self.first is None:
            self.first = now
        self.last = now
        self.samples += 1
        snapshot = {}
        try:
            entries = os.listdir("/proc")
        except OSError:
            entries = []
        for entry in entries:
            if not entry.isdigit():
                continue
            pid = int(entry)
            proc = Path(f"/proc/{pid}")
            try:
                status = (proc / "status").read_text()
                image = os.readlink(proc / "exe")
                tasks = [int(task.name) for task in (proc / "task").iterdir()]
            except (FileNotFoundError, ProcessLookupError, PermissionError, NotADirectoryError):
                continue
            parent = re.search(r"^PPid:\s+(\d+)$", status, re.M)
            rss = re.search(r"^VmRSS:\s+(\d+) kB$", status, re.M)
            snapshot[pid] = {"ppid": int(parent[1]) if parent else 0, "image": image,
                             "tasks": tasks, "rss_kib": int(rss[1]) if rss else None}
        pids = {root} if root in snapshot else set()
        changed = True
        while changed:
            changed = False
            for pid, row in snapshot.items():
                if pid not in pids and row["ppid"] in pids:
                    pids.add(pid)
                    changed = True
        pids.update(pid for pid, row in snapshot.items() if row["image"] == core)
        total = 0
        for pid in sorted(pids):
            row = snapshot[pid]
            if pid == root and exclude_root:
                continue
            if row["rss_kib"] is None:
                continue
            rss_kib = row["rss_kib"]
            total += rss_kib
            key = (pid, row["image"])
            recorded = self.processes.setdefault(
                key, {"pid": pid, "image": row["image"], "samples": 0, "peak_kib": 0})
            recorded["samples"] += 1
            recorded["peak_kib"] = max(recorded["peak_kib"], rss_kib)
            if row["image"] == core:
                self.core_threads[pid].update(row["tasks"])
        self.peak = max(self.peak, total)

    def report(self, core, traced):
        rows = list(self.processes[key] for key in sorted(self.processes))
        core_rows = [row for row in rows if row["image"] == core]
        require(len(core_rows) == 1 and core_rows[0]["peak_kib"] > 0, "did not sample one actual candidate core")
        pid = core_rows[0]["pid"]
        require(self.samples > 0 and self.first is not None and self.first <= self.last, "invalid RSS sampling")
        require(self.peak >= max(row["peak_kib"] for row in rows), "tree RSS peak below a process peak")
        return {"samples": self.samples, "tree_peak_kib": self.peak, "core_peak_kib": core_rows[0]["peak_kib"],
                "first_sample_ns": self.first, "last_sample_ns": self.last, "sleep_ns": POLL_NS,
                "core_pid": pid, "core_tids": sorted(self.core_threads[pid]), "traced": traced,
                "processes": rows}


def measured_cli(argv, cwd, env, scratch, core, traced):
    sampler = Sampler()
    with (scratch / "cli.stdout").open("w+b") as out, (scratch / "cli.stderr").open("w+b") as err:
        epoch_start = time.time_ns()
        started = time.monotonic_ns()
        with subprocess.Popen(argv, cwd=cwd, env=env, stdout=out, stderr=err, start_new_session=True) as process:
            try:
                while process.poll() is None:
                    require(time.monotonic_ns() - started < CLI_TIMEOUT * 10**9, "Bun CLI timed out")
                    sampler.sample(process.pid, core, traced, started)
                    time.sleep(POLL_NS / 10**9)
            finally:
                if process.poll() is None:
                    os.killpg(process.pid, signal.SIGKILL)
        elapsed = time.monotonic_ns() - started
        epoch_end = time.time_ns()
        require(elapsed <= CLI_TIMEOUT * 10**9, "Bun CLI wall time exceeded timeout")
        out.seek(0)
        err.seek(0)
        stdout = out.read(MAX_EVIDENCE + 1)
        stderr = err.read(MAX_EVIDENCE + 1)
        require(len(stdout) <= MAX_EVIDENCE and len(stderr) <= MAX_EVIDENCE,
                "CLI stream exceeds the evidence size limit")
        return (process.returncode, stdout, stderr,
                {"elapsed_ns": elapsed, "epoch_start_ns": epoch_start, "epoch_end_ns": epoch_end,
                 "rss": sampler.report(core, traced)})


def collect_trace(scratch, case):
    files = sorted(scratch.glob(f"{case}.trace.*"), key=lambda path: int(path.suffix[1:]))
    require(files, f"{case}: no trace files were produced")
    evidence = []
    for log in files:
        require(log.is_file() and not log.is_symlink(), "trace file is not a regular file")
        tid = log.suffix[1:].encode()
        evidence.extend(tid + b" " + line for line in log.read_bytes().splitlines(keepends=True))
    raw = b"".join(evidence)
    require(0 < len(raw) <= MAX_DECODED and raw.endswith(b"\n") and b"\r" not in raw,
            "trace is empty, too large, or not LF")
    raw.decode("utf-8")
    return encoded(raw), {"raw_bytes": len(raw), "sha256": sha(raw), "lines": raw.count(b"\n")}


def put(receipt, name, data):
    require(len(data) < MAX_EVIDENCE and b"\r" not in data and (not data or data.endswith(b"\n")),
            f"not bounded LF evidence: {name}")
    data.decode("utf-8")
    (receipt / name).write_bytes(data)


def capture_case(run, case, receipt, manifest, prefix, candidate):
    work, scratch = run / "cli", run / "scratch"
    fixtures = fixture_paths(run, case)
    if case == "script-over":
        script = Path(fixtures[0])
        with script.open("xb") as stream:
            stream.write(SCRIPT)
        script.chmod(0o444)
    if fixtures:
        create_sparse(Path(fixtures[-1]), prefix)
    try:
        inputs = [fixture_state(path, prefix) for path in fixtures]
        before = snapshot(work, scratch)
        argv, launched, env = cli_command(run, case, REPO.as_posix(), manifest)
        print(f"Running {case} through Bun", flush=True)
        tracked = bool(fixtures)
        code, out, err, timing = measured_cli(launched, work, env, scratch, core_path(run), tracked)
        print(f"{case}: exit {code} in {timing['elapsed_ns'] / 10**9:.3f} s", flush=True)
        require(not err and out.count(b"\n") == 1 and out.endswith(b"\n"), f"CLI streams differ: {out!r} {err!r}")
        response = unique_json(out)
        require(response.get("request_id") == request_id(run, case) and response["exit_code"] == code,
                f"{case}: response does not bind to the actual request/exit")
        trace = None
        if fixtures:
            require(code == 2 and response.get("type") == "error"
                    and response["error"]["code"] == ERROR_CODE and response["error"]["phase"] == STAGE,
                    f"{case}: rejection differs: {response!r}")
            trace_data, trace = collect_trace(scratch, case)
            put(receipt, f"{case}.trace.gz.b64", trace_data)
        else:
            require(code == 0 and response.get("type") == "result", f"{case}: expected success: {response!r}")
            publication = unique_json(response["value"]["value"])
            require(publication["published"] is True
                    and publication["cache_hit"] is (case == "baseline-hit"), f"baseline publication differs: {response!r}")
        after = snapshot(work, scratch)
        require(inputs == [fixture_state(path, prefix) for path in fixtures], "fixtures changed during build")
        if fixtures:
            require(before == after, f"{case}: publication or success cache changed")
            require(before["exe"] is not None and before["residue"] == []
                    and before["cache"] != {}, f"{case}: prior EXE or cache missing")
        elif case == "baseline-miss":
            require(before == {"exe": None, "cache": {}, "residue": []}
                    and after["exe"] is not None and after["residue"] == []
                    and after["cache"] != {}, f"{case}: unexpected clean-miss state")
        else:
            require(before["exe"] is not None and after["exe"] is not None
                    and before["exe"]["identity_sha256"] == after["exe"]["identity_sha256"]
                    and before["exe"]["sha256"] == after["exe"]["sha256"]
                    and after["exe"]["mtime_ns"] > before["exe"]["mtime_ns"]
                    and before["cache"] == after["cache"] and after["residue"] == [],
                    f"{case}: cache hit changed the publication or cache")
        result, execution = run_logged([f"{work}/sub-iterator"], work, command_env(run), 15)
        require((result.returncode, result.stdout, result.stderr) == (0, b"1\n", b""),
                f"{case}: existing executable no longer works")
        for suffix, data in (("stdout.log", out), ("stderr.log", err),
                             ("run.stdout.log", result.stdout), ("run.stderr.log", result.stderr)):
            put(receipt, f"{case}.{suffix}", data)
        row = {
            "case": case, "argv": argv, "launched_argv": launched, "cwd": str(work), "env": env,
            "exit": code, "code": ERROR_CODE if fixtures else None, "stage": STAGE if fixtures else None,
            "request_id": request_id(run, case), "traced": tracked,
            "stdout": out.decode(), "stderr": err.decode(),
            "status": "rejected" if fixtures else "success",
            "cache_hit": None if fixtures else case == "baseline-hit",
            "elapsed_ns": timing["elapsed_ns"], "epoch_start_ns": timing["epoch_start_ns"],
            "epoch_end_ns": timing["epoch_end_ns"], "rss": timing["rss"],
            "fixtures_before": inputs, "fixtures_after": inputs,
            "inventory_logical_bytes": inventory_bytes(run, fixtures),
            "before": before, "after": after,
            "identity_sha256_before": before["exe"]["identity_sha256"] if before["exe"] else None,
            "identity_sha256": (after["exe"] or before["exe"])["identity_sha256"],
            "exe_sha256_before": before["exe"]["sha256"] if before["exe"] else None,
            "exe_sha256": (after["exe"] or before["exe"])["sha256"],
            "candidate_core": {"sha256": candidate["core_sha256"], "bytes": candidate["core_bytes"],
                               "manifest_sha256": candidate["manifest_sha256"]},
            "trace": trace,
            "run": execution | {"stdout_hex": result.stdout.hex(), "stderr_hex": result.stderr.hex()},
        }
        if fixtures:
            row.update({"protected": True, "cache_unchanged": True, "exe_unchanged": True,
                        "no_ir_or_staging": True})
        return row
    finally:
        for path in fixtures:
            Path(path).unlink(missing_ok=True)


def inventory_bytes(run, fixtures):
    root = run / "link-root"
    expected = set(NATIVE_INPUTS) | ({LEAF_NAME} if len(fixtures) == 2 else set())
    require({path.name for path in root.iterdir()} == expected, "search inventory changed")
    return sum((root / name).stat().st_size for name in expected)


def capture(run, receipt):
    check_checkout()
    owned_run(run)
    require(not any((run / "cli").iterdir()), "CLI work directory is not empty")
    require(all(not (parent / "config.xiao").exists() for parent in (run / "cli", run, run.parent, Path("/"))),
            "ambient config.xiao")
    prep, candidate_bytes = verify_build_on_disk(run)
    manifest = unique_json(candidate_bytes)
    put(receipt, "candidate-linux.json", candidate_bytes)
    put(receipt, "cargo.log", (run / "scratch/cargo.log").read_bytes())
    source = repo_blob(SOURCE)
    require(source.endswith(b"\n") and b"\r" not in source, "non-LF Xiao input")
    (run / "cli/sub-iterator.xiao").write_bytes(source)
    fixed = materials(manifest)
    prefix = Path(NATIVE_PREFIX).read_bytes()
    require(elf_x64(prefix), "fixture prefix is not a native x86_64 object")
    put(receipt, "native-prefix.o.b64", base64.b64encode(prefix) + b"\n")
    smoke = warmup(run, manifest)
    require(all(smoke["strace"][stream] == prep["strace"]["version"][stream]
                for stream in ("stdout", "stderr")), "staged strace version changed after preparation")
    core_before = prep["build"]["core"]
    candidate = {"core_sha256": core_before["sha256"], "core_bytes": core_before["bytes"],
                 "manifest_sha256": prep["candidate_manifest_sha256"]}
    rows = [capture_case(run, case, receipt, manifest, prefix, candidate) for case in CASES]
    require(rows[0]["before"] == {"exe": None, "cache": {}, "residue": []}
            and all(row["before"] == previous["after"] for previous, row in zip(rows, rows[1:])),
            "publication/cache state chain differs")
    require(rows[1]["after"]["cache"] == rows[0]["after"]["cache"]
            and rows[1]["identity_sha256"] == rows[0]["identity_sha256"]
            and rows[1]["exe_sha256"] == rows[0]["exe_sha256"]
            and rows[1]["after"]["exe"]["mtime_ns"] > rows[0]["after"]["exe"]["mtime_ns"],
            "cache hit did not preserve cache or advance EXE mtime")
    core_after = verify_core_on_disk(run, prep, candidate_bytes)
    require(materials(manifest) == fixed and root_inventory(run) == prep["private_root"]
            and (run / "cli/sub-iterator.xiao").read_bytes() == source,
            "fixed materials or search root changed")
    output = (run / "cli/sub-iterator").read_bytes()
    identity = embedded(output)
    identity_value = unique_json(identity)
    require(identity_value["core_sha256"] == prep["build"]["core"]["sha256"]
            and identity_value["source_sha256"] == sha(source)
            and identity_value["budget_policy"] == BUDGET_POLICY, "baseline identity binding differs")
    put(receipt, "baseline.identity.json", identity + b"\n")
    cache = run / "cli/.xiao-cache" / DOMAIN / sha(identity)
    success = (cache / "success.json").read_bytes()
    require((cache / "artifact").read_bytes() == output, "success cache executable differs")
    put(receipt, "baseline.success.json", success + b"\n")
    require(all(row["inventory_logical_bytes"] < INVENTORY_LIMIT for row in rows), "inventory overflow")
    require(rows[0]["identity_sha256"] == sha(identity) == rows[1]["identity_sha256"]
            and all(row["identity_sha256"] == sha(identity) for row in rows[2:])
            and rows[0]["exe_sha256"] == sha(output) == rows[1]["exe_sha256"],
            "case identity or EXE binding differs")
    bun_version = smoke["bun"]["stdout"].strip()
    require(re.fullmatch(r"\d+\.\d+\.\d+", bun_version), "invalid Bun version")
    return {
        "schema_version": 2, "batch": BATCH, "complete": True, "head": HEAD,
        "checkout_head": HEAD, "checkout_path": REPO.as_posix(),
        "branch": git("branch", "--show-current").decode().strip(),
        "platform": platform.platform(), "platform_family": "wsl-linux-x86_64",
        "kernel": platform.release(),
        "distribution": platform.freedesktop_os_release().get("PRETTY_NAME"),
        "python": platform.python_version(), "bun_path": BUN, "bun": bun_version,
        "run_dir": str(run),
        "archive": prep["archive"], "prepare": prep, "core_after": core_after,
        "fixed_materials": fixed, "records": rows, "warmup": smoke,
        "warmup_env": tool_environment(run, manifest),
        "fixture_source": {"path": NATIVE_PREFIX, "sha256": sha(prefix), "bytes": len(prefix)},
        "fixture_spec": FIXTURE_SPEC,
        "source_path": SOURCE, "source_sha256": sha(source),
        "source_blobs": {path: sha(repo_blob(path)) for path in SOURCE_FILES},
        "limits": LIMITS, "budget_policy": BUDGET_POLICY,
        "measurement": MEASUREMENT,
        "read_evidence": {"method": "source-order+path-filtered-strace+prepare-metadata-check",
                          "block_bytes": 64 * 1024,
                          "sources": {path: sha(repo_blob(path)) for path in SOURCE_FILES}},
        "not_run": NOT_RUN,
    }


def run_probe(run, receipt):
    owned_run(run)
    receipt_ready = False
    try:
        require(receipt.is_absolute() and receipt.parent.resolve() == receipt.parent
                and not receipt.is_symlink()
                and not receipt.is_relative_to(REPO) and not receipt.is_relative_to(run),
                "receipt must be an external path")
        receipt_ready = (receipt.is_dir() and not receipt.is_symlink()
                         and receipt.resolve() == receipt and not any(receipt.iterdir()))
        require(receipt_ready, "receipt directory must exist and be empty")
        body = capture(run, receipt)
    finally:
        cleanup = clean_run(run)
        if receipt_ready:
            put(receipt, "cleanup.json", json_bytes(cleanup))
    require(cleanup["removed"] and not cleanup["leftovers"]
            and all(row["removed"] for row in cleanup["paths"].values()), "run cleanup incomplete")
    body["cleanup"] = cleanup
    body["artifacts"] = {path.name: sha(path.read_bytes()) for path in sorted(receipt.iterdir())}
    supporting = {}
    for name in CAPTURE_SUPPORT:
        data = (HERE / name).read_bytes()
        put(receipt, name, data)
        supporting[name] = sha(data)
    body["supporting_artifacts"] = supporting
    put(receipt, "summary.json", json_bytes(body))
    print(f"Raw capture complete: {receipt}", flush=True)


def main():
    require(__debug__, "probe.py requires Python without optimization")
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, required=True)
    parser.add_argument("--receipt", type=Path, required=True)
    args = parser.parse_args()
    run_probe(args.run_dir, args.receipt)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"probe: {error}")
