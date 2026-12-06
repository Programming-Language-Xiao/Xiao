"""复核 B6D 的冻结教程、平台证据、登记与 B7 交接。"""

import argparse
from copy import deepcopy
from hashlib import sha256
from importlib import import_module
import json
from pathlib import Path
import re
import sys
import tomllib
from zipfile import ZipFile


HERE = Path(__file__).resolve().parent
REPO = HERE.parents[4]
FREEZE = HERE.parent / "entry-20261203-b6-0"
FORMATS = {
    "x86_64-pc-windows-msvc": ("Windows", "coff"),
    "x86_64-unknown-linux-gnu": ("Linux", "elf"),
    "aarch64-apple-darwin": ("macOS", "macho"),
}
IDS = ("stdlib.regex", "stdlib.compression", "stdlib.fmt.template")
GATES = ("workspace", "clippy", "fmt", "docs", "usedocs", "layout", "coverage", "lock",
         "lock-workspace", "lock-benchmark", "workflow", "git-diff-check", "performance-self-test")
sys.path.insert(0, str(REPO / "tools/gates"))
performance_gate = import_module("b3-module-performance")


def read_json(path):
    return json.loads(path.read_bytes())


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest(payload, record):
    require(len(payload) == record["bytes"] and sha256(payload).hexdigest() == record["sha256"],
            "原件摘要失配")
    return payload


def exact(entry, log, name):
    require(entry["test"] == name and log.count(b"test result: ") == 1, "精确入口名称或摘要失配")
    counts, = re.findall(rb"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;", log)
    hits = re.findall(rb"(?m)^test " + name.encode() + rb" \.\.\. ok\r?$", log)
    require(entry["counts"] == list(map(int, counts)) and entry["exact_name_passes"] == len(hits),
            "精确入口计数失配")
    passed = entry["exit"] == 0 and entry["counts"] == [1, 0, 0] and len(hits) == 1
    require(entry["state"] == ("passed" if passed else "failed"), "精确入口状态失配")


def output(actual, stderr, golden, exit_code):
    require(actual == golden and not stderr and exit_code == 0, "教程输出或退出码失配")


def native(record, module, variant, level, target):
    require((record["module"], record["alias"], record["optimization"], record["target"])
            == (module, variant, level, target), "原生入口身份失配")
    require(record["object_format"] == FORMATS[target][1] and record["verification"] == "complete"
            and record["declared"] == record["observed"] and not record["unclassified"],
            "原生产物验证失配")
    require((record["runtime_abi"], record["generator"], record["stdlib_interface"], record["capabilities"])
            == (0x10017, 31, 1, 32), "原生版本或权限失配")
    if record["object_format"] == "coff":
        require(record["map"] and record["map"]["artifact_sha256"] == record["binary"]["sha256"],
                "COFF 映射未绑定同次链接")


def audit_tutorials(archive, target, tutorials):
    if tutorials["state"] == "unverified":
        return
    root = tutorials["archive_root"]
    identity = json.loads(archive.read(f"{root}/identity.json"))
    require(identity["host"] == identity["target"] == target, "教程宿主与目标不符")
    runtime = identity["controlled"]["XIAO_RUNTIME_LIBRARY"]
    digest(archive.read(f"{root}/runtime-build.jsonl"), identity["controlled"]["runtime_build_log"])
    runs = {}
    for case in read_json(FREEZE / "tutorials.json")["examples"]:
        module = case["module"].split(".")[-1]
        source = (FREEZE / case["source"]).read_bytes()
        golden = (FREEZE / case["stdout"]).read_bytes()
        swapped = source
        for short, full in zip(case["imports"]["std"], case["imports"]["stdlib"], strict=True):
            swapped = swapped.replace(f"import {short} as ".encode(), f"import {full} as ".encode(), 1)
        for backend in ("vm", "native"):
            prefix = f"{root}/{module}-{backend}"
            name = case[f"{backend}_exact"]
            entry = json.loads(archive.read(f"{prefix}/entry.json"))
            require(entry == tutorials["entries"][name], "平台教程入口回执失配")
            log = digest(archive.read(f"{prefix}/stdout.log"), entry["stdout"])
            digest(archive.read(f"{prefix}/stderr.log"), entry["stderr"])
            exact(entry, log, name)
            process = json.loads(archive.read(f"{prefix}/test-process.json"))
            require(process["pid"] > 0 and process["test"] == name and process["binary"]["bytes"] > 0,
                    "测试进程身份失配")
            runs[name] = entry["state"]
            if entry["state"] != "passed":
                continue
            for variant, expected in (("as-written", source), ("swapped", swapped)):
                if backend == "vm":
                    base = f"{prefix}/{variant}"
                    run = json.loads(archive.read(f"{base}/vm.json"))
                    require(archive.read(f"{base}/source.xiao") == expected and run["error"] is None
                            and set(case["imports"]["stdlib"]) <= set(run["loaded_modules"]),
                            "VM 源码或导入失配")
                    output(archive.read(f"{base}/stdout.bin"), archive.read(f"{base}/stderr.bin"),
                           golden, run["exit"])
                    continue
                for level in (0, 3):
                    base = f"{prefix}/{variant}-o{level}/program"
                    record = json.loads(archive.read(f"{base}.tutorial-artifact.json"))
                    native(record, case["module"], variant, level, target)
                    exe = base + (".exe" if FORMATS[target][1] == "coff" else "")
                    digest(archive.read(exe), record["binary"])
                    digest(archive.read(f"{base}.ll"), record["llvm"])
                    require(digest(archive.read(f"{base}.xiao"), record["source"]) == expected
                            and record["runtime"] == runtime, "原生源码或 Runtime 失配")
                    if record["map"]:
                        digest(archive.read(f"{exe}.map"), record["map"]["file"])
                    run = json.loads(archive.read(f"{base}.tutorial-run.json"))
                    actual = digest(archive.read(f"{base}.actual.stdout"), run["stdout"])
                    stderr = digest(archive.read(f"{base}.actual.stderr"), run["stderr"])
                    require(digest(archive.read(f"{base}.expected.stdout"), run["expected_stdout"]) == golden,
                            "原生黄金失配")
                    output(actual, stderr, golden, run["exit"])
    require(tutorials["state"] == ("passed" if all(v == "passed" for v in runs.values()) else "failed"),
            "平台教程状态失配")


def batch_count(rows):
    require(len(rows) == 5 and len({(row["pid"], row["started_unix_ns"]) for row in rows}) == 5,
            "需要五个独立性能进程")


def audit_performance(archive, target, performance):
    if performance["state"] == "unverified":
        return
    record = performance["report"]
    report = json.loads(digest(archive.read(record["path"]), record))
    root = record["path"].rsplit("/", 1)[0]
    protocol = performance_gate.B6_PROTOCOL
    require(report["target"] == target and report["protocol"] == protocol, "性能平台或冻结预算失配")
    identity = json.loads(digest(archive.read(f"{root}/identity.json"), report["identity"]))
    after = digest(archive.read(f"{root}/source-after.json"), report["source_after"])
    before = digest(archive.read(f"{root}/source-before.json"), identity["source"])
    require(identity["target"] == target and identity["profile"] == "release"
            and identity["clock"] == "host" and not identity["test_failpoints"]
            and not identity["runtime_features"]
            and (not report["identity_unchanged"] or before == after)
            and report["identity_unchanged"] == performance["identity_unchanged"], "性能源码或 Runtime 身份失配")
    expected = {(m, case, size, backend) for m in performance_gate.b6.MODULES
                for case, size in performance_gate.b6.cases(m) for backend in protocol["seconds_limits"]}
    seen, passed, batches = set(), 0, 0
    for module, result in report["modules"].items():
        for row in result["rows"]:
            key = (module, row["case"], row["size"], row["backend"])
            require(key not in seen, "性能组合重复")
            seen.add(key)
            batches += len(row["batches"])
            if row["status"] == "passed":
                batch_count(row["batches"])
                resident = (row["maximum_warmup_increment_bytes"]
                            if performance_gate.b6.single_run_memory(module, row["case"])
                            else row["maximum_resident_increment_bytes"])
                require(resident <= protocol["data_memory_limit_bytes"][module]
                        and max(batch["window_seconds"] for batch in row["batches"])
                        <= protocol["seconds_limits"][row["backend"]]
                        and (not row["doubling_ratio_judged"] or
                             row["doubling_ratio"] <= protocol["maximum_doubling_ratio"]),
                        "性能通过记录超过冻结预算")
                passed += 1
    require(seen == expected and (passed, batches, len(seen)) ==
            (performance["groups_passed"], performance["batches"], performance["groups_total"]),
            "性能矩阵组合或批次失配")
    complete = (report["passed"] and report["identity_unchanged"] and passed == len(seen)
                and performance["sample_exit"] == performance["audit_exit"] == 0)
    require(performance["state"] == ("passed" if complete else "failed"), "性能状态失配")


def claims(closeout, platforms, evidence):
    targets = platforms["targets"]
    require(set(targets) == set(FORMATS), "三平台清单缺项")
    missing = []
    for target, platform in targets.items():
        ci = platform["ci"]
        if ci["state"] != "passed":
            missing.append(target)
            continue
        run, attempt, job = (ci[key] for key in ("run_id", "run_attempt", "job_id"))
        require(all(isinstance(value, int) and value > 0 for value in (run, attempt, job))
                and ci["artifact_name"] == f"b6d-{FORMATS[target][0]}-{run}-{attempt}"
                and re.fullmatch(r"[a-f0-9]{40}", ci["head_sha"]),
                "维护回归 run、attempt、job 或工件身份失配")
    require(closeout["missing_ci"] == missing, "三平台 CI 声明失配")
    complete = (not missing and all(evidence["gates"][name]["exit"] == 0 for name in GATES)
                and all(all(target[key]["state"] == "passed"
                            for key in ("tutorials", "performance", "host_probe", "regex_pause"))
                        for target in targets.values()))
    registry = closeout["registry"]
    require(set(registry["modules"]) == set(IDS), "B6 登记覆盖范围失配")
    for entry in registry["modules"].values():
        require(entry["after"]["status"] != "verified" or (registry["authorized_if_complete"] and complete),
                "registry 证据不足")
        require(not complete or entry["after"]["status"] == "verified", "证据齐备时应升级登记")
    require(registry["decision"] == ("upgrade_verified" if complete else "keep_planned"),
            "registry 判定与验收证据失配")
    require(closeout["b6_passed"] is closeout["b6_internal_closeout_ready"] is complete
            and closeout["status"] == ("passed" if complete else "restricted"), "B6 收口状态失配")


def handoff(data, toml, closeout):
    require(data == toml, "B7 交接两种格式字段失配")
    require(data["b7_started"] is closeout["b7_started"] is False, "B7 误记为已开始")
    frozen = read_json(FREEZE / "freeze.json")
    require(data["versions"] == closeout["versions"] == frozen["candidate_versions"]
            and data["b6_passed"] == closeout["b6_passed"] and data["status"] == closeout["status"]
            and data["open_items"] == closeout["open_items"], "B7 交接与 B6 收口失配")
    expected = {module["canonical"]: [func["signature"] for func in module["functions"]]
                for module in frozen["modules"]}
    require(data["exports"] == expected, "B7 交接签名偏离冻结件")


def check_pages():
    for case in read_json(FREEZE / "tutorials.json")["examples"]:
        module = case["module"].split(".")[-1]
        page_name = "fmt-extensions" if module == "fmt" else module
        page = (REPO / f"docs/UseDocs/library/{page_name}.md").read_bytes()
        for key, fence in (("source", b"xiao"), ("stdout", b"text")):
            reference = (FREEZE / case[key]).read_bytes()
            fixture = (REPO / case[f"target_{key}"]).read_bytes()
            marker = f"<!-- b6-{key} -->\n".encode()
            block = marker + b"```" + fence + b"\n" + reference + b"```\n"
            require(page.count(marker) == 1 and block in page and fixture == reference,
                    "教程页面或夹具偏离冻结字节")


def self_negative(closeout, platforms, evidence, data, toml, archive):
    windows = platforms["targets"][next(iter(FORMATS))]["tutorials"]
    entry = windows["entries"]["b6d_regex_tutorial_vm"]
    prefix = windows["archive_root"]
    log = archive.read(f"{prefix}/regex-vm/stdout.log")
    artifact = json.loads(archive.read(f"{prefix}/regex-native/as-written-o0/program.tutorial-artifact.json"))
    golden = (FREEZE / read_json(FREEZE / "tutorials.json")["examples"][0]["stdout"]).read_bytes()
    duplicate = [{"pid": 7, "started_unix_ns": "11"}] * 5
    missing_platform = deepcopy(platforms)
    missing_platform["targets"].pop("aarch64-apple-darwin")
    upgraded = deepcopy(closeout)
    upgraded["registry"]["decision"] = "keep_planned"
    started = dict(data, b7_started=True)
    cases = (
        ("exact-count", exact, (entry | {"counts": [0, 0, 0]}, log, entry["test"])),
        ("golden-bytes", output, (golden + b"x", b"", golden, 0)),
        ("coff-map", native, (artifact | {"map": None}, IDS[0], "as-written", 0, next(iter(FORMATS)))),
        ("duplicate-processes", batch_count, (duplicate,)),
        ("missing-platform", claims, (closeout, missing_platform, evidence)),
        ("premature-registry", claims, (upgraded, platforms, evidence)),
        ("handoff-field", handoff, (data, toml | {"open_items": ["占位差异"]}, closeout)),
        ("b7-started", handoff, (started, started, closeout)),
    )
    results = []
    for name, check, args in cases:
        try:
            check(*args)
        except ValueError as error:
            results.append({"case": name, "state": "rejected", "reason": str(error)})
        else:
            raise ValueError(f"自反例逃过检查 {name}")
    return {"schema_version": 1, "status": "passed", "total": len(results), "cases": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    closeout, platforms, evidence, data = (read_json(HERE / name) for name in
                                         ("closeout.json", "platforms.json", "evidence.json", "b7-handoff.json"))
    toml = tomllib.loads((HERE / "b7-handoff.toml").read_text(encoding="utf-8"))
    check_pages()
    handoff(data, toml, closeout)
    claims(closeout, platforms, evidence)
    registry = {item["id"]: item for item in read_json(REPO / "docs/module-registry.json")["modules"]}
    for module, item in closeout["registry"]["modules"].items():
        require(registry[module] == item["after"], "registry 差分与当前文件失配")
    require(registry["stdlib.fmt"] == closeout["registry"]["b1_fmt"], "B1 fmt 登记失配")
    bundle = evidence["archive"]
    path = HERE / bundle["path"]
    digest(path.read_bytes(), bundle)
    with ZipFile(path) as archive:
        for target, platform in platforms["targets"].items():
            audit_tutorials(archive, target, platform["tutorials"])
            audit_performance(archive, target, platform["performance"])
        result = self_negative(closeout, platforms, evidence, data, toml, archive)
    if args.self_test:
        print(json.dumps(result, ensure_ascii=False, indent=2))
    else:
        require(result == read_json(HERE / "self-negative-result.json"), "自反例回执失配")
        print(f"B6D {closeout['status']} · {result['total']} 个自反例均拒绝")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
