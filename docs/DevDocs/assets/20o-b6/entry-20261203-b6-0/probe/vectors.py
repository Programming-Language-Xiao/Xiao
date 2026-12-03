"""Generate bounded interoperability fixtures using Python's independent zlib."""

import hashlib
from pathlib import Path
import struct
import zlib


def vectors():
    plain = b"Xiao\x00\xff"
    successful = "ok:" + plain.hex()
    raw = zlib.compress(plain, wbits=-15)
    body = struct.pack("<II", zlib.crc32(plain), len(plain))
    header = b"\x1f\x8b\x08\x00\x00\x00\x00\x00\x00\x03"
    gzip = header + raw + body
    zipped = zlib.compress(plain)
    dictionary = zlib.compressobj(zdict=b"Xiao corpus")
    dict_frame = dictionary.compress(plain) + dictionary.flush()
    options = header[:3] + b"\x1f" + header[4:] + b"\x05\x00XI\x01\x00!file\x00comment\x00"
    crc = struct.pack("<H", zlib.crc32(options) & 65535)
    yield "gzip-rfc1952-binary", "gzip", gzip, successful
    yield "gzip-all-options", "gzip", options + crc + raw + body, successful
    yield "gzip-header-crc", "gzip", options + bytes([crc[0] ^ 1]) + crc[1:] + raw + body, "CHECKSUM_MISMATCH"
    yield "gzip-extra-short", "gzip", options[:14], "TRUNCATED"
    yield "gzip-name-short", "gzip", options[:21], "TRUNCATED"
    yield "gzip-reserved-flag", "gzip", header[:3] + b"\x20" + gzip[4:], "INVALID_DATA"
    yield "gzip-method", "gzip", header[:2] + b"\x00" + gzip[3:], "INVALID_DATA"
    yield "gzip-short-header", "gzip", header[:3], "TRUNCATED"
    yield "gzip-short-deflate", "gzip", header + raw[:1], "TRUNCATED"
    yield "gzip-invalid-block", "gzip", header + b"\x07" + body, "INVALID_DATA"
    yield "gzip-short-trailer", "gzip", gzip[:-1], "TRUNCATED"
    yield "gzip-bad-crc", "gzip", gzip[:-8] + bytes([gzip[-8] ^ 1]) + gzip[-7:] + b"\x00", "CHECKSUM_MISMATCH"
    yield "gzip-bad-isize", "gzip", gzip[:-1] + b"\x01", "CHECKSUM_MISMATCH"
    yield "gzip-second-member", "gzip", gzip + gzip, "TRAILING_DATA"
    yield "gzip-zero-tail", "gzip", gzip + b"\x00", "TRAILING_DATA"
    yield "zlib-rfc1950-binary", "zlib", zipped, successful
    yield "zlib-small-window", "zlib", zlib.compress(plain, wbits=9), "UNSUPPORTED_WINDOW"
    yield "zlib-fdict", "zlib", dict_frame, "DICTIONARY_REQUIRED"
    yield "zlib-fdict-short", "zlib", dict_frame[:5], "TRUNCATED"
    yield "zlib-bad-fcheck", "zlib", bytes([zipped[0], zipped[1] ^ 1]) + zipped[2:], "INVALID_DATA"
    yield "zlib-short-header", "zlib", zipped[:1], "TRUNCATED"
    yield "zlib-invalid-block", "zlib", zipped[:2] + b"\x07" + zipped[-4:], "INVALID_DATA"
    yield "zlib-short-trailer", "zlib", zipped[:-1], "TRUNCATED"
    yield "zlib-bad-adler", "zlib", zipped[:-1] + bytes([zipped[-1] ^ 1]), "CHECKSUM_MISMATCH"
    yield "zlib-tail", "zlib", zipped + b"\x00", "TRAILING_DATA"
    yield "zlib-raw-deflate", "zlib", raw, "INVALID_DATA"


if __name__ == "__main__":
    import argparse
    import platform

    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    rows = []
    for label, format_name, frame, expected in vectors():
        status = expected if expected.startswith("ok:") else "COMPRESSION_" + expected
        rows.append(f"{label}\t{format_name}\t{frame.hex()}\t{status}\n")
    data = ("# label\tformat\tframe_hex\texpected\n" + "".join(rows)).encode("ascii")
    with args.output.open("xb") as output:
        output.write(data)
    print(f"Python {platform.python_version()}, zlib {zlib.ZLIB_RUNTIME_VERSION}, {len(rows)} vectors")
    print(f"sha256 {hashlib.sha256(data).hexdigest()} {args.output}")
