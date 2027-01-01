"""Inputs shared by the two local macOS R8 contract suites."""

import io
import subprocess
import tarfile

from r8_contract import ARCHIVE_PATHS, MANIFEST, git_blob, require


def check_fixed_inputs(repo, revision):
    for name in (MANIFEST, *(path for path in ARCHIVE_PATHS if path.startswith("docs/"))):
        require((repo / name).read_bytes() == git_blob(repo, name, revision),
                f"checkout differs from pinned snapshot input: {name}")


def historical_receipt(repo, assets, revision, destination):
    tree = f"{revision}:{assets}/macos-v1"
    data = subprocess.check_output([
        "git", "-c", "core.autocrlf=false", "-c", "core.eol=lf", "archive", "--format=tar", tree,
    ], cwd=repo, timeout=30)
    with tarfile.open(fileobj=io.BytesIO(data)) as archive:
        archive.extractall(destination, filter="data")
    return destination
