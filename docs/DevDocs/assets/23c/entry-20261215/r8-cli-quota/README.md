# 23C-R8 实际 Bun CLI 资源限额验证

分支 `codex/23a-ollvm-probe`、HEAD `2de362305763df19662ba2cabe1a72983e55537d`。
本批使用 HEAD `2de36230` 重建的 Windows/WSL core（构建日志见 `windows-core-build.log`、
`wsl-core-build.log`），固定 LLVM 23.1.7、固定 SDK 清单与 B8 fixture Runtime，实际运行
`bun cli/ts/src/main.ts build sub-iterator.xiao -O0 -sub --obf-seed 1 --json`。
未修改产品代码、资源限额、清单、契约或权限；旧 `r8-bounds/` 未改写；未 commit/push。

## 限额与实测

| 边界 | 每次链接身份计算上限 | 超限诊断 |
| --- | --- | --- |
| SDK/CRT 搜索库存 | 64 根，20,000 条目，深度 16（根为 0），累计 2 GiB | `OBF-007/identity-resource-budget`，深度为 `identity-directory-depth` |
| 直接输入与递归引用图 | 4,096 个节点含重复引用，512 MiB，65,536 次路径查找 | `OBF-007/identity-resource-budget` |
| 链接脚本图 | 深度 32 层含首节点；环由规范路径活动集合判定 | 既有 `OBF-003/link-script-depth` 或 `OBF-003/link-script-cycle` |
| GNU 脚本 / TAPI | 单文件 1 MiB；单脚本 16,384 个令牌和 4,096 个引用 | `OBF-007/link-text-size`、`OBF-007/link-script-token-budget` 或 `OBF-007/identity-resource-budget` |

实际 CLI 结果（每个拒绝用例均使用同一工作目录中已成功的旧 EXE 与成功缓存）：

| 平台 | core SHA-256 | 库存文件数（各根） | 基线 miss → hit | 拒绝用例 |
| --- | --- | --- | --- | --- |
| Windows | `e3959849eafa44e0877652e0c3f716082d34f41f1f01779b419d0df5440d602c` | 162、8、480、15 | 退出 0；miss 47.703 s，hit 27.516 s；身份 `6c7c9ebd…f9133c` 与 EXE SHA 一致 | 3 项均退出 2，见下表 |
| WSL | `f7c8230d81f07b397e66e2381ad6a0066c35a5d63ddb0b01e537dfb3ac4515dd` | 2,328、226 | 退出 0；miss 38.918 s，hit 31.664 s；身份 `faf3c8d1…c935f2` 与 EXE SHA 一致 | 3 项均退出 2，见下表 |

基线两次产物均运行退出 0、stdout 为 `1\n`（hex `310a`）、stderr 为空；hit 与 miss 的嵌入身份、
EXE SHA-256、运行输出一致，且 hit 未改动已有缓存文件。完整身份记录在
`windows/baseline-miss.identity.json`、`windows/baseline-hit.identity.json` 及 WSL 同名文件。

### 拒绝用例（两平台一致；括号内为 Windows / WSL）

临时夹具仅为 `XIAO_RUNTIME_LIBRARY` 指向的链接脚本（位于工作目录 `synthetic/<case>/` 下），
按产品接受的显式原生输入方式（深度 0 外部显式输入可位于清单根外）绑定；脚本引用固定 SDK
搜索根中已存在且唯一的叶子库，不改清单、不写 SDK 目录、不生成稀疏大文件。

| 用例 | 夹具与触发边界（Windows / WSL） | 实际诊断 | 耗时与采样 RSS 峰值（Windows / WSL） |
| --- | --- | --- | --- |
| `input-bytes` | 重复引用大叶子 `libcmt.lib`（6,516,864 B）83 次 / `libc.a`（6,239,044 B）87 次；前 82 / 86 次累计 534,382,848 B / 536,557,784 B 未超 512 MiB，下一次文件长度使剩余额度不足，触发累计字节上限；夹具 923 B / 619 B | exit 2，`X11-CLI-OBF-007`，stage `identity-resource-budget` | 22.125 s、213,752 KiB / 20.803 s、352,652 KiB |
| `graph-nodes` | 重复引用小叶子 `els.lib`（1,492 B）/ `libdl.a`（8 B）各 4,096 次；根节点 1 加 4,096 条边 = 4,097 个展开节点，超过 4,096；夹具 32,778 B | exit 2，`X11-CLI-OBF-007`，stage `identity-resource-budget` | 22.922 s、215,140 KiB / 21.399 s、352,232 KiB |
| `script-tokens` | 脚本 `GROUP ( <小叶子> × 16,384 )`，共 16,387 个令牌，超过 16,384；夹具 131,082 B | exit 2，`X11-CLI-OBF-007`，stage `link-script-token-budget` | 20.953 s、213,472 KiB / 21.166 s、352,684 KiB |

每个拒绝用例均断言通过：退出码 2；错误 JSON 的 `code`/`phase` 与上表一致；旧 EXE 前后 SHA-256
相同且仍输出 `1\n`；已有成功缓存目录逐文件 SHA-256 不变；工作目录无新增 `.ll`/`.bc`；无
`.xiao-obf-*` staging 残留。

### RSS 口径与下界

耗时包含 CLI 发现/预检、优化、身份计算直至发布或失败点的整个外部调用。RSS 为每轮扫描后休眠 25 ms 的
轮询（`interval_ms=25` 是休眠而非有效周期；按记录折算有效样本周期 Windows 约 55–58 ms、WSL 约 26.6–26.7 ms），
进程树常驻内存之和（Windows：Toolhelp 遍历进程树 + `GetProcessMemoryInfo` 的 `WorkingSetSize`；
Linux：`/proc/<pid>/status` 的 `VmRSS`），每次构建采样数百至上千次。该数值是峰值内存的**下界**：
会漏掉两次采样之间的尖峰与短命子进程，且不含未驻留页、文件缓存/内核内存，Windows 共享页还会按
进程重复计入，因此不能当作编译器硬上界。采样方法与说明同时记入各平台 `summary.json` 的
`rss_sampling` 及各记录字段。

## 未命中 / not_run 与未覆盖

- **库存配额 not_run**：64 根、20,000 条目、16 层深度、2 GiB 累计读取无法在不改产品/清单/固定 SDK
  环境的前提下用实际 CLI 构造。固定清单只提供 4 个（Windows）/ 2 个（WSL）链接搜索根；CLI 没有增加
  搜索根的环境变量或参数；要触发条目、深度或字节上限须向固定 SDK 根写入大量合成条目/深目录/大文件。
  实际只读枚举到的各根文件数为 162、8、480、15（Windows）与 2,328、226（WSL），均远低于上限。
  上述四项以 `not_run` 与原因记入平台 `summary.json` 的 `inventory.not_run`，未修改清单或伪造拒绝。
- **未选的脚本图子项**：深度 33 层和环属于既有 `OBF-003/link-script-depth` 与
  `OBF-003/link-script-cycle`，不是新资源预算的 `OBF-007` 阶段，本批选取 `graph-nodes` 与
  `script-tokens` 两项稳定触发且覆盖 `identity-resource-budget`、`link-script-token-budget` 两个
  `OBF-007` 阶段；`script-references` 4,097 引用上限未单列（节点用例已使用 4,096 条引用并通过节点
  预算先拒绝）。
- **直接输入 512 MiB 采用重复引用路径**：按任务允许的“重复引用现有库”方式触发累计字节上限，
  未额外创建稀疏单文件；因此未单独实测“单个直接输入文件元数据长度 >512 MiB”的分支（该分支由
  `identity_budget.rs` 单元测试覆盖）。
- **未覆盖**：库存四项上限、编译器 RSS 硬上界、阻塞文件系统调用可抢占性、macOS 实际 CLI 与新 core
  全量回归均不在本批范围；本批仅做 Windows/WSL 实际 CLI 与小样本 `sub-iterator.xiao`。

## 保护、清理与门禁

- 三个拒绝均发生在身份绑定阶段，旧 EXE（基线产物）、运行输出与已有成功缓存文件 SHA-256 均保持；
  无新增 IR/BC 或 staging；`XIAO_RUNTIME_LIBRARY` 临时脚本、工作目录、合成夹具、EXE 与缓存均在
  探针结束时删除（各平台 `temporary_directory_removed: true`、`leftover_temp_directories: []`）。
  本批未创建大临时文件；仅对固定 SDK 叶子库做只读哈希与身份计算。
- Windows 文档门禁 `check:docs`、`check:usedocs`、`check:layout`、`git diff --check` 均退出 0
  （日志 `check-docs.log`、`check-usedocs.log`、`check-layout.log`、`diff-check.log`）；两平台
  `py_compile` 退出 0（`python-syntax-windows.log`、`python-syntax-wsl.log`）；收据核验
  `verify.py` 两平台退出 0（`verify-windows.log`、`verify-wsl.log`）。
- 证据目录内所有文件均小于 1 MiB（最大为 WSL 身份记录 `wsl/baseline-hit.identity.json`，
  421,574 B）；`git status` 仅见本目录未跟踪文件（另有既存 `.codex-tmp/`），无已跟踪文件改动，
  旧 `r8-bounds/` 未改写。Windows `verify.py` 完成 HEAD、已跟踪文件清洁与 `r8-bounds/` 未改核验；
  WSL `verify.py` 的 `git status` 在 `/mnt/d` 上超时，记为 `head-ok-status-skipped-timeout`，
  HEAD 仍经 `git rev-parse` 核验为 `2de36230`。

## 文件清单

- 探针与核验：[probe.py](probe.py)、[verify.py](verify.py)
- 说明与汇总：[README.md](README.md)、[commands.md](commands.md)、[summary.json](summary.json)
- 构建与检查日志：`windows-core-build.log`、`wsl-core-build.log`、`check-docs.log`、
  `check-usedocs.log`、`check-layout.log`、`diff-check.log`、`git-head.log`、`git-status.log`、
  `python-syntax-windows.log`、`python-syntax-wsl.log`、`verify-windows.log`、`verify-wsl.log`
- 平台收据与原始 CLI/运行日志、身份记录：[Windows 摘要](windows/summary.json) ·
  [WSL 摘要](wsl/summary.json)（各自目录内含 `*.stdout.log`、`*.stderr.log`、`*.run.*.log` 与
  `baseline-miss.identity.json`、`baseline-hit.identity.json`）
