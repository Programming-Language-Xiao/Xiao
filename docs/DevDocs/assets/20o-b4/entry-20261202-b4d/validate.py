"""核对 B4D 三平台回执、B4E 性能与 B5 交接。"""

import argparse
from contextlib import redirect_stdout
from functools import cache
from hashlib import sha256
from importlib import import_module
from io import StringIO
import json
import math
import os
from pathlib import Path
import re
import subprocess
import sys
from tarfile import open as open_tar
import tomllib
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[4]
FROZEN = ROOT.parent / "entry-20261201-b4-0"
sys.path.insert(0, str(REPO / "tools/gates"))
PERF = import_module("b3-module-performance")
MODULES = ("json", "toml")
FORMATS = {"x86_64-pc-windows-msvc": "coff", "x86_64-unknown-linux-gnu": "elf",
           "aarch64-apple-darwin": "macho"}
IMAGE_MAGIC = {"coff": b"MZ", "elf": b"\x7fELF", "macho": b"\xcf\xfa\xed\xfe"}
JOB_NAMES = dict(zip(FORMATS, ("Windows", "Linux", "macOS"), strict=True))
RUN_STEP = "Run B4D JSON and TOML tutorial entries"
UPLOAD_STEP = "Upload B4D tutorial evidence"
CI_FILE = "b4d-ci.json"
PERFORMANCE_FILE = "b4e-performance.json"
GATE_ARCHIVE = "b4e-gates.zip"
PERFORMANCE_RUN_STEP = "Run and audit B4E JSON and TOML release performance"
PERFORMANCE_UPLOAD_STEP = "Upload B4E performance evidence"
CI_HEAD = "548e732790fa433c5129497fcd59e93c334448fa"
B4D_MUTABLE_FILES = {".github/workflows/maintenance-regression.yml", "docs/module-registry.json",
                     *(f"docs/UseDocs/library/{module}.md" for module in MODULES)}
ENTRIES = {f"{module}-{backend}": [1, 0, 0]
           for module in MODULES for backend in ("vm", "native")}
GATES = {"workspace", "clippy", "fmt", "docs", "usedocs", "layout", "coverage", "diff-check",
         "lock-core", "lock-bench", "lock-diff", "benchmark", "benchmark-driver", "actionlint",
         "b1-vm", "b1-native", "b1-guards"}
B4E_GATES = {"workspace", "clippy", "fmt", "docs", "usedocs", "layout", "coverage", "diff-check", "actionlint",
             "b3-protocol", "b4-protocol", *ENTRIES}
NEGATIVES = {
    "ci_count_missing_one": "三平台精确入口计数",
    "performance_tier_missing": "性能样本缺档",
    "registry_upgraded_without_authorization": "registry 未授权升级",
    "handoff_field_missing": "B4 交接缺字段",
}


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def load(path):
    return json.loads(path.read_bytes())


def fingerprint(data):
    return {"sha256": sha256(data).hexdigest(), "bytes": len(data)}


def matches(data, record):
    return all(record[key] == value for key, value in fingerprint(data).items())


def matches_text(data, record):
    """仓库文本允许 Git 的 LF/CRLF 签出差异。黄金和执行原件仍逐字比较。"""
    lf = data.replace(b"\r\n", b"\n")
    return matches(lf, record) or matches(lf.replace(b"\n", b"\r\n"), record)


@cache
def historical_file(name):
    git = ["cmd.exe", "/d", "/c", "git"] if os.name == "nt" else ["git"]
    return subprocess.check_output([*git, "show", f"{CI_HEAD}:{name}"], cwd=REPO)


def check_input_files(identity, evidence):
    require(set(identity["files"]) == set(evidence["tutorial_inputs"]), "教程执行输入缺项")
    for name, entry in identity["files"].items():
        contents = historical_file(name) if name in B4D_MUTABLE_FILES else (REPO / name).read_bytes()
        comparison = matches if name.endswith((".md", ".xiao", ".stdout")) else matches_text
        require(comparison(contents, entry), f"运行所用文件与交付不符 {name}")


def components(module):
    return ["env", "json", "rc", *(["toml"] if module == "toml" else []), "value", "weak"]


def frozen_versions(contract):
    version = contract["implementation"]["version_candidate"]
    return {key: version[key] for key in ("runtime_abi", "generator", "stdlib_interface",
                                          "archive_index", "xiaoc_container", "xar_container")}


def sources(case, original):
    swapped = original
    for name, (first, second) in case["import_aliases"].items():
        old = f"import {first} as {name}\n".encode()
        require(original.splitlines(keepends=True).count(old) == 1, "冻结导入行不唯一")
        swapped = swapped.replace(old, f"import {second} as {name}\n".encode(), 1)
    return {"as-written": original, "swapped": swapped}


def tutorials(evidence):
    result = {}
    for case in load(FROZEN / "tutorials.json")["cases"]:
        module = case["id"].split(".")[0]
        source = (FROZEN / case["source"]["path"]).read_bytes()
        golden = (FROZEN / case["stdout"]["path"]).read_bytes()
        page_path = REPO / f"docs/UseDocs/library/{module}.md"
        page = page_path.read_bytes()
        _, marker, body = page.partition(b"<!-- b4-executable-example -->\n```xiao\n")
        example, closing, rest = body.partition(b"\n```\n")
        _, text_fence, printed = rest.partition(b"\n```text\n")
        output, text_end, _ = printed.partition(b"\n```\n")
        require(marker and closing and text_fence and text_end, "教程围栏缺失")
        for key, frozen, extracted in (("source", source, example), ("stdout", golden, output)):
            fixture_path = case["future_fixture"][key]
            fixture = (REPO / fixture_path).read_bytes()
            recorded = evidence["tutorials"][module][key]
            require(matches(frozen, case[key]) and fixture == frozen == extracted + b"\n"
                    and recorded == {"path": fixture_path, **fingerprint(frozen)},
                    "教程黄金或源码与冻结字节不符")
        result[module] = (case, sources(case, source), golden)
    return result


def exact(log, name, *, allow_interleaved=False):
    rows = re.findall(rb"(?m)^test result: [^\r\n]*", log)
    prefix = rb"(?m)^test " + name.encode() + rb" \.\.\."
    named_ok = re.findall(prefix + rb" ok\r?$", log)
    # 既有 B1 入口用单线程打印探针正文，libtest 会把 ok 留在单独一行。
    interleaved = (allow_interleaved and len(re.findall(prefix, log)) == 1
                   and len(re.findall(rb"(?m)^ok\r?$", log)) == 1)
    return (len(rows) == 1 and rows[0].startswith(b"test result: ok. 1 passed; 0 failed; 0 ignored;")
            and (len(named_ok) == 1 or interleaved))


def validate_native(read, base, target, module, variant, level, source, golden, mask, versions, runtime):
    def file(suffix):
        return read(f"{base}/program{suffix}")

    artifact = json.loads(file(".tutorial-artifact.json"))
    output = json.loads(file(".tutorial-run.json"))
    major, minor = map(int, versions["runtime_abi"].split("."))
    require(artifact["generator"] == versions["generator"]
            and artifact["runtime_abi"] == ((major << 16) | minor)
            and artifact["stdlib_interface"] == versions["stdlib_interface"], "原生版本字段不符")
    fmt = FORMATS[target]
    binary = file(".exe" if fmt == "coff" else "")
    require(artifact["verification"] == "complete" and binary.startswith(IMAGE_MAGIC[fmt])
            and artifact["verifier"] == "verify_artifact_with_link_evidence"
            and artifact["target"] == target and artifact["object_format"] == fmt
            and artifact["module"] == f"stdlib.{module}"
            and artifact["alias"] == variant and artifact["optimization"] == level
            and artifact["capabilities"] == mask and artifact["declared"] == artifact["observed"] == components(module)
            and not artifact["unclassified"] and matches(binary, artifact["binary"])
            and matches(file(".ll"), artifact["llvm"])
            and file(".xiao") == source and matches(source, artifact["source"])
            and artifact["runtime"] == runtime, "原生产物或链接身份不符")
    if fmt == "coff":
        binding = artifact["map"]
        require(binding["artifact_sha256"] == artifact["binary"]["sha256"]
                and matches(file(".exe.map"), binding["file"]), "COFF 映像与链接映射未绑定")
    require(output["exit"] == 0 and output["launch"]["program"] == artifact["binary"]["path"]
            and not output["launch"]["argv"] and not output["launch"]["environment"]
            and file(".expected.stdout") == file(".actual.stdout") == golden
            and matches(golden, output["stdout"]) and matches(golden, output["expected_stdout"])
            and file(".actual.stderr") == b"" and matches(b"", output["stderr"]),
            "原生进程、退出码或输出不符")
    return {key: artifact[key] for key in ("module", "alias", "optimization", "object_format", "verification",
                                           "declared", "observed", "binary", "map")}


def validate_tutorials(read, target, record, evidence, cases, versions):
    require(record["counts"] == ENTRIES, "精确入口计数缺项或不符")
    identity = json.loads(read("identity.json"))
    require(identity["target"] == identity["host"] == target, "宿主与执行目标不符")
    check_input_files(identity, evidence)
    controlled = identity["controlled"]
    runtime = controlled["XIAO_RUNTIME_LIBRARY"]
    require(all(controlled[name]["bytes"] > 0 for name in ("XIAO_CLANG", "XIAO_LLC", "XIAO_LLVM_AS")),
            "受控工具缺项")
    require(matches(read("runtime-build.jsonl"), controlled["runtime_build_log"]), "Runtime 构建证据不符")
    require(json.loads(read("tutorials.json")) == dict.fromkeys(ENTRIES, "passed"), "教程汇总入口缺项")
    native, vm_executions = [], 0
    for key, counts in record["counts"].items():
        module, backend = key.split("-")
        case, variants, golden = cases[module]
        entry = json.loads(read(f"{key}/entry.json"))
        log = read(f"{key}/stdout.log")
        name = f"{module}_tutorial_matches_{backend}_golden"
        require(entry["counts"] == counts and entry["exit"] == 0 and entry["test"] == name
                and entry["exact_name_passes"] == 1 and entry["state"] == "passed"
                and "--exact" in entry["argv"] and ("--ignored" in entry["argv"]) == (backend == "native")
                and exact(log, name) and matches(log, entry["stdout"])
                and matches(read(f"{key}/stderr.log"), entry["stderr"]), "精确入口计数或日志不符")
        for variant, source in variants.items():
            mask = case["runner_capability_mask"]
            if backend == "vm":
                base = f"{key}/{variant}"
                vm = json.loads(read(f"{base}/vm.json"))
                require(vm["variant"] == variant and vm["exit"] == 0 and vm["error"] is None
                        and vm["capabilities"] == mask and all(f"stdlib.{name}" in vm["loaded_modules"]
                                                              for name in case["import_aliases"])
                        and read(f"{base}/source.xiao") == source
                        and read(f"{base}/stdout.bin") == golden and read(f"{base}/stderr.bin") == b"",
                        "VM 导入、退出码或输出不符")
                vm_executions += 1
            else:
                for level in (0, 3):
                    base = f"{key}/{variant}-o{level}"
                    native.append(validate_native(read, base, target, module, variant, level, source,
                                                  golden, mask, versions, runtime))
    return identity, {"identity": fingerprint(read("identity.json")), "runtime": runtime,
                      "vm_executions": vm_executions, "native": native}


def validate_local(target, record, evidence, cases, versions):
    require(record["attempt"] > 0, "执行尝试号缺失")
    archive = ROOT / record["archive"]
    require(matches(archive.read_bytes(), evidence["files"][record["archive"]]), "证据归档摘要不符")
    with ZipFile(archive) as bundle:
        identity, _ = validate_tutorials(lambda name: bundle.read(f"{record['prefix']}/{name}"),
                                         target, record, evidence, cases, versions)
    require(not identity["ci"]["GITHUB_RUN_ID"]
            and identity["base_commit"] == evidence["source"]["base_commit"], "本机执行与基线身份不符")


def ci_job(run, target, job_id, *required_steps):
    jobs = [job for job in run["jobs"] if job["databaseId"] == job_id]
    require(len(jobs) == 1, "CI 作业缺失")
    job = jobs[0]
    steps = {step["name"]: step["conclusion"] for step in job["steps"]}
    require(run["workflowName"] == "Xiao maintenance regression"
            and run["conclusion"] == job["conclusion"] == "success"
            and job["name"] == f"Native differential regression ({JOB_NAMES[target]})"
            and all(steps.get(step) == "success" for step in required_steps), "CI 作业或必测步骤不符")


def ci_artifact(run, artifact, name):
    require(artifact["name"] == name and artifact["id"] > 0 and artifact["size_in_bytes"] > 0
            and artifact["workflow_run"]["id"] == run["databaseId"]
            and artifact["workflow_run"]["head_sha"] == run["headSha"]
            and re.fullmatch(r"sha256:[0-9a-f]{64}", artifact["digest"]), "CI 产物身份不符")
    return {"id": artifact["id"], "name": name, "bytes": artifact["size_in_bytes"],
            "sha256": artifact["digest"].removeprefix("sha256:")}


def read_ci_tutorial(target, record, archive, evidence, cases, versions):
    require(matches(archive.read_bytes(), record["artifact"]), "CI 下载 ZIP 摘要不符")
    prefix = f"b4d-{record['run']}-{record['attempt']}"
    with ZipFile(archive) as bundle:
        require(bundle.namelist() == [f"{prefix}.tar.gz"], "CI 工件内层归档不符")
        with bundle.open(f"{prefix}.tar.gz") as stream, open_tar(fileobj=stream, mode="r:gz") as tar:
            def read(name):
                with tar.extractfile(f"{prefix}/{name}") as member:
                    return member.read()

            identity, summary = validate_tutorials(read, target, record, evidence, cases, versions)
    ci = identity["ci"]
    require(ci["GITHUB_SHA"] == ci["GITHUB_WORKFLOW_SHA"] == identity["base_commit"] == CI_HEAD
            and int(ci["GITHUB_RUN_ID"]) == record["run"] and int(ci["GITHUB_RUN_ATTEMPT"]) == record["attempt"]
            and int(ci["XIAO_B4_JOB_ID"]) == record["job"] and ci["RUNNER_OS"] == JOB_NAMES[target]
            and ci["GITHUB_JOB"] == "native-regression", "CI 工件与运行或作业身份不符")
    return summary


def validate_ci(evidence, platforms, cases, versions, archive_root):
    runs = load(ROOT / CI_FILE)
    maintenance = runs["maintenance"]
    require(evidence["ci_receipt"] == {
        "run_json": CI_FILE, "maintenance": 46813619073, "workspace": 46813619097,
        "attempt": 1, "head_sha": CI_HEAD,
        "artifacts": {target: row["ci"]["artifact"] for target, row in platforms["targets"].items() if row["ci"]},
    }, "CI 回执与平台清单不一致")
    for kind, count in (("maintenance", 6), ("workspace", 1)):
        run = runs[kind]
        require(run["databaseId"] == evidence["ci_receipt"][kind] and run["attempt"] == 1
                and run["headSha"] == CI_HEAD and run["status"] == "completed" and run["conclusion"] == "success"
                and len(run["jobs"]) == count and all(job["conclusion"] == "success" for job in run["jobs"]),
                f"B4D CI 运行身份不符 {kind}")
    for target, row in platforms["targets"].items():
        record = row["ci"]
        if record is None:
            continue
        require(record["counts"] == ENTRIES, "三平台精确入口计数缺项或不符")
        require(record["run"] == maintenance["databaseId"] and record["attempt"] == maintenance["attempt"],
                "B4D CI 运行或尝试不符")
        ci_job(maintenance, target, record["job"], RUN_STEP, UPLOAD_STEP)
        name = f"b4d-{JOB_NAMES[target]}-{record['run']}-{record['attempt']}"
        artifacts = [artifact for artifact in runs["artifacts"] if artifact["name"] == name]
        require(len(artifacts) == 1 and record["artifact"] == ci_artifact(maintenance, artifacts[0], name),
                "CI 产物记录缺失或不一致")
        summary = record["summary"]
        native = summary["native"]
        expected = {(f"stdlib.{module}", alias, level) for module in MODULES
                    for alias in ("as-written", "swapped") for level in (0, 3)}
        require(summary["vm_executions"] == 4 and len(native) == len(expected)
                and {(item["module"], item["alias"], item["optimization"]) for item in native} == expected,
                "CI 执行组合缺项")
        for item in native:
            require(item["verification"] == "complete" and item["object_format"] == FORMATS[target]
                    and item["declared"] == item["observed"] == components(item["module"].split(".")[1])
                    and (item["map"]["artifact_sha256"] == item["binary"]["sha256"]
                         if FORMATS[target] == "coff" else item["map"] is None), "CI 原生产物摘要不符")
        if archive_root is not None:
            require(read_ci_tutorial(target, record, archive_root / f"{name}.zip", evidence, cases, versions)
                    == summary, "CI 摘要与下载原件不符")


def validate_gates(evidence):
    gates = evidence["gates"]
    require(set(gates) == GATES, "工程门禁缺项")
    reports = {}
    with ZipFile(ROOT / evidence["gate_archive"]) as archive:
        for name, gate in gates.items():
            require(int(archive.read(gate["exit_file"])) == gate["exit"] == 0, f"门禁失败 {name}")
            reports[name] = archive.read(gate["stdout"]).decode("utf-8")
            archive.getinfo(gate["stderr"])
    for name, pattern in (("total", r"总体：(\d+)/(\d+)"), ("public", r"公共 API：(\d+)/(\d+)")):
        count = re.search(pattern, reports["coverage"])
        require(count and list(map(int, count.groups())) == evidence["coverage"][name],
                "文档覆盖率原件不符")
    covered, total = evidence["coverage"]["total"]
    public, public_total = evidence["coverage"]["public"]
    require(total > 0 and covered * 100 >= total * 90 and public == public_total > 0, "文档覆盖率未达门槛")
    for name, test in (("b1-vm", "b1_capabilities_have_vm_golden_outputs"),
                       ("b1-native", "b1_capabilities_match_native_golden_outputs")):
        require(exact(reports[name].encode(), test, allow_interleaved=True), f"B1 精确入口计数不符 {name}")
    require("B1-GUARDS passed=28 total=28" in reports["b1-guards"], "B1 守卫计数缺项")
    counts = workspace_counts(reports["workspace"])
    require(counts == evidence["workspace_counts"], "Windows 全仓计数与原始日志不符")
    linux = evidence["linux_workspace"]
    with ZipFile(ROOT / evidence["gate_archive"]) as archive:
        require(int(archive.read(linux["exit_file"])) == linux["exit"] == 0, "Linux 全仓门禁失败")
        require(workspace_counts(archive.read(linux["stdout"]).decode("utf-8")) == linux["counts"],
                "Linux 全仓计数与原始日志不符")
        archive.getinfo(linux["stderr"])
    baseline_audit = ROOT.parent / "entry-20261202-b4c/logs/b1-workspace-audit.stdout.log"
    names = re.findall(r"(?m)^(resource|contract) (\w+) ok$", baseline_audit.read_text(encoding="utf-8"))
    passed = {kind: sum(row_kind == kind and re.search(rf"(?m)^test (?:[\w:]+::)?{test} \.\.\. ok$",
                                                      reports["workspace"]) is not None
                        for row_kind, test in names) for kind in ("resource", "contract")}
    require(passed == {"resource": 18, "contract": 9}
            and passed == {"resource": evidence["b1"]["resources"], "contract": evidence["b1"]["contracts"]},
            "B1 工作区资源或契约计数缺项")


def workspace_counts(log):
    pattern = r"(?m)^test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored; \d+ measured; (\d+) filtered out;"
    groups = [list(map(int, row)) for row in re.findall(pattern, log)]
    require(groups and not any(row[1] for row in groups) and "\ntest result: FAILED." not in log,
            "全仓计数缺失或存在失败")
    return dict(zip(("passed", "failed", "ignored", "filtered"), map(sum, zip(*groups)), strict=True))


def validate_baseline(evidence, platforms):
    baseline = evidence["baseline_ci"]
    require(baseline == platforms["baseline_ci"], "基线 CI 引用不一致")
    with ZipFile(ROOT / "baseline-ci.zip") as bundle:
        for name, count in (("maintenance", 6), ("workspace", 1)):
            run = json.loads(bundle.read(f"{name}.json"))
            require(run["databaseId"] == baseline[name] and run["attempt"] == baseline["attempt"]
                    and run["headSha"] == baseline["head_sha"] == evidence["source"]["base_commit"]
                    and run["conclusion"] == "success" and len(run["jobs"]) == count
                    and all(job["conclusion"] == "success" for job in run["jobs"])
                    and not any(step["name"] == RUN_STEP for job in run["jobs"] for step in job["steps"]),
                    f"基线 CI 记录失配 {name}")


def validate_b4e_gates(evidence):
    gates = evidence["b4e_gates"]
    require(gates["archive"] == GATE_ARCHIVE and set(gates["exits"]) == B4E_GATES, "B4E 工程门禁缺项")
    with ZipFile(ROOT / GATE_ARCHIVE) as archive:
        for name, code in gates["exits"].items():
            require(int(archive.read(f"{name}.exit")) == code == 0, f"B4E 门禁失败 {name}")
            archive.getinfo(f"{name}.stderr.log")
        log = archive.read("b4-protocol.stdout.log")
        require(exact(log, "b4_data_performance_protocol"), "B4E 性能协议精确入口计数不符")
        for entry in ENTRIES:
            module, backend = entry.split("-")
            require(exact(archive.read(f"{entry}.stdout.log"), f"{module}_tutorial_matches_{backend}_golden"),
                    f"B4E 教程精确入口计数不符 {entry}")
        require(workspace_counts(archive.read("workspace.stdout.log").decode("utf-8")) == gates["workspace_counts"],
                "B4E 全仓门禁计数不符")
        coverage = archive.read("coverage.stdout.log").decode("utf-8")
        for key, pattern in (("total", r"总体：(\d+)/(\d+)"), ("public", r"公共 API：(\d+)/(\d+)")):
            found = re.search(pattern, coverage)
            require(found and list(map(int, found.groups())) == gates["coverage"][key], "B4E 文档覆盖率不符")


def validate_performance_rowset(record):
    protocol = PERF.B4_PROTOCOL
    expected = {(module, case, size, backend) for module in MODULES
                for case, size in PERF.cases(module) for backend in PERF.BACKENDS}
    rows = {(row["module"], row["case"], row["size"], row["backend"]): row for row in record["rows"]}
    require(set(rows) == expected and len(record["rows"]) == len(expected), "性能样本缺档或重复")
    require(record["identity"]["profile"] == "release" and record["identity"]["clock"] == "host"
            and record["identity"]["test_failpoints"] is False and record["identity"]["runtime_features"] == [],
            "性能发布身份不符")
    for (module, case, size, backend), row in rows.items():
        seconds = row["median_seconds"]
        require(row["batches"] == protocol["independent_processes_per_group"], "性能样本缺批")
        require(math.isfinite(seconds) and seconds > 0 and row["maximum_resident_increment_bytes"] >= 0,
                "性能时间或驻留增量无效")
        prior = rows.get((module, case, size // 2, backend))
        require(prior is None or prior["median_seconds"] > 0, "前档性能中位数无效")
        ratio = seconds / prior["median_seconds"] if prior else None
        within_budget = (seconds <= PERF.BACKENDS[backend]
                         and row["maximum_resident_increment_bytes"] <= protocol["memory_limit_bytes"]
                         and (ratio is None or ratio <= protocol["maximum_doubling_ratio"]))
        require(row["doubling_ratio"] == ratio and row["status"] == ("passed" if within_budget else "failed"),
                "性能翻倍比或阈值判定不符")
    passed = all(row["status"] == "passed" for row in rows.values())
    require(record["passed"] is passed and record["audit_exit"] == int(not passed), "性能复算结论不符")


def read_performance(bundle):
    raw = bundle / "performance"
    report = load(raw / "performance.json")
    identity = load(raw / "identity.json")
    with redirect_stdout(StringIO()):
        audit_exit = PERF.audit(raw, "b4")
    require(int((bundle / "runner.exit").read_text(encoding="utf-8")) == audit_exit,
            "性能执行与离线复算退出码不符")
    rows = []
    for module in MODULES:
        for row in report["modules"][module]["rows"]:
            rows.append({"module": module, "batches": len(row["batches"]),
                         **{key: row[key] for key in ("case", "size", "backend", "status", "median_seconds",
                                                     "doubling_ratio", "maximum_resident_increment_bytes")}})
    return {"raw_directory": bundle.name, "audit_exit": audit_exit, "passed": report["passed"],
            "identity": {key: identity[key] for key in ("target", "profile", "clock", "test_failpoints",
                                                        "runtime_features", "runtime", "ci", "source")},
            "report": fingerprint((raw / "performance.json").read_bytes()), "rows": rows}


def validate_performance(performance, evidence, performance_root):
    targets = performance["targets"]
    require(performance["protocol"] == PERF.B4_PROTOCOL and set(targets) == set(FORMATS), "性能协议或平台缺项")
    for target, row in targets.items():
        pattern = f"b4e-perf-{JOB_NAMES[target]}-<run_id>-<attempt>"
        require(row["artifact_name_pattern"] == pattern, "性能产物命名不符")
        for kind in ("local", "ci"):
            record = row[kind]
            if record is None:
                continue
            validate_performance_rowset(record)
            identity = record["identity"]
            require(identity["target"] == target, "性能执行目标不符")
            ci = identity["ci"]
            if kind == "ci":
                require(record["passed"], "性能 CI 未通过")
                run = record["run"]
                ci_job(run, target, int(ci["XIAO_B4_JOB_ID"]), PERFORMANCE_RUN_STEP, PERFORMANCE_UPLOAD_STEP)
                require(run["headSha"] == ci["GITHUB_SHA"] and run["databaseId"] == int(ci["GITHUB_RUN_ID"])
                        and run["attempt"] == int(ci["GITHUB_RUN_ATTEMPT"])
                        and ci["RUNNER_OS"] == JOB_NAMES[target], "性能 CI 身份不符")
                name = pattern.replace("<run_id>", str(run["databaseId"])).replace("<attempt>", str(run["attempt"]))
                ci_artifact(run, record["artifact"], name)
            else:
                require(not ci, "本机性能回执带有 CI 身份")
                if performance_root is not None:
                    require(read_performance(performance_root / record["raw_directory"]) == record,
                            "本机性能矩阵与原始采样不符")
    missing_ci = sorted(target for target, row in targets.items() if row["ci"] is None)
    require(performance["missing_ci"] == missing_ci
            and ("b4_product_performance" in evidence["open_evidence"]) == bool(missing_ci),
            "性能 CI 缺项与收口判定不符")


def validate(evidence, closeout, platforms, handoff, toml, registry, performance,
             archive_root=None, performance_root=None):
    contract = load(FROZEN / "freeze.json")
    versions = frozen_versions(contract)
    require(closeout["versions"] == versions, "版本字段不符")
    require(set(platforms["targets"]) == set(FORMATS), "缺平台")
    required = {"schema_version", "status", "b5_started", "b4_internal_closeout_ready", "matrix_path",
                "source", "versions", "value_model", "modules", "limits", "error_codes", "deferred",
                "open_items", "b5_boundary"}
    require(set(handoff) == set(toml) == required, "B4 交接缺字段")
    cases = tutorials(evidence)
    missing = sorted(target for target, row in platforms["targets"].items() if row["ci"] is None)
    require(platforms["ci_complete"] == (not missing), "缺平台证据却申报齐全")
    require(closeout["missing_ci"] == missing, "缺平台清单不符")
    validate_ci(evidence, platforms, cases, versions, archive_root)
    require(closeout["performance"] == PERFORMANCE_FILE, "性能矩阵路径不符")
    validate_performance(performance, evidence, performance_root)
    require(closeout["other_missing"] == list(evidence["open_evidence"]), "剩余收口证据清单不符")
    decision = closeout["registry"]
    current = {module["id"]: module for module in registry["modules"]
               if module["id"] in {f"stdlib.{name}" for name in MODULES}}
    require(set(current) == set(decision["modules"]), "登记模块缺项")
    ready = not missing and not evidence["open_evidence"]
    for module, record in current.items():
        require(record["status"] != "verified" or decision["authorized_if_complete"],
                "registry 未授权升级")
        require(record["status"] != "verified" or ready, "registry 缺证升级")
        expected = "verified" if ready and decision["authorized_if_complete"] else "planned"
        require(record["status"] == expected, "登记状态与验收判定不符")
        require(record == decision["modules"][module]["after"], "登记差分与实际不符")
        short_name = module.split(".")[1]
        usedocs = f"docs/UseDocs/library/{short_name}.md"
        require(usedocs in record["usedocs"], "UseDocs 路径缺项")
        require(decision["modules"][module]["before"] == next(
            row for row in json.loads(historical_file(decision["path"]))["modules"] if row["id"] == module),
            "登记差分基线不是 B4D")
        page = (REPO / usedocs).read_bytes()
        status = re.search(rb"(?m)^status: ([^\r\n]+)", page)
        require(status and status[1].decode() == record["status"], "UseDocs 与登记状态不符")
    require(decision["decision"] == ("promote_verified" if ready and decision["authorized_if_complete"]
                                     else "keep_planned"), "登记升级决策与收口不符")
    expected_status = "passed" if ready else "restricted"
    require(closeout["status"] == expected_status and closeout["b4_internal_closeout_ready"] is ready
            and closeout["b5_started"] is False, "收口状态与证据不符")
    for target, row in platforms["targets"].items():
        if row["local"]:
            validate_local(target, row["local"], evidence, cases, versions)
    for name, value in evidence["files"].items():
        if value["scope"] == "repo":
            data = historical_file(name) if name in B4D_MUTABLE_FILES else (REPO / name).read_bytes()
            require(matches_text(data, value), f"原件摘要不符 {name}")
        else:
            comparison = matches_text if name.endswith(".json") else matches
            require(comparison((ROOT / name).read_bytes(), value), f"原件摘要不符 {name}")
    validate_baseline(evidence, platforms)
    validate_gates(evidence)
    validate_b4e_gates(evidence)
    require(json.dumps(handoff, sort_keys=True) == json.dumps(toml, sort_keys=True), "JSON 和 TOML 交接字段不一致")
    require(handoff["b5_started"] is False and handoff["b4_internal_closeout_ready"] is ready
            and handoff["status"] == expected_status and handoff["versions"] == versions
            and handoff["source"] == evidence["source"] and handoff["value_model"] == contract["shared_model"]["type"]
            and handoff["b5_boundary"] == {
                "planning": "docs/DevDocs/20o-b5-numeric-libraries-plan.md",
                "value_and_number_semantics": "JSON 数字保存原始 ASCII token，B5 数值类型和显式转换由 B5-0 单独冻结。",
            }
            and handoff["matrix_path"] == (ROOT / "closeout.json").relative_to(REPO).as_posix()
            and handoff["limits"] == {row["id"]: row["max"] for row in contract["limits"]}
            and handoff["error_codes"] == [row["code"] for row in contract["errors"]]
            and handoff["deferred"] == contract["deferred"]
            and handoff["open_items"] == [*missing, *closeout["other_missing"]],
            "B4 交接字段与收口或冻结契约不符")
    expected_modules = [{
        **module, "registry_status": current[module["canonical"]]["status"],
        "exports": [row["signature"] for row in contract["signatures"] if row["module"] == module["canonical"]],
    } for module in contract["modules"]]
    require(handoff["modules"] == expected_modules, "B4 交接模块或导出不符")


def mutate_negative(data, label):
    _, closeout, platforms, handoff, toml, registry, performance = data
    if label == "ci_count_missing_one":
        platforms["targets"]["aarch64-apple-darwin"]["ci"]["counts"]["json-vm"][0] -= 1
    elif label == "performance_tier_missing":
        record = next(row["local"] for row in performance["targets"].values() if row["local"])
        record["rows"] = [row for row in record["rows"] if row["size"] != PERF.b4.SIZES[-1]]
    elif label == "registry_upgraded_without_authorization":
        closeout["registry"]["authorized_if_complete"] = False
        next(module for module in registry["modules"] if module["id"] == "stdlib.json")["status"] = "verified"
    elif label == "handoff_field_missing":
        del handoff["b5_started"], toml["b5_started"]


def self_test(data):
    input_paths = [ROOT / name for name in ("evidence.json", "closeout.json", "platforms.json",
                                             "b5-handoff.json", "b5-handoff.toml", PERFORMANCE_FILE, CI_FILE)]
    input_paths.append(REPO / "docs/module-registry.json")
    input_paths.extend(REPO / row["stdout"]["path"] for row in data[0]["tutorials"].values())
    before = {path: fingerprint(path.read_bytes()) for path in input_paths}
    report = []
    for label, reason in NEGATIVES.items():
        child = subprocess.run([sys.executable, "-B", "-X", "utf8", __file__, "--negative", label],
                               capture_output=True, encoding="utf-8", check=False)
        observed = child.stderr.strip()
        require(child.returncode == 1 and reason in observed, f"{label}: 预期拒绝 {reason}，观察 {observed}")
        report.append({"case": label, "expected": reason, "exit": child.returncode, "reason": observed})
    require(all(matches(path.read_bytes(), record) for path, record in before.items()), "反例修改了交付原件")
    print(json.dumps({"schema_version": 1, "batch": "B4E", "exit": 0, "control_exit": 0,
                      "observed_rejections": len(report), "expected_rejections": len(NEGATIVES),
                      "original_inputs_unchanged": True, "cases": report}, ensure_ascii=False, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--negative", choices=NEGATIVES, help=argparse.SUPPRESS)
    parser.add_argument("--ci-artifacts", type=Path, help="从此目录的原始 GitHub ZIP 复核三平台摘要")
    parser.add_argument("--performance-root", type=Path, help="从此目录的本机采样复算性能矩阵")
    args = parser.parse_args()
    data = [load(ROOT / name) for name in ("evidence.json", "closeout.json", "platforms.json", "b5-handoff.json")]
    with (ROOT / "b5-handoff.toml").open("rb") as handoff:
        data.extend([tomllib.load(handoff), load(REPO / "docs/module-registry.json")])
    data.append(load(ROOT / PERFORMANCE_FILE))
    if args.negative:
        mutate_negative(data, args.negative)
    validate(*data, archive_root=args.ci_artifacts, performance_root=args.performance_root)
    if args.self_test:
        self_test(data)
    else:
        print(f"B4E {data[1]['status']}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError, subprocess.CalledProcessError) as error:
        sys.exit(f"B4E 拒绝：{error}")
