# 分数教程草案

用 `std.fractions` 计算精确比例。构造会约分并把符号放到分子，再通过显式入口转成十进制或允许舍入的二进制浮点数。 [B5-0 契约](../../../../20o-b5-0-freeze.md)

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

预期 stdout 如下。程序退出 0，stderr 为空。

```text
-3/4
-1/4
0.66667
0.125
X06-RUNTIME-013
```

`1/8` 可以由 `float` 精确表示。其他分数可能舍入，例如 `1/3`。需要限制十进制有效位数时用 `to_decimal`。约分后的分子和分母各可存 4,096 位，零分母会提前交付固定错误。

两种导入形式均进入 B5D 的 VM、原生 O0/O3 验收。候选语法和黄金由 B5-0 核对，产品执行待接线。正式路径为 `tests/fixtures/docs/fractions/tutorial.xiao` 和 `tests/fixtures/docs/fractions/tutorial.stdout`。 [候选源码](../candidates/tests/fixtures/docs/fractions/tutorial.xiao) · [stdout 黄金](../candidates/tests/fixtures/docs/fractions/tutorial.stdout) · [验收矩阵](../tutorials.json)
