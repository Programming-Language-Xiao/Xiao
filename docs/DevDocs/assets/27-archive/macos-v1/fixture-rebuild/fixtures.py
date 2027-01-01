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
LONG_NAME = "d" * 120 + "/child.bin"
NESTED = [
    ("café.txt", b"cafe\x00\xff"),
    ("datasets/", b""),
    ("datasets/2026/", b""),
    ("datasets/2026/notes.txt", b"notes\n"),
    (LONG_NAME, DATA),
    ("empty.bin", b""),
    ("nested/日本語.txt", b"\xe6\x97\xa5\xe6\x9c\xac\xe8\xaa\x9e"),
]
STORE = [
    ("a.txt", DATA),
    ("dir/", b""),
    ("dir/b.bin", b"b" * 300),
    ("empty.bin", b""),
    ("日本語.txt", b"japanese"),
]
# File-mode outputs checked by --check; names follow UTF-8 byte order.
RUNTIME = [
    ("café.txt", b"cafe\x00\xff"),
    (LONG_NAME, DATA),
    ("dir/", b""),
    ("dir/child.bin", b"child\n"),
    ("empty/", b""),
    ("hello.bin", DATA),
    ("zero.bin", b""),
]
RUNTIME_ORDER = sorted((name for name, _ in RUNTIME), key=lambda name: name.encode("utf-8"))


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


def tar_into(path, entries):
    with tarfile.open(path, "w", format=tarfile.USTAR_FORMAT) as tar:
        for name, data in entries:
            info = tarfile.TarInfo(name)
            if name.endswith("/"):
                info.type = tarfile.DIRTYPE
            info.size = len(data)
            tar.addfile(info, io.BytesIO(data))


def zip_into(path, entries, comment=b""):
    deflated = {"café.txt", "nested/日本語.txt", LONG_NAME}
    with zipfile.ZipFile(path, "w") as archive:
        for name, data in entries:
            method = zipfile.ZIP_DEFLATED if name in deflated else zipfile.ZIP_STORED
            info = zip_info(name, method)
            if name == "café.txt":
                info.extra = struct.pack("<HHBI", 0x5455, 5, 1, 0)
                info.comment = b"entry-comment"
            archive.writestr(info, data)
        archive.comment = comment


def generate():
    tar_into(ROOT / "python.tar",
             [("empty/", b""), ("empty.bin", b""), ("é.bin", DATA), (PREFIX_NAME, DATA)])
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

    tar_into(ROOT / "python-empty.tar", [])
    tar_into(ROOT / "python-nested.tar", NESTED)
    with zipfile.ZipFile(ROOT / "python-empty.zip", "w"):
        pass
    zip_into(ROOT / "python-nested.zip", NESTED, comment=b"nested archive\n")
    zip_into(ROOT / "python-store.zip", STORE, comment=b"store only")


def check_tar(path):
    data_by_name = dict(RUNTIME)
    runtime_names = [name[:-1] if name.endswith("/") else name for name in RUNTIME_ORDER]
    with tarfile.open(path, "r:") as tar:
        members = tar.getmembers()
        assert [member.name for member in members] == runtime_names, [member.name for member in members]
        for name, member in zip(RUNTIME_ORDER, members):
            data = data_by_name[name]
            assert member.mtime == 0 and member.uid == 0 and member.gid == 0
            if name.endswith("/"):
                assert member.isdir() and member.mode == 0o755, (name, member.mode)
            else:
                assert member.isfile() and member.mode == 0o644, (name, member.mode)
                assert member.size == len(data)
                assert tar.extractfile(member).read() == data, name


def check_zip(path, method):
    with zipfile.ZipFile(path, "r") as archive:
        assert archive.namelist() == RUNTIME_ORDER
        assert archive.comment == b""
        assert archive.testzip() is None
        for name, data in RUNTIME:
            info = archive.getinfo(name)
            assert info.date_time == (1980, 1, 1, 0, 0, 0), (name, info.date_time)
            assert info.extra == b"", (name, info.extra)
            assert info.flag_bits & 0x800 == 0x800, (name, info.flag_bits)
            if name.endswith("/"):
                assert info.is_dir()
                assert info.compress_type == 0
                assert archive.read(info) == b""
            else:
                assert info.compress_type == (0 if method == "store" else 8), name
                assert archive.read(info) == data, name
            _ = info


def check(root):
    check_tar(root / "ustar.tar")
    for method in ("store", "deflate"):
        check_zip(root / f"{method}.zip", method)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", type=Path)
    args = parser.parse_args()
    if args.check is None:
        generate()
    else:
        check(args.check)
