#!/usr/bin/env python3
"""确定性生成分支丰富的真实 .xiao 源码，用于 23C-IR-GROWTH-64M。

生成形状（UTF-8、LF、无随机/时间输入）：
- 22 组 (mix{i}, step{i}) 函数：每个含 if/else、整数比较/取模/加减与多返回路径，
  为 sub/bcf/fla 提供大量基本块与变换候选；
- 1 个 pad0 函数（单分支）作为尺寸/结构微调单元；
- 顶层仅用一个 `for index in [0, 1, 2, 3]` 循环调用 mix0，并 `print(total)`：
  xiao_entry 保持较小基本块数，使 sub 有 `add i64` 候选、bcf/fla 均不因
  `too many blocks` 跳过（固定候选 core 来自 2b1408ac，旧于 6d90a9e3，
  flattening 结构性跳过会被判 unsupported-skip）；
- 末尾 `print("<a * tweak>")` 是 1 字节粒度的确定性尺寸旋钮：字符串常量同时进入
  输入与输出 IR，字符数 +/-1 使 canonical/final IR 字节数精确 +/-1（在十进制位数
  不变区间内）。默认 tweak=6944 使 WSL 的 obfuscated.ll 原始字节落在
  64 MiB - 64 字节，canonical + startup（143 字节）为 64 MiB + 59 字节。

未调用函数仍由 Xiao 编译器保留并由全部 pass 处理（fixed core changed_report
要求每个定义都有逐 pass 记录）。该生成器只负责确定性源码；IR 大小由实际 CLI
与独立 opt 诊断测量，不在此处推算。
"""

import argparse
import hashlib
import json
import pathlib

DEFAULTS = {
    "blocks": 22,
    "pads": 1,
    "pad_shape": 5,
    "pad_name": "pad0",
    "tweak": 6944,
}


def build_source(blocks=22, pads=1, tweak_chars=6944, pad_shape=5, pad_name="pad0"):
    if blocks < 1:
        raise ValueError("blocks 必须 >= 1")
    if pads < 0:
        raise ValueError("pads 必须 >= 0")
    if tweak_chars < 0:
        raise ValueError("tweak 必须 >= 0")
    lines = []
    for i in range(blocks):
        lines.append(f"def mix{i}(int left, int right) -> int")
        lines.append("    if left > right")
        lines.append("        return left - right")
        lines.append(f"    return right - left + {i % 7 + 1}")
        lines.append("")
        lines.append(f"def step{i}(int seed, int k) -> int")
        lines.append("    value = seed")
        lines.append("    if value % 2 == 0")
        lines.append("        value = value + k")
        lines.append("    else")
        lines.append("        value = value - k")
        lines.append(f"    return value + {i % 5}")
        lines.append("")
    for j in range(pads):
        name = pad_name if j == 0 else f"{pad_name}{j}"
        lines.append(f"def {name}(int x) -> int")
        lines.append("    if x > 0")
        if pad_shape == 0:
            lines.append("        return x - 1")
            lines.append("    return x + 1")
        elif pad_shape == 1:
            lines.append("        return x")
            lines.append("    return 1")
        elif pad_shape == 2:
            lines.append("        return 1")
            lines.append("    return 0")
        elif pad_shape == 3:
            lines.append("        return x - 1")
            lines.append("    return x")
        elif pad_shape == 4:
            lines.append("        return x")
            lines.append("    return x + 1")
        elif pad_shape == 5:
            lines.append("        return x - 1")
            lines.append("    return 1")
        elif pad_shape == 6:
            lines.append("        return x")
            lines.append("    return x - 1")
        else:
            lines.append("        return x + 1")
            lines.append("    return x - 1")
        lines.append("")
    lines.append("total = 0")
    lines.append("for index in [0, 1, 2, 3]")
    lines.append("    total = total + mix0(total, index + 1)")
    lines.append("print(total)")
    if tweak_chars > 0:
        lines.append(f'print("{"a" * tweak_chars}")')
    return ("\n".join(lines) + "\n").encode("utf-8")


def generate(out_path, blocks=22, pads=1, tweak_chars=6944, pad_shape=5, pad_name="pad0"):
    data = build_source(blocks, pads, tweak_chars, pad_shape, pad_name)
    target = pathlib.Path(out_path)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    return {
        "path": str(target),
        "bytes": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
        "lines": data.count(b"\n"),
        "parameters": {
            "blocks": blocks,
            "pads": pads,
            "tweak_chars": tweak_chars,
            "pad_shape": pad_shape,
            "pad_name": pad_name,
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--blocks", type=int, default=DEFAULTS["blocks"])
    parser.add_argument("--pads", type=int, default=DEFAULTS["pads"])
    parser.add_argument("--tweak", type=int, default=DEFAULTS["tweak"])
    parser.add_argument("--pad-shape", type=int, default=DEFAULTS["pad_shape"])
    parser.add_argument("--pad-name", default=DEFAULTS["pad_name"])
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    print(
        json.dumps(
            generate(
                args.out,
                args.blocks,
                args.pads,
                args.tweak,
                args.pad_shape,
                args.pad_name,
            ),
            ensure_ascii=True,
        )
    )


if __name__ == "__main__":
    main()
