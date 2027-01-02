# 27-STDLIB macOS arm64 证据

| 项目 | 记录 |
| --- | --- |
| Workflow | `.github/workflows/stdlib-evidence.yml`，`workflow_dispatch` |
| Run / attempt / job | `53248353301` / `1` / `164899633237`，`success` |
| 源码 | `main`，`a10a046f49c0dbe6a86ed8a088bf32163fa77f56`，空差异和未跟踪清单 |
| 平台 | `macos-15`，macOS 15.8.3，`aarch64-apple-darwin` |
| 工具链 | Rust 1.96.0，Homebrew LLVM 21.1.8 |
| 时间 | 回执开始于 `2027-01-02T04:31:02.116837+00:00`，作业结束于 `2027-01-02T04:47:48Z` |
| Artifact | `stdlib-macos-53248353301-1`，ID `18445578942` |
| ZIP | 99,359 B，Actions API 记录 SHA-256 `64c5a81600295eff315c3efcf09c8703e0a23fb770ec13a830e22bf046077b81` |
| 解包 | 60 份文本合计 1,852,171 B，最大单文件 152,066 B |
| 入库原始载荷 | 24 份文本合计 71,050 B |
| release Runtime | `libxiao_runtime.a`，36,593,256 B，SHA-256 `3af4b5da32299b3c392e164756ae70c3d7a0c94b14fa8fdb0c1e33701907caea` |

[GitHub Actions run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/53248353301) · [工作流](../../../../../.github/workflows/stdlib-evidence.yml)

## 下载与校验

```sh
gh api repos/Programming-Language-Xiao/Xiao/actions/runs/53248353301/artifacts
gh run download 53248353301 -R Programming-Language-Xiao/Xiao --name stdlib-macos-53248353301-1 --dir target/stdlib-macos-53248353301-1
sha256sum -c SHA256SUMS.txt
```

从仓库根下载，再在本目录执行最后一行。macOS 可用 `shasum -a 256 -c SHA256SUMS.txt`。在下载的解包目录中，对本目录的 `ARTIFACT-SHA256SUMS.txt` 执行同一条校验命令可以覆盖原始 60 份文件。通过 `gh api repos/Programming-Language-Xiao/Xiao/actions/artifacts/18445578942/zip` 取得的 ZIP 原始字节也已实算 SHA-256，与 Actions API 元数据一致。

[SHA256SUMS.txt](SHA256SUMS.txt) 覆盖原样拷贝的回执、19 份日志和 `std.complex` 的四份载体摘要。其余 36 份载体摘要从同次 artifact 获取，[完整解包文件清单](ARTIFACT-SHA256SUMS.txt) 和 [载体索引](carrier-index.json) 记录其路径、大小和摘要。原始文本已经使用 LF，Git 属性保留该换行。Runtime 库和可执行文件未包含在 workflow artifact 中，Runtime 摘要取自构建前后对账的回执。

## 回执复核

[receipt.json](receipt.json) 的 SHA-256 为 `e62d5399d4552b5e3f64c36e87a4d31a4d1d141ca456c480fea12d59e97fc1c5`。`suite=all`，`success`、`same_source` 和 `same_runtime` 均为 `true`。19 条记录与日志一一对应，均退出 0。核心 64 项 Rust 测试、扩展 3 项和工作负载 1 项通过，与日志计数一致。Unicode 官方 UCD 17.0.0 校验另行通过。

两种导入拼写共十组。四种操作的 40 份摘要均退出 0、无丢弃事件，标准库加载事件与预期规范身份一致，YAML 同时加载 `stdlib.json`。VM 冷写和热命中的 `.xiaoc` 摘要与运行日志一致。删源后 `run_xiaoc` 命中同一摘要，`run_archive` 的审计记录匹配日志中的 XAR 摘要，并报告 portable、索引 1.1、平台和 ABI 兼容。[载体原始日志](27_stdlib_evidence.log)

本次扩展覆盖两个 YAML 大配额入口和 VM 全标量。20 组负载读数中的峰值是测试进程累计 HWM。模块晋升判断、补测与边界见 [27 标准库证据报告](../../../27-stdlib-evidence.md)。
