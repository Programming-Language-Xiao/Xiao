"""Clean the isolated runner work and stage only the contract's artifact files."""

import argparse
import os
import shutil
import subprocess
import sys
import tempfile
from functools import cache
from pathlib import Path
from runpy import run_path

from roots_contract import (BATCH, DATA, FILE_LIMIT, HEAD, HERE, LOGS, STEPS, bounded, check_context, context,
                            fingerprint, isolated_work, json_bytes, load, receipt_file, reject_keys, require,
                            require_lf, require_unoptimized, runner_root, scan_log, semantic_name, sha_bytes, write)

OUTCOMES = {"success", "failure", "cancelled", "skipped", "not_run"}


def cleanup(root):
    work = isolated_work(root)
    try:
        if work.exists():
            fixtures = work / "roots"
            if fixtures.is_dir() and not fixtures.is_symlink() and not fixtures.is_junction():
                fixtures.chmod(0o700)
            shutil.rmtree(work)
    finally:
        write(root / "receipt/cleanup.json", {"work": str(work), "removed": not os.path.lexists(work)})


@cache
def receipt_verifier():
    return run_path(str(HERE / "verify-macos-roots.py"))["verify"]


def pack(root, repo, ci_context, outcomes, *, successful, pack_error=False):
    receipt = root / "receipt"
    index, raw_files, omitted, excerpts = {}, {}, {}, {}
    with tempfile.TemporaryDirectory(prefix="r8-roots-bundle-", dir=root) as temporary:
        staging = Path(temporary) / "upload"
        staging.mkdir()

        def stage(name, data):
            require(len(data) < FILE_LIMIT, f"{name}: archive file size")
            if successful or name.endswith(".json"):
                require_lf(data, name)
            reject_keys(data, name)
            target = staging / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            index[name] = fingerprint(data)

        result_files = ("verification.json", "verify.log")
        for name in (*DATA, *LOGS, *result_files):
            path = receipt / name
            if not successful and not os.path.lexists(path):
                continue
            entry = None
            try:
                if name in LOGS or name == "verify.log" or (not successful and name.endswith(".log")):
                    receipt_file(path)
                    data, entry, _ = scan_log(path, semantic_name(name), successful=successful)
                else:
                    data = bounded(path)
                stage(name, data)
            except (OSError, ValueError) as error:
                if successful:
                    raise
                omitted[name] = type(error).__name__
                continue
            if name not in result_files:
                raw_files[name] = fingerprint(data, entry)
            if entry is not None:
                excerpts[name] = entry

        if successful:
            verification = load(staging / "verification.json")
            require(verification["complete"] is True and verification["context"] == ci_context
                    and verification["raw_files"] == raw_files and verification["log_excerpts"] == excerpts
                    and load(staging / "verify.log") == verification, "verified contents differ from the files being archived")
            require(receipt_verifier()(staging, repo, ci_context, archived_excerpts=excerpts,
                                       artifact_files=index) == verification,
                    "staged receipt differs from verification result")
        ci = ci_context | {"batch": BATCH, "source_commit": HEAD, "outcomes": outcomes, "pack_error": pack_error,
                           "omitted": omitted, "log_excerpts": excerpts}
        stage("ci.json", json_bytes(ci))
        index_bytes = json_bytes(index)
        require(len(index_bytes) < FILE_LIMIT, "archive index size")
        (staging / "index.json").write_bytes(index_bytes)
        require(not os.path.lexists(root / "upload"), "upload directory already exists")
        staging.rename(root / "upload")


def collect(root, repo, env):
    outcomes = {step: env.get(f"{step.upper()}_OUTCOME") or "not_run" for step in STEPS}
    require(set(outcomes.values()) <= OUTCOMES, "CI step outcome")
    ci = context(env)
    if all(outcome == "success" for outcome in outcomes.values()):
        try:
            check_context(ci, repo)
            pack(root, repo, ci, outcomes, successful=True)
        except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError):
            pack(root, repo, ci, outcomes, successful=False, pack_error=True)
            raise
    else:
        pack(root, repo, ci, outcomes, successful=False)


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("cleanup", "collect"))
    parser.add_argument("--root", type=Path, required=True)
    parser.add_argument("--repo", type=Path)
    args = parser.parse_args()
    root = runner_root(args.root)
    if args.phase == "cleanup":
        cleanup(root)
    else:
        require(args.repo is not None, "--repo is required to collect")
        collect(root, args.repo.resolve(strict=True), os.environ)


if __name__ == "__main__":
    try:
        main()
    except (OSError, ValueError, TypeError, KeyError, subprocess.SubprocessError) as error:
        sys.exit(f"finalize: {error}")
