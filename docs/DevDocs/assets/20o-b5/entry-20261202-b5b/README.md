# B5B statistics 与 random Runtime 回执

入口提交 `7dc9b55a`。本批交付浮点统计和显式随机状态的 9 个 Rust 操作，复用 B5A 强句柄、比值舍入和安全点。 [冻结稿](../../../20o-b5-0-freeze.md) · [机器冻结表](../entry-20261202-b5-0/freeze.json) · [B5A 回执](../entry-20261202-b5a/README.md)

## 实现映射

| 冻结入口 | Runtime 实现 |
| --- | --- |
| `statistics.mean`、`median` | 版本 `1`。借读一维有限 `float` 数组，先查上限、空集和样本最小项数，再按索引验证元素。均值精确求和后一次舍入。中位数在两个紧凑的 64 位缓冲区归并，偶数长度精确平均中央两项。正负零按同值排序，结果零统一为 `+0.0`。 [统计内核](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/statistics.rs) |
| `statistics.variance`、`stddev` | 以 `2^-1074` 为单位解码并精确归约 `S` 和 `Q`。用无符号整数保存 `nQ − S²`，分母为 `n × (n − sample) × 2^2148`。标准差先缩放精确比值，再取整数下根并比较精确平方中点。正常、次正规及溢出边界均依最近偶数规则确定最终位模式。 [统计内核](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/statistics.rs) · [共用 binary64 舍入](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/binary64.rs) |
| `random.algorithm`、`seed`、`next` | 固定的非加密 `splitmix64-v1`，种子 `0..=2^64−1` 原样保存。每次回绕加法推进一步，产生独立强句柄。加法与混合置换保证不同种子在同一步的完整混合词各异，原选择器的零种子替换和高低位折叠不参与。 [随机内核](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/random.rs) |
| `random.uint64`、`unit_float` | 读取当前状态并混合，刚种下的零直接读为零。首次抽样先推进，完整混合词用规范 `lint` 输出。高 53 位精确缩放到 `[0,1)`，多个强引用可从同一起点独立重放。 [随机内核](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/random.rs) |

统计上限为 65,536 项。两份归并缓冲区共请求至多 1,048,576 字节，比较次数至多 `n × ceil(log2(n))`。归约的 `nQ` 和 `S²` 少于 `2^4228`，最宽的平方中点比较至多 6,378 位，均落在 8,192 位暂存预算内。数组单测以堆分配观察核对两份缓冲区的峰值。 [统计内核](../../../../../core/rust/crates/xiao-runtime/src/numeric_values/statistics.rs) · [上限实测](logs/exact-statistics_limits_and_scratch_budget.stdout.log)

扫描及归并达到 4,096 字节或 1,024 项的较早边界即检查运行控制。归并按每次搬运最多四个 64 位字保守计量，宿主大整数原语逐次前后检查。排序缓冲区、结果字符串及状态句柄走可失败分配，有界宿主整数原语内部沿用 B5A 的依赖分配器。结果都经过最终安全点再交付。 [运行控制](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs) · [运行控制单测](logs/exact-statistics_checkpoints_cover_scan_reduction_and_merge.stdout.log)

## 测试矩阵

13 项新增单测以完整名称和 `--exact` 逐一执行。两项线程编译失败测试从 rustdoc 列表选取唯一行号后缀。每次结果核对测试名及 `1 passed / 0 failed / 0 ignored`。日志目录为每条命令保存 `.command`、`.stdout.log`、`.stderr.log` 和 `.exit`。 [单测列表](logs/runtime-test-list.stdout.log) · [文档测试列表](logs/doctest-list.stdout.log) · [命中核对](logs/evidence-audit.stdout.log) · [退出码](logs/evidence-audit.exit)

| 范围 | 证据 |
| --- | --- |
| 统计版本 1，四操作固定向量，总体与样本分母，改序逐位一致，次正规及方差与标准差的独立溢出 | [冻结向量](logs/exact-frozen_statistics_vectors_and_permutations.stdout.log) |
| 偶数中位、正负零、正常和次正规中点、同距取偶、最大有限值与理论下一点 | [舍入边界](logs/exact-statistics_midpoint_ties_and_overflow_threshold.stdout.log) |
| 对比精确相邻中点，实测半间距误差界，标准差用平方中点验证 | [误差界](logs/exact-statistics_half_spacing_error_bound.stdout.log) |
| `STATISTICS_EMPTY`、`STATISTICS_LIMIT_EXCEEDED`、`X06-RUNTIME-002/009/012`，外层形状、样本单项、非有限元素和首错索引 | [统计错误](logs/exact-statistics_error_identities_and_validation_order.stdout.log) |
| 65,536 项含端点、65,537 项超限、两个缓冲区、源数组顺序及位模式、整数位数冻结表 | [限额与借读](logs/exact-statistics_limits_and_scratch_budget.stdout.log) · [项数超限](logs/exact-statistics_error_identities_and_validation_order.stdout.log) |
| 统计入口、扫描、宿主前后、归并及最终安全点，取消 `X09-DRIVER-001` 和截止 `X09-DRIVER-002` | [中断与重试](logs/exact-statistics_checkpoints_cover_scan_reduction_and_merge.stdout.log) |
| 两个统计缓冲区独立注入 `X06-RUNTIME-011`、释放和原输入重试 | [统计分配](logs/exact-statistics_allocation_failure_reclaims_and_retries.stdout.log) |
| 最大合法动态范围与长度的安全点及耗时 | [开发构建](logs/exact-statistics_maximum_input_checkpoint_pause.stdout.log) · [发布构建](logs/maximum-input-release.stdout.log) |
| 5 个种子各 4 步，完整混合词与单位浮点，算法标识、非加密、状态位数和单步 | [随机冻结向量](logs/exact-frozen_random_vectors_and_manifest.stdout.log) |
| 种子上下界、超域 `X06-RUNTIME-012`、原碰撞例、回绕、规范 `lint` 输出和 `[0,1)` 两端 | [种子与碰撞](logs/exact-random_seed_range_collisions_and_wraparound.stdout.log) |
| 同线程强引用重放，两个线程各自种下同一个种子 | [别名与并发重放](logs/exact-random_state_aliases_replay_across_threads.stdout.log) |
| `X06-RUNTIME-002` 的实参类型、句柄类型与载荷布局，优先于取消或截止 | [随机类型拒绝](logs/exact-random_wrong_handle_precedes_run_control.stdout.log) |
| 算法名、输出词、种子与新状态的分配失败，最终中断释放和重试 | [随机分配与中断](logs/exact-random_allocation_and_interruption_reclaim_results_and_retry.stdout.log) |
| 随机状态的 Rust 线程约束，B4 既有通道拒绝跨线程 `X06-RUNTIME-010`，既有调用签名拒绝 `X04-TYPE-002` | [Send](logs/random-thread-doctest-46.stdout.log) · [Sync](logs/random-thread-doctest-52.stdout.log) · [B4 原生](logs/b4-abi-thread.stdout.log) · [B1 静态调用](logs/b1-static-calls.stdout.log) |
| B1 整数统计和选择器、B5A 分数舍入、既有取消优先于截止 | [整数统计](logs/b1-vm.stdout.log) · [选择器](logs/selector-vector.stdout.log) · [分数](logs/fraction-binary64-regression.stdout.log) · [取消优先](logs/runtime-cancellation-priority.stdout.log) |

Windows x64 MSVC 与 WSL Linux x64 GNU 使用 Rust 1.96.0。8 行统计输出和 20 行随机输出逐字比对，两边均与 B5-0 独立复算过的冻结向量一致。统计日志中的无穷编码对应已核对的 `X06-RUNTIME-009`。 [Windows 工具链](logs/toolchain.stdout.log) · [Linux 工具链](logs/linux-toolchain.stdout.log) · [Linux 统计](logs/linux-exact-statistics-vectors.stdout.log) · [Linux 随机](logs/linux-exact-random-vectors.stdout.log) · [逐位比对](logs/cross-platform-vectors.stdout.log) · [退出码](logs/cross-platform-vectors.exit)

Windows 发布构建以 65,536 项、最大有限值与最小次正规值交错的输入观测一次。输入准备在测量窗口外，均值、中位数、方差及标准差相邻安全点的最大实测间隔分别为 331.6、43.5、715.4 和 67.3 微秒。 [时间和安全点计数](logs/maximum-input-release.stdout.log) · [退出码](logs/maximum-input-release.exit)

## 仓库门禁

| 检查 | 结果与原始日志 |
| --- | --- |
| Rust workspace | 1,925 通过、1 失败、73 忽略，退出 101。唯一失败为 B3 并发载体的 `stdlib/first` 截止，入口提交对照复现。 [命令](logs/workspace.command) · [输出](logs/workspace.stdout.log) · [错误输出](logs/workspace.stderr.log) · [退出码](logs/workspace.exit) · [汇总核对](logs/workspace-audit.stdout.log) |
| 全仓 Clippy | `--all-targets -- -D warnings`，退出 0。 [命令](logs/clippy.command) · [输出](logs/clippy.stdout.log) · [错误输出](logs/clippy.stderr.log) · [退出码](logs/clippy.exit) |
| Rust 格式 | 退出 0。 [命令](logs/fmt-final.command) · [输出](logs/fmt-final.stdout.log) · [错误输出](logs/fmt-final.stderr.log) · [退出码](logs/fmt-final.exit) |
| 文档链接 | 退出 0。 [命令](logs/docs.command) · [输出](logs/docs.stdout.log) · [错误输出](logs/docs.stderr.log) · [退出码](logs/docs.exit) |
| 目录布局 | 退出 0。 [命令](logs/layout.command) · [输出](logs/layout.stdout.log) · [错误输出](logs/layout.stderr.log) · [退出码](logs/layout.exit) |
| 文档覆盖率 | 公共 API 6,420/6,420，100.00%。全仓 13,266/14,696，90.27%。退出 0。 [命令](logs/coverage.command) · [输出](logs/coverage.stdout.log) · [错误输出](logs/coverage.stderr.log) · [退出码](logs/coverage.exit) |
| 工作区差异 | `cmd /c git diff --check` 退出 0。新增 Rust 文件及本回执另经 `git diff --no-index --check` 核对。 [命令](logs/git-diff-check.command) · [输出](logs/git-diff-check.stdout.log) · [错误输出](logs/git-diff-check.stderr.log) · [退出码](logs/git-diff-check.exit) · [新增文件核对](logs/untracked-diff-check.stdout.log) |

## 冻结差异与载体

本批实测与冻结契约一致。冻结原件、版本元数据、两份锁文件、intrinsic、语言包装与登记的差异检查退出 0。新增入口的源码 `X04-TYPE-002`、原生 `X06-RUNTIME-010` 和结果槽接线随 B5C 验收。macOS ARM64 原生、Windows/Linux/macOS 的 VM/O0/O3 和产品性能矩阵随 B5D 验收。 [保护范围](logs/protected-scope.command) · [退出码](logs/protected-scope.exit) · [批次定义](../../../20o-b5-0-freeze.md#八版本与实施批)

## 失败与重试

| 首轮结果 | 修正与复跑 |
| --- | --- |
| Runtime 检查退出 101，统计元素索引的 `DiagnosticParam::Integer` 参数应为 `i128`。 [编译错误](logs/runtime-check-initial.stderr.log) | 索引改用 `i128`，Runtime 检查退出 0。 [退出码](logs/runtime-check-retry.exit) |
| Runtime 数值合跑 27 通过、1 失败、0 忽略。限额测试查找 `statistics_items`，冻结表键为 `statistics_input_items`。 [首轮输出](logs/runtime-tests-initial.stdout.log) · [退出码](logs/runtime-tests-initial.exit) | 对齐冻结表键后，合跑 28 通过、0 失败、0 忽略并逐条复验。 [复跑输出](logs/runtime-tests-retry.stdout.log) · [退出码](logs/runtime-tests-retry.exit) |
| 全仓的 `carrier_concurrency_value_boundaries` 在运行 `stdlib/first` 时触发原有的 10 秒截止，报 `X09-DRIVER-002`。 [全仓原始输出](logs/workspace.stdout.log) | 当前工作区精确复跑及独立 `7dc9b55a` 工作树均在同一断言处复现相同错误，两次退出 101。 [当前复跑](logs/b3-concurrency-exact-retry.stderr.log) · [当前退出码](logs/b3-concurrency-exact-retry.exit) · [基线复跑](logs/baseline-b3-concurrency-exact.stderr.log) · [基线退出码](logs/baseline-b3-concurrency-exact.exit) |
