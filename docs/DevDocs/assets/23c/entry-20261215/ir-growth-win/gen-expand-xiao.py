#!/usr/bin/env python3
"""确定性生成小型分支 .xiao 源码，用于 23C-WIN-IR-GROWTH（Windows 128× 分支）。

生成形状（UTF-8、LF、无随机/时间输入）：
- 26 个小函数 expand{i}(int x) -> int：`if x > i return x; return 0`，
  每个函数只有 1 个条件分支与 2 条返回路径，输入 IR 很小，但固定候选
  插件对每个函数仍施加 BCF + flattening 的固定结构膨胀（约 1.2 MB/函数
  输出文本 vs 约 8 KB/函数输入文本，边际增长 >150×）；
- 顶层仅用一个 `for index in [0, 1, 2, 3]` 循环做整数累加并 `print(total)`：
  xiao_entry 提供 substitution 的 `add i64` 候选，避免 flattening 的
  结构性跳过，同时不引入大型输入 IR；
- 未从顶层调用的函数仍由 Xiao 编译并进入全部 pass 的逐函数记录。

函数个数是确定性尺寸/增长比旋钮：函数越多，xiao_entry 固定开销被稀释得越多，
整体增长比越接近小函数边际增长比；本批固定 26 个函数使 Windows 达到
~148×，且 raw/canonical/final 均约为 31.5 MiB（远低于 64 MiB）。
本生成器只负责确定性源码，IR 大小由实际 CLI 与独立 opt 诊断测量。
"""

import argparse
import hashlib
import json
import pathlib

DEFAULTS = {
    "functions": 26,
}


def build_source(functions=26):
    if functions < 1:
        raise ValueError("functions 必须 >= 1")
    lines = []
    for i in range(functions):
        lines.append(f"def expand{i}(int x) -> int")
        lines.append(f"    if x > {i}")
        lines.append("        return x")
        lines.append("    return 0")
        lines.append("")
    lines.append("total = 0")
    lines.append("for index in [0, 1, 2, 3]")
    lines.append("    total = total + index")
    lines.append("print(total)")
    return ("\n".join(lines) + "\n").encode("utf-8")


def generate(out_path, functions=26):
    data = build_source(functions)
    target = pathlib.Path(out_path)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    return {
        "path": str(target),
        "bytes": len(data),
        "sha256": hashlib.sha256(data).hexdigest(),
        "lines": data.count(b"\n"),
        "parameters": {
            "functions": functions,
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--functions", type=int, default=DEFAULTS["functions"])
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    print(
        json.dumps(
            generate(args.out, args.functions),
            ensure_ascii=True,
        )
    )


if __name__ == "__main__":
    main()
