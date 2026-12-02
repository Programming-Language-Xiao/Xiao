# B5C 语言承载、双导入与产物

入口为 B5B `0482eb6f`，数值内核来自 B5A `7dc9b55a` 和 B5B。Windows x64 回执包含直接运行、源码移出后的回放及原生产物校验。 [冻结稿](../../../20o-b5-0-freeze.md) · [机器冻结表](../entry-20261202-b5-0/freeze.json) · [B5A](../entry-20261202-b5a/README.md) · [B5B](../entry-20261202-b5b/README.md) · [B4C](../../20o-b4/entry-20261202-b4c/README.md)

## 编号与承载

静态类型 `decimal`、`fraction`、`random_state` 允许同 Runtime 线程的变量、赋值和函数签名。TAC 类型标记分别为 21、22、23，C ABI 标签分别为 20、21、22。调用借读按声明顺序绑定的必填参数，可在源码使用同名参数。成功后调用者拥有独立输出槽内的新值。测试同时运行 LEB128 与固定 U16 的 TAC 编解码。 [精确入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b5_carrier.rs) · [ABI](../../../../../core/rust/crates/xiao-runtime-abi/README.md)

| 编号 | 规范导出 | C 符号 |
| ---: | --- | --- |
| 90 | `stdlib.decimal.parse` | `xiao_runtime_decimal_parse` |
| 91 | `stdlib.decimal.from_lint` | `xiao_runtime_decimal_from_lint` |
| 92 | `stdlib.decimal.from_lfloat` | `xiao_runtime_decimal_from_lfloat` |
| 93 | `stdlib.decimal.to_lfloat` | `xiao_runtime_decimal_to_lfloat` |
| 94 | `stdlib.decimal.format` | `xiao_runtime_decimal_format` |
| 95 | `stdlib.decimal.add` | `xiao_runtime_decimal_add` |
| 96 | `stdlib.decimal.sub` | `xiao_runtime_decimal_sub` |
| 97 | `stdlib.decimal.mul` | `xiao_runtime_decimal_mul` |
| 98 | `stdlib.decimal.div` | `xiao_runtime_decimal_div` |
| 99 | `stdlib.decimal.round` | `xiao_runtime_decimal_round` |
| 100 | 墓碑 | — |
| 101 | `stdlib.decimal.quantize` | `xiao_runtime_decimal_quantize` |
| 102 | `stdlib.decimal.compare` | `xiao_runtime_decimal_compare` |
| 103 | `stdlib.decimal.equal` | `xiao_runtime_decimal_equal` |
| 104 | `stdlib.decimal.hash` | `xiao_runtime_decimal_hash` |
| 105 | `stdlib.fractions.make` | `xiao_runtime_fractions_make` |
| 106 | `stdlib.fractions.numerator` | `xiao_runtime_fractions_numerator` |
| 107 | `stdlib.fractions.denominator` | `xiao_runtime_fractions_denominator` |
| 108 | `stdlib.fractions.format` | `xiao_runtime_fractions_format` |
| 109 | `stdlib.fractions.add` | `xiao_runtime_fractions_add` |
| 110 | `stdlib.fractions.sub` | `xiao_runtime_fractions_sub` |
| 111 | `stdlib.fractions.mul` | `xiao_runtime_fractions_mul` |
| 112 | `stdlib.fractions.div` | `xiao_runtime_fractions_div` |
| 113 | `stdlib.fractions.compare` | `xiao_runtime_fractions_compare` |
| 114 | `stdlib.fractions.from_decimal` | `xiao_runtime_fractions_from_decimal` |
| 115 | `stdlib.fractions.to_decimal` | `xiao_runtime_fractions_to_decimal` |
| 116 | `stdlib.fractions.to_float_lossy` | `xiao_runtime_fractions_to_float_lossy` |
| 117 | `stdlib.statistics.mean` | `xiao_runtime_statistics_mean` |
| 118 | `stdlib.statistics.median` | `xiao_runtime_statistics_median` |
| 119 | `stdlib.statistics.variance` | `xiao_runtime_statistics_variance` |
| 120 | `stdlib.statistics.stddev` | `xiao_runtime_statistics_stddev` |
| 121 | `stdlib.random.algorithm` | `xiao_runtime_random_algorithm` |
| 122 | `stdlib.random.seed` | `xiao_runtime_random_seed_value` |
| 123 | `stdlib.random.next` | `xiao_runtime_random_next` |
| 124 | `stdlib.random.uint64` | `xiao_runtime_random_uint64` |
| 125 | `stdlib.random.unit_float` | `xiao_runtime_random_unit_float` |

`xiao_runtime_random_seed_value` 构造显式状态。既有选择器通过 `xiao_runtime_random_seed` 使用自己的种子入口。发布静态库的全局 Runtime 符号对账验证 35 项追加。 [导出差分](logs/release-symbols.stdout.log) · [退出码](logs/release-symbols.exit)

## 版本差分与兼容

升版本前，新实现以 ABI 1.21、生成器 29 实际生成 B5 归档及字节码。原 B4 核心不识别 TAC 类型标签 21，预检报 `X11-XIAOC-001`，退出 2、零事件。带 B5 接线的未升级核心执行退出 0。三个新 ABI 标签和 35 个新符号逐项对账后，将 ABI 升为 **1.22**，生成器升为 **30**。归档索引继续使用 **1.1**，沿用依赖指纹和版本字段。用于尺寸守卫的固定归档实测从 1,167 增至 1,169 字节，固定字节码仍为 1,256 字节。 [升级前探针](logs/pre-version-probe-retry.stdout.log) · [差分](logs/pre-version-diff.stdout.log) · [尺寸首跑](logs/size-first.stderr.log)

两代核心分别使用 `c10c6853` 的源码和当前工作区。两代都从同一份 B4 源文件重建归档及 O0、O3 原生映像，归档缓存各验证冷写与热命中，再移走旧源文件。另用两组 B5 原件运行跨代校验，共 32 项。 [矩阵](compatibility-matrix.json) · [原始输出](logs/compatibility-final.stdout.log) · [退出码](logs/compatibility-final.exit)

| 生产 → 消费 | `.xiaoc` | `.xar` | 原生元数据 |
| --- | --- | --- | --- |
| 29 → 29 | 执行通过 | 执行通过 | 校验通过 |
| 30 → 30 | 执行通过 | 执行通过 | 校验通过 |
| 30 → 29 | `X11-XIAOC-001` | `X17-XAR-007` | `X17-XAR-007` |
| 29 → 30 | `X11-XIAOC-001` | `X17-XAR-007` | `X17-XAR-007` |

跨代拒绝均退出 2、零用户事件。历史原生夹具读取原有生成器和 ABI，再用夹具的版本范围校验并断言当前标准库身份拒绝。 [历史 args 夹具](../../../../../core/rust/crates/xiao-driver/tests/support/b3_args_cli_native.rs) · [历史 fs 夹具](../../../../../core/rust/crates/xiao-driver/tests/support/b3_fs_native.rs) · [历史封存审计](logs/historical-audit.stdout.log) · [历史负例自测](logs/historical-negatives.exit)

## 双导入与隔离

| 规范身份 | 两种拼写 | 导出 |
| --- | --- | --- |
| `stdlib.decimal` | `std.decimal`、`stdlib.decimal` | 14 项 |
| `stdlib.fractions` | `std.fractions`、`stdlib.fractions` | 12 项 |
| `stdlib.statistics` | `std.statistics`、`stdlib.statistics` | 4 项浮点与 3 项 B1 整数 |
| `stdlib.random` | `std.random`、`stdlib.random` | 5 项 |

每个模块在两种拼写下执行带别名的限定导入、带别名的选择导入和无别名选择导入，分别验证源码完整、移除导出、移除模块，共 72 组。缺少导出和模块的诊断分别为 `X05-MODULE-005` 与 `X05-MODULE-004`，均退出 1、零事件。普通包的四个同名子模块在同一进程返回各自结果，私有原语直接调用被静态拒绝。登记中的三个新模块与浮点统计扩展均为 `planned`，浮点扩展以 `stdlib.statistics.float` 单独登记，整数统计保有 B1 登记。 [类型与隔离](logs/b5-types-final.stdout.log) · [登记](../../../../module-registry.json)

## 产物与运行

B5 两套导入样本各写入、命中缓存并在移走源码后回放 `.xiaoc` 与 `.xar`。四次便携载体回放和四份原生映像执行同一组 35 项库调用、数值断言和失败后重试。 [回放日志](logs/b5-replay-final.stdout.log) · [退出码](logs/b5-replay-final.exit)

Windows 用 LLVM 22.1.2 和 MSVC 构建。四份 COFF 均为 `Complete`，观察组件等于声明组件，为 `containers`、`decimal`、`env`、`fractions`、`random`、`rc`、`statistics`、`value`、`weak`。未分类 Runtime 符号均为零。四份映像的协议验证退出 0，产品摘要与映像 SHA-256 一致。 [原生精确入口](logs/b5-native-final.stdout.log) · [退出码](logs/b5-native-final.exit) · [工具链](logs/toolchain.stdout.log)

| B5 样本 | O0 映像摘要前缀 | O3 映像摘要前缀 |
| --- | --- | --- |
| decimal 短写 | `47a12102` | `510ff499` |
| decimal 全写 | `7e88db49` | `5a125e2e` |

四份映像正常执行退出 0、零 stdout 和 stderr。截止退出 2、报 `X09-DRIVER-002`，同时收到取消则先报 `X09-DRIVER-001`。独立 C 探针直接链接发布库，验证三个标签、强引用复制与释放、均值的 binary64 位模式、状态 0/1/2/3/6。探针在原生入口内设置取消，验证状态 8 和原输出保留，进程退出 2。Rust ABI 精确入口逐类型验证线程拒绝 `X06-RUNTIME-010`、受控分配失败 `X06-RUNTIME-011` 及重试。 [能力与控制](logs/b5-control-final.stdout.log) · [C 执行](logs/c-probe-final.stdout.log) · [C 取消](logs/c-probe-control-final.stdout.log) · [ABI 精确入口](logs/abi-retry.stdout.log)

ZIP 中保留映像、链接映射、LLVM、`.xiaomta`、索引、协议帧与验证 JSON。封存逐件重读校验 357 项。 [原件](windows-artifacts.zip) · [逐件清单](windows-artifact-manifest.json) · [封存日志](logs/pack-evidence-final.stdout.log) · [验收对账](logs/evidence-audit-final.stdout.log)

## 失败与重试

| 首轮观察 | 修正与复验 |
| --- | --- |
| 首次从磁盘盘符路径解包时命中 Git 的 tar，退出 128。 | 使用 Windows 自带 tar 解包，B4 核心与发布库均构建成功。 [首败](logs/b4-extract-initial.stderr.log) · [复跑](logs/b4-core-build.exit) · [发布库](logs/b4-release-runtime.exit) |
| Runtime 适配误传统计布尔裸值，随后 LLVM 组件助手的模块路径有误，两次检查均退出 101。 | 按冻结签名传入借读 Runtime 值，修正助手路径。 [首败](logs/check-initial.stderr.log) · [次轮](logs/check-retry.stderr.log) · [构建](logs/pre-version-build.exit) |
| 升级前协议探针漏传 `max_call_depth`，回收帧报协议错误。 | 补齐运行选项，复跑实际写出 B5 归档并保存跨核心差分。 [首败](logs/pre-version-probe.stderr.log) · [复跑](logs/pre-version-probe-retry.exit) |
| 新入口首次编译混用了 `IntrinsicId` 与 IR/TAC 的 `u32` 编号。 | 使用编号的原始值核对实际指令。 [首败](logs/b5-carrier-initial.stderr.log) · [复跑](logs/b5-types-first.exit) |
| 回放中根命名空间选择导入多记 JSON/TOML，原生首轮缺失从函数体转出的 ABI 声明。 | 以 TAC 指令对识别实际选择导入，主入口和函数统一识别值槽 ABI 声明。回放与原生复跑通过。 [回放首败](logs/b5-replay-first.stderr.log) · [原生首败](logs/b5-native-first.stderr.log) |
| Rust ABI 用例在第二次失败前保留旧挂起错误，读到了首个错误码。 | 在独立故障之间清理已核对的挂起错误。 [首败](logs/abi-exact.stderr.log) · [复跑](logs/abi-retry.exit) |
| 覆盖率复查与 workspace 构建争用 Cargo 锁，Rust 适配器等待超时。 | 覆盖率直接使用已构建的 Rust 适配器重新解析当前源码。 [超时](logs/coverage.stdout.log) · [复跑](logs/coverage-retry.exit) |
| 全仓首跑发现旧负例仍将 90 当作空号、旧载体硬编码版本，且 B1 无别名统计导入沿整文件拼接，应用作用域没有 B5 私有原语。 | 空号使用 126，墓碑继续检验 100。当前产物断言使用版本常量。统计模块通过规范身份接入；B1 整数接口与黄金输出全部复跑通过。 [首跑](logs/workspace.stderr.log) · [B1 复跑](logs/b1-contract-retry.stdout.log) · [双导入复跑](logs/b5-types-final.stdout.log) |
| Clippy 首跑发现测试的关联函数需要 Rust 1.87。 | 使用满足既有 MSRV 的标准库路径。 [首跑](logs/clippy.stderr.log) · [复跑](logs/clippy-retry.exit) |

## 验证门禁

每项精确入口的原始日志和退出码均在同目录。Windows 门禁由 `pwsh` 执行。原生精确入口显式启用 LLVM 与本批发布库。

| 门禁 | 输出与退出码 |
| --- | --- |
| B5 类型/IR/TAC、回放、能力/控制、原生 | 四项分别 1 通过、0 失败、0 忽略。 [类型](logs/b5-types-first.stdout.log) · [回放](logs/b5-replay-final.stdout.log) · [控制](logs/b5-control-final.stdout.log) · [原生](logs/b5-native-final.stdout.log) |
| B4 载体 | 默认 3 项通过，原生 1 项另行精确通过。 [默认](logs/b4-carrier-final.stdout.log) · [原生](logs/b4-carrier-native-final.stdout.log) |
| Rust workspace | 206 组，1,932 通过、0 失败、74 忽略。 [标准输出](logs/workspace-retry.stdout.log) · [标准错误](logs/workspace-retry.stderr.log) · [退出码](logs/workspace-retry.exit) |
| Clippy | [标准输出](logs/clippy-retry.stdout.log) · [标准错误](logs/clippy-retry.stderr.log) · [退出码](logs/clippy-retry.exit) |
| 格式 | [输出](logs/fmt-final.stdout.log) · [退出码](logs/fmt-final.exit) |
| 文档与布局 | [文档](logs/docs.stdout.log) · [退出码](logs/docs.exit) · [布局](logs/layout-final.stdout.log) · [退出码](logs/layout-final.exit) |
| 文档覆盖率 | 公共 API 6,428/6,428（100%），全仓 13,315/14,752（90.26%）。 [原始计数](logs/coverage-final.stdout.log) · [退出码](logs/coverage-final.exit) |
| 工作区差异 | [标准输出](logs/git-diff-check.stdout.log) · [标准错误](logs/git-diff-check.stderr.log) · [退出码](logs/git-diff-check.exit) |
