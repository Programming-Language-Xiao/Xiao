"""按冻结清单复核 B5D 的教程原件、收口状态与交接。"""

import argparse
from copy import deepcopy
import hashlib
import json
from pathlib import Path
import re
import tomllib
import zipfile


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
FREEZE = HERE.parent / "entry-20261202-b5-0"
FORMATS = {
    "x86_64-pc-windows-msvc": ("Windows", "coff"),
    "x86_64-unknown-linux-gnu": ("Linux", "elf"),
    "aarch64-apple-darwin": ("macOS", "macho"),
}
GATES = ("workspace", "clippy", "fmt", "docs", "layout", "coverage", "git-diff-check")


def read_json(path):
    return json.loads(path.read_bytes())


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def check_identity(path, identity):
    require(identity["bytes"] == path.stat().st_size and identity["sha256"] == sha(path),
            f"原件摘要失配：{path.name}")


def examples():
    return read_json(FREEZE / "tutorials.json")["examples"]


def check_exact(record, name):
    require(record["state"] == "passed" and record["test"] == name and record["exit"] == 0
            and record["counts"] == [1, 0, 0] and record["exact_name_passes"] == 1,
            "精确入口名称、退出或计数失配")


def check_output(actual, stderr, golden, exit_code):
    require(actual == golden and not stderr and exit_code == 0, "教程 stdout、stderr 或退出码失配")


def check_native(record, module, variant, optimization, target):
    require(record["module"] == module and record["alias"] == variant
            and record["optimization"] == optimization and record["target"] == target
            and record["object_format"] == FORMATS[target][1] and record["verification"] == "complete"
            and record["declared"] == record["observed"] and not record["unclassified"],
            "原生验证状态、平台或组件失配")
    require(record["generator"] == 30 and record["runtime_abi"] == 0x10016 and record["stdlib_interface"] == 1
            and record["capabilities"] == 32, "原生版本或运行能力失配")
    if record["object_format"] == "coff":
        link_map = record["map"]
        require(link_map and link_map["artifact_sha256"] == record["binary"]["sha256"], "COFF 链接映射未绑定")


def audit_tutorials(root, target):
    identity = read_json(root / "identity.json")
    require(identity["target"] == identity["host"] == target, "教程宿主与目标不符")
    require("release: 1.96.0" in identity["rustc"].splitlines(), "Rust 版本失配")
    runtime = identity["controlled"]["XIAO_RUNTIME_LIBRARY"]
    check_identity(root / "runtime-build.jsonl", identity["controlled"]["runtime_build_log"])
    summary = {"state": "passed", "entries": {}, "vm_executions": 0, "native": []}
    for case in examples():
        module = case["module"].split(".")[-1]
        source = (FREEZE / case["source"]).read_bytes()
        alternate = source
        for short, full in zip(case["imports"]["std"], case["imports"]["stdlib"], strict=True):
            alternate = alternate.replace(f"import {short} as ".encode(), f"import {full} as ".encode(), 1)
        golden = (FREEZE / case["stdout"]).read_bytes()
        for backend in ("vm", "native"):
            entry_dir = root / f"{module}-{backend}"
            entry = read_json(entry_dir / "entry.json")
            name = case[f"{backend}_exact"]
            check_exact(entry, name)
            for stream in ("stdout", "stderr"):
                check_identity(entry_dir / f"{stream}.log", entry[stream])
            stdout = (entry_dir / "stdout.log").read_bytes()
            summaries = re.findall(rb"(?m)^test result: [^\r\n]+", stdout)
            require(re.findall(rb"(?m)^test (\w+) \.\.\. ok\r?$", stdout) == [name.encode()]
                    and len(summaries) == 1
                    and summaries[0].startswith(b"test result: ok. 1 passed; 0 failed; 0 ignored;"),
                    "精确入口原始日志名称或计数失配")
            summary["entries"][name] = {key: entry[key] for key in ("state", "test", "exit", "counts", "exact_name_passes")}
            for variant, expected_source in (("as-written", source), ("swapped", alternate)):
                if backend == "vm":
                    vm_dir = entry_dir / variant
                    run = read_json(vm_dir / "vm.json")
                    require((vm_dir / "source.xiao").read_bytes() == expected_source
                            and run["variant"] == variant and run["error"] is None
                            and run["capabilities"] == 32
                            and set(case["imports"]["stdlib"]) <= set(run["loaded_modules"]),
                            "VM 导入或源码失配")
                    check_output((vm_dir / "stdout.bin").read_bytes(), (vm_dir / "stderr.bin").read_bytes(),
                                 golden, run["exit"])
                    summary["vm_executions"] += 1
                    continue
                for level in (0, 3):
                    native_dir = entry_dir / f"{variant}-o{level}"
                    record = read_json(native_dir / "program.tutorial-artifact.json")
                    check_native(record, case["module"], variant, level, target)
                    exe = "program.exe" if target == "x86_64-pc-windows-msvc" else "program"
                    check_identity(native_dir / exe, record["binary"])
                    check_identity(native_dir / "program.ll", record["llvm"])
                    check_identity(native_dir / "program.xiao", record["source"])
                    require((native_dir / "program.xiao").read_bytes() == expected_source
                            and record["runtime"] == runtime, "原生源码或发布 Runtime 失配")
                    if record["map"]:
                        check_identity(native_dir / f"{exe}.map", record["map"]["file"])
                    run = read_json(native_dir / "program.tutorial-run.json")
                    for file, key in (("expected.stdout", "expected_stdout"), ("actual.stdout", "stdout"),
                                      ("actual.stderr", "stderr")):
                        check_identity(native_dir / f"program.{file}", run[key])
                    check_output((native_dir / "program.actual.stdout").read_bytes(),
                                 (native_dir / "program.actual.stderr").read_bytes(), golden, run["exit"])
                    require((native_dir / "program.expected.stdout").read_bytes() == golden, "原生黄金失配")
                    fields = ("module", "alias", "target", "optimization", "object_format", "verification", "declared",
                              "observed", "unclassified", "generator", "runtime_abi", "stdlib_interface", "capabilities",
                              "binary", "map")
                    summary["native"].append({key: record[key] for key in fields})
    return summary


def check_batch_count(row):
    require(len(row["batches"]) == 5 and len({(batch["pid"], batch["started_unix_ns"])
                                             for batch in row["batches"]}) == 5, "性能独立批次缺失或重复")


def check_platforms(platforms, archive):
    for target, platform in platforms["targets"].items():
        tutorials = platform["tutorials"]
        if tutorials["state"] == "passed":
            require(len(tutorials["entries"]) == 8 and tutorials["vm_executions"] == 8
                    and len(tutorials["native"]) == 16, "平台教程计数失配")
            for case in examples():
                for backend in ("vm", "native"):
                    name = case[f"{backend}_exact"]
                    check_exact(tutorials["entries"][name], name)
                for variant in ("as-written", "swapped"):
                    for level in (0, 3):
                        matches = [item for item in tutorials["native"]
                                   if (item["module"], item["alias"], item["optimization"])
                                   == (case["module"], variant, level)]
                        require(len(matches) == 1, "原生产物缺项或重复")
                        check_native(matches[0], case["module"], variant, level, target)
        performance = platform["performance"]
        if performance["state"] == "unverified":
            continue
        binding = performance["report"]
        payload = archive.read(binding["path"])
        require(hashlib.sha256(payload).hexdigest() == binding["sha256"] and len(payload) == binding["bytes"],
                "性能报告摘要失配")
        report = json.loads(payload)
        require(report["target"] == target and report["protocol"] == performance["protocol"]
                and report["identity_unchanged"] == performance["same_source_before_after"], "性能身份失配")
        require(set(report["modules"]) == {"decimal", "fractions", "statistics", "random"}, "性能模块缺项")
        rows = [row for module in report["modules"].values() for row in module["rows"]]
        passed = [row for row in rows if row["status"] == "passed"]
        require(len(rows) == performance["groups_total"] == 72 and len(passed) == performance["groups_passed"]
                and sum(len(row["batches"]) for row in rows) == performance["batches"], "性能矩阵计数失配")
        for row in passed:
            check_batch_count(row)
        if performance["state"] == "passed":
            require(len(passed) == 72 and report["passed"] and performance["sample_exit"] == performance["audit_exit"] == 0,
                    "性能通过声明缺证")


def check_claims(closeout, platforms, evidence):
    targets = platforms["targets"]
    require(set(targets) == set(FORMATS), "三平台清单缺项")
    missing_ci = [target for target in FORMATS if targets[target]["ci"]["state"] != "passed"]
    require(closeout["missing_ci"] == missing_ci, "CI 平台覆盖声明失配")
    has_gates = all(evidence["gates"][name]["exit"] == 0 for name in GATES)
    complete = (not missing_ci and has_gates
                and all(platform["tutorials"]["state"] == platform["performance"]["state"]
                        == platform["host_probe"]["state"] == "passed" for platform in targets.values()))
    registry = closeout["registry"]
    for entry in registry["modules"].values():
        if entry["after"]["status"] == "verified":
            require(registry["authorized_if_complete"] and complete, "registry 缺证或未授权升级")
    require(closeout["b5_passed"] == closeout["b5_internal_closeout_ready"] == complete,
            "B5 收口完成状态失配")
    require(closeout["status"] == ("passed" if complete else "restricted"), "B5 收口状态失配")


def check_handoff(handoff, toml, closeout):
    require(json.dumps(handoff, sort_keys=True) == json.dumps(toml, sort_keys=True),
            "B6 交接 JSON 与 TOML 字段失配")
    require(handoff["b6_started"] is closeout["b6_started"] is False, "B6 交接误记为已开工")
    require(handoff["status"] == closeout["status"] and handoff["b5_passed"] == closeout["b5_passed"]
            and handoff["versions"] == closeout["versions"], "B6 交接与 B5 收口失配")
    frozen = read_json(FREEZE / "freeze.json")
    actual = [module["exports"] for module in handoff["modules"]]
    expected = [[export["signature"] for export in module["exports"]] for module in frozen["modules"]]
    require(actual == expected and handoff["versions"] == frozen["versions"]["candidate"], "B6 签名或版本失配")


def negative_checks(closeout, platforms, evidence, handoff, toml):
    win = platforms["targets"]["x86_64-pc-windows-msvc"]["tutorials"]
    test, entry = next(iter(win["entries"].items()))
    native = win["native"][0]
    golden = (FREEZE / examples()[0]["stdout"]).read_bytes()
    row = {"batches": [{"pid": n, "started_unix_ns": str(n)} for n in range(1, 6)]}
    check_batch_count(row)
    check_exact(entry, test)
    check_output(golden, b"", golden, 0)

    no_platform = deepcopy(platforms)
    del no_platform["targets"]["aarch64-apple-darwin"]
    verified = deepcopy(closeout)
    next(iter(verified["registry"]["modules"].values()))["after"]["status"] = "verified"
    cases = (
        ("exact_count_missing", "精确入口", lambda: check_exact(entry | {"counts": [0, 0, 0]}, test)),
        ("tutorial_stdout_changed", "教程 stdout", lambda: check_output(golden + b"\n", b"", golden, 0)),
        ("coff_map_missing", "COFF", lambda: check_native(native | {"map": None}, native["module"],
                                                         native["alias"], native["optimization"], native["target"])),
        ("performance_batch_missing", "性能独立批次", lambda: check_batch_count({"batches": row["batches"][:-1]})),
        ("platform_missing", "三平台", lambda: check_claims(closeout, no_platform, evidence)),
        ("registry_verified_without_ci", "registry", lambda: check_claims(verified, platforms, evidence)),
        ("handoff_field_missing", "字段失配", lambda: check_handoff(handoff, {k: v for k, v in toml.items()
                                                                           if k != "versions"}, closeout)),
        ("b6_started", "已开工", lambda: check_handoff(handoff | {"b6_started": True},
                                                     toml | {"b6_started": True}, closeout)),
    )
    results = []
    for name, expected, check in cases:
        try:
            check()
        except ValueError as error:
            require(expected in str(error), f"{name} 拒绝原因错误：{error}")
            results.append({"case": name, "exit": 1, "reason": str(error)})
        else:
            raise ValueError(f"自反例被接纳：{name}")
    return {"schema_version": 1, "batch": "B5D", "exit": 0, "control_exit": 0,
            "observed_rejections": len(results), "cases": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--tutorials", type=Path, help="复核本机教程目录及原生产物")
    parser.add_argument("--target", choices=FORMATS, help="与 --tutorials 一起使用")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.tutorials:
        require(args.target, "复核教程需要 --target")
        print(json.dumps(audit_tutorials(args.tutorials, args.target), ensure_ascii=False))
        return
    closeout = read_json(HERE / "closeout.json")
    platforms = read_json(HERE / "platforms.json")
    evidence = read_json(HERE / "evidence.json")
    handoff = read_json(HERE / "b6-handoff.json")
    toml = tomllib.loads((HERE / "b6-handoff.toml").read_text(encoding="utf-8"))
    check_claims(closeout, platforms, evidence)
    check_handoff(handoff, toml, closeout)
    registry = {entry["id"]: entry for entry in read_json(REPO / "docs/module-registry.json")["modules"]}
    require(all(registry[key] == item["after"] for key, item in closeout["registry"]["modules"].items()),
            "registry 与本次登记差分不符")
    archive = evidence["archive"]
    require(handoff["source"] == closeout["source"] == evidence["source"], "收口源码身份失配")
    check_identity(HERE / archive["path"], archive)
    with zipfile.ZipFile(HERE / archive["path"]) as original:
        require(original.testzip() is None, "门禁证据 ZIP 损坏")
        check_platforms(platforms, original)
    if args.self_test:
        print(json.dumps(negative_checks(closeout, platforms, evidence, handoff, toml),
                         ensure_ascii=False, indent=2))
    else:
        require(read_json(HERE / "self-negative-result.json")
                == negative_checks(closeout, platforms, evidence, handoff, toml), "自反例回执不符")
        print(f"B5D {closeout['status']}，B6 交接逐字段一致")


if __name__ == "__main__":
    try:
        main()
    except (KeyError, OSError, ValueError) as error:
        raise SystemExit(str(error)) from error
