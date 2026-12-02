"""运行 B5 冻结清单里的八条精确入口，保留验证产物及输出。"""

import argparse
from importlib import import_module
import json
import os
from pathlib import Path
import shutil
import subprocess


tutorials = import_module("b4-tutorials")
evidence = import_module("b3-log-performance")
REPO = tutorials.REPO
FREEZE = "docs/DevDocs/assets/20o-b5/entry-20261202-b5-0"
DRIVER_TESTS = "core/rust/crates/xiao-driver/tests"
SOURCE_PATHS = (
    tutorials.WORKFLOW, ".gitattributes", "core/rust/Cargo.lock", "tests/benchmarks/Cargo.lock",
    f"{FREEZE}/freeze.json", f"{FREEZE}/tutorials.json",
    "tools/gates/b4-tutorials.py", "tools/gates/b5-tutorials.py",
    f"{DRIVER_TESTS}/20o_b5_tutorial.rs", f"{DRIVER_TESTS}/support/b5_tutorial.rs",
    f"{DRIVER_TESTS}/support/tutorial_execution.rs", f"{DRIVER_TESTS}/support/b3_tutorial_artifact.rs",
)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", choices=tutorials.TARGETS, required=True)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--runtime-build-log", type=Path, required=True)
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    env = {key: value for key, value in os.environ.items()
           if not key.startswith("RUST_BIGDECIMAL_") and key != "XIAO_ACTIVE_ENV"}
    env.update(CARGO_TERM_COLOR="never", XIAO_TARGET_TRIPLE=args.target,
               XIAO_STDLIB_ROOT=str(REPO / "stdlib"))
    rustc = subprocess.check_output(["rustc", f"+{tutorials.RUST}", "-vV"], cwd=REPO, env=env, text=True)
    host = next(line.removeprefix("host: ") for line in rustc.splitlines() if line.startswith("host: "))
    host_error = None if host == args.target else f"rustc host={host}"
    native_error, controlled = host_error, {}
    if not host_error:
        try:
            controlled = tutorials.controlled_native(env, args.runtime_build_log.resolve())
            shutil.copyfile(args.runtime_build_log, root / "runtime-build.jsonl")
        except (KeyError, OSError, ValueError) as error:
            native_error = f"原生前置条件缺失：{error}"

    examples = json.loads((REPO / FREEZE / "tutorials.json").read_bytes())["examples"]
    files = list(SOURCE_PATHS)
    for case in examples:
        module = case["module"].split(".")[-1]
        files.extend((f"docs/UseDocs/library/{module}.md", f"stdlib/{module}.xiao",
                      case["install_source"], case["install_stdout"],
                      f"{FREEZE}/{case['source']}", f"{FREEZE}/{case['stdout']}"))
    commit, tree = evidence.git("rev-parse", "HEAD", "HEAD:").decode().splitlines()
    tutorials.write_json(root / "identity.json", {
        "target": args.target, "host": host, "rustc": rustc, "base_commit": commit, "base_tree": tree,
        "files": {name: tutorials.identity(REPO / name) for name in files},
        "controlled": controlled, "task_root": str(root),
        "ci": {key: env.get(key) for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
               "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "XIAO_B5_JOB_ID", "RUNNER_OS", "RUNNER_ARCH")},
    })
    entries = {}
    for case in examples:
        module = case["module"].split(".")[-1]
        for backend, blocked in (("vm", host_error), ("native", native_error)):
            key = f"{module}-{backend}"
            entries[key] = tutorials.run_entry(
                root / key, module, backend, env, blocked, test_name=case[f"{backend}_exact"],
                test_target="20o_b5_tutorial", evidence_env="XIAO_B5_TUTORIAL_EVIDENCE",
            )["state"]
    tutorials.write_json(root / "tutorials.json", entries)
    return int(any(state != "passed" for state in entries.values()))


if __name__ == "__main__":
    raise SystemExit(main())
