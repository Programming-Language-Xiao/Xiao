# 23C-R8-INPUTS 独立脚本引用与原生输入 512MiB 上限

分支 `codex/23a-ollvm-probe`，HEAD `9701d688802c2293c3d50499ade447acda4eb783`，WSL Ubuntu 26.04.1 LTS（内核 `6.18.58.1-microsoft-standard-WSL2`）。本批用隔离候选 core 与真实 Bun 1.4.5 CLI 覆盖：单个原生输入超过 512MiB 时的元数据长度拒绝，以及 GNU 链接脚本 `INPUT (...)` 引用的 >512MiB 输入在脚本展开阶段的长度拒绝。执行 `bun --preload request-id.ts cli/ts/src/main.ts build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json`。未修改产品代码、限额、仓库清单、冻结契约或旧证据；未 commit/push。

## 快照、候选与固定输入

从 HEAD 提取 canonical-LF `git archive`（`.cargo/config.toml`、`core/rust`、`stdlib`）：11,223,040 B、894 个文件，归档 SHA-256 `527bddee72387353e824363bb0487a936dca3e9d87c188663671f1af5a66d5b0`。固定清单 LF 版本 SHA-256 `e0ae1dc108f4e10e2137483dbb40962c8cd1fab182ac784c5df37b8dbe57a10f`。候选仅在快照副本顶层 `link_directories` 中把原两根替换为私有根 `/root/xiao-r8-inputs-23c00001/link-root`（其余字段不变）；候选清单 SHA-256 `1b6c9ac3cd225dfea8e33a9c08b5fc56e822d7fe7eddc449d47ec77679dd8180`。[候选清单](candidate-linux.json)

私有根只含 7 个从 `/usr/lib/x86_64-linux-gnu` 复制并逐项校验 SHA-256 的固定原生文件：`libc.so`（`libc.so.6`）、`libdl.a`、`libgcc_s.so`（`libgcc_s.so.1`）、`libm.so`（`libm.so.6`）、`libpthread.a`、`librt.a`、`libutil.a`，合计 3,576,136 B。`Scrt1.o`、`crti.o`、`crtbeginS.o`、`crtendS.o`、`crtn.o` 仍由固定清单的显式路径绑定；B8 fixture Runtime `/root/23c2b-fixture-linux/libxiao_runtime.a` SHA-256 `1ea926fa7d80e8a469b5b6f38f41a02f3f6545c04df85ce5682d114498cbabc9`，源 `sub-iterator.xiao` SHA-256 `b8fa3bb30e95a430781c20d10426c452094b3e2c3dc5910ce4633d3bfbd713e8`。固定物料 21 项（14 项清单文件 + Bun、Runtime、Scrt1 与四个启动/终止对象）在运行前后复算。WSL live 核验重新哈希 21 项固定物料与 7 个原生来源文件。

隔离构建使用 run 内 `CARGO_TARGET_DIR=<run>/target`（`target_mode=isolated`、`reused_target=false`），`-j 2`、`CARGO_PROFILE_DEV_OPT_LEVEL=1`、`--locked --offline`；Cargo exit 0，原始耗时 309.327762349 s（完成行 `5m 09s`，Cargo 调用独立上限 2,400 s），cargo `1.96.0 (30a34c682 2026-05-25)`、rustc `1.96.0 (ac68faa20 2026-05-25)`。候选 core 为 x86_64 ELF，97,461,928 B，SHA-256 `29841038e774243b515b53bea0294abeea2b8d935a29a63023fc3c50a3650f50`，嵌入候选清单恰好一次。[Cargo 日志](cargo.log)

预热记录完整命令、cwd、stdout/stderr 与耗时：Bun `1.4.5`、clang `23.1.7`、llvm-as/llc/opt `23.1.7`、ld.lld `23.1.7`、rustc `1.96.0`、strace `6.19`、clang 编译/链接探针与 `rustc --crate-type=staticlib --print=native-static-libs`（`-lgcc_s -lutil -lrt -lpthread -lm -ldl -lc`）。strace 6.19 与 libunwind8 由 Ubuntu `.deb` 解包后复制到 `<run>/scratch/strace/usr`（9 个文件，记录来源与 SHA-256），探针与核验均绑定该版本输出。

## 夹具与读取顺序

- `standalone-over`：`cli/standalone-over.o`，逻辑长度 536,870,913 B（512MiB+1），`st_blocks * 512` 实际分配 4,096 B（首块写入 `Scrt1.o` 前 1,656 B，SHA-256 `75c40260f996747732aeaac415985947403f7992916bc5d35465e1f9e6c93082`；`SEEK_DATA=0`、`SEEK_HOLE=4096` 且其后 `SEEK_DATA` 返回 `ENXIO`）。经 `XIAO_RUNTIME_LIBRARY` 作为独立显式原生输入绑定，位于清单搜索根之外；搜索根库存始终为 7 文件 3,576,136 B。
- `script-over`：`cli/referenced-input.a` 为 25 B GNU 链接脚本 `INPUT ( r8-leaf-over.o )\n`（SHA-256 `074d40c6560db658283fe28dc7dbe8c0c568b64b910829f86ef6728031675726`，4 个令牌、1 个引用，远低于 16,384 令牌/4,096 引用/1MiB 文本限额，节点数 2，远低于 4,096），置于工作目录并经 `XIAO_RUNTIME_LIBRARY` 绑定。`link-root/r8-leaf-over.o` 为逻辑 536,870,913 B、实际分配 4,096 B 的稀疏文件（同一前缀）。搜索根逻辑总长 3,576,136 + 536,870,913 = 540,447,049 B，低于 2 GiB 库存上限。

稀疏夹具均以 `open("xb")` 写入前缀、`truncate(512MiB+1)`、`fsync`、`chmod 0444` 创建，运行前后核对逻辑长度、分配量、权限、mtime、前缀 SHA-256、`SEEK_DATA`/`SEEK_HOLE` 与尾部无后续数据（`ENXIO`）。

源码顺序为：`link_identity` 先执行 `directory_identity` 清点搜索根（`collect_directory` 排序后逐文件以 64KiB 块流式哈希），再新建 512MiB `Budget::link_inputs` 展开 Runtime 脚本图。因此：

- **standalone-over**：搜索根清点后，graph 阶段在 `hash_file` 的 `std::fs::metadata` 读到 `st_size=536,870,913`，先触发 `metadata.len() > max_bytes - bytes`（512MiB 额度），在 `File::open` 之前返回 `X11-CLI-OBF-007` / `identity-resource-budget`。路径过滤 trace 中该夹具无任何 `open/openat`、`read/pread`、`mmap/sendfile` 等读写调用，只有 `statx/readlink` 等元数据探测；core `execve` 之后的 `statx` 明确读到 536,870,913。
- **script-over**：搜索根清点阶段先以 8,194 次 `read`（8,192×65,536 B + 1 B + 1 次 EOF 探针 0）完整读取该 512MiB+1 叶子文件并哈希；随后 graph 阶段读取 25 B 脚本并解析出 1 个引用，调用 `resolve_filename` 与 `visit` 后再次对叶子做元数据检查（`statx` 返回 `st_size=536,870,913`），在第二次 `File::open` 之前拒绝，stage 仍为累计字节 `identity-resource-budget`。与 r8-cli-quota 累计重复小叶子用例的区别：本用例只引用一次 >512MiB 单文件，拒绝来自单文件长度相对剩余额度的元数据检查，而非累计多引用求和；且库存阶段已先读同一文件（库存预算 2GiB 允许），脚本展开阶段不得再次打开或读取。

## Bun CLI 实测

| 用例 | exit / code / stage | 墙钟耗时 | 进程树 RSS 峰值下界 | core RSS 峰值下界 | 采样数 / core PID |
| --- | --- | ---: | ---: | ---: | ---: |
| baseline-miss | 0 / null / null，发布，cache miss | 27.804 s | 357,900 KiB | 299,204 KiB | 969 / 1033 |
| baseline-hit | 0 / null / null，发布，cache hit | 24.867 s | 364,372 KiB | 305,696 KiB | 867 / 1146 |
| standalone-over | 2 / `X11-CLI-OBF-007` / `identity-resource-budget` | 23.565 s | 355,328 KiB | 297,512 KiB | 821 / 1233 |
| script-over | 2 / `X11-CLI-OBF-007` / `identity-resource-budget` | 27.282 s | 355,876 KiB | 297,596 KiB | 953 / 1309 |

四次 stderr 为空，CLI stdout 均为绑定本次预加载 request ID 的一行 JSON；结果与错误对象逐字段核验。基线 EXE 为 7,689,176 B，SHA-256 `cdbd6d8e2d03d77de9045ab140c3d52f9b4c37ac12daf1431b7070bea87ea14c`，嵌入身份 SHA-256 `4ebe5454e3c73b37138cae9d6dc7b01abd22226f698c7d44bb4a906f0aac3d0d`（[身份](baseline.identity.json)、[成功缓存记录](baseline.success.json)）；完整 EXE 压缩+base64 约 2.9MiB，超过本批单文件 1MiB 上限，因此不归档大 EXE 字节，只归档身份、成功缓存记录、SHA-256/长度与状态链，并由探针在采集时读取实际 EXE 字节核验嵌入身份与真实发布。缓存命中重新发布同一 EXE（mtime 由 `1797784471992879538` 增至 `1797784497260524723`），缓存目录两文件内容、大小与 mtime 不变。两次拒绝前后旧 EXE、身份、缓存目录与文件哈希/mtime 完全一致；四次运行旧 EXE 均 exit 0、stdout `1\n`、stderr 空。工作目录与 scratch 均无 `.ll`/`.bc`/`.xiao-obf-*` 残留。

## 路径级见证与采样口径

- trace 使用固定 strace 6.19：`-ff -qq -ttt -T -s 0 -y -e trace=... -e signal=none -P <core> -P <fixture>... -o <run>/scratch/<case>.trace`。`verify.py` 解码 gzip+base64，要求规范化重编码逐字节一致、无未重组 `<unfinished`/`resumed>` 行，并允许 strace 在进程分离时写出的精确 `??? ( <detached ...>` 标记行（standalone trace 17 行 = 16 个系统调用事件 + 1 个 detached 标记；script trace 8,233 个事件）。候选 `execve` 绑定采样中的 core PID，夹具调用绑定该 core 的线程集合与用例时窗。核验按每线程原始行序及微秒完成时刻检查相邻调用。拒绝见证必须为成功的跟随 `statx`，从返回结构的顶层核对 TYPE/SIZE 有效掩码、普通文件类型与精确长度。`detached` 标记结束对应 TID 的记录，该 TID 后续出现的行会被拒绝。`script-over` 还逐条绑定打开、fd 元数据、读取、EOF 与关闭，要求叶子关闭后才打开脚本，脚本关闭后再次检查叶子长度。
- 采样每轮扫描 `/proc` 中 CLI 进程树（按 PPid 关系并并入 image 精确等于候选 core 的进程，避免线程派生后挂接丢失）后休眠 25 ms；RSS 为 `/proc/<pid>/status` 的 `VmRSS` 之和，只给出峰值**下界**：会漏掉采样间隙尖峰、短命子进程、非驻留页与内核缓存。基线含 Bun 根进程；带 trace 的拒绝用例排除 strace 根进程（其开销计入墙钟）。耗时包含 CLI 发现/预检、优化、身份计算直至成功或失败点；带 trace 用例含 strace 开销。四次运行首末采样、样本数上限（`elapsed_ns // 25ms + 2`）、树峰值介于最大单进程峰值和各 PID 的最大峰值之和之间。同一 PID 切换程序前后的记录共享一个峰值上界，样本数合计不超过总轮数。core 进程唯一，线程列表和 Bun 进程均被核验。

## 核验、反例与模式

`verify.py` 离线读取收据内全部扁平 UTF-8/LF 文件（每个严格小于 1MiB），禁止符号链接、嵌套文件、额外未绑定文件；重建 canonical archive 并逐字节核对候选清单、私有根、固定物料、strace 证据、预热命令、完整嵌入身份（配置、IR 摘要、工具身份、搜索库存、Runtime/native/前后输入、组件）、成功缓存、逐用例请求/环境/argv/响应/快照/保护状态、夹具元数据、trace 内容与语义、清理收据、状态链。发布模式额外核对 `validation.json` 与可信捕获摘要 `CAPTURE_SHA256`；`--raw-capture` 校验采集时原始格式（4 份采集支持脚本 + 24 个采集产物 + summary），两种模式互斥。README、commands、核验与采集脚本与可信检出逐字节比对。归档采集摘要使用 `b82b3075` 的采集脚本摘要；当前脚本摘要单独核对。raw 按实际检出路径核对 CLI 绑定，并检查采后 core、ELF 最小尺寸及已知摘要对应长度、暂存 strace 文件与完整版本输出。入口拒绝 `python -O`。WSL 默认 live 重新哈希固定物料与原生来源并确认隔离 run 目录已移除；Windows/离线模式报告 live 为 not_run。

`verify-regressions.py` 在 Windows 与 WSL 对收据副本执行正反例：正例发布/原始模式与同路径新鲜原始测量；反例覆盖重复键、HEAD/branch/平台、索引与未绑定文件、CRLF/1MiB/UTF-8/LF、候选清单、归档与 Cargo 日志/完成时间/源路径/工具链、strace 暂存与别名、固定物料、源绑定与顺序、预热命令与环境、身份全字段、成功缓存、逐用例响应/环境/RSS/快照/保护、夹具元数据与库存、trace 规范化与读写顺序（注入 standalone 打开/读取、脚本阶段二次打开/晚读/字节 off-by-one/长度见证缺失等）、清理、validation 门禁、可信支持文件绑定与捕获摘要。WSL 另测 `probe.run_probe` 非空收据/注入采集失败清理与 `prepare.clean_run`。两端均通过：Windows 295 项，WSL 300 项（含 5 项 WSL 清理与实盘对照），输出 `status=ok, temporary_removed=true`。

`check:docs`、`check:usedocs`、`check:layout` 均 exit 0（`通过：未发现 A0 规则问题。`）；普通 `git diff --check` 与两平台 `py_compile`（临时 cfile 放 D 盘后清除）均 exit 0；逐文件 `git diff --no-index --check` 均为 exit 1 且输出为空。门禁输出见 [validation.json](validation.json)。所有证据 <1MiB、UTF-8/LF。

## 清理与 not_run

有效 run `/root/xiao-r8-inputs-23c00001` 的快照、source.tar、隔离 target、候选 core、链接搜索根、CLI 工作目录、夹具、缓存、strace 暂存与日志已删除，[cleanup.json](cleanup.json) 记录 16 项路径与空 leftovers。WSL 临时备份、strace 解包目录与 .deb、原始 receipt 副本、回归临时目录、pyc 缓存、Codex 中断遗留的空白 `/root/xiao-r8-rustc-lib-probe.*` 目录均在归档与核验后清理；`.codex-tmp/` 未删除。清理和实盘核验只检查本收据对应的 run 和绑定子路径，可与其他活跃采集并行。未 commit/push。

not_run：512MiB 恰好允许侧（`exact_512_mib`；预算还包含 Runtime、原生静态库与启动对象，精确 512MiB 单输入成功需改变产品/清单布局，可选用例未构造）、`-fla`（只跑 `-sub`）、Windows/macOS 实际 CLI（本批为 WSL x86_64）、RSS 硬上界（轮询只是下界）。此外未把 7,689,176 B 的 ELF 全文纳入归档（压缩+base64 超出 1MiB，已记录身份、成功缓存与 SHA-256，并由采集时真实读取核验）。

## 文件清单

`prepare.py`（隔离快照、strace 暂存、构建与清理）、`probe.py`（预热、真实 CLI、trace/RSS/状态链、原始收据）、`request-id.ts`（build 请求 ID 绑定）、`verify.py`（发布/原始核验与 live 检查）、`verify-regressions.py`（正反例与入口清理）；`summary.json`、`cleanup.json`、`validation.json`、`candidate-linux.json`、`cargo.log`、`native-prefix.o.b64`、`baseline.identity.json`、`baseline.success.json`、四个用例的 `*.stdout.log`/`*.stderr.log`/`*.run.*.log` 与两份 `*.trace.gz.b64`；`README.md`、`commands.md`、`.gitattributes`。复现检出使用 `/root/r8-inputs-repro-*`，避开旧版核验器扫描的 run 名。复现见 [commands.md](commands.md)。
