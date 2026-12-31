---
id: library.yaml
title: 解析单文档 YAML
status: draft
audience: learner
module: stdlib.yaml
stage: 26.YAML
version: "0.1.0"
related:
  - README.md
  - json.md
  - toml.md
  - ../../DevDocs/26-yaml.md
---

# 解析单文档 YAML

用 `std.yaml` 读取内存中的配置文本，再用 `std.json` 查询字段。无需安装包。含该模块的 Xiao 0.1.0 工具链（Runtime ABI 1.26、标准库接口 1）支持 VM、`.xar` 归档及 LLVM 原生 O0/O3 构建。`std.yaml` 与 `stdlib.yaml` 均可整模块导入，也可用 `from std.yaml import parse` 或 `from stdlib.yaml import parse` 直接调用。`import day1` 不包含 YAML。

## 完整示例

运行 `xiao run tests/fixtures/docs/yaml/tutorial.xiao`。示例读取第一个服务器的第二个端口，并演示如何识别重复键。

```xiao
import std.yaml as yaml
import std.json as json

source = "---\nservers:\n  - host: '雪'\n    ports: [80, 443] # TCP\n    enabled: true\nmode: on\n"
document = yaml.parse(source)
server = json.array_get(json.table_get(document, "servers"), 0)
ports = json.table_get(server, "ports")
print(json.as_string(json.table_get(server, "host")))
print(json.number_text(json.array_get(ports, 1)))
print(json.as_bool(json.table_get(server, "enabled")))
print(json.kind(json.table_get(document, "mode")))
print(json.stringify(document))

try
    yaml.parse("name: one\n'name': two")
catch failure as TypeError
    print(error_code(failure))
```

预期退出码 0。CLI 可能在标准错误中报告缓存状态和 `catch` 变量的 `X06-LIFETIME-005` 动态检查警告。完整标准输出为：

```text
雪
443
true
string
{"mode":"on","servers":[{"enabled":true,"host":"雪","ports":[80,443]}]}
JSON_DUPLICATE_KEY
```

## 读取结果

唯一对外约定的入口是 `parse(str text) -> json_value`。它不消耗输入，成功返回当前 Runtime 线程拥有的不可变值，失败不交付部分结果。解析只做内存计算，能力掩码为 0；示例中的 `print` 另需 stdout。首版不提供 YAML 写出或格式保留。

- 映射是 `table`。键一律为非空字符串，解码后逐字判重。用 `json.table_has` 区分缺键与 null，用 `table_get` 读取，`table_len` 和 `table_key_at` 按 UTF-8 字节序枚举。
- 序列是 `array`，用 `json.array_len` 和从 0 开始的 `json.array_get` 访问。`json.kind` 还能识别 `string`、`number`、`bool` 和 `null`。数字用 `json.number_text` 取原文，不经过浮点舍入。
- 标量采用接近 YAML 1.2 的 JSON 风格子集，不做 YAML 1.1 的隐式布尔或八进制转换。只有小写 `true`、`false`、`null` 和完整 JSON 十进制数字自动定型。支持负号、小数和指数，如 `-0`、`1.20E-03`。`yes`、`on`、`True`、`~`、`012`、`+2`、`0xFF`、`.inf` 和日期都是字符串；加引号也总是字符串。

## 输入边界

- 单个根可以是任意值。开头可有一行顶格的 `---`，允许空行和注释。空文档、只有注释、块中未给值的 `key:` 或 `-` 产生 null。行首或空格后的 `#` 引出注释；引号内的 `#` 和 `a#b` 中的 `#` 是文本。单行 flow 只能在最外层闭合后加注释。
- 根顶格，同级对齐，子块必须增加空格缩进。块映射的 `:`、序列的 `-` 后接空格或行尾，支持 `- name: value`。`k:v` 在块中是普通文本。可嵌套单行 `[a, b]` 和 `{key: value}`。flow 的普通键用后接空格的冒号分隔，也允许 `{key:[1]}` 和 `{key:{}}` 这样的紧凑容器值。键内的冒号可保留，例如 `{a:b: 2}` 的键为 `a:b`。标量值紧跟分隔冒号时，请给键加引号，例如 `{"key":1}`。flow 不接受空项、缺值、尾逗号或跨行。
- 单引号中用 `''` 表示一个单引号，反斜杠是普通字符。双引号采用 JSON 转义，包括 `\n`、`\t`、`\uXXXX` 和正确配对的代理项。支持 Unicode、LF、CRLF、尾随空格及无末尾换行。拒绝原文中的 tab、裸 CR、BOM、其余 C0/C1 控制字符、DEL、U+2028、U+2029、U+FFFE 和 U+FFFF。
- 不支持多文档、`...` 结束标记、指令、复杂键、块标量 `|` / `>`、多行字符串或续行。拒绝锚点 `&`、别名 `*`、标签 `!` 和未加引号的合并键 `<<`，不展开引用，不构造任意对象，也不执行代码。要保存这些标记本身，请给字符串加引号。

## 错误与限额

用 `catch` 和 `error_code` 判断错误，不匹配本地化消息。当前复用 [JSON](json.md) 的错误身份。若诊断含字节位置，它可能指向转换后的 JSON，不是原始 YAML 行列。

| 类别 | 错误码 | 原因及处理 |
| --- | --- | --- |
| `TypeError` | `JSON_SYNTAX` | 语法、缩进、空键、转义或不支持的构造。检查引号、空格与单文档边界。 |
| `TypeError` | `JSON_DUPLICATE_KEY` | 同表有重复的解码键。删除或改名，不会静默覆盖。 |
| `ResourceError` | `DATA_INPUT_LIMIT_EXCEEDED` | 原文或转换后的紧凑 JSON 超过 1,048,576 UTF-8 字节。引号与转义可能使结果变长，请拆分配置。 |
| `ResourceError` | `DATA_DEPTH_LIMIT_EXCEEDED`、`DATA_NODE_LIMIT_EXCEEDED` | 展平超过 64 层的容器，或减少超过 65,536 个的值节点。块与 flow 合计，根容器计一层，键不算节点。 |
| `ResourceError` | `DATA_STRING_LIMIT_EXCEEDED`、`DATA_NUMBER_LIMIT_EXCEEDED` | 单个解码字符串或键最多 262,144 字节；单个数字最多 256 ASCII 字节。 |

共享值树的字符串、键和数字文本总长仍受 1,048,576 字节配额约束。当前解析路径先检查转换后的 JSON 字节数，该数值包含整个值树载荷。

静态传参类型不符报 `X04-TYPE-002`。草稿尚未承诺完整 YAML 兼容性或稳定扩展接口。后续用法见 [JSON 查询与更新](json.md) 和 [TOML 转换](toml.md)。[源码夹具](../../../tests/fixtures/docs/yaml/tutorial.xiao) · [输出黄金](../../../tests/fixtures/docs/yaml/tutorial.stdout) · [设计与验证范围](../../DevDocs/26-yaml.md)
