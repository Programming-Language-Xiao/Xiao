# 23C-R8-WIN-BYTES Windows 累计读取边界

在固定 HEAD `6a03dfda744bb80205af922130cb3cdec94069c3` 上，用 Windows 11 x64 `10.0.26300`、Bun 1.4.5、Python 3.12.10 完成累计字节允许侧、缓存命中和超限拒绝，并追加末字节锁对照。复现时在隔离检出中固定该源码提交，再按索引验证并复制采集脚本。实际执行使用 Bun CLI 的正常 build 入口和 `-O0 -sub --obf-seed 1 --json`。采样核对了每次实际 core 的完整路径。 [总收据](summary.json) · [复现命令](commands.md)

## 快照、候选与固定输入

从 HEAD 用 canonical-LF `git archive` 提取 `.cargo/config.toml`、`core/rust` 和 `stdlib`。归档 SHA-256 为 `967fb0244d82dd4b69379c07c200846d9cca87585ef7d447c02547415434dd73`，894 个文件在构建前和探针采集时逐字节复核。候选仅在顶层 `link_directories` 首位添加临时 fixture 根，原有 4 根及顺序保留。清单 SHA-256 为 `5310a3d9d05e6ccc5e362dd6d2ff806f31c175a7bcfed1ce50715eb640842b29`。 [候选清单](candidate-windows.json)

本次有效构建使用 D 盘独立 target、`-j 2`，无 target 复用。MSVC `14.52.37025`、Windows SDK `10.0.28000.0`、LLVM `23.1.7`、rustc `1.96.0 (ac68faa20 2026-05-25)`。Cargo exit 0，859.891 s。core 为 PE32+ x86_64，23,026,688 B，SHA-256 为 `6192bf2407b83bcfcf4a84f288282001023d0951f774b27b442e1a37413ad40b`，嵌入清单恰好匹配一次。vcvars 日志含 `vswhere.exe` 未找到提示，随后记录 x64 环境初始化、link/cl 路径及编译成功。 [构建命令](build-command.txt) · [完整构建日志](windows-core-build.log)

固定 4 根实测 668 个节点，含 665 文件、3 目录，共 955,074,140 B，最大深度 1。完整库存逐项等于固定 HEAD 的上一批清单。95 项固定物料及 Runtime 在运行前后校验，并在 Windows verifier 中重新哈希。允许侧身份第 2 至 5 根逐项等于历史固定根身份。 [固定根库存](fixed-roots.json) · [上一批方法](../r8-win-inventory/README.md)

## 夹具与读取顺序

- 允许侧仅含 `a-sparse.bin`，长度 1,192,409,508 B。它与固定根相加为 2,147,483,648 B。成功构建和缓存命中各执行两轮 `link_identity`，每轮独立新建 inventory 预算，每轮 inventory 各自读取恰好 2 GiB。 [允许侧夹具](bytes-exact.fixture.json) · [命中夹具](bytes-exact-hit.fixture.json)
- 超限侧依序为 2,147,483,648 B 的 `a-sparse.bin` 和 1 B 的 `z-tail.bin`。稀疏文件以 `FSCTL_SET_SPARSE`、`SetFilePointerEx`、`SetEndOfFile` 创建，两种长度的稀疏文件 `GetCompressedFileSizeW` 均返回 0 B，普通尾文件返回 1 B。before/after 保存逻辑长度、该 API 的读数（原字段 `allocation_bytes`）、属性、卷号、文件 ID 和 mtime。累计预算使用逻辑长度。REVIEW-24 的独立同型尾文件对照测得 `FILE_STANDARD_INFO.AllocationSize` 为 8 B，归档夹具没有测量此字段。 [超限夹具](bytes-over.fixture.json)
- 源码先对 entries 排序，再逐文件做 metadata 长度检查并流式哈希。首次稀疏文件长度恰好等于剩余额度，因此按 64 KiB 块读满 2 GiB。额度归零后进行 1 B EOF 探针并得到 EOF，随后尾文件在 metadata 检查处触发 `identity-resource-budget`，早于尾文件的 `File::open` 以及固定根的内容哈希。尾文件的 1 B 内容在此路径上没有读入。4 个固定根的存在性与权限检查可能已在建立搜索根时发生。四份源码 Git blob 摘要写入总收据，verifier 核对检查顺序。

## Bun CLI 实测

| 用例 | exit / code / stage | 墙钟耗时 | 进程树工作集采样峰值 |
| --- | --- | ---: | ---: |
| bytes-exact | 0 / null / null，发布，cache miss | 48.078 s | 211,828 KiB |
| bytes-exact-hit | 0 / null / null，发布，cache hit | 31.375 s | 213,268 KiB |
| bytes-over | 2 / X11-CLI-OBF-007 / identity-resource-budget | 22.797 s | 211,788 KiB |
| bytes-over-locked | 2 / X11-CLI-OBF-003 / identity-input-read | 23.110 s | 211,584 KiB |

四次 stderr 均为空，CLI stdout 为绑定本次 request ID 的一行 JSON。两次拒绝的旧 EXE、嵌入身份、缓存目录及文件哈希、长度、mtime 前后一致。缓存命中重新发布相同 EXE，EXE mtime 增加，缓存两文件的 mtime 保留。四次运行 EXE 均 exit 0、stdout `1\n`、stderr 空。工作目录和 scratch 在各次调用前后均无 IR、BC 或 staging 残留。 [允许响应](bytes-exact.stdout.log) · [命中响应](bytes-exact-hit.stdout.log) · [超限响应](bytes-over.stdout.log) · [锁对照响应](bytes-over-locked.stdout.log)

EXE 为 1,373,184 B，SHA-256 为 `1c64bb2146ecb42362f8452875191a5e5cb1fa5b80c9ec4a434b9f7531669321`。四份嵌入身份 SHA-256 均为 `b6670f4944b11d13b29b0d7a1bd010917f2237012763939456eb62bbf5e0980c`。缓存 success.json SHA-256 为 `85b18c8f18b7c93ffece71cda06cc9823dc3b78b6b3a13395dbc1e6abe2da2bb`。离线核验从 EXE 字节提取身份、检查 PE 和缓存，独立计算 1,192,409,508 个零字节的 SHA-256，与身份中的稀疏文件摘要比对。 [EXE gzip+base64](artifact-exact.exe.gz.b64) · [身份](bytes-exact.identity.json) · [缓存](bytes-exact.success.json)

## Windows 读取见证

超限夹具原样保留，随后只对稀疏文件 offset 2,147,483,647 的最后 1 B 加独占锁。独立句柄在锁前和解锁后均读出 `00`，锁内读取返回 Win32 33 / 0 B，相邻前一字节仍可读。持锁期间实际 Bun CLI 的错误从 OBF-007 / identity-resource-budget 变为 OBF-003 / identity-input-read，证明读取请求已触及末字节。固定源码每次读取最多 64 KiB，因此该故障前累计成功读取至少 2,147,418,112 B。未锁对照继续通过最后区间、EOF 探针和下一文件长度拒绝。 [末字节锁收据](bytes-over-locked.fixture.json)

| 用例 | core ReadOperationCount | core ReadTransferCount |
| --- | ---: | ---: |
| bytes-exact | 72,190 | 16,087,430,302 B |
| bytes-exact-hit | 71,865 | 15,284,514,717 B |
| bytes-over | 34,507 | 10,189,462,765 B |
| bytes-over-locked | 34,507 | 10,189,442,175 B |

GetProcessIoCounters 覆盖整个 core，包括工具链预检及其他读取，具有进程级归属。逐路径内核跟踪为 not_run。每轮精确 inventory 字节数依据固定源码、夹具长度、允许侧完整身份与锁对照核验。WSL strace 历史实验另有路径级见证。进程树工作集每轮采样后休眠 25 ms，实际平均间隔约 61.876–63.325 ms，峰值为采样下界。 [进程与读取记录](summary.json) · [历史 WSL 方法](../r8-admit/README.md)

## 核验与文件

`verify.py` 校验 canonical-LF 归档、候选精确字节、Cargo 命令与完整工具链日志、固定根、95 项物料、两轮预算的源码顺序、EXE、身份、缓存、状态链、采样关系、完整预热命令和锁收据。发布收据通过独立保存的原始采集摘要绑定构建与测量数据，README、命令和脚本逐字节比对可信检出。`--raw-capture` 校验脚本实际产生的格式 2 原始收据，支持复用已经清理的 run 路径。采集时读取候选 core 验证 PE32+ x86_64 和嵌入清单。离线核验检查 core 记录的架构、容纳 PE 头和候选清单所需的最小尺寸，以及构建、用例和嵌入身份之间的摘要关系。已知归档 core 的同一摘要还绑定其原始尺寸。两种模式都检查 x64 vcvars、MSVC link/cl 路径、Cargo 退出及耗时关系、采样次数上限。Cargo 完成行的分秒或秒数转换为秒后，与 `prepare.py` 的外层墙钟时间比对，墙钟时间须覆盖 Cargo 耗时，计入显示精度与毫秒舍入误差。准备、采集和核验共用 2,400 s 总上界，包含 cmd 启动、vcvars、版本探测与 Cargo。等待子进程时使用剩余预算。准备脚本先检查未舍入的墙钟耗时，再以毫秒精度写入收据。probe 和 verify 直接比较记录值与上限。归档的 `14m 14s` 为 854 s，对应的外层记录是 859.891 s。格式 1 库存收据及旧 roots 发布收据交给固定 Git blob 校验过的旧 verifier，外层继续检查本批工作区。

Windows live 核验通过。WSL 执行相同离线检查，Windows 实盘检查记为 not_run。WSL 默认工作区 Git diff 曾在 NTFS 挂载上超出 180 s，后续 WSL 命令显式使用 `--skip-git-status`，工作区由 Windows 完整核验。macOS 实际执行为 not_run，Windows 实盘校验在非 Windows 主机上不适用。

`verify-regressions.py` 在 Windows 和 WSL 上各通过 126 项检查，输出 `status=ok, cases=126, temporary_removed=true`。C80 对照包括同步修改构建头并重算日志摘要的 0.001 s 反例、异常完成行和有效的小数秒格式。C81 保留 `14m 14s` 完成行，验证较慢的外层启动和 2,400 s 边界，并拒绝 2,400.001 s 及短于 Cargo 耗时的记录。C82 的模拟时钟对照接受 2,400.000 s，在 2,400.0004 s 时拒绝并清理运行目录；probe 和 raw 核验也拒绝写入该超限值的临时收据。反例重算索引后再核验，覆盖重复键、候选顺序、字节 off-by-one、稀疏分配量、尾文件顺序、锁位置及故障码、构建与预热命令、请求换位、读量、进程采样、缓存与 EXE mtime、未绑定日志、发布与原始采集模式，以及异常路径清理。两端发布核验均为 `status=ok, cases=4, artifacts_hashed=33, supporting_artifacts_hashed=8`。Windows 旧库存格式 1 和 roots 格式 2 兼容核验均为 `status=ok`。

`check:docs`、`check:usedocs`、`check:layout` 均 exit 0，stdout 为 `通过：未发现 A0 规则问题。`。普通 `git diff --check` 与两平台 `py_compile` 均 exit 0，输出为空，临时 pyc 目录随即清除。逐文件 `git diff --no-index --check` 的通过口径为每份文件 exit 1、stdout/stderr 均为空。 [门禁输出](validation.json)

所有证据均小于 1 MiB、UTF-8/LF，最大文件为 EXE gzip+base64 的 869,407 B。索引拒绝额外、缺失或未绑定文件。 [证据索引](summary.json)

| 文件 | 内容 |
| --- | --- |
| .gitattributes、prepare.py、probe.py、request-id.ts | LF 规则、隔离构建、CLI 采集和请求 ID 绑定 |
| verify.py、verify-regressions.py | 发布 / 原始收据 / 旧格式核验与反例 |
| candidate-windows.json、build-command.txt、windows-core-build.log | 候选清单、构建命令和带绑定头的完整日志 |
| fixed-roots.json、summary.json、cleanup.json、validation.json | 库存、总收据、清理和门禁输出 |
| artifact-exact.exe.gz.b64 | 实际发布 EXE 的完整可还原字节 |
| 四个用例的 *.fixture.json、*.stdout.log、*.stderr.log、*.identity.json、*.run.stdout.log、*.run.stderr.log | 夹具、实际 CLI 输出、身份及 EXE 运行输出 |
| bytes-exact.success.json、bytes-exact-hit.success.json | 实际成功缓存记录 |
| README.md、commands.md | 结果与命令说明 |

## 清理与范围

有效 run `D:/Temp/xiao-r8-win-bytes-23c80001` 的夹具、快照、tar、core、隔离 target、CLI 工作目录、缓存和 scratch 已删除，清理收据逐项记录路径。前次目录 `xiao-r8-win-bytes-c23b7a15` 在有效重建前已由原 prepare 进程清除，缺少成功收据，该次计入失败尝试。本批归档最终构建与实际调用，完整预热保存在 summary。初轮及最终原始 receipt 副本、门禁中转 JSON、回归临时目录均在归档后清除。 [清理收据](cleanup.json)

其余 not_run 为 `-fla`、RSS 硬上界和 deadline / 阻塞 I/O 可抢占性。probe 在非空 receipt、预检目录读取异常及采集异常时均清除隔离 run，已有 receipt 文件保留，summary 仅在全部采集成功且清理后生成。回归同时检查函数入口和 Windows 实际脚本入口的清理行为。为补齐这项保证，初轮采集后重新构建并重跑全部用例，最终归档采用加固后的脚本与实际数据。FIX24 核验允许本证据目录的工作树变更、复审两文件既有的未暂存改动与 `.codex-tmp/`。产品及旧证据逐项由 Git 核对。本次无 commit/push。
