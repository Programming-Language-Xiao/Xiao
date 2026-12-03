---
id: library.fractions
title: 精确分数
status: verified
audience: learner
module: stdlib.fractions
stage: 20O-B5
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/20o-b5-0-freeze.md
---

# 精确分数

用 `std.fractions` 计算精确比例。构造会约分并把符号放到分子，再通过显式入口转成十进制或允许舍入的二进制浮点数。

## 完整示例

使用带有 B5 数值库（Runtime ABI 1.22）的工具链，在仓库根执行下列示例。示例也可用 `stdlib.fractions` 和 `stdlib.decimal` 导入同一组模块。

```powershell
xiao run tests/fixtures/docs/fractions/tutorial.xiao
```

<!-- b5-executable-example -->
```xiao
import std.fractions as frac
import std.decimal as dec

ratio = frac.make(lint(6), lint(-8))
print(frac.format(ratio))
print(frac.format(frac.add(ratio, frac.make(lint(1), lint(2)))))

two_thirds = frac.make(lint(2), lint(3))
print(dec.format(frac.to_decimal(two_thirds, 5, "half_even")))
print(frac.to_float_lossy(frac.make(lint(1), lint(8))))

try
    frac.make(lint(1), lint(0))
catch failure as ArithmeticError
    print(error_code(failure))
```

预期退出码为 0，stderr 为空，stdout 如下。

<!-- b5-expected-stdout -->
```text
-3/4
-1/4
0.66667
0.125
X06-RUNTIME-013
```

`1/8` 可以由 `float` 精确表示。其他分数可能舍入，例如 `1/3`。需要限制十进制有效位数时用 `to_decimal`。约分后的分子和分母各可存 4,096 位，零分母会提前交付固定错误。

[B5-0 契约](../../DevDocs/20o-b5-0-freeze.md) · [冻结 stdout](../../../tests/fixtures/docs/fractions/tutorial.stdout) · [B5D 验收](../../DevDocs/assets/20o-b5/entry-20261203-b5d/README.md)
