---
id: library.regex
title: Unicode 正则表达式
status: verified
audience: learner
module: stdlib.regex
stage: 20O-B6
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b6-0-freeze.md
---

# Unicode 正则表达式

用一条模式提取「名称=编号」，再把记录里的名称和编号调换。编译得到的 `regex_program` 可在当前 Runtime 线程内复用。

`find` 返回从零开始的 Unicode 标量半开区间。开头的 🙂 占一个位置。Xiao 字符串中用 `\\p{L}` 匹配 Unicode 字母，`captures` 按组号返回各组区间。第 0 组表示整次匹配，缺席组为 `[-1,-1]`。

## 完整示例

使用带 Runtime ABI 1.23 的工具链，从仓库根执行示例。`stdlib.regex` 是同一模块的完整导入路径。

```powershell
xiao run tests/fixtures/docs/regex/tutorial.xiao
```

<!-- b6-source -->
```xiao
import std.regex as rx

program = rx.compile("(\\p{L}+)=([0-9]+)")
source = "🙂猫=42"
span = rx.find(program, source)
print(span[0])
print(span[1])
groups = rx.captures(program, source)
print(groups[2])
print(groups[3])
print(groups[4])
print(groups[5])
print(rx.is_full_match(program, "猫=42"))
print(rx.is_full_match(program, source))
print(rx.replace_all(program, "猫=42 Ω=7", "${2}:${1}$$"))
print(rx.replace_all(rx.compile(""), "猫🙂", "-"))

try
    rx.compile("(a+)+")
catch failure as Error
    print(error_code(failure))
```

以下标准输出以 UTF-8/LF 逐字核对。示例退出 0，标准错误为空。 [源码](../../../tests/fixtures/docs/regex/tutorial.xiao) · [输出黄金](../../../tests/fixtures/docs/regex/tutorial.stdout)

<!-- b6-stdout -->
```text
1
5
1
2
3
5
true
false
42:猫$ 7:Ω$
-猫-🙂-
REGEX_UNSUPPORTED_SYNTAX
```

## 调用边界

- `compile(pattern)` 接纳冻结方言并返回程序。反向引用、环视和嵌套量词会触发 `REGEX_UNSUPPORTED_SYNTAX`，其余模式语法错误走 `REGEX_INVALID_PATTERN`。
- `find(program, text)` 和 `captures(program, text)` 未命中时返回空数组。`is_full_match(program, text)` 判断整串是否命中。
- `replace_all(program, text, replacement)` 用 `${0}` 引用整次匹配，用 `${n}` 引用编号分组，用 `$$` 输出一个美元符号。空命中后前进一个标量。非法模板在搜索前触发 `REGEX_INVALID_REPLACEMENT`。
- 模式最多 4,096 字节，待查文本最多 262,144 字节，替换模板最多 8,192 字节。替换最多命中 1,024 次且结果最多 1,048,576 字节。超出预算触发 `REGEX_LIMIT_EXCEEDED`。

完整签名、检查顺序及资源预算以冻结契约为准。 [B6-0 冻结契约](../../DevDocs/20o-b6-0-freeze.md) · [平台验收](../../DevDocs/assets/20o-b6/entry-20261203-b6d/README.md)
