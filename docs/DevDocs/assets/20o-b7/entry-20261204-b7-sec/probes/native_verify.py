"""用两代核心只读验证 Windows 原生元数据，保留协议原始输出。"""

import argparse
import importlib.util
import json
import os
from pathlib import Path

from replay import LOGS, digest, save_json


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("snapshot", type=Path)
    parser.add_argument("old_core", type=Path)
    parser.add_argument("old_stdlib", type=Path)
    parser.add_argument("old_native", type=Path)
    args = parser.parse_args()
    snapshot = args.snapshot.resolve()
    module_path = snapshot / "docs/DevDocs/assets/20o-b7/entry-20261204-b7-6a/replay-matrix.py"
    spec = importlib.util.spec_from_file_location("b7_matrix", module_path)
    matrix = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(matrix)
    replay = json.loads((LOGS / "replay.json").read_bytes())
    tutorial = next(row for row in replay["tests"] if row["name"] == "release-b7b_tls_tutorial_native")
    new_native = snapshot / tutorial["tutorial_evidence_dir"] / "as-written-o0/program.exe"
    cores = {31: args.old_core.resolve(), 32: snapshot / "core/rust/target/release/xiao-core.exe"}
    roots = {31: args.old_stdlib.resolve(), 32: snapshot / "stdlib"}
    products = {31: args.old_native.resolve(), 32: new_native}
    rows = []
    for consumer, core in cores.items():
        env = dict(os.environ, XIAO_STDLIB_ROOT=str(roots[consumer]),
                   XIAO_HOME=str(snapshot / f"target/b7-sec/native-{consumer}-home"))
        env.pop("XIAO_ACTIVE_ENV", None)
        for producer, product in products.items():
            label = f"verify-native-{producer}-on-{consumer}"
            versions, result = matrix.protocol_call(core, LOGS, label, "verify", env,
                                                    path=str(product), detail=True)
            assert versions["codegen"] == consumer and versions["runtime_abi"] == matrix.ABIS[consumer]
            assert not result.get("events")
            entry = {"producer": producer, "consumer": consumer, "product_sha256": digest(product),
                     "core_sha256": digest(core), "exit": result["exit_code"]}
            if producer == consumer:
                assert result["exit_code"] == 0
                checked = json.loads(result["value"]["value"])["native_metadata"]
                assert checked["generator_version"] == producer
                assert checked["runtime_abi_min"] == checked["runtime_abi_max"] == matrix.ABIS[producer]
                if producer == 32:
                    assert checked["required_capabilities"] == 258
                entry["metadata"] = checked
            else:
                assert result["exit_code"] == 2
                code = (result.get("error") or result.get("report") or {}).get("code")
                if code is None:
                    code = result["diagnostics"][0]["code"]
                assert code == "X17-XAR-007"
                entry["code"] = code
            rows.append(entry)
    save_json(LOGS / "native-compatibility.json", rows)


if __name__ == "__main__":
    main()
