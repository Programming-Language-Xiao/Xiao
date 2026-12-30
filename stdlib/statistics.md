# `statistics` 模块

规范源码为 [statistics.xiao](statistics.xiao)。`std.statistics` 与 `stdlib.statistics` 指向同一模块，
标准库接口版本 1。只读一维数组，参数必填，支持位置、命名和选择导入，计算所需能力掩码为 0。

## B1 整数归约（verified）

| 签名 | 行为 |
| --- | --- |
| `sum([int] values) -> int` | 从左到右从 0 累加；空数组为 0；中间溢出立即失败 |
| `min([int] values) -> int` | 数值最小项；空数组失败 |
| `max([int] values) -> int` | 数值最大项；空数组失败 |

最多 65,536 项；先有界预检到上限+1，再开始归约，超限为
`ResourceError / STATISTICS_LIMIT_EXCEEDED`。空 min/max 为 `Error / STATISTICS_EMPTY`；
算术溢出沿用 `ArithmeticError / X06-RUNTIME-009`。产品只读输入，不排序或修改，结果为int；Runtime迭代存储计入内存预算。
算法时间 O(n)、归约状态 O(1)。这三个名称不接受浮点数组。

契约见 [B1 冻结](../docs/DevDocs/20o-b1-freeze-draft.md#37-statistics三项)，
教程见 [整数统计](../docs/UseDocs/library/statistics.md)。

状态升级与实际门禁见[B1-CLOSE收口](../docs/DevDocs/20o-b1-closeout.md)；Runtime ABI1.18、生成器20，产品函数与预算未因状态升级改变。

## 浮点统计

四项 B5 包装以 `stdlib.statistics.float` 登记为 `planned`，调用既有私有 intrinsic 117–120。
三项归约以 `stdlib.statistics.float.reductions` 登记为 `draft`，先由 Xiao 调用 `statistics_mean` 校验原数组的外层类型、项数、元素类型和有限性，再精确归约，
不增加 intrinsic、ABI 符号或能力。

| 签名 | 行为 |
| --- | --- |
| `sum_float([float] values) -> float` | 空数组为正零，非空时按精确和舍入 |
| `min_float([float] values) -> float` | 数值最小项 |
| `max_float([float] values) -> float` | 数值最大项 |
| `mean([float] values) -> float` | 算术均值 |
| `median([float] values) -> float` | 对副本排序，偶数项时精确平均中央两项 |
| `variance([float] values, bool sample) -> float` | 总体除以 n，样本除以 n−1 |
| `stddev([float] values, bool sample) -> float` | 对精确方差求根，独立于方差舍入或溢出 |

上限 65,536 个有限 binary64；除 `sum_float` 外，空数组报 `STATISTICS_EMPTY`。
样本单项、NaN 和正负无穷报 `X06-RUNTIME-012`；最终舍入溢出报 `X06-RUNTIME-009`；
动态传入非数组报 `TypeError / X06-RUNTIME-002`。输入按原索引校验，结果同距取偶，零统一为正零。
中位数耗时 O(n log n)，其余 O(n)。求和只把空集转成正零，非 2 的幂长度会先校验原数组再对补零副本
求一次均值。数组循环按索引借读，临时内存包括长度不超过 65,536 的补零副本和原有 B5 归约暂存。

[B5 冻结四项](../docs/DevDocs/20o-b5-0-freeze.md) · [归约设计与验收](../docs/DevDocs/20o-b5-numeric-libraries-plan.md#26-stdlib-stats) · [浮点教程](../docs/UseDocs/library/statistics.md#b5-浮点统计)
