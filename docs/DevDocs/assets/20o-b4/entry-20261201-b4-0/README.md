# B4-0 探测与冻结证据

B3 收口 `6158e30a`、本批检出 `bbd6cb63`，有效基线为 ABI 1.20、生成器 28、标准库接口 1、归档索引 1.1。回执保留证据的路径、字节和 SHA-256、门禁退出码、平台覆盖及中枢待裁定项。 [B4-0 契约](../../../20o-b4-0-freeze.md) · [冻结表](freeze.json) · [收口回执](closeout.json) · [入口原始核对](logs/baseline.log)

## 三目标探测

| 目标 | 实际环境 | 覆盖与原始输出 |
| --- | --- | --- |
| `x86_64-pc-windows-msvc` | 本机 Windows，Rust 1.96.0，release | 默认与额外特性各运行一次。[原始日志](logs/windows.log) |
| `x86_64-unknown-linux-gnu` | Ubuntu WSL2，Rust 1.96.0，release | 默认与额外特性各运行一次。[原始日志](logs/linux-wsl.log) |
| `aarch64-apple-darwin` | Linux 上对该目标做交叉检查，Rust 1.96.0 | 两组特性的 `cargo check` 退出 0，原生执行待回放。[交叉检查](logs/macos-cross-check.log) · [临时 sysroot 命令](logs/macos-cross-from-mirror.log) |

Windows 和 Linux 共同比对 294 条语义输出行，源案例名称、数值、错误身份和位置逐字一致。分别记录宿主退出和测时。1 MiB 输入在默认特性下的 Windows 中位数为 JSON 4.37 ms、TOML 14.75 ms，Linux 为 JSON 2.28 ms、TOML 10.12 ms。探针样本每组测七次，每次八次解析，排除语料构建。 [探针源码](probe/src/main.rs)

JSON 默认组带工作区常规依赖图的 `float_roundtrip`，额外组再启用 `arbitrary_precision/raw_value`。TOML 测试固定 `toml_edit=0.22.27`、仅 `parse`。候选依赖图包括 `indexmap 2.14.2`、`equivalent 1.0.3`、`hashbrown 0.17.2`、`toml_datetime 0.6.11`、`winnow 0.7.15`。完整图、Rust 最低版本、许可证和包校验值随清单和原始输出保存。 [探针清单](probe/Cargo.toml) · [锁](probe/Cargo.lock) · [许可证](probe/dependencies.json)

## 回放

以下命令在本目录运行。脚本在独立临时目录复制探针并执行 `cargo +1.96.0 … --locked --release`，分段保存原始 stdout、stderr 和退出码。交换日志时保留目标和实际主机信息。

```text
python -B -X utf8 probe/run.py x86_64-pc-windows-msvc windows-replay.log
python3 -B -X utf8 probe/run.py x86_64-unknown-linux-gnu linux-replay.log
python3 -B -X utf8 probe/run.py aarch64-apple-darwin macos-replay.log
```

最后一条在 macOS ARM64 上运行。Linux 有相同 Rust 版本的 Apple Rust 标准库时，可追加 `--check-only --sysroot <路径>` 只做交叉类型检查。目标标准库可用官方 SHA-256 校验后放入临时 sysroot，不需要修改工作区锁。

## 教程与门禁

两个候选的源码及 stdout/退出约定按 B3-0E 组织。定稿用现有 Xiao 源码解析器核对语法，候选正文、夹具源码和独立黄金逐字比对。两份教程保持 `planned`，产品阶段执行 VM、原生 O0/O3 及双路径精确检查。 [JSON 教程](tutorials/json.md) · [TOML 教程](tutorials/toml.md) · [入口矩阵](tutorials.json) · [语法回执](logs/tutorial-syntax.log)

仓库根执行 `bun run check:docs` 与 `bun run check:layout`。门禁记录绑定定稿文档与对应日志。 [docs 输出](logs/docs.log) · [layout 输出](logs/layout.log)
