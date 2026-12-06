# 十进制教程草案

用 `std.decimal` 解析金额、加上以最小货币单位保存的整数，再显式指定除法的有效位数与舍入方向。`format` 输出可精确解析回原值的规范文本。 [B5-0 契约](../../../../20o-b5-0-freeze.md)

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

预期 stdout 如下。程序退出 0，stderr 为空。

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

两种导入形式均进入 B5D 的 VM、原生 O0/O3 验收。候选语法和黄金由 B5-0 核对，产品执行待接线。正式路径为 `tests/fixtures/docs/decimal/tutorial.xiao` 和 `tests/fixtures/docs/decimal/tutorial.stdout`。 [候选源码](../candidates/tests/fixtures/docs/decimal/tutorial.xiao) · [stdout 黄金](../candidates/tests/fixtures/docs/decimal/tutorial.stdout) · [验收矩阵](../tutorials.json)
