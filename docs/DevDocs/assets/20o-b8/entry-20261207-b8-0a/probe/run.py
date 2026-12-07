"""以锁定输入构建和运行 B8-0A 原生探针，保存原始输出。"""
import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess

PROBES = ("httparse", "hyper", "actix-http", "cares")


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cargo_home", type=Path)
    parser.add_argument("target_dir", type=Path)
    parser.add_argument("out", type=Path)
    parser.add_argument("--only", choices=PROBES, action="append")
    args = parser.parse_args()
    here, out = Path(__file__).resolve().parent, args.out.resolve()
    out.mkdir(parents=True, exist_ok=False)
    env = dict(os.environ, CARGO_HOME=str(args.cargo_home.resolve()), CARGO_TARGET_DIR=str(args.target_dir.resolve()),
               CARGO_NET_OFFLINE="true", CARGO_TERM_COLOR="never")
    receipt = {"commands": [], "probes": {}, "tools": {}}

    def run(label, argv, expected=0, timeout=600):
        result = subprocess.run(argv, cwd=here, env=env, capture_output=True, timeout=timeout)
        (out / f"{label}.stdout.log").write_bytes(result.stdout)
        (out / f"{label}.stderr.log").write_bytes(result.stderr)
        receipt["commands"].append({"name": label, "argv": argv, "exit": result.returncode, "expected": expected})
        if result.returncode != expected:
            raise RuntimeError(f"{label}: exit={result.returncode}, expected={expected}")
        return result.stdout.decode("utf-8", errors="replace").strip()

    try:
        host = None
        for tool in ("cargo", "rustc"):
            version = run(f"{tool}-version", [tool, "+1.96.0", "-Vv"])
            path = Path(run(f"{tool}-realpath", ["rustup", "which", "--toolchain", "1.96.0", tool]))
            receipt["tools"][tool] = {"sha256": digest(path), "path": str(path)}
            if tool == "rustc":
                host = next(line.removeprefix("host: ") for line in version.splitlines() if line.startswith("host: "))
        receipt["native_target"] = host
        for name in args.only or PROBES:
            probe = here / name
            lock = probe / "Cargo.lock"
            record = {"inputs": {relative: digest(probe / relative) for relative in ("Cargo.lock", "Cargo.toml", "src/main.rs")}}
            receipt["probes"][name] = record
            pinned = ["--locked", "--offline", "--manifest-path", str(probe / "Cargo.toml"), "--target", host]
            run(f"{name}-build", ["cargo", "+1.96.0", "build", "--release", *pinned])
            run(f"{name}-features", ["cargo", "+1.96.0", "tree", *pinned, "-e", "normal,build,features"])
            extension = ".exe" if host.endswith("-msvc") else ""
            binary = args.target_dir.resolve() / host / "release" / f"b8a-{name}{extension}"
            record["binary"] = {"sha256": digest(binary), "bytes": binary.stat().st_size, "magic": binary.read_bytes()[:4].hex()}
            run(f"{name}-smoke", [str(binary)], timeout=30)
            if name == "actix-http":
                run(f"{name}-without-runtime", [str(binary), "--without-runtime"], expected=101, timeout=30)
            if name == "cares":
                run(f"{name}-denied", [str(binary), "--denied-only"], timeout=30)
            assert digest(lock) == record["inputs"]["Cargo.lock"]
    finally:
        (out / "run.json").write_text(json.dumps(receipt, ensure_ascii=False, indent=2) + "\n", encoding="utf-8")
    print(f"{host}: {', '.join(receipt['probes'])}")


if __name__ == "__main__":
    main()
