# 20O-B3-7C 资源、性能与三平台汇签

本机以提交 **24e7d6afe8a41ba3abf41357752691513ab862e6** 取证，tree 为 **ba49bea2b39e95e85a2488855a519055a20c2d59**。维护回归 **46510958596** 在 **07b6502fe26fbfc8dff409b5701198e29243bf07** 运行，两个提交间只有 A 回执文字差异。受测生成器为 28、归档索引 1.1、Runtime ABI 1.20、标准库接口 1、Rust 1.96.0。交付判定为**受限汇签**，macOS 普通发布的 `time`、`args`、`cli`、`fs` 缺五批。 [源码与锁身份](identity.json) · [收口方案](../../../20o-b3-7-closeout-plan.md#五b3-7c-资源性能与三平台汇签) · [A 回执](README-A.md) · [A-FIX 回执](README-A-FIX.md) · [B 登记对账](registry-review.json)

## 资源与边界

计数为 Windows、Ubuntu WSL 各模块实际命中的精确入口。每行的退出码为 0，唯一 Cargo 汇总为 `1 passed / 0 failed / 0 ignored`。`args` 与 `cli` 共有一条原生边界入口，分别计入各模块的覆盖。失败首轮及替代命令见逐条记录。 [资源矩阵](resources.json) · [Windows 原件](logs/c/windows-local.zip) · [Linux 原件](logs/c/linux-local.zip)

| 模块 | Windows | Linux | 冻结边界及本期观察 | 专项入口 |
| --- | ---: | ---: | --- | --- |
| `time` | 6 | 6 | UTC 毫秒与纳秒、单调回退、格式化边界、`012`/`009`、sleep 0、1 ns、1 ms、60 s 及上限加一。时钟共享、取消优先、拥有输出槽保留。 | [B3-1](../entry-20261124-b3-1/README.md) |
| `args` | 9 | 9 | 1,024 项、4,096 UTF-8 字节/项及程序名、合计 65,536 字节。严格宿主编码及 NUL、空项与 Windows 引号、独立返回值、子任务快照、分阶段 `X09-DRIVER-004/005`。 | [B3-2](../entry-20261125-b3-2-final/README.md) |
| `cli` | 4 | 4 | 1,024 项、4,096 字节/项、合计 65,536 字节。首个 `--` 分组、空值/重复/NUL 保留、独立输出容器，`CLI_LIMIT_EXCEEDED` 与静态和动态类型拒绝。 | [B3-2](../entry-20261125-b3-2-final/README.md) |
| `fs` | 8 | 8 | 路径 4,096 字节、写入 8 MiB、枚举 1,024 项、单项 4,096 字节、累计 65,536 字节。错序、排他、原子提交、暂存清理、符号链接、Linux 跨卷、Windows 长路径及 10 秒超时。 | [B3-3](../entry-20261125-b3-3-final/README.md) · [重命名复验](../entry-20261126-b3-3-rename-fix/README.md) |
| `env` | 15 | 15 | 1,024 对、名 256 字节、值 65,536 字节、累计 1 MiB。严格编码与 Windows 名称等价、提交前控制、配额归还、`X09-DRIVER-006/007` 和 `ENV_LIMIT_EXCEEDED`。 | [B3-4](../entry-20261127-b3-4/REPORT-FIX-B.md) |
| `log` | 13 | 13 | 4,096 字节消息、1,024 次交付、编码累计 1 MiB。固定 UTC、整条并发记录、短写/断管/刷新、已写前缀、共享配额及 10 秒 `LOG_TIMEOUT`。 | [B3-5D](../entry-20261128-b3-5/REPORT-D.md) · [B3-5E](../entry-20261128-b3-5/REPORT-E.md) |

两端分别命中 B3-6 的导入/导出/隔离、类型/IR/TAC、删源 `.xiaoc` 与真实 `.xar` 回放、能力与运行控制这四个入口，以及 FIX-A、E 并发、原生差分。每端六个 VM 教程入口和六个受控原生教程入口也各命中一次。源码 VM、`.xiaoc`、`.xar` 复核 `mixed` 与 `mixed-concurrency`，覆盖双导入、快照隔离、日志到 1,024 条、容器实参与返回边界、排队取消及释放次序。两端另从 B3-6 封存混合归档复跑 `0xA7` 和六个撤位或旧掩码组合，核对拒绝入口、宿主状态、`finally` 和清理。 [逐条原始索引](platforms.json) · [B3-6E 值矩阵](../entry-20261130-b3-6/README-E.md) · [能力复核](../entry-20261130-b3-6/README-D.md)

## 普通发布性能

每个组合运行五个独立进程，各用独占工作目录。每进程预热一次，校准目标 100 ms，接受的末轮至少 50 ms，单轮重复增长最多 16 倍，总重复上限 `2^24`。按原始末轮时长/实际重复数算五批中位数，驻留高水位减去同进程基线。以未舍入结果判定 VM ≤10 s、原生各档 ≤2 s、驻留增量 ≤64 MiB、适用翻倍比 ≤3。真实 sleep 使用独立判据。Windows 用 PowerShell 启动，时间取自产物中的宿主单调钟。 [逐组合及五批原始索引](performance.json) · [采样与复算脚本](logs/c/scripts.zip)

`time` 在毫秒和纳秒两种单位测 UTC、单调钟和格式化，档位各为 4,096、8,192、16,384 次。真实 sleep 在三种后端各测 1、10、100 ms，每档五次，均达到请求期限。Windows 本地 C ABI 的取消响应中位数/最大值为 0.0308/0.1324 ms，Ubuntu WSL 为 0.017836/0.140558 ms。 [Windows 时间原件](logs/c/performance-windows-time.zip) · [Linux 时间原件](logs/c/performance-linux-time.zip) · [C ABI 样本入口](resources.json)

`args` 使用 256、512、1,024 个 32 字节 UTF-8 参数及恰好 65,536 字节的边界输入。计时窗口位于快照接纳之后，程序名在同一运行快照里连续读取 64 次，`performance.json` 同时给出批负载和单次调用口径。原生以宿主参数启动，VM 注入合成程序名和相同参数字节。`cli` 先准备输入，再对首项、中部、尾项和无分隔符计时，逐次核对两组元素数，并额外执行 65,536 字节档。 [Windows args](logs/c/performance-windows-args.zip) · [Linux args](logs/c/performance-linux-args.zip) · [Windows cli](logs/c/performance-windows-cli.zip) · [Linux cli](logs/c/performance-linux-cli.zip)

`fs` 的同目录原子写覆盖 1、2、4、8 MiB，枚举覆盖 256、512、1,024 项，另测删除、排他重命名和元数据。计时窗口位于各操作前后，准备文件、计算输出数量和验证写入字节在窗口外。`env` 在 Windows 和 Linux 用当前提交重跑 B3-4E 原入口，macOS 引用同产品 CI。三端 `log` 采用指定 CI 的正式原件，复核源码身份、每批交付行数、实际 stdout 刷新、驻留和阈值。 [Windows fs](logs/c/performance-windows-fs.zip) · [Linux fs](logs/c/performance-linux-fs.zip) · [Windows env](logs/c/performance-windows-env.zip) · [Linux env](logs/c/performance-linux-env.zip) · [B3-4E 协议](../entry-20261127-b3-4/REPORT-1D-RERUN.md) · [B3-5E 协议](../entry-20261128-b3-5/REPORT-E.md)

表内中位数是该平台模块各后端的最大值，单位 ms。驻留为五批中的最大增量，翻倍比取各适用档位的最大值。sleep 延迟逐档见 JSON。

| 模块 | 平台 | 通过组合 | 独立样本 | VM / O0 / O3 最大中位数 ms | 最大驻留 MiB | 最大翻倍比 |
| --- | --- | ---: | ---: | --- | ---: | ---: |
| `time` | Windows | 63/63 | 315 | 783.591 / 54.574 / 50.236 | 6.980 | 2.239 |
| `time` | Linux | 63/63 | 315 | 527.959 / 37.178 / 35.241 | 2.445 | 2.347 |
| `time` | macOS | 未验证 | 缺 315 | — | — | — |
| `args` | Windows | 21/21 | 105 | 1.466 / 0.462 / 0.454 | 7.754 | 2.975 |
| `args` | Linux | 21/21 | 105 | 0.968 / 0.201 / 0.199 | 3.688 | 2.008 |
| `args` | macOS | 未验证 | 缺 105 | — | — | — |
| `cli` | Windows | 39/39 | 195 | 866.216 / 121.513 / 120.223 | 7.910 | 2.138 |
| `cli` | Linux | 39/39 | 195 | 302.613 / 97.676 / 86.743 | 3.750 | 2.420 |
| `cli` | macOS | 未验证 | 缺 195 | — | — | — |
| `fs` | Windows | 30/30 | 150 | 8.096 / 7.672 / 9.605 | 8.914 | 2.174 |
| `fs` | Linux | 30/30 | 150 | 6.105 / 6.223 / 6.490 | 16.996 | 2.141 |
| `fs` | macOS | 未验证 | 缺 150 | — | — | — |
| `env` | Windows | 42/42 | 210 | 3.921 / 1.270 / 1.166 | 9.977 | 2.354 |
| `env` | Linux | 42/42 | 210 | 1.957 / 0.524 / 0.482 | 13.656 | 2.157 |
| `env` | macOS | 42/42 | 210 | 0.864 / 0.270 / 0.264 | 20.156 | 2.244 |
| `log` | Windows | 9/9 | 45 | 19.382 / 7.181 / 7.015 | 8.602 | 2.036 |
| `log` | Linux | 9/9 | 45 | 8.750 / 2.678 / 2.668 | 13.449 | 2.006 |
| `log` | macOS | 9/9 | 45 | 10.398 / 6.320 / 6.384 | 26.828 | 2.242 |

归档 **2,295** 个正式进程样本，覆盖 **459** 个达标组合。CI 复用对象的产品源码和锁与当前一致。Windows 和 Linux 的 `log` 原件绑定第 1 次尝试的作业 142174103220、142174103010，macOS 的 `env` 和 `log` 绑定第 2 次尝试的作业 142198034737。 [macOS env 原件](logs/c/ci/artifacts/b3-4e-env-performance-macos-46510958596-2.zip) · [Windows log 原件](logs/c/ci/artifacts/b3-5e-log-perf-Windows-46510958596-1.zip) · [Linux log 原件](logs/c/ci/artifacts/b3-5e-log-perf-Linux-46510958596-1.zip) · [macOS log 原件](logs/c/ci/artifacts/b3-5e-log-perf-macOS-46510958596-2.zip)

## 三平台作业与产物

维护回归第 2 次尝试六作业成功。Windows、Linux 和默认 Linux 作业的第 2 次尝试日志与第 1 次作业原件字节一致。归档按实际生成作业绑定产物，macOS 使用第 2 次新作业。 [第 1 次元数据](logs/c/ci/jobs-1.json) · [第 2 次元数据](logs/c/ci/jobs-2.json) · [维护回归第 2 次](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46510958596/attempts/2)

| 作业 | 第 2 次作业号 | 结论 |
| --- | ---: | --- |
| Windows 原生差分 | 142198036993 | 成功 |
| Linux 原生差分 | 142198105326 | 成功 |
| macOS 原生差分 | 142198034737 | 成功 |
| Linux 工作区默认 | 142198120057 | 成功 |
| 确定性解析和产物安全 | 142198038743 | 成功 |
| Windows 确定性产物大小 | 142198133534 | 成功 |

表内每格为教程双导入执行的 **VM / 原生 O0 / 原生 O3**。同一个平台、同一个模块的 B3-6C 另有两条导入的载体差分，原生每档各两件，六模块组合各档另有固定时钟和普通发布各一件。 [逐件映像与原始运行索引](platforms.json)

| 模块 | Windows MSVC | Linux GNU | macOS arm64 |
| --- | --- | --- | --- |
| `time` | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| `args` | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| `cli` | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| `fs` | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| `env` | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |
| `log` | 2 / 2 / 2 | 2 / 2 / 2 | 2 / 2 / 2 |

| 平台/目标 | 实际生成作业/尝试 | 教程 VM / O0 / O3 | 载体 VM / O0 / O3 | 原生验收结果 |
| --- | --- | --- | --- | --- |
| Windows `x86_64-pc-windows-msvc` | 142174103220 / 1 | 12 / 12 / 12 | 13 / 14 / 14 | 教程 COFF `Complete` 26 件 + 载体 28 件，共 54 件 |
| Linux `x86_64-unknown-linux-gnu` | 142174103010 / 1 | 12 / 12 / 12 | 13 / 14 / 14 | ELF `Complete` 54 件 |
| macOS `aarch64-apple-darwin` | 142198034737 / 2 | 12 / 12 / 12 | 13 / 14 / 14 | Mach-O `Complete` 54 件 |

每平台教程另有 `time` 两件探针，因此原生共 26 件。每平台 `log` 的四次 JST 对照复用已有映像。默认 Linux 作业 142174102902/1 还有 12 次教程 VM 执行。日志专项的能力和性能原件各含 O0/O3 各三件，Windows 对应 6 + 6 件 COFF `Complete`。三平台归档核对映像、LLVM、Runtime 与产物回执。Windows 教程从实际 Clang 链接行核对 map 参数，载体从产品回执和同一映像的 map 重算 SHA-256，同提交的本机复跑另保留逐件 Clang 命令。 [CI 产物索引](platforms.json) · [Windows 本机载体及链接](logs/c/windows-carrier-native.zip) · [Linux 本机载体及链接](logs/c/linux-carrier-native.zip)

## B1 与工作区门禁

B1 产品入口 **20/20**，契约目标 **9/9**，资源 **18/18**。本机 Windows 与 Linux 的 VM、原生探针各命中一次，CI 的默认 Linux VM 和 Windows、Linux、macOS 原生共四条精确路径各为 **1/0/0**。原生逐档各九样例。对四份当前真实日志执行 **28/28** 项守卫，四个实测接纳及 24 个派生拒绝。Windows 两个 Cargo 失败分支透传 101，其余拒绝为 1。历史 721 条 F10 仍绑定旧产品与旧运行，当期 `XIAO_B1_F10=0`。 [B1 逐条对账](b1.json)

| 门禁 | 结果 | 原件 |
| --- | --- | --- |
| Windows Rust 工作区 | 退出 0，1,863 通过、0 失败、70 忽略 | [stdout](logs/c/windows-workspace.stdout.log) · [stderr](logs/c/windows-workspace.stderr.log) · [退出码](logs/c/windows-workspace.exit) |
| Ubuntu WSL Rust 工作区 | 退出 0，1,863 通过、0 失败、72 忽略 | [stdout](logs/c/linux-workspace-lf.stdout.log) · [stderr](logs/c/linux-workspace-lf.stderr.log) · [退出码](logs/c/linux-workspace-lf.exit) |
| Clippy、fmt、docs、layout、UseDocs、coverage、Git 差异检查 | 各退出 0。总体 12,716/14,119（90.06%），公共 API 6,288/6,288（100%） | [命令与原始流](logs/c/gates-windows.zip) |

## 失败、重试与未验证项

- 维护回归第 1 次尝试的 macOS 等候约 15 分钟后取消。该作业的日志下载返回 HTTP 404。第 2 次尝试的 macOS 作业已补齐教程、载体和 `env`/`log` 五批原件。 [第 1 次运行](logs/c/ci/run-1.json) · [第 2 次运行](logs/c/ci/run-2.json)
- 两端首次用省略 `abi::` 的三个 Rust 精确名，Cargo 退出 0、零匹配。补全模块路径后各为 1/0/0。`args`/`cli` 的共享原生边界首次缺生成器 23 的前置映像，Cargo 退出 101，取对应 B3-1 原件后通过。Ubuntu 首次工作区执行的包裹命令丢失退出码，正式轮以 LF 源树、独立退出码与原始流通过。Linux 教程准备也补齐了非登录 shell 的 Cargo 路径与 Git 对象解析。 [Windows 首败与复验](logs/c/windows-local.zip) · [Linux 首败与复验](logs/c/linux-local.zip) · [准备阶段](logs/c/retries.zip)
- 性能探针补齐发布依赖的实际 `--extern` 和本机链接路径，修正 fs VM 的预加载列表。cli 首轮在样例下标赋值处触发 `selector_bounds` 降低错误，用同一输入改为逐项追加后完成覆盖。args/cli 最终计时窗口移动到快照或输入准备之后。 [采样首败与前轮原件](logs/c/retries.zip)
- Windows VM `args.argv` 的 1,024/512 翻倍比首轮为 3.251。首轮与本批其他测试有重叠，待其结束后独占复测 Windows `args` 全部 21 个组合，VM 该比值为 2.632，三档最高为 2.975。两轮各保留五批原件。 [首轮](logs/c/retries.zip) · [复测](logs/c/performance-windows-args.zip)
- 文档门禁首次报告 C 回执缺少入链。收口方案补入 C 回执链接。临时索引的差异检查使用归档专用属性识别原始 CRLF。 [门禁和复验原件](logs/c/gates-windows.zip)
- macOS 的 `time`、`args`、`cli`、`fs` 普通发布性能共缺 765 批。现有维护回归只有 `env`/`log` 的发布采样入口，本机可用主机为 Windows 与 Ubuntu WSL。四模块的教程和原生载体差分已有三平台原件。 [性能缺证](performance.json) · [三平台产物](platforms.json)
- 原生 `mixed-concurrency` 在三平台均保留 `native-skipped.json`。源码 VM、`.xiaoc` 的能力检查时机与 `.xar` 索引预检分区，以及动态间接调用绑定，沿用 B3-6 的受限交接。 [受限交接](../entry-20261130-b3-6/README-E.md) · [冻结差异](../../../20o-b3-7-closeout-plan.md#三项受限交接的判定)

原件清单逐包记录大小和 SHA-256。运行号、作业号和尝试号均追溯到归档中的 GitHub API 记录。 [汇签状态](completion.json) · [封存清单](logs/c/archive-manifest.json) · [只读检查](logs/c/readonly-audit.json)

## B3-7E-FIX macOS 补证

四模块普通发布采样已接入三平台维护回归。macOS arm64 待运行，当前仍缺 `time` 315 批、`args` 105 批、`cli` 195 批、`fs` 150 批。 [补证回执](README-E.md) · [判定](closeout.json)

## 入库策略

证据目录共 885 MiB，其中 32 个大于 5 MiB 的原始包合计 868 MiB（性能五批、原生产物、CI artifact 副本）。这些包不入库，原件保留在本机证据目录与对应 CI artifact；字节数与 SHA-256 逐项登记在 [archive-large-files.json](archive-large-files.json)，入库内容为摘要、日志与清单（约 8.1 MiB）。复核时以清单摘要为准，需要原始样本时从 CI artifact 或本机原件重新解包。
