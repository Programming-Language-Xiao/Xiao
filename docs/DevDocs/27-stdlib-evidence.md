# 27. 标准库 verified 验收证据

2027-01-02，`codex/27-stdlib-ready`，基线 `a10a046f49c0dbe6a86ed8a088bf32163fa77f56`。适用 Runtime ABI 1.26、生成器 35、标准库接口 1、XAR 索引 1.1。

## 三平台证据与 B3-1 判定

macOS arm64 的 `stdlib-evidence.yml` run `53248353301`、attempt `1` 在上述 head 通过。`suite=all`，`same_source`、`same_runtime` 和 `success` 均为 `true`。release Runtime 为 36,593,256 B，SHA-256 `3af4b5da32299b3c392e164756ae70c3d7a0c94b14fa8fdb0c1e33701907caea`。19 条命令均退出 0。相较历史 Windows 和 WSL 核心各 63 项，macOS 核心 64 项含一项额外的 `26_archive` 回归。扩展 3 项与采样 1 项也通过。UCD 17.0.0 对账通过。[原始回执、日志、载体索引和下载校验](assets/27-stdlib/macos-v1/README.md)

同一 head 的 Linux workspace gates 和 maintenance 常规 Linux 测试及原生差分已通过。另一次 full-native 作业的 Linux 日志记录了 Runtime 归档测试（缺少 `XIAO_ARCHIVE_PYTHON`）、数据库真服务测试（夹具未启用）失败，以及 B3-6 打包目录缺失。专用 stdlib suite 的 Linux 证据来自 WSL，macOS 专用作业覆盖基线 suite。[workspace run 53157026371](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/53157026371) · [常规 maintenance run 53157026285](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/53157026285) · [full-native run 53218684860](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/53218684860)

| 模块 | 已验证 | Verified 尚缺 | Registry |
| --- | --- | --- | --- |
| `stdlib.statistics.float.reductions` | 双导入、舍入与抵消、空集/溢出/原始下标、65,536 项接纳与 65,537 项拒绝、Runtime 数值内核 | D-NEXT-4 维持 draft；命名与空和语义、归约发布性能预算、独立签收 | `draft` |
| `stdlib.complex` | 双导入、幅角四象限与次正规角、复除中点、大跨度、最小整数指数；零除、零幅角、签名和非有限值边界，Windows/WSL 移除反例 | API、错误码与幅角精度签收，逐 API 及原生移除隔离，发布性能预算，独立签收 | `draft` |
| `stdlib.linalg` | 双导入、只读、换主元、奇异与近奇异、因子下溢，32 阶接纳与 33 阶拒绝，Windows/WSL 精确预算与移除反例 | API、错误码与规模签收，逐 API 及原生移除隔离，32 阶精确回退的发布预算与独立签收 | `draft` |
| `stdlib.unicode` | Unicode 17 数据、VM 全标量分类和大小写、原生教程及反例、双拼写 10 个 API 逐项移除；Windows/WSL 原生全标量 | macOS 原生全标量、发布性能预算和独立签收 | `draft` |
| `stdlib.yaml` | 双导入、选择导入、别名隔离、JSON 共享值；拒绝锚点、别名、标签、重键、多文档；深度、数字和七个大配额向量，Windows/WSL 单进程峰值 | macOS 单进程峰值、发布时延及内存预算、独立安全签收 | `draft` |

2026-12-30 的 YAML 与 Unicode 复审适用于各自历史源码及范围。整合前 `27-stdlib-evidence` 的独立复审结论为 `accept_draft`。B3-1 的授权以逐模块证据齐备为条件。本轮五项均为 `draft`，`stdlib.statistics.float` 按 D-NEXT-4 为 `planned`。Day1 冻结集仍为 32 个模块。

三平台的十组 `.xar` 内容 SHA-256 在 macOS、2027-01-01 的 Windows/WSL 历史回执及本轮 Windows/WSL 核心复跑中逐组一致。`.xiaoc` 摘要在各平台内验证冷写、热命中和删源回放一致；macOS 的 40 份载体摘要也核对了退出码、规范模块加载和 XAR 兼容审计。现有回放由宿主标准库提供模块，载体与当前宿主定义逐项比对仍待验收。

## 2027-01-01 修复与回归

- `complex.arg` 对接近实轴的次正规角做两次半角缩减，最小非零正负角被舍成零。`t ≤ 1e-8` 时直接保留比值，再还原象限。边界夹具比较两个最小次正规角，并补了复除在次正规中点舍入到偶数的用例。
- `linalg.solve` 在非零列项算出的消元因子舍入为零时会跳过整次行更新。新夹具使用首主元 `2^1023` 和下方项 `2^-1074`，正确解为 `[1, 0]`，原实现返回 `[1, 1]`。非零列项算出的因子落入次正规范围或舍入为零时，现有精确消元从原始数据复核。夹具验证求解结果及矩阵和 RHS 的只读约定。
- LLVM 对静态定长数组使用单个常量整数下标写入同型标量时，沿用现有 Runtime 槽写入。`linalg` 夹具在正、负下标赋值后分别回读 `9`，并验证构造出的矩阵仍保留原值。
- `complex`、`linalg`、`unicode` 加入便携载体已有的可选模块定义指纹。归约沿用 `stdlib.statistics`，YAML 沿用 `stdlib.yaml` 与 `stdlib.json`。载体用例核对指纹、工具身份和规范模块列表，另在删应用源码后实际通过协议读取 `.xiaoc` 和 `.xar`。缓存请求的冷写、热命中及同摘要也经核对。

相关实现与历史复审见 [B5 归约](20o-b5-numeric-libraries-plan.md#26-stdlib-stats)、[复数与线代](26-complex-linalg.md)、[Unicode](26-unicode.md)、[YAML](26-yaml.md)。

## Windows 与 WSL 历史覆盖

2027-01-01，`codex/27-stdlib-evidence`，基线 `9942a8c816e11055aba766cb47c3d33af2785ef3`。Windows x86_64 MSVC 使用 Rust 1.96.0、LLVM 23.1.7 和 Bun 1.4.5。WSL Ubuntu 26.04 x86_64 GNU 使用 Rust 1.96.0 和 LLVM 23.1.8。原生用例均链接该工作树的 release Runtime。

五项均经 Windows 与 WSL 实跑 VM 和 LLVM O0/O3 双导入与零能力用例，另验证缺 stdout 能力的 `print` 被拒绝。双拼写共十组 `.xiaoc` 和 `.xar` 冷写、热命中及删源回放全部通过，十组 XAR 内容摘要在两平台逐项一致。`.xiaoc` 热命中指按确定性产物摘要查找缓存。单独的删源回放从载体读出字节码并由宿主官方加载器提供标准库。模块摘要沿用现有缓存元数据，离线载体与宿主库定义逐项比对仍是独立的验收问题。

Unicode 的 `category`、`lower`、`upper` 在两平台各执行了 1,112,064 个合法标量。八组并行扫描的测试耗时在 Windows 和 WSL 分别为 259.36 秒与 136.67 秒。Windows 的 `extended` 回执也记录了 `node tools/unicode/verify-ucd.mjs --fetch` 通过，对账覆盖 4,143 个分类区间、25 个 White_Space 和 1,462/1,554 条非 ASCII 映射。全标量扫描通过 VM 调用公开函数，谓词另外覆盖分类与空白反例。

YAML 两项 release 大配额入口在 Windows 与 WSL 均通过，测试合计用时分别为 224.91 秒与 82.97 秒。相同七个向量核对 262,144 字节解码字符串、65,536 节点、1,048,576 字节原文的等于预算和超预算，以及转换后 JSON 超预算。VM 跑一组，原生 O0/O3 各跑一组。

## 复现及回执

从仓库根执行。脚本需要 Python 3.11 或以上，使用本机 Rust 与 LLVM。它先构建 release Runtime，再在同一目标和标准库根下执行测试。`--output` 接收新目录。`--suite core` 跑产品、回放、错误、归档回归与 Runtime statistics，`extended` 跑两个 YAML 大配额入口以及 Unicode 全标量 VM 和 LLVM，`performance` 跑常规工作负载与线代精确路径样本。`all` 运行三组。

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

[macOS workflow](../../.github/workflows/stdlib-evidence.yml) 可由中枢对接受的源码手动触发。签收时核对 `receipt.json` 的目标、源码与 Runtime 摘要、构建前后身份、每条测试的实跑计数和原始日志。独立审阅需复核安全反例、边界及剩余限制，并记录结论与对应源码身份。

## 2027-01-01 本地命令与结果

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

当时的脚本 `tools/gates/stdlib_evidence.py` 为 8,098 B，SHA-256 为 `267270d57000733370334ce1d592db1a44085268aa8b3759b6cca765f83c1f4b`。该身份记录在回执的 `source.untracked` 中。历史 `source.diff_sha256` 为 `dcc60e9d0b25fa2ec73581077803d9aa94291932aea0108dffdca33f1aebe531`。`source` 覆盖基线 `HEAD` 和 `core/rust`、`stdlib`、`tests/fixtures/docs`、`docs/UseDocs`、`tools/gates`、`tools/unicode` 的变更及未跟踪文件。先前记录 7,496 B 脚本（SHA-256 `368f51504f8d2b00d54e5bc9e43718b43aa8ceafecf11f3d6981acca0ff03e90`）的回执留作历史记录。

WSL 各套件在 worktree 内的私有 tmpfs 使用独立临时目录，`26_archive` 在本轮 `core` 中通过 5 项。先前 DrvFS 运行遇到的 `EINVAL` 和 `FS_UNSUPPORTED` 属于该次历史记录。WSL release Runtime 的 SHA-256 为 `52485e911844f74cd4e27d4ccd5d03e4245570349a0b4d0082377c07cb314500`，由脚本核对原件与 tmpfs 副本。Windows release Runtime 的 SHA-256 为 `55118c1cd344b2505d3ee460d9a732a0ddeef8f4616a8657965126904b09fc00`。

Windows `bun run check` 的 all、clippy 和 lock 均退出 0，日志为 `win-check-fix-final.log`。`bun run check:docs`、`bun run check:usedocs`、`bun run check:layout` 在报告回填后通过，`cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check` 和 `git diff --check` 也通过。`20i_indexing_and_text` 的 13 项 Windows 回归见 `win-indexing-fix.log`。registry、两份锁、intrinsic 声明、Runtime ABI 和已冻结的生成器基线均经 `git diff --exit-code` 核对。

## 测量口径

`draft_workload_samples` 在每个档位预热一次，取三次执行的中位数。VM 时间包括 TAC 降低、VM 执行和程序内的输入准备。原生时间包括进程启动、执行和程序内的输入准备，LLVM 构建在窗口外。测试进程驻留历史峰值会累积先前样本和链接准备的开销，不能作为单模块增量或原生子进程峰值。当前样本用于复现量级，没有冻结的时延或内存验收阈值。

三平台各执行 20 组采样条件。下表取各负载较大样本的 O3 毫秒中位数。2027-01-01 同一平台的套件并行执行，WSL 原生样本从 tmpfs 启动。Windows、WSL 和 macOS 采样测试进程累计驻留峰值分别为 86,253,568 B、100,929,536 B 和 143,654,912 B。[macOS 完整 O0/O3 样本](assets/27-stdlib/macos-v1/27_stdlib_evidence-draft_workload_samples.log)

| 负载 | Windows VM / 原生（ms） | WSL VM / 原生（ms） | macOS VM / 原生（ms） |
| --- | ---: | ---: | ---: |
| 浮点归约 8,191 项 | 593.670 / 76.774 | 706.708 / 20.377 | 142.188 / 10.959 |
| 复除 64 次 | 594.919 / 216.580 | 882.175 / 161.852 | 245.503 / 110.394 |
| 32 阶稠密矩阵求逆和残差 | 1809.876 / 279.023 | 1180.905 / 145.726 | 347.121 / 71.758 |
| Unicode 大写扩展 8,192 个标量 | 1968.596 / 399.656 | 1256.104 / 180.679 | 353.065 / 93.392 |
| YAML 4,096 项 flow 序列 | 2654.046 / 567.509 | 1665.469 / 293.849 | 516.474 / 142.639 |

## 2027-01-02 补测

Windows 与 WSL 在本工作树各执行 `--suite all`。每平台 64 项核心、4 项扩展与 2 项负载测试通过。核心包含 `20o_b5_carrier` 8、`20o_b5_tutorial` 10、`26_archive` 6、`26_complex_linalg` 7、`26_native_module_imports` 3、`26_unicode` 10、`26_yaml` 10、`27_stdlib_evidence` 2、Runtime statistics 8。Windows 另跑官方 UCD。`target/stdlib-ready/{win,wsl}/all/receipt.json` 及各自 `performance-final/receipt.json` 的 `same_source`、`same_runtime` 和 `success` 均为 `true`。两平台回执的 `source.diff_sha256` 均为 `36003075e8c7efa9b72d3bfaaebcf146a9f437b0aedca75704cf26423290d734`。

| release Runtime | `all` SHA-256 | `performance-final` SHA-256 |
| --- | --- | --- |
| Windows x86_64 MSVC，46,431,228 B | `c0bcab6671b97a5ee0e32d74fab6c4732c805002d04117bb465934e6b706e26e` | `c0bcab6671b97a5ee0e32d74fab6c4732c805002d04117bb465934e6b706e26e` |
| WSL x86_64 GNU，54,031,374 B | `954d9c88e836e9fc0e1ca8d273ce0130c8a7c94c711eba0760de009cee3a9369` | `1ea3f911442769f4fe4bc0dd53304e02656e67d18ec6fcd6c75e1c3ae606da82` |

WSL 在两次套件之间重建了 Runtime。每个回执分别核对该次构建的原件和 tmpfs 副本。

Windows 的 `bun run check`（all、Clippy、lock）、docs/usedocs/layout、workspace fmt 与 diff-check 通过。首次 all 触发文档 AST 适配器 120 秒冷启动超时，预构建后重跑通过，输出有 `A0-COVERAGE-002` 文档告警。registry 共 109 条唯一 ID、63 verified / 44 draft / 2 planned。Day1 32 项、两个锁文件、ABI、生成器及 intrinsic 均与 HEAD 一致。

### Unicode 原生全标量

`26_unicode::unicode_all_scalars_native` 在 Windows 和 WSL 的 LLVM O0、O3 各检查 `category`、`lower`、`upper` 的 1,112,064 个合法标量。分类以经 UCD 对账的区间为参照，大小写对照 Rust 1.96.0 的 Unicode 17 映射。ASCII 分类与大小写单独核对，非 ASCII 大小写在每个输入标量后插入不发生映射的分隔符，检查扩展后的边界和文本。单测含编译及执行，Windows 900.38 秒，WSL 385.51 秒。复跑结果见各自 `all/26_unicode-unicode_all_scalars_native.log`。

### 发布构建负载复测

各平台将 `performance` 单独重跑，仍是每档预热一次、取三个样本的中位数。下表为较大档位的 O3 读数。测试进程累计峰值为 Windows 86,564,864 B、WSL 103,239,680 B。

| 负载 | Windows VM / 原生（ms） | WSL VM / 原生（ms） |
| --- | ---: | ---: |
| 浮点归约 8,191 项 | 591.280 / 74.247 | 705.829 / 20.731 |
| 复除 64 次 | 581.655 / 236.184 | 824.822 / 153.333 |
| 32 阶稠密矩阵求逆和残差 | 1611.140 / 239.440 | 1105.599 / 143.337 |
| Unicode 大写扩展 8,192 个标量 | 1791.387 / 343.399 | 1070.731 / 179.326 |
| YAML 4,096 项 flow 序列 | 2392.637 / 543.626 | 1552.594 / 250.649 |

### 复数幅角

`complex.arg` 的 WSL release VM 抽样用种子 `2702`，对照 Python `math.atan2`，并按当前草案把负实轴两种零归为 `+π`。固定向量覆盖四象限、坐标轴、最小次正规比值、最小正规比值、`1e-8` 的相邻浮点数和单位比值。再采不同指数的 128 对分量及其四组符号。O0 和 O3 各 608 组，两个档位均观察到最大绝对误差 `4.440892098500626e-16` 弧度、最大差异 2 ULP。它是有限样本及本机 libm 对照，幅角精度签收还需要约定误差判据与适用范围。

### 复数和线代移除隔离

Windows 与 WSL 各用 `xiao-core` 的生产前端和隔离标准库目录探测。移除 `complex.arg` 或 `linalg.trace` 后，两种拼写的整模块调用和选择导入分别返回 `X05-MODULE-005`。移除整模块时，两种拼写的两种导入形式都返回 `X05-MODULE-004`。保留的 `complex.real` 与 `linalg.det` 仍能通过两种拼写执行。每平台 16 个拒绝、4 个接纳，日志在 `target/stdlib-ready/{win,wsl}/module-removal.log`。

### 线代精确消元

`27_stdlib_evidence::linalg_exact_path_samples` 使用三个向量。单位阵加一个最小正规或次正规下三角项，两种情况都逐项核对 32 阶逆矩阵及输入只读。预算向量以 `2^-1022` 为重复对角元，首个下三角项为 `2^-1074`，触发 Bareiss 精确回退。24 阶向量的行列式在返回 binary64 时舍入到零。25 阶向量的中间系数超过 lfloat 的 32,768 个十进制数位上限，以 `ResourceError/X06-RUNTIME-033` 返回，退出 catch 后复核原矩阵。

下表是 `performance-final` 的单次读数。VM 含 TAC 降低和运行，原生含进程启动和运行，构建在计时窗口外。

| 向量 | 档位 | Windows VM / 原生（ms） | WSL VM / 原生（ms） |
| --- | --- | ---: | ---: |
| 32 阶，正规因子 | O0 | 838.177 / 2076.629 | 881.806 / 38.667 |
| 32 阶，正规因子 | O3 | 849.146 / 1589.988 | 803.768 / 38.021 |
| 32 阶，次正规因子 | O0 | 1675.145 / 4899.844 | 1154.068 / 375.342 |
| 32 阶，次正规因子 | O3 | 1978.381 / 2368.803 | 1156.549 / 384.481 |
| 24/25 阶，系数预算 | O0 | 10708.470 / 11977.158 | 8938.763 / 8739.544 |
| 24/25 阶，系数预算 | O3 | 10600.346 / 13155.515 | 8954.419 / 9146.737 |

历史复审的压力向量为 32 阶下双对角矩阵，对角为 `1e308`、下对角为 `1e-10`、右端向量为 `1e308`。按原始夹具的 SHA-256 `26b565392051dd3e7b5a048a35579a008c8f5aca5f7197e384cd4edcda325e77` 复跑。Windows VM O0/O3 为 13.67 / 13.69 秒，WSL 为 10.71 / 10.83 秒。四次均退出 0，检查第 1、2、32 个解分量等于 1，完整接收预期 stdout。诊断事件接收器容量为 4,096，四次各有 45,774 条追踪事件丢弃。读数包括协议调用、编译和执行，采用单次样本。此次结果与复审记录的约 23.7 秒都说明高跨度精确回退有显著延迟，32 阶发布预算仍待签收。

### YAML 单进程峰值

每种后端都在新进程运行原有七个大配额向量，逐字复核接纳、越界输出和退出状态。WSL 的 `26_yaml::yaml_large_quotas_peak_rss_linux` 读取 GNU `/usr/bin/time -f '%M %e'` 的最大 RSS（KiB）。Windows 从退出后仍持有的子进程句柄读取 `GetProcessMemoryInfo` 的 `PeakWorkingSetSize`（B）。Windows VM 启动原有 release 测试入口，原生由 `xiao-core` 构建同一组向量，生成的 Xiao 输入为 3,932,529 B，SHA-256 `9867d3e722305714f0335e8a7642ec46fd271fb14998beec469689de3edd9e31`。

| 后端 | Windows 峰值（B） / 墙钟（s） | WSL 峰值（KiB） / 墙钟（s） |
| --- | ---: | ---: |
| VM | 107,016,192 / 137.718 | 105,116 / 40.26 |
| LLVM O0 | 74,100,736 / 31.937 | 73,520 / 14.92 |
| LLVM O3 | 73,953,280 / 30.844 | 73,508 / 14.86 |

VM 包含前端读取和执行，原生计时包含进程启动与输出，构建、链接和父测试进程在测量之外。上表是本批其他套件结束后，各后端单次整进程读数。日志分别为 `target/stdlib-ready/win/yaml-peak.log` 和 `target/stdlib-ready/wsl/yaml-peak-rerun.log`。

复跑时设置 release Runtime 和 LLVM 环境变量，临时目录放在 WSL 私有 tmpfs。相关环境变量见 [YAML 原生差分入口](26-yaml.md)。

```sh
cargo test --locked --release --manifest-path core/rust/Cargo.toml -p xiao-driver --test 26_yaml -- --nocapture --test-threads=1 yaml_large_quotas_peak_rss_linux --ignored --exact
```
