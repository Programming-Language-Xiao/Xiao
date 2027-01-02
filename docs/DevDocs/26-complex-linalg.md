# 26. 复数与矩阵线性代数：调查、草案与首版实现

> **状态为 draft。** Windows、WSL 和 macOS 的 VM、LLVM O0/O3 与便携回放已有实跑记录。API、错误码、幅角精度及矩阵规模承诺待签收。[三平台验证与晋升门槛](27-stdlib-evidence.md)

研究基线为 [20N 原始路线](20n-standard-library-expansion-roadmap.md) 与
[20P Day-1 约束](20p-day1-library-architecture.md)。实现为
[complex.xiao](../../stdlib/complex.xiao)、[linalg.xiao](../../stdlib/linalg.xiao)。

## 语言调查

| 能力 | 实证与设计后果 |
| --- | --- |
| 数组 | 支持 `[T]`、遍历、动态下标读写和 `array_push`。数组可变且别名共享；算法不写调用方输入。消元工作区若直接从 `[]` 追加，取值参与算术时实测报 `X06-RUNTIME-002`，因此用 `_buffer() -> [float]` 明确元素类型。 |
| 嵌套/签名 | 值层支持嵌套，当前公开参数/返回只支持一层 `[T]`；`[[str]]` 探针不足以宣称库签名支持。选择 `[实部, 虚部]` 与 `[行, 列, 行主序…]`。 |
| 类型/运算符 | 泛型已用于集合，但泛型数值约束、公开 Complex 值类型、自定义算术重载尚未冻结。数组 `+` 是容器运算，不是复数加法。首版固定 `[float]`，只提供函数。 |
| 精度/特殊值 | `float` 为 binary64；既有 `cmath` 和 runtime 浮点算子把 NaN/Inf/非有限结果转为 `ArithmeticError/X06-RUNTIME-009`。复数/矩阵延续此行为，不用 NaN 标记奇异。 |
| intrinsic | 已有 `sqrt`、`min`、`max`、`pow` 等 `cmath`，没有 `atan2`。复模长用缩放；幅角用 Xiao 半角变换和有限级数近似，不添加 ABI。 |
| 错误/加载器 | `Error`、`ArithmeticError`、`ResourceError`、`error_code` 和纯计算 catch 已有。未知官方模块由 loader 白名单拒绝；需新增名字，无新 capability/intrinsic/ABI。 |
| 发布门禁 | registry 登记两个 `draft` 模块；源码目录沿用 `stdlib.xiao-standard-library` 的兼容身份。未更改 `compatibility.rs`、标准库接口版本和产物格式。 |

容器见 [03](03-collections.md) 和 [20F](20f-container-parameters-and-collections.md)，
模块和错误架构见 [20P 第二、三节](20p-day1-library-architecture.md)。

[表语法](05-tables-and-projects.md)可用 `[[Complex]]` 与 `new` 模拟有字段和方法的对象，
但表成员的可见性不等于模块自由函数的可见性。实测外部可调用 `z._check`；下划线在这两个
模块里只标识内部约定，不是访问控制。正式冻结前要裁定辅助函数的导出策略。

对照 [statistics](../../stdlib/statistics.xiao) 的只读归约、预算先行和结构化错误；
[decimal](../../stdlib/decimal.xiao) 与 [fractions](../../stdlib/fractions.xiao) 则依赖已有专用值和原语，
不借其布局模拟复数。沿用 [cmath](../../stdlib/cmath.xiao) 已绑定的 `cmath_abs` 等纯原语，
见 [intrinsics](../../core/rust/crates/xiao-intrinsics/intrinsics.json)、[有限值检查](../../core/rust/crates/xiao-runtime/src/value/arithmetic/cmath.rs)
和 [ABI 包装](../../core/rust/crates/xiao-runtime/src/abi_cmath.rs)。
[RuntimeValue 相等](../../core/rust/crates/xiao-runtime/src/value/mod.rs)对浮点按位比较，
VM 中 `-0.0 == 0.0` 为假；故 `equal` 对有限分量做序比较，选主元和格式化用绝对值判零。

## 命名与表示

选 `stdlib.complex`、`stdlib.linalg`，公开导入分别为 `std.complex`、`std.linalg`。
`cmath` 保持标量浮点 intrinsic 包装；本批表示和算法在 Xiao 层。选 `linalg` 而不另造
仅包同一稠密数组的 `matrix` 别名。保留标准库接口版本 1，registry 登记 draft。未来用户
值类型、稀疏或泛型矩阵须另行裁决。

## 复数 API 草案

`Z` 是 `[float]` 文档缩写，布局 `[real, imag]`；只接受有限 binary64。函数只读输入，
返回新数组，无运算符重载、无实/复静态多态。

| API | 语义 |
| --- | --- |
| `make`、`real`、`imag` | 构造和读取分量 |
| `add/sub/mul/div(left, right)` | 标准二分量运算。复除以 `lfloat` 计算中间量，零除显式报错 |
| `conj`、`abs`、`arg` | 共轭、缩放模长、弧度主幅角；原点无方向而报错，负实轴取 `+π` |
| `pow(z, int n)` | 平方求幂，包含最小整数指数、零指数及负指数；零的负幂报零除 |
| `equal`、`format` | 分量精确比较，遵循 `+0 == -0`；文本是诊断格式而非规范序列化 |

`format` 为 `<real>+<abs(imag)>i` 或 `<real>-<abs(imag)>i`，零显示 `0`。近似判断由
调用方用 `abs(sub(a,b)) < tolerance`。错误候选：长度无效
`Error/COMPLEX_INVALID_VALUE`，零除 `ArithmeticError/COMPLEX_DIV_ZERO`，原点幅角
`ArithmeticError/COMPLEX_ARG_ZERO`，非有限值 `X06-RUNTIME-009`。

幅角先求比值 `t = min(|x|,|y|)/max(|x|,|y|)`。`t ≤ 1e-8` 时直接用 `t` 近似 `atan(t)`，
保留可表示的次正规比值。较大比值两次应用 `t/(1+sqrt(1+t*t))` 半角约化，再以有限级数近似，
级数输入小于约 0.2。两条路径最后还原象限。幅角的舍入精度仍待验收。需要 `atan2` 时应另批
冻结 NaN/Inf、正负零、象限和 ABI/后端绑定。

复除精确提升四个 binary64 分量并计算分子和分母，再用 `lfloat_divide` 求 1600 位有效数字的商，
最后窄化为 `float`。这样可保留只在交叉项中出现的小分量，并避开缩放时的中间溢出和中点双重舍入。

## 矩阵 API 草案

`M` 为 `[float(rows), float(cols), a00, a01, ..., a10, ...]`，一维行主序。`data`、
`rhs`、解向量是无头 `[float]`。构造复制数据；每次入口校验维度头、长度和有限值；用户
篡改数组后安全失败。每边资源范围 `1..=32`，是原型预算而非冻结上限。

| API | 语义 |
| --- | --- |
| `make`、`zeros`、`identity`、`shape`、`get` | 构造、零/单位矩阵、`[int]` 形状与零基读取 |
| `add`、`sub`、`scale`、`mul`、`transpose` | 同形逐项算术、标量乘、矩阵乘、转置 |
| `trace`、`det`、`inverse`、`solve`、`norm` | 方阵迹/行列式/逆、单 RHS 求解、Frobenius 范数 |

行列式、逆、求解共用最大绝对值部分主元消元。求逆将单位阵作为多列内部 RHS。若第一列全零，
可直接判定奇异。后续主元按其绝对值与原列最大绝对值的比值触发复核。阈值从 `n * 2^-52` 开始，
每经过比值小于 1 的主元便除以该比值。行更新还按消元因子的绝对值累积行权重，检查主元时再乘以
剩余行的最大权重。若非零列项除以主元所得因子的绝对值小于 binary64 的最小正规值 `2^-1022`，
包括因子舍入为零时，也会触发复核。这样的因子乘以较大的主元行分量或 RHS 仍可能影响行更新。
复核从原始数据重新做 Bareiss 消元，使用精确的 `lfloat` 运算，以精确零判奇异。
复核确认可逆时，行列式直接转换为 `float`，解的各分量用一次高精度除法求出。
浮点路径的行列式在 `lfloat` 中累乘主元，在最后转换为 `float`。两条路径均只修改私有工作数组。

错误候选包括无效编码 `LINALG_INVALID_SHAPE`，维度不符
`LINALG_SHAPE_MISMATCH`，越界 `LINALG_INDEX_OUT_OF_RANGE`，非方阵
`LINALG_NOT_SQUARE`，超限 `ResourceError/LINALG_LIMIT_EXCEEDED`，求解/逆奇异
`ArithmeticError/LINALG_SINGULAR`，运算溢出 `X06-RUNTIME-009`。精确消元超出既有
数值预算时会返回 `ResourceError/X06-RUNTIME-033`。

## 成本与限制

逐项运算 `O(rows*cols)`，`m×k` 乘 `k×n` 为 `O(mkn)`。两条消元路径都需要 `O(n³)` 次算术
和 `O(n²)` 个工作元素。精确复核会放弃已完成的浮点消元并从头计算。算术成本随中间量位数增长，
Windows 和 WSL 已测极端 32 阶向量的耗时及一个精确系数触限向量。资源尖峰和发布预算仍待签收。缩放避免范数因平方而过早上溢或下溢。[精确消元补测](27-stdlib-evidence.md#线代精确消元)
复乘、矩阵乘、浮点消元和回代仍可能溢出。可疑主元阈值仅用于触发精确复核，调用方仍需按问题尺度检查残差。
最终行列式可能下溢且不能单独推断稳定性。

不含稀疏/带状或大矩阵、公开多 RHS、最小二乘、QR/SVD、特征值和复矩阵。

## 执行与后续

- [加载器](../../core/rust/crates/xiao-driver/src/module_loader.rs)只新增两个名称，不改 Runtime、ABI 或能力位。
- [26_complex_linalg](../../core/rust/crates/xiao-driver/tests/26_complex_linalg.rs) 用生产 `FrontendVmDriver` 检查双导入、规范身份、完整教程、独立边界黄金和零能力运算，另测签名拒绝和经 IR 注入的 NaN、正负 Inf。
- `tests/fixtures/docs/{complex,linalg}` 调公开 API，覆盖最小指数、零除、奇异、维数/资源错误、可变输入、极端数量级和残差。
- docs/UseDocs/layout 检查不替代原生 O0/O3、三平台、归档重放和移除拒绝验收。

### 2026-12-21 本地记录

Windows，基线 `717e17e6`，限并发构建本分支的 `xiao-core`。从仓库根复跑：

```powershell
cargo test --locked --manifest-path core/rust/Cargo.toml -j 2 -p xiao-driver --test 26_complex_linalg -- --test-threads=1
bun run check:docs
bun run check:usedocs
bun run check:layout
```

定向测试 6 通过、0 失败、0 忽略；三个轻量门禁均通过。CLI 另以 `-O3` 运行两个
`boundary.xiao`，标准输出分别匹配独立黄金；CLI 报告实际执行 0/5 个 Pass，不能据此
推断优化覆盖或 LLVM 原生通过。未跑全工作区、三平台、性能基线和归档专项。

### 后续批次

待维护者裁定模块名、数组表示、finite-only、32 上限、幅角精度和错误号；裁定前保持 draft。
若需要复数超越函数/正确四象限 libm，另议 `atan2` intrinsic 与 ABI 次版本。若需要高性能
线代，应先冻结矩阵值类型、泛型、异常边界，再选库及 LLVM/Wasm 链接，不在本批加 unchecked ABI。
双导入原生 O0/O3、`.xiaoc`/`.xar` 重放、三平台边界和本地移除反例见证据报告。晋升前仍需验证逐 API 及原生移除隔离，并签收公开面、数值与规模承诺及发布性能预算。
