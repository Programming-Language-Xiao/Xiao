"""从 B3-6E 的原始 Cargo、维护回归日志和封存产物重算收口回执。"""

import argparse
from collections import Counter
import hashlib
import io
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile
from zipfile import BadZipFile, ZipFile


ROOT = Path(__file__).resolve().parents[2]
STAGE = Path("docs/DevDocs/assets/20o-b3/entry-20261130-b3-6")
BUNDLE = ROOT / STAGE / "logs/e"
BASE = "c5a87f282ff535ad7027e4db7bee653bb6098800"
CI_HEAD = "dad64111eb8072477a1a52da7bf1fde51833124a"
RUN, ATTEMPT = 46419904872, 1
WORKFLOW = ".github/workflows/maintenance-regression.yml"
TESTS = "core/rust/crates/xiao-driver/tests/"
CARRIER = {
    "carrier-a": "carrier_imports_exports_and_isolation",
    "carrier-b": "carrier_types_ir_tac",
    "carrier-c": "carrier_replays_xiaoc_and_xar",
    "carrier-d": "carrier_capabilities_and_run_control",
    "fix-a": "official_qualified_member_missing_export_is_source_rejected",
    "carrier-c-native": "carrier_native_matches_vm",
    "carrier-e": "carrier_concurrency_value_boundaries",
}
NATIVE_22 = {
    "native_concurrency_shared_c_layout_probe": "native_concurrency_shared_c_layout_probe",
    "native_concurrency_llvm_assembly_fixtures": "native_concurrency_llvm_assembly_fixtures",
    "native_concurrency_vm_native_differential_matches_from_same_ir":
        "native_concurrency_vm_native_differential_matches_from_same_ir",
    "22e-retry": "public_native_concurrency_metadata_and_release_matrix",
}
B1_VM = "b1_capabilities_have_vm_golden_outputs"
B1_NATIVE = "b1_capabilities_match_native_golden_outputs"
JOBS = {
    141852144781: "Deterministic parser and artifact security regression",
    141852145216: "Deterministic artifact size regression (Windows baseline)",
    141852145237: "Native differential regression (Windows)",
    141852145374: "Rust workspace default tests (Linux)",
    141852145473: "Native differential regression (Linux)",
    141852145581: "Native differential regression (macOS)",
}
ROUTES = {
    "default": (141852145374, "Run B1 VM probe exactly once", B1_VM),
    "windows": (141852145237, "Build runtime and run native gates", B1_NATIVE),
    "linux": (141852145473, "Build runtime and run Linux native gates", B1_NATIVE),
    "macos": (141852145581, "Build runtime and run macOS native gates", B1_NATIVE),
}
TARGETS = {
    "windows": "x86_64-pc-windows-msvc",
    "linux": "x86_64-unknown-linux-gnu",
    "macos": "aarch64-apple-darwin",
}
SUMMARY = re.compile(r"^test result: (?P<status>ok|FAILED)\. (?P<passed>\d+) passed; "
                     r"(?P<failed>\d+) failed; (?P<ignored>\d+) ignored;.*$", re.M)
CASES = ("actual", "zero", "two", "ignored", "failed", "failed-exit", "duplicate")
MODULES = ("time", "args", "cli", "fs", "env", "log")
ALIASES = ("std", "stdlib")
NATIVE_MATRIX = {
    (f"{module}-{alias}", "fixed" if module in ("time", "log") else "release", opt)
    for module in MODULES for alias in ALIASES for opt in (0, 3)
} | {("mixed", mode, opt) for mode in ("release", "fixed") for opt in (0, 3)}


class EvidenceError(Exception):
    """当前回执的证据不满足审计判据。"""


def require(condition, message):
    if not condition:
        raise EvidenceError(message)


def sha(data):
    return hashlib.sha256(data).hexdigest()


def load(path):
    return json.loads(path.read_bytes())


def as_json(value):
    return (json.dumps(value, ensure_ascii=False, indent=2, sort_keys=True) + "\n").encode()


def git(*args):
    launcher = ["cmd.exe", "/d", "/c", "git"] if os.name == "nt" else ["git"]
    result = subprocess.run(
        launcher + list(args), cwd=ROOT, capture_output=True, check=False
    )
    require(result.returncode == 0, f"Git 固定对象读取失败 {args}: {result.stderr!r}")
    return result.stdout


def frozen(path, commit=BASE):
    return git("show", f"{commit}:{Path(path).as_posix()}")


def normalized(raw):
    # 子进程的本地化错误输出可能是系统代码页（GBK），先按 UTF-8 解码再回退。
    try:
        text = raw.decode("utf-8-sig")
    except UnicodeDecodeError:
        text = raw.decode("gb18030", errors="replace")
    return text.replace("\r\n", "\n")


def counts(output):
    return [
        {field: int(row[field]) for field in ("passed", "failed", "ignored")}
        for row in SUMMARY.finditer(output)
    ]


def exact(output, name):
    marker = f"test {name} ... ok"
    require(output.splitlines().count(marker) == 1, f"精确入口缺失或重复 {name}")
    require(counts(output) == [{"passed": 1, "failed": 0, "ignored": 0}]
            and SUMMARY.search(output)["status"] == "ok", f"精确入口计数错误 {name}")


def command(bundle, relative):
    path = bundle / f"{relative}.json"
    require(path.is_file(), f"缺少入口或命令原件 {relative}")
    meta = load(path)
    for stream in ("stdout", "stderr"):
        original = path.with_suffix(f".{stream}.log")
        raw = original.read_bytes()
        require(meta[stream] == {"path": original.name, "bytes": len(raw), "sha256": sha(raw)},
                f"命令日志摘要不符 {relative}/{stream}")
    output = normalized(path.with_suffix(".stdout.log").read_bytes())
    return {
        "exit": meta["exit"], "argv": meta["argv"],
        "stdout_sha256": meta["stdout"]["sha256"], "stderr_sha256": meta["stderr"]["sha256"],
        "record_sha256": sha(path.read_bytes()), "counts": counts(output),
    }, output


def source_versions():
    constants = {
        "generator": ("xiao-codegen-llvm", "CODEGEN_VERSION", 28),
        "index_major": ("xiao-artifacts", "INDEX_SCHEMA_MAJOR", 1),
        "index_minor": ("xiao-artifacts", "ARCHIVE_INDEX_SCHEMA_MINOR", 1),
        "abi_major": ("xiao-runtime-abi", "ABI_MAJOR_VERSION", 1),
        "abi_minor": ("xiao-runtime-abi", "ABI_MINOR_VERSION", 20),
        "stdlib_interface": ("xiao-standard-library", "STDLIB_INTERFACE_VERSION", 1),
    }
    versions = {}
    for name, (crate, constant, expected) in constants.items():
        path = f"core/rust/crates/{crate}/src/lib.rs"
        base = normalized(frozen(path))
        current = normalized((ROOT / path).read_bytes())
        pattern = rf"^pub const {constant}: u32 = {expected};$"
        require(re.search(pattern, base, re.M) and re.search(pattern, current, re.M),
                f"源码版本字段被替换 {name}")
        versions[name] = expected
    return versions


def b1_rows(bundle):
    product_text = normalized(frozen(TESTS + "support/b1_imp.rs"))
    contract_text = normalized(frozen(TESTS + "20o_b1_imp_contract.rs"))
    products = re.findall(r'\("(\w+)", &\[(.*?)\]\)', product_text)
    active = [(module, name) for module, values in products for name in re.findall(r'"(\w+)"', values)]
    calls = re.findall(r'\(\s*"(\w+)",\s*"(\w+)",\s*&\[', contract_text)
    require(len(active) == len(calls) == 20 and Counter(active) == Counter(calls)
            and len(set(active)) == 20, "B1 冻结与活跃表未对齐 20 个入口")
    contract, output = command(bundle, "windows/b1-contract")
    require(contract["exit"] == 0 and contract["counts"] == [{"passed": 9, "failed": 0, "ignored": 0}]
            and output.splitlines().count(
                "B1-IMP-CONTRACT modules=7 entries=20/20 parameter-matrix=complete-for-implemented"
            ) == 1 and "test public_calls_enforce_every_frozen_parameter_and_require_imports ... ok" in output,
            "B1 当期契约 20 个入口对账失败")
    plan = normalized(frozen("docs/DevDocs/20o-b3-6-carrier-plan.md"))
    resource_section = plan.split("### 18 项资源回归", 1)[1].split("### 双精确入口", 1)[0]
    resource_names = re.findall(r"^\d+\. \x60(\w+)\x60$", resource_section, re.M)
    resources, resource_output = command(bundle, "windows/b1-resources")
    actual = re.findall(r"^test (\w+) \.\.\. ok$", resource_output, re.M)
    require(resources["exit"] == 0 and resources["counts"] == [{"passed": 18, "failed": 0, "ignored": 0}]
            and len(resource_names) == 18 and Counter(actual) == Counter(resource_names),
            "B1 当期资源 18 项逐条对账失败")
    auxiliary = product_text.split("const AUXILIARY_CASES", 1)[1].split(";", 1)[0]
    return {
        "entries": [f"{module}.{name}" for module, name in active],
        "resources": resource_names, "contract_command": contract, "resource_command": resources,
        "probe_cases": [module for module, _ in products] + re.findall(r'"([\w-]+)"', auxiliary),
    }


def probe_cases(output, planned, native):
    pattern = (r"^20O-B1-IMP-PROBE case=([\w-]+) backend=vm/native optimization=([03]) result=success$"
               if native else r"^20O-B1-IMP-PROBE case=([\w-]+) backend=vm result=success$")
    actual = re.findall(pattern, output, re.M)
    required = [(name, opt) for name in planned for opt in ("0", "3")] if native else planned
    require(Counter(actual) == Counter(required), "B1 精确入口的产品样例或优化档未齐")
    return [list(row) for row in actual] if native else actual


def ci_cargo(raw):
    text = re.sub(r"\x1b\[[0-?]*[ -/]*[@-~]", "", normalized(raw))
    return re.sub(r"^\d{4}-\d\d-\d\dT[\d:.]+Z ", "", text, flags=re.M)


def probe_chunk(output, name):
    starts = list(re.finditer(r"^ *Running .*20o_b1_probe\.rs\b.*$", output, re.M))
    require(starts, f"CI 缺少 B1 Cargo 目标输出 {name}")
    chunks = []
    for start in starts:
        summary = SUMMARY.search(output, start.end())
        require(summary is not None, f"CI B1 目标缺少汇总 {name}")
        chunk = output[start.start():summary.end()] + "\n"
        if f"test {name} ... ok\n" in chunk:
            exact(chunk, name)
            chunks.append(chunk)
    require(len(chunks) == 1, f"CI B1 精确入口缺失或重复 {name}")
    return chunks[0]


def carrier_ci(output, path):
    jobs = Counter()
    matrices = []
    for part in re.split(r"^running \d+ tests?$", output, flags=re.M)[1:]:
        summary = SUMMARY.search(part)
        if not summary or summary["passed"] != "1":
            continue
        block = part[:summary.end()]
        for name in list(CARRIER.values())[:-1]:
            if f"test {name} ... ok\n" in block:
                exact(block, name)
                jobs[name] += 1
                if name == CARRIER["carrier-c-native"]:
                    verified = re.findall(
                        r"原生验证 .*[/\\]([\w-]+)[/\\](release|fixed)-o([03])[/\\]"
                        r"verification\.json SHA-256 ([0-9a-f]{64})", block)
                    matrix = [(case, mode, int(opt)) for case, mode, opt, _ in verified]
                    require(len(matrix) == len(NATIVE_MATRIX) and set(matrix) == NATIVE_MATRIX,
                            f"CI {path} 原生 O0/O3 逐件回执缺失")
                    matrices.append({f"{case}/{mode}-o{opt}": digest
                                     for case, mode, opt, digest in verified})
    require(set(jobs) == set(list(CARRIER.values())[:-1]), f"CI {path} carrier 精确入口缺失")
    require(CARRIER["carrier-e"] not in output, f"CI {path} 候选提交身份与 B3-6E 证据混用")
    return dict(jobs), matrices


def ci_evidence(bundle, planned=None):
    run_path = bundle / "ci/run.json"
    jobs_path = bundle / "ci/jobs.json"
    log_path = bundle / "ci/actions.zip"
    run, jobs = load(run_path), load(jobs_path)
    require(type(run.get("run_attempt")) is int and run["run_attempt"] == ATTEMPT,
            "CI attempt 缺失或不符")
    require(run["id"] == RUN and run["head_sha"] == CI_HEAD and run["conclusion"] == "success"
            and run["path"] == WORKFLOW, "CI run、提交、工作流或结论不符")
    rows = {job["id"]: job for job in jobs["jobs"]}
    require(jobs["total_count"] == len(jobs["jobs"]) == len(JOBS)
            and {job: row["name"] for job, row in rows.items()} == JOBS, "CI 六个作业不齐")
    for job in rows.values():
        require(job.get("run_attempt") == ATTEMPT and job["run_id"] == RUN
                and job["head_sha"] == CI_HEAD and job["conclusion"] == "success",
                f"CI 作业 attempt、身份或结论不符 {job['id']}")
    sources, platforms = {}, {}
    with ZipFile(log_path) as archive:
        for path, (job_id, step_name, test) in ROUTES.items():
            job = rows[job_id]
            steps = [step for step in job["steps"] if step["name"] == step_name]
            require(len(steps) == 1 and steps[0]["conclusion"] == "success",
                    f"CI {path} B1 作业步骤缺失或失败")
            member = f"{job['name']}/{steps[0]['number']}_{step_name}.txt"
            raw = archive.read(member)
            output = ci_cargo(raw)
            chunk = probe_chunk(output, test)
            source = {
                "run": RUN, "attempt": ATTEMPT, "job": job_id, "member": member, "raw_sha256": sha(raw),
                "test": test, "cargo_exit": 0, "cargo_sha256": sha(chunk.encode()),
            }
            if planned is not None:
                source["cases"] = probe_cases(chunk, planned, path != "default")
            sources[path] = (source, chunk)
            if path != "default":
                hits, native_artifacts = carrier_ci(output, path)
                target = TARGETS[path]
                require(set(re.findall(r"22E-RELEASE target=([\w-]+)", output)) == {target},
                        f"CI {path} 实际原生目标不符")
                platforms[path] = {"target": target, "hits": hits,
                                   "native_verification_sha256": native_artifacts}
    return {
        "run": RUN, "attempt": ATTEMPT, "head": CI_HEAD,
        "jobs": {str(job): {"name": row["name"], "conclusion": row["conclusion"], "run_attempt": row["run_attempt"]}
                 for job, row in rows.items()},
        "sha256": {f.name: sha(f.read_bytes()) for f in (run_path, jobs_path, log_path)},
        "platforms": platforms,
    }, sources


def workflow_step(workflow, name):
    step = re.findall(
        rf"^      - name: {re.escape(name)}\n(?:^        [^\n]*\n)*?"
        r"^        run: \|\n((?:^ {10}[^\n]*\n|^\n)+)", workflow, re.M)
    require(len(step) == 1, f"无法唯一提取工作流步骤 {name}")
    return "\n".join(line[10:] for line in step[0].splitlines()).rstrip() + "\n"


def guard_bodies(current_required=True):
    raw = frozen(WORKFLOW)
    require(raw == frozen(WORKFLOW, CI_HEAD)
            and (not current_required or normalized(raw) == normalized((ROOT / WORKFLOW).read_bytes())),
            "本期工作流与 CI 运行的计数守卫有差异")
    workflow = normalized(raw)
    bodies = {}
    for path, (_, step, _) in ROUTES.items():
        body = workflow_step(workflow, step)
        if path == "windows":
            match = re.search(r"^\$b1Output = cargo test.*?^\}", body, re.M | re.S)
            require(match and f"--ignored {B1_NATIVE} --exact --nocapture" in match[0], "Windows B1 守卫缺失")
            body = "$ErrorActionPreference = 'Stop'\n" + match[0] + "\n"
        elif path != "default":
            match = re.search(r"^run_exact_native_test\(\) \{.*?^\}", body, re.M | re.S)
            call = f"run_exact_native_test {B1_NATIVE} 20o_b1_probe"
            require(match and call in body.splitlines(), f"{path} B1 守卫缺失")
            body = f"set -euo pipefail\n{match[0]}\n{call}\n"
        else:
            require(f"-- {B1_VM} --exact --nocapture" in body, "默认 VM B1 守卫缺失")
        bodies[path] = body
    return sha(raw), bodies


def derived(source, case):
    match = SUMMARY.search(source)
    summary = match[0]
    changes = {
        "actual": summary,
        "zero": summary.replace("1 passed", "0 passed"),
        "two": summary.replace("1 passed", "2 passed"),
        "ignored": summary.replace("1 passed", "0 passed").replace("0 ignored", "1 ignored"),
        "failed": summary.replace("ok.", "FAILED.").replace("1 passed", "0 passed").replace("0 failed", "1 failed"),
        "failed-exit": summary,
        "duplicate": summary + "\n" + summary,
    }
    return (source[:match.start()] + changes[case] + source[match.end():]).encode(), (
        101 if case in ("failed", "failed-exit") else 0)


def expected_guard_rows(sources, bodies):
    for path, body in bodies.items():
        source, output = sources[path]
        for case in CASES:
            cargo, status = derived(output, case)
            yield path, case, cargo, {
                "path": path, "case": case, "source_sha256": source["cargo_sha256"],
                "input_sha256": sha(cargo), "guard_sha256": sha(body.encode()), "cargo_exit": status,
            }


def replay_guards(sources, bash, current_required=True):
    workflow, bodies = guard_bodies(current_required)
    result = []
    bash = str(Path(bash).resolve()) if bash else "bash"
    env = os.environ.copy()
    if os.name == "nt":
        env["PATH"] = str(Path(bash).parent) + os.pathsep + env["PATH"]
    with tempfile.TemporaryDirectory(prefix="xiao-b3-6e-guards-") as temp:
        folder = Path(temp)
        for path, case, cargo, row in expected_guard_rows(sources, bodies):
            (folder / "cargo.log").write_bytes(cargo)
            if path == "windows":
                mock = ("function cargo { Get-Content -Encoding utf8 -LiteralPath cargo.log; "
                        f"$global:LASTEXITCODE = {row['cargo_exit']} }}\n")
                launch = ["pwsh", "-NoProfile", "-File", "guard.ps1"]
            else:
                mock = f"cargo() {{ cat cargo.log; return {row['cargo_exit']}; }}\n"
                launch = [bash, "guard.sh"]
            (folder / launch[-1]).write_bytes((mock + bodies[path]).encode())
            checked = subprocess.run(launch, cwd=folder, env=env, capture_output=True, timeout=30)
            require((checked.returncode == 0) == (case == "actual"), f"B1 守卫行为错误 {path}/{case}")
            if case == "actual":
                reason = "唯一合格汇总"
            elif row["cargo_exit"]:
                reason = "Cargo 退出非零"
            else:
                reason = "测试汇总数量或计数不符"
            result.append(row | {
                "guard_exit": checked.returncode, "stdout_sha256": sha(checked.stdout),
                "stderr": normalized(checked.stderr), "reason": reason,
            })
    return {"workflow_sha256": workflow, "actual": 4, "derived": 24, "cases": result}


def audit_guards(bundle, sources):
    report = load(bundle / "b1-guards.json")
    workflow, bodies = guard_bodies()
    expected = list(expected_guard_rows(sources, bodies))
    rows = report["cases"]
    require(len(rows) == len(expected) == 28 and report["actual"] == 4 and report["derived"] == 24,
            "B1 守卫场景缺失，须有 4 个实测与 24 个派生")
    require(report["workflow_sha256"] == workflow, "B1 守卫工作流摘要不符")
    for row, (path, case, _, fields) in zip(rows, expected):
        rejected_exit = 101 if path == "windows" and fields["cargo_exit"] else 1
        expected_exit = 0 if case == "actual" else rejected_exit
        require(all(row.get(key) == value for key, value in fields.items())
                and row["guard_exit"] == expected_exit, f"B1 守卫派生摘要或退出码不符 {path}/{case}")
    return {"actual": 4, "derived": 24, "total": len(rows),
            "report_sha256": sha((bundle / "b1-guards.json").read_bytes())}


def local_logs(bundle):
    result = {}
    for host in ("windows", "linux"):
        evidence = {}
        for label, name in (CARRIER | NATIVE_22 | {"b1-vm": B1_VM, "b1-native": B1_NATIVE}).items():
            row, output = command(bundle, f"{host}/{label}")
            argv = row["argv"]
            require(row["exit"] == 0 and name in argv and "--exact" in argv,
                    f"{host} 精确入口命令或退出码不符 {name}")
            exact(output, name)
            evidence[label] = row
        for label in ("22b", "22c"):
            evidence[label], output = command(bundle, f"{host}/{label}")
            require(evidence[label]["exit"] == 0 and len(counts(output)) == 1
                    and counts(output)[0]["passed"] > 0 and counts(output)[0]["failed"] == 0,
                    f"{host} {label} 回归失败")
        result[host] = evidence
    return result


def queued_values(archive, host, alias):
    record = json.loads(archive.read(f"{alias}-queue.json"))
    emitted = [int(value) for value in re.findall(r"BoundaryCopyReleased\s*\{\s*value:\s*(\d+)", record["events"])]
    plan = dict(re.findall(r"(parameters|cleanup_order): \[([^]]*)\]", record["plan"]))
    parameters = [int(value) for value in re.findall(r"\d+", plan["parameters"])]
    cleanup = [int(value) for value in re.findall(r"\d+", plan["cleanup_order"])]
    require(record["code"] == "X06-RUNTIME-027" and record["output"] == ""
            and len(set(parameters)) == 3 and cleanup == list(reversed(parameters))
            and emitted == record["actual_releases"] == record["expected_releases"] == cleanup
            and "operation: \"submit\"" in record["plan"],
            f"{host}/{alias} 排队取消的副本对账失败")
    return emitted


def value_receipts(bundle):
    positives = [("first", 0, 13, 4), ("second", 1000, 31, 5)]
    containers = {"argv": "[str]", "cli": "[[str]]", "list_dir": "[str]",
                  "metadata": "dict<str, int>", "env_some": "[str]", "env_empty": "[str]"}
    boundaries = ("spawn/join", "submit/wait")
    result = {}
    for host in ("windows", "linux"):
        path = bundle / "values" / f"{host}.zip"
        with ZipFile(path) as archive:
            goldens, release_rows = {}, {}
            for alias in ALIASES:
                for name, wall, tick, size in positives:
                    record = json.loads(archive.read(f"{alias}-{name}.json"))
                    stamp = f"1970-01-01T00:00:0{wall // 1000}.000Z"
                    output = record["output"].splitlines()
                    logs = [line for line in output if line.startswith(stamp + " INFO ")]
                    values = [line for line in output if not line.startswith(stamp + " INFO ")]
                    wanted = []
                    for before, env in ((tick, f"env-{name}"), (tick + 7, "set-by-parent")):
                        wanted.extend(["true", "true", f"尾-{name}", env, str(wall), stamp, f"{name}.xiao",
                                       f"头-{name}", str(size), "true", "true", str(before), str(before + 7)])
                    require(record["clock"] == {"wall_ms": wall, "monotonic_ns": tick}
                            and record["log_deliveries"] == 1024
                            and logs == [f"{stamp} INFO root"] * 1022 +
                            [f"{stamp} INFO thread", f"{stamp} INFO task"]
                            and values == wanted + ["LOG_LIMIT_EXCEEDED"],
                            f"并发黄金或配额不符 {host}/{alias}/{name}")
                    goldens[f"{alias}/{name}"] = sha(record["output"].encode())
                rows = json.loads(archive.read(f"{alias}-containers.json"))
                require(Counter((row["module_result"], row["path"]) for row in rows) ==
                        Counter((name, path) for name in containers for path in boundaries),
                        f"{host}/{alias} 缺少可变容器边界")
                for row in rows:
                    require(row["type"] == containers[row["module_result"]]
                            and "X03-TYPE-030" in row["argument_codes"]
                            and "X03-TYPE-030" in row["shared_mut_codes"]
                            and row["result_code"] == "X06-RUNTIME-029" and row["output"] == "produced\n",
                            f"{host}/{alias} 容器诊断或执行时机不符")
                release_rows[alias] = queued_values(archive, host, alias)
            handles = json.loads(archive.read("handles.json"))
            require([row["path"] for row in handles] == list(boundaries) and all(
                "X03-TYPE-031" in row["ordinary_codes"] and "X06-LIFETIME-008" in row["shared_mut_argument_codes"]
                and row["shared_mut_result_code"] == "X06-RUNTIME-031" and row["output"] == ""
                for row in handles
            ), f"{host} 句柄边界诊断不符")
        result[host] = {
            "zip_sha256": sha(path.read_bytes()), "goldens": goldens, "queue_releases": release_rows,
            "container_argument_cases": 24, "container_return_cases": 24, "shared_mut_payload_cases": 12,
        }
    return result


def c_replays(versions, goldens):
    data = frozen(STAGE / "logs/c/replays.zip")
    abi = (versions["abi_major"] << 16) + versions["abi_minor"]
    mixed = ("2000-01-01T00:00:00.000Z\ntrue\ntrue\ngroup\n[first]\ngroup\n[尾项]\nfinal.txt\n7\n"
             "env=[外部]\nenv=[local]\ntrue\n2000-01-01T00:00:00.000Z INFO 六模块\n").encode()
    cases = {f"{module}-{alias}": golden for module, golden in goldens.items() for alias in ALIASES}
    cases["mixed"] = mixed
    result = {}
    with ZipFile(io.BytesIO(data)) as archive:
        for host in ("windows", "linux"):
            result[host] = {}
            for name, golden in cases.items():
                prefix = f"{host}/{name}/"
                require(archive.read(prefix + "golden.stdout") == golden, f"C 冻结黄金不符 {host}/{name}")
                raw = archive.read(prefix + "main.xar")
                index = json.loads(archive.read(prefix + "index.json"))
                require(index["archive_sha256"] == sha(raw) and index["generator"] == versions["generator"]
                        and index["schema_major"] == versions["index_major"]
                        and index["schema_minor"] == versions["index_minor"]
                        and index["runtime_abi_min"] == index["runtime_abi_max"] == abi
                        and index["interface"] == versions["stdlib_interface"] and index["platform"] == "portable",
                        f"C 归档身份不符 {host}/{name}")
                with ZipFile(io.BytesIO(raw)) as xar:
                    require(xar.namelist() == index["members"] and len(index["members"]) == 2
                            and xar.read("META-INF/xiao/index.pb") == archive.read(prefix + "index.pb")
                            and sha(xar.read(index["members"][1])) == index["entry_sha256"],
                            f"C 归档成员不符 {host}/{name}")
                for entry in ("vm-miss", "xiaoc-0", "xar-0"):
                    reply = json.loads(archive.read(f"{prefix}{entry}.json"))
                    output = "".join(event["data"]["text"] for event in reply["events"]
                                     if event["kind"] == "intrinsic_output").encode()
                    require(reply["exit_code"] == 0 and reply["report"] is None and output == golden,
                            f"C 载体黄金或退出码不符 {host}/{name}/{entry}")
                if name == "mixed":
                    denied = json.loads(archive.read(prefix + "xar-denied.json"))
                    require(index["required_capabilities"] == 0xA7 and denied["exit_code"] == 2
                            and denied["error"]["code"] == "X06-RUNTIME-026" and denied.get("events", []) == [],
                            f"C 混合归档能力预检不符 {host}")
                result[host][name] = {"xar_sha256": sha(raw), "index_entry_sha256": index["entry_sha256"],
                                      "golden_sha256": sha(golden)}
    return {"archive_sha256": sha(data), "platforms": result}, mixed


def c_archives(versions):
    products = json.loads(frozen(STAGE / "logs/c/native-products.json"))
    freeze = Path("docs/DevDocs/assets/20o-b3/entry-20261124-b3-0e")
    fixtures = json.loads(frozen(freeze / "tutorials.json"))["cases"]
    goldens = {}
    for module in MODULES:
        record = fixtures[module]["assets"]["golden"]
        data = frozen(freeze / record["path"])
        require(len(data) == record["bytes"] and sha(data) == record["sha256"], f"冻结黄金不符 {module}")
        goldens[module] = data
    replays, mixed = c_replays(versions, goldens)
    result = {}
    for host in ("windows", "linux"):
        data = frozen(STAGE / f"logs/c/{host}-native.zip")
        windows = host == "windows"
        executable = "carrier.exe" if windows else "carrier"
        expected_format = "coff" if windows else "elf"
        rows = products[host]
        require(len(rows) == len(NATIVE_MATRIX) and {(row["case"], row["runtime_mode"], row["optimization"])
                for row in rows} == NATIVE_MATRIX, f"C {host} 封存档位或样本缺失")
        observations = {}
        with ZipFile(io.BytesIO(data)) as archive:
            for row in rows:
                case, mode, opt = row["case"], row["runtime_mode"], row["optimization"]
                label = f"{case}/{mode}-o{opt}"
                prefix = f"native/{label}/"
                receipt = json.loads(archive.read(prefix + "verification.json"))
                binary = sha(archive.read(prefix + executable))
                require(binary == receipt["binary"]["sha256"] == row["binary"], f"C {host} 二进制错绑 {label}")
                require(sha(archive.read(prefix + "carrier.ll")) == receipt["llvm"]["sha256"] == row["llvm"]
                        and sha(archive.read(f"native/{case}/frontend.json")) == receipt["frontend_ir"]["sha256"]
                        and sha(archive.read(f"native/{case}/main.xiao")) == receipt["source"]["sha256"]
                        and row["runtime"] == receipt["runtime"]
                        and row["toolchain_fingerprint"] == receipt["toolchain_fingerprint"],
                        f"C {host} LLVM、源码、Runtime 或工具错绑 {label}")
                require(receipt["target"] == TARGETS[host]
                        and receipt["object_format"] == expected_format and receipt["optimization"] == opt
                        and receipt["generator"] == versions["generator"]
                        and receipt["runtime_abi"] == (versions["abi_major"] << 16) + versions["abi_minor"]
                        and receipt["stdlib_interface"] == versions["stdlib_interface"]
                        and receipt["verification"] == row["verification"] == "complete"
                        and receipt["declared"] == receipt["observed"] == row["declared"] == row["observed"]
                        and receipt["unclassified"] == row["unclassified"] == [],
                        f"C {host} 产品验证字段不符 {label}")
                if windows:
                    link = receipt["map"]
                    require(link == row["map"] and link["artifact_sha256"] == binary
                            and link["sha256"] == sha(archive.read(prefix + executable + ".map")),
                            f"C COFF 链接证据错绑 {label}")
                elif receipt["map"] is not None:
                    raise EvidenceError(f"C ELF 链接回执不符 {label}")
                execution = json.loads(archive.read(prefix + "success.json"))
                output = archive.read(prefix + "success.stdout")
                require(execution["exit"] == row["exits"]["success"] == 0
                        and execution["executable"] == receipt["binary"]["path"]
                        and archive.read(prefix + "success.stderr") == b"",
                        f"C {host} 成功运行原件不符 {label}")
                module = case.split("-", 1)[0]
                if module in goldens:
                    golden = goldens[module]
                    if module == "args":
                        golden = b"program=" + execution["executable"].encode() + b"\n" + golden.split(b"\n", 1)[1]
                    require(output == golden, f"C {host} 黄金被替换 {label}")
                elif mode == "fixed":
                    require(output == mixed, f"C {host} 混合黄金被替换 {label}")
                else:
                    # 发布 Runtime 使用实际 UTC，比较其余每个字节并核对时间戳形状。
                    timestamp = rb"\d{4}-\d\d-\d\dT\d\d:\d\d:\d\d\.\d{3}Z"
                    pattern = re.escape(mixed).replace(re.escape(b"2000-01-01T00:00:00.000Z"), timestamp)
                    require(re.fullmatch(pattern, output), f"C {host} 发布 Runtime 混合黄金不符 {label}")
                if case == "mixed" and mode == "fixed":
                    error = json.loads(archive.read(prefix + "runtime-error.json"))
                    require(error["exit"] == row["exits"]["runtime-error"] == 3
                            and archive.read(prefix + "runtime-error.stdout") == mixed.replace(b"[first]", b"[error]")
                            and b"X06-RUNTIME-012" in archive.read(prefix + "runtime-error.stderr"),
                            f"C {host} 混合原件错误分支不符 {label}")
                observations[label] = {"binary_sha256": binary, "stdout_sha256": sha(output)}
                if windows:
                    observations[label]["map_sha256"] = link["sha256"]
        result[host] = {"archive_sha256": sha(data), "format": expected_format,
                        "complete": len(observations), "products": observations}
    return result, replays


def doc_gates(bundle):
    sources = {label: label for label in ("workspace", "clippy", "fmt", "coverage", "diff-check")}
    sources.update(docs="docs-final-retry", layout="layout-final")
    return {label: command(bundle, f"windows/{name}")[0] for label, name in sources.items()}


def derive(bundle):
    versions = source_versions()
    b1 = b1_rows(bundle)
    planned = b1.pop("probe_cases")
    ci, sources = ci_evidence(bundle, planned)
    b1["ci_probes"] = {path: source for path, (source, _) in sources.items()}
    b1["guards"] = audit_guards(bundle, sources)
    local = local_logs(bundle)
    for host in local:
        for label in ("b1-vm", "b1-native"):
            _, output = command(bundle, f"{host}/{label}")
            local[host][label]["cases"] = probe_cases(output, planned, label == "b1-native")
    attempts = {}
    for num in range(1, 5):
        label = f"windows/carrier-e-attempt{num}"
        attempts[label], _ = command(bundle, label)
        require(attempts[label]["exit"] == (101 if num < 4 else 0), f"B3-6E 首败或重试原件缺失 {label}")
    for host in ("windows", "linux"):
        label = f"{host}/22e"
        attempts[label], _ = command(bundle, label)
        require(attempts[label]["exit"] == 101, f"22E 首败原件缺失 {label}")
    for label in ("windows/docs", "windows/docs-final"):
        attempts[label], _ = command(bundle, label)
        require(attempts[label]["exit"] == 1, f"文档门禁失败原件缺失 {label}")
    scope = ("core/rust", "stdlib", "tests/fixtures", "tests/benchmarks", "docs/UseDocs", WORKFLOW)
    same_product = git("diff", "--name-only", CI_HEAD, BASE, "--", *scope)
    require(same_product == b"", "CI 与 B3-6E 入口的产品文件不等价")
    candidate = (TESTS + "20o_b3_carrier.rs", TESTS + "20o_b3_carrier/concurrency.rs")
    changed = git("diff", "--name-only", BASE, "--", *scope).splitlines()
    changed += git("ls-files", "--others", "--exclude-standard", "--", *scope).splitlines()
    require(set(path.decode() for path in changed) == set(candidate), "候选包含验收范围之外的产品改动")
    entry = {
        "base": BASE, "base_tree": git("log", "-1", "--format=%T", BASE).decode().strip(),
        "ci_tree": git("log", "-1", "--format=%T", CI_HEAD).decode().strip(),
        "candidate_sha256": {
            path: sha(normalized((ROOT / path).read_bytes()).encode())
            for path in candidate
        },
    }
    archives, replays = c_archives(versions)
    return {
        "entry": entry, "versions": versions, "ci": ci, "b1": b1, "local": local,
        "concurrency_values": value_receipts(bundle), "attempts": attempts,
        "c_archives": archives, "c_replays": replays,
    }


def expected_closeout(evidence, gates):
    # CI 固定提交没有 B3-6E 精确入口，当前没有 macOS 对此入口的证据。
    return {
        "batch": "B3-6E", "b3_6_passed": False, "entry": evidence["entry"], "versions": evidence["versions"],
        "platform_evidence": {"windows": True, "linux": True, "macos": False},
        "ci_run": RUN, "ci_attempt": ATTEMPT,
        "failed_doc_gates": [name for name, entry in gates.items() if entry["exit"] != 0],
        "handoff": ["capability_preflight", "dynamic_indirect_binding", "macos_b3_6e"],
    }


def audit(bundle):
    evidence = derive(bundle)
    gates = doc_gates(bundle)
    closeout = load(bundle / "closeout.json")
    expected = expected_closeout(evidence, gates)
    require(closeout.get("platform_evidence") == expected["platform_evidence"], "缺少平台证据却申报齐全")
    require(closeout.get("versions") == evidence["versions"], "回执版本字段被替换")
    require(closeout == expected, "回执与固定入口或阶段状态不符")
    saved = load(bundle / "evidence.json")
    require(saved.get("c_archives") == evidence["c_archives"], "封存二进制/map 摘要不符")
    require(saved == evidence, "阶段证据摘要不符")
    require(load(bundle / "doc-gates.json") == gates, "门禁摘要不符")
    return {
        "audit": "ok", "b3_6_passed": False, "entry": evidence["entry"],
        "b1_entries": len(evidence["b1"]["entries"]), "b1_resources": len(evidence["b1"]["resources"]),
        "b1_guards": evidence["b1"]["guards"]["total"], "ci_jobs": len(evidence["ci"]["jobs"]),
        "local_exact": {host: sum(label in runs for label in CARRIER) for host, runs in evidence["local"].items()},
        "platform_evidence": closeout["platform_evidence"],
    }


def snapshot(path):
    return sha(as_json({p.relative_to(path).as_posix(): sha(p.read_bytes())
                        for p in path.rglob("*") if p.is_file()}))


def mutate_json(path, change):
    payload = load(path)
    change(payload)
    path.write_bytes(as_json(payload))


def mutate_zip(path, member, change):
    original = io.BytesIO(path.read_bytes())
    with ZipFile(original) as source, ZipFile(path, "w") as target:
        for info in source.infolist():
            raw = source.read(info)
            target.writestr(info, change(raw) if info.filename == member else raw)


def b1_short(bundle):
    log = bundle / "windows/b1-contract.stdout.log"
    raw = log.read_bytes().replace(b"entries=20/20", b"entries=19/20")
    log.write_bytes(raw)
    mutate_json(bundle / "windows/b1-contract.json", lambda row: row["stdout"].update(
        bytes=len(raw), sha256=sha(raw)
    ))


def self_test(bundle):
    cases = [
        ("b1-contract-short", "B1 当期契约 20 个入口对账失败", b1_short),
        ("b1-guard-short", "B1 守卫场景缺失", lambda p:
         mutate_json(p / "b1-guards.json", lambda row: row["cases"].pop())),
        ("carrier-entry-short", "缺少入口或命令原件 linux/carrier-e",
         lambda p: (p / "linux/carrier-e.json").unlink()),
        ("ci-attempt-missing", "CI attempt 缺失", lambda p:
         mutate_json(p / "ci/run.json", lambda row: row.pop("run_attempt"))),
        ("platform-overclaimed", "缺少平台证据却申报齐全", lambda p:
         mutate_json(p / "closeout.json", lambda row: row["platform_evidence"].update(macos=True))),
        ("version-replaced", "回执版本字段被替换", lambda p:
         mutate_json(p / "closeout.json", lambda row: row["versions"].update(generator=29))),
        ("false-closeout", "回执与固定入口或阶段状态不符", lambda p:
         mutate_json(p / "closeout.json", lambda row: row.update(b3_6_passed=True))),
        ("ci-native-o3-missing", "CI macos 原生 O0/O3 逐件回执缺失", lambda p:
         mutate_zip(p / "ci/actions.zip", f"{JOBS[141852145581]}/10_{ROUTES['macos'][1]}.txt",
                    lambda raw: re.sub(rb"^.*?/log-stdlib/fixed-o3/verification\.json SHA-256 .*\r?\n",
                                       b"", raw, count=1, flags=re.M))),
        ("coff-map-rebound", "封存二进制/map 摘要不符", lambda p:
         mutate_json(p / "evidence.json", lambda row:
                     row["c_archives"]["windows"]["products"]["args-std/release-o0"].update(map_sha256="0" * 64))),
        ("concurrent-golden-replaced", "并发黄金或配额不符 linux/std/first", lambda p:
         mutate_zip(p / "values/linux.zip", "std-first.json",
                    lambda raw: raw.replace(b"LOG_LIMIT_EXCEEDED", b"REPLACED_GOLDEN"))),
        ("first-failure-missing", "缺少入口或命令原件 windows/carrier-e-attempt1",
         lambda p: (p / "windows/carrier-e-attempt1.json").unlink()),
    ]
    results = []
    with tempfile.TemporaryDirectory(prefix="xiao-b3-6e-audit-") as temp:
        for name, diagnostic, change in [("original-copy", "", lambda _: None)] + cases:
            clone = shutil.copytree(bundle, Path(temp) / name)
            change(clone)
            before = snapshot(clone)
            process = subprocess.run([sys.executable, "-B", "-X", "utf8", __file__, "--bundle", str(clone)],
                                     capture_output=True, check=False, timeout=90)
            after = snapshot(clone)
            actual = normalized(process.stderr).strip()
            code = 0 if name == "original-copy" else 1
            require(process.returncode == code and diagnostic in actual and before == after,
                    f"审计自反例 {name} 预期退出 {code} / {diagnostic}，实际 {process.returncode} / {actual}")
            results.append({"case": name, "expected_exit": code, "exit": process.returncode,
                            "expected_rejection": diagnostic, "stderr": actual,
                            "before_sha256": before, "after_sha256": after})
    return {"audit_self_test": results}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--bundle", type=Path, default=BUNDLE)
    parser.add_argument("--bash", help="Windows 回放守卫时的 MSYS Bash 路径")
    actions = parser.add_mutually_exclusive_group()
    actions.add_argument("--replay-guards", action="store_true")
    actions.add_argument("--derive", action="store_true")
    actions.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    try:
        if args.replay_guards:
            _, sources = ci_evidence(args.bundle)
            result = replay_guards(sources, args.bash)
        elif args.derive:
            evidence, gates = derive(args.bundle), doc_gates(args.bundle)
            result = {"evidence": evidence, "doc-gates": gates, "closeout": expected_closeout(evidence, gates)}
        elif args.self_test:
            result = self_test(args.bundle)
        else:
            result = audit(args.bundle)
    except (EvidenceError, OSError, KeyError, ValueError, BadZipFile, subprocess.SubprocessError) as error:
        print(f"审计拒绝 {error}", file=sys.stderr)
        return 1
    sys.stdout.buffer.write(as_json(result))
    return 0


if __name__ == "__main__":
    sys.exit(main())
