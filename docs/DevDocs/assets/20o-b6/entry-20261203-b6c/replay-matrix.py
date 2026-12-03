"""在真实 30/31 核心上生成并回放载体，保存跨代预检原始帧。"""

import argparse
import importlib.util
import json
import os
from pathlib import Path
import subprocess


HERE = Path(__file__).resolve().parent
WORKSPACE = HERE.parents[4]
B4_PROTOCOL = HERE.parents[1] / "20o-b4/entry-20261202-b4c/replay-matrix.py"
SPEC = importlib.util.spec_from_file_location("carrier_protocol", B4_PROTOCOL)
protocol = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(protocol)

TARGET = dict(triple="x86_64-pc-windows-msvc", pointer_width=64, endian="little", object_format="coff")
OPTIONS = dict(capabilities=0, event_capacity=4096, max_call_depth=256, timeout_ms=None)
SOURCE = WORKSPACE / "core/rust/crates/xiao-driver/tests/20o_b6_carrier/tools.xiao"


def context(root, label, library, runtime=None):
    """用独立缓存、标准库源码和对应的发布 Runtime 执行各代。"""
    env = dict(os.environ, XIAO_HOME=str(root / f"home-{label}"), XIAO_STDLIB_ROOT=str(library))
    env.pop("XIAO_ACTIVE_ENV", None)
    if runtime is not None:
        env["XIAO_RUNTIME_LIBRARY"] = str(runtime)
    return env


def check_result(name, result, expected_exit, expected_code=None):
    """同代核对正常执行，跨代核对诊断身份与零事件。"""
    events = result.get("events", [])
    code = (result.get("report") or result.get("error") or {}).get("code")
    print(name, "exit", result["exit_code"], "code", code, "events", len(events), flush=True)
    assert result["exit_code"] == expected_exit and code == expected_code, (name, result)
    if expected_exit == 0:
        assert all(event["kind"] != "intrinsic_output" for event in events), (name, result)
    else:
        assert not events, (name, result)
    return {"exit_code": expected_exit, "code": code, "events": len(events)}


def pre_version(args):
    """同版本号比较入口基线和已接线核心，实测新 TAC 项。"""
    root = args.output
    source = root / "main.xiao"
    source.write_bytes(SOURCE.read_bytes())
    candidate_env = context(root, "candidate", WORKSPACE / "stdlib")
    versions, result = protocol.call(
        args.candidate, root, "candidate-source", "run", candidate_env,
        language_version="0.1.0", runtime_version="0.1.0", target=TARGET,
        options=OPTIONS, optimization={"level": 0, "debug": False},
        source={"module": "main", "path": str(source), "text": source.read_text(encoding="utf-8")},
    )
    assert (versions["runtime_abi"], versions["codegen"]) == (65558, 30), versions
    check_result("candidate-source", result, 0)
    archive, _ = protocol.build_archive(args.candidate, root, "b6-pre", source, candidate_env)
    xiaoc = protocol.objects(archive)
    for label, core, env, expected in [
        ("baseline", args.baseline, context(root, "baseline", args.baseline_stdlib), 2),
        ("candidate", args.candidate, candidate_env, 0),
    ]:
        versions, result = protocol.call(
            core, root, label, "run_xiaoc", env, path=str(xiaoc), options=OPTIONS,
        )
        assert (versions["runtime_abi"], versions["codegen"]) == (65558, 30), versions
        print(label, "core", protocol.digest(core), "ABI", versions["runtime_abi"], "generator", versions["codegen"])
        check_result(label, result, expected, "X11-XIAOC-001" if expected else None)
    print("pre-version-xiaoc", protocol.digest(xiaoc))
    print("pre-version-index", protocol.digest(archive.with_suffix(".index.pb")))


def matrix(args):
    """重建同一份旧源码，并分别校验两代产品与 B6 两种导入的实物。"""
    root = args.output
    cores = {30: args.baseline, 31: args.candidate}
    runtimes = {30: args.baseline_runtime, 31: args.candidate_runtime}
    envs = {
        generation: context(root, generation, library, runtimes[generation])
        for generation, library in [(30, args.baseline_stdlib), (31, WORKSPACE / "stdlib")]
    }
    source = root / "main.xiao"
    source.write_bytes(args.old_source.read_bytes())
    products = []
    cache = {}
    for generation, core in cores.items():
        label = f"old-source-{generation}"
        archive, cold = protocol.build_archive(core, root, label, source, envs[generation])
        warm_archive, warm = protocol.build_archive(core, root, f"{label}-warm", source, envs[generation])
        assert cold["modules"] and all(row["status"] == "written" for row in cold["modules"]), cold
        assert warm["modules"] and all(row["status"] == "hit" for row in warm["modules"]), warm
        assert protocol.digest(archive) == protocol.digest(warm_archive)
        cache[str(generation)] = {"cold": cold, "warm": warm}
        products.extend([
            (generation, f"{label}-xar", archive, "run_archive"),
            (generation, f"{label}-xiaoc", protocol.objects(archive), "run_xiaoc"),
        ])
        for level in (0, 3):
            image = protocol.build_native(core, root, source, f"{label}-o{level}", level, envs[generation])
            products.append((generation, f"{label}-o{level}", image, "verify"))
            run = subprocess.run([image], env=envs[generation], capture_output=True, timeout=120)
            (root / f"{label}-o{level}.stdout.log").write_bytes(run.stdout)
            (root / f"{label}-o{level}.stderr.log").write_bytes(run.stderr)
            (root / f"{label}-o{level}.exit").write_text(f"{run.returncode}\n", encoding="ascii")
            assert (run.returncode, run.stdout, run.stderr) == (0, b"", b""), run
    source.rename(root / "source.txt")
    for label in ("short", "full"):
        portable = args.replay / label
        native = args.native / label
        products.extend([
            (31, f"b6-{label}-xar", portable / "main.xar", "run_archive"),
            (31, f"b6-{label}-xiaoc", portable / "main.xiaoc", "run_xiaoc"),
            *[(31, f"b6-{label}-o{level}", native / f"o{level}.exe", "verify") for level in (0, 3)],
        ])
    rows = {}
    for consumer, core in cores.items():
        for producer, label, artifact, operation in products:
            name = f"core-{consumer}-on-{label}"
            fields = {} if operation == "verify" else {"options": OPTIONS}
            versions, result = protocol.call(
                core, root, name, operation, envs[consumer], path=str(artifact), **fields,
            )
            assert (versions["codegen"], versions["runtime_abi"]) == (consumer, 65558 + (consumer == 31)), versions
            expected = None if consumer == producer else (
                "X11-XIAOC-001" if operation == "run_xiaoc" else "X17-XAR-007"
            )
            rows[name] = {
                **check_result(name, result, 2 if expected else 0, expected),
                "producer": producer, "consumer": consumer, "sha256": protocol.digest(artifact),
                "raw": f"{name}.json",
            }
    protocol.put_json(root / "matrix.json", {
        "cores": {str(version): {"path": str(path), "sha256": protocol.digest(path)}
                  for version, path in cores.items()},
        "runtimes": {str(version): {"path": str(path), "sha256": protocol.digest(path)}
                     for version, path in runtimes.items()},
        "cache": cache, "matrix": rows,
    })
    print(f"B6C 代际矩阵 {len(rows)} 项，含两代旧源重建")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("mode", choices=("pre", "matrix"))
    for name in ("baseline", "candidate", "baseline-stdlib", "output"):
        parser.add_argument(f"--{name}", type=lambda value: Path(value).resolve(), required=True)
    for name in ("baseline-runtime", "candidate-runtime", "old-source", "replay", "native"):
        parser.add_argument(f"--{name}", type=lambda value: Path(value).resolve())
    arguments = parser.parse_args()
    if arguments.mode == "matrix":
        for name in ("baseline_runtime", "candidate_runtime", "old_source", "replay", "native"):
            if getattr(arguments, name) is None:
                parser.error(f"matrix 需要 --{name.replace('_', '-')}")
    arguments.output.mkdir(parents=True, exist_ok=False)
    (pre_version if arguments.mode == "pre" else matrix)(arguments)
