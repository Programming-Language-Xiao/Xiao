---
id: library.linalg
title: 小型实矩阵与线性方程组
status: draft
audience: learner
module: stdlib.linalg
stage: "26"
version: "0.1.0"
related:
  - README.md
  - cmath.md
  - complex.md
  - ../../DevDocs/26-complex-linalg.md
---

# 小型实矩阵与线性方程组

## 适用范围与状态

批次 26 草案（draft），面向 Xiao 0.1.0、标准库接口 1 的源码树 VM。`std.linalg` 处理每边 1 到 32 的稠密实矩阵。求 `Ax = b` 时直接用 `solve`，无需先求逆。

## 导入与准备

使用包含本批加载器和标准库的工具链。`import std.linalg as m` 与 `import stdlib.linalg as m` 指向同一官方模块，不需要装包。模块不请求能力，示例的 `print` 需要标准输出。

## 五分钟运行与完整示例

从仓库根运行 `xiao run tests/fixtures/docs/linalg/tutorial.xiao`。下例解 `2y = 4`、`3x + y = 5`。首个对角元是零，选主元时会交换两行。

```xiao
import std.linalg as m

a = m.make(2, 2, [0.0, 2.0, 3.0, 1.0])
print(m.det(a))
x = m.solve(a, [4.0, 5.0])
print(x[0])
print(x[1])
residual = m.sub(m.mul(a, m.inverse(a)), m.identity(2))
print(m.norm(residual) < 1.0e-12)

try
    m.solve(m.zeros(2, 2), [1.0, 1.0])
catch failure as ArithmeticError
    print(error_code(failure))
```

预期输出：

```text
-6
1
2
true
LINALG_SINGULAR
```

## 核心概念与所有权

下表用 `M` 简写 `[float]`，不是新的类型名。数组开头存放浮点表示的行数和列数，之后依次存放第一行、第二行等元素。首选 `make` 构造、`shape` 和 `get` 读取。`data`、`rhs` 和解向量都是**不带维度头**的 `[float]`。只接受有限浮点元素，输入只读，输出是新数组或标量。修改数组后会在下次传入时重新校验。

## API

| 签名（参数必填） | 结果与要求 |
| --- | --- |
| `make(int rows, int cols, [float] data) -> M` | 按行复制恰好 `rows * cols` 个数 |
| `zeros(int rows, int cols) -> M`、`identity(int size) -> M` | 零矩阵、单位方阵 |
| `shape(M value) -> [int]`、`get(M value, int row, int col) -> float` | 返回 `[行数, 列数]` 或单个元素；行列均从 0 开始 |
| `add(M left, M right) -> M`、`sub(M left, M right) -> M` | 同形逐项加减 |
| `scale(M value, float scalar) -> M` | 标量乘法 |
| `mul(M left, M right) -> M` | 矩阵乘法；左列数须等于右行数 |
| `transpose(M value) -> M` | 行列互换 |
| `trace(M value) -> float`、`det(M value) -> float` | 方阵的迹、行列式。消元确认零主元时，行列式返回零 |
| `norm(M value) -> float` | Frobenius 范数，即所有元素平方和的平方根；按最大绝对值缩放 |
| `inverse(M value) -> M` | 非奇异方阵的逆 |
| `solve(M value, [float] rhs) -> [float]` | 方阵单右端求解，向量长度等于行数；按未知数顺序返回解 |

## 错误与恢复

用 `catch` 和 `error_code` 匹配。失败时原矩阵和右端项保持不变。

| 类别 / code | 原因与处理 |
| --- | --- |
| `Error / LINALG_INVALID_SHAPE` | 缺少维度、维度不是正整数或数据长度不符；检查数据再用 `make` |
| `ResourceError / LINALG_LIMIT_EXCEEDED` | 行数或列数超过 32；拆小任务或选用其他实现 |
| `Error / LINALG_INDEX_OUT_OF_RANGE` | 负下标或下标超界；先检查 `shape` |
| `Error / LINALG_SHAPE_MISMATCH` | 加减不同形、乘法内维不等或右端向量长度不符 |
| `Error / LINALG_NOT_SQUARE` | 迹、行列式、逆或求解需要方阵 |
| `ArithmeticError / LINALG_SINGULAR` | 求解或求逆时消元确认零主元，方阵无法给出唯一解 |
| `ArithmeticError / X06-RUNTIME-009` | 非有限值或运算溢出，检查量级与单位 |
| `ResourceError / X06-RUNTIME-033` | 精确消元超过既有数值预算，检查输入尺度或减少维度 |

## 资源、性能与安全边界

检查矩阵需遍历全部元素，`shape`、`get` 也有这项开销。一般逐项运算为 `O(rows * cols)`，`m × k` 乘 `k × n` 为 `O(mkn)`。列内按绝对值选主元的高斯消元用 `O(n³)` 算术和 `O(n²)` 临时空间。VM 下标写入和容器复制另有成本。

`float` 是 binary64。浮点消元在第一列之后遇到相对原列很小或为零的主元时，会从原始输入重新做精确消元。复核阈值考虑前序较小的主元和连续行更新的放大效应。阈值只决定何时复核，精确消元确认零主元后才判定奇异。精确路径开销更高，受数值预算约束。

浮点路径用宽精度连乘主元，最后转换为 `float`。消元中间量仍可能溢出，最终行列式也可能下溢为零。病态输入需要按问题尺度选择容差，可用 `mul`、`sub`、`norm` 检查残差。稀疏、大矩阵、多右端公开接口、最小二乘、特征值和复矩阵不在首版范围。

## 示例验证与兼容性

`26_complex_linalg` 驱动测试对照本页、夹具和 VM 输出，覆盖两种导入。草案尚未完成三平台原生与归档验收。见[设计与后续](../../DevDocs/26-complex-linalg.md)。
