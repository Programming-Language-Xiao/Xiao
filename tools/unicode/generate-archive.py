#!/usr/bin/env python3
"""Generate the fixed Unicode 16 NFC and default full case folding tables."""

import argparse
import functools
import hashlib
from pathlib import Path
import struct
import urllib.request

VERSION = "16.0.0"
UCD = f"https://www.unicode.org/Public/{VERSION}/ucd/"
SOURCES = {
    "UnicodeData.txt": "ff58e5823bd095166564a006e47d111130813dcf8bf234ef79fa51a870edb48f",
    "CaseFolding.txt": "6f1f9c588eb4a5c718d9e8f93b782685e5c7fec872cf05e8e6878053599e09bb",
    "DerivedNormalizationProps.txt": "4d4c03892dea9146d674b686e495df2d55a28d071ac474041d73518f887abddc",
}
LICENSE = "https://www.unicode.org/license.txt"
LICENSE_SHA256 = "e7a93b009565cfce55919a381437ac4db883e9da2126fa28b91d12732bc53d96"
ROOT = Path(__file__).resolve().parents[2]
ARCHIVE = ROOT / "core/rust/crates/xiao-runtime/src/archive"


def fetch(url):
    with urllib.request.urlopen(url, timeout=30) as stream:
        return stream.read()


def verify(name, data, digest):
    if hashlib.sha256(data).hexdigest() != digest:
        raise ValueError(f"unexpected SHA-256 for {name}")
    return data


def rows(data):
    for line in data.decode("utf-8").splitlines():
        content = line.partition("#")[0].strip()
        if content:
            yield [field.strip() for field in content.split(";")]


def tables(sources):
    classes, direct = {}, {}
    for row in rows(sources["UnicodeData.txt"]):
        cp, ccc, decomposition = int(row[0], 16), int(row[3]), row[5]
        if ccc:
            classes[cp] = ccc
        if decomposition and not decomposition.startswith("<"):
            direct[cp] = tuple(int(part, 16) for part in decomposition.split())

    exclusions = set()
    for interval, prop, *_ in rows(sources["DerivedNormalizationProps.txt"]):
        if prop == "Full_Composition_Exclusion":
            first, _, last = interval.partition("..")
            exclusions.update(range(int(first, 16), int(last or first, 16) + 1))

    @functools.cache
    def expand(cp):
        if cp not in direct:
            return (cp,)
        return tuple(child for part in direct[cp] for child in expand(part))

    compositions = sorted((*parts, cp) for cp, parts in direct.items() if cp not in exclusions)
    assert all(len(composition) == 3 for composition in compositions)
    decompositions = [(cp, *expand(cp)) for cp in sorted(direct)]
    folding = sorted(
        (int(cp, 16), *(int(part, 16) for part in mapping.split()))
        for cp, status, mapping, *_ in rows(sources["CaseFolding.txt"])
        if status in {"C", "F"}
    )
    # The Runtime bounds each component scratch by the number of input bytes,
    # with a factor of three for full folding followed by canonical decomposition.
    def width(cp):
        return len(chr(cp).encode("utf-8"))

    assert max(len(parts) for _, *parts in decompositions) <= 4
    assert max(len(parts) for _, *parts in folding) <= 3
    assert all(len(parts) <= width(cp) * 2 for cp, *parts in decompositions)
    assert all(sum(len(expand(part)) for part in parts) <= width(cp) * 3 for cp, *parts in folding)
    # Hangul uses algorithmic NFD/NFC. Composing a table pair cannot grow its UTF-8 bytes.
    assert all(width(cp) <= width(first) + width(second) for first, second, cp in compositions)
    assert all(sum(map(width, parts)) <= width(cp) * 4 for cp, *parts in decompositions)
    assert all(sum(width(child) for part in parts for child in expand(part)) <= width(cp) * 4
               for cp, *parts in folding)

    groups = [
        ("<IB", sorted(classes.items())),
        ("<5I", [(cp, *parts, *([0] * (4 - len(parts)))) for cp, *parts in decompositions]),
        ("<4I", [(cp, *parts, *([0] * (3 - len(parts)))) for cp, *parts in folding]),
        ("<3I", compositions),
    ]
    return b"".join([
        struct.pack("<4I", *(len(entries) for _, entries in groups)),
        *(struct.pack(layout, *entry) for layout, entries in groups for entry in entries),
    ])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    inputs = parser.add_mutually_exclusive_group(required=True)
    inputs.add_argument("--fetch", action="store_true", help="read the versioned Unicode source")
    inputs.add_argument("--ucd", type=Path, help="directory of pinned Unicode source files")
    parser.add_argument("--write", action="store_true", help="replace the vendored data")
    args = parser.parse_args()
    sources = {
        name: verify(name, fetch(UCD + name) if args.fetch else (args.ucd / name).read_bytes(), digest)
        for name, digest in SOURCES.items()
    }
    license_path = ARCHIVE / "UNICODE-LICENSE.txt"
    license_data = verify("Unicode license", fetch(LICENSE) if args.fetch and args.write
                          else license_path.read_bytes(), LICENSE_SHA256)
    data = tables(sources)
    output = ARCHIVE / "unicode16.bin"
    if args.write:
        ARCHIVE.mkdir(parents=True, exist_ok=True)
        output.write_bytes(data)
        license_path.write_bytes(license_data)
    elif data != output.read_bytes():
        raise SystemExit("archive Unicode table differs")
    print(f"Unicode {VERSION}: {len(data)} bytes, SHA-256 {hashlib.sha256(data).hexdigest()}")


if __name__ == "__main__":
    main()
