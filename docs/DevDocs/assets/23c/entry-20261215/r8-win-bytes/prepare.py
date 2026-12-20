"""Prepare one Windows x64 core from the pinned canonical-LF snapshot."""

import argparse
import importlib.util
import os
from pathlib import Path
import platform
import re
import subprocess
import sys
import tarfile
import time
from uuid import uuid4

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
REPO = HERE.parents[5]
HEAD = "6a03dfda744bb80205af922130cb3cdec94069c3"
BATCH = "23C-R8-WIN-BYTES"
RUN_NAME = r"xiao-r8-win-bytes-[0-9a-f]{8}"
BUILD_TIMEOUT_SECONDS = 2_400


def load_previous(batch, filename):
    path = HERE.parent / batch / filename
    relative = path.relative_to(REPO).as_posix()
    pinned = subprocess.check_output(["git", "-C", str(REPO), "show", f"{HEAD}:{relative}"], timeout=30)
    if path.read_bytes() != pinned:
        raise ValueError(f"trusted helper differs from the pinned Git blob: {relative}")
    spec = importlib.util.spec_from_file_location(f"{batch}.{path.stem}", path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


previous = load_previous("r8-win-roots", "prepare.py")
prior = previous.inventory_probe
require = prior.require
git = prior.git
sha = prior.sha
lf = prior.lf
unique_json = previous.unique_json
MANIFEST = prior.MANIFEST


def run_path(path):
    run = Path(path).resolve()
    require(run.parent == Path("D:/Temp").resolve() and re.fullmatch(RUN_NAME, run.name),
            f"expected D:/Temp/xiao-r8-win-bytes-<8hex>: {run}")
    return run


def check_input_commit(commit):
    require(re.fullmatch(r"[0-9a-f]{40}", commit) is not None, "expected full commit ID")
    require(git(REPO, "rev-parse", "--verify", f"{commit}^{{commit}}").decode().strip() == commit,
            "expected a Git commit object")
    git(REPO, "diff", "--quiet", "--no-ext-diff", HEAD, commit, "--", *prior.PRODUCTION_INPUTS)


def check_checkout():
    checkout = git(REPO, "rev-parse", "HEAD").decode().strip()
    check_input_commit(checkout)
    git(REPO, "diff", "--quiet", "--no-ext-diff", checkout, "--", *prior.PRODUCTION_INPUTS)
    for name in (MANIFEST, prior.SOURCE):
        require(lf((REPO / name).read_bytes()) == git(REPO, "show", f"{HEAD}:{name}"),
                f"worktree differs from canonical Git blob: {name}")
    return checkout


def archive_args():
    return [*prior.ARCHIVE_GIT_CONFIG, "archive", "--format=tar", HEAD, "--", *prior.ARCHIVE_PATHS]


def candidate_bytes(original, run):
    manifest = unique_json(original)
    require(len(manifest["link_directories"]) == 4, "expected four fixed search roots")
    fixture = f"{run}/fixture"
    data = prior.candidate_manifest_bytes(original, fixture)
    require(unique_json(data) == (manifest | {"link_directories": [fixture, *manifest["link_directories"]]}),
            "candidate changed fields besides link_directories")
    return data


def build_script(run, archive_sha, manifest_sha):
    original = previous.build_script(run, 5).decode("ascii")
    script = original.replace(f"echo source_head {previous.HEAD}\n", f"echo source_head {HEAD}\n", 1)
    script = script.replace("echo candidate_roots 5\n",
                            f"echo candidate_roots 5\necho snapshot_sha256 {archive_sha}\n"
                            f"echo candidate_manifest_sha256 {manifest_sha}\n", 1)
    return script.encode("ascii")


def core_path(run):
    return Path(run) / "target/debug/xiao-core.exe"


def check_build_elapsed(elapsed):
    require(type(elapsed) in (int, float) and 0 < elapsed <= BUILD_TIMEOUT_SECONDS,
            f"Cargo wall time must be positive and at most {BUILD_TIMEOUT_SECONDS} s: {elapsed!r}")


def prepare(run):
    checkout = check_checkout()
    require(checkout == HEAD, "prepare must run at the pinned checkout")
    require(prior.file_sha(prior.RUNTIME) == prior.RUNTIME_SHA, "fixed Runtime SHA-256 mismatch")
    require(previous.VCVARS.is_file() and (prior.LLVM / "bin/llvm-config.exe").is_file(),
            "fixed Windows toolchain missing")
    original = git(REPO, "show", f"{HEAD}:{MANIFEST}")
    prior.materials_sha256(unique_json(original))
    candidate = candidate_bytes(original, run.as_posix())

    run.mkdir(exist_ok=False)
    prepared = False
    try:
        print(run.as_posix(), flush=True)
        (run / "tmp").mkdir()
        (run / "fixture").mkdir()
        archive = run / "source.tar"
        raw = git(REPO, *archive_args())
        archive.write_bytes(raw)
        archive_sha = sha(raw)
        with tarfile.open(archive) as tar:
            tar.extractall(run / "source", filter="data")
        copied = run / "source" / MANIFEST
        require(copied.read_bytes() == original, "initial snapshot manifest differs from HEAD")
        copied.write_bytes(candidate)
        source_files = previous.check_snapshot(run, archive, candidate, original)
        command = run / "build.cmd"
        command.write_bytes(build_script(run.as_posix(), archive_sha, sha(candidate)))
        target = run / "target"
        require(not target.exists(), "isolated Cargo target existed before build")
        argv = [os.environ["COMSPEC"], "/d", "/c", str(command)]
        log_path = run / "core.raw.log"
        print(f"building one candidate ({source_files} snapshot files checked)", flush=True)
        started = time.monotonic()
        with log_path.open("wb") as log, subprocess.Popen(
            argv, cwd=run / "source", stdout=log, stderr=subprocess.STDOUT
        ) as process:
            try:
                remaining = BUILD_TIMEOUT_SECONDS - (time.monotonic() - started)
                exit_code = process.wait(timeout=max(0, remaining))
            finally:
                if process.poll() is None:
                    subprocess.run(["taskkill", "/T", "/F", "/PID", str(process.pid)],
                                   check=False, capture_output=True, timeout=15)
                    process.wait(timeout=15)
        elapsed_raw = time.monotonic() - started
        check_build_elapsed(elapsed_raw)
        elapsed = round(elapsed_raw, 3)
        require(exit_code == 0, f"Cargo exit {exit_code} after {elapsed} s")
        # Millisecond rounding can turn a very short positive duration into zero.
        check_build_elapsed(elapsed)
        core = core_path(run).read_bytes()
        require(prior.exe_machine(core) == 0x8664 and core.count(candidate) == 1,
                "candidate must be x86_64 PE with exactly one embedded candidate manifest")
        prior.write_json(run / "build.json", {
            "checkout_head": checkout, "archive_sha256": archive_sha,
            "snapshot_files_checked": source_files, "manifest_sha256": sha(candidate),
            "command": argv, "argv": prior.CARGO_ARGS, "cwd": (run / "source").as_posix(),
            "target_dir": target.as_posix(), "target_mode": "isolated", "reused_target": False,
            "cargo_profile_dev_opt_level": 1, "cargo_build_jobs": 2, "exit": exit_code,
            "elapsed_seconds": elapsed, "core_path": core_path(run).as_posix(), "core_sha256": sha(core),
            "core_bytes": len(core), "core_machine": 0x8664, "embedded_manifest_matches": True,
        })
        print(f"Cargo exit 0 in {elapsed} s", flush=True)
        prepared = True
    except BaseException:
        log_path = run / "core.raw.log"
        if log_path.is_file():
            sys.stderr.buffer.write(previous.decode_build_log(log_path.read_bytes())[-10000:])
            sys.stderr.flush()
        raise
    finally:
        if not prepared:
            prior.remove_tree(run_path(run))


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--run-dir", type=Path, default=Path(f"D:/Temp/xiao-r8-win-bytes-{uuid4().hex[:8]}"))
    args = parser.parse_args()
    require(__debug__, "prepare.py requires Python without optimization")
    require(os.name == "nt" and platform.machine().upper() == "AMD64", "Windows x64 required")
    prepare(run_path(args.run_dir))


if __name__ == "__main__":
    main()
