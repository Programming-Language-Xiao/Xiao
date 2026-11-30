"""运行 B3-5D 的精确入口，保留命令、原始输出及原生产物。"""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import subprocess
import sys


def write_json(path, value):
    path.write_text(json.dumps(value, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")


def identity(path):
    path = Path(path).absolute()
    return {"path": str(path), "bytes": path.stat().st_size,
            "sha256": hashlib.sha256(path.read_bytes()).hexdigest()}


def run_exact(repo, root, env, target, test_file, name, ignored):
    """核对精确名称与计数，原样捕获 Cargo 进程的两个流。"""
    test_dir = root / name
    test_dir.mkdir()
    clang_log = test_dir / "clang.log"
    env = {**env, "XIAO_B3_LOG_TEST_ROOT": str(test_dir),
           "CC_PRINT_OPTIONS": "1", "CC_PRINT_OPTIONS_FILE": str(clang_log),
           "CARGO_TERM_COLOR": "never"}
    command = ["cargo", "test", "--locked", "--release", "--target", target, "-p", "xiao-driver",
               "--test", test_file, name, "--", "--exact", "--nocapture"]
    if ignored:
        command.append("--ignored")
    cwd = repo / "core/rust"
    print(f"{cwd} > {' '.join(command)}", flush=True)
    with (test_dir / "stdout.log").open("wb") as stdout, (test_dir / "stderr.log").open("wb") as stderr:
        result = subprocess.run(command, cwd=cwd, env=env, stdout=stdout, stderr=stderr, check=False)
    stdout = (test_dir / "stdout.log").read_bytes()
    stderr = (test_dir / "stderr.log").read_bytes()
    sys.stdout.buffer.write(stdout)
    sys.stdout.buffer.flush()
    sys.stderr.buffer.write(stderr)
    sys.stderr.buffer.flush()
    summary = re.findall(rb"^test result: [^\r\n]*", stdout, re.MULTILINE)
    passed = (result.returncode == 0 and f"test {name} ... ".encode() in stdout
              and len(summary) == 1 and summary[0].startswith(
                  b"test result: ok. 1 passed; 0 failed; 0 ignored;"))
    write_json(test_dir / "command.json", {
        "argv": command, "cwd": str(cwd), "exit": result.returncode, "exact_pass": passed,
        "environment": {key: env[key] for key in ("XIAO_TARGET_TRIPLE", "XIAO_B3_LOG_TEST_ROOT",
                        "CC_PRINT_OPTIONS", "CC_PRINT_OPTIONS_FILE")},
        "stdout": identity(test_dir / "stdout.log"), "stderr": identity(test_dir / "stderr.log"),
    })
    if not passed:
        raise SystemExit(f"精确入口须通过 1 项，失败或忽略 0 项：{name}")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output-dir", type=Path, required=True)
    parser.add_argument("--target")
    parser.add_argument("--capabilities-only", action="store_true")
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True)
    repo = Path(__file__).resolve().parents[2]
    env = {key: value for key, value in os.environ.items() if not key.startswith("RUST_BIGDECIMAL_")}
    target = env["XIAO_TARGET_TRIPLE"]
    if args.target is not None and args.target != target:
        raise SystemExit(f"预期目标 {args.target}，实际目标 {target}")
    write_json(root / "identity.json", {
        "target": target,
        "host": platform.platform(),
        "rustc": subprocess.check_output(["rustc", "-vV"], cwd=repo, text=True).strip(),
        "cargo": subprocess.check_output(["cargo", "-V"], cwd=repo, text=True).strip(),
        "tools": {key: identity(env[key]) for key in ("XIAO_CLANG", "XIAO_LLVM_AS", "XIAO_LLC")},
        "runtime": {
            "release": {**identity(env["XIAO_RUNTIME_LIBRARY"]), "features": []},
            "fixed": {**identity(env["XIAO_FIXED_RUNTIME_LIBRARY"]), "features": ["test-failpoints"]},
        },
        "ci": {key: env[key] for key in ("GITHUB_SHA", "GITHUB_WORKFLOW_SHA", "GITHUB_RUN_ID",
               "GITHUB_RUN_ATTEMPT", "GITHUB_JOB", "RUNNER_OS", "RUNNER_ARCH") if key in env},
    })
    if not args.capabilities_only:
        run_exact(repo, root, env, target, "20o_b3_log_tutorial", "log_tutorial_matches_vm_golden", False)
        run_exact(repo, root, env, target, "20o_b3_log_tutorial", "log_tutorial_matches_native_golden", True)
    run_exact(repo, root, env, target, "20o_b3_log_native", "log_native_enforces_each_bit_and_releases_inputs", True)


if __name__ == "__main__":
    main()
