# B5 数值 Runtime 内核

本目录提供 decimal、fraction、浮点统计和随机状态。Runtime 线程以强句柄持有不可变值，运算借读输入，
安全点通过后交付拥有的结果。类型标签用于 Rust 对象头。调用方通过回调提供本次运行的取消和截止检查。

## 文件职责

| 文件 | 职责 |
| --- | --- |
| [mod.rs](mod.rs) | 值载荷、分量位数检查、受控分配和公共错误通道。 |
| [decimal.rs](decimal.rs) | 规范系数与 scale、精确运算、显式有效位和定点舍入、B2 转换及 FNV-1a-64。 |
| [fractions.rs](fractions.rs) | 正分母、交叉约分、整数比运算以及对 decimal 和 binary64 的显式转换。 |
| [integer.rs](integer.rs) | 有界整数幂、缩放以及商余舍入。 |
| [binary64.rs](binary64.rs) | 精确比值的最近偶数舍入，包含供标准差使用的整数根和平方中点比较。 |
| [statistics.rs](statistics.rs) | 算法版本 1。按最小次正规单位精确归约，排序借读输入并使用两份紧凑缓冲区。 |
| [random.rs](random.rs) | 非加密 `splitmix64-v1`。按显式无符号 64 位状态推进，读取可按种子重放。 |
| [text.rs](text.rs) | ASCII 语法、B2 输入接纳与带安全点的文本写出。 |
| [tests.rs](tests.rs) | 逐项核对冻结错误和配额、舍入边界、别名释放、失败回收及安全点间隔。 |
| [statistics_tests.rs](statistics_tests.rs) · [random_tests.rs](random_tests.rs) | 位级冻结向量、精确误差界与受控失败重试。 |

## 工程期

B5A 与 B5B 共提供 35 个 Rust 操作，供 B5C 连接语言静态签名、VM 与原生输出槽。
[冻结契约](../../../../../../docs/DevDocs/20o-b5-0-freeze.md)
