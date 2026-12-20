# 23C-R8-WIN-ROOTS：Windows x64 搜索根数边界的 Bun CLI 证据

在 `codex/23a-ollvm-probe` 的 `b844d8e0f9b5cd6e4601e0c20acc0813c02d4519` 上，Windows 11 x64（`10.0.26300`）用 Bun 1.4.5 和 Python 3.12.10 完成了 64 根允许、缓存命中以及 65 根拒绝。前一批 [Windows 库存证据](../r8-win-inventory/README.md) 提供固定物料和工具链基线，[WSL 允许侧证据](../r8-admit/README.md) 提供搜索根数及查找次数的对照。本批与 Windows 库存证据的 `23fb94a5` 在 `core/rust`、`stdlib`、`.cargo/config.toml`、Bun CLI、包配置和输入源码上 Git tree 一致。

## 隔离候选

从固定 HEAD 归档 `.cargo/config.toml`、`core/rust` 和 `stdlib`，canonical LF tar 的 SHA-256 为 `6faf17b4a902081b084fded5734a78496a5d501ea39ec88d5ead02f6e3c83f1f`。每次构建前逐一比对快照中的 894 个文件。两份候选清单只在 `link_directories` 末尾追加根，保留 4 个固定根原顺序。64 根候选追加 `fixtures/roots-64/00` 至 `59`，65 根候选追加 `fixtures/roots-65/00` 至 `60`。探针在每次 CLI 前后枚举对应的真实空目录。

两次 Cargo 构建在 D: 盘上的同一份快照和隔离 target 中串行运行，第二次增量重编。环境为 `vcvars64.bat`、MSVC `14.52.37025`、Windows SDK `10.0.28000.0`、LLVM `23.1.7` 和 rustc `1.96.0`。每份 core 均为 PE32+ x86_64、23,030,784 字节，保存到各自路径并检查其中嵌入的清单字节。探针采样记录每次实际运行的 core 完整路径。

| 根数 | Cargo exit / 耗时 | core SHA-256 | 清单 / 构建日志 |
| --- | --- | --- | --- |
| 64 | 0 / 702.812 s | `5a1628fb342c89f0d19c4b4337ab2293fbc4fc05b988cbae1ba4ec12485c8740` | [清单](candidate-windows-64.json) · [日志](windows-core-64-build.log) |
| 65 | 0 / 95.610 s | `c93a0efc75719ba0b2bbe2b2ae74e787781bc0374fbdd3679e6e75865b037ea0` | [清单](candidate-windows-65.json) · [日志](windows-core-65-build.log) |

固定根仍为 MSVC x64、UCRT x64、Windows SDK UM x64 和 LLVM clang runtime。实测 668 个节点，含 665 个文件与 3 个目录，共 955,074,140 字节，最大深度为 1。允许侧身份的前 4 项逐项等于历史固定根身份，其余 60 项均为 `{"files":[]}`。固定根库存、95 项固定物料和 Runtime 在探针前后复核一致。 [库存清单](fixed-roots.json) · [总收据](summary.json)

## Bun CLI 实测

三个用例在同一隔离工作目录运行 `bun cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`。探针预加载脚本在实际发请求时绑定用例 ID，并通过 `XIAO_CORE_PATH` 选定对应候选。所有 CLI stderr 为空，三次运行 `sub-iterator` 均 exit 0，stdout 为 `1\n`（`310a`），stderr 为空。

| 用例 | CLI exit | 结果 | 耗时 | 进程树工作集采样峰值 |
| --- | ---: | --- | ---: | ---: |
| [`roots-64`](roots-64.stdout.log) | 0 | 发布成功，cache miss | 43.391 s | 213,780 KiB |
| [`roots-64-hit`](roots-64-hit.stdout.log) | 0 | 发布成功，cache hit | 26.579 s | 213,636 KiB |
| [`roots-65`](roots-65.stdout.log) | 2 | `X11-CLI-OBF-007` / `identity-resource-budget` | 31.187 s | 211,640 KiB |

- 三次观察到的嵌入身份 SHA-256 均为 `dbb374c2be31daed8464315964e55fb9730d5bccaee669867314f0a8b0ac4113`，EXE SHA-256 均为 `48d6eedd7630f11f7caeb5d039d035b267fd4d98ac2ac3f291fa43d90d5e7923`。归档保留 64 根发布 EXE 的 gzip+base64 文本，解包后可重算 PE、哈希与嵌入身份。 [EXE 字节](artifact-64.exe.gz.b64) · [嵌入身份](roots-64.identity.json)
- hit 重新发布了同字节的 EXE，输出文件 mtime 严格晚于 miss。两份缓存文件 `artifact` 和 `success.json` 的 SHA-256、长度和 mtime 保持一致。`artifact` 与 EXE 字节一致，`success.json` 的 SHA-256 为 `778c2ec616c8097658176df84e11197aac390b0384091e6eb762f548fca68783`。 [miss 缓存](roots-64.success.json) · [hit 缓存](roots-64-hit.success.json)
- 65 根拒绝前后保留了 hit 发布的 EXE 及其 mtime、嵌入身份、缓存目录和缓存文件的长度、哈希及 mtime。拒绝后的旧 EXE 仍输出 `1\n`。工作目录和 scratch 在每次调用前后均无 `.ll`、`.bc` 或 `.xiao-obf-*` 残留。 [拒绝后的嵌入身份](roots-65.identity.json) · [旧 EXE 运行结果](roots-65.run.stdout.log)
- 固定 HEAD 的 `tools::link_identity` 先调用 `directory_identity`。`SearchRoots::new` 在 `directories.len() > 64` 时直接返回该错误，此处早于对任一搜索根的 `require_immutable`、`canonicalize` 和后续 `collect_directory`，因此该代码路径未进入夹具根访问或固定根库存哈希。31.187 秒是整条 CLI 的墙钟时间，包含工具链预检。进程 I/O 计数没有路径归属，逐路径 Windows 内核跟踪记为 `not_run`。

## 核验、文件与清理

- [复现命令](commands.md) 和 [核验门禁](validation.json) 记录 `bun run check:docs`、`check:usedocs`、`check:layout`（均退出 0，输出 `通过：未发现 A0 规则问题。`）、`git diff --check`、新文件空白检查及 `py_compile`（均通过，输出为空）。
- `verify.py` 在 Windows 复核归档、候选清单字节、EXE、身份、缓存和 CLI 日志，并实盘重算 665 个固定根文件、95 项固定物料及 Runtime。WSL 复核相同的离线项，Windows 实盘检查记为 `not_run`。`verify-regressions.py` 核验有效副本，并拒绝重新计算收据索引后的重复键、候选换位、请求换位、错误阶段、缓存篡改、未索引日志及清理状态改写等反例。Windows 上用同一入口核验上一批库存格式 1，旧收据及其历史日志由原核验器按既有规则检查。
- FIX21 的发布核验将 README、命令说明和脚本与可信检出逐字节比对，将两份候选 core 的摘要与大小、完整 Cargo 日志、进程采样和预热记录绑定 `d10240ba`。Cargo 编译路径须位于记录的快照内，成功结束行之后须有唯一的 `cargo_exit 0`。核验同时检查 hit 的 EXE mtime 增加、拒绝前后状态一致、树工作集峰值不超过各进程峰值之和，以及 rustc 两次调用使用同一程序和预期参数、探测标记。
- FIX22 根据核验模式与文件集合区分发布归档和原始采集收据。发布模式继续核对 `d10240ba`，`--raw-capture` 按本次采集的记录、身份和可信检出脚本核验，支持复用已清理的运行目录。C73 对照在同一路径的副本中将 rustc 预热耗时从 0.203 s 改为 0.303 s。原始采集格式通过，发布归档拒绝该改动。
- 脚本为 [prepare.py](prepare.py)、[probe.py](probe.py)、[verify.py](verify.py)、[verify-regressions.py](verify-regressions.py) 和 [request-id.ts](request-id.ts)。构建脚本记录为 [64 根](build-command-64.txt) 和 [65 根](build-command-65.txt)。每个用例保留 `*.fixture.json`、CLI 与 EXE 的 stdout/stderr、`*.identity.json`，两条成功用例各有 `*.success.json`。新收据使用格式 2，证据索引拒绝额外或缺失文件。最大文件为 869,412 字节，所有证据文件均小于 1 MiB，采用 LF。
- [清理收据](cleanup.json) 及 Windows 实盘核验确认 D: 盘运行目录、夹具、快照与 tar、两份候选 core、隔离 target、CLI 工作目录和缓存已删除。仓库状态仅显示新增证据目录与既有 `.codex-tmp/`。本次无 commit/push，产品与旧证据保持原样。

`not_run` 项包括逐路径 Windows 文件 I/O 跟踪、`-fla`、64 根下叠加条目/深度上限、Windows 查找次数上限、RSS 硬上界和阻塞 I/O 可抢占性。工作集峰值来自进程树轮询，为采样下界。每轮扫描后休眠 25 ms，按各用例耗时除以样本数，平均约为 59.07–61.46 ms。
