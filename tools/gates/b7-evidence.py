"""串行执行 B7 feature 门控的 TLS 证据与 Linux fork 用例。"""

import argparse
import json
import os
from pathlib import Path
import subprocess

REPO = Path(__file__).resolve().parents[2]


def run(name, argv, output_dir):
    log = output_dir / f"{name}.log"
    result = subprocess.run(argv, cwd=REPO, text=True, capture_output=True)
    log.write_text(result.stdout + result.stderr, encoding="utf-8")
    return {"name": name, "argv": argv, "exit": result.returncode, "log": log.name}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--target", required=True,
                        choices=("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu",
                                 "aarch64-apple-darwin"))
    parser.add_argument("--output-dir", type=Path, required=True)
    args = parser.parse_args()
    root = args.output_dir.resolve()
    root.mkdir(parents=True, exist_ok=True)
    cargo = ["cargo", "test", "--locked", "--manifest-path", "core/rust/Cargo.toml",
             "-p", "xiao-runtime"]
    entries = [run("tls-evidence",
                   cargo + ["--lib", "--features", "b7-evidence", "tls::tests::evidence",
                            "--", "--test-threads=1"],
                   root)]
    for name, test in (("run-control-tls", "tls::tests::deadlines_and_fail_closed"),
                       ("run-control-csprng", "csprng::tests::frozen_contract")):
        entries.append(run(name, cargo + ["--lib", test, "--", "--exact", "--nocapture"], root))
    if args.target.endswith("linux-gnu"):
        entries.append(run("linux-fork",
                           cargo + ["--test", "b7_linux_fork"], root))
    (root / "evidence.json").write_text(json.dumps({
        "target": args.target,
        "env": {key: os.environ[key] for key in ("GITHUB_SHA", "GITHUB_RUN_ID",
                "GITHUB_RUN_ATTEMPT") if key in os.environ},
        "entries": entries,
    }, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    return int(any(entry["exit"] != 0 for entry in entries))


if __name__ == "__main__":
    raise SystemExit(main())
