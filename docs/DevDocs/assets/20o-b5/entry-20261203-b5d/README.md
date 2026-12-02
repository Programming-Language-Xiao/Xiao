# B5D 教程、验收与 B6 交接

四份 UseDocs 对应 B5-0 冻结源码及 UTF-8/LF 黄金。每篇各有 VM 与受控原生精确入口。入口从正式页面提取源码，执行 `std.*` 和 `stdlib.*` 两种导入。原生入口分别执行 O0 和 O3，并核对产品验证器的组件、映像摘要与 Windows 链接映射。 [十进制](../../../../UseDocs/library/decimal.md) · [分数](../../../../UseDocs/library/fractions.md) · [浮点统计](../../../../UseDocs/library/statistics.md#b5-浮点统计) · [确定性随机](../../../../UseDocs/library/random.md)

B5A 验证 decimal 和 fractions 内核及边界，B5B 验证统计位模式和随机序列，B5C 验证 35 项签名、双路径及载体。B5 的 Runtime ABI 为 1.22，生成器为 30，归档索引为 1.1。 [B5A](../entry-20261202-b5a/README.md) · [B5B](../entry-20261202-b5b/README.md) · [B5C](../entry-20261203-b5c/README.md) · [B5-0](../../../20o-b5-0-freeze.md)

## 平台与维护回归

| 实际宿主 | 教程精确入口 | 原生产物 | B5-0 探针 | B5D 远端工件 |
| --- | --- | --- | --- | --- |
| Windows MSVC x64 | 8 条，各 `1 passed / 0 failed / 0 ignored` | 16 件 COFF `Complete`，逐件绑定同次链接映射 | 两种配置，各 108 条语义行与冻结原件一致 | 待取证 |
| WSL Linux GNU x64 | 8 条，各 `1 passed / 0 failed / 0 ignored` | 16 件 ELF `Complete` | 两种配置，各 108 条语义行与冻结原件一致 | 待取证 |
| macOS ARM64 | 待取证 | 待取证 | 待取证 | 待取证 |

维护回归的三个原生作业均执行本机 VM 和原生教程入口、B5-0 宿主探针及性能矩阵。工件名为 `b5d-<平台>-<run_id>-<run_attempt>`。基线 `46961834755` 第 1 次尝试在 `91dc8d92` 上六作业成功。本批工作区的三平台 B5D 工件尚待回传。 [平台回执](platforms.json) · [基线维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46961834755/attempts/1)

## 性能负载

| 模块 | 规模 | 公共 API 负载 |
| --- | --- | --- |
| decimal | 1,024、2,048、4,096 位及 4,097 位超限 | 不同 scale 的加法对齐、全 9 进位、解析超限 |
| fractions | 1,024、2,048、4,096 位及 4,097 位超限 | 相邻斐波那契分量的互质 GCD、有大公因数的约分、分量超限 |
| statistics | 16,384、32,768、65,536 项及 65,537 项超限 | 乱序中位数、最大有限数与最小次正规数混合的总体标准差、项数超限 |
| random | 16,384、32,768、65,536 步 | 从同一种子推进两条独立序列，比较最终状态与独立黄金 |

每个平台有 72 个组合、360 个独立进程。每个进程预热一次，按冻结校准规则测量，输入准备、编译、输出及黄金比较均在计时窗口外。每档以五批的耗时中位数和 RSS 增量最大值判定，VM ≤10 秒，原生 O0/O3 各 ≤2 秒，RSS 增量 ≤192 MiB。沿用已签收的翻倍比 ≤3，每个负载只在最小相邻两档判比，更大档仍判时间与 RSS。 [测量入口](../../../../../tools/gates/b3-module-performance.py) · [负载源码](../../../../../tools/gates/b5-numeric-workloads.py) · [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

| 本机目标 | 通过组合 / 批次 | VM 最大中位数 | O0 最大中位数 | O3 最大中位数 | 最大 RSS 增量 | 最大判定翻倍比 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows MSVC x64 | 72 / 360 | 6.213 s | 178.891 ms | 173.428 ms | 12.34 MiB | 2.698 |
| WSL Linux GNU x64 | 72 / 360 | 2.914 s | 153.509 ms | 142.118 ms | 11.31 MiB | 2.811 |
| macOS ARM64 | 待取证 | — | — | — | — | — |

两平台复算退出 0。分数互质 GCD 的 2,048→4,096 位档有观测翻倍比超过 3，Windows 最大为 3.104，WSL Linux 最大为 3.136。该相邻档按既有规则保留比值记录并核对绝对时间和 RSS。 [各模块及优化档](platforms.json)

```powershell
python -B -X utf8 tools/gates/b3-module-performance.py --suite b5 --target x86_64-pc-windows-msvc --output-dir target/b5d/new-attempt/performance
python -B -X utf8 tools/gates/b3-module-performance.py --suite b5 --audit target/b5d/new-attempt/performance
```

## 登记与交接

四项登记已补齐正式教程及验证入口。远端 B5D 工件及 macOS 原生执行待补，`stdlib.decimal`、`stdlib.fractions`、`stdlib.statistics.float`、`stdlib.random` 为 `planned`。浮点统计在原教程中有独立小节，B1 整数统计沿用其 `verified` 登记。收口回执记录 registry 逐项差分和回滚条件。 [收口回执](closeout.json) · [registry](../../../../module-registry.json)

B5 收口状态为 `restricted`，`b5_passed=false`。B6 交接包含 35 项签名、限额、错误、版本、值类型和延期边界。JSON 与 TOML 逐字段一致，`b6_started=false`。 [B6 JSON](b6-handoff.json) · [B6 TOML](b6-handoff.toml) · [B6 规划](../../../20o-b6-native-tools-plan.md)

## 首败与复核

Windows 教程首编改正了 stdout 能力常量的导入。两平台性能首跑在分数语料中将多位字符串传给 `lint`，准备阶段触发 `X06-RUNTIME-012`。独立重跑改用显式 `lint` 整数字面量。统计负载在同一份数组上重复调用，以减少每次校准重新准备输入的开销。布局首跑缺夹具目录交接信息，补齐三个目录的职责与阶段后通过。 [首败、重试与门禁](evidence.json) · [本机日志归档](local-evidence.zip)

Windows 全仓首跑退出 101，既有 B3 并发用例触发 `X09-DRIVER-002`，运行控制用例缺少预期的 `control.txt`。同一源码快照在 WSL 本地文件系统全仓复跑退出 0，1,937 项通过、0 项失败、80 项忽略。Windows 的 Clippy、B4 四条教程精确回归、B1 计数守卫 28/28 均通过。fmt、docs、UseDocs、layout、工作流语法和 Git 差异检查均退出 0。文档覆盖率为公共 API 6,431/6,431（100%）与全仓 13,322/14,763（90.24%）。 [门禁及失败原件](evidence.json)

八个自反例覆盖精确计数、黄金失配、COFF 映射、性能批次、平台缺失、提前升级登记、交接字段缺失和 B6 开工标记。仓库根运行下列命令可复核收口原件并重放自反例。 [自反例回执](self-negative-result.json) · [复核脚本](validate.py)

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b5/entry-20261203-b5d/validate.py
python -B -X utf8 docs/DevDocs/assets/20o-b5/entry-20261203-b5d/validate.py --self-test
```
