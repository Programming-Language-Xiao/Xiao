---
id: library.decimal
title: 精确十进制
status: verified
audience: learner
module: stdlib.decimal
stage: 20O-B5
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b5-0-freeze.md
---

# 精确十进制

用 `std.decimal` 解析金额、加上以最小货币单位保存的整数，再显式指定除法的有效位数与舍入方向。`format` 输出可精确解析回原值的规范文本。

## 完整示例

使用带有 B5 数值库（Runtime ABI 1.22）的工具链，在仓库根执行下列示例。`stdlib.decimal` 是同一模块的完整导入路径。

```powershell
xiao run tests/fixtures/docs/decimal/tutorial.xiao
```

<!-- b5-executable-example -->
```xiao
import std.decimal as dec

price = dec.parse("1.2500")
fee = dec.from_lint(lint(75), 2)
print(dec.format(dec.add(price, fee)))
print(dec.format(dec.div(dec.parse("1"), dec.parse("3"), 6, "half_even")))

tie = dec.parse("1.245")
print(dec.format(dec.round(tie, 3, "half_even")))
print(dec.format(dec.round(tie, 3, "half_up")))
print(dec.format(dec.quantize(dec.parse("1.2451"), 2, "half_even")))
print(dec.equal(price, dec.parse("1.25")))

try
    dec.round(price, 0, "half_even")
catch failure as TypeError
    print(error_code(failure))
```

预期退出码为 0，stderr 为空，stdout 如下。

<!-- b5-expected-stdout -->
```text
2
0.333333
1.24
1.25
1.25
true
X06-RUNTIME-012
```

`from_lint` 的 `scale=2` 表示整数系数乘以 10⁻²。`round` 按有效数字舍入，`quantize` 按小数位置的步长舍入。每次调用独立传入舍入参数，`format` 输出会省去末尾零。有效位数接收 1～4,096，非法精度可通过 `error_code` 处理。

[B5-0 契约](../../DevDocs/20o-b5-0-freeze.md) · [冻结 stdout](../../../tests/fixtures/docs/decimal/tutorial.stdout) · [B5D 验收](../../DevDocs/assets/20o-b5/entry-20261203-b5d/README.md)
