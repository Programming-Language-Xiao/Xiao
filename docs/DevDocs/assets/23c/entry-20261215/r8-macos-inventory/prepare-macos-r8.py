"""Extract pinned LF inputs and write the isolated R8 candidate manifest."""

import argparse
import json
import subprocess
import tarfile
from pathlib import Path

from r8_contract import (CANDIDATE, FIXED, HEAD, MANIFEST, SAMPLE, archive, check_manifests,
                         git_blob, load, sha, sha_bytes, with_fixture, write)


def snapshot(repo, work, receipt):
    if subprocess.run(["git", "cat-file", "-e", f"{HEAD}^{{commit}}"], cwd=repo,
                      stderr=subprocess.DEVNULL, timeout=30).returncode:
        subprocess.run(["git", "fetch", "--no-tags", "--depth=1", "origin", HEAD],
                       cwd=repo, check=True, timeout=180)

    tar_path = work / "source.tar"
    source = work / "source"
    source.mkdir()
    with tar_path.open("wb") as handle:
        archive(repo, handle)
    with tarfile.open(tar_path) as tar:
        tar.extractall(source, filter="data")

    template = git_blob(repo, MANIFEST)
    sample = git_blob(repo, SAMPLE)
    assert (source / MANIFEST).read_bytes() == template
    assert (source / SAMPLE).read_bytes() == sample
    write(receipt / "setup/source.json", {
        "commit": HEAD, "archive_sha256": sha(tar_path),
        "template_sha256": sha_bytes(template), "sample_sha256": sha_bytes(sample),
    })


def candidate(repo, work, receipt):
    manifest = work / "source" / MANIFEST
    fixed_file = receipt / FIXED
    assert manifest.read_bytes() == fixed_file.read_bytes(), "snapshot must contain the tool recipe's compiled manifest"
    fixed = load(fixed_file)
    fixture = work / "fixture"
    fixture.mkdir()
    sdk = Path(subprocess.check_output(["xcrun", "--show-sdk-path"], text=True, timeout=30).strip()).resolve(strict=True)
    candidate_manifest = with_fixture(fixed, fixture)
    check_manifests(json.loads(git_blob(repo, MANIFEST)), fixed, candidate_manifest, fixture, sdk)
    write(receipt / CANDIDATE, candidate_manifest)
    manifest.write_bytes((receipt / CANDIDATE).read_bytes())


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("phase", choices=("snapshot", "candidate"))
    parser.add_argument("--repo", type=Path, required=True)
    parser.add_argument("--root", type=Path, required=True)
    args = parser.parse_args()
    repo = args.repo.resolve(strict=True)
    root = args.root.resolve(strict=True)
    assert not root.is_relative_to(repo) and not repo.is_relative_to(root), "use a runner temp directory"
    phase = snapshot if args.phase == "snapshot" else candidate
    phase(repo, root / "work", root / "receipt")


if __name__ == "__main__":
    main()
