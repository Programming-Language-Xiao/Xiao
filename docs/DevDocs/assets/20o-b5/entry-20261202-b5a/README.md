# B5A decimal 与 fractions Runtime 回执

入口提交为 `a9621b79`。本批在工作区交付 14 项 decimal 和 12 项 fractions 的 Rust 运算，按 B5-0 的 B5A 范围验收。 [冻结稿](../../../20o-b5-0-freeze.md) · [机器冻结表](../entry-20261202-b5-0/freeze.json)

## 实现映射

| 冻结入口 | Runtime 实现 |
| --- | --- |
| `decimal.parse`、`from_lint`、`from_lfloat`、`to_lfloat` | 严格 ASCII 解析先查总字节，再查完整语法、原始系数及指数，最后规范化并检查保存域。B2 输入按其已接纳的数值转入，B2 输出调用既有 lfloat 构造。 [文本扫描](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/text.rs) · [decimal](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/decimal.rs) |
| `decimal.format`、`compare`、`equal`、`hash` | 以规范 `C × 10^-s` 保存，零归为 `(0,0)`。定点格式计入整数零，超过 4,096 位切换为规范指数。比较使用精确整数，哈希按规范 ASCII 执行无符号 FNV-1a-64。 [decimal](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/decimal.rs) |
| `decimal.add`、`sub`、`mul`、`div`、`round`、`quantize` | 加减乘精确。除法用整数比较确定有效位位置，三种舍入操作均在目标步长的整数商余上舍入一次。七个舍入名逐字匹配，结果规范化后验限。 [decimal](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/decimal.rs) · [整数商余](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/integer.rs) |
| `fractions.make`、`numerator`、`denominator`、`format` | 在检查两侧原始 lint 位数后拒绝零分母，最大公因数约分，负号移至分子，零归为 `0/1`。输出为 `p/q`，包含分母为一的情形。 [fractions](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/fractions.rs) |
| `fractions.add`、`sub`、`mul`、`div`、`compare` | 加减先消去分母公因数，乘除在乘积前交叉约分。规范结果两侧分别验限，比较走精确交叉积。 [fractions](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/fractions.rs) |
| `fractions.from_decimal`、`to_decimal`、`to_float_lossy` | 以整数和十的幂构造精确比值，约分后验限。转 decimal 共用显式有效位算法，转 float 把精确商直接舍入为 binary64，覆盖次正规、负零和最终溢出。 [fractions](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/fractions.rs) |

B5A 值采用 B4 单线程强句柄。JSON/TOML 和数值内核共用原有运行错误通道及安全点，数值宿主整数原语另在每次调用前后检查。调用借读输入，通过最终检查后交付结果。受控文本缓冲区、载荷和对象头分配沿用 `011`。有界大整数原语内部使用固定版本依赖的分配器。 [值载荷](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/mod.rs) · [运行控制](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs) · [B4 ABI 回归](logs/b4-abi-ownership-retry.stdout.log)

十进制缩放在创建幂及乘积前核对 16,384 位工作预算。合法输入的 decimal 对齐和至多 12,289 位，有效位除法扩大后的系数至多 8,192 位，fraction 交叉和或差至多 8,193 位。binary64 换算为求尾数额外移位至多 1,074 位。 [工作位数边界](logs/exact-work_integer_limit_inclusive.stdout.log)

`num-integer =0.1.47` 按签收结果提为 Runtime 直接依赖，仅显式启用 `std`。核心和 benchmark 锁各增加一条依赖边。 [依赖差分](logs/dependency-diff.stdout.log)

## 测试矩阵

15 项单元测试均以完整用例名和 `--exact` 验证。4 项 `Send`/`Sync` 编译失败文档测试按 rustdoc 列表中唯一行号后缀逐条执行。每项都核对 `1 passed / 0 failed / 0 ignored`、退出 0 及相应测试名。日志旁保存同名命令、标准错误和退出码。 [最终命中核对](logs/evidence-audit.stdout.log)

| 范围 | 单项输出 |
| --- | --- |
| decimal 规范化、语法、4,096 位定点阈值及 4,103 字节输出 | [解析与格式](logs/exact-decimal_parse_normalizes_and_formats.stdout.log) |
| decimal 8,192 字节、原始系数、原始指数、规范 scale，含上限加一和检查优先级 | [输入限额](logs/exact-decimal_input_limits_and_error_order.stdout.log) |
| lint/scale 构造、lfloat 精确往返、B2 显示尾零、B2 与 B5 语法差别 | [B2 桥接](logs/exact-decimal_b2_bridges_ignore_display_zeros.stdout.log) |
| 精确加减乘、比较、规范相等、FNV-1a-64、不丢位和结果超限 | [精确算术](logs/exact-decimal_exact_arithmetic_compare_and_hash.stdout.log) |
| 七种舍入、正负同距、商偶奇、周期商、双舍入反例、1 和 4,096 精度边界 | [一次舍入](logs/exact-decimal_all_rounding_modes_and_single_rounding.stdout.log) |
| 非法精度及舍入名先于除零，显式 scale 两端、有符号定点舍入和进位后超限 | [舍入限额](logs/exact-decimal_rounding_budget_priority_and_scale_carry.stdout.log) |
| fraction 正分母、零、原始两侧 4,096 位、最长 8,194 字节输出与除零优先级 | [构造与分量](logs/exact-fractions_make_and_component_limits.stdout.log) |
| fraction 精确四则、比较、交叉约分及约分后超限 | [分数运算](logs/exact-fractions_exact_arithmetic_reduces_before_limits.stdout.log) |
| decimal/fraction 转换、`1e-4096` 与 `2e-4096`、显式上下文 | [分数转十进制](logs/exact-fraction_decimal_context_and_boundaries.stdout.log) |
| binary64 最近偶数、巨型分量比、次正规、负零和最大有限值中点 | [浮点位模式](logs/exact-fraction_float_rounds_exact_binary64_boundaries.stdout.log) |
| 机器表七项数值配额、Runtime 错误 `002/009/011/012/013/033` 及类别 | [冻结表核对](logs/exact-frozen_errors_and_limits_match_manifest.stdout.log) |
| 16,384 位工作上限及上限加一，预算检查先于幂分配 | [中间整数](logs/exact-work_integer_limit_inclusive.stdout.log) |
| 4,096 字节检查点、宿主操作前后、取消 `001`、截止 `002` 及顺序 | [运行控制](logs/exact-checkpoints_bound_scans_and_bigint_results.stdout.log) |
| 受控暂存和结果分配失败、最终检查点中断、净存活字节及别名重试 | [失败回收](logs/exact-allocation_and_interruption_reclaim_results_and_retry.stdout.log) |
| 最大合法输入的安全点停顿 | [开发构建](logs/exact-max_legal_host_pause.stdout.log) · [发布构建](logs/max-input-release.stdout.log) |
| 两种句柄的 Rust 线程边界，现有 B4 原生借读和 `X06-RUNTIME-010` 回归 | [decimal 发送](logs/exact-thread-doctest-1-retry.stdout.log) · [decimal 共享](logs/exact-thread-doctest-2-retry.stdout.log) · [fraction 共享](logs/exact-thread-doctest-3-retry.stdout.log) · [fraction 发送](logs/exact-thread-doctest-4-retry.stdout.log) · [B4 原生](logs/b4-abi-ownership-retry.stdout.log) |
| B2 显示、显式除法、独立黄金向量，以及 B4 静态载体 | [显示](logs/b2-decimal-display.stdout.log) · [除法](logs/b2-explicit-division.stdout.log) · [黄金向量](logs/b2-golden.stdout.log) · [B4 载体](logs/b4-carrier.stdout.log) |

固定种子 `0xb5a` 的独立对照使用 Python 3.14 的 `Decimal` 和 `Fraction`。4,200 个样本覆盖七种舍入、分数四则和 binary64 位模式，结果全部相符。 [原始输出](logs/oracle.stdout.log) · [退出码](logs/oracle.exit)

## 仓库门禁

| 检查 | 结果与原始日志 |
| --- | --- |
| Rust workspace 首跑 | 1,911 通过、2 失败、73 忽略，退出 101。两个失败均为下述教程行尾问题。 [输出](logs/workspace.stdout.log) · [错误输出](logs/workspace.stderr.log) · [退出码](logs/workspace.exit) |
| Rust workspace 复跑 | 1,913 通过、0 失败、73 忽略，退出 0。保留既有平台和工具链门禁的忽略标记。 [输出](logs/workspace-retry.stdout.log) · [错误输出](logs/workspace-retry.stderr.log) · [退出码](logs/workspace-retry.exit) |
| 全仓 Clippy | `--all-targets -- -D warnings`，退出 0。 [输出](logs/clippy.stdout.log) · [错误输出](logs/clippy.stderr.log) · [退出码](logs/clippy.exit) |
| Rust 格式 | 退出 0。 [输出](logs/fmt.stdout.log) · [错误输出](logs/fmt.stderr.log) · [退出码](logs/fmt.exit) |
| benchmark 锁定检查 | 退出 0。 [输出](logs/benchmark-locked.stdout.log) · [错误输出](logs/benchmark-locked.stderr.log) · [退出码](logs/benchmark-locked.exit) |
| 文档链接 | 退出 0。 [输出](logs/docs-final.stdout.log) · [错误输出](logs/docs-final.stderr.log) · [退出码](logs/docs-final.exit) |
| 目录布局 | 退出 0。 [输出](logs/layout.stdout.log) · [错误输出](logs/layout.stderr.log) · [退出码](logs/layout.exit) |
| 文档覆盖率 | 公共 API 6,402/6,402，100.00%。全仓 13,193/14,628，90.19%。退出 0。 [输出](logs/coverage.stdout.log) · [错误输出](logs/coverage.stderr.log) · [退出码](logs/coverage.exit) |
| 工作区差异 | `cmd /c git diff --check`，退出 0。 [输出](logs/git-diff-check-final.stdout.log) · [错误输出](logs/git-diff-check-final.stderr.log) · [退出码](logs/git-diff-check-final.exit) |

## 最大输入与构建环境

Windows x64、Rust 1.96.0 发布构建各测一次，输入准备在测量窗口外。4,096 位系数最大 scale 对齐、4,096 位精度除法及 4,096 位相邻斐波那契分量 GCD，实测相邻安全点最大间隔分别为 660.3、119.2、1,753.7 微秒。三平台产品性能按签收的 B4 协议归 B5D，数据负载预算为 192 MiB。 [工具链](logs/toolchain.stdout.log) · [发布样本](logs/max-input-release.stdout.log)

在独立构建目录设置 `RUST_BIGDECIMAL_DEFAULT_PRECISION=7` 和 `RUST_BIGDECIMAL_DEFAULT_ROUNDING_MODE=HalfUp` 后，七种舍入和双舍入反例的精确测试仍通过。 [重编译](logs/rounding-host-defaults.stderr.log) · [测试](logs/rounding-host-defaults.stdout.log) · [退出码](logs/rounding-host-defaults.exit)

## 冻结差异与载体

已验证的 B5A 数值行为与冻结稿一致。保护范围差异检查退出 0，覆盖冻结原件、版本元数据、intrinsic、语言包装和登记。版本 `1.22 / 30 / 1.1`、B5 静态签名诊断 `X04-TYPE-002`、原生跨线程身份 `X06-RUNTIME-010` 和结果槽接线归 B5C 的载体验收。 [保护范围](logs/protected-scope.command) · [退出码](logs/protected-scope.exit) · [批次定义](../../../20o-b5-0-freeze.md#八版本与实施批)

## 失败与重试

| 首轮结果 | 修正与复跑 |
| --- | --- |
| Runtime 检查退出 101，规范 scale 检查误用了带运行控制的结果别名。 [编译错误](logs/check-runtime-initial.stderr.log) | 改用 Runtime 自身的结果类型，检查退出 0。 [复跑](logs/check-runtime-retry.exit) |
| 单测首轮编译退出 101，安全点回调借用了临时函数项。 [编译错误](logs/runtime-initial.stderr.log) | 将回调绑定到测试作用域，后续完成编译。 [编译输出](logs/runtime-retry.stderr.log) |
| 15 项合跑首轮 13 通过、2 失败。冻结表错误类别键实际为 `kind`，旧计时向量的商按 4,096 位应舍回 `1`。 [首跑](logs/runtime-retry.stdout.log) | 改正字段并换成可核对末位进位的 4,096 位向量。合跑 15 项通过，各自精确入口通过。 [合跑](logs/runtime-final-check.stdout.log) |
| Windows rustdoc 完整名称包含空格，使用 `--exact` 首轮过滤到零项。B4 原生回归首次使用了错误的模块路径，同样命中零项。 [首轮命中核对](logs/exact-audit.stdout.log) | 从列表验证唯一行号后缀并校验实际输出名称。B4 原生回归用源码全名精确执行。五次复跑各命中一项。 [复跑核对](logs/exact-retry-audit.stdout.log) |
| 全仓首跑的 B4 JSON 和 TOML 教程在读围栏时失败。本地页面是 CRLF，Git 属性和提交字节均要求 LF。 [首跑](logs/workspace.stdout.log) | 确认除行尾外字节一致，将两份本地文件恢复为 `HEAD` 字节并核对 Git 差异为零。两个 VM 教程分别精确通过。 [检出修复](logs/restore-b4-checkout-lf.stdout.log) · [JSON 复跑](logs/b4-json-tutorial-retry.stdout.log) · [TOML 复跑](logs/b4-toml-tutorial-retry.stdout.log) |
