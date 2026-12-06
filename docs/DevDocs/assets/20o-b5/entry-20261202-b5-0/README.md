# B5-0 探测与冻结回执

入口提交 `c10c6853`，B4 有效基线为 ABI 1.21、生成器 29、归档索引 1.1、标准库接口 1。收口回执记录源码身份、文件校验值、命令退出、平台覆盖和待裁定事项。 [B5-0 契约](../../../20o-b5-0-freeze.md) · [B5 规划](../../../20o-b5-numeric-libraries-plan.md) · [冻结 JSON](freeze.json) · [收口 JSON](closeout.json) · [基线原始输出](logs/baseline.log)

## 三目标宿主探测

| 目标 | 实际环境 | 覆盖 |
| --- | --- | --- |
| `x86_64-pc-windows-msvc` | Windows x64、Rust/Cargo 1.96.0 | 锁定依赖 release 运行，默认特性和 libm 软件路径各成功一次。另在改写 `bigdecimal` 构建环境后重跑两组。 [默认/软件路径](logs/windows.log) · [构建环境对照](logs/windows-decimal-env.log) |
| `x86_64-unknown-linux-gnu` | Ubuntu 26.04 WSL2 x64、Rust/Cargo 1.96.0 | 两组配置运行退出 0。 [Linux 日志](logs/linux-wsl.log) |
| `aarch64-apple-darwin` | WSL2，使用 SHA-256 通过的目标 Rust 标准库 | 两组配置的 release 交叉检查退出 0。macOS ARM64 原生宿主执行待补。 [校验与命令](logs/macos-cross-setup.log) · [交叉检查日志](logs/macos-cross-check.log) |

Windows 与 Linux 共比较 108 条语义行，四份运行输出逐字一致。Python 用精确有理数和整数根独立复算 16 组统计位模式、20 组随机位模式及四份教程黄金。Xiao 当前 Runtime 另实测了 B2 `lfloat` 构造、显示、精度、转换和 cmath 域。 [独立复算](logs/reference.log) · [Runtime 构建](logs/runtime-build.log) · [Runtime 运行](logs/runtime.log)

以下是默认配置 release 宿主探针中位数，预热一次、测五次。数值准备在计时外，语料和算法见探针。十进制乘法含计算精确中间值，统计项测精确和与平方和。这些值用于估计产品预算，验收使用 B5D 的实际 VM/原生调用。

| 操作与规模 | Windows | Linux WSL |
| --- | ---: | ---: |
| BigDecimal 解析 4,096 位 | 45.5 μs | 45.4 μs |
| BigDecimal 乘两个 4,096 位整数 | 34.7 μs | 31.2 μs |
| BigInt GCD 两个 4,096 位整数 | 731.1 μs | 782.8 μs |
| 65,536 项统计精确和与平方和 | 15.46 ms | 11.79 ms |
| SplitMix64 推进 65,536 步 | 102.4 μs | 102.8 μs |

首轮使用了无符号大数不支持的有符号常量，后续移位表达式缺类型约束。修正后重跑通过。macOS 交叉初次启动 WSL 的非登录 shell 缺 Rust 路径，改用登录 shell。原始输出继续随回执保存。 [Windows 首轮](logs/windows-initial.log) · [Linux 首轮](logs/linux-wsl-initial.log) · [macOS 首轮](logs/macos-cross-setup-initial.log)

## 回放

在本目录运行。宿主探针复制到独立临时目录，使用 `cargo +1.96.0 --locked --release`，已有本地 Cargo 缓存可加 `--offline`。Rust 构建环境变量、每条子命令的原始输出、退出码和实际执行主机写入日志。 [探针源码](probe/src/main.rs) · [依赖清单](probe/Cargo.toml) · [探针锁](probe/Cargo.lock) · [版本、特性和许可证](probe/dependencies.json)

```text
py -3 -B -X utf8 probe/run.py x86_64-pc-windows-msvc windows-replay.log
python3 -B -X utf8 probe/run.py x86_64-unknown-linux-gnu linux-replay.log
python3 -B -X utf8 probe/run.py aarch64-apple-darwin macos-replay.log
python3 -B -X utf8 probe/reference.py
```

macOS 回放命令在 ARM64 Mac 执行。WSL 上的交叉检查使用 `bash probe/macos-cross.sh <rust-std-1.96.0-aarch64-apple-darwin.tar.xz> macos-cross-replay.log`，目标标准库解包到独立临时 sysroot。`bigdecimal` 环境对照在独立命令环境中设置 `RUST_BIGDECIMAL_DEFAULT_PRECISION=7` 和 `RUST_BIGDECIMAL_DEFAULT_ROUNDING_MODE=HalfUp` 后重跑 Windows 命令。 [交叉回放脚本](probe/macos-cross.sh)

## 教程与门禁

每份候选含完整源码和独立 stdout 黄金。四份源码以两种导入各过一次现有 Xiao 解析器，共八份语法诊断为零。候选的产品级执行安排在 B5D，矩阵含正式夹具路径、空 stderr、退出 0、VM 及原生 O0/O3 精确入口。 [教程矩阵](tutorials.json) · [十进制](tutorials/decimal.md) · [分数](tutorials/fractions.md) · [浮点统计](tutorials/statistics.md) · [随机](tutorials/random.md) · [语法原始输出](logs/tutorial-syntax.log)

从仓库根复跑 `bun run check:docs` 与 `bun run check:layout`。B5-0 的链接、签名、错误、限额、现行版本、黄金和受保护路径另外对账。 [docs 日志](logs/docs.log) · [layout 日志](logs/layout.log) · [回执审计](logs/audit.log)
