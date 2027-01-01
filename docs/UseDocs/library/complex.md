---
id: library.complex
title: 复数运算
status: draft
audience: learner
module: stdlib.complex
stage: "26"
version: "0.1.0"
related:
  - README.md
  - cmath.md
  - linalg.md
  - ../../DevDocs/26-complex-linalg.md
---

# 复数运算

## 适用范围与状态

批次 26 草案（draft），面向 Xiao 0.1.0、标准库接口 1 的源码树 VM。`std.complex` 计算两个有限 `float` 分量组成的复数。实数数学仍用 [cmath](cmath.md)。

## 导入与准备

使用包含本批加载器和标准库的工具链。`import std.complex as z` 与 `import stdlib.complex as z` 指向同一官方模块，不需要装包。模块无能力要求，示例的 `print` 需要标准输出。

## 五分钟运行与完整示例

从仓库根运行 `xiao run tests/fixtures/docs/complex/tutorial.xiao`。下例用共轭验证模的平方，并捕获零除。

```xiao
import std.complex as z

v = z.make(3.0, -4.0)
print(z.format(v))
print(z.abs(v))
print(z.format(z.mul(v, z.conj(v))))
print(z.format(z.pow(z.make(0.0, 1.0), 2)))
print(z.arg(v) < 0.0)

try
    z.div(v, z.make(0.0, 0.0))
catch failure as ArithmeticError
    print(error_code(failure))
```

预期输出：

```text
3-4i
5
25+0i
-1+0i
true
COMPLEX_DIV_ZERO
```

## 核心概念与所有权

以下 `Z` 是 `[float]` 的文档简写，固定顺序为 `[实部, 虚部]`，不是类型名。传入 `3.0` 等浮点值。用函数计算，不对数组使用复数运算符。输入只读，产生复数的操作返回新数组，调用方可修改；不要追加第三个元素。

## API

| 签名（参数必填） | 结果 |
| --- | --- |
| `make(float real, float imag) -> Z` | 构造直角坐标复数 |
| `real(Z value) -> float`、`imag(Z value) -> float` | 对应分量 |
| `add(Z left, Z right) -> Z`、`sub(Z left, Z right) -> Z` | 和、左减右 |
| `mul(Z left, Z right) -> Z`、`div(Z left, Z right) -> Z` | 积、左除以右。除法以高精度计算中间结果，再转换为 `float` |
| `conj(Z value) -> Z`、`abs(Z value) -> float` | 共轭、非负模长 |
| `arg(Z value) -> float` | 主幅角近似值，单位为弧度。理论范围 `(-π, π]`，负实轴两种虚部零都取 `π` |
| `pow(Z base, int exponent) -> Z` | 整数幂；零次幂为 `1+0i`，含零的零次幂；负指数先取倒数 |
| `equal(Z left, Z right) -> bool` | 分量精确相等，正负零相等。近似比较可用 `z.abs(z.sub(a, b)) < tolerance` |
| `format(Z value) -> str` | 两个分量按 `str(float)` 显示，零统一显示为 `0`，始终带符号和 `i`；不作序列化格式 |

## 错误与恢复

用 `catch` 和 `error_code` 匹配，避免比较消息。失败不修改输入。

| 类别 / code | 原因与处理 |
| --- | --- |
| `Error / COMPLEX_INVALID_VALUE` | 数组长度不是 2；用 `make` 重建 |
| `ArithmeticError / COMPLEX_DIV_ZERO` | 除数为零或零的负次幂；检查分母或指数 |
| `ArithmeticError / COMPLEX_ARG_ZERO` | 原点没有方向；先判断是否为零 |
| `ArithmeticError / X06-RUNTIME-009` | 非有限分量或运算溢出，检查输入和结果量级 |

## 资源、性能与安全边界

`float` 为 binary64，允许下溢和舍入。模长用比例计算，避免直接平方很大或很小的分量。普通复乘的中间量可能溢出，即使最终数学结果可表示。复除将输入精确提升到 `lfloat`，使用高精度计算两个商，结果范围仍由 binary64 决定。

幅角先计算比值 `t = min(|real|, |imag|) / max(|real|, |imag|)`。`t ≤ 1e-8` 时直接用 `t` 近似 `atan(t)`，避免半角缩减将可表示的次正规比值舍成零。较大比值用两次半角缩减和有限级数近似。最后按原分量还原象限，从第三象限趋近负实轴时，舍入可能得到 `-π`。整数幂需要对数次复乘。草案提供固定精度复数及整数幂。

## 示例验证与兼容性

`26_complex_linalg` 驱动测试对照本页、夹具和 VM 输出，覆盖两种导入。错误身份和表示在草案期仍待冻结，尚未完成三平台原生与归档验收。见[设计与后续](../../DevDocs/26-complex-linalg.md)。
