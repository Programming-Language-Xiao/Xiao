#!/usr/bin/env python3
"""实际 Bun CLI 的 >64 MiB 输入 IR 拒绝探针（Windows / WSL 通用）。

流程（全部使用仓库既有固定候选 core/runtime/manifest/SDK/插件，不重建大件）：
1. 调用确定性生成器 gen-huge-xiao.py 生成真实 .xiao 源码；
2. 实际 CLI 构建一个可运行旧 EXE 哨兵，记录字节/摘要与运行结果；
3. 实际 CLI plain `-O0 --emit-llvm` 测量 plain LLVM IR 文本大小、耗时与 RSS；
   以与产品相同的 canonical_ir + isolate_startup 语义从该 plain IR 精确计算
   混淆构建的 input.ll 字节数（仅去掉 startup main 适配器与规范化行尾）；
4. 在独立缓存冷目录中放入旧 EXE，实际 CLI 运行
   `-O0 -fla --obf-seed 1`，记录真实 exit/code/stage/耗时/RSS，并断言：
   exit 2、X11-CLI-OBF-007、stage=input-ir-size（非 OBF-003、非
   time-or-memory-budget、非 ir-growth-or-size），旧 EXE 字节/可运行保持，
   无新 IR、无成功缓存、无 staging 半成品。

该脚本只做观测与断言，不修改产品、限额、插件、清单、SDK、Runtime 或 ABI。
"""

import argparse
import ctypes
import ctypes.wintypes as wintypes
import hashlib
import importlib.util
import json
import os
import pathlib
import platform
import shutil
import signal
import subprocess
import sys
import threading
import time
from datetime import datetime, timezone

sys.dont_write_bytecode = True

IR_BYTES = 64 * 1024 * 1024
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
SAMPLE_INTERVAL = 0.05


def file_info(path):
    p = pathlib.Path(path)
    h = hashlib.sha256()
    with p.open("rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            h.update(chunk)
    return {"path": str(p), "bytes": p.stat().st_size, "sha256": h.hexdigest()}


def write_json(path, value):
    p = pathlib.Path(path)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


# ---- 进程树 RSS 采样（Windows working set / Linux /proc VmRSS） ----


class _ProcessEntry32W(ctypes.Structure):
    _fields_ = [
        ("dwSize", wintypes.DWORD),
        ("cntUsage", wintypes.DWORD),
        ("th32ProcessID", wintypes.DWORD),
        ("th32DefaultHeapID", ctypes.c_void_p),
        ("th32ModuleID", wintypes.DWORD),
        ("cntThreads", wintypes.DWORD),
        ("th32ParentProcessID", wintypes.DWORD),
        ("pcPriClassBase", ctypes.c_long),
        ("dwFlags", wintypes.DWORD),
        ("szExeFile", wintypes.WCHAR * 260),
    ]


class _ProcessMemoryCounters(ctypes.Structure):
    _fields_ = [
        ("cb", wintypes.DWORD),
        ("PageFaultCount", wintypes.DWORD),
        ("PeakWorkingSetSize", ctypes.c_size_t),
        ("WorkingSetSize", ctypes.c_size_t),
        ("QuotaPeakPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPagedPoolUsage", ctypes.c_size_t),
        ("QuotaPeakNonPagedPoolUsage", ctypes.c_size_t),
        ("QuotaNonPagedPoolUsage", ctypes.c_size_t),
        ("PagefileUsage", ctypes.c_size_t),
        ("PeakPagefileUsage", ctypes.c_size_t),
    ]


def _windows_sample(root_pid):
    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel32.Process32FirstW.restype = wintypes.BOOL
    kernel32.Process32FirstW.argtypes = [
        wintypes.HANDLE,
        ctypes.POINTER(_ProcessEntry32W),
    ]
    kernel32.Process32NextW.restype = wintypes.BOOL
    kernel32.Process32NextW.argtypes = [
        wintypes.HANDLE,
        ctypes.POINTER(_ProcessEntry32W),
    ]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    psapi.GetProcessMemoryInfo.restype = wintypes.BOOL
    psapi.GetProcessMemoryInfo.argtypes = [
        wintypes.HANDLE,
        ctypes.POINTER(_ProcessMemoryCounters),
        wintypes.DWORD,
    ]
    handle = kernel32.CreateToolhelp32Snapshot(0x2, 0)
    if handle in (None, 0) or handle == wintypes.HANDLE(-1).value:
        raise OSError("CreateToolhelp32Snapshot failed")
    processes = {}
    try:
        entry = _ProcessEntry32W()
        entry.dwSize = ctypes.sizeof(entry)
        ok = kernel32.Process32FirstW(handle, ctypes.byref(entry))
        while ok:
            processes[entry.th32ProcessID] = (
                entry.th32ParentProcessID,
                entry.szExeFile,
            )
            ok = kernel32.Process32NextW(handle, ctypes.byref(entry))
    finally:
        kernel32.CloseHandle(handle)
    children = {}
    for pid, (ppid, _name) in processes.items():
        children.setdefault(ppid, []).append(pid)
    tree = set()
    stack = [root_pid]
    while stack:
        pid = stack.pop()
        if pid in tree:
            continue
        tree.add(pid)
        stack.extend(children.get(pid, []))
    total = 0
    rows = []
    for pid in tree:
        proc_handle = kernel32.OpenProcess(0x410, False, pid)
        if not proc_handle:
            continue
        try:
            counters = _ProcessMemoryCounters()
            counters.cb = ctypes.sizeof(counters)
            if psapi.GetProcessMemoryInfo(proc_handle, ctypes.byref(counters), counters.cb):
                total += counters.WorkingSetSize
                rows.append(
                    {
                        "pid": pid,
                        "name": processes.get(pid, (0, "?"))[1],
                        "rss_bytes": counters.WorkingSetSize,
                    }
                )
        finally:
            kernel32.CloseHandle(proc_handle)
    return total, rows


def _linux_sample(root_pid):
    processes = {}
    for name in os.listdir("/proc"):
        if not name.isdigit():
            continue
        pid = int(name)
        try:
            with open(f"/proc/{pid}/stat", "rb") as stream:
                stat = stream.read().decode("utf-8", "replace")
            close = stat.rfind(")")
            open_paren = stat.find("(")
            comm = stat[open_paren + 1 : close]
            fields = stat[close + 2 :].split()
            ppid = int(fields[1])
        except (OSError, ValueError, IndexError):
            continue
        processes[pid] = (ppid, comm)
    children = {}
    for pid, (ppid, _name) in processes.items():
        children.setdefault(ppid, []).append(pid)
    tree = set()
    stack = [root_pid]
    while stack:
        pid = stack.pop()
        if pid in tree:
            continue
        tree.add(pid)
        stack.extend(children.get(pid, []))
    total = 0
    rows = []
    for pid in tree:
        try:
            with open(f"/proc/{pid}/status", "r", encoding="utf-8", errors="replace") as stream:
                for line in stream:
                    if line.startswith("VmRSS:"):
                        kib = int(line.split()[1])
                        total += kib * 1024
                        rows.append(
                            {
                                "pid": pid,
                                "name": processes.get(pid, (0, "?"))[1],
                                "rss_bytes": kib * 1024,
                            }
                        )
                        break
        except (OSError, ValueError):
            continue
    return total, rows


def sample_tree_rss(root_pid):
    if os.name == "nt":
        return _windows_sample(root_pid)
    return _linux_sample(root_pid)


class TreeRssMonitor(threading.Thread):
    def __init__(self, root_pid, interval=SAMPLE_INTERVAL):
        super().__init__(daemon=True)
        self.root_pid = root_pid
        self.interval = interval
        self.stop_event = threading.Event()
        self.lock = threading.Lock()
        self.peak_bytes = 0
        self.peak_at = None
        self.peak_rows = []
        self.samples = 0
        self.errors = 0
        self.sample_times = []
        self.failures = []

    def run(self):
        start = time.monotonic()
        while not self.stop_event.is_set():
            sampled_at = time.monotonic()
            try:
                total, rows = sample_tree_rss(self.root_pid)
                with self.lock:
                    self.samples += 1
                    self.sample_times.append(sampled_at - start)
                    if total >= self.peak_bytes:
                        self.peak_bytes = total
                        self.peak_at = sampled_at - start
                        self.peak_rows = sorted(rows, key=lambda r: -r["rss_bytes"])[:8]
            except Exception as exc:  # pragma: no cover - defensive diagnostic
                with self.lock:
                    self.errors += 1
                    if len(self.failures) < 5:
                        self.failures.append(f"{type(exc).__name__}: {exc}")
            spent = time.monotonic() - sampled_at
            self.stop_event.wait(max(0.0, self.interval - spent))

    def stop(self):
        self.stop_event.set()
        self.join(timeout=5)
        times = sorted(self.sample_times)
        intervals = [
            (b - a) * 1000.0 for a, b in zip(times, times[1:])
        ]
        with self.lock:
            return {
                "method": (
                    "Windows Toolhelp32 tree + GetProcessMemoryInfo WorkingSetSize"
                    if os.name == "nt"
                    else "Linux /proc tree VmRSS sum (shared pages counted per process)"
                ),
                "request_interval_ms": self.interval * 1000.0,
                "sample_count": self.samples,
                "errors": self.errors,
                "failures": self.failures,
                "observed_interval_ms": (
                    {
                        "min": round(min(intervals), 3),
                        "mean": round(sum(intervals) / len(intervals), 3),
                        "max": round(max(intervals), 3),
                    }
                    if intervals
                    else None
                ),
                "peak_rss_bytes": self.peak_bytes,
                "peak_at_seconds": round(self.peak_at, 3) if self.peak_at is not None else None,
                "peak_processes": self.peak_rows,
                "note": "polling lower bound; short-lived children can be missed; not an instantaneous hard-peak proof",
            }


# ---- 命令执行、日志归档与 IR 语义模拟 ----


def archive_log(tmp_path, receipt_dir, label, stream_name, max_full=262144, preview=2048):
    p = pathlib.Path(tmp_path)
    total = p.stat().st_size
    h = hashlib.sha256()
    with p.open("rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            h.update(chunk)
    truncated = total > max_full
    if truncated:
        archive_name = f"{label}.{stream_name}.preview.log"
        with p.open("rb") as stream:
            data = stream.read(preview)
    else:
        archive_name = f"{label}.{stream_name}.log"
        data = p.read_bytes()
    (pathlib.Path(receipt_dir) / archive_name).write_bytes(data)
    return {
        "bytes": total,
        "sha256": h.hexdigest(),
        "saved_log": archive_name,
        "saved_bytes": len(data),
        "truncated": truncated,
    }


def kill_process_tree(proc):
    if os.name == "nt":
        subprocess.run(
            ["taskkill", "/PID", str(proc.pid), "/T", "/F"],
            capture_output=True,
            timeout=30,
        )
        try:
            proc.kill()
        except OSError:
            pass
    else:
        try:
            os.killpg(os.getpgid(proc.pid), signal.SIGKILL)
        except OSError:
            pass
        try:
            proc.kill()
        except OSError:
            pass


def run_cli(label, argv, cwd, env, receipt_dir, tmp_dir, timeout):
    out_tmp = pathlib.Path(tmp_dir) / f"{label}.stdout.tmp"
    err_tmp = pathlib.Path(tmp_dir) / f"{label}.stderr.tmp"
    started = time.monotonic()
    popen_kwargs = {}
    if os.name != "nt":
        popen_kwargs["start_new_session"] = True
    timed_out = False
    monitor_result = None
    with out_tmp.open("wb") as out_stream, err_tmp.open("wb") as err_stream:
        proc = subprocess.Popen(
            argv,
            cwd=str(cwd),
            env=env,
            stdout=out_stream,
            stderr=err_stream,
            **popen_kwargs,
        )
        monitor = TreeRssMonitor(proc.pid)
        monitor.start()
        try:
            code = proc.wait(timeout=timeout)
        except subprocess.TimeoutExpired:
            timed_out = True
            kill_process_tree(proc)
            code = proc.wait()
        finally:
            monitor_result = monitor.stop()
    wall = time.monotonic() - started
    stdout_info = archive_log(out_tmp, receipt_dir, label, "stdout")
    stderr_info = archive_log(err_tmp, receipt_dir, label, "stderr")
    return {
        "argv": argv,
        "cwd": str(cwd),
        "exit": code,
        "timed_out": timed_out,
        "wall_seconds": round(wall, 3),
        "rss": monitor_result,
        "stdout": stdout_info,
        "stderr": stderr_info,
    }


def rust_lines(text):
    if text == "":
        return []
    if text.endswith("\n"):
        text = text[:-1]
    return [line[:-1] if line.endswith("\r") else line for line in text.split("\n")]


def canonical_ir_lines(text):
    lines = []
    for line in rust_lines(text):
        if line.startswith("; ModuleID ="):
            continue
        if line.startswith("source_filename ="):
            line = 'source_filename = "xiao-obfuscation"'
        lines.append(line)
    return lines


def isolate_startup_lines(lines):
    input_lines = []
    startup_lines = []
    inside = False
    for line in lines:
        if line.startswith("define ") and " @main(" in line:
            if startup_lines:
                raise ValueError("duplicate startup main")
            inside = True
        target = startup_lines if inside else input_lines
        target.append(line)
        if inside and line == "}":
            inside = False
    if inside:
        raise ValueError("unterminated startup main")
    return input_lines, startup_lines


def compute_obf_input_sizes(plain_ir_path):
    text = pathlib.Path(plain_ir_path).read_text(encoding="utf-8")
    plain_bytes = len(text.encode("utf-8"))
    file_bytes = pathlib.Path(plain_ir_path).stat().st_size
    canonical_lines = canonical_ir_lines(text)
    canonical_bytes = len(("\n".join(canonical_lines) + "\n").encode("utf-8"))
    input_lines, startup_lines = isolate_startup_lines(canonical_lines)
    input_bytes = len(("\n".join(input_lines) + "\n").encode("utf-8"))
    startup_bytes = len(("\n".join(startup_lines) + "\n").encode("utf-8"))
    return {
        "plain_ir_file_bytes": file_bytes,
        "plain_ir_text_bytes": plain_bytes,
        "canonical_ir_bytes": canonical_bytes,
        "canonical_ir_matches_plain_bytes": canonical_bytes == plain_bytes,
        "startup_main_bytes": startup_bytes,
        "obf_input_bytes": input_bytes,
        "input_plus_startup_bytes": input_bytes + startup_bytes,
    }


def host_info():
    info = {
        "system": platform.system(),
        "release": platform.release(),
        "machine": platform.machine(),
        "python": platform.python_version(),
        "cpu_count": os.cpu_count(),
    }
    try:
        if os.name == "nt":
            class MEMORYSTATUSEX(ctypes.Structure):
                _fields_ = [
                    ("dwLength", wintypes.DWORD),
                    ("dwMemoryLoad", wintypes.DWORD),
                    ("ullTotalPhys", ctypes.c_ulonglong),
                    ("ullAvailPhys", ctypes.c_ulonglong),
                    ("ullTotalPageFile", ctypes.c_ulonglong),
                    ("ullAvailPageFile", ctypes.c_ulonglong),
                    ("ullTotalVirtual", ctypes.c_ulonglong),
                    ("ullAvailVirtual", ctypes.c_ulonglong),
                    ("ullAvailExtendedVirtual", ctypes.c_ulonglong),
                ]

            status = MEMORYSTATUSEX()
            status.dwLength = ctypes.sizeof(status)
            ctypes.WinDLL("kernel32").GlobalMemoryStatusEx(ctypes.byref(status))
            info["memory_total_bytes"] = status.ullTotalPhys
        else:
            with open("/proc/meminfo", "r", encoding="utf-8") as stream:
                for line in stream:
                    if line.startswith("MemTotal:"):
                        info["memory_total_bytes"] = int(line.split()[1]) * 1024
                        break
    except Exception as exc:  # pragma: no cover
        info["memory_probe_error"] = f"{type(exc).__name__}: {exc}"
    return info


def find_repo(start):
    for parent in [start, *start.parents]:
        if (parent / "cli" / "ts" / "src" / "main.ts").is_file():
            return parent
    raise RuntimeError("repository root not found")


def snapshot_tree(path):
    rows = []
    root = pathlib.Path(path)
    for current, dirs, files in os.walk(root):
        rel_root = pathlib.Path(current).relative_to(root)
        for directory in dirs:
            rows.append({"type": "dir", "path": str(rel_root / directory), "bytes": 0})
        for filename in files:
            p = pathlib.Path(current) / filename
            rows.append(
                {
                    "type": "file",
                    "path": str(rel_root / filename),
                    "bytes": p.stat().st_size,
                }
            )
    return sorted(rows, key=lambda row: (row["path"], row["type"]))


def run_program(path):
    result = subprocess.run(
        [str(path)], cwd=str(pathlib.Path(path).parent), capture_output=True, timeout=20
    )
    return {
        "returncode": result.returncode,
        "stdout_hex": result.stdout.hex(),
        "stderr_hex": result.stderr.hex(),
        "stdout_text": result.stdout.decode("utf-8", "replace"),
        "stderr_text": result.stderr.decode("utf-8", "replace"),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ["core", "runtime", "sdk", "manifest", "work", "summary"]:
        parser.add_argument("--" + key, required=True)
    parser.add_argument("--platform-label", required=True, choices=["windows", "wsl"])
    parser.add_argument("--statements", type=int, default=27000)
    parser.add_argument("--bun", default=None)
    parser.add_argument("--timeout", type=float, default=600.0)
    args = parser.parse_args()

    script_dir = pathlib.Path(__file__).resolve().parent
    repo = find_repo(script_dir)
    receipt_dir = pathlib.Path(args.summary).resolve().parent
    receipt_dir.mkdir(parents=True, exist_ok=True)
    work = pathlib.Path(args.work).resolve()
    for parent in [work, *work.parents]:
        assert not (parent / "config.xiao").exists(), f"config-free ancestors required: {parent}"
    if work.exists():
        shutil.rmtree(work)
    work.mkdir(parents=True)
    (work / "home").mkdir()
    tmp_dir = work / "_tmp"
    tmp_dir.mkdir()
    prep_case = work / "prep-case"
    plain_case = work / "plain-case"
    obf_case = work / "obf-case"
    for case in [prep_case, plain_case, obf_case]:
        case.mkdir()

    manifest_path = pathlib.Path(args.manifest).resolve()
    manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
    role_paths = {}
    for role in ["opt", "plugin", "clang", "llvm-as", "llc", "linker"]:
        match = next((item for item in manifest["files"] if item["role"] == role), None)
        if match:
            role_paths[role] = match["path"]
    clang_bin = (
        pathlib.Path(args.sdk) / ("bin/clang.exe" if os.name == "nt" else "bin/clang")
    )
    env = os.environ.copy()
    env.update(
        {
            "XIAO_CORE_PATH": str(pathlib.Path(args.core).resolve()),
            "XIAO_RUNTIME_LIBRARY": str(pathlib.Path(args.runtime).resolve()),
            "XIAO_CLANG": str(clang_bin),
            "XIAO_LLVM_AS": str(
                pathlib.Path(args.sdk)
                / ("bin/llvm-as.exe" if os.name == "nt" else "bin/llvm-as")
            ),
            "XIAO_LLC": str(
                pathlib.Path(args.sdk)
                / ("bin/llc.exe" if os.name == "nt" else "bin/llc")
            ),
            "XIAO_OPT": str(role_paths["opt"]),
            "XIAO_HOME": str(work / "home"),
            "NO_COLOR": "1",
        }
    )
    bun = args.bun or shutil.which("bun")
    assert bun, "bun not found; pass --bun"
    main_ts = str(repo / "cli" / "ts" / "src" / "main.ts")
    cli_prefix = [bun, main_ts]
    env_overrides = {
        key: env[key]
        for key in [
            "XIAO_CORE_PATH",
            "XIAO_RUNTIME_LIBRARY",
            "XIAO_CLANG",
            "XIAO_LLVM_AS",
            "XIAO_LLC",
            "XIAO_OPT",
            "XIAO_HOME",
            "NO_COLOR",
        ]
    }

    # 1. 确定性源码生成
    generator_path = script_dir / "gen-huge-xiao.py"
    spec = importlib.util.spec_from_file_location("gen_huge_xiao_23c64m", generator_path)
    generator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(generator)
    source_path = work / f"huge-{args.statements}.xiao"
    generated = generator.generate(source_path, args.statements)
    generated["source"] = file_info(source_path)
    generated["generator_script"] = {
        "path": str(generator_path),
        "sha256": file_info(generator_path)["sha256"],
    }

    summary = {
        "schema": "23c-ir-64m-probe-v1",
        "platform": args.platform_label,
        "scope": "actual Bun xiao build CLI; plain O0 --emit-llvm measurement then -fla --obf-seed 1 rejection attempt",
        "completed_at": datetime.now(timezone.utc).isoformat(),
        "host": host_info(),
        "budget_policy": BUDGET_POLICY,
        "ir_limit_bytes": IR_BYTES,
        "candidate": {
            "repo": str(repo),
            "core": file_info(args.core),
            "runtime": file_info(args.runtime),
            "sdk": str(pathlib.Path(args.sdk).resolve()),
            "clang": file_info(clang_bin),
            "manifest": {
                **file_info(manifest_path),
                "llvm": manifest.get("llvm"),
                "host": manifest.get("host"),
                "abi": manifest.get("abi"),
                "manifest_variant": manifest.get("manifest_variant"),
            },
            "plugin": file_info(role_paths["plugin"]),
            "opt": file_info(role_paths["opt"]),
            "bun": {"path": bun, "version": subprocess.run([bun, "--version"], capture_output=True, text=True, timeout=30).stdout.strip()},
            "cli_entry": main_ts,
            "env_overrides": env_overrides,
        },
        "generator": generated,
    }
    write_json(pathlib.Path(args.summary), summary)
    print(f"[probe] generated {source_path} ({generated['source']['bytes']} bytes)", flush=True)

    # 2. 旧 EXE 哨兵：真实 plain 构建 + 运行
    sent_source = prep_case / "sentinel.xiao"
    sent_source.write_bytes(b"print(7)\n")
    sent_exe = prep_case / "sentinel.exe" if os.name == "nt" else prep_case / "sentinel"
    sent_build = run_cli(
        "sentinel",
        cli_prefix
        + ["build", str(sent_source), "-o", str(sent_exe), "-O0", "--json"],
        prep_case,
        env,
        receipt_dir,
        tmp_dir,
        args.timeout,
    )
    assert sent_build["exit"] == 0, sent_build
    assert sent_exe.is_file()
    sent_run = run_program(sent_exe)
    assert sent_run["returncode"] == 0 and sent_run["stdout_text"] == "7\n", sent_run
    summary["sentinel"] = {
        "source": file_info(sent_source),
        "build": sent_build,
        "exe": file_info(sent_exe),
        "run": sent_run,
    }
    write_json(pathlib.Path(args.summary), summary)
    print(f"[probe] sentinel built and ran in {sent_build['wall_seconds']}s", flush=True)

    # 3. plain O0 --emit-llvm 实际测量
    plain_exe = plain_case / ("plain.exe" if os.name == "nt" else "plain")
    plain_ir = plain_case / "plain.ll"
    plain_build = run_cli(
        "plain",
        cli_prefix
        + [
            "build",
            str(source_path),
            "-o",
            str(plain_exe),
            "-O0",
            "--emit-llvm",
            str(plain_ir),
            "--json",
        ],
        plain_case,
        env,
        receipt_dir,
        tmp_dir,
        args.timeout,
    )
    assert plain_build["exit"] == 0 and not plain_build["timed_out"], plain_build
    assert plain_exe.is_file() and plain_ir.is_file()
    plain_ir_info = file_info(plain_ir)
    plain_exe_info = file_info(plain_exe)
    ir_analysis = compute_obf_input_sizes(plain_ir)
    assert ir_analysis["plain_ir_file_bytes"] == plain_ir_info["bytes"]
    assert ir_analysis["plain_ir_text_bytes"] == plain_ir_info["bytes"]
    assert ir_analysis["canonical_ir_matches_plain_bytes"], ir_analysis
    assert ir_analysis["startup_main_bytes"] > 0
    assert ir_analysis["input_plus_startup_bytes"] == ir_analysis["plain_ir_text_bytes"]
    plain_over = ir_analysis["plain_ir_text_bytes"] > IR_BYTES
    input_over = ir_analysis["obf_input_bytes"] > IR_BYTES
    summary["plain_build"] = {
        **plain_build,
        "outputs": {"ir": plain_ir_info, "exe": plain_exe_info},
    }
    summary["ir_size_analysis"] = {
        **ir_analysis,
        "limit_bytes": IR_BYTES,
        "plain_margin_bytes": ir_analysis["plain_ir_text_bytes"] - IR_BYTES,
        "plain_ratio_to_limit": round(ir_analysis["plain_ir_text_bytes"] / IR_BYTES, 8),
        "obf_input_margin_bytes": ir_analysis["obf_input_bytes"] - IR_BYTES,
        "obf_input_ratio_to_limit": round(ir_analysis["obf_input_bytes"] / IR_BYTES, 8),
        "plain_over_64mib": plain_over,
        "obf_input_over_64mib": input_over,
        "method": "plain LLVM text measured by actual CLI `-O0 --emit-llvm`; obfuscation input computed with the product's canonical_ir + isolate_startup semantics (drops startup main; module has no ModuleID/source_filename/HTTP rewrite lines)",
        "final_ir_bytes": None,
        "growth_ratio": None,
    }
    write_json(pathlib.Path(args.summary), summary)
    print(
        f"[probe] plain IR {plain_ir_info['bytes']} bytes ({plain_build['wall_seconds']}s); "
        f"computed obf input {ir_analysis['obf_input_bytes']} bytes; "
        f"margin {summary['ir_size_analysis']['obf_input_margin_bytes']} bytes",
        flush=True,
    )
    assert input_over, "generated plain IR does not exceed 64 MiB as obfuscation input"

    # 4. 旧 EXE + 真实混淆 CLI 拒绝尝试
    old_exe = obf_case / ("old.exe" if os.name == "nt" else "old")
    shutil.copy2(sent_exe, old_exe)
    old_info_before = file_info(old_exe)
    old_run_before = run_program(old_exe)
    case_before = snapshot_tree(obf_case)
    cache_dir = obf_case / ".xiao-cache" / "xiao.obfuscation.v1"
    cache_before = (
        sorted(str(p.relative_to(cache_dir)) for p in cache_dir.rglob("*"))
        if cache_dir.exists()
        else []
    )
    obf_case_count_before = len(case_before)
    obf_build = run_cli(
        "obf",
        cli_prefix
        + [
            "build",
            str(source_path),
            "-o",
            str(old_exe),
            "-O0",
            "-fla",
            "--obf-seed",
            "1",
            "--json",
        ],
        obf_case,
        env,
        receipt_dir,
        tmp_dir,
        args.timeout,
    )
    stdout_path = receipt_dir / obf_build["stdout"]["saved_log"]
    assert not obf_build["stdout"]["truncated"], "obfuscation response unexpectedly huge"
    raw_stdout = stdout_path.read_text(encoding="utf-8")
    parsed = json.loads(raw_stdout)
    error = parsed.get("error") or {}
    code = error.get("code")
    stage = error.get("phase")
    old_info_after = file_info(old_exe)
    old_run_after = run_program(old_exe)
    case_after = snapshot_tree(obf_case)
    cache_after = (
        sorted(str(p.relative_to(cache_dir)) for p in cache_dir.rglob("*"))
        if cache_dir.exists()
        else []
    )
    new_entries = [row for row in case_after if row not in case_before]
    removed_entries = [row for row in case_before if row not in case_after]
    new_ir_files = [
        row
        for row in new_entries
        if row["type"] == "file" and pathlib.Path(row["path"]).suffix.lower() in (".ll", ".bc")
    ]
    staging_residue = sorted(
        str(p)
        for p in obf_case.iterdir()
        if p.name.startswith(".xiao-obf-")
    )
    assertions = {
        "exit_2": obf_build["exit"] == 2,
        "no_timeout": not obf_build["timed_out"],
        "response_type_error": parsed.get("type") == "error",
        "code_obf_007": code == "X11-CLI-OBF-007",
        "not_obf_003": code != "X11-CLI-OBF-003",
        "stage_input_ir_size": stage == "input-ir-size",
        "not_ir_growth_or_size": stage != "ir-growth-or-size",
        "not_time_or_memory_budget": stage != "time-or-memory-budget",
        "plain_and_input_over_64mib": plain_over and input_over,
        "old_exe_sha_unchanged": old_info_before["sha256"] == old_info_after["sha256"],
        "old_exe_bytes_unchanged": old_info_before["bytes"] == old_info_after["bytes"],
        "old_exe_runs_same_after": old_run_before == old_run_after,
        "no_new_case_entries": len(new_entries) == 0 and len(removed_entries) == 0,
        "no_new_ir": len(new_ir_files) == 0,
        "no_staging_residue": len(staging_residue) == 0,
        "no_success_cache": cache_before == cache_after and len(cache_after) == 0,
    }
    summary["obf_build"] = {
        **obf_build,
        "case_dir": str(obf_case),
        "case_before": case_before,
        "case_after": case_after,
        "case_entries_before": obf_case_count_before,
        "new_entries": new_entries,
        "removed_entries": removed_entries,
        "new_ir_files": new_ir_files,
        "staging_residue": staging_residue,
        "cache": {
            "path": str(cache_dir),
            "exists_before": cache_dir.exists(),
            "exists_after": cache_dir.exists(),
            "entries_before": cache_before,
            "entries_after": cache_after,
        },
        "old_exe_before": old_info_before,
        "old_run_before": old_run_before,
        "old_exe_after": old_info_after,
        "old_run_after": old_run_after,
        "parsed_response": parsed,
        "response_summary": {
            "type": parsed.get("type"),
            "exit_code": parsed.get("exit_code"),
            "code": code,
            "phase": stage,
            "message": error.get("message"),
            "message_id": error.get("message_id"),
            "request_id": parsed.get("request_id"),
        },
        "final_ir_bytes": None,
        "final_ir_note": "input-ir-size check fires before default optimization, obf plugin, output verification, growth check, backend or link; no final IR was produced",
        "growth_ratio": None,
        "assertions": assertions,
    }
    failures = [key for key, ok in assertions.items() if not ok]
    summary["passed"] = len(failures) == 0
    summary["verdict"] = "rejected_input_ir_size" if summary["passed"] else "assertion_failed"
    summary["failed_assertions"] = failures
    write_json(pathlib.Path(args.summary), summary)
    print(
        f"[probe] obf build exit={obf_build['exit']} code={code} stage={stage} "
        f"wall={obf_build['wall_seconds']}s peak_rss={obf_build['rss']['peak_rss_bytes']} "
        f"passed={summary['passed']}",
        flush=True,
    )
    if failures:
        print("[probe] FAILED: " + ", ".join(failures), file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
