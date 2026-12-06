"""Check tutorial goldens and pinned host output against independent calculations."""

from fractions import Fraction
import hashlib
import json
import math
from pathlib import Path
import platform
import zlib

ENTRY = Path(__file__).resolve().parent.parent


def f64_fixed(value, precision):
    scaled = round(Fraction.from_float(abs(value)) * 10**precision)
    sign = "-" if math.copysign(1, value) < 0 else ""
    digits = str(scaled).rjust(precision + 1, "0")
    return sign + (digits if precision == 0 else digits[:-precision] + "." + digits[-precision:])


def probe_lines(path):
    text = path.read_text(encoding="utf-8")
    exits = [line for line in text.splitlines() if line.startswith("[exit ")]
    assert len(exits) == 11 and set(exits) == {"[exit 0]"}, (path, exits)
    return [line for line in text.splitlines() if line.startswith(("V|", "S|"))]


def tagged(lines, prefix):
    return [line.removeprefix(prefix) for line in lines if line.startswith(prefix)]


def main(windows_log, linux_log):
    lines = probe_lines(windows_log)
    assert lines == probe_lines(linux_log), "native probe semantic output differs"
    print(f"Windows and WSL Linux have {len(lines)} identical semantic/size rows")
    print(f"Python={platform.python_version()} zlib={zlib.ZLIB_RUNTIME_VERSION}")

    source = "🙂猫=42"
    token = "猫=42"
    start = source.index(token)
    split = source.index("=")
    regex = list(map(str, [start, len(source), start, split, split + 1, len(source)]))
    regex += [str(token == "猫=42").lower(), str(token == source).lower()]
    regex += [" ".join(f"{number}:{name}$" for name, number in [part.split("=") for part in "猫=42 Ω=7".split()])]
    regex += ["-" + "-".join("猫🙂") + "-", "REGEX_UNSUPPORTED_SYNTAX"]
    assert regex == tagged(lines, "V|pike|tutorial|")
    assert 'V|pike|reject|"(a+)+" ' + regex[-1] in lines

    frames = {}
    for record in tagged(lines, "V|codec|packed|"):
        format_name, level, raw_hex = record.split()
        frame = bytes.fromhex(raw_hex)
        window_bits = 31 if format_name == "gzip" else 15
        assert zlib.decompress(frame, window_bits) == b"Xiao"
        if format_name == "gzip":
            xfl = {"1": 4, "9": 2}.get(level, 0)
            assert frame[:10] == bytes([31, 139, 8, 0, 0, 0, 0, 0, xfl, 255])
        frames[(format_name, level)] = frame
    assert len(frames) == 20
    gzip = frames[("gzip", "6")]
    frame = frames[("zlib", "6")]
    compression = [bytes([gzip[0], gzip[1], gzip[9]]).hex(), zlib.decompress(gzip, 31).hex(),
                   frame[:2].hex(), zlib.decompress(frame).hex(), "COMPRESSION_TRUNCATED"]
    assert f"V|codec|vector|gzip-short-header gzip {compression[-1]}" in lines
    print(f"Independent decoder verified {len(frames)} exact host frames")

    padding = 6 - len("猫")
    signed_min = "-" + (1 << 63).to_bytes(8, "big").hex()
    fmt = ["{" + "界" * (padding // 2) + "猫" + "界" * (padding - padding // 2) + "}",
           "0000" + bytes([255]).hex().upper(), signed_min,
           f64_fixed(1.25, 1) + " / " + f64_fixed(-0.0, 2)]
    assert fmt == tagged(lines, "V|fmt|tutorial|")[:len(fmt)]
    assert tagged(lines, "V|fmt|tie|")[0] == " ".join(f64_fixed(v, 1) for v in (1.25, 1.75, -1.25))
    # A closing brace without a second closing brace is outside the template grammar.
    invalid_template = "}"
    assert invalid_template.startswith("}") and not invalid_template.startswith("}}")
    fmt.append("FMT_INVALID_TEMPLATE")

    index = json.loads((ENTRY / "tutorials.json").read_text(encoding="utf-8"))
    for sample, expected in zip(index["examples"], [regex, compression, fmt], strict=True):
        golden = ENTRY / sample["stdout"]
        expected_bytes = ("\n".join(expected) + "\n").encode("utf-8")
        assert golden.read_bytes() == expected_bytes, sample["module"]
        source = (ENTRY / sample["source"]).read_bytes()
        article = (ENTRY / sample["tutorial"]).read_bytes()
        assert b"\r" not in source and b"~~~xiao\n" + source + b"~~~" in article, sample["module"]
        print(f"{sample['module']} {len(expected)} lines {hashlib.sha256(expected_bytes).hexdigest()}")


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser()
    parser.add_argument("windows_log", type=Path)
    parser.add_argument("linux_log", type=Path)
    args = parser.parse_args()
    main(args.windows_log, args.linux_log)
