"""在 Windows 对照真实 B3-5 与 B3-6C 工具、缓存和产物。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import struct
import subprocess
import time
from zipfile import ZipFile, ZipInfo


COMMON = {"protocol_version": 1, "core_version": 1}
TARGET = {
    "triple": "x86_64-pc-windows-msvc", "pointer_width": 64,
    "endian": "little", "object_format": "coff",
}
REPO = Path(__file__).resolve().parents[7]
INDEX = "META-INF/xiao/index.pb"
LEGACY_SOURCE = """from std.concurrent import current_runtime, spawn, join
def worker(int value) -> int
    return value
rt = current_runtime()
task = spawn(rt, worker, 21)
print(join(task))
"""


def identity(path):
    payload = path.read_bytes()
    return {"path": str(path), "sha256": hashlib.sha256(payload).hexdigest(), "bytes": len(payload)}


def save_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def frame(message):
    payload = json.dumps(message, ensure_ascii=False).encode("utf-8")
    return len(payload).to_bytes(8, "big") + payload


def read_frames(wire):
    result = []
    while wire:
        size = int.from_bytes(wire[:8], "big")
        assert 0 < size <= len(wire) - 8
        result.append(json.loads(wire[8:8 + size]))
        wire = wire[8 + size:]
    return result


class Evidence:
    """保存每个实际子进程及其响应。"""

    def __init__(self, root):
        self.root = root
        self.rows = {}
        self.root.mkdir()
        self.cwd = root / "work"
        self.cwd.mkdir()
        (self.cwd / "demo").mkdir()
        self.environment = os.environ.copy()
        self.environment.pop("XIAO_ACTIVE_ENV", None)
        self.environment["XIAO_HOME"] = str(root / "home")
        self.environment["XIAO_STDLIB_ROOT"] = str(REPO / "stdlib")
        self.environment["CC_PRINT_OPTIONS"] = "1"
        self.environment["CC_PRINT_OPTIONS_FILE"] = str(root / "clang.log")

    def process(self, name, command, env, wire=None):
        started = time.perf_counter_ns()
        result = subprocess.run(
            command, input=wire, capture_output=True, cwd=self.cwd, env=env, timeout=60,
        )
        elapsed = time.perf_counter_ns() - started
        row = {
            "command": [str(arg) for arg in command], "cwd": str(self.cwd),
            "process_exit": result.returncode, "elapsed_ns": elapsed,
        }
        for label, payload in (("stdout", result.stdout), ("stderr", result.stderr), ("stdin", wire)):
            if payload is not None:
                path = self.root / f"{name}.{label}"
                path.write_bytes(payload)
                row[label] = identity(path)
        save_json(self.root / f"{name}.json", row)
        return result, row

    def protocol(self, name, core, generator, request, expected=0, code=None, **env):
        message = {**COMMON, "request_id": name, "locale": "zh-CN", **request}
        hello = {**COMMON, "type": "hello", "request_id": "identity"}
        settings = {**self.environment, **env}
        result, row = self.process(name, [core], settings, frame(hello) + frame(message))
        greeting, response = read_frames(result.stdout)
        row.update({
            "core": identity(core), "versions": greeting["versions"],
            "environment": {key: settings[key] for key in ("XIAO_HOME", "XIAO_STDLIB_ROOT", "CC_PRINT_OPTIONS_FILE")},
            "protocol_exit": response.get("exit_code"), "response": response,
        })
        if "path" in request:
            row["input"] = identity(Path(request["path"]))
        save_json(self.root / f"{name}.json", row)
        self.rows[name] = {
            "process_exit": result.returncode, "exit": response.get("exit_code"),
            "code": (response.get("error") or response.get("report") or {}).get("code"),
            "events": len(response.get("events", [])), "tool_sha256": row["core"]["sha256"],
        }
        if "input" in row:
            self.rows[name]["input_sha256"] = row["input"]["sha256"]
        print(f"{name} 进程={result.returncode} 协议={response.get('exit_code')} 事件={len(response.get('events', []))}", flush=True)
        assert result.returncode == 0 and not result.stderr, result.stderr
        assert greeting["versions"]["codegen"] == generator, greeting
        assert greeting["versions"]["runtime_abi"] == (65555 if generator == 22 else 65556), greeting
        assert response["request_id"] == name and response["exit_code"] == expected, response
        if code:
            assert self.rows[name]["code"] == code, response
            if expected == 2:
                assert not response.get("events"), response
        return response

    def cli(self, name, core, arguments, expected):
        result, row = self.process(
            name, ["bun", REPO / "cli/ts/src/main.ts", *arguments],
            {**self.environment, "XIAO_CORE_PATH": str(core)},
        )
        row.update({"core": identity(core), "input": identity(arguments[-1]), "exit": result.returncode})
        save_json(self.root / f"{name}.json", row)
        self.rows[name] = {"process_exit": result.returncode, "tool_sha256": row["core"]["sha256"]}
        print(f"{name} CLI={result.returncode}", flush=True)
        assert result.returncode == expected, result.stderr
        return result


def payload(response):
    return json.loads(response["value"]["value"])


def stdout(response):
    return "".join(event["data"]["text"] for event in response["events"] if event["kind"] == "intrinsic_output")


def run_request(path, options):
    kind = "run_xiaoc" if path.suffix == ".xiaoc" else "run_archive"
    return {"type": kind, "path": str(path), "options": options, "debug": False}


def build_xar(evidence, name, core, generator, source, dest, home, **env):
    response = evidence.protocol(name, core, generator, {
        "type": "build_archive", "path": str(source), "output": str(dest),
        "optimization": {"level": 0, "debug": False},
    }, XIAO_HOME=str(home), **env)
    return response


def verify(path):
    return {"type": "verify", "path": str(path), "detail": True}


def native_build(evidence, name, core, generator, source, destination, level, mask, runtime, **env):
    destination.mkdir()
    binary = destination / "carrier.exe"
    llvm = destination / "carrier.ll"
    rustc = subprocess.check_output(["rustup", "which", "rustc", "--toolchain", "1.96.0"], text=True).strip()
    tools = {
        "clang": os.environ["XIAO_CLANG"], "llvm_as": os.environ["XIAO_LLVM_AS"],
        "llc": os.environ["XIAO_LLC"], "runtime_library": str(runtime),
        "rustc": rustc, "native_static_libraries": [],
    }
    tools["versions"] = {
        key: subprocess.check_output([tools[key], "--version"], text=True).splitlines()[0]
        for key in ("clang", "llvm_as", "llc", "rustc")
    }
    response = evidence.protocol(name, core, generator, {
        "type": "build", "language_version": "0.1.0", "runtime_version": "0.1.0",
        "target": TARGET, "optimization": {"level": level, "debug": False}, "capabilities": mask,
        "source": {"module": "main", "path": str(source), "text": source.read_text(encoding="utf-8")},
        "output": str(binary), "llvm_ir_output": str(llvm), "toolchain": tools,
    }, **env)
    artifact = response["artifact"]
    assert artifact["optimization_level"] == level
    assert artifact["optimization_backend"] == "clang"
    return binary, llvm, artifact


def pe_sections(path):
    raw = path.read_bytes()
    offset = int.from_bytes(raw[0x3c:0x40], "little")
    assert raw[offset:offset + 4] == b"PE\x00\x00" and raw[offset + 24:offset + 26] == b"\x0b\x02"
    _, count, timestamp, _, _, extra, _ = struct.unpack_from("<HHIIIHH", raw, offset + 4)
    debug_rva, debug_size = struct.unpack_from("<II", raw, offset + 24 + 112 + 6 * 8)
    normalized = bytearray(raw)
    normalized[offset + 8:offset + 12] = bytes(4)
    sections = {}
    debug_timestamps = []
    for number in range(count):
        entry = offset + 24 + extra + number * 40
        name = raw[entry:entry + 8].rstrip(b"\x00").decode("ascii")
        address = struct.unpack_from("<I", raw, entry + 12)[0]
        size, start = struct.unpack_from("<II", raw, entry + 16)
        sections[name] = hashlib.sha256(raw[start:start + size]).hexdigest()
        if debug_size and address <= debug_rva < address + size:
            debug = start + debug_rva - address
            assert debug + debug_size <= start + size and debug_size % 28 == 0
            for item in range(debug, debug + debug_size, 28):
                debug_timestamps.append(struct.unpack_from("<I", raw, item + 4)[0])
                normalized[item + 4:item + 8] = bytes(4)
    assert len(debug_timestamps) * 28 == debug_size
    return {
        "coff_timestamp": timestamp, "debug_timestamps": debug_timestamps,
        "pe_sections": sections, "pe_without_timestamps_sha256": hashlib.sha256(normalized).hexdigest(),
    }


def validate_live(output, expected):
    stamps = (output.splitlines()[0], output.splitlines()[-1].split(" ", 1)[0])
    for stamp in stamps:
        assert re.fullmatch(r"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z", stamp), output
    fixed = "2000-01-01T00:00:00.000Z"
    assert output == expected.replace(fixed, stamps[0], 1).replace(f"{fixed} INFO", f"{stamps[1]} INFO", 1)


class Utf8Member(ZipInfo):
    """XAR 要求物理成员明确设置 UTF-8 标记。"""

    def _encodeFilenameFlags(self):
        return self.filename.encode("utf-8"), self.flag_bits | 0x800


def index_variants(source, out):
    with ZipFile(source) as archive:
        members = [(info, archive.read(info)) for info in archive.infolist()]
    foreign = b"aarch64-apple-darwin"
    variants = [
        ("future-generator", b"\x88\x01\x1c", b"\x88\x01\x1d", "X17-XAR-007"),
        ("missing-generator", b"\x88\x01\x1c", b"", "X17-XAR-011"),
        ("foreign-platform", b"\x52\x08portable", bytes([0x52, len(foreign)]) + foreign, "X17-XAR-008"),
        ("different-interface", b"\x68\x01", b"\x68\x02", "X17-XAR-007"),
    ]
    for name, old_field, new_field, code in variants:
        path = out / f"{name}.xar"
        with ZipFile(path, "w") as archive:
            for info, data in members:
                if info.filename == INDEX:
                    assert data.count(old_field) == 1
                    data = data.replace(old_field, new_field)
                member = Utf8Member(info.filename)
                archive.writestr(member, data, compress_type=info.compress_type)
                member.external_attr = 0
        yield name, path, code


def compare_mixed(evidence, args):
    previous, current = args.previous, args.current
    fixture = args.fixture
    run_options = json.loads((fixture / "input.json").read_bytes())["options"]
    golden = (fixture / "golden.stdout").read_text(encoding="utf-8")
    source = evidence.cwd / "main.xiao"
    source.write_bytes((fixture / "source.txt").read_bytes())
    home = evidence.root / "shared-cache"
    old_archive = evidence.root / "before.xar"
    current_archive = evidence.root / "current.xar"
    first = build_xar(evidence, "archive-before", previous, 28, source, old_archive, home)
    second = build_xar(evidence, "archive-current", current, 28, source, current_archive, home)
    repeat = build_xar(evidence, "archive-repeat", current, 28, source, current_archive, home)
    for response, status in ((first, "written"), (second, "hit"), (repeat, "hit")):
        assert [item["status"] for item in payload(response)["modules"]] == [status], response
    assert old_archive.read_bytes() == current_archive.read_bytes() == (fixture / "main.xar").read_bytes()
    with ZipFile(old_archive) as old, ZipFile(current_archive) as new:
        before_index, after_index = old.read(INDEX), new.read(INDEX)
    (evidence.root / "before.index.pb").write_bytes(before_index)
    (evidence.root / "current.index.pb").write_bytes(after_index)
    assert before_index == after_index == (fixture / "index.pb").read_bytes()

    native_rows = []
    for level in (0, 3):
        before = native_build(
            evidence, f"native-before-o{level}", previous, 28, source,
            evidence.root / f"before-o{level}", level, 0xA7, args.runtime,
        )
        after = native_build(
            evidence, f"native-current-o{level}", current, 28, source,
            evidence.root / f"current-o{level}", level, 0xA7, args.runtime,
        )
        row = {"level": level}
        for label, (binary, llvm, artifact) in (("before", before), ("current", after)):
            verified = artifact["artifact_runtime"]
            assert verified["verification"] == "complete", verified
            assert verified["declared_components"] == verified["observed_components"]
            assert not verified["unclassified_runtime_symbols"]
            assert artifact["object_digest"] == identity(binary)["sha256"]
            row[label] = {
                "binary": identity(binary), "llvm": identity(llvm), **pe_sections(binary),
                "toolchain_fingerprint": artifact["toolchain_fingerprint"],
                "optimization_fingerprint": artifact["optimization_fingerprint"],
                "map": identity(binary.with_name(binary.name + ".map")),
            }
        assert before[1].read_bytes() == after[1].read_bytes()
        assert row["before"]["pe_without_timestamps_sha256"] == row["current"]["pe_without_timestamps_sha256"], row
        assert before[2]["toolchain_fingerprint"] == after[2]["toolchain_fingerprint"]
        native_rows.append(row)
        for label, core, binary in (("before", previous, after[0]), ("current", current, before[0])):
            verified = payload(evidence.protocol(f"{label}-verifies-mixed-o{level}", core, 28, verify(binary)))
            assert verified["native_metadata"]["generator_version"] == 28, verified
        evidence.cli(f"cli-before-verifies-mixed-o{level}", previous, ["verify", after[0]], 0)

    cache_files = [identity(p) for p in (home / "cache").rglob("*") if p.is_file()]
    save_json(evidence.root / "version-diff.json", {
        "fixture": identity(source), "runtime": identity(args.runtime), "native": native_rows,
        "archive_before": identity(old_archive), "archive_current": identity(current_archive),
        "index_before": identity(evidence.root / "before.index.pb"),
        "index_current": identity(evidence.root / "current.index.pb"),
        "archive_cache": cache_files, "version": {"generator": 28, "index": "1.1", "abi": "1.20", "interface": 1},
    })
    response = evidence.protocol("current-runs-mixed-source", current, 28, {
        "type": "run", "language_version": "0.1.0", "runtime_version": "0.1.0",
        "target": TARGET, "optimization": {"level": 0, "debug": False},
        "source": {"module": "main", "path": str(source), "text": source.read_text(encoding="utf-8")},
        "options": run_options,
    })
    validate_live(stdout(response), golden)
    source.unlink()
    for label, core, archive in (("before", previous, current_archive), ("current", current, old_archive)):
        response = evidence.protocol(f"{label}-runs-mixed-xar", core, 28, run_request(archive, run_options))
        validate_live(stdout(response), golden)
        response = evidence.protocol(f"{label}-runs-mixed-xiaoc", core, 28, run_request(fixture / "main.xiaoc", run_options))
        validate_live(stdout(response), golden)
        assert not any((evidence.cwd / "demo").iterdir())

    for name, archive, diagnostic in index_variants(current_archive, evidence.root):
        evidence.protocol(name, current, 28, run_request(archive, run_options), 2, diagnostic)
    return current_archive


def historical(evidence, args, current_archive):
    cases = args.previous_cases
    control = cases / "compatibility-verified"
    options = {"capabilities": 0x22, "max_call_depth": 1024, "event_capacity": 8192}
    for generator in (27, 28):
        archive = control / f"control-{generator}.xar"
        response = evidence.protocol(
            f"current-runs-archive-{generator}", args.current, 28, run_request(archive, options),
        )
        assert stdout(response) == "1970-01-01T00:00:00.000Z\n"
        for level in (0, 3):
            case = "old27-control" if generator == 27 else "after28-log"
            binary = cases / f"{case}-o{level}/program.exe"
            result = payload(evidence.protocol(f"current-verifies-native-{generator}-o{level}", args.current, 28, verify(binary)))
            assert result["native_metadata"]["generator_version"] == generator
    evidence.protocol("27-rejects-mixed", args.previous27, 27, run_request(current_archive, options), 2, "X17-XAR-007")
    evidence.cli("cli-27-rejects-mixed", args.previous27, ["-xar", current_archive], 2)


def abi119(evidence, args):
    core = args.abi119_core
    stdlib119 = {"XIAO_STDLIB_ROOT": str(args.abi119_stdlib)}
    source = evidence.cwd / "main.xiao"
    source.write_text(LEGACY_SOURCE, encoding="utf-8", newline="\n")
    old = evidence.root / "abi119.xar"
    new = evidence.root / "abi120.xar"
    build_xar(evidence, "abi119-build-xar", core, 22, source, old, evidence.root / "old-home", **stdlib119)
    build_xar(evidence, "abi120-build-xar", args.current, 28, source, new, evidence.root / "home")
    binary, _, _ = native_build(
        evidence, "abi119-build-native", core, 22, source,
        evidence.root / "abi119-native", 0, 0x7f, args.abi119_runtime, **stdlib119,
    )
    with ZipFile(old) as archive:
        names = [name for name in archive.namelist() if name != INDEX]
        assert len(names) == 1
        legacy = evidence.root / "abi119.xiaoc"
        legacy.write_bytes(archive.read(names[0]))
    evidence.protocol("abi119-original-verify", core, 22, verify(binary), **stdlib119)
    evidence.protocol("abi119-current-native", args.current, 28, verify(binary), 2, "X17-XAR-007")
    source.unlink()
    options = {"capabilities": 0x7f, "max_call_depth": 1024, "event_capacity": 8192}
    response = evidence.protocol("abi119-original-run", core, 22, run_request(old, options), **stdlib119)
    assert stdout(response) == "21\n"
    evidence.protocol("abi119-current-xar", args.current, 28, run_request(old, options), 2, "X17-XAR-007")
    # 产物直接回放与公共验证可分别给出载体诊断。
    evidence.protocol("abi119-current-xiaoc", args.current, 28, run_request(legacy, options), 2, "X11-XIAOC-001")
    response = evidence.protocol("abi120-current-xar", args.current, 28, run_request(new, options))
    assert stdout(response) == "21\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("out", "fixture", "current", "previous", "previous27", "previous-cases", "runtime",
                 "abi119-core", "abi119-runtime", "abi119-stdlib"):
        parser.add_argument(f"--{name}", required=True, type=lambda path: Path(path).resolve())
    args = parser.parse_args()
    evidence = Evidence(args.out)
    try:
        current_archive = compare_mixed(evidence, args)
        historical(evidence, args, current_archive)
        abi119(evidence, args)
    finally:
        save_json(evidence.root / "compatibility.json", evidence.rows)


if __name__ == "__main__":
    main()
