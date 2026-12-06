"""用两代发布核心验证旧模块的便携载体与本批 VM 字节码。"""

import argparse
import importlib.util
import json
import os
from pathlib import Path
from zipfile import ZipFile


HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
HELPER = HERE.parents[1] / "20o-b4/entry-20261202-b4c/replay-matrix.py"
SPEC = importlib.util.spec_from_file_location("carrier_protocol", HELPER)
PROTOCOL = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(PROTOCOL)
FIXTURE = ROOT / "tests/fixtures/compatibility/b7"
FREEZE = HERE.parent / "entry-20261204-b7-0"
TARGET = {"triple": "x86_64-pc-windows-msvc", "pointer_width": 64,
          "endian": "little", "object_format": "coff"}
OPTIONS = {"capabilities": 32, "event_capacity": 4096, "max_call_depth": 256,
           "timeout_ms": None}
ABIS = {31: 65559, 32: 65560}


def protocol_call(core, work, label, operation, env, **fields):
    """校验实际核心进程的退出、版本与标准错误。"""
    versions, result = PROTOCOL.call(core, work, label, operation, env, **fields)
    assert (work / f"{label}.stderr.log").stat().st_size == 0, label
    return versions, result


def release_archive(core, work, env, generation):
    """用既有归档产线冷写、热读同一测试源码并核对实际版本。"""
    source = work / "main.xiao"
    source.write_bytes((FIXTURE / "previous.xiao.txt").read_bytes())
    archive, cold = PROTOCOL.build_archive(core, work, "shared", source, env)
    warm, hot = PROTOCOL.build_archive(core, work, "shared-warm", source, env)
    assert cold["modules"] and all(row["status"] == "written" for row in cold["modules"]), cold
    assert hot["modules"] and all(row["status"] == "hit" for row in hot["modules"]), hot
    assert PROTOCOL.digest(archive) == PROTOCOL.digest(warm)
    versions, result = protocol_call(core, work, "shared-index", "verify", env,
                                     path=str(archive), detail=True)
    assert (versions["codegen"], versions["runtime_abi"]) == (generation, ABIS[generation])
    assert result["exit_code"] == 0, result
    verified = json.loads(result["value"]["value"])
    assert (verified["index_schema_major"], verified["index_schema_minor"]) == (1, 1)
    assert verified["generator_version"] == generation
    assert verified["release_report"]["runtime_abi"] == {
        "min": ABIS[generation], "max": ABIS[generation],
    }
    bytecode = PROTOCOL.objects(archive)
    source.rename(work / "shared-source.txt")
    return {".xar": archive, ".xiaoc": bytecode}, {
        "cold": cold["modules"], "warm": hot["modules"],
        "archive_sha256": PROTOCOL.digest(archive),
        "dependency_lock_sha256": verified["release_report"]["dependency_lock_digest"],
        "generator": generation, "runtime_abi": verified["release_report"]["runtime_abi"],
        "archive_index": [1, 1], "optimization": verified["release_report"]["optimization_fingerprint"],
    }


def tutorial_objects(core, work, env):
    """由版本 32 的生产源码 VM 缓存写出十份教程字节码。"""
    manifest = json.loads((FREEZE / "tutorials.json").read_text(encoding="utf-8"))
    products = []
    for entry in manifest["tutorials"]:
        module = entry["module"]
        page = (FREEZE / entry["draft"]).read_text(encoding="utf-8")
        original = page.split("\x60\x60\x60xiao\n", 1)[1].split("\n\x60\x60\x60", 1)[0] + "\n"
        golden = page.split("\x60\x60\x60text\n", 1)[1].split("\n\x60\x60\x60", 1)[0] + "\n"
        for alias in ("std", "stdlib"):
            label = f"{module.removeprefix('stdlib.')}-{alias}"
            text = original if alias == "std" else original.replace("import std.", "import stdlib.")
            source = work / (label.replace("-", "_") + ".xiao")
            source.write_bytes(text.encode("utf-8"))
            assert PROTOCOL.digest(source) == entry["code"][alias]
            options = {**OPTIONS, "capabilities": entry["capability_mask"]}
            args = dict(language_version="0.1.0", runtime_version="0.1.0", target=TARGET,
                        optimization={"level": 0, "debug": False},
                        source={"module": "main", "path": str(source), "text": text}, options=options)
            _, first = protocol_call(core, work, f"{label}-cold", "run", env, **args)
            _, second = protocol_call(core, work, f"{label}-hot", "run", env, **args)
            for result, status in [(first, "written"), (second, "hit")]:
                assert result["exit_code"] == 0 and output(result) == golden, (label, result)
                assert result["cache"]["status"] == status, (label, result["cache"])
                assert result["cache"]["verified"]
            digest = first["cache"]["digest"]
            assert second["cache"]["digest"] == digest
            bytecode = Path(env["XIAO_HOME"]) / "cache/objects/xiaoc/sha256" / digest[:2] / f"{digest}.xiaoc"
            assert PROTOCOL.digest(bytecode) == digest
            source.rename(source.with_suffix(".txt"))
            products.append((32, label, bytecode, "run_xiaoc", options, golden))
    return products


def output(result):
    """还原 VM 的公开标准输出。"""
    return "".join(event["data"]["text"] for event in result.get("events", [])
                   if event["kind"] == "intrinsic_output")


def run_cell(core, work, env, consumer, product):
    """用所选消费者实跑一个网格，核对预检及用户事件。"""
    producer, name, path, operation, options, golden = product
    label = f"g{consumer}-on-g{producer}-{name}"
    versions, result = protocol_call(core, work, label, operation, env,
                                     path=str(path), options=options)
    assert (versions["codegen"], versions["runtime_abi"]) == (consumer, ABIS[consumer])
    events = result.get("events", [])
    code = (result.get("error") or result.get("report") or {}).get("code")
    if producer == consumer:
        assert (result["exit_code"], code, output(result)) == (0, None, golden), (label, result)
        assert result["metrics"]["dropped_events"] == 0
    else:
        expected = "X11-XIAOC-001" if operation == "run_xiaoc" else "X17-XAR-007"
        assert (result["exit_code"], code, events) == (2, expected, []), (label, result)
    print(label, result["exit_code"], code, len(events), flush=True)
    return {"producer": producer, "consumer": consumer, "artifact": name,
            "operation": operation, "sha256": PROTOCOL.digest(path),
            "capabilities": options["capabilities"], "exit": result["exit_code"],
            "code": code, "events": len(events), "stdout_utf8_bytes": len(output(result).encode())}


def main():
    """保存原始协议帧与可归档的实测汇总。"""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("baseline", type=Path)
    parser.add_argument("candidate", type=Path)
    parser.add_argument("baseline_stdlib", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    work = args.output.resolve()
    work.mkdir(parents=True, exist_ok=False)
    cores = {31: args.baseline.resolve(), 32: args.candidate.resolve()}
    envs = {}
    cache = {}
    products = []
    for generation, core in cores.items():
        per_gen = work / str(generation)
        per_gen.mkdir()
        env = dict(os.environ, XIAO_HOME=str(per_gen / "home"),
                   XIAO_STDLIB_ROOT=str(args.baseline_stdlib.resolve() if generation == 31 else ROOT / "stdlib"))
        env.pop("XIAO_ACTIVE_ENV", None)
        envs[generation] = env
        files, cache[str(generation)] = release_archive(core, per_gen, env, generation)
        for suffix, operation in [(".xiaoc", "run_xiaoc"), (".xar", "run_archive")]:
            path = files[suffix]
            if generation == 31:
                original = FIXTURE / ("previous" + suffix)
                assert PROTOCOL.digest(path) == PROTOCOL.digest(original), (path, original)
                path = original
            products.append((generation, "shared" + suffix, path, operation, OPTIONS, "true\n"))
    products.extend(tutorial_objects(cores[32], work / "32", envs[32]))
    rows = [run_cell(core, work, envs[consumer], consumer, product)
            for consumer, core in cores.items() for product in products]
    PROTOCOL.put_json(work / "matrix.json", {
        "baseline": "ad4cf9c7",
        "cores": {str(generation): PROTOCOL.digest(core) for generation, core in cores.items()},
        "shared_source_sha256": PROTOCOL.digest(FIXTURE / "previous.xiao.txt"),
        "shared_archive_cache": cache, "rows": rows,
    })


if __name__ == "__main__":
    main()
