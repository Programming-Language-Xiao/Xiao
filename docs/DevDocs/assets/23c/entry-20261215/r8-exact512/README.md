# 23C-R8-EXACT512 · WSL 链接输入精确 512 MiB

在 WSL Ubuntu 26.04.1 LTS x86_64 上，用真实 Bun 1.4.5 CLI 验证了链接输入图累计读取 **536,870,912 B** 时正常发布，重复构建命中缓存。另用 `-fla` 验证了逻辑长度 **536,870,913 B** 的显式原生输入在元数据检查时被拒绝。生产快照为分支 `codex/23a-ollvm-probe` 的 `9676ecabfdf0133a0c97bb75d04c7fce136f3b15`。 [采集收据](summary.json)

## 实测

| 用例 | exit / code / stage | 墙钟（s） | 进程树 / core RSS 峰值下界（KiB） | 采样数 / core PID |
| --- | --- | ---: | ---: | ---: |
| `baseline-miss` | 0 / null / null，发布，miss | 27.056 | 355,120 / 298,044 | 946 / 569 |
| `baseline-hit` | 0 / null / null，发布，hit | 23.574 | 361,180 / 304,484 | 827 / 671 |
| `exact-512mib` | 0 / null / null，发布，miss | 51.660 | 546,492 / 488,900 | 1,806 / 761 |
| `exact-512mib-hit` | 0 / null / null，发布，hit | 46.642 | 554,268 / 497,272 | 1,636 / 867 |
| `fla-over` | 2 / `X11-CLI-OBF-007` / `identity-resource-budget` | 22.631 | 355,432 / 296,800 | 787 / 950 |

五次 CLI stdout 均为带实际请求 ID 的一行 JSON。精确夹具两次 stderr 各有一条 strace 路径提示，固定 `ld.lld` 解析至同目录的 `lld`，其余三次 stderr 为空。五次构建后执行当时公开的 ELF，均 exit 0、stdout `1\n`、stderr 空。墙钟包含 CLI 发现、预检、混淆、身份计算和发布或拒绝，有 trace 的用例也包含跟踪开销。RSS 来自进程树 `VmRSS` 轮询，每轮扫描后休眠 25 ms，跟踪用例从总值排除 strace 根进程。

| 发布组 | ELF 字节数 | ELF SHA-256 | 嵌入身份 SHA-256 |
| --- | ---: | --- | --- |
| 基线 | 7,689,176 | `b91247a8a7209e4e1872ad1af9e3eeb3dea5c1e746b049a29557f25d87766a95` | `82d813bc2b68c992fd9cdb503a9abe78ad01459dad755f33bc09cfb860474433` |
| 精确允许 | 7,689,592 | `c1f9fb6e8621deda20b4e73d573781763063992ad18124b08b8d50156d1c87b6` | `30ea8d9ee9e3a6aa1f98e3d9b3bb14115558ca1533e28bb9afc22098be737160` |

两组命中均重新发布同字节 ELF，公开文件 mtime 前进，各缓存文件的长度、SHA-256、权限和 mtime 保持一致。精确构建新增独立缓存项，父目录 mtime 推进到精确 miss 时窗内，原基线缓存项保持一致。最后的拒绝保留精确发布的旧 ELF、嵌入身份及两项缓存，整个序列在工作目录和运行 scratch 中均无 `.ll`、`.bc` 或 `.xiao-obf-*` 残留。采集时读取了公开 ELF 与缓存 ELF 的实际字节，比较两者、解析嵌入身份并核对 CLI 和成功缓存记录。基线、精确 ELF 的 gzip + base64 分别为 2,885,201 B 和 2,885,241 B，归档保存身份、成功缓存、文件哈希和完整状态链。 [基线身份](baseline.identity.json) · [基线缓存](baseline.success.json) · [精确身份](exact.identity.json) · [精确缓存](exact.success.json)

## 预算组成及路径级见证

| 图内输入（按展开顺序） | 字节数 | 节点 |
| --- | ---: | ---: |
| `INPUT ( r8-runtime.a r8-padding.o )` 脚本，含末尾 LF | 36 | 1 |
| 固定 Runtime 的逐字节副本 `r8-runtime.a` | 52,644,464 | 1 |
| 稀疏 x86_64 可重定位 ELF `r8-padding.o` | 480,642,764 | 1 |
| rustc 报告的七个原生库 | 3,576,136 | 7 |
| `Scrt1.o`、`crti.o`、`crtbeginS.o`、`crtendS.o`、`crtn.o` | 7,512 | 5 |
| **合计** | **536,870,912** | **15** |

预算以 64 KiB 分块累计实际正返回的 `read` 字节。脚本有 5 个令牌、2 个引用，展开深度为 2 层（根计一层）。夹具先用清单固定的 clang 将 `.note.GNU-stack` 指令编译成 448 B 原生可重定位 ELF，再独占创建文件、写前缀、`truncate`、`fsync` 并设 `0444`。补齐文件前缀 SHA-256 为 `c949137f988d0f4d0c0711cf284918eca8d081aa55c47d059a7b45f2ba09ebcb`。`-fla` 对照用固定 `Scrt1.o` 的 1,656 B 前缀，沿用 [r8-inputs](../r8-inputs/README.md) 的显式 Runtime 输入形态。两个稀疏对象均实际分配 4,096 B，`SEEK_DATA=0`、首个 `SEEK_HOLE=4096`、其后再次 `SEEK_DATA` 返回 `ENXIO`，采前后状态及全文件 SHA-256 一致。 [脚本原件](fixture-script.ld) · [精确 ELF 前缀](padding-prefix.o.b64) · [拒绝对照前缀](native-prefix.o.b64)

精确 miss 和 hit 各有两轮路径级读取。每轮先扫描 9 项库存，实际读 536,863,364 B（8,208 次 `read`，含 EOF），然后按图的 15 项顺序实际读 536,870,912 B（8,220 次 `read`，含 EOF）。每次读取前核对跟随 `statx` 和打开后的描述符 `statx`，再关联 `openat`、读尺寸、返回值、EOF 和 `close`。两轮图的最后一个对象 `crtn.o` 都按剩余额度请求并返回 760 B，随后额外请求 1 B，返回 0。两轮间后端工具链指纹另读取了一次 36 B Runtime 脚本，计入相应 trace 交易记录。库存、后端指纹和固定链接器访问均位于 `Budget::link_inputs` 计数之外。

精确 miss 的固定链接器在两轮之间实际执行，对 480,642,764 B 的补齐对象做只读 `mmap`；精确 hit 的 trace 没有固定链接器执行。miss / hit 分别有 33,691 / 33,589 个系统调用事件，hit 原始文件另有一行终止跟踪的 detached 标记。两次 trace 都有 CLI 工具链探测期间对启动对象的访问，miss 还包含 clang `-###` 的路径检查。 `-fla` 对照有 16 个事件，core 的跟随 `statx` 返回 `stx_size=536870913`，该夹具无 `openat`、`read`、`mmap` 等数据访问。 [精确 miss trace](exact-512mib.trace.gz.b64) · [精确 hit trace](exact-512mib-hit.trace.gz.b64) · [拒绝 trace](fla-over.trace.gz.b64)

## 隔离、核验与清理

Rust canonical-LF Git 归档 11,223,040 B、894 个文件，SHA-256 `baf85284f7a02e428deabff9f85284e1a925f40737a3cb3178bb0f90b01b80e3`。候选清单只将 `link_directories` 替换为运行目录内的私有根。真实 CLI 从同一 HEAD 的另一份 LF Git 归档执行，复制了 Bun lock 指定的 5 个已有依赖树隔离运行。Cargo 用 `--locked --offline -j 2`、dev opt-level 1、独立 target，exit 0，耗时 302.793 s。x86_64 core 为 97,460,912 B，SHA-256 `e66fe2385065f35571c9c9b24e66b3f3fd825f043819dd0d774c075bc15040c3`，候选清单在其中恰好嵌入一次。运行前后复算 14 个清单文件、Bun、Runtime、5 个启动及终止对象和 7 个原生副本的摘要。strace 暂存记录各文件哈希及版本，预热记录 LLVM 23.1.7、Bun 1.4.5、strace 6.19、rustc 1.96.0 以及 clang 编译链接和 rustc 原生库发现。 [候选清单](candidate-linux.json) · [Cargo 日志](cargo.log) · [归档与预热记录](summary.json)

核验复用固定 HEAD 中 `r8-inputs` 的候选、物料、ELF、采样和 trace 基础方法。原始采集与发布格式都有精确文件清单，逐件核对哈希，支持文件和文档绑定可信检出。发布格式还校验来源捕获摘要、文档门禁、`py_compile` 和普通及逐新增文件的 diff 检查。WSL live 复核 21 个固定物料、7 个原生来源、5 个 CLI 依赖树与固定链接器别名。原始采集及发布核验均通过，回归在 Windows 和 WSL 分别通过 95 项、102 项。整个归档为 UTF-8/LF，合计小于 1 MiB。 [门禁输出](validation.json) · [核验及复现命令](commands.md)

重新采集从 `4de1806b` 将 44 个 Git 原件导入 `9676ecab` 的同名分支独立检出，再覆盖当前可信工作树的 44 份文件。暂存五棵 CLI 依赖树和 strace 后，从隔离检出运行修订版核验器。快照按身份键限定缓存目录与普通文件，各缓存项及其文件的 mtime 须落在创建该项的 miss 时窗内。命名空间 mtime 须落在最近一次创建缓存项的 miss 时窗内，新增精确项时须严格前进。回归覆盖导入后的修订版 raw 核验、缓存节点类型及 mtime 边界，也继续检查两种固定链接器路径及采样 PID、候选 core 的 `statx` 长度、rustc 版本、图读取的元数据时序与权限、相同 ELF 摘要的压缩长度。 [固定检出与证据导入](commands.md#固定检出与证据导入)

隔离运行目录 `/root/xiao-r8-exact512-0e512b81` 的源码、CLI 快照、隔离 target、私有根、稀疏夹具、EXE、缓存和 trace 暂存均已删除。首次解包时在 WSL 根目录生成的 `/packages` 与 `/strace` 已迁入本批临时目录，随外部原始收据在核验与归档完成后清除。 [运行目录清理收据](cleanup.json)

## 未覆盖项

- 4096 节点、32 层和 16,384 令牌的精确允许侧记为 `not_run`。本批补齐了 `-fla` 的字节拒绝对照。
- Windows/macOS 实际 CLI 和 RSS 硬上界记为 `not_run`。采样 RSS 仅提供峰值下界。
- `-sub` 的 >512 MiB 拒绝证据沿用 [r8-inputs](../r8-inputs/README.md)，其实际 CLI 结果已覆盖独立原生输入和脚本引用形态。

## 文件清单

- `framework.py`、`prepare.py`、`probe.py`、`request-id.ts`、`verify.py`、`verify-regressions.py`。
- `summary.json`、`validation.json`、`cleanup.json`、`candidate-linux.json`、`cargo.log`。
- `fixture-script.ld`、`padding-prefix.o.b64`、`native-prefix.o.b64`。
- `baseline.identity.json`、`baseline.success.json`、`exact.identity.json`、`exact.success.json`。五个用例各有 CLI 与产物的 stdout/stderr 日志，带跟踪的三个用例各有一份 `*.trace.gz.b64`。
- `README.md`、`commands.md`、`.gitattributes`。
