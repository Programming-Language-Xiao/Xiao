# 23C-R8-EXACT-GRAPH · 链接脚本图精确允许侧

WSL Ubuntu 26.04.1 LTS x86_64（内核 `6.18.58.1-microsoft-standard-WSL2`）、Bun 1.4.5、rustc 1.96.0、strace 6.19；生产快照 `52202d46c539f40b5ffe29350906fa6437048b2c`。真实 CLI 验证 4,096 节点、32 层、16,384 令牌成功发布且缓存命中，4,097 节点、33 层、16,385 令牌均被拒绝。 [采集收据](summary.json) · [核验及复现命令](commands.md) · [门禁](validation.json)

## 实测

| 用例 | exit / code / stage | 墙钟 s | 树 / core RSS KiB（下界） | 夹具 | 节点 / 深度 / 令牌 |
| --- | --- | ---: | ---: | ---: | --- |
| `baseline-miss` | 0 / null / null，发布 miss | 27.902 | 349,552 / 297,960 | 0 | 13 / 1 / 0 |
| `baseline-hit` | 0 / null / null，发布 hit | 24.765 | 356,100 / 304,752 | 0 | 13 / 1 / 0 |
| `exact-4096-nodes` | 0 / null / null，发布 miss | 114.421 | 360,468 / 308,876 | 3 | **4096 / 2 / 4086** |
| `exact-4096-nodes-hit` | 0 / null / null，hit | 25.290 | 371,456 / 320,212 | 3 | 4096 / 2 / 4086 |
| `exact-32-depth` | 0 / null / null，发布 miss | 37.837 | 349,344 / 298,004 | 33 | **45 / 32 / 125** |
| `exact-32-depth-hit` | 0 / null / null，hit | 33.078 | 356,348 / 304,992 | 33 | 45 / 32 / 125 |
| `exact-16384-tokens` | 0 / null / null，发布 miss | 113.138 | 360,716 / 309,272 | 3 | **4094 / 2 / 16384** |
| `exact-16384-tokens-hit` | 0 / null / null，hit | 25.357 | 371,732 / 320,164 | 3 | 4094 / 2 / 16384 |
| `over-nodes-4097` | 2 / `X11-CLI-OBF-007` / `identity-resource-budget` | 57.883 | 349,424 / 296,468 | 3 | 尝试 4097（R=4084） |
| `over-depth-33` | 2 / `X11-CLI-OBF-003` / `link-script-depth` | 24.576 | 348,528 / 296,028 | 34 | 32 脚本层 + 第 33 层尝试 |
| `over-tokens-16385` | 2 / `X11-CLI-OBF-007` / `link-script-token-budget` | 23.594 | 348,808 / 296,312 | 3 | 16,385 令牌（R=4082） |

stdout 为绑定实际请求 ID 的单行 JSON；每例后执行既有/新 ELF 均 exit 0、stdout `1\n`、stderr 空。RSS 为 25 ms 休眠轮询的 `VmRSS` 树下界；三条 4 千级 trace 含 strace 开销。节点按源码 `13+R`（根+引用边+7 原生+5 启动）；节点用例 R=4,083（运行时副本+4,082 叶子），令牌 `3+R=4,086`。深度按 root=1：根、`d1..d30`、叶子为第 1..32 层（源码深度 0..31）；第 32 层再引用前触发 `depth+1>=32`。令牌脚本 `INPUT ( AS_NEEDED ( )×4100 r8-runtime.a g-leaf.o×4080 )`：`3+R+3G=16,384`，文本 94,143 B<1 MiB，引用 4,081，节点 4,094，图字节约 58.15 MB<512 MiB；节点/深度图约 58.09/56.23 MB。每轮查找为脚本引用数加 39（Runtime 脚本祖先 4、原生库 11、启动对象祖先 24），节点/深度/令牌分别为 **4,122 / 71 / 4,120**。夹具 3/33/34 个文件均 `0444`；叶子为固定 clang 编译的 448 B 可重定位 ELF（`c949137f…09ebcb`），运行时副本为固定 52,644,464 B Runtime。节点 +1 在最后启动对象绑定前拒绝，深度 +1 在第 33 层解析前拒绝，令牌 +1 在令牌化后、解析引用前拒绝。

## 发布、身份与路径见证

| 组 | ELF B | ELF SHA-256 | 身份 SHA-256 | gzip+base64 B |
| --- | ---: | --- | --- | ---: |
| 基线 | 7,689,176 | `107a7ee4…c8e90` | `d409289e…9aa5d` | 2,885,209 |
| 4,096 节点 | 8,138,488 | `648f175e…9a6db` | `70efbfa8…b3124` | 2,889,985 |
| 32 层 | 7,695,576 | `630a92ac…a680a9` | `16cadb21…6ecb` | 2,888,041 |
| 16,384 令牌 | 8,138,280 | `9a0d50d6…97bb1` | `3a3d8729…07c9` | 2,890,213 |

命中重新发布同字节 ELF、mtime 前进且缓存不变；三次精确 miss 各新增缓存项，命名空间 mtime 落在创建项 miss 时窗内且相对前项严格前进。采集时真实读取公开与缓存 ELF，比较字节、解析嵌入身份并核对成功缓存；离线核验重建完整身份树（4,083/4,081 边、31 个深度脚本文档）并比对身份/成功记录。节点与令牌明文身份 456,029/455,809 B（<1 MiB），归档为规范 gzip+base64，单文件 3,145–6,121 B，整个归档 UTF-8/LF 合计 <1 MiB。只读 `execve,read` trace 逐条核对 core 读取账本（含 core/运行时指纹、64 KiB 分块库存与图读取、链接器摘要读和 `ld.lld` execve）；命中无链接器。为 <1 MiB，两例大图 hit 未录 trace（`not_run`），仍核验缓存/ELF 状态链。三次拒绝保留旧 EXE、身份与缓存，无 `.ll`/`.bc`/`.xiao-obf-*` 残留。 [节点身份](nodes.identity.json.gz.b64) · [深度身份](depth.identity.json.gz.b64) · [令牌身份](tokens.identity.json.gz.b64) · [夹具脚本](fixture-scripts.json.gz.b64)

## 隔离、核验、门禁与清理

Canonical-LF Git 归档 11,223,040 B/894 文件（`0b0b56e7…313bc`）；候选清单仅改 `link_directories`。Cargo `--locked --offline -j 2`、dev opt-level 1、独立 target，exit 0，307.346 s；core 97,462,120 B（`f50f2d1c…b2f8b`），候选清单恰嵌入一次。发布核验适用于 `9e13b697` 及生产输入等价的检出，重新采集仍从 `52202d46` 开始。Windows/WSL 的发布与原始收据核验通过，回归分别通过 118/124 项。WSL 导入回归复核 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树和链接器别名。`check:docs`/`usedocs`/`layout`、`git diff --check` 与两平台 `py_compile` 均通过。运行目录 `/root/xiao-r8-exact-graph-9f4b2c7d` 已删除，清理收据记录 47 个路径不存在；外部 strace 源、会话收据及失败尝试自动清理目录已移除。 [固定检出与证据导入](commands.md#固定检出与证据导入) · [清理收据](cleanup.json)

WSL 复现将导入核验、下载与采集输出写入暂存日志。strace 和 libunwind 的固定版本包均通过 SHA-256 核验后才解包。 [包暂存与采集](commands.md#暂存-strace采集和核验)

## 未覆盖项与文件清单

- `not_run`：两例大图 hit 的 trace（归档 <1 MiB）；Windows/macOS 实际 CLI；RSS 硬上界（仅下界）。
- 脚本：`framework.py`、`prepare.py`、`probe.py`、`request-id.ts`、`verify.py`、`verify-regressions.py`。
- 收据：`summary.json`、`validation.json`、`cleanup.json`、`candidate-linux.json`、`cargo.log`、`leaf-prefix.o.b64`、`fixture-scripts.json.gz.b64`、4 组身份/成功归档、7 个 trace 用例的 `*.trace.gz.b64`、11 例 CLI/产物日志、`README.md`、`commands.md`、`.gitattributes`。
