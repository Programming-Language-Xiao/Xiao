"""Stage only bounded, scanned macOS EH evidence, even after a failed build."""

import argparse
import hashlib
import os
from pathlib import Path
import re
import sys

from eh_evidence import MAX_FILE, MAX_FILES, MAX_TOTAL, TEXT_SUFFIXES, load, private_name, text_evidence_error, write

CONTROL_FILES = {"ci.json", "index.json", "omitted.json"}
OUTCOMES = ("prepare", "build", "probe", "verify")


def stage(raw, upload, env):
    assert not upload.is_symlink(), upload
    upload.mkdir(parents=True, exist_ok=True)
    assert all(path.name == "run.txt" and path.is_file() and not path.is_symlink()
               for path in upload.iterdir()), "expected a fresh upload directory with at most the run marker"
    assert not raw.is_symlink() and not raw.resolve().is_relative_to(upload.resolve())
    assert not upload.resolve().is_relative_to(raw.resolve())
    existing = upload / "run.txt"
    if existing.exists():
        # Remove the bootstrap marker once the indexed receipt can be produced.
        existing.unlink()
    total = count = 0
    omitted = []
    omitted_count = 0

    def omit(name, reason, size=None, digest=None):
        nonlocal omitted_count
        omitted_count += 1
        if len(omitted) < MAX_FILES:
            omitted.append({"path": name, "reason": reason, "bytes": size, "sha256": digest})

    for path in sorted(raw.rglob("*")):
        relative = path.relative_to(raw)
        name = relative.as_posix()
        if path.is_symlink() or any(part.startswith(".") for part in relative.parts):
            omit(name, "symlink-or-hidden-path")
            continue
        if path.is_dir():
            continue
        if not path.is_file() or name in CONTROL_FILES or (upload / relative).exists():
            omit(name, "unexpected-type-or-name")
            continue
        if private_name(path):
            omit(name, "private-material-name", path.stat().st_size)
            continue
        size = path.stat().st_size
        if size >= MAX_FILE:
            omit(name, "file-at-or-over-1MiB", size)
            continue
        if path.suffix not in TEXT_SUFFIXES:
            omit(name, "unsupported-evidence-format", size)
            continue
        # Use the same bytes for the scan and the upload, including at the exact limit.
        with path.open("rb") as stream:
            data = stream.read(MAX_FILE)
        if len(data) >= MAX_FILE:
            omit(name, "file-at-or-over-1MiB", len(data))
            continue
        reason = text_evidence_error(path, data)
        if reason:
            omit(name, reason, len(data))
            continue
        # Reserve room for ci.json, omitted.json and index.json.
        if count >= MAX_FILES - 3 or total + len(data) > MAX_TOTAL - 3 * MAX_FILE:
            omit(name, "aggregate-budget", len(data), hashlib.sha256(data).hexdigest())
            continue
        target = upload / relative
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        count += 1
        total += len(data)

    outcomes = {name: env.get(name.upper() + "_OUTCOME") for name in OUTCOMES}
    verification = None
    summary = None
    for filename in ("summary.json", "verification.json"):
        path = upload / filename
        if path.is_file():
            try:
                data = load(path)
                assert isinstance(data, dict)
                if filename == "summary.json":
                    summary = data
                else:
                    verification = data
            except (OSError, ValueError, AssertionError):
                omit(filename, "invalid-json")
    runner = {"os": env.get("RUNNER_OS"), "arch": env.get("RUNNER_ARCH")}
    commit = env.get("GITHUB_SHA", "")
    runner_matches = runner == {"os": "macOS", "arch": "ARM64"}
    commit_matches = bool(summary and re.fullmatch(r"[a-f0-9]{40}", commit)
                          and summary.get("commit") == commit)
    complete = (omitted_count == 0 and all(value == "success" for value in outcomes.values())
                and runner_matches and commit_matches and verification is not None
                and verification.get("complete") is True and verification.get("evidence_valid") is True
                and verification.get("eh_loader_negative_observed") is summary.get("eh_loader_negative_observed")
                and summary.get("complete") is True)
    ci = {"schema_version": 1, "workflow": env.get("GITHUB_WORKFLOW"), "repository": env.get("GITHUB_REPOSITORY"),
          "run_id": env.get("GITHUB_RUN_ID"), "run_attempt": env.get("GITHUB_RUN_ATTEMPT"), "sha": commit,
          "ref": env.get("GITHUB_REF"), "event": env.get("GITHUB_EVENT_NAME"), "runner": runner,
          "image": {"os": env.get("ImageOS"), "version": env.get("ImageVersion")},
          "outcomes": outcomes, "complete": complete, "omitted_count": omitted_count,
          "eh_loader_negative_observed": bool(verification and verification.get("evidence_valid") is True
                                              and verification.get("eh_loader_negative_observed") is True
                                              and omitted_count == 0),
          "release_authorized": False}
    write(upload / "ci.json", ci)
    write(upload / "omitted.json", {"count": omitted_count, "files": omitted})
    files = []
    for path in sorted(upload.rglob("*"), key=lambda path: path.relative_to(upload).as_posix()):
        if path.is_file():
            data = path.read_bytes()
            assert len(data) < MAX_FILE and text_evidence_error(path, data) is None, path
            files.append({"path": path.relative_to(upload).as_posix(), "bytes": len(data),
                          "sha256": hashlib.sha256(data).hexdigest()})
    write(upload / "index.json", {"schema_version": 1, "files": files})
    index_bytes = (upload / "index.json").stat().st_size
    assert len(files) + 1 <= MAX_FILES and index_bytes < MAX_FILE
    assert sum(row["bytes"] for row in files) + index_bytes <= MAX_TOTAL
    return ci


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--raw", type=Path, required=True)
    parser.add_argument("--upload", type=Path, required=True)
    args = parser.parse_args()
    ci = stage(args.raw, args.upload, os.environ)
    print(f"artifact complete={ci['complete']} omitted={ci['omitted_count']}")
    return 0 if ci["complete"] else 1


if __name__ == "__main__":
    sys.exit(main())
