"""Run isolated dependency-only probes and retain each command's raw streams."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess
import sys

HERE = Path(__file__).resolve().parent
TARGETS = ("x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin")
PROFILES = ("selected", "rustcrypto", "openssl")


def record(command, output, env):
    stdout = output.with_suffix(".stdout")
    stderr = output.with_suffix(".stderr")
    with stdout.open("wb") as out, stderr.open("wb") as err:
        try:
            code = subprocess.run(command, env=env, stdout=out, stderr=err, timeout=900).returncode
        except subprocess.TimeoutExpired:
            code = 124
    row = {
        "command": command, "exit": code, "streams": {
            path.suffix[1:]: {"bytes": len(data), "sha256": hashlib.sha256(data).hexdigest()}
            for path in (stdout, stderr) if (data := path.read_bytes()) is not None
        },
    }
    output.with_suffix(".json").write_text(json.dumps(row, indent=2) + "\n", encoding="utf-8", newline="\n")
    print(f"{output.name} exit={code}", flush=True)
    if code:
        print(stderr.read_text(encoding="utf-8", errors="replace")[-4500:], file=sys.stderr)
    return code


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("profile", choices=PROFILES)
    parser.add_argument("target", choices=TARGETS)
    parser.add_argument("output", type=Path, help="new raw receipt directory")
    parser.add_argument("--cargo-home", required=True, type=Path)
    parser.add_argument("--target-dir", required=True, type=Path)
    parser.add_argument("--mode", choices=("resolve", "metadata", "check", "cross", "native"), default="native")
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()

    args.output.mkdir(parents=True)
    env = dict(os.environ, CARGO_HOME=str(args.cargo_home.resolve()),
               CARGO_TARGET_DIR=str(args.target_dir.resolve()), CARGO_TERM_COLOR="never",
               CARGO_NET_RETRY="2")
    manifest = str(HERE / args.profile / "Cargo.toml")
    cargo = ["cargo", "+1.96.0"]
    common = ["--locked", "--manifest-path", manifest]
    if args.offline:
        common.append("--offline")
    if args.mode == "resolve":
        command = cargo + ["generate-lockfile", "--manifest-path", manifest]
        if args.offline:
            command.append("--offline")
        return record(command, args.output / "resolve", env)

    commands = [
        ("toolchain", ["rustc", "+1.96.0", "-vV"]),
        ("metadata", cargo + ["metadata", "--format-version=1", "--filter-platform", args.target] + common),
        ("tree", cargo + ["tree", "--target", args.target, "-e", "normal,build,features"] + common),
    ]
    target = ["--target", args.target, "--release"] + common
    if args.mode == "native":
        commands.append(("run", cargo + ["run"] + target))
    if args.mode == "check":
        commands.append(("check", cargo + ["check"] + target))
    if args.mode == "cross":
        commands.append(("build", cargo + ["build"] + target))
    for name, command in commands:
        code = record(command, args.output / name, env)
        if code:
            return code
    return 0


if __name__ == "__main__":
    sys.exit(main())
