# TOML 教程草案

用 `stdlib.toml` 读内存中的 TOML 文档，用 `std.json` 查询同一个 `json_value`。示例读取表数组的第二项，将十六进制端口读为十进制 token，并检查序列化再解析后的值。也可通过 `std.toml`、`stdlib.json` 导入。 [冻结契约](../../../../20o-b4-0-freeze.md)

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

下面是候选程序的完整 stdout。退出码预期为 0，stderr 为空。

```text
two
8080
12.300E+02
true
{"name":"雪","port":8080,"ratio":12.300E+02,"servers":[{"host":"one"},{"host":"two"}]}
TOML_UNSUPPORTED_DATETIME
TOML_UNREPRESENTABLE_VALUE
```

`ratio` 输出保留小数及指数拼写，入库时已去掉数值开头的正号和分隔下划线。TOML 子集将裸日期交付为可捕获的值错误。需要保留日期文本时，可写成 `when = "2026-12-01"`。跨格式写入 TOML 时，表中 null 同样交付值错误。

解析输入最多 1 MiB，包含根表在内最多 64 层。每个值最多 65,536 个节点，节点数计入隐式表、表数组和数组中的表。模块所需能力掩码为 0。示例的 `print` 需要 stdout。三个目标按同一份 UTF-8/LF 黄金核对。 [限额与错误](../../../../20o-b4-0-freeze.md#五限额错误与原子性)

候选源码和 stdout 独立存放。计划正式夹具路径为 `tests/fixtures/docs/toml/tutorial.xiao` 与 `tests/fixtures/docs/toml/tutorial.stdout`。VM 和原生 O0/O3 的精确入口均为 `planned`。 [候选源码](../candidates/tests/fixtures/docs/toml/tutorial.xiao) · [stdout 黄金](../candidates/tests/fixtures/docs/toml/tutorial.stdout) · [入口矩阵](../tutorials.json)
