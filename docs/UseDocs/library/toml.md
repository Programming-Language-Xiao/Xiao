---
id: library.toml
title: 解析和转换 TOML
status: verified
audience: learner
module: stdlib.toml
stage: 20O-B4
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b4-0-freeze.md
---

# 解析和转换 TOML

用 `stdlib.toml` 解析 TOML 1.0 文档，再用 `std.json` 查询共享的 `json_value`。示例读取表数组的第二项，将十六进制端口读为十进制文本，并检查 TOML 往返后的值。也可通过 `std.toml`、`stdlib.json` 导入。

## 完整示例

将示例保存为 `demo.xiao`，再执行 `xiao run demo.xiao`。

<!-- b4-executable-example -->
```xiao
import stdlib.toml as toml
import std.json as json

document = toml.parse("name = '雪'\nport = 0x1f90\nratio = +1_2.300E+02\n[[servers]]\nhost = 'one'\n[[servers]]\nhost = 'two'\n")
servers = json.table_get(document, "servers")
second = json.array_get(servers, 1)
encoded = toml.stringify(document)

print(json.as_string(json.table_get(second, "host")))
print(json.number_text(json.table_get(document, "port")))
print(json.number_text(json.table_get(document, "ratio")))
print(json.equal(document, toml.parse(encoded)))
print(json.stringify(document))

try
    toml.parse("when = 2026-12-01")
catch failure as TypeError
    print(error_code(failure))

try
    toml.stringify(json.parse("{\"value\":null}"))
catch failure as TypeError
    print(error_code(failure))
```

预期退出码为 0，标准错误为空。完整标准输出如下。

```text
two
8080
12.300E+02
true
{"name":"雪","port":8080,"ratio":12.300E+02,"servers":[{"host":"one"},{"host":"two"}]}
TOML_UNSUPPORTED_DATETIME
TOML_UNREPRESENTABLE_VALUE
```

TOML 整数统一存为十进制文本。有限浮点 `ratio` 在去掉前置正号和分隔下划线后保留小数和指数拼写。写出时按键序逐行输出根表，子表写成内联表。

裸日期引发 `TypeError/TOML_UNSUPPORTED_DATETIME`。要保留日期文本，可写成 `when = "2026-12-01"`。转成 TOML 要求输入是表根。表含 null 或超出 TOML 表示范围的数字时，`stringify` 报 `TOML_UNREPRESENTABLE_VALUE`。

解析接收最多 1 MiB 的 UTF-8 文本。容器最多 64 层（包括根表），展开后的值最多 65,536 个节点（包括隐式表和表数组中的表）。模块处理内存中的文本和值，所需能力掩码为 0。示例中的 `print` 需要 stdout 能力。 [冻结限额与错误](../../DevDocs/20o-b4-0-freeze.md#五限额错误与原子性) · [源码夹具](../../../tests/fixtures/docs/toml/tutorial.xiao) · [输出黄金](../../../tests/fixtures/docs/toml/tutorial.stdout)
