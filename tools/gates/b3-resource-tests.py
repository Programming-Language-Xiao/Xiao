"""采集 B3 六模块在 macOS 上的资源、边界及运行控制专测。"""

import argparse
from collections import Counter
from importlib import import_module
import json
import os
from pathlib import Path
import re
import subprocess
import sys
from zipfile import ZipFile


tutorials = import_module("b3-tutorials")
REPO = tutorials.REPO
TARGET = "aarch64-apple-darwin"
CONTRACT = REPO / "docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/resources.json"
PREVIOUS = REPO / "docs/DevDocs/assets/20o-b3/entry-20261124-b3-1/macos.zip"
NATIVE_TEST = "native::args_cli_matches_native_goldens_and_boundaries"
DRIVER_TESTS = ("20o_b3_time_tutorial", "20o_b3_args_cli", "20o_b3_fs_tutorial", "20o_b3_env", "20o_b3_log_vm")
PLATFORM_IGNORED = {
    "filesystem::tests::fs_windows_long_paths_allow_atomic_no_replace": "用例使用 Windows 长路径与目录项提交接口",
    "filesystem::tests::fs_rename_refuses_cross_volume_copy": "用例使用 Linux 的 /dev/shm 作为第二个文件系统",
}
TEST_LINE = re.compile(r"(?m)^test ([\w:]+) \.\.\. (ok|FAILED|ignored)(?:, ([^\n]+))?$")
SUMMARY = re.compile(r"(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;")


def commands():
    base = [*tutorials.CARGO, "test", *tutorials.MANIFEST]
    ordinary = ["--", "--show-output"]
    result = {"runtime": [*base, "-p", "xiao-runtime", "--lib", *ordinary]}
    features = ["--features", "args-cli-native-test"]
    for name in DRIVER_TESTS:
        result[name] = [*base, "-p", "xiao-driver", "--test", name,
                        *(features if name == "20o_b3_args_cli" else []), *ordinary]
    result["args-cli-native"] = [*base, "-p", "xiao-driver", "--test", "20o_b3_args_cli", *features,
                                 "--", NATIVE_TEST, "--exact", "--ignored", "--show-output"]
    return result


def test_results(stdout):
    text = stdout.decode("utf-8").replace("\r\n", "\n")
    rows = {}
    for match in TEST_LINE.finditer(text):
        name, status, reason = match.groups()
        if name in rows or (status == "ignored" and not reason):
            raise ValueError(f"用例重复或忽略原因缺失 {name}")
        rows[name] = {"status": status}
        if reason:
            rows[name]["reason"] = reason
    counts = Counter(row["status"] for row in rows.values())
    summary = [tuple(map(int, match)) for match in SUMMARY.findall(text)]
    if summary != [(counts["ok"], counts["FAILED"], counts["ignored"])]:
        raise ValueError(f"逐例记录与 Cargo 汇总不符 {summary}，{dict(counts)}")
    return rows, {"passed": counts["ok"], "failed": counts["FAILED"], "ignored": counts["ignored"]}


def resource_matrix(contract, suites):
    required = {}
    platform_ignored = {}
    for module, windows in contract["platforms"]["Windows"].items():
        hosts = [windows, contract["platforms"]["Linux"][module]]
        rows = [{row["test"]: row for row in unit["cases"]} for unit in hosts]
        common = rows[0].keys() & rows[1].keys()
        required[module] = {}
        for name in sorted(common):
            argv = rows[0][name]["argv"]
            suite = ("args-cli-native" if name == NATIVE_TEST else
                     argv[argv.index("--test") + 1] if "--test" in argv else "runtime")
            result = suites[suite].get(name, {"status": "missing"})
            required[module][name] = {"suite": suite, **result}
        for name in sorted(rows[0].keys() ^ rows[1].keys()):
            if name not in PLATFORM_IGNORED:
                raise ValueError(f"平台专用用例未登记忽略理由 {name}")
            platform_ignored[name] = {"module": module, "status": "ignored", "reason": PLATFORM_IGNORED[name]}
    return required, platform_ignored


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    root = parser.parse_args().root.resolve()
    host = subprocess.check_output(["rustc", "+1.96.0", "-vV"], text=True)
    if sys.platform != "darwin" or f"host: {TARGET}" not in host.splitlines():
        parser.error(f"需要实际 macOS {TARGET} runner")
    root.mkdir()
    env = dict(os.environ, CARGO_TERM_COLOR="never")
    with ZipFile(PREVIOUS) as archive:
        member, = (name for name in archive.namelist() if name.endswith("/std-o0/tutorial"))
        previous = root / "b3-1-g23"
        previous.write_bytes(archive.read(member))
    env["XIAO_B3_1_NATIVE_ARTIFACT"] = str(previous)
    env["XIAO_TARGET_TRIPLE"] = TARGET
    env["XIAO_RUNTIME_LIBRARY"] = str(REPO / "core/rust/target/release/libxiao_runtime.a")

    suites, observed = {}, {}
    for name, argv in commands().items():
        task = root / name
        work = task / "work"
        work.mkdir(parents=True)
        command, stdout = tutorials.capture(task, argv, dict(env, TMPDIR=str(work)))
        try:
            observed[name], counts = test_results(stdout)
            suites[name] = {"exit": command["exit"], "counts": counts, "cases": observed[name]}
        except ValueError as error:
            observed[name] = {}
            suites[name] = {"exit": command["exit"], "error": str(error)}
    required, ignored = resource_matrix(json.loads(CONTRACT.read_bytes()), observed)
    for name, row in ignored.items():
        print(f"test {name} ... ignored, {row['reason']}")
    passed = (all(row["exit"] == 0 and row.get("counts", {}).get("failed") == 0 for row in suites.values())
              and all(row["status"] == "ok" for module in required.values() for row in module.values()))
    tutorials.write_json(root / "resources.json", {
        "platform": "macOS", "target": TARGET, "rustc": host, "passed": passed,
        "ci": {key: env.get(name) for key, name in (("sha", "GITHUB_SHA"), ("run_id", "GITHUB_RUN_ID"),
               ("attempt", "GITHUB_RUN_ATTEMPT"), ("job_id", "XIAO_B3_JOB_ID"))},
        "fixture": {"archive": tutorials.identity(PREVIOUS), "member": member, "file": tutorials.identity(previous)},
        "suites": suites, "required": required, "platform_ignored": ignored,
    })
    for module, rows in required.items():
        print(f"{module}: {sum(row['status'] == 'ok' for row in rows.values())}/{len(rows)}")
    return int(not passed)


if __name__ == "__main__":
    sys.exit(main())
