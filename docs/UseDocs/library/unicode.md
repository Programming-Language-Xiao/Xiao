---
id: library.unicode
title: Unicode 分类和大小写
status: draft
audience: learner
module: stdlib.unicode
stage: "26"
version: "0.1.0"
related:
  - README.md
  - text.md
  - regex.md
  - ../../DevDocs/26-unicode.md
---

# Unicode 分类和大小写

想知道某个字符是字母、数字还是标点时，先用 `str` 的下标取出一个 Unicode 标量。`std.unicode` 和 `stdlib.unicode` 是同一个模块。此页是草稿，请显式导入。
适用版本为 Xiao `0.1.0`、Runtime ABI `1.25`、标准库接口 `1`。

## 完整示例

从仓库根运行 `xiao run tests/fixtures/docs/unicode/tutorial.xiao`。示例的 `print` 需要标准输出能力，模块计算本身不需要能力。

```xiao
import std.unicode as u

word = "e" + chr(769) + "😀"
count = 0
for character in word
    count = count + 1
print(count)
print(u.category(word[0]))
print(u.is_mark(word[1]))
print(u.is_symbol(word[2]))
print(u.is_letter("汉"))
print(u.is_number("Ⅷ"))
print(u.is_punctuation("。"))
print(u.is_space(chr(160)))
print(u.is_control("\t"))
print(u.upper("Straße"))
small = u.lower("İΣ")
print(int(small[1]))
print(small[2])
```

下面是标准输出。CLI 的诊断和运行摘要单独写到标准错误。

```text
3
Ll
true
true
true
true
true
true
true
STRASSE
775
σ
```

`word` 的三个位置从 0 开始。前两个是 `e` 和组合重音 U+0301，看起来像一个字，第三个是一个补充平面标量。下标不是 UTF-8 字节偏移，也不是屏幕字符宽度。先确认下标有效再取值；遍历可直接用 `for c in word`。

## 判断单个标量

`category(str value) -> str` 返回 Unicode 17.0 的双字母 General_Category，共 29 类，例如 `Lu`、`Ll`、`Lo`、`Mn`、`Nd`、`So`。空串或多个标量返回 `""`，所有判断都返回 `false`。未分配标量和 U+FDD0、U+10FFFF 等非字符都是 `Cn`，私用标量是 `Co`。有效 `str` 只包含 Unicode 标量，代理码点类别 `Cs` 不可达。

以下函数都接收 `str value`，返回 `bool`：

| 函数 | 为真时 |
| --- | --- |
| `is_letter` | L 类字母，含汉字 |
| `is_number` | N 类数，包括十进制数字、罗马数字和上标数。只要十进制数字可检查 `category` 是否为 `Nd` |
| `is_mark` | M 类标记，如组合重音 |
| `is_punctuation` | P 类标点，含下划线 |
| `is_symbol` | S 类符号，含货币、数学符号及部分 emoji |
| `is_control` | `Cc` 控制字符，不含 `Cf` 格式字符 |
| `is_space` | Unicode White_Space：Z 类分隔符、U+0009 至 U+000D、U+0085。制表符同时也是控制字符 |

## 转换整串

`lower(str text) -> str` 和 `upper(str text) -> str` 逐标量应用无条件完整映射，空串仍为空串，不修改输入。`ß` 大写为 `SS`；`İ` 小写为 `i` 加 U+0307，即十进制 775。结果可能变长，需重新计算下标；来回转换不能保证还原。长文本仍受运行时资源预算约束，未增加模块错误码。

不按语言环境或上下文调整，`lower("ΟΣ")` 得到 `οσ`。首版不做标题大小写、大小写折叠、全半角互转、规范化或字素分割。只处理 ASCII 请用 [text](text.md)；匹配模式见 [regex](regex.md)，其字符数据仍为 Unicode 16.0，新分配字符可能有差异。

## 错误与原生构建

| 错误码 | 触发条件与处理 |
| --- | --- |
| `X04-TYPE-002` | 传入非 `str` 参数，编译器拒绝调用。请传入字符串。 |
| `X06-RUNTIME-012` | 用 `chr` 构造负数、代理码点或大于 U+10FFFF 的值时，`chr` 拒绝该值。请先验证码点范围。 |

在 LLVM 原生构建中，`import std.text as t` 可能因既有的 `contains_char` 动态值槽限制失败。需要混用时，可选择导入所用的函数，例如 `from std.text import length`，再用 `length(u.upper("ß"))` 得到 `2`。
