# JSON 教程草案

用 `std.json` 解析内存文本，通过同一个 `json_value` 读取字段、构造布尔值并更新数组。读取数字原文可以保留 `9007199254740993`。数组从 0 开始，`kind` 可识别数组里的 null，`table_has` 可判断表键是否存在。用 `stdlib.json` 导入同一模块也得到相同结果。 [冻结契约](../../../../20o-b4-0-freeze.md)

```xiao
import std.json as json

document = json.parse("{\"city\":\"雪\",\"exact\":9007199254740993,\"items\":[null,true]}")
items = json.table_get(document, "items")
updated_items = json.array_push(items, json.new_bool(false))
updated = json.table_set(document, "items", updated_items)

print(json.kind(document))
print(json.as_string(json.table_get(document, "city")))
print(json.number_text(json.table_get(document, "exact")))
print(json.kind(json.array_get(items, 0)))
print(json.table_has(document, "missing"))
print(json.stringify(document))
print(json.stringify(updated))

try
    json.parse("{\"a\":1,\"a\":2}")
catch failure as TypeError
    print(error_code(failure))
```

下面是候选程序的完整 stdout。退出码预期为 0，stderr 为空。

```text
table
雪
9007199254740993
null
false
{"city":"雪","exact":9007199254740993,"items":[null,true]}
{"city":"雪","exact":9007199254740993,"items":[null,true,false]}
JSON_DUPLICATE_KEY
```

`array_push` 和 `table_set` 返回新值，因此两次序列化分别显示更新前后的内容。解析重键时，`error_code` 返回稳定身份。源代码可以用 `try/catch` 处理这些值错误。

解析输入最多 1 MiB，容器最多 64 层，每个值最多 65,536 个节点。解析和序列化处理 UTF-8 内存文本，模块所需能力掩码为 0。示例的 `print` 需要 stdout。Windows、Linux 和 macOS 的输出按同一份 UTF-8/LF 黄金核对。 [限额与错误](../../../../20o-b4-0-freeze.md#五限额错误与原子性)

候选源码和 stdout 独立存放。计划正式夹具路径为 `tests/fixtures/docs/json/tutorial.xiao` 与 `tests/fixtures/docs/json/tutorial.stdout`。VM 和原生 O0/O3 的精确入口均为 `planned`。 [候选源码](../candidates/tests/fixtures/docs/json/tutorial.xiao) · [stdout 黄金](../candidates/tests/fixtures/docs/json/tutorial.stdout) · [入口矩阵](../tutorials.json)
