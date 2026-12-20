"""Build both Windows x64 search-root candidates from one pinned LF snapshot."""

import argparse
import importlib.util
import json
import os
from pathlib import Path, PureWindowsPath
import platform
import re
import shutil
import subprocess
import sys
import tarfile
import time
from uuid import uuid4

sys.dont_write_bytecode = True

HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
HEAD = "b844d8e0f9b5cd6e4601e0c20acc0813c02d4519"
INVENTORY_PATH = HERE.parent.joinpath("r8-win-inventory").relative_to(REPO).as_posix()
INVENTORY_PROBE = REPO / INVENTORY_PATH / "probe.py"


def load_inventory_probe():
    pinned = subprocess.check_output(
        ["git", "-C", str(REPO), "show", f"{HEAD}:{INVENTORY_PATH}/probe.py"],
        timeout=30,
    )
    if INVENTORY_PROBE.read_bytes() != pinned:
        raise ValueError("inventory probe differs from the pinned Git blob")
    spec = importlib.util.spec_from_file_location("win_inventory_probe", INVENTORY_PROBE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


inventory_probe = load_inventory_probe()
ARCHIVE_CONFIG = inventory_probe.ARCHIVE_GIT_CONFIG
ARCHIVE_PATHS = inventory_probe.ARCHIVE_PATHS
CARGO_ARGS = inventory_probe.CARGO_ARGS
MANIFEST = inventory_probe.MANIFEST
SOURCE = inventory_probe.SOURCE
TOOLCHAIN = inventory_probe.TOOLCHAIN
LLVM = inventory_probe.LLVM
RUNTIME = inventory_probe.RUNTIME
RUNTIME_SHA = inventory_probe.RUNTIME_SHA
git = inventory_probe.git
lf = inventory_probe.lf
sha = inventory_probe.sha
file_sha = inventory_probe.file_sha
require = inventory_probe.require
write_json = inventory_probe.write_json

BATCH = "23C-R8-WIN-ROOTS"
COUNTS = (64, 65)
FIXED_COUNT = 4
RUN_NAME = r"xiao-r8-win-roots-[0-9a-f]{8}"
VCVARS = Path("D:/Program Files/Microsoft Visual Studio/18/Community/VC/Auxiliary/Build/vcvars64.bat")


def unique_json(raw):
    def unique_object(pairs):
        obj = {}
        for key, value in pairs:
            require(key not in obj, f"duplicate JSON key: {key}")
            obj[key] = value
        return obj

    def invalid_constant(value):
        raise ValueError(f"invalid JSON constant: {value}")

    return json.loads(raw, object_pairs_hook=unique_object, parse_constant=invalid_constant)


def run_path(path):
    run = path.resolve()
    require(run.parent == Path("D:/Temp").resolve() and re.fullmatch(RUN_NAME, run.name),
            f"expected D:/Temp/xiao-r8-win-roots-<8hex>: {run}")
    return run


def fixture_paths(run, count):
    return [f"{run}/fixtures/roots-{count}/{index:02d}" for index in range(count - FIXED_COUNT)]


def core_path(run, count):
    return run / "cores" / f"roots-{count}" / "xiao-core.exe"


def check_checkout():
    checkout = inventory_probe.check_checkout(REPO)
    git(REPO, "diff", "--quiet", "--no-ext-diff", HEAD, checkout, "--", *inventory_probe.PRODUCTION_INPUTS)
    manifest = git(REPO, "show", f"{HEAD}:{MANIFEST}")
    require(lf((REPO / MANIFEST).read_bytes()) == manifest, "worktree manifest differs from pinned LF blob")
    require((REPO / SOURCE).read_bytes() == git(REPO, "show", f"{HEAD}:{SOURCE}"),
            "worktree fixture source differs from pinned blob")
    return checkout


def archive_args():
    return [*ARCHIVE_CONFIG, "archive", "--format=tar", HEAD, "--", *ARCHIVE_PATHS]


def candidate_bytes(original, fixtures):
    manifest = unique_json(original)
    roots = manifest["link_directories"]
    require(len(roots) == FIXED_COUNT and isinstance(roots[-1], str), "expected four fixed roots")
    last_line = b"    " + json.dumps(roots[-1]).encode("ascii")
    marker = last_line + b"\n  ]"
    require(b"\r" not in original and original.count(marker) == 1, "unexpected fixed manifest layout")
    insertion = b"".join(b",\n    " + json.dumps(root).encode("ascii") for root in fixtures)
    raw = original.replace(marker, last_line + insertion + b"\n  ]", 1)
    require(unique_json(raw) == (manifest | {"link_directories": roots + fixtures}),
            "candidate changed fields besides link_directories")
    return raw


def check_snapshot(run, archive, replacement, original):
    source = run / "source"
    expected = set()
    with tarfile.open(archive) as tar:
        for member in tar.getmembers():
            if member.isdir():
                require((source / member.name).is_dir(), f"missing snapshot directory: {member.name}")
                continue
            require(member.isfile() and member.name not in expected, f"invalid archive member: {member.name}")
            archived = tar.extractfile(member).read()
            if member.name == MANIFEST:
                require(archived == original, "archive manifest differs from Git blob")
                archived = replacement
            expected.add(member.name)
            require((source / member.name).read_bytes() == archived,
                    f"snapshot file differs: {member.name}")
    actual = {path.relative_to(source).as_posix() for path in source.rglob("*") if path.is_file()}
    require(MANIFEST in expected and actual == expected, "snapshot file set differs")
    return len(expected)


def build_script(run, count):
    run = PureWindowsPath(run)
    lines = [
        "@echo off",
        "setlocal",
        f"echo source_head {HEAD}",
        f"echo candidate_roots {count}",
        f'set "TEMP={run / "tmp"}"',
        f'set "TMP={run / "tmp"}"',
        f'set "PATH={PureWindowsPath(LLVM.as_posix()) / "bin"};%PATH%"',
        f'set "CARGO_TARGET_DIR={run / "target"}"',
        'set "CARGO_PROFILE_DEV_OPT_LEVEL=1"',
        'set "CARGO_BUILD_JOBS=2"',
        f'call "{PureWindowsPath(VCVARS.as_posix())}"',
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
    return ("\n".join(lines) + "\n").encode("ascii")


def decode_build_log(raw):
    try:
        text = raw.decode("utf-8")
    except UnicodeDecodeError:
        text = raw.decode("gbk", "replace")
    return lf(text.encode("utf-8"))


def build_candidate(run, count, candidate, source_files):
    command = run / f"build-{count}.cmd"
    command.write_bytes(build_script(run.as_posix(), count))
    target = run / "target"
    target_present = target.exists()
    require(target_present == (count == 65), f"unexpected isolated target state before roots-{count}")
    argv = [os.environ["COMSPEC"], "/d", "/c", str(command)]
    log_path = run / f"core-{count}.raw.log"
    started = time.monotonic()
    with log_path.open("wb") as log:
        result = subprocess.run(argv, cwd=run / "source", stdout=log, stderr=subprocess.STDOUT, timeout=2400)
    elapsed = round(time.monotonic() - started, 3)
    if result.returncode != 0:
        sys.stderr.buffer.write(decode_build_log(log_path.read_bytes())[-10000:])
        raise RuntimeError(f"roots-{count} Cargo exit {result.returncode} after {elapsed} s")

    output = core_path(run, count)
    output.parent.mkdir(parents=True)
    shutil.copyfile(target / "debug/xiao-core.exe", output)
    data = output.read_bytes()
    require(inventory_probe.exe_machine(data) == 0x8664, "candidate core is not Windows x64")
    require(data.count(candidate) == 1, f"roots-{count} core must contain exactly one copy of its manifest")
    return {
        "roots": count,
        "exit": result.returncode,
        "elapsed_seconds": elapsed,
        "command": argv,
        "argv": CARGO_ARGS,
        "cwd": (run / "source").as_posix(),
        "target_dir": target.as_posix(),
        "target_mode": "isolated",
        "reused_isolated_target": target_present,
        "cargo_profile_dev_opt_level": 1,
        "cargo_build_jobs": 2,
        "manifest": f"candidate-windows-{count}.json",
        "manifest_sha256": sha(candidate),
        "snapshot_files_checked": source_files,
        "core_path": output.as_posix(),
        "core_sha256": sha(data),
        "core_bytes": len(data),
        "core_machine": 0x8664,
        "embedded_manifest_matches": True,
        "build_command": f"build-command-{count}.txt",
        "log": f"windows-core-{count}-build.log",
    }


def prepare(run):
    checkout = check_checkout()
    require(file_sha(RUNTIME) == RUNTIME_SHA, "runtime SHA-256 mismatch")
    require(VCVARS.is_file() and (LLVM / "bin/llvm-config.exe").is_file(), "fixed Windows toolchain missing")
    original = git(REPO, "show", f"{HEAD}:{MANIFEST}")
    inventory_probe.materials_sha256(unique_json(original))

    run.mkdir(exist_ok=False)
    prepared = False
    try:
        print(run.as_posix(), flush=True)
        (run / "tmp").mkdir()
        archive = run / "source.tar"
        archive.write_bytes(git(REPO, *archive_args()))
        with tarfile.open(archive) as tar:
            tar.extractall(run / "source", filter="data")
        copied_manifest = run / "source" / MANIFEST
        require(copied_manifest.read_bytes() == original, "initial snapshot manifest mismatch")

        builds = []
        for count in COUNTS:
            fixtures = fixture_paths(run.as_posix(), count)
            for path in fixtures:
                Path(path).mkdir(parents=True)
            candidate = candidate_bytes(original, fixtures)
            copied_manifest.write_bytes(candidate)
            (run / f"candidate-windows-{count}.json").write_bytes(candidate)
            source_files = check_snapshot(run, archive, candidate, original)
            print(f"building roots-{count} ({source_files} snapshot files checked)", flush=True)
            build = build_candidate(run, count, candidate, source_files)
            builds.append(build)
            print(f"roots-{count} Cargo exit 0 in {build['elapsed_seconds']} s", flush=True)
        require(builds[0]["core_sha256"] != builds[1]["core_sha256"], "candidate cores must differ")
        write_json(run / "builds.json", {
            "checkout_head": checkout,
            "archive_sha256": file_sha(archive),
            "builds": builds,
        })
        prepared = True
    finally:
        if not prepared:
            inventory_probe.remove_tree(run_path(run))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, default=Path(f"D:/Temp/xiao-r8-win-roots-{uuid4().hex[:8]}"))
    args = parser.parse_args()
    require(__debug__, "prepare.py requires Python without optimization")
    require(os.name == "nt" and platform.machine().upper() == "AMD64", "Windows x64 required")
    prepare(run_path(args.run_dir))


if __name__ == "__main__":
    main()
