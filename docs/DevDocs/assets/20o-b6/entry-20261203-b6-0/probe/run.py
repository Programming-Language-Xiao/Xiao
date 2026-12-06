"""Build each probe profile in its own temporary target directory."""

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import subprocess
import tempfile

RUST = "1.96.0"
PROFILES = {
    "baseline": ["--no-default-features"],
    "selected": [],
    "high-level": ["--no-default-features", "--features", "high-level"],
}


def run(arguments, cwd, log, environment=None):
    print("$ " + json.dumps([str(arg) for arg in arguments], ensure_ascii=False), file=log, flush=True)
    result = subprocess.run(arguments, cwd=cwd, env=environment, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    log.write(result.stdout.decode("utf-8", errors="backslashreplace").replace("\r\n", "\n"))
    print(f"[exit {result.returncode}]", file=log, flush=True)
    result.check_returncode()


def fingerprint(path, log):
    data = path.read_bytes()
    print(f"B|{path.name}|{len(data)}|{hashlib.sha256(data).hexdigest()}", file=log)


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("target")
    parser.add_argument("log", type=Path)
    parser.add_argument("--offline", action="store_true")
    parser.add_argument("--sysroot", type=Path)
    parser.add_argument("--cross", action="store_true")
    args = parser.parse_args()
    source = Path(__file__).resolve().parent
    with args.log.open("x", encoding="utf-8", newline="\n") as log, tempfile.TemporaryDirectory(prefix="xiao-b6-0-") as tmp:
        task = Path(tmp)
        print(f"host={platform.system()} {platform.release()} {platform.machine()} target={args.target} task={task}", file=log)
        fingerprint(source / "Cargo.lock", log)
        for name in ["Cargo.toml", "Cargo.lock", "vectors.tsv"]:
            shutil.copy2(source / name, task / name)
        shutil.copytree(source / "src", task / "src")
        env = os.environ.copy()
        for name in ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER", "RUSTC_WORKSPACE_WRAPPER",
                     "CARGO_TARGET_DIR", "CARGO_BUILD_TARGET"):
            env.pop(name, None)
        env["CARGO_TERM_COLOR"] = "never"
        env["RUST_BACKTRACE"] = "1"
        if args.sysroot:
            env["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(["--sysroot", str(args.sysroot.resolve())])
            print(f"sysroot={args.sysroot.resolve()}", file=log)
        run(["rustc", f"+{RUST}", "-vV"], task, log, env)
        run(["cargo", f"+{RUST}", "-V"], task, log, env)
        if not args.cross:
            print(f"python={platform.python_version()}", file=log)
        common = ["--locked", "--target", args.target]
        if args.offline:
            common.append("--offline")
        for name, features in PROFILES.items():
            target_dir = task / name
            print(f"P|{name}", file=log, flush=True)
            run(["cargo", f"+{RUST}", "tree", *common, "-e", "features", *features], task, log, env)
            command = ["cargo", f"+{RUST}", "build", "--release", "--target-dir", target_dir, *common, *features]
            if args.cross:
                command.append("--lib")
            run(command, task, log, env)
            built = target_dir / args.target / "release"
            if args.cross:
                library = built / "libxiao_b6_host_probe.rlib"
                fingerprint(library, log)
                objects = target_dir / "objects"
                objects.mkdir()
                run(["llvm-ar", "x", library], objects, log, env)
                object_files = sorted(objects.glob("*.o"))
                assert object_files
                run(["file", *object_files], objects, log, env)
                for path in object_files:
                    # MH_MAGIC_64, CPU_TYPE_ARM64 and MH_OBJECT (relocatable object).
                    header = path.read_bytes()[:16]
                    assert header[:8] == bytes.fromhex("cffaedfe0c000001")
                    assert int.from_bytes(header[12:16], "little") == 1
                print(f"mach-o-arm64-object-count={len(object_files)}", file=log, flush=True)
            else:
                exe = built / ("xiao-b6-host-probe.exe" if os.name == "nt" else "xiao-b6-host-probe")
                fingerprint(exe, log)
                run([exe], task, log, env)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
