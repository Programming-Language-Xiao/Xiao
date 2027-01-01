"""Remove the isolated work tree and assemble the bounded R8 artifact."""

import argparse
import os
import shutil
import tempfile
from pathlib import Path

from r8_contract import (BATCH, DATA, FILE_LIMIT, HEAD, LOGS, STEPS, json_bytes, load, reject_keys,
                         require, require_lf, require_unoptimized, scan_log, sha_bytes, write)


def cleanup(root):
    work = root / "work"
    try:
        if work.exists():
            shutil.rmtree(work)
    finally:
        write(root / "receipt/cleanup.json", {"work": str(work), "removed": not work.exists()})


def collect(root, env):
    receipt = root / "receipt"
    outcomes = {step: env.get(f"{step.upper()}_OUTCOME") or "not_run" for step in STEPS}
    successful = all(outcome == "success" for outcome in outcomes.values())
    summary = receipt / "summary.json"
    legacy = False
    if successful:
        require(summary.is_file() and not summary.is_symlink() and not receipt.is_symlink()
                and summary.stat().st_size < FILE_LIMIT, "missing or oversized verified summary")
        legacy = "schema_version" not in load(summary)
    index, omitted, excerpts = {}, {}, {}
    with tempfile.TemporaryDirectory(prefix="r8-bundle-", dir=root) as temporary:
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
            index[name] = {"bytes": len(data), "sha256": sha_bytes(data)}

        for name in (*DATA, *LOGS, "verification.json"):
            path = receipt / name
            require(not path.is_symlink() and not path.parent.is_symlink(), f"{name}: symlink in receipt")
            if not path.is_file():
                continue
            size = path.stat().st_size
            if name in LOGS:
                data, entry, _ = scan_log(path, name, successful=successful, legacy=legacy)
                if entry is not None:
                    excerpts[name] = entry
            elif size >= FILE_LIMIT:
                omitted[name] = size
                continue
            else:
                data = path.read_bytes()
            stage(name, data)

        ci = {
            "batch": BATCH, "source_commit": HEAD, "sha": env.get("GITHUB_SHA"), "ref": env.get("GITHUB_REF"),
            "event": env.get("GITHUB_EVENT_NAME"), "repository": env.get("GITHUB_REPOSITORY"),
            "run_id": env.get("GITHUB_RUN_ID"), "run_attempt": env.get("GITHUB_RUN_ATTEMPT"),
            "runner": {"os": env.get("RUNNER_OS"), "arch": env.get("RUNNER_ARCH")},
            "outcomes": outcomes,
            "omitted_oversize": omitted, "log_excerpts": excerpts,
        }
        if successful:
            verification = load(receipt / "verification.json")
            require(verification["complete"] is True and verification.get("log_excerpts", {}) == excerpts,
                    "verified log excerpts differ from the files being archived")
        stage("ci.json", json_bytes(ci))
        write(staging / "index.json", index)
        staging.rename(root / "upload")


def main():
    require_unoptimized()
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("cleanup", "collect"))
    parser.add_argument("--root", type=Path, required=True)
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    runner_temp = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
    require(root.parent == runner_temp and root.name.startswith("23c-r8-macos-"), f"unsafe runner root: {root}")
    if args.phase == "cleanup":
        cleanup(root)
    else:
        collect(root, os.environ)


if __name__ == "__main__":
    main()
