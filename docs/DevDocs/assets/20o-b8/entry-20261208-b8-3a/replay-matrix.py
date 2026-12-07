"""回放生成器 32 和 33 对同一旧模块生成的便携工件。"""

import argparse
import hashlib
import importlib.util
import re
import os
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[4]
B7 = HERE.parents[1] / "20o-b7/entry-20261204-b7-6a/replay-matrix.py"
SPEC = importlib.util.spec_from_file_location("b7_replay", B7)
REPLAY = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(REPLAY)
REPLAY.ABIS = {32: 65560, 33: 65561}


def http_vm(core, work, env):
    """用现有源码缓存生成带 HTTP 规范依赖的字节码。"""
    source = work / "http_local.xiao"
    text = ('from std.http import client_open\n'
            'client = client_open()\n'
            'print(true)\n')
    source.write_bytes(text.encode())
    fields = dict(language_version="0.1.0", runtime_version="0.1.0", target=REPLAY.TARGET,
                  optimization={"level": 0, "debug": False},
                  source={"module": "main", "path": str(source), "text": text},
                  options=REPLAY.OPTIONS)
    observations = []
    for phase, status in [("cold", "written"), ("hot", "hit")]:
        _, outcome = REPLAY.protocol_call(core, work, f"http-{phase}", "run", env, **fields)
        assert outcome["exit_code"] == 0 and REPLAY.output(outcome) == "true\n", outcome
        assert outcome["cache"]["status"] == status and outcome["cache"]["verified"], outcome
        observations.append(outcome["cache"]["digest"])
    digest, warm = observations
    assert digest == warm
    bytecode = Path(env["XIAO_HOME"]) / "cache/objects/xiaoc/sha256" / digest[:2] / f"{digest}.xiaoc"
    assert REPLAY.PROTOCOL.digest(bytecode) == digest
    identity = bytecode.read_bytes()
    declaration = ROOT / "core/rust/crates/xiao-intrinsics/intrinsics.json"
    intrinsics = hashlib.sha256(declaration.read_bytes().replace(b"\r\n", b"\n")).hexdigest()
    module = re.search(rb"stdlib\.http:sha256=[a-f0-9]{64}", identity)
    assert module is not None
    assert f"intrinsics:sha256={intrinsics}".encode() in identity
    assert b"generator:33" in identity
    assert b"stdlib-interface:1" in identity
    source.rename(source.with_suffix(".txt"))
    return (33, "http-local", bytecode, "run_xiaoc", REPLAY.OPTIONS, "true\n"), {
        "cold": "written",
        "hot": "hit",
        "bytecode_sha256": digest,
        "intrinsics_sha256": intrinsics,
        "module_fingerprint": module.group().decode(),
    }


def main():
    """用两个核心各自冷写、热读并移除源码后交叉回放。"""
    parser = argparse.ArgumentParser(description=__doc__)
    for name in ("baseline", "candidate", "baseline_stdlib", "output"):
        parser.add_argument(name, type=Path)
    args = parser.parse_args()
    output = args.output.resolve()
    output.mkdir(parents=True)
    cores = {32: args.baseline.resolve(), 33: args.candidate.resolve()}
    products = {}
    environments = {}
    metadata = {}
    for generation, core in cores.items():
        work = output / str(generation)
        work.mkdir()
        env = dict(os.environ, XIAO_HOME=str(work / "home"),
                   XIAO_STDLIB_ROOT=str(args.baseline_stdlib.resolve() if generation == 32 else ROOT / "stdlib"))
        env.pop("XIAO_ACTIVE_ENV", None)
        environments[generation] = env
        products[generation], metadata[generation] = REPLAY.release_archive(core, work, env, generation)

    http, http_metadata = http_vm(cores[33], output / "33", environments[33])
    cells = []
    for consumer, core in cores.items():
        for producer, files in products.items():
            for suffix, path in files.items():
                operation = "run_xiaoc" if suffix == ".xiaoc" else "run_archive"
                product = (producer, suffix[1:], path, operation, REPLAY.OPTIONS, "true\n")
                cells.append(REPLAY.run_cell(core, output / str(consumer), environments[consumer], consumer, product))
        cells.append(REPLAY.run_cell(core, output / str(consumer), environments[consumer], consumer, http))
    REPLAY.PROTOCOL.put_json(output / "matrix.json", {
        "cores": {generation: REPLAY.PROTOCOL.digest(core) for generation, core in cores.items()},
        "metadata": metadata,
        "http_vm": http_metadata,
        "cells": cells,
    })


if __name__ == "__main__":
    main()
