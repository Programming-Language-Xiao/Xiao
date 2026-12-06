"""串行执行 B7 证据构建、冻结运行控制用例与 Linux fork 用例。"""

import argparse
import json
import os
from pathlib import Path
import re
import subprocess

REPO = Path(__file__).resolve().parents[2]


def run(name, argv, output_dir, exact_test=None):
    log = output_dir / f"{name}.log"
    env = {**os.environ, "CARGO_TERM_COLOR": "never"}
    result = subprocess.run(argv, cwd=REPO, text=True, capture_output=True, env=env)
    log.write_text(result.stdout + result.stderr, encoding="utf-8")
    entry = {"name": name, "argv": argv, "exit": result.returncode, "log": log.name}
    if exact_test is not None:
        entry["exact_test_passed"] = (
            f"test {exact_test} ... " in result.stdout
            and re.search(r"^test result: ok\. 1 passed; 0 failed; 0 ignored; 0 measured;",
                          result.stdout, re.MULTILINE) is not None
        )
    return entry


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True,
                        choices=("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu",
                                 "aarch64-apple-darwin"))
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    rustc = subprocess.run(["rustc", "-vV"], cwd=REPO, text=True,
                           capture_output=True, check=True).stdout.splitlines()
    if f"host: {args.target}" not in rustc:
        parser.error(f"目标 {args.target} 与当前 Rust 宿主不符（{', '.join(rustc)}）")
    root = args.output_dir.resolve()
    root.mkdir(parents=True, exist_ok=True)
    base = ["cargo", "test", "--locked", "--manifest-path", "core/rust/Cargo.toml"]
    cargo = base + ["-p", "xiao-runtime"]
    entries = [run("tls-evidence",
                   cargo + ["--lib", "--features", "b7-evidence", "tls::tests::evidence",
                            "--", "--test-threads=1"],
                   root)]
    for name, test in (("run-control-tls", "tls::tests::frozen_contract"),
                       ("run-control-csprng", "csprng::tests::frozen_contract")):
        entries.append(run(name, cargo + ["--lib", test, "--", "--exact", "--nocapture"],
                           root, exact_test=test))
    driver = base + ["-p", "xiao-driver", "--lib", "--features", "b7-evidence"]
    for name, test in (("driver-root-control-matrix", "driver_root_control_matrix"),
                       ("csprng-entropy-wait", "csprng_root_cancel_during_entropy_wait")):
        test = f"run::b7_evidence::supported::{test}"
        entries.append(run(name,
                           driver + [test, "--", "--exact", "--nocapture", "--test-threads=1"],
                           root, exact_test=test))
    if args.target.endswith("linux-gnu"):
        entries.append(run("linux-fork",
                           cargo + ["--test", "b7_linux_fork"], root))
    (root / "evidence.json").write_text(json.dumps({
        "target": args.target,
        "rustc": rustc,
        "env": {key: os.environ[key] for key in ("GITHUB_SHA", "GITHUB_RUN_ID",
                "GITHUB_RUN_ATTEMPT") if key in os.environ},
        "entries": entries,
    }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return int(any(entry["exit"] != 0 or not entry.get("exact_test_passed", True)
                   for entry in entries))


if __name__ == "__main__":
    raise SystemExit(main())
