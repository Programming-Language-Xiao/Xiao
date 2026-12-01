---
id: library.cli
title: 按参数终止符分组
status: verified
audience: learner
module: stdlib.cli
stage: 20O-B3-2
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/assets/20o-b3/entry-20261123-b3-0b/contract-draft.md
---

# 按参数终止符分组

`std.cli` 提供 `split_terminator([str] values) -> [[str]]`，按首个 `--` 将数组拆成两组。分组函数只使用传入的值，示例的打印需要 `stdout`。可从 `std.cli` 或 `stdlib.cli` 导入，模块身份为 `stdlib.cli`。本页为标准库接口版本 1 的教程草稿。

## 完整示例

将示例保存为 `demo.xiao` 后执行 `xiao run demo.xiao`。分组的输入来自示例中的数组。

<!-- b3-executable-example -->
```xiao
from std.cli import split_terminator

groups = split_terminator(values = ["go", "", "--", "--", "next", "next"])
for group in groups
    print("group")
    for value in group
        print("[" + value + "]")

for group in split_terminator(["only"])
    print("group")
    for value in group
        print("[" + value + "]")
```

```text
group
[go]
[]
group
[--]
[next]
[next]
group
[only]
group
```

第一组是首个 `--` 前的值，第二组是其后的值。没有分隔符时第二组为空。每次调用产生两个新数组，保留组内顺序、空项、重复值和字符串中的 NUL。[源码夹具](../../../tests/fixtures/docs/cli/tutorial.xiao) · [独立黄金](../../../tests/fixtures/docs/cli/tutorial.stdout)

## 资源与恢复

参数可按位置或名称传入。输入限 1,024 项，每项 4,096 个 UTF-8 字节，合计 65,536 字节。超限报告 `ResourceError/CLI_LIMIT_EXCEEDED`，两组作为一个结果交付。返回的两组均为字符串数组，函数签名由编译器推导返回类型。工具启动器先分出应用参数，需要应用自行选择分组时再调用本函数。
