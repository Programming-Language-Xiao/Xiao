"""通过真实的 27、28、29 核心验证便携产物、COFF 及升级后的缓存。"""

import argparse
from collections import defaultdict
import hashlib
import json
import os
from pathlib import Path
import struct
import subprocess
from zipfile import ZipFile


def put_json(path, data):
    path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def frame(message):
    payload = json.dumps(message, ensure_ascii=False).encode("utf-8")
    return struct.pack(">Q", len(payload)) + payload


def frames(data):
    offset = 0
    while offset < len(data):
        size, = struct.unpack_from(">Q", data, offset)
        offset += 8
        yield json.loads(data[offset:offset + size])
        offset += size
    assert offset == len(data)


def call(core, directory, label, operation, env, **fields):
    common = {"protocol_version": 1, "core_version": 1}
    hello = {"type": "hello", "request_id": "hello", **common}
    request = {"type": operation, "request_id": label, **common, **fields}
    done = subprocess.run([core], input=frame(hello) + frame(request),
                          env=env, capture_output=True, timeout=120)
    (directory / f"{label}.stderr.log").write_bytes(done.stderr)
    (directory / f"{label}.exit").write_text(f"{done.returncode}\n", encoding="ascii")
    (directory / f"{label}.stdout.bin").write_bytes(done.stdout)
    messages = list(frames(done.stdout))
    put_json(directory / f"{label}.json", {"request": request, "responses": messages})
    assert done.returncode == 0, (label, done.stderr, messages)
    assert len(messages) == 2 and messages[0]["accepted"], (label, messages)
    return messages[0]["versions"], messages[1]


def build_archive(core, output, label, source, env):
    archive = output / f"{label}.xar"
    _, result = call(core, output, label, "build_archive", env, path=str(source),
                     output=str(archive), optimization={"level": 0, "debug": False})
    assert result["exit_code"] == 0, (label, result)
    return archive, json.loads(result["value"]["value"])


def objects(archive):
    with ZipFile(archive) as bundle:
        archive.with_suffix(".index.pb").write_bytes(bundle.read("META-INF/xiao/index.pb"))
        names = [name for name in bundle.namelist() if name.startswith("objects/xiaoc/")]
        assert len(names) == 1, names
        bytecode = archive.with_suffix(".xiaoc")
        bytecode.write_bytes(bundle.read(names[0]))
    return bytecode


def build_native(core, output, source, label, level, env):
    image = output / f"{label}.exe"
    llvm = image.with_suffix(".ll")
    llvm_bin = Path(env["XIAO_CLANG"]).parent
    tools = {key: str(llvm_bin / file) for key, file in [
        ("clang", "clang.exe"), ("llvm_as", "llvm-as.exe"), ("llc", "llc.exe"),
    ]}
    versions = {
        key: subprocess.check_output([path, "--version"], text=True, env=env).splitlines()[0]
        for key, path in tools.items()
    }
    runtime = env["XIAO_RUNTIME_LIBRARY"]
    _, result = call(
        core, output, label, "build", env,
        language_version="0.1.0", runtime_version="0.1.0",
        target={"triple": "x86_64-pc-windows-msvc", "pointer_width": 64,
                "endian": "little", "object_format": "coff"},
        optimization={"level": level, "debug": False},
        source={"module": "main", "path": str(source), "text": source.read_text(encoding="utf-8")},
        output=str(image), llvm_ir_output=str(llvm),
        toolchain={**tools, "versions": versions, "runtime_library": runtime,
                   "native_static_libraries": [], "rustc": "rustc"},
    )
    assert result["exit_code"] == 0, (label, result)
    return image


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("core27", "core28", "core29", "baseline_runtime", "output", "native", "b4_archive", "b4_xiaoc"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ, XIAO_HOME=str(output / "home"))
    env.pop("XIAO_ACTIVE_ENV", None)
    cores = {version: getattr(args, f"core{version}").resolve() for version in (27, 28, 29)}
    base = Path.cwd()
    envs = {version: dict(env, XIAO_STDLIB_ROOT=str(
        (base / ("stdlib" if version == 29 else "target/b4c/baseline/stdlib")).resolve()))
        for version in cores}
    for version in (27, 28):
        envs[version]["XIAO_RUNTIME_LIBRARY"] = str(args.baseline_runtime.resolve())
    project = output / "source"
    project.mkdir()
    source = project / "main.xiao"
    source.write_text('print(os_time_format_utc(0, "ms"))\n', encoding="utf-8")
    archives = {}
    build_rows = {}
    bytecode = {}
    natives = {}
    for version, core in cores.items():
        archive, built = build_archive(core, output, f"control-{version}", source, envs[version])
        archives[version], bytecode[version], build_rows[version] = archive, objects(archive), built
        assert all(row["status"] == "written" for row in built["modules"]), built
        natives[version] = {
            level: build_native(core, output, source, f"control-{version}-o{level}", level, envs[version])
            for level in (0, 3)
        }
    cached, warm = build_archive(cores[29], output, "control-29-warm", source, envs[29])
    assert all(row["status"] == "hit" for row in warm["modules"]), warm
    assert digest(cached) == digest(archives[29])
    source.rename(project / "source.txt")

    options = {"max_call_depth": 256, "event_capacity": 4096, "timeout_ms": None}
    matrix = defaultdict(dict)
    for version, core in cores.items():
        tool, runtime_env = f"core{version}", envs[version]
        artifacts = []
        for produced in cores:
            artifacts.extend([
                (f"{produced}-archive", archives[produced], "run_archive"),
                (f"{produced}-xiaoc", bytecode[produced], "run_xiaoc"),
                *[(f"{produced}-native-o{level}", path, "verify") for level, path in natives[produced].items()],
            ])
        artifacts.extend([
            ("b4-archive", args.b4_archive.resolve(), "run_archive"),
            ("b4-xiaoc", args.b4_xiaoc.resolve(), "run_xiaoc"),
            *[(f"b4-{mode}-o{level}", args.native.resolve() / mode / f"o{level}.exe", "verify")
              for mode in ("short-json", "short-toml") for level in (0, 3)],
        ])
        for case, path, operation in artifacts:
            label = f"{tool}-on-{case}"
            fields = {} if operation == "verify" else {"options": options}
            versions, result = call(core, output, label, operation, runtime_env,
                                    path=str(path), **fields)
            assert versions["codegen"] == version, versions
            events = result.get("events", [])
            code = result.get("error", {}).get("code") or (result.get("report") or {}).get("code")
            success = result["exit_code"] == 0
            if not success:
                assert result["exit_code"] == 2 and not events, (label, result)
            elif operation != "verify":
                text = "".join(event["data"]["text"] for event in events if event["kind"] == "intrinsic_output")
                assert text == ("" if case.startswith("b4-") else "1970-01-01T00:00:00.000Z\n"), (label, text)
            producer = 29 if case.startswith("b4-") else int(case.split("-")[0])
            expected = (
                version == producer
                or (version < 29 and producer < 29 and (producer < version or operation == "run_xiaoc"))
            )
            assert success == expected, (label, result)
            if not expected:
                assert code == ("X11-XIAOC-001" if operation == "run_xiaoc" else "X17-XAR-007"), (label, result)
            matrix[tool][case] = {"exit": result["exit_code"], "code": code,
                                  "events": len(events), "sha256": digest(path), "raw": f"{label}.json"}

    put_json(output / "matrix.json", {"cores": {
        str(version): {"path": str(core), "sha256": digest(core)} for version, core in cores.items()
    }, "runtimes": {str(version): {
        "path": runtime_env["XIAO_RUNTIME_LIBRARY"],
        "sha256": digest(Path(runtime_env["XIAO_RUNTIME_LIBRARY"])),
    } for version, runtime_env in envs.items()},
        "cache": {"cold": build_rows, "warm": warm}, "matrix": matrix})
    print(f"B4C {sum(map(len, matrix.values()))} 次真实核心兼容检查，3 次缓存物化，29 热命中")


if __name__ == "__main__":
    main()
