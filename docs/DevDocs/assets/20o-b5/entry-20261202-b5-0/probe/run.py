"""Replay the isolated Rust probe and record raw stdout, stderr and exit codes."""

import argparse
import os
import platform
import shlex
import shutil
import subprocess
import tempfile
from pathlib import Path


def record(log, argv, *, cwd, env):
    command = subprocess.list2cmdline(argv) if os.name == "nt" else shlex.join(argv)
    result = subprocess.run(argv, cwd=cwd, env=env, capture_output=True, check=False)
    log.write(f"$ {command}\n[stdout]\n".encode())
    log.write(result.stdout)
    if result.stdout and not result.stdout.endswith(b"\n"):
        log.write(b"\n")
    log.write(b"[stderr]\n")
    log.write(result.stderr)
    if result.stderr and not result.stderr.endswith(b"\n"):
        log.write(b"\n")
    log.write(f"[exit {result.returncode}]\n".encode())
    log.flush()
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("target")
    parser.add_argument("log", type=Path)
    parser.add_argument("--check-only", action="store_true")
    parser.add_argument("--sysroot", type=Path)
    parser.add_argument("--offline", action="store_true")
    options = parser.parse_args()
    if options.sysroot and not options.check_only:
        parser.error("--sysroot requires --check-only")
    source = Path(__file__).resolve().parent

    with tempfile.TemporaryDirectory(prefix="xiao-b5-0-") as directory:
        root = Path(directory)
        for name in ("Cargo.toml", "Cargo.lock"):
            shutil.copyfile(source / name, root / name)
        shutil.copytree(source / "src", root / "src")
        env = os.environ.copy()
        for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER"):
            env.pop(name, None)
        env["CARGO_TARGET_DIR"] = str(root / "target")
        env["CARGO_TERM_COLOR"] = "never"
        target_var = "CARGO_TARGET_" + options.target.upper().replace("-", "_") + "_RUSTFLAGS"
        env.pop(target_var, None)
        if options.sysroot:
            env[target_var] = f"--sysroot={options.sysroot.resolve()}"
        common = ["--locked", "--target", options.target]
        if options.offline:
            common.append("--offline")
        with options.log.open("wb") as log:
            log.write(f"system={platform.system()} release={platform.release()} machine={platform.machine()}\n".encode())
            log.write(f"cwd={root}\nCARGO_TARGET_DIR={env['CARGO_TARGET_DIR']}\n".encode())
            if options.sysroot:
                log.write(f"{target_var}={env[target_var]}\n".encode())
            settings = ("RUST_BIGDECIMAL_DEFAULT_PRECISION", "RUST_BIGDECIMAL_DEFAULT_ROUNDING_MODE")
            for name in settings:
                log.write(f"{name}={env.get(name, '<unset>')}\n".encode())
            commands = [
                ["rustc", "+1.96.0", "-vV"],
                ["cargo", "+1.96.0", "-V"],
                ["cargo", "+1.96.0", "tree", *common, "-e", "features"],
            ]
            for extra in ([], ["--features", "generic-libm"]):
                mode = "check" if options.check_only else "run"
                commands.append(["cargo", "+1.96.0", mode, *common, "--release", *extra])
            results = [record(log, argv, cwd=root, env=env).returncode for argv in commands]
    return next((code for code in results if code), 0)


if __name__ == "__main__":
    raise SystemExit(main())
