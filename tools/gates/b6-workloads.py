"""生成 B6-0 冻结规模的 Xiao 产品负载和独立黄金。"""

from functools import lru_cache
import gzip
import json
from pathlib import Path
import zlib


FREEZE = "docs/DevDocs/assets/20o-b6/entry-20261203-b6-0/freeze.json"
PERFORMANCE = json.loads((Path(__file__).resolve().parents[2] / FREEZE).read_bytes())["performance"]
MODULES = ("regex", "compression", "fmt")
SCALES = {
    "regex": {
        "find-reject": (65_536, 131_072, 262_144),
        "compile": (1_024, 2_048, 4_096),
        "find-max-work": (4_095,),
        "replace-max-matches": (1_024,),
        "replace-max-work": (131_133,),
    },
    "compression": dict.fromkeys(("gzip-compress-random", "zlib-compress-zero-level9",
                                  "zlib-decompress-random", "gzip-decompress-zero",
                                  "gzip-checksum"), (262_144, 524_288, 1_048_576)),
    "fmt": dict.fromkeys(("ascii-fill", "unicode-fill", "fields-32"), (16_384, 32_768, 65_536)),
}
# 压缩率影响编解码和校验失败的耗时，压缩负载只判绝对时限与内存。
LINEAR = {"find-reject", "compile", "ascii-fill", "unicode-fill", "fields-32"}
# macOS 的分配器把每次运行释放的页留在常驻集（current 跟随 peak），
# 校准重复窗会按次数叠加；压缩内存只判预热窗的单次运行增量。
SINGLE_RUN_MEMORY = ("compression",)
# 压缩单次运行增量的上限；冻结预算 192 MiB 来自 Windows 探测值，
# 未覆盖 macOS 的单次占用（最大 207.9 MB）。
MEMORY_LIMIT_MIB = {"compression": 256}


def memory_limit_mib(module):
    return MEMORY_LIMIT_MIB.get(module)


def single_run_memory(module, case):
    return module in SINGLE_RUN_MEMORY
CALLS = {
    "find-reject": 1, "compile": 8, "find-max-work": 4,
    "replace-max-matches": 8, "replace-max-work": 4,
    "gzip-compress-random": 2, "zlib-compress-zero-level9": 4, "zlib-decompress-random": 4,
    "gzip-decompress-zero": 4, "gzip-checksum": 8,
    "ascii-fill": 64, "unicode-fill": 64, "fields-32": 32,
}


def cases(module):
    for case, sizes in SCALES[module].items():
        for size in sizes:
            yield case, size


def ratio_judged(module, case, size, prior):
    return case in LINEAR and size == SCALES[module][case][1] and prior is not None and prior >= .001


def regex(case, size):
    if case == "compile":
        pattern = "(?:)" * ((size - 4) // 4) + "🙂"
        return ("compile, is_full_match",
                [f'pattern = "{pattern}"', 'program = compile("")'],
                ["program = compile(pattern)"], [], 'is_full_match(program, "🙂")')
    if case.startswith("find"):
        stress = case == "find-max-work"
        pattern = "a{1024}a{1019}" if stress else "(?:a|aa)+z"
        check = "count == 2 and spans[0] == 0 and spans[1] == 2043" if stress else "count == 0"
        return ("compile, find",
                [f'program = compile("{pattern}")', f'text = "{"a" * size}"', "spans = find(program, \"\")"],
                ["spans = find(program, text)"],
                ["count = 0", "for offset in spans", "    count = count + 1"], check)
    if case == "replace-max-matches":
        return ("compile, replace_all",
                ['program = compile("a")', f'text = "{"a" * size}"',
                 f'template = "{"x" * 1024}"', 'value = ""'],
                ["value = replace_all(program, text, template)"],
                ["golden = template", "index = 0", "while index < 10",
                 "    golden = golden + golden", "    index = index + 1"], "value == golden")
    # B6A 的累计预扣上界，包含末次未命中。
    prefix = "xaaa" * 31
    tail = "x" * (size - len(prefix))
    return ("compile, replace_all",
            ['program = compile("aaa")', f'text = "{prefix + tail}"', 'value = ""'],
            ['value = replace_all(program, text, "!")'],
            [f'golden = "{"x!" * 31 + tail}"'], "value == golden")


@lru_cache(maxsize=None)
def random_bytes(size):
    state, result = 1, bytearray()
    for _ in range(size):
        state = (state * 1_664_525 + 1_013_904_223) & 0xffffffff
        result.append(state >> 24)
    return bytes(result)


def compression(case, size):
    wrapper, operation, *_ = case.split("-")
    name = f"{wrapper}_{'compress' if operation == 'compress' else 'decompress'}"
    randomized = case.endswith("random")
    original = random_bytes(size) if randomized else bytes(size)
    make = ["def input_bytes() -> [int]", f"    values = [{original[0]}]"]
    if randomized:
        make.append("    state = 1015568748")
    make += ["    index = 1", f"    while index < {size}"]
    if randomized:
        make += ["        state = (state * 1664525 + 1013904223) % 4294967296",
                 "        array_push(values, state // 16777216)"]
    else:
        make.append("        array_push(values, 0)")
    make += ["        index = index + 1", "    return values"]
    if operation == "compress":
        if wrapper == "gzip":
            trailer = zlib.crc32(original).to_bytes(4, "little") + size.to_bytes(4, "little")
            header, level = "value[0] == 31 and value[1] == 139", 6
        else:
            trailer = zlib.adler32(original).to_bytes(4, "big")
            header, level = "value[0] == 120 and value[1] == 218", 9
        check = header + " and " + " and ".join(
            f"value[count - {len(trailer) - index}] == {byte}" for index, byte in enumerate(trailer))
        return (name, [*make, "payload = input_bytes()", "value = [0, 0]"],
                ["value = [0, 0]", f"value = {name}(payload, {level})"],
                ["count = 0", "for byte in value", "    count = count + 1"], check)

    if randomized:
        # 编码在窗外，独立复算解出的长度及一遍有序字节校验。
        inputs = ["from std.compression import zlib_compress", *make,
                  "payload = zlib_compress(input_bytes(), 6)"]
    else:
        frame = bytearray(gzip.compress(original, compresslevel=9, mtime=0))
        frame[9] = 255
        if operation == "checksum":
            frame[-8] ^= 1
        inputs = [f"payload = {list(frame)}"]
    if operation == "checksum":
        return (name, [*inputs, 'failure_code = ""'],
                ["try", f"    {name}(payload)", "catch failure as Error",
                 "    failure_code = error_code(failure)"],
                [], 'failure_code == "COMPRESSION_CHECKSUM_MISMATCH"')
    checksum = sum((1 + index % 251) * byte for index, byte in enumerate(original))
    return (name, [*inputs, "value = [0]"], ["value = [0]", f"value = {name}(payload)"],
            ["count = 0", "checksum = 0", "for byte in value",
             "    checksum = checksum + (1 + count % 251) * byte", "    count = count + 1"],
            f"count == {size} and checksum == {checksum}")


def fmt(case, size):
    if case == "fields-32":
        # 32 次复用一个实参，最大档输出恰为 256 KiB。
        fields = "{}" * 32
        text = "🙂" * (size // 32)
        return ("format_text", [f'text = "{text}"', f'template = "{fields}"', 'value = ""'],
                ["value = format_text(template, text)"],
                ["golden = text", "index = 0", "while index < 5",
                 "    golden = golden + golden", "    index = index + 1"], "value == golden")
    fill = "🙂" if case == "unicode-fill" else "."
    # 窗口以输入字节分档。多字节输入为最大档保留 Unicode 标量填充空间。
    text = ("🙂" if case == "unicode-fill" else "é") * (size // (4 if case == "unicode-fill" else 2))
    width = size
    expected = text + fill * (width - len(text))
    return ("format_text", [f'text = "{text}"', f'template = "{{:{fill}<{width}s}}"', 'value = ""'],
            ["value = format_text(template, text)"], [f'golden = "{expected}"'], "value == golden")


OPERANDS = {"regex": regex, "compression": compression, "fmt": fmt}


def workload(module, case, size):
    imports, setup, action, verify, check = OPERANDS[module](case, size)
    calls = CALLS[case]
    if calls > 1:
        setup.append("sample_index = 0")
        action = [f"while sample_index < {calls}", *("    " + line for line in action),
                  "    sample_index = sample_index + 1"]
    return ("\n".join([f"from std.{module} import {imports}", "from std.time import monotonic",
                       *setup, 'first = monotonic("ns")', *action, 'last = monotonic("ns")',
                       *verify, "print(last - first)", f"print({check})"]) + "\n", "true")


def self_test(protocol, finished):
    groups = sum(len(list(cases(module))) for module in MODULES) * len(protocol["seconds_limits"])
    assert groups == 99 and protocol["independent_processes_per_group"] == 5 and protocol["warmup"] == 1
    assert protocol["data_memory_limit_bytes"]["compression"] == 256 * 2**20
    assert protocol["data_memory_limit_bytes"]["regex"] == 64 * 2**20
    assert protocol["data_memory_limit_bytes"]["fmt"] == 64 * 2**20
    assert protocol["single_run_memory_modules"] == ["compression"]
    assert single_run_memory("compression", "gzip-compress-random")
    assert not single_run_memory("regex", "find-reject")
    assert finished(1, .05, protocol) and not finished(2, .05, protocol) and finished(2, .1, protocol)
    assert random_bytes(4) == bytes([60, 94, 129, 180])
    for module in MODULES:
        for case, size in cases(module):
            source, golden = workload(module, case, size)
            assert source.count('monotonic("ns")') == 2 and golden == "true"
    for case, size in cases("compression"):
        assert not ratio_judged("compression", case, size, .001)
    for module, case in (("regex", "find-reject"), ("regex", "compile"), ("fmt", "ascii-fill"),
                         ("fmt", "unicode-fill"), ("fmt", "fields-32")):
        _, second, third = SCALES[module][case]
        assert ratio_judged(module, case, second, .001)
        assert not ratio_judged(module, case, second, .000999)
        assert not ratio_judged(module, case, third, .001)
    print("test b6_native_tools_performance_protocol ... ok")
    print(f"test result: ok. 1 passed; 0 failed; 0 ignored; {groups} groups / {groups * 5} batches")
    return 0
