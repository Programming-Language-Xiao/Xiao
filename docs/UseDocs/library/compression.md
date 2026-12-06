---
id: library.compression
title: 整块 gzip 与 zlib
status: verified
audience: learner
module: stdlib.compression
stage: 20O-B6
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b6-0-freeze.md
---

# 整块 gzip 与 zlib

把四个字节分别压成一个 gzip 成员和一个 zlib 帧，再解压复原。`[int]` 中每项为 0～255。示例用 `std.hex` 检查帧头和还原后的原始字节。

## 完整示例

使用带 Runtime ABI 1.23 的工具链，从仓库根执行示例。`stdlib.compression` 是同一模块的完整导入路径。

```powershell
xiao run tests/fixtures/docs/compression/tutorial.xiao
```

<!-- b6-source -->
```xiao
import std.compression as codec
import std.hex as hex

original = [88, 105, 97, 111]
gz = codec.gzip_compress(original, 6)
zl = codec.zlib_compress(original, 6)
print(hex.encode([gz[0], gz[1], gz[9]]))
print(hex.encode(codec.gzip_decompress(gz)))
print(hex.encode([zl[0], zl[1]]))
print(hex.encode(codec.zlib_decompress(zl)))

try
    codec.gzip_decompress([31, 139, 8])
catch failure as Error
    print(error_code(failure))
```

以下标准输出以 UTF-8/LF 逐字核对。示例退出 0，标准错误为空。 [源码](../../../tests/fixtures/docs/compression/tutorial.xiao) · [输出黄金](../../../tests/fixtures/docs/compression/tutorial.stdout)

<!-- b6-stdout -->
```text
1f8bff
5869616f
789c
5869616f
COMPRESSION_TRUNCATED
```

## 调用边界

- `gzip_compress(bytes, level)` 与 `zlib_compress(bytes, level)` 接受 0～9 的压缩级别。同一输入和级别产生确定的字节。gzip 头的时间戳为 0，OS 字节为 `ff`。
- `gzip_decompress(bytes)` 接收单个 gzip 成员，`zlib_decompress(bytes)` 接收 32 KiB 窗口且无预置字典的 zlib 帧。
- 压缩原文与解压输出各限 1,048,576 字节，整个压缩输出及解压输入各限 1,114,112 字节。超限触发 `COMPRESSION_LIMIT_EXCEEDED`。
- 解压仅在完整校验后交付结果。截断、校验失败和尾随数据分别报告 `COMPRESSION_TRUNCATED`、`COMPRESSION_CHECKSUM_MISMATCH` 和 `COMPRESSION_TRAILING_DATA`。

完整签名、检查顺序及资源预算以冻结契约为准。 [B6-0 冻结契约](../../DevDocs/20o-b6-0-freeze.md) · [平台验收](../../DevDocs/assets/20o-b6/entry-20261203-b6d/README.md)
