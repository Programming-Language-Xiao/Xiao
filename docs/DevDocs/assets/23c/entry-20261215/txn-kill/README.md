# 23C-TXN-KILL：实际 Bun CLI 强制终止/中断事务与恢复（Windows/WSL）

本批新增真实发布阶段 kill/中断与恢复证据，仅限受信本地隔离验证，不改产品语义/ABI/协议/权限/清单/128× 预算/根 README，不 commit/push，不关闭 R4，不构成发布签收。

**证据边界（务必先读）：** 本批只做了进程树强制终止（Windows `taskkill /F /T`、`taskkill /F /PID`、等价 `TerminateProcess` 进程树；Linux `SIGKILL` 进程树/进程组）与之后恢复。**没有**做真实掉电、硬件故障、写缓存丢失、文件系统 journal 重放、NTFS/ext4 元数据损坏或并发发布者竞争；所有断言都在挂载正常的文件系统上观察原子 rename/目录 rename 语义。不能把本批结果写成“断电安全证明”或发布签收。

## 固定材料与不修改项

- 仓库 `D:/project/Xiao/Xiao`，分支 `codex/23a-ollvm-probe`，基线 HEAD `e2dee4a0`；脚本与文档新增在 `docs/DevDocs/assets/23c/entry-20261215/txn-kill/`，旧证据未改写。
- 实际 CLI：`bun cli/ts/src/main.ts build <control.xiao> -o out.exe -O0 --json -fla --obf-seed 1`。
- 固定候选核心复用既有 23C 构建（行为源对应 `6d90a9e3`）：
  - Windows：`D:/Temp/23c6-build/xiao-core.exe`，SHA-256 `9f14daf12d6f1733045ce0dcbf84b418039c0f999ff9f7f811e48d0314e29ebb`
  - WSL：`/root/23c6-build/xiao-core`，SHA-256 `764ff165b7b515f09cf2452ce021e29946385d13c6dffb9ad91bb728fa243860`
- 固定 Runtime/工具清单/SDK/插件未改：
  - Windows runtime `D:/Temp/23c2b-fixture-windows/xiao_runtime.lib` SHA-256 `4c9e131d...`，manifest `windows.json` SHA-256 `44eacb3e...`，LLVM 23.1.7 SDK `D:/LLVM23-full/clang+llvm-23.1.7-x86_64-pc-windows-msvc`，plugin `D:/Temp/xiao-23b-observer-build/Obfuscator.dll`
  - WSL runtime `/root/23c2b-fixture-linux/libxiao_runtime.a` SHA-256 `1ea926fa...`，manifest `linux.json` SHA-256 `d7180166...`，LLVM 23.1.7 SDK `/root/23fix-sdk/LLVM-23.1.7-Linux-X64`，plugin `/root/23b-observer-build/Obfuscator.so`
  - 完整 SHA/路径见各平台 `summary.json#/materials`；`verify-*.json#/materials_live` 记录本机复核。
- 探测源码 `control.xiao` 以 LF 写入（`source_sha256` 记录在 materials）；旧 EXE 为同一实际 CLI 的普通（无混淆）构建产物，预置到每个 kill case，已知 SHA 与输出 `0\n0\n1\n1\n`。新 EXE 为 `-fla --obf-seed 1` 确定性产物，每平台独立 reference miss→hit 建立期望 SHA/身份/缓存键。

## 源码观察：可观察的发布事务阶段

读取 `core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs`、`obfuscation/process.rs`、`obfuscation/tools.rs`、`toolchain.rs`、`build.rs`，未加产品测试后门或新环境开关：

1. `Staging::new` 在输出父目录创建 `.xiao-obf-<pid>-<seq>`；随后在同一 staging 内写 `input.ll`、`optimized.ll`、`obfuscated.ll`、`report.json`、`embedded.ll`，并运行 opt/链接工具；正常错误/完成时 `Staging::drop` 删除该目录。强制进程终止不会执行 `Drop`，因此会留下 dot-prefixed stale staging（不是 `request.output`，也不会被当成成功产物）。
2. `build` 调用 `builder.link_module` 在 staging 内生成 `artifact` / `artifact.exe`（中间有 `xiao-build-*.ll`、`xiao-obfuscated-*.o`、`.tmp`、`artifact.lib` 等）；`publish` 读取 staged 字节、`sync_all`，然后 **不预删除目标**，直接 `fs::rename(staged, output)` 原子替换。`rename` 是单个系统调用，无法在其中间精确杀死；本批观察到的是它之前（staged 完整 artifact 已存在、旧 EXE 未变）与之后（新 EXE 已完整替换）两个窗口。
3. 发布后才写缓存：pending `staging/cache-entry`（`artifact` + `success.json`，无 map 时 `map_sha256: null`）再 `fs::rename(pending, .xiao-cache/xiao.obfuscation.v1/<key>)`；`cache_result` 失败在 EXE 提交后被忽略。`key` 等于内嵌身份 payload 的 SHA-256；`success.json` 记录 `domain/key/exe_sha256/success/identity`。
4. `process.rs`：Windows 为每个工具建立带 `KILL_ON_JOB_CLOSE | JOB_MEMORY` 的 Job 对象；父 `xiao-core` 被终止时 Job 句柄关闭应收割工具子进程。Linux 为每个工具 `process_group(0)`（独立 pgrp）；父进程被外部 `SIGKILL` 杀死时没有父死亡收割机制，工具子进程可能短暂存活，需要测试侧观察与清理。

## 探针方法与阶段触发

脚本：[probe-txn-kill.py](probe-txn-kill.py)（两平台共用，按 `os.name` 选择 Windows/Linux 进程枚举与终止）；复核：[verify-txn-kill.py](verify-txn-kill.py)；清理：[cleanup-txn-kill.py](cleanup-txn-kill.py)。每个 case 在独立工作目录、独立 `XIAO_HOME`、空 `.xiao-cache` 中从零启动实际 CLI，记录：

- 启动前：预置旧普通 EXE 字节与 SHA、进程基线（Windows 工具进程 PID 集）、候选工具/运行材料 SHA。
- 轮询观察：`output` 大小/mtime/SHA、`.xiao-obf-*` 内全部文件大小（含 link 临时文件、pending `cache-entry`）、`.xiao-cache/xiao.obfuscation.v1` 键目录、以及（触发所需时）进程树快照。状态变化写入 `case-<name>.timeline.json`。
- 阶段触发：
  - `pre-staging`：观察到 `xiao-core` 子进程且尚无 `.xiao-obf-*`（前端/preflight 阶段）。
  - `staging-early`：staging 已有 `input.ll`、尚无 `optimized.ll` 与 `artifact*`。
  - `staging-obf-opt`：`optimized.ll` 已写、`obfuscated.ll` 尚未写出；优先在 opt 活进程被观察时终止，否则等待 0.5s 仍在窗口内终止。
  - `staging-embedded`：`embedded.ll` 已写、尚无 `artifact*`（嵌入验证/link 前）。
  - `staged-artifact-pre-publish`：staging 已出现最终 `artifact.exe` / `artifact` 且稳定 ≥0.15s、输出仍旧；额外对 staged artifact 做 SHA 与内嵌身份校验。
  - `publish-window-1/2`：进入 staged-artifact 后紧轮询（tight spin）`output` 的 size/mtime 变化，立即终止；-1 用 `taskkill /F /T`，-2 用进程内 `TerminateProcess`/Linux `killpg` 以缩小延迟。
  - `publish-window-3`：tight 轮询 staging 下 `cache-entry` 或最终 cache key 出现即终止（目标：发布后/缓存提交前窗口）。
  - `post-cache-commit`：tight 轮询 cache key 目录出现即终止（目标：缓存 commit 后、进程退出前）。
  - Windows 额外 `job-reap-parent-kill`：在 opt 运行窗口只终止 `xiao-core.exe` 单 PID（`ctypes TerminateProcess`，等价于 `taskkill /F /PID`，不带 `/T`），立即采样 0/1/20/50/200/600ms 看工具子进程是否被 Job `KILL_ON_JOB_CLOSE` 收割。
  - WSL 额外 `parent-pgroup-orphan`：在 opt 运行窗口 `os.killpg(bun pgid, SIGKILL)`（只杀 Bun/xiao-core 组）；立即采样 0/1/20/50/200/600ms 如实观察独立 pgrp 工具是否残留，再由探针清理并记录。
- 终止后核对：输出必须严格等于旧 SHA 或新期望 SHA（或不存在），否则判为半写；旧 EXE 仍运行并断言 golden 输出；新 EXE 解析内嵌 `XIAO-OBF-V1` 身份并校验 `domain/config(fla,seed=1)/core/source/budget/FLA 变换/runtime 绑定/payload digest/key`；检查 cache key 是否完整/缺失、pending `cache-entry` 残留、stale staging 文件 SHA、进程/孤儿观测与清理。
- 恢复：同一 case 目录再次实际 CLI 构建；期望若 kill 后 cache 不完整则 `cache_hit=false`（miss）并校验 EXE/身份/golden，再跑一次期望 `cache_hit=true` 且同 SHA；若 kill 后 cache 完整则恢复应为 hit；stale staging 必须保持原样且不被消费。
- 缓存/故障补充（每平台稳定纳入）：
  - `cache-corrupt-artifact`：复制 reference 缓存后翻转 `artifact` 一字节；期望 fail-closed `X11-CLI-OBF-010 / cache-identity`，旧 EXE 保持、无新成功缓存；删除损坏条目后恢复 miss→hit。
  - `cache-corrupt-record`：破坏 `success.json`；期望 `X11-CLI-OBF-010 / cache-record`，旧 EXE 保持；删除后恢复 miss→hit。
  - `cache-commit-blocker`：用同名普通文件占住 `.xiao-cache/xiao.obfuscation.v1`，使 publish 后 cache 目录创建失败；期望 EXE 提交仍成功（`published=true`）、旧→新完整、cache 不落盘（即 `let _ = cache_result` 行为）；删占位后恢复 miss→hit。
  - Windows `cache-artifact-locked`：以 share=0 打开 cached artifact 使 CLI 读失败；期望 `X11-CLI-OBF-003 / content-identity`、旧 EXE 保持；释放句柄后恢复 hit。
  - WSL `disk-full-tmpfs`：在 12MiB tmpfs 上运行实际 CLI 至 ENOSPC；记录真实错误、旧 EXE 保持、无 cache key；卸载后在正常文件系统恢复 miss→hit。

## 实际结果

两平台均 `complete=true`（仅表示脚本跑完全部 14 个 case：10 kill + 4 fault；`release_authorized=false`、`r4_closed=false`）。下面只归纳，逐项原始字段、日志、时间线与 SHA 见 `windows/summary.json`、`linux/summary.json`。

### 参考产物与身份

| 平台 | 旧普通 EXE（实际 CLI plain） | 新混淆 EXE（`-fla --obf-seed 1`） | 身份/key（内嵌 payload SHA） |
| --- | --- | --- | --- |
| Windows | `dc4cc7a35cd1d57f7f1b20f3b1d17e06a87b8dc2a30eb122a9f1cecea7205d2f`（1,422,848 B） | `ad8b9dcde4232a57e11d72df43bb6bdc3f5fa8a1aff0e35976d7169f1d4f2eda`（1,525,760 B） | `1051110053fff45f0edf94034f16cde5cd4ab40c564efaf97f1a3a7b573ecdd1` |
| WSL | `94e62a07b7ea5cdff45d30e31cd29be0ea54d73cc970ecdea009773d10769ab3`（7,393,624 B） | `c78708548f0d7a6d441308c7c002992ddfed7eb263d41b55587e116f93fe0f20`（8,123,656 B） | `a555a97abdc520445a3fefa38c73a1d224521a5903de38c12c904ee17552e43c` |

两平台 reference 均首次 miss、repeat hit，EXE SHA 不变，运行输出 `300a300a310a310a`（`0\n0\n1\n1\n`），旧/新 EXE 字节不同；缓存 `success.json` 的身份与内嵌身份对象相等，重序列化紧凑 SHA 等于 cache key；身份校验 `core_sha256/source_sha256/budget_policy(128× 64MiB 300s 1GiB)/FLA 变换/runtime 绑定/payload digest` 全通过（Windows core `9f14daf1…`，WSL core `764ff165…`，runtime `4c9e131d…` / `1ea926fa…`，LF 源码 SHA `f5ee2b13…`，bun 1.4.5）。

### 强制终止场景（每平台 10 个 kill case）

| case | Windows 实际阶段/结果 | WSL 实际阶段/结果 |
| --- | --- | --- |
| `pre-staging` | `taskkill /F /T`，`pre-publish-pre-staging`；旧 EXE 字节保持且重跑 golden；无 cache 键；无 staging；恢复 miss→hit | `SIGKILL` 进程树，`pre-publish-pre-staging`；旧 EXE 保持；恢复 miss→hit |
| `staging-early` | `taskkill /F /T`，`pre-publish-staging-early`（仅 `input.ll`）；旧 EXE 保持；stale staging 不变；恢复 miss→hit | 同阶段/同断言；stale staging 不变；恢复 miss→hit |
| `staging-obf-opt` | `taskkill /F /T`，`pre-publish-staging-obf-opt`（`optimized.ll` 已写、`obfuscated.ll` 未写）；旧 EXE 保持；恢复 miss→hit | 同阶段/同断言；恢复 miss→hit |
| `staging-embedded` | `taskkill /F /T`，`pre-publish-staging-embedded`（`embedded.ll` 已写、无 artifact）；旧 EXE 保持；恢复 miss→hit | 同阶段/同断言；恢复 miss→hit |
| `staged-artifact-pre-publish` | `taskkill /F /T`，`pre-publish-final-artifact-staged`；staged `artifact.exe` SHA=`ad8b9d…`=期望新 EXE、身份有效，旧 EXE 未变；恢复 miss→hit | `SIGKILL` 树，`pre-publish-final-artifact-staged`；staged `artifact` SHA=`c78708…`=期望新 EXE、身份有效，旧 EXE 未变；恢复 miss→hit |
| `publish-window-1` | **未命中 kill**：trigger 记录 output 已变且 cache-entry 已出现，但 `taskkill /F /T` 0.646s 后返回 exit 128（`The process "…" not found`），发布→cache commit 窗口已结束；进程自行退出后才观察到（`kill_performed=false`，`process_exited_before_kill=true`），实际 `post-cache-commit`；新 EXE 完整/cache 完整；恢复 hit（未计作假 kill） | `killpg`（约 1.4ms），`post-publish-pre-cache`：新 EXE 已完整原子替换，cache key 不存在、无 cache-entry 残目录；恢复 miss→hit |
| `publish-window-2` | 进程内 `TerminateProcess` 树终止（`kill_command.seconds=0.0307` 含清理轮询，终止请求在触发后立即发出），`post-publish-cache-staging`：新 EXE 完整，cache key 不存在，stale staging 有 `cache-entry` 空目录；恢复 miss→hit | `killpg`（约 1.5ms），`post-publish-pre-cache`：新 EXE 完整，cache key 不存在，stale staging 无 cache-entry；恢复 miss→hit |
| `publish-window-3` | 进程内树终止，`post-publish-cache-staging`：新 EXE 完整，cache key 不存在，stale `cache-entry` 空目录；恢复 miss→hit | `killpg`，`post-publish-cache-staging`：新 EXE 完整，cache key 不存在，stale `cache-entry` 空目录；恢复 miss→hit |
| `post-cache-commit` | 进程内树终止，`post-cache-commit`：新 EXE 完整、cache key 完整；stale staging 保留且恢复未改；恢复 hit（跳过 repeat） | `killpg`，`post-cache-commit`：新 EXE 完整、cache 完整；stale staging 保留；恢复 hit |
| `job-reap-parent-kill`（Win） | 只 `TerminateProcess` `xiao-core.exe` 单 PID；trigger 时 `opt.exe` 存活；终止后 0/1/20/50/200/600ms 采样均无工具/核心存活，bun 退出；旧 EXE 保持、无 cache；恢复 miss→hit | — |
| `parent-pgroup-orphan`（WSL） | — | `killpg` 仅杀 Bun/xiao-core 组；trigger 时 `opt`（独立 pgrp）存活；0ms/1ms 采样仍见 `opt` 存活（`R`，cwd=staging，ppid 变为 1142 已脱离原父进程），20ms 已自然退出；未需测试侧清理；旧 EXE 保持、无 cache；恢复 miss→hit |

汇总统计（两平台 `half_written_or_unknown=0`，`orphans_remaining_after_cleanup=0`，所有 kill case 后输出 SHA 严格等于旧 EXE 或期望新 EXE）：

| 统计 | Windows | WSL |
| --- | --- | --- |
| kill 执行 / 未执行因进程已退出 | 9 / 1 | 10 / 0 |
| 阶段命中 | pre-staging 1；staging-early 2；staging-obf-opt 1；staging-embedded 1；final-artifact-staged 1；cache-staging 2；post-cache-commit 2 | pre-staging 1；staging-early 2；staging-obf-opt 1；staging-embedded 1；final-artifact-staged 1；post-publish-pre-cache 2；cache-staging 1；post-cache-commit 1 |
| 发布前旧 EXE 保持 | 6 | 6 |
| 替换后新 EXE 完整（身份/运行一致） | 4 | 4 |
| 孤儿工具进程观测/清理/剩余（除 Linux 专用采样） | 0/0/0 | 0/0/0 |

关键观察：
- 所有“发布前”kill 均保持旧 EXE 字节完全一致且可运行 golden；无成功缓存键；曾创建 staging 的 case 留下 `.xiao-obf-*` 且恢复后字节/目录不变、不被消费，恢复构建均重新走 miss→hit（同期望 EXE/身份）。
- 所有“发布后”kill 的新 EXE 均通过内嵌身份校验（payload SHA=key=期望身份）并运行 golden，与恢复构建产物 SHA 相同，未出现半写/截断/混合；cache key 原子目录要么完全不可见（pre-cache/cache-staging，恢复 miss→hit），要么完整有效（post-cache-commit，恢复 hit）。
- 阶段记录来自实际 kill 触发瞬间/终止后的观察，而非完成后推断：例如 `staged-artifact` 在 kill 前已对 staged artifact 计算 SHA/身份并记录（`pre_kill.staged_artifact`），cache-staging 记录 `cache-entry` 目录存在（Windows 两次、Linux 一次）；`publish-window-1` Windows 明确标注未成功 kill，不计入 kill 证据。
- Linux 父进程组被杀时，独立 `pgrp` 的短命 `opt` 子进程在 0/1ms 仍存活，说明外部 `killpg` 不会是“自动父子收割”；但它很快自然完成退出（<20ms），本批未制造长命残留孤儿；测试侧清理路径仍记录并验证无剩余。Windows 单杀 `xiao-core.exe` 后 Job 内工具子进程在所有采样点均不可见，与 `KILL_ON_JOB_CLOSE` 一致。

### 缓存/磁盘故障恢复（每平台 4 个 fault case）

| case | Windows | WSL |
| --- | --- | --- |
| `cache-corrupt-artifact` | 翻转缓存 artifact 一字节 → `X11-CLI-OBF-010 / cache-identity`（exit2）；旧 EXE 保持；删除条目后 miss→hit，最终 cache 完整 | 相同错误码/阶段与恢复（exit2；删除后 miss→hit） |
| `cache-corrupt-record` | 破坏 `success.json` → `X11-CLI-OBF-010 / cache-record`（exit2）；旧 EXE 保持；删除后 miss→hit | 相同错误码/阶段与恢复（exit2；删除后 miss→hit） |
| `cache-commit-blocker` | 用同名文件占住 `.xiao-cache/xiao.obfuscation.v1`；EXE 仍 `exit0/published=true`，新 EXE 完整且身份有效，cache key 不存在（cache 写入失败被忽略）；移除占位后 miss→hit | 相同（exit0；新 EXE 完整；占位移除后 miss→hit） |
| `cache-artifact-locked` | 以 share=0 打开缓存 artifact → `X11-CLI-OBF-003 / content-identity`（exit2）；旧 EXE 保持；释放句柄后恢复直接 hit（缓存本身仍有效） | not_run（root 下 chmod/共享锁不构成等价拒绝；未用非 root 伪造） |
| `disk-full-tmpfs` | not_run（Windows 未做 ENOSPC；已如实记录在 `summary.not_run`） | 12MiB tmpfs 上源码/旧 EXE 就位后运行实际 CLI：21.02s 时 exit2 `X11-PROTOCOL-007 / build` 失败；旧 EXE 保持、cache key 不存在、staging 已清空；`df` 显示 tmpfs 仅剩 5,181,440 B（旧 EXE 7,393,624 B 仍占位）；卸载后正常 FS 恢复 miss→hit |

说明：`disk-full-tmpfs` 的 CLI 只返回通用 `X11-PROTOCOL-007/build`，不暴露 errno 文本；ENOSPC 归因依据是 12MiB tmpfs 容量、21s 进度、失败后空间/文件状态与退出码，不冒充内核错误日志。Windows 该用例未做。

### 探针修正与重跑记录（如实留痕）

- Windows 首次全量运行在 `cache-artifact-locked` 用例中断于 **探针自身** `classify_cache` 对仍被锁缓存做 SHA 读取抛 `PermissionError`（产品侧已正确返回 OBF-003 且旧 EXE 保持）；修复探针容错后用 `--reuse-reference` 重跑该用例并并入 14-case summary。
- Linux `disk-full-tmpfs` 首跑因探针把 `control.xiao` 写在挂载 tmpfs 之前被挂载遮蔽，产品正确返回 `X11-CLI-OBF-001`（缺源码），该失败不算磁盘满证据；修正挂载顺序后重跑，最终记录为上述真实 ENOSPC 失败。
- `publish-window-2/3` 两平台在探针补充记录 `cache-entry` 目录/子目录证据后 `--reuse-reference` 重跑；其余用例原始日志未重写。重跑命令见各平台 commands 文本。

## 未覆盖与限制

- **不是断电/文件系统故障证明**：未做真实掉电、重启、写缓存丢失、块设备 flush 失败、NTFS/ext4 journal 重放、元数据或目录项撕裂、硬件 bit-flip/控制器复位；文件系统全程保持挂载且健康。本批只证明进程被强制终止时，已存在的旧 EXE 或原子替换后的新 EXE 在用户态可见结果正确，以及之后恢复可用。
- **原子 rename 是单次系统调用**：无法“停在 rename 中间”；实际观察的是 rename 前（staged 最终 artifact 完整、旧 EXE 未变）与 rename 后（新 EXE 已完整替换）两个窗口。缓存 key 目录同理是目录 rename，未见半可见 key；pending `cache-entry` 可被观察为 staging 内未提交半成品。
- **未测并发发布者竞争**：所有 kill 场景为单发布者串行；两个 CLI 同输出并发已有 r4 事务证据（`../entry-20261214/r4/`），本批不重复、不将其等同本批 kill 结果。
- **只测强制终止**：`taskkill /F /T`、等价的进程内 `TerminateProcess` 进程树、`TerminateProcess` 单 PID、Linux `SIGKILL` 进程树/进程组；未测 Ctrl+C/SIGTERM 优雅取消、控制台关闭、WER/崩溃转储或操作系统整体挂起/重启。
- **Linux 父子收割差异**：`process.rs` 在 Linux 把每个工具放进独立 pgrp，仅在父进程监控到超时/超限/结束时杀该 pgrp；外部只 `killpg` 杀 Bun/xiao-core 所在 pgrp 不会由内核自动杀工具独立 pgrp。探针如实记录触发瞬间工具是否存活、终止后采样是否仍有存活、以及是否需测试侧清理；不把 Linux 描述为具备 Windows Job 式父死亡收割。
- **缓存故障为有限定向故障注入**：损坏 artifact/record、cache 目录创建被同名文件阻挡、Windows 共享模式锁、WSL 12MiB tmpfs ENOSPC；未做随机缓存 fuzz、全盘写满（Windows 未测）、权限 ACL 拒绝（root/当前用户均未限制）、磁盘 I/O 错误（EIO）或掉电后缓存/目录损坏恢复。
- **未测 cache-hit 复制路径的中断**：恢复期间的 cache hit 不被 kill；`link_module` 的 hit 路径 `fs::copy` 到输出不在本批强杀范围内（任务路径是混淆首次构建的发布事务）。
- **stale staging 不做垃圾回收**：强制终止绕过 `Staging::drop`，残留 `.xiao-obf-*`；本批记录其内容、证明恢复不消费/不误用半成品，清理脚本只删除测试目录自身。产品是否/何时清理历史 staging 不是本批结论。
- **不关闭 R4、不发布**：本批是边界证据补强，不替代 R4 完整复审、独立复审、23E 发布签收、macOS 真机或并发/竞争完整矩阵；`release_authorized=false`、`r4_closed=false` 写入各 summary/verify/cleanup。

## 证据与复核

本目录（`docs/DevDocs/assets/23c/entry-20261215/txn-kill/`）：

- 脚本：`probe-txn-kill.py`、`verify-txn-kill.py`、`cleanup-txn-kill.py`
- 命令记录：`windows-commands.txt`、`linux-commands.txt`（文本入库，无 `.cmd` 链接）
- 平台证据：`windows/`、`linux/`，各含：
  - `summary.json`（materials/reference/cases/phase_hits/not_run；`complete=true` 仅表示脚本跑完，非 R4/发布）
  - `reference-plain.*`、`reference-obf-*`、`reference-obf.identity.json`（旧/新参考构建原始 stdout/stderr、身份）
  - `case-<name>.killed.{stdout,stderr}.log`、`case-<name>.recovery.*`、`case-<name>.repeat.*`（构建原始日志）
  - `case-<name>.timeline.json`（阶段状态/进程变化、触发快照）、`case-<name>.post-kill.identity.json`、`case-<name>.recovery.identity.json`
  - `probe.log`（进度文本）
- 独立复核：`verify-windows-live.json`、`verify-linux-live.json`（各平台本机 `--work-root` 重哈希并在对应宿主重跑旧/新快照与恢复 EXE）、`verify-windows-final.json`、`verify-linux-final.json`（清理后的 summary/日志/身份/统计复核）
- 清理：`cleanup-windows.json`、`cleanup-linux.json`（临时 work root 逐文件 SHA/大小与删除记录、孤儿进程前后检查；不提交任何 EXE/缓存/大归档）
- 文档检查：`docs-check.log`（layout/docs/usedocs 均 exit 0）

复核结果：`verify-windows-live.json` passed=1026 checks / 235 files / 10 个 post-kill snapshot 在宿主重跑；`verify-windows-final.json` passed=973 checks / 235 files；`verify-linux-live.json` passed=1053 checks / 243 files / 10 个 snapshot 重跑；`verify-linux-final.json` passed=1000 checks / 243 files；四份 failures 均为 `[]`。清理记录：Windows 删除 107 文件 / 68,652,027 B，Linux 删除 109 文件 / 350,159,834 B；两平台清理前后工具孤儿进程检查均为 `[]`；work root 已删除。证据目录共 253 文件、约 8.6MB，无单文件 ≥1MiB、无 EXE/DLL/SO/归档入库、无 `__pycache__`；旧 23C 证据未改写。

复核命令见 `windows-commands.txt` / `linux-commands.txt`；脚本语法检查（Windows Python 与 WSL Python3）与复核脚本重跑结果见 `verify-*-final.json` 与 `docs-check.log`。
