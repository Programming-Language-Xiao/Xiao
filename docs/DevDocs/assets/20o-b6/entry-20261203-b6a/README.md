# B6A 正则 Runtime 内核回执

工作区入口为 `999336a4`。本批实现 `regex_program` 和五个 Runtime 入口。语言签名、VM、原生 ABI 与载体接线列入冻结表的 B6C。 [冻结稿](../../../20o-b6-0-freeze.md) · [冻结 JSON](../entry-20261203-b6-0/freeze.json)

## 实现映射

| 冻结入口 | Runtime 实现 |
| --- | --- |
| `compile` | 先查模式 UTF-8 字节数，使用锁定的 AST 解析器，再按前序检查方言、显式组数和量词端点。翻译成同一份 HIR，按顺序编译查找和绝对锚定的两份 Thompson NFA，各自检查编译字节、成品字节与状态数。结果使用线程内不可变强句柄。 [编译](../../../../../core/rust/crates/xiao-runtime/src/regex/pattern.rs) |
| `find`、`captures` | 用 PikeVM 的左端优先语义查找首次命中。先收集字节端点，再遍历一遍有用的原串前缀，转换为零基 Unicode 标量半开区间。捕获按源码组号展平，保留经 HIR 化简省掉的组号。 [匹配](../../../../../core/rust/crates/xiao-runtime/src/regex/mod.rs) |
| `is_full_match` | 在 HIR 两侧添加绝对锚点，以锚定程序完成匹配。两份程序分别按自己的状态数和源码显式组数计费。 [编译与锚定](../../../../../core/rust/crates/xiao-runtime/src/regex/pattern.rs) |
| `replace_all` | 先验证模板，再在原串上下文中搜索。逐次预扣工作量，包含实际执行的终末未命中搜索。先检查命中数，再检查要复制或展开的字节数。空命中后按标量推进，无命中时保留原文本对象的独立强引用。 [替换](../../../../../core/rust/crates/xiao-runtime/src/regex/replacement.rs) |

五个入口借读输入，沿用共享运行控制回调。在有界宿主操作前后检查，自行遍历按累计 4,096 字节或 1,024 项检查。单次调用持有搜索缓存，通过最终安全点后交付结果。受控缓冲区、对象载荷和头部分配失败沿 `X06-RUNTIME-011`。 [运行控制](../../../../../core/rust/crates/xiao-runtime/src/operation_control.rs) · [所有权回归](logs/exact-root_control_and_failed_publication_release_results.stdout.log)

## 测试矩阵

15 项单测按完整用例名逐项执行。2 项线程边界文档测试按 Rustdoc 列表中唯一的行号后缀执行，同时核验输出的完整用例名。各项最终均为 `1 passed / 0 failed / 0 ignored`，退出 0。每份标准输出旁保存命令、标准错误和退出码。 [命中核验](logs/exact-audit-final.stdout.log)

| 范围 | 原始结果 |
| --- | --- |
| 四项正则错误及类别、机器表各限额、Runtime 类型和分配错误身份、根取消和截止身份 | [冻结表核对](logs/exact-frozen_manifest_and_error_identities.stdout.log) |
| 反向引用、环视、命名组、嵌套量词和字符类、集合运算、旗标及扩展断言拒绝。验证模式字节、AST 解析、AST 前序、HIR 翻译的优先级 | [错误顺序](logs/exact-dialect_rejects_in_parse_and_ast_order.stdout.log) |
| 4,096 模式字节、深度 32、16 个显式组、计数端点 1,024 及其超限。两份 NFA 状态数核对，NFA 的 262,144 字节和 2,048 状态限制 | [编译边界](logs/exact-pattern_depth_groups_and_counted_repetition_limits.stdout.log) · [NFA](logs/exact-nfa_byte_and_state_limits.stdout.log) |
| 左端优先、分支顺序、贪婪和惰性、整次命中、重复组最后参与、缺席及空参与、标量区间 | [查找与捕获](logs/exact-leftmost_first_capture_slots_and_scalar_boundaries.stdout.log) |
| Unicode 16.0.0 属性和别名、Perl 类及反类、POSIX 类、大小写简单折叠、单词边界、原样匹配 | [Unicode](logs/exact-unicode_properties_case_folding_and_no_normalization.stdout.log) |
| 全局与作用域旗标及清除、LF/CR、绝对首尾、行首尾、全匹配分支 | [旗标与锚点](logs/exact-global_and_scoped_flags_and_absolute_full_match.stdout.log) |
| 262,144 文本字节、16,777,216 单次工作量、67,108,864 替换累计工作量及终末未命中预扣 | [单次搜索](logs/exact-text_byte_and_per_search_work_limits.stdout.log) · [替换累计](logs/exact-replacement_charges_the_terminal_miss_to_cumulative_work.stdout.log) |
| 模板语法、组号、无匹配仍校验、原串锚点和单词上下文、空推进、原文本句柄保留 | [模板与空推进](logs/exact-replacement_template_and_empty_progress_preserve_context.stdout.log) |
| 模板 8,192 字节、命中 1,024 次、输出 1,048,576 字节及其超限，含模板展开与最后一次原文复制的检查 | [替换限额](logs/exact-replacement_template_match_and_output_limits.stdout.log) |
| 固定种子回放 2,048 个有界模式，接纳 164 项，核验捕获 0、标量区间和整次匹配原样替换 | [有界回放](logs/exact-bounded_patterns_preserve_capture_order_and_utf8.stdout.log) |
| 宿主操作前后中断、模板扫描检查点、受控分配和发布失败的回收与别名重试。强句柄线程边界 | [运行控制](logs/exact-root_control_and_failed_publication_release_results.stdout.log) · [发送](logs/exact-thread-1-single.stdout.log) · [共享](logs/exact-thread-2-single.stdout.log) |
| 最大模式字节、最大状态与单次工作量、16 显式组与 2 MiB 搜索缓存验收、重复空分支和原始编译限额 | [容量与停顿](logs/exact-max_legal_host_pause_and_cache.stdout.log) · [空分支](logs/exact-large_empty_alternation_host_pause.stdout.log) |

两项共享 Runtime 回归分别验证借读输入下的类型、跨线程及输出槽保持，以及同一检查点内取消先于截止。它们均精确命中一项。正则的静态签名与 C 槽接线归 B6C 验收。 [借读回归](logs/shared-abi-ownership.stdout.log) · [运行控制优先级](logs/shared-root-priority.stdout.log)

## 冻结核对

正则依赖使用冻结的 `regex-syntax 0.8.12` 和 `regex-automata 0.4.19`，关闭默认特性。两份锁文件记录 Cargo 解析出的可选 `aho-corasick 1.1.5`，实际 Runtime 特性树走 PikeVM 和 Unicode 表。冻结文档、冻结原件和载体保护范围的差分为零，签收的版本 `1.23 / 31 / 1.1` 随 B6C 接线。 [Runtime 特性树](logs/features-runtime.stdout.log) · [保护范围命令](logs/protected-scope.command) · [退出码](logs/protected-scope.exit)

空分支压力复跑在原始 NFA 通过编译字节和状态检查后，合并指向同一后继的多余裸空分支。保留分支状态与最早分支的优先级，查找和整串程序的状态数均与原始编译一致。回归覆盖捕获、重复与超过原始编译预算的模式。已验证的 B6A 行为与冻结表一致。 [原始压力样本](logs/release-branching-initial.stdout.log) · [复跑](logs/release-branching-retry.stdout.log)

## 本机发布构建点测

Windows x64 MSVC，Rust 1.96.0。用最终发布测试二进制分别执行五个进程样本，记录命令和 SHA-256。4,096 字节模式的最长安全点间隔为 0.747 毫秒，2,048 状态且单次工作量恰达上限的向量为 39.852 毫秒，大量重复空分支是 17.488 毫秒。状态数和捕获槽都达上限的查找路径测得堆峰值 1,147,760 字节，包含缓存和结果暂存。三平台产品路径矩阵按冻结批次归 B6D。 [工具链](logs/toolchain.stdout.log) · [发布构建](logs/release-runtime-final.stderr.log) · [进程样本和二进制摘要](logs/release-samples-retry.stdout.log)

## 门禁与失败重试

原始命令、标准输出、标准错误与退出码保存在 `logs/`。

| 门禁 | 结果与原始输出 |
| --- | --- |
| Rust workspace 发布构建 | 1,951 通过、0 失败、78 忽略，退出 0。 [输出](logs/workspace-release.stdout.log) · [错误输出](logs/workspace-release.stderr.log) · [退出码](logs/workspace-release.exit) |
| Rust workspace 开发构建 | 1,950 通过、1 失败、78 忽略，退出 101。失败是入口提交也能复现的 B3 载体用例截止。 [输出](logs/workspace.stdout.log) · [错误输出](logs/workspace.stderr.log) · [退出码](logs/workspace.exit) |
| Clippy 全仓 `--all-targets -- -D warnings` | 退出 0。 [错误输出](logs/clippy-retry.stderr.log) · [退出码](logs/clippy-retry.exit) |
| fmt 全仓 | 退出 0。 [输出](logs/fmt.stdout.log) · [退出码](logs/fmt.exit) |
| Rust 文档覆盖率 | 公共 API 6,443/6,443（100.00%），全仓 13,378/14,854（90.06%），退出 0。 [输出](logs/coverage-retry.stdout.log) · [退出码](logs/coverage-retry.exit) |
| Benchmark 依赖锁 | `cargo check --locked` 退出 0。 [错误输出](logs/benchmark-locked.stderr.log) · [退出码](logs/benchmark-locked.exit) · [两份锁差分](logs/dependency-diff.stdout.log) |
| UseDocs | 退出 0。 [输出](logs/usedocs.stdout.log) · [退出码](logs/usedocs.exit) |
| 文档链接 | 退出 0。 [复跑](logs/docs-receipt-retry.stdout.log) · [退出码](logs/docs-receipt-retry.exit) |
| 布局 | 退出 0。 [输出](logs/layout.stdout.log) · [退出码](logs/layout.exit) |
| Git 空白检查 | 已跟踪改动与新增源码、回执均无空白错误。 [已跟踪改动](logs/git-diff-check.exit) · [新增文件](logs/git-new-files-check.exit) |

| 首轮结果 | 修正与复跑 |
| --- | --- |
| 大量重复空分支的发布测试测得 2.285 秒，退出 101。 [首轮](logs/release-branching-initial.stdout.log) | 原始编译过限额后合并重复空边，单次复跑 24.462 毫秒。最终二进制的五次点测均在 250 毫秒内。 [复跑](logs/release-branching-retry.stdout.log) · [最终点测](logs/release-samples-retry.stdout.log) |
| Clippy 报三处宿主闭包携带过大的错误变体，退出 101。 [首轮](logs/clippy.stderr.log) | 在有界宿主闭包内映射到 Runtime 错误，保留操作后的中断检查。Clippy 和 17 项精确用例均通过。 [Clippy](logs/clippy-retry.exit) · [用例复跑](logs/exact-audit-final.stdout.log) |
| 文档覆盖率适配器等待并发 Cargo 构建锁超过 120 秒，退出 1。 [首轮](logs/coverage-initial.stdout.log) | 在独立构建目录生成适配器，用 `--rust-adapter` 复跑同一覆盖率门禁。 [适配器构建](logs/coverage-adapter.stderr.log) · [覆盖率复跑](logs/coverage-retry.exit) |
| Windows Rustdoc 完整路径筛选命中零项，含空格的后缀复跑命中全部文档测试。 [首轮命中核验](logs/exact-audit.stdout.log) | 从列出的名称核实唯一行号后缀，并逐项核验实际命中的全名。 [复跑](logs/exact-audit-final.stdout.log) |
| 点测汇总脚本写出微秒符号时遇到本机 GBK 编码错误，退出 1。 [错误输出](logs/release-samples.stderr.log) | 以 UTF-8 运行汇总脚本，10 个独立点测进程全部通过。 [汇总复跑](logs/release-samples-retry.stdout.log) |
| B5 的 decimal、fractions、random 三份教程本地检出为 CRLF，围栏字节检查失败。 [预检](logs/b5-tutorial-checkout-probe.stdout.log) | 核对内容与入口提交一致，按仓库的 LF 属性恢复提交字节并验证差分为零，三项均通过。 [恢复](logs/restore-b5-checkout-lf.stdout.log) · [教程复跑](logs/b5-tutorial-checkout-retry.stdout.log) |
| 回执首轮链接检查拒绝 `logs/` 目录链接。 [首轮](logs/docs-receipt-initial.stdout.log) | 回执索引直接链接各门禁日志文件。 |
| 开发构建的 B3 载体 `carrier_concurrency_value_boundaries` 在 `stdlib/first` 触发根截止 `X09-DRIVER-002`。 [工作区](logs/workspace.stdout.log) | 当前版本单项复跑与独立检出的入口提交均复现同一个截止，退出 101。发布构建完整工作区通过。 [单项复跑](logs/b3-carrier-concurrency-retry.stderr.log) · [入口基线](logs/baseline-b3-carrier-concurrency.stderr.log) · [两轮统计](logs/workspace-summary.stdout.log) |
