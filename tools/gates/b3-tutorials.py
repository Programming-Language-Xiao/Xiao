"""执行六份正式教程的精确入口，保留原始输出、工具和原生产物。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys


REPO = Path(__file__).resolve().parents[2]
FREEZE = REPO / "docs/DevDocs/assets/20o-b3/entry-20261124-b3-0e/tutorials.json"
FROZEN = json.loads(FREEZE.read_bytes())
CARGO = ["cargo", f"+{FROZEN['rust']}"]
MANIFEST = ["--locked", "--manifest-path", FROZEN["manifest"]]
FEATURES = {"args": "args-cli-native-test", "cli": "args-cli-native-test",
            "time": "time-native-test", "fs": "fs-native-test"}
FORMATS = {"x86_64-pc-windows-msvc": "coff", "x86_64-unknown-linux-gnu": "elf",
           "aarch64-apple-darwin": "macho"}
TOOLS = ("XIAO_CLANG", "XIAO_LLVM_AS", "XIAO_LLC")
RUNTIMES = ("XIAO_RUNTIME_LIBRARY", "XIAO_FIXED_RUNTIME_LIBRARY")


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n",
                    encoding="utf-8", newline="\n")


def identity(path):
    with path.open("rb") as payload:
        digest = hashlib.file_digest(payload, "sha256").hexdigest()
    return {"path": str(path), "bytes": path.stat().st_size, "sha256": digest}


def capture(root, command, env, *, json_output=False):
    """即使退出非零或无法启动，也给本次尝试留下命令和两个原始流。"""
    stdout = root / "stdout.log"
    stderr = root / "stderr.log"
    print(f"{REPO} > {subprocess.list2cmdline(command)}", flush=True)
    status, launch_error = None, None
    with stdout.open("xb") as out, stderr.open("xb") as err:
        try:
            status = subprocess.run(command, cwd=REPO, env=env, stdout=out, stderr=err,
                                    timeout=900, check=False).returncode
        except (OSError, subprocess.TimeoutExpired) as error:
            launch_error = str(error)
    if not json_output or status != 0:
        sys.stdout.buffer.write(stdout.read_bytes())
        sys.stdout.buffer.flush()
    sys.stderr.buffer.write(stderr.read_bytes())
    sys.stderr.buffer.flush()
    result = {"argv": command, "cwd": str(REPO), "exit": status, "launch_error": launch_error,
              "stdout": identity(stdout), "stderr": identity(stderr)}
    write_json(root / "command.json", result)
    return result, stdout.read_bytes()


def exact_counts(stdout, name):
    summaries = re.findall(rb"(?m)^test result: [^\r\n]*", stdout)
    completed = re.findall(rb"(?m)^test " + re.escape(name.encode()) + rb" \.\.\. ok\r?$", stdout)
    counts = None
    if len(summaries) == 1:
        match = re.fullmatch(rb"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*",
                             summaries[0])
        if match:
            counts = list(map(int, match.groups()))
    return counts, len(completed), len(summaries) == 1 and summaries[0].startswith(b"test result: ok.")


def build_runtimes(root, target, env, target_dirs):
    library = "xiao_runtime.lib" if FORMATS[target] == "coff" else "libxiao_runtime.a"
    results = {}
    for kind, features in (("release", []), ("fixed", ["test-failpoints"])):
        task = root / kind
        task.mkdir()
        target_dir = target_dirs[kind].resolve()
        command = [*CARGO, "build", *MANIFEST, "--release", "-p", "xiao-runtime",
                   "--target-dir", str(target_dir), "--message-format=json"]
        if features:
            command += ["--features", ",".join(features)]
        result, stdout = capture(task, command, env, json_output=True)
        staticlib = target_dir / "release" / library
        if result["exit"] == 0:
            try:
                messages = [json.loads(line) for line in stdout.splitlines()]
                event, = [event for event in messages
                          if event["reason"] == "compiler-artifact"
                          and event["target"]["name"] == "xiao_runtime"
                          and staticlib in map(Path, event["filenames"])]
                assert event["features"] == features, event
                result["runtime"] = identity(staticlib)
            except (OSError, ValueError, AssertionError) as error:
                result["evidence_error"] = str(error)
                print(f"{kind} Runtime: {error}", file=sys.stderr, flush=True)
        results[kind] = {**result, "features": features}
    write_json(root / "runtimes.json", results)
    return all("runtime" in result for result in results.values())


def snapshot_fixtures(root, case, module):
    page = REPO / f"docs/UseDocs/library/{module}.md"
    prefix = REPO / case["product_fixture_prefix"]
    for path in [page, prefix.with_suffix(".xiao"), prefix.with_suffix(".stdout")]:
        if path.is_file():
            shutil.copyfile(path, root / path.name)
    if "input" in case["assets"]:
        file = prefix.with_suffix(".input.json")
        if file.is_file():
            shutil.copyfile(file, root / file.name)


def vm_receipts(root, case):
    receipts = {}
    for alias in FROZEN["aliases"]:
        path = root / alias / "vm.json"
        if path.is_file():
            record = json.loads(path.read_bytes())
            receipts[alias] = path.relative_to(root).as_posix()
            assert record["alias"] == alias and record["exit"] == FROZEN["expected_exit"]
            assert record["error"] is None and case["canonical_module"] in record["loaded_modules"]
    return receipts


def normalized_trace(line):
    return re.sub(r"/+", "/", line.replace("\\", "/")).casefold()


def native_receipts(root, target, case, runtime):
    artifacts, executions = {}, {}
    trace_path = root / "clang.log"
    trace = [normalized_trace(line) for line in trace_path.read_text(encoding="utf-8").splitlines()
             ] if trace_path.is_file() else []
    for path in sorted(root.rglob("*.tutorial-artifact.json")):
        record = json.loads(path.read_bytes())
        binary = record["binary"]["path"]
        link = normalized_trace(binary)
        links = [index for index, line in enumerate(trace, 1)
                 if any(option + link + '"' in line for option in ('"-out:', '"-o" "'))]
        assert len(links) == 1, f"{binary}: 链接命令 {links}"
        assert record["object_format"] == FORMATS[target] and record["target"] == target, record
        assert record["runtime"]["sha256"] == runtime["sha256"], record
        link_command = trace[links[0] - 1]
        assert '"' + normalized_trace(record["runtime"]["path"]) + '"' in link_command, f"{binary}: 链接 Runtime 不符"
        linker_map = None
        if FORMATS[target] == "coff":
            # 产品验证器将同次链接的临时 map 保存到映像旁边，并按字节绑定。
            maps = re.findall(r'"[-/]map:([^"]+)"', link_command)
            assert len(maps) == 1, f"{binary}: 同次链接应指定一份 map"
            linker_map = maps[0]
        if record["alias"] is None:
            key = Path(binary).stem
        else:
            assert record["module"] == case["canonical_module"]
            assert record["capabilities"] == int(case["capabilities"]["mask"], 16)
            key = f"{record['alias']}-o{record['optimization']}"
        assert key not in artifacts, path
        artifacts[key] = {"receipt": path.relative_to(root).as_posix(), "link_trace_line": links[0],
                          "linker_map_argument": linker_map}
        stem = path.name.removesuffix(".tutorial-artifact.json")
        for run in sorted(path.parent.glob(f"{stem}.*tutorial-run.json")):
            output = json.loads(run.read_bytes())
            assert output["launch"]["program"] == binary, run
            assert output["exit"] == FROZEN["expected_exit"], run
            label = run.name.removeprefix(stem + ".").removesuffix("tutorial-run.json")
            executions[key + (f"-{label.rstrip('.')}" if label else "")] = run.relative_to(root).as_posix()
    return artifacts, executions


def run_entry(root, module, backend, target, env, controlled, missing):
    root.mkdir()
    case = FROZEN["cases"][module]
    name = case[backend]
    command = [*CARGO, "test", *MANIFEST, "-p", FROZEN["package"], "--test", case["target"]]
    if backend == "native" and module in FEATURES:
        command += ["--features", FEATURES[module]]
    command += ["--", name, "--exact", "--nocapture"]
    if backend == "native":
        command += ["--ignored"]
    result = {"cargo_target": case["target"], "test": name, "argv": command,
              "counts": None, "state": "unverified"}
    if missing:
        result["reason"] = f"平台前置条件缺失：{', '.join(missing)}"
        write_json(root / "entry.json", result)
        print(f"{module} {backend}: {result['reason']}", file=sys.stderr, flush=True)
        return result
    snapshot_fixtures(root, case, module)
    work = root / "w"
    work.mkdir()
    run_env = {**env, "XIAO_B3_TUTORIAL_EVIDENCE": str(root), "XIAO_STDLIB_ROOT": str(REPO / "stdlib"),
               "TMPDIR": str(work), "TEMP": str(work), "TMP": str(work),
               "XIAO_B3_ENV_TEST_ROOT": str(work), "XIAO_B3_LOG_TEST_ROOT": str(work)}
    fixed = module in ("time", "log")
    if backend == "native":
        run_env.update(CC_PRINT_OPTIONS="1", CC_PRINT_OPTIONS_FILE=str(root / "clang.log"))
        if module == "time":
            run_env["XIAO_RUNTIME_LIBRARY"] = env["XIAO_FIXED_RUNTIME_LIBRARY"]
    run, stdout = capture(root, command, run_env)
    counts, completed, summary_ok = exact_counts(stdout, name)
    result.update(exit=run["exit"], counts=counts, exact_name_passes=completed,
                  command="command.json", state="failed")
    expected_aliases = set(FROZEN["aliases"])
    try:
        if backend == "vm":
            result["executions"] = vm_receipts(root, case)
            covered = result["executions"].keys() == expected_aliases
        else:
            runtime = controlled[RUNTIMES[fixed]]
            result["artifacts"], result["executions"] = native_receipts(root, target, case, runtime)
            expected = {f"{alias}-o{level}" for alias in expected_aliases
                        for level in FROZEN["native_optimizations"]}
            extras = {"clock", "denied"} if module == "time" else set()
            repeated = {f"{key}-jst" for key in expected} if module == "log" else set()
            covered = (result["artifacts"].keys() == expected | extras
                       and result["executions"].keys() == expected | extras | repeated)
        if (run["exit"] == FROZEN["expected_exit"] and counts == FROZEN["expected_cargo_counts"]
                and completed == 1 and summary_ok and covered):
            result["state"] = "passed"
        else:
            result["reason"] = "精确计数、Cargo 退出或逐条回执缺项"
    except (AssertionError, KeyError, OSError, ValueError) as error:
        result["reason"] = f"{type(error).__name__}: {error}"
    if result["state"] != "passed":
        print(f"{module} {backend}: {result['reason']}", file=sys.stderr, flush=True)
    write_json(root / "entry.json", result)
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=["vm", "native", "runtime"])
    parser.add_argument("--target", choices=FROZEN["platforms"], required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--release-target-dir", type=Path, default=REPO / "core/rust/target")
    parser.add_argument("--fixed-target-dir", type=Path, default=REPO / "core/rust/target/fixed")
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items() if not key.startswith("RUST_BIGDECIMAL_")}
    env["CARGO_TERM_COLOR"] = "never"
    git = ["cmd.exe", "/c", "git"] if os.name == "nt" else ["git"]
    rustc = subprocess.check_output(["rustc", f"+{FROZEN['rust']}", "-vV"], cwd=REPO, text=True)
    controlled = {}
    missing = []
    if args.phase == "native":
        for key in (*TOOLS, *RUNTIMES):
            path = Path(env.get(key, ""))
            if path.is_file():
                controlled[key] = identity(path.resolve())
            else:
                missing.append(key)
        runtime_manifest = root.parent / "runtime/runtimes.json"
        if env.get("GITHUB_ACTIONS") == "true" or runtime_manifest.is_file():
            builds = json.loads(runtime_manifest.read_bytes()) if runtime_manifest.is_file() else {}
            for kind, key in zip(("release", "fixed"), RUNTIMES, strict=True):
                built = builds.get(kind, {}).get("runtime")
                if not built or built["sha256"] != controlled.get(key, {}).get("sha256"):
                    missing.append(f"Runtime: {kind} 构建回执")
    host = next(line.removeprefix("host: ") for line in rustc.splitlines() if line.startswith("host: "))
    if host != args.target:
        missing.append(f"rustc host={host}")
    env["XIAO_TARGET_TRIPLE"] = args.target
    write_json(root / "identity.json", {
        "target": args.target, "host": platform.platform(), "rustc": rustc,
        "commit": subprocess.check_output([*git, "rev-parse", "HEAD"], cwd=REPO, text=True).strip(),
        "tree": subprocess.check_output([*git, "rev-parse", "HEAD:"], cwd=REPO, text=True).strip(),
        "workflow": identity(REPO / ".github/workflows/maintenance-regression.yml"),
        "lock": identity(REPO / "core/rust/Cargo.lock"), "freeze": identity(FREEZE),
        "entries_and_support": {
            path.name: identity(path) for path in sorted(
                list((REPO / "core/rust/crates/xiao-driver/tests").glob("20o_b3_*tutorial.rs"))
                + list((REPO / "core/rust/crates/xiao-driver/tests/support").glob("b3_tutorial*.rs"))
            )
        },
        "script": identity(Path(__file__).resolve()), "controlled": controlled, "missing": missing,
        "ci": {key: env.get(key) for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
               "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "XIAO_B3_JOB_ID", "RUNNER_OS", "RUNNER_ARCH")},
    })
    if args.phase == "runtime":
        assert not missing, missing
        return build_runtimes(root, args.target, env, {"release": args.release_target_dir,
                                                       "fixed": args.fixed_target_dir})
    results = {module: run_entry(root / module, module, args.phase, args.target, env, controlled, missing)
               for module in FROZEN["modules"]}
    write_json(root / "tutorials.json", results)
    return all(result["state"] == "passed" for result in results.values())


if __name__ == "__main__":
    raise SystemExit(0 if main() else 1)
