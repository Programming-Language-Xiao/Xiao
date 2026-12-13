# CI-OPS 两层 CI 回执（2026-12-12）

## 全量 dispatch 超时回归修复

中枢已运行 [全量 dispatch 48974239895](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48974239895)。默认测试 job 150631847271 在 UTC 12:28:36–12:48:52 运行 20分16秒后 cancelled；check-run 注释明确为 `The job has exceeded the maximum execution time of 20m0s`，并非测试断言失败。B3-7A VM 证据未生成的上传警告也保留在注释中，不能视作通过。jobs/annotations 原始响应已归档 logs/full-48974239895-*。取证时三个 native job 尚在运行，本回执不推断其最终结果。

默认测试 timeout 从 20 调到 40 分钟（所有普通快速/全量事件一致），B1 F10 手动测量的 60 分钟保留，B2 测量仍为 40。40 分钟约为本次取消时长的两倍、原 13.9 分钟基线的 2.9 倍，容纳 runner 波动及构建/缓存传输余量。取消时作业未完成，不能据此确定最终需要多少时间；并行负载是待验证解释。测试、命令、阈值、失败处理均未改变。超时上限不是运行预算，快速墙钟 ≤25 分钟目标未变。

| 其他 job | 本次/同期实测 | timeout 决定 |
| --- | --- | --- |
| security-maintenance | 12:28:37–12:30:25，1分48秒，success | 保留 20 分钟 |
| deterministic-size | 12:28:36–12:30:33，1分57秒，success | 保留 20 分钟 |
| workspace gates（run 48974207142） | 12:28:14–12:41:43，13分29秒，success | 保留 20 分钟，约 48% 余量 |
| native（三平台） | 取证时仍运行 | 原 150 分钟保留 |

本轮 actionlint、全部 YAML 解析、步骤保全、默认测试完整步骤不变断言、timeout 断言、git diff --check 全部通过。verification.json 已更新。**本次 40 分钟修复未 commit/push、未远端复测**；以上为中枢先前运行的证据。前文“未远端实测”描述实施当时状态，当前应以本节新增证据为准；修复后耗时、有效缓存命中率与 25 分钟达标仍待验证。

已完成分层与依赖预取修复，并核实远端 fast run 48971136474 最终 success（含一次 macOS 单 job 重试）、workspace gates 48971136419 success。本次记录实测结果，未 commit/push，未修改产品或测试。快速层本次墙钟达标；稳定性与 full 层仍待复核。下文早期“未远端实测/待推送”为历史记录，以末节实测结果为准。

## 触发与矩阵

| 层 | 触发 | 内容 |
| --- | --- | --- |
| 快速 | push、PR、dispatch tier=fast | workspace gates（Clippy、lock、docs、UseDocs、layout、coverage 等原 run.sh）；默认 workspace tests、B1 VM、benchmark 自检；原 deterministic-size/security jobs；Windows/Linux/macOS 并行 B8 产品/夹具归档 ABI、HTTP/metadata/VM/native 教程、宿主探针、压力 |
| 全量 | 每日 UTC 18:17（北京时间次日 02:17）、dispatch tier=full（默认）、release published | 快速内容 + 原 native 构建与 ignored 历史矩阵、B3–B7 教程/资源/探针与全部性能、B8 性能 |

发布前使用 `workflow_dispatch tier=full`；published 是发布后的补充验证，不能替代发布前 dispatch。原 B1/B2 手动性能输入保留，使用时选择 full；原 selection guard 保持。schedule 使用默认分支，需工作流进入默认分支才会生效。

快速 native 状态保持 `Native differential regression (Windows/Linux/macOS)`；全量为 `Native full regression (...)`。workspace gates/default tests 状态名保持。未修改分支保护设置，中枢应核对快速必需状态。全量仍 fail-fast=false；所有原退出码、审计和证据步骤保留，没有 continue-on-error。B5D macOS 失败依然导致全量 job failure，后续 `!cancelled()` 证据继续执行，不会改写为 skipped。

路径过滤保留，workspace gates 补充 `core/rust/**` 与 maintenance workflow，避免 Rust 改动漏跑。并发组保留 workflow/ref 维度，补 event/tier，避免 push 取消夜间/全量。

## 缓存调查与修复

基线 run 48938081181 attempt 2 的三平台原始日志、jobs JSON 与提取结果 `cache-baseline.json` 在本目录。三个平台 restore 命中 3/3，exact 命中 0/3；**有效 target 命中 0/3**：日志中的路径为 `core/rust/core/rust/target`，实际产物在 `core/rust/target`。恢复包约 25 MB，不能把 registry restore 命中算作构建复用。Windows/Linux 有保存尝试；macOS job 失败且旧配置未开启 cache-on-failure，没有保存尝试。Windows 保存约 26.65 MB，仍对应错误目录。

修正为 workspace-relative `core/rust -> target`，父目录递归覆盖 `target/fixed`、`target/b8-fixture`（不重复列 workspace）；B8 fixture 从临时目录移入独立持久 target，产品/夹具仍独立构建和核验。开启 workspace crates 缓存，避免只保留依赖；native 快速/全量共享 job key，OS、架构、Rust 工具链、manifest/lock 仍由 rust-cache 自带键隔离。新前缀 ci-ops-v1 避免沿用错误缓存。PR 只恢复，其余事件可保存；maintenance 开启失败保存，不影响失败状态。workspace gates 新增相同 action 的目标缓存（含 benchmarks/research）。缓存下载/保存失败不替代 Cargo 重新构建和原门禁。

修复后命中率：**未知，尚无远端运行**。native step summary 输出 exact-hit；需结合 restore 日志、实际 target 路径、Cargo fresh/finished 与 post-save 日志判断有效复用。文档依据：[rust-cache README](https://github.com/Swatinem/rust-cache#usage)，已归档本次读取版本。action 保持既有版本风格，无新增 action；基线 v2 解析为 d1527c8f67ef9af357290475d4af4b0fab8f12e0。

## 耗时、验证与风险

基线：Windows 106.7、macOS 90.7、Linux 64.8 分钟；workspace gates/default 各约 13.9。快速层移出 Windows 约 40.7 分钟的已知历史步骤（B6D 21.3、B3-7F 6.1、B3-5E 4.8、B4E 4.6、B5D 3.3），并移出其余历史矩阵；这不是新墙钟实测。“构建”31.9 分钟包含大量原生测试，不能视作纯 release 编译耗时。

B8 原步骤约 12.7 分钟，快速层只移出其中性能部分；以此加安装/恢复开销，预估暖缓存快速墙钟约 15–25 分钟，属待验证预算，不保证冷启动达标。达到 25 分钟相对 Windows 基线将减少至少 81.7 分钟（76.6%）；本次实际加速未知。缓存体积/传输、归档 ABI 检查和本机无法模拟三平台 runner 是主要不确定项；B5D 原有 macOS 失败不在本批修复范围。

actionlint 1.7.12 校验两个修改 workflow 退出 0（关闭本机缺失的 shellcheck/pyflakes）；PyYAML 解析全部 workflow，保全脚本逐项核对旧 native 命令、步骤与失败传播。`git diff --check` 通过。日志见 logs，机器结果见 verification.json。未执行 GitHub schedule、dispatch 或发布。

中枢验收：推送后记录一次冷快速、同锁/工具链后续源码改动的暖快速及三平台 full dispatch；核对关键状态和 B5D macOS 明确失败、B8 性能全量运行、target 缓存保存/恢复及实际墙钟。新键首次冷构建无法复用旧错误 target 缓存。

## 中枢初审收紧复核

读取基线 action SHA `d1527c8f67ef9af357290475d4af4b0fab8f12e0` 的源码，归档在 logs/rust-cache-{config,workspace,save,cleanup}.ts。config.ts 第 146–150 行逐条 split 并 push Workspace，无重复根目录拒绝或去重；第 276 行将 target 加入缓存路径。cleanup.ts 的 cleanTargetDir 递归处理嵌套目录；save.ts 逐 workspace 清理。重复条目可解析但无必要，会重复 metadata/清理工作。maintenance 四个缓存步骤已全部简化为单条 `core/rust -> target`。workspace-gates 三个独立根目录各有 Cargo.toml，仓库 .cargo/config.toml 没有 target-dir 覆盖，因此 benchmarks/research 的 target 相对路径正确；target 可在首次构建时创建，无需检出时已存在。

B8 fast 依赖审计：三平台 Setup native tools 只有 OS 条件，没有 full 条件，先于 B8；通过 GITHUB_ENV 提供 CLANG/LLVM_AS/LLC（以及 STRIP、目标三元组），Windows 另持久化 MSVC INCLUDE/LIB/LIBPATH 与 linker 路径。B8 步骤内部从 CLANG 同目录设置 LLVM_AR/LLVM_NM，在首次 archives 调用前完成；product/fixture 构建后设置 RUNTIME_LIBRARY/B8_FIXTURE_LIBRARY，再调用 native/pressure。archives 需要的 Rust 1.96、Cargo locked wrapper 在 job 前置步骤安装。native 的 common.TOOLS 为 CLANG/LLVM_AS/LLC/RUNTIME_LIBRARY，其另需 FIXTURE_LIBRARY/NM；均有来源，不依赖 full build。

B8 performance 在 YAML 顺序上紧随 native，单独设置 AR/NM 和目标/job ID；增加前置 native outcome 显式检查。保持 `!cancelled() && full`，即便前面的历史矩阵失败也会执行；若 B8 前置失败，performance 明确报依赖失败，避免用 skipped 隐藏全量失败。native 成功时 archives 和 pressure 文件已由同一步骤产生且退出码已检查。证据上传保持 `!cancelled()`。

本轮重新执行 actionlint、全 workflow PyYAML、步骤保全和新增缓存/B8 依赖断言、git diff --check，全部通过。仍未远端实测，修复后命中率、实际耗时及 25 分钟目标均待中枢验证。未 commit/push。


## 首次 fast 远端缺陷与修复（48970293751）

[首次快速层 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48970293751) attempt 1，head `398170a0c72abea3c9c996a07bb60c7073a68c5f`。Linux Native differential job `150619326201` 的 `Run B8 native tutorials, ABI probes and pressure` 失败（约 3.7 分钟）。已实际下载 artifact `b8-native-Linux-48970293751-1` 并提取 `validation/carrier-b8_3b_carriers.stderr.log`；原始 stderr 见 [fast-first-linux-carrier.stderr.log](logs/fast-first-linux-carrier.stderr.log)，artifact 元数据见 [fast-first-artifacts.json](logs/fast-first-artifacts.json)。报错为 `failed to download base64 v0.23.1`，随后明确 `attempting to make an HTTP request, but --offline was specified`。本次查询时整条 run 尚未结束，未把 Linux job 失败写成整条 run 最终结论。

前轮静态审计遗漏了 Cargo 下载缓存前置：fast 跳过 full workspace 构建，product/fixture 两个 runtime 包的构建不会获取 driver 的全部依赖。B8 精确 driver 入口保持 `--locked --offline`，冷/不完整缓存因而失败。

最小修复是在 B8 前新增三平台共用步骤 `Fetch B8 core workspace dependencies`，执行 `cargo fetch --locked --manifest-path core/rust/Cargo.toml`。该步骤在锁定 Cargo 代理、缓存恢复之后执行，不限制 target/package，使核心 workspace 含测试依赖的下载不依赖历史全量构建或缓存命中。fast/full 均使用，full 只增加幂等预取。B8 的条件要求该步骤 outcome 为 success；fetch 失败会使 job 失败，原证据上传仍保持 `!cancelled()`，full performance 原有前置失败检查保留。未放宽 offline、未新增重试或忽略错误。

其余前置复查：

- driver/bin：B8 调用 `cargo test -p xiao-driver --test 20o_b8_vm`，Cargo 自行构建测试及相应 binary；carrier 通过 driver 库生成并运行载体，无须恢复 full 的预先 driver build。
- product/fixture：B8 内依次显式调用 archives 脚本构建；fixture 使用独立持久 target 与 evidence feature。LLVM/MSVC 工具仍由三平台 setup 提供，AR/NM 在 archives 前设置，不依赖 full build。
- benchmarks：native fast 不运行 benchmark/performance 脚本；独立 workspace default job 的 benchmark tests 与 performance_driver self-test 仍在线执行，Cargo 自行获取独立 manifest 依赖并构建。无需在 B8 额外 fetch benchmarks 或预构建。
- pressure 的精确入口同属 core workspace，复用此次 fetch；没有发现另一项确定需要补充的全量构建前置。

重新执行 actionlint 1.7.12（本机 shellcheck/pyflakes 未安装，保持关闭）、全部 workflow 的 PyYAML 解析、步骤/命令保全、fetch 顺序和失败传播断言、offline 保留断言，均通过。原始输出与退出码为 logs/fast-fetch-actionlint.*、logs/fast-fetch-conservation.*、logs/fast-fetch-diff-check.*；机器结果见 verification.json。新增断言在本目录 verify.py，仅检查 workflow，不修改产品测试。

前文“尚无远端运行/仍未远端实测”描述的是首次推送前历史；现在已确认首次 fast 的 Linux 失败，修复后的三平台运行、缓存有效命中及 25 分钟目标仍待中枢再次推送实测。本轮未 commit/push；产品、测试、锁、registry 未作修改，工作区已有 B8-4C CLOSE 与日志扩展名调整保留。


## 修复后远端实测（0ec4e89d）

[维护回归 48971136474](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474)，push，head `0ec4e89d335cd8e6c419f36059f04111ce3e76e5`；缓存记录的实际环境为 `XIAO_CI_FULL=0`。API 已核实最终 attempt 2 / success，updated `2026-12-12T12:17:50Z`。原始 run 与两次 jobs 响应见 logs/fast-48971136474-*.json。

| 首次作业 | 实际执行 job | 完成时间（UTC） | 结果 |
| --- | --- | --- | --- |
| workspace default tests | [150622143627](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150622143627) | 12:08:51 | success |
| Windows native | [150622143948](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150622143948) | 12:04:55 | success |
| Linux native | [150622143882](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150622143882) | 12:00:00 | success |
| macOS native | [150622143960](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150622143960) | 11:59:43 | failure |
| deterministic size | [150622143944](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150622143944) | 11:57:01 | success |
| deterministic security | [150622144024](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150622144024) | 11:56:41 | success |

run 创建于 11:54:38；API 中首次 jobs 创建于 11:55:09、开始于 11:55:11–12，墙钟统一从 run 创建计时。**无 flake 关键路径约 14m14s；含一次单 job 重试实际 23m12s。** 前者按首次最晚成功作业 workspace default 的 12:08:51 估算（精确差 14m13s），是排除 macOS 波动后的关键路径预算，不是首次全绿实测。后者为 11:54:38–12:17:50，包含排队、失败、等待及人工重跑。

仅 macOS 实际重执行：[attempt 2 job 150626661406](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136474/job/150626661406)，12:10:58–12:17:50，success。attempt 2 jobs 响应包含沿用首次 started/completed 时间的其他作业条目，不把它们记作重新运行。

macOS 首次 B8 在 `http::server::tests::b8_2_http_server` 的 `record_buffers` 断言 `bytes <= 512 * 1024` 失败；stderr 保存了后续清理 panic/SIGABRT，stdout 只有 `running 1 test`，没有实际 bytes 数值。已下载 `b8-native-macOS-48971136474-1`，原始文件为 logs/fast-measured-macos-http-server-tests-b8_2_http_server.{stdout,stderr}.log，清单见 logs/fast-measured-artifacts.json。重跑成功只能确认波动，不能证明根因修复；缓冲断言 flake 列为未解决项，未改测试、阈值或产品。

### 缓存实测

三平台首次和 macOS 重跑的 `Record Rust cache restore` 与 `Post Cache Rust dependencies` 均成功取到。首次直接 API 读取因终端转义字符保护退出非零，随后 `gh run view --log` 成功获取完整原始日志，见 logs/fast-measured-*-gh.log；缓存段另提取为 logs/fast-measured-*-cache.log。

| 作业 | exact-hit | 恢复包 | post-cache |
| --- | --- | --- | --- |
| Linux 首次 | true | 326466380 B（约 311 MB） | Cache up-to-date |
| Windows 首次 | true | 311242593 B（约 297 MB） | Cache up-to-date |
| macOS 首次 | true | 301541060 B（约 288 MB） | Cache up-to-date |
| macOS 重跑 | true | 301541060 B（约 288 MB） | Cache up-to-date |

本次 native exact 命中 3/3（重跑另 1/1），缓存配置和实际恢复日志均指向正确 core/rust/target，而非旧错误嵌套目录。post-cache 表示精确键已存在，本次 native 无新包上传，不将其解释为一次新保存。实际 Cargo 编译复用统计及未取到部分见 [measured-cache-reuse.json](logs/measured-cache-reuse.json)；不只用 exact-hit 推断全部构建复用，不声称整个 native 无重编译。 macOS 首次 artifact 的 product 与 fixture 各 99 个 compiler-artifact，其中各 88 fresh、11 重编译，证实存在有效 target 复用；Windows/Linux 与 macOS 重跑的 artifact 下载两次超时，其实际 fresh 数及有效编译复用比例未取到，只能确认 exact 缓存和正确 target 路径恢复，不能报告有效 target 命中 3/3。

### Workspace gates 与结论

[workspace gates 48971136419](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136419)，同 head，success；[job 150621998781](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48971136419/job/150621998781)。run 从 11:54:37 到 12:13:28，**18m51s**，比约 13.9m 基线增加约 4m57s。Rust cache 明确 `No cache found`，本次为该键首次冷启动；Run workspace gates 用时 17m45s，post-cache 约 9s，上传 543076705 B（约 518 MiB）。冷构建、准备及首次清理/压缩/上传均有成本，但日志不支持把全部差值归因于保存；暖缓存是否改善须后续同条件测量。原始日志见 logs/workspace-measured.log，API 响应见 logs/workspace-48971136419-*.json。

分层的快速墙钟目标在本次样本达成：maintenance 包含一次重试 23m12s、并行 workspace gates 18m51s，均低于 25 分钟；若从更早一秒的 workspace run 创建计整个 push 到最后成功，为 23m13s。尚未达成“无 flake 稳定全绿”的结论，不能以单次结果保证冷启动、后续暖缓存或所有 runner 均达标。仍待：macOS 缓冲断言波动定位、重复冷/暖样本、三平台 full dispatch/夜间性能验证、缓存体积成本，以及历史 B5D 波动跟踪。依赖预取缺陷在本次三平台最终 B8 成功中得到复核，offline 保持。

本次仅更新回执与日志，未 commit/push，未改 workflow、产品、测试、阈值、锁或 registry。git diff --check 原始输出及退出码见 logs/measured-diff-check.*。

## 2026-12-13 workspace gates 超时收紧

提交 `15f9979d` 的 [workspace gates run 49060070716](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49060070716) 中，job 150909311770 于 UTC 03:09:39–03:29:47 运行 20分08秒后 cancelled。jobs 与 check-run annotations 原始响应已归档 `logs/workspace-49060070716-*`。此前保留 20 分钟的决定已被这次新证据推翻，workspace-gates timeout 现改为 **40 分钟**，约为取消时长的两倍，为完整门禁、构建和缓存处理留余量。所有步骤和测试命令不变；不以超时上限替代快速层 ≤25 分钟的性能目标。缓存处理/并行负载是当前解释，不能仅凭取消记录定量归因。

maintenance 确定性/安全 job 仍保留 20 分钟：给定基线 2.4–4.8 分钟，至少约 4.2 倍上限余量；先前全量 48974239895 中分别 1分57秒/1分48秒成功，没有相同超时证据。native 150 分钟、workspace default tests 40 分钟（B1 F10 60）不变。

重新运行 actionlint、全部 workflow PyYAML/保全脚本（新增 workspace 全部步骤不变与 40 分钟断言）、git diff --check，均通过。verification.json 已更新。本轮未改产品/测试/锁/registry，未 commit/push；40 分钟修复仍待中枢远端复测。
