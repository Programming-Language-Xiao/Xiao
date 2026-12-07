"""以固定锁构建独立候选探针，保存每条命令及对应原件。"""
import argparse
import hashlib
import json
import os
import platform
import subprocess
import sys
from pathlib import Path


def sha(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def capture(label, argv, env, directory):
    result = subprocess.run(argv, env=env, cwd=directory, capture_output=True, check=False)
    for suffix, payload in [("stdout", result.stdout), ("stderr", result.stderr)]:
        (directory / f"{label}.{suffix}.log").write_bytes(payload)
    return {"name": label, "argv": argv, "exit": result.returncode}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", choices=["hyper", "actix-http"])
    parser.add_argument("target", choices=[
        "x86_64-pc-windows-msvc", "x86_64-unknown-linux-gnu", "aarch64-apple-darwin"
    ])
    parser.add_argument("scratch", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--cross", action="store_true")
    parser.add_argument("--offline", action="store_true")
    args = parser.parse_args()

    probe = Path(__file__).resolve().parent / args.candidate
    scratch = args.scratch.resolve()
    out = args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    target_dir = scratch / "target"
    env = dict(os.environ)
    for key in list(env):
        if key.startswith("CARGO_TARGET_") and key.endswith("_LINKER") and args.cross:
            continue
        if key in {"RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS"} and args.cross:
            continue
        if key.startswith(("CARGO_TARGET_", "CARGO_BUILD_")) or key in {
            "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"
        }:
            del env[key]
    env.update(
        CARGO_HOME=str(scratch / "cargo"),
        CARGO_TARGET_DIR=str(target_dir),
        CARGO_TERM_COLOR="never",
    )
    if args.offline:
        env["CARGO_NET_OFFLINE"] = "true"

    pinned = ["--manifest-path", str(probe / "Cargo.toml"), "--locked"]
    cargo = ["cargo", "+1.96.0"]
    receipt = {
        "candidate": args.candidate,
        "target": args.target,
        "mode": "cross-link" if args.cross else "native",
        "host": platform.platform(),
        "inputs": {name: sha(probe / name) for name in ["Cargo.toml", "Cargo.lock", "src/main.rs"]},
        "environment": {
            key: env[key] for key in sorted(env)
            if key in {"CARGO_HOME", "CARGO_TARGET_DIR", "CARGO_NET_OFFLINE",
                       "RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "SDKROOT", "MACOSX_DEPLOYMENT_TARGET"}
            or (key.startswith("CARGO_TARGET_") and key.endswith("_LINKER"))
        },
        "tools": {},
        "commands": [],
    }

    def run(label, argv):
        command = capture(label, argv, env, out)
        receipt["commands"].append(command)
        return command["exit"]

    for tool in ("cargo", "rustc"):
        run(f"{tool}-version", [tool, "+1.96.0", "-Vv"])
        if run(f"{tool}-path", ["rustup", "which", "--toolchain", "1.96.0", tool]) == 0:
            path = Path((out / f"{tool}-path.stdout.log").read_text(encoding="utf-8").strip())
            receipt["tools"][tool] = {"path": str(path), "sha256": sha(path)}

    if args.cross:
        sdk = Path(env["SDKROOT"])
        receipt["sdk"] = {
            name: sha(sdk / name) for name in ["SDKSettings.json", "usr/lib/libSystem.tbd"]
        }
        run("clang-version", ["clang", "--version"])
        run("ld64-version", ["ld64.lld", "--version"])

    run("metadata", cargo + ["metadata", *pinned, "--format-version", "1", "--filter-platform", args.target])
    run("features", cargo + ["tree", *pinned, "--target", args.target, "-e", "normal,build,features"])
    result = run("build", cargo + ["build", *pinned, "--release", "--target", args.target])
    if result == 0:
        extension = ".exe" if args.target.endswith("-msvc") else ""
        binary = target_dir / args.target / "release" / f"b8-probe-{args.candidate}{extension}"
        with binary.open("rb") as stream:
            header = stream.read(4).hex()
        receipt["binary"] = {"sha256": sha(binary), "bytes": binary.stat().st_size, "magic": header}
        if not args.cross:
            run("smoke", [str(binary)])
        else:
            run("file", ["file", str(binary)])
    receipt["lock_after"] = sha(probe / "Cargo.lock")
    (out / "run.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{args.candidate} {args.target} {receipt['mode']} build={result} {out}")
    return int(
        receipt["inputs"]["Cargo.lock"] != receipt["lock_after"]
        or any(command["exit"] != 0 for command in receipt["commands"])
    )


if __name__ == "__main__":
    sys.exit(main())
