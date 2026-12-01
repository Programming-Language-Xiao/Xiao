---
id: library.fs
title: 文件系统路径操作
status: verified
audience: learner
module: stdlib.fs
stage: 20O-B3-3
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/assets/20o-b3/entry-20261123-b3-0c/contract-draft.md
---

# 文件系统路径操作

本例使用 `std.fs` 操作路径，通过 `std.os` 打开和关闭读取句柄。运行需要 `filesystem` 与 `stdout`。可从 `std.fs` 或 `stdlib.fs` 导入，模块身份为 `stdlib.fs`。本页为标准库接口版本 1 的教程草稿。

## 完整示例

在独立工作目录中创建空的 `demo` 子目录，将示例保存为 `walkthrough.xiao`，并在该工作目录运行 `xiao run walkthrough.xiao`。运行结束后，`demo` 为空。

<!-- b3-executable-example -->
```xiao
from std.fs import write_text, list_dir, remove as remove_entry, rename, metadata
from std.os import open_file, read_text, close

write_text("demo/z.txt", "hello", overwrite = false)
write_text("demo/a.txt", "other", overwrite = false)
for name in list_dir("demo")
    print(name)

try
    write_text("demo/z.txt", "ignored", overwrite = false)
catch failure as ResourceError
    print(error_code(failure))

rename("demo/z.txt", "demo/m.txt", overwrite = false)
info = metadata("demo/m.txt")
print(info["kind"])
print(info["size"])
handle = open_file("demo/m.txt")
try
    print(read_text(handle))
finally
    close(handle)

remove_entry("demo/m.txt")
remove_entry("demo/a.txt")
```

```text
a.txt
z.txt
FS_EXISTS
1
5
hello
```

枚举只返回直接子项的名称，按 UTF-8 字节排序。`metadata` 的 `kind=1` 表示文件，`size=5` 是文本的 UTF-8 字节数。示例在删除前关闭句柄。[源码夹具](../../../tests/fixtures/docs/fs/tutorial.xiao) · [独立黄金](../../../tests/fixtures/docs/fs/tutorial.stdout)

## 路径与错误

- `write_text(str path, str text, bool overwrite) -> none` 将 UTF-8 文本写入指定路径。
- `list_dir(str path) -> [str]` 返回调用者拥有的名称数组。
- `remove(str path) -> none` 删除指定的文件、链接或空目录。
- `rename(str source, str destination, bool overwrite) -> none` 移动目录项，由 `overwrite` 控制是否覆盖。
- `metadata(str path) -> dict<str, int>` 返回路径末段本身的 `kind`、`size` 和 `modified_ms`。

相对路径以进程工作目录为基准，路径权限、中间链接和 `..` 遵循宿主规则。写入按目标同目录原子提交，`overwrite = false` 遇到已有目录项报 `FS_EXISTS`。每条路径最多 4,096 字节，文本最多 8 MiB。枚举最多返回 1,024 项，每项最多 4,096 字节，名称合计最多 65,536 字节。超限报 `FS_LIMIT_EXCEEDED`。宿主 I/O 失败报 `FS_IO_FAILED`，宿主无法提供需要的原子语义时报 `FS_UNSUPPORTED`。`FS_TIMEOUT` 表示 10 秒操作期限已到，运行取消沿执行控制通道交付。[资源与错误表](../../DevDocs/assets/20o-b3/entry-20261123-b3-0c/contract-draft.md)
