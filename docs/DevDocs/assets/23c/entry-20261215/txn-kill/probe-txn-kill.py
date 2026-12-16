#!/usr/bin/env python3
"""23C-TXN-KILL: actual Bun CLI process-tree kill and recovery probe.

Only process-tree SIGKILL/TerminateProcess/taskkill interruption and recovery are
measured. This is not a power-loss, filesystem-journal or hardware test.
"""
import argparse
import ctypes
import hashlib
import json
import os
import platform
import shutil
import signal
import subprocess
import sys
import time
from pathlib import Path

IS_WIN = os.name == "nt"
P = Path
GOLDEN = b"0\n0\n1\n1\n"
MAGIC = b"XIAO-OBF-V1\0"
DOMAIN = "xiao.obfuscation.v1"
BUDGET = "23c-128x-64MiB-300s-1GiB-v1"
SOURCE = (
    "def choose(bool flag) -> int\n"
    "    if flag\n"
    "        return 1\n"
    "    return 0\n"
    "\n"
    "value = 0\n"
    "while value < 4\n"
    "    print(choose(value > 1))\n"
    "    value = value + 1\n"
)
TOOL_WIN = {"opt.exe", "clang.exe", "clang-23.exe", "lld-link.exe", "ld.lld.exe", "llvm-as.exe", "llc.exe"}
TOOL_LINUX = {"opt", "clang", "clang-23", "ld.lld", "llvm-as", "llc"}
CORE_WIN = "xiao-core.exe"
CORE_LINUX = "xiao-core"


def sha_bytes(data):
    return hashlib.sha256(data).hexdigest()


def sha_file(path):
    path = P(path)
    if not path.is_file():
        return None
    h = hashlib.sha256()
    with path.open("rb") as handle:
        for block in iter(lambda: handle.read(1 << 20), b""):
            h.update(block)
    return h.hexdigest()


def sha_file_or_error(path):
    try:
        return sha_file(path), None
    except Exception as exc:
        return None, repr(exc)[:200]


def write_json(path, value):
    path = P(path)
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def read_json(path):
    return json.loads(P(path).read_text(encoding="utf-8"))


def local_decode(data):
    for enc in ("mbcs", "utf-8", "gbk"):
        try:
            return data.decode(enc)
        except Exception:
            pass
    return data.decode("utf-8", "replace")


# --- Windows process / kill helpers -------------------------------------------------
if IS_WIN:
    from ctypes import wintypes

    TH32CS_SNAPPROCESS = 0x00000002
    PROCESS_TERMINATE = 0x0001
    INVALID_HANDLE = ctypes.c_void_p(-1).value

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

    kernel32 = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel32.CreateToolhelp32Snapshot.argtypes = [wintypes.DWORD, wintypes.DWORD]
    kernel32.CreateToolhelp32Snapshot.restype = wintypes.HANDLE
    kernel32.Process32FirstW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
    kernel32.Process32FirstW.restype = wintypes.BOOL
    kernel32.Process32NextW.argtypes = [wintypes.HANDLE, ctypes.POINTER(PROCESSENTRY32W)]
    kernel32.Process32NextW.restype = wintypes.BOOL
    kernel32.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
    kernel32.OpenProcess.restype = wintypes.HANDLE
    kernel32.TerminateProcess.argtypes = [wintypes.HANDLE, wintypes.UINT]
    kernel32.TerminateProcess.restype = wintypes.BOOL
    kernel32.CloseHandle.argtypes = [wintypes.HANDLE]
    kernel32.CloseHandle.restype = wintypes.BOOL


def win_procs():
    entries = []
    snap = kernel32.CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0)
    if snap in (None, 0, INVALID_HANDLE):
        return entries
    try:
        entry = PROCESSENTRY32W()
        entry.dwSize = ctypes.sizeof(PROCESSENTRY32W)
        ok = kernel32.Process32FirstW(snap, ctypes.byref(entry))
        while ok:
            entries.append({
                "pid": int(entry.th32ProcessID),
                "ppid": int(entry.th32ParentProcessID),
                "name": entry.szExeFile,
            })
            ok = kernel32.Process32NextW(snap, ctypes.byref(entry))
    finally:
        kernel32.CloseHandle(snap)
    return entries


def win_descendants(root_pid, procs=None):
    procs = procs if procs is not None else win_procs()
    children = {}
    for proc in procs:
        children.setdefault(proc["ppid"], []).append(proc)
    out = []
    stack = list(children.get(root_pid, []))
    seen = set()
    while stack:
        proc = stack.pop()
        if proc["pid"] in seen:
            continue
        seen.add(proc["pid"])
        out.append(proc)
        stack.extend(children.get(proc["pid"], []))
    return out


def win_terminate_pid(pid):
    handle = kernel32.OpenProcess(PROCESS_TERMINATE, False, int(pid))
    if not handle:
        return False
    try:
        return bool(kernel32.TerminateProcess(handle, 137))
    finally:
        kernel32.CloseHandle(handle)


# --- Linux process / kill helpers ---------------------------------------------------
def linux_procs(detail=False):
    rows = []
    for entry in os.scandir("/proc"):
        if not entry.name.isdigit():
            continue
        pid = int(entry.name)
        try:
            stat = P(f"/proc/{pid}/stat").read_text()
            lp = stat.find("(")
            rp = stat.rfind(")")
            comm = stat[lp + 1:rp]
            fields = stat[rp + 2:].split()
            row = {
                "pid": pid,
                "ppid": int(fields[1]),
                "pgrp": int(fields[2]),
                "state": fields[0],
                "name": comm,
            }
            if detail:
                try:
                    row["cmdline"] = P(f"/proc/{pid}/cmdline").read_bytes().replace(b"\0", b" ").decode("utf-8", "replace").strip()[:300]
                except Exception:
                    row["cmdline"] = ""
                try:
                    row["cwd"] = os.readlink(f"/proc/{pid}/cwd")
                except Exception:
                    row["cwd"] = ""
            rows.append(row)
        except Exception:
            continue
    return rows


def linux_descendants(root_pid, procs=None):
    procs = procs if procs is not None else linux_procs()
    children = {}
    for proc in procs:
        children.setdefault(proc["ppid"], []).append(proc)
    out = []
    stack = list(children.get(root_pid, []))
    seen = set()
    while stack:
        proc = stack.pop()
        if proc["pid"] in seen:
            continue
        seen.add(proc["pid"])
        out.append(proc)
        stack.extend(children.get(proc["pid"], []))
    return out


# --- shared helpers -----------------------------------------------------------------
def embedded_identity(path):
    data = P(path).read_bytes()
    count = data.count(MAGIC)
    info = {"ok": False, "magic_count": count, "size": len(data)}
    if count != 1:
        info["reason"] = "magic_count"
        return info
    at = data.index(MAGIC) + len(MAGIC)
    if len(data) < at + 8:
        info["reason"] = "length-truncated"
        return info
    length = int.from_bytes(data[at:at + 8], "little")
    start = at + 8
    end = start + length
    if end + 64 > len(data):
        info["reason"] = "payload-truncated"
        return info
    payload = data[start:end]
    digest = sha_bytes(payload)
    if data[end:end + 64] != digest.encode():
        info["reason"] = "payload-digest"
        return info
    try:
        identity = json.loads(payload)
    except Exception as exc:
        info["reason"] = f"payload-json:{exc}"
        return info
    if identity.get("domain") != DOMAIN:
        info["reason"] = "domain"
        return info
    info.update(ok=True, payload=payload, sha256=digest, identity=identity)
    return info


def identity_summary(identity):
    passes = []
    for entry in identity.get("report", {}).get("passes", []):
        passes.append({
            "pass": entry.get("pass"),
            "changed_functions": len(entry.get("changed_functions", [])),
            "function_records": len(entry.get("functions", [])),
        })
    return {
        "domain": identity.get("domain"),
        "pipeline": identity.get("pipeline"),
        "parameters_version": identity.get("parameters_version"),
        "config": identity.get("config"),
        "codegen": identity.get("codegen"),
        "core_sha256": identity.get("core_sha256"),
        "source_sha256": identity.get("source_sha256"),
        "final_ir_sha256": identity.get("final_ir_sha256"),
        "budget_policy": identity.get("budget_policy"),
        "target": identity.get("target"),
        "optimization": identity.get("optimization"),
        "report_passes": passes,
    }


def validate_identity(emb, materials):
    if not emb.get("ok"):
        return {"valid": False, "reason": emb.get("reason")}
    identity = emb["identity"]
    checks = {
        "domain": identity.get("domain") == DOMAIN,
        "config": identity.get("config") == {"schema_version": 1, "passes": ["fla"], "seed": "1"},
        "core_sha256": identity.get("core_sha256") == materials["core_sha256"],
        "source_sha256": identity.get("source_sha256") == materials["source_sha256"],
        "budget_policy": identity.get("budget_policy") == BUDGET,
        "final_ir": bool(identity.get("final_ir_sha256")),
        "fla_changed": any(p.get("pass") == "fla" and p.get("changed_functions") for p in identity.get("report", {}).get("passes", [])),
        "runtime_sha_bound": materials["runtime_sha256"] in json.dumps(identity.get("runtime_link_inputs", {})),
        "payload_digest": emb["sha256"] == sha_bytes(emb["payload"]),
    }
    return {"valid": all(checks.values()), "checks": checks}


def summarize_response(stdout):
    result = {"stdout_bytes": len(stdout), "stdout_sha256": sha_bytes(stdout)}
    try:
        parsed = json.loads(stdout)
    except Exception as exc:
        result["json_error"] = str(exc)[:200]
        return result
    result["type"] = parsed.get("type")
    result["exit_code"] = parsed.get("exit_code")
    result["exit_name"] = parsed.get("exit_name")
    err = parsed.get("error") if isinstance(parsed.get("error"), dict) else None
    if err:
        result["error"] = {
            "code": err.get("code"),
            "phase": err.get("phase"),
            "message_id": err.get("message_id"),
            "details": err.get("details"),
        }
    elif parsed.get("code"):
        result["error"] = {
            "code": parsed.get("code"),
            "phase": parsed.get("phase"),
            "message": str(parsed.get("message", ""))[:300],
            "details": parsed.get("details"),
        }
    value = parsed.get("value")
    if isinstance(value, dict) and value.get("kind") == "obfuscation" and isinstance(value.get("value"), str):
        try:
            result["obfuscation"] = json.loads(value["value"])
        except Exception:
            pass
    return result


def parse_state(case_dir, out_name, hash_output=False):
    case_dir = P(case_dir)
    out = case_dir / out_name
    out_info = {"exists": out.is_file()}
    if out_info["exists"]:
        st = out.stat()
        out_info.update(size=st.st_size, mtime_ns=st.st_mtime_ns)
        if hash_output:
            out_info["sha256"] = sha_file(out)
    staging = []
    try:
        entries = sorted(case_dir.iterdir(), key=lambda p: p.name)
    except Exception:
        entries = []
    for entry in entries:
        if not entry.is_dir() or not entry.name.startswith(".xiao-obf-"):
            continue
        files = []
        for root, _dirs, names in os.walk(entry):
            for name in sorted(names):
                path = P(root) / name
                rel = path.relative_to(entry).as_posix()
                try:
                    files.append({"path": rel, "size": path.stat().st_size})
                except Exception:
                    files.append({"path": rel, "size": None})
        staging.append({"name": entry.name, "files": sorted(files, key=lambda f: f["path"])})
    cache_root = case_dir / ".xiao-cache" / DOMAIN
    cache = []
    if cache_root.is_dir():
        for keydir in sorted(cache_root.iterdir(), key=lambda p: p.name):
            if not keydir.is_dir():
                continue
            files = []
            for root, _dirs, names in os.walk(keydir):
                for name in sorted(names):
                    path = P(root) / name
                    rel = path.relative_to(keydir).as_posix()
                    try:
                        files.append({"path": rel, "size": path.stat().st_size})
                    except Exception:
                        files.append({"path": rel, "size": None})
            cache.append({"key": keydir.name, "files": sorted(files, key=lambda f: f["path"])})
    return {"output": out_info, "staging": staging, "cache": cache, "cache_root_exists": cache_root.exists()}


def state_signature(state):
    out = state["output"]
    return (
        out.get("exists"), out.get("size"), out.get("mtime_ns"),
        tuple((s["name"], tuple((f["path"], f["size"]) for f in s["files"])) for s in state["staging"]),
        tuple((c["key"], tuple((f["path"], f["size"]) for f in c["files"])) for c in state["cache"]),
        state["cache_root_exists"],
    )


def state_brief(state):
    return {
        "output": state["output"],
        "staging": state["staging"],
        "cache": state["cache"],
        "cache_root_exists": state["cache_root_exists"],
    }


def make_env(ctx, case_dir):
    env = os.environ.copy()
    env.update({
        "XIAO_CORE_PATH": str(ctx.core.resolve()),
        "XIAO_RUNTIME_LIBRARY": str(ctx.runtime.resolve()),
        "XIAO_HOME": str((case_dir / "home").resolve()),
        "NO_COLOR": "1",
        "CARGO_BUILD_JOBS": "2",
    })
    for role, key in [("clang", "XIAO_CLANG"), ("llvm-as", "XIAO_LLVM_AS"), ("llc", "XIAO_LLC"), ("opt", "XIAO_OPT")]:
        env[key] = next(f["path"] for f in ctx.manifest["files"] if f["role"] == role)
    return env


def cli_argv(ctx, source, output, obf):
    argv = [str(ctx.bun), str(ctx.repo / "cli/ts/src/main.ts"), "build", str(source), "-o", str(output), "-O0", "--json"]
    if obf:
        argv += ["-fla", "--obf-seed", "1"]
    return argv


def run_build(ctx, case_dir, source, output, obf, log_prefix, timeout=420):
    argv = cli_argv(ctx, source, output, obf)
    env = make_env(ctx, case_dir)
    start = time.perf_counter()
    proc = subprocess.run(argv, cwd=case_dir, env=env, capture_output=True, timeout=timeout)
    seconds = time.perf_counter() - start
    P(str(log_prefix) + ".stdout.log").write_bytes(proc.stdout)
    P(str(log_prefix) + ".stderr.log").write_bytes(proc.stderr)
    parsed = summarize_response(proc.stdout)
    return {
        "argv": argv,
        "exit": proc.returncode,
        "seconds": round(seconds, 3),
        "response": parsed,
        "stdout_log": P(str(log_prefix) + ".stdout.log").name,
        "stderr_log": P(str(log_prefix) + ".stderr.log").name,
        "stderr_size": len(proc.stderr),
    }


def run_exe(path, timeout=30):
    start = time.perf_counter()
    proc = subprocess.run([str(path)], capture_output=True, timeout=timeout)
    return {
        "exit": proc.returncode,
        "stdout_hex": proc.stdout.hex(),
        "stderr_hex": proc.stderr.hex(),
        "seconds": round(time.perf_counter() - start, 3),
    }


def desc_procs(ctx, root_pid):
    if root_pid is None:
        return []
    if IS_WIN:
        procs = win_procs()
        return win_descendants(root_pid, procs)
    procs = linux_procs()
    return linux_descendants(root_pid, procs)


def role_of(name):
    low = name.lower()
    if low in ("xiao-core", "xiao-core.exe"):
        return "core"
    if low in TOOL_WIN or low in TOOL_LINUX:
        return "tool"
    if low in ("bun", "bun.exe"):
        return "bun"
    return "other"


def proc_brief(proc):
    out = {"pid": proc["pid"], "ppid": proc["ppid"], "name": proc["name"], "role": role_of(proc["name"])}
    if "pgrp" in proc:
        out["pgrp"] = proc["pgrp"]
    if "state" in proc:
        out["state"] = proc["state"]
    if "cmdline" in proc and proc["cmdline"]:
        out["cmdline"] = proc["cmdline"]
    if "cwd" in proc and proc["cwd"]:
        out["cwd"] = proc["cwd"]
    return out


def tool_live(procs):
    return [p for p in procs if role_of(p["name"]) == "tool" and p.get("state") != "Z"]


def base_materials(ctx):
    manifest = ctx.manifest
    roles = {f["role"]: f for f in manifest["files"]}
    materials = {
        "repo_head": ctx.head,
        "core_path": str(ctx.core),
        "core_sha256": sha_file(ctx.core),
        "runtime_path": str(ctx.runtime),
        "runtime_sha256": sha_file(ctx.runtime),
        "manifest_path": str(ctx.manifest_path),
        "manifest_sha256": sha_file(ctx.manifest_path),
        "sdk": str(ctx.sdk),
        "bun_path": str(ctx.bun),
        "plugin_path": roles["plugin"]["path"],
        "plugin_sha256": sha_file(roles["plugin"]["path"]),
        "opt_sha256": sha_file(roles["opt"]["path"]),
        "clang_sha256": sha_file(roles["clang"]["path"]),
        "source_sha256": sha_bytes(SOURCE.encode()),
        "source": SOURCE,
        "passes": ["fla"],
        "seed": "1",
        "optimization": 0,
        "kit_budget_policy": BUDGET,
        "target": "host",
        "host": {
            "python": sys.version.split()[0],
            "platform": platform.platform(),
            "os_name": os.name,
        },
    }
    bun_ver = subprocess.run([str(ctx.bun), "--version"], capture_output=True, text=True, timeout=30)
    materials["bun_version"] = bun_ver.stdout.strip()
    materials["bun_version_exit"] = bun_ver.returncode
    manifest_files = [f["role"] for f in manifest["files"]]
    materials["manifest_roles"] = manifest_files
    return materials


# --- kill implementations -----------------------------------------------------------
def kill_taskkill_tree(root_pid):
    start = time.perf_counter()
    argv = ["taskkill", "/F", "/T", "/PID", str(root_pid)]
    proc = subprocess.run(argv, capture_output=True, timeout=30)
    return {
        "method": "taskkill /F /T",
        "argv": argv,
        "exit": proc.returncode,
        "seconds": round(time.perf_counter() - start, 4),
        "stdout": local_decode(proc.stdout)[:800],
        "stderr": local_decode(proc.stderr)[:400],
    }


def kill_terminate_tree_win(root_pid, pre_procs):
    start = time.perf_counter()
    targets = []
    seen = set()
    for proc in pre_procs:
        if proc["pid"] in seen:
            continue
        seen.add(proc["pid"])
        targets.append(proc)
    if root_pid not in seen:
        targets.insert(0, {"pid": root_pid, "ppid": None, "name": "bun"})
    results = []
    for proc in targets:
        ok = win_terminate_pid(proc["pid"])
        results.append({"pid": proc["pid"], "name": proc["name"], "terminated": ok})
    deadline = time.perf_counter() + 1.0
    survivors = []
    while time.perf_counter() < deadline:
        current = {p["pid"] for p in win_procs()}
        survivors = [p for p in targets if p["pid"] in current]
        if not survivors:
            break
        for proc in survivors:
            win_terminate_pid(proc["pid"])
        time.sleep(0.002)
    return {
        "method": "ctypes TerminateProcess on root + enumerated descendants (equivalent to taskkill /F /T)",
        "targets": results,
        "survivors": [p["pid"] for p in survivors],
        "seconds": round(time.perf_counter() - start, 4),
    }


def kill_taskkill_pid(pid):
    start = time.perf_counter()
    argv = ["taskkill", "/F", "/PID", str(pid)]
    proc = subprocess.run(argv, capture_output=True, timeout=30)
    return {
        "method": "taskkill /F /PID (no /T; tests product Job KILL_ON_JOB_CLOSE)",
        "argv": argv,
        "exit": proc.returncode,
        "seconds": round(time.perf_counter() - start, 4),
        "stdout": local_decode(proc.stdout)[:800],
        "stderr": local_decode(proc.stderr)[:400],
    }


def kill_single_terminate_win(pid):
    start = time.perf_counter()
    ok = win_terminate_pid(pid)
    return {
        "method": "ctypes TerminateProcess on xiao-core.exe PID only (no /T; equivalent to taskkill /F /PID; tests product Job KILL_ON_JOB_CLOSE)",
        "pid": pid,
        "terminated": ok,
        "seconds": round(time.perf_counter() - start, 4),
    }


def kill_linux_tree(root_pid, pre_procs):
    start = time.perf_counter()
    targets = []
    seen = set()
    for proc in pre_procs:
        if proc["pid"] in seen:
            continue
        seen.add(proc["pid"])
        targets.append(proc)
    if root_pid not in seen:
        targets.insert(0, {"pid": root_pid, "ppid": None, "name": "bun"})
    killed = []
    for proc in targets:
        try:
            os.kill(proc["pid"], signal.SIGKILL)
            killed.append({"pid": proc["pid"], "name": proc["name"], "pgrp": proc.get("pgrp"), "signal": "SIGKILL"})
        except ProcessLookupError:
            killed.append({"pid": proc["pid"], "name": proc["name"], "pgrp": proc.get("pgrp"), "signal": "absent"})
    deadline = time.perf_counter() + 1.0
    survivors = []
    while time.perf_counter() < deadline:
        current = {p["pid"]: p for p in linux_procs() if p["state"] != "Z"}
        survivors = [p for p in targets if p["pid"] in current]
        if not survivors:
            break
        for proc in survivors:
            try:
                os.kill(proc["pid"], signal.SIGKILL)
            except ProcessLookupError:
                pass
        time.sleep(0.01)
    return {
        "method": "SIGKILL to enumerated process-tree pids (root + descendants)",
        "targets": killed,
        "survivors": [p["pid"] for p in survivors],
        "seconds": round(time.perf_counter() - start, 4),
    }


def kill_linux_pg(root_pid, pre_procs):
    start = time.perf_counter()
    try:
        pgid = os.getpgid(root_pid)
    except ProcessLookupError:
        pgid = root_pid
    delivered = False
    error = None
    try:
        os.killpg(pgid, signal.SIGKILL)
        delivered = True
    except ProcessLookupError as exc:
        error = str(exc)
    return {
        "method": "os.killpg(SIGKILL) on Bun process group (Linux has no parent-death Job)",
        "pgid": pgid,
        "delivered": delivered,
        "error": error,
        "seconds": round(time.perf_counter() - start, 4),
    }


# --- probe context ------------------------------------------------------------------
class Ctx:
    pass


def scan_snapshot(ctx, case_dir, out_name, root_pid, hash_output=True):
    state = parse_state(case_dir, out_name, hash_output=hash_output)
    procs_raw = desc_procs(ctx, root_pid) if root_pid else []
    procs = [proc_brief(p) for p in procs_raw]
    return state, procs


def collect_orphans(ctx, case_dir, recorded_pre, tool_baseline):
    if IS_WIN:
        procs = win_procs()
        alive = {p["pid"]: p for p in procs}
        orphans = []
        seen = set()
        for pre in recorded_pre:
            if pre["pid"] in alive:
                alive_proc = alive[pre["pid"]]
                if alive_proc["name"].lower() == pre["name"].lower():
                    orphans.append({"pid": pre["pid"], "name": pre["name"], "role": role_of(pre["name"]), "source": "pre-kill-descendant"})
                    seen.add(pre["pid"])
        for pid, proc in alive.items():
            if pid in seen or pid in tool_baseline:
                continue
            if proc["name"].lower() in TOOL_WIN:
                orphans.append({"pid": pid, "ppid": proc["ppid"], "name": proc["name"], "role": "tool", "source": "new-tool-process"})
        return orphans
    procs = linux_procs(detail=True)
    alive = {p["pid"]: p for p in procs if p["state"] != "Z"}
    work_marker = str(P(case_dir).resolve())
    orphans = []
    seen = set()
    for pre in recorded_pre:
        if pre["pid"] in alive:
            proc = alive[pre["pid"]]
            if proc["name"] == pre["name"]:
                item = proc_brief(proc)
                item["source"] = "pre-kill-descendant"
                orphans.append(item)
                seen.add(pre["pid"])
    for pid, proc in alive.items():
        if pid in seen:
            continue
        low = proc["name"].lower()
        if (low in TOOL_LINUX or low == CORE_LINUX) and (work_marker in proc.get("cwd", "") or work_marker in proc.get("cmdline", "")):
            item = proc_brief(proc)
            item["source"] = "tool-cwd-in-case"
            orphans.append(item)
    return orphans


def cleanup_orphans(ctx, case_dir, orphans, tool_baseline):
    actions = []
    for orphan in orphans:
        pid = orphan["pid"]
        if IS_WIN:
            res = win_terminate_pid(pid)
            fallback = None
            if res:
                pass
            else:
                proc = subprocess.run(["taskkill", "/F", "/T", "/PID", str(pid)], capture_output=True, timeout=20)
                fallback = {"argv": proc.args, "exit": proc.returncode, "stdout": local_decode(proc.stdout)[:300], "stderr": local_decode(proc.stderr)[:200]}
            actions.append({"pid": pid, "name": orphan.get("name"), "terminated_process": res, "taskkill_fallback": fallback})
        else:
            try:
                os.kill(pid, signal.SIGKILL)
                actions.append({"pid": pid, "name": orphan.get("name"), "signal": "SIGKILL"})
            except ProcessLookupError:
                actions.append({"pid": pid, "name": orphan.get("name"), "signal": "absent"})
    time.sleep(0.15)
    remaining = collect_orphans(ctx, case_dir, [], tool_baseline)
    return actions, remaining


def record_staging_files(case_dir, state):
    rows = []
    for staging in state["staging"]:
        base = P(case_dir) / staging["name"]
        files = []
        subdirs = []
        for root, dirs, names in os.walk(base):
            for name in sorted(dirs):
                subdirs.append((P(root) / name).relative_to(base).as_posix())
        for item in staging["files"]:
            path = base / item["path"]
            files.append({"path": item["path"], "size": item["size"], "sha256": sha_file(path)})
        rows.append({"dir": staging["name"], "subdirs": sorted(subdirs), "files": files})
    return rows


def classify_cache(case_dir, key, expected_new_sha, expected_identity):
    keydir = P(case_dir) / ".xiao-cache" / DOMAIN / key
    result = {"key": key, "key_dir_exists": keydir.is_dir()}
    if not keydir.is_dir():
        return result
    artifact = keydir / "artifact"
    success = keydir / "success.json"
    result["artifact_exists"] = artifact.is_file()
    result["artifact_size"] = artifact.stat().st_size if artifact.exists() else None
    art_sha, art_err = sha_file_or_error(artifact)
    result["artifact_sha256"] = art_sha
    if art_err:
        result["artifact_read_error"] = art_err
    result["success_exists"] = success.is_file()
    result["success_size"] = success.stat().st_size if success.exists() else None
    succ_sha, succ_err = sha_file_or_error(success)
    result["success_sha256"] = succ_sha
    if succ_err:
        result["success_read_error"] = succ_err
    identity_ok = False
    identity_sha = None
    if success.is_file():
        try:
            rec = read_json(success)
            result["record"] = {
                "domain": rec.get("domain"),
                "key": rec.get("key"),
                "exe_sha256": rec.get("exe_sha256"),
                "success": rec.get("success"),
                "map_sha256": rec.get("map_sha256"),
                "identity_domain": (rec.get("identity") or {}).get("domain") if isinstance(rec.get("identity"), dict) else None,
            }
            if isinstance(rec.get("identity"), dict) and expected_identity is not None:
                identity_ok = rec["identity"] == expected_identity
                compact = json.dumps(rec["identity"], separators=(",", ":"), ensure_ascii=False).encode()
                identity_sha = sha_bytes(compact)
                result["identity_compact_sha256"] = identity_sha
                result["identity_matches_reference"] = identity_ok
                result["identity_compact_equals_key"] = identity_sha == key
        except Exception as exc:
            result["record_error"] = str(exc)[:200]
    result["complete_valid"] = (
        result.get("artifact_exists") and result.get("artifact_sha256") == expected_new_sha
        and isinstance(result.get("record"), dict) and result["record"].get("success") is True
        and result["record"].get("domain") == DOMAIN and result["record"].get("key") == key
        and result["record"].get("exe_sha256") == expected_new_sha
        and identity_ok
    )
    result["identity_path"] = str((P(case_dir) / ".xiao-cache" / DOMAIN / key / "success.json"))
    return result


def read_log_bytes(path):
    path = P(path)
    return path.read_bytes() if path.is_file() else b""


def write_progress(ctx, message):
    line = f"[{time.strftime('%H:%M:%S')}] {message}"
    print(line, flush=True)
    if ctx.log_path:
        with ctx.log_path.open("a", encoding="utf-8") as handle:
            handle.write(line + "\n")


# --- reference builds ---------------------------------------------------------------
def reference_plain(ctx):
    case_dir = ctx.work / "reference-plain"
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    source = case_dir / "control.xiao"
    source.write_text(SOURCE, encoding="utf-8", newline="\n")
    out = case_dir / "out.exe"
    build = run_build(ctx, case_dir, source, out, False, ctx.receipt / "reference-plain", timeout=420)
    assert build["exit"] == 0, build
    assert build["response"].get("exit_code") == 0, build["response"]
    assert out.is_file(), "plain executable missing"
    run = run_exe(out)
    assert run["exit"] == 0 and run["stdout_hex"] == GOLDEN.hex() and run["stderr_hex"] == "", run
    emb = embedded_identity(out)
    assert emb.get("magic_count") == 0, "old plain EXE unexpectedly carries obfuscation identity"
    cache_root = case_dir / ".xiao-cache"
    data = out.read_bytes()
    record = {
        "work_dir": str(case_dir),
        "exe_sha256": sha_bytes(data),
        "exe_size": len(data),
        "run": run,
        "has_obfuscation_magic": emb.get("magic_count", None),
        "cache_dir_exists": cache_root.exists(),
        "build": build,
    }
    P(str(ctx.receipt / "reference-plain.run.stdout.log")).write_bytes(bytes.fromhex(run["stdout_hex"]))
    P(str(ctx.receipt / "reference-plain.run.stderr.log")).write_bytes(bytes.fromhex(run["stderr_hex"]))
    return record, data


def validate_reference_cache(ctx, case_dir, out, key, emb):
    cache_root = case_dir / ".xiao-cache" / DOMAIN
    assert cache_root.is_dir(), "reference cache root missing"
    keydir = cache_root / key
    assert keydir.is_dir(), f"cache key {key} missing"
    artifact = keydir / "artifact"
    success = keydir / "success.json"
    assert artifact.is_file() and success.is_file(), "reference cache files missing"
    artifact_sha = sha_file(artifact)
    out_sha = sha_file(out)
    assert artifact_sha == out_sha, (artifact_sha, out_sha)
    rec = read_json(success)
    assert rec.get("success") is True and rec.get("domain") == DOMAIN and rec.get("key") == key, rec
    assert rec.get("exe_sha256") == out_sha, (rec.get("exe_sha256"), out_sha)
    # identity equality: embedded payload must equal the record identity serialization
    embedded_identity_obj = emb["identity"]
    record_identity = rec.get("identity")
    assert record_identity == embedded_identity_obj, "cache record identity differs from embedded identity"
    compact_identity = json.dumps(record_identity, separators=(",", ":"), ensure_ascii=False).encode()
    return {
        "key": key,
        "artifact_sha256": artifact_sha,
        "success_json_size": success.stat().st_size,
        "success_json_sha256": sha_file(success),
        "record_identity_keys": sorted(record_identity.keys()) if isinstance(record_identity, dict) else None,
        "record_identity_compact_sha256": sha_bytes(compact_identity),
        "record_identity_compact_equals_key": sha_bytes(compact_identity) == key,
        "embedded_payload_sha256": emb["sha256"],
    }


def reference_obf(ctx):
    case_dir = ctx.work / "reference-obf"
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    source = case_dir / "control.xiao"
    source.write_text(SOURCE, encoding="utf-8", newline="\n")
    out = case_dir / "out.exe"
    first = run_build(ctx, case_dir, source, out, True, ctx.receipt / "reference-obf-miss", timeout=420)
    assert first["exit"] == 0 and first["response"].get("exit_code") == 0, first
    obf = first["response"].get("obfuscation", {})
    assert obf.get("cache_hit") is False and obf.get("published") is True, obf
    assert out.is_file(), "reference obf executable missing"
    out_sha = sha_file(out)
    emb = embedded_identity(out)
    assert emb.get("ok"), emb
    ident_sha = emb["sha256"]
    assert obf.get("identity_sha256") == ident_sha, (obf.get("identity_sha256"), ident_sha)
    ctx.ref_identity_obj = emb["identity"]
    ctx.ref_identity_payload = emb["payload"]
    val = validate_identity(emb, ctx.materials)
    assert val["valid"], val
    (ctx.receipt / "reference-obf.identity.json").write_bytes(emb["payload"])
    run = run_exe(out)
    assert run["exit"] == 0 and run["stdout_hex"] == GOLDEN.hex() and run["stderr_hex"] == "", run
    P(str(ctx.receipt / "reference-obf.run.stdout.log")).write_bytes(bytes.fromhex(run["stdout_hex"]))
    cache_root = case_dir / ".xiao-cache" / DOMAIN
    keys = sorted(p.name for p in cache_root.iterdir() if p.is_dir()) if cache_root.is_dir() else []
    assert keys == [ident_sha], (keys, ident_sha)
    key = ident_sha
    cache_info = validate_reference_cache(ctx, case_dir, out, key, emb)
    repeat = run_build(ctx, case_dir, source, out, True, ctx.receipt / "reference-obf-hit", timeout=420)
    assert repeat["exit"] == 0 and repeat["response"].get("exit_code") == 0, repeat
    obf2 = repeat["response"].get("obfuscation", {})
    assert obf2.get("cache_hit") is True and obf2.get("published") is True, obf2
    assert obf2.get("identity_sha256") == ident_sha, obf2
    assert sha_file(out) == out_sha, "repeat cache-hit output changed"
    run2 = run_exe(out)
    assert run2["exit"] == 0 and run2["stdout_hex"] == GOLDEN.hex() and run2["stderr_hex"] == "", run2
    record = {
        "work_dir": str(case_dir),
        "exe_sha256": out_sha,
        "exe_size": out.stat().st_size,
        "identity_sha256": ident_sha,
        "identity_summary": identity_summary(emb["identity"]),
        "identity_validation": val,
        "cache_key": key,
        "cache": cache_info,
        "miss": first,
        "hit": repeat,
        "run": run,
        "run_repeat": run2,
        "identity_file": "reference-obf.identity.json",
    }
    return record


# --- kill case runner ---------------------------------------------------------------
TIGHT_TRIGGERS = {"output_changed", "cache_entry_or_output", "cache_key_published"}


def kill_method_for(ctx, case_name, kill_style):
    if IS_WIN:
        if kill_style == "fast":
            return "win-terminate-tree"
        if kill_style == "job_parent":
            return "win-taskkill-pid"
        return "win-taskkill-tree"
    if kill_style == "pgkill_orphan":
        return "linux-killpg"
    return "linux-sigkill-tree"


def perform_kill(ctx, style, root_pid, pre_procs, core_pid=None, tight=False):
    if IS_WIN:
        if style == "job_parent":
            if core_pid is None:
                return {"method": "job_parent-missing-core", "error": "no xiao-core descendant found"}
            return kill_single_terminate_win(core_pid)
        if style == "fast":
            return kill_terminate_tree_win(root_pid, pre_procs)
        return kill_taskkill_tree(root_pid)
    if style == "pgkill_orphan" or tight:
        return kill_linux_pg(root_pid, pre_procs)
    return kill_linux_tree(root_pid, pre_procs)


def run_kill_case(ctx, name, trigger, kill_style, planned):
    case_dir = ctx.work / "cases" / name
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    source = case_dir / "control.xiao"
    source.write_text(SOURCE, encoding="utf-8", newline="\n")
    out_name = "out.exe"
    out = case_dir / out_name
    out.write_bytes(ctx.old_exe_bytes)
    if not IS_WIN:
        out.chmod(0o755)
    old_sig = (out.stat().st_size, out.stat().st_mtime_ns)
    env = make_env(ctx, case_dir)
    argv = cli_argv(ctx, source, out, True)
    if IS_WIN:
        tool_baseline = {p["pid"] for p in win_procs() if p["name"].lower() in TOOL_WIN}
        core_name = CORE_WIN
    else:
        tool_baseline = set()
        core_name = CORE_LINUX
    write_progress(ctx, f"case {name}: start trigger={trigger} style={kill_style}")
    proc = subprocess.Popen(argv, cwd=case_dir, env=env, stdout=subprocess.PIPE, stderr=subprocess.PIPE,
                            start_new_session=not IS_WIN)
    t0 = time.perf_counter()
    timeline = []
    last_sig_key = None
    last_proc_t = -1.0
    procs_now = []
    matched_since = None
    trigger_meta = {}
    trigger_fired = False
    pre_kill_full = None
    pre_kill_quick = None
    timed_out = False
    tight_phase = False
    staging_path = None
    pre_predict = None
    tight_pre_procs = None
    immediate_pre_procs = None
    raw_now = []

    def add_timeline(elapsed, state, procs, note=None):
        entry = {"t": round(elapsed, 3), "state": state_brief(state), "descendants": procs}
        if note:
            entry["note"] = note
        timeline.append(entry)

    while True:
        elapsed = time.perf_counter() - t0
        if trigger in TIGHT_TRIGGERS and tight_phase:
            break
        state = parse_state(case_dir, out_name, hash_output=False)
        sig_key = state_signature(state)
        if sig_key != last_sig_key:
            state_hash = parse_state(case_dir, out_name, hash_output=True)
            if proc.poll() is None:
                procs_now = [proc_brief(p) for p in desc_procs(ctx, proc.pid)]
            add_timeline(elapsed, state_hash, procs_now)
            last_sig_key = sig_key
            if state["staging"]:
                staging_path = case_dir / state["staging"][0]["name"]
            matched_since = None
        if trigger in ("pre_staging", "staging_opt_live", "staging_obf_opt", "staging_early", "staging_embedded", "staged_artifact", "output_changed", "cache_entry_or_output", "cache_key_published"):
            if elapsed - last_proc_t >= 0.005 and proc.poll() is None:
                procs_now = [proc_brief(p) for p in desc_procs(ctx, proc.pid)]
                last_proc_t = elapsed
        if trigger == "pre_staging":
            core_alive = any(p["role"] == "core" for p in procs_now)
            cond = core_alive and not state["staging"] and not state["cache"] and state["output"].get("size") == old_sig[0] and state["output"].get("mtime_ns") == old_sig[1] and elapsed >= 0.2
            meta = {"core_alive": core_alive, "descendants": [p for p in procs_now if p["role"] in ("core", "bun", "tool")]}
        elif trigger == "staging_early":
            files = {f["path"]: f["size"] for f in (state["staging"][0]["files"] if state["staging"] else [])}
            artifact_like = any(k.startswith("artifact") for k in files)
            cond = bool(state["staging"]) and files.get("input.ll", 0) > 0 and "optimized.ll" not in files and not artifact_like and state["output"].get("size") == old_sig[0] and state["output"].get("mtime_ns") == old_sig[1]
            meta = {"files": files, "descendants": [p for p in procs_now if p["role"] in ("core", "tool")]}
        elif trigger == "staging_opt_live":
            has_stage = bool(state["staging"]) and not any(f["path"].startswith("artifact") for f in state["staging"][0]["files"])
            raw_now = desc_procs(ctx, proc.pid) if (has_stage and proc.poll() is None) else []
            tools = tool_live(raw_now)
            cond = has_stage and bool(tools)
            meta = {"live_tools": [proc_brief(p) for p in tools]}
        elif trigger == "staging_obf_opt":
            files = {f["path"]: f["size"] for f in (state["staging"][0]["files"] if state["staging"] else [])}
            artifact_like = any(k.startswith("artifact") for k in files)
            obf_phase = bool(state["staging"]) and files.get("optimized.ll", 0) > 0 and (files.get("obfuscated.ll", 0) == 0) and not artifact_like
            tools = tool_live(desc_procs(ctx, proc.pid) if proc.poll() is None else []) if obf_phase else []
            if obf_phase and matched_since is None:
                matched_since = elapsed
            cond = obf_phase and (bool(tools) or (matched_since is not None and elapsed - matched_since >= 0.5))
            meta = {"files": files, "live_tools": [proc_brief(p) for p in tools], "matched_wait": round(elapsed - matched_since, 3) if matched_since is not None else None}
        elif trigger == "staging_embedded":
            files = {f["path"]: f["size"] for f in (state["staging"][0]["files"] if state["staging"] else [])}
            artifact_like = any(k.startswith("artifact") for k in files)
            cond = bool(state["staging"]) and files.get("embedded.ll", 0) > 0 and not artifact_like and state["output"].get("size") == old_sig[0] and state["output"].get("mtime_ns") == old_sig[1]
            meta = {"files": files, "descendants": [p for p in procs_now if p["role"] in ("core", "tool")]}
        elif trigger == "staged_artifact":
            artifact_name = "artifact.exe" if IS_WIN else "artifact"
            files = {f["path"]: f["size"] for f in (state["staging"][0]["files"] if state["staging"] else [])}
            cond_now = bool(state["staging"]) and files.get(artifact_name, 0) > 0 and state["output"].get("size") == old_sig[0] and state["output"].get("mtime_ns") == old_sig[1]
            if cond_now and matched_since is None:
                matched_since = elapsed
            cond = cond_now and matched_since is not None and elapsed - matched_since >= 0.15
            meta = {"files": files, "artifact_name": artifact_name, "staged_for": round(elapsed - matched_since, 3) if matched_since is not None else None}
        elif trigger in TIGHT_TRIGGERS:
            artifact_name = "artifact.exe" if IS_WIN else "artifact"
            files = {f["path"]: f["size"] for f in (state["staging"][0]["files"] if state["staging"] else [])}
            if state["staging"]:
                staging_path = case_dir / state["staging"][0]["name"]
            cond = files.get(artifact_name, 0) > 0
            meta = {"files": files, "phase": "wait-for-staged-artifact"}
        else:
            cond = False
            meta = {}

        if cond:
            if trigger in TIGHT_TRIGGERS:
                tight_phase = True
                break
            if trigger == "staging_opt_live":
                # Kill immediately while the tool is live; capture state without rehashing.
                immediate_pre_procs = raw_now
                procs_brief = [proc_brief(p) for p in raw_now]
                pre_predict = {"t": round(elapsed, 3), "trigger_meta": meta, "state": state_brief(state), "procs": procs_brief}
                add_timeline(elapsed, state, procs_brief, note="trigger")
                trigger_meta = meta
                trigger_fired = True
                break
            # capture full pre-kill snapshot
            pre_kill_full = parse_state(case_dir, out_name, hash_output=True)
            if IS_WIN:
                raw = win_descendants(proc.pid, win_procs())
            else:
                raw = linux_descendants(proc.pid, linux_procs(detail=True))
            pre_kill_full["procs"] = [proc_brief(p) for p in raw]
            if trigger == "staged_artifact":
                artifact_name = "artifact.exe" if IS_WIN else "artifact"
                staged_file = case_dir / pre_kill_full["staging"][0]["name"] / artifact_name
                emb = embedded_identity(staged_file)
                info = {"exists": staged_file.is_file(), "size": staged_file.stat().st_size if staged_file.exists() else None,
                        "sha256": sha_file(staged_file), "matches_expected_new": sha_file(staged_file) == ctx.ref_new_sha,
                        "identity_valid": validate_identity(emb, ctx.materials)["valid"] if emb.get("ok") else False,
                        "identity_reason": emb.get("reason")}
                pre_kill_full["staged_artifact"] = info
            trigger_meta = meta
            trigger_fired = True
            pre_predict = {"t": round(elapsed, 3), "trigger_meta": meta, "state": state_brief(pre_kill_full), "procs": pre_kill_full["procs"]}
            if pre_kill_full.get("staged_artifact"):
                pre_predict["staged_artifact"] = pre_kill_full["staged_artifact"]
            add_timeline(elapsed, pre_kill_full, pre_kill_full["procs"], note="trigger")
            break
        if proc.poll() is not None:
            final_state = parse_state(case_dir, out_name, hash_output=True)
            add_timeline(elapsed, final_state, [], note="process-exited-before-trigger")
            trigger_meta = {
                "process_exited_before_trigger": True,
                "trigger": trigger,
                "last_known": meta,
            }
            break
        if elapsed > 180:
            timed_out = True
            add_timeline(elapsed, state, procs_now, note="poll-timeout")
            break
        if trigger in TIGHT_TRIGGERS and elapsed > 150:
            break
        time.sleep(0.002)

    # Phase B: tight publish-window polling after staged artifact exists.
    if trigger in TIGHT_TRIGGERS and tight_phase and not trigger_fired:
        # cache/staging paths
        cache_keydir = case_dir / ".xiao-cache" / DOMAIN / ctx.ref_cache_key
        cache_success = cache_keydir / "success.json"
        if staging_path is None:
            for entry in case_dir.iterdir():
                if entry.name.startswith(".xiao-obf-") and entry.is_dir():
                    staging_path = entry
                    break
        # Snapshot descendants once in the pre-publish window: no new tool children
        # are spawned after the final artifact exists, so the trigger path can avoid
        # an extra Toolhelp scan before termination.
        tight_phase_desc = desc_procs(ctx, proc.pid) if proc.poll() is None else []
        pre_kill_quick = {}
        while True:
            elapsed = time.perf_counter() - t0
            out_stat = out.stat() if out.is_file() else None
            sig = (out_stat.st_size, out_stat.st_mtime_ns) if out_stat else None
            changed = sig != old_sig
            cache_key_exists = cache_keydir.is_dir()
            cache_entry_exists = bool(staging_path and (staging_path / "cache-entry").is_dir())
            if trigger == "output_changed":
                cond = changed
                observed = "output-changed"
            elif trigger == "cache_entry_or_output":
                cond = cache_entry_exists or cache_key_exists
                observed = "cache-key" if cache_key_exists else ("cache-entry" if cache_entry_exists else "none")
            elif trigger == "cache_key_published":
                cond = cache_key_exists
                observed = "cache-key"
            else:
                cond = False
                observed = ""
            if cond:
                pre_kill_quick = {
                    "t": round(elapsed, 6),
                    "observed": observed,
                    "output_stat": {"size": out_stat.st_size, "mtime_ns": out_stat.st_mtime_ns} if out_stat else None,
                    "output_changed_from_old": changed,
                    "cache_key_exists": cache_key_exists,
                    "cache_entry_exists": cache_entry_exists,
                    "cache_success_exists": cache_success.is_file(),
                }
                # For Windows, reuse the pre-publish descendant snapshot for tree
                # termination/orphan accounting. On Linux the tight kill uses killpg
                # (bun+xiao-core share the group; opt/clang are already gone post-publish)
                # and any stray tool is caught by cwd scan.
                if IS_WIN:
                    tight_pre_procs = tight_phase_desc
                    pre_kill_quick["descendants"] = [proc_brief(p) for p in tight_pre_procs]
                else:
                    tight_pre_procs = []
                    pre_kill_quick["descendants"] = []
                trigger_fired = True
                break
            if proc.poll() is not None:
                pre_kill_quick = {
                    "t": round(elapsed, 6),
                    "process_exited_before_trigger": True,
                    "observed": observed,
                    "output_changed_from_old": changed,
                    "cache_key_exists": cache_key_exists,
                    "cache_entry_exists": cache_entry_exists,
                    "cache_success_exists": cache_success.is_file(),
                }
                break
            if elapsed > 180:
                timed_out = True
                break
            # tight spin; give the GIL/OS a cheap yield every loop
            if (int(elapsed * 100000) & 7) == 0:
                time.sleep(0)

    if trigger in TIGHT_TRIGGERS and not trigger_fired and not pre_kill_quick:
        pre_kill_quick = {"t": round(time.perf_counter() - t0, 6), "no_trigger": True}
    if trigger_fired and trigger in TIGHT_TRIGGERS:
        trigger_meta = {
            "tight_trigger": trigger,
            "observed": pre_kill_quick.get("observed") if pre_kill_quick else None,
            "pre_kill_quick": pre_kill_quick,
        }
        if pre_kill_quick:
            pre_kill_quick["t_kill_planned"] = round(time.perf_counter() - t0, 6)

    # Capture pre-kill raw process list for orphan accounting before killing.
    baseline = tool_baseline
    tight_run = trigger in TIGHT_TRIGGERS
    if tight_run and tight_pre_procs is not None:
        pre_procs = tight_pre_procs
        core_procs = [p for p in pre_procs if p["name"].lower() == core_name] if IS_WIN else [p for p in pre_procs if p["name"] == core_name]
    elif immediate_pre_procs is not None:
        pre_procs = immediate_pre_procs
        core_procs = [p for p in pre_procs if p["name"].lower() == core_name] if IS_WIN else [p for p in pre_procs if p["name"] == core_name]
    elif IS_WIN:
        pre_procs = win_descendants(proc.pid, win_procs()) if proc.poll() is None else []
        core_procs = [p for p in pre_procs if p["name"].lower() == core_name]
    else:
        pre_procs = linux_descendants(proc.pid, linux_procs(detail=True)) if proc.poll() is None else []
        core_procs = [p for p in pre_procs if p["name"] == core_name]
    core_pid = core_procs[0]["pid"] if core_procs else None

    kill_performed = False
    kill_record = None
    root_exit = None
    killed_stdout = b""
    killed_stderr = b""
    orphan_sample_timeline = []
    kill_error = None
    kill_elapsed = round(time.perf_counter() - t0, 3)
    if proc.poll() is None and not timed_out:
        style = kill_style
        kill_record = perform_kill(ctx, style, proc.pid, pre_procs, core_pid=core_pid, tight=tight_run)
        if IS_WIN:
            if style == "job_parent":
                kill_performed = bool(kill_record.get("terminated"))
            elif style == "fast":
                kill_performed = any(t.get("terminated") for t in kill_record.get("targets", []))
            else:
                kill_performed = kill_record.get("exit") == 0
        else:
            if style == "pgkill_orphan" or tight_run:
                kill_performed = bool(kill_record.get("delivered"))
            else:
                kill_performed = any(t.get("signal") == "SIGKILL" for t in kill_record.get("targets", []))
        # Job/process-group observation for dedicated platform cases.
        if kill_style == "job_parent":
            job_start = time.perf_counter()
            for delay in (0.0, 0.001, 0.02, 0.05, 0.2, 0.6):
                while time.perf_counter() - job_start < delay:
                    time.sleep(0.002)
                current = {p["pid"]: p for p in win_procs()}
                alive_list = [{"pid": p["pid"], "name": p["name"], "role": role_of(p["name"])} for p in pre_procs if p["pid"] in current]
                alive_tools = [p for p in alive_list if p["role"] in ("tool", "core")]
                orphan_sample_timeline.append({"after_sec": delay, "alive_descendants": alive_list, "alive_tools_or_core": alive_tools, "bun_alive": proc.poll() is None})
        elif kill_style == "pgkill_orphan" and not IS_WIN:
            pg_start = time.perf_counter()
            for delay in (0.0, 0.001, 0.02, 0.05, 0.2, 0.6):
                while time.perf_counter() - pg_start < delay:
                    time.sleep(0.002)
                alive_now = linux_procs(detail=True)
                alive_map = {p["pid"]: p for p in alive_now if p["state"] != "Z"}
                alive_children = [proc_brief(alive_map[p["pid"]]) for p in pre_procs if p["pid"] in alive_map]
                alive_tools = [p for p in alive_children if p.get("role") in ("tool", "core")]
                orphan_sample_timeline.append({"after_sec": delay, "alive_descendants": alive_children, "alive_tools_or_core": alive_tools, "bun_alive": proc.poll() is None})
        try:
            root_exit = proc.wait(timeout=12)
        except subprocess.TimeoutExpired:
            # Escalate: kill the root plus any remaining descendants.
            kill_error = "root process still alive after kill; escalating"
            if IS_WIN:
                kill_taskkill_tree(proc.pid)
            else:
                current = desc_procs(ctx, proc.pid)
                for item in current:
                    try:
                        os.kill(item["pid"], signal.SIGKILL)
                    except ProcessLookupError:
                        pass
                try:
                    os.kill(proc.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
            try:
                root_exit = proc.wait(timeout=5)
            except subprocess.TimeoutExpired:
                root_exit = None
        try:
            killed_stdout, killed_stderr = proc.communicate(timeout=8)
        except subprocess.TimeoutExpired:
            proc.kill()
            killed_stdout, killed_stderr = proc.communicate(timeout=5)
    elif proc.poll() is not None:
        killed_stdout, killed_stderr = proc.communicate(timeout=8)
        root_exit = proc.returncode
    else:
        # timed out waiting for trigger; kill tree to not leak build
        if IS_WIN:
            kill_record = kill_taskkill_tree(proc.pid)
        else:
            kill_record = kill_linux_tree(proc.pid, desc_procs(ctx, proc.pid))
        kill_performed = True
        try:
            root_exit = proc.wait(timeout=10)
        except subprocess.TimeoutExpired:
            root_exit = None
        killed_stdout, killed_stderr = proc.communicate(timeout=5)

    P(str(ctx.receipt / f"case-{name}.killed.stdout.log")).write_bytes(killed_stdout)
    P(str(ctx.receipt / f"case-{name}.killed.stderr.log")).write_bytes(killed_stderr)
    killed_response = summarize_response(killed_stdout)

    # Settle, then inspect survivors/orphans.
    time.sleep(0.25)
    orphans = collect_orphans(ctx, case_dir, pre_procs, baseline)
    # New tool processes that existed only because of our build; exclude baseline pids.
    cleanup_actions, remaining = cleanup_orphans(ctx, case_dir, orphans, baseline)
    if remaining:
        # Second pass cleanup for any stubborn survivors.
        extra_actions, remaining = cleanup_orphans(ctx, case_dir, remaining, baseline)
        cleanup_actions += extra_actions
    post_orphan_snapshot = collect_orphans(ctx, case_dir, [], baseline)

    output_exists = out.is_file()
    output_sha = sha_file(out) if output_exists else None
    output_size = out.stat().st_size if output_exists else None
    output_equals_old = output_sha == ctx.old_sha
    output_equals_new = output_sha == ctx.ref_new_sha
    half_written = output_exists and not output_equals_old and not output_equals_new
    # Some post-publish cases may produce complete new output; classify.
    state_after = parse_state(case_dir, out_name, hash_output=True)
    emb_post = embedded_identity(out) if output_exists else {"ok": False, "reason": "missing"}
    if output_equals_old:
        identity_val = {"valid": None, "reason": "old plain EXE has no embedded identity (expected)"}
    elif output_exists:
        identity_val = validate_identity(emb_post, ctx.materials)
    else:
        identity_val = {"valid": False, "reason": "missing"}
    if emb_post.get("ok"):
        (ctx.receipt / f"case-{name}.post-kill.identity.json").write_bytes(emb_post["payload"])
    cache_after_kill = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
    staging_files = record_staging_files(case_dir, state_after)

    # Execute old/new output after kill.
    old_run = None
    new_run = None
    if output_equals_old:
        old_run = run_exe(out)
        assert old_run["exit"] == 0 and old_run["stdout_hex"] == GOLDEN.hex() and old_run["stderr_hex"] == "", old_run
    elif output_exists:
        new_run = run_exe(out)
        assert new_run["exit"] == 0 and new_run["stdout_hex"] == GOLDEN.hex() and new_run["stderr_hex"] == "", new_run

    # Preserve post-kill output snapshot for later independent verification.
    snapshots_dir = ctx.work / "snapshots"
    snapshots_dir.mkdir(parents=True, exist_ok=True)
    snapshot_path = snapshots_dir / f"{name}.exe"
    if output_exists:
        shutil.copy2(out, snapshot_path)
    snapshot_sha = sha_file(snapshot_path) if snapshot_path.is_file() else None
    assert snapshot_sha == output_sha, (snapshot_sha, output_sha)

    # Classify actual phase from observed files.
    new_complete = output_exists and output_equals_new and identity_val.get("valid") is True and emb_post.get("sha256") == ctx.ref_identity_sha
    if not output_exists or output_equals_old:
        if cache_after_kill.get("complete_valid"):
            actual_phase = "pre-publish (unexpected complete cache)"
        elif state_after["staging"]:
            files = {f["path"]: f["size"] for s in state_after["staging"] for f in s["files"]}
            final_artifact = "artifact.exe" if IS_WIN else "artifact"
            if files.get(final_artifact, 0) > 0:
                actual_phase = "pre-publish-final-artifact-staged"
            elif any(k.startswith("artifact") for k in files):
                actual_phase = "pre-publish-link-in-progress"
            elif files.get("embedded.ll", 0) > 0:
                actual_phase = "pre-publish-staging-embedded"
            elif files.get("optimized.ll", 0) > 0 and files.get("obfuscated.ll", 0) == 0:
                actual_phase = "pre-publish-staging-obf-opt"
            elif files.get("input.ll", 0) > 0:
                actual_phase = "pre-publish-staging-early"
            else:
                actual_phase = "pre-publish-staging-other"
        else:
            actual_phase = "pre-publish-pre-staging"
    else:
        pending_entry = any(
            p == "cache-entry" or p.startswith("cache-entry/")
            for s in state_after["staging"] for f in s["files"] for p in [f["path"]]
        ) or any((case_dir / s["name"] / "cache-entry").exists() for s in state_after["staging"])
        if cache_after_kill.get("complete_valid"):
            actual_phase = "post-cache-commit"
        elif pending_entry:
            actual_phase = "post-publish-cache-staging"
        elif cache_after_kill.get("key_dir_exists"):
            actual_phase = "post-publish-cache-partial"
        else:
            actual_phase = "post-publish-pre-cache"

    # Hard assertions about transaction invariants.
    assert not half_written, f"{name}: output is neither old nor expected new complete EXE (half-written/unknown)"
    if output_equals_old:
        assert not cache_after_kill.get("complete_valid"), f"{name}: old EXE preserved but success cache committed"
        assert not cache_after_kill.get("key_dir_exists"), f"{name}: old EXE preserved but cache key directory exists"
        assert emb_post.get("magic_count", 0) == 0, f"{name}: old EXE unexpectedly contains obfuscation magic"
    else:
        assert output_equals_new and new_complete, f"{name}: new EXE missing/incomplete identity={identity_val}"
        if not cache_after_kill.get("complete_valid"):
            assert not cache_after_kill.get("key_dir_exists"), f"{name}: incomplete cache key dir visible"
    if kill_performed:
        assert root_exit is not None or kill_error, f"{name}: root process not reaped after kill"

    # Recovery build.
    write_progress(ctx, f"case {name}: killed={kill_performed} phase={actual_phase} output={'old' if output_equals_old else ('new' if output_equals_new else 'half/missing')} orphans_observed={len(orphans)}")
    recovery = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.recovery", timeout=420)
    assert recovery["exit"] == 0, recovery
    assert recovery["response"].get("exit_code") == 0, recovery["response"]
    rec_obf = recovery["response"].get("obfuscation", {})
    rec_sha = sha_file(out)
    rec_emb = embedded_identity(out)
    assert rec_sha == ctx.ref_new_sha, (rec_sha, ctx.ref_new_sha)
    assert rec_emb.get("ok"), rec_emb
    assert rec_emb["sha256"] == ctx.ref_identity_sha, (rec_emb["sha256"], ctx.ref_identity_sha)
    rec_val = validate_identity(rec_emb, ctx.materials)
    assert rec_val["valid"], rec_val
    rec_run = run_exe(out)
    assert rec_run["exit"] == 0 and rec_run["stdout_hex"] == GOLDEN.hex() and rec_run["stderr_hex"] == "", rec_run
    (ctx.receipt / f"case-{name}.recovery.identity.json").write_bytes(rec_emb["payload"])
    expected_hit = cache_after_kill.get("complete_valid", False)
    assert rec_obf.get("cache_hit") is expected_hit, (rec_obf, expected_hit)
    assert rec_obf.get("identity_sha256") == ctx.ref_identity_sha, rec_obf

    # If recovery was a miss, repeat must be a cache hit with identical bytes.
    repeat = None
    repeat_run = None
    if not expected_hit:
        repeat = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.repeat", timeout=420)
        assert repeat["exit"] == 0, repeat
        assert repeat["response"].get("exit_code") == 0, repeat["response"]
        repeat_obf = repeat["response"].get("obfuscation", {})
        assert repeat_obf.get("cache_hit") is True, repeat_obf
        assert repeat_obf.get("identity_sha256") == ctx.ref_identity_sha, repeat_obf
        assert sha_file(out) == ctx.ref_new_sha, "repeat output changed"
        repeat_run = run_exe(out)
        assert repeat_run["exit"] == 0 and repeat_run["stdout_hex"] == GOLDEN.hex() and repeat_run["stderr_hex"] == "", repeat_run
    cache_after_recovery = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
    assert cache_after_recovery.get("complete_valid"), cache_after_recovery

    # Verify stale staging was not consumed/altered by recovery (if present before recovery).
    stale_after = record_staging_files(case_dir, parse_state(case_dir, out_name, hash_output=False))
    stale_before_map = {item["dir"]: item for item in staging_files}
    stale_unchanged = []
    stale_note = None
    if staging_files:
        # New staging from recovery should have been dropped; any remaining should match the stale snapshot.
        for item in stale_after:
            before = stale_before_map.get(item["dir"])
            if before is None:
                stale_note = f"new staging survived recovery: {item['dir']}"
            else:
                stale_unchanged.append({"dir": item["dir"], "unchanged": before["files"] == item["files"] and before.get("subdirs") == item.get("subdirs")})
        for before in staging_files:
            if not any(a["dir"] == before["dir"] for a in stale_after):
                stale_unchanged.append({"dir": before["dir"], "unchanged": False, "note": "disappeared"})
    else:
        stale_note = "no stale staging before recovery"

    timeline_file = f"case-{name}.timeline.json"
    write_json(ctx.receipt / timeline_file, {
        "case": name,
        "trigger": trigger,
        "planned_target": planned,
        "entries": timeline,
        "pre_kill": pre_predict if pre_predict is not None else pre_kill_quick,
        "pre_kill_quick": pre_kill_quick,
    })

    case_record = {
        "case": name,
        "kind": "kill",
        "status": "success",
        "planned_target": planned,
        "trigger": trigger,
        "kill_style": kill_style,
        "kill_method": kill_record.get("method") if kill_record else None,
        "kill_performed": kill_performed,
        "process_exited_before_kill": bool(not kill_performed and proc.returncode is not None),
        "trigger_meta": trigger_meta,
        "actual_phase": actual_phase,
        "timeline_file": timeline_file,
        "kill_observed": {
            "elapsed_sec": kill_elapsed,
            "pre_kill": pre_predict if pre_predict is not None else pre_kill_quick,
            "kill_command": kill_record,
            "root_exit": root_exit,
            "killed_stdout_log": f"case-{name}.killed.stdout.log",
            "killed_stderr_log": f"case-{name}.killed.stderr.log",
            "killed_stdout_sha256": sha_bytes(killed_stdout),
            "killed_stderr_sha256": sha_bytes(killed_stderr),
            "killed_response": killed_response,
        },
        "post_kill": {
            "output_exists": output_exists,
            "output_sha256": output_sha,
            "output_size": output_size,
            "output_equals_old_plain": output_equals_old,
            "output_equals_expected_new": output_equals_new,
            "half_written_or_unknown_exe": half_written,
            "old_exe_run": old_run,
            "new_exe_run": new_run,
            "identity_valid": identity_val.get("valid"),
            "identity_validation": identity_val,
            "identity_sha256": emb_post.get("sha256") if emb_post.get("ok") else None,
            "identity_summary": identity_summary(emb_post["identity"]) if emb_post.get("ok") else None,
            "identity_file": f"case-{name}.post-kill.identity.json" if emb_post.get("ok") else None,
            "snapshot_path": str(snapshot_path),
            "snapshot_sha256": snapshot_sha,
            "staging": staging_files,
            "cache": cache_after_kill,
            "orphan_processes_observed": orphans,
            "orphan_sample_timeline": orphan_sample_timeline,
            "orphan_cleanup_actions": cleanup_actions,
            "orphan_remaining_after_cleanup": remaining,
            "orphan_post_cleanup_snapshot": post_orphan_snapshot,
        },
        "recovery": {
            "build": recovery,
            "cache_hit": rec_obf.get("cache_hit"),
            "exe_sha256": rec_sha,
            "matches_reference_new": rec_sha == ctx.ref_new_sha,
            "identity_sha256": rec_emb["sha256"],
            "identity_valid": rec_val.get("valid"),
            "identity_summary": identity_summary(rec_emb["identity"]),
            "identity_file": f"case-{name}.recovery.identity.json",
            "run": rec_run,
            "cache_after": cache_after_recovery,
        },
        "recovery_repeat": {
            "build": repeat,
            "cache_hit": (repeat["response"].get("obfuscation", {}).get("cache_hit") if repeat else None),
            "exe_sha256": sha_file(out) if repeat else None,
            "run": repeat_run,
        } if repeat else {"skipped": "cache was already complete and valid at kill; recovery hit"},
        "stale_staging": {
            "before_recovery": staging_files,
            "after_recovery": stale_after,
            "unchanged_check": stale_unchanged,
            "note": stale_note,
        },
    }
    write_progress(ctx, f"case {name}: done phase={actual_phase} recovery_hit={rec_obf.get('cache_hit')}")
    return case_record


def setup_fault_case(ctx, name):
    case_dir = ctx.work / "cases" / name
    if case_dir.exists():
        shutil.rmtree(case_dir)
    case_dir.mkdir(parents=True)
    source = case_dir / "control.xiao"
    source.write_text(SOURCE, encoding="utf-8", newline="\n")
    out = case_dir / "out.exe"
    out.write_bytes(ctx.old_exe_bytes)
    if not IS_WIN:
        out.chmod(0o755)
    return case_dir, source, out


def seed_reference_cache(ctx, case_dir):
    ref_cache = ctx.work / "reference-obf" / ".xiao-cache" / DOMAIN / ctx.ref_cache_key
    target = case_dir / ".xiao-cache" / DOMAIN / ctx.ref_cache_key
    target.parent.mkdir(parents=True, exist_ok=True)
    shutil.copytree(ref_cache, target)
    return {"source": str(ref_cache), "target": str(target), "artifact_sha256": sha_file(target / "artifact"), "success_json_sha256": sha_file(target / "success.json")}


def run_cache_fault_case(ctx, name, fault_type):
    case_dir, source, out = setup_fault_case(ctx, name)
    extra = {}
    records = []
    seeded = None
    if fault_type in ("corrupt_artifact", "corrupt_record", "locked_artifact"):
        seeded = seed_reference_cache(ctx, case_dir)
        extra["seeded_cache"] = seeded
    if fault_type == "corrupt_artifact":
        artifact = case_dir / ".xiao-cache" / DOMAIN / ctx.ref_cache_key / "artifact"
        data = bytearray(artifact.read_bytes())
        data[len(data) // 2] ^= 0x5A
        artifact.write_bytes(bytes(data))
        extra["corrupt_artifact_sha256"] = sha_file(artifact)
        expected_code = "X11-CLI-OBF-010"
        expected_phase = "cache-identity"
        lock_handle = None
    elif fault_type == "corrupt_record":
        success = case_dir / ".xiao-cache" / DOMAIN / ctx.ref_cache_key / "success.json"
        success.write_bytes(b"{not-json")
        extra["corrupt_record_sha256"] = sha_file(success)
        expected_code = "X11-CLI-OBF-010"
        expected_phase = "cache-record"
        lock_handle = None
    elif fault_type == "locked_artifact":
        expected_code = "X11-CLI-OBF-003"
        expected_phase = "content-identity"
        lock_handle = None
    elif fault_type == "commit_blocker":
        blocker = case_dir / ".xiao-cache" / DOMAIN
        blocker.parent.mkdir(parents=True, exist_ok=True)
        blocker.write_text("block cache directory creation")
        extra["blocker_path"] = str(blocker)
        extra["blocker_sha256"] = sha_file(blocker)
        expected_code = None
        expected_phase = None
        lock_handle = None
    else:
        raise ValueError(fault_type)

    if fault_type == "locked_artifact":
        artifact = case_dir / ".xiao-cache" / DOMAIN / ctx.ref_cache_key / "artifact"
        # Open with GENERIC_READ and share mode 0 so the CLI's read gets a sharing violation.
        kernel32.CreateFileW.argtypes = [wintypes.LPCWSTR, wintypes.DWORD, wintypes.DWORD, ctypes.c_void_p, wintypes.DWORD, wintypes.DWORD, wintypes.HANDLE]
        kernel32.CreateFileW.restype = wintypes.HANDLE
        handle = kernel32.CreateFileW(str(artifact), 0x80000000, 0, None, 3, 0, None)
        assert handle not in (None, 0, INVALID_HANDLE), "failed to lock cache artifact"
        lock_handle = handle

    try:
        first = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.first", timeout=420)
        records.append({"stage": "first", "build": first, "output_sha256": sha_file(out)})
        if fault_type == "commit_blocker":
            assert first["exit"] == 0, first
            assert first["response"].get("exit_code") == 0, first["response"]
            obf = first["response"].get("obfuscation", {})
            assert obf.get("cache_hit") is False and obf.get("published") is True, obf
            assert sha_file(out) == ctx.ref_new_sha, "commit-blocker output mismatch"
            emb = embedded_identity(out)
            assert emb.get("ok") and emb["sha256"] == ctx.ref_identity_sha, emb.get("reason")
            cache_after = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
            assert not cache_after.get("key_dir_exists"), cache_after
            extra["cache_population_failure_ignored"] = True
            extra["cache_state_after_first"] = cache_after
            # remove blocker so cache can be committed next time
            (case_dir / ".xiao-cache" / DOMAIN).unlink()
            extra["blocker_removed"] = True
            expected_recovery_hit = False
        else:
            assert first["exit"] != 0, "corrupt/locked cache was accepted"
            assert first["response"].get("type") == "error", first["response"]
            err = first["response"].get("error", {})
            assert err.get("code") == expected_code, (err, expected_code)
            assert err.get("phase") == expected_phase, (err, expected_phase)
            assert sha_file(out) == ctx.old_sha, "old EXE changed on cache rejection"
            assert not embedded_identity(out).get("ok") or embedded_identity(out).get("magic_count") == 0
            cache_after = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
            assert not cache_after.get("complete_valid"), cache_after
            extra["rejection"] = {"code": err.get("code"), "phase": err.get("phase"), "old_preserved": True}
            if fault_type == "locked_artifact":
                kernel32.CloseHandle(lock_handle)
                lock_handle = None
                extra["lock_released"] = True
                expected_recovery_hit = True
            else:
                # remove corrupted entry; product does not auto-heal malformed cache
                shutil.rmtree(case_dir / ".xiao-cache" / DOMAIN / ctx.ref_cache_key)
                extra["corrupt_cache_entry_removed"] = True
                expected_recovery_hit = False
    finally:
        if lock_handle is not None:
            kernel32.CloseHandle(lock_handle)

    recovery = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.recovery", timeout=420)
    assert recovery["exit"] == 0, recovery
    assert recovery["response"].get("exit_code") == 0, recovery["response"]
    rec_obf = recovery["response"].get("obfuscation", {})
    assert rec_obf.get("cache_hit") is expected_recovery_hit, (rec_obf, expected_recovery_hit)
    assert sha_file(out) == ctx.ref_new_sha, "recovery output mismatch"
    emb = embedded_identity(out)
    assert emb.get("ok") and emb["sha256"] == ctx.ref_identity_sha, emb.get("reason")
    rec_run = run_exe(out)
    assert rec_run["exit"] == 0 and rec_run["stdout_hex"] == GOLDEN.hex() and rec_run["stderr_hex"] == "", rec_run
    (ctx.receipt / f"case-{name}.recovery.identity.json").write_bytes(emb["payload"])
    records.append({"stage": "recovery", "build": recovery, "output_sha256": sha_file(out), "cache_hit": rec_obf.get("cache_hit")})
    repeat = None
    repeat_run = None
    if not expected_recovery_hit:
        repeat = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.repeat", timeout=420)
        assert repeat["exit"] == 0, repeat
        assert repeat["response"].get("exit_code") == 0, repeat["response"]
        rep_obf = repeat["response"].get("obfuscation", {})
        assert rep_obf.get("cache_hit") is True, rep_obf
        assert sha_file(out) == ctx.ref_new_sha, "repeat output mismatch"
        repeat_run = run_exe(out)
        assert repeat_run["exit"] == 0 and repeat_run["stdout_hex"] == GOLDEN.hex() and repeat_run["stderr_hex"] == "", repeat_run
        records.append({"stage": "repeat", "build": repeat, "output_sha256": sha_file(out), "cache_hit": rep_obf.get("cache_hit")})
    cache_final = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
    assert cache_final.get("complete_valid"), cache_final
    if fault_type == "locked_artifact":
        assert recovery["response"].get("obfuscation", {}).get("cache_hit") is True
    return {
        "case": name,
        "kind": "fault",
        "planned_target": f"cache fault: {fault_type}",
        "fault_type": fault_type,
        "actual_phase": "cache-rejection" if fault_type != "commit_blocker" else "post-publish-cache-commit-failure",
        "extra": extra,
        "records": records,
        "recovery": {
            "build": recovery,
            "cache_hit": recovery["response"].get("obfuscation", {}).get("cache_hit"),
            "exe_sha256": sha_file(out),
            "identity_sha256": emb["sha256"],
            "identity_valid": validate_identity(emb, ctx.materials)["valid"],
            "identity_file": f"case-{name}.recovery.identity.json",
            "run": rec_run,
        },
        "recovery_repeat": {
            "build": repeat,
            "cache_hit": repeat["response"].get("obfuscation", {}).get("cache_hit") if repeat else None,
            "run": repeat_run,
        } if repeat else {"skipped": "recovery was cache hit (locked cache released)" if fault_type == "locked_artifact" else None},
        "cache_final": cache_final,
        "status": "success",
    }


def run_disk_full_case(ctx, name="disk-full-tmpfs"):
    case_dir = ctx.work / "cases" / name
    if case_dir.exists():
        subprocess.run(["umount", str(case_dir)], capture_output=True, timeout=30)
        shutil.rmtree(case_dir, ignore_errors=True)
    case_dir.mkdir(parents=True)
    mount_argv = ["mount", "-t", "tmpfs", "-o", "size=12M", "tmpfs", str(case_dir)]
    mounted = subprocess.run(mount_argv, capture_output=True, text=True, timeout=30)
    assert mounted.returncode == 0, (mounted.returncode, mounted.stdout, mounted.stderr)
    extra = {"mount_argv": mount_argv, "tmpfs_size": "12M", "mountpoint": str(case_dir)}
    first = None
    cache_before = None
    try:
        source = case_dir / "control.xiao"
        source.write_text(SOURCE, encoding="utf-8", newline="\n")
        out = case_dir / "out.exe"
        out.write_bytes(ctx.old_exe_bytes)
        if not IS_WIN:
            out.chmod(0o755)
        assert source.is_file() and sha_bytes(source.read_bytes()) == ctx.materials["source_sha256"], "source missing on tmpfs"
        extra["source_present_on_tmpfs"] = True
        env = make_env(ctx, case_dir)
        argv = cli_argv(ctx, source, out, True)
        start = time.perf_counter()
        proc = subprocess.run(argv, cwd=case_dir, env=env, capture_output=True, timeout=420)
        seconds = time.perf_counter() - start
        P(str(ctx.receipt / f"case-{name}.first.stdout.log")).write_bytes(proc.stdout)
        P(str(ctx.receipt / f"case-{name}.first.stderr.log")).write_bytes(proc.stderr)
        first = {
            "argv": argv,
            "exit": proc.returncode,
            "seconds": round(seconds, 3),
            "response": summarize_response(proc.stdout),
            "stdout_log": f"case-{name}.first.stdout.log",
            "stderr_log": f"case-{name}.first.stderr.log",
        }
        output_sha = sha_file(out)
        assert proc.returncode != 0, "disk-full build unexpectedly succeeded"
        assert output_sha == ctx.old_sha, "old EXE changed during disk-full failure"
        assert first["response"].get("type") == "error" or "json_error" in first["response"], first["response"]
        err = first["response"].get("error") or {}
        assert err.get("code") != "X11-CLI-OBF-001", f"disk-full case did not reach build (source error): {err}"
        state_after = parse_state(case_dir, "out.exe", hash_output=True)
        cache_before = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
        assert not cache_before.get("key_dir_exists"), cache_before
        df = subprocess.run(["df", "-B1", str(case_dir)], capture_output=True, text=True, timeout=10)
        extra.update({
            "failure_exit": proc.returncode,
            "failure_error": err,
            "failure_seconds": round(seconds, 3),
            "stderr_tail": proc.stderr.decode("utf-8", "replace")[-1200:],
            "stderr_sha256": sha_bytes(proc.stderr),
            "old_preserved": output_sha == ctx.old_sha,
            "cache_key_visible": cache_before.get("key_dir_exists"),
            "staging_after_failure": state_after["staging"],
            "df_after_failure": df.stdout.strip().splitlines()[-1] if df.stdout.strip() else "",
        })
    finally:
        umount = subprocess.run(["umount", str(case_dir)], capture_output=True, text=True, timeout=30)
        extra["umount_exit"] = umount.returncode
        extra["umount_stderr"] = umount.stderr[:200]
    assert extra["umount_exit"] == 0, extra
    # Recreate on normal filesystem and verify recovery miss -> hit.
    shutil.rmtree(case_dir, ignore_errors=True)
    case_dir.mkdir(parents=True)
    source = case_dir / "control.xiao"
    source.write_text(SOURCE, encoding="utf-8", newline="\n")
    out = case_dir / "out.exe"
    out.write_bytes(ctx.old_exe_bytes)
    if not IS_WIN:
        out.chmod(0o755)
    recovery = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.recovery", timeout=420)
    assert recovery["exit"] == 0 and recovery["response"].get("exit_code") == 0, recovery
    rec_obf = recovery["response"].get("obfuscation", {})
    assert rec_obf.get("cache_hit") is False, rec_obf
    emb = embedded_identity(out)
    assert sha_file(out) == ctx.ref_new_sha and emb.get("ok") and emb["sha256"] == ctx.ref_identity_sha, emb.get("reason")
    (ctx.receipt / f"case-{name}.recovery.identity.json").write_bytes(emb["payload"])
    rec_run = run_exe(out)
    assert rec_run["exit"] == 0 and rec_run["stdout_hex"] == GOLDEN.hex() and rec_run["stderr_hex"] == "", rec_run
    repeat = run_build(ctx, case_dir, source, out, True, ctx.receipt / f"case-{name}.repeat", timeout=420)
    assert repeat["exit"] == 0 and repeat["response"].get("exit_code") == 0, repeat
    rep_obf = repeat["response"].get("obfuscation", {})
    assert rep_obf.get("cache_hit") is True, rep_obf
    assert sha_file(out) == ctx.ref_new_sha
    rep_run = run_exe(out)
    assert rep_run["exit"] == 0 and rep_run["stdout_hex"] == GOLDEN.hex() and rep_run["stderr_hex"] == "", rep_run
    cache_final = classify_cache(case_dir, ctx.ref_cache_key, ctx.ref_new_sha, ctx.ref_identity_obj)
    assert cache_final.get("complete_valid"), cache_final
    return {
        "case": name,
        "kind": "fault",
        "planned_target": "real Linux ENOSPC on 12MiB tmpfs during actual CLI build (old EXE preserved, no cache), then normal-FS recovery miss->hit",
        "fault_type": "disk_full_tmpfs",
        "actual_phase": "pre-publish-staging-or-link-enospc",
        "extra": extra,
        "records": [
            {"stage": "first", "build": first, "output_sha256": ctx.old_sha},
            {"stage": "recovery", "build": recovery, "output_sha256": ctx.ref_new_sha, "cache_hit": rec_obf.get("cache_hit")},
            {"stage": "repeat", "build": repeat, "output_sha256": ctx.ref_new_sha, "cache_hit": rep_obf.get("cache_hit")},
        ],
        "recovery": {
            "build": recovery,
            "cache_hit": rec_obf.get("cache_hit"),
            "exe_sha256": sha_file(out),
            "identity_sha256": emb["sha256"],
            "identity_valid": validate_identity(emb, ctx.materials)["valid"],
            "identity_file": f"case-{name}.recovery.identity.json",
            "run": rec_run,
        },
        "recovery_repeat": {"build": repeat, "cache_hit": rep_obf.get("cache_hit"), "run": rep_run},
        "cache_final": cache_final,
        "status": "success",
    }


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--repo", required=True)
    parser.add_argument("--core", required=True)
    parser.add_argument("--runtime", required=True)
    parser.add_argument("--sdk", required=True)
    parser.add_argument("--manifest", required=True)
    parser.add_argument("--work", required=True)
    parser.add_argument("--receipt", required=True)
    parser.add_argument("--bun", default=None)
    parser.add_argument("--platform-label", default=None)
    parser.add_argument("--cases", default=None, help="Optional comma-separated case subset for debugging/rerun")
    parser.add_argument("--no-faults", action="store_true")
    parser.add_argument("--reuse-reference", action="store_true", help="Reuse verified existing reference/case summary to rerun selected case(s)")
    args = parser.parse_args()

    ctx = Ctx()
    ctx.repo = P(args.repo).resolve()
    ctx.core = P(args.core).resolve()
    ctx.runtime = P(args.runtime).resolve()
    ctx.sdk = P(args.sdk).resolve()
    ctx.manifest_path = P(args.manifest).resolve()
    ctx.manifest = read_json(ctx.manifest_path)
    ctx.work = P(args.work).resolve()
    ctx.receipt = P(args.receipt).resolve()
    ctx.receipt.mkdir(parents=True, exist_ok=True)
    (ctx.work / "cases").mkdir(parents=True, exist_ok=True)
    ctx.log_path = ctx.receipt / "probe.log"
    if args.bun:
        ctx.bun = P(args.bun).resolve()
    else:
        found = shutil.which("bun")
        ctx.bun = P(found) if found else P("/root/23b2-tools/bun-linux-x64/bun")
    assert ctx.bun.is_file(), f"bun not found: {ctx.bun}"
    ctx.head = subprocess.run(["git", "-C", str(ctx.repo), "rev-parse", "HEAD"], capture_output=True, text=True, timeout=30).stdout.strip()
    ctx.materials = base_materials(ctx)
    reuse = bool(
        args.reuse_reference
        and (ctx.receipt / "summary.json").is_file()
        and (ctx.work / "reference-plain" / "out.exe").is_file()
        and (ctx.work / "reference-obf" / "out.exe").is_file()
    )
    existing_summary = None
    if reuse:
        existing_summary = read_json(ctx.receipt / "summary.json")
        old_bytes = (ctx.work / "reference-plain" / "out.exe").read_bytes()
        ref_out = ctx.work / "reference-obf" / "out.exe"
        payload = (ctx.receipt / "reference-obf.identity.json").read_bytes()
        assert sha_bytes(old_bytes) == existing_summary["reference"]["expected_old_exe_sha256"], "live reference plain differs from summary"
        assert sha_file(ref_out) == existing_summary["reference"]["expected_new_exe_sha256"], "live reference obf differs from summary"
        assert sha_bytes(payload) == existing_summary["reference"]["expected_identity_sha256"], "reference identity payload differs"
        for key in ("core_sha256", "runtime_sha256", "manifest_sha256"):
            assert ctx.materials[key] == existing_summary["materials"][key], f"materials mismatch: {key}"
        ctx.materials = existing_summary["materials"]
        ctx.ref_identity_obj = json.loads(payload)
        plain_ref = existing_summary["reference"]["plain"]
        obf_ref = existing_summary["reference"]["obf"]
        ctx.old_sha = existing_summary["reference"]["expected_old_exe_sha256"]
        ctx.old_exe_bytes = old_bytes
        ctx.ref_new_sha = existing_summary["reference"]["expected_new_exe_sha256"]
        ctx.ref_identity_sha = existing_summary["reference"]["expected_identity_sha256"]
        ctx.ref_cache_key = existing_summary["reference"]["expected_cache_key"]
        write_progress(ctx, f"reused reference plain={ctx.old_sha} new={ctx.ref_new_sha} identity={ctx.ref_identity_sha} key={ctx.ref_cache_key}")
    else:
        write_progress(ctx, f"materials core={ctx.materials['core_sha256']} runtime={ctx.materials['runtime_sha256']} manifest={ctx.materials['manifest_sha256']}")
        plain_ref, old_bytes = reference_plain(ctx)
        ctx.old_sha = plain_ref["exe_sha256"]
        ctx.old_exe_bytes = old_bytes
        write_progress(ctx, f"reference plain ok sha={ctx.old_sha} size={len(old_bytes)}")
        obf_ref = reference_obf(ctx)
        ctx.ref_new_sha = obf_ref["exe_sha256"]
        ctx.ref_identity_sha = obf_ref["identity_sha256"]
        ctx.ref_cache_key = obf_ref["cache_key"]
        assert ctx.old_sha != ctx.ref_new_sha, "old plain and new obfuscated EXE have identical SHA"
        write_progress(ctx, f"reference obf ok sha={ctx.ref_new_sha} identity={ctx.ref_identity_sha} key={ctx.ref_cache_key}")

    platform_label = args.platform_label or ("windows" if IS_WIN else "linux")
    summary = {
        "scope": "23C-TXN-KILL actual Bun CLI process-tree kill/interruption and recovery; process kill only, NOT power-loss/filesystem-journal/hardware proof",
        "platform": platform_label,
        "materials": ctx.materials,
        "reference": {
            "plain": plain_ref,
            "obf": obf_ref,
            "expected_old_exe_sha256": ctx.old_sha,
            "expected_new_exe_sha256": ctx.ref_new_sha,
            "expected_identity_sha256": ctx.ref_identity_sha,
            "expected_cache_key": ctx.ref_cache_key,
        },
        "cases": [],
        "complete": False,
        "release_authorized": False,
        "r4_closed": False,
    }

    kill_plan = [
        ("pre-staging", "pre_staging", "taskkill" if IS_WIN else "tree", "kill while xiao-core running before any staging dir exists (pre-staging/frontend/preflight)"),
        ("staging-early", "staging_early", "taskkill" if IS_WIN else "tree", "kill after staging/input.ll exists and before optimized.ll / artifact"),
        ("staging-obf-opt", "staging_obf_opt", "taskkill" if IS_WIN else "tree", "kill while optimized.ll exists, obfuscated.ll not yet complete (obfuscation opt/link-identity stage)"),
        ("staging-embedded", "staging_embedded", "taskkill" if IS_WIN else "tree", "kill after embedded.ll exists before link artifact"),
        ("staged-artifact-pre-publish", "staged_artifact", "taskkill" if IS_WIN else "tree", "kill after final staged artifact exists, before atomic rename replaces old EXE"),
        ("publish-window-1", "output_changed", "taskkill" if IS_WIN else "tree", "kill immediately when output changes (post-rename window; taskkill latency)"),
        ("publish-window-2", "output_changed", "fast", "kill immediately when output changes using in-process tree termination to target post-rename/pre-cache window"),
        ("publish-window-3", "cache_entry_or_output", "fast", "kill on first of output change / staging cache-entry / cache key publication"),
        ("post-cache-commit", "cache_key_published", "fast", "kill on cache key publication (post-cache-commit vs process-exit race)"),
    ]
    if IS_WIN:
        kill_plan.append(("job-reap-parent-kill", "staging_opt_live", "job_parent", "kill only xiao-core.exe while opt runs; product Job KILL_ON_JOB_CLOSE should reap tool children"))
    else:
        kill_plan.append(("parent-pgroup-orphan", "staging_opt_live", "pgkill_orphan", "SIGKILL Bun process group while opt runs; tool children are in separate pgroups and may survive; record/cleanup"))
    fault_plan = [
        ("cache-corrupt-artifact", "corrupt_artifact", "flip a byte in cached artifact; expect fail-closed OBF-010/cache-identity and old EXE preserved"),
        ("cache-corrupt-record", "corrupt_record", "corrupt cached success.json; expect fail-closed OBF-010/cache-record and old EXE preserved"),
        ("cache-commit-blocker", "commit_blocker", "block cache directory creation; EXE commit still succeeds and cache population failure is ignored; remove blocker then recover miss->hit"),
    ]
    if IS_WIN:
        fault_plan.append(("cache-artifact-locked", "locked_artifact", "hold cache artifact open with share=0 so CLI cache read fails; release then recovery hit"))
    else:
        fault_plan.append(("disk-full-tmpfs", "disk_full_tmpfs", "12MiB tmpfs ENOSPC during actual CLI build; old EXE preserved, unmount and recover miss->hit on normal FS"))

    selected = set(args.cases.split(",")) if args.cases else None
    all_plan = kill_plan + ([] if args.no_faults else [("fault:" + n, f, "fault") for n, f, _ in fault_plan])

    for item in kill_plan:
        name, trigger, style, planned = item
        if selected is not None and name not in selected:
            continue
        record = run_kill_case(ctx, name, trigger, style, planned)
        summary["cases"].append(record)
        write_json(ctx.receipt / "summary.partial.json", summary)
    if not args.no_faults:
        for name, fault_type, planned in fault_plan:
            if selected is not None and name not in selected:
                continue
            if fault_type == "disk_full_tmpfs":
                record = run_disk_full_case(ctx, name)
            else:
                record = run_cache_fault_case(ctx, name, fault_type)
            summary["cases"].append(record)
            write_json(ctx.receipt / "summary.partial.json", summary)

    new_cases = list(summary["cases"])
    if existing_summary is not None:
        merged = {c["case"]: c for c in existing_summary["cases"]}
        order = [c["case"] for c in existing_summary["cases"]]
        for record in new_cases:
            if record["case"] not in merged:
                order.append(record["case"])
            merged[record["case"]] = record
        summary["cases"] = [merged[name] for name in order]

    # Stats and coverage accounting.
    kill_cases = [c for c in summary["cases"] if c.get("kind") == "kill"]
    phase_hits = {}
    for case in kill_cases:
        phase_hits[case["actual_phase"]] = phase_hits.get(case["actual_phase"], 0) + 1
    summary["summary_stats"] = {
        "kill_cases": len(kill_cases),
        "fault_cases": len([c for c in summary["cases"] if c.get("kind") == "fault"]),
        "kill_performed": sum(1 for c in kill_cases if c.get("kill_performed")),
        "kill_missed_process_exited_before_kill": sum(1 for c in kill_cases if c.get("process_exited_before_kill")),
        "phase_hits": phase_hits,
        "pre_publish_old_preserved": sum(1 for c in kill_cases if c["post_kill"]["output_equals_old_plain"]),
        "post_publish_new_complete": sum(1 for c in kill_cases if c["post_kill"]["output_equals_expected_new"]),
        "half_written_or_unknown": sum(1 for c in kill_cases if c["post_kill"]["half_written_or_unknown_exe"]),
        "orphans_observed": sum(len(c["post_kill"]["orphan_processes_observed"]) for c in kill_cases),
        "orphans_cleaned": sum(len(c["post_kill"]["orphan_cleanup_actions"]) for c in kill_cases),
        "orphans_remaining_after_cleanup": sum(len(c["post_kill"]["orphan_remaining_after_cleanup"]) for c in kill_cases),
    }
    summary["not_run"] = [
        {"item": "real power loss / unexpected reboot / write-cache loss", "reason": "only process-tree kills; no VM power cut, block-device flush failure or filesystem journal replay"},
        {"item": "filesystem corruption / torn metadata / NTFS-ext4 journal effects", "reason": "filesystem remained mounted and healthy; atomic rename semantics assumed as implemented by host FS"},
        {"item": "hardware fault / bit-flip / disk controller reset", "reason": "not simulated"},
        {"item": "concurrent publishers racing the same output during kill", "reason": "serial single-publisher kill scenarios; existing r4 two-CLI cache path evidence is separate"},
        {"item": "R4 closure / release sign-off", "reason": "this batch is bounded process-kill/recovery evidence and does not close R4 or authorize release"},
    ]
    if IS_WIN:
        summary["not_run"].append({"item": "disk-full ENOSPC simulation", "reason": "not attempted on Windows; WSL tmpfs optional"})
    expected_names = {n for n, _, _, _ in kill_plan} | (set() if args.no_faults else {n for n, _, _ in fault_plan})
    summary["complete"] = {c["case"] for c in summary["cases"]} == expected_names
    write_json(ctx.receipt / "summary.json", summary)
    write_progress(ctx, f"summary complete={summary['complete']} cases={len(summary['cases'])} phase_hits={phase_hits}")
    if (ctx.receipt / "summary.partial.json").exists():
        (ctx.receipt / "summary.partial.json").unlink()


if __name__ == "__main__":
    main()
