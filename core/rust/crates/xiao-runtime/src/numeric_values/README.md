# B5A 数值 Runtime 内核

本目录提供 decimal 与 fraction 的不可变值。Runtime 线程以强句柄持有载荷，运算借读输入，
安全点通过后交付拥有的结果。类型标签用于 Rust 对象头。调用方通过回调提供本次运行的取消和截止检查。

## 文件职责

| 文件 | 职责 |
| --- | --- |
| [mod.rs](mod.rs) | 值载荷、分量位数检查、受控分配和公共错误通道。 |
| [decimal.rs](decimal.rs) | 规范系数与 scale、精确运算、显式有效位和定点舍入、B2 转换及 FNV-1a-64。 |
| [fractions.rs](fractions.rs) | 正分母、交叉约分、整数比运算以及对 decimal 和 binary64 的显式转换。 |
| [integer.rs](integer.rs) | 有界整数幂、缩放以及商余舍入。 |
| [text.rs](text.rs) | ASCII 语法、B2 输入接纳与带安全点的文本写出。 |
| [tests.rs](tests.rs) | 逐项核对冻结错误和配额、舍入边界、别名释放、失败回收及安全点间隔。 |

## 工程期

B5A 提供 26 个 Rust 操作，供 B5C 连接语言静态签名、VM 与原生输出槽。
[冻结契约](../../../../../../docs/DevDocs/20o-b5-0-freeze.md)
