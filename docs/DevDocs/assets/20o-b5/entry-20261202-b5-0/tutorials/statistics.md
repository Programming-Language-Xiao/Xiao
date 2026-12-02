# 浮点统计教程草案

用 `std.statistics` 对一组浮点观测值求均值和中位数。计算方差或标准差时，通过 `sample` 明确指定总体或样本口径。 [B5-0 契约](../../../../20o-b5-0-freeze.md)

```xiao
import std.statistics as stats

values = [1.0, 2.0, 3.0, 4.0]
print(stats.mean(values))
print(stats.median(values))
print(stats.variance(values, sample = false))
print(stats.variance([1.0, 2.0, 3.0], sample = true))
print(stats.stddev([1.0, 3.0], sample = false))

try
    stats.mean([])
catch failure as Error
    print(error_code(failure))

try
    stats.variance([1.0], sample = true)
catch failure as TypeError
    print(error_code(failure))
```

预期 stdout 如下。程序退出 0，stderr 为空。

```text
2.5
2.5
1.25
1
1
STATISTICS_EMPTY
X06-RUNTIME-012
```

总体方差除以 `n`，样本方差除以 `n-1`，因此样本至少需要两项。四个浮点入口接收最多 65,536 个有限 `float`。所有输出按 binary64 最近值、同距取偶一次舍入。均值和中位数可用于一个元素的数组。

两种导入形式均进入 B5D 的 VM、原生 O0/O3 验收。候选语法和黄金由 B5-0 核对，产品执行待接线。正式路径为 `tests/fixtures/docs/statistics/tutorial.xiao` 和 `tests/fixtures/docs/statistics/tutorial.stdout`。 [候选源码](../candidates/tests/fixtures/docs/statistics/tutorial.xiao) · [stdout 黄金](../candidates/tests/fixtures/docs/statistics/tutorial.stdout) · [验收矩阵](../tutorials.json)
