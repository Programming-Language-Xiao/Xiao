"""将 B8 client/server 精确入口结果复核为逐编号压力矩阵。"""

import argparse
from importlib import import_module
import json
import os
from pathlib import Path
import platform
import re
from statistics import median
import subprocess

native = import_module("b8-native")


CASES = {
    "N01": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N02": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N03": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N04": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N05": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N06": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N07": {"client": ["http::client::tests::framing"],
            "server": ["http::server::tests::rejected_messages"]},
    "N08": {"client": ["http::client::tests::preflight"],
            "server": ["http::server::tests::valid_messages"]},
    "N09": {"client": ["http::client::tests::tls_peer::verify",
                         "http::client::tests::positive_and_reuse"],
            "server": []},
    "N10": {"client": ["http::client::tests::resolver::verify",
                       "http::client::tests::mismatched_peer"], "server": []},
    "N11": {"client": ["http::client::tests::preflight"],
            "server": ["http::server::tests::binding_and_capabilities"]},
}
ENTRIES = {
    "client": "http-client-tests-b8_1_http_client",
    "server": "http-server-tests-b8_2_http_server",
    "abi": "abi_http-tests-b8_3b_http_abi",
}
STRESS = {
    "slow_head_body": ["http::server::tests::deadlines_and_queue"],
    "connection_queue_rate_limits": ["http::server::tests::deadlines_and_queue",
                                     "http::client::tests::handles_and_limits",
                                     "http::client::tests::resources::reservation_limits"],
    "keep_alive_pool_reuse_and_idle_drain": ["http::client::tests::positive_and_reuse",
                                              "http::client::tests::resources::exchange_life",
                                              "http::client::tests::resources::idle_drain"],
    "dns_cancel_and_snapshot_change": ["http::client::tests::resolver::verify"],
    "cancel_close_drain_resource_zero": ["http::client::tests::time_and_cancel",
                                         "http::server::tests::cancellation_and_drain"],
    "failure_old_output_and_no_partial_publish": ["http::client::tests::framing",
                                                   "abi_http::tests::b8_3b_http_abi"],
}


def exact_result(directory, entry, side):
    result_path = directory / f"{entry}.json"
    if not result_path.is_file():
        tests = {
            "client": ("xiao-runtime-http", "http::client::tests::b8_1_http_client"),
            "server": ("xiao-runtime-http", "http::server::tests::b8_2_http_server"),
            "abi": ("xiao-runtime-http", "abi_http::tests::b8_3b_http_abi"),
        }
        crate, name = tests[side]
        directory.mkdir(parents=True, exist_ok=True)
        try:
            native.exact(directory, dict(os.environ, CARGO_TERM_COLOR="never"), crate, None, name)
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            return {"passed": False, "error": str(error), "evidence": result_path.name}
    result = json.loads(result_path.read_text(encoding="utf-8"))
    passed = result.get("exit") == 0 and result.get("counts") == [1, 0, 0]
    passed = passed and result.get("exact_passes") == 1
    if side == "client":
        log = directory / f"{entry}.stdout.log"
        marker = b"N10 peer-mismatch dial=closed checkout=closed"
        passed = passed and log.is_file() and log.read_bytes().splitlines().count(marker) == 1
    return {"passed": passed, "evidence": result_path.name,
            "counts": result.get("counts"), "exact_passes": result.get("exact_passes")}


def cancellation(output):
    """每个读数来自重新执行精确客户端入口的独立进程。"""
    name = "http::client::tests::b8_1_http_client"
    env = dict(os.environ, CARGO_TERM_COLOR="never")
    attempts = []
    for index in range(1, 6):
        attempt = output / f"cancel-{index}"
        attempt.mkdir()
        try:
            native.exact(attempt, env, "xiao-runtime-http", None, name)
            log = attempt / f"{ENTRIES['client']}.stdout.log"
            raw, = re.findall(rb"(?m)^dns-cancel-cleanup-ms=(\d+\.\d+)\r?$", log.read_bytes())
            attempts.append({"directory": attempt.name, "cleanup_ms": float(raw)})
        except (OSError, ValueError, subprocess.SubprocessError) as error:
            attempts.append({"directory": attempt.name, "error": str(error)})
    values = [item["cleanup_ms"] for item in attempts if "cleanup_ms" in item]
    middle, largest = (median(values), max(values)) if len(values) == 5 else (None, None)
    return {"attempts": attempts, "median_ms": middle, "max_ms": largest,
            "passed": middle is not None and middle <= 100 and largest <= 1000}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--native-dir", required=True, type=Path)
    parser.add_argument("--output", required=True, type=Path)
    args = parser.parse_args()
    directory = args.native_dir.resolve()
    output = args.output.resolve()
    output.parent.mkdir(parents=True, exist_ok=True)
    entries = {side: exact_result(directory, entry, side) for side, entry in ENTRIES.items()}
    numbering = {}
    for case, coverage in CASES.items():
        sides = {}
        for side, tests in coverage.items():
            if not tests:
                sides[side] = {"state": "not_applicable", "tests": []}
                continue
            result = entries[side]
            sides[side] = {"state": "passed" if result["passed"] else "failed",
                           "tests": tests, "entry": result["evidence"]}
        numbering[case] = sides
    pressure = {}
    for name, tests in STRESS.items():
        sides = {"abi" if test.startswith("abi_http::") else test.split("::")[1] for test in tests}
        pressure[name] = {"state": "passed" if all(entries[side]["passed"] for side in sides)
                          else "failed", "tests": tests}
    cleanup = cancellation(output.parent) if entries["client"]["passed"] else {
        "attempts": [], "passed": False}
    passed = all(value["passed"] for value in entries.values()) and cleanup["passed"]
    report = {
        "schema": 1,
        "platform": platform.platform(),
        "ci": {key: os.environ.get(key) for key in ("GITHUB_SHA", "GITHUB_RUN_ID", "GITHUB_JOB",
                                                   "XIAO_B8_JOB_ID", "GITHUB_RUN_ATTEMPT")},
        "native_entries": entries,
        "numbered_matrix": numbering,
        "pressure_matrix": pressure,
        "cancellation": cleanup,
        "limitations": [
            "持续高并发拒绝服务负载未运行",
            "服务端 TLS 不在冻结 B8 生产范围内",
        ],
        "passed": passed,
    }
    output.write_text(json.dumps(report, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(report, ensure_ascii=False, indent=2))
    return int(not passed)


if __name__ == "__main__":
    raise SystemExit(main())
