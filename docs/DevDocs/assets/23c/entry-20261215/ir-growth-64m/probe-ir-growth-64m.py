#!/usr/bin/env python3
"""23C-IR-GROWTH-64M 实际 Bun CLI 探针（Windows / WSL 通用）。

流程（全部复用仓库既有固定候选 core/runtime/manifest/SDK/插件，不重建大件）：
1. 调用确定性生成器 gen-branchy-xiao.py 生成真实分支丰富 .xiao 源码；
2. 实际 CLI 构建并运行旧 EXE 哨兵；
3. 实际 CLI plain `-O0 --emit-llvm` 测量 plain LLVM IR 大小，按产品
   canonical_ir + isolate_startup 语义计算混淆 input.ll 字节数；
4. 独立 opt 诊断（仅诊断，不冒充产品）：用与产品完全相同的 opt/插件参数
   重放 input.ll -> optimized.ll -> obfuscated.ll，测量 raw/canonical/final
   IR 字节、ratio、逐函数/逐 pass 报告、budget_limited/skip 及行尾差异；
5. 小型校准样本：实际 CLI 成功混淆，比较产品内嵌 identity 的
   source_ir_sha256/startup_sha256/final_ir_sha256 与独立诊断重放摘要；
6. 实际 CLI 混淆主样本（`-O0 -sub -bcf -fla --obf-seed 1`），记录
   exit/code/stage/耗时/树 RSS/旧 EXE 保持/无新 IR/无成功缓存/无 staging；
7. 按平台断言：WSL 目标为 final>64MiB 且 ratio<=128 的
   X11-CLI-OBF-007/ir-growth-or-size；Windows 如实记录实际阶段（若被
   process.rs 的 .ll>64MiB 扫描守卫提前判为 time-or-memory-budget，不写成
   ir-growth-or-size）。

该脚本只观测与断言，不修改产品、限额、插件、清单、SDK、Runtime 或 ABI。
"""

import argparse
import ctypes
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
IR_GROWTH_MAX = 128
RSS_BYTES = 1024 * 1024 * 1024
BUDGET_POLICY = "23c-128x-64MiB-300s-1GiB-v1"
MIN_INPUT_BYTES = 512 * 1024
MAX_INPUT_BYTES = 4 * 1024 * 1024
SAMPLE_INTERVAL = 0.05


def file_info(path):
    p = pathlib.Path(path)
    h = hashlib_sha256()
    with p.open("rb") as stream:
        while True:
            chunk = stream.read(1024 * 1024)
            if not chunk:
                break
            h.update(chunk)
    return {"path": str(p), "bytes": p.stat().st_size, "sha256": h.hexdigest()}


def hashlib_sha256():
    import hashlib

    return hashlib.sha256()


def digest_bytes(data):
    import hashlib

    return hashlib.sha256(data).hexdigest()


def write_json(path, value):
    p = pathlib.Path(path)
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


# ---- 进程树 RSS 采样（Windows working set / Linux /proc VmRSS） ----


class _ProcessEntry32W(ctypes.Structure):
    _fields_ = [
        ("dwSize", ctypes.c_ulong),
        ("cntUsage", ctypes.c_ulong),
        ("th32ProcessID", ctypes.c_ulong),
        ("th32DefaultHeapID", ctypes.c_void_p),
        ("th32ModuleID", ctypes.c_ulong),
        ("cntThreads", ctypes.c_ulong),
        ("th32ParentProcessID", ctypes.c_ulong),
        ("pcPriClassBase", ctypes.c_long),
        ("dwFlags", ctypes.c_ulong),
        ("szExeFile", ctypes.c_wchar * 260),
    ]


class _ProcessMemoryCounters(ctypes.Structure):
    _fields_ = [
        ("cb", ctypes.c_ulong),
        ("PageFaultCount", ctypes.c_ulong),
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
    kernel32.CreateToolhelp32Snapshot.restype = ctypes.c_void_p
    kernel32.CreateToolhelp32Snapshot.argtypes = [ctypes.c_ulong, ctypes.c_ulong]
    kernel32.Process32FirstW.restype = ctypes.c_long
    kernel32.Process32FirstW.argtypes = [
        ctypes.c_void_p,
        ctypes.POINTER(_ProcessEntry32W),
    ]
    kernel32.Process32NextW.restype = ctypes.c_long
    kernel32.Process32NextW.argtypes = [
        ctypes.c_void_p,
        ctypes.POINTER(_ProcessEntry32W),
    ]
    kernel32.OpenProcess.restype = ctypes.c_void_p
    kernel32.OpenProcess.argtypes = [ctypes.c_ulong, ctypes.c_long, ctypes.c_ulong]
    kernel32.CloseHandle.argtypes = [ctypes.c_void_p]
    psapi.GetProcessMemoryInfo.restype = ctypes.c_long
    psapi.GetProcessMemoryInfo.argtypes = [
        ctypes.c_void_p,
        ctypes.POINTER(_ProcessMemoryCounters),
        ctypes.c_ulong,
    ]
    handle = kernel32.CreateToolhelp32Snapshot(0x2, 0)
    if not handle or handle == ctypes.c_void_p(-1).value:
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
        self.failures = []

    def run(self):
        start = time.monotonic()
        while not self.stop_event.is_set():
            sampled_at = time.monotonic()
            try:
                total, rows = sample_tree_rss(self.root_pid)
                with self.lock:
                    self.samples += 1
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
                "peak_rss_bytes": self.peak_bytes,
                "peak_at_seconds": round(self.peak_at, 3) if self.peak_at is not None else None,
                "peak_processes": self.peak_rows,
                "note": "polling lower bound; short-lived children can be missed; not an instantaneous hard-peak proof",
            }


# ---- 命令执行、日志归档与 IR 语义模拟 ----


def archive_log(tmp_path, receipt_dir, label, stream_name, max_full=262144, preview=2048):
    p = pathlib.Path(tmp_path)
    total = p.stat().st_size
    import hashlib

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


def canonical_lines(text):
    lines = []
    for line in text.splitlines():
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


def canon_bytes(lines):
    return ("\n".join(lines) + "\n").encode("utf-8")


def compute_obf_input_sizes(plain_ir_path):
    text = pathlib.Path(plain_ir_path).read_text(encoding="utf-8")
    plain_bytes = len(text.encode("utf-8"))
    file_bytes = pathlib.Path(plain_ir_path).stat().st_size
    canonical_lines_list = canonical_lines(text)
    canonical_bytes = len(canon_bytes(canonical_lines_list))
    input_lines, startup_lines = isolate_startup_lines(canonical_lines_list)
    input_bytes = len(canon_bytes(input_lines))
    startup_bytes = len(canon_bytes(startup_lines))
    return {
        "plain_ir_file_bytes": file_bytes,
        "plain_ir_text_bytes": plain_bytes,
        "canonical_ir_bytes": canonical_bytes,
        "canonical_ir_matches_plain_bytes": canonical_bytes == plain_bytes,
        "startup_main_bytes": startup_bytes,
        "obf_input_bytes": input_bytes,
        "input_plus_startup_bytes": input_bytes + startup_bytes,
    }


def definitions(text):
    rows = []
    for line in canonical_lines(text):
        if line.startswith("define "):
            name = line.split("@", 1)[1].split("(", 1)[0].strip().strip('"')
            rows.append(name)
    return rows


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
                    ("dwLength", ctypes.c_ulong),
                    ("dwMemoryLoad", ctypes.c_ulong),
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


def tool_env(opt_path, work, plugin_path=None):
    if os.name == "nt":
        system = "C:/Windows"
        return {
            "SystemRoot": system,
            "WINDIR": system,
            "PATH": f"{pathlib.Path(opt_path).parent};{system}/System32",
            "TEMP": str(work),
            "TMP": str(work),
        }
    return {
        "PATH": str(pathlib.Path(opt_path).parent),
        "LANG": "C",
        "HOME": str(work),
        "TMPDIR": str(work),
    }


def summarize_report(report_path, input_text):
    report = json.loads(pathlib.Path(report_path).read_text(encoding="utf-8"))
    required = definitions(input_text)
    functions = report.get("functions", [])
    pass_ids = ["substitution", "bcf", "flattening"]
    summary = {
        "schema": report.get("schema"),
        "schema_version": report.get("schema_version"),
        "functions_total": len(functions),
        "required_functions_total": len(required),
        "passes": {},
        "skipped_entries": [],
        "budget_limited_entries": [],
        "function_rows": [],
    }
    by_id = {pid: {"records": 0, "transformed_functions": [], "transformations_total": 0,
                   "eligible_functions": 0, "insts_before_total": 0, "insts_after_total": 0} for pid in pass_ids}
    seen = {}
    for f in functions:
        if f.get("declaration"):
            continue
        name = f.get("name")
        seen[name] = seen.get(name, 0) + 1
        fn_passes = {}
        for pid in pass_ids:
            entries = [p for p in f.get("passes", []) if p.get("id") == pid]
            if len(entries) != 1:
                fn_passes[pid] = {"missing_or_duplicate": len(entries)}
                continue
            e = entries[0]
            rec = {
                "status": e.get("status"),
                "eligible": e.get("eligible"),
                "eligible_sites": e.get("eligible_sites"),
                "transformations": e.get("transformations"),
                "observation_reason": e.get("observation_reason"),
                "skip_reason": e.get("skip_reason"),
                "budget_limited": e.get("budget_limited"),
                "insts_before": e.get("insts_before"),
                "insts_after": e.get("insts_after"),
            }
            fn_passes[pid] = rec
            agg = by_id[pid]
            agg["records"] += 1
            agg["insts_before_total"] += int(e.get("insts_before") or 0)
            agg["insts_after_total"] += int(e.get("insts_after") or 0)
            if e.get("eligible"):
                agg["eligible_functions"] += 1
            if (e.get("transformations") or 0) > 0:
                agg["transformed_functions"].append(name)
                agg["transformations_total"] += int(e.get("transformations") or 0)
            if e.get("status") == "skipped":
                summary["skipped_entries"].append(
                    {"function": name, "pass": pid, "skip_reason": e.get("skip_reason")}
                )
            if e.get("budget_limited") is True:
                summary["budget_limited_entries"].append(
                    {
                        "function": name,
                        "pass": pid,
                        "transformations": e.get("transformations"),
                        "eligible_sites": e.get("eligible_sites"),
                    }
                )
        summary["function_rows"].append(
            {
                "name": name,
                "insts_before": (f.get("insts") or {}).get("before"),
                "insts_after": (f.get("insts") or {}).get("after"),
                "passes": fn_passes,
            }
        )
    function_skip_reasons = [
        {"function": f.get("name"), "skip_reason": f.get("skip_reason")}
        for f in functions
        if f.get("skip_reason")
    ]
    summary["function_skip_reasons"] = function_skip_reasons
    summary["budget_limited_count"] = len(summary["budget_limited_entries"])
    summary["skipped_count"] = len(summary["skipped_entries"])
    summary["function_skip_count"] = len(function_skip_reasons)
    summary["missing_required"] = [name for name in required if seen.get(name, 0) != 1]
    summary["unexpected_functions"] = [name for name in seen if name not in required]
    for pid in pass_ids:
        agg = by_id[pid]
        agg["transformed_count"] = len(agg["transformed_functions"])
        agg["inst_ratio"] = (
            round(agg["insts_after_total"] / agg["insts_before_total"], 6)
            if agg["insts_before_total"]
            else None
        )
        agg["transformed_functions"] = agg["transformed_functions"]
        summary["passes"][pid] = agg
    summary["clean_for_product"] = (
        not summary["skipped_entries"]
        and not summary["budget_limited_entries"]
        and not summary["function_skip_reasons"]
        and not summary["missing_required"]
        and not summary["unexpected_functions"]
        and all(summary["passes"][pid]["transformed_count"] > 0 for pid in pass_ids)
        and all(summary["passes"][pid]["records"] == len(required) for pid in pass_ids)
    )
    return summary


def run_independent_opt(args, label, plain_ir, case_dir, receipt_dir, tmp_dir, timeout, tools, target_size=True):
    case_dir.mkdir(parents=True, exist_ok=True)
    plain_text = pathlib.Path(plain_ir).read_text(encoding="utf-8")
    can_lines = canonical_lines(plain_text)
    inp_lines, startup_lines = isolate_startup_lines(can_lines)
    input_bytes = canon_bytes(inp_lines)
    startup_bytes = canon_bytes(startup_lines)
    (case_dir / "input.ll").write_bytes(input_bytes)
    (case_dir / "startup.txt").write_bytes(startup_bytes)
    env = tool_env(tools["opt"], case_dir)
    spec = "substitution(loop=1),bcf(prob=100,loop=1),flattening(minBlocks=2)"
    order = "substitution,bcf,flattening"
    default_argv = [tools["opt"], "-passes=default<O0>", "-S", "input.ll", "-o", "optimized.ll"]
    default_run = run_cli(
        f"{label}-default", default_argv, case_dir, env, receipt_dir, tmp_dir, timeout
    )
    plugin_argv = [
        tools["opt"],
        f"-load-pass-plugin={tools['plugin']}",
        "-passes=obfuscation,verify",
        f"-obf-all={spec}",
        f"-obf-pipeline-ordering={order}",
        "-obf-seed=1",
        f"-obf-ir-budget-multiplier={IR_GROWTH_MAX}",
        "-obf-deterministic",
        "-obf-verify",
        "-obf-report-json=report.json",
        "-S",
        "optimized.ll",
        "-o",
        "obfuscated.ll",
    ]
    plugin_run = run_cli(
        f"{label}-plugin", plugin_argv, case_dir, env, receipt_dir, tmp_dir, timeout
    )
    optimized_path = case_dir / "optimized.ll"
    obf_path = case_dir / "obfuscated.ll"
    report_path = case_dir / "report.json"
    raw = obf_path.read_bytes() if obf_path.exists() else b""
    canonical_bytes = canon_bytes(canonical_lines(raw.decode("utf-8", "replace")))
    final_bytes = canonical_bytes + startup_bytes if raw else b""
    result = {
        "scope": "independent opt replay with exact product opt/plugin flags; diagnostic only, not the product CLI",
        "label": label,
        "case_dir": str(case_dir),
        "input": {
            "bytes": len(input_bytes),
            "sha256": digest_bytes(input_bytes),
            "planned_and_diag_match": len(input_bytes)
            == compute_obf_input_sizes(plain_ir)["obf_input_bytes"],
        },
        "startup": {"bytes": len(startup_bytes), "sha256": digest_bytes(startup_bytes)},
        "optimized": {
            "bytes": optimized_path.stat().st_size if optimized_path.exists() else None,
            "sha256": digest_bytes(optimized_path.read_bytes()) if optimized_path.exists() else None,
        },
        "default_opt": default_run,
        "plugin_opt": plugin_run,
        "raw_obfuscated": {
            "bytes": len(raw),
            "sha256": digest_bytes(raw) if raw else None,
            "line_count": raw.count(b"\n"),
            "crlf_count": raw.count(b"\r\n"),
            "lone_lf_count": raw.count(b"\n") - raw.count(b"\r\n"),
        },
        "canonical_obfuscated": {
            "bytes": len(canonical_bytes),
            "sha256": digest_bytes(canonical_bytes) if raw else None,
        },
        "final_ir": {
            "bytes": len(final_bytes),
            "sha256": digest_bytes(final_bytes) if raw else None,
            "over_limit_bytes": (len(final_bytes) - IR_BYTES) if raw else None,
            "limit_ratio": round(len(final_bytes) / IR_BYTES, 8) if raw else None,
            "growth_ratio": round(len(final_bytes) / len(input_bytes), 8) if raw else None,
            "input_times_128": len(input_bytes) * IR_GROWTH_MAX,
            "over_128x": bool(raw) and len(final_bytes) > len(input_bytes) * IR_GROWTH_MAX,
            "over_64mib": bool(raw) and len(final_bytes) > IR_BYTES,
        },
    }
    if plugin_run["exit"] == 0 and report_path.exists():
        result["report"] = summarize_report(
            report_path, input_text=input_bytes.decode("utf-8")
        )
    else:
        result["report"] = None
    raw_bytes = len(raw)
    delta = raw_bytes - len(canonical_bytes)
    startup_len = len(startup_bytes)
    window_width = startup_len - delta
    result["lineending_and_guard_analysis"] = {
        "raw_minus_canonical_bytes": delta if raw else None,
        "crlf_count": raw.count(b"\r\n"),
        "line_count": raw.count(b"\n"),
        "canonical_delta_explanation": (
            "canonical_ir removes '; ModuleID = ...', rewrites source_filename and normalizes line endings; "
            "Windows opt writes CRLF so each line loses one byte"
        ),
        "startup_bytes": startup_len,
        "raw_le_64mib_and_final_over_64mib_window_bytes": window_width,
        "raw_le_64mib_and_final_over_64mib_feasible": window_width > 0,
        "note": (
            "final = raw - raw_minus_canonical + startup; a product run can keep raw<=IR_BYTES "
            "(avoiding the .ll>64MiB guard) and still have final>IR_BYTES only when startup > raw_minus_canonical"
        ),
    }
    assertions = {
        "default_opt_exit_0": default_run["exit"] == 0 and not default_run["timed_out"],
        "plugin_opt_exit_0": plugin_run["exit"] == 0 and not plugin_run["timed_out"],
        "input_matches_plain_analysis": result["input"]["planned_and_diag_match"],
        "input_under_64mib": len(input_bytes) <= IR_BYTES,
        "report_clean_for_product": bool(result["report"] and result["report"]["clean_for_product"]),
    }
    if target_size:
        assertions.update(
            {
                "final_over_64mib": result["final_ir"]["over_64mib"],
                "ratio_le_128": (result["final_ir"]["growth_ratio"] or 0) <= IR_GROWTH_MAX,
                "not_over_128x": not result["final_ir"]["over_128x"],
                "input_in_suggested_range": MIN_INPUT_BYTES
                <= len(input_bytes)
                <= MAX_INPUT_BYTES,
            }
        )
    result["assertions"] = assertions
    result["failed_assertions"] = [k for k, v in assertions.items() if not v]
    result["passed"] = len(result["failed_assertions"]) == 0
    return result


def locate_identity(case_dir):
    cache_root = pathlib.Path(case_dir) / ".xiao-cache" / "xiao.obfuscation.v1"
    hits = sorted(cache_root.glob("*/success.json")) if cache_root.exists() else []
    if not hits:
        return None, str(cache_root)
    record = json.loads(hits[0].read_text(encoding="utf-8"))
    return record, str(hits[0])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for key in ["core", "runtime", "sdk", "manifest", "work", "summary"]:
        parser.add_argument("--" + key, required=True)
    parser.add_argument("--platform-label", required=True, choices=["windows", "wsl"])
    parser.add_argument("--bun", default=None)
    parser.add_argument("--timeout", type=float, default=360.0)
    parser.add_argument("--blocks", type=int, default=22)
    parser.add_argument("--pads", type=int, default=1)
    parser.add_argument("--tweak", type=int, default=6944)
    parser.add_argument("--pad-shape", type=int, default=5)
    parser.add_argument("--pad-name", default="pad0")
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
    diag_case = work / "diag-case"
    obf_case = work / "obf-case"
    cal_plain_case = work / "cal-plain-case"
    cal_obf_case = work / "cal-obf-case"
    for case in [prep_case, plain_case, diag_case, obf_case, cal_plain_case, cal_obf_case]:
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
    generator_path = script_dir / "gen-branchy-xiao.py"
    spec = importlib.util.spec_from_file_location("gen_branchy_xiao_23c", generator_path)
    generator = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(generator)
    source_path = work / "branchy-growth.xiao"
    generated = generator.generate(
        source_path, args.blocks, args.pads, args.tweak, args.pad_shape, args.pad_name
    )
    generated["source"] = file_info(source_path)
    generated["generator_script"] = {
        "path": str(generator_path),
        "sha256": file_info(generator_path)["sha256"],
    }

    summary = {
        "schema": "23c-ir-growth-64m-probe-v1",
        "platform": args.platform_label,
        "scope": "actual Bun xiao build CLI; plain O0 --emit-llvm measurement, independent opt diagnostic, then -O0 -sub -bcf -fla --obf-seed 1 build",
        "completed_at": datetime.now(timezone.utc).isoformat(),
        "host": host_info(),
        "budget_policy": BUDGET_POLICY,
        "ir_limit_bytes": IR_BYTES,
        "growth_max": IR_GROWTH_MAX,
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
            "bun": {
                "path": bun,
                "version": subprocess.run(
                    [bun, "--version"], capture_output=True, text=True, timeout=30
                ).stdout.strip(),
            },
            "cli_entry": main_ts,
            "env_overrides": env_overrides,
        },
        "generator": generated,
    }
    write_json(pathlib.Path(args.summary), summary)
    print(f"[probe] generated {source_path} ({generated['bytes']} bytes)", flush=True)

    # 2. 旧 EXE 哨兵
    sent_source = prep_case / "sentinel.xiao"
    sent_source.write_bytes(b"print(7)\n")
    sent_exe = prep_case / ("sentinel.exe" if os.name == "nt" else "sentinel")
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
        "method": "plain LLVM text measured by actual CLI `-O0 --emit-llvm`; obfuscation input computed with the product's canonical_ir + isolate_startup semantics",
    }
    write_json(pathlib.Path(args.summary), summary)
    print(
        f"[probe] plain IR {plain_ir_info['bytes']} bytes; computed obf input "
        f"{ir_analysis['obf_input_bytes']} bytes; startup {ir_analysis['startup_main_bytes']} bytes",
        flush=True,
    )

    tools = {"opt": role_paths["opt"], "plugin": role_paths["plugin"]}

    # 4. 独立 opt 诊断（主样本）
    diag = run_independent_opt(
        args,
        "diag",
        plain_ir,
        diag_case,
        receipt_dir,
        tmp_dir,
        args.timeout,
        tools,
    )
    write_json(receipt_dir / "diag.json", diag)
    summary["independent_diag"] = diag
    write_json(pathlib.Path(args.summary), summary)
    print(
        f"[probe] diag final={diag['final_ir']['bytes']} bytes ratio={diag['final_ir']['growth_ratio']} "
        f"raw={diag['raw_obfuscated']['bytes']} lines={diag['raw_obfuscated']['line_count']} "
        f"passed={diag['passed']}",
        flush=True,
    )

    # 5. 校准：实际 CLI 成功构建与独立重放摘要逐字节比对
    cal_source = work / "calibration.xiao"
    cal_generated = generator.generate(
        cal_source, blocks=1, pads=0, tweak_chars=1, pad_shape=args.pad_shape, pad_name=args.pad_name
    )
    cal_plain_exe = cal_plain_case / ("cal-plain.exe" if os.name == "nt" else "cal-plain")
    cal_plain_ir = cal_plain_case / "plain.ll"
    cal_plain_build = run_cli(
        "cal-plain",
        cli_prefix
        + [
            "build",
            str(cal_source),
            "-o",
            str(cal_plain_exe),
            "-O0",
            "--emit-llvm",
            str(cal_plain_ir),
            "--json",
        ],
        cal_plain_case,
        env,
        receipt_dir,
        tmp_dir,
        args.timeout,
    )
    calibration = {
        "source": cal_generated,
        "plain_build": cal_plain_build,
        "plain_ir": file_info(cal_plain_ir) if cal_plain_ir.exists() else None,
    }
    cal_diag = None
    if cal_plain_build["exit"] == 0 and cal_plain_ir.exists():
        cal_diag_case = work / "cal-diag-case"
        cal_diag_case.mkdir(parents=True, exist_ok=True)
        cal_diag = run_independent_opt(
            args,
            "cal-diag",
            cal_plain_ir,
            cal_diag_case,
            receipt_dir,
            tmp_dir,
            args.timeout,
            tools,
            target_size=False,
        )
        write_json(receipt_dir / "calibration-diag.json", cal_diag)
        calibration["diag"] = cal_diag
    cal_old = cal_obf_case / ("cal-old.exe" if os.name == "nt" else "cal-old")
    cal_obf_build = run_cli(
        "cal-obf",
        cli_prefix
        + [
            "build",
            str(cal_source),
            "-o",
            str(cal_old),
            "-O0",
            "-sub",
            "-bcf",
            "-fla",
            "--obf-seed",
            "1",
            "--json",
        ],
        cal_obf_case,
        env,
        receipt_dir,
        tmp_dir,
        args.timeout,
    )
    cal_record, cal_record_path = locate_identity(cal_obf_case)
    calibration["obf_build"] = cal_obf_build
    calibration["cache_record_path"] = cal_record_path
    calibration["actual_identity"] = (
        {
            key: (cal_record.get("identity") or {}).get(key)
            for key in [
                "source_ir_sha256",
                "startup_sha256",
                "final_ir_sha256",
                "source_sha256",
                "core_sha256",
            ]
        }
        if cal_record
        else None
    )
    calibration["hashes_match"] = bool(
        cal_diag
        and cal_record
        and calibration["actual_identity"]
        and calibration["actual_identity"]["source_ir_sha256"] == cal_diag["input"]["sha256"]
        and calibration["actual_identity"]["startup_sha256"] == cal_diag["startup"]["sha256"]
        and calibration["actual_identity"]["final_ir_sha256"] == cal_diag["final_ir"]["sha256"]
    )
    calibration["assertions"] = {
        "cal_plain_exit_0": cal_plain_build["exit"] == 0 and not cal_plain_build["timed_out"],
        "cal_diag_clean_pipeline": bool(cal_diag and cal_diag["passed"]),
        "cal_actual_obf_exit_0": cal_obf_build["exit"] == 0 and not cal_obf_build["timed_out"],
        "cal_identity_found": cal_record is not None,
        "cal_hashes_match_product_identity": calibration["hashes_match"],
    }
    calibration["failed_assertions"] = [
        k for k, v in calibration["assertions"].items() if not v
    ]
    calibration["passed"] = len(calibration["failed_assertions"]) == 0
    summary["calibration"] = calibration
    write_json(pathlib.Path(args.summary), summary)
    print(
        f"[probe] calibration actual obf exit={cal_obf_build['exit']} hashes_match={calibration['hashes_match']}",
        flush=True,
    )

    # 6. 旧 EXE + 实际混淆 CLI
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
            "-sub",
            "-bcf",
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
        if row["type"] == "file"
        and pathlib.Path(row["path"]).suffix.lower() in (".ll", ".bc")
    ]
    staging_residue = sorted(
        str(p) for p in obf_case.iterdir() if p.name.startswith(".xiao-obf-")
    )
    common_assertions = {
        "exit_2": obf_build["exit"] == 2,
        "no_timeout": not obf_build["timed_out"],
        "response_type_error": parsed.get("type") == "error",
        "code_obf_007": code == "X11-CLI-OBF-007",
        "not_obf_003": code != "X11-CLI-OBF-003",
        "not_obf_008_zero_changed": not (
            code == "X11-CLI-OBF-008" or stage in ("zero-changed", "unsupported-skip")
        ),
        "stage_not_input_ir_size": stage != "input-ir-size",
        "stage_not_pass_budget_throttled": stage != "pass-budget-throttled",
        "stage_not_upstream_budget_skip": stage != "upstream-budget-skip",
        "plain_under_64mib": not plain_over,
        "input_in_suggested_range": MIN_INPUT_BYTES
        <= ir_analysis["obf_input_bytes"]
        <= MAX_INPUT_BYTES,
        "input_under_64mib": not input_over,
        "old_exe_sha_unchanged": old_info_before["sha256"] == old_info_after["sha256"],
        "old_exe_bytes_unchanged": old_info_before["bytes"] == old_info_after["bytes"],
        "old_exe_runs_same_after": old_run_before == old_run_after,
        "no_new_case_entries": len(new_entries) == 0 and len(removed_entries) == 0,
        "no_new_ir": len(new_ir_files) == 0,
        "no_staging_residue": len(staging_residue) == 0,
        "no_success_cache": cache_before == cache_after and len(cache_after) == 0,
        "diag_final_over_64mib": diag["final_ir"]["over_64mib"],
        "diag_ratio_le_128": (diag["final_ir"]["growth_ratio"] or 0) <= IR_GROWTH_MAX,
        "diag_not_over_128x": not diag["final_ir"]["over_128x"],
        "diag_report_clean": bool(diag["report"] and diag["report"]["clean_for_product"]),
        "calibration_hashes_match": calibration["hashes_match"],
    }
    platform_assertions = {}
    target_triggered = False
    if args.platform_label == "wsl":
        platform_assertions = {
            "stage_ir_growth_or_size": stage == "ir-growth-or-size",
            "final_over_64mib_alone_exceeds_limit": diag["final_ir"]["bytes"] > IR_BYTES,
            "growth_ratio_le_128_excludes_128x_branch": diag["final_ir"]["growth_ratio"]
            <= IR_GROWTH_MAX,
            "raw_obf_at_or_below_limit": diag["raw_obfuscated"]["bytes"] <= IR_BYTES,
            "product_peak_rss_below_1gib": (
                obf_build["rss"]["peak_rss_bytes"] or 0
            )
            < RSS_BYTES,
        }
        target_triggered = all(platform_assertions.values())
    else:
        platform_assertions = {
            "stage_time_or_memory_budget": stage in ("time-or-memory-budget", "memory-budget"),
            "raw_obf_over_64mib_guard": diag["raw_obfuscated"]["bytes"] > IR_BYTES,
            "lineending_window_infeasible": not diag["lineending_and_guard_analysis"][
                "raw_le_64mib_and_final_over_64mib_feasible"
            ],
            "product_peak_rss_below_1gib": (
                obf_build["rss"]["peak_rss_bytes"] or 0
            )
            < RSS_BYTES,
        }
        target_triggered = stage == "ir-growth-or-size"
    assertions = {**common_assertions, **platform_assertions}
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
            "exists_before": cache_before != [] or cache_dir.exists(),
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
        "final_ir_bytes": diag["final_ir"]["bytes"],
        "growth_ratio": diag["final_ir"]["growth_ratio"],
        "final_ir_source": "independent opt replay (exact product flags and calibration-confirmed hashes); product rejection writes no successful identity or IR artifact",
        "final_ir_note": (
            "product reached check_ir_size and rejected final>64MiB with ratio<=128 (size branch)"
            if args.platform_label == "wsl" and stage == "ir-growth-or-size"
            else (
                "product process.rs .ll>64MiB guard preempted output-verify/check_ir_size with time-or-memory-budget; "
                "independent replay measures final>64MiB and ratio<=128, not the product check_ir_size branch"
                if args.platform_label == "windows"
                else "product rejection stage differs from target; see response_summary"
            )
        ),
        "assertions": assertions,
        "platform_assertions": platform_assertions,
        "target_triggered": target_triggered,
    }
    failed = [key for key, ok in assertions.items() if not ok]
    summary["passed"] = len(failed) == 0
    summary["failed_assertions"] = failed
    if args.platform_label == "wsl":
        summary["verdict"] = (
            "rejected_ir_growth_or_size_final_over_64mib_ratio_le_128"
            if summary["passed"] and target_triggered
            else "assertion_failed"
        )
    else:
        summary["verdict"] = (
            "rejected_time_or_memory_budget_preempted_by_ll_size_guard"
            if summary["passed"] and stage in ("time-or-memory-budget", "memory-budget")
            else ("unexpected_stage" if summary["passed"] else "assertion_failed")
        )
    write_json(pathlib.Path(args.summary), summary)
    print(
        f"[probe] obf exit={obf_build['exit']} code={code} stage={stage} "
        f"wall={obf_build['wall_seconds']}s peak_rss={obf_build['rss']['peak_rss_bytes']} "
        f"passed={summary['passed']} verdict={summary['verdict']}",
        flush=True,
    )
    if failed:
        print("[probe] FAILED: " + ", ".join(failed), file=sys.stderr)
        sys.exit(1)


if __name__ == "__main__":
    main()
