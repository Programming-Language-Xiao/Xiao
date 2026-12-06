# B4B TOML 与跨格式映射

本批以 B4A 提交 `a05d1a7f` 为基线。Runtime 使用同一棵不可变 `JsonValue` 值树处理两种文本格式。本批改动留在工作区。 [B4A 回执](../entry-20261201-b4a/README.md) · [冻结表](../entry-20261201-b4-0/freeze.json) · [TOML 解析安全点](../../../20o-b4-0-freeze.md#八toml-解析安全点)

## 实现映射

- 文本与字节入口共享输入限额和 UTF-8 处理，预扫 TOML 容器、点分路径和数字长度。宿主整篇解析成功后，按源位置检查实际树的深度、节点、键或字符串长度、数字长度及累计载荷，再映射共享值。普通表和内联表都成为表，表数组保留原位置顺序。 [预扫](../../../../../core/rust/crates/xiao-runtime/src/json_value/toml_scan.rs) · [解析](../../../../../core/rust/crates/xiao-runtime/src/json_value/toml_parser.rs)
- 整数按十进制写入，有限浮点保留去前置正号和下划线后的原文。四类合法日期时间、非有限字面量和非零浮点下溢分别按冻结身份返回错误。固定宿主对负向溢出返回负无穷，映射层用原始词法区分它与 `-inf`，保留宿主优先交付的语法和冲突诊断。Windows 和 Linux/WSL 的宿主回放均退出 0。macOS ARM64 原生回放仍待补。 [回放源码](host_probe.rs) · [Windows](logs/host-signed-overflow.stdout.log) · [Linux/WSL](logs/host-signed-overflow-linux.stdout.log)
- TOML 写出校验表根、任意位置的空值、整数范围、整数 `-0` 和浮点可表示性，再按 UTF-8 键序及数组索引写入 4 MiB 暂存。根表逐键输出，子表使用内联表。解析结果沿用 JSON 的构造、读取、更新和显式相等规则。 [写出](../../../../../core/rust/crates/xiao-runtime/src/json_value/toml_writer.rs)
- 核心和 benchmark 锁文件各引入六个包。固定 `toml_edit =0.22.27`，仅启用 `parse`。传递版本为 `equivalent 1.0.3`、`hashbrown 0.17.2`、`indexmap 2.14.2`、`toml_datetime 0.6.11`、`winnow 0.7.15`。 [两份锁文件差分](logs/dependency-lock-diff.stdout.log) · [特性图](logs/ruling-dependency-features.stdout.log) · [许可证与最低 Rust 版本](../entry-20261201-b4-0/probe/dependencies.json)

## 冻结裁定与内存

固定版宿主一次解析整篇。调用前检查输入和运行控制，解析一返回便重新检查取消、截止及回调提供的操作期限，随后才处理成功树或句法错误。整篇宿主调用期间不可中断。入口执行 1 MiB 限额，预扫检查 64 层可确定的最小深度，返回后检查包含隐式表和表数组的实际深度。冻结说明仅追加第八节，机器冻结表保留原有内容。 [中枢裁定](../../../20o-b4-0-freeze.md#八toml-解析安全点) · [机器表核对](logs/ruling-protected-scope.exit)

解析前的中间内存预算由固定开销、输入字节数和结构计数计算。宿主结构项以锁定版本的 `Key`、`Item` 布局估算，计入键路径、映射桶、内联表暂存和数组容量增长。预扫遇到不可识别记号时，以全输入字节数推导保守上界，保留宿主原始诊断位置。宿主内部沿用自己的分配器。适配层以源结构项限制事件堆容量并可失败地扩容，之后按源序核对 `MAX_NODES` 和 `MAX_PAYLOAD_BYTES`。十六进制整数转十进制可增加载荷。测试用短于 1 MiB 的原始输入命中载荷上限及上限加一。 [预算实现](../../../../../core/rust/crates/xiao-runtime/src/json_value/toml_parser.rs) · [资源边界测试](logs/ruling-exact-toml_input_tree_and_item_limits.stdout.log)

实测为 Windows x64、Rust 1.96.0 测试构建，统计当前线程同时存活的堆分配请求字节，排除输入构造、分配器元数据与系统驻留集。宿主峰值只测一次 `ImDocument::parse`，完整调用峰值含预扫、共享值接纳及构建。测试核对宿主峰值未越过派生预算，并在释放结果后确认观察区间净存活字节归零。以下值的单位为字节。 [测量源码](../../../../../core/rust/crates/xiao-runtime/src/json_value/toml_memory_tests.rs) · [原始峰值输出](logs/ruling-exact-toml_temporary_memory_budget.stdout.log)

| 样本 | 输入 | 宿主预算 | 宿主峰值 | 完整调用峰值 |
| --- | ---: | ---: | ---: | ---: |
| 空文档 | 0 | 65,536 | 16 | 176 |
| 1 MiB 注释 | 1,048,576 | 33,619,968 | 16 | 176 |
| 65,536 节点 | 131,071 | 96,539,808 | 11,535,949 | 23,659,660 |
| 1 MiB 密集数组，超过节点限额 | 1,048,576 | 771,822,784 | 92,276,301 | 117,442,602 |
| 内联点分路径 | 145,239 | 181,406,368 | 21,078,098 | 23,099,228 |
| 64 层容器 | 129 | 166,496 | 45,965 | 58,975 |
| 嵌套数组表 | 49,152 | 95,748,096 | 4,971,676 | 6,978,348 |
| 1 MiB 畸形文本，预扫转交宿主 | 1,048,576 | 7,080,050,688 | 1,048,704 | 1,049,532 |

## 测试矩阵

11 项分别使用完整用例名称及 `--exact` 执行，每项 `1 passed / 0 failed / 0 ignored`，退出 0。标准输出旁保存同名标准错误和退出码。共享值合跑含 9 项 B4A JSON 回归，共 20 通过、0 失败、0 忽略。 [合跑输出](logs/ruling-runtime.stdout.log) · [标准错误](logs/ruling-runtime.stderr.log) · [退出码](logs/ruling-runtime.exit)

| 覆盖范围 | 精确用例原始输出 |
| --- | --- |
| 表、数组表、混合数组、内联表与 JSON 往返 | [形状和跨格式映射](logs/ruling-exact-toml_value_shapes_and_json_mapping.stdout.log) |
| 进制、i64 边界、浮点原文、次正规数、溢出和下溢 | [数字](logs/ruling-exact-toml_number_tokens_and_ranges.stdout.log) |
| 四类合法日期时间、畸形输入及引用文本 | [日期时间](logs/ruling-exact-toml_datetime_errors_and_positions.stdout.log) |
| 重键、语法位置、CRLF、字节列、UTF-8 和 BOM | [语法和位置](logs/ruling-exact-toml_syntax_conflicts_and_spans.stdout.log) |
| 输入、深度、点分路径、节点、载荷、单项字符串与数字上限 | [解析限额](logs/ruling-exact-toml_input_tree_and_item_limits.stdout.log) |
| 预扫、宿主句法、树限额和格式映射的优先级 | [错误顺序](logs/ruling-exact-toml_error_precedence.stdout.log) |
| JSON 非表根、空值、整数负零与不可表示数字 | [跨格式拒绝](logs/ruling-exact-toml_unrepresentable_json_values.stdout.log) |
| 键序、基本字符串转义、空表及 4 MiB 输出边界 | [确定性写出](logs/ruling-exact-toml_stringify_escaping_and_output_limits.stdout.log) |
| 共享读取、不可变更新和 JSON 输出对照 | [共享值操作](logs/ruling-exact-toml_values_reuse_json_access_and_updates.stdout.log) |
| 解析调用前取消、调用后截止、分配失败及重试 | [运行控制与恢复](logs/ruling-exact-toml_failure_atomicity_and_retry.stdout.log) |
| 输入派生中间预算、堆峰值和释放 | [中间内存实测](logs/ruling-exact-toml_temporary_memory_budget.stdout.log) |

## 工程门禁

从仓库根执行验证。Cargo 依赖命令使用受控代理及 `--locked`，工具链为 Rust 1.96.0。
文档覆盖率达到公共 API 6,342/6,342（100.00%）及全仓 12,975/14,392（90.15%）。
定稿全量 workspace 共 1,888 项通过、0 项失败、70 项忽略（包含文档测试）。独立 B3 carrier 复跑为 6 项通过、0 项失败、1 项忽略。忽略项 `carrier_native_matches_vm` 需要指定 LLVM 工具链及两份发布 Runtime。

| 检查 | 退出码 | 原始记录 |
| --- | ---: | --- |
| `cargo test --manifest-path core/rust/Cargo.toml --locked --workspace` | 0 | [输出](logs/ruling-workspace.stdout.log) · [错误](logs/ruling-workspace.stderr.log) · [退出码](logs/ruling-workspace.exit) |
| `cargo test --manifest-path core/rust/Cargo.toml --locked -p xiao-driver --test 20o_b3_carrier -- --test-threads=1` | 0 | [输出](logs/ruling-b3-carrier.stdout.log) · [错误](logs/ruling-b3-carrier.stderr.log) · [退出码](logs/ruling-b3-carrier.exit) |
| `cargo clippy --manifest-path core/rust/Cargo.toml --locked --workspace --all-targets -- -D warnings` | 0 | [输出](logs/ruling-clippy.stdout.log) · [错误](logs/ruling-clippy.stderr.log) · [退出码](logs/ruling-clippy.exit) |
| `cargo fmt --manifest-path core/rust/Cargo.toml --all --check` | 0 | [输出](logs/ruling-fmt.stdout.log) · [错误](logs/ruling-fmt.stderr.log) · [退出码](logs/ruling-fmt.exit) |
| `cargo check --manifest-path tests/benchmarks/Cargo.toml --locked` | 0 | [输出](logs/ruling-benchmarks.stdout.log) · [错误](logs/ruling-benchmarks.stderr.log) · [退出码](logs/ruling-benchmarks.exit) |
| `bun run check:docs` | 0 | [输出](logs/ruling-docs.stdout.log) · [错误](logs/ruling-docs.stderr.log) · [退出码](logs/ruling-docs.exit) |
| `bun run check:layout` | 0 | [输出](logs/ruling-layout.stdout.log) · [错误](logs/ruling-layout.stderr.log) · [退出码](logs/ruling-layout.exit) |
| `bun run check:coverage` | 0 | [输出](logs/ruling-coverage.stdout.log) · [错误](logs/ruling-coverage.stderr.log) · [退出码](logs/ruling-coverage.exit) |
| `git diff --check` | 0 | [输出](logs/ruling-diff-check.stdout.log) · [错误](logs/ruling-diff-check.stderr.log) · [退出码](logs/ruling-diff-check.exit) |

## 失败与重试

- 精简探针 vendor 缺少既有 `sha2`，首次解析退出 101。改用 Cargo 注册源解析锁文件，随后修复排序辅助函数可见性及错误通道类型，核心和 benchmark 均通过锁定检查。 [离线失败](logs/dependency-resolution.stderr.log) · [注册源与首轮编译](logs/dependency-resolution-retry1.stderr.log) · [benchmark 锁解析](logs/benchmark-dependency-resolution.exit)
- 早期精确测试修正了三项输入或位置断言，首轮 Clippy 退出 101 后修正了多余解包和测试写法。定稿的 11 项精确用例及 Clippy 均退出 0。 [早期 Clippy](logs/clippy.stderr.log) · [Clippy 复跑](logs/clippy-retry1.exit)
- 裁定前 workspace 首轮退出 0，修订轮因 `carrier_concurrency_value_boundaries` 返回 `X09-DRIVER-002`，退出 101。该用例在后续全仓复跑、裁定后全仓和独立 B3 carrier 复跑均通过。 [首轮退出码](logs/workspace.exit) · [超时输出](logs/final-workspace.stdout.log) · [超时退出码](logs/final-workspace.exit) · [首次复跑退出码](logs/final2-workspace.exit) · [裁定后全仓输出](logs/ruling-workspace.stdout.log) · [独立复跑输出](logs/ruling-b3-carrier.stdout.log)


## fs write 规模序列裁定

维护回归 `46732634882` attempt 1（Linux VM 8 MiB）与 attempt 2（macOS O3 8 MiB）在同一负载上翻倍比超 3。按中枢 2026-12-02 裁定，`tools/gates/b3-module-performance.py` 的 fs write 只保留 1→2 MiB 两档（512 KiB 档在 Linux CI `46749771820` 仍超阈值，说明微秒级样本受调度噪声影响），组合数 153→147、批数 765→735；旧失败与通过记录保留，WSL 自检与 fs 采样已通过，新基线再经三平台 CI 取证。
