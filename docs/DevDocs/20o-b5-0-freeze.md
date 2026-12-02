# 20O-B5-0 数值库探测与冻结契约

> **状态（2026-12-03）**　中枢已签收：版本候选 `1.22 / 30 / 1.1` 采用；`num-integer` 提为直接依赖；性能沿用 B4 协议（VM ≤10 s、原生每档 ≤2 s、翻倍比 ≤3、数据负载内存预算 192 MiB）；载体接线沿用 B4C 范式。macOS ARM64 交叉检查通过，宿主原生执行并入 B5D。B5A 待开工。 [B5 规划](20o-b5-numeric-libraries-plan.md) · [冻结表](assets/20o-b5/entry-20261202-b5-0/freeze.json) · [收口回执](assets/20o-b5/entry-20261202-b5-0/closeout.json)

## 一、入口与探测

入口为 `c10c6853`。B4 状态页已记 `b4_passed=true`，JSON、TOML 和对应教程为 `verified`。交接原件保留生成时的 `restricted`、`b4_internal_closeout_ready=false` 和 `b5_started=false`。本批以入口提交的 B4 收口状态和已授权的 B5-0 范围开工，交接原件提供 `json_value` 边界与版本基线。B2-C 已完成公共收口，其最终版本为 1.19/22，当前 B5 产品基线来自 B4 的 **1.21/29/1.1**。 [B4 状态](20o-b4-json-toml-plan.md) · [B4 交接](assets/20o-b4/entry-20261202-b4d/b5-handoff.json) · [B2 数值基础](20o-b2-numeric-foundation-plan.md) · [入口原始核对](assets/20o-b5/entry-20261202-b5-0/logs/baseline.log)

| 探测面 | 实际观察与对 B5 的影响 |
| --- | --- |
| 模块与值 | `statistics` 已发布 B1 的 `sum/min/max([int])`，数组上限 65,536。公开面尚无 `decimal`、`fractions`、`random`。Runtime 的 `Lint`/`Lfloat` 保存十进制文本，`Float` 为 binary64，B4 有独立的 `JsonValue` 句柄 |
| B2 `lfloat` | `1.2500` 保留显示尾零，和 `1.25` 数值相等。接受 `.5`、`1.`、`1_0.2` 和 `1e4097`。普通 `1 / 3` 报 `X06-RUNTIME-034`，显式除法输出 `0.333`。现行精度 1～32,768，文本 65,536 字节，系数 32,768 位，指数和 scale 上限 100,000。浮点 `0.1` 升为其精确十进制展开，`-1e-400` 窄化得到负零 |
| 十进制宿主 | `bigdecimal 0.4.11` 在清洁环境默认 100 位与 HalfEven。独立重编译后，环境可把默认改为 7 位与 HalfUp。默认显示保留 `1.2500` 的显示零，解析接受 `1e-1000000`。对 `1.2451` 直接舍两位得到 `1.25`，先舍三位再舍两位得到 `1.24`。B5 用自身语法、限额、显示和一次舍入实现 |
| 分数候选 | 锁定版 `BigInt` 的 GCD 验证了符号归一及 8,191 位中间值约为 `1/1`。`(10^4000+1)/10^4000` 的两个分量各转浮点会得到 `inf/inf`，精确商舍入为 `1.0`。B5 在约分后检查结果域，对精确商执行浮点舍入 |
| 浮点候选 | `[1e16,1,-1e16]` 改序可改变普通浮点归约，精确归约得到固定的 `1/3` 最近值。探测中的 std/libm 平方根对有限样本逐位相同，负零保留。最小次正规数的总体标准差可非零而方差舍成零，最大有限数的总体方差可溢出而标准差仍有限。B5 用精确方差直接求标准差 |
| 随机候选 | 选择器的 xorshift64* 会折叠种子高低位，零映射到固定非零态，抽索引用取模。探针复现了两组种子碰撞。B5 采用 `splitmix64-v1` 的 64 位显式值状态；原选择器序列属于既有语言能力 |

Runtime 锁定 `bigdecimal=0.4.11` 和 `num-bigint=0.4.8`，两者关默认特性、显式开 `std`。现行 `libm=0.2.16` 默认启用 `arch`，其源代码按架构分派，探针附跑 `force-soft-floats`。传递依赖有 `num-integer 0.1.47`、`num-traits 0.2.19` 和构建依赖 `autocfg 1.5.1`。B5 候选将已锁的 `num-integer` 提为直接依赖以调用 GCD，新增依赖边以两份产品锁的实际差分审计。B5 的统计和随机算法无需读取系统数学库、时钟或熵源。探针依赖图只有六个注册表包，两份产品锁也已有其它组件使用的 `getrandom 0.2.17`。 [依赖和校验](assets/20o-b5/entry-20261202-b5-0/probe/dependencies.json) · [Runtime 数值实测](assets/20o-b5/entry-20261202-b5-0/logs/runtime.log) · [构建环境对照](assets/20o-b5/entry-20261202-b5-0/logs/windows-decimal-env.log)

Windows MSVC x64 和 WSL Linux GNU x64 以 Rust 1.96.0 release 执行，默认与软浮点配置合计四份输出，108 条语义行逐字相同。Python 独立复算 20 组随机和 16 组统计向量。macOS ARM64 使用校验过的目标标准库交叉检查；B4 的 Mach-O 教程记录只作为平台工具链历史。B5D 以同一 B5 源快照重取三平台宿主与产品证据。 [探针与平台日志](assets/20o-b5/entry-20261202-b5-0/README.md) · [独立复算](assets/20o-b5/entry-20261202-b5-0/logs/reference.log)

## 二、共用调用约定

下面四个模块的规范身份为 `stdlib.decimal`、`stdlib.fractions`、`stdlib.statistics`、`stdlib.random`，`std.*` 是同身份的导入别名。所有参数必填，直接调用支持位置与同名参数。四库的能力掩码均为 0。调用借读实参，成功时交付调用者拥有的值。内部可共享不可变对象，失败释放本次暂存对象。统计借读一维数组，排序使用临时副本。各计算可使用受控暂存空间。

新增静态类型 `decimal`、`fraction`、`random_state` 用 Runtime 所有的不透明值承载。首批支持同 Runtime 线程内的变量、赋值和函数签名，赋值得到可独立保留的同值。产物携带类型、调用指令和既有标量常量，运行期构造新值。延期范围包括值常量折叠、快照序列化、公开动态装箱、容器键或元素、隐式运算符/显示、XCON 与跨线程传值。B4 的 `json_value` 保持独立接口，取出的数字文本可由调用者显式交给 `decimal.parse` 并接受 B5 的接纳规则。 [D-2/D-3/D-5/D-6](20o-official-library-program.md#五决策清单) · [Day-1 架构](20p-day1-library-architecture.md)

## 三、decimal

值为 `C × 10^-s`。非零值的有符号整数系数 `C` 去前导零和末尾十进制零，每消去一个末尾零就将 `s` 减 1。零统一为 `(0,0)`。字符串接受 ASCII `[+-]?[0-9]+(\.[0-9]+)?([eE][+-]?[0-9]+)?` 全匹配。小数点两侧均要有数字。前导零允许，空白、分隔符、非有限值和 Unicode 数字交付值错误。先验证全串语法，再核对原始系数位数和指数限额，最后规范化并核对保存域。原始系数位数包含前后零。指数可带符号和前导零，按数值检查范围。

| 签名 | 成功语义 |
| --- | --- |
| `parse(str text) -> decimal` | 解析允许的十进制文本 |
| `from_lint(lint coefficient, int scale) -> decimal` | 按系数和有符号 scale 构造 |
| `from_lfloat(lfloat value) -> decimal` | 从 B2 已接纳值精确取数值，按 B5 规范化。显示尾零不参与数值身份 |
| `to_lfloat(decimal value) -> lfloat` | 从规范文本精确构造 B2 值，无需二进制浮点中转 |
| `format(decimal value) -> str` | 输出规范十进制文本 |
| `add(decimal left, decimal right) -> decimal` | 精确加 |
| `sub(decimal left, decimal right) -> decimal` | 精确减 |
| `mul(decimal left, decimal right) -> decimal` | 精确乘 |
| `div(decimal left, decimal right, int precision, str rounding) -> decimal` | 精确商按请求舍入一次 |
| `round(decimal value, int precision, str rounding) -> decimal` | 按最多 `precision` 个有效十进制数字舍入 |
| `quantize(decimal value, int scale, str rounding) -> decimal` | 舍入到 `10^-scale` 的整数倍，结果仍按规范形式保存 |
| `compare(decimal left, decimal right) -> int` | 按数值返回 `-1/0/1` |
| `equal(decimal left, decimal right) -> bool` | 比较规范数值 |
| `hash(decimal value) -> lint` | 将规范输出的 ASCII 字节计算为无符号 FNV-1a-64，再精确返回 `lint` |

`format` 优先输出不带指数的十进制文本，含整数部分的零在内最多 4,096 个数字。超过时输出 `<C>e<-s>`，指数用小写 `e`、负数保留减号，正数无加号。结果不补齐尾零，零输出 `0`。任何已接纳值的 `parse(format(v))` 与 `v` 数值相等。FNV-1a-64 从 `0xcbf29ce484222325` 开始，逐字节先异或再乘 `0x100000001b3`，按 2⁶⁴ 回绕。等值得到同一哈希，允许碰撞。

`precision` 为 1～4,096。对于非零精确结果 `x`，设 `k=floor(log10(abs(x)))`，用整数比较确定 `k`，按步长 `10^(k-precision+1)` 舍入。使用整数商余比较，舍入后再规范化及验限，进位可能改变 `k`。零无指数计算。相同规则用于 `fractions.to_decimal`。除法、`round` 和 `quantize` 的上下文是本次显式参数，调用方在下一次调用重传参数。值、线程、模块与 Runtime 均无可变精度上下文，精确运算没有默认舍入。

| `rounding` | 规则 |
| --- | --- |
| `half_even` | 最近，同距取缩放后的偶整数 |
| `half_up` | 最近，同距远离零 |
| `half_down` | 最近，同距靠近零 |
| `toward_zero` | 向零 |
| `away_from_zero` | 远离零 |
| `floor` | 向负无穷 |
| `ceiling` | 向正无穷 |

舍入名逐字匹配。负值也按表中方向执行，例如 `-1.245` 三位 `half_even` 为 `-1.24`，`floor` 为 `-1.25`。分母为零交付 `X06-RUNTIME-013`，显式精度足以定义周期商的结果。解析、构造、精确算术和舍入后结果超预算均走第七节。B2 入口继续由自己的语法、显示、错误和工作预算处理。 [十进制宿主实测](assets/20o-b5/entry-20261202-b5-0/logs/windows.log) · [教程](assets/20o-b5/entry-20261202-b5-0/tutorials/decimal.md)

## 四、fractions

值是规范 `(p,q)`，`p/q` 的分子和分母以 `lint` 对外读写。构造先检查两个输入，拒绝零分母，再用 `gcd(abs(p),abs(q))` 约分，把负号移到分子。零唯一为 `0/1`。保存时两分量分别检查上限，显示始终用 `p/q`，包括整数。

| 签名 | 成功语义 |
| --- | --- |
| `make(lint numerator, lint denominator) -> fraction` | 构造规范分数 |
| `numerator(fraction value) -> lint` | 读规范分子 |
| `denominator(fraction value) -> lint` | 读正分母 |
| `format(fraction value) -> str` | 输出 ASCII `p/q` |
| `add(fraction left, fraction right) -> fraction` | 精确加后归一 |
| `sub(fraction left, fraction right) -> fraction` | 精确减后归一 |
| `mul(fraction left, fraction right) -> fraction` | 精确乘后归一 |
| `div(fraction left, fraction right) -> fraction` | 精确除后归一，右分子为零交付除零错误 |
| `compare(fraction left, fraction right) -> int` | 按精确交叉积返回 `-1/0/1` |
| `from_decimal(decimal value) -> fraction` | 精确转为整数分子与十的幂分母，再约分及验限 |
| `to_decimal(fraction value, int precision, str rounding) -> decimal` | 对精确商应用 decimal 的显式上下文，随后判定结果域 |
| `to_float_lossy(fraction value) -> float` | 对精确商直接按 binary64 最近值、同距取偶舍入 |

精确算术以**约分后的结果域**为准。临时乘积允许超过分量大小，及时交叉约分可降低分配。构造时两个原始 `lint` 各有 4,096 位上限，超出后即使预计可约分也交付资源错误 `X06-RUNTIME-033`。`to_float_lossy` 接受有限次正规值，负的小值允许舍为负零，精确零为正零，舍到无穷大交付 `X06-RUNTIME-009`。等于最大有限数和理论下一点 2¹⁰²⁴ 的中点时按同距偶数选择溢出。示例 `from_decimal(parse("1e-4096"))` 的最简分母有 4,097 位，交付 `033`。`2e-4096` 经约分后可接纳。 [宿主比值反例](assets/20o-b5/entry-20261202-b5-0/logs/windows.log) · [教程](assets/20o-b5/entry-20261202-b5-0/tutorials/fractions.md)

## 五、statistics 浮点扩展

| 签名 | 成功语义 |
| --- | --- |
| `mean([float] values) -> float` | 算术均值 |
| `median([float] values) -> float` | 奇数取中央元素，偶数精确平均中央两项后舍入 |
| `variance([float] values, bool sample) -> float` | `false` 用总体分母 `n`，`true` 用样本分母 `n-1` |
| `stddev([float] values, bool sample) -> float` | 对同口径的精确方差求平方根后舍入 |

输入为一维、最多 65,536 个有限 binary64 的数组，保持源顺序与内容。空数组交付 `STATISTICS_EMPTY`。样本方差或标准差只有一项时交付 `X06-RUNTIME-012`。通过长度检查后按输入索引检查元素，错误元素类型交付 `X06-RUNTIME-002`，NaN 或任一符号的无穷大交付 `X06-RUNTIME-012`。总体单项方差和标准差为正零。首发保留 B1 的三个整数签名与错误口径。

所有已接纳输入以二进制编码定义其精确实值。对每个输入取整数 `I_i = x_i × 2^1074`，以 `S` 表示其总和，`Q` 表示平方和。

```text
mean   = S / (n × 2^1074)
V      = (n × Q − S^2) / (n × (n − sample) × 2^2148)
stddev = sqrt(V)
```

公式中 `sample` 为真时记 1，为假时记 0。

排序按有限数值升序，对正负零视为相同，偶数中位数也用整数和精确求值。方差分子非负，平方根在精确有理数上用整数根与精确中点比较确定最终浮点位。例如把候选和下一点的中点平方后与精确方差比较，平局取偶数编码。均值、中位数和方差各自只做一次 binary64 舍入。允许次正规结果，结果为零统一交付 `+0.0`。若最终舍入到无穷大，交付 `X06-RUNTIME-009`。方差溢出或舍成零不决定标准差的返回。

统计算法版本为 1。误差契约为针对精确实值的最近可表示值，相邻候选同距取偶。有限结果的绝对误差至多为包夹间距的一半，次正规区使用 2⁻¹⁰⁷⁴ 的间距，溢出边界使用第四节的理论下一点。Windows、Linux、macOS 与 VM/O0/O3 要求结果 64 位完全一致，数组改序保持成功结果一致。验收包括 `[-MAX,MAX]` 的总体方差溢出但总体标准差为 `MAX`，`[-MIN_SUBNORMAL,MIN_SUBNORMAL]` 的总体方差为零且标准差为最小次正规数。 [统计位模式](assets/20o-b5/entry-20261202-b5-0/logs/reference.log) · [教程](assets/20o-b5/entry-20261202-b5-0/tutorials/statistics.md)

## 六、random

| 签名 | 成功语义 |
| --- | --- |
| `algorithm() -> str` | 输出固定的 `splitmix64-v1` |
| `seed(lint value) -> random_state` | 将 0～18,446,744,073,709,551,615 的整数原样设为 64 位状态，零合法 |
| `next(random_state state) -> random_state` | 返回推进一步的新状态 |
| `uint64(random_state state) -> lint` | 读取当前状态的混合结果，精确交付 64 位无符号整数 |
| `unit_float(random_state state) -> float` | 用同一混合结果的高 53 位返回 `[0,1)` 内的 binary64 |

`splitmix64-v1` 固定使用 SplitMix64。所有变量为无符号 64 位数，右移逻辑补零，乘加按 2⁶⁴ 回绕：

```text
next(s)     = s + 0x9e3779b97f4a7c15
z           = (s XOR (s >> 30)) * 0xbf58476d1ce4e5b9
z           = (z XOR (z >> 27)) * 0x94d049bb133111eb
uint64(s)   = z XOR (z >> 31)
unit_float  = (uint64(s) >> 11) * 2^-53
```

首个抽样先 `next(seed(value))`，再读取。直接读取刚种下的状态也有定义，为 `mix(seed)`，种子零直接读为 0。种子 0 的前四个抽样词是 `e220a8397b1dcdaf`、`6e789e6aa1b965f4`、`06c45d188009454f`、`f88bb8a8724c81ec`。无符号乘加、截位和二的幂缩放给出与主机字节序和指针宽度无关的结果。种子负数或超出上界交付 `X06-RUNTIME-012`。读取和推进均保留原值，赋值保留同值，两个调用持有同一个起点即可各自重放。每个并发任务在自己的 Runtime 线程构造所需状态，调度顺序不参与生成过程。状态的导出、快照、区间分布和抽样容器接口延期。`splitmix64-v1` 是非加密伪随机算法，CSPRNG 属 B7。 [参考算法](https://prng.di.unimi.it/splitmix64.c) · [随机向量与教程](assets/20o-b5/entry-20261202-b5-0/tutorials/random.md)

## 七、限额、错误与资源

| 限额 | 含上限 | 超出时的错误 |
| --- | ---: | --- |
| decimal 解析输入 UTF-8 字节 | 8,192 | `X06-RUNTIME-033` |
| decimal 解析系数字符、构造 lint 系数和规范结果系数的十进制位数 | 4,096 | `X06-RUNTIME-033` |
| decimal 原始指数及规范 scale 的绝对值 | 4,096 | `X06-RUNTIME-033` |
| decimal 显式 `scale` 参数的绝对值 | 4,096 | `X06-RUNTIME-012` |
| decimal 和 fraction 转 decimal 的有效位数 | 1～4,096 | `X06-RUNTIME-012` |
| fraction 构造两侧与规范结果两侧的十进制位数 | 每侧 4,096 | `X06-RUNTIME-033` |
| decimal 和 fraction 计算暂存整数的十进制位数 | 每个 16,384 | `X06-RUNTIME-033` |
| statistics 输入项数 | 65,536 | `STATISTICS_LIMIT_EXCEEDED` |
| statistics 中位数排序暂存及精确归约/比较暂存 | 排序两个紧凑 64 位缓冲区合计 1,048,576 字节，整数每个 8,192 位 | `X06-RUNTIME-011` 用于受控分配失败，两项暂存上界由算法保证 |
| random 种子取值、每次推进次数 | 0～2⁶⁴−1，每次 1 步 | `X06-RUNTIME-012` 用于种子值域 |

decimal 的 `from_lfloat` 按合法 B2 值的规范系数和 scale 检查 B5 保存域。已有效的 B2 显示尾零可消去。decimal 与 fractions 最大格式化输出分别为 4,103 和 8,194 字节，直接由保存域推得。指数和 scale 使用有界检查后再处理幂，输入超限可在创建大数之前拒绝。decimal 加减对齐所需最大位数为 12,289，fraction 的交叉积加减最多 8,193 位。statistics 的 `|I_i|` 小于 2²⁰⁹⁸，`nQ` 与 `S²` 小于 2⁴²²⁸。中点平方比较可在 8,192 位内完成。中位数用有界归并排序，最多 `n × ceil(log2(n))` 次比较。随机种子先按规范 `lint` 文本的符号、长度与数值区间检查，再转为 64 位状态。

| 错误身份 | 类别与触发 |
| --- | --- |
| `X04-TYPE-002` | 静态调用签名不匹配 |
| `X06-RUNTIME-002` | Runtime 类型、句柄类型或数组元素类型不符，`TypeError` |
| `X06-RUNTIME-009` | 约定的 binary64 最终结果舍到无穷大，`ArithmeticError` |
| `X06-RUNTIME-010` | Runtime 拒绝线程外使用，`ConcurrencyError` |
| `X06-RUNTIME-011` | 受控暂存或结果分配失败，`ResourceError` |
| `X06-RUNTIME-012` | 非法十进制语法、显式数值参数、非有限统计输入或样本数为 1，`TypeError` |
| `X06-RUNTIME-013` | decimal 除零、fraction 构造零分母或除以零分数，`ArithmeticError` |
| `X06-RUNTIME-033` | decimal/fraction 的输入、暂存或规范结果数值预算，`ResourceError` |
| `STATISTICS_EMPTY` | 空统计数组，`Error` |
| `STATISTICS_LIMIT_EXCEEDED` | 统计项数超限，`ResourceError` |
| `X09-DRIVER-001` / `X09-DRIVER-002` | 已有根运行取消、截止错误；检查点内取消优先 |

先完成静态签名检查。Runtime 依次检查入参类型/线程归属、运行控制、显式精度和舍入等参数、输入限额、除零或值域、暂存和结果域。同一层按签名参数顺序检查。解析先查总字节，再查全串语法与数字范围。统计先查项数上限，再查空集、样本最小项数，然后按索引验元素。运行控制贯穿扫描、归约与排序，每 4,096 字节或每 1,024 项/比较设检查点，取先达到者。单次有界的宿主大整数原语在调用前后检查，B5A/B 验证最大合法操作的停顿时间。成功结果经最后检查点后一次交付。源级 `str` 保证 UTF-8，外来 ABI 无效句柄和状态沿已有错误桥接。使用 `error_code` 核对身份，未捕获的值、算术和资源错误退出 3，静态诊断退出 1，根运行控制退出 2。

性能为产品验收候选。固定 release Runtime，输入准备、编译、输出和黄金检查移出窗口，预热一次，至少 50 ms 的窗口校准至 100 ms，最多 2²⁴ 次重复。每档五个独立进程取耗时中位数、同进程基线 RSS 增量最大值。decimal/fractions 测 1,024、2,048、4,096 位，含 scale 对齐、极值进位、不同 GCD 形状及上限加一。statistics 测 16,384、32,768、65,536 项，含乱序中位数和动态范围最大的归约。random 测 16,384、32,768、65,536 步，含状态重放。候选每档 VM ≤10 s、原生 O0/O3 ≤2 s、驻留增量 ≤64 MiB，按单次调用折算的相邻翻倍比 decimal/fractions ≤4、statistics/random ≤3。探针的点测只提供预算起点，走同源产品矩阵后签收。 [测时方法及原始值](assets/20o-b5/entry-20261202-b5-0/README.md)

## 八、版本与实施批

| 身份 | B4 基线 | B5 候选与差分依据 |
| --- | --- | --- |
| Runtime ABI | 1.21 | **1.22**。三个新值、句柄所有权和标签和宿主调用接线走一次次版本升级，C ABI 保持不透明布局 |
| 生成器 | 29 | **30**。新类型和 intrinsic 降低改变原生元数据与生成产物身份 |
| 归档索引 | 1.1 | **1.1**。用现有 generator/ABI/stdlib/intrinsic 字段保存身份。若需要新的必需索引字段，单独评审 1.2 |
| 标准库接口、`.xiaoc`、`.xar` 外层 | 1、1.0、1.0 | **1、1.0、1.0**。候选沿用现有包络与不透明值边界，`.xiaoc` 更新 ABI 区间和相关身份 |
| TAC 字节码 ABI | 1 | **1**。候选复用既有调用指令与类型承载，若 B5C 需要不兼容的编码差分则单独评审 |

当前活跃 intrinsic 从 1 到 89，100 为墓碑。B5C 依据最终签名逐项核对编号、C 符号、私有包装与 COFF 分类。候选从 90 起使用空位，跳过 100。标准库源码、intrinsic 表、Runtime ABI 和生成器的身份增量刷新产物/缓存键。`.xiaoc`、`.xar`、原生元数据分别测试 B4→B5 和 B5→B4，记录预检拒绝码、零用户事件、旧源重建及冷热缓存；每种载体由自身兼容谓词判定。B4 既有归档和 B2 历史快照提供输入证据。 [ABI 定义](../../core/rust/crates/xiao-runtime-abi/src/lib.rs) · [归档索引](../../core/rust/crates/xiao-artifacts/src/lib.rs) · [当前 intrinsic 表](../../core/rust/crates/xiao-intrinsics/intrinsics.json)

| 批 | 对应原规划 | 交付及退出验证 |
| --- | --- | --- |
| B5A | B5-1 与 B5-2 | decimal 后接 fractions 内核。核对规范化、双舍入反例、精度/转换、最大/超额输入、错误优先和回收，复验 B2 数值向量 |
| B5B | B5-3 与 B5-4 | 浮点统计和 SplitMix64 内核。核对精确归约、次正规/溢出、种子区间、位级序列、状态拷贝以及资源边界，复验 B1 整数统计与选择器 |
| B5C | B5-5 | 接通类型/IR/TAC/VM/LLVM/C ABI/归档，验证双路径导入、导出、移除、普通包隔离、跨线程/值快照拒绝、生命周期、ABI 和缓存矩阵。登记 B1 七库 20 入口、17 资源基线与当前清单差分、双精确入口和 28 守卫 |
| B5D | B5-6 | 回放宿主探针并执行 Windows/Linux/macOS 的产品 VM/O0/O3、资源及性能矩阵，Windows 校验 COFF。四教程的两种导入与黄金独立执行，按验证范围处理产品登记和 B6 交接 |

## 九、教程与待裁定

四份草案各有可执行形式的 Xiao 源码、UTF-8/LF stdout 黄金、预期空 stderr 和退出 0。正式夹具落点为 `tests/fixtures/docs/<module>/tutorial.xiao` 与 `tutorial.stdout`。B5-0 校验两种导入的语法及独立参考黄金，B5D 执行真实产品的精确入口。 [decimal](assets/20o-b5/entry-20261202-b5-0/tutorials/decimal.md) · [fractions](assets/20o-b5/entry-20261202-b5-0/tutorials/fractions.md) · [statistics](assets/20o-b5/entry-20261202-b5-0/tutorials/statistics.md) · [random](assets/20o-b5/entry-20261202-b5-0/tutorials/random.md) · [夹具与入口矩阵](assets/20o-b5/entry-20261202-b5-0/tutorials.json)

| 待裁定 | 签收内容 |
| --- | --- |
| B5-0-API | 35 项新增公开签名、三种不透明值、显式上下文、数值域及延期边界 |
| B5-0-DEPS | 六包探针依赖、将 `num-integer` 提为直接依赖、三平台原生回放安排 |
| B5-0-LIMITS | 数值配额、检查点、性能窗口和阈值、统计最近偶数误差契约 |
| B5-0-CARRIER | 1.22/30/1.1 候选、intrinsic/C 符号及旧载体接受/拒绝矩阵 |
| B5-0-MACOS | macOS ARM64 原生宿主输出尚缺，以同锁和两组特性回放 |

工作区证据、阶段状态和待裁定均记录在收口回执。 [证据索引](assets/20o-b5/entry-20261202-b5-0/README.md) · [收口回执](assets/20o-b5/entry-20261202-b5-0/closeout.json)
