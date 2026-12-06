"""在独立目录中复跑原样宿主库探针并保存命令和输出。"""

import argparse
import json
import os
from pathlib import Path
import platform
import shlex
import shutil
import subprocess
import tempfile


def run_probe(args, work, log):
    source = Path(__file__).resolve().parent
    for name in ("Cargo.toml", "Cargo.lock"):
        shutil.copyfile(source / name, work / name)
    shutil.copytree(source / "src", work / "src")
    env = dict(os.environ, CARGO_HOME=str(work / "cache"), CARGO_TARGET_DIR=str(work / "target"))
    env["CARGO_TERM_COLOR"] = "never"
    if args.vendor is not None:
        cache = work / "cache"
        cache.mkdir()
        quoted = json.dumps(args.vendor.resolve().as_posix())
        (cache / "config.toml").write_text(
            f'[source.crates-io]\nreplace-with = "probe-vendor"\n[source.probe-vendor]\ndirectory = {quoted}\n',
            encoding="utf-8",
        )
    if args.sysroot is not None:
        env[f"CARGO_TARGET_{args.target.upper().replace('-', '_')}_RUSTFLAGS"] = f"--sysroot={args.sysroot}"

    def invoke(*command, show_stdout=True):
        prompt = subprocess.list2cmdline(command) if os.name == "nt" else shlex.join(command)
        log.write(f"$ {prompt}\n".encode())
        log.flush()
        result = subprocess.run(command, cwd=work, env=env, capture_output=True)
        if show_stdout or result.returncode:
            log.write(b"[stdout]\n" + result.stdout)
        log.write(b"[stderr]\n" + result.stderr + f"[exit {result.returncode}]\n".encode())
        log.flush()
        if result.returncode:
            raise SystemExit(result.returncode)
        return result.stdout

    log.write(f"system={platform.system()} release={platform.release()} machine={platform.machine()}\n".encode())
    log.write(f"cwd={work}\nCARGO_HOME={env['CARGO_HOME']}\nCARGO_TARGET_DIR={env['CARGO_TARGET_DIR']}\n".encode())
    if args.vendor is not None:
        log.write(f"vendor={args.vendor.resolve()}\n".encode())
    if args.sysroot is not None:
        log.write(f"target_sysroot={args.sysroot}\n".encode())
    invoke("rustc", "+1.96.0", "-vV")
    cargo = ("cargo", "+1.96.0")
    invoke(*cargo, "--version")
    invoke(*cargo, "tree", "--locked", "--target", args.target, "-e", "features", "--features", "lossless")
    operation = "check" if args.check_only else "run"
    for flags in ((), ("--features", "lossless")):
        invoke(*cargo, operation, "--locked", "--release", "--target", args.target, *flags)
    if args.metadata is not None:
        raw = invoke(*cargo, "metadata", "--locked", "--format-version", "1", "--all-features", show_stdout=False)
        packages = json.loads(raw)["packages"]
        args.metadata.write_text(json.dumps([
            {key: package[key] for key in ("name", "version", "license", "source", "rust_version")}
            for package in packages
        ], indent=2) + "\n", encoding="utf-8", newline="\n")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target")
    parser.add_argument("log", type=Path)
    parser.add_argument("--check-only", action="store_true")
    parser.add_argument("--sysroot", type=Path)
    parser.add_argument("--vendor", type=Path)
    parser.add_argument("--metadata", type=Path)
    args = parser.parse_args()
    with tempfile.TemporaryDirectory(prefix="xiao-b4-0-") as work, args.log.open("wb") as log:
        run_probe(args, Path(work), log)


if __name__ == "__main__":
    main()
