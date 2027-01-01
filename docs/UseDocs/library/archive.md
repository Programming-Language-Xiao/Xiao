---
id: library.archive
title: 读写 ZIP 与 USTAR 归档
status: verified
audience: learner
module: stdlib.archive
stage: "27"
version: "0.1.0"
related:
  - README.md
  - fs.md
  - compression.md
  - ../../DevDocs/26-archive.md
---

# 读写 ZIP 与 USTAR 归档

用 `std.archive` 或 `stdlib.archive` 读取和写入应用数据归档。每个调用显式接收 `format="zip"` 或 `format="ustar"`。字节用 `[int]` 表示，每项为 0～255。输入由调用方保有，成功返回的数组独立拥有。所有参数必填，支持同名传参。

## 内存示例

从仓库根执行 `xiao run tests/fixtures/docs/archive/tutorial.xiao`。示例用标准输出能力，内存归档操作的能力掩码为零。

```xiao
import std.archive as archive

entries = {"hello.bin" = [65, 0, 255], "empty/" = []}
bytes = archive.write_bytes(format="zip", entries=entries, method="deflate")
for name in archive.list_bytes("zip", bytes)
    print(name)
plain = archive.read_bytes("zip", bytes, "hello.bin")
print(plain[0], plain[1], plain[2])
```

```text
empty/
hello.bin
65 0 255
```

## 六个调用

| 入口 | 参数 | 返回 |
| --- | --- | --- |
| `list_bytes` | `str format, [int] archive` | 显式条目的 `[str]` |
| `read_bytes` | `str format, [int] archive, str name` | 校验后交付 `[int]` |
| `write_bytes` | `str format, dict<str, [int]> entries, str method` | 完整归档 `[int]` |
| `list_file` | `str format, str archive_path` | 显式条目的 `[str]` |
| `extract_file` | `str format, str archive_path, str name, str destination` | 将指定普通文件写入新目标，返回 `none` |
| `write_file` | `str format, dict<str, str> entries, str method, str destination` | 按源文件清单写出新归档，返回 `none` |

枚举按 USTAR 物理顺序或 ZIP 中央目录顺序返回名称，并检查容器结构。ZIP 正文 CRC32 在读取或提取该条目时验证。查找用 NFC 归档名，区分大小写。

写入按规范名称的 UTF-8 字节升序。尾部带 `/` 的键声明空目录，内存清单用空数组，文件清单用空字符串。USTAR 只接受 `store`，ZIP 支持 `store` 和 `deflate`，目录使用 Store。

## 文件模式

文件调用需要 `filesystem`。相对宿主路径以工作目录为基准。把源文件路径作为清单的值，例如 `archive.write_file("ustar", {"note.txt" = "source.txt"}, "store", "output.tar")`。提取时显式传入新目标，例如 `archive.extract_file("ustar", "output.tar", "note.txt", "note.copy")`。操作期间须保持源稳定，并由调用方控制目标父目录。完成校验后在该目录原子发布，已有目标报 `FS_EXISTS`。

内存归档输入、输出及展开各限 1 MiB。文件归档输入或输出限 128 MiB，单个文件展开限 64 MiB，整包展开限 256 MiB。两种模式最多 4,096 项。文件操作期限为 10 秒，并服从更早的根期限。详细限额见实施记录。

## 错误

用 `error_code` 区分错误。非法归档路径报 `ARCHIVE_INVALID_PATH`，名称冲突报 `ARCHIVE_NAME_CONFLICT`，找不到条目报 `ARCHIVE_ENTRY_NOT_FOUND`。校验错报 `ARCHIVE_CHECKSUM_MISMATCH`，超限报 `ARCHIVE_LIMIT_EXCEEDED`。路径穿越、绝对路径、盘符和保留设备名会被拒绝，链接、Zip64、加密、PAX 与 GNU 扩展超出首版范围。

[实施记录及其余错误](../../DevDocs/26-archive.md) · [教程与互操作夹具](../../../tests/fixtures/docs/archive/README.md)
