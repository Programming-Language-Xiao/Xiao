"""Archive pinned compiler sources and build a fixture-root Windows x64 core."""

import argparse
import json
import os
from pathlib import Path, PureWindowsPath
import platform
import subprocess
import sys
import tarfile
import time
from uuid import uuid4

sys.dont_write_bytecode = True

from probe import (  # noqa: E402  (imported after disabling bytecode writes)
    ARCHIVE_GIT_CONFIG,
    ARCHIVE_PATHS,
    CARGO_ARGS,
    HEAD,
    LLVM,
    MANIFEST,
    OUTPUT_NAME,
    REPO,
    RUNTIME,
    RUNTIME_SHA,
    SOURCE,
    TOOLCHAIN,
    candidate_manifest_bytes,
    check_checkout,
    exe_machine,
    file_sha,
    git,
    lf,
    materials_sha256,
    remove_tree,
    run_path,
    snapshot_receipt,
    write_json,
)

VCVARS = Path("D:/Program Files/Microsoft Visual Studio/18/Community/VC/Auxiliary/Build/vcvars64.bat")


def build_script(run):
    run = PureWindowsPath(run)
    llvm_bin = PureWindowsPath(LLVM.as_posix()) / "bin"
    vcvars = PureWindowsPath(VCVARS.as_posix())
    lines = [
        "@echo off",
        "setlocal",
        f"echo source_head {HEAD}",
        f'set "TEMP={run / "tmp"}"',
        f'set "TMP={run / "tmp"}"',
        f'set "PATH={llvm_bin};%PATH%"',
        f'set "CARGO_TARGET_DIR={run / "target"}"',
        'set "CARGO_PROFILE_DEV_OPT_LEVEL=1"',
        'set "CARGO_BUILD_JOBS=2"',
        f'call "{vcvars}"',
        "if errorlevel 1 exit /b 1",
        f'cd /d "{run / "source"}"',
        "if errorlevel 1 exit /b 1",
        "where link.exe",
        "where cl.exe",
        "echo VCToolsVersion=%VCToolsVersion%",
        "echo WindowsSDKVersion=%WindowsSDKVersion%",
        "echo Cargo target: %CARGO_TARGET_DIR%",
        "llvm-config --version",
        "if errorlevel 1 exit /b 1",
        "clang --version",
        "if errorlevel 1 exit /b 1",
        f"rustc +{TOOLCHAIN} -Vv",
        "if errorlevel 1 exit /b 1",
        " ".join(CARGO_ARGS),
        'set "BUILD_EXIT=%ERRORLEVEL%"',
        "echo cargo_exit %BUILD_EXIT%",
        "exit /b %BUILD_EXIT%",
    ]
    return ("\r\n".join(lines) + "\r\n").encode("ascii")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, default=Path(f"D:/Temp/xiao-r8-win-inventory-{uuid4().hex[:8]}"))
    args = parser.parse_args()
    if not __debug__:
        raise SystemExit("prepare.py requires Python without optimization")
    assert os.name == "nt" and platform.machine().upper() == "AMD64", platform.machine()
    run = run_path(args.run_dir)
    repo = REPO
    check_checkout(repo)
    assert file_sha(RUNTIME) == RUNTIME_SHA, RUNTIME
    assert VCVARS.is_file() and (LLVM / "bin/llvm-config.exe").is_file()
    # Validate fixed inputs before spending time on a build.
    manifest_bytes = git(repo, "show", f"{HEAD}:{MANIFEST}")
    assert lf((repo / MANIFEST).read_bytes()) == manifest_bytes, "repository manifest differs from HEAD"
    manifest = json.loads(manifest_bytes)
    materials_sha256(manifest)
    source = git(repo, "show", f"{HEAD}:{SOURCE}")
    assert (repo / SOURCE).read_bytes() == source, "source file differs from HEAD"

    run.mkdir(exist_ok=False)
    prepared = False
    try:
        build = prepare(repo, run)
        prepared = build["exit"] == 0
    finally:
        if not prepared:
            remove_tree(run)
    print(build, flush=True)
    raise SystemExit(build["exit"])


def prepare(repo, run):
    print(run.as_posix(), flush=True)
    (run / "fixture").mkdir()
    (run / "tmp").mkdir()

    archive_path = run / "source.tar"
    archive_bytes = git(repo, *ARCHIVE_GIT_CONFIG, "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS)
    archive_path.write_bytes(archive_bytes)
    with tarfile.open(archive_path) as archive:
        archive.extractall(run / "source", filter="data")

    candidate = run / "source" / MANIFEST
    candidate.write_bytes(candidate_manifest_bytes(candidate.read_bytes(), (run / "fixture").as_posix()))
    snapshot_receipt(repo, run, candidate)

    command_file = run / "build.cmd"
    command_file.write_bytes(lf(build_script(run)))
    target_reused = (run / "target").exists()
    argv = [os.environ["COMSPEC"], "/d", "/c", str(command_file)]
    started = time.monotonic()
    with (run / "windows-core-build.raw.log").open("wb") as log:
        result = subprocess.run(argv, cwd=run / "source", stdout=log, stderr=subprocess.STDOUT, timeout=1800)
    elapsed = round(time.monotonic() - started, 3)
    core = run / "target/debug/xiao-core.exe"
    build = {
        "exit": result.returncode,
        "elapsed_seconds": elapsed,
        "target_reused_from_incomplete_attempt": target_reused,
        "cargo_profile_dev_opt_level": 1,
        "cargo_build_jobs": 2,
        "command": argv,
        "argv": CARGO_ARGS,
        "cwd": (run / "source").as_posix(),
        "target_dir": (run / "target").as_posix(),
        "target_mode": "isolated",
        "log": "windows-core-build.log",
        "output_name": OUTPUT_NAME,
    }
    if result.returncode == 0:
        assert core.is_file(), core
        data = core.read_bytes()
        build["core_sha256"] = file_sha(core)
        build["core_machine"] = exe_machine(data)
        build["core_bytes"] = len(data)
    write_json(run / "build-result.json", build)
    return build


if __name__ == "__main__":
    main()
