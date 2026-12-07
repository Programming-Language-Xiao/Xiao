"""Run the two isolated native probes and retain evidence, including on failure."""

import argparse
from hashlib import sha256
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess


ENTRY = Path(__file__).resolve().parent
HOSTS = {
    ("Windows", "AMD64"): "x86_64-pc-windows-msvc",
    ("Linux", "x86_64"): "x86_64-unknown-linux-gnu",
    ("Darwin", "arm64"): "aarch64-apple-darwin",
}


def identity(path):
    return {"bytes": path.stat().st_size, "sha256": sha256(path.read_bytes()).hexdigest()}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--target-dir", type=Path, required=True)
    parser.add_argument("--fetch", action="store_true", help="fetch locked inputs before offline build")
    parser.add_argument("--trace-denied", action="store_true", help="Linux strace of an independent denied-only process")
    args = parser.parse_args()
    output = args.output.resolve()
    target_dir = args.target_dir.resolve()
    output.mkdir(parents=True)
    host = HOSTS.get((platform.system(), platform.machine()))
    receipt = {
        "platform": platform.platform(),
        "native_target": host,
        "mode": "native release",
        "network_scope": "in-memory HTTP fixtures and numeric loopback DNS/TCP",
        "ci": {name: os.environ[name] for name in (
            "GITHUB_SHA", "GITHUB_RUN_ID", "GITHUB_RUN_ATTEMPT", "GITHUB_JOB",
            "RUNNER_OS", "RUNNER_ARCH", "ImageOS", "ImageVersion",
        ) if name in os.environ},
        "sources": {path.relative_to(ENTRY).as_posix(): identity(path) for path in sorted([
            Path(__file__).resolve(), *ENTRY.glob("*/Cargo.toml"), *ENTRY.glob("*/Cargo.lock"), *ENTRY.glob("*/src/*.rs"),
        ])},
        "tools": {},
        "probes": {},
        "commands": {},
        "status": "failed",
    }
    env = os.environ.copy()
    env["CARGO_TARGET_DIR"] = str(target_dir)
    env["CARGO_TERM_COLOR"] = "never"

    def command(name, *argv, require=True):
        process = subprocess.run(argv, env=env, capture_output=True, timeout=300)
        log = output / f"{name}.log"
        def text(data):
            return data.decode("utf-8", errors="backslashreplace").replace("\r\n", "\n")
        stdout = text(process.stdout)
        log.write_text(stdout + text(process.stderr), encoding="utf-8", newline="\n")
        receipt["commands"][name] = {
            "argv": [str(arg).replace(str(ENTRY), "<entry>").replace(str(target_dir), "<target>") for arg in argv],
            "exit": process.returncode, "log": log.name, **identity(log),
        }
        print(f"{name} exit={process.returncode}", flush=True)
        if require and process.returncode:
            raise RuntimeError(f"{name} failed; see {log}")
        return stdout

    def tool(name, executable, *version):
        path = Path(shutil.which(executable) or executable).resolve(strict=True)
        command(f"tool-{name}", path, *version)
        receipt["tools"][name] = {"file": path.name, **identity(path)}

    try:
        assert host, f"unexpected native host {platform.system()} / {platform.machine()}"
        rustc_path = command("rustup-rustc", "rustup", "which", "rustc").strip()
        cargo_path = command("rustup-cargo", "rustup", "which", "cargo").strip()
        versions = command("rustc", "rustc", "-vV")
        assert f"host: {host}" in versions and "release: 1.96.0" in versions
        command("cargo", "cargo", "-V")
        receipt["tools"]["rustc"] = identity(Path(rustc_path))
        receipt["tools"]["cargo"] = identity(Path(cargo_path))
        tool("cmake", env.get("CMAKE", "cmake"), "--version")
        if host.endswith("msvc"):
            tool("ninja", "ninja", "--version")
            tool("compiler", "cl", "/?")
        else:
            command("uname", "uname", "-smr")
            tool("compiler", "cc", "--version")
        if host.endswith("darwin"):
            command("xcode", "xcodebuild", "-version")
            command("sdk", "xcrun", "--show-sdk-version")
            command("os", "sw_vers")

        suffix = ".exe" if host.endswith("msvc") else ""
        for probe in ("frame", "dns"):
            manifest = ENTRY / probe / "Cargo.toml"
            if args.fetch:
                command(f"{probe}-fetch", "cargo", "fetch", "--locked", "--target", host, "--manifest-path", manifest)
            command(
                f"{probe}-features", "cargo", "tree", "--locked", "--offline", "--target", host,
                "--manifest-path", manifest, "-e", "features",
            )
            command(
                f"{probe}-build", "cargo", "build", "--release", "--locked", "--offline", "--target", host,
                "--manifest-path", manifest,
            )
            binary = target_dir / host / "release" / f"b8b-{probe}{suffix}"
            receipt["probes"][probe] = {"binary": identity(binary), "lock": identity(manifest.with_name("Cargo.lock"))}
            if host.endswith("msvc"):
                links = command(f"{probe}-imports", "dumpbin", "/DEPENDENTS", binary)
                command(f"{probe}-format", "dumpbin", "/HEADERS", binary)
            elif host.endswith("darwin"):
                links = command(f"{probe}-imports", "otool", "-L", binary)
                command(f"{probe}-format", "file", binary)
            else:
                links = command(f"{probe}-imports", "readelf", "-d", binary)
                command(f"{probe}-format", "file", binary)
            assert not re.search(r"(?:lib)?c[-_]?ares(?:[.-]\d+)*\.(dll|so|dylib)", links, re.I), links
            if probe == "dns":
                build = target_dir / host / "release" / "build"
                archives = sorted(
                    path for path in build.glob("c-ares-sys-*/out/lib*/*")
                    if path.name in ("libcares.a", "cares.lib", "libcares.lib")
                )
                assert len(archives) == 1, archives
                receipt["probes"][probe]["static_archive"] = {"name": archives[0].name, **identity(archives[0])}
                if host.endswith("msvc"):
                    command("dns-static-symbols", "dumpbin", "/LINKERMEMBER:1", archives[0])
                else:
                    command("dns-static-symbols", "nm", "-g", binary)
                symbols = (output / "dns-static-symbols.log").read_text(encoding="utf-8")
                assert "ares_cancel" in symbols and "ares_process_fds" in symbols
                denied = command("dns-denied", binary, "--denied-only")
                assert "dns-denied=ok" in denied
                if args.trace_denied:
                    assert platform.system() == "Linux"
                    command(
                        "dns-denied-syscalls", "strace", "-f", "-qq", "-e", "trace=%network,clone,clone3",
                        binary, "--denied-only",
                    )
                    traced = (output / "dns-denied-syscalls.log").read_text(encoding="utf-8")
                    assert not re.search(r"\b\w+\(", traced), traced
            smoke = command(f"{probe}-smoke", binary)
            assert f"{probe}-smoke=ok" in smoke
        receipt["status"] = "passed"
    finally:
        (output / "run.json").write_text(json.dumps(receipt, indent=2) + "\n", encoding="utf-8", newline="\n")


if __name__ == "__main__":
    main()
