#!/usr/bin/env python3
"""确定性生成真实 .xiao 源码，使 plain/O0 LLVM IR 文本略超 64 MiB。

生成形状（UTF-8、LF、无随机/时间输入）：
    x = 0
    x = x + 1   # 重复 statements 次

实测这条程序走动态值 lowering：每条 `x = x + 1` 生成约 2.4 KiB
LLVM 文本（含 source-map、受检二元运算和错误路径），因此 27000 条约产生
64 MiB + 约 64 KiB，源码仅约 270 KiB。该生成器只负责确定性源码；
plain IR 大小由实际 Bun CLI `build --emit-llvm` 测量，不在此处推算。
"""

import argparse
import hashlib
import json
import pathlib

DEFAULT_STATEMENTS = 27000
PREFIX = "x = 0\n"
STATEMENT = "x = x + 1\n"


def generate(out_path, statements=DEFAULT_STATEMENTS):
    if statements < 1:
        raise ValueError("statements 必须 >= 1")
    data = (PREFIX + STATEMENT * statements).encode("utf-8")
    target = pathlib.Path(out_path)
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_bytes(data)
    return {
        "path": str(target),
        "statements": statements,
        "prefix": PREFIX,
        "repeated_statement": STATEMENT,
        "source_bytes": len(data),
        "source_sha256": hashlib.sha256(data).hexdigest(),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--statements", type=int, default=DEFAULT_STATEMENTS)
    parser.add_argument("--out", required=True)
    args = parser.parse_args()
    print(json.dumps(generate(args.out, args.statements), ensure_ascii=True))


if __name__ == "__main__":
    main()
