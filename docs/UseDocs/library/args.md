---
id: library.args
title: 程序参数
status: verified
audience: learner
module: stdlib.args
stage: 20O-B3-2
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/assets/20o-b3/entry-20261123-b3-0b/contract-draft.md
---

# 程序参数

`std.args` 提供运行快照中的程序名和参数。读取需要 `process` 能力，示例的打印需要 `stdout`。可从 `std.args` 或 `stdlib.args` 导入，模块身份为 `stdlib.args`。本页为标准库接口版本 1 的教程草稿。

## 完整示例

将示例保存为 `demo.xiao`，以该文件名运行。下面用 Bash 传入空参数、含空格的参数和重复值。第一个 `--` 分隔运行命令与程序参数。原生直启时，首行显示宿主传入的程序名。

```bash
xiao run demo.xiao -- "" "two words" -- again again
```

<!-- b3-executable-example -->
```xiao
from std.args import program_name, argv

print("program=" + program_name())
copy = argv()
array_push(copy, "local")
for value in argv()
    print("[" + value + "]")
```

```text
program=demo.xiao
[]
[two words]
[--]
[again]
[again]
```

示例改动第一次返回的数组，再读取快照。第二次读取保留原顺序、空项和重复值。[源码夹具](../../../tests/fixtures/docs/args/tutorial.xiao) · [运行输入](../../../tests/fixtures/docs/args/tutorial.input.json) · [独立黄金](../../../tests/fixtures/docs/args/tutorial.stdout)

## 获取程序名与参数

`program_name() -> str` 返回程序名，CLI 用运行目标的输入拼写，直接启动原生产物时读取宿主拆分出的 `argv[0]`。嵌入请求省略快照时得到空程序名与空参数数组。`argv() -> [str]` 返回拥有的数组，程序名通过独立入口获取。

最多 1,024 个参数，程序名和每项各最多 4,096 个 UTF-8 字节，合计至多 65,536 字节。读取时缺少 `process` 报 `X06-RUNTIME-026`。非法原生编码或嵌入输入中的 NUL 报 `X09-DRIVER-004`，超预算报 `X09-DRIVER-005`，两者均在执行前退出 2。Windows 使用宿主拆分后的参数，应用启动时校验原始编码。[输入与错误表](../../DevDocs/assets/20o-b3/entry-20261123-b3-0b/contract-draft.md)
