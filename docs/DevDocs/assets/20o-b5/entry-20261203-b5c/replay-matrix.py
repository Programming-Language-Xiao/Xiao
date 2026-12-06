"""用实际 29/30 核心执行交叉预检、旧源码重建和冷热缓存回放。"""

import argparse
import importlib.util
import os
from pathlib import Path


def load_protocol():
    """复用 B4C 的生产协议帧与工具链调用。"""
    b4 = Path(__file__).resolve().parents[2] / "20o-b4/entry-20261202-b4c/replay-matrix.py"
    spec = importlib.util.spec_from_file_location("b4_protocol", b4)
    protocol = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(protocol)
    return protocol


def run(args):
    """同源旧样本与 B5 数值产物分别建立身份。"""
    protocol = load_protocol()
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    shared = dict(os.environ, XIAO_HOME=str(output / "home"))
    shared.pop("XIAO_ACTIVE_ENV", None)
    cores = {29: args.b4_core.resolve(), 30: args.b5_core.resolve()}
    runtimes = {29: args.b4_runtime.resolve(), 30: Path(shared["XIAO_RUNTIME_LIBRARY"]).resolve()}
    envs = {version: dict(shared, XIAO_RUNTIME_LIBRARY=str(runtimes[version]),
                          XIAO_STDLIB_ROOT=str(stdlib.resolve()))
            for version, stdlib in [(29, args.b4_stdlib), (30, Path("stdlib"))]}
    control = output / "old-source"
    control.mkdir()
    source = control / "main.xiao"
    source.write_bytes(args.b4_source.read_bytes())
    cases = []
    caches = {}
    for version, core in cores.items():
        env = envs[version]
        label = f"control-{version}"
        xar, cold = protocol.build_archive(core, output, label, source, env)
        warm_xar, warm = protocol.build_archive(core, output, f"{label}-warm", source, env)
        assert cold["modules"] and all(row["status"] == "written" for row in cold["modules"]), cold
        assert warm["modules"] and all(row["status"] == "hit" for row in warm["modules"]), warm
        assert protocol.digest(xar) == protocol.digest(warm_xar)
        caches[str(version)] = {"cold": cold, "warm": warm}
        cases.extend([
            (version, f"{label}-xar", xar, "run_archive"),
            (version, f"{label}-xiaoc", protocol.objects(xar), "run_xiaoc"),
            *[(version, f"{label}-o{level}",
               protocol.build_native(core, output, source, f"{label}-o{level}", level, env), "verify")
              for level in (0, 3)],
        ])
    source.rename(control / "source.txt")
    for mode in ("decimal-short", "decimal-full"):
        replay, native = args.replay.resolve() / mode, args.native.resolve() / mode
        cases.extend([
            (30, f"b5-{mode}-xar", replay / "main.xar", "run_archive"),
            (30, f"b5-{mode}-xiaoc", replay / "main.xiaoc", "run_xiaoc"),
            *[(30, f"b5-{mode}-o{level}", native / f"o{level}.exe", "verify") for level in (0, 3)],
        ])
    options = {"max_call_depth": 256, "event_capacity": 4096, "timeout_ms": None, "capabilities": 0}
    matrix = {}
    for consumer, core in cores.items():
        for producer, label, artifact, operation in cases:
            name = f"core-{consumer}-on-{label}"
            versions, result = protocol.call(core, output, name, operation, envs[consumer],
                path=str(artifact), **({} if operation == "verify" else {"options": options}))
            assert (versions["codegen"], versions["runtime_abi"]) == (consumer, 65557 + (consumer == 30)), versions
            events = result.get("events", [])
            exit_code = result["exit_code"]
            code = (result.get("error") or result.get("report") or {}).get("code")
            if consumer == producer:
                assert exit_code == 0, (name, result)
                assert all(event["kind"] != "intrinsic_output" for event in events), (name, result)
            else:
                assert exit_code == 2 and not events, (name, result)
                assert code == ("X11-XIAOC-001" if operation == "run_xiaoc" else "X17-XAR-007"), (name, result)
            matrix[name] = {"producer": producer, "consumer": consumer, "exit_code": exit_code,
                            "code": code, "events": len(events), "sha256": protocol.digest(artifact),
                            "raw": f"{name}.json"}
    protocol.put_json(output / "matrix.json", {
        "cores": {str(version): {"path": str(path), "sha256": protocol.digest(path)}
                  for version, path in cores.items()},
        "runtimes": {str(version): {"path": str(path), "sha256": protocol.digest(path)}
                     for version, path in runtimes.items()},
        "cache": caches, "matrix": matrix,
    })
    print(f"B5C 代际兼容 {len(matrix)} 项，两代旧源重建及冷写、热命中")


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("b4-core", "b4-runtime", "b4-stdlib", "b4-source", "b5-core", "replay", "native", "output"):
        parser.add_argument(f"--{name}", type=Path, required=True)
    run(parser.parse_args())
