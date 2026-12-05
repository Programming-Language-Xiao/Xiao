"""执行 B7 五模块的发布性能门禁，保存每个独立进程的原始读数。"""

import argparse
import hashlib
from importlib import import_module
import json
import math
import os
from pathlib import Path
import platform
import shutil
import subprocess
from statistics import median
import sys
import time


b3 = import_module("b3-module-performance")
tutorials = import_module("b7-tutorials")
evidence = b3.evidence
REPO = b3.REPO
FREEZE = f"{tutorials.FREEZE}/freeze.json"
BUDGET = json.loads((REPO / FREEZE).read_bytes())["performance"]
MODULES = tutorials.MODULES
# 星崽 2026-12-06 批准的冻结修订 2：16→32 KiB 在 CI 上跨 runner 方差 3.0–4.6，
# 被 per-call 分配/缓存/宿主负载主导；所有密码模块只判 32→64，原生 ≤3.5、VM ≤3。
SCALES = {name: (16, 32, 64) for name in MODULES} | {"tls": (4, 8, 16)}
# 16 KiB 仅记录；线性判据只取下列相邻对。
JUDGED_PAIRS = {name: ((32, 64),) for name in MODULES} | {
    "tls": ((4, 8), (8, 16)),
}
DOUBLING_MAX = {"vm": 3.0, "native-o0": 3.5, "native-o3": 3.5}
BACKENDS = {
    "vm": BUDGET["vm_batch_seconds_max"],
    "native-o0": BUDGET["native_batch_seconds_max"],
    "native-o3": BUDGET["native_batch_seconds_max"],
}
MASK = 0x122  # clock, stdout, crypto
# 星崽与中枢 2026-12-05 书面接受的单项余量：macOS aead 64 KiB 原生 RSS 受分配器
# 保留页影响，判据为冻结 64 MiB + 16 MiB；其它目标、模块和规模不适用。
RSS_ACCEPTED_ALLOWANCE = {("aarch64-apple-darwin", "aead", 64): 16 * 1024 * 1024}
NS = 1_000_000_000
SOURCE_PATHS = (
    FREEZE, tutorials.tutorials.WORKFLOW, "core/rust", "stdlib", "tests/benchmarks/Cargo.lock",
    "tools/gates/b7-*.py", "tools/gates/b3-module-performance.py", "tools/gates/b3-log-performance.py",
    "tools/gates/b4-tutorials.py", "tools/gates/b4-data-workloads.py", "tools/gates/b5-*.py",
    "tools/gates/b6-workloads.py",
)


def workload(module, size):
    """在一进程内预热一次，再累计不含造数和结果核对的实测窗口。"""
    setup = []
    if module in ("hash", "hmac", "aead"):
        setup = ["payload = [73]", "index = 1", f"while index < {size}",
                 "    array_push(payload, 73)", "    index = index + 1"]
    if module == "tls":
        # 4 KiB 的传输片。前片含 16 KiB 握手记录的头，最大档仍差 5 字节才完成记录。
        setup = ["head = [22, 3, 3, 64, 0, 2, 0, 63, 252]", "index = 9", "while index < 4096",
                 "    array_push(head, 0)", "    index = index + 1",
                 "tail = [0]", "index = 1", "while index < 4096",
                 "    array_push(tail, 0)", "    index = index + 1"]

    # 每条记录分别指定是否计入可倍增负载，及该入口是否可能进入系统熵源。
    match module:
        case "hash":
            digest = hashlib.sha256(bytes([73]) * size).hexdigest()
            operations = [('value = hash.hex_digest("sha256", payload)', True, False)]
            check = f'value == "{digest}"'
        case "hmac":
            operations = [
                ("secret = csprng.read(32)", False, True),
                ('tag = hmac.sign("sha256", secret, payload)', True, False),
                ('verified = hmac.verify("sha256", secret, payload, tag)', True, False),
                ("csprng.destroy(secret)", False, False),
            ]
            check = "len(tag) == 32 and verified"
        case "csprng":
            operations = [
                (f"secret = csprng.read({size})", True, True),
                ("length = csprng.size(secret)", False, False),
                ("csprng.destroy(secret)", False, False),
            ]
            check = f"length == {size}"
        case "aead":
            operations = [
                ('key = aead.new_key("auto")', False, True),
                ("frame = aead.seal(key, payload, [1, 2, 3])", True, False),
                ("clear = aead.open(key, frame, [1, 2, 3])", True, False),
                ("aead.destroy(key)", False, False),
            ]
            check = (f"len(frame) == {size + 28} and len(clear) == {size} "
                     f"and clear[0] == 73 and clear[{size - 1}] == 73")
        case "tls":
            operations = [
                ('session = tls.client("server.xiao.test", "", 30000)', False, True),
                ("hello = tls.take_output(session, 4096)", False, False),
                ("phase = tls.feed(session, head)", True, False),
                *[("phase = tls.feed(session, tail)", True, False)] * (size // 4096 - 1),
                ("tls.destroy(session)", False, False),
            ]
            check = 'len(hello) > 5 and phase == "handshaking"'

    dependencies = ("hmac", "csprng") if module == "hmac" else (module,)
    target_ns = sum(BUDGET["timing_window_ms"]) * 500_000
    lines = [*(f"import std.{name} as {name}" for name in dependencies),
             "from std.time import monotonic", *setup, "warmup_ns = 0", "measured_ns = 0",
             "iterations = 0", "host_ns = 0", "entropy_ns = 0", "golden = true",
             f"while measured_ns < {target_ns}", "    iteration_ns = 0"]
    for action, timed, entropy in operations:
        lines += ['    first = monotonic("ns")', f"    {action}",
                  '    duration = monotonic("ns") - first',
                  "    if duration > host_ns", "        host_ns = duration"]
        if timed:
            lines.append("    iteration_ns = iteration_ns + duration")
        if entropy:
            lines += ["    if duration > entropy_ns", "        entropy_ns = duration"]
    lines += [f"    golden = golden and ({check})", "    if iterations == 0",
              "        warmup_ns = iteration_ns", "    else",
              "        measured_ns = measured_ns + iteration_ns", "    iterations = iterations + 1",
              "print(golden)", "print(iterations - 1)", "print(warmup_ns)", "print(measured_ns)",
              "print(host_ns)", "print(entropy_ns)"]
    return "\n".join(lines) + "\n", ",".join((*dependencies, "time")), sum(op[1] for op in operations)


def child_cpu(child):
    """返回采样进程的用户态和内核态 CPU 秒。该进程等待 stdin 才开始工作。"""
    if os.name != "nt":
        import resource

        before = resource.getrusage(resource.RUSAGE_CHILDREN)

        def read():
            after = resource.getrusage(resource.RUSAGE_CHILDREN)
            return {"user_seconds": after.ru_utime - before.ru_utime,
                    "system_seconds": after.ru_stime - before.ru_stime}

        return read

    import ctypes
    from ctypes import wintypes

    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.OpenProcess.argtypes = (wintypes.DWORD, wintypes.BOOL, wintypes.DWORD)
    kernel.OpenProcess.restype = wintypes.HANDLE
    kernel.CloseHandle.argtypes = (wintypes.HANDLE,)
    times = (wintypes.FILETIME * 4)()
    kernel.GetProcessTimes.argtypes = (wintypes.HANDLE,) + (ctypes.POINTER(wintypes.FILETIME),) * 4
    handle = kernel.OpenProcess(0x1000, False, child.pid)
    if not handle:
        raise ctypes.WinError(ctypes.get_last_error())

    def read():
        try:
            if not kernel.GetProcessTimes(handle, *(ctypes.byref(part) for part in times)):
                raise ctypes.WinError(ctypes.get_last_error())
            system, user = [(value.dwHighDateTime * 2**32 + value.dwLowDateTime) / 10**7
                            for value in times[2:]]
            return {"user_seconds": user, "system_seconds": system}
        finally:
            kernel.CloseHandle(handle)

    return read


def sample(root, argv, env, module, backend, calls, rss_allowance=0):
    root.mkdir(parents=True)
    stdout, stderr = root / "stdout.log", root / "stderr.log"
    started = time.time_ns()
    recorded = {"argv": argv, "cwd": str(root), "started_unix_ns": str(started), "exit": None}
    cpu = None
    try:
        with stdout.open("xb") as out, stderr.open("xb") as err:
            with subprocess.Popen(argv, cwd=root, env=env, stdin=subprocess.PIPE,
                                  stdout=out, stderr=err) as child:
                recorded["pid"] = child.pid
                try:
                    cpu = child_cpu(child)
                    child.communicate(b"1\n0\n", timeout=b3.PROCESS_TIMEOUT)
                finally:
                    if child.poll() is None:
                        child.kill()
                        child.wait()
                    recorded["exit"] = child.returncode
                    if cpu is not None:
                        recorded["cpu"] = cpu()
        b3.require(recorded["exit"] == 0, "工作进程退出失败")
        b3.require(all(math.isfinite(v) and v >= 0 for v in recorded["cpu"].values()), "CPU 读数无效")
        baseline, result = (json.loads(line) for line in stderr.read_bytes().splitlines())
        b3.require(baseline["event"] == "baseline" and baseline["pid"] == recorded["pid"]
                   and result["event"] == "sample" and result["repeats"] == 1, "进程采样协议不符")
        for frame in (baseline, result):
            b3.check_memory(frame["memory"])
        b3.require(baseline["memory"]["method"] == result["memory"]["method"]
                   and result["memory"]["peak_bytes"] >= baseline["memory"]["peak_bytes"],
                   "进程驻留读数口径不一致")
        golden, *counters = stdout.read_bytes().splitlines()
        count, warmup, window, host, entropy = map(int, counters)
        b3.require(golden == b"true" and count > 0 and window > 0
                   and warmup > 0 and host >= entropy >= 0, "黄金或操作读数无效")
        seconds = result["seconds"]
        b3.require(math.isfinite(seconds) and seconds >= (window + warmup) / NS, "批计时无效")
        low_ms, high_ms = BUDGET["timing_window_ms"]
        rss = result["memory"]["peak_bytes"] - baseline["memory"]["current_bytes"]
        rss_budget = BUDGET["incremental_rss_mib_max"][module] * b3.MIB
        recorded.update(
            baseline=baseline, measured=result, warmups=1, warmup_ns=warmup, iterations=count,
            window_ns=window, ns_per_iteration=window / count, timed_calls=count * calls,
            ns_per_timed_call=window / (count * calls), rss_increment_bytes=rss,
            rss_budget_bytes=rss_budget, rss_allowance_bytes=rss_allowance,
            host_call_upper_bound_ns=host, entropy_bearing_call_upper_bound_ns=entropy,
            external_transport_wait_ns=0,
            checks={"window": low_ms * 10**6 <= window <= high_ms * 10**6,
                    "batch": seconds <= BACKENDS[backend],
                    "rss": rss <= rss_budget + rss_allowance,
                    "host": host <= BUDGET["non_preemptible_host_work_ms"] * 10**6},
        )
    except (OSError, TypeError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
        recorded["error"] = str(error)
    recorded.update({path.stem: evidence.descriptor(path, root) for path in (stdout, stderr)})
    recorded["passed"] = "error" not in recorded and all(recorded["checks"].values())
    evidence.write_json(root / "batch.json", recorded)
    return recorded


def run(args, root):
    b3.require(b3.TARGETS.get(platform.system()) == args.target, "目标须等于当前宿主")
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    env.update(XIAO_TARGET_TRIPLE=args.target, XIAO_STDLIB_ROOT=str(REPO / "stdlib"),
               CARGO_TERM_COLOR="never")
    ci = {key: env[key] for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
          "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "XIAO_B7_JOB_ID", "RUNNER_OS", "RUNNER_ARCH") if key in env}
    before = evidence.source_snapshot(SOURCE_PATHS)
    evidence.write_json(root / "source-before.json", before)
    if "GITHUB_SHA" in ci:
        b3.require(ci["GITHUB_SHA"] == before["commit"] and not before["status"]
                   and ci.get("XIAO_B7_JOB_ID", "").isdigit(), "CI 作业与检出源码未绑定")
    controlled = tutorials.tutorials.controlled_native(env, args.runtime_build_log.resolve())
    tools = evidence.capture_tools(root, env)
    rustc = (root / "rustc.stdout.log").read_text(encoding="utf-8")
    b3.require({f"host: {args.target}", f"release: {tutorials.tutorials.RUST}"} <= set(rustc.splitlines()),
               "Rust 版本或实际宿主不匹配")
    env["RUSTC"] = tools["rustc"]["tool"]["path"]
    if os.name == "nt":
        env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"] = tools["linker"]["tool"]["path"]
    # target 目录与教程用的独立 Runtime 静态库隔离。
    cargo = [tools["cargo-version"]["tool"]["path"], "build", "--locked", "--release", "--target",
             args.target, "--message-format=json", "-p", "xiao-driver", "--bin", b3.BIN]
    b3.require(evidence.run(root, "cargo", cargo, REPO / "core/rust", env) == 0, "采样器构建失败")
    cargo_runtime, _, cargo_runner = evidence.cargo_assets(root, b3.BIN)
    runner = root / cargo_runner.name
    vm_runtime = root / cargo_runtime.name
    shutil.copy2(cargo_runner, runner)
    shutil.copyfile(cargo_runtime, vm_runtime)
    worker = root / "worker.o"
    compile_worker = [env["XIAO_CLANG"], "-target", args.target, "-std=c11", "-O2", "-c",
                      str(b3.DRIVER_BIN / "b3_module_worker.c"), "-o", str(worker)]
    b3.require(evidence.run(root, "worker", compile_worker, REPO, env) == 0, "原生采样器构建失败")
    artifacts = [evidence.descriptor(path, root) for path in (runner, vm_runtime, worker)]
    runtime_build_log = root / "runtime-build.jsonl"
    shutil.copyfile(args.runtime_build_log, runtime_build_log)
    evidence.write_json(root / "identity.json", {
        "target": args.target, "host": platform.platform(), "processor": platform.processor(),
        "logical_cpus": os.cpu_count(), "profile": "release", "test_failpoints": False, "ci": ci,
        "sample_workers_and_vm_runtime": artifacts, "controlled": controlled, "tools": tools,
        "runtime_build_log": evidence.descriptor(runtime_build_log, root),
        "cargo_assets": {"runner": str(cargo_runner), "vm_runtime": str(cargo_runtime)},
    })
    sample_env = {key: env[key] for key in ("SYSTEMROOT", "WINDIR") if key in env}
    report = {}
    for module in MODULES:
        module_report = report[module] = {backend: {"sizes": {}} for backend in BACKENDS}
        for kib in SCALES[module]:
            task = root / module / str(kib)
            task.mkdir(parents=True)
            source, imports, calls = workload(module, kib * 1024)
            (task / "workload.xiao").write_bytes(source.encode())
            build = [str(runner), "build", str(task), str(MASK), str(worker), "b7-7a"]
            build_exit = evidence.run(task, "build", build, REPO, env, timeout=b3.PROCESS_TIMEOUT)
            for backend, group in module_report.items():
                image = task / ("workload.xiaoc" if backend == "vm" else f"o{backend[-1]}{b3.EXE}")
                if not image.is_file() or (backend != "vm" and build_exit):
                    group["sizes"][kib] = {"status": "build_failed", "exit": build_exit}
                    continue
                command = [str(runner), "vm", str(image), str(MASK), imports] if backend == "vm" else [str(image)]
                allowance = RSS_ACCEPTED_ALLOWANCE.get((args.target, module, kib), 0)
                samples = [sample(task / backend / str(i + 1), command, sample_env, module,
                                  backend, calls, allowance)
                           for i in range(BUDGET["independent_processes"])]
                status = all(item["passed"] for item in samples)
                group["sizes"][kib] = {
                    "status": "passed" if status else "failed",
                    "image": evidence.descriptor(image, root),
                    "batches": [evidence.descriptor(path, root)
                                for path in sorted((task / backend).glob("*/batch.json"))],
                    "median_ns_per_iteration": median([item["ns_per_iteration"] for item in samples])
                    if all("ns_per_iteration" in item for item in samples) else None,
                    "median_ns_per_timed_call": median([item["ns_per_timed_call"] for item in samples])
                    if all("ns_per_timed_call" in item for item in samples) else None,
                }
                print(f"{module}/{kib}KiB/{backend}: {group['sizes'][kib]['status']}", flush=True)
        for backend, group in module_report.items():
            sizes = group["sizes"]
            ratios = {}
            for small, large in JUDGED_PAIRS[module]:
                denominator, numerator = (sizes[k].get("median_ns_per_iteration") for k in (small, large))
                ratio = numerator / denominator if numerator and denominator else None
                ratios[f"{small}->{large}"] = {
                    "ratio": ratio,
                    "passed": ratio is not None and ratio <= DOUBLING_MAX[backend],
                    "limit": DOUBLING_MAX[backend],
                }
            group["doubling"] = ratios
            group["passed"] = (all(entry["status"] == "passed" for entry in sizes.values())
                               and all(entry["passed"] for entry in ratios.values()))
    stable = (before == evidence.source_snapshot(SOURCE_PATHS)
              and controlled == tutorials.tutorials.controlled_native(env, args.runtime_build_log.resolve())
              and artifacts == [evidence.descriptor(path, root) for path in (runner, vm_runtime, worker)])
    return {"target": args.target, "identity_unchanged": stable, "modules": report,
            "passed": stable and all(group["passed"] for module in report.values() for group in module.values())}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=tutorials.tutorials.TARGETS, required=True)
    parser.add_argument("--runtime-build-log", type=Path, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    try:
        report = run(args, root)
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        print(f"B7 性能门禁：{error}", file=sys.stderr)
        report = {"target": args.target, "passed": False, "error": str(error)}
    evidence.write_json(root / "performance.json", {"schema": 1, "budget": BUDGET, **report})
    return int(not report["passed"])


if __name__ == "__main__":
    raise SystemExit(main())
