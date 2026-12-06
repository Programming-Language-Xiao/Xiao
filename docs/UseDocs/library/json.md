---
id: library.json
title: 解析和更新 JSON
status: verified
audience: learner
module: stdlib.json
stage: 20O-B4
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b4-0-freeze.md
---

# 解析和更新 JSON

用 `std.json` 解析内存文本，通过 `json_value` 读取字段、构造布尔值和更新数组。`number_text` 保留 `9007199254740993` 的十进制拼写。数组从 0 开始，`kind` 可识别 null，`table_has` 可判断表键是否存在。`stdlib.json` 是同一模块的完整导入路径。

## 完整示例

将示例保存为 `demo.xiao`，再执行 `xiao run demo.xiao`。

<!-- b4-executable-example -->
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

预期退出码为 0，标准错误为空。完整标准输出如下。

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

`array_push` 和 `table_set` 返回新值。两次 `stringify` 分别输出更新前和更新后的内容，表键按 UTF-8 字节排序。解析遇到同表重键时产生 `TypeError/JSON_DUPLICATE_KEY`，可通过 `error_code` 读取。

解析接收最多 1 MiB 的 UTF-8 文本。容器最多 64 层，展开后的值最多 65,536 个节点。模块处理内存中的文本和值，所需能力掩码为 0。示例中的 `print` 需要 stdout 能力。 [冻结限额与错误](../../DevDocs/20o-b4-0-freeze.md#五限额错误与原子性) · [源码夹具](../../../tests/fixtures/docs/json/tutorial.xiao) · [输出黄金](../../../tests/fixtures/docs/json/tutorial.stdout)
