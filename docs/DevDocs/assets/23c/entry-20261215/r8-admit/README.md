# 23C-R8-ADMIT：R8 精确允许侧与剩余 WSL 资源上限实际 CLI 证据

分支 `codex/23a-ollvm-probe`，生产快照 `c5f339ee352b0786019746f634f5d513a3866022`，证据提交
`c9aa38fd`，平台为 WSL Linux x86_64
（Ubuntu 26.04.1 LTS，内核 `6.18.58.1-microsoft-standard-WSL2`），Bun 1.4.5、rustc 1.96.0、
固定 strace 6.19。本批用隔离 Git 快照重建候选 core，经真实 Bun CLI 补齐 R8 的允许侧边界
（20,000 条目、16 层、2 GiB 精确字节、64 搜索根、65,536 次查找）以及实际读取 2 GiB 拒绝、
65 根拒绝与查找限额拒绝。`release_authorized=false`。

## 候选 core、清单与构建

1. 探针在 WSL 中对 HEAD 执行
   `git archive --format=tar HEAD -- .cargo/config.toml core/rust stdlib`（canonical LF 归档 SHA-256
   `f3090c9c2b3da562b0d7fb1f189be82f6001ec36d494d73f9f5983d0f0c84a78`），解包至临时目录
   `/root/xiao-r8-admit-jh_didpi/xiao`；仓库内固定清单未改（LF 规范化 SHA-256
   `e0ae1dc108f4e10e2137483dbb40962c8cd1fab182ac784c5df37b8dbe57a10f`；14 个固定物料的实际摘要与清单
   逐项相等，`fixed_materials_unchanged=true`）。
2. 只在快照副本的 `linux.json` 中改动顶层 `link_directories`，候选清单已归档为
   [linux-64.json](linux-64.json)（64 根，SHA-256
   `deb7fe0652ce3e099bc6d2dac706294b76ff6380461b3c65d0079776156ec4ff`）与
   [linux-65.json](linux-65.json)（65 根，SHA-256
   `0786150b6dab1db960f32dce302c8c285e5582cedcdad03d6e42c4b10df9b95a`）：
   - 64 根：`fixture-00`、固定根 `/usr/lib/x86_64-linux-gnu`、`/usr/lib/gcc/x86_64-linux-gnu/15`、
     然后 `fixture-01`…`fixture-61`（共 62 个空临时夹具根 + 2 个固定根）。
   - 65 根：在 64 根末尾再追加空目录 `fixture-62`。
   - `linux.json` 其余字段、14 个固定物料路径/摘要与仓库固定清单完全一致。
3. 复用既有共享 target `/root/23c6-build/target`（环境 `CARGO_PROFILE_DEV_OPT_LEVEL=1`、
   `CARGO_BUILD_JOBS=2`），构建命令：

   ```text
   cargo build --locked --offline --manifest-path /root/xiao-r8-admit-jh_didpi/xiao/core/rust/Cargo.toml -p xiao-driver --bin xiao-core -j 2
   ```

   - 候选 64：exit 0，耗时 67.503 s，日志 [cargo-64.log](cargo-64.log)，core SHA-256
     `5f431b3d85646eba3639e9937395b22ffbbf2e6ef241c216128b9eb46da27c0d`。
   - 候选 65：exit 0，耗时 66.109 s，日志 [cargo-65.log](cargo-65.log)，core SHA-256
     `6171653e06b07c99f6d7549cf8cbbdbad1735f2cf11a0afbf2f2e9863c56656b`。

## 固定根与环境漂移说明

固定搜索根实际库存（按 `inputs.rs` 的计数规则：文件、递归目录与跳过的别名都计入条目；目录不计分
但会计数）：`/usr/lib/x86_64-linux-gnu` 2,328 文件 + 294 目录 + 1 跳过别名 = 2,623 节点；
`/usr/lib/gcc/x86_64-linux-gnu/15` 226 文件 + 4 目录 = 230 节点；合计 **2,853 节点 / 2,554 文件**，
固定根实际文件总字节 **1,782,229,376 B**（详见 [fixed-inventory.json](fixed-inventory.json) 与
`summary.json` 的 `fixed_inventory`）。这与本批设计估算一致。

**环境漂移（如实记录，未改旧证据）**：旧 r8-inventory 的 `baseline-miss.identity.json` 中固定根文件名
集合/顺序与当前完全一致（2,328/226），但其中 `libarchive.so.13` 与 `libarchive.so.13.8.5` 两个文件
的内容摘要已不同：旧证据记录 `959dcce452c258ad7016f74b33b6df688cdad8a6caa1a625b1bfbebe85b332b0`，
当前 WSL 实际为 `f02755f23fb9c403961271087db8d133aa45660d63aed6f7302e093e2ea43ad2`（文件 mtime
2026-12-10，大小 899,224 B，符号链接指向同一目标）。其余 2,552 个固定文件摘要与旧证据一致。
核验器使用 `c9aa38fd` 的库存清单和成功身份比对固定根路径、文件名称及顺序、解析目标、尺寸、
目录和别名名称以及文件摘要。两平台均报告离线比对结果。WSL 还重新枚举两根并重算每个文件、
固定物料与 Runtime 的 SHA-256，缺失或不匹配即失败。Windows 报告实盘枚举为 `not_run`。 [verify.py](verify.py)

## 方法要点

- 每个用例使用真实 CLI（工作目录 `/root/xiao-r8-admit-jh_didpi/cli`，`XIAO_HOME` 隔离，
  `XIAO_CORE_PATH` 指向候选 core，`XIAO_RUNTIME_LIBRARY=/root/23c2b-fixture-linux/libxiao_runtime.a`，
  `XIAO_CLANG`/`XIAO_LLVM_AS`/`XIAO_LLC`/`XIAO_OPT` 取固定清单路径）：

  ```text
  /root/23b2-tools/bun-linux-x64/bun /mnt/d/project/Xiao/Xiao/cli/ts/src/main.ts \
    build sub-iterator.xiao -o sub-iterator -O0 -sub --obf-seed 1 --json
  ```

  源 `sub-iterator.xiao` SHA-256 `b8fa3bb30e95a430781c20d10426c452094b3e2c3dc5910ce4633d3bfbd713e8`；
  B8 fixture Runtime SHA-256 `1ea926fa7d80e8a469b5b6f38f41a02f3f6545c04df85ce5682d114498cbabc9`。
- 每个用例由探针记录 argv、cwd、环境、exit/code/stage、耗时、进程树/核心 RSS 采样、fixture 规模、
  执行前后 EXE/身份/成功缓存/临时 `.ll`/`.bc`/`.xiao-obf-*` 快照以及构建后旧 EXE 的 `1\n` 运行输出。
- **strace 线程合并**：`xiao-core` 在协议 worker 线程执行构建，主线程只负责 exec/等待。初次尝试
  `strace -ff` 时 syscall 落在 worker 线程文件而主线程文件仅含 `execve`；本批最终使用 `strace -f -o <merged>`
  合并全部线程/子进程，探针按 PID 维护状态重组 `<unfinished ...>`/`<... resumed>` 被信号打断的 syscall，
  再按模式保留证据并剥离行首 PID。verify 会断言保留日志中不存在未重组的 `<unfinished`/`resumed>`。
- 字节用例保留过滤后的 `read/openat/statx/...` 日志（`-P <core> -P <fixture-file>`）。查找用例保留
  候选 core 的 `execve` 与合成库的 `statx` 或 `newfstatat`。核验器逐条比对调用类型、路径、
  探测顺序和结果，要求成功元数据显示普通 8 B 文件。`statx` 返回掩码须确认类型和大小有效，
  时间戳须从候选启动起单调非降。

## 实际 CLI 结果

`-sub` 是既有 r8 系列探针在小样本上使用的等价参数形态（任务允许）；`-fla` 未单列，见“未覆盖 / not_run”。
下表 RSS 均为**下界**（见下一节）；身份/EXE 摘要完整值见 [summary.json](summary.json) 各 record。

| 用例 | 候选/夹具规模 | 实际结果 | 耗时 | 采样 RSS 峰值（下界，树 / core / 样本数） | 身份与 EXE |
| --- | --- | --- | --- | --- | --- |
| `roots-64` | 64 根 = 2 固定 + 62 空夹具根；无模板 | exit 0，成功发布，cache miss | 36.601 s | 358,548 KiB / 306,216 KiB / 1,347 | identity `0bb5591f…399a5324`；EXE `63f6cb7d…32a2750b`；运行 `1\n` |
| `roots-64-hit` | 同上，复用成功缓存 | exit 0，cache hit | 30.608 s | 368,328 KiB / 315,976 KiB / 1,125 | 与 `roots-64` 同身份同 EXE；缓存逐文件不变 |
| `bytes-over` | 根首 `a-sparse.bin` 长度 2,147,483,648 B（`st_blocks=0`）+ 1 B `z-over.bin` | **exit 2；`X11-CLI-OBF-007` / `identity-resource-budget`** | 41.428 s | 350,288 KiB / 297,708 KiB / 1,524 | 旧 EXE/身份保持 `63f6cb7d…32a2750b` / `0bb5591f…399a5324` |
| `entries-20000` | 固定根 2,853 节点 + 夹具 17,147 空文件 = **20,000**（条目含目录/别名计数） | exit 0，成功发布，cache miss | 36.216 s | 414,244 KiB / 361,748 KiB / 1,330 | identity `8ebe95df…cca76ded`；EXE `487e249e…599dd610`（身份 gz 155,719 B） |
| `depth-16` | 根内 `d01/…/d16/leaf`（根深度 0，最深目录 16） | exit 0，成功发布，cache miss | 32.390 s | 358,484 KiB / 305,924 KiB / 1,193 | identity `eac21418…bb0c67b9`；EXE `46109481…6f504f99` |
| `bytes-exact` | 末根 `fixture-61/sparse-at-budget.bin` 365,254,272 B + 固定根 1,782,229,376 B = 恰好 2 GiB | exit 0，成功发布，cache miss | 117.911 s | 357,320 KiB / 305,932 KiB / 4,333 | identity `3d97121d…d8de36d8`；EXE `de0a910c…66d57c2c` |
| `lookups-all-missing` | 64 根 + 链脚本 513 个缺失 `-lname`（517 tokens，12,356 B） | **exit 2；`X11-CLI-OBF-003` / `unresolved-or-ambiguous-link-library`** | 59.398 s | 349,292 KiB / 297,620 KiB / 2,186 | 旧 EXE/身份保持 `de0a910c…66d57c2c` / `3d97121d…d8de36d8` |
| `lookups-65536` | 64 根 + 511 个末根命中 `-lhit` + 1 个第 30 次探测命中 `-lpad` = 精确 65,536 次查找（516 tokens，10,284 B） | exit 0，成功发布，cache miss | 181.875 s | 358,464 KiB / 307,460 KiB / 6,703 | identity `f9b162e6…7ad5c15b`；EXE `6809b641…7a2a2d0f` |
| `lookups-over` | 同上 511+1 命中后再加 1 个 `-lmissing`（517 tokens，10,308 B） | **exit 2；`X11-CLI-OBF-007` / `identity-resource-budget`** | 88.031 s | 350,192 KiB / 297,572 KiB / 3,247 | 旧 EXE/身份保持 `6809b641…7a2a2d0f` / `f9b162e6…7ad5c15b` |
| `roots-65` | 候选清单 65 根（2 固定 + 63 空夹具根），profile 65 core | **exit 2；`X11-CLI-OBF-007` / `identity-resource-budget`** | 22.663 s | 349,876 KiB / 297,632 KiB / 833 | 同前；`fixture-00` 未被访问（trace 17 行） |

### 字节读取见证（verify 重放 strace）

- `bytes-over`：固定根在夹具根之后，首个夹具根中稀疏文件被实际读取
  **2,147,483,648 B**，共 **32,769** 次 read（32,768 次 64 KiB 整块 + 1 次 1 B EOF 探针返回 0），
  从首次读取到 EOF 探针开始跨时 17.740660 s。按 trace 中的开始时间和耗时计算，EOF 探针在
  `1797695992.687580` 返回。`z-over.bin` 的跟随路径查询排在该读取行之后，并在
  `1797695992.693976` 发起，成功返回 `stx_size=1`，掩码声明 `STATX_SIZE` 有效。
  构建在 `identity-resource-budget` 阶段拒绝。
  日志中无对尾文件的 `openat` 或 `read`。
- `bytes-exact`：成功构建会做两次 `link_identity`（编译链接前构建身份与发布前重检，见
  `obfuscation.rs` 505/576 行），故 traces 中有两轮完整读取：每轮 365,254,272 B，
  5,575 次 read（5,573 × 65,536 B + 22,144 B + 1 B EOF 探针），跨时分别 2.942054 s 与 2.564716 s；
  两轮合计固定根 + 稀疏文件恰好 2 ×（1,782,229,376 + 365,254,272）= 2 × 2,147,483,648 B，恰在 2 GiB
  上界内成功，无 `metadata.len() > max_bytes - bytes` 提前拒绝。
- 两组字节见证均要求下一次稀疏读取的开始时间等于或晚于前一次完成时间，包括 EOF 探针和
  `bytes-exact` 两轮之间的读取。尾文件查询须在 EOF 返回后发起。
- 两次评估/一次评估的差异与源码一致：拒绝发生在第一个 `link_identity` 时只有一轮；
  成功构建有两轮（`lookups-65536` 与 `bytes-exact` 均如此）。

### 查找 65,536 边界见证（verify 重放 strace）

- 每轮身份评估的固定查找基数（`lookup_base`）为 **98**：`runtime_ancestors` 3、`gcc_s` 5、
  `gcc_s_filename` 64、`gcc_s_lgcc` 6、`util/rt/pthread/dl` 各 4、`m` 3、`c` 1。
  其中 `c:1` 对应前置在夹具根的 `fixture-00/libc.so` 链脚本包装器。
- 链脚本在 `fixture-00/libc.so` 写入
  `INPUT ( /usr/lib/x86_64-linux-gnu/libc.so <refs> )`：
  `xiao_r8_admit_hit` 归档放在末根 `fixture-61/libxiao_r8_admit_hit.a`，每次解析探测 64 根 × `.so/.a`
  共 128 次；`xiao_r8_admit_pad` 放在 `fixture-12/libxiao_r8_admit_pad.a`，恰在第 30 次探测命中。
- `lookups-65536`：511 × 128 + 30 = 65,438，加基数 98 = **65,536 次查找恰好用尽**；CLI 成功构建、
  写入身份与缓存。verify 重放的合成路径 statx 见证为 **130,879** 条（两轮各 2 条目录库存哈希成功行 +
  每轮 511×128+30 探测结果；两轮交界处相邻的 pad 成功行按原解析规则合并，原始期望 130,880 条去重后
  130,879 条）。这同时证明“精确 65,536 次允许侧”。
- `lookups-over`：同样 65,536 次耗尽后增加一个 `-lmissing`，`Budget::lookup()` 在第一次探测
  syscall 之前返回 `X11-CLI-OBF-007` / `identity-resource-budget`；verify 见证 **65,440** 条
  （库库存 2 + 65,438 探测），未出现 `unresolved-or-ambiguous-link-library`、
  `link-script-token-budget` 或 `link-text-size`。
- **关于“513 个缺失 `-l` 直接触发查找限额”的任务表述（如实偏差）**：源码 `resolve_formats` 遇到
  **第一个完全缺失** 的 `-l` 就会在完成 128 次探测后返回 `X11-CLI-OBF-003`，不会继续解析后续 token，
  因此单靠 513 个缺失引用无法到达 65,536 次查找限额。本批保留 `lookups-all-missing`（513 个缺失）作为
  对照：实际 exit 2 / `X11-CLI-OBF-003` / `unresolved-or-ambiguous-link-library`，trace 仅 128 条缺失
  探测 + 2 条库库存成功行（共 130），并非资源预算拒绝；限额用例改用前一会话确认的“末根命中消耗 +
  尾根补齐 + 缺失引用”构造精确触发，未伪造或降低断言。

### `roots-65` 阶段确认

`roots-65` 由候选 profile 65 core 执行，`link_directories` 长度 65 在 `SearchRoots::new` 的
`directories.len() > 64` 检查处直接返回 `X11-CLI-OBF-007` / `identity-resource-budget`，
trace（`-P core-65 -P fixture-00`）仅 17 行且不含 `fixture-00` 路径，确认不是后续链接/库存阶段失败。

## 保护断言

探针逐用例记录并在 verify 重放：

- 每个拒绝用例：exit 2、错误码/阶段精确匹配；旧 EXE 前后 SHA-256 一致且仍运行输出 `1\n`
  （stdout hex `310a`，stderr 空）；成功缓存目录逐文件 SHA-256 不变；工作目录无新增 `.ll`/`.bc`，
  无 `.xiao-obf-*` staging 残留。
- 每个成功用例：发布的身份与嵌入 EXE 的规范 JSON SHA-256 一致；缓存记录
  `<key>/success.json`（规范 JSON 哈希）与 `<key>/artifact`（EXE 哈希）匹配；`roots-64-hit` 命中既有
  缓存且前后缓存/EXE 完全不变。verify 重算 `summary.json` 的 `artifacts` 中 48 个文件的摘要，
  包括身份文件、CLI stdout/stderr 和 16 个 trace 分片。EXE 运行的退出码和 stdout/stderr 原始字节
  以十六进制内联记录在各用例的 `run` 对象。
- CLI 构建 stderr 必须为空。归档收据的 CLI stdout 逐字节比对 `c9aa38fd` 中的日志。
  更新后的探针在收据版本 2 的 `cli_streams` 内联记录 CLI stdout/stderr 字节，verify 逐字节比对日志。
- 全部用例执行前后 `temps(work)` 为空；`summary.json` 记录 `complete=true`、`release_authorized=false`、
  `fixed_materials_unchanged=true`。

## RSS 口径与限制

探针以约 25 ms 休眠轮询 `/proc/<pid>/status` 的 `VmRSS`，按父子关系求和（traced 运行排除最外层
strace/loader 进程）；另外按 `/proc/<pid>/exe == core` 单独记录 core 进程峰值。**这些数值只是峰值内存
下界**：`sleep_ms=25` 是每次扫描后的休眠而非有效采样周期，会漏掉两次采样之间的尖峰、短命子工具、
未驻留页、文件页缓存与内核内存；不能当作编译器/CLI 的硬上界。表内“树”为 CLI 进程树总和（traced 运行
包含 strace 带来的时间开销但不计 strace 自身 RSS），“core”为单 core 进程峰值 RSS；二者分别统计，
不冒称单进程硬峰值。

## 未覆盖 / not_run

- **`-fla` not_run**：所有 WSL 用例沿用任务允许的 `-sub` 等价入口，未额外跑 `-fla`；`summary.json`
  的 `not_run.fla` 与每条 record 的 `fla="not_run"` 明示。
- **Windows/macOS 实际 CLI not_run**：候选 core 与夹具均为 WSL Linux x86_64；本批未在 Windows/macOS
  运行候选 core（`not_run.windows_cli`、`not_run.macos_cli`）。
- **“513 个缺失即触发查找预算”not_run/不可构造**：原因与替代构造见上节；该情形本身如实记录为
  `lookups-all-missing` 的 `X11-CLI-OBF-003`，预算限额由 `lookups-over` 的精确 65,536 后缺失触发。
- **环境漂移**：系统固定根中两个 `libarchive` 文件内容已偏离旧 r8-inventory 记录（见“固定根与环境漂移
  说明”）；本批新身份与当前实际文件一致并由 WSL verify 重算确认，但无法把旧证据的系统文件状态复原。
- 编译器 RSS 硬上界、阻塞文件系统调用（open/read/canonicalize）的可抢占/墙钟硬上限、稀疏文件以外的
  超大真实磁盘文件、macOS/Windows 链接工具差异仍不在本批范围；`release_authorized=false` 保持。

## 清理与门禁

- 探针工作根 `/root/xiao-r8-admit-jh_didpi`（含快照、夹具、候选 core、CLI 工作目录与 `.xiao-cache`）
  已删除：[cleanup.json](cleanup.json) 记录 `removed=true`、`shared_target_reused=true`（既有共享 target
  `/root/23c6-build/target` 保留复用，位于仓库外）；探针结束后已确认无 `xiao-r8-admit-` 工作根残留。
- 本批为 WSL 解包的固定 strace 6.19 临时目录 `/root/xiao-r8-admit-strace-93x`（来自
  `strace_6.19+ds-0ubuntu5_amd64.deb`、`libunwind8_1.8.3-0ubuntu1_amd64.deb`）及 `/root/r8-admit-receipt`
  临时收据、WSL/Windows 临时测试文件与 pycache 在证据导入后清理；Git Bash D 盘临时测试脚本亦删除。
- 证据目录内所有文件均小于 1 MiB（最大 [fixed-inventory.json](fixed-inventory.json) 364,741 B；
  最大 trace 分片 166,406 B；无稀疏大文件/候选 core/共享 target/`__pycache__`）。
- 校验命令与结果：
  - Windows 与 WSL `python -m py_compile probe.py verify.py` 退出 0（`python-syntax-windows.log`、
    `python-syntax-wsl.log`，均为空）。
  - 原始核验输出见 `verify-windows.log` 与 `verify-wsl.log`。FIX15 核验在 Windows 和 WSL 上均退出 0，
    输出 `status=ok`、10 个用例、48 个收据文件哈希（含 16 个 trace 分片）、字节读取和查找探测见证。
    WSL 实盘重算 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点与 1,782,229,376 B。
    [Windows 核验](verify-fix-windows.log) · [WSL 核验](verify-fix-wsl.log)
  - `check:docs`、`check:usedocs`、`check:layout` 退出 0（`check-docs.log`、`check-usedocs.log`、
    `check-layout.log`）；`git diff --check` 干净（`diff-check.log` 空）；HEAD/状态见 `git-head.log`、
    `git-status.log`。
  - 旧证据目录 `r8-inventory/` 未被修改：`verify.py` 校验其 `summary.json`、`baseline-miss.identity.json`、
    `verify.py` 与 HEAD 原始 blob（LF 规范化）一致，并调用旧 verifier 的 `check_receipt` 通过。
  - FIX-15g 的 Windows 和 WSL 核验均退出 0，两平台各 34 项回归结果符合预期。
    [核验及复跑命令](commands.md)

## 文件清单

- 探针与核验：[probe.py](probe.py)、[verify.py](verify.py)
- FIX15 反例与门禁：[verify-regressions.py](verify-regressions.py)、
  [Windows 反例](verify-fix-regressions-windows.log)、[WSL 反例](verify-fix-regressions-wsl.log)、
  [语法和门禁](verify-fix-gates.log)
- 说明与汇总：[README.md](README.md)、[commands.md](commands.md)、[summary.json](summary.json)、
  [cleanup.json](cleanup.json)、[fixed-inventory.json](fixed-inventory.json)、
  [linux-64.json](linux-64.json)、[linux-65.json](linux-65.json)
- 构建与门禁日志：[cargo-64.log](cargo-64.log)、[cargo-65.log](cargo-65.log)、
  `verify-windows.log`、`verify-wsl.log`、`python-syntax-windows.log`、`python-syntax-wsl.log`、
  `check-docs.log`、`check-usedocs.log`、`check-layout.log`、`diff-check.log`、`git-head.log`、
  `git-status.log`
- 原始 CLI/运行/身份证据：每个用例 `<case>.stdout.log` 与 `<case>.stderr.log`（失败/成功原始 JSON）；
  旧 EXE/新 EXE 的运行结果以 `run` 对象内联记录在各 record（`argv`、`exit`、`stdout_hex`、`stderr_hex`）；
  成功用例身份文件 `roots-64.identity.json`、`roots-64-hit.identity.json`、
  `entries-20000.identity.json.gz`、`depth-16.identity.json`、`bytes-exact.identity.json`、
  `lookups-65536.identity.json`；过滤后的 strace 分片 `bytes-over.trace-00/01.log.gz`、
  `bytes-exact.trace-00.log.gz`、`lookups-all-missing.trace-00.log.gz`、
  `lookups-65536.trace-00…06.log.gz`、`lookups-over.trace-00…03.log.gz`、`roots-65.trace-00.log.gz`。
