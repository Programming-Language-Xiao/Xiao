#!/usr/bin/env python3
"""Record SHA-256/size of temporary work files, check for leftover tool
processes, then remove the temporary work root. Keeps archived receipts intact."""
import argparse
import ctypes
import hashlib
import json
import os
import platform
import shutil
import signal
import time
from pathlib import Path

IS_WIN = os.name == "nt"
P = Path
TOOL_WIN = {"opt.exe", "clang.exe", "clang-23.exe", "lld-link.exe", "ld.lld.exe", "llvm-as.exe", "llc.exe", "xiao-core.exe"}
TOOL_LINUX = {"opt", "clang", "clang-23", "ld.lld", "llvm-as", "llc", "xiao-core"}


def sha_file(path):
    h = hashlib.sha256()
    with P(path).open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


if IS_WIN:
    from ctypes import wintypes

    class PROCESSENTRY32W(ctypes.Structure):
        _fields_ = [
            ("dwSize", wintypes.DWORD),
            ("cntUsage", wintypes.DWORD),
            ("th32ProcessID", wintypes.DWORD),
            ("th32DefaultHeapID", ctypes.c_void_p),
            ("th32ModuleID", wintypes.DWORD),
            ("cntThreads", wintypes.DWORD),
            ("th32ParentProcessID", wintypes.DWORD),
            ("pcPriClassBase", wintypes.LONG),
            ("dwFlags", wintypes.DWORD),
            ("szExeFile", wintypes.WCHAR * 260),
        ]

    k32 = ctypes.WinDLL("kernel32", use_last_error=True)
    k32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    k32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    k32.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
    k32.Process32FirstW.restype = wintypes.BOOL
    k32.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
    k32.Process32NextW.restype = wintypes.BOOL
    k32.CloseHandle.argtypes = [wintypes.HANDLE]


def tool_processes(work_root):
    if IS_WIN:
        rows = []
        snap = k32.CreateToolhelp32Snapshot(0x2, 0)
        if snap not in (None, 0, ctypes.c_void_p(-1).value):
            try:
                entry = PROCESSENTRY32W()
                entry.dwSize = ctypes.sizeof(PROCESSENTRY32W)
                ok = k32.Process32FirstW(snap, ctypes.byref(entry))
                while ok:
                    if entry.szExeFile.lower() in TOOL_WIN:
                        rows.append({"pid": int(entry.th32ProcessID), "ppid": int(entry.th32ParentProcessID), "name": entry.szExeFile})
                    ok = k32.Process32NextW(snap, ctypes.byref(entry))
            finally:
                k32.CloseHandle(snap)
        return rows
    rows = []
    marker = str(P(work_root).resolve())
    for entry in os.scandir("/proc"):
        if not entry.name.isdigit():
            continue
        pid = int(entry.name)
        try:
            stat = P(f"/proc/{pid}/stat").read_text()
            name = stat[stat.find("(") + 1:stat.rfind(")")]
            if name not in TOOL_LINUX:
                continue
            cwd = os.readlink(f"/proc/{pid}/cwd")
            cmd = P(f"/proc/{pid}/cmdline").read_bytes().replace(b"\0", b" ").decode("utf-8", "replace")
            if marker in cwd or marker in cmd:
                rows.append({"pid": pid, "name": name, "cwd": cwd, "cmdline": cmd[:200]})
        except Exception:
            continue
    return rows


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--platform", choices=["windows", "linux"], required=True)
    parser.add_argument("--work-root", required=True)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    root = P(args.work_root).resolve()
    orphans_before = tool_processes(root) if root.exists() else []
    killed = []
    if not IS_WIN:
        for proc in orphans_before:
            try:
                os.kill(proc["pid"], signal.SIGKILL)
                killed.append(proc)
            except ProcessLookupError:
                pass
        if orphans_before:
            time.sleep(0.2)
    orphans_after = tool_processes(root) if root.exists() else []
    files = []
    total = 0
    if root.is_dir():
        for path in sorted(root.rglob("*")):
            if path.is_file():
                size = path.stat().st_size
                total += size
                files.append({"path": path.relative_to(root).as_posix(), "size": size, "sha256": sha_file(path)})
        shutil.rmtree(root)
    record = {
        "platform": args.platform,
        "work_root": str(root),
        "host": platform.platform(),
        "removed_at_local": time.strftime("%Y-%m-%dT%H:%M:%S%z"),
        "removed_files": files,
        "removed_file_count": len(files),
        "removed_bytes": total,
        "orphan_tool_processes_before": orphans_before,
        "orphan_tool_processes_killed_by_cleanup": killed,
        "orphan_tool_processes_after": orphans_after,
        "work_root_removed": not root.exists(),
        "note": "Temporary build/cache/EXE snapshots removed; archived logs, summaries and identity files retained in receipt; stale .xiao-obf-* staging is listed per case and removed here.",
        "release_authorized": False,
        "r4_closed": False,
    }
    out = P(args.out)
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(record, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    print(json.dumps({k: record[k] for k in ("platform", "removed_file_count", "removed_bytes", "work_root_removed", "orphan_tool_processes_before", "orphan_tool_processes_after")}, ensure_ascii=False))


if __name__ == "__main__":
    main()
