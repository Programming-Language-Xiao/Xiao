"""Run the Windows x64 CLI inventory cases against a prepared D: snapshot.

Build inputs come from an isolated canonical-LF `git archive` snapshot whose
copied windows.json prepends a temporary fixture root.  Every case invokes the
real Bun CLI with XIAO_CORE_PATH pointing at the candidate core.
"""

import argparse
from base64 import encodebytes
from contextlib import contextmanager
import ctypes as ct
from ctypes import wintypes as wt
import gzip
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import stat
import subprocess
import sys
import tarfile
import tempfile
import time

sys.dont_write_bytecode = True

HEAD = "23fb94a53fcea5f853c281175b1baee39d0b54e9"
BRANCH = "codex/23a-ollvm-probe"
MANIFEST = "core/rust/crates/xiao-codegen-llvm/src/obfuscation/windows.json"
SOURCE = "docs/DevDocs/assets/23c/entry-20261214/semantics/sources/sub-iterator.xiao"
CLI = "cli/ts/src/main.ts"
REQUEST_PRELOAD = "docs/DevDocs/assets/23c/entry-20261215/r8-win-inventory/request-id.ts"
REQUEST_ID_ENV = "XIAO_R8_INVENTORY_REQUEST_ID"
ARCHIVE_PATHS = [".cargo/config.toml", "core/rust", "stdlib"]
PRODUCTION_INPUTS = [*ARCHIVE_PATHS, "cli/ts", "package.json", "bun.lock", SOURCE]
ARCHIVE_GIT_CONFIG = ["-c", "core.autocrlf=false", "-c", "core.eol=lf"]
TOOLCHAIN = "1.96.0-x86_64-pc-windows-msvc"
CARGO_ARGS = [
    "cargo", f"+{TOOLCHAIN}", "build", "--locked", "--offline",
    "--manifest-path", "core/rust/Cargo.toml", "-p", "xiao-driver", "--bin", "xiao-core", "-j", "2",
]
BUILD_ARGS = ["build", "sub-iterator.xiao", "-o", "sub-iterator", "-O0", "-sub", "--obf-seed", "1", "--json"]
OUTPUT_NAME = "sub-iterator"
LLVM = Path("D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc")
RUNTIME = Path("D:/Temp/23c2b-fixture-windows/xiao_runtime.lib")
RUNTIME_SHA = "4c9e131d28e99b0145936381257a99653ad3a8547a2dd24aae7364f9e9e31cb7"
REPO = Path(__file__).resolve().parents[6]
ARCHIVED_IDENTITY = "docs/DevDocs/assets/23c/entry-20261215/r8-revalidate-v2/windows-cli-retry/candidate.identity.json"
ARCHIVED_IDENTITY_SHA = "5ae6a47b1c475eef05f828fcb89c71fe80ccffc60452815fafe3a773896c788e"
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
LIMITS = {"roots": 64, "nodes": 20_000, "depth": 16, "bytes": 2**31}
REJECTIONS = {
    "inventory-entries": "identity-resource-budget",
    "inventory-depth": "identity-directory-depth",
    "inventory-bytes": "identity-resource-budget",
}
FIXED_FILES_PER_ROOT = [162, 8, 480, 15]
CASE_ORDER = [
    "baseline-miss", "baseline-hit", "inventory-entries", "inventory-depth",
    "inventory-bytes", "entries-depth-admit",
]
EVIDENCE_LIMIT = 1024 * 1024
RSS_INTERVAL = 0.025
MAGIC = b"XIAO-OBF-V1\0"
TOOL_ENV = {"clang": "XIAO_CLANG", "llvm-as": "XIAO_LLVM_AS", "llc": "XIAO_LLC", "opt": "XIAO_OPT"}
SPARSE_NAME = "sparse-2gib-plus-1.bin"
RUN_NAME = r"xiao-r8-win-inventory-[0-9a-f]{8}"
EMPTY_SHA = hashlib.sha256(b"").hexdigest()
RECEIPT_SCRIPTS = ("probe.py", "prepare.py", "verify.py", "verify-regressions.py", "request-id.ts")
NOT_RUN = {
    "roots-64": "Requires a separate candidate core built from a 64-root manifest; not constructed; entries-depth-admit covers the same-core allowed side.",
    "roots-65": "Requires a separate candidate core built from a 65-root manifest; not constructed.",
    "inventory-bytes-content-read": "Sparse fixture is rejected on metadata length before content read; no >2 GiB content read path is exercised.",
    "rss-hard-ceiling": "Process working-set polling only (lower bound); no hard ceiling measured.",
    "blocking-io-interruption": "No blocked filesystem syscall fixture is constructed.",
    "fla": "All cases use the task-specified equivalent -sub form; -fla is not run separately.",
    "wsl-live-windows-roots": "Live Windows fixed-root recheck runs only on Windows; WSL verify reports not_run.",
}

def require(condition, message):
    if not condition:
        raise RuntimeError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def file_sha(path):
    with Path(path).open("rb") as handle:
        return hashlib.file_digest(handle, "sha256").hexdigest()


def lf(data):
    return data.replace(b"\r\n", b"\n").replace(b"\r", b"\n")


def write_json(path, value):
    Path(path).write_bytes((json.dumps(value, ensure_ascii=False, indent=2) + "\n").encode("utf-8"))


def write_text(path, data):
    Path(path).write_bytes(data)


def canonical(value):
    return json.dumps(value, sort_keys=True, ensure_ascii=False, separators=(",", ":")).encode("utf-8")


def git(repo, *argv, timeout=180):
    result = subprocess.run(
        ["git", "-C", str(repo), *argv], capture_output=True, timeout=timeout
    )
    if result.returncode != 0:
        raise RuntimeError(f"git {argv} failed: {result.stderr.decode('utf-8', 'replace')}")
    return result.stdout


def run_path(path):
    run = Path(path).resolve()
    require(run.parent == Path("D:/Temp").resolve() and re.fullmatch(RUN_NAME, run.name),
            f"run dir must be D:/Temp/xiao-r8-win-inventory-<8hex>: {run}")
    return run


def case_request_id(run_dir, case):
    return f"build-{run_dir.rsplit('-', 1)[-1]}-{case}"


def check_input_commit(repo, commit, label):
    if not isinstance(commit, str) or not re.fullmatch(r"[0-9a-f]{40}", commit):
        raise ValueError(f"{label} must name a full Git commit")
    try:
        resolved = git(repo, "rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip()
        if resolved == commit:
            git(repo, "diff", "--quiet", "--no-ext-diff", HEAD, commit, "--", *PRODUCTION_INPUTS)
            return
    except RuntimeError as error:
        raise ValueError(f"{label} {commit}: unavailable or differs in production inputs") from error
    raise ValueError(f"{label} {commit}: expected a commit object")


def check_checkout(repo):
    head = git(repo, "rev-parse", "HEAD").decode().strip()
    check_input_commit(repo, head, "checkout HEAD")
    git(repo, "-c", "core.safecrlf=false", "diff", "--quiet", "--no-ext-diff",
        head, "--", *PRODUCTION_INPUTS)
    return head


def candidate_manifest_bytes(original, fixture_root):
    marker = b'  "link_directories": [\n'
    if b"\r" in original or original.count(marker) != 1:
        raise ValueError("canonical manifest must be LF with one link_directories insertion marker")
    fixture_line = b"    " + json.dumps(fixture_root).encode("ascii") + b",\n"
    return original.replace(marker, marker + fixture_line, 1)


def snapshot_receipt(repo, run, candidate):
    archive_path = run / "source.tar"
    archive_bytes = archive_path.read_bytes()
    canonical_archive = git(repo, *ARCHIVE_GIT_CONFIG, "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS)
    require(archive_bytes == canonical_archive, "source.tar is not the canonical LF archive of HEAD")
    original = git(repo, "show", f"{HEAD}:{MANIFEST}")
    require(lf((repo / MANIFEST).read_bytes()) == original, "repository manifest differs from HEAD")
    expected_candidate = candidate_manifest_bytes(original, (run / "fixture").as_posix())
    candidate_bytes = candidate.read_bytes()
    require(b"\r" not in candidate_bytes, "candidate manifest must be LF")
    require(candidate_bytes == expected_candidate, "candidate manifest is not original + prepended fixture root")
    original_json = json.loads(original)
    candidate_json = json.loads(candidate_bytes)
    changed = sorted(k for k in set(original_json) | set(candidate_json)
                     if original_json.get(k) != candidate_json.get(k))
    require(changed == ["link_directories"], f"candidate manifest changed fields: {changed}")
    require(candidate_json["link_directories"] == [(run / "fixture").as_posix(), *original_json["link_directories"]],
            "candidate link_directories order mismatch")

    expected_files = set()
    with tarfile.open(archive_path) as archive:
        for member in archive.getmembers():
            if not member.isfile():
                continue
            expected_files.add(member.name)
            extracted = run / "source" / member.name
            if member.name == MANIFEST:
                continue
            require(extracted.is_file() and extracted.read_bytes() == archive.extractfile(member).read(),
                    f"snapshot file mismatch: {member.name}")
    actual_files = {p.relative_to(run / "source").as_posix()
                    for p in (run / "source").rglob("*") if p.is_file()}
    require(actual_files == expected_files,
            f"snapshot file set mismatch: {sorted(actual_files ^ expected_files)[:5]}")

    original_crlf = git(repo, "-c", "core.autocrlf=true", "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS)
    return {
        "head": HEAD,
        "scope": "git archive HEAD -- .cargo/config.toml core/rust stdlib (canonical LF)",
        "archive_argv": ["git", "-C", str(repo), *ARCHIVE_GIT_CONFIG, "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS],
        "archive_sha256": sha(canonical_archive),
        "archive_sha256_canonical_lf": sha(canonical_archive),
        "archive_sha256_original_crlf": sha(original_crlf),
        "source_files_checked": len(expected_files),
        "original_manifest_sha256": sha(original),
        "original_manifest_disk_sha256": sha((repo / MANIFEST).read_bytes()),
        "candidate_manifest_raw_sha256": sha(candidate_bytes),
        "candidate_manifest_lf_sha256": sha(lf(candidate_bytes)),
        "line_endings": "LF",
    }


def materials_sha256(manifest):
    materials = {}
    for item in manifest["files"]:
        path = Path(item["path"])
        require(path.is_file(), f"fixed material missing: {path}")
        digest = file_sha(path)
        require(digest == item["sha256"], f"fixed material SHA-256 mismatch: {item['role']} {path}")
        require(str(path) not in materials, f"duplicate fixed material path: {path}")
        materials[str(path)] = digest
    require(materials, "manifest lists no fixed materials")
    return materials


def inventory(root):
    """Record metadata for ordinary directories and files. Fail on a reparse point."""
    require(root.is_dir() and not root.lstat().st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT, str(root))
    entries = []
    for parent, directories, files in os.walk(root, onerror=raise_walk_error):
        for name in directories + files:
            path = Path(parent) / name
            metadata = path.lstat()
            require(not metadata.st_file_attributes & stat.FILE_ATTRIBUTE_REPARSE_POINT, str(path))
            require(stat.S_ISDIR(metadata.st_mode) or stat.S_ISREG(metadata.st_mode), str(path))
            rel = path.relative_to(root)
            entries.append({"name": rel.as_posix(),
                            "bytes": metadata.st_size if stat.S_ISREG(metadata.st_mode) else None})
    return sorted(entries, key=lambda entry: entry["name"])


def raise_walk_error(error):
    raise error


def totals(entries):
    sizes = [entry["bytes"] for entry in entries if entry["bytes"] is not None]
    directories = [entry["name"] for entry in entries if entry["bytes"] is None]
    return {"nodes": len(entries), "files": len(sizes), "directories": len(directories),
            "bytes": sum(sizes), "depth": max((name.count("/") + 1 for name in directories), default=0)}


def inventory_sha(entries):
    return sha(json.dumps(entries, ensure_ascii=False, separators=(",", ":")).encode("utf-8"))


def api(library, name, result, *arguments):
    function = getattr(library, name)
    function.restype = result
    function.argtypes = arguments
    return function


class ProcessEntry(ct.Structure):
    _fields_ = [
        ("size", wt.DWORD), ("usage", wt.DWORD), ("pid", wt.DWORD),
        ("heap", ct.c_size_t), ("module", wt.DWORD), ("threads", wt.DWORD),
        ("parent", wt.DWORD), ("priority", wt.LONG), ("flags", wt.DWORD),
        ("exe", wt.WCHAR * 260),
    ]


class MemoryCounters(ct.Structure):
    _fields_ = [
        ("size", wt.DWORD), ("faults", wt.DWORD), ("peak", ct.c_size_t),
        ("working_set", ct.c_size_t), ("other", ct.c_size_t * 6),
    ]


class IoCounters(ct.Structure):
    _fields_ = [(name, ct.c_uint64) for name in
                ("reads", "writes", "other", "read_bytes", "write_bytes", "other_bytes")]


class Sampler:
    """Sample current working sets, retaining handles for kernel peak and I/O counters."""

    def __init__(self, root_pid):
        kernel = ct.WinDLL("kernel32", use_last_error=True)
        self.snapshot = api(kernel, "CreateToolhelp32Snapshot", wt.HANDLE, wt.DWORD, wt.DWORD)
        self.first = api(kernel, "Process32FirstW", wt.BOOL, wt.HANDLE, ct.POINTER(ProcessEntry))
        self.next = api(kernel, "Process32NextW", wt.BOOL, wt.HANDLE, ct.POINTER(ProcessEntry))
        self.close = api(kernel, "CloseHandle", wt.BOOL, wt.HANDLE)
        self.open = api(kernel, "OpenProcess", wt.HANDLE, wt.DWORD, wt.BOOL, wt.DWORD)
        self.memory = api(ct.WinDLL("psapi", use_last_error=True), "GetProcessMemoryInfo",
                          wt.BOOL, wt.HANDLE, ct.POINTER(MemoryCounters), wt.DWORD)
        self.io = api(kernel, "GetProcessIoCounters", wt.BOOL, wt.HANDLE, ct.POINTER(IoCounters))
        self.root = root_pid
        self.processes = {}
        self.peak = 0
        self.samples = 0

    def sample(self):
        snapshot = self.snapshot(2, 0)  # TH32CS_SNAPPROCESS
        if snapshot == ct.c_void_p(-1).value:
            raise ct.WinError(ct.get_last_error())
        live = {}
        entry = ProcessEntry(size=ct.sizeof(ProcessEntry))
        try:
            available = self.first(snapshot, ct.byref(entry))
            while available:
                live[entry.pid] = (entry.parent, entry.exe)
                available = self.next(snapshot, ct.byref(entry))
        finally:
            self.close(snapshot)
        parents = {self.root, *self.processes}
        while True:
            descendants = {pid for pid, (parent, _) in live.items() if parent in parents}
            if descendants <= parents:
                break
            parents.update(descendants)
        working_set = 0
        for pid in parents & live.keys():
            if pid not in self.processes:
                handle = self.open(0x1000, False, pid)  # PROCESS_QUERY_LIMITED_INFORMATION
                if not handle:
                    continue
                self.processes[pid] = (handle, {"pid": pid, "exe": live[pid][1]})
            working_set += self.counters(pid)
        self.peak = max(self.peak, working_set)
        self.samples += 1

    def counters(self, pid):
        handle, record = self.processes[pid]
        memory = MemoryCounters(size=ct.sizeof(MemoryCounters))
        if self.memory(handle, ct.byref(memory), memory.size):
            record["peak_working_set_bytes"] = max(record.get("peak_working_set_bytes", 0), memory.peak)
        io = IoCounters()
        if self.io(handle, ct.byref(io)):
            record.update(read_operations=io.reads, read_transfer_bytes=io.read_bytes)
        return memory.working_set

    def finish(self):
        for pid in self.processes:
            self.counters(pid)
        rows = [self.processes[pid][1] for pid in sorted(self.processes)]
        return {"sleep_ms": RSS_INTERVAL * 1000, "samples": self.samples,
                "tree_sampled_peak_bytes": self.peak, "bun_pid": self.root,
                "observed_read_transfer_bytes": sum(row.get("read_transfer_bytes", 0) for row in rows),
                "process_count": len(rows), "processes": rows}

    def close_all(self):
        for handle, _ in self.processes.values():
            self.close(handle)


class Overlapped(ct.Structure):
    _fields_ = [("internal", ct.c_size_t), ("internal_high", ct.c_size_t),
                ("offset", wt.DWORD), ("offset_high", wt.DWORD), ("event", wt.HANDLE)]


@contextmanager
def sparse_fixture(path):
    """Keep a byte-range lock while CLI runs and test the lock through another handle."""
    import msvcrt

    kernel = ct.WinDLL("kernel32", use_last_error=True)
    ioctl = api(kernel, "DeviceIoControl", wt.BOOL, wt.HANDLE, wt.DWORD, wt.LPVOID,
                wt.DWORD, wt.LPVOID, wt.DWORD, ct.POINTER(wt.DWORD), wt.LPVOID)
    seek = api(kernel, "SetFilePointerEx", wt.BOOL, wt.HANDLE, ct.c_int64, wt.LPVOID, wt.DWORD)
    eof = api(kernel, "SetEndOfFile", wt.BOOL, wt.HANDLE)
    allocate = api(kernel, "GetCompressedFileSizeW", wt.DWORD, wt.LPCWSTR, ct.POINTER(wt.DWORD))
    lock = api(kernel, "LockFileEx", wt.BOOL, wt.HANDLE, wt.DWORD, wt.DWORD,
               wt.DWORD, wt.DWORD, ct.POINTER(Overlapped))
    read = api(kernel, "ReadFile", wt.BOOL, wt.HANDLE, wt.LPVOID, wt.DWORD,
               ct.POINTER(wt.DWORD), wt.LPVOID)
    size = LIMITS["bytes"] + 1
    with path.open("x+b", buffering=0) as file:
        handle = msvcrt.get_osfhandle(file.fileno())
        returned = wt.DWORD()
        if not (ioctl(handle, 0x900C4, None, 0, None, 0, ct.byref(returned), None)
                and seek(handle, size, None, 0) and eof(handle)):
            raise ct.WinError(ct.get_last_error())
        ct.set_last_error(0)
        low = allocate(str(path), ct.byref(returned))
        if low == 0xFFFFFFFF and ct.get_last_error():
            raise ct.WinError(ct.get_last_error())
        allocated_bytes = (returned.value << 32) | low
        metadata = path.stat()
        require(metadata.st_size == size, f"sparse st_size mismatch: {metadata.st_size}")
        require(metadata.st_file_attributes & 0x200, "sparse attribute missing")
        require(allocated_bytes == 0, f"sparse file allocated {allocated_bytes} bytes")
        overlap = Overlapped()
        if not lock(handle, 3, 0, size, 0, ct.byref(overlap)):
            raise ct.WinError(ct.get_last_error())
        with path.open("rb", buffering=0) as other:
            count = wt.DWORD()
            buffer = ct.create_string_buffer(1)
            read_ok = read(msvcrt.get_osfhandle(other.fileno()), buffer, 1, ct.byref(count), None)
            error = ct.get_last_error()
            require(not read_ok and count.value == 0 and error == 33,
                    f"lock witness failed: ok={read_ok} bytes={count.value} error={error}")
        yield {"name": path.name, "st_size": metadata.st_size, "allocated_bytes": allocated_bytes,
               "file_attributes": metadata.st_file_attributes, "lock_length": size,
               "witness_read_winerror": error, "witness_read_bytes": count.value}


def measured_cli(argv, work, env):
    with tempfile.TemporaryFile(dir=env["TEMP"]) as stdout, tempfile.TemporaryFile(dir=env["TEMP"]) as stderr:
        started = time.monotonic()
        process = subprocess.Popen(argv, cwd=work, env=env, stdout=stdout, stderr=stderr)
        sampler = None
        try:
            sampler = Sampler(process.pid)
            while process.poll() is None:
                sampler.sample()
                if time.monotonic() - started > 380:
                    raise TimeoutError(argv)
                time.sleep(RSS_INTERVAL)
            elapsed = round(time.monotonic() - started, 3)
            resources = sampler.finish()
        finally:
            if process.poll() is None:
                subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)],
                               capture_output=True, timeout=15)
                process.wait(timeout=15)
            if sampler is not None:
                sampler.close_all()
        stdout.seek(0)
        stderr.seek(0)
        return process.returncode, elapsed, resources, stdout.read(), stderr.read()


def exe_machine(data):
    require(data.startswith(b"MZ"), "missing MZ header")
    pe = int.from_bytes(data[60:64], "little")
    require(data[pe:pe + 4] == b"PE\0\0", "missing PE signature")
    return int.from_bytes(data[pe + 4:pe + 6], "little")


def embedded(data):
    require(data.count(MAGIC) == 1, f"embedded identity marker count: {data.count(MAGIC)}")
    at = data.index(MAGIC) + len(MAGIC)
    length = int.from_bytes(data[at:at + 8], "little")
    payload = data[at + 8:at + 8 + length]
    digest = data[at + 8 + length:at + 8 + length + 64]
    require(sha(payload).encode("ascii") == digest, "embedded identity digest mismatch")
    require(json.loads(payload)["domain"] == "xiao.obfuscation.v1", "embedded identity domain mismatch")
    require(canonical(json.loads(payload)) == payload, "embedded identity is not canonical JSON")
    return payload


def write_payload(receipt, base_name, payload):
    """Write raw JSON when it fits the evidence cap, else deterministic gzip+base64."""
    require(isinstance(payload, bytes), "payload must be bytes")
    if len(payload) < EVIDENCE_LIMIT:
        name = base_name + ".json"
        (receipt / name).write_bytes(payload)
    else:
        blob = encodebytes(gzip.compress(payload, mtime=0)).replace(b"\r\n", b"\n")
        name = base_name + ".json.gz.b64"
        require(len(blob) < EVIDENCE_LIMIT, f"compressed evidence still exceeds 1 MiB: {name} ({len(blob)})")
        (receipt / name).write_bytes(blob)
    require((receipt / name).stat().st_size < EVIDENCE_LIMIT, f"evidence file too large: {name}")
    return name


def state(work, scratch):
    exe = work / OUTPUT_NAME
    cache = work / ".xiao-cache/xiao.obfuscation.v1"
    files = {path.relative_to(cache).as_posix():
             {"sha256": file_sha(path), "bytes": path.stat().st_size, "mtime_ns": path.stat().st_mtime_ns}
             for path in sorted(cache.rglob("*")) if path.is_file()} if cache.exists() else {}
    leftovers = [f"{label}/{path.relative_to(root).as_posix()}"
                 for label, root in (("work", work), ("tmp", scratch)) for path in root.rglob("*")
                 if path.suffix.lower() in {".ll", ".bc"} or path.name.startswith(".xiao-obf-")]
    return {"exe_sha256": file_sha(exe) if exe.is_file() else None, "cache_files": files,
            "ir_and_staging": sorted(leftovers)}


def tool_version(text):
    patterns = (
        r"clang version (\d+\.\d+\.\d+)",
        r"LLVM version (\d+\.\d+\.\d+)",
        r"LLD (\d+\.\d+\.\d+)",
        r"rustc (\d+\.\d+\.\d+ \([0-9a-f]{7,12} \d{4}-\d{2}-\d{2}\))",
    )
    for pattern in patterns:
        match = re.search(pattern, text)
        if match:
            return match.group(0) if pattern.startswith("rustc") else match.group(1)
    lines = [line.strip() for line in text.splitlines() if line.strip()]
    return lines[0] if lines else ""


def warmup_tools(env, scratch, manifest):
    """Warm fixed tools so the CLI's 10 s per-probe version timeout is not hit cold."""
    tool_paths = {item["role"]: item["path"] for item in manifest["files"]}
    rustc = shutil.which("rustc", path=env["PATH"])
    require(rustc, "rustc not found on PATH")
    comspec = os.environ.get("ComSpec", r"C:\Windows\system32\cmd.exe")
    recorded = {}
    for label, raw_path in (
        ("clang", tool_paths["clang"]), ("llvm-as", tool_paths["llvm-as"]),
        ("llc", tool_paths["llc"]), ("opt", tool_paths["opt"]),
        ("linker", tool_paths["linker"]), ("rustc", rustc),
    ):
        path = str(Path(raw_path))
        argv = f'{comspec} /d /c call "{path}" --version'
        started = time.monotonic()
        result = subprocess.run(argv, capture_output=True, env=env, cwd=scratch, timeout=120)
        elapsed = round(time.monotonic() - started, 3)
        require(result.returncode == 0, f"warmup {label} failed: {result.returncode} {result.stderr!r}")
        output = (result.stdout + b"\n" + result.stderr).decode("utf-8", "replace")
        recorded[label] = {"argv": argv, "exit": result.returncode, "elapsed_seconds": elapsed,
                           "version": tool_version(output),
                           "first_line": next((line.strip() for line in output.splitlines() if line.strip()), "")}

    clang_dir = scratch / "warmup-clang"
    clang_dir.mkdir()
    try:
        (clang_dir / "probe.c").write_text("int main(void) { return 0; }\n", encoding="utf-8", newline="\n")
        clang = str(Path(tool_paths["clang"]))
        for label, extra in (("compile", ["-c", "probe.c", "-o", "probe.obj"]),
                             ("link", ["probe.c", "-o", "probe.exe"])):
            started = time.monotonic()
            result = subprocess.run(
                [clang, "-target", "x86_64-pc-windows-msvc", "-x", "c", *extra],
                capture_output=True, env=env, cwd=clang_dir, timeout=120,
            )
            require(result.returncode == 0, f"clang warmup {label} failed: {result.stderr!r}")
            recorded[f"clang-probe-{label}"] = {
                "exit": result.returncode, "elapsed_seconds": round(time.monotonic() - started, 3),
                "version": "probe",
            }
    finally:
        shutil.rmtree(clang_dir, ignore_errors=True)

    rust_dir = scratch / "warmup-rust"
    rust_dir.mkdir()
    try:
        (rust_dir / "probe.rs").write_text("pub fn xiao_native_library_probe() {}\n", encoding="utf-8", newline="\n")
        argv = [rustc, "--crate-type=staticlib", "--print=native-static-libs",
                "--target=x86_64-pc-windows-msvc", "-o", str(rust_dir / "probe.lib"), str(rust_dir / "probe.rs")]
        started = time.monotonic()
        result = subprocess.run(argv, capture_output=True, env=env, cwd=rust_dir, timeout=180)
        output = (result.stdout + b"\n" + result.stderr).decode("utf-8", "replace")
        require(result.returncode == 0 and len(re.findall(r"note: native-static-libs:", output)) == 1,
                f"rustc native-static-libs warmup failed: {result.returncode} {output[-400:]}")
        recorded["rustc-native-static-libs"] = {
            "argv": argv, "exit": result.returncode,
            "elapsed_seconds": round(time.monotonic() - started, 3),
            "version": "native-static-libs-warmup",
        }
    finally:
        shutil.rmtree(rust_dir, ignore_errors=True)
    return recorded


def remove_tree(path):
    path = Path(path)
    if not path.exists():
        return
    for attempt in range(3):
        try:
            shutil.rmtree(path)
            return
        except OSError:
            if attempt == 2:
                raise
            for parent, _, files in os.walk(path):
                for name in files:
                    try:
                        os.chmod(Path(parent) / name, stat.S_IWRITE)
                    except OSError:
                        pass
            time.sleep(1)


def clear_fixture(fixture):
    for child in list(fixture.iterdir()):
        if child.is_dir():
            remove_tree(child)
        else:
            child.unlink()
    require(not list(fixture.iterdir()), f"fixture root not empty: {fixture}")


def parse_build_log(raw_text):
    def search(pattern, label):
        match = re.search(pattern, raw_text, re.M)
        require(match is not None, f"build log missing {label}")
        return match.group(1).strip()

    return {
        "vctools": search(r"^VCToolsVersion=(.+)$", "VCToolsVersion"),
        "windows_sdk": search(r"^WindowsSDKVersion=(.+)$", "WindowsSDKVersion").rstrip("\\"),
        "clang": search(r"^clang version (\d+\.\d+\.\d+)", "clang version"),
        "rustc": search(r"^(rustc \d+\.\d+\.\d+ \([0-9a-f]{7,12} \d{4}-\d{2}-\d{2}\))$", "rustc version"),
    }


def capture(run, receipt):
    require(receipt.is_dir() and not any(receipt.iterdir()), f"receipt directory must exist and be empty: {receipt}")
    repo = REPO
    checkout_head = check_checkout(repo)
    fixture, scratch, core = run / "fixture", run / "tmp", run / "target/debug/xiao-core.exe"
    require(fixture.is_dir() and not list(fixture.iterdir()), f"fixture root must be empty: {fixture}")
    require(file_sha(RUNTIME) == RUNTIME_SHA, f"runtime SHA-256 mismatch: {RUNTIME}")
    require(core.is_file(), f"candidate core missing: {core}")
    require(exe_machine(core.read_bytes()) == 0x8664, "candidate core is not PE32+ x86_64")

    candidate = run / "source" / MANIFEST
    snapshot = snapshot_receipt(repo, run, candidate)
    candidate_manifest = json.loads(candidate.read_bytes())
    repo_manifest = json.loads(git(repo, "show", f"{HEAD}:{MANIFEST}"))
    require(candidate_manifest["link_directories"][0] == fixture.as_posix(), "fixture root not prepended")
    require(candidate_manifest["link_directories"][1:] == repo_manifest["link_directories"],
            "fixed link_directories changed in candidate manifest")
    fixed_roots = repo_manifest["link_directories"]
    require(len(fixed_roots) == 4, f"expected 4 fixed roots, found {len(fixed_roots)}")

    materials_before = materials_sha256(repo_manifest)
    source = git(repo, "show", f"{HEAD}:{SOURCE}")
    require((repo / SOURCE).read_bytes() == source, "source file differs from HEAD")
    source_sha = sha(source)
    runtime_sha = file_sha(RUNTIME)
    tools = {item["role"]: item["path"] for item in repo_manifest["files"]}
    plugin_sha = file_sha(Path(tools["plugin"]))

    build = json.loads((run / "build-result.json").read_bytes())
    require(build["exit"] == 0, f"candidate build did not succeed: {build['exit']}")
    core_sha = file_sha(core)
    require(build.get("core_sha256") == core_sha, "build-result core SHA-256 mismatch")
    require(build.get("core_machine") == 0x8664, "build-result core machine mismatch")
    require(not build.get("target_reused_from_incomplete_attempt"), "build reused an incomplete target")
    raw_build_log = lf((run / "windows-core-build.raw.log").read_bytes())
    try:
        raw_build_text = raw_build_log.decode("utf-8")
    except UnicodeDecodeError:
        raw_build_text = raw_build_log.decode("gbk", "replace")
    require("Finished" in raw_build_text and "cargo_exit 0" in raw_build_text,
            "build log lacks successful cargo completion")
    parsed_tools = parse_build_log(raw_build_text)
    require(parsed_tools["clang"] == repo_manifest["llvm"] == "23.1.7", "LLVM version mismatch")
    require(parsed_tools["rustc"].startswith("rustc 1.96.0 "), f"unexpected rustc: {parsed_tools['rustc']}")

    fixed = []
    for root in fixed_roots:
        entries = inventory(Path(root))
        item = {"root": root, "entries": entries, "totals": totals(entries)}
        fixed.append(item)
    fixed_files_per_root = [item["totals"]["files"] for item in fixed]
    require(fixed_files_per_root == FIXED_FILES_PER_ROOT,
            f"fixed root file counts changed: {fixed_files_per_root}")
    fixed_totals = {
        "nodes": sum(item["totals"]["nodes"] for item in fixed),
        "files": sum(item["totals"]["files"] for item in fixed),
        "directories": sum(item["totals"]["directories"] for item in fixed),
        "bytes": sum(item["totals"]["bytes"] for item in fixed),
        "depth": max(item["totals"]["depth"] for item in fixed),
    }
    require(fixed_totals["nodes"] == 668 and fixed_totals["files"] == 665
            and fixed_totals["directories"] == 3 and fixed_totals["bytes"] == 955_074_140,
            f"fixed root totals changed: {fixed_totals}")
    require(fixed_totals["nodes"] < LIMITS["nodes"] and fixed_totals["bytes"] < LIMITS["bytes"],
            "fixed roots already exceed inventory budgets")
    fixed_nodes = fixed_totals["nodes"]

    shutil.copyfile(candidate, receipt / "candidate-windows.json")
    write_json(receipt / "fixed-roots.json", fixed)
    (receipt / "build-command.txt").write_bytes(lf((run / "build.cmd").read_bytes()))
    build_log_text = (
        f"batch 23C-R8-WIN-INVENTORY\n"
        f"source_head {HEAD}\n"
        f"branch {BRANCH}\n"
        f"build_argv {json.dumps(CARGO_ARGS)}\n"
        f"build_cwd {(run / 'source').as_posix()}\n"
        f"target_dir {(run / 'target').as_posix()}\n"
        f"target_mode isolated\n"
        f"target_reused_from_incomplete_attempt false\n"
        f"elapsed_seconds {build['elapsed_seconds']}\n"
        f"exit {build['exit']}\n"
        f"core_sha256 {core_sha}\n"
        f"core_machine 0x8664\n"
        f"toolchain_vctools {parsed_tools['vctools']}\n"
        f"toolchain_windows_sdk {parsed_tools['windows_sdk']}\n"
        f"toolchain_clang {parsed_tools['clang']}\n"
        f"toolchain_rustc {parsed_tools['rustc']}\n"
        f"--- build output (LF-normalized) ---\n"
    ).encode("utf-8") + raw_build_text.encode("utf-8")
    (receipt / "windows-core-build.log").write_bytes(build_log_text)

    bun = shutil.which("bun")
    require(bun, "bun not found on PATH")
    overrides = {"XIAO_CORE_PATH": str(core), "XIAO_RUNTIME_LIBRARY": str(RUNTIME)}
    overrides.update({key: tools[role] for role, key in TOOL_ENV.items()})
    env = {key: value for key, value in os.environ.items() if not key.upper().startswith("XIAO_")}
    common_env = {"TEMP": str(scratch), "TMP": str(scratch), "NO_COLOR": "1", "RUSTUP_TOOLCHAIN": TOOLCHAIN}
    env.update(overrides | common_env)
    env["PATH"] = str(LLVM / "bin") + os.pathsep + env["PATH"]
    bun_version = subprocess.check_output([bun, "--version"], env=env).decode().strip()

    summary = {
        "schema_version": 2,
        "batch": "23C-R8-WIN-INVENTORY",
        "platform": platform.platform(),
        "platform_family": "windows-x86_64",
        "head": HEAD,
        "branch": BRANCH,
        "checkout_path": repo.as_posix(),
        "checkout_head": checkout_head,
        "python": platform.python_version(),
        "bun_path": bun,
        "bun": bun_version,
        "run_dir": run.as_posix(),
        "limits": LIMITS,
        "budget_policy": BUDGET_POLICY,
        "snapshot": snapshot,
        "candidate_manifest": "candidate-windows.json",
        "candidate_manifest_sha256": sha((receipt / "candidate-windows.json").read_bytes()),
        "fixed_manifest_sha256": sha(git(repo, "show", f"{HEAD}:{MANIFEST}")),
        "manifest_diff": {
            "only_field": "link_directories",
            "original": fixed_roots,
            "candidate": candidate_manifest["link_directories"],
            "prepended_fixture_root": fixture.as_posix(),
            "note": ("Isolated snapshot manifest prepends one temporary fixture root before the four "
                     "fixed SDK/CRT roots. Repository manifest and all other candidate fields stay fixed."),
        },
        "fixed_materials_unchanged": False,
        "materials_sha256": materials_before,
        "runtime_path": str(RUNTIME),
        "runtime_sha256": runtime_sha,
        "source_path": SOURCE,
        "source_sha256": source_sha,
        "plugin_sha256": plugin_sha,
        "toolchain": {
            "llvm": repo_manifest["llvm"],
            "clang": parsed_tools["clang"],
            "vctools": parsed_tools["vctools"],
            "windows_sdk": parsed_tools["windows_sdk"],
            "rustc": parsed_tools["rustc"],
            "bun": bun_version,
            "python": platform.python_version(),
        },
        "build": build,
        "core_sha256": core_sha,
        "fixed_totals": fixed_totals,
        "fixed_inventory": {"file": "fixed-roots.json", "files_per_root": fixed_files_per_root,
                            "totals": fixed_totals},
        "inventory": {"roots": candidate_manifest["link_directories"],
                      "files_per_root": [], "fixed_files_per_root": fixed_files_per_root},
        "rss_sampling": {
            "sleep_ms": RSS_INTERVAL * 1000,
            "source": "Toolhelp32 snapshot + GetProcessMemoryInfo/GetProcessIoCounters",
            "scope": "Bun and observed descendants; sampled current working-set tree sum",
            "limits": ("sleep_ms is the sleep after each scan, not the effective period. Misses "
                       "short-lived children, between-sample spikes, non-resident pages and kernel/page "
                       "cache; working-set peak is a lower bound, not a hard ceiling."),
            "io": ("observed_read_transfer_bytes sums GetProcessIoCounters read transfer bytes for "
                   "observed processes; not path-specific and includes shared tool/DLL/loader and "
                   "memory-mapped/backing I/O. It can exceed 2 GiB even for metadata-only rejections "
                   "and is recorded only as a caveat, not used as a content-read bound."),
            "process_discovery": "Toolhelp snapshot with a 25 ms sleep after each scan; handles opened while alive.",
        },
        "not_run": NOT_RUN,
        "records": [],
        "complete": False,
    }

    def save():
        write_json(receipt / "summary.json", summary)

    body_ok = False
    cleanup = {}
    try:
        warmup = warmup_tools(env, scratch, repo_manifest)
        summary["warmup"] = warmup
        require(warmup["rustc"]["version"] == parsed_tools["rustc"],
                f"warmup rustc {warmup['rustc']['version']} != build rustc {parsed_tools['rustc']}")
        require(warmup["clang"]["version"] == repo_manifest["llvm"], "warmup clang version mismatch")
        require(warmup["llc"]["version"] == repo_manifest["llvm"], "warmup llc version mismatch")
        require(warmup["opt"]["version"] == repo_manifest["llvm"], "warmup opt version mismatch")
        summary["toolchain"]["llc"] = warmup["llc"]["version"]
        summary["toolchain"]["opt"] = warmup["opt"]["version"]
        summary["toolchain"]["linker"] = warmup["linker"]["version"]
        save()

        baseline = {}

        def new_work(name):
            work = run / name
            work.mkdir()
            require(not any((parent / "config.xiao").exists() for parent in (work, *work.parents)),
                    f"config.xiao present above {work}")
            (work / "sub-iterator.xiao").write_bytes(source)
            return work

        def case(name, work, hit=None, sparse=None, fixture_extra=None, expected_fixture=None):
            argv = [bun, "--preload", str(repo / REQUEST_PRELOAD), str(repo / CLI), *BUILD_ARGS]
            request_id = case_request_id(run.as_posix(), name)
            before = state(work, scratch)
            home = work / "home"
            case_overrides = {"XIAO_HOME": str(home), REQUEST_ID_ENV: request_id}
            case_env = env | case_overrides
            fixture_entries = inventory(fixture)
            fixture_info = totals(fixture_entries) | {"entries_sha256": inventory_sha(fixture_entries)}
            if sparse:
                fixture_info["sparse"] = sparse
            if fixture_extra:
                fixture_info.update(fixture_extra)
            if expected_fixture:
                for key, value in expected_fixture.items():
                    require(fixture_info.get(key) == value,
                            f"{name}: fixture {key} {fixture_info.get(key)!r} != {value!r}")
            write_json(receipt / f"{name}.fixture.json", fixture_info)
            exit_code, elapsed, resource, stdout, stderr = measured_cli(argv, work, case_env)
            (receipt / f"{name}.stdout.log").write_bytes(lf(stdout))
            (receipt / f"{name}.stderr.log").write_bytes(lf(stderr))
            after = state(work, scratch)
            exe = work / OUTPUT_NAME
            row = {"case": name, "argv": argv, "cwd": work.as_posix(),
                   "environment": overrides | common_env | case_overrides | {"path_prefix": str(LLVM / "bin")},
                   "request_id": request_id,
                   "exit": exit_code, "elapsed_seconds": elapsed, "resources": resource,
                   "fixture": fixture_info, "before": before, "after": after}
            summary["records"].append(row)
            save()
            response = json.loads(stdout)
            require(response.get("request_id") == request_id,
                    f"{name}: CLI response does not match the build request ID")
            require(response.get("exit_code") == exit_code,
                    f"{name}: CLI exit {exit_code} != response {response.get('exit_code')}")
            error = response.get("error") or {}
            code = error.get("code", response.get("code"))
            stage = error.get("phase")
            row.update(code=code, stage=stage)
            if exe.is_file():
                result = subprocess.run([str(exe)], cwd=work, env=case_env, capture_output=True, timeout=15)
                (receipt / f"{name}.run.stdout.log").write_bytes(lf(result.stdout))
                (receipt / f"{name}.run.stderr.log").write_bytes(lf(result.stderr))
                row["run"] = {"argv": [str(exe)], "exit": result.returncode,
                              "stdout_hex": result.stdout.hex(), "stderr_hex": result.stderr.hex()}
            save()
            require(row.get("run") is not None, f"{name}: output executable missing")
            require(row["run"]["exit"] == 0 and lf(bytes.fromhex(row["run"]["stdout_hex"])) == b"1\n",
                    f"{name}: old/new executable output mismatch: {row['run']}")
            require(row["run"]["stderr_hex"] == "", f"{name}: executable stderr not empty")
            require(not before["ir_and_staging"] and not after["ir_and_staging"],
                    f"{name}: IR/staging leftovers: {before['ir_and_staging']} {after['ir_and_staging']}")
            require(elapsed > 0 and 0 <= resource["samples"], f"{name}: invalid timing/sampling")
            require(resource["samples"] > 0 and resource["tree_sampled_peak_bytes"] > 0,
                    f"{name}: RSS sampler produced no samples")
            if name not in REJECTIONS:
                require(any(Path(proc["exe"]).name.lower() == "xiao-core.exe"
                            for proc in resource["processes"]),
                        f"{name}: candidate core process was not observed")
            if name in REJECTIONS:
                expected_stage = REJECTIONS[name]
                require((exit_code, code, stage) == (2, "X11-CLI-OBF-007", expected_stage),
                        f"{name}: rejection mismatch: {(exit_code, code, stage)}")
                require(response.get("type") == "error" and response["error"]["code"] == code
                        and response["error"]["phase"] == stage, f"{name}: error response shape mismatch")
                require(before == after == baseline["after"], f"{name}: rejection changed EXE/cache state")
                require(before["exe_sha256"] == baseline["exe_sha256"], f"{name}: old EXE missing/changed")
                protected_identity = sha(embedded(exe.read_bytes()))
                require(protected_identity == baseline["identity_sha256"],
                        f"{name}: protected identity mismatch")
                row.update(status="rejected",
                           old_exe_sha256_before=before["exe_sha256"],
                           old_exe_sha256_after=after["exe_sha256"],
                           old_exe_run=row["run"],
                           cache_unchanged=after["cache_files"] == before["cache_files"],
                           no_new_ir_or_bc=not after["ir_and_staging"] and not before["ir_and_staging"],
                           staging_clean=not after["ir_and_staging"],
                           protected_identity_sha256=protected_identity)
                require(row["cache_unchanged"] and row["no_new_ir_or_bc"] and row["staging_clean"],
                        f"{name}: protection flags false")
            else:
                require(exit_code == 0 and response.get("type") == "result"
                        and response.get("exit_name") == "success" and response.get("diagnostics") == [],
                        f"{name}: success response shape mismatch")
                token = json.loads(response["value"]["value"])
                require(response["value"]["kind"] == "obfuscation", f"{name}: value kind mismatch")
                data = exe.read_bytes()
                require(exe_machine(data) == 0x8664, f"{name}: output is not PE32+ x86_64")
                payload = embedded(data)
                identity = json.loads(payload)
                key = sha(payload)
                exe_sha = sha(data)
                require(token["identity_sha256"] == key and token["published"] is True
                        and token["cache_hit"] is hit and token["domain"] == "xiao.obfuscation.v1"
                        and token["passes"] == ["sub"] and token["parameters_version"] == 1
                        and token["pipeline"] == identity["pipeline"],
                        f"{name}: CLI publication token mismatch: {token}")
                require(identity["core_sha256"] == core_sha and identity["source_sha256"] == source_sha,
                        f"{name}: identity core/source mismatch")
                require(identity["domain"] == "xiao.obfuscation.v1" and identity["budget_policy"] == BUDGET_POLICY
                        and identity["optimization"] == 0
                        and identity["config"] == {"passes": ["sub"], "schema_version": 1, "seed": "1"}
                        and identity["rustc_version"] == parsed_tools["rustc"],
                        f"{name}: identity fixed fields mismatch")
                require(identity["tools"] == baseline.get("tools", identity["tools"]),
                        f"{name}: identity tools changed across success cases")
                roots_identity = identity["runtime_link_inputs"]["sdk_crt_search_inputs"]
                require(len(roots_identity) == 5, f"{name}: identity root count mismatch")
                if name == "entries-depth-admit":
                    expected_files = [LIMITS["nodes"] - fixed_nodes - LIMITS["depth"], *fixed_files_per_root]
                else:
                    expected_files = [0, *fixed_files_per_root]
                require([len(root["files"]) for root in roots_identity] == expected_files,
                        f"{name}: identity root inventory counts mismatch: "
                        f"{[len(root['files']) for root in roots_identity]}")
                if name != "entries-depth-admit":
                    require(roots_identity[0]["files"] == [], f"{name}: fixture root is not empty")
                for index, (identity_root, fixed_item) in enumerate(zip(roots_identity[1:], fixed), 1):
                    identity_names = [entry["name"].replace("\\", "/") for entry in identity_root["files"]]
                    fixed_names = [entry["name"] for entry in fixed_item["entries"]
                                   if entry["bytes"] is not None]
                    require(set(identity_names) == set(fixed_names)
                            and len(identity_names) == len(fixed_names),
                            f"{name}: identity root {index} names differ from fixed inventory")
                identity_file = write_payload(receipt, f"{name}.identity", payload)
                cache_dir = work / ".xiao-cache/xiao.obfuscation.v1"
                success_files = list(cache_dir.rglob("success.json"))
                require(len(success_files) == 1, f"{name}: success.json count {len(success_files)}")
                cache_record_bytes = success_files[0].read_bytes()
                cache_record = json.loads(cache_record_bytes)
                expected_record = {"domain": "xiao.obfuscation.v1", "key": key, "exe_sha256": exe_sha,
                                   "identity": identity, "success": True, "map_sha256": None}
                require(cache_record == expected_record, f"{name}: cache record mismatch")
                require(canonical(cache_record) == cache_record_bytes, f"{name}: cache record not canonical")
                require(cache_record["map_sha256"] is None, f"{name}: unexpected map in cache record")
                cache_receipt = write_payload(receipt, f"{name}.success", cache_record_bytes)
                cache_keys = set(after["cache_files"])
                require(cache_keys == {f"{key}/success.json", f"{key}/artifact"},
                        f"{name}: unexpected cache file set: {sorted(cache_keys)}")
                require(after["cache_files"][f"{key}/artifact"]["sha256"] == exe_sha,
                        f"{name}: cache artifact differs from EXE")
                require(after["cache_files"][f"{key}/success.json"]["sha256"] == sha(cache_record_bytes),
                        f"{name}: cache success.json digest mismatch")
                row.update(status="success", cache_hit=hit, identity_sha256=key, identity_file=identity_file,
                           exe_sha256=exe_sha, exe_machine=0x8664,
                           cache_receipt=cache_receipt,
                           cache_receipt_path=f"{key}/success.json",
                           cache_artifact_path=f"{key}/artifact",
                           tools_identity=identity["tools"])
                if name == "baseline-miss":
                    require(before["exe_sha256"] is None and before["cache_files"] == {},
                            "baseline-miss: work dir not clean before run")
                    baseline.update(after=after, identity_sha256=key, exe_sha256=exe_sha,
                                    identity=identity, tools=identity["tools"], run=row["run"])
                    summary["baseline_cache_files"] = {rel: value["sha256"]
                                                       for rel, value in after["cache_files"].items()}
                    summary["inventory"]["files_per_root"] = [0, *fixed_files_per_root]
                elif name == "baseline-hit":
                    require(hit is True and before == after == baseline["after"]
                            and key == baseline["identity_sha256"] and exe_sha == baseline["exe_sha256"]
                            and identity == baseline["identity"],
                            "baseline-hit: cache/EXE/identity changed on hit")
                    row.update(identity_matches_baseline=True, cache_unchanged=True)
                elif name == "entries-depth-admit":
                    require(before["exe_sha256"] is None and before["cache_files"] == {},
                            "entries-depth-admit: work dir not clean before run")
                    expected_empty = LIMITS["nodes"] - fixed_nodes - LIMITS["depth"]
                    require(len(fixture_entries) == expected_empty + LIMITS["depth"],
                            "entries-depth-admit: unexpected fixture entries")
                    empty_names = [f"empty-{index:05}.bin" for index in range(expected_empty)]
                    require([entry["name"] for entry in roots_identity[0]["files"]] == empty_names,
                            "entries-depth-admit: fixture identity names differ")
                    require(all(entry["sha256"] == EMPTY_SHA for entry in roots_identity[0]["files"]),
                            "entries-depth-admit: unexpected non-empty file digest")
                    require(fixed_nodes + len(fixture_entries) == LIMITS["nodes"],
                            "entries-depth-admit: total node count is not exactly 20,000")
                    require(roots_identity[1:] == baseline["identity"]["runtime_link_inputs"]
                            ["sdk_crt_search_inputs"][1:],
                            "entries-depth-admit: fixed roots identity differs from baseline")
                    row["identity_matches_baseline"] = False
            save()
            print(f"{name}: exit={exit_code} code={row['code']} stage={row['stage']} seconds={elapsed}",
                  flush=True)

        # Baseline: empty fixture root, miss then cache hit.
        save()
        work = new_work("cli")
        empty_fixture = {"nodes": 0, "files": 0, "directories": 0, "bytes": 0, "depth": 0,
                         "entries_sha256": inventory_sha([])}
        case("baseline-miss", work, hit=False, expected_fixture=empty_fixture)
        case("baseline-hit", work, hit=True, expected_fixture=empty_fixture)
        arch_bytes = git(repo, "show", f"{HEAD}:{ARCHIVED_IDENTITY}")
        archived = json.loads(arch_bytes)
        arch_identity_sha = sha(canonical(archived))
        require(arch_identity_sha == ARCHIVED_IDENTITY_SHA,
                f"archived Windows identity SHA-256 mismatch: {arch_identity_sha}")
        historical_fixed = baseline["identity"]["runtime_link_inputs"]["sdk_crt_search_inputs"][1:]
        archived_fixed = archived["runtime_link_inputs"]["sdk_crt_search_inputs"]
        require(historical_fixed == archived_fixed, "fixed roots differ from archived Windows identity")
        require(baseline["tools"] == archived["tools"], "tools identity differs from archived Windows identity")
        summary["historical_reference"] = {
            "path": ARCHIVED_IDENTITY, "commit": HEAD, "sha256": arch_identity_sha,
            "file_sha256": sha(arch_bytes),
            "fixed_roots_equal": True, "tools_equal": True,
            "fixed_files_per_root": fixed_files_per_root,
            "note": ("Baseline identity fixed roots and tools match the archived Windows candidate "
                     "identity from r8-revalidate-v2 at HEAD; offline tamper/drift reference."),
        }
        save()

        # 20,001 flat files exceed the 20,000-entry inventory budget inside the first root.
        for index in range(LIMITS["nodes"] + 1):
            (fixture / f"empty-{index:05}.bin").touch(exist_ok=False)
        case("inventory-entries", work,
             fixture_extra={"expected_stage": REJECTIONS["inventory-entries"],
                            "entries": LIMITS["nodes"] + 1, "max_entries": LIMITS["nodes"],
                            "root_depth": 0},
             expected_fixture={"nodes": 20_001, "files": 20_001, "directories": 0, "bytes": 0, "depth": 0})
        clear_fixture(fixture)

        # 17 nested directories exceed the 16-level directory depth budget (root is depth 0).
        deepest = fixture
        for index in range(1, LIMITS["depth"] + 2):
            deepest = deepest / f"d{index:02d}"
            deepest.mkdir()
        deepest_rel = deepest.relative_to(fixture).as_posix()
        require(len(deepest_rel.split("/")) == 17, deepest_rel)
        case("inventory-depth", work,
             fixture_extra={"expected_stage": REJECTIONS["inventory-depth"],
                            "nested_directories": 17, "deepest_depth": 17, "root_depth": 0,
                            "max_depth": LIMITS["depth"], "deepest_relative": deepest_rel},
             expected_fixture={"nodes": 17, "files": 0, "directories": 17, "bytes": 0, "depth": 17})
        clear_fixture(fixture)

        # >2 GiB sparse file: metadata length must reject before opening/reading content.
        sparse_path = fixture / SPARSE_NAME
        with sparse_fixture(sparse_path) as stats:
            stats["max_bytes"] = LIMITS["bytes"]
            case("inventory-bytes", work, sparse=stats,
                 fixture_extra={"expected_stage": REJECTIONS["inventory-bytes"], "root_depth": 0},
                 expected_fixture={"nodes": 1, "files": 1, "directories": 0,
                                   "bytes": LIMITS["bytes"] + 1, "depth": 0})
        sparse_path.unlink()
        require(not list(fixture.iterdir()), "fixture root not empty after sparse case")

        # Allowed boundary: 16 nested dirs + empty files so total inventory nodes are exactly 20,000.
        allowed_dirs = fixture / "d01"
        allowed_dirs.mkdir()
        current = allowed_dirs
        for index in range(2, LIMITS["depth"] + 1):
            current = current / f"d{index:02d}"
            current.mkdir()
        empty_files = LIMITS["nodes"] - fixed_nodes - LIMITS["depth"]
        require(empty_files > 0, f"invalid admit fixture size: {empty_files}")
        for index in range(empty_files):
            (fixture / f"empty-{index:05}.bin").touch(exist_ok=False)
        admit_work = new_work("cli-admit")
        case("entries-depth-admit", admit_work, hit=False,
             fixture_extra={"nested_directories": LIMITS["depth"], "deepest_depth": LIMITS["depth"],
                            "root_depth": 0, "max_entries": LIMITS["nodes"],
                            "max_depth": LIMITS["depth"], "empty_files": empty_files,
                            "fixed_entries": fixed_nodes},
             expected_fixture={"nodes": empty_files + LIMITS["depth"], "files": empty_files,
                               "directories": LIMITS["depth"], "bytes": 0, "depth": LIMITS["depth"]})
        clear_fixture(fixture)

        require([record["case"] for record in summary["records"]] == CASE_ORDER,
                "record order mismatch")
        require(all(inventory(Path(item["root"])) == item["entries"] for item in fixed),
                "fixed root inventory changed during probe")
        require(materials_sha256(repo_manifest) == materials_before, "fixed materials changed during probe")
        require(file_sha(RUNTIME) == runtime_sha, "runtime changed during probe")
        require(sha((repo / SOURCE).read_bytes()) == source_sha, "source changed during probe")
        require(lf((repo / MANIFEST).read_bytes()) == git(repo, "show", f"{HEAD}:{MANIFEST}"),
                "repository manifest changed during probe")
        require(file_sha(receipt / "candidate-windows.json") == summary["candidate_manifest_sha256"],
                "candidate manifest receipt changed during probe")
        summary["fixed_materials_unchanged"] = True
        body_ok = True
    finally:
        cleanup = {
            "run_dir": run.as_posix(),
            "fixture_root": fixture.as_posix(),
            "candidate_core": core.as_posix(),
            "snapshot": (run / "source").as_posix(),
            "isolated_cargo_target_dir": (run / "target").as_posix(),
            "shared_cargo_target_dir": None,
            "shared_target_reused": False,
            "build_work_dir": (run / "source").as_posix(),
            "cli_work_dir": (run / "cli").as_posix(),
            "cli_admit_work_dir": (run / "cli-admit").as_posix(),
            "note": ("Isolated snapshot, fixture root, candidate core, Cargo target, CLI work "
                     "directories and caches live under run_dir (outside the repository) and are "
                     "removed at exit; no shared Cargo target is used or retained."),
        }
        try:
            remove_tree(run)
        except OSError as error:
            cleanup["removal_error"] = repr(error)
        leftovers = sorted(
            path.as_posix() for path in Path("D:/Temp").iterdir()
            if re.fullmatch(RUN_NAME, path.name)
        )
        cleanup.update(
            removed=not run.exists(),
            fixture_root_removed=not fixture.exists(),
            candidate_core_removed=not core.exists(),
            snapshot_removed=not (run / "source").exists(),
            target_removed=not (run / "target").exists(),
            cli_work_removed=not (run / "cli").exists(),
            cli_admit_work_removed=not (run / "cli-admit").exists(),
            leftover_temp_directories=leftovers,
        )
        write_json(receipt / "cleanup.json", cleanup)
        summary["cleanup"] = cleanup
        # Index every probe-controlled evidence artifact; summary.json itself is excluded.
        artifact_names = {"candidate-windows.json", "fixed-roots.json", "build-command.txt",
                           "windows-core-build.log", "cleanup.json"}
        for record in summary["records"]:
            case_name = record["case"]
            for suffix in (".fixture.json", ".stdout.log", ".stderr.log",
                           ".run.stdout.log", ".run.stderr.log"):
                artifact_names.add(case_name + suffix)
            for key in ("identity_file", "cache_receipt"):
                if record.get(key):
                    artifact_names.add(record[key])
        artifacts = {}
        for name in sorted(artifact_names):
            path = receipt / name
            if path.is_file():
                require(path.stat().st_size < EVIDENCE_LIMIT, f"evidence file too large: {name}")
                require(b"\r" not in path.read_bytes(), f"CR found in evidence file: {name}")
                artifacts[name] = file_sha(path)
        summary["artifacts"] = artifacts
        supporting = {}
        for name in RECEIPT_SCRIPTS:
            copy = receipt / name
            shutil.copyfile(Path(__file__).with_name(name), copy)
            supporting[name] = file_sha(copy)
        summary["supporting_artifacts"] = supporting
        summary["scripts"] = {name: supporting[name] for name in ("probe.py", "prepare.py")}
        summary["complete"] = bool(body_ok and cleanup["removed"]
                                   and not cleanup["leftover_temp_directories"])
        save()
        if body_ok:
            require(cleanup["removed"] and not cleanup["leftover_temp_directories"],
                    f"cleanup incomplete: {cleanup}")


def run_probe(run, receipt):
    require(receipt != run and run not in receipt.parents, "receipt must not be inside the temporary run dir")
    try:
        capture(run, receipt)
    finally:
        # The capture's receipt writer also cleans up once case recording starts.
        # Cover earlier failures, before there is a summary to write.
        remove_tree(run)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", required=True, type=Path)
    parser.add_argument("--receipt", required=True, type=Path)
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("probe.py requires Python without optimization")
    require(os.name == "nt" and platform.machine().upper() == "AMD64", platform.machine())
    run_probe(run_path(args.run_dir), args.receipt.resolve())


if __name__ == "__main__":
    main()
