---
id: library.fmt-extensions
title: fmt 模板格式化
status: verified
audience: learner
module: stdlib.fmt
stage: 20O-B6
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b6-0-freeze.md
---

# fmt 模板格式化

用模板对齐文本、切换整数进制并控制浮点小数位。`{{` 和 `}}` 各输出一个花括号。示例用 `界` 居中填充，奇数余量多分给右侧一个位置。

## 完整示例

使用带 Runtime ABI 1.23 的工具链，从仓库根执行示例。`stdlib.fmt` 是同一模块的完整导入路径。

```powershell
xiao run tests/fixtures/docs/fmt/extensions.xiao
```

<!-- b6-source -->
```xiao
import std.fmt as fmt

print(fmt.format_text("{{{:界^6s}}}", "猫"))
print(fmt.format_integer("{:0>6X}", 255))
minimum = -9223372036854775807 - 1
print(fmt.format_integer("{:x}", minimum))
print(fmt.format_float("{:.1f}", 1.25) + " / " + fmt.format_float("{:.2f}", -0.0))

try
    fmt.format_text("}", "猫")
catch failure as Error
    print(error_code(failure))
```

以下标准输出以 UTF-8/LF 逐字核对。示例退出 0，标准错误为空。 [源码](../../../tests/fixtures/docs/fmt/extensions.xiao) · [输出黄金](../../../tests/fixtures/docs/fmt/extensions.stdout)

<!-- b6-stdout -->
```text
{界界猫界界界}
0000FF
-8000000000000000
1.2 / -0.00
FMT_INVALID_TEMPLATE
```

## 调用边界

- `format_text(template, value)` 用 `s` 保留字符串，宽度按 Unicode 标量计算，默认左对齐。
- `format_integer(template, value)` 用 `d/b/o/x/X` 选择进制，默认十进制右对齐，各进制保留负号。
- `format_float(template, value)` 用 `f` 格式化有限浮点数，默认六位小数和右对齐。精度范围 0～17，按最近偶数舍入并保留负零。
- 模板最多 32 个字段，均使用同一实参。模板、文本实参、结果分别限 8,192、65,536、262,144 UTF-8 字节，宽度限 65,536 个标量。错误按模板结构、格式项、非有限值和资源预算报告。
- B1 的填充和整数进制入口见原教程。 [文本宽度与整数格式](fmt.md)

完整签名、检查顺序及资源预算以冻结契约为准。 [B6-0 冻结契约](../../DevDocs/20o-b6-0-freeze.md) · [平台验收](../../DevDocs/assets/20o-b6/entry-20261203-b6d/README.md)
