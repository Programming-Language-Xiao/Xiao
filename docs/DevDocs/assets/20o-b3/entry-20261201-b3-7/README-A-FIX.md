# B3-7A-FIX 教程草稿完整性与登记字段回执

本批基于 `c708f970` 修正教程草稿与模块登记。六条 registry 记录与六页教程的状态均为 `planned`。产品、冻结示例、黄金、测试入口及 A/B 回执均与基线一致。[B 回执](README-B.md) · [登记对账](registry-review.json)

## B 发现项关闭情况

### 签名覆盖已关闭

- `fs` 补齐 `write_text(str path, str text, bool overwrite) -> none`、`list_dir(str path) -> [str]`、`remove(str path) -> none`、`rename(str source, str destination, bool overwrite) -> none`、`metadata(str path) -> dict<str, int>`。[fs 草稿](../../../../UseDocs/library/fs.md)
- `env` 补齐 `get(str name) -> [str]`、`set(str name, str value) -> none`、`unset(str name) -> bool`。[env 草稿](../../../../UseDocs/library/env.md)
- `log` 补齐 `write(str level, str message, str target) -> none`。[log 草稿](../../../../UseDocs/library/log.md)

九项签名已逐条核对公开源码、B 回执和冻结契约。[冻结契约](../entry-20261123-b3-0c/contract-draft.md)

### 日志错误与限额覆盖已关闭

`log` 明确消息超过 4,096 个 UTF-8 字节会触发 `LOG_LIMIT_EXCEEDED`，单条完整记录的编码上限为 4,128 字节。从首次运行控制安全点起按单调时钟计时，达到 10 秒操作期限时报 `LOG_TIMEOUT`。[log 草稿](../../../../UseDocs/library/log.md) · [日志实现](../../../../../core/rust/crates/xiao-runtime/src/log.rs)

### `usedocs` 登记滞后已关闭

`time`、`args`、`cli`、`fs`、`env`、`log` 的 `usedocs` 各追加一个对应的 `docs/UseDocs/library/<module>.md`，共增加六条路径。[模块登记](../../../../module-registry.json)

### `tests` 登记滞后已关闭

- `stdlib.args` 增加 `core/rust/crates/xiao-driver/tests/20o_b3_args_tutorial.rs`。
- `stdlib.cli` 增加 `core/rust/crates/xiao-driver/tests/20o_b3_cli_tutorial.rs`。

两个独立目标各包含 VM 和受控原生入口。原共享目标 `20o_b3_args_cli` 仍在两条登记中。[A 回执](README-A.md) · [A 精确入口矩阵](tutorials.json)

## 验证

在 Windows 本机 `x86_64-pc-windows-msvc`、Rust 1.96.0 下，下表八条精确入口均退出 0，各为 `1 passed / 0 failed / 0 ignored`。

| Cargo 目标 | VM 精确入口 | 受控原生精确入口 |
| --- | --- | --- |
| `20o_b3_time_tutorial` | `time_tutorial_matches_vm_golden` | — |
| `20o_b3_args_tutorial` | `args_tutorial_matches_vm_golden` | `args_tutorial_matches_native_golden` |
| `20o_b3_cli_tutorial` | `cli_tutorial_matches_vm_golden` | `cli_tutorial_matches_native_golden` |
| `20o_b3_fs_tutorial` | `fs_tutorial_matches_vm_golden` | — |
| `20o_b3_env_tutorial` | `env_tutorial_matches_vm_golden` | — |
| `20o_b3_log_tutorial` | `log_tutorial_matches_vm_golden` | — |

VM 逐字节核对两种导入的输出、示例与冻结夹具。两个原生入口分别覆盖两种导入与 O0/O3，使用经摘要核对的 A 批工具链与 release Runtime。args 的 `program=` 首行按实际启动路径派生，其余字节用冻结黄金。八件原生产物的 COFF 校验均为 `Complete`。[原始日志与逐条记录](a-fix-logs.zip)

| 仓库检查 | 退出码 |
| --- | ---: |
| `bun tools/repo-check/src/cli.ts docs` | 0 |
| `bun tools/repo-check/src/cli.ts layout` | 0 |
| `bun tools/repo-check/src/cli.ts usedocs` | 0 |
| `bun run check:coverage` | 0 |
| `cmd /c git diff --check` | 0 |

覆盖率使用仓库的 `check:coverage` 入口，总体 90.06%，公共 API 100.00%。原始报告与 A 批报告逐字节一致，含既有 `A0-COVERAGE-002` 警告。

## 失败与重试

加入回执后，`docs` 复检退出 1，`A0-DOCS-001` 指出新页缺少入链。在 DevDocs 索引的 B3-7A 行补入回执链接后复跑一次。八条精确入口均首次通过。归档按命令保留参数、退出码和原始 stdout/stderr。[DevDocs 索引](../../../README.md) · [原始日志](a-fix-logs.zip)
