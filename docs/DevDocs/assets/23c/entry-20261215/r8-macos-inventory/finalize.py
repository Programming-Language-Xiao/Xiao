"""Remove the isolated work tree and assemble the bounded R8 artifact."""

import argparse
import os
import shutil
import tempfile
from pathlib import Path

from r8_contract import BATCH, DATA, FILE_LIMIT, HEAD, LOGS, STEPS, json_bytes, reject_keys, sha_bytes, write

LOG_LIMIT = 128 * 1024


def cleanup(root):
    work = root / "work"
    try:
        if work.exists():
            shutil.rmtree(work)
    finally:
        write(root / "receipt/cleanup.json", {"work": str(work), "removed": not work.exists()})


def collect(root, env):
    receipt = root / "receipt"
    index, omitted, excerpts = {}, {}, {}
    with tempfile.TemporaryDirectory(prefix="r8-bundle-", dir=root) as temporary:
        staging = Path(temporary) / "upload"
        staging.mkdir()

        def stage(name, data):
            assert len(data) < FILE_LIMIT, name
            reject_keys(data, name)
            target = staging / name
            target.parent.mkdir(parents=True, exist_ok=True)
            target.write_bytes(data)
            index[name] = {"bytes": len(data), "sha256": sha_bytes(data)}

        for name in (*DATA, *LOGS, "verification.json"):
            path = receipt / name
            assert not path.is_symlink() and not path.parent.is_symlink(), name
            if not path.is_file():
                continue
            size = path.stat().st_size
            if name in LOGS and size > LOG_LIMIT:
                with path.open("rb") as handle:
                    data = handle.read(LOG_LIMIT // 2)
                    handle.seek(-LOG_LIMIT // 2, os.SEEK_END)
                    data += b"\n[... log excerpt ...]\n" + handle.read(LOG_LIMIT // 2)
                excerpts[name] = size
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
            "outcomes": {step: env.get(f"{step.upper()}_OUTCOME") or "not_run" for step in STEPS},
            "omitted_oversize": omitted, "log_excerpts": excerpts,
        }
        stage("ci.json", json_bytes(ci))
        write(staging / "index.json", index)
        staging.rename(root / "upload")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("cleanup", "collect"))
    parser.add_argument("--root", type=Path, required=True)
    args = parser.parse_args()
    root = args.root.resolve(strict=True)
    runner_temp = Path(os.environ["RUNNER_TEMP"]).resolve(strict=True)
    assert root.parent == runner_temp and root.name.startswith("23c-r8-macos-"), root
    if args.phase == "cleanup":
        cleanup(root)
    else:
        collect(root, os.environ)


if __name__ == "__main__":
    main()
