#!/usr/bin/env python3
"""Write reference archives, or check Xiao-generated archives with Python."""

import argparse
import io
from pathlib import Path
import struct
import tarfile
import zipfile

ROOT = Path(__file__).resolve().parent
DATA = bytes((65, 0, 255))
LARGE = bytes(range(256)) * 6144
PREFIX_NAME = "d" * 120 + "/child.bin"


class DescriptorBuffer(io.BytesIO):
    """Simulate a non-seekable writer so zipfile emits data descriptors."""

    def seek(self, *_):
        raise OSError("non-seekable output")


def zip_info(name, method=zipfile.ZIP_STORED):
    info = zipfile.ZipInfo(name)
    info.create_system = 3
    info.compress_type = method
    info.external_attr = (0o40755 << 16 | 0x10) if name.endswith("/") else 0o100644 << 16
    return info


def generate():
    with tarfile.open(ROOT / "python.tar", "w", format=tarfile.USTAR_FORMAT) as tar:
        for name, data in [("empty/", b""), ("empty.bin", b""), ("é.bin", DATA), (PREFIX_NAME, DATA)]:
            info = tarfile.TarInfo(name)
            if name.endswith("/"):
                info.type = tarfile.DIRTYPE
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))
    buffer = DescriptorBuffer()
    with zipfile.ZipFile(buffer, "w") as archive:
        archive.writestr(zip_info("empty/"), b"")
        archive.writestr(zip_info("empty.bin"), b"")
        info = zip_info("é.bin", zipfile.ZIP_DEFLATED)
        info.extra = struct.pack("<HHBI", 0x5455, 5, 1, 0)
        archive.writestr(info, DATA)
        archive.comment = b"python zipfile\n"
    (ROOT / "python.zip").write_bytes(buffer.getvalue())
    with zipfile.ZipFile(ROOT / "python-large.zip", "w") as archive:
        archive.writestr(zip_info("large.bin", zipfile.ZIP_DEFLATED), LARGE)
    with zipfile.ZipFile(ROOT / "python-ratio.zip", "w") as archive:
        archive.writestr(zip_info("zeros.bin", zipfile.ZIP_DEFLATED), b"\x00" * (2 * 1024 * 1024))


def check(root):
    expected = ["empty", "hello.bin"]
    with tarfile.open(root / "ustar.tar", "r:") as tar:
        assert tar.getnames() == expected
        assert tar.getmember("empty").isdir()
        assert tar.extractfile("hello.bin").read() == DATA
    for method in ("store", "deflate"):
        with zipfile.ZipFile(root / f"{method}.zip", "r") as archive:
            assert archive.namelist() == ["empty/", "hello.bin"]
            assert archive.getinfo("empty/").is_dir()
            info = archive.getinfo("hello.bin")
            assert info.date_time == (1980, 1, 1, 0, 0, 0)
            assert info.compress_type == {"store": 0, "deflate": 8}[method]
            assert archive.read(info) == DATA
            assert archive.testzip() is None


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", type=Path)
    args = parser.parse_args()
    if args.check is None:
        generate()
    else:
        check(args.check)
