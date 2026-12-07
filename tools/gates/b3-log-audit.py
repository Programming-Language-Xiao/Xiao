"""只读复核 B3-5 日志证据，重算样本、发布身份、原生产物及 CI 尝试。"""

import argparse
import copy
import hashlib
import json
import math
from pathlib import Path, PurePosixPath
import re
import statistics
import struct
import subprocess
import sys
import tarfile


REPO = Path(__file__).resolve().parents[2]
HISTORY = REPO / "docs/DevDocs/assets/20o-b3/entry-20261128-b3-5/logs/d"
FIXTURES = REPO / "tests/fixtures/docs/log"
FROZEN = {
    "tutorial.xiao": (264, "d7ec578f5f0177355a04f054831a5d1aac1b7ab0c24757e05f494992eedf5a8b"),
    "tutorial.input.json": (41, "30cf24e7a51b3e75a7ccda7f6448818dcbd4acb0b84e939e9e7083eeb019f129"),
    "tutorial.stdout": (103, "267d7726181b9bd4d38d57e4edd26f853ba09ed8aa400db46b589b3c73c27146"),
}
ALIAS = "8e8097c106c0719b7cc568e6afc09c40c3dae0facc539a8f596dae6a02f01195"
PLATFORMS = {
    "Windows": ("x86_64-pc-windows-msvc", "coff", "working-set/peak-working-set", "bytes"),
    "Linux": ("x86_64-unknown-linux-gnu", "elf", "proc-vmrss-vmhwm", "KiB"),
    "macOS": ("aarch64-apple-darwin", "macho", "resident-size/getrusage-ru-maxrss", "bytes"),
}
VERSIONS = {"codegen": 33, "archive_index": [1, 1], "abi": 65561, "stdlib_interface": 1}
HISTORY_VERSIONS = {"codegen": 28, "archive_index": [1, 1], "abi": 65556, "stdlib_interface": 1}
BACKENDS = {"vm": (None, 10), "native-o0": (0, 2), "native-o3": (3, 2)}
SIZES = (256, 512, 1024)
MAX_REPEATS = 1 << 24
MESSAGE = b"0123456789abcdef" * 4
RECORD = re.compile(
    rb"[0-9]{4}-(?:0[1-9]|1[0-2])-(?:0[1-9]|[12][0-9]|3[01])T"
    rb"(?:[01][0-9]|2[0-3]):[0-5][0-9]:[0-5][0-9]\.[0-9]{3}Z INFO " + MESSAGE + rb"\n"
)
RECORD_BYTES = 95
MATRIX, DIGEST, OPT, DUPLICATE, MAP, ATTEMPT, PLATFORM, SAMPLE, IDENTITY, INPUT = range(10, 20)


class AuditError(Exception):
    """稳定退出码和引导定位原件的说明。"""

    def __init__(self, code, detail):
        super().__init__(detail)
        self.code = code


def require(condition, code, detail):
    if not condition:
        raise AuditError(code, detail)


def load(path):
    return json.loads(path.read_bytes())


def sha(data):
    return hashlib.sha256(data).hexdigest()


def bind(root, ref, expected=None, code=DIGEST):
    """验证归档相对路径、文件长度和摘要，不读取根目录外的内容。"""
    relative = ref["path"]
    path = (root / relative).resolve()
    require(path.is_relative_to(root.resolve()) and (expected is None or relative == expected),
            code, f"文件位置不符 {relative}，预期 {expected}")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    require(path.stat().st_size == ref["bytes"] and digest == ref["sha256"], code,
            f"文件摘要或字节数不符 {path}")
    return path


def unique(values, detail):
    require(len(set(values)) == len(values), DUPLICATE, f"内容或位置重复 {detail}")


def normalized(value):
    return value.replace("\\", "/")


def basename(value):
    return PurePosixPath(normalized(value)).name


def os_argument(value):
    """将 serde 的平台原始 OsString 解码为归档参数。"""
    if "Windows" in value:
        units = value["Windows"]
        return struct.pack(f"<{len(units)}H", *units).decode("utf-16-le")
    return bytes(value["Unix"]).decode("utf-8")


def command(root, ref, label, exits=(0,)):
    receipt = load(bind(root, ref, f"{label}.json"))
    require(receipt["exit"] in exits and receipt["argv"] and receipt["cwd"], IDENTITY, f"{label} 命令失败")
    stdout = bind(root, receipt["stdout"], f"{label}.stdout.log")
    stderr = bind(root, receipt["stderr"], f"{label}.stderr.log")
    return receipt, stdout, stderr


def frozen_golden(data):
    require((len(data), sha(data)) == FROZEN["tutorial.stdout"], DIGEST, "教程黄金字节摘要不符")


def binary_format(data, fmt):
    signatures = {"coff": b"MZ", "elf": b"\x7fELF", "macho": b"\xcf\xfa\xed\xfe"}
    require(data.startswith(signatures[fmt]), DIGEST, f"{fmt} 原生产物文件头不符")


def windows_map(binary, map_data, label):
    """从 PE 头和区段重算 MSVC map 中 log ABI 的虚拟地址。"""
    text = map_data.decode("utf-8", errors="replace")
    stamp = re.search(r"^\s*Timestamp is ([0-9a-fA-F]+)", text, re.MULTILINE)
    base = re.search(r"^\s*Preferred load address is ([0-9a-fA-F]+)", text, re.MULTILINE)
    symbol = re.search(r"^\s*([0-9a-f]+):([0-9a-f]+)\s+xiao_runtime_log_write\s+([0-9a-f]+)\s",
                       text, re.MULTILINE | re.IGNORECASE)
    require(stamp and base and symbol and "Publics by Value" in text, MAP, f"MSVC map 缺完整链接字段 {label}")
    pe, = struct.unpack_from("<I", binary, 0x3C)
    require(binary[pe:pe + 4] == b"PE\0\0", MAP, f"PE 签名错误 {label}")
    count, timestamp = struct.unpack_from("<HI", binary, pe + 6)
    opt_size, = struct.unpack_from("<H", binary, pe + 20)
    image_base, = struct.unpack_from("<Q", binary, pe + 48)
    segment, offset, address = (int(value, 16) for value in symbol.groups())
    require(int(stamp[1], 16) == timestamp and int(base[1], 16) == image_base and 1 <= segment <= count,
            MAP, f"PE 与 map 时间戳、基址或区段不符 {label}")
    size, rva = struct.unpack_from("<II", binary, pe + 24 + opt_size + (segment - 1) * 40 + 8)
    require(offset < size and address == image_base + rva + offset, MAP, f"PE 与 map 的 log 符号地址不符 {label}")


def verify_composition(report, fmt, versions):
    require(report["verification"].lower() == "complete" and report["object_format"] == fmt
            and report["declared"] == report["observed"] and not report["unclassified"]
            and "log" in report["observed"] and "xiao_runtime_log_write" in report["symbols"]
            and report["abi"] == versions["abi"] and report["stdlib_interface"] == versions["stdlib_interface"],
            IDENTITY, "产品级组件或 ABI 校验回执不符")


def cargo_identity(root, identity):
    receipt, stdout, stderr = command(root, identity["cargo"], "cargo")
    require(all(flag in receipt["argv"] for flag in ("--locked", "--release", "--print=link-args")),
            IDENTITY, "缺少普通发布 Cargo 构建和实际链接参数")
    stdout = stdout.read_bytes()
    events = [json.loads(line) for line in stdout.splitlines() if line.startswith(b'{"reason":')]
    for name in ("b3_log_performance", "xiao_runtime"):
        matching = [row for row in events if row.get("reason") == "compiler-artifact" and row["target"]["name"] == name]
        require(len(matching) == 1, IDENTITY, f"Cargo 编译事件缺失或重复 {name}")
        event = matching[0]
        profile = event["profile"]
        require(event["features"] == [] and profile["opt_level"] == "3"
                and profile["debug_assertions"] is False and profile["test"] is False,
                IDENTITY, f"{name} 未使用关闭 test-failpoints 的普通 release")
        if name == "b3_log_performance":
            require(event["executable"] == identity["vm_cargo_path"], IDENTITY, "VM 二进制与 Cargo 事件不匹配")
        else:
            require(set(event["filenames"]) == {item["cargo_path"] for item in identity["runtime"].values()},
                    IDENTITY, "Runtime 文件与 Cargo 编译事件不匹配")
    rlib = basename(identity["runtime"]["vm"]["cargo_path"]).encode()
    # cargo 在 MSYS 环境下会把 --extern 的值加单引号，这里容忍引号，不放宽到任意 extern。
    extern = re.compile(rb"--extern\s+'?xiao_runtime=")
    driver = [line for line in stderr.read_bytes().splitlines()
              if b"--crate-name b3_log_performance " in line and extern.search(line)]
    link = [line for line in stdout.splitlines() if not line.startswith(b'{"reason":') and rlib in line]
    require(len(driver) == 1 and rlib in driver[0] and len(link) == 1, IDENTITY,
            "VM 的 rustc --extern 或实际链接命令缺少对应 Runtime rlib")


def read_identity(root, summary):
    identity = load(bind(root, summary["identity"], "identity.json", IDENTITY))
    require(identity["schema"] == 1 and identity["profile"] == "release" and identity["clock"] == "host"
            and identity["target"] == summary["target"] and identity["versions"] == VERSIONS
            and set(identity["runtime"]) == {"vm", "native"}, IDENTITY, "发布身份字段不符")
    for role, item in identity["runtime"].items():
        name = basename(item["cargo_path"])
        require(item["features"] == [] and name.endswith(".rlib" if role == "vm" else (".lib", ".a")),
                IDENTITY, f"Runtime 身份或 features 不符 {role}")
        with bind(root, item["file"], f"runtime/{name}", IDENTITY).open("rb") as stream:
            require(stream.read(8) == b"!<arch>\n", IDENTITY, f"Runtime 原件缺少静态归档标记 {name}")
    bind(root, identity["vm"], basename(identity["vm_cargo_path"]), IDENTITY)
    cargo_identity(root, identity)
    tool_labels = {"cargo-version", "rustc", "clang", "llvm-as", "llc", "linker"}
    require(set(identity["tools"]) == tool_labels, IDENTITY, "工具身份缺项")
    for name, value in identity["tools"].items():
        extra_exit = {PLATFORMS["Windows"][0]: 1100, PLATFORMS["macOS"][0]: 1}
        exits = (0, extra_exit.get(summary["target"], 0)) if name == "linker" else (0,)
        receipt, stdout, stderr = command(root, value["receipt"], name, exits)
        if name == "linker" and receipt["exit"] == 1:
            require(b"PROGRAM:ld" in stdout.read_bytes() + stderr.read_bytes(), IDENTITY,
                    "macOS 版本探测缺少链接器横幅")
        digest = value["tool"]
        require(basename(receipt["argv"][0]).casefold() == basename(digest["path"]).casefold()
                or name in ("clang", "llvm-as", "llc", "linker"), IDENTITY, f"{name} 工具路径不符")
        require(re.fullmatch(r"[a-f0-9]{64}", digest["sha256"]) and digest["bytes"] > 0,
                IDENTITY, f"{name} 工具摘要缺失")
    completion = load(root / "completion.json")
    require(completion["sampling_exit"] == 0 and completion["source_unchanged"] is True
            and completion["runtime_unchanged"] is True, IDENTITY, "采样、源码或 Runtime 复核失败")
    sampling, _, _ = command(root, completion["sampling"], "sampling")
    help_command, help_stdout, _ = command(root, completion["help"], "help")
    require(help_command["argv"][1:] == ["--help"] and b"b3_log_performance" in help_stdout.read_bytes(),
            IDENTITY, "发布入口帮助回执无效")
    source = load(bind(root, identity["source"], "source-before.json", IDENTITY))
    after = load(bind(root, completion["source_after"], "source-after.json", IDENTITY))
    source_files = {row["path"]: row for row in source["files"]}
    required_files = {"core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock", "tests/research/concurrency/Cargo.lock",
                      "core/rust/crates/xiao-driver/src/bin/b3_log_performance.rs",
                      "tools/gates/b3-log-performance.py", "tools/gates/b3-log-audit.py",
                      ".github/workflows/maintenance-regression.yml"}
    require(source == after and required_files <= set(source_files)
            and len(source_files) == len(source["files"])
            and all(re.fullmatch(r"[a-f0-9]{40}", source[key]) for key in ("commit", "tree")),
            IDENTITY, "基线提交、源码或锁文件回执不齐")
    for file, expected in FROZEN.items():
        actual = source_files[f"tests/fixtures/docs/log/{file}"]
        require((actual["bytes"], actual["sha256"]) == expected, DIGEST, f"采样前冻结夹具变化 {file}")
    trace = bind(root, completion["clang_link"], "clang-link.log", MAP).read_text(encoding="utf-8")
    require(sampling["argv"][1:2] == ["--output-dir"] and sampling["argv"][3:] ==
            (["--probe"] if summary["probe"] else []), IDENTITY, "实际采样档与汇总不一致")
    return identity, source, sampling["argv"][2], trace


def clang_tokens(trace):
    return [[part.replace(r"\\", "\\").replace(r'\"', '"') for part in
             re.findall(r'"((?:[^"\\]|\\.)*)"', line)] for line in trace.splitlines() if line.startswith(' "')]


def trace_link(commands, absolute_binary, level, runtime, worker, fmt):
    output = normalized(absolute_binary)
    links = []
    for args in commands:
        path_args = [normalized(arg) for arg in args]
        if path_args and ("-out:" + output in path_args or output in path_args and "-o" in args):
            if "-cc1" not in args:
                links.append(path_args)
    require(len(links) == 1, MAP, f"没有唯一的实际链接命令 {output}")
    link = links[0]
    require(normalized(runtime) in link and normalized(worker) in link, IDENTITY, f"链接命令 Runtime 或采样对象不符 {output}")
    if fmt == "coff":
        require(any(arg.lower().startswith("/map:") for arg in link), MAP, f"链接命令未生成 MSVC map {output}")
    else:
        require(output + ".map" in link, MAP, f"链接命令未生成 map {output}")
    compiles = [args for args in commands if "-cc1" in args and "ir" in args and "-o" in args
                and normalized(args[args.index("-o") + 1]) in link]
    require(len(compiles) == 1 and f"-O{level}" in compiles[0], OPT, f"Clang 实际优化档不符 {output}")


def workload_source(count):
    return (b"from std.log import write\nint count = 0\nwhile count < " + str(count).encode() +
            b'\n    write("info", "' + MESSAGE + b'", "stdout")\n    count = count + 1\n')


def native_artifacts(root, identity, original_root, trace, fmt):
    """按规模和优化档逐件重算源码、字节码、可执行文件、IR、map 及产品回执。"""
    suffix = ".exe" if fmt == "coff" else ""
    native, maps = {}, []
    commands = clang_tokens(trace)
    runtime = identity["runtime"]["native"]["file"]
    for size in SIZES:
        folder = f"artifacts/{size}"
        workload = load(root / folder / "workload.json")
        source = bind(root, workload["source"], f"{folder}/workload.xiao")
        bind(root, workload["bytecode"], f"{folder}/workload.xiaoc")
        require(source.read_bytes() == workload_source(size) and workload["records"] == size
                and workload["message_bytes"] == len(MESSAGE) and workload["record_bytes"] == RECORD_BYTES,
                MATRIX, f"合成负载身份不符 {size}")
        for level in (0, 3):
            name = f"{folder}/log-o{level}"
            report = load(root / f"{name}.verification.json")
            require(report["optimization"] == level, OPT, f"产物 O0/O3 标注不符 {name}")
            verify_composition(report, fmt, VERSIONS)
            require(report["codegen"] == VERSIONS["codegen"] and report["target"] == identity["target"]
                    and report["capabilities"] == 34 and report["runtime"] == runtime, IDENTITY, f"产物身份不符 {name}")
            binary = bind(root, report["binary"], name + suffix).read_bytes()
            ir = bind(root, report["ir"], name + ".ll").read_bytes()
            require(b"@xiao_b3_log_run_once()" in ir and b"@xiao_runtime_log_write(" in ir, DIGEST, f"IR 缺日志入口 {name}")
            bind(root, report["worker_object"], "artifacts/worker.o")
            binary_format(binary, fmt)
            map_data = bind(root, report["map"], name + suffix + ".map", MAP).read_bytes()
            absolute = normalized(original_root) + "/" + name + suffix
            if fmt == "coff":
                windows_map(binary, map_data, name)
            else:
                marker = b"OUTPUT(" if fmt == "elf" else b"# Path:"
                require(any(marker in line and absolute.encode() in line for line in map_data.splitlines()),
                        MAP, f"链接 map 未指向实际产物 {name}")
                require(b"xiao_runtime_log_write" in map_data, MAP, f"链接 map 缺日志 Runtime 符号 {name}")
            trace_link(commands, absolute, level, original_root + "/" + runtime["path"],
                       original_root + "/artifacts/worker.o", fmt)
            native[(f"native-o{level}", size)] = report["binary"]
            maps.append(report["map"]["sha256"])
    unique([item["sha256"] for item in native.values()], "同平台原生 O0/O3 二进制")
    unique(maps, "同平台原生 O0/O3 map")
    return native


def resident(reading, method, unit):
    scale = 1024 if unit == "KiB" else 1
    require(reading["method"] == method and reading["unit"] == unit
            and reading["peak_raw"] >= reading["current_raw"] > 0
            and reading["current_bytes"] == reading["current_raw"] * scale
            and reading["peak_bytes"] == reading["peak_raw"] * scale, SAMPLE, "原始驻留内存换算不符")
    return reading["peak_bytes"]


def calibrated(rounds):
    """重算冻结的终止门槛、2～16 倍增长和 2^24 上限。"""
    repeats = 1
    for index, row in enumerate(rounds):
        seconds = row["seconds"]
        require(row["repeats"] == repeats and math.isfinite(seconds) and seconds >= 0,
                SAMPLE, "校准重复次数或秒数无效")
        finished = (repeats == 1 and seconds >= 0.05) or seconds >= 0.1 or repeats == MAX_REPEATS
        require(finished == (index == len(rounds) - 1), SAMPLE, "校准提前结束或达到门槛后继续")
        if not finished:
            factor = 16 if seconds == 0 or 0.1 / seconds >= 16 else max(2, math.ceil(0.1 / seconds))
            repeats = min(repeats * factor, MAX_REPEATS)
    require(rounds and rounds[-1]["seconds"] >= 0.05, SAMPLE, "缺少达到门槛的正式轮次")
    return rounds[-1]["seconds"] / rounds[-1]["repeats"]


def audit_batch(root, ref, row, index, executable, identity_hash, probe, memory, processes):
    backend, size = (row["backend"], row["records_per_workload"])
    folder = f"batches/{backend}-{size}/{index}"
    batch = load(bind(root, ref, f"{folder}/sample.json"))
    require(batch["backend"] == backend and batch["batch"] == index and batch["records_per_workload"] == size
            and normalized(batch["cwd"]).endswith("/" + folder), MATRIX, f"批次身份或 cwd 不符 {folder}")
    require(batch["optimization"] == row["optimization"], OPT, f"批次优化档不符 {folder}")
    require(batch["executable"] == executable and batch["identity_sha256"] == identity_hash, IDENTITY,
            f"批次未绑定实际执行产物 {folder}")
    argv = [os_argument(argument) for argument in batch["argv"]]
    require((len(argv) == 2 and argv[0] == "--worker-vm" and normalized(argv[1]).endswith(
                f"/artifacts/{size}/workload.xiaoc")) if backend == "vm" else argv == [],
            SAMPLE, f"实际执行参数不符 {folder}")
    process = batch["process"]
    pid, started = process["pid"], process["started_unix_ns"]
    require(process["exit"] == 0 and process["error"] is None and isinstance(pid, int) and pid > 0
            and isinstance(started, str) and started.isdecimal() and int(started) > 0, SAMPLE, f"子进程失败 {folder}")
    require((pid, started) not in processes, DUPLICATE, f"采样进程重复 {folder}")
    processes.add((pid, started))
    protocol = bind(root, batch["stderr"], f"{folder}/stderr.jsonl").read_bytes().splitlines()
    transcript = [json.loads(event) for event in protocol]
    require(transcript and transcript[0] == {"event": "baseline", "pid": pid, "memory": process["baseline"]},
            SAMPLE, f"原始协议基线不符 {folder}")
    rounds = [process["warmup"], *process["calibration"]]
    require(len(transcript) == len(rounds) + 1 and rounds[0]["repeats"] == 1, SAMPLE, f"预热或协议轮数不符 {folder}")
    for raw, recorded in zip(transcript[1:], rounds):
        require(raw["event"] == "sample" and raw["memory"] == recorded["memory"] and raw["repeats"] == recorded["repeats"]
                and math.isfinite(raw["seconds"]) and raw["seconds"] >= 0
                and math.isclose(raw["seconds"], recorded["seconds"], rel_tol=1e-12), SAMPLE, f"原始样本不符 {folder}")
    records = bind(root, batch["stdout"], f"{folder}/stdout.log")
    expected = size * sum(event["repeats"] for event in transcript[1:])
    require(records.stat().st_size == expected * RECORD_BYTES, SAMPLE, f"输出字节数不符 {folder}")
    with records.open("rb") as stream:
        count = 0
        for count, line in enumerate(stream, 1):
            require(RECORD.fullmatch(line), SAMPLE, f"第 {count} 条日志格式不符 {folder}")
    require(count == expected, SAMPLE, f"输出记录数不符 {folder}")
    peak = max(resident(reading, *memory) for reading in [process["baseline"], *(row["memory"] for row in rounds)])
    peak -= process["baseline"]["current_bytes"]
    if probe:
        require(len(rounds) == 1, SAMPLE, f"探针产生正式轮次 {folder}")
        return None, peak
    return calibrated(transcript[2:]), peak


def close_number(actual, expected):
    return actual is None if expected is None else isinstance(actual, (int, float)) and math.isclose(
        actual, expected, rel_tol=1e-12)


def audit_platform(root, expected_target=None, probe=False):
    root = root.resolve()
    summary = load(root / "performance.json")
    target = summary["target"]
    platform = next((os for os, spec in PLATFORMS.items() if spec[0] == target), None)
    require(platform and (expected_target is None or expected_target == target), PLATFORM, f"目标平台不符 {target}")
    require(summary["schema"] == 1 and summary["probe"] is probe and summary["capabilities"] == 34
            and all(summary[key] == value for key, value in VERSIONS.items())
            and summary["runtime_unchanged"] is True, IDENTITY, "产品版本、采样档或身份变化")
    batches = 1 if probe else 5
    require(summary["protocol"] == {"batches": batches, "warmup": 1, "minimum_seconds": 0.05,
                                    "target_seconds": 0.1, "maximum_growth": 16, "maximum_repeats": MAX_REPEATS},
            SAMPLE, "五批协议不符")
    identity, source, original_root, trace = read_identity(root, summary)
    native = native_artifacts(root, identity, original_root, trace, PLATFORMS[platform][1])
    rows = {(row["backend"], row["records_per_workload"]): row for row in summary["rows"]}
    require(len(summary["rows"]) == len(rows) and set(rows) == {(backend, size) for backend in BACKENDS for size in SIZES},
            MATRIX, "采样矩阵缺少后端或规模，或有重复组合")
    processes, metrics = set(), []
    for backend, (level, limit) in BACKENDS.items():
        previous = None
        for size in SIZES:
            row = rows[backend, size]
            require(row["optimization"] == level, OPT, f"汇总优化档不符 {backend}-{size}")
            require(len(row["batches"]) == batches and {child.name for child in
                    (root / "batches" / f"{backend}-{size}").iterdir()} == {str(i) for i in range(1, batches + 1)},
                    MATRIX, f"独立批次缺失或重复 {backend}-{size}")
            executable = identity["vm"] if backend == "vm" else native[backend, size]
            results = [audit_batch(root, ref, row, index, executable, summary["identity"]["sha256"], probe,
                                   PLATFORMS[platform][2:], processes)
                       for index, ref in enumerate(row["batches"], 1)]
            times = [] if probe else [seconds for seconds, _ in results]
            peak = max(peak for _, peak in results)
            median = None if probe else statistics.median(times)
            ratio = None if previous is None else median / previous
            previous = median
            require(len(row["seconds_per_workload"]) == len(times) and
                    all(close_number(a, b) for a, b in zip(row["seconds_per_workload"], times))
                    and close_number(row["median_seconds"], median) and close_number(row["doubling_ratio"], ratio)
                    and row["resident_increment_upper_bytes"] == peak, SAMPLE, f"汇总与原始样本不符 {backend}-{size}")
            require((probe or median <= limit and peak <= 64 * 1024 * 1024 and (ratio is None or ratio <= 3))
                    and row["passed"] is True, SAMPLE, f"性能阈值未达到 {backend}-{size}")
            metrics.append({"backend": backend, "records": size, "seconds": times, "median_seconds": median,
                            "peak_increment_bytes": peak, "doubling_ratio": ratio})
    require(summary["passed"] is True, SAMPLE, "采样程序报告失败")
    return {"platform": platform, "target": target, "status": "probe_ok" if probe else "measured",
            "batches": len(processes), "identity_sha256": summary["identity"]["sha256"],
            "source": {"commit": source["commit"], "tree": source["tree"], "sha256": identity["source"]["sha256"]},
            "runtime": {role: data["file"]["sha256"] for role, data in identity["runtime"].items()},
            "ci": identity["ci"], "metrics": metrics}


def audit_fixtures():
    for name, expected in FROZEN.items():
        data = (FIXTURES / name).read_bytes()
        require((len(data), sha(data)) == expected, DIGEST, f"冻结教程文件变化 {name}")
    source = (FIXTURES / "tutorial.xiao").read_bytes()
    alias = source.replace(b"from std.log import ", b"from stdlib.log import ", 1)
    require(sha(alias) == ALIAS and len(alias) == 267, DIGEST, "冻结别名源码摘要不符")


def history_cases(root, os):
    """在内存读取 D 批 CI tar 原件和其产品校验回执。"""
    archive = root / "ci" / os.lower() / "b3-5d-log.tar.gz"
    with tarfile.open(archive, "r:gz") as bundle:
        members = {member.name: member for member in bundle.getmembers() if member.isfile()}
        unique([member.name for member in bundle.getmembers() if member.isfile()], f"{os} 历史压缩包")
        cases = {}
        for name, member in members.items():
            if not name.endswith(".verification.json"):
                continue
            report = json.load(bundle.extractfile(member))
            stem = name.removesuffix(".verification.json")
            case = basename(stem)
            require(case not in cases, DUPLICATE, f"重复 D 批产物 {case}")
            files = {basename(path): bundle.extractfile(item).read() for path, item in members.items()
                     if path.startswith(stem + ".") or path == stem}
            cases[case] = (report, files)
        identity = json.load(bundle.extractfile(members["b3-5d-log/identity.json"]))
    return cases, identity, sha(archive.read_bytes())


def history_matrix(cases, os, runtime=None):
    target, fmt, _, _ = PLATFORMS[os]
    names = ("std", "stdlib", "missing-0", "missing-2", "missing-32")
    expected = {f"{name}-o{level}" for name in names for level in (0, 3)}
    require(set(cases) == expected, MATRIX, f"{os} D 批教程或能力组合不齐")
    binary_hashes, map_hashes = [], []
    for case, (report, files) in cases.items():
        name, level = case.rsplit("-o", 1)
        level = int(level)
        tutorial = name in ("std", "stdlib")
        mask = 34 if tutorial else int(name.removeprefix("missing-"))
        require(report["optimization"] == level, OPT, f"D 批实际产物 O0/O3 调换 {case}")
        require(report["capabilities"] == mask and report["exit"] == (0 if tutorial else 3),
                MATRIX, f"D 批单缺位被放行或运行权限不符 {case}")
        verify_composition(report, fmt, HISTORY_VERSIONS)
        require(report["generator"] == HISTORY_VERSIONS["codegen"] and report["target"] == target,
                IDENTITY, f"D 批版本或平台不符 {case}")
        if runtime is not None:
            role = runtime["fixed" if tutorial else "release"]
            require(report["runtime"]["sha256"] == role["sha256"] and role["features"] == (
                    ["test-failpoints"] if tutorial else []), IDENTITY, f"D 批 Runtime 不符 {case}")
        for key, suffix in (("binary", ".exe" if fmt == "coff" else ""), ("ir", ".ll"), ("source", ".xiao")):
            ref = report[key]
            filename = case + suffix
            require(basename(ref["path"]) == filename and sha(files[filename]) == ref["sha256"],
                    DIGEST, f"D 批 {key} 摘要不符 {case}")
        data = files[basename(report["binary"]["path"])]
        binary_format(data, fmt)
        binary_hashes.append(report["binary"]["sha256"])
        if fmt == "coff":
            map_ref = report["map"]
            map_name = case + ".exe.map"
            require(basename(map_ref["path"]) == map_name and sha(files[map_name]) == map_ref["sha256"],
                    MAP, f"D 批 MSVC map 摘要不符 {case}")
            windows_map(data, files[map_name], case)
            map_hashes.append(map_ref["sha256"])
        if tutorial:
            digest = FROZEN["tutorial.xiao"][1] if name == "std" else ALIAS
            require(report["source"]["sha256"] == digest, DIGEST, f"D 批教程源码不符 {case}")
            for suffix in ("", ".jst"):
                frozen_golden(files[f"{case}{suffix}.stdout"])
                require(files[f"{case}{suffix}.stderr"] == b"", DIGEST, f"D 批教程 stderr 非空 {case}")
        else:
            require(files[f"{case}.stdout"] == b"" and b"X06-RUNTIME-026" in files[f"{case}.stderr"],
                    MATRIX, f"D 批缺位 stdout 或诊断异常 {case}")
    unique(binary_hashes, f"{os} D 批原生矩阵")
    unique(map_hashes, f"{os} D 批 MSVC map")


def job_platforms(run):
    pattern = re.compile(r"Native differential regression \((Windows|Linux|macOS)\)")
    result = {}
    for job in run["jobs"]:
        match = pattern.fullmatch(job["name"])
        if match:
            os = match[1]
            require(os not in result and job["status"] == "completed" and job["databaseId"] > 0,
                    ATTEMPT, f"CI 作业重复或未完成 {os}")
            result[os] = job
    return result


def audit_history():
    audit_fixtures()
    run = load(HISTORY / "ci/run.json")
    workspace = load(HISTORY / "ci/workspace-run.json")
    jobs = job_platforms(run)
    require(run["databaseId"] == 46223012853 and run["attempt"] == 1 and run["conclusion"] == "success"
            and workspace["databaseId"] == 46223012802 and workspace["conclusion"] == "success"
            and set(jobs) == set(PLATFORMS), ATTEMPT, "D 批既有 CI 运行身份不符")
    receipts = []
    for os in PLATFORMS:
        cases, identity, digest = history_cases(HISTORY, os)
        archive_identity = load(HISTORY / "ci" / os.lower() / "identity.json")
        ci = identity["ci"]
        require(identity == archive_identity and ci["GITHUB_SHA"] == run["headSha"]
                and ci["GITHUB_RUN_ID"] == str(run["databaseId"]) and ci["GITHUB_RUN_ATTEMPT"] == "1"
                and ci["GITHUB_JOB"] == "native-regression" and ci["RUNNER_OS"] == os
                and jobs[os]["conclusion"] == "success", ATTEMPT, f"D 批 CI 产物与 run/job/attempt 不符 {os}")
        history_matrix(cases, os, identity["runtime"])
        receipts.append({"platform": os, "job": jobs[os]["databaseId"], "job_url": jobs[os]["url"],
                         "attempt": 1, "archive_sha256": digest, "native_cases": len(cases)})
    return {"run": run["databaseId"], "workspace_run": workspace["databaseId"],
            "commit": run["headSha"], "platforms": receipts}


def ci_attempts(latest, prior):
    attempts = [*prior, latest]
    require(sorted(run["attempt"] for run in attempts) == list(range(1, latest["attempt"] + 1)),
            ATTEMPT, "CI run 缺历史 attempt 或重复")
    for run in sorted(attempts, key=lambda value: value["attempt"]):
        require(run["databaseId"] == latest["databaseId"] and run["headSha"] == latest["headSha"],
                ATTEMPT, "CI 历次 run id 或 commit 不一致")
        jobs = job_platforms(run)
        if run["attempt"] == 1:
            require(set(jobs) == set(PLATFORMS), PLATFORM, "CI 首轮三个原生平台不齐")
        yield run, jobs


def complete_platforms(platforms):
    require(set(platforms) == set(PLATFORMS), PLATFORM, "缺三平台成功的正式五批回执")


def audit_ci(latest, prior, artifacts):
    records, successful, expected_bundles = [], {}, set()
    for run, jobs in ci_attempts(latest, prior):
        for os, job in jobs.items():
            name = f"b3-5e-log-perf-{os}-{run['databaseId']}-{run['attempt']}"
            expected_bundles.add(name)
            bundle = artifacts / name
            require(bundle.is_dir(), ATTEMPT, f"缺 CI 作业对应的尝试产物 {name}")
            keys = {"GITHUB_RUN_ID": str(run["databaseId"]), "GITHUB_RUN_ATTEMPT": str(run["attempt"]),
                    "GITHUB_SHA": run["headSha"], "GITHUB_JOB": "native-regression", "RUNNER_OS": os}
            stamp = load(bundle / "ci.json")
            require(all(stamp[key] == value for key, value in keys.items()), ATTEMPT, f"CI 尝试身份不符 {name}")
            exits = load(bundle / "exits.json")
            require(type(exits["sampling"]) is int and type(exits["audit"]) is int
                    and all((bundle / name).is_file() for name in
                            ("runner.stdout.log", "runner.stderr.log", "audit.stdout.json", "audit.stderr.log")),
                    ATTEMPT, f"缺首次失败或重试的原始日志 {name}")
            row = {"artifact": name, "attempt": run["attempt"], "job": job["databaseId"],
                   "job_url": job["url"], "conclusion": job["conclusion"], "exits": exits}
            records.append(row)
            successful.pop(os, None)
            if job["conclusion"] == "success":
                require(exits["sampling"] == exits["audit"] == 0, ATTEMPT, f"CI 结论与执行退出码不符 {name}")
                steps = {step["name"]: step["conclusion"] for step in job["steps"]}
                require(all(steps.get(step) == "success" for step in
                            ("Run and audit B3-5E release log performance",
                             "Upload B3-5E release log performance evidence")),
                        ATTEMPT, f"CI 采样或上传步骤缺失 {name}")
                audited = audit_platform(bundle / "performance", PLATFORMS[os][0])
                require(all(audited["ci"][key] == value for key, value in keys.items())
                        and audited["source"]["commit"] == run["headSha"],
                        ATTEMPT, f"采样身份和 CI 作业不一致 {name}")
                successful[os] = {**row, "performance": audited}
    actual_bundles = {path.name for path in artifacts.glob(f"b3-5e-log-perf-*-{latest['databaseId']}-*") if path.is_dir()}
    require(actual_bundles == expected_bundles, ATTEMPT, "CI 产物目录与运行尝试枚举不一致")
    complete_platforms(successful)
    require(latest["conclusion"] == "success", ATTEMPT, "维护工作流尚无成功结论")
    return {"status": "ci_performance_audited", "run": latest["databaseId"],
            "attempts": records, "platforms": successful}


SELF_CASES = {
    "no-stdout": ("仅有 clock，缺 stdout 被放行", MATRIX),
    "no-clock": ("仅有 stdout，缺 clock 被放行", MATRIX),
    "golden": ("黄金替换", DIGEST),
    "binary": ("原生产物替换", DIGEST),
    "optimization": ("O0/O3 调换", OPT),
    "duplicate": ("重复产物", DUPLICATE),
    "map": ("错误 map", MAP),
    "attempt": ("CI attempt 遗漏", ATTEMPT),
    "platform": ("缺平台误报", PLATFORM),
}


def self_case(name):
    """在内存替换原件和清单，经正式审计路径触发对应的进程退出码。"""
    if name == "attempt":
        list(ci_attempts({"attempt": 2, "databaseId": 1, "headSha": "sample"}, []))
        return
    if name == "platform":
        complete_platforms({"Windows", "Linux"})
        return
    cases, identity, _ = history_cases(HISTORY, "Windows")
    case = {"no-stdout": "missing-2-o0", "no-clock": "missing-32-o3", "duplicate": "std-o3"}.get(name, "std-o0")
    report, files = copy.deepcopy(cases[case])
    if name in ("no-stdout", "no-clock"):
        report["exit"] = 0
    elif name == "golden":
        files["std-o0.stdout"] = b"changed\n"
    elif name == "binary":
        files["std-o0.exe"] = cases["std-o3"][1]["std-o3.exe"]
    elif name == "optimization":
        report = cases["std-o3"][0]
    elif name == "duplicate":
        for role, suffix in (("binary", ".exe"), ("map", ".exe.map")):
            data = cases["std-o0"][1]["std-o0" + suffix]
            files[case + suffix] = data
            report[role]["sha256"] = sha(data)
    elif name == "map":
        data = cases["std-o3"][1]["std-o3.exe.map"]
        files["std-o0.exe.map"] = data
        report["map"]["sha256"] = sha(data)
    history_matrix({**cases, case: (report, files)}, "Windows", identity["runtime"])


def self_test():
    audit_fixtures()
    cases, identity, _ = history_cases(HISTORY, "Windows")
    history_matrix(cases, "Windows", identity["runtime"])
    results = []
    for key, (label, expected) in SELF_CASES.items():
        process = subprocess.run([sys.executable, "-B", "-X", "utf8", __file__, "--self-test-case", key],
                                 capture_output=True, text=True, encoding="utf-8", check=False)
        detail = process.stderr.strip()
        require(process.returncode == expected and detail.startswith(f"审计拒绝（{expected}）"),
                INPUT, f"{label} 未按预期拒绝，退出 {process.returncode} {detail}")
        results.append({"case": label, "exit": process.returncode, "detail": detail})
    return {"status": "self_test_ok", "cases": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--self-test-case", choices=SELF_CASES, help=argparse.SUPPRESS)
    mode.add_argument("--platform", type=Path)
    mode.add_argument("--local", type=Path, nargs=2, metavar=("WINDOWS", "UBUNTU_WSL"))
    mode.add_argument("--ci-run", type=Path, help="当前维护工作流的 gh run view JSON")
    parser.add_argument("--prior-run", type=Path, action="append", default=[], help="同 run id 的每个历史 attempt JSON")
    parser.add_argument("--ci-artifacts", type=Path, help="各次 CI 产物按原 artifact 名解包后的目录")
    parser.add_argument("--expect-target", choices=[spec[0] for spec in PLATFORMS.values()])
    parser.add_argument("--probe", action="store_true", help="只核对单批预热探针")
    args = parser.parse_args()
    if args.probe and not args.platform:
        parser.error("--probe 需要 --platform")
    if args.ci_run and not args.ci_artifacts:
        parser.error("--ci-run 需要 --ci-artifacts")
    if args.self_test_case:
        self_case(args.self_test_case)
        return 0
    if args.self_test:
        result = self_test()
    elif args.platform:
        result = audit_platform(args.platform, args.expect_target, args.probe)
    elif args.local:
        results = [audit_platform(path, PLATFORMS[os][0]) for os, path in zip(("Windows", "Linux"), args.local)]
        require(results[0]["source"] == results[1]["source"] and not any(row["ci"] for row in results),
                IDENTITY, "两端本地采样使用的源码或锁文件不同")
        result = {"status": "local_audited_ci_pending", "ci_status": "待 CI 回执",
                  "macos_status": "待 CI 回执", "local": results, "b3_5d_history": audit_history()}
    else:
        result = audit_ci(load(args.ci_run), [load(path) for path in args.prior_run], args.ci_artifacts)
    print(json.dumps(result, ensure_ascii=False, indent=2))
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except AuditError as error:
        print(f"审计拒绝（{error.code}）{error}", file=sys.stderr)
        sys.exit(error.code)
    except (OSError, ValueError, TypeError, KeyError, IndexError, struct.error, tarfile.TarError) as error:
        print(f"审计拒绝（{INPUT}）原始记录不齐或无法读取 {error}", file=sys.stderr)
        sys.exit(INPUT)
