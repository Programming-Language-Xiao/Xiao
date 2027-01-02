"""Check that B7 localhost fixture material is absent from both release archives."""

from mmap import ACCESS_READ, mmap
from pathlib import Path
import sys

ROOT = Path(__file__).resolve().parents[3]
FIXTURES = ROOT / "docs/DevDocs/assets/20o-b7/entry-20261204-b7-5/fixtures"
MATERIAL = ("root.der", "server.der", "server-key.pk8")


def main():
    if len(sys.argv) != 3:
        raise SystemExit("usage: release-material.py CORE_ARCHIVE HTTP_ARCHIVE")
    fixtures = {name: (FIXTURES / name).read_bytes() for name in MATERIAL}
    for path in map(Path, sys.argv[1:]):
        with path.open("rb") as archive, mmap(archive.fileno(), 0, access=ACCESS_READ) as data:
            for name, content in fixtures.items():
                if data.find(content) >= 0:
                    raise SystemExit(f"{path} contains test material {name}")
        print(f"{path}: B7 loopback root, certificate and key absent")


if __name__ == "__main__":
    main()
