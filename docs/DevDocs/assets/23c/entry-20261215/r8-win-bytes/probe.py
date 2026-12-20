"""Run the Windows Bun CLI at the cumulative search-inventory byte boundary."""

import argparse
from base64 import encodebytes
from contextlib import contextmanager
import ctypes as ct
from ctypes import wintypes as wt
import gzip
import math
import os
from pathlib import Path
import platform
import re
import shutil
import stat
import subprocess
import sys
import tempfile
import time

sys.dont_write_bytecode = True

from prepare import (
    BATCH, HEAD, HERE, MANIFEST, REPO, archive_args, build_script, candidate_bytes,
    check_build_elapsed, check_checkout, core_path, git, lf, previous, prior, require, run_path, sha, unique_json,
)

SOURCE = prior.SOURCE
REQUEST_ENV = "XIAO_R8_WIN_BYTES_REQUEST_ID"
PRELOAD = (HERE / "request-id.ts").relative_to(REPO).as_posix()
SUPPORT = (".gitattributes", "prepare.py", "probe.py", "request-id.ts")
DOMAIN = "xiao.obfuscation.v1"
FIXED_TOTALS = {"nodes": 668, "files": 665, "directories": 3, "bytes": 955_074_140, "depth": 1}
BYTE_LIMIT = prior.LIMITS["bytes"]
EXACT = BYTE_LIMIT - FIXED_TOTALS["bytes"]
BLOCK = 64 * 1024
SPARSE = "a-sparse.bin"
TAIL = "z-tail.bin"
CASES = ("bytes-exact", "bytes-exact-hit", "bytes-over", "bytes-over-locked")
EXPECTED_ERRORS = {
    "bytes-over": (2, "X11-CLI-OBF-007", "identity-resource-budget"),
    "bytes-over-locked": (2, "X11-CLI-OBF-003", "identity-input-read"),
}
ARTIFACT = "artifact-exact.exe.gz.b64"
CANDIDATE = "candidate-windows.json"
BUILD_COMMAND = "build-command.txt"
BUILD_LOG = "windows-core-build.log"
CLEANUP_PATHS = {
    "fixture": "fixture", "snapshot": "source", "archive": "source.tar", "core": "target/debug/xiao-core.exe",
    "target": "target", "work": "cli", "cache": "cli/.xiao-cache", "scratch": "tmp",
}
OBF = "core/rust/crates/xiao-codegen-llvm/src/"
READ_SOURCES = [OBF + name for name in ("obfuscation/identity_budget.rs", "obfuscation/inputs.rs",
                                       "obfuscation/tools.rs", "obfuscation.rs")]
NOT_RUN = {
    "path-specific-windows-kernel-trace": "The lock is path-specific. GetProcessIoCounters covers the entire core, including preflight.",
    "deadline-and-blocked-io": "No deadline or preemption fixture was run.",
    "fla": "The CLI used -sub.",
    "rss-hard-ceiling": "The process-tree working-set samples are a lower bound.",
}


def request_id(run, case):
    return f"build-{str(run).rsplit('-', 1)[-1]}-{case}"


def capture_file(receipt, name, data):
    require(len(data) < prior.EVIDENCE_LIMIT and b"\r" not in data, f"invalid evidence bytes: {name}")
    data.decode("utf-8")
    (receipt / name).write_bytes(data)


def snapshot_state(work, scratch):
    result = prior.state(work, scratch)
    exe = work / prior.OUTPUT_NAME
    cache = work / f".xiao-cache/{DOMAIN}"
    return result | {
        "exe_bytes": exe.stat().st_size if exe.is_file() else None,
        "exe_mtime_ns": exe.stat().st_mtime_ns if exe.is_file() else None,
        "cache_directories": sorted(path.relative_to(cache).as_posix() for path in cache.rglob("*") if path.is_dir()),
    }


class Sampler(prior.Sampler):
    """Add the observed core image path to GetProcessIoCounters and working-set data."""

    def __init__(self, pid):
        super().__init__(pid)
        self.query_image = prior.api(ct.WinDLL("kernel32", use_last_error=True), "QueryFullProcessImageNameW",
                                     wt.BOOL, wt.HANDLE, wt.DWORD, wt.LPWSTR, ct.POINTER(wt.DWORD))

    def counters(self, pid):
        handle, row = self.processes[pid]
        if row["exe"].lower() == "xiao-core.exe" and "image" not in row:
            image = ct.create_unicode_buffer(32768)
            size = wt.DWORD(len(image))
            if self.query_image(handle, 0, image, ct.byref(size)):
                row["image"] = str(Path(image.value))
        return super().counters(pid)


def measured_cli(argv, work, env):
    with tempfile.TemporaryFile(dir=env["TEMP"]) as stdout, tempfile.TemporaryFile(dir=env["TEMP"]) as stderr:
        started = time.monotonic()
        process = subprocess.Popen(argv, cwd=work, env=env, stdout=stdout, stderr=stderr)
        sampler = None
        timed_out = False
        try:
            sampler = Sampler(process.pid)
            while process.poll() is None:
                sampler.sample()
                if time.monotonic() - started > 380:
                    timed_out = True
                    break
                time.sleep(prior.RSS_INTERVAL)
        finally:
            try:
                if process.poll() is None:
                    subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)], capture_output=True, timeout=15)
                    process.wait(timeout=15)
                elapsed = round(time.monotonic() - started, 3)
                resources = sampler.finish() if sampler is not None else None
            finally:
                if sampler is not None:
                    sampler.close_all()
        stdout.seek(0)
        stderr.seek(0)
        return process.returncode, elapsed, resources, lf(stdout.read()), lf(stderr.read()), timed_out


def verify_pe(data):
    machine = prior.exe_machine(data)
    offset = int.from_bytes(data[60:64], "little")
    require(machine == 0x8664 and data[offset + 24:offset + 26] == b"\x0b\x02", "expected PE32+ x86_64")
    return machine


def inspect_core(core, candidate):
    data = core.read_bytes()
    require(data.count(candidate) == 1, "embedded candidate manifest differs")
    return {"sha256": sha(data), "bytes": len(data), "machine": verify_pe(data), "manifest_sha256": sha(candidate)}


def fixed_inventory(manifest):
    result = []
    for root in manifest["link_directories"]:
        entries = prior.inventory(Path(root))
        result.append({"root": root, "entries": entries, "totals": prior.totals(entries)})
    return result


def inventory_totals(fixed):
    return {name: sum(root["totals"][name] for root in fixed)
            for name in ("nodes", "files", "directories", "bytes")} | {
        "depth": max(root["totals"]["depth"] for root in fixed),
    }


def stage_build(run, receipt, original, checkout):
    build = unique_json((run / "build.json").read_bytes())
    check_build_elapsed(build["elapsed_seconds"])
    archive = run / "source.tar"
    archive_raw = git(REPO, *archive_args())
    archive_sha = sha(archive_raw)
    candidate = (run / "source" / MANIFEST).read_bytes()
    require(build["checkout_head"] == checkout and build["archive_sha256"] == archive_sha
            and archive.read_bytes() == archive_raw, "prepared checkout or canonical LF archive differs")
    require(candidate == candidate_bytes(original, run.as_posix()), "candidate manifest bytes differ")
    require(previous.check_snapshot(run, archive, candidate, original) == build["snapshot_files_checked"],
            "final snapshot differs")
    core = inspect_core(core_path(run), candidate)
    require(build["exit"] == 0 and all(core[field] == build[f"core_{field}"] for field in ("sha256", "bytes", "machine"))
            and core["manifest_sha256"] == build["manifest_sha256"] and build["embedded_manifest_matches"] is True,
            "build does not match the candidate core")
    command = (run / "build.cmd").read_bytes()
    require(command == build_script(run.as_posix(), archive_sha, sha(candidate)), "build command differs")
    output = previous.decode_build_log((run / "core.raw.log").read_bytes())
    capture_file(receipt, CANDIDATE, candidate)
    capture_file(receipt, BUILD_COMMAND, command)
    capture_file(receipt, BUILD_LOG, build_log_header(build) + output)
    return build, candidate


def build_log_header(build):
    return prior.canonical({"batch": BATCH, "source_head": HEAD, "build": build}) + b"\n"


def cli_environment(run, work, manifest):
    tools = {item["role"]: item["path"] for item in manifest["files"]}
    overrides = {name: tools[role] for role, name in prior.TOOL_ENV.items()} | {
        "XIAO_RUNTIME_LIBRARY": str(prior.RUNTIME),
        "XIAO_HOME": str(work / "home"),
        "TEMP": str(run / "tmp"),
        "TMP": str(run / "tmp"),
        "NO_COLOR": "1",
        "RUSTUP_TOOLCHAIN": prior.TOOLCHAIN,
    }
    env = {key: value for key, value in os.environ.items() if not key.upper().startswith("XIAO_")}
    prefix = str(prior.LLVM / "bin")
    env.update(overrides)
    env["PATH"] = prefix + os.pathsep + env["PATH"]
    return env, overrides | {"path_prefix": prefix}


def warmup_tools(env, scratch, manifest):
    """Record all tool invocations and outputs, including the native-library probe."""
    paths = {item["role"]: str(Path(item["path"])) for item in manifest["files"]}
    rustc = shutil.which("rustc", path=env["PATH"])
    require(rustc is not None, "rustc not found on PATH")
    comspec = env["COMSPEC"]
    logs = {}

    def invoke(name, argv, cwd):
        started = time.monotonic()
        result = subprocess.run(argv, env=env, cwd=cwd, capture_output=True, timeout=180)
        row = {"argv": argv, "cwd": cwd.as_posix(), "exit": result.returncode,
               "elapsed_seconds": round(time.monotonic() - started, 3),
               "stdout": lf(result.stdout).decode("utf-8"), "stderr": lf(result.stderr).decode("utf-8")}
        require(result.returncode == 0, f"warmup failed: {name}: {row}")
        logs[name] = row
        return row

    for name in (*prior.TOOL_ENV, "linker", "rustc"):
        exe = rustc if name == "rustc" else paths[name]
        invoke(name, f'{comspec} /d /c call "{exe}" --version', scratch)

    clang_dir = scratch / "warmup-clang"
    clang_dir.mkdir()
    (clang_dir / "probe.c").write_bytes(b"int main(void) { return 0; }\n")
    for mode, args in (("compile", ["-c", "probe.c", "-o", "probe.obj"]), ("link", ["probe.c", "-o", "probe.exe"])):
        invoke(f"clang-probe-{mode}", [paths["clang"], "-target", "x86_64-pc-windows-msvc", "-x", "c", *args], clang_dir)
    verify_pe((clang_dir / "probe.exe").read_bytes())

    rust_dir = scratch / "warmup-rust"
    rust_dir.mkdir()
    source = rust_dir / "probe.rs"
    source.write_bytes(b"pub fn xiao_native_library_probe() {}\n")
    argv = [rustc, "--crate-type=staticlib", "--print=native-static-libs", "--target=x86_64-pc-windows-msvc",
            "-o", str(rust_dir / "probe.lib"), str(source)]
    native = invoke("rustc-native-static-libs", argv, rust_dir)
    require(len(re.findall(r"(?m)^note: native-static-libs: \S", native["stderr"])) == 1
            and (rust_dir / "probe.lib").is_file(), "rustc native-static-libs marker or output missing")
    shutil.rmtree(clang_dir)
    shutil.rmtree(rust_dir)
    return logs


def file_handle(file):
    import msvcrt

    return msvcrt.get_osfhandle(file.fileno())


def create_sparse(path, length):
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    ioctl = prior.api(kernel, "DeviceIoControl", wt.BOOL, wt.HANDLE, wt.DWORD, wt.LPVOID, wt.DWORD, wt.LPVOID,
                     wt.DWORD, ct.POINTER(wt.DWORD), wt.LPVOID)
    seek = prior.api(kernel, "SetFilePointerEx", wt.BOOL, wt.HANDLE, ct.c_int64, wt.LPVOID, wt.DWORD)
    eof = prior.api(kernel, "SetEndOfFile", wt.BOOL, wt.HANDLE)
    with path.open("x+b", buffering=0) as file:
        handle = file_handle(file)
        returned = wt.DWORD()
        if not (ioctl(handle, 0x900C4, None, 0, None, 0, ct.byref(returned), None)
                and seek(handle, length, None, 0) and eof(handle)):
            raise ct.WinError(ct.get_last_error())


def describe_fixture(fixture):
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    compressed_size = prior.api(kernel, "GetCompressedFileSizeW", wt.DWORD, wt.LPCWSTR, ct.POINTER(wt.DWORD))
    rows = []
    for entry in prior.inventory(fixture):
        path = fixture / entry["name"]
        info = path.lstat()
        require(stat.S_ISREG(info.st_mode), f"unexpected fixture entry: {path}")
        high = wt.DWORD()
        ct.set_last_error(0)
        low = compressed_size(str(path), ct.byref(high))
        if low == 0xFFFFFFFF and ct.get_last_error():
            raise ct.WinError(ct.get_last_error())
        # Keep the receipt field name for the GetCompressedFileSizeW result.
        rows.append(entry | {"allocation_bytes": (high.value << 32) | low, "attributes": info.st_file_attributes,
                             "volume": info.st_dev, "file_id": info.st_ino, "mtime_ns": info.st_mtime_ns})
    return rows


def check_fixture(case, entries):
    over = case in EXPECTED_ERRORS
    require([row["name"] for row in entries] == ([SPARSE, TAIL] if over else [SPARSE]), f"{case}: fixture order differs")
    sparse = entries[0]
    require(sparse["bytes"] == (BYTE_LIMIT if over else EXACT)
            and sparse["attributes"] & stat.FILE_ATTRIBUTE_SPARSE_FILE and sparse["allocation_bytes"] == 0,
            f"{case}: sparse metadata differs")
    if over:
        tail = entries[1]
        require(tail["bytes"] == 1 and not tail["attributes"] & stat.FILE_ATTRIBUTE_SPARSE_FILE
                and tail["allocation_bytes"] > 0, f"{case}: tail metadata differs")


def read_byte(path, offset):
    read = prior.api(ct.WinDLL("kernel32", use_last_error=True), "ReadFile", wt.BOOL,
                     wt.HANDLE, wt.LPVOID, wt.DWORD, ct.POINTER(wt.DWORD), wt.LPVOID)
    with path.open("rb", buffering=0) as file:
        file.seek(offset)
        buffer, count = ct.create_string_buffer(1), wt.DWORD()
        ct.set_last_error(0)
        ok = bool(read(file_handle(file), buffer, 1, ct.byref(count), None))
        return {"offset": offset, "ok": ok, "winerror": 0 if ok else ct.get_last_error(),
                "read_bytes": count.value, "data_hex": buffer.raw[:count.value].hex()}


@contextmanager
def lock_last_byte(path, observation):
    kernel = ct.WinDLL("kernel32", use_last_error=True)
    lock = prior.api(kernel, "LockFileEx", wt.BOOL, wt.HANDLE, wt.DWORD, wt.DWORD, wt.DWORD, wt.DWORD,
                     ct.POINTER(prior.Overlapped))
    unlock = prior.api(kernel, "UnlockFileEx", wt.BOOL, wt.HANDLE, wt.DWORD, wt.DWORD, wt.DWORD,
                       ct.POINTER(prior.Overlapped))
    offset = BYTE_LIMIT - 1
    observation.update({"file": path.as_posix(), "offset": offset, "length": 1, "lock_flags": 3,
                        "before_lock": read_byte(path, offset)})
    with path.open("rb", buffering=0) as file:
        handle = file_handle(file)
        overlap = prior.Overlapped(offset=offset)
        if not lock(handle, 3, 0, 1, 0, ct.byref(overlap)):
            raise ct.WinError(ct.get_last_error())
        try:
            observation["preceding_byte"] = read_byte(path, offset - 1)
            observation["while_locked"] = read_byte(path, offset)
            require(observation["while_locked"] ==
                    {"offset": offset, "ok": False, "winerror": 33, "read_bytes": 0, "data_hex": ""},
                    "independent ReadFile did not see the last-byte lock")
            yield
        finally:
            if not unlock(handle, 0, 1, 0, ct.byref(overlap)):
                raise ct.WinError(ct.get_last_error())
    observation["after_unlock"] = read_byte(path, offset)
    require(observation["before_lock"] == observation["after_unlock"]
            == {"offset": offset, "ok": True, "winerror": 0, "read_bytes": 1, "data_hex": "00"}
            and observation["preceding_byte"] == (observation["before_lock"] | {"offset": offset - 1}),
            "unlocked sparse-byte or neighbouring-byte control differs")


def capture_case(case, run, receipt, work, env, overrides, bun, candidate, source_sha):
    core = core_path(run)
    exe = work / prior.OUTPUT_NAME
    scratch = run / "tmp"
    fixture = run / "fixture"
    token_id = request_id(run, case)
    case_env = env | {"XIAO_CORE_PATH": str(core), REQUEST_ENV: token_id}
    argv = [bun, "--preload", str(REPO / PRELOAD), str(REPO / prior.CLI), *prior.BUILD_ARGS]
    fixture_before = describe_fixture(fixture)
    check_fixture(case, fixture_before)
    before = snapshot_state(work, scratch)
    exe_before = sha(prior.embedded(exe.read_bytes())) if exe.is_file() else None
    core_before = inspect_core(core, candidate)

    print(f"running {case} through Bun", flush=True)
    lock_observation = None
    if case == "bytes-over-locked":
        lock_observation = {}
        with lock_last_byte(fixture / SPARSE, lock_observation):
            result = measured_cli(argv, work, case_env)
    else:
        result = measured_cli(argv, work, case_env)
    exit_code, elapsed, resources, stdout, stderr, timed_out = result
    capture_file(receipt, f"{case}.stdout.log", stdout)
    capture_file(receipt, f"{case}.stderr.log", stderr)
    print(f"{case}: exit {exit_code} in {elapsed} s", flush=True)
    require(not timed_out, f"{case}: CLI timed out after {elapsed} s")
    require(not stderr and stdout.count(b"\n") == 1 and stdout.endswith(b"\n"),
            f"{case}: expected one JSON line and empty stderr: {stdout!r} {stderr!r}")
    response = unique_json(stdout)
    require(response["request_id"] == token_id and response["exit_code"] == exit_code, f"{case}: response differs")

    fixture_after = describe_fixture(fixture)
    require(fixture_before == fixture_after, f"{case}: fixture changed")
    write_fixture = {"case": case, "root": fixture.as_posix(), "before": fixture_before, "after": fixture_after,
                     "lock": lock_observation}
    prior.write_json(receipt / f"{case}.fixture.json", write_fixture)
    after = snapshot_state(work, scratch)
    require(core_before == inspect_core(core, candidate), f"{case}: candidate core changed")
    core_rows = [row for row in resources["processes"] if row["exe"].lower() == "xiao-core.exe"]
    require(len(core_rows) == 1 and core_rows[0].get("image") == str(core), f"{case}: core image differs")
    require(not before["ir_and_staging"] and not after["ir_and_staging"], f"{case}: IR/staging residue")

    if case in EXPECTED_ERRORS:
        error = response["error"]
        code, stage = error["code"], error["phase"]
        require(response["type"] == "error" and (exit_code, code, stage) == EXPECTED_ERRORS[case],
                f"{case}: rejection differs: {response}")
    else:
        require(exit_code == 0 and response["type"] == "result", f"{case}: expected success: {response}")
        code = stage = None
    data = exe.read_bytes()
    payload = prior.embedded(data)
    identity = unique_json(payload)
    key, exe_sha = sha(payload), sha(data)
    require(after["exe_sha256"] == exe_sha and identity["source_sha256"] == source_sha
            and identity["core_sha256"] == core_before["sha256"], f"{case}: EXE identity differs")
    machine = verify_pe(data)
    capture_file(receipt, f"{case}.identity.json", payload)
    execution = subprocess.run([str(exe)], cwd=work, env=case_env, capture_output=True, timeout=15)
    capture_file(receipt, f"{case}.run.stdout.log", lf(execution.stdout))
    capture_file(receipt, f"{case}.run.stderr.log", lf(execution.stderr))
    require((execution.returncode, execution.stdout, execution.stderr) == (0, b"1\n", b""),
            f"{case}: executable did not run with the expected result")

    fixture_read = {"bytes-exact": 2 * BYTE_LIMIT, "bytes-exact-hit": 2 * BYTE_LIMIT,
                    "bytes-over": BYTE_LIMIT, "bytes-over-locked": BYTE_LIMIT - BLOCK}[case]
    counters = core_rows[0]
    require(counters["read_transfer_bytes"] >= fixture_read
            and counters["read_operations"] >= math.ceil(fixture_read / BLOCK), f"{case}: read counters too small")
    row = {
        "case": case, "argv": argv, "cwd": work.as_posix(),
        "environment": overrides | {"XIAO_CORE_PATH": str(core), REQUEST_ENV: token_id},
        "request_id": token_id, "exit": exit_code, "elapsed_seconds": elapsed, "resources": resources,
        "candidate_core": core_before, "before": before, "after": after, "identity_sha256_before": exe_before,
        "identity_sha256": key, "exe_sha256": exe_sha, "exe_machine": machine, "code": code, "stage": stage,
        "run": {"argv": [str(exe)], "exit": execution.returncode,
                "stdout_hex": execution.stdout.hex(), "stderr_hex": execution.stderr.hex()},
    }
    if case in EXPECTED_ERRORS:
        require(before == after and exe_before == key, f"{case}: prior EXE, cache or identity changed")
        return row | {"status": "rejected", "cache_unchanged": True, "exe_unchanged": True,
                      "protected_identity_sha256": key, "no_ir_or_staging": True}

    hit = case == "bytes-exact-hit"
    token = unique_json(response["value"]["value"])
    require(token["published"] is True and token["cache_hit"] is hit and token["identity_sha256"] == key,
            f"{case}: publication token differs")
    cache = work / f".xiao-cache/{DOMAIN}" / key
    cache_payload = (cache / "success.json").read_bytes()
    require(cache_payload == prior.canonical({
        "domain": DOMAIN, "key": key, "exe_sha256": exe_sha,
        "identity": identity, "success": True, "map_sha256": None,
    }) and (cache / "artifact").read_bytes() == data, f"{case}: successful cache differs")
    capture_file(receipt, f"{case}.success.json", cache_payload)
    if not hit:
        capture_file(receipt, ARTIFACT, encodebytes(gzip.compress(data, mtime=0)))
    return row | {"status": "success", "cache_hit": hit}


def cleanup_run(run):
    require(run_path(run) == run, "cleanup path changed")
    prior.remove_tree(run)
    return {
        "run_dir": run.as_posix(), "removed": not run.exists(),
        "paths": {name: {"path": (run / path).as_posix(), "removed": not (run / path).exists()}
                  for name, path in CLEANUP_PATHS.items()},
        "leftovers": sorted(path.name for path in run.iterdir()) if run.exists() else [],
        "shared_target": None,
    }


def capture(run, receipt):
    checkout = check_checkout()
    require(checkout == HEAD, "capture must run at the pinned checkout")
    original = git(REPO, "show", f"{HEAD}:{MANIFEST}")
    manifest = unique_json(original)
    source = git(REPO, "show", f"{HEAD}:{SOURCE}")
    source_sha = sha(source)
    materials = prior.materials_sha256(manifest)
    require(len(materials) == 95 and prior.file_sha(prior.RUNTIME) == prior.RUNTIME_SHA, "fixed materials or Runtime differ")
    build, candidate = stage_build(run, receipt, original, checkout)
    fixed = fixed_inventory(manifest)
    require(inventory_totals(fixed) == FIXED_TOTALS, "fixed root inventory drift")
    require(prior.canonical(fixed) == prior.canonical(unique_json(git(REPO, "show",
            f"{HEAD}:{previous.INVENTORY_PATH}/fixed-roots.json"))), "fixed root rows differ from the pinned inventory")
    prior.write_json(receipt / "fixed-roots.json", fixed)

    fixture = run / "fixture"
    require(prior.inventory(fixture) == [], "fixture root must start empty")
    work = run / "cli"
    work.mkdir()
    (work / "home").mkdir()
    (work / Path(SOURCE).name).write_bytes(source)
    env, overrides = cli_environment(run, work, manifest)
    bun = shutil.which("bun")
    require(bun is not None, "bun not found")
    bun_version = subprocess.check_output([bun, "--version"], env=env, timeout=15).decode().strip()
    print(f"Bun {bun_version}; warming the pinned Windows tools", flush=True)
    warmup = warmup_tools(env, run / "tmp", manifest)
    create_sparse(fixture / SPARSE, EXACT)
    rows = [capture_case(case, run, receipt, work, env, overrides, bun, candidate, source_sha) for case in CASES[:2]]
    (fixture / SPARSE).unlink()
    create_sparse(fixture / SPARSE, BYTE_LIMIT)
    (fixture / TAIL).write_bytes(b"\x01")
    rows.extend(capture_case(case, run, receipt, work, env, overrides, bun, candidate, source_sha) for case in CASES[2:])
    miss, hit, over, locked = rows
    require(miss["after"] == hit["before"] and hit["after"] == over["before"] == over["after"]
            == locked["before"] == locked["after"], "case state chain differs")
    require(miss["after"]["cache_files"] == hit["after"]["cache_files"]
            and miss["identity_sha256"] == hit["identity_sha256"] and miss["exe_sha256"] == hit["exe_sha256"]
            and hit["after"]["exe_mtime_ns"] > miss["after"]["exe_mtime_ns"], "cache hit changed the publication or cache")
    require(fixed_inventory(manifest) == fixed and prior.materials_sha256(manifest) == materials
            and prior.file_sha(prior.RUNTIME) == prior.RUNTIME_SHA and check_checkout() == checkout, "fixed inputs changed")

    return {
        "schema_version": 2, "batch": BATCH, "complete": True, "head": HEAD, "checkout_head": checkout,
        "branch": git(REPO, "branch", "--show-current").decode().strip(), "checkout_path": REPO.as_posix(),
        "platform": platform.platform(), "platform_family": "windows-x86_64", "python": platform.python_version(),
        "bun_path": bun, "bun": bun_version, "run_dir": run.as_posix(),
        "archive": {"argv": archive_args(), "sha256": build["archive_sha256"], "line_endings": "LF"},
        "original_manifest_sha256": sha(original), "worktree_manifest_sha256": prior.file_sha(REPO / MANIFEST),
        "fixed_totals": FIXED_TOTALS, "materials_sha256": materials, "fixed_inputs_unchanged": True,
        "source_path": SOURCE, "source_sha256": source_sha, "runtime_path": str(prior.RUNTIME),
        "runtime_sha256": prior.RUNTIME_SHA, "limits": prior.LIMITS, "budget_policy": prior.BUDGET_POLICY,
        "build": build, "records": rows, "warmup": warmup,
        "read_evidence": {"method": "source-order+process-io+last-byte-lock", "block_bytes": BLOCK,
                          "sources": {path: sha(git(REPO, "show", f"{HEAD}:{path}")) for path in READ_SOURCES}},
        "not_run": NOT_RUN,
    }


def run_probe(run, receipt):
    require(run.is_dir() and receipt != run and run not in receipt.parents, "invalid run or receipt path")
    empty_receipt = False
    try:
        empty_receipt = receipt.is_dir() and not any(receipt.iterdir())
        require(empty_receipt, "receipt directory must exist and be empty")
        summary = capture(run, receipt)
    finally:
        cleanup = cleanup_run(run)
        if empty_receipt:
            prior.write_json(receipt / "cleanup.json", cleanup)
    require(cleanup["removed"] and not cleanup["leftovers"] and all(row["removed"] for row in cleanup["paths"].values()),
            "run cleanup incomplete")
    summary["cleanup"] = cleanup
    summary["artifacts"] = {path.name: prior.file_sha(path) for path in sorted(receipt.iterdir())}
    supporting = {}
    for name in SUPPORT:
        raw = (HERE / name).read_bytes()
        capture_file(receipt, name, raw)
        supporting[name] = sha(raw)
    summary["supporting_artifacts"] = supporting
    prior.write_json(receipt / "summary.json", summary)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", required=True, type=Path)
    parser.add_argument("--receipt", required=True, type=Path)
    args = parser.parse_args()
    require(__debug__, "probe.py requires Python without optimization")
    require(os.name == "nt" and platform.machine().upper() == "AMD64", "Windows x64 required")
    run_probe(run_path(args.run_dir), args.receipt.resolve())


if __name__ == "__main__":
    main()
