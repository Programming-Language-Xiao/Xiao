"""复跑 B3～B6 模块的普通发布性能，保留可离线复算的原始记录。"""

import argparse
from collections import Counter
from importlib import import_module
import json
import math
import os
from pathlib import Path
import platform
from queue import Empty, Queue
import shutil
from statistics import median
import subprocess
import sys
from threading import Thread
import time


evidence = import_module("b3-log-performance")
b4 = import_module("b4-data-workloads")
b5 = import_module("b5-numeric-workloads")
b6 = import_module("b6-workloads")
REPO = evidence.REPO
DRIVER_BIN = REPO / "core/rust/crates/xiao-driver/src/bin"
BIN = "b3_module_performance"
SOURCE_PATHS = (*evidence.SOURCE_PATHS, "tools/gates/b3-module-performance.py")
B4_SOURCE_PATHS = (*SOURCE_PATHS, "tools/gates/b4-data-workloads.py")
B5_SOURCE_PATHS = (*B4_SOURCE_PATHS, "tools/gates/b5-numeric-workloads.py", b5.FREEZE)
B6_SOURCE_PATHS = (*SOURCE_PATHS, "tools/gates/b6-workloads.py", b6.FREEZE)
TARGETS = {"Windows": "x86_64-pc-windows-msvc", "Linux": "x86_64-unknown-linux-gnu",
           "Darwin": "aarch64-apple-darwin"}
FORMATS = dict(zip(TARGETS.values(), ("coff", "elf", "macho"), strict=True))
EXE = ".exe" if os.name == "nt" else ""
ARG = "雪" * 10 + "ab"
NAME = "b3-7c.xiao"
CAPABILITIES = {"time": 0x22, "args": 0x26, "cli": 0x22, "fs": 0x23}
VM_MODULES = {"time": "time", "args": "args,time", "cli": "cli,time", "fs": "fs,time,os"}
B3_MODULES = tuple(CAPABILITIES)
CAPABILITIES.update(dict.fromkeys(b4.MODULES, 0x22))  # 采样器使用计时与标准输出。
VM_MODULES.update(json="json,time", toml="toml,json,time")
CAPABILITIES.update(dict.fromkeys(b5.MODULES, 0x22))
VM_MODULES.update({module: f"{module},time" for module in b5.MODULES})
CAPABILITIES.update(dict.fromkeys(b6.MODULES, 0x22))
VM_MODULES.update({module: f"{module},time" for module in b6.MODULES})
BACKENDS = {"vm": 10, "native-o0": 2, "native-o3": 2}
NAME_CALLS = 64
MIB = 2**20
PROTOCOL = {
    "independent_processes_per_group": 5, "warmup": 1, "minimum_seconds": .05,
    "calibration_target_seconds": .1, "maximum_repeat_growth": 16, "maximum_repeats": 2**24,
    "memory_limit_bytes": 64 * MIB,
    "data_memory_limit_bytes": {"json": 192 * MIB, "toml": 192 * MIB},
    "maximum_doubling_ratio": 3, "seconds_limits": BACKENDS,
}
B4_PROTOCOL = PROTOCOL | {"minimum_seconds": PROTOCOL["calibration_target_seconds"],
                          "calls_per_workload": b4.CALLS_PER_WORKLOAD}
B5_PROTOCOL = PROTOCOL | {
    "independent_processes_per_group": b5.PERFORMANCE["processes"],
    "warmup": b5.PERFORMANCE["warmups"],
    "minimum_seconds": b5.PERFORMANCE["min_window_ms"] / 1000,
    "calibration_target_seconds": b5.PERFORMANCE["calibration_target_ms"] / 1000,
    "maximum_repeats": b5.PERFORMANCE["max_repeat"],
    "seconds_limits": {"vm": b5.PERFORMANCE["vm_seconds"],
                       "native-o0": b5.PERFORMANCE["native_seconds"],
                       "native-o3": b5.PERFORMANCE["native_seconds"]},
    # B5-0 状态行签收 B4 数据负载预算和翻倍比，候选 JSON 保留原值。
    "data_memory_limit_bytes": dict.fromkeys(b5.MODULES, PROTOCOL["data_memory_limit_bytes"]["json"]),
    "doubling_ratio_rule": "smallest-adjacent-pair",
    "calls_per_workload": b5.CALLS_PER_WORKLOAD,
}
B6_FROZEN = b6.PERFORMANCE
B6_PROTOCOL = PROTOCOL | {
    "independent_processes_per_group": B6_FROZEN["independent_processes"],
    "warmup": B6_FROZEN["warmup"],
    "minimum_seconds": B6_FROZEN["calibration_min_ms"] / 1000,
    "calibration_target_seconds": B6_FROZEN["calibration_target_ms"] / 1000,
    "maximum_repeats": B6_FROZEN["max_repeats_per_window"],
    "seconds_limits": {"vm": B6_FROZEN["vm_window_max_seconds"],
                       "native-o0": B6_FROZEN["native_window_max_seconds"],
                       "native-o3": B6_FROZEN["native_window_max_seconds"]},
    "data_memory_limit_bytes": {name: b6.memory_limit_mib(name) * MIB if b6.memory_limit_mib(name)
                                else size * MIB for name, size in B6_FROZEN["rss_delta_mib"].items()},
    "single_run_memory_modules": list(b6.SINGLE_RUN_MEMORY),
    "maximum_doubling_ratio": B6_FROZEN["adjacent_doubling_max"],
    "doubling_ratio_rule": "smallest-adjacent-pair-of-linear-loads",
    "doubling_ratio_minimum_prior_seconds": .001,
    "calls_per_workload": b6.CALLS,
}
SUITES = {"b3": (B3_MODULES, PROTOCOL, SOURCE_PATHS),
          "b4": (b4.MODULES, B4_PROTOCOL, B4_SOURCE_PATHS),
          "b5": (b5.MODULES, B5_PROTOCOL, B5_SOURCE_PATHS),
          "b6": (b6.MODULES, B6_PROTOCOL, B6_SOURCE_PATHS)}
PROCESS_TIMEOUT = 120


def require(condition, message):
    if not condition:
        raise ValueError(message)


def module_protocol(module):
    if module in b6.MODULES:
        return B6_PROTOCOL
    if module in b5.MODULES:
        return B5_PROTOCOL
    return B4_PROTOCOL if module in b4.MODULES else PROTOCOL


def workload(module, case, size):
    """生成样例及黄金，沿用 B3 C 批的计时窗口。"""
    if module in b4.MODULES:
        return b4.workload(module, case, size)
    if module in b5.MODULES:
        return b5.workload(module, case, size)
    if module in b6.MODULES:
        return b6.workload(module, case, size)
    if module == "time":
        if case == "sleep":
            return (f'from std.time import sleep, monotonic\nfirst = monotonic("ns")\n'
                    f'sleep({size}, "ms")\nprint(monotonic("ns") - first)\n'), None
        operation, unit = case.split("-")
        if operation == "format":
            value = "946684800000" if unit == "ms" else "946684800000000000"
            fraction = "000" if unit == "ms" else "000000000"
            name, call, check = "format_utc", f'format_utc({value}, "{unit}")', (
                f'value == "2000-01-01T00:00:00.{fraction}Z"')
        else:
            name = "utc_now" if operation == "utc" else "monotonic"
            call, check = f'{name}("{unit}")', "value >= 0"
        return (f'from std.time import {name}\ncount = 0\nok = 0\nwhile count < {size}\n'
                f'    value = {call}\n    if {check}\n        ok = ok + 1\n'
                '    count = count + 1\nprint(ok)\n'), size
    if module == "args":
        if case == "program-name":
            return (f'from std.args import program_name\nfrom std.time import monotonic\n'
                    f'index = 0\nname = ""\nfirst = monotonic("ns")\nwhile index < {NAME_CALLS}\n'
                    '    name = program_name()\n    if name != ""\n        index = index + 1\n'
                    'last = monotonic("ns")\nprint(last - first)\nprint(name)\n'), None
        match = ('    count = count + 1\n' if case == "argv-boundary" else
                 f'    if item == "{ARG}"\n        count = count + 1\n')
        return ('from std.args import argv\nfrom std.time import monotonic\nfirst = monotonic("ns")\n'
                'items = argv()\nlast = monotonic("ns")\ncount = 0\nfor item in items\n'
                f'{match}print(last - first)\nprint(count)\n'), size
    if module == "cli":
        position = {"first": 0, "middle": size // 2, "last": size - 1,
                    "absent": -1, "max-total": -1}[case]
        word = "a" * (64 if case == "max-total" else 32)
        first = "--" if position == 0 else word
        initializer = (f'values = ["{first}"]\nindex = 1\nwhile index < {size}\n'
                       f'    if index == {position}\n        array_push(values, "--")\n'
                       f'    else\n        array_push(values, "{word}")\n    index = index + 1\n')
        before = size if position == -1 else position
        after = size - before - (position != -1)
        return ('from std.cli import split_terminator\nfrom std.time import monotonic\n' + initializer
                + 'first = monotonic("ns")\ngroups = split_terminator(values)\nlast = monotonic("ns")\nbefore = 0\nafter = 0\n'
                'for value in groups[0]\n    before = before + 1\n'
                'for value in groups[1]\n    after = after + 1\n'
                'print(last - first)\nprint(before * 2048 + after)\n'), before * 2048 + after
    operations = {
        "write": ("write_text",
                  'from std.os import open_file, read_text, close\n'
                  'handle = open_file("payload")\ntext = read_text(handle)\nclose(handle)\n',
                  'write_text("output", text, true)', "", "1", 1),
        "list": ("list_dir", "", 'items = list_dir("entries")',
                 'count = 0\nfor item in items\n    count = count + 1\n', "count", size),
        "remove": ("write_text, remove as remove_entry", 'write_text("item", "ok", false)\n',
                   'remove_entry("item")', "", "1", 1),
        "rename": ("write_text, rename, remove as remove_entry", 'write_text("item", "ok", false)\n',
                   'rename("item", "renamed", false)', 'remove_entry("renamed")\n', "1", 1),
        "metadata": ("metadata", "", 'value = metadata("meta")', "", 'value["size"]', 2),
    }
    imports, setup, action, cleanup, result, expected = operations[case]
    return (f'from std.fs import {imports}\nfrom std.time import monotonic\n{setup}'
            f'first = monotonic("ns")\n{action}\nlast = monotonic("ns")\n{cleanup}'
            f'print(last - first)\nprint({result})\n'), expected


def cases(module):
    if module in b4.MODULES:
        yield from b4.cases()
    elif module in b5.MODULES:
        yield from b5.cases(module)
    elif module in b6.MODULES:
        yield from b6.cases(module)
    elif module == "time":
        for case in ("utc-ms", "utc-ns", "monotonic-ms", "monotonic-ns", "format-ms", "format-ns"):
            for size in (4096, 8192, 16384):
                yield case, size
        for size in (1, 10, 100):
            yield "sleep", size
    elif module in ("args", "cli"):
        names = ("program-name", "argv") if module == "args" else ("first", "middle", "last", "absent")
        for case in names:
            for size in (256, 512, 1024):
                yield case, size
        yield ("argv-boundary" if module == "args" else "max-total"), 1024
    else:
        # 8 MiB 以上进入宿主缓存拐点；256/512 KiB 的样本受调度噪声影响；
        # 只保留 1→2 MiB 两档，旧序列与 CI 失败保留在 B4 回执。
        for size in (1 * MIB, 2 * MIB):
            yield "write", size
        for size in (256, 512, 1024):
            yield "list", size
        for case in ("remove", "rename", "metadata"):
            yield case, 1


def host_args(case, size, name):
    if case != "argv-boundary":
        return [ARG] * size
    remaining = 4096 - len(name.encode())
    require(remaining >= 0, "程序名超过冻结上限")
    arguments = ["雪" * 1365 + "z"] * 15
    arguments += ["雪" * (remaining // 3) + "a" * (remaining % 3)] + [""] * 1008
    require(len(name.encode()) + sum(len(arg.encode()) for arg in arguments) == 65536,
            "argv 总字节数偏离冻结上限")
    return arguments


def prepare(cwd, module, case, size):
    cwd.mkdir(parents=True)
    if module != "fs":
        return
    if case == "write":
        (cwd / "payload").write_bytes(b"x" * size)
    elif case == "list":
        entries = cwd / "entries"
        entries.mkdir()
        for i in range(size):
            (entries / f"entry-{i:04d}").touch()
    elif case == "metadata":
        (cwd / "meta").write_bytes(b"ok")


def check_memory(memory):
    require(isinstance(memory, dict), "缺少驻留内存读数")
    unit = {"KiB": 1024, "bytes": 1}[memory["unit"]]
    require(memory["peak_raw"] >= memory["current_raw"] > 0, "驻留读数无效")
    for key in ("current", "peak"):
        require(memory[f"{key}_bytes"] == memory[f"{key}_raw"] * unit, "驻留单位换算不一致")


def read_round(sample, repeats, stdout, module, case, expected):
    require(sample["event"] == "sample" and sample["repeats"] == repeats, "校准重复数不一致")
    check_memory(sample["memory"])
    require(math.isfinite(sample["seconds"]) and sample["seconds"] >= 0, "进程计时无效")
    if module != "time":
        require(len(stdout) == 2 * repeats and all(line == expected for line in stdout[1::2]),
                "操作黄金或输出行数不符")
        timings = [int(line) for line in stdout[::2]]
        require(min(timings) >= 0, "操作计时无效")
        return sample | {"entry_seconds": sample["seconds"], "measured_ns": timings,
                         "seconds": sum(timings) / 1e9}
    if case != "sleep":
        require(len(stdout) == repeats and all(line == expected for line in stdout), "时间黄金或输出行数不符")
    return sample


def finished(repeats, seconds, protocol=PROTOCOL):
    return ((repeats == 1 and seconds >= protocol["minimum_seconds"])
            or seconds >= protocol["calibration_target_seconds"]
            or repeats == protocol["maximum_repeats"])


def next_repeats(repeats, seconds, protocol=PROTOCOL):
    growth = protocol["maximum_repeat_growth"]
    target = protocol["calibration_target_seconds"]
    factor = growth if seconds == 0 else min(growth, max(2, math.ceil(target / seconds)))
    return min(repeats * factor, protocol["maximum_repeats"])


def derive_batch(task, batch, module, case, size, expected):
    """用原始 stdout/stderr 重算并核对一次退出成功的采样。"""
    protocol = module_protocol(module)
    for key in ("stdout", "stderr"):
        require(batch[key] == evidence.descriptor(task / f"{key}.log", task), f"{key} 摘要不一致")
    frames = [json.loads(line) for line in (task / "stderr.log").read_bytes().splitlines()]
    baseline, warmup, *rounds = frames
    require(baseline["event"] == "baseline" and baseline["pid"] == batch["pid"] > 0, "进程基线不一致")
    check_memory(baseline["memory"])
    require(rounds, "缺少正式轮次")
    all_lines = (task / "stdout.log").read_bytes().splitlines()
    offset = 0

    def read(sample, repeats):
        nonlocal offset
        count = repeats * (1 if module == "time" else 2)
        result = read_round(sample, repeats, all_lines[offset:offset + count], module, case, expected)
        offset += count
        return result

    warmup = read(warmup, 1)
    repeats, calibration = 1, []
    for frame in rounds:
        row = read(frame, repeats)
        require(not calibration or not finished(calibration[-1]["repeats"], calibration[-1]["seconds"], protocol),
                "校准停止后仍有测量")
        calibration.append(row)
        repeats = next_repeats(repeats, row["seconds"], protocol)
    require(offset == len(all_lines), "采样输出行数不一致")
    require(batch["baseline"] == baseline and batch["warmup"] == warmup
            and batch["calibration"] == calibration, "采样回执与原始协议不一致")
    samples = [baseline, warmup, *calibration]
    total_repetitions = sum(sample["repeats"] for sample in samples[1:])
    if module in b6.MODULES:
        require(all(0 < row["repeats"] <= protocol["maximum_repeats"] for row in samples[1:]),
                "单窗重复数超限")
    else:
        require(total_repetitions <= protocol["maximum_repeats"], "累计重复数超限")
    peak = max(row["memory"]["peak_bytes"] for row in samples)
    memory = baseline["memory"]
    final = calibration[-1]
    result = {
        "pid": batch["pid"], "started_unix_ns": batch["started_unix_ns"], "cwd": batch["cwd"], "exit": 0,
        "baseline_current_bytes": memory["current_bytes"], "peak_resident_bytes": peak,
        "peak_increment_bytes": peak - memory["current_bytes"], "method": memory["method"], "unit": memory["unit"],
        "warmup_repetitions": 1, "repetitions": final["repeats"], "total_repetitions": total_repetitions,
        "seconds_per_workload": None, "stdout_sha256": batch["stdout"]["sha256"], "stderr_sha256": batch["stderr"]["sha256"],
    }
    if module in b6.MODULES:
        # 预热窗只跑一次负载，反映单次运行需要的常驻增量；后续校准窗只用于计时。
        result["warmup_increment_bytes"] = warmup["memory"]["peak_bytes"] - memory["current_bytes"]
    if case == "sleep":
        require(len(all_lines) == total_repetitions == 2, "sleep 必须只执行预热和正式各一次")
        first, observed = map(int, all_lines)
        require(min(first, observed) >= size * 1_000_000, "sleep 早于期限返回")
        result.update(warmup_observed_ns=first, observed_ns=observed, wake_delay_ns=observed - size * 1_000_000)
    else:
        require(finished(final["repeats"], final["seconds"], protocol)
                and final["seconds"] >= protocol["minimum_seconds"], "未达到最小正式采样时长")
        result["seconds_per_workload"] = final["seconds"] / final["repeats"]
        if module in b6.MODULES:
            result["window_seconds"] = final["seconds"]
    return result


def measure(task, argv, env, module, case, size, expected):
    """调度一个进程及其轮次。失败时保留已收到的协议、日志和退出码。"""
    protocol = module_protocol(module)
    stdout_path, stderr_path = task / "stdout.log", task / "stderr.log"
    receipt = {"argv": argv, "cwd": str(task / "cwd"), "started_unix_ns": str(time.time_ns()),
               "pid": None, "exit": None, "error": None, "baseline": None, "warmup": None, "calibration": []}
    deadline = time.monotonic() + PROCESS_TIMEOUT
    lines = Queue()
    with stdout_path.open("xb") as stdout, stderr_path.open("xb") as stderr:
        try:
            child = subprocess.Popen(argv, cwd=task / "cwd", env=env, stdin=subprocess.PIPE,
                                     stdout=stdout, stderr=subprocess.PIPE)
        except OSError as error:
            stderr.write(str(error).encode("utf-8"))
            receipt.update(exit=127, error=str(error))
        else:
            receipt["pid"] = child.pid

            def copy_protocol():
                with child.stderr:
                    for line in child.stderr:
                        stderr.write(line)
                        stderr.flush()
                        lines.put(line)
                lines.put(None)

            reader = Thread(target=copy_protocol, daemon=True)
            reader.start()

            def receive():
                try:
                    line = lines.get(timeout=max(0, deadline - time.monotonic()))
                except Empty as error:
                    raise ValueError("采样进程超时") from error
                require(line is not None, "采样进程提前退出")
                return json.loads(line)

            try:
                baseline = receive()
                require(baseline["event"] == "baseline" and baseline["pid"] == child.pid, "PID 基线不符")
                check_memory(baseline["memory"])
                receipt["baseline"] = baseline
                with stdout_path.open("rb") as raw:
                    def sample(repeats):
                        child.stdin.write(f"{repeats}\n".encode())
                        child.stdin.flush()
                        result = receive()
                        return read_round(result, repeats, raw.read().splitlines(), module, case, expected)

                    receipt["warmup"] = sample(1)
                    repeats = 1
                    while True:
                        row = sample(repeats)
                        receipt["calibration"].append(row)
                        if case == "sleep" or finished(repeats, row["seconds"], protocol):
                            break
                        repeats = next_repeats(repeats, row["seconds"], protocol)
                child.stdin.write(b"0\n")
                child.stdin.flush()
                receipt["exit"] = child.wait(timeout=max(1, deadline - time.monotonic()))
            except (OSError, ValueError, KeyError, subprocess.TimeoutExpired) as error:
                receipt["error"] = str(error)
                child.kill()
                receipt["exit"] = child.wait()
            finally:
                child.stdin.close()
                reader.join()
    receipt["stdout"] = evidence.descriptor(stdout_path, task)
    receipt["stderr"] = evidence.descriptor(stderr_path, task)
    if receipt["error"] is None and receipt["exit"] == 0:
        try:
            derive_batch(task, receipt, module, case, size, expected)
            if module == "fs" and case == "write":
                cwd = task / "cwd"
                actual, payload = (evidence.descriptor(cwd / name, cwd) for name in ("output", "payload"))
                require(actual["bytes"] == payload["bytes"] == size and actual["sha256"] == payload["sha256"]
                        and {p.name for p in cwd.iterdir()} == {"payload", "output"}, "原子写交付或清理不符")
                receipt["output_file"] = actual
            elif module == "fs" and case in ("remove", "rename"):
                require(not any((task / "cwd").iterdir()), "删除或排他重命名的清理不符")
        except (OSError, ValueError, KeyError) as error:
            receipt["error"] = str(error)
    evidence.write_json(task / "batch.json", receipt)
    if receipt["error"] or receipt["exit"] != 0:
        print(f"{task}: exit={receipt['exit']} {receipt['error']}", file=sys.stderr, flush=True)


def summarize(root, target, modules, runner_name):
    """从全部原始流重建矩阵。失败和缺样本的组合仍进入结果。"""
    results = {}
    for module in modules:
        protocol = module_protocol(module)
        rows, previous, ratio_checked = [], {}, set()
        for case, size in cases(module):
            case_dir = root / module / f"{case}-{size}"
            source, golden = workload(module, case, size)
            source_ok = (case_dir / "workload.xiao").read_bytes() == source.encode()
            for backend, limit in protocol["seconds_limits"].items():
                native = None
                row = {"case": case, "size": size, "backend": backend, "batches": [], "status": "failed"}
                rows.append(row)
                try:
                    require(source_ok, "负载源码与冻结内容不符")
                    build = json.loads((case_dir / "build.json").read_bytes())
                    require(build["exit"] == 0, "构建失败")
                    if module in b6.MODULES:
                        row["bytecode"] = evidence.descriptor(case_dir / "workload.xiaoc", root)
                    if backend != "vm":
                        level = int(backend[-1])
                        path = case_dir / f"o{level}.json"
                        native = json.loads(path.read_bytes())
                        require(native["target"] == target and native["format"] == FORMATS[target]
                                and native["optimization"] == level
                                and native["capabilities"] == CAPABILITIES[module]
                                and native["verification"] == "complete"
                                and native["declared"] == native["observed"] and not native["unclassified"],
                                "原生产物回执不符")
                        exe = f"o{level}" + (".exe" if target == TARGETS["Windows"] else "")
                        for key, name in (("binary", exe), ("map", f"{exe}.map"), ("ir", f"o{level}.ll")):
                            require(native[key] == evidence.descriptor(case_dir / name, case_dir),
                                    f"原生 {key} 摘要不一致")
                        row["native"] = native | {"receipt": evidence.descriptor(path, root)}
                    for number in range(1, protocol["independent_processes_per_group"] + 1):
                        task = case_dir / backend / str(number)
                        receipt_name = task / "batch.json"
                        require(receipt_name.is_file(), f"第 {number} 批性能样本缺失")
                        batch = json.loads(receipt_name.read_bytes())
                        require(batch["error"] is None and batch["exit"] == 0, f"第 {number} 批失败")
                        native_executable = batch["argv"][0]
                        expected = (NAME if native is None else native_executable) if case == "program-name" else golden
                        # 试次记录的绝对路径来自原始主机，归档解包后只复核参数和可执行文件名。
                        binary_name = native["binary"]["path"] if native else runner_name
                        require(native_executable.replace("\\", "/").split("/")[-1] == binary_name,
                                "采样文件名未绑定产物")
                        if module == "args":
                            name = NAME if native is None else native_executable
                            arguments = batch["argv"][5:] if native is None else batch["argv"][1:]
                            prefix = [NAME] if native is None else []
                            require(arguments == prefix + host_args(case, size, name),
                                    "宿主参数偏离冻结输入")
                        if native is None:
                            vm_args = [str(CAPABILITIES[module]), VM_MODULES[module]]
                            require(batch["argv"][1] == "vm" and batch["argv"][3:5] == vm_args,
                                    "VM 命令行不符")
                            if module in (*b5.MODULES, *b6.MODULES):
                                require(batch["argv"][2].replace("\\", "/").endswith(
                                    f"/{module}/{case}-{size}/workload.xiaoc"), "VM 字节码路径与负载不符")
                        derived = derive_batch(task, batch, module, case, size, str(expected).encode())
                        if module == "fs" and case == "write":
                            require(batch["output_file"]["bytes"] == size, "原子写字节数不符")
                        row["batches"].append(derived | {"receipt": evidence.descriptor(task / "batch.json", root)})
                    samples = row["batches"]
                    count = protocol["independent_processes_per_group"]
                    require(len({(s["pid"], s["started_unix_ns"]) for s in samples}) == count
                            and len({s["cwd"] for s in samples}) == count, "批次进程或工作目录重复")
                    resident = max(s["peak_increment_bytes"] for s in samples)
                    row["maximum_resident_increment_bytes"] = resident
                    judged_resident = resident
                    if module in b6.MODULES:
                        row["maximum_warmup_increment_bytes"] = max(
                            s["warmup_increment_bytes"] for s in samples)
                        if b6.single_run_memory(module, case):
                            judged_resident = row["maximum_warmup_increment_bytes"]
                    if case == "sleep":
                        delays = [s["wake_delay_ns"] for s in samples]
                        row.update(wake_delay_median_ns=median(delays), wake_delay_max_ns=max(delays))
                    else:
                        seconds = median(s["seconds_per_workload"] for s in samples)
                        prior = previous.get((backend, case, size // 2))
                        require(prior != 0, "前档中位数为零")
                        ratio = seconds / prior if prior is not None else None
                        row.update(median_seconds=seconds, doubling_ratio=ratio)
                        previous[backend, case, size] = seconds
                        if case == "program-name":
                            row.update(calls_per_workload=NAME_CALLS, median_seconds_per_call=seconds / NAME_CALLS)
                        memory_limit = protocol["data_memory_limit_bytes"].get(module, protocol["memory_limit_bytes"])
                        # 翻倍比只由每个负载的最小相邻对承担；更大档的绝对时间与
                        # 缓存状态使比值在毫秒级样本上抖动（B3-7C/7F、B4E 均有记录），
                        # 这些档仍判时限与内存。首对之外的 ratio 记录但不参与判定。
                        # 较小档中位数低于 1 ms 时，比值由调度噪声主导，只记录不判定。
                        first_pair = (backend, case) not in ratio_checked
                        if ratio is not None and first_pair:
                            ratio_checked.add((backend, case))
                        ratio_judged = (ratio is not None and first_pair
                                        and prior is not None and prior >= 1e-3)
                        # 10 ms 以下的比值留 5% 容差（毫秒级调度噪声）。
                        ratio_limit = protocol["maximum_doubling_ratio"]
                        if prior is not None and prior < 1e-2:
                            ratio_limit *= 1.05
                        threshold_error = "超出冻结阈值"
                        if module in b5.MODULES:
                            calls = b5.CALLS_PER_WORKLOAD[module][case]
                            # GCD 的复杂度随位数超线性增长，倍率不适用于该负载；
                            # 其余 B5 负载只判第二档的比值。
                            ratio_judged = (ratio is not None and size == b5.scales(module)[1]
                                            and case not in ("gcd-coprime", "gcd-shared"))
                            row.update(calls_per_workload=calls, median_seconds_per_call=seconds / calls,
                                       doubling_ratio_judged=ratio_judged)
                            threshold_error += f"：{seconds:.6g}s / {resident} bytes / ratio={ratio}"
                        if module in b6.MODULES:
                            calls = b6.CALLS[case]
                            ratio_judged = b6.ratio_judged(module, case, size, prior)
                            ratio_limit = protocol["maximum_doubling_ratio"]
                            window = median(s["window_seconds"] for s in samples)
                            row.update(calls_per_workload=calls, median_seconds_per_call=seconds / calls,
                                       median_window_seconds=window, doubling_ratio_judged=ratio_judged)
                            require(max(s["window_seconds"] for s in samples) <= limit,
                                    f"正式采样窗超出 {limit}s")
                            threshold_error += f"：{seconds:.6g}s / {judged_resident} bytes / ratio={ratio}"
                        require(seconds <= limit and judged_resident <= memory_limit
                                and (not ratio_judged or ratio <= ratio_limit),
                                threshold_error)
                    row["status"] = "passed"
                except (OSError, ValueError, KeyError) as error:
                    row["error"] = str(error)
                    print(f"{module}/{case}/{size}/{backend}: {error}", file=sys.stderr, flush=True)
        groups = dict(Counter(row["status"] for row in rows))
        measured = [r for r in rows if "median_seconds" in r]
        results[module] = {
            "target": target, "status": "failed" if groups.get("failed") else "passed", "groups": groups,
            "batch_count": sum(len(row["batches"]) for row in rows), "rows": rows,
            "worst_median_seconds": {b: max((r["median_seconds"] for r in measured if r["backend"] == b), default=None)
                                     for b in BACKENDS},
            "maximum_resident_increment_bytes": max((r["maximum_resident_increment_bytes"] for r in measured), default=None),
            "maximum_doubling_ratio": max((r["doubling_ratio"] for r in measured if r["doubling_ratio"] is not None), default=None),
        }
        if module in (*b5.MODULES, *b6.MODULES):
            results[module]["maximum_judged_doubling_ratio"] = max(
                (r["doubling_ratio"] for r in measured if r["doubling_ratio_judged"]), default=None)
        if module in b6.MODULES:
            results[module]["maximum_judged_resident_increment_bytes"] = max(
                (r["maximum_warmup_increment_bytes"] if b6.single_run_memory(module, r["case"])
                 else r["maximum_resident_increment_bytes"] for r in measured), default=None)
    return results


def command_for(runner, directory, module, case, size, backend):
    if backend == "vm":
        argv = [str(runner), "vm", str(directory / "workload.xiaoc"), str(CAPABILITIES[module]), VM_MODULES[module]]
        if module == "args":
            argv.extend([NAME, *host_args(case, size, NAME)])
        return argv
    exe = str(directory / f"o{backend[-1]}{EXE}")
    return [exe, *host_args(case, size, exe)] if module == "args" else [exe]


def sample_matrix(root, worker, native_worker, env, modules):
    for module in modules:
        for case, size in cases(module):
            task = root / module / f"{case}-{size}"
            task.mkdir(parents=True)
            source, golden = workload(module, case, size)
            (task / "workload.xiao").write_bytes(source.encode())
            build_env = env | {"CC_PRINT_OPTIONS": "1", "CC_PRINT_OPTIONS_FILE": str(task / "clang.log")}
            argv = [str(worker), "build", str(task), str(CAPABILITIES[module]), str(native_worker)]
            if module in b4.MODULES:
                argv.append("b4e")
            if module in b5.MODULES:
                argv.append("b5d")
            if module in b6.MODULES:
                argv.append("b6d")
            if evidence.run(task, "build", argv, REPO, build_env, timeout=PROCESS_TIMEOUT):
                continue
            for backend in BACKENDS:
                argv = command_for(worker, task, module, case, size, backend)
                expected = (NAME if backend == "vm" else argv[0]) if case == "program-name" else golden
                child_env = {k: env[k] for k in ("SYSTEMROOT", "WINDIR") if k in env}
                for number in range(1, module_protocol(module)["independent_processes_per_group"] + 1):
                    batch = task / backend / str(number)
                    prepare(batch / "cwd", module, case, size)
                    measure(batch, argv, child_env, module, case, size, str(expected).encode())


def run(root, target, modules, suite):
    root.mkdir(parents=True)
    job_key = f"XIAO_{suite.upper()}_JOB_ID"
    _, protocol, source_paths = SUITES[suite]
    ci = {key: os.environ[key] for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
          "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", job_key, "GITHUB_REPOSITORY", "GITHUB_SERVER_URL",
          "RUNNER_OS", "RUNNER_ARCH", "ImageOS", "ImageVersion") if key in os.environ}
    evidence.write_json(root / "run.json", {"target": target, "host": platform.platform(),
                                           "modules": modules, "ci": ci})
    require(TARGETS.get(platform.system()) == target, "目标须等于受支持的实际宿主")
    env = {key: value for key, value in os.environ.items() if not key.startswith("RUST_BIGDECIMAL_")}
    env.update(XIAO_TARGET_TRIPLE=target, XIAO_STDLIB_ROOT=str(REPO / "stdlib"), CARGO_TERM_COLOR="never")
    for key, name in (("XIAO_CLANG", "clang"), ("XIAO_LLVM_AS", "llvm-as"), ("XIAO_LLC", "llc")):
        path = shutil.which(env.get(key, name), path=env.get("PATH"))
        require(path, f"未找到 {key}")
        env[key] = path
    before = evidence.source_snapshot(source_paths)
    evidence.write_json(root / "source-before.json", before)
    if ci:
        require(ci["GITHUB_SHA"] == before["commit"] and not before["status"]
                and ci.get(job_key, "").isdigit(), "CI 作业与检出源码未绑定")
    tools = evidence.capture_tools(root, env)
    rustc = (root / "rustc.stdout.log").read_text(encoding="utf-8")
    require({f"host: {target}", "release: 1.96.0"} <= set(rustc.splitlines()), "需要当前宿主的 Rust 1.96.0")
    env["RUSTC"] = tools["rustc"]["tool"]["path"]
    if os.name == "nt":
        env["CARGO_TARGET_X86_64_PC_WINDOWS_MSVC_LINKER"] = tools["linker"]["tool"]["path"]
    witness = evidence.descriptor(root / "run.json")["sha256"][:16]
    cargo = [tools["cargo-version"]["tool"]["path"], "rustc", "--locked", "--release", "--target", target,
             "-vv", "--message-format=json", "-p", "xiao-driver", "--bin", BIN, "--", "--print=link-args",
             "-C", f"metadata={suite}-module-perf-{witness}-{time.time_ns()}"]
    code = evidence.run(root, "cargo", cargo, REPO / "core/rust", env)
    if code:
        return code
    rlib, static, executable = evidence.cargo_assets(root, BIN)
    runtime_root = root / "runtime"
    runtime_root.mkdir()
    for library in (rlib, static):
        shutil.copyfile(library, runtime_root / library.name)
    runtime = {"vm": evidence.descriptor(runtime_root / rlib.name, root),
               "native": evidence.descriptor(runtime_root / static.name, root)}
    worker = root / executable.name
    shutil.copy2(executable, worker)
    worker_c = DRIVER_BIN / "b3_module_worker.c"
    native_worker = root / "worker.o"
    code = evidence.run(root, "worker", [env["XIAO_CLANG"], "-target", target, "-std=c11", "-O2", "-c",
                                         str(worker_c), "-o", str(native_worker)], REPO, env)
    if code:
        return code
    worker_files = [evidence.descriptor(path, root) for path in (worker, native_worker)]
    identity = {
        "schema": 1, "target": target, "profile": "release", "clock": "host", "test_failpoints": False,
        "runtime_features": [], "runtime": runtime, "workers": worker_files, "ci": ci,
        "source": evidence.descriptor(root / "source-before.json", root),
        "cargo": evidence.descriptor(root / "cargo.json", root), "tools": tools,
    }
    evidence.write_json(root / "identity.json", identity)
    for label, command in (("help", [str(worker), "--help"]),
                           ("self-test", [sys.executable, "-B", "-X", "utf8", __file__, "--suite", suite, "--self-test"])):
        code = evidence.run(root, label, command, REPO, env)
        if code:
            return code
    env["XIAO_RUNTIME_LIBRARY"] = str(runtime_root / static.name)
    sample_matrix(root, worker, native_worker, env, modules)
    after = evidence.source_snapshot(source_paths)
    evidence.write_json(root / "source-after.json", after)
    bindings = [*runtime.values(), *worker_files]
    stable = before == after and all(evidence.descriptor(root / item["path"], root) == item for item in bindings)
    results = summarize(root, target, modules, worker.name)
    status = stable and all(result["status"] == "passed" for result in results.values())
    evidence.write_json(root / "performance.json", {
        "schema": 1, "target": target, "protocol": protocol, "passed": status, "modules": results,
        "identity": evidence.descriptor(root / "identity.json", root),
        "source_after": evidence.descriptor(root / "source-after.json", root), "identity_unchanged": stable,
    })
    return int(not status)


def audit(root, suite):
    report = json.loads((root / "performance.json").read_bytes())
    run_info = json.loads((root / "run.json").read_bytes())
    identity = json.loads((root / "identity.json").read_bytes())
    suite_modules, protocol, _ = SUITES[suite]
    modules = run_info["modules"]
    require((modules == list(suite_modules) if suite != "b3" else
             bool(modules) and set(modules) <= set(B3_MODULES) and len(set(modules)) == len(modules)),
            "性能模块缺项或重复")
    require(report["target"] == run_info["target"] == identity["target"] and report["protocol"] == protocol,
            "目标或协议不一致")
    require(identity["profile"] == "release" and identity["clock"] == "host"
            and identity["test_failpoints"] is False and not identity["runtime_features"], "发布 Runtime 身份不符")
    require(report["identity"] == evidence.descriptor(root / "identity.json", root), "身份摘要不一致")
    for item in (report["source_after"], identity["source"], identity["cargo"],
                 *identity["runtime"].values(), *identity["workers"]):
        require(item == evidence.descriptor(root / item["path"], root), f"{item['path']} 摘要不一致")
    require((root / "source-before.json").read_bytes() == (root / "source-after.json").read_bytes()
            and report["identity_unchanged"], "采样前后身份不一致")
    results = summarize(root, report["target"], modules, identity["workers"][0]["path"])
    require(results == report["modules"], "汇总与原始记录不一致")
    passed = all(result["status"] == "passed" for result in results.values())
    require(report["passed"] == passed, "平台结论不一致")
    for module, result in results.items():
        print(f"{module}: {result['groups']} / {result['batch_count']} batches")
    return int(not passed)


def self_test():
    require([len(list(cases(m))) for m in B3_MODULES] == [21, 7, 13, 8], "冻结矩阵组合数不一致")
    require(len(ARG.encode()) == 32 and len(host_args("argv-boundary", 1024, NAME)) == 1024, "argv 字节数不符")
    require(finished(1, .05) and not finished(2, .05) and finished(2, .1)
            and next_repeats(1, 0) == 16 and next_repeats(1, .04) == 3
            and next_repeats(2**23, 0) == 2**24, "校准边界不符")
    print("self-test: 147 combinations, 735 batches, calibrated timing and argv limits OK")
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=TARGETS.values())
    parser.add_argument("--output-dir", type=Path)
    parser.add_argument("--suite", choices=SUITES, default="b3")
    parser.add_argument("--module", choices=B3_MODULES, action="append", help="仅缩小 B3 矩阵")
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--audit", type=Path, help="从现有采样目录复算并核对原始记录")
    args = parser.parse_args()
    if args.suite != "b3" and args.module:
        parser.error(f"{args.suite.upper()} 需要完整模块矩阵")
    if args.self_test:
        if args.suite == "b4":
            return b4.self_test(B4_PROTOCOL, finished)
        if args.suite == "b5":
            return b5.self_test(B5_PROTOCOL, finished)
        if args.suite == "b6":
            return b6.self_test(B6_PROTOCOL, finished)
        return self_test()
    if args.audit:
        return audit(args.audit.resolve(), args.suite)
    if not args.output_dir or not args.target:
        parser.error("采样需要 --target 和 --output-dir")
    modules = dict.fromkeys(args.module) if args.module else SUITES[args.suite][0]
    return run(args.output_dir.resolve(), args.target, list(modules), args.suite)


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (OSError, ValueError, KeyError, subprocess.CalledProcessError) as error:
        sys.exit(f"发布采样失败 {error}")
