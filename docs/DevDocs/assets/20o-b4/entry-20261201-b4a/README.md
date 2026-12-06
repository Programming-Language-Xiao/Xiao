# B4A 共享 json_value 与 JSON

基线为 B4-0 冻结提交 `971bec45`。契约以 `docs/DevDocs/20o-b4-0-freeze.md` 与
`assets/20o-b4/entry-20261201-b4-0/freeze.json` 为准。实现位于
`core/rust/crates/xiao-runtime/src/json_value/`，Runtime 根导出 `json_value` 模块。

## 实现

- `mod.rs`：不可变值、限额常量（输入 1 MiB、深度 64、节点 65,536、单字符串 256 KiB、
  数字 token 256 字节、载荷 1 MiB、输出 4 MiB）、构造/读取/更新/相等/显示，子树保留独立引用。
- `parser.rs`：严格 JSON 语法，重复键报错，非法 Unicode 与非标准语法拒绝，数字保存精确文本。
- `writer.rs`：按键的 UTF-8 字节排序输出，最终安全点后一次性交付。
- `tests.rs`：9 个 Runtime 用例，覆盖 7 项限额、错误优先级、别名释放与失败后重试。

## 错误矩阵

冻结表 22 个错误身份中：14 个由 Runtime 断言，2 个由运行控制断言，
其余 6 个属于 TOML 或语言载体接线，留待 B4B/B4C。

## 验证

| 检查 | 结果 |
| --- | --- |
| `cargo test -p xiao-runtime --lib json_value` | 9 通过、0 失败 |
| `cargo test --locked --workspace` | 见下方补记 |
| `cargo fmt --check` | 0 |
| clippy / docs / layout / coverage / `git diff --check` | 见下方补记 |
| B4A-FIX 目录说明 | 新增 1 份 README，列出四个源文件的职责、对应的冻结契约和工程期交接。 [目录 README](../../../../../core/rust/crates/xiao-runtime/src/json_value/README.md) |
| B4A-FIX Rustdoc | 补齐 2 项公开重导出声明，分别说明 `parse`、`parse_bytes`、`new_number` 的接纳规则和 `stringify` 的输出规则。 |
| 公共 API 文档覆盖率 | 99.97%（6,329/6,331）→ 100.00%（6,331/6,331） |
| 全仓文档覆盖率 | 89.27%（12,758/14,292）→ 89.28%（12,760/14,292），距 90% 仍差 103 项非公共声明文档。 |
| `bun run check:coverage` | 退出码 1 → 1，修订后仅全仓阈值触发错误。 [修订前输出](logs/fix-coverage-before.stdout.log) · [修订前错误输出](logs/fix-coverage-before.stderr.log) · [修订后输出](logs/fix-coverage-after.stdout.log) · [修订后错误输出](logs/fix-coverage-after.stderr.log) |
| `bun tools/repo-check/src/cli.ts layout` | 退出码 1 → 0。 [修订前输出](logs/fix-layout-before.stdout.log) · [修订前错误输出](logs/fix-layout-before.stderr.log) · [修订后输出](logs/fix-layout-after.stdout.log) · [修订后错误输出](logs/fix-layout-after.stderr.log) |
| `bun tools/repo-check/src/cli.ts docs` | 退出码 0。 [标准输出](logs/fix-docs.stdout.log) · [标准错误](logs/fix-docs.stderr.log) |
| B4A-FIX `cargo fmt --check` | 退出码 0。 [标准输出](logs/fix-fmt.stdout.log) · [标准错误](logs/fix-fmt.stderr.log) |
| `cargo clippy -p xiao-runtime --all-targets -- -D warnings` | 退出码 0。 [标准输出](logs/fix-clippy.stdout.log) · [标准错误](logs/fix-clippy.stderr.log) |

## 失败与重试

- 首轮编译出现借用生命周期错误，修正后 9 个 Runtime 用例通过。
- `logs/baseline.json` 的 git 探测以退出 128 记录，随即以 `baseline-retry1.*` 复跑。
- Codex 会话两轮均未跑完全量门禁，由调度中枢接手完成并补记。

## B4A-FIX2 非公共声明文档

四个源文件共新增 152 条一句话 Rustdoc。覆盖率扫描计入其中 118 项。其余 34 条说明了 20 个私有字段、13 个枚举成员和 1 个测试用线程局部静态变量。9 个测试函数各自记录了验证目标。逐字节核对确认四个文件的差异仅包含新增 Rustdoc。

| 文件 | 新增 Rustdoc | 计入覆盖率 |
| --- | ---: | ---: |
| `mod.rs` | 79 | 56 |
| `parser.rs` | 44 | 36 |
| `writer.rs` | 6 | 4 |
| `tests.rs` | 23 | 22 |

| 覆盖率 | 补前 | 补后 |
| --- | ---: | ---: |
| 全仓 | 89.28%（12,760/14,292） | 90.11%（12,878/14,292） |
| 公共 API | 100.00%（6,331/6,331） | 100.00%（6,331/6,331） |

两项 Cargo 检查从 `core/rust` 执行，其余从仓库根目录执行。

| 检查 | 退出码 | 原始日志 |
| --- | ---: | --- |
| `bun run check:coverage`（补前） | 1 | [标准输出](logs/fix2-coverage-before.stdout.log) · [标准错误](logs/fix2-coverage-before.stderr.log) |
| `bun run check:coverage`（补后） | 0 | [标准输出](logs/fix2-coverage-after.stdout.log) · [标准错误](logs/fix2-coverage-after.stderr.log) |
| `bun run check:layout` | 0 | [标准输出](logs/fix2-layout.stdout.log) · [标准错误](logs/fix2-layout.stderr.log) |
| `bun run check:docs` | 0 | [标准输出](logs/fix2-docs.stdout.log) · [标准错误](logs/fix2-docs.stderr.log) |
| `cargo fmt --all --check` | 0 | [标准输出](logs/fix2-fmt.stdout.log) · [标准错误](logs/fix2-fmt.stderr.log) |
| `cargo clippy -p xiao-runtime --all-targets -- -D warnings` | 0 | [标准输出](logs/fix2-clippy.stdout.log) · [标准错误](logs/fix2-clippy.stderr.log) |

补前覆盖率检查因全仓低于 90% 退出 1，补齐后复跑退出 0。其余门禁首轮通过。
