"""运行 B4 教程精确入口并保留每次尝试的原始证据。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys


REPO = Path(__file__).resolve().parents[2]
MANIFEST = "core/rust/Cargo.toml"
FREEZE = "docs/DevDocs/assets/20o-b4/entry-20261201-b4-0/tutorials.json"
WORKFLOW = ".github/workflows/maintenance-regression.yml"
TARGETS = ("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin")
TOOLS = ("XIAO_CLANG", "XIAO_LLVM_AS", "XIAO_LLC", "XIAO_RUNTIME_LIBRARY")
RUST = "1.96.0"


def write_json(path, value):
    with path.open("x", encoding="utf-8", newline="\n") as output:
        json.dump(value, output, ensure_ascii=False, indent=2)
        output.write("\n")


def identity(path):
    with path.open("rb") as source:
        digest = hashlib.file_digest(source, "sha256").hexdigest()
    return {"path": str(path), "bytes": path.stat().st_size, "sha256": digest}


def controlled_native(env, build_log):
    tools = {name: Path(env[name]).resolve() for name in TOOLS}
    result = {name: identity(path) for name, path in tools.items()}
    runtime = tools["XIAO_RUNTIME_LIBRARY"]
    messages = [json.loads(line) for line in build_log.read_bytes().splitlines()]
    if not any(event["reason"] == "build-finished" and event["success"] for event in messages):
        raise ValueError("发布 Runtime 构建未成功")
    if not any(event["reason"] == "compiler-artifact"
               and event["target"]["name"] == "xiao_runtime"
               and not event["features"]
               and event["profile"]["opt_level"] == "3"
               and not event["profile"]["debug_assertions"]
               and not event["profile"]["test"]
               and runtime in (Path(path).resolve() for path in event["filenames"])
               for event in messages):
        raise ValueError("发布 Runtime 与构建输出不匹配")
    result["runtime_build_log"] = identity(build_log)
    return result


def run_entry(root, module, backend, env, blocked, *, test_name=None,
              test_target="20o_b4_tutorial", evidence_env="XIAO_B4_TUTORIAL_EVIDENCE"):
    root.mkdir()
    name = test_name or f"{module}_tutorial_matches_{backend}_golden"
    argv = ["cargo", f"+{RUST}", "test", "--locked", "--manifest-path", MANIFEST,
            "-p", "xiao-driver", "--test", test_target, "--", name, "--exact", "--nocapture"]
    if backend == "native":
        argv += ["--ignored"]
    record = {"test": name, "argv": argv, "cwd": str(REPO), "exit": None,
              "counts": None, "exact_name_passes": 0, "state": "unverified", "reason": blocked}
    if not blocked:
        for dirname in ("home", "tmp"):
            (root / dirname).mkdir()
        run_env = dict(env, XIAO_HOME=str(root / "home"),
                       TMPDIR=str(root / "tmp"), TEMP=str(root / "tmp"), TMP=str(root / "tmp"))
        run_env[evidence_env] = str(root)
        stdout, stderr = root / "stdout.log", root / "stderr.log"
        try:
            with stdout.open("xb") as out, stderr.open("xb") as err:
                record["exit"] = subprocess.run(argv, cwd=REPO, env=run_env, stdout=out,
                                                stderr=err, timeout=1200, check=False).returncode
        except (OSError, subprocess.TimeoutExpired) as error:
            record["reason"] = str(error)
        payload = stdout.read_bytes()
        summaries = re.findall(rb"(?m)^test result: [^\r\n]*", payload)
        passes = re.findall(rb"(?m)^test " + name.encode() + rb" \.\.\. ok\r?$", payload)
        if len(summaries) == 1:
            match = re.fullmatch(rb"test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored;.*",
                                 summaries[0])
            if match:
                record["counts"] = list(map(int, match.groups()))
        record["exact_name_passes"] = len(passes)
        record["stdout"] = identity(stdout)
        record["stderr"] = identity(stderr)
        variants = ("as-written", "swapped")
        if backend == "vm":
            receipts = [root / variant / "vm.json" for variant in variants]
        else:
            receipts = [root / f"{variant}-o{level}" / f"program.{receipt}.json"
                        for variant in variants for level in (0, 3)
                        for receipt in ("tutorial-artifact", "tutorial-run")]
        passed = (record["exit"] == 0 and record["counts"] == [1, 0, 0] and len(passes) == 1
                  and summaries[0].startswith(b"test result: ok.") and all(path.is_file() for path in receipts))
        record["state"] = "passed" if passed else "failed"
        if not passed and not record["reason"]:
            record["reason"] = "精确测试名称、计数、退出码或执行回执不符"
        sys.stdout.buffer.write(payload)
        sys.stderr.buffer.write(stderr.read_bytes())
    write_json(root / "entry.json", record)
    print(f"{name}: {record['state']} {record['reason'] or ''}", flush=True)
    return record


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=TARGETS, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--runtime-build-log", type=Path, required=True)
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    env.update(CARGO_TERM_COLOR="never", XIAO_TARGET_TRIPLE=args.target,
               XIAO_STDLIB_ROOT=str(REPO / "stdlib"))
    # 先创建证据目录。宿主或工具缺失时也为四条入口留下受限回执。
    rustc = subprocess.check_output(["rustc", f"+{RUST}", "-vV"], cwd=REPO, env=env, text=True)
    host = next(line.removeprefix("host: ") for line in rustc.splitlines() if line.startswith("host: "))
    host_error = None if host == args.target else f"rustc host={host}"
    native_error, controlled = host_error, {}
    if not native_error:
        try:
            controlled = controlled_native(env, args.runtime_build_log.resolve())
            shutil.copyfile(args.runtime_build_log, root / "runtime-build.jsonl")
        except (KeyError, OSError, ValueError) as error:
            native_error = f"原生前置条件缺失：{error}"
    git = ["cmd.exe", "/c", "git"] if os.name == "nt" else ["git"]
    commit, tree = subprocess.check_output([*git, "rev-parse", "HEAD", "HEAD:"],
                                           cwd=REPO, text=True).splitlines()
    files = [WORKFLOW, FREEZE, "core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock",
             "tools/gates/b4-tutorials.py",
             "core/rust/crates/xiao-driver/tests/20o_b4_tutorial.rs",
             "core/rust/crates/xiao-driver/tests/support/b4_tutorial.rs",
             "core/rust/crates/xiao-driver/tests/support/tutorial_execution.rs",
             "core/rust/crates/xiao-driver/tests/support/b3_tutorial_artifact.rs"]
    for module in ("json", "toml"):
        files += [f"docs/UseDocs/library/{module}.md", f"stdlib/{module}.xiao",
                  f"tests/fixtures/docs/{module}/tutorial.xiao", f"tests/fixtures/docs/{module}/tutorial.stdout"]
    write_json(root / "identity.json", {
        "target": args.target, "host": host, "rustc": rustc, "base_commit": commit, "base_tree": tree,
        "files": {name: identity(REPO / name) for name in files},
        "controlled": controlled, "task_root": str(root),
        "ci": {key: env.get(key) for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
               "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "XIAO_B4_JOB_ID", "RUNNER_OS", "RUNNER_ARCH")},
    })
    entries = {}
    for module in ("json", "toml"):
        for backend, blocked in (("vm", host_error), ("native", native_error)):
            key = f"{module}-{backend}"
            entries[key] = run_entry(root / key, module, backend, env, blocked)["state"]
    write_json(root / "tutorials.json", entries)
    return 0 if all(state == "passed" for state in entries.values()) else 1


if __name__ == "__main__":
    raise SystemExit(main())
