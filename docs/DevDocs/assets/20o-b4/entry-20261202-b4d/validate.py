"""核对 B4D 回执及原件，可用 --self-test 执行六个篡改反例。"""

import argparse
from copy import deepcopy
from hashlib import sha256
import json
from pathlib import Path
import re
import sys
import tomllib
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parent
REPO = ROOT.parents[4]
FROZEN = ROOT.parent / "entry-20261201-b4-0"
MODULES = ("json", "toml")
FORMATS = {"x86_64-pc-windows-msvc": "coff", "x86_64-unknown-linux-gnu": "elf",
           "aarch64-apple-darwin": "macho"}
JOB_NAMES = dict(zip(FORMATS, ("Windows", "Linux", "macOS"), strict=True))
RUN_STEP = "Run B4D JSON and TOML tutorial entries"
UPLOAD_STEP = "Upload B4D tutorial evidence"
ENTRIES = {f"{module}-{backend}": [1, 0, 0]
           for module in MODULES for backend in ("vm", "native")}
GATES = {"workspace", "clippy", "fmt", "docs", "usedocs", "layout", "coverage", "diff-check",
         "lock-core", "lock-bench", "lock-diff", "benchmark", "benchmark-driver", "actionlint",
         "b1-vm", "b1-native", "b1-guards"}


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


def tutorials(evidence, overrides):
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
            fixture = overrides[fixture_path] if fixture_path in overrides else (REPO / fixture_path).read_bytes()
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
    require(artifact["verification"] == "complete"
            and artifact["verifier"] == "verify_artifact_with_link_evidence"
            and artifact["target"] == target and artifact["object_format"] == fmt
            and artifact["module"] == f"stdlib.{module}"
            and artifact["alias"] == variant and artifact["optimization"] == level
            and artifact["capabilities"] == mask and artifact["declared"] == artifact["observed"]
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


def validate_platform(target, record, kind, evidence, cases, versions):
    require(record["counts"] == ENTRIES, "精确入口计数缺项或不符")
    require(record["attempt"] > 0, "执行尝试号缺失")
    archive = ROOT / record["archive"]
    require(matches(archive.read_bytes(), evidence["files"][record["archive"]]), "证据归档摘要不符")
    with ZipFile(archive) as bundle:
        prefix = record["prefix"]

        def read(name):
            return bundle.read(f"{prefix}/{name}")

        identity = json.loads(read("identity.json"))
        require(identity["target"] == identity["host"] == target, "宿主与执行目标不符")
        require(set(identity["files"]) == set(evidence["tutorial_inputs"]), "教程执行输入缺项")
        for name, entry in identity["files"].items():
            worktree = (REPO / name).read_bytes()
            comparison = matches if name.endswith((".md", ".xiao", ".stdout")) else matches_text
            require(comparison(worktree, entry), f"运行所用文件与交付不符 {name}")
        controlled = identity["controlled"]
        runtime = controlled["XIAO_RUNTIME_LIBRARY"]
        require(all(controlled[name]["bytes"] > 0 for name in ("XIAO_CLANG", "XIAO_LLC", "XIAO_LLVM_AS")),
                "受控工具缺项")
        require(matches(read("runtime-build.jsonl"), controlled["runtime_build_log"]), "Runtime 构建证据不符")
        ci = identity["ci"]
        if kind == "ci":
            run = load(ROOT / record["run_json"])
            jobs = [job for job in run["jobs"] if job["databaseId"] == record["job"]]
            require(len(jobs) == 1, "CI 作业缺失")
            job = jobs[0]
            steps = {step["name"]: step["conclusion"] for step in job["steps"]}
            require(run["headSha"] == ci["GITHUB_SHA"] == identity["base_commit"]
                    and run["workflowName"] == "Xiao maintenance regression"
                    and run["databaseId"] == record["run"] == int(ci["GITHUB_RUN_ID"])
                    and run["attempt"] == record["attempt"] == int(ci["GITHUB_RUN_ATTEMPT"])
                    and job["databaseId"] == int(ci["XIAO_B4_JOB_ID"])
                    and job["name"] == f"Native differential regression ({JOB_NAMES[target]})"
                    and record["artifact"] == f"b4d-{JOB_NAMES[target]}-{record['run']}-{record['attempt']}"
                    and run["conclusion"] == job["conclusion"] == steps.get(RUN_STEP)
                    == steps.get(UPLOAD_STEP) == "success", "CI 提交、作业、尝试或教程步骤不符")
        else:
            require(not ci["GITHUB_RUN_ID"] and identity["base_commit"] == evidence["source"]["base_commit"],
                    "本机执行与基线身份不符")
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
                else:
                    for level in (0, 3):
                        base = f"{key}/{variant}-o{level}"
                        validate_native(read, base, target, module, variant, level, source, golden, mask,
                                        versions, runtime)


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


def validate(evidence, closeout, platforms, handoff, toml, registry, overrides=None):
    contract = load(FROZEN / "freeze.json")
    versions = frozen_versions(contract)
    require(closeout["versions"] == versions, "版本字段不符")
    require(set(platforms["targets"]) == set(FORMATS), "缺平台")
    cases = tutorials(evidence, overrides or {})
    missing = {}
    for target, row in platforms["targets"].items():
        for kind in ("local", "ci"):
            if row.get(kind):
                validate_platform(target, row[kind], kind, evidence, cases, versions)
        if not row.get("ci"):
            missing[target] = row["ci_reason"]
    require(platforms["ci_complete"] == (not missing), "缺平台证据却申报齐全")
    require(closeout["missing_ci"] == sorted(missing), "缺平台清单不符")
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
        page = (REPO / f"docs/UseDocs/library/{module.split('.')[1]}.md").read_bytes()
        status = re.search(rb"(?m)^status: ([^\r\n]+)", page)
        require(status and status[1].decode() == record["status"], "UseDocs 与登记状态不符")
    expected_status = "passed" if ready else "restricted"
    require(closeout["status"] == expected_status and closeout["b4_internal_closeout_ready"] is ready
            and closeout["b5_started"] is False, "收口状态与证据不符")
    for name, value in evidence["files"].items():
        base = REPO if value["scope"] == "repo" else ROOT
        comparison = matches_text if value["scope"] == "repo" else matches
        require(comparison((base / name).read_bytes(), value), f"原件摘要不符 {name}")
    validate_baseline(evidence, platforms)
    validate_gates(evidence)
    required = {"schema_version", "status", "b5_started", "b4_internal_closeout_ready", "matrix_path",
                "source", "versions", "value_model", "modules", "limits", "error_codes", "deferred",
                "open_items", "b5_boundary"}
    require(set(handoff) == required, "B4 交接缺字段")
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
            and handoff["open_items"] == [*sorted(missing), *closeout["other_missing"]],
            "B4 交接字段与收口或冻结契约不符")
    expected_modules = [{
        **module, "registry_status": current[module["canonical"]]["status"],
        "exports": [row["signature"] for row in contract["signatures"] if row["module"] == module["canonical"]],
    } for module in contract["modules"]]
    require(handoff["modules"] == expected_modules, "B4 交接模块或导出不符")


def self_test(data):
    input_paths = [ROOT / name for name in ("evidence.json", "closeout.json", "platforms.json",
                                             "b5-handoff.json", "b5-handoff.toml")]
    input_paths.append(REPO / "docs/module-registry.json")
    input_paths.extend(REPO / row["stdout"]["path"] for row in data[0]["tutorials"].values())
    before = {path: fingerprint(path.read_bytes()) for path in input_paths}
    labels = [
        ("count_missing_one", "精确入口计数"),
        ("missing_platform_declared_complete", "缺平台"),
        ("version_replaced", "版本字段"),
        ("tutorial_golden_replaced", "教程黄金"),
        ("registry_upgraded_without_authorization", "registry 未授权升级"),
        ("registry_upgraded_without_evidence", "registry 缺证升级"),
        ("handoff_field_missing", "B4 交接缺字段"),
    ]
    report = []
    for label, reason in labels:
        evidence, closeout, platforms, handoff, toml, registry = deepcopy(data)
        overrides = {}
        if label == "count_missing_one":
            row = next(row["local"] for row in platforms["targets"].values() if row.get("local"))
            row["counts"]["json-vm"][0] -= 1
        elif label == "missing_platform_declared_complete":
            platforms["targets"].pop("aarch64-apple-darwin")
            platforms["ci_complete"] = True
        elif label == "version_replaced":
            closeout["versions"]["generator"] -= 1
        elif label == "tutorial_golden_replaced":
            path = evidence["tutorials"]["json"]["stdout"]["path"]
            overrides[path] = b"replacement\n"
            evidence["tutorials"]["json"]["stdout"].update(fingerprint(overrides[path]))
        elif label.startswith("registry_upgraded"):
            closeout["registry"]["authorized_if_complete"] = label != "registry_upgraded_without_authorization"
            next(module for module in registry["modules"] if module["id"] == "stdlib.json")["status"] = "verified"
        else:
            del handoff["b5_started"], toml["b5_started"]
        observed = ""
        try:
            validate(evidence, closeout, platforms, handoff, toml, registry, overrides)
        except ValueError as error:
            observed = str(error)
        require(reason in observed, f"{label}: 预期拒绝 {reason}，观察 {observed}")
        report.append({"case": label, "expected": reason, "exit": 1, "reason": observed})
    require(all(matches(path.read_bytes(), record) for path, record in before.items()), "反例修改了交付原件")
    print(json.dumps({"schema_version": 1, "batch": "B4D", "exit": 0, "control_exit": 0,
                      "observed_rejections": len(report), "expected_rejections": len(labels),
                      "original_inputs_unchanged": True, "cases": report}, ensure_ascii=False, indent=2))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    data = [load(ROOT / name) for name in ("evidence.json", "closeout.json", "platforms.json", "b5-handoff.json")]
    with (ROOT / "b5-handoff.toml").open("rb") as handoff:
        data.extend([tomllib.load(handoff), load(REPO / "docs/module-registry.json")])
    validate(*data)
    if args.self_test:
        self_test(data)
    else:
        print(f"B4D {data[1]['status']}")


if __name__ == "__main__":
    try:
        main()
    except (ValueError, KeyError, OSError) as error:
        sys.exit(f"B4D 拒绝：{error}")
