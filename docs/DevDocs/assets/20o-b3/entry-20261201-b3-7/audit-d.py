"""Recompute the B3-7D receipts from sealed evidence without rerunning products."""

import argparse
from collections import Counter
from copy import deepcopy
from functools import cache
from hashlib import file_digest, sha256
import json
from pathlib import Path, PurePosixPath
import re
from statistics import median
import subprocess
import sys
import tempfile
import tomllib
from zipfile import ZipFile


ROOT = Path(__file__).resolve().parents[5]
ENTRY = "docs/DevDocs/assets/20o-b3/entry-20261201-b3-7"
DIR = ROOT / ENTRY
DEV = "docs/DevDocs"
B3 = f"{DEV}/assets/20o-b3"
B36 = f"{B3}/entry-20261130-b3-6"
FROZEN = f"{B3}/entry-20261124-b3-0e/tutorials.json"
PLAN = f"{DEV}/20o-b3-7-closeout-plan.md"
REGISTRY = "docs/module-registry.json"
WORKFLOW = ".github/workflows/maintenance-regression.yml"
TESTS = "core/rust/crates/xiao-driver/tests"
INTRINSICS = "core/rust/crates/xiao-intrinsics/intrinsics.json"
A = "c2a293447258fcd2b77f700512157fc9b928b0dc"
FIX = "07b6502fe26fbfc8dff409b5701198e29243bf07"
C = "24e7d6afe8a41ba3abf41357752691513ab862e6"
HEAD = "9ceb281142bf40e568954ac10941ed4f0dc0e23f"
MODULES = ("time", "args", "cli", "fs", "env", "log")
ALIASES = ("std", "stdlib")
TARGETS = {"Windows": "x86_64-pc-windows-msvc", "Linux": "x86_64-unknown-linux-gnu",
           "macOS": "aarch64-apple-darwin"}
BACKENDS = ("vm", "native-o0", "native-o3")
VERSIONS = {"generator": 28, "archive_index": "1.1", "runtime_abi": "1.20", "stdlib_interface": 1}
EXACT = (1, 0, 0)
SUMMARY = re.compile(r"(?m)^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;")
SCOPE = ("stdlib", "core", "tests", "tools", ".github", "resources", "docs/UseDocs", REGISTRY)
DOCUMENTS = ("evidence.json", "closeout.json", "b4-handoff.json")


class Rejected(ValueError):
    pass


def must(condition, reason):
    if not condition:
        raise Rejected(reason)


def git(*args):
    return subprocess.check_output(["cmd", "/c", "git", *args], cwd=ROOT)


@cache
def blob(ref, path):
    return git("show", f"{ref}:{path}")


def tree(ref):
    command = ("rev-parse", ref) if ":" in ref else ("show", "-s", "--format=%T", ref)
    return git(*command).decode().strip()


def sha(raw):
    return sha256(raw).hexdigest()


def seal(raw):
    return {"bytes": len(raw), "sha256": sha(raw)}


@cache
def file_seal(path):
    with path.open("rb") as stream:
        return {"bytes": path.stat().st_size, "sha256": file_digest(stream, "sha256").hexdigest()}


def lf(raw):
    return raw.replace(b"\r\n", b"\n")


def record(name):
    return json.loads((DIR / name).read_bytes())


def dump(data):
    return json.dumps(data, ensure_ascii=False, indent=2, allow_nan=False) + "\n"


def counts(output):
    return [tuple(map(int, row)) for row in SUMMARY.findall(output)]


def check_seal(actual, expected, context):
    must(all(actual[key] == expected[key] for key in ("bytes", "sha256")), f"digest: {context}")


@cache
def archive(path):
    return ZipFile(DIR / path)


def member_record(path, member):
    return {"path": f"{ENTRY}/{path}", "archive_member": member, **seal(archive(path).read(member))}


def exact(stdout, test, code, context):
    lines = stdout.decode("utf-8").splitlines()
    must(code == 0 and counts("\n".join(lines)) == [EXACT]
         and lines.count(f"test {test} ... ok") == 1, f"exact: {context} {test}")


def manifests():
    current_files = {}
    source_notes = {}
    groups = {
        "A": [{"path": name, **item} for name, item in record("archive-manifest.json")["files"].items()],
        "C": record("logs/c/archive-manifest.json")["files"],
        "large": record("archive-large-files.json")["excluded"],
    }
    for batch, rows in groups.items():
        must(len(rows) == len({row["path"] for row in rows}), f"duplicate archive: {batch}")
        for expected in rows:
            name = expected["path"]
            current = file_seal(DIR / name)
            current_files[f"{ENTRY}/{name}"] = current
            actual = current
            if name == "README-A.md":
                actual = seal(blob(A, f"{ENTRY}/{name}"))
                source_notes[name] = {"archived": actual, "archived_commit": A, "current_checkout": current,
                                      "current_git": seal(blob(HEAD, f"{ENTRY}/{name}"))}
            if name == "README-C.md":
                published = blob(HEAD, f"{ENTRY}/{name}")
                prior, sep, appendix = published.partition("\n## 入库策略\n".encode())
                must(sep and appendix, "C README archive suffix missing")
                actual = seal(prior)
                source_notes[name] = {"archived": actual, "current_checkout": current,
                                      "current_git": seal(published), "suffix_heading": "入库策略"}
            check_seal(actual, expected, f"{batch}/{name}")
    return current_files, source_notes, {batch: len(rows) for batch, rows in groups.items()}


def fixed_jsons():
    pinned = {}
    for name in ("source.json", "tutorials.json", "ci.json", "gates.json", "archive-manifest.json",
                 "registry-review.json", "identity.json", "resources.json", "platforms.json",
                 "performance.json", "b1.json", "completion.json", "archive-large-files.json",
                 "logs/c/archive-manifest.json", "logs/c/readonly-audit.json"):
        path = f"{ENTRY}/{name}"
        fixed = seal(blob(HEAD, path))
        checked = file_seal(ROOT / path)
        if checked != fixed:
            check_seal(seal(lf((ROOT / path).read_bytes())), fixed, path)
        pinned[path] = {"git": fixed, "checkout": checked}
    return pinned


def audit_a():
    source = record("source.json")
    must(tree(source["base_commit"]) == source["base_tree"], "A base tree")
    must(tree(f"{A}:stdlib") == source["stdlib_tree"], "A standard library tree")
    must(tree(f"{source['base_commit']}:core/rust") == source["core_workspace_tree"], "A base core tree")
    input_counts = {}
    crlf_files = []
    for section in ("working_tree", "fixed_inputs"):
        for path, expected in source[section].items():
            raw = blob(A, path)
            if path in {".gitattributes", "docs/DevDocs/README.md", "docs/UseDocs/library/README.md", REGISTRY}:
                raw = lf(raw).replace(b"\n", b"\r\n")
                crlf_files.append(path)
            check_seal(seal(raw), expected, f"A snapshot {path}")
        input_counts[section] = len(source[section])
    frozen = json.loads(blob(HEAD, FROZEN))
    tutorials = record("tutorials.json")
    must(tuple(tutorials["cases"]) == MODULES, "A six modules")
    must(tuple(tutorials["aliases"]) == ALIASES and tutorials["native_optimizations"] == [0, 3], "A coverage keys")
    page_data = {}
    totals = {"windows": Counter(), "linux": Counter()}
    for module, row in tutorials["cases"].items():
        fixture_dir = f"tests/fixtures/docs/{module}"
        page = blob(A, row["page"])
        current_page = blob(HEAD, row["page"])
        must(lf((ROOT / row["page"]).read_bytes()) == current_page, f"page working tree {module}")
        example = blob(HEAD, f"{fixture_dir}/tutorial.xiao")
        golden = blob(HEAD, f"{fixture_dir}/tutorial.stdout")
        for version in (page, current_page):
            must(re.findall(rb"(?ms)^```xiao\n(.*?)^```[ \t]*$", version) == [example], f"tutorial source {module}")
            must(golden in re.findall(rb"(?ms)^```(?:text|output)\n(.*?)^```[ \t]*$", version), f"tutorial golden {module}")
        substitute = example.replace(f"std.{module}".encode(), f"stdlib.{module}".encode(), 1)
        must(substitute != example, f"tutorial alias {module}")
        refs = {"page": seal(page), "example": seal(example), "alias_source": seal(substitute), "golden": seal(golden)}
        if row["files"]["input"] is not None:
            refs["input"] = seal(blob(HEAD, f"{fixture_dir}/tutorial.input.json"))
        else:
            refs["input"] = None
        must(refs == row["files"] and len(golden) == row["golden_bytes"], f"A tutorial seals {module}")
        frozen_row = frozen["cases"][module]
        for field in ("example", "input", "golden"):
            original = frozen_row["assets"].get("source" if field == "example" else field)
            if original is not None:
                check_seal(refs[field], original, f"frozen {module}/{field}")
            else:
                must(refs[field] is None, f"frozen {module}/{field} absent")
        must(refs["alias_source"] == frozen_row["alias_source"] and row["capabilities"] == frozen_row["capabilities"],
             f"frozen alias and capabilities {module}")
        page_data[module] = {"path": row["page"], "fixture_dir": fixture_dir,
                             "current_page": seal(current_page), **refs}
        for platform, result in row["platforms"].items():
            if platform == "macos":
                must(result["vm"]["state"] == "not_run" and result["native"]["state"] == "unverified",
                     "A initial macOS snapshot")
                continue
            for backend, entry in result.items():
                packet = archive(entry["archive"])
                proof = json.loads(packet.read(entry["entry"]))
                parent = PurePosixPath(entry["entry"]).parent
                label = f"A {platform}/{module}/{backend}"
                raw_log = packet.read(str(parent / "stdout.log"))
                exact(raw_log, row[backend], proof["exit"], label)
                must(proof["counts"] == entry["counts"] == list(EXACT), f"{label} Cargo counts")
                must(len(proof["executions"]) == entry["execution_count"], f"{label} execution count")
                totals[platform][f"{backend}_entries"] += 1
                if backend == "vm":
                    must(set(proof["executions"]) == set(ALIASES), f"{label} aliases")
                    for alias in ALIASES:
                        must(packet.read(str(parent / alias / "stdout.bin")) == golden, f"{label}/{alias} golden")
                    totals[platform]["vm_import_executions"] += len(proof["executions"])
                else:
                    artifacts = proof["artifacts"]
                    standard = {f"{alias}-o{opt}" for alias in ALIASES for opt in (0, 3)}
                    must(len(artifacts) == entry["artifacts"] and standard <= artifacts.keys(), f"{label} native count")
                    totals[platform]["native_tutorial_artifacts"] += len(standard)
                    totals[platform]["extra_time_artifacts"] += len(artifacts.keys() - standard)
                    totals[platform]["extra_log_timezone_executions"] += sum(k.endswith("-jst") for k in proof["executions"])
    for platform, total in totals.items():
        must(total == tutorials["totals"][platform], f"A total {platform}")
    initial = record("ci.json")
    must(len(initial["jobs"]) == 4 and all(all(job[field] is None for field in ("run_id", "job_id", "attempt"))
         for job in initial["jobs"]), "A initial CI slots")
    fix = archive("a-fix-logs.zip")
    fix_counts = Counter()
    for module in MODULES:
        for backend in ("vm", "native") if module in ("args", "cli") else ("vm",):
            base = f"{backend}/{module}"
            entry = json.loads(fix.read(f"{base}/entry.json"))
            command = json.loads(fix.read(f"{base}/command.json"))
            exact(fix.read(f"{base}/stdout.log"), tutorials["cases"][module][backend], command["exit"], base)
            must(entry["counts"] == list(EXACT), f"A-FIX {base}")
            fix_counts[f"{backend}_commands"] += 1
            if backend == "native":
                for artifact in entry["artifacts"].values():
                    receipt = json.loads(fix.read(f"{base}/{artifact['receipt']}"))
                    must(receipt["verification"] == "complete" and receipt["object_format"] == "coff"
                         and receipt["declared"] == receipt["observed"] and receipt["unclassified"] == [],
                         f"A-FIX COFF {base}")
                    fix_counts["coff_complete"] += 1
    return {"source_inputs": input_counts, "source_crlf_reconstruction": crlf_files, "pages": page_data,
            "a_local": totals, "a_fix_windows": fix_counts, "a_original_ci_slots": len(initial["jobs"])}, frozen


def audit_b(frozen, a):
    review = record("registry-review.json")
    snap = review["reviewed_snapshot"]
    must(snap["commit"] == A and tree(A) == snap["tree"] and snap["product_identity"] == VERSIONS, "B snapshot")
    original = blob(A, REGISTRY)
    must(snap["registry_sha256"] in (sha(original), sha(lf(original).replace(b"\n", b"\r\n"))), "B registry digest")
    registry = json.loads(blob(HEAD, REGISTRY))
    must(lf((ROOT / REGISTRY).read_bytes()) == blob(HEAD, REGISTRY), "registry working tree")
    before = {item["id"]: item for item in json.loads(original)["modules"]}
    after = {item["id"]: item for item in registry["modules"]}
    paths = ("code", "tests", "usedocs")
    verified = {k: 0 for k in ("modules", "import_paths", "exports", "active_intrinsic_wrappers", "pure_xiao_exports")}
    historic_paths, current_paths = Counter(), Counter()
    ids = []
    must(tuple(item["module"] for item in review["modules"]) == tuple(f"stdlib.{m}" for m in MODULES), "B six modules")
    declarations = {r["id"]: r for r in json.loads(blob(HEAD, INTRINSICS))["intrinsics"]}
    for module, row in zip(MODULES, review["modules"], strict=True):
        id_ = row["module"]
        first, current = before[id_], after[id_]
        plan = row["status_diff"]["conditional_upgrade"]
        must(row["import_paths"] == [f"std.{module}", id_], f"B aliases {module}")
        must(first["status"] == current["status"] == row["status_diff"]["candidate"] == "planned", f"B status {module}")
        must("status: planned\n" in blob(HEAD, a["pages"][module]["path"]).decode(), f"tutorial state {module}")
        for key in paths:
            must(all((ROOT / path).exists() for path in current[key]), f"B registered paths {id_}/{key}")
            expected = first[key] + plan.get(f"{key}_add", [])
            must(len(current[key]) == len(set(current[key])) and set(current[key]) == set(expected)
                 and [path for path in current[key] if path in first[key]] == first[key],
                 f"A-FIX paths {id_}/{key}")
            historic_paths[key] += len(first[key])
            current_paths[key] += len(current[key])
        library = blob(HEAD, f"stdlib/{module}.xiao").decode()
        published = dict(re.findall(r"(?m)^def (\w+)(\([^\n]+|\(\))[ \t]*$", library))
        must(list(published) == [exp["name"] for exp in row["exports"]], f"B exports {module}: {list(published)}")
        for export in row["exports"]:
            signature = export["signature"] if export["intrinsic_id"] is not None else "([str] values)"
            must(published[export["name"]] == signature, f"B signature {module}/{export['name']}")
            if export["intrinsic_id"] is not None:
                declaration = declarations[export["intrinsic_id"]]
                must(declaration["name"] == export["intrinsic"] and declaration["status"] == "active"
                     and export["intrinsic"] + "(" in library, f"B wrapper {module}/{export['name']}")
        intrinsic = [item["intrinsic_id"] for item in row["exports"] if item["intrinsic_id"] is not None]
        ids.extend(intrinsic)
        verified["modules"] += 1
        verified["import_paths"] += len(row["import_paths"])
        verified["exports"] += len(published)
        verified["active_intrinsic_wrappers"] += len(intrinsic)
        verified["pure_xiao_exports"] += len(published) - len(intrinsic)
        must(len(a["pages"][module]["example"]["sha256"]) == 64, f"tutorial example {module}")
    must(ids == list(range(49, 64)), "B intrinsic IDs")
    verified |= {"existing_registry_path_references": dict(historic_paths),
                 "matching_a_recorded_source_digests": a["source_inputs"]["working_tree"],
                 "matching_tutorial_source_and_golden_pairs": len(a["pages"]),
                 "matching_b3_0e_fixture_sets": len(a["pages"])}
    must(verified == review["audit_counts"], "B count mismatch")
    return verified | {"current_registry_path_references": dict(current_paths), "registry": seal(blob(HEAD, REGISTRY))}


def c_modules():
    # Import the sealed read-only C parsers. Their CLI entry points are never called.
    before = sys.path[:]
    sys.path.insert(0, str(DIR / "logs/c/scripts.zip"))
    try:
        import ci_audit
        import local
        import performance_audit
        return ci_audit, local, performance_audit
    finally:
        sys.path[:] = before


def validate_command(row, test=None):
    bundle = archive(row["evidence"])
    raw = bundle.read(row["member"])
    must(sha(raw) == row["command_sha256"], f"command digest {row['member']}")
    stored = json.loads(raw)
    must(all(stored[key] == row[key] for key in ("argv", "exit", "stdout", "stderr")), f"command {row['member']}")
    output = {}
    for stream in ("stdout", "stderr"):
        name = str(PurePosixPath(row["member"]).parent / stored[stream]["path"])
        output[stream] = bundle.read(name)
        check_seal(seal(output[stream]), stored[stream], name)
    if test:
        exact(output["stdout"], test, stored["exit"], row["member"])
    return output["stdout"].decode("utf-8")


def audit_resources(local):
    observed, retries = {}, {}
    source = record("resources.json")
    for platform, rows in source["platforms"].items():
        observed[platform] = {}
        for module, unit in rows.items():
            cases = unit["cases"]
            expected = {f"{target.split(':', 1)[1]}::{name}" if target.startswith("runtime:") else name
                        for target, name, *_ in local.MODULES[module]}
            actual = {case["test"] for case in cases}
            must(expected <= actual and len(cases) == len(actual) == unit["passed"],
                 f"C resource count {platform}/{module}")
            for case in cases:
                validate_command(case, case["test"])
                first = case.get("first_attempt")
                if first:
                    first_output = validate_command(first)
                    must(first["exit"] != 0 or counts(first_output) != [EXACT], f"first failure overwritten {first['member']}")
                    key = f"{platform}/{first['member']}"
                    retries[key] = {"first": member_record(first["evidence"], first["member"]) | {"exit": first["exit"],
                                    "counts": counts(first_output)},
                                    "retry": member_record(case["evidence"], case["member"]) | {"exit": case["exit"]}}
            observed[platform][module] = len(cases)
    return observed, list(retries.values())


def audit_ci(ci):
    source = record("platforms.json")
    meta = source["ci"]
    must(meta["head"] == FIX and meta["tree"] == tree(FIX), "CI source")
    run_id = meta["run_id"]
    attempt_rows = {}
    for attempt in (1, 2):
        run = record(f"logs/c/ci/run-{attempt}.json")
        jobs = record(f"logs/c/ci/jobs-{attempt}.json")["jobs"]
        must((run["id"], run["run_attempt"], run["head_sha"]) == (run_id, attempt, FIX), "CI attempt identity")
        must(len(jobs) == len({row["id"] for row in jobs}) == 6, "CI job count")
        must(all((j["run_id"], j["run_attempt"], j["head_sha"]) == (run_id, attempt, FIX) for j in jobs),
             "CI job attempt identity")
        attempt_rows[attempt] = {row["id"]: row for row in jobs}
    first = meta["first_attempt"]
    first_job = attempt_rows[1][first["macos_job"]]
    missing_log = f"logs/c/ci/jobs/{first_job['id']}.log"
    must(first_job["conclusion"] == first["macos_state"] == "cancelled"
         and record("logs/c/ci/run-1.json")["conclusion"] == first["conclusion"] == "failure"
         and int((DIR / (missing_log + ".exit")).read_bytes()) == 1
         and b"HTTP 404" in (DIR / (missing_log + ".stderr")).read_bytes(), "CI first failure overwritten")
    must(meta["attempt"] == 2 and record("logs/c/ci/run-2.json")["conclusion"] == "success", "CI successful attempt")
    for row in meta["jobs"]:
        job = attempt_rows[2][row["job_id"]]
        must(row["attempt"] == job["run_attempt"] and row["name"] == job["name"]
             and row["conclusion"] == job["conclusion"] == "success", "CI result job")
    must(len(meta["jobs"]) == len(attempt_rows[2]), "CI result job count")

    tools = ci.get_b1_script()
    artifact_info = {item["name"]: item for item in record("logs/c/ci/artifacts.json")}

    def bundle(info):
        path = DIR / info["path"]
        result = ci.Bundle(path, artifact_info[path.stem])
        must(result.file == info, f"CI artifact identity {path.name}")
        return result

    remembered = {}
    for platform, row in source["platforms"].items():
        attempt, job_id = row["origin_attempt"], row["origin_job_id"]
        job = attempt_rows[attempt][job_id]
        final_job = attempt_rows[2][row["ci_attempt2_job_id"]]
        must(job["conclusion"] == "success" and row["run_id"] == run_id and job["name"] == final_job["name"],
             f"CI producer {platform}")
        log = (DIR / row["log"]).read_bytes()
        must(sha(log) == row["log_sha256"], f"CI producer log digest {platform}")
        if job_id != final_job["id"]:
            must(log == (DIR / f"logs/c/ci/jobs/{final_job['id']}.log").read_bytes(), f"CI reuse log {platform}")
        job_text = tools.ci_cargo(log)
        for name, result in row["carrier_exact"].items():
            marker = f"b3-6-native-{run_id}-{attempt}" if name == "carrier_native_matches_vm" else None
            chunk = ci.test_chunk(job_text, name, required_text=marker)
            must(result == {"counts": list(EXACT), "sha256": sha(chunk.encode())}, f"carrier exact {platform}/{name}")
        must(set(row["carrier_exact"]) == set(tools.CARRIER.values()), f"carrier exact count {platform}")

        packet = bundle(row["tutorial_bundle"])
        tutorials, host = ci.verify_tutorials(packet, platform)
        must(tutorials == row["tutorials"] and host == row["host"], f"tutorial CI rows {platform}")
        for module, data in tutorials.items():
            golden = blob(HEAD, f"tests/fixtures/docs/{module}/tutorial.stdout")
            for entry in data["vm"]["executions"].values():
                must(packet.read(entry["stdout"]["member"]) == golden, f"CI VM frozen golden {platform}/{module}")
            for case, entry in data["native"]["executions"].items():
                if case in ("clock", "denied"):
                    continue
                expected = golden
                if module == "args":
                    receipt = packet.json(entry["receipt"])
                    expected = (b"program=" + receipt["launch"]["program"].encode("utf-8")
                                + b"\n" + golden.split(b"\n", 1)[1])
                must(packet.read(entry["expected_stdout"]["member"]) == expected, f"CI native golden {platform}/{module}/{case}")
        del packet
        packet = bundle(row["carrier_bundle"])
        products, skipped, vm_rows = ci.verify_carrier(packet, platform, job_text)
        must((products, skipped, vm_rows) == (row["carrier_products"], row["native_skipped"], row["carrier_vm"]),
             f"carrier CI rows {platform}")
        del packet
        specialist = {}
        for kind, proof in row["log_specialists"].items():
            specialist[kind] = ci.verify_log_artifacts(bundle(proof["bundle"]), platform, kind == "performance")
            must(specialist[kind] == proof["products"], f"specialist artifacts {platform}/{kind}")
        principal = [item for data in tutorials.values() for case, item in data["native"]["artifacts"].items()
                     if case not in ("clock", "denied")]
        native_counts = Counter(item["optimization"] for item in principal)
        carrier_counts = Counter(item["optimization"] for item in products.values())
        extra_count = sum(len(data["native"]["artifacts"]) for data in tutorials.values()) - len(principal)
        repeated = sum(case.endswith("-jst") for data in tutorials.values() for case in data["native"]["executions"])
        tally = {"tutorial_vm": sum(len(t["vm"]["executions"]) for t in tutorials.values()),
                 "tutorial_o0": native_counts[0], "tutorial_o3": native_counts[3],
                 "tutorial_time_extra": extra_count, "tutorial_repeated_log_invocations": repeated,
                 "carrier_vm": len(vm_rows), "carrier_o0": carrier_counts[0], "carrier_o3": carrier_counts[3],
                 "coff_complete": len(principal) + extra_count + len(products) if platform == "Windows" else None}
        must(tally == row["counts"], f"CI platform count {platform}")
        remembered[platform] = tally | {"log_specialists": {key: len(rows) for key, rows in specialist.items()},
                                      "run_id": run_id, "job_id": job_id, "attempt": attempt}

    default = source["linux_default_vm"]
    default_package = bundle(default["bundle"])
    executions = 0
    for module in MODULES:
        entry = default_package.json(f"{module}/entry.json")
        exact(default_package.read(f"{module}/stdout.log"), entry["test"], entry["exit"], module)
        must(set(entry["executions"]) == set(ALIASES), f"default tutorials {module}")
        for alias in ALIASES:
            must(default_package.read(f"{module}/{alias}/stdout.bin")
                 == blob(HEAD, f"tests/fixtures/docs/{module}/tutorial.stdout"), f"default golden {module}/{alias}")
        executions += len(entry["executions"])
    must(executions == default["executions"], "default Linux tutorial count")
    must(tuple(remembered) == tuple(TARGETS), "missing CI platform")
    return {"run_id": run_id, "result_attempt": 2, "successful_jobs": len(meta["jobs"]),
            "first_attempt": {"run_id": run_id, "job_id": first_job["id"], "attempt": 1, "conclusion": "cancelled",
                              "log_download_exit": 1, "http_status": 404, "path": f"{ENTRY}/{missing_log}"},
            "default_linux_vm_executions": executions, "platforms": remembered}, attempt_rows


def audit_b1(ci, attempts, bash):
    source = record("b1.json")
    script = ci.get_b1_script()
    products = blob(C, f"{TESTS}/support/b1_imp.rs").decode()
    product_pairs = [(m, e) for m, names in re.findall(r'\("(\w+)", &\[(.*?)\]\)', products)
                     for e in re.findall(r'"(\w+)"', names)]
    contracts = blob(C, f"{TESTS}/20o_b1_imp_contract.rs").decode()
    calls = re.findall(r'\(\s*"(\w+)",\s*"(\w+)",\s*&\[', contracts)
    must(Counter(product_pairs) == Counter(calls) and len(product_pairs) == len(set(product_pairs)), "B1 product table")
    must([o["entry"] for o in source["products"]] == [f"{m}.{e}" for m, e in product_pairs], "B1 product count")
    resources = blob(C, PLAN).decode().split("### 18 项资源", 1)[1].split("### 双精确入口", 1)[0]
    expected = re.findall(r"^\d+\. `(\w+)`$", resources, re.M)
    must([row["test"] for row in source["resources"]] == expected, "B1 resource count")
    for rows in source["local_commands"].values():
        contract = validate_command(rows["contract"])
        resource = validate_command(rows["resources"])
        must(counts(contract) == [(9, 0, 0)] and contract.count(f"entries={len(product_pairs)}/20") == 1, "B1 contract")
        must(counts(resource) == [(len(expected), 0, 0)]
             and Counter(re.findall(r"(?m)^test (\w+) \.\.\. ok$", resource)) == Counter(expected), "B1 resources")
    for routes in source["local_exact"].values():
        for row in routes.values():
            validate_command(row, row["test"])
    guard_sources = {}
    for route, row in source["ci_exact_paths"].items():
        job = attempts[row["attempt"]][row["job_id"]]
        _, step, test = script.ROUTES[route]
        raw, path, member = ci.step_source(job, step, DIR / "logs/c/ci")
        must((path, member, sha(raw)) == (row["log"], row["member"], row["raw_sha256"]), f"B1 CI source {route}")
        chunk = script.probe_chunk(script.ci_cargo(raw), test)
        must(row["counts"] == list(EXACT) and sha(chunk.encode()) == row["cargo_sha256"], f"B1 CI exact {route}")
        guard_sources[route] = (row, chunk)
    must(set(guard_sources) == set(script.ROUTES), "B1 four CI routes")
    old_guards = source["guards"]
    new_guards = script.replay_guards(guard_sources, bash)
    def normalized(report):
        copy = deepcopy(report)
        for case in copy["cases"]:
            case["stderr"] = re.sub(r"xiao-b3-6e-guards-[^\\/\n]+(?=[\\/]guard\.ps1)",
                                    "xiao-b3-6e-guards-TEMP", case["stderr"])
        return copy
    must(normalized(new_guards) == normalized(old_guards), "B1 replay guards differ from sealed C")
    tally = Counter(row["guard_exit"] for row in new_guards["cases"])
    must(tally == {0: 4, 1: 22, 101: 2}, "B1 guard exit count")
    historical = source["historical_f10"]
    manifest_raw = blob(HEAD, historical["path"])
    manifest = json.loads(manifest_raw)
    maintenance = manifest["maintenance"]
    must((maintenance["databaseId"], maintenance["attempt"]) == (historical["run_id"], historical["attempt"])
         and manifest["f10_complete"], "historical F10 identity")
    for row in manifest["reports"]:
        path = str(PurePosixPath(historical["path"]).parent / row["file"])
        must(sha(blob(HEAD, path)) == row["sha256"], f"historical F10 {path}")
    must(sum(row["records"] for row in manifest["reports"]) == historical["historical_samples"], "historical F10 count")
    default_job = source["ci_exact_paths"]["default"]["job_id"]
    default_log = (DIR / f"logs/c/ci/jobs/{default_job}.log").read_bytes()
    must(historical["current_enabled"] is False and re.search(r"(?m)^  XIAO_B1_F10: 0$", script.ci_cargo(default_log)),
         "current F10 enabled")
    return {"products": len(product_pairs), "contracts": counts(contract)[0][0], "resources": len(expected),
            "ci_paths": len(guard_sources), "guards": len(new_guards["cases"]), "guard_exit_codes": dict(tally),
            "historical_f10": historical | {"manifest_sha256": sha(manifest_raw), "product": manifest["head_sha"],
                                            "tools": manifest["tool_code_commit"]}}


def sample_row(perf, packet, module, row, sample):
    ref = sample["receipt"]
    member = ref["member"]
    raw = packet.read(member)
    must(sha(raw) == ref["sha256"], f"performance receipt digest {member}")
    receipt = json.loads(raw)
    folder = str(PurePosixPath(member).parent)
    stdout, stderr = (packet.read(f"{folder}/{stream}.log") for stream in ("stdout", "stderr"))
    must(sha(stdout) == sample["stdout_sha256"] and sha(stderr) == sample["stderr_sha256"], f"performance streams {member}")
    raw_output = stdout.splitlines()
    timing = None
    if module in perf.OPERATION_CLOCK:
        golden = perf.workload(module, row["case"], row["size"])[1]
        if row["case"] == "program-name":
            golden = "b3-7c.xiao" if row["backend"] == "vm" else receipt["argv"][0]
        must(all(v == str(golden).encode() for v in raw_output[1::2]), f"performance workload result {member}")
        timing = list(map(int, raw_output[::2]))
    sleep = row["case"] == "sleep"
    result = perf.derive(stderr, receipt, timing, sleep)
    if sleep:
        warmup, elapsed = map(int, raw_output)
        requested = row["size"] * 1_000_000
        must(warmup >= requested and elapsed >= requested, f"early sleep {member}")
        result |= {"observed_ns": elapsed, "warmup_observed_ns": warmup, "wake_delay_ns": elapsed - requested}
    elif timing is not None:
        must(len(raw_output) == 2 * result["total_repetitions"], f"performance sample length {member}")
    else:
        golden = perf.workload(module, row["case"], row["size"])[1]
        must(raw_output == [str(golden).encode()] * result["total_repetitions"], f"performance golden {member}")
    return result | {"receipt": ref, "stdout_sha256": sha(stdout), "stderr_sha256": sha(stderr)}


def audit_performance(ci, perf):
    source = record("performance.json")
    groups, batches, missing = 0, 0, {}
    summaries = {}
    infos = {item["name"]: item for item in record("logs/c/ci/artifacts.json")}
    must(source["candidate_commit"] == C and source["equivalent_ci_head"] == FIX, "performance identity")
    for module, platforms in source["modules"].items():
        summaries[module] = {}
        for platform, unit in platforms.items():
            n = {"time": 21, "args": 7, "cli": 13, "fs": 10, "env": 14, "log": 3}[module]
            expected_batches = n * len(BACKENDS) * source["protocol"]["independent_processes_per_group"]
            must(unit["target"] == TARGETS[platform], f"performance target {module}/{platform}")
            if "rows" not in unit:
                must(unit["status"] == "unverified" and unit["expected_batches"] == expected_batches
                     and platform == "macOS", f"missing platform performance {module}/{platform}")
                missing[module] = expected_batches
                summaries[module][platform] = {"status": "unverified", "groups": n * len(BACKENDS),
                                               "missing_batches": expected_batches, "batches_per_backend": expected_batches // 3}
                continue
            label = f"{module}/{platform}"
            identity = unit["identity"]
            original = unit["rows"]
            previous = {}
            if "artifact" in identity:
                binding, rederived = perf.perf_ci(module, platform, DIR / "logs/c", infos)
                must(binding == identity, f"performance CI binding {label}")
            elif module == "env":
                packet = archive(identity["bundle"])
                report = json.loads(packet.read("env-1/output/performance.json"))
                check_seal(seal(packet.read("env-1/output/identity.json")),
                           {"bytes": packet.getinfo("env-1/output/identity.json").file_size,
                            "sha256": identity["identity_sha256"]}, f"environment binding {label}")
                must(report["identity"]["product_commit"] == C and report["identity"]["runtime"]["sha256"]
                     == identity["runtime_sha256"], f"environment runtime {label}")
                rederived = perf.existing("env", report, packet.read,
                    lambda name: "env-1/output/batches/" + name.replace("\\", "/").split("/batches/")[-1], identity)
            else:
                packet = archive(identity["bundle"])
                raw_identity = packet.read(f"{identity['attempt']}/identity.json")
                check_seal(seal(raw_identity), identity["identity"], f"performance local identity {label}")
                must(json.loads(raw_identity)["commit"] == C, f"performance product identity {label}")
                expected = {(case, size, b) for case, size in perf.cases(module) for b in BACKENDS}
                must({(r["case"], r["size"], r["backend"]) for r in original} == expected, f"performance frozen load {label}")
                rederived = []
                for row in original:
                    samples = [sample_row(perf, packet, module, row, sample) for sample in row["batches"]]
                    data = {field: row[field] for field in ("case", "size", "backend")} | {"batches": samples}
                    data = perf.checks(data, previous)
                    if row["case"] == "program-name":
                        data |= {"calls_per_workload": perf.NAME_CALLS,
                                 "median_seconds_per_call": data["median_seconds"] / perf.NAME_CALLS}
                    if "native" in row:
                        level = row["backend"][-1]
                        prefix = f"{identity['attempt']}/{module}/{row['case']}-{row['size']}/o{level}"
                        receipt = packet.read(f"{prefix}.json")
                        proof = json.loads(receipt)
                        must(sha(receipt) == row["native"]["receipt_sha256"] and proof["verification"] == "complete"
                             and proof["format"] == ci.FORMATS[platform] and proof["target"] == TARGETS[platform]
                             and proof["optimization"] == int(level) and proof["declared"] == proof["observed"]
                             and proof["unclassified"] == [], f"performance artifact {prefix}")
                        if platform == "Windows":
                            check_seal(seal(packet.read(f"{prefix}.exe")), row["native"]["binary"], prefix)
                            check_seal(seal(packet.read(f"{prefix}.exe.map")), row["native"]["map"], prefix)
                            must(proof["coff"]["artifact_sha256"] == row["native"]["binary"]["sha256"]
                                 and proof["coff"]["map_sha256"] == row["native"]["map"]["sha256"],
                                 f"COFF performance map {prefix}")
                        data["native"] = row["native"]
                    rederived.append(data)
            names = {(r["case"], r["size"], r["backend"]) for r in rederived}
            must(rederived == original and len(names) == len(rederived), f"performance rows mismatch {label}")
            must(Counter(r["backend"] for r in rederived) == {b: n for b in BACKENDS}, f"performance group count {label}")
            status = Counter(row["status"] for row in rederived)
            amount = sum(len(row["batches"]) for row in rederived)
            must(all(batch["total_repetitions"] <= source["protocol"]["maximum_repeats"]
                     for row in rederived for batch in row["batches"]), f"performance repeat budget {label}")
            worst = {b: max(row["median_seconds"] for row in rederived if row["backend"] == b and "median_seconds" in row)
                     for b in BACKENDS}
            memory = max(row["maximum_resident_increment_bytes"] for row in rederived)
            ratio = max(row["doubling_ratio"] for row in rederived if row.get("doubling_ratio") is not None)
            must(status == unit["groups"] == {"passed": len(names)} and amount == unit["batch_count"] == expected_batches,
                 f"performance count {label}")
            must((worst, memory, ratio) == (unit["worst_median_seconds"], unit["maximum_resident_increment_bytes"],
                                            unit["maximum_doubling_ratio"]), f"performance summary {label}")
            groups += len(names)
            batches += amount
            summaries[module][platform] = {"status": unit["status"], "groups": len(names), "batches": amount,
                                           "max_median_s": worst, "max_rss_increment_bytes": memory, "max_doubling_ratio": ratio}
    return {"groups": groups, "batches": batches, "missing_by_module": missing,
            "missing_batches": sum(missing.values()), "platforms_by_module": summaries}


def audit_identity():
    identity = record("identity.json")
    must(identity["candidate"] == {"commit": C, "tree": tree(C)}, "C local source")
    must(identity["ci"] == {"commit": FIX, "tree": tree(FIX), "product_identical": True}, "C CI source identity")
    versions = identity["versions"].copy()
    for version in ("archive_index", "runtime_abi"):
        versions[version] = ".".join(map(str, versions[version]))
    must(versions == VERSIONS, "C versions")
    must(git("diff", "--name-only", FIX, C).decode().splitlines() == [f"{ENTRY}/README-A.md"], "C/CI source equivalence")
    must(not git("diff", "--name-only", C, HEAD, "--", *SCOPE), "C/D product equivalence")
    must(not git("diff", "--name-only", "HEAD", "--", *SCOPE)
         and not git("ls-files", "--others", "--exclude-standard", "--", *SCOPE), "scope differs from D entry")
    must(tree(f"{HEAD}:stdlib") == identity["stdlib_git_tree"], "C/D stdlib tree")
    selected = identity["selected_source_identities"]
    for path, ref in selected.items():
        must(git("rev-parse", f"{C}:{path}").decode().strip() == ref["git_blob"], f"C source blob {path}")
        must(sha(blob(C, path)) == ref["canonical_sha256"], f"C source SHA-256 {path}")
        raw = (ROOT / path).read_bytes()
        # A checkout can use either newline convention. The recorded Windows form is pinned separately.
        crlf = lf(raw).replace(b"\n", b"\r\n")
        must(ref["windows_sha256"] in (sha(raw), sha(lf(raw)), sha(crlf))
             and lf(raw) == lf(blob(HEAD, path)), f"C Windows checkout {path}")
    must(identity["registry_sha256"] == selected[REGISTRY]["windows_sha256"], "C registry checkout identity")
    return {"commit": HEAD, "tree": tree(HEAD), "ci_commit": FIX, "ci_tree": tree(FIX),
            "c_commit": C, "c_tree": tree(C), "stdlib_tree": identity["stdlib_git_tree"],
            "source_files_checked": len(selected), "lock_sha256": sha(blob(HEAD, "core/rust/Cargo.lock")),
            "workflow_sha256": sha(blob(HEAD, WORKFLOW))}


def audit_first_attempts(resources, ci_summary, perf, performance):
    a = record("tutorials.json")["local_attempts"]
    history = {"a_local": [], "a_fix_docs": [], "b_review": {"path": f"{ENTRY}/README-B.md",
               "registry_status_changes": 0}, "c_first_ci": ci_summary["first_attempt"],
               "c_resource_retries": resources}
    for platform, row in a.items():
        for attempt, facts in row.items():
            path = facts["path"]
            packet = archive("logs.zip")
            commands = {}
            for name in (f"{path}/command.json", f"{path}/native-launch/command.json"):
                if name in packet.namelist():
                    commands[name] = member_record("logs.zip", name) | {"exit": json.loads(packet.read(name))["exit"]}
            if attempt == "first-probe" and f"{path}/command.json" in commands:
                must(commands[f"{path}/command.json"]["exit"] == facts["cargo_exit"], f"A first failure {platform}")
            if f"{path}/native-launch/command.json" in commands:
                must(commands[f"{path}/native-launch/command.json"]["exit"] == facts["exit"]["native"],
                     f"A native capture attempt {platform}/{attempt}")
            history["a_local"].append({"platform": platform, "attempt": attempt, "archive": f"{ENTRY}/logs.zip",
                "member_prefix": path, "command_receipts": list(commands.values()), "recorded": facts})
    for archive_name, key, members in (
        ("a-fix-logs.zip", "a_fix_docs",
         ("gates/docs/command.json", "gates/docs-retry-1/command.json")),
        ("logs/c/gates-windows.zip", "c_docs",
         ("gates-final/docs/command.json", "gates-final/docs-retry/command.json")),
    ):
        history[key] = []
        packet = archive(archive_name)
        for member in members:
            if member not in packet.namelist():
                continue
            proof = json.loads(packet.read(member))
            history[key].append(member_record(archive_name, member) | {"exit": proof["exit"]})
        must([row["exit"] for row in history[key]] == [1, 0], f"document failure history {key}")
    packet = archive("logs/c/retries.zip")
    first = {}
    first_prefix = "windows/sample-args-2/args"
    for size in (512, 1024):
        prefix = f"{first_prefix}/argv-{size}/vm/"
        names = [name for name in packet.namelist() if name.startswith(prefix) and name.endswith("/batch.json")]
        must(len(names) == 5, f"Windows argv first attempt batch count {size}")
        seconds = []
        for name in names:
            raw = json.loads(packet.read(name))
            stderr = packet.read(str(PurePosixPath(name).parent / "stderr.log"))
            timing = None
            if "measured_ns" in raw.get("process", raw)["warmup"]:
                timings = packet.read(str(PurePosixPath(name).parent / "stdout.log")).splitlines()
                timing = list(map(int, timings[::2]))
            seconds.append(perf.derive(stderr, raw, timing)["seconds_per_workload"])
        first[size] = median(seconds)
    ratio = first[1024] / first[512]
    original = record("performance.json")["modules"]["args"]["Windows"]
    rerun = next(row["doubling_ratio"] for row in original["rows"] if
                 (row["case"], row["size"], row["backend"]) == ("argv", 1024, "vm"))
    must(ratio > 3 >= rerun, "Windows args performance first failure")
    history["c_windows_args"] = {
        "first": {"path": f"{ENTRY}/logs/c/retries.zip", "archive_prefix": first_prefix,
                  "doubling_ratio": ratio, "status": "failed"},
        "retry": {"path": f"{ENTRY}/{original['identity']['bundle']}", "archive_prefix": original["identity"]["attempt"],
                  "doubling_ratio": rerun, "groups": performance["platforms_by_module"]["args"]["Windows"]["groups"],
                  "status": "passed"},
    }
    return history


def evidence_snapshot(bash):
    pinned = fixed_jsons()
    files, archive_notes, archive_counts = manifests()
    source = audit_identity()
    a, frozen = audit_a()
    b = audit_b(frozen, a)
    ci, local, perf = c_modules()
    resources, retries = audit_resources(local)
    ci_summary, attempts = audit_ci(ci)
    b1 = audit_b1(ci, attempts, bash)
    performance = audit_performance(ci, perf)
    history = audit_first_attempts(retries, ci_summary, perf, performance)
    completion = record("completion.json")
    resource_summary = record("resources.json")
    review = record("registry-review.json")
    must({row["module"]: {key: row[key] for key in ("limits", "errors")} for row in review["modules"]}
         == resource_summary["frozen_contracts"], "B/C contract fields")
    ci_tally = {"run_id": ci_summary["run_id"], "attested_attempt": ci_summary["result_attempt"],
                "successful_jobs": ci_summary["successful_jobs"],
                "windows_tutorial_carrier_coff_complete": ci_summary["platforms"]["Windows"]["coff_complete"],
                "windows_log_specialist_coff_complete": sum(ci_summary["platforms"]["Windows"]["log_specialists"].values())}
    must(resources == completion["resources"] and all(b1[k] == v for k, v in completion["b1"].items())
         and performance["batches"] == completion["performance_batches"]
         and performance["groups"] == completion["performance_groups"]["passed"]
         and performance["missing_by_module"] == completion["unverified_performance"]
         and performance["missing_batches"] == completion["unverified_batch_count"]
         and ci_tally == completion["ci"], "C closeout count mismatch")
    readonly = record("logs/c/readonly-audit.json")
    must(readonly["files_verified"] == archive_counts["C"] and readonly["exit"] == 0
         and readonly["performance_batches"] == performance["batches"] and readonly["performance_groups"] == performance["groups"]
         and readonly["b1_guard_cases"] == b1["guards"] and readonly["ci_jobs"] == ci_summary["successful_jobs"],
         "C readonly summary count mismatch")
    paths = (f"{ENTRY}/a-fix-logs.zip", FROZEN, PLAN, f"{DEV}/20o-b3-host-libraries-plan.md",
             f"{B36}/README-E.md", f"{B36}/README-B.md", f"{B36}/README-D.md", f"{B36}/README-FIX-A.md",
             f"{B36}/README-C.md", f"{B36}/logs/e/closeout.json", REGISTRY, WORKFLOW)
    for path in paths:
        fixed = seal(blob(HEAD, path))
        observed = file_seal(ROOT / path)
        if observed != fixed:
            check_seal(seal(lf((ROOT / path).read_bytes())), fixed, path)
        pinned[path] = {"git": fixed, "checkout": observed}
    coverage = {}
    mac_job = ci_summary["platforms"]["macOS"]["job_id"]
    log = ci.get_b1_script().ci_cargo((DIR / f"logs/c/ci/jobs/{mac_job}.log").read_bytes())
    ok = set(re.findall(r"(?m)^test (.+?) \.\.\. ok$", log))
    for module in MODULES:
        common = set.intersection(*(set(row["test"] for row in resource_summary["platforms"][p][module]["cases"])
                                    for p in ("Windows", "Linux")))
        coverage[module] = {"common_local_cases": len(common), "ci_passed_by_name": sorted(common & ok),
                            "without_matching_ci_pass_line": sorted(common - ok)}
    return json.loads(dump({
        "schema_version": 1, "batch": "B3-7D", "audit_status": "passed", "source": source, "versions": VERSIONS,
        "key_files": pinned, "archive_files": files, "archive_count": archive_counts, "archive_readme_versions": archive_notes,
        "recount": {"a": a, "b": b, "resources": resources, "macos_resource_scope": coverage,
                    "performance": performance, "ci": ci_summary, "b1": b1},
        "failure_history": history,
    }))


def receipt_ref(case_id, path, status="passed", **fields):
    return {"case_id": case_id, "status": status, "path": path, "sha256": file_seal(ROOT / path)["sha256"], **fields}


def restrictions(evidence):
    performance = evidence["recount"]["performance"]
    platform = evidence["recount"]["ci"]["platforms"]["macOS"]
    previous = record("registry-review.json")["inherited_restrictions"]
    cargo = "cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b3_carrier --"
    ids = ("ability_preflight_timing", "dynamic_indirect_binding", "mixed_concurrency_native_unverified")
    owners = ("语言与运行入口所有者", "语言调用绑定所有者", "语言与 LLVM 原生后端所有者")
    entries = ("carrier_capabilities_and_run_control", "carrier_types_ir_tac",
               "carrier_native_matches_vm --ignored")
    extra = ("统一预检时机、可捕获语义与副作用的裁定及回归",
             "间接绑定的拒绝规则、阶段与稳定诊断",
             "相同并发源码在三平台原生 O0/O3 的值、事件与产物验证")
    specific_paths = (f"{B36}/logs/d/case-evidence.json", f"{B36}/README-D.md",
                      f"{ENTRY}/platforms.json")
    results = []
    for row, id_, owner, entry, missing, path in zip(previous, ids, owners, entries, extra, specific_paths, strict=True):
        results.append({"id": id_, "status": "restricted", "scope": row["scope"], "observation": row["observed"],
                        "missing": missing, "owner": owner, "decision": row["disposition"],
                        "modules": [f"stdlib.{module}" for module in (MODULES if id_ != "ability_preflight_timing"
                                                                    else ("time", "args", "fs", "env", "log"))],
                        "attempts": ["B3-6 中枢签核含受限交接", "B3-7C 沿用分区、动态绑定与原生跳过记录"],
                        "evidence_paths": [row["evidence"], path],
                        "replay_command": f"{cargo} {entry} --exact --nocapture"})
    for module, batches in performance["missing_by_module"].items():
        performance_row = performance["platforms_by_module"][module]["macOS"]
        results.append({
            "id": f"macos_performance_{module}", "status": "unverified",
            "scope": f"stdlib.{module} macOS 普通发布", "platform": "macOS", "target": TARGETS["macOS"],
            "backends": list(BACKENDS), "groups_missing": performance_row["groups"], "batches_missing": batches,
            "batches_per_backend": performance_row["batches_per_backend"], "modules": [f"stdlib.{module}"],
            "observation": "指定作业已归档教程和载体。正式性能入口仅覆盖 env 与 log。",
            "missing": "VM 与受支持的原生 O0/O3 各组合五个独立进程，包括原始测量与完整身份。",
            "owner": "B3 性能与维护回归所有者",
            "decision": "按中枢授权维持受限交接，补证须在后续授权的 arm64 候选中执行。",
            "attempts": ["46510958596/1 macOS 作业取消", "46510958596/2 macOS 作业完成，未调度该模块性能"],
            "run_id": platform["run_id"], "job_id": platform["job_id"], "attempt": platform["attempt"],
            "evidence_paths": [f"{ENTRY}/performance.json", f"{ENTRY}/completion.json", f"{ENTRY}/README-C.md",
                               f"{ENTRY}/logs/c/scripts.zip"],
            "replay_command": (f"python3 -B -X utf8 measure.py <独占任务根> <新采样目录> <普通发布Cargo事件JSON> --module {module}"),
        })
    return results


def make_closeout(evidence):
    data = evidence["recount"]
    originals = record("platforms.json")
    perf_source = record("performance.json")["modules"]
    registry = record("registry-review.json")
    retained = restrictions(evidence)
    missing = [row["id"] for row in retained if row["id"].startswith("macos_performance_")]
    reason = "macOS 四模块普通发布性能缺必测五批，依据 B3-7 规划 §四/§八和总规划 §B3-7，六条状态候选统一保持 planned。"
    matrix = []
    decision_rows = []
    for module, candidate in zip(MODULES, registry["modules"], strict=True):
        canonical = candidate["module"]
        perf = data["performance"]["platforms_by_module"][module]
        evidence_rows = [receipt_ref(f"{module}.contract", f"{ENTRY}/registry-review.json", selector=f"/modules/{MODULES.index(module)}")]
        for platform, target in TARGETS.items():
            p = originals["platforms"][platform]
            if platform in data["resources"]:
                evidence_rows.append(receipt_ref(f"{module}.resources.{platform}", f"{ENTRY}/resources.json",
                    platform=platform, target=target, count=data["resources"][platform][module],
                    selector=f"/platforms/{platform}/{module}/cases"))
            else:
                scope = data["macos_resource_scope"][module]
                evidence_rows.append(receipt_ref(f"{module}.resources.{platform}", f"{ENTRY}/{p['log']}", "partial",
                    platform=platform, target=target, run_id=p["run_id"], job_id=p["origin_job_id"], attempt=p["origin_attempt"],
                    count=len(scope["ci_passed_by_name"]), requested_count=scope["common_local_cases"],
                    missing_exact_names=scope["without_matching_ci_pass_line"]))
            binding = {"platform": platform, "target": target, "run_id": p["run_id"],
                       "job_id": p["origin_job_id"], "attempt": p["origin_attempt"]}
            tutorial = p["tutorials"][module]
            for backend in BACKENDS:
                level = int(backend[-1]) if backend != "vm" else None
                optimization = {} if level is None else {"optimization": level}
                tutorial_unit = tutorial["vm"] if level is None else tutorial["native"]
                keys = [alias if level is None else f"{alias}-o{level}" for alias in ALIASES]
                observed = sum(key in tutorial_unit["executions"] for key in keys)
                must(observed == len(ALIASES), f"missing tutorial platform or optimization {module}/{platform}/{backend}")
                evidence_rows.append({
                    "case_id": f"{module}.tutorial.{platform}.{backend}", "status": "passed",
                    "path": f"{ENTRY}/{p['tutorial_bundle']['path']}", "archive_member": tutorial_unit["stdout"]["member"],
                    "sha256": tutorial_unit["stdout"]["sha256"], "raw_entry_member": tutorial_unit["entry"],
                    "index_path": f"{ENTRY}/platforms.json",
                    "selector": f"/platforms/{platform}/tutorials/{module}/{'vm' if level is None else 'native'}",
                    **binding, "backend": backend, "count": observed, "cargo_counts": tutorial_unit["cargo_counts"],
                    **optimization,
                })
                carrier = p["carrier_vm"] if level is None else p["carrier_products"]
                found = [key for key, row in carrier.items() if key.startswith(f"{module}-")
                         and (level is None or row["optimization"] == level)]
                must(len(found) == len(ALIASES), f"missing carrier platform or optimization {module}/{platform}/{backend}")
                evidence_rows.append(receipt_ref(f"{module}.carrier.{platform}.{backend}", f"{ENTRY}/platforms.json",
                    **binding, backend=backend, count=len(found), **optimization, raw_path=f"{ENTRY}/{p['carrier_bundle']['path']}",
                    selectors=[f"/platforms/{platform}/{'carrier_vm' if level is None else 'carrier_products'}/{case.replace('/', '~1')}"
                               for case in found]))
                performance = perf[platform]
                bound = perf_source[module][platform].get("identity", {})
                raw = bound.get("bundle") or bound.get("artifact", {}).get("path")
                perf_binding = {k: bound[k] for k in ("run_id", "job_id", "attempt") if isinstance(bound.get(k), int)}
                count = (performance["batches"] // len(BACKENDS) if performance["status"] == "passed" else 0)
                evidence_rows.append(receipt_ref(f"{module}.performance.{platform}.{backend}", f"{ENTRY}/performance.json",
                    performance["status"], platform=platform, target=target, backend=backend, count=count,
                    expected_count=performance.get("batches_per_backend", count), **optimization, **perf_binding,
                    selector=f"/modules/{module}/{platform}", **({"raw_path": f"{ENTRY}/{raw}"} if raw else {})))
        w = originals["platforms"]["Windows"]
        tutorial_count = len(w["tutorials"][module]["native"]["artifacts"])
        carrier_count = sum(k.startswith(f"{module}-") for k in w["carrier_products"])
        log_extra = sum(data["ci"]["platforms"]["Windows"]["log_specialists"].values()) if module == "log" else 0
        coff = receipt_ref(f"{module}.coff.Windows", f"{ENTRY}/platforms.json", "partial", platform="Windows",
                    target=TARGETS["Windows"], run_id=w["run_id"], job_id=w["origin_job_id"], attempt=w["origin_attempt"],
                    tutorial_complete=tutorial_count, carrier_complete=carrier_count, specialist_complete=log_extra,
                    verification="complete", carrier_ci_link_command="unverified",
                    local_carrier_link_trace=f"{ENTRY}/logs/c/windows-carrier-native.zip",
                    local_carrier_link_trace_member="native-trace-1/clang.log",
                    product_map_sha256=[item["map"]["sha256"] for key, item in w["carrier_products"].items()
                                        if key.startswith(f"{module}-")])
        evidence_rows.append(coff)
        rids = [row["id"] for row in retained if canonical in row["modules"]]
        decision_rows.append({"module": canonical, "from": "planned", "candidate": "verified", "applied": "planned",
                              "eligible": False, "reason": reason, "blocking_restrictions": missing,
                              "rollback_conditions": candidate["rollback_conditions"]})
        matrix.append({"module": canonical, "status": "restricted", "registry_status": "planned",
                       "restrictions": rids, "cases": evidence_rows})
    return {
        "schema_version": 1, "batch": "B3-7D", "status": "restricted", "b3_internal_closeout_ready": False,
        "source": evidence["source"], "versions": VERSIONS, "evidence_path": f"{ENTRY}/evidence.json",
        "doc_gates_path": f"{ENTRY}/doc-gates.json", "self_negative_path": f"{ENTRY}/self-negative-result.json",
        "registry": {"path": REGISTRY, "review_path": f"{ENTRY}/registry-review.json",
            "decision_owner": "调度中枢", "authorized_when_complete": True, "authorization_condition_met": False,
            "status_changes_applied": False, "actual_diff": [], "reason": reason, "modules": decision_rows,
            "rollback_conditions": registry["rollback"]["conditions"]},
        "matrix": matrix, "restrictions": retained, "performance_totals": {
            "passed_groups": data["performance"]["groups"], "verified_batches": data["performance"]["batches"],
            "missing_batches": data["performance"]["missing_batches"]},
        "ci": data["ci"], "b1": data["b1"], "failure_history": evidence["failure_history"],
        "evidence_scope": {
            "ci_coff": "产品 COFF Complete 由原件与逐项摘要复核。CI 载体的独立链接命令未封存，本机回放有独立命令。",
            "ci_macos_resources": "资源专测显式列表来自 Windows/Linux。macOS 以实际 CI 测试命中、教程和载体作为各自范围的证据。",
            "ci_args_argv0": "原生 program= 首行由执行回执中的实际启动路径独立派生，余下字节使用冻结黄金。",
            "historical_f10": "历史报告绑定原产品、工具和作业，当前 F10 关闭。",
            "b4": "交接提供既有契约与待补证前置，B4 开工由中枢裁定。",
        },
    }


def handoff_errors(module, row):
    errors = []

    def add(code, cls, entry, trigger, priority, case, exit_code, catchable):
        result = {"code": code, "class": cls, "entry": entry, "trigger": trigger, "priority": priority,
                  "case_id": f"{module}.{case}", "catchable": catchable}
        if exit_code is not None:
            result["exit_code"] = exit_code
        errors.append(result)

    vm = "source_vm/xiaoc"
    add("X04-TYPE-002", "static_type", "source_frontend", "直接调用签名不符", "执行前", "contract", 1, False)
    if module != "args":
        add("X06-RUNTIME-002", "TypeError", vm, "传入动态错型", "类型检查先于授权和参数", "contract", 3, True)
    for code, trigger in row["errors"].items():
        if code in ("X04-TYPE-002", "X06-RUNTIME-002"):
            continue
        if code.startswith("X09-DRIVER-"):
            add(code, "driver_admission", "run_input_admission", trigger, "用户执行前的严格编码与快照预算",
                "resources.Windows", 2, False)
            continue
        if code == "X06-RUNTIME-026":
            add(code, "runtime_capability", vm, trigger, "类型后、参数和可观察操作前", "contract", 3, True)
            add(code, "archive_preflight", "xar_index", trigger, "索引校验，用户代码前且零用户事件", "contract", 2, False)
            continue
        cls, order = {
            "X06-RUNTIME-012": ("ValueError", "参数校验在预算与控制安全点前，宿主失败在实际操作时交付"),
            "X06-RUNTIME-009": ("ArithmeticError", "定宽换算时检查"),
            "X06-RUNTIME-011": ("ResourceError", "受控分配时检查，未交付结果保持原态"),
        }.get(code, ("ResourceError", "预算在运行控制与宿主访问之前检查" if "LIMIT_EXCEEDED" in code
                    else "按操作阶段交付，控制安全点依次检查取消、运行截止和操作期限"))
        add(code, cls, vm, trigger, order, "resources.Windows", 3, True)
    for code, cls, entry, trigger, priority, exit_code, catchable in (
        ("X05-MODULE-004", "module_resolution", "source_frontend", "缺模块选择导入", "执行前", 1, False),
        ("X05-MODULE-005", "module_resolution", "source_frontend", "缺导出或限定成员", "执行前", 1, False),
        ("X17-XAR-008", "archive_preflight", "xar_index", "真实归档缺官方模块", "用户执行前", 2, False),
        ("X11-PROTOCOL-002", "protocol", "carrier_admission", "请求掩码含未知能力位", "载体接纳，用户执行前", 2, False),
        ("X09-DRIVER-001", "driver_control", "run_control", "根运行取消", "取消先于运行截止", 2, False),
        ("X09-DRIVER-002", "driver_control", "run_control", "根运行截止", "取消后、模块操作期限前", 2, False),
        ("X06-RUNTIME-027", "task_cancel", "wait/join", "独立并发任务取消", "任务边界交付，未捕获时退出",
         3, True),
        ("X11-PROTOCOL-005", "protocol", "xar_service_cancel", "归档服务 Cancel 帧终局", "服务取消终局", 2, False),
    ):
        add(code, cls, entry, trigger, priority, "contract", exit_code, catchable)
    return errors


def handoff_limits(module, row):
    source = row["limits"]
    error = {"time": "TIME_SLEEP_LIMIT_EXCEEDED", "args": "X09-DRIVER-005", "cli": "CLI_LIMIT_EXCEEDED",
             "fs": "FS_LIMIT_EXCEEDED", "env": "ENV_LIMIT_EXCEEDED", "log": "LOG_LIMIT_EXCEEDED"}[module]
    limits = []
    for key, value in source.items():
        if not isinstance(value, int) or key in ("environment_bit", "utc_format_ms_min"):
            continue
        unit = ("UTF-8 byte" if "bytes" in key else "ms" if key.endswith("_ms") or key == "utc_format_ms_max"
                else "ns" if key.endswith("_ns") else "s" if key.endswith("_seconds")
                else "pair" if "pairs" in key else "count")
        code = ("X06-RUNTIME-012" if key == "utc_format_ms_max" else key.startswith("operation_timeout") and
                ("FS_TIMEOUT" if module == "fs" else "LOG_TIMEOUT") or error)
        scope = {"time": "operation", "args": "invocation_snapshot", "cli": "call", "fs": "operation",
                 "env": "run_snapshot", "log": "run" if key.startswith("per_run_") else "record"}[module]
        if key.startswith("operation_timeout"):
            scope = "operation_deadline_from_first_runtime_checkpoint"
        item = {"name": key, "max": value, "unit": unit, "inclusive": not key.startswith("operation_timeout"),
                "scope": scope, "error_code": code}
        if key == "utc_format_ms_max":
            item["min"] = source["utc_format_ms_min"]
        if key in ("utc_format_ms_bytes", "utc_format_ns_bytes", "result_groups"):
            item["min"] = value
            item.pop("error_code")
        limits.append(item)
    if module == "time":
        limits.append({"name": "utc_format_ns_domain", "min": -(2**63), "max": 2**63 - 1, "unit": "ns",
                       "inclusive": True, "scope": "format_utc", "error_code": "X06-RUNTIME-009"})
    if module == "env":
        limits = [limit | {"admission_error_code": "X09-DRIVER-007"} for limit in limits]
    limits.extend({"name": name, "max": maximum, "unit": unit, "inclusive": True, "scope": scope}
                  for name, maximum, unit, scope in (
                      ("performance_vm_median", 10, "s", "ordinary_release_vm_five_batch_median"),
                      ("performance_native_median", 2, "s", "ordinary_release_native_per_optimization_five_batch_median"),
                      ("performance_resident_increment", 64 * 1024 * 1024, "byte", "ordinary_release_maximum_of_five_batches"),
                      ("performance_adjacent_doubling_ratio", 3, "ratio", "ordinary_release_where_applicable"),
                  ))
    if module == "time":
        limits.extend([
            {"name": "sleep_cancel_response_median", "max": 100, "unit": "ms", "inclusive": True,
             "scope": "host_sleep_cancel_samples"},
            {"name": "sleep_cancel_response_max", "max": 1000, "unit": "ms", "inclusive": True,
             "scope": "host_sleep_cancel_samples"},
        ])
    return limits


def make_handoff(closeout):
    registry = record("registry-review.json")
    tutorials = record("tutorials.json")["cases"]
    bits = registry["common_contract"]["capability_bits"]
    default_mask = int(registry["common_contract"]["default_capability_mask"], 16)
    values = []
    for module, matrix, row in zip(MODULES, closeout["matrix"], registry["modules"], strict=True):
        exports = [{k: exp[k] for k in ("name", "signature", "effect", "intrinsic_id", "intrinsic") if exp[k] is not None}
                   for exp in row["exports"]]
        caps = []
        for export in row["exports"]:
            value = int(export["capability_mask"], 16)
            caps.append({"export": export["name"], "mask": value, "default_mask": default_mask,
                         "names": [name for name, mask in bits.items() if int(mask, 16) & value]})
        tutorial = tutorials[module]["capabilities"]
        cases = []
        for case in matrix["cases"]:
            # Keep each case's stable reference and observed producer. The matrix carries detailed evidence.
            keys = ("case_id", "platform", "target", "backend", "optimization", "status", "path",
                    "archive_member", "sha256", "run_id", "job_id", "attempt", "raw_path", "index_path",
                    "selector", "selectors")
            cases.append({k: case[k] for k in keys if k in case})
        limits = handoff_limits(module, row)
        notes = [f"{k} = {v}" for k, v in row["limits"].items() if k in ("units", "output_budget")]
        values.append({"module": row["module"], "aliases": row["import_paths"], "exports": exports, "status": matrix["status"],
                       "registry_status": matrix["registry_status"], "versions": closeout["versions"],
                       "tutorial_capabilities": {"mask": int(tutorial["mask"], 16), "names": tutorial["names"],
                                                 "default_mask": default_mask, "page": tutorials[module]["page"]},
                       "capabilities": caps, "error_codes": handoff_errors(module, row), "limits": limits,
                       "limit_notes": notes, "evidence": cases,
                       "restrictions": [r for r in closeout["restrictions"] if r["id"] in matrix["restrictions"]]})
    return {"schema_version": 1, "source": closeout["source"], "status": closeout["status"], "matrix_path": f"{ENTRY}/closeout.json",
            "modules": values}


def handoff_toml(handoff):
    def encode_table(rows, prefix, header=None):
        if header is not None:
            yield header
        for key, value in rows.items():
            if not isinstance(value, dict) and not (isinstance(value, list) and value and isinstance(value[0], dict)):
                yield f"{key} = {json.dumps(value, ensure_ascii=False, allow_nan=False)}"
        for key, value in rows.items():
            name = ".".join((*prefix, key))
            if isinstance(value, dict):
                yield ""
                yield from encode_table(value, (*prefix, key), f"[{name}]")
            elif isinstance(value, list) and value and isinstance(value[0], dict):
                for item in value:
                    yield ""
                    yield from encode_table(item, (*prefix, key), f"[[{name}]]")
    text = "\n".join(encode_table(handoff, ())) + "\n"
    must(tomllib.loads(text) == handoff, "handoff TOML/JSON round trip")
    return text


def build_documents(evidence):
    closeout = make_closeout(evidence)
    return {"evidence.json": evidence, "closeout.json": closeout, "b4-handoff.json": make_handoff(closeout)}


def write_documents(path, docs):
    for file, value in docs.items():
        (path / file).write_text(dump(value), encoding="utf-8", newline="\n")
    (path / "b4-handoff.toml").write_text(handoff_toml(docs["b4-handoff.json"]), encoding="utf-8", newline="\n")


def read_documents(path):
    return {file: json.loads((path / file).read_bytes()) for file in DOCUMENTS}


def verify_documents(expected, candidate_path):
    actual = read_documents(candidate_path)
    evidence, closeout, handoff = (actual[file] for file in DOCUMENTS)
    sealed, matrix, bridge = (expected[file] for file in DOCUMENTS)
    for key in ("key_files", "archive_files"):
        must(evidence[key] == sealed[key], "evidence digest mismatch")
    for name in MODULES:
        must(evidence["recount"]["a"]["pages"][name]["golden"] == sealed["recount"]["a"]["pages"][name]["golden"],
             "frozen tutorial golden mismatch")
    must(evidence["recount"]["performance"] == sealed["recount"]["performance"]
         and closeout["performance_totals"] == matrix["performance_totals"], "performance count mismatch")
    must(evidence["recount"]["b1"] == sealed["recount"]["b1"], "B1 guard count or identity mismatch")
    must(evidence["failure_history"] == sealed["failure_history"] and closeout["failure_history"] == matrix["failure_history"],
         "historical first failure overwritten")
    must(all(r["status"] in ("restricted", "unverified") for r in closeout["restrictions"]),
         "restricted item marked passed")
    must(closeout["restrictions"] == matrix["restrictions"], "restriction missing or altered")
    registry = closeout["registry"]
    if registry["status_changes_applied"] or any(row["applied"] == "verified" for row in registry["modules"]):
        must(registry["authorized_when_complete"] and registry["authorization_condition_met"]
             and not sealed["recount"]["performance"]["missing_batches"], "registry upgrade without authorization")
    must(registry == matrix["registry"], "registry candidate decision mismatch")
    must(closeout["status"] == "restricted" and not closeout["b3_internal_closeout_ready"], "closeout status mismatch")
    must(len(closeout["matrix"]) == len(MODULES), "matrix module count")
    for module, row, ref in zip(MODULES, closeout["matrix"], matrix["matrix"], strict=True):
        must(row["module"] == ref["module"], "matrix module identity")
        for stage in ("tutorial", "carrier", "performance"):
            cases = [c for c in row["cases"] if c["case_id"].startswith(f"{module}.{stage}.")]
            must({c["platform"] for c in cases} == set(TARGETS), f"missing platform {module}/{stage}")
            must(len(cases) == len(TARGETS) * len(BACKENDS) and
                 {(c["platform"], c["backend"]) for c in cases} == {(p, b) for p in TARGETS for b in BACKENDS},
                 f"missing backend or optimization {module}/{stage}")
        for case in row["cases"]:
            if "run_id" in case or "job_id" in case:
                must(all(type(case.get(k)) is int and case[k] > 0 for k in ("run_id", "job_id", "attempt")),
                     "CI attempt identity missing")
        actual_map = next(c["product_map_sha256"] for c in row["cases"] if c["case_id"].endswith(".coff.Windows"))
        expected_map = next(c["product_map_sha256"] for c in ref["cases"] if c["case_id"].endswith(".coff.Windows"))
        must(actual_map == expected_map, "COFF map digest mismatch")
        must(row == ref, f"matrix verdict or evidence mismatch {module}")
    must(type(closeout["ci"]["result_attempt"]) is int and closeout["ci"] == matrix["ci"], "CI attempt mapping differs")
    for module in handoff["modules"]:
        must({"module", "aliases", "exports", "status", "versions", "tutorial_capabilities", "capabilities",
              "error_codes", "limits", "evidence", "restrictions"} <= module.keys(), "B4 handoff field missing")
        for field in ("capabilities", "error_codes", "limits", "evidence", "restrictions"):
            keys = {"capabilities": {"export", "mask", "names", "default_mask"},
                    "error_codes": {"code", "class", "entry", "trigger", "priority", "catchable", "case_id"},
                    "limits": {"name", "max", "unit", "inclusive", "scope"},
                    "evidence": {"case_id", "status", "path", "sha256"},
                    "restrictions": {"id", "scope", "observation", "missing", "owner", "decision", "attempts",
                                     "evidence_paths", "replay_command"}}[field]
            must(module[field] and all(keys <= row.keys() for row in module[field]), "B4 handoff field missing")
    must(tomllib.loads((candidate_path / "b4-handoff.toml").read_text(encoding="utf-8")) == handoff,
         "B4 JSON and TOML disagree")
    must(handoff == bridge, "B4 handoff differs from evidence and matrix")
    must(evidence == sealed and closeout == matrix, "closeout or evidence differs from recount")


def self_test(expected):
    def mutation(case_id, docs):
        evidence, closeout, handoff = (docs[file] for file in DOCUMENTS)
        first = closeout["matrix"][0]["cases"]
        if case_id == "count_missing_one":
            evidence["recount"]["performance"]["batches"] -= 1
            closeout["performance_totals"]["verified_batches"] -= 1
        elif case_id == "missing_platform_declared_complete":
            first[:] = [row for row in first if row.get("platform") != "macOS"]
            closeout["matrix"][0]["status"] = "passed"
        elif case_id == "restricted_marked_passed":
            closeout["restrictions"][0]["status"] = "passed"
        elif case_id == "unauthorized_registry_upgrade":
            registry = closeout["registry"]
            registry["authorized_when_complete"] = False
            registry["status_changes_applied"] = True
            registry["modules"][0]["applied"] = "verified"
        elif case_id == "handoff_field_missing":
            handoff["modules"][0]["limits"][0].pop("scope")
        elif case_id == "evidence_digest_mismatch":
            evidence["key_files"][f"{ENTRY}/performance.json"]["git"]["sha256"] = "0" * 64
        elif case_id == "ci_attempt_missing":
            next(row for row in first if row.get("run_id")).pop("attempt")
        elif case_id == "first_failure_overwritten":
            history = closeout["failure_history"]["c_windows_args"]
            history["first"] = deepcopy(history["retry"])
            evidence["failure_history"]["c_windows_args"]["first"] = deepcopy(history["retry"])
        elif case_id == "missing_optimization":
            first[:] = [row for row in first if row["case_id"] != "time.tutorial.macOS.native-o3"]
        elif case_id == "coff_map_mismatch":
            next(row for row in first if "product_map_sha256" in row)["product_map_sha256"][0] = "0" * 64
        elif case_id == "frozen_golden_mismatch":
            evidence["recount"]["a"]["pages"]["time"]["golden"]["sha256"] = "0" * 64
        elif case_id == "b1_guard_missing":
            evidence["recount"]["b1"]["guards"] -= 1

    commands = {
        "actual": "",
        "count_missing_one": "performance count mismatch",
        "missing_platform_declared_complete": "missing platform",
        "restricted_marked_passed": "restricted item marked passed",
        "unauthorized_registry_upgrade": "registry upgrade without authorization",
        "handoff_field_missing": "B4 handoff field missing",
        "evidence_digest_mismatch": "evidence digest mismatch",
        "ci_attempt_missing": "CI attempt identity missing",
        "first_failure_overwritten": "historical first failure overwritten",
        "missing_optimization": "missing backend or optimization",
        "coff_map_mismatch": "COFF map digest mismatch",
        "frozen_golden_mismatch": "frozen tutorial golden mismatch",
        "b1_guard_missing": "B1 guard count or identity mismatch",
    }
    files = (*DOCUMENTS, "b4-handoff.toml")

    def fingerprint(path):
        return {name: seal((path / name).read_bytes()) for name in files}

    original = fingerprint(DIR)
    results = []
    with tempfile.TemporaryDirectory(prefix="xiao-b3-7d-") as directory:
        work = Path(directory)
        reference = work / "reference"
        reference.mkdir()
        write_documents(reference, expected)
        for name, reason in commands.items():
            path = work / name
            path.mkdir()
            copies = deepcopy(expected)
            mutation(name, copies)
            write_documents(path, copies)
            before = fingerprint(path)
            proc = subprocess.run([sys.executable, "-B", "-X", "utf8", str(Path(__file__).resolve()),
                                   "--check-copy", str(reference), str(path)], cwd=ROOT, capture_output=True)
            after = fingerprint(path)
            planned_exit = int(bool(reason))
            stderr = proc.stderr.decode("utf-8").strip()
            passed = proc.returncode == planned_exit and reason in stderr and before == after
            results.append({"case": name, "expected_exit": planned_exit, "exit": proc.returncode,
                            "expected_reason": reason, "stderr": stderr, "stdout": proc.stdout.decode("utf-8").strip(),
                            "matched": passed, "before": before, "after": after})
    unchanged = original == fingerprint(DIR)
    return {"schema_version": 1, "batch": "B3-7D", "exit": int(not unchanged or not all(r["matched"] for r in results)),
            "expected_rejections": len(commands) - 1, "observed_rejections": sum(r["exit"] == 1 for r in results),
            "delivered_inputs_unchanged": unchanged, "cases": results}


def gate_report():
    commands = {}
    expected = {"workspace", "clippy", "fmt", "docs", "layout", "usedocs", "coverage", "diff-check", "archive-diff-check"}
    for folder in sorted((DIR / "logs/d").iterdir()):
        records = []
        if folder.name not in expected | {"build", "self-test"} or not folder.is_dir():
            continue
        for path in sorted(folder.glob("attempt-*/command.json"), key=lambda p: int(p.parent.name.split("-")[-1])):
            receipt = json.loads(path.read_bytes())
            output = {key: {"path": path.with_name(f"{key}.log").relative_to(ROOT).as_posix(),
                            **file_seal(path.with_name(f"{key}.log"))} for key in ("stdout", "stderr")}
            records.append(receipt | output | {"record": path.relative_to(ROOT).as_posix(),
                                              "record_sha256": file_seal(path)["sha256"], "attempt": path.parent.name})
        if records:
            commands[folder.name] = records
    pending = sorted(expected - commands.keys())
    workspace = ROOT / commands["workspace"][-1]["stdout"]["path"]
    data = counts(workspace.read_text(encoding="utf-8"))
    must(data, "workspace Cargo count missing")
    final = {k: v[-1]["exit"] for k, v in commands.items()}
    status = "pending" if pending else "failed" if any(final.values()) else "passed"
    return {"schema_version": 1, "batch": "B3-7D", "source_commit": HEAD, "source_tree": tree(HEAD),
            "status": status, "pending": pending,
            "workspace": {"groups": len(data), "passed": sum(x[0] for x in data),
                          "failed": sum(x[1] for x in data), "ignored": sum(x[2] for x in data)},
            "final_exit_codes": final, "commands": commands}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--build", action="store_true")
    mode.add_argument("--verify", action="store_true")
    mode.add_argument("--self-test", action="store_true")
    mode.add_argument("--write-gates", action="store_true")
    mode.add_argument("--check-copy", type=Path, nargs=2, help=argparse.SUPPRESS)
    parser.add_argument("--bash", default="D:/msys64/usr/bin/bash.exe")
    args = parser.parse_args()
    if args.check_copy:
        reference, variant = args.check_copy
        verify_documents(read_documents(reference), variant)
        print("PASS")
        return 0
    if args.write_gates:
        report = gate_report()
        (DIR / "doc-gates.json").write_text(dump(report), encoding="utf-8", newline="\n")
        print(dump({"gate_exit_codes": report["final_exit_codes"], "workspace": report["workspace"]}).strip())
        return int(report["status"] == "failed")
    expected = build_documents(evidence_snapshot(args.bash))
    if args.build:
        write_documents(DIR, expected)
    verify_documents(expected, DIR)
    if args.self_test:
        result = self_test(expected)
        (DIR / "self-negative-result.json").write_text(dump(result), encoding="utf-8", newline="\n")
        print(f"control=0 rejected={result['observed_rejections']}/{result['expected_rejections']}")
        return result["exit"]
    if args.verify:
        doc = record("doc-gates.json")
        must(doc == gate_report() and doc["status"] == "passed", "D gate report mismatch")
        negatives = record("self-negative-result.json")
        must(negatives["exit"] == 0 and negatives["observed_rejections"] == negatives["expected_rejections"]
             and negatives["observed_rejections"] >= 8
             and all(r["matched"] and r["before"] == r["after"] for r in negatives["cases"]), "D self-negative report mismatch")
    summary = expected["closeout.json"]
    print(dump({"status": summary["status"], "performance": summary["performance_totals"],
                "registry_applied": summary["registry"]["status_changes_applied"],
                "modules": len(summary["matrix"])}).strip())
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Rejected as exc:
        print(f"REJECT: {exc}", file=sys.stderr)
        sys.exit(1)
