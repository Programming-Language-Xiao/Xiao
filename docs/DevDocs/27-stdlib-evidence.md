# 27. 标准库 draft → verified-ready 证据报告

2027-01-01，`codex/27-stdlib-evidence`，基线 `9942a8c816e11055aba766cb47c3d33af2785ef3`。
适用 Runtime ABI 1.26、生成器 35、标准库接口 1、XAR 索引 1.1。五项沿用 `draft`。D-NEXT-4 裁定的 `stdlib.statistics.float=planned` 与 `stdlib.statistics.float.reductions=draft` 延续。

## 缺陷与回归

- `complex.arg` 对接近实轴的次正规角做两次半角缩减，最小非零正负角被舍成零。`t ≤ 1e-8` 时直接保留比值，再还原象限。边界夹具比较两个最小次正规角，并补了复除在次正规中点舍入到偶数的用例。
- `linalg.solve` 在非零列项算出的消元因子舍入为零时会跳过整次行更新。新夹具使用首主元 `2^1023` 和下方项 `2^-1074`，正确解为 `[1, 0]`，原实现返回 `[1, 1]`。非零列项算出的因子落入次正规范围或舍入为零时，现有精确消元从原始数据复核。夹具验证求解结果及矩阵和 RHS 的只读约定。
- LLVM 对静态定长数组使用单个常量整数下标写入同型标量时，沿用现有 Runtime 槽写入。`linalg` 夹具在正、负下标赋值后分别回读 `9`，并验证构造出的矩阵仍保留原值。
- `complex`、`linalg`、`unicode` 加入便携载体已有的可选模块定义指纹。归约沿用 `stdlib.statistics`，YAML 沿用 `stdlib.yaml` 与 `stdlib.json`。载体用例核对指纹、工具身份和规范模块列表，另在删应用源码后实际通过协议读取 `.xiaoc` 和 `.xar`。缓存请求的冷写、热命中及同摘要也经核对。

相关实现与历史复审见 [B5 归约](20o-b5-numeric-libraries-plan.md#26-stdlib-stats)、[复数与线代](26-complex-linalg.md)、[Unicode](26-unicode.md)、[YAML](26-yaml.md)。

## 证据范围

Windows x86_64 MSVC 使用 Rust 1.96.0、LLVM 23.1.7 和 Bun 1.4.5。WSL Ubuntu 26.04 x86_64 GNU 使用 Rust 1.96.0 和 LLVM 23.1.8。原生用例均链接本 worktree 的 release Runtime。WSL 回执覆盖 GNU 目标，本批 Linux CI 运行号待补。

| 模块 | 功能与数值边界 | 资源与安全反例 | macOS 及签收缺口 |
| --- | --- | --- | --- |
| `statistics.float.reductions` | 双导入与教程。抵消、最近偶数舍入、次正规残差、正零、输入别名 | 65,535 补零、65,536 接纳、65,537 拒绝。VM 验证原错误下标、空集和溢出。Runtime 单测复核数值内核 | macOS 实跑、归约性能门槛和独立审阅 |
| `complex` | 双导入、幅角四象限及次正规角、复除大跨度与舍入中点、最小整数指数 | 零除、零幅角、变长或错误签名、溢出。VM 注入 NaN/Inf 复核有限性 | macOS 实跑、API/错误草案及幅角精度的签收、独立审阅 |
| `linalg` | 双导入、输入复制、交换主元行、奇异与近奇异、因子下溢、逆矩阵残差 | 32 接纳、33 拒绝。畸形编码、维数、下标、奇异、溢出，VM 注入 NaN/Inf。精确消元内部数值预算的极端输入仍待专门实测 | macOS 实跑、API/错误草案及规模承诺的签收、独立审阅 |
| `unicode` | 双导入、选择导入范围，Unicode 17 分类与大小写。全标量 VM 对照展开的 UCD 表和 Rust 映射 | 10 个 API 逐项从隔离源码目录移除，两种拼写下都检查选择导入和模块调用。覆盖非法码点、空串、多标量、大小写扩展 | macOS 实跑、原生全标量扫描及发布性能门槛、独立审阅 |
| `yaml` | 双导入与选择导入，调用方同名别名隔离，共享 JSON 值及重复键 | 原生和 VM 执行锚点、别名、标签、多文档、解码重键等拒绝。64 层、256 字节数字及七个大配额向量进回归 | macOS 实跑、峰值内存与性能门槛、独立安全审阅 |

五项均经 Windows 与 WSL 实跑 VM 和 LLVM O0/O3 双导入与零能力用例，另验证缺 stdout 能力的 `print` 被拒绝。双拼写共十组 `.xiaoc` 和 `.xar` 冷写、热命中及删源回放全部通过，十组 XAR 内容摘要在两平台逐项一致。`.xiaoc` 热命中指按确定性产物摘要查找缓存。单独的删源回放从载体读出字节码并由宿主官方加载器提供标准库。模块摘要沿用现有缓存元数据，离线载体与宿主库定义逐项比对仍是独立的验收问题。

Unicode 的 `category`、`lower`、`upper` 在两平台各执行了 1,112,064 个合法标量。八组并行扫描的测试耗时在 Windows 和 WSL 分别为 259.36 秒与 136.67 秒。Windows 的 `extended` 回执也记录了 `node tools/unicode/verify-ucd.mjs --fetch` 通过，对账覆盖 4,143 个分类区间、25 个 White_Space 和 1,462/1,554 条非 ASCII 映射。全标量扫描通过 VM 调用公开函数，谓词另外覆盖分类与空白反例。

YAML 两项 release 大配额入口在 Windows 与 WSL 均通过，测试合计用时分别为 224.91 秒与 82.97 秒。相同七个向量核对 262,144 字节解码字符串、65,536 节点、1,048,576 字节原文的等于预算和超预算，以及转换后 JSON 超预算。VM 跑一组，原生 O0/O3 各跑一组。

升级仍需 macOS arm64 实跑回执、Linux CI 运行号和本次补丁面向 verified 的独立签收。剩余验证包括发布性能门槛与 YAML 峰值内存、`complex` 和 `linalg` 的 API 与错误码签收、幅角精度、矩阵规模承诺、精确消元在极端输入下的数值预算与触限错误、Unicode 原生全标量扫描，以及离线载体与宿主库定义逐项比对。2026-12-30 的 YAML 与 Unicode 独立复审继续适用于各自历史源码和范围。本批复审结论为 `accept_draft`，五项均维持 `draft`。

## 复现及回执

从仓库根执行。脚本需要 Python 3.11 或以上，使用本机 Rust 与 LLVM。它先构建 release Runtime，再在同一目标和标准库根下执行测试。`--output` 接收新目录。`--suite core` 跑产品、回放、错误、归档回归与 Runtime statistics，`extended` 跑两个 YAML 大配额入口和 Unicode 全标量 VM，`performance` 跑工作负载样本。`all` 运行三组。

```powershell
python -B tools/gates/stdlib_evidence.py --llvm-bin (Split-Path $env:XIAO_CLANG) --target-dir target/stdlib-evidence/win-release --output target/stdlib-evidence/win-all --suite all --jobs 4 --ucd=--fetch --offline
```

WSL 从 Rust 工具已在 `PATH` 中的登录 shell 执行。此 worktree 由 Windows 创建，`git.exe` 只读取得源码身份。`26_archive` 的文件测试需要支持 `renameat2(RENAME_NOREPLACE)` 的临时目录。以下用有挂载权限的 WSL 会话，在私有命名空间给 worktree 内的临时目录挂载 tmpfs。原生 Linux checkout 可用默认 `git` 与支持该操作的文件系统。

```sh
mkdir -p target/stdlib-evidence/wsl-fs
unshare --mount --propagation private bash -ec '
  scratch="$PWD/target/stdlib-evidence/wsl-fs"
  test "$(realpath -- "$scratch")" = "$scratch"
  mount -t tmpfs -o size=2g,nodev,nosuid tmpfs "$scratch"
  python3 -B tools/gates/stdlib_evidence.py --git git.exe --llvm-bin /usr/bin --llvm-suffix=-23 \
    --scratch "$scratch" --target-dir target/stdlib-evidence/wsl \
    --output target/stdlib-evidence/wsl-all --suite all --jobs 4 --offline
'
```

`--ucd=--fetch` 用 Node 执行独立的官方 UCD 17.0.0 对账，也可传 UCD 本地目录。

macOS arm64 在同版 checkout 上复跑。以下工具版本沿用仓库 macOS 验证入口。

```sh
rustup toolchain install 1.96.0 --profile minimal
brew install llvm@21
RUSTUP_TOOLCHAIN=1.96.0 python3 -B tools/gates/stdlib_evidence.py \
  --llvm-bin "$(brew --prefix llvm@21)/bin" --output target/stdlib-evidence/macos-all \
  --suite all --ucd=--fetch
```

[macOS workflow](../../.github/workflows/stdlib-evidence.yml) 可由中枢对接受的源码手动触发。本地未执行该作业。签收时核对 `receipt.json` 的目标、源码与 Runtime 摘要、构建前后身份、每条测试的实跑计数和原始日志。再由独立审阅人复核安全反例、边界及剩余限制，记录审阅结论与对应源码身份。

## 本地命令与结果

本轮在 Windows 与 WSL 分别运行 `core`、`extended` 和 `performance`。各测试由 `cargo test --locked --release --manifest-path core/rust/Cargo.toml -j 4` 驱动。核心驱动测试使用 `--nocapture --test-threads=1 --include-ignored`，以 `--skip` 跳过另行执行的大配额、全标量和性能入口。Runtime 使用 `-p xiao-runtime --lib statistics -- --test-threads=1`。扩展与性能入口均使用 `--ignored --exact`。

| release 核心目标 | Windows 通过 | WSL 通过 |
| --- | ---: | ---: |
| `20o_b5_carrier` | 8 | 8 |
| `20o_b5_tutorial` | 10 | 10 |
| `26_archive` | 5 | 5（tmpfs） |
| `26_complex_linalg` | 7 | 7 |
| `26_native_module_imports` | 3 | 3 |
| `26_unicode` | 10 | 10 |
| `26_yaml` | 10 | 10 |
| `27_stdlib_evidence` | 2 | 2 |
| `xiao-runtime --lib statistics` | 8 | 8 |
| 合计 | 63 | 63 |

本轮回执与逐条命令的原始日志保存在 Git 忽略的 `target/stdlib-evidence/` 中。下表路径相对于该目录。

| 套件 | Windows 回执 | WSL 回执 | 每平台通过的 Rust 测试数 |
| --- | --- | --- | ---: |
| `core` | `win-core-fix/receipt.json` | `wsl-core-fix-final/receipt.json` | 63 |
| `extended` | `win-extended-fix/receipt.json` | `wsl-extended-fix-final/receipt.json` | 3 |
| `performance` | `win-performance-fix/receipt.json` | `wsl-performance-fix-final/receipt.json` | 1 |

六份回执的 `same_source`、`same_runtime` 与 `success` 均为 `true`，所有记录命令均退出 0。`extended` 的三个测试覆盖两个 YAML 大配额入口和 Unicode 全标量 VM。Windows 的 `extended` 另执行官方 UCD 对账。

当前脚本 `tools/gates/stdlib_evidence.py` 为 8,098 B，SHA-256 为 `267270d57000733370334ce1d592db1a44085268aa8b3759b6cca765f83c1f4b`。该身份记录在回执的 `source.untracked` 中。本轮 `source.diff_sha256` 为 `dcc60e9d0b25fa2ec73581077803d9aa94291932aea0108dffdca33f1aebe531`。`source` 覆盖基线 `HEAD` 和 `core/rust`、`stdlib`、`tests/fixtures/docs`、`docs/UseDocs`、`tools/gates`、`tools/unicode` 的变更及未跟踪文件。先前记录 7,496 B 脚本（SHA-256 `368f51504f8d2b00d54e5bc9e43718b43aa8ceafecf11f3d6981acca0ff03e90`）的回执留作历史记录。

WSL 各套件在 worktree 内的私有 tmpfs 使用独立临时目录，`26_archive` 在本轮 `core` 中通过 5 项。先前 DrvFS 运行遇到的 `EINVAL` 和 `FS_UNSUPPORTED` 属于该次历史记录。WSL release Runtime 的 SHA-256 为 `52485e911844f74cd4e27d4ccd5d03e4245570349a0b4d0082377c07cb314500`，由脚本核对原件与 tmpfs 副本。Windows release Runtime 的 SHA-256 为 `55118c1cd344b2505d3ee460d9a732a0ddeef8f4616a8657965126904b09fc00`。

Windows `bun run check` 的 all、clippy 和 lock 均退出 0，日志为 `win-check-fix-final.log`。`bun run check:docs`、`bun run check:usedocs`、`bun run check:layout` 在报告回填后通过，`cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check` 和 `git diff --check` 也通过。`20i_indexing_and_text` 的 13 项 Windows 回归见 `win-indexing-fix.log`。registry、两份锁、intrinsic 声明、Runtime ABI 和已冻结的生成器基线均经 `git diff --exit-code` 核对。

## 测量口径

`draft_workload_samples` 在每个档位预热一次，取三次执行的中位数。VM 时间包括 TAC 降低、VM 执行和程序内的输入准备。原生时间包括进程启动、执行和程序内的输入准备，LLVM 构建在窗口外。测试进程驻留历史峰值会累积先前样本和链接准备的开销，不能作为单模块增量或原生子进程峰值。当前样本用于复现量级，没有冻结的时延或内存验收阈值。

两平台各执行 20 组采样条件。下表取各负载较大样本的 O3 毫秒中位数，完整 O0/O3 数据见两份 `performance` 回执目录的 `27_stdlib_evidence-draft_workload_samples.log`。本轮同一平台的套件并行执行，WSL 原生样本从 tmpfs 启动。两次测试进程累计驻留峰值分别为 86,253,568 B 与 100,929,536 B。

| 负载 | Windows VM / 原生（ms） | WSL VM / 原生（ms） |
| --- | ---: | ---: |
| 浮点归约 8,191 项 | 593.670 / 76.774 | 706.708 / 20.377 |
| 复除 64 次 | 594.919 / 216.580 | 882.175 / 161.852 |
| 32 阶稠密矩阵求逆和残差 | 1809.876 / 279.023 | 1180.905 / 145.726 |
| Unicode 大写扩展 8,192 个标量 | 1968.596 / 399.656 | 1256.104 / 180.679 |
| YAML 4,096 项 flow 序列 | 2654.046 / 567.509 | 1665.469 / 293.849 |
