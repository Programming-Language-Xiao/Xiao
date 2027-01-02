# 23B-REVIEW 独立复审

> **最新 23C-MACOS-CLI-SUITE 复审：HEAD 87146549（2026-12-17）**。`0e81e79c` 新增独立 macOS-15 arm64 完整 CLI 工作流（Bun 1.4.5/frozen，全量 `bun test cli/ts`、typecheck、parser/index 专项、docs/usedocs/layout、bounded artifact 与 finalize/verify 门禁；临时 push 触发首跑）及 `macos-v1/` 模板脚本；`87146549` 回填 run `49919449201` attempt 1（HEAD `0e81e79c`，conclusion success）并移除 push（HEAD 仅 `workflow_dispatch`）、父 README 追加一行。独立核验非伪造：GitHub API artifact `macos-cli-suite-49919449201-1`（19042 字节）digest `sha256:29d2b445…c282b` 与下载 zip SHA256 完全一致；18 个 artifact 文件与入库文件逐字节一致；run log 显示 checkout `0e81e79c`、image `macos-15-arm64`、upload digest、finalize 17 文件/0 omitted/0 problems 及 verify OK；7 个 `ci.materials` 与 `0e81e79c` blob 全匹配（workflow 记录为移除 push 前的 7202 字节旧 blob；当前 7156 字节仅去掉 push 两行，actionlint 1.7.7 exit 0）。结果 **265 pass / 7 skip / 0 fail / 1453 expect（37 文件 272 tests，2.62s）**、typecheck exit 0、专项 30/0/316、docs/usedocs/layout exit 0；7 skip = 2 Windows-only 进程树 + 2 fish（runner 未装，fish=null）+ PowerShell（win32-only）+ MSYS Bash（win32 且未设环境）+ 真实 clang smoke（`XIAO_TOOLCHAIN_SMOKE`）；与 Windows 267/5/1353、WSL 264/8/1343 精确对账（基础 264 pass；macOS 跑 zsh 多用例 +110 expect；Windows 跑 2 进程树 + PowerShell 共 +7+6−3 非 Windows profile 分支），zsh 5.9 真实执行。两提交未改产品/测试/锁/配置，旧证据日志逐字节未改（仅 `98511b0e` 前轮更新 README:7/summary 措辞），未弱化断言；模板 README 12 行与链接均有效，run/artifact 信息与日志一致。**无新问题**，C13 保持 closed。CI：`0e81e79c` workspace gates `49919450493` success；`87146549` workspace gates `49922325279` 查询时仍 in_progress（仅 Linux job，22:35:20Z 开始，22:38Z 查询），不计通过；同 head 仅此一 run。verdict 仍 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`，23E 继续阻断。详见文末。

> **最新 C13 关闭复核：HEAD 6ef29489（2026-12-17）**。`6ef29489`（父 `a643582d`）修复 C13：`cli/ts/src/ui/git.ts` 新增幂等 `terminate()`，超时/中止（`onAbort`）与 stdout/stderr 64KiB 输出超限统一走该路径；win32 以固定参数经 `ComSpec /d /s /c <SystemRoot>\System32\taskkill.exe /PID <pid> /T /F`（`shell:false`、PID 为数字、不拼用户输入、`stdio:"ignore"`）终止整棵进程树，`SystemRoot`/`windir` 依次取 `env`、`process.env`，缺省回退 PATH `taskkill`；taskkill 退出/error 或 spawn 抛出后 `child.kill()` 兜底；非 win32 仍 `child.kill()`；解析、诊断码、250ms 期限、64KiB 上限与退出码契约不变。独立复核 `a643582d..6ef29489`：仅 `git.ts`/`git.test.ts` 与 `cli-suite` 的 C13 日志/README/summary 改动（15 文件、702+ / 5-），旧证据逐字节不变；新增两个 Windows-only 假 `git.cmd`→Bun 孙子进程回归（超时与 70KiB 输出上限，经 cmd 包装 `tasklist` 确认 PID 消失），WSL 跳过。独立重跑 Windows `git.test.ts` **6 pass/0 fail/22 expect**、完整 `bun test cli/ts` **267 pass/5 skip/0 fail/1353 expect（272 tests/37 files，90.20s）**、WSL 完整 **264 pass/8 skip/0 fail/1343 expect（30.42s）**、Windows/WSL `tsc --noEmit` exit 0；独立探针复现旧 `child.kill()` 后 PING 1.2s 仍存活，确认新超时路径约 1.52s 返回 `timeout` 且 PING 消失、70KiB stdout 与 stderr 超限路径约 0.2s 返回 `failed` 且 Bun 孙子进程消失。**C13 关闭，无新问题**（非阻断观察：taskkill 失败/缺失时兜底只杀 cmd，伪造 SystemRoot 探针确认该边界；taskkill 路径未加引号且来自受信调用方 env；killer 无独立超时；正常系统路径已验证）。`6ef29489` 当前仅本地提交（分支领先 `origin/codex/23a-ollvm-probe` 1，未 push），故无该提交 CI；旧 `a643582d` workspace gates `49910321638` 现复核为 completed/success；`cli-suite/README.md:7` 与 `summary.json` 仍写“仍在工作树/未 commit”，已由 `6ef29489` 入库属措辞过期（未改证据）。verdict 仍 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`，23E 继续阻断。详见文末。

> **最新 23C-CLI-SUITE 复审：HEAD a643582d（2026-12-17）**。Windows Git 冷探测与 WSL 多行时序修复经独立复核：`cli/ts/src/ui/git.ts` 仅 Windows 经 `cmd /d /s /c` 启动固定参数 git（无 shell 拼接/用户输入，非 win32 路径不变，解析/超时/中止/64KiB 输出限长/诊断码契约保留），cmd 缺失 git 映射 `ENOENT→unavailable` 经真实无 git PATH 复测确认；测试仅消除环境/时序竞态（cmd 冷子进程 + 临时 `probe.ts`、`waitFor` 替换固定 sleep、测试临时 hook 加 `-ExecutionPolicy Bypass`），未删或弱化断言。独立重跑 Windows `bun test cli/ts` **265 pass/5 skip/0 fail/1347 expect**、WSL **264/6/0/1343 expect**，`tsc --noEmit`（Win/WSL）exit 0，专项 30/0/316，docs/usedocs/layout 通过；旧证据哈希未变；真实 CLI 冷探测约 671ms 无 timeout 诊断。新增 **C13 low**（Windows 经 cmd 后超时/中止/输出上限仅 kill `cmd.exe`，独立复现孙子进程仍存活；结果/诊断契约不变，不阻断但残留进程树清理缺口）。CI：`a643582d` workspace gates `49910321638` 至 21:43Z 查询仍 **in_progress**，不计通过；`cli/**` 不在 maintenance paths 未触发 maintenance；旧 `21cf343f` gates `49900426934` success。verdict 仍 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`，23E 继续阻断。详见文末。

> **最新 C10–C12 关闭复核：HEAD b1c6df73（2026-12-17）**。C10/C11/C12 均已 closed：macOS deep CFG 探针/verify 冻结 5 样本逐样本期望（wide-16/deep-8/deep-24 success+repeat；nested-loops OBF-008/zero-changed；condition-empty OBF-007/ir-growth-or-size；plain 全 success），`ALLOWED_REJECTIONS` 收紧为精确 2 单元；成功改拒绝、拒绝改成功、缺 repeat、错 stage、环境/预算 stage 等合同负例与独立 v1 变异均被拒绝。`check-contracts.py` 改为 dispatch-only 校验（4 个 workflow 负例），重生成 contracts/workflow-contract 日志并保留 push-era 旧日志，README 触发说明一致；ir-growth README SUB 精确为仅 `xiao_entry` 1/46（BCF/FLA 46/46）。独立重跑 `verify-macos-deep-cfg.py --receipt macos-deep-cfg-v1`（13 builds 11 success 2 rejected，输出 JSON 与归档一致）、`check-contracts.py`（exit 0）与 probe `--self-check`（exit 0）均通过；旧证据未改写，未改产品代码。无新问题；残余高阻断仍为 R2/R3/R5，中残余为 R4/R7/R8；verdict 仍 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`，23E 继续阻断。详见文末。

> **最新 23C-IR-GROWTH-64M / macOS DEEP-CFG 复审：HEAD 47a90d5b（2026-12-17）**。WSL 真实 `ir-growth-or-size` 拒绝（input 660,923B → 诊断 final 67,108,923B=64MiB+59B、101.54×≤128×、校准 identity 哈希一致）与 macOS arm64 deep/adversarial CFG 运行 `49893736704`（13 builds：11 success / 2 rejected，artifact 与导入 v1 逐字节一致）均限域可信；Windows 因 CRLF raw 触发 `.ll` 大小守卫返回 `time-or-memory-budget` 并如实记为未命中目标 stage。新增 C10 medium（deep CFG 允许拒绝集合过宽/无逐样本期望）、C11 low（push 移除后本地 contract/README 过期）、C12 low（ir-growth README SUB 措辞）；均不阻断当前导入证据，但不改变整体阻断。verdict 仍 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。详见文末。

> **C4/C5关闭复核：HEAD 338a7699（2026-12-16）**。C4/C5已closed：三份文档精确区分非布尔`budget_limited`（`X11-CLI-OBF-008`/inconsistent-transformation-record）、缺失键走既有`ran`分支与其它失败关闭；`verify-v6.py`改为逐函数重算零候选计数并与摘要断言（-sub SUB 23；三 pass SUB 23/BCF 1/FLA 0），移除常量字段，独立重跑通过且产物与归档一致。未见新产品缺陷；verdict仍restricted_23c_continuation_23d_documentation_only，full_23b_acceptance=false、full_23c_acceptance=false、release_authorized=false。CI已核实；残余阻断不变，详见文末。

> **最新C1增量：HEADf3453eea（2026-12-15）**。C1已closed：独立重跑96预算拒绝变异、9 verdict合同，并模拟main预算失败保存partial，均符合严格期望。其余R状态与阻断不变；verdict仍restricted_23c_continuation_23d_documentation_only，full_23b_acceptance=false、full_23c_acceptance=false、release_authorized=false。没有新macOS运行主张，详见文末。

> **最新23C复核（2026-12-15）：HEAD3545b359**。128×批准与实施一致，仅限受信本地固定候选编译测试，不构成发布授权。R1/R6/R9/R10 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains。新增C1 medium：语义探针允许部分成功格退为预算拒绝仍complete。结论restricted_23c_continuation_23d_documentation_only；可准备限域23D文档，23C继续补证，不能完整签收23B/23C或进入23E签收发布。详见文末，本页旧轮结论保留历史含义。

> **最终证据增量：仓库/证据提交9186704d，产品代码9dfe8a67**。macOS run49233884665已核验为success及107条有限产品记录；不再是pending。R1/R6/R9/R10 closed；R2/R3/R7/R8 partially_closed；R4/R5 remains。仍restricted_handoff_to_23c，可进入23C整改补证，full_23b_acceptance=false、release_authorized=false。以下各轮历史不覆盖文末最终增量。

> **最新复核：7008ecc901792957c2778c97235a716113fd9f2c**。R1/R6/R9 closed；R2/R3/R7/R8 partially_closed；R4/R5 remains。结论仍 restricted_handoff_to_23c，完整23B签收与发布授权均 false。macOS run49229234999 仅按中枢给定 pending，不计通过。详见文末本轮增量；以下旧状态保留历史含义。

> **最新：23B-2 / HEAD `2c7fc8eb8f363d55c26e905e37d8da12b9a3cbcb`**。R1 closed，R2/R3 partially_closed，R4/R5 remains；新增 R6 high（已用固定 lld 复现脚本 -l 解析与绑定不一致）、R7 medium（TAPI 仅前缀准入）、R8 medium（无界库存/脚本处理）、R9 low（rustc 标记解析不严格）。结论仍 restricted_handoff_to_23c；full_23b_acceptance=false，release_authorized=false。Windows/Linux 有新增真实 CLI FLA quick 成功证据；macOS run `49217932087` 仅按中枢给定 **pending，不计通过**。以下历史段落不覆盖本轮增量，最新判断见文末。

> **同会话增量复核（2026-12-14）**：当前 reviewed_head 为 `cf32c3ddf38f1a3ad0983389777fa5b0ffab610c`，复核 `a5a4054d506ec3c5fdd9948d52a6df3341070cc5` 与 `cf32c3dd`。结论仍为 **restricted_handoff_to_23c**，full_23b_acceptance=false、release_authorized=false。R1 closed；R2 partially_closed；R3 partially_closed（受信本地范围内书面接受残余 high，并非技术消除）；R4/R5 remains。最新详细判断见文末“同会话整改复核增量”；下文原审查段落及行号保留为 dc030c73 历史，不应当作当前未整改代码。

日期：2026-12-14。审阅者：本次独立 Codex 23 复审会话；未参与此前实现，不代签具名法律/发布责任人。审查 HEAD `dc030c73de1c7fe6f48a68c5eb88188da77d92ff`，开始时工作区干净。仅新增本 review 目录，不修改产品、测试、契约、锁或 registry，不 commit/push。

**结论：受限交接，可进入 23C 补证与整改；不能无条件签收 23B 完整退出，更不能发布。release_authorized=false。** 未发现统计补丁直接改变变换算法的差异；发现一个确定的辅助输出错误处理缺陷，以及链接身份和可变工具目录的高风险边界。原有来源 high 风险仍只在固定 23B 候选范围内被接受。

机器报告：[review.json](review.json)。独立重算：[verification.json](logs/verification.json)、[输入摘要清单](logs/inventory.json)、[可重跑脚本](logs/audit.py)。脚本读取/解析 196 个来源及证据文件；此行为不等于逐文件法律来源签收。未重新编译产品或执行破坏性故障注入；下述复现是代码路径可达性描述，不能冒充本次真实端到端运行。

结束时发现外部并发修改：core/rust/crates/xiao-codegen-llvm/src/lib.rs 增加一行文档注释，obfuscation/tools.rs 增加四行字段注释；git diff 已核对为纯注释，本会话未修改或恢复它们。结论基于上述 HEAD 的实现逻辑及本次读取的证据，不能解释为工作区全程无人修改。

## 1. 统计补丁与来源身份

六个修改文件为 BogusControlFlow.cpp、Flattening.cpp、Substitution.cpp、ObfReport.cpp、include/llvm/Transforms/Obfuscator.h 和 ObfReport.h。增量为候选只读遍历、完成点计数、预算截断标志、线程局部状态及报告接线；未见 RNG 调用、IR 写入、PreservedAnalyses、pass 选择/顺序或原预算分支修改。检查了本地物化源码的 collectFromBlock/shouldSubstitute、canObfuscateBlock 与完成点上下文；新增遍历不消费随机数。额外内存分配、遍历和报告会有耗时/内存成本，不能据“只观测”推定性能不变。

补丁 SHA256 `59848628553611302b3f3517b2670538698e99ebe2517389e9d236c1f8e5e329`，先 CMake 补丁 `f54a85cd868fb7717d25e1a6ca3d8bac07d86aeefbcb05634dd78cc321ae6c2b`，后 observation。固定 commit `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1` / Git tree `c18e4bc9fc2b770f7957dbbedddb15b32c7910ed` 不冒充补丁后树。

独立重算清单 SHA256 `7df20a09919dd8ad86fdc7f5bbcf6deebbfb54d9630d2a7620241aaa79e28c3e`、282 路径内容树 `4f5272bc396043942f33bb77617eb16d595a5b57ca01aa01e5c002d12014d3dc` 均匹配；D:/Temp/xiao-23b-observer-source3 的全部文件长度/内容摘要核对中，脚本对内容摘要全部匹配（长度由清单留档，未另断言）。严格 LF 应用后再显式物化 CRLF 是独立身份阶段，不是干净上游树；本次未重放 git apply，应用次序的执行证明来自既有 materialization 记录。

Windows/Linux 新旧固定插件各 28/28 个同输入、同 seed IR 字节相同，覆盖七集合×O0–O3。该样本 SUB 实际替换为零，故不能证明发生 SUB 替换时所有路径仍等价；macOS 没有同等新旧插件 IR 对照。本次核对归档布尔/摘要记录，未持有全部原始两套 IR 独立重算比较。补丁静态审阅通过仅限本增量；通用语义、安全或来源证明均未完成。

## 2. 失败关闭、身份与发布

实现为 verify → default<O> → 固定 sub/bcf/fla → verify → 计数与预算 → 禁 IR 优化机器后端 → 链接 → 内嵌身份读回 → 再次工具预检 → 同卷 rename。没有无混淆重试分支。每所选 pass 必须存在逐函数唯一记录且至少一次实际变换；budget_limited、未知跳过/覆盖缺失拒绝。main 启动 shim 单独排除，优化删除函数记录 removed-by-default-optimization；这仅记录删除阶段，并非逐函数删除因果证明。

独立域 xiao.obfuscation.v1；key 来自规范身份，含 seed/pass/O/目标、输入及最终 IR、core 字节、工具/插件/源码补丁和已解析归档内容。工具文件路径不进入 identity.files，源路径普通变化命中有实测。命中仍重跑 opt，读取成功记录、EXE/map 摘要与内嵌身份，走 staging 校验；不是全管线免执行缓存。未混淆旧 EXE 无该域身份，不可命中。

EXE 唯一原子发布，旧目标不预删；成功缓存目录在发布后整体 rename。Windows 锁定目标真实失败证明旧字节保留；不等同于三平台并发、中断或断电持久性。可选 IR 在发布后写，但错误被吞，见 R1。工具前后摘要检查和 env_clear 降低误加载风险，但不是签名授权，也不封闭校验与使用之间的可变路径窗口，见 R3。

真实产品证据涵盖缺插件、坏摘要（不是实际错误 ABI 加载）、零生效、预算；Windows 另有锁定发布。真实 opt 的缺注册、abort、非法 IR 探针及资源子进程单测确有独立进程，**没有走产品接纳配套故障插件后的完整入口**。缺/错 opt 有历史拒绝材料及核心预检；ABI/架构/CRT/RTTI/EH主要靠固定字节与构建记录绑定，并无逐类真实错误配套加载证明。staging、后端、链接和发布全故障/无成功缓存矩阵不齐。

## 3. CLI、协议及平台实测

parser 与核心双校验：原生 build、三个精确开关去重固定顺序；seed ASCII 十进制字符串，拒绝 0/溢出/孤立/重复，不经 Number；非法形式/非原生入口有拒绝路径。无配置走既有构建，不查 opt；未发现环境隐式开启。协议 null 保留为非法请求。公开成功摘要不含 seed/路径，错误清空第三方文本/details；这不等于对所有 CLI 调试/外部日志出口做过动态泄露审计。

| 平台 | 普通基线 | 混淆成功 | OBF-008 | OBF-007 | 入口与限制 |
| --- | ---: | ---: | ---: | ---: | --- |
| Windows | 12 | 31 | 48 | 5 | 三样本全矩阵为核心/driver；windows-fix3-cli 另有真实 CLI 有限样本 |
| Linux | 12 | 31 | 48 | 5 | 产品协议/driver，不外推为完整 CLI 外壳矩阵 |
| macOS ARM64 | 12 | 27 | 48 | 9 | 真实 CLI 96 行，另 9 项 seed/cache/拒绝 |

所有归档混淆成功行 semantic_equal=true，所有拒绝行 old_preserved=true；macOS 还逐行记录无新 IR/成功缓存。Windows/Linux 三样本摘要并非每行都携带相同粒度的无缓存字段，不补写缺失断言。Runtime/额外链接输入变更后 miss、恢复 hit 的 Windows/Linux 六格材料已存在，不应继续笼统说“没有 Runtime 缓存实测”；全部工具/SDK/补丁配套重建后的成功 miss 仍缺。

macOS run [49156803838](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49156803838)，attempt 1、product-arm64 job 151216164069、HEAD `044c464e662967584a353de8213a38ee9dcb8c38`。公开页面核对 success、两 job 名称、HEAD 短值和 artifact 名称/API digest，与归档一致；未下载 ZIP，不能声称独立校验 ZIP。17 个已导入文件大小/SHA256全部重新匹配。插件 `b58f90a9f656b247c638508c9f290708bb0877ba6645e1c6f89c22ccb640b3a5`，manifest `06100c41bbf22695f84ef91685a4f0bc51eeda268616d14d6d0aa8a6dc81d821`。当前仓库 macOS 模板仍为 requires-controlled-build，只有受控生成清单再编译的该 run 证明成功，不外推为本地模板已 ready。远端 HEAD 与当前 HEAD 不同，当前树证据适用性仍需后续变更差异核对。

23A Windows/Linux/macOS 各 96 行有限语义与 Linux/macOS 低 Runtime/effect 材料保留；Linux HTTP/显式 close 32 行不能外推三平台 HTTP/TLS/取消/drain。23A 五次运行不是五次独立编译，旧插件不能替代 observer 产品证据。source-delta-review 内“macOS 未执行”等历史文字须连同更新入口阅读，不能单独引用为现状。

## 4. 发现与风险分级

**R1 / medium / 确定实现缺陷：辅助输出失败静默成功。** obfuscation.rs:571 `let _ = fs::write(path, final_ir)` 忽略错误；协议仍 published=true/exit 0。最小复现：可成功混淆的 FLA 样本，--emit-llvm 指向已有目录或不可写路径；EXE 发布成功后 IR 写入失败，调用方无“EXE 已发布、辅助输出失败”提示。写入中途失败还可能遗留截断 IR。违反冻结第 5 节；不应回滚或谎称 EXE 未发布，需明确部分成功语义并清理失败辅助物。本次静态证明，未运行该注入。阻止完整 23B 签收。

**R2 / high / 条件性身份与缓存缺口：按名链接输入不绑定实际内容。** tools.rs link_identity 对 -lfoo 只记 argument，不解析文件/摘要；固定 manifest 也不等于所有系统 SDK/CRT/库内容闭包。最小复现设计：相同 core/IR/Runtime/清单，改变固定搜索位置中某个按名解析的库而保持名称，再重建；身份可能保持不变并命中旧 EXE。需先确认该库未被 manifest 其他条目覆盖；本次不宣称已实际伪造 cache hit。受控 23B 固定宿主可限制暴露，但不能签收“全链接输入/SDK变化均失效”。发布前必须补闭包或拒绝无法解析的按名输入，并补成功重建 miss 证据。

**R3 / high / 条件性供应链边界：校验后使用仍依赖路径不可变。** preflight 按路径读取摘要，随后 opt/加载器/clang/链接器再打开文件，发布前再次校验不防临时替换后恢复；Runtime/link inputs 在 identity 后也未统一冻结快照。可达条件：同用户或其他具备写权限者能在构建期间替换工具/依赖/归档。最小复现设计：第一次摘要通过后替换，工具读取后恢复，在发布前检查通过；记录身份可与实际执行内容分离。未执行攻击；不是恶意插件沙箱。固定只读受控目录是冻结前提，但产品未验证/强制该前提；签名与信任根也未齐。阻止分发安全签收，候选仅能在外部保证不可变目录的隔离环境继续。

**R4 / medium / 验证缺口：真实配套故障与全物料缓存矩阵不完整。** 各平台仅摘要拒绝不能证明错误 ABI 加载后收割；独立 opt 故障插件不是产品端到端。需以正式受控测试构建身份接纳故障物料，验证非零、旧 EXE、无公开 IR/成功回执/成功缓存及子进程收割。禁止增加任意插件生产覆盖后门。本项阻止宣称完整失败关闭矩阵通过。

**R5 / high / 已接受残余来源风险，不是新侵权结论。** 282 文件中 236 来源不可证；46 内容对应不等于授权，来源独立签收仍 0/282。统计清单更新无误，但不能补出上游作者/NOTICE 授权链。星崽 2026-12-13 接受仅固定 23B 隔离候选；GPL/新未知依赖继续拒绝。根 README/计划披露保留鸣谢与 Issues 联系，不等于取得许可。正式签名包/完整递归源码与静态依赖许可闭包、最终来源复核仍阻止发布。

## 5. 23C 交接条件与未覆盖

先修 R1 并验证已发布 EXE 的明确部分成功回执；对 R2/R3 给出可执行的闭包/不可变工具与链接输入方案，确认候选环境条件。保留所有预算/零生效拒绝，不为“全绿”放宽。随后补真实配套故障端到端、全物料缓存、并发/中断/锁定/辅助输出失败矩阵，以及有实际 SUB 命中的低 Runtime 专属样本与最终机器码判据。

IR ≤50×/64 MiB、300 s、1 GiB 仅临时候选。Windows Job 是提交内存限制，Linux/macOS采样存在间隔；不签严格瞬时 RSS/整个编译器内存上界。未跑正式五次冷编译性能、HTTP/TLS/取消/drain/close/资源归零、全 B8 回归、断电恢复、跨目录全物料复现、签名后包复现及发布信任根/吊销。混淆只增加逆向成本，非安全保证。允许进入 23C 不解除任何发布阻断，也不扩大来源风险接受。

## 同会话整改复核增量：cf32c3dd

本轮开始工作区干净，HEAD 精确为 cf32c3dd；独立阅读两个提交实际 diff、当前实现、接受记录及验证材料。没有修改产品、测试、冻结文档、ABI、registry、根 README 或既有接受记录，不 commit/push。实现者文档中的通过数/“已修复”均不是本轮判断的独立依据；本轮重跑日志见 [codegen](logs/reassessment-codegen.log)、[driver](logs/reassessment-driver.log)、[CLI](logs/reassessment-cli.log)，检查/输入摘要见 [reassessment.json](logs/reassessment.json)。原 logs/verification.json 与 inventory.json 仍代表首轮，不覆盖其历史含义。

### R1：closed，采用拒绝辅助 IR 的范围收紧

当前 parser 的 parseBuild 在规范解析 pass 后，对任何非 null llvmIrOutput 返回 OBF-009；独立于目标是目录、只读文件、EXE 同路径或不存在路径，尚未进入 executeBuild 的工具发现。driver prepare_build 在配置反序列化之后、build_toolchain/clear_activation/源码编译之前，同样拒绝 llvm_ir_output。后端 obfuscation::build 在规范配置之后、preflight/Staging::new/opt/发布之前调用 reject_auxiliary_output；NativeBuild::build 经 lower_program 后进入该分支，故直接 API 的非法程序/非法配置可能先报自身错误，**不能宣称所有无效请求一律优先 OBF-009**，但不会因此启动工具或覆盖产物。

普通 link_module 的 IR 写入分支不构成混淆绕行：有 obfuscation 时在函数入口已转入混淆专用分支；内部 staged 请求明确 llvm_ir_output=None。原发布后 `let _ = fs::write(path, final_ir)` 已删除。未发现混淆请求保留辅助 IR 却继续发布并报成功的可达路径。

本轮 driver 测试用无效源码、缺工具，实际 dispatch 请求目录/只读目标，得到 OBF-009，旧 EXE 和只读 IR 字节不变、目录仍在；CLI parser 拒绝测试通过。后端测试实际调用拒绝 helper 并验证原字节，**不是完整 public NativeBuild::build 端到端测试**；后端直接 API 的前工具拒绝由调用图和实际分支位置确认。此前实际 CLI/core 拒绝 JSON 作为补充归档，不升级为本轮再次真实 CLI 进程注入。关闭的是原确定缺陷；辅助输出目前为不支持，不是实现了多文件事务。普通不混淆 --emit-llvm 入口仍保留。

### R2：partially_closed，内容绑定核心已实现，完整接纳/缓存证据仍不足

实际代码不再仅记录 -l 名称：resolve_library 在固定显式目录搜索平台格式，canonical 路径去重后必须恰有一个，缺失/不同文件多义返回 OBF-003。同一 canonical 文件经两个 symlink 命中视为一个物料，不是两份不同内容；这与内容绑定目标一致。link_identity 同时登记原有序 argument 与所选文件 SHA256，返回 resolved_args，混淆 staged.toolchain.native_static_libraries 被替换为绝对路径，不再让链接器按该 -l 名称二次搜索。显式输入必须绝对路径，可读且可摘要；Runtime/HTTP 归档也校验内容；发布前重算有序输入身份并比较。key 序列化整个身份，因此实际内容改变会改变 key。

SDK/CRT 目录按有序目录的文件名/内容摘要全量入身份，不把目录绝对路径加入内容 key；空目录列表拒绝，嵌套目录、无法枚举/缺路径/无法读取拒绝。目录清单本身不证明链接器实际读取了所有这些文件，只提供保守库存绑定。显式或所选库的文本脚本、thin archive、TAPI stub、未知格式拒绝；普通 ar 成员扫描 bitcode 后拒绝 LTO。该检查不是完整对象/归档验证器（例如损坏但带原生 magic 的输入可能到链接阶段才失败）；未见因此绕过错误而发布的证明。库存内未被选取的脚本只被哈希，不等于全部库存文件均经过 reject_lto。

混淆链接独有 -nostdlib，COFF 独有 /NODEFAULTLIB；此前混淆路径额外按名补 bcrypt/advapi/resolv 的代码被禁用。缺显式启动/CRT 物料应链接失败，不能据“返回失败”视为功能成功；这也意味着旧成功矩阵不能代表当前新参数成功。-nostdlib 并非拒绝开关，而是抑制隐式启动/默认库；/NODEFAULTLIB 抑制 COFF 默认库指令。本轮静态确认参数分支，**没有三平台真实链接 trace/依赖闭包和默认库负例注入来证明所有隐式/传递依赖均已覆盖**，不将直接链接内容绑定外推为完整动态加载供应链闭包。

现有新增测试实际覆盖唯一库解析/内容摘要变化/多义，以及脚本、thin archive、文本 stub 拒绝；没有测试完整 link_identity→key→实际 linker argv→成功 miss/hit 的闭环，也没有目录库存、-nostdlib、/NODEFAULTLIB 的完整集成负例。当前 Linux/macOS 仓库清单缺 link_directories，直接按它们构建会在 link_identity 返回 implicit-sdk-search-unbound；macOS 旧受控生成清单也没有该字段，不能宣称整改后已成功。Windows 清单有目录但未复验新的全链接成功路径。本轮不能证明所有 R2 要求已经可用且一致，故保留 high 残余并标 partially_closed，阻断完整 23B 签收。

普通构建的路径未进入 resolve_library/库存哈希，run_build_command 对非混淆直接 return 既有 run_command；-nostdlib、/NODEFAULTLIB、取消按名默认库均受 obfuscated_backend 条件保护。独立全库/CLI单测未发现普通分支回归，但并非三平台真实普通构建回归矩阵。

### R3：partially_closed，接受记录与实现一致，残余 high 未消除

逐项核对 [r3-acceptance.json](r3-acceptance.json)：接受者为“星崽（发布责任人）”，授权由本会话转达；仅本地受信主体控制构建机/工具/插件/依赖/输入，明确排除远程、多租户、不可信目录；只接受校验与执行间替换恢复风险，不放宽 R1/R2，不授权发布。当前用户再次明确该署名的转达关系，本复审仅记录与实现一致性，不代签，不修改接受记录。

require_immutable 首先 canonicalize，缺路径不被接受；Linux setuid/元数据异常等不在豁免 stage 内仍拒绝；仅 mutable-tool-or-link-input / immutable-package-proof-unavailable 被接受为证明局限。最终 file_digest 仍拒绝不可读文件。Windows/macOS 可写性证明不足允许继续，是该受信环境政策下的恢复入口，不再是先前无条件 OBF-003。工具每次执行前后 recheck，后端调用前后哈希，发布前 preflight 与链接输入重算均保留；本轮替换观测测试确认执行前变化返回 OBF-003。

tools.identity 新增 environment_assumption=`23b-trusted-local-r3-accepted-v1`、path_protection=`best-effort-not-immutable-execution-proof`，各工具记录保护结果；独立基础域仍是 xiao.obfuscation.v1，**不是把主 domain 改名**。新增策略字段参与 key，可区分旧缓存身份。R1/R2 拒绝与内容绑定未因接受删除。

入口没有技术手段辨认“本地/远程/多租户”，没有强制部署模式开关；适用性依赖运行者遵守书面受信环境前提，不能称为代码已自动阻断远程调用。前后哈希也不能证明执行字节不可变或发现替换后恢复。接受后的条件性推进成立，技术风险本身 remains high；本项不再单独阻断满足接受前提的 23B 候选试验，仍阻止向非接受环境或正式分发无条件推广。

### cf32c3dd：夹具最小修复，macOS 未计通过

该提交产品进程监控代码、1 GiB/300s 限额、20s 测试 deadline、OBF-007 断言和退出码均未改。仅在 budget_fixture 移除每 MiB 分配后的 1ms sleep，1200 MiB 逐页触碰分配保持原量；分配后增加至少 8s 循环重触页面与 black_box，50ms 休眠降低忙转，扩大可采样越限驻留窗口。内存数量并未降低，也未把失败改成 ignored。两个 ignored 函数是父测试显式启动的子进程夹具。

本轮 Windows codegen 全库 78 passed/2 ignored，含父测试真实预算子进程；先行混淆子集为 16 passed/2 ignored。完整库中父测试短时间完成，结合 Windows Job 内存上限有实际 OBF-007 拒绝证据；既有独立驻留日志 8.35s 支持夹具无监控时不立即退出，但该日志不是本轮 macOS 实测。父测试统一匹配 OBF-007，不单独断言内存 reason，慢机上也可能因20s timeout通过，故 **不能只凭该测试绿断言 RSS 分支在所有平台都已覆盖**。8s 驻留也不提供 macOS 压缩/采样压力下的必然通过保证。修复合理，仍需 macOS 实际日志确认内存分支与收割。

macOS `49196489860` 失败/flaky 由中枢给定背景及归档夹具修复材料说明；本轮未独立获取其完整远程日志。**macOS 新 run `49198516881`：仅按中枢给定，进行中；未查询、未推断或计入通过。** 首轮 macOS run49156803838 保持历史成功，不能替代当前 HEAD 的结果。

### 保留阻断与新结论

R4 remains：当前 R2 加严后成功构建尚未复验，全部工具/SDK/CRT/Runtime/补丁物料成功 miss/hit、产品接纳配套故障插件后的端到端矩阵、逐类 ABI/CRT/RTTI/EH、并发/中断/断电仍缺。R5 remains：236/282 来源不可证、来源签收0/282；R3 的环境接受不扩大来源接受，更不代替签名、许可与发布复核。

结论仍 restricted_handoff_to_23c。R1 已闭合；R2 内容绑定实现有实质改善，但在新成功/缓存/默认库边界证据到齐前不可完整闭合；R3 以明确受信范围接受残余风险，不能记作技术修复。HTTP/TLS/取消/drain、正式性能/资源基线、有效 SUB 与最终机器码判据、签名来源闭包等原缺项不变。full_23b_acceptance=false，release_authorized=false。

## 23B-2 当前 HEAD 独立复核增量

本轮当前 HEAD 为 `2c7fc8eb8f363d55c26e905e37d8da12b9a3cbcb`，对照父提交与当前实现，另确认上次报告由 `b205e1de` 提交；review.json 保留首轮和 cf32c3dd 轮快照。开始工作区干净，本轮仅写 review 报告/核验日志，未改产品、冻结或接受记录，不 commit/push。

### CLI rustc 探针

index.ts 新调用受 `command.obfuscation !== undefined && runtime_library !== null` 保护，普通构建不调用、不更改原 native_static_libraries 请求字段。选择已发现的 rustc，以无 shell execFile 在独占 tmpdir 编译固定源码 staticlib，参数为 --crate-type=staticlib、--print=native-static-libs、--target、-o；当前三种批准宿主的 triple 与 ProtocolClient 使用 hostTarget 一致。它硬编码 OS→架构映射而不是复用 hostTarget：不支持的 Linux ARM64/macOS x64 等不宜据此外推，核心固定 host 准入仍应拒绝。未开启额外优化/自定义 rustc 参数，探测用于获得平台 Runtime 系统库清单，不是重新证明现成 Runtime 的构建 flags 身份。

探针缺 rustc、非零、30s timeout、1MiB 输出上限、空清单/非法 token 均抛错，executeBuild catch 将混淆错误稳定映射 OBF-003/固定中文，不回显第三方 stdout/stderr 或临时路径；finally rm 清理源码和产物，成功/失败/空清单单测独立重跑通过。取消信号未传入新探针，execFile 超时并非完整进程树收割证明；本轮不签取消/探针子进程泄漏全覆盖。传入 env 为受信本地调用环境，不是固定工具清单沙箱；rustc 本身未进入工具 SHA256 清单，最终 native 库实际字节绑定提供后续防线，不能把 rustc 探测说成已通过固定供应链验证。

**R9 / low**：parseNativeLibraries 使用 includes 找第一行标记，没有锚定 canonical rustc note，也没有拒绝多个冲突 marker。例如 `unrelated text native-static-libs: -lc` 会被接受；空列表不会被接受，token 白名单不允许路径、@、额外未知开关，故不是任意参数透传。受信 rustc 假设下风险有限，但“拒绝伪造/多义输出”的断言不足。建议唯一、完整行解析并测试冲突行；不单独阻断候选推进。

### 核心链接绑定与 R2 进展

native -l、MSVC name.lib、/defaultlib:name 正规化后解析，保留顺序/重复；解析结果以绝对文件名传给链接器，同优先级不同 canonical 路径拒绝，缺失拒绝。Windows 大小写由实际文件系统解析，/nodefaultlib 与未知开关不进入 library_name 支持集合。直接存在的相对 .lib 路径保守拒绝，避免相对当前目录文件冒充固定库。canonical 同一文件去重合理，不等于接受两个不同物料。

新增 GNU 脚本严格语法实际允许：块注释、单个 GROUP 或 INPUT、最多一层 AS_NEEDED，另有精确 OUTPUT_FORMAT(elf64-x86-64) 前导例外；不接受 SEARCH_DIR/OUTPUT/TARGET/INCLUDE/PROVIDE、赋值、变量、通配符、-l:、相对目录路径。相对纯文件名在全部清单目录找唯一 canonical；绝对路径直接读取，**不要求属于清单目录**，绝对路径内的 `..` 也未禁止，但读取的是该实际解析文件且参与递归哈希，不能误写为“所有绝对引用都必须在清单根内”。32 层引用深度和 canonical 活跃栈防环，thin archive 经 reject_native 拒绝。不是全 GNU 语法实现；脚本仍原样传给链接器，其内部引用没有重写为已绑定的绝对路径。

**R6 / high / 确认的新不一致，阻断完整 R2/23B 签收**：resolve_library 先遍历所有目录找 .so，再找所有 .a；固定 lld 对脚本内 -l 按目录顺序查找，先目录里的 archive 可以胜过后目录的 shared。本轮在 WSL 用当前 manifest 的固定 ld.lld/clang/llvm-ar 和临时无害文件独立复现：目录 A 有 libreview.a，目录 B 有 libreview.so，脚本 GROUP(-lreview)，-L A -L B；`--trace -u review_symbol` 实际读取 **A/libreview.a(item.o)**，绑定策略却选择 **B/libreview.so**。见 [复现脚本](logs/23b2-link-search.py)与[实际日志](logs/23b2-link-search.log)。临时文件自动清理，未改系统工具/库。首次无未定义符号时 trace 为空，不能作结论；最终加显式符号需求后获得上述真实选择记录。

对顶层 -l，因为已改绝对路径，这个优先级差别是产品固定选择规则；但对**仍保留在原脚本内的 -l**，它导致逐引用 identity 与实际链接物料不一致。库存哈希覆盖清单目录内普通文件，降低了直接字节变化漏记风险，不能修复实际选择了另一个脚本时其清单外递归依赖未被 visit 的问题。尚未复现完整产品缓存错误/安全利用，不能把这一条件风险写成已成功攻破；实际 lld 搜索差异本身已确认。建议把脚本引用物化成绝对绑定计划或严格对齐实际搜索并验证 argv/trace，且覆盖跨目录 .a/.so、脚本相对目录/CWD、默认搜索路径。当前 quick 的固定 WSL 库集成功不能证明所有允许输入的一致性。

### TAPI 准入与接受边界

用户本轮授权明确允许 macOS TAPI .tbd 作为内容绑定输入并披露系统 dylib 残余。实现确实哈希完整 stub 字节并将顶层输入作为绝对路径；identity residual 明确写“install-name system dylib not hashed; relies on OS and trusted local assumption”，没有声称实际系统 dylib 字节闭包完成。该有限接受不等于来源/签名发布接受，原 r3-acceptance.json 未改。

**R7 / medium / 准入验证缺口，阻断 TAPI 边界签收**：bind 只做 `bytes.starts_with(b"--- !tapi-tbd")`，不校验扩展名、平台、合法 tag/YAML schema、架构/target、install-name 是否系统路径；`--- !tapi-tbdNOT_A_SCHEMA` 加任意文本也走接受分支，GNU 严格脚本语法被绕过。现有单测只证明前缀样本被接受并记录 residual，不证明是合法 TAPI。实际链接器可能拒绝非 TAPI，因此**未证明非 TAPI 文本成功发布**；问题是产品将未验证文本标成“系统 dylib”接受边界，超出了仅接受合法 macOS 系统 TAPI 的可证明范围。应限制宿主/输入种类，验证 schema 与 install-name 范围，或以受控合法 stub 清单明确准入；不能由首行前缀推断系统信任。

### 启动顺序、清单和发布前复核

Linux before=[Scrt1.o,crti.o,crtbeginS.o]，after=[crtendS.o,crtn.o]，绝对路径固定为 WSL GCC15 与 x86_64-linux-gnu 目录。生成对象→before→Runtime/HTTP→rustc native/extra→after；各组 bind 后入 before/after 身份，发布前 link_identity 重算包括这些组和递归依赖，-nostdlib 保留。Windows before/after 空，原 native 顺序不动，extra link_inputs 按清单顺序追加 legacy_stdio_definitions、vcruntime、ucrt、bcrypt、advapi32 绝对 .lib；每项实际内容进入身份，不只哈希名字。/NODEFAULTLIB 保留。尚无完整默认库指令/归档成员/所有平台加载传递依赖证明。

macOS prepare 由 xcrun --show-sdk-path 获取实际 SDK，写 SDK/usr/lib；逐项 is_file 检查 crt1.o/crti.o/crtn.o，存在才按 before/after 加入，缺失不猜测。startup-object-probe.json 记录 SDK、每个候选路径、exists、存在时 SHA256 和分组；finalize-probe 的 rglob 物料清单会包含该文件，具备审计结构。这里没有硬编码 runner 临时路径，也没有声明旧 SDK 必然有 crt。**本轮没有实际 macOS startup-object-probe.json 实物**，只有生成逻辑，不计真机存在性/链接通过。对 Linux 路径一致性的证据是实际 quick2 与 EXE 身份摘录，不能外推别的发行版/GCC版本。

directory_identity 仍仅从显式 manifest 目录开始，现递归真实目录且排序，symlink 目录不递归、symlink 常规文件哈希解析后字节；普通特殊文件拒绝，symlink 到缺失/目录/特殊目标可能被跳过，不属于完整目录对象身份。实际选中的文件还由 bind 另读/哈希，不能把“跳过符号链接目录”说成“全闭包证明”。

**R8 / medium / 资源边界未闭合**：库存递归没有深度/条目/累计字节预算，文件整体 fs::read；脚本虽有32层深度却无全局引用节点/字节预算，重复分支可重复遍历。路径准入不确保 regular file，直接脚本绝对引用特殊文件存在阻塞读取可能；本轮未创建特殊文件/未执行阻塞复现。以上同步工作不由 process::run deadline 中断，之后的 deadline 检查只能延后拒绝，不能证明300s一次构建硬上界。受信本地前提限制恶意输入，但真实大 SDK 库存成本仍要测量；建议特殊文件明确拒绝并为库存/脚本计量限额。这不应被写成性能已验收。

### 实际证据和独立复验

独立审查 probe-cli.py：确实 subprocess 启动 bun/main.ts 的 xiao build，随后运行 EXE，比较 plain 的 stdout/stderr/exit，读取内嵌身份和 seed/cache，失败预置旧 EXE 并检查无新 IR/成功缓存。windows-23b2-quick2/quick3 与 linux-23b2-quick2 均 scope=actual-xiao-build-cli、complete=true、17行；本轮逐字段重算三样本 FLA 的完整输出/退出码相等、identity_readback=true，同 seed 完整EXE相同/hit、seed2/max不同/miss、源码变更miss/恢复hit，拒绝旧字节/无新IR/缓存断言均一致。不是只采信 complete 字段。摘要不保留每次原始 argv/进程日志，不能独立从摘要证明所有进程真的执行；脚本实现、分平台 core/Runtime摘要及已有执行记录构成有限证据，本轮未再跑会改插件的 quick 故障注入。

linux-23b2-link-identity.json 的 before=3/after=2，gcc_s/libm/libc 下均有实际引用摘要；exe SHA256 与该次 quick 控制流产物的关联由归档摘录说明，本轮没有重新从原 EXE 读回/逐项拿系统文件重哈希，不能称重新验证整个系统库闭包。该证据弥补“没有成功构建”的前轮缺口，**不弥补 R6 的通用搜索一致性缺口**。

本轮独立跑 Windows Rust 混淆相关 **20 passed/2 child fixtures ignored**，TS native-libraries+parser+commands **31 passed/273 assertions**；见 [Rust 日志](logs/23b2-codegen.log)、[TS 日志](logs/23b2-ts.log)、[核验摘要](logs/23b2-verification.json)。普通构建新增逻辑受条件保护且这些测试通过，不外推三平台完整普通构建回归。quick 仅三样本O0 FLA及seed/cache/拒绝，不升级为多pass或O0–O3全矩阵；budget 的 bcf+fla 拒绝仍为拒绝。

macOS 产品探针 **run49217932087 / HEAD2c7fc8eb：pending**，只按中枢本轮给定状态，不查询或推断完成，不计通过。此前 run 的成功不能替代本提交 TBD/启动对象/nostdlib 真机结果。

### 新状态与建议

R1 closed（未放宽辅助IR拒绝）；R2 partially_closed（Windows/Linux CLI成功路径及内容身份有新证据，但 R6 high 搜索不一致阻止关闭）；R3 partially_closed（受信本地书面接受继续有效，非技术消除，TAPI系统dylib残余按本轮授权披露）；R4/R5 remains。新增 R6 high 为明确整改项，R7/R8 medium 分别阻断相应输入/资源边界签收，R9 low 建议收紧。

保持 restricted_handoff_to_23c：可继续受限整改/探针，不是完整23B验收。先修脚本绑定与实际搜索一致性、明确合法系统TAPI准入，再补macOS结果和全物料cache/接纳身份后故障端到端。HTTP/TLS/取消/drain、多pass/三平台完整矩阵、正式性能、签名/来源许可/断电并发发布仍未闭合。full_23b_acceptance=false、release_authorized=false；不发布，不扩大236/282来源风险接受。

## 7008ecc9 同会话复核增量

本轮独立检查当前 HEAD、实际代码与归档原始日志。开始工作区干净，只更新 review；上轮提交733d4855中的报告历史保留。没有改产品/冻结/接受记录，不commit/push。本轮 Windows 混淆相关 Rust 27通过/2个子进程夹具ignored，TS三文件31通过/275断言；见 [Rust](logs/7008-codegen.log)、[TS](logs/7008-ts.log)、[核验记录](logs/7008-verification.json)。未重新运行会改插件的quick故障注入，不将摘要核验称为本轮完整CLI重新执行。

**R6 closed（已报告的搜索优先级缺陷）**。实际 resolve_formats 现按目录→格式层级循环，第一个目录的.a胜过后目录.so；同目录同层多个canonical路径拒绝。跨目录遮蔽改为与实际链接器一致，不再称多义。归档r6-lld-trace.log及link-plan-fix-lld-trace.log直接打印Rust binder所选路径与固定lld trace，均选a/libreview.a，后者还执行归一化计划并得到同样trace。本轮核对实现及测试；未把上一轮Python脚本硬编码的旧选择当作新binder复验。固定SDK测试有明确#[ignore]，默认无SDK不会执行硬路径测试；单独 --ignored --nocapture 可重跑。只说明此测试不再因缺固定工具使普通CI必红，不能保证所有CI全绿。

toolchain混淆分支先用固定clang -###，link_plan要求恰一条全引号工具命令，canonical匹配固定linker；Windows只对打印省略.exe补扩展名，不放行其他工具。多工具/cc1、多条/无条、非法引号均拒绝。计划中的-L（分离/拼接）和/libpath:、-libpath:删除后，按manifest顺序重新加入固定根，随后直接调用固定linker。**不是最终没有任何-L**，是没有clang隐式目录。run_build_command对两步均env_clear，故LIBRARY_PATH/LIB/SDKROOT/DYLD_*不继承；cwd为各工具父目录，输出与实际输入来自绝对staging路径。两步共用构建deadline、进程组/Job预算及执行前后工具哈希，发布前仍重算工具和链接身份。普通分支仍调用原clang链接，不取计划。

裸-l、非绝对.lib/.a/.so/.so.N/.dylib/.tbd、defaultlib、框架常见入口、@响应文件被拒绝，已独立重跑其单测。扫描是黑名单而非完整linker option语法，**不能称任意计划参数都已验证**：arg.starts_with("-l")也会拒绝合法但以该前缀开头的选项，例如macOS的-lto_library；绝对库名检测也不区分选项值和输入，带.lib后缀的/out:参数可能被保守误拒绝。当前固定Windows/Linux quick证明它们实际固定参数可过；macOS ld64唯一命令、合法选项兼容性仍待真机。上述主要为失败关闭的可用性风险，未证明未绑定成功发布。本轮不签全部ld64选项已适配。绝对脚本引用仍可在清单根外读取并哈希，是既有允许子集而非本轮新漏洞，不凭此新增“未哈希”指控；仍不是完整受保护包闭包。

**R7 partially_closed**。粘连首行、NUL、非UTF8、>8MiB、缺版本/绝对.dylib install-name已拒绝，原前缀直接接受缺陷有实质收紧。但validate_tapi只是逐行trim/starts_with/any字段检查，不是YAML/TAPI解析器：缩进嵌套的tbd-version/install-name、重复冲突键、不支持的数字版本、非系统绝对路径以及其余任意文本仍可通过这些条件；并未限制macOS宿主或真实.tbd输入。可构造 `--- !tapi-tbd\njunk:\n  tbd-version: 999\n  install-name: /tmp/fake.dylib\n` 通过静态检查，不等于真实linker接受。未展示真实Apple SDK stub或本轮macOS运行结果，不能断言“严格校验已证明支持Apple SDK”；最终linker可再拒绝，未证明非TAPI成功发布。残余文本准确承认install-name系统dylib未哈希，但校验本身未证明install-name确属系统目录。需合法stub/字段范围判据与真机结果，保持部分关闭。

**R8 partially_closed**。实际新增库存20000条目/16层/2GiB累计读取；链接输入共用4096节点/512MiB累计读取/32层，使用同一build deadline，节点与64KiB读取块检查。库存digest流式SHA256，不为整个2GiB库存建字节Vec；条目JSON仍保留，预算限制其数目。regular-file检查先于读取，直接FIFO等拒绝，active canonical环拒绝；symlink目录跳过，选中文件独立检查，未宣称完整symlink闭包。没有新增线程。

2GiB是库存读取上限，归档记录本机四根约955074140字节；它不是把IR64MiB、增长50×、300s或子进程1GiB改成2GiB。可作为候选扫描限额，未有正式性能批准。deadline为协作检查，不中断单个阻塞系统调用。Budget::read仍把单个输入最多512MiB持有Vec；visit递归时父Vec存活，且reject_native又用无预算fs::read重新读一次同文件，故存在额外读取和内存峰值，不能说全部读取都已流式/计量或整个编译器严格≤1GiB。TAPI格式8MiB在完整read后才检查；GNU文本再构建clean/spaced/tokens，存在内存倍增。本轮没有OOM/越限端到端复现，作为未关闭资源边界保留。

**新增 R10 medium：预算诊断丢失**。collect_directory的read_dir映射中Budget::node失败先转io::Error，随后统一映射OBF-003/link-directory-read。因此在枚举时触发条目/截止时间上限，虽然失败关闭，却不保持承诺的OBF-007；读取块/深度等其他预算路径仍007。静态路径确定，无产品注入实测。需保留结构化预算错误并测试准确code/stage，阻止宣称预算错误矩阵已闭合。

**R9 closed（原输出标记解析问题）**。只匹配锚定canonical note且恰一条匹配，token白名单/顺序不变；重复匹配行与内嵌伪标记拒绝，异常/临时清理机制保留。空/无效标记不计为合法清单；并非验证第三方rustc行为可信。request.toolchain.versions.rustc通过driver复制后写入内嵌identity，随后序列化进key，确有缓存影响；只是版本文本，既非rustc二进制摘要也非独立来源证明。未将此前R3受信本地假设扩大为固定rustc供应链证明。

**证据**：独立脚本逐字段核对windows-link-plan-fix-quick.json、linux-link-plan-fix-quick.json，均实际CLI scope、17行、complete=true，三样本O0 FLA输出/错误/退出码/身份相等与seed/cache/拒绝保旧断言一致。link-plan-fix-validation.json明确CARGO_PROFILE_DEV_OPT_LEVEL=1、jobs=2、不修改仓库profile，分别列核心摘要，足以区分优化开发核心成功与未优化debug失败，不构成所有profile均可成功。两个debug-budget摘要均complete=false，首FLA为OBF-007/identity-resource-budget且保旧/无IR/缓存，未写成全绿。历史成功不能覆盖debug拒绝；300s没有放宽。quick不是全O级/多pass矩阵，完整全物料miss/fault仍缺。

R1 closed；R2 partially_closed，直接内容绑定/固定搜索较前轮进步，但TAPI/完整依赖与缓存/三平台证据仍缺；R3 partially_closed受信本地风险接受不变；R4/R5 remains；R6/R9 closed；R7/R8 partially_closed；R10 remains。结论保持restricted_handoff_to_23c，full_23b_acceptance=false，release_authorized=false。R10诊断与R7/R8相应边界阻止完整验收；来源236/282、签名分发、全故障/缓存、HTTP/TLS/取消/drain、正式性能及事务未完成。macOS run **49229234999 / HEAD7008ecc9 pending**，只按中枢给定，不查询/推断通过，不以旧run代替。

## 最终macOS与R10复核：9186704d / 代码9dfe8a67

本轮开始工作区干净，当前HEAD `9186704dce6932cbab617e32b39d52097c9c6a87`；实际产品代码HEAD `9dfe8a677a90dae4c588245407e170173be9565c`。git diff确认9186704d仅导入证据及文档，未改产品。review.json同时记录reviewed_head/reviewed_code_head/evidence_commit，完整保留首轮及后续快照。本轮仅改review，不改接受记录，不commit/push。

**独立摘要核验通过**：[final-verification.json](logs/final-verification.json)。对import-receipt所列33文件逐项重算大小/SHA256全部一致；原artifact-manifest列32文件也全部一致。run.json的run49233884665/attempt1/product-arm64/checkout_head与receipt和代码HEAD一致，host.manifest_sha256匹配compiled-macos-manifest实物。公开[GitHub run页面](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49233884665)独立核对总状态Success、9dfe8a6、macos-arm64/product-arm64两个job与两个artifact名称；产品artifact公开digest为sha256:5ebfbdf33f658042cc73a77166e3c4f76f39801cb2a127de9e43a335ddb6fcd4。未下载原ZIP，不声称独立重算ZIP digest或远程原始EXE字节。

product.json的scope为actual-xiao-build-cli，107条且complete=true。独立计数为44 exit0、49 OBF-008、10 OBF-007、2 OBF-009、各1 OBF-002/003，与README一致。44个exit0包含12个普通基线、27个主矩阵混淆成功和5个额外seed/source成功；不能称44个混淆矩阵格全绿。每个成功混淆行semantic_equal/identity_readback=true，并逐字段比较对应普通基线stdout_hex/stderr_hex/runtime_exit；额外seed/source行对控制流O0基线比对。seed-repeat/source-restored命中且EXE与初次相同；seed2/max/source-change miss且EXE不同。每个拒绝行均保旧、无新IR/成功缓存。原probe-cli.py确实启动CLI/运行EXE和断言，这些记录是有限真实执行证据；本轮未从原EXE再次提取身份，不把归档布尔值说成重新运行。

macOS resource-tests.log确为30 passed/0 failed/2 ignored，ignored是父测试启动的夹具；real-opt-faults四类仍为独立opt进程证据，不替代产品接纳故障插件端到端矩阵。startup-object-probe实际记录crt1.o存在，SHA256=261e8308524f97f857a7047e676867f83d0469ed8a703613dd42c71fd51cb479，before列表与compiled manifest完全一致；crti/crtn不存在、after空，未虚构启动对象。没有把SDK本机实物复制入review或独立重哈希该系统文件。

**Darwin提示修复成立，证据范围须精确**：9dfe8a67只对MachO的-lto_library分离/等号形式处理，要求绝对路径和libLTO*.dylib文件名后整项删除；不加载该路径，不把它当新LTO开关。缺值/相对/错名/非MachO仍OBF-003；原其余搜索拒绝保留。darwin-link-plan.stderr.log确有-lto_library及Homebrew libLTO.dylib，支持“Darwin驱动会发出此提示”的归因；**该日志是诊断默认源码计划，含cc1和/usr/bin/ld两条，不是产品使用固定ld64的单条归一化argv证据**。不能拿此日志直接证明产品仅一条固定命令；成功产品仍需通过当前严格代码检查才可能到发布，构成间接实测支持。本轮本机独立Rust相关29 passed/2 ignored，含Darwin提示strip及R10精确诊断测试，[原始日志](logs/final-codegen.log)。

**R10 closed**：1eb60fcc将枚举改为for循环，I/O错误仍OBF-003，budget.node()?直接传播OBF-007/identity-resource-budget；零节点实际枚举触发及过期deadline断言code/stage，通过本轮独立重跑。没有更改限额或将预算拒绝算成功。

**R7仍partially_closed**：真实SDK现有.tbd组合已通过当前结构检查、链接并运行，消除“尚无真机成功”缺口；这不证明结构检查是完整TAPI/YAML验证，也不否定先前构造嵌套/重复键、不支持版本、非系统绝对install-name仍可通过静态条件的问题。SDK stub原文和完整嵌入link_identity未导入本目录，不能宣称逐stub语义已独立审计。install-name实际系统dylib未哈希仍是明确残余，依赖受信本地OS接受边界；它不应被描述成来源或动态依赖闭包。可签有限SDK兼容性，不签任意TAPI输入安全边界。

**R8仍partially_closed**：该macOS库存规模下完成产品及资源测试，说明有界方案对这台runner可用；不是形式化整个编译器内存/瞬时时间证明。库存流式哈希与计量有效；原有单输入Vec、reject_native重复fs::read、GNU文本clean/spaced/tokens内存倍增、协作deadline无法中断阻塞syscall等代码未改。30个测试通过不能替代其峰值RSS/放大上界验证，2GiB库存限额也不是内存占用许可。保持该残余，正式计量/阈值留23C。

独立抽查Windows/windows-darwin-lto-quick.json及WSL/linux-darwin-lto-quick.json，均17条complete=true，三样本FLA输出/身份、seed/source缓存及拒绝保旧断言一致。只重算摘要，不重跑会替换插件的故障注入，不把quick升级全矩阵。macOS本轮不是pending；当前代码有限三平台成功证据具备。

**最终状态**：R1/R6/R9/R10 closed；R2/R3/R7/R8 partially_closed；R4/R5 remains。R2因三平台实际链接及身份增加证据，但完整工具/SDK/CRT/Runtime/补丁逐物料成功cache miss/hit和产品接纳身份后的故障矩阵仍缺；R3仅受信本地、TOCTOU接受及rustc版本非字节证明不变；R5的236/282来源不可证和来源签收0/282不变。R7/R8的输入/资源验收、R4证据、R5来源/签名发布门槛仍阻断完整签收。

允许进入23C开展上述整改和语义/资源/性能补证，结论保持restricted_handoff_to_23c，full_23b_acceptance=false、release_authorized=false。不将功能绿等同安全/来源证明，不代星崽或法务签收，不发布。建议优先限定/验证TAPI准入和压平重复身份读取的内存成本，再按受控物料构建故障/cache矩阵；HTTP/TLS/取消/drain/资源归零、有效SUB/最终机器码、并发中断断电、正式性能与签名信任根等原缺项保留。

## 23C-REVIEW：3545b359 / 128×批准与剩余门槛

本轮工作区开始干净，HEAD `3545b3595f3fbe57c8ae1e1853cde65eae9106f5`。独立对照9dfe8a67以来实际产品/工作流diff、关键探针源码、原始JSON/压缩IR/资源日志及批准文件；保留review.json所有历史快照。本轮只写review目录、不改产品/证据/批准/接受/冻结，不commit/push。可重跑[核验脚本](logs/23c-audit.py)、[核验记录](logs/23c-verification.json)、[独立Rust日志](logs/23c-codegen.log)。独立Windows混淆相关测试 **37 passed/3 ignored**，其中新增长度边界/HTTP条件输入/TAPI和内存递归测试均通过；ignored含子进程及独立内存工作负载，不冒称全部fixture自动执行。

### 128×授权与产品实现

用户本轮明确转达星崽2026-12-15原话“接受128膨胀”。threshold-approval.json的approver/date/quote/scope与此一致；本轮重算原threshold-proposal.json SHA256精确为`19bdcb1bc65c6d7aa26db8d147059c08af7467a60ae2952bfc9887952f0cecca`，批准文件SHA为`70a8f13919d9484ab08e93ee091b97d31f5bda0ed3809bb65d97a043a3785f1a`。原提案仍draft/50×、research alternative未生效是历史原件，**后发批准覆盖增长数值，不是把原提案改成已批**。批准只对固定23B/23C、受信本地、candidate compilation tests，无按pass/O例外；pending阻止最终/发布而不阻止候选测试。本复审确认转达记录与实现一致，不独立认证签名/账号、不代签发布或法务。

实际process::IR_GROWTH_MAX=128，同一个常量同时供check_ir_size和opt `-obf-ir-budget-multiplier=128`；BUDGET_POLICY=`23c-128x-64MiB-300s-1GiB-v1`同时进tools与内嵌identity，key为其序列化摘要，所以旧50×缓存身份不等同。基本域仍xiao.obfuscation.v1，不是未经说明换ABI。64MiB、300s、1GiB未上调；check_ir_size边界等于128×可过、+1拒绝、>64MiB拒绝、乘法饱和仍不绕过硬cap的单测本轮通过。Windows提交内存/Unix采样的既有平台限制不因批准变成全编译器硬RSS证明。

输入分母仍是canonical、隔离startup后的input.ll长度；分子是canonical混淆IR加startup，延续原50×实现，未改成优化前任意源码/EXE大小、gzip或删除失败格。插件内部乘数按IR指令预算，产品检查按文本字节，**同数值不等于两种度量相同**，任一层超限仍拒绝。changed_report与逐pass实际transformations、零生效/覆盖OBF-008和budget_limited拒绝未因本轮放宽。

Windows/WSL真实超界condition-empty分别input498/final88490=177.6908×、input502/final88492=176.2789×；本轮重新解压input/obfuscated观察文件核对分母，并核对record中的final重建方式/OBF-007 ir-growth-or-size、旧EXE/无IR/缓存。失败无正式内嵌成功identity，final含startup来自观察或同O plain，故这是**实际CLI超界拒绝+可复核快照重建**，不称从拒绝产物读回身份或逐指令运行成功。未构造>64MiB真实CLI；长度单测不能升级为此实测。

threshold-128/review.json中Windows/WSL每平台至少三种有逐pass正计数的真实成功语料，另有seed/cache回执；macOS128与perf归档中三pass成功语义/计数/cache一致。macOS三pass样本不再被旧50×预算挡住是已批准行为变化，不能沿用旧budget用例必须007。probe-cli.py把control bcf+fla末项改为必须成功并复用已有矩阵/cache，原错误预期不能继续保留；改动有授权和超128×另证，不是为全绿静默删限额。但普通主矩阵仍容许007/008，不能把complete当每格成功。

### HTTP 23C-1C与非HTTP身份

清单新增http_link_inputs：Windows实际oldnames.lib/iphlpapi.lib绝对路径，macOS prepare实际SDK/usr/lib/libresolv.tbd；同受信工具/根校验，不接受任意透传。link_identity仅在runtime_components含http时读取、bind、追加到resolved_args并增加http_inputs字段，发布前同函数重算覆盖新增物料。HTTP/Runtime归档仍逐内容绑定，TAPI仍有系统dylib残余。非HTTP路径不读取这些额外条目、不加入http_inputs字段；本轮条件测试用missing/relative输入证明非HTTP链接子身份与参数不变、HTTP则拒绝，顺序/内容变化也测试通过。

**“非HTTP身份不变”须限义**：同一core和同一库存，仅改http_link_inputs配置时，非HTTP链接子身份不变；核心重编core_sha256、128×预算策略或整个SDK目录实际文件变化仍改变完整key。目录库存原本包括oldnames/iphlpapi/libresolv，不能因此宣称这些文件物理变化永不影响非HTTP缓存，也不能声称23B旧产物identity与23C字节相同。

Windows/WSL1C及macOSHTTP每组6条实际CLI完整：plain→base miss→repeat hit→HTTP归档未用成员变体miss→repeat hit→原归档/原核心恢复hit。build exit0和runtime exit3/HTTP_TIMEOUT分别记录，属于**链接/运行预期错误语义闭环，不是网络请求200成功**；macOS超时对端本地受控，非公网。Windows/WSL后来TLS-cancel批有限HTTP200、timeout、peer-close、nonce取消和close/server-drain外部行为补充了实际成功请求，不能外推全pass/O或macOS同样场景。归档变体miss若同时重编core存在混杂，需原core恢复hit佐证，不能归因只由某一个材料字段造成。

### macOS导入、性能与CI门禁

独立逐文件大小/SHA核对：HTTP49368495594 **75**、semantics49413057871 **290**、128×49457157655 **346**、perf49492151195 **675**条manifest/receipt登记文件均匹配。run.json分别对应真实HEAD，不把不同run/core身份合并为一个构建；当前HEAD晚于runner但产品/探针差异已按提交核对。公开[49492151195](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49492151195)和[49457157655](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49457157655)页面显示success、557ba06/59a7699、两job及artifact，与归档相符。未下载ZIP重算其API digest，不称CI attestation/签名已验证。

perf49492151195记录30个实际CLI缓存冷构建：3源×plain/三pass×5，各自新cwd/空产品缓存；成功必须exit/output/identity128×/正计数/cache miss/IR匹配，失败立即终止complete。核验脚本逐行对case record、分组5次、预算/计数/缓存与calibration一致。三passcondition/sub/arithmetic墙钟中位约15.80/15.85/16.00s，最大16.70s；采样树RSS最大约389.8MiB。**没有清OS页缓存**，plain额外emit IR，观察IR快照/gzip及ps监控有扰动，不能当纯pass耗时或正式吞吐测量。

time -l用0/64/128MiB逐页分配校准，原maxresident差量与字节尺度1匹配；ps自身RSS KiB另乘1024，不能两者混用。请求50ms采样，实际全记录最大间隔约0.28754s；共享页重复计入树sum，短命子进程可能漏采，time/树sum也非同一统计定义。方法披露诚实，采样峰值是下界，不可签整个编译器瞬时RSS≤1GiB。30次仅当前代表语料，不覆盖macOS对抗/深CFG或运行时内存/预热/吞吐。

workflow product-arm64 needs macos-arm64 + if:always()只是延后调度以限制容量；前job失败也仍可运行产品，不代表前job已通过，整workflow会保留失败job。两者使用独立runner/身份，不能推断共用物料或按需要自动放宽。finalize现在require-http/semantics/perf全部显式传入，缺文件/complete非true导致失败并保留partial；老调用不带require允许旧证据缺新增组件，须看required字段，不用旧verdict代替新版退出门槛。

**新增C1 / medium / 证据门禁不足**：probe-macos-semantics只要求非control的bcf+fla/三pass失败为007及三个指定stage，不要求该格最终必须成功；因此已成功语料若回归为budget-throttled/ir-growth仍可complete，且不执行该格运行/cache。不是接受任意错误，008仍仅control含SUB零生效；拒绝也保持旧EXE/无成功缓存、不能repeat，故无产品失败关闭绕过。finalize仅相信complete，**无法单凭该语义门槛发现所有成功→预算拒绝回归**。当前perf步骤独立强制三种三pass成功，能覆盖此次部分缺口，但不是语义矩阵每格成功判据。建议冻结source/pass/policy对应期望结果或要求成功必选格/最小计数，其余预算拒绝单列。阻断“完整语义矩阵全绿”宣称，不阻止如实限域试验。

### R4新增证据与未覆盖

实际材料cache/fault证据较首轮显著前进：Windows/WSLRuntime未用成员变体成功miss/恢复hit；Windows固定clang/linker配套变体及接纳manifest后的crash/registration/非法IR实际CLI，坏CRT链接、锁定输出/目录失败、残留staging、双CLI同路径记录。非法IR导致opt abort实际映射005，不能擅写006；并发缓存路径成功不等于冷构建竞争/精确发布阶段kill，未系统追踪backend调用则不能声称“直接观测后端未调用”。核心重编、变体身份和原核心恢复必须一起审阅，complete是脚本结束而非每类别都成功。

RTTI/EH matrix与候选原始回执相符：WindowsRTTI-off实际success，不是ABI必失败；EH-off真实异常TU编译失败，无DLL→load not_run；WSLRTTI-on接纳配套manifest后004，ABI0首次有RTTI混杂、追加ABI0+noRTTI真实旧string ABI未解析符号另列。不能把EH build failed充作真实EH载入拒绝，也不能从WSL两种符号推断全CRT/ABI平台类别。macOS1B依旧只有设计，当前HTTP/128×成功不填补该矩阵。

公开CLI requestedCapabilities只按--allow-environment给DEFAULT0x7f加0x80，无crypto0x100授权开关；实际TLS plain记录X06-RUNTIME-026/build、无握手，与源码能力边界一致。**not_run理由属实但仍是退出条件缺口**，不得当证书失败或TLS安全已证。未来授权入口需独立产品批准；不可用直接协议或未混淆Rust内部TLS测试冒充混淆CLI覆盖。Windows/WSL有限nonce取消、EOF、40轮close、server reply/discard/exit-cleanup是外部观察，内部全资源计数归零仅未混淆Rust补充；macOS本批新增取消/close/drain仍未实测。证书不受信模板墙钟混杂也已披露，未来需隔离有效期因素。

### 结论与剩余阻断

R1/R6/R9/R10保持closed。R2部分关闭，HTTP及三平台成功/库存/材料证据前进但非完整递归/动态依赖、全物料cache矩阵；R3仅受信本地/TOCTOU接受，128×没有扩域；R4从remains更新为partially_closed，实质新增证据可承认，完整故障/事务/跨平台仍缺；R5 remains（236/282来源不可证、签收0/282、签名许可闭包未完成）。R7部分关闭，已新增manifest-root、系统install-name、host targets、顶层唯一、多文档逐份检查，首轮具体前缀/嵌套/非系统路径漏洞已收紧；仍是SDK有限结构而非全TAPI/YAML/实际dylib闭包。R8部分关闭，已消除重复reject_native读取、父buffer递归保留及clean/spaced复制，1MiB文本/16384 tokens/4096引用上界真实；原生输入Vec、协作deadline与完整编译器峰值证明仍需计量，不应重复声称旧重复读取问题还存在。

本轮无新确认的高危产品绕过；新C1中危是探针回归识别边界。未完成：实际CLI TLS成功/证书/SAN/不受信链及TLS取消，>64MiB真实拒绝，macOS对抗/深CFG，EH真实加载/unwind、macOS1B、精确publish kill/断电、完整材料cache/fault及生命周期，来源/许可/签名/信任根与具名最终责任人签收。此次独立复审不再是“完全未执行”，但只能签本报告限域观察，不代法律/发布签收，也不自动移除证据原件中的历史pending。

**verdict=restricted_23c_continuation_23d_documentation_only**：可并行准备23D限域文档/示例并继续23C补证，不能宣称23C完整退出；23E最终验收/发布仍阻断。full_23b_acceptance=false、full_23c_acceptance=false、release_authorized=false。建议优先修C1成功必选格、明确TLS可授权验证路径并补macOS1B/精确事务与硬边界，再谈23E；128×数值合规不等于性能/安全/来源全面合格。

## C1关闭复核：f3453eea

当前实际HEAD `f3453eeaed88d6aca10961c72aefd630d57280d1`，开始工作区干净。实际提交diff仅涉及macos-semantics的探针期望、合同输出与README，产品/工作流/原始运行证据未改。本轮仅修改review目录，保留先前review快照、不commit/push。

**C1 closed**。expected_code仅control含sub的4格返回OBF-008；其余28首次格必须成功，含4个plain及24个混淆格。validate_rejection已删除platform_budget宽限，只允许精确预期code=008及stage=zero-changed；保旧/无新IR/无成功缓存、拒绝不能repeat的条件仍在。任何格007都不能正常返回rejected后继续循环。成功路径实际diff未变，仍运行EXE逐字比较plain、核对所选pass/config/seed/128×身份、正计数和两个迭代器SUB=1、首次miss/repeat hit及EXE SHA相等；预期拒绝意外成功亦失败。

调用路径中每行call异常被捕获后设status=failed并save(complete=false)，再重新抛出；唯一save(True)位于全部首次及repeat完成之后，007异常不能到达。新工作区/缓存前置检查阻止旧摘要冒充新完整运行。进程被强杀或早期环境错误可能没有新的完整摘要，现有finalize要求语义complete而失败，不会将此当成功。此结论针对正常Python运行（现有workflow不传-O）；未新增生产容错/能力语义。

本轮独立执行原check-contracts.py逻辑，仅将其最终生成contracts.json路径重定向到review/logs，原repo/workflow/finalize调用路径保持，**没有运行会覆盖原checks/contracts.json的命令**。结果与提交中的contracts.json解码后完全相同；[重跑合同](logs/c1-contracts-rerun.json)、[核验脚本](logs/c1-audit.py)、[核验结果](logs/c1-verification.json)。覆盖32格×3种007 stage共96个mutations：其中84个是28成功必选格→007的实际回归，12个是4个预期008格改007；不是“96个不同成功格”。另7个非法拒绝条件与9个finalize verdict临时fixture均通过，旧initialize/不要求semantics的旧调用兼容仍成立。9个fixture的perf_required=false，测试的是语义/HTTP/旧门槛兼容，不新增声称perf门槛已被这9例完整覆盖。

除helper合同外，本轮还模拟实际main收到CLI OBF-007/ir-growth-or-size（不启动真实编译器），确认抛出AssertionError、记录failed并complete=false。该fixture仅测试失败控制流，不冒充macOS实测或所有工具故障注入。合同不绕过产品，也没有把失败保旧变成预算格成功。

历史run49457157655语义原摘要SHA重算为`941e13929bc75cc9ba6fead024b24c0d06416de2a544dd0af76527c4e8bb0e5f`，与c1-validation一致；56行逐项重新比对新expected_code，52success/4control含SUB的008 zero-changed，满足32首次（28成功/4拒绝）+24repeat。README的新数量/期望与代码一致。旧合同结果保留历史含义；新contracts是本地合成回归，macos_executed=false，不是重新dispatch。历史证据支持收紧的已知基线，不能称f3453eea已在Apple runner运行。

R1/R6/R9/R10 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；本轮只把C1由remains改closed，其余状态不变。剩余阻断仍为实际CLI TLS/证书/SAN与TLS取消、真实>64MiB、macOS对抗深CFG/1B、EH实际加载与完整ABI/CRT、精确publish kill/断电、全物料cache/fault/生命周期、来源许可签名及具名发布签收。可继续23C补证并准备限域23D文档，不能完整签收23B/23C、不能23E发布；verdict和false授权字段不变。

## 23C-FINAL-REVIEW · 2026-12-16 · 426437f3

**仍不可进入 23E。** `restricted_23c_continuation_23d_documentation_only`；完整 23B、23C 签收和发布授权均为 false。比较 `f3453eea..426437f3`，含上轮报告 `82742431`、文档 `153542d2`、未签请求 `b379d2df` 与 CLI/证据/决定 `426437f3`。以下更新取代前文对“CLI 无授权入口”和“仅 23B 接受”的现状描述。C1 相关探针、合同未变，沿用关闭结论，无新 Apple 运行。

**C2 · 中 · 开放，阻断 Windows 教程照抄复现。** [示例第 31 行](../../../../../UseDocs/tooling/cli/obfuscation-example.md#已验证的同一源码)承诺自动补 `.exe`。在 Windows 用 `parseArguments` 实测示例两条命令，显式 `-o plain`、`-o obfuscated` 得到的名称均无扩展名；省略 `-o` 才有 `build/<stem>.exe`。见 `cli/ts/src/commands/parser.ts:419`、`index.ts:461`、`protocol/client.ts:460`、`xiao-driver/src/protocol/build.rs:261`，混淆最终按 `obfuscation.rs:573` 的 `request.output` 发布。不能据暂存 EXE 推断最终名称。建议 Windows 两条命令显式指定 `plain.exe` 和 `obfuscated.exe`，23D-1 逐字运行文档命令并核对产物；本轮为解析实测及发布路径静查，未另跑编译。

**CLI 与核心。** 本机 `bun test ./cli/ts/src/commands/parser.test.ts ./cli/ts/src/commands/index.test.ts` 得 30 pass、0 fail、316 assertions。`parser.ts:69` 先切 `--`，后段重复选项只作应用参数；前段精确匹配，重复、`--allow-crypto=yes`、test 及 `build -xar` 携带开关拒绝。帮助中英提示默认关闭、归档运行时授权。`commands/index.ts:246` 及 286/339/381/457 覆盖源码含快捷、.xiaoc、归档运行、原生构建；`protocol/client.ts:339/363/387/458` 未授权省略字段，默认 0x7f，仅环境 0xff，仅 crypto 0x17f，合用 0x1ff。未见默认请求新增权限或自动授予环境。授权覆盖既有 crypto 能力（含 CSPRNG），不是仅针对某一 HTTPS 主机。

`xiao-intrinsics/src/lib.rs:266,363` 已识别位 8 并校验掩码；driver 的 `protocol/run.rs:130,334`、`protocol/build.rs:179`、codegen 的 `lib.rs:328`、`build.rs:245` 与 `native_metadata.rs:283` 保留运行/构建所需位校验。此次未改 Rust、Runtime、工具清单或信任根。专项绿不能排除所有回归：[归档全集](../../../23c/entry-20261215/tls-cancel/crypto-cli/checks/README.md) Windows 264/5/1、WSL 255/6/9（通过/跳过/失败），分别涉及 Git 冷启动、main/REPL 多行；未证明由本次引入或已解决。建议同环境对基准提交复跑。

**TLS 原始证据。** 对 [Windows](../../../23c/entry-20261215/tls-cancel/crypto-cli/windows-v3/summary.json) 与 [WSL](../../../23c/entry-20261215/tls-cancel/crypto-cli/linux-v3/summary.json) 各核 3 构建、9 运行，另各 12 次能力调用。逐项核对 CLI stdout JSON、运行 stdout/stderr 原字节与摘要 hex、同场景 plain/FLA/repeat 和退出码记录。两端均 complete；O0、seed 1，FLA 各 23 次变换，128× 域、core/Runtime/HTTP 摘要一致，首次 miss、repeat hit，身份相等、记录 EXE SHA 相同。plain 无混淆缓存断言。此次未重建或重新从二进制提取身份。

- TLS 1.3、ALPN http/1.1，对端发送 200/`secure`，程序输出 `0\n0\n1\n1\n200\n6\n`、空 stderr、exit 0。`probe.py:31,80,104` 只证明客户端状态与长度，等长正文差异无法检出。
- 自签同名证书在握手期失败，无 HTTP 请求，`HTTP_TLS_FAILED`/3。取消在对端收到请求后经内部控制文件触发，`X09-DRIVER-001`/2；进程及对端线程结束不代表内部资源归零。失败初跑与数字 IP 用例未计入。
- 能力实录含 source 四组合、快捷、缓存 .xiaoc、归档制作与授权正反例，默认及仅环境的源码均拒绝。`probe-capabilities.py:34` 两次原生拒绝实际均无授权，布尔量切换 plain/FLA，不是原生仅环境测试。均为 `X06-RUNTIME-026`，脚本断言旧文件内容、无新 IR、混淆缓存文件名清单未变；不证明缓存原字节全检或已热缓存下撤权。

`xiao-runtime-http/Cargo.toml:17` 与 `src/http/fixture.rs:15,46,104` 对应测试 feature、固定名称/墙钟和独立根；两端 root/server DER 重算匹配。探针指定 core、fixture 归档、独立 home/缓存及 manifest 工具路径，`--sdk` 参数本身未用于额外验真。自签临时证书依生成脚本与摘要，未重验已清理原件。证据仅支持测试根回环，不能外推生产根、macOS TLS、受信错误 SAN、BCF/三 pass TLS、内部归零及 close/drain 竞争。

**23D 与来源。** 示例为 draft；build 页原有 verified 元数据未变，混淆章节显式未 verified，未改 registry。示例与 threshold-128 Windows/Linux 及 macos-perf 三份 sub-iterator 字节一致。128×、64 MiB、300 s、单进程 1 GiB、拒绝及未覆盖披露与历史口径一致。根 README:45–47 保留 12-13 仅 23B 的历史口径、236/282、鸣谢和 Issues，未同步后续接受与实现进度；建议保留原文并另链增量决定。

[A 决定](../../../23c/entry-20261215/source-signoff/decisions/scope-A-20261216.json) 与本会话转达的星崽 12-16 选择一致；只核记录，不认证对话或代签。三份固定清单各 282 条路径/SHA 一致，扩展内容对应 46，236 不可证，原始授权签收 0。请求 352 项引用及 verification SHA 均匹配当前文件；这不消除旧 receipt 的换行及 README 漂移，也不等同重获上游源码。原 23B 接受与未签请求未改。只限固定 23B/23C 受信本地隔离开发验证；独立供应链/许可审阅者仍为空，B/C、合 main、实验分发、发布均未授权。

**CI 与后续。** GitHub 同 SHA：workspace `49720556239` 首轮成功；maintenance `49720556234` 首轮 Linux `153162824752` 失败步骤为 B8 native tutorials/ABI/pressure（cancel-4 细项据中枢），第二轮汇总 6/6 success。未据此消除间歇性失败或替代专项矩阵。

R1/R6/R9/R10/C1 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains。优先补 R2 全物料依赖/缓存、R3 受信路径时序与 rustc 身份、R5 逐文件许可/NOTICE/签名信任根及具名终审。还缺 macOS 1B/TLS/对抗深 CFG、真实 >64 MiB、EH 装载与完整 ABI/CRT、故障与生命周期矩阵、精确发布 kill/断电、TAPI 完整解析与系统 dylib 身份、资源硬边界。允许继续 23C 补证及 23D 限域文档修正。

## 23C-C2 复审关闭 · 2026-12-16 · 8bf6e0d3

**C2 关闭；仍不可进入 23E。** 当前 HEAD `8bf6e0d37464ef6bae5d3a656e937838425ab833`，复核 `5472d77c`（C2 修正 + TLS v4 逐字节断言）与 `8bf6e0d3`（README 断链修复）。本轮仅更新本 review 目录的 `review.json`/`README.md`，未改产品、证据原件、接受记录、冻结或 registry，不 commit/push。独立重跑 `bun test parser.test.ts index.test.ts` 为 30 pass / 0 fail / 316 assertions；review.json 已校验为合法 JSON。verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。

**C2 两项已关闭。** [示例页](../../../../../UseDocs/tooling/cli/obfuscation-example.md) Windows 命令改为显式 `-o plain.exe`/`-o obfuscated.exe`，正文与 [build.md](../../../../../UseDocs/tooling/cli/build.md) 一致说明：显式 `-o` 原样使用，只有省略 `-o` 的默认名 `build/<源码基名>` 在 Windows 追加 `.exe`。与实际解析/发布路径相符：`parser.ts:422-430` 仅 `process.platform === "win32"` 时给默认名加 `.exe`，`index.ts:461` 对显式输出只做 `resolve(cwd, command.output)`，`obfuscation.rs:573` 原样发布 `request.output`。UseDocs 检索未见其他“自动补 `.exe`”同类不实表述。Windows [示例摘要](../../../23c/entry-20261215/tls-cancel/crypto-cli/obfuscation-example-windows/summary.json) 4 构建/4 运行与原始日志、退出码、stdout hex `310a`、产物存在性与摘要逐一核对：`plain.exe`/`obfuscated.exe` 成功；`-o plain-noext` 产出无扩展名文件且 `.exe` 不存在；省略 `-o` 产出 `build/obfuscation-example.exe` 且裸名不存在；源码 SHA `b8fa3bb3…` 与文档示例一致，两次初始失败记录保留且 `complete=false`。

TLS v4 [探针](../../../23c/entry-20261215/tls-cancel/crypto-cli/probe.py) 改为在程序内读取 `http.response_body(response)` 并逐字节打印，探针断言完整 stdout 等于期望字节序列，同时重组 `lines[6:]` 断言精确等于 `b"secure"`（hex `736563757265`），并核对对端发送正文 hex 与 `response_body_exact=true`。Windows/WSL [v4 摘要](../../../23c/entry-20261215/tls-cancel/crypto-cli/README.md) 各 3 构建/9 运行均 `complete=true`：成功 exit 0、stderr 空、正文逐字节一致；不受信证书 `HTTP_TLS_FAILED`/3 且握手失败无 HTTP 请求；取消 `X09-DRIVER-001`/2 且已收请求/EOF；plain/FLA/repeat 同场景 stdout/stderr/exit 逐字一致，FLA 23 次变换，128× 策略与 core/Runtime/HTTP 身份、缓存 miss→hit、EXE SHA 相等均复核；原始 run/build 日志与摘要 hex 全部一致；能力 v4 各 12 次调用，原生 TLS 未授权构建均 `X06-RUNTIME-026` 且保旧 EXE、无新 IR/成功缓存。v3 证据目录、材料摘要、旧清理记录均未被改写；v4 清理记录与 D:/Temp 保留产物 SHA 一致，私钥与缓存已移除。macOS TLS、受信错误 SAN、close/drain 竞争、内部资源归零、BCF/三 pass TLS 等限定仍在文档与证据中保留，未外推为 TLS 全范围验收。

**CI 与 README 链接。** 公开核对 `5472d77c` 的 workspace gates run `49741694421` 失败仅 `A0-DOCS-001`（README 曾链接被 `.gitignore` 的 `*.cmd`）；`8bf6e0d3` 的 workspace gates run `49742191508` 为 success；这两次 docs/evidence-only push 未触发 maintenance。修复后 README 链接目标均为已入库文件，A0-DOCS-001 完整修复。

**新增 C3 · 低 · 证据 README 文件描述不实（不阻断产品结论）。** README 第 91 行称 `windows-v4-command.log`“记录 Windows 复现命令（含 Git `usr\bin` 的 OpenSSL 路径）”，但入库文件仅 750 字节/12 行 PowerShell `vswhere.exe` 警告与 Visual Studio 2026 `VsDevCmd` 横幅，无命令、探针调用或 OpenSSL 路径；实际调用命令在本地未入库的 `run-windows-v4.cmd`（被 `*.cmd` 忽略）。另 README 第 32/82 行称 v3“探针源码保留不改写”，实际 `crypto-cli/probe.py` 已原地改写；v3 结果、生成的 `https.xiao` 与旧清理记录确未改动，旧探针源码仅可自 `426437f3` 历史取回。第 65 行“Windows 示例摘要可复现”也只是证据摘要而非可执行复现器。建议修正 README 措辞或补一份入库命令记录，并明确 v3 保留范围；不影响已核实的示例命名、TLS 正文断言与 CI 链接修复。

**残余状态与下一步。** R1/R6/R9/R10/C1/C2 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；C3 low remains。高残余阻断仍为 R2（全物料/依赖闭包与缓存矩阵）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐）；R4/R7/R8 的 EH/macOS 1B/完整故障与生命周期/精确发布 kill 断电/TAPI 完整解析与系统 dylib 身份/资源硬边界等仍缺。下一步建议先修 C3 文档措辞，再继续 23C 补证（macOS TLS、受信错误 SAN、TLS close/drain 与内部资源归零、BCF/三 pass TLS、真实 >64 MiB、macOS 1B/对抗深 CFG、EH 实际装载、全物料 cache/fault、来源与发布信任根）；23D 仅限域 draft 文档，23E 继续阻断。

## 23C-C3 复审关闭 · 2026-12-16 · 69adf63f

**C3 关闭；仍不可进入 23E。** 当前 HEAD `69adf63facc1e9ae69c04e461ddb1112e5273783`，复核 `69adf63f`（仅修改 `tls-cancel/crypto-cli/README.md`，新增 `probe-v3.py` 与 `windows-v4-commands.txt`；无产品、工作流、证据原始数据或接受记录变更）。本轮仅更新本 review 目录的 `review.json`/`README.md`，保留全部历史快照，未改其它文件、不 commit/push。独立重算核对与 `py_compile` 均通过；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。

**C3 修复核验。** [probe-v3.py](../../../23c/entry-20261215/tls-cancel/crypto-cli/probe-v3.py) 的 git blob 为 `432e07399a5b943aa82d809682f74d353d80869d`（SHA256 `29c7fb4cea6715c25a7558c9064c341f14ca358d7839a5e965c6d5d9d87ac84d`），与 `426437f3:.../probe.py` 的 blob 完全一致、逐字节相同，语法检查通过。`426437f3..69adf63f` 对 `windows-v3/`、`linux-v3/`、`windows-capabilities/`、`linux-capabilities/`、`cleanup-windows.json`、`cleanup-linux.json` 的 diff 为空，v3 `https.xiao`/summary blob 均与 `426437f3` 相同；README 第 32/82 行现明确 `probe.py` 已原地更新为 v4 逐字节断言，登记的是 v3 旧探针快照，v3 结果与生成源码未改写。

[windows-v4-commands.txt](../../../23c/entry-20261215/tls-cancel/crypto-cli/windows-v4-commands.txt) 已入库（13 行，blob `f784058dda118dbefa128cb19c2c3b9838738d06`），含 Git `usr\bin` 的 OpenSSL PATH 设置（`D:\Program Dev\Git\usr\bin`）及三条探针调用（`probe-example.py`、`probe.py --sources https`、`probe-capabilities.py`），三条命令与本地未入库 `.cmd` 包装逐行一致；README 第 65/91 行链接与描述相符。实际核对 `windows-v4-command.log` 仅 750 字节/12 行，内容为 `vswhere.exe` 警告与 Visual Studio 2026 `VsDevCmd` 横幅，不含命令或 OpenSSL 路径，README 第 91 行的新描述准确。README 全部 28 条相对链接目标均存在，且在 `69adf63f` 均被 Git 跟踪（新增的两个链接目标均已入库）。非阻断备注：命令文件未抄入本地包装的 `cd /d D:\project\Xiao\Xiao`，相对 python 脚本路径隐含需在仓库根执行（`--repo` 与收据路径为绝对路径，文件头已列 Dev Command Prompt/OpenSSL PATH 前置）；不构成对已入库数据的不实描述，无新增阻断发现。

**CI。** `69adf63f` 的 docs-only push 触发 workspace gates run `49746177616`（attempt 1，HEAD `69adf63f`）；截至 2026-12-16T07:44Z 查询为 `in_progress`（Linux workspace gates，`Run workspace gates` 步骤运行中），尚无最终结论；此前 `8bf6e0d3` 的 run `49742191508` 为 success；本次未触发 maintenance（分支仅有该 workspace run）。

**残余状态与下一步。** R1/R6/R9/R10/C1/C2/C3 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains。高残余阻断仍为 R2（全物料/依赖闭包与缓存矩阵）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐）；R4/R7/R8 的 EH/macOS 1B/完整故障与生命周期/精确发布 kill 断电/TAPI 完整解析与系统 dylib 身份/资源硬边界等仍缺。23D 仅限域 draft 文档，23E 继续阻断；继续 23C 补证（macOS TLS、受信错误 SAN、TLS close/drain 与内部资源归零、BCF/三 pass TLS、真实 >64 MiB、macOS 1B/对抗深 CFG、EH 实际装载、全物料 cache/fault、来源与发布信任根）。

## 23C-v6 产品修复与多 pass TLS 复审 · 2026-12-16 · e0b9f24e

**无新增阻断；仍不可进入 23E。** 当前 HEAD `e0b9f24ea4c4808bf65aab8a469c044579ebdbce`，复核 `6d90a9e3`（零候选 `budget_limited` 与 flattening 结构跳过修复、v5/v6 证据）及 `e0b9f24e`（仅为 3 个新测试补 Rustdoc）。本轮只更新本 review 目录的 `review.json`/`README.md`，保留全部历史快照，未改产品、证据、接受记录、冻结或 registry，不 commit/push。verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。完整机器记录见 `review.json#/c4_reassessment`、`#/new_findings`（C4/C5）。

**产品修复复审：未发现预算绕过、计数不实或放宽真实限流。** [obfuscation.rs](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs) 的 `changed_report` 仅在 `budget_limited==true` 且严格同时满足 `status=ran`、`eligible=false`、`eligible_sites=0`（u64）、`transformations=0`（u64）、`observation_reason=no_eligible_sites` 时接受零候选观测；该分支落回原有 `ran` 路径，记录 `changed=false, transformations=0`，不进入 `changed_functions`。核对冻结 observer patch：SUB 与 BCF 都在预算节流之前统计 `eligible_sites`，FLA 从不置位 `budget_limited`；有候选、有变换、其它原因、状态为 skipped、字段缺失/非数值、`actual_changed` 不一致仍返回 `X11-CLI-OBF-007`/`pass-budget-throttled` 或 `X11-CLI-OBF-008`/`inconsistent-transformation-record`。`budget_limited` 非布尔返回 008；完全缺失 `budget_limited` 键时沿旧行为不拒绝（冻结插件序列化始终输出布尔字段），作为 C4 低危文档/模式精度项记录，不构成当前插件的真实限流绕过或虚假 changed 计数。

**flattening `too many blocks` 属结构原因，不替代预算拒绝。** 插件 `Flattening.cpp::isFlattenEligible` 在 `Ctx.NumBlocks > Cfg.MaxBlocks`（默认 200）时给出 `too many blocks`，不是 budget 路径；代码先拒绝 `skip_reason` 含 `budget`（007/upstream-budget-skip），再仅对 `flattening` 精确接受 `too few blocks` 或 `too many blocks`，其它 pass 或原因继续 008/unsupported-skip。跳过记录强制 `transformations=0, changed=false`，且该 pass 仍必须至少有一个 changed 必需函数。这是相对原先“仅 too few blocks”的扩展，已在 [obfuscation README](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/README.md)、[build.md](../../../../../UseDocs/tooling/cli/build.md)、[crypto-cli README](../../../23c/entry-20261215/tls-cancel/crypto-cli/README.md)、提交说明和测试中记录；与 [23b-ollvm-freeze.md §3.1](../../../../23b-ollvm-freeze.md) 允许结构跳过、禁止把预算/不支持跳过算正常的口径不冲突，作为已记录行为变更留痕。

**单测与覆盖率。** [tests.rs](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/tests.rs) 新增 3 项测试覆盖零候选不计变换、候选/变换/畸形记录拒绝矩阵、flattening 两个结构跳过且其它 pass/原因失败关闭。本轮独立重跑 `obfuscation::tests` 为 12 passed / 0 failed / 2 ignored；全 `xiao-codegen-llvm --lib` 重跑为 102 passed / 0 failed / 3 ignored（首次并发全库运行曾瞬时失败 `real_opt_invalid_ir_and_missing_registration_fail_closed`，单项与全库重跑均通过；该测试本次提交未触及，未作为回归）。归档 Windows 102/3、WSL 103/5 与代码一致。`6d90a9e3` 的 workspace gates 失败仅为 A0-COVERAGE-001（89.99%），`e0b9f24e` 补 Rustdoc 后为 90.01%（15036/16705）。

**TLS v5/v6 证据可信度（限域主张）。** v5 证据保持 `complete=false`/`execution_complete=true`：`-sub` 与 `-fla -bcf -sub` 记录为 blocked `X11-CLI-OBF-007`/`pass-budget-throttled`、旧 EXE 保持、无新 IR/成功缓存；v5 摘要、失败日志与 `sub-budget-diagnostic` 保留，独立重跑 `verify-v5.py` 输出与归档 `checks/v5-verification.json` 完全相同。v6 [Windows](../../../23c/entry-20261215/tls-cancel/crypto-cli/windows-v6/summary.json) 与 [WSL](../../../23c/entry-20261215/tls-cancel/crypto-cli/linux-v6/summary.json) 各 9 构建/55 运行 `complete=true`、`blocked_variants=[]`；plain/FLA/BCF/SUB/三 pass 全成功，变换计数 FLA 23、BCF 576、SUB 2、三 pass SUB 2+BCF 576+FLA 22（三 pass `xiao_entry` flattening `too many blocks` 结构跳过）。全部 55 运行 `status=success`、进程回收/对端线程结束；成功与 fragmented-drain 正文逐字节 `b"secure"`（hex `736563757265`），不受信证书 `HTTP_TLS_FAILED`/exit 3 且握手失败无请求，取消 `X09-DRIVER-001`/exit 2 且对端见请求/EOF，五变体逐场景 stdout/stderr/exit 逐字一致；4 类 close/drain×5 变体×2 重复共 40 次稳定一致。128× 策略、passes/seed、core SHA、HTTP 组件及 Runtime/HTTP 归档摘要、首次 miss→重复 hit 且 EXE SHA 相同均与内嵌身份核对；v6 能力负例两平台各 2 次实际 CLI（未授权 `-sub` 与 `-fla -bcf -sub`）均 `X06-RUNTIME-026` 且保旧 EXE/无新 IR/无成功缓存。独立重跑 `verify-v6.py` 与归档一致；原始 build/run 日志与 summary 响应/`stdout_hex`/`stderr_hex` 逐字节核对 0 差异；核心/夹具材料 SHA 与 [v6-core-build.json](../../../23c/entry-20261215/tls-cancel/crypto-cli/v6-core-build.json) 记录一致（产品行为文件 hash 对应 `6d90a9e3`，`e0b9f24e` 仅改测试文档注释），v3/v4/v5 证据未被改写（`outcomes.json`/README/checks README 为增量更新）。初跑失败/中间证据均保留：[linux-v6-initial-probe-error](../../../23c/entry-20261215/tls-cancel/crypto-cli/linux-v6-initial-probe-error/summary.json)（探针 `.get('reason')` 修复）、[linux-v6-initial-unsupported-skip](../../../23c/entry-20261215/tls-cancel/crypto-cli/linux-v6-initial-unsupported-skip/summary.json)、[windows-v6-initial-stopped](../../../23c/entry-20261215/tls-cancel/crypto-cli/windows-v6-initial-stopped/summary.json)、[linux-capabilities-v6-initial-core](../../../23c/entry-20261215/tls-cancel/crypto-cli/linux-capabilities-v6-initial-core/summary.json)。crypto-cli README 68 条相对链接目标全部存在且被 Git 跟踪，checks README 无链接，v6 命令记录均入库。未覆盖项如实注明：macOS TLS、受信证书错误 SAN、混淆内部资源计数归零、更广 close/drain 并发/压力、其它 pass 组合（含 `-O1 -fla`）及完整 CLI 全集重跑（旧 Windows 1 / WSL 9 失败记录保留）。

**新增 C4 · 低 · 预算记录文档/缺失键精度（不阻断）。** [obfuscation README](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/README.md) 第 21-26 行与 [build.md](../../../../../UseDocs/tooling/cli/build.md) 第 83 行称“缺失或类型不符”一律按 `X11-CLI-OBF-007` 失败关闭；实际 `budget_limited` 非布尔返回 `X11-CLI-OBF-008/inconsistent-transformation-record`（新增测试即断言 008），且完全省略 `budget_limited` 键时 `.get(...).is_some_and(...)` 不触发、沿既有 ran 分支处理（不计 changed）。冻结插件始终输出布尔字段，故无当前产品绕过；建议对齐文档错误码并明确缺键行为，或要求布尔键存在并补缺失变异测试。见 `review.json#/new_findings/C4`。

**新增 C5 · 低 · v6 证据断言措辞精度（不阻断）。** [checks README](../../../23c/entry-20261215/tls-cancel/crypto-cli/checks/README.md) 第 43 行称“每 pass 23 个 no_eligible_sites 零候选记录”是 verify-v6 断言；实际 `verify-v6.py:40` 仅断言 `zero_candidate_records['sub']>=1`，第 85 行把 `zero_candidate_sub_accepted=True` 作为常量写入，且内嵌身份报告不保留 `budget_limited` 字段（三 pass 实际为 SUB 23、BCF 1 即 `xiao_application_main`、FLA 0 skipped；两平台一致）。零候选 `budget_limited` 被接受的结论由 v5 `sub-budget-diagnostic`、修复代码与 v6 构建成功间接支持；v6 证据本身无法直接复核原始 `budget_limited=true` 标志，建议保留原始插件报告片段或诊断摘录、由 verify 派生该字段，并收窄措辞为 SUB 计数。见 `review.json#/new_findings/C5`。

**CI。** 公开核对：`6d90a9e3` 的 workspace gates run `49788819848` 失败仅 A0-COVERAGE-001（全仓文档覆盖率 89.99% < 90%），maintenance run `49788819626` success；`e0b9f24e` 的 workspace gates run `49792425480` success（15036/16705，90.01%），maintenance run `49792425506` success。

**残余状态与下一步。** R1/R6/R9/R10/C1/C2/C3 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；新增 C4/C5 low remains（仅文档/证据措辞精度，不阻断产品结论）。高残余阻断仍为 R2（全物料/依赖闭包与缓存矩阵）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐）；R4/R7/R8 仍缺 macOS TLS/1B、受信错误 SAN、内部资源归零、更广 close/drain 并发、EH 实际装载、真实 >64 MiB、精确发布 kill/断电、完整故障/缓存/生命周期、TAPI 完整解析与系统 dylib 身份、资源硬边界等。下一步建议先修 C4/C5 措辞或补证据字段，再继续 23C 补证（macOS TLS、错误 SAN、内部资源归零、更广 close/drain、其它 pass 组合、>64 MiB 真实 CLI、macOS 1B/对抗深 CFG、EH 实际装载、全物料 cache/fault、来源/许可/签名与发布信任根）；23D 仅限域 draft 文档，23E 继续阻断。

## 23C-C4/C5 复审关闭 · 2026-12-16 · 338a7699

**C4/C5 关闭；仍不可进入 23E。** 当前 HEAD `338a769908ccc8bf9a0f9e51888ef0fdbce33bab`，复核 `e0b9f24e..338a7699`：仅修改三份行为文档、`checks/README.md`、`verify-v6.py`、`checks/v6-verification.json` 及本 review 两份文件；无产品代码变化（产品复审代码仍 `6d90a9e3`）。本轮只更新本 review 目录的 `review.json`/`README.md`，保留全部历史快照与 e0b9f24e 轮 `c4_reassessment`，未改产品、证据原始数据、接受记录、冻结或 registry，不 commit/push。`review.json` 已校验为合法 JSON；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。

**C4 关闭：文档已与 `changed_report` 实际行为一致。** 核对 [obfuscation.rs](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs) 第 225–233 行及 [tests.rs](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/tests.rs) 第 257–350 行：[obfuscation README](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/README.md)、[build.md](../../../../../UseDocs/tooling/cli/build.md)、[crypto-cli README](../../../23c/entry-20261215/tls-cancel/crypto-cli/README.md) 三处现均明确：有候选/变换、其它原因或非 `ran` 组合且 `budget_limited=true` 仍 `X11-CLI-OBF-007`；`budget_limited` 非布尔按 `X11-CLI-OBF-008`/inconsistent-transformation-record 拒绝（测试对 `"true"`/`1`/`null` 断言 008）；完全缺失该键走既有 `ran` 分支（按未限流处理，冻结观测插件始终输出布尔字段）；其余必填字段在零候选/预算路径缺失、类型不符或不一致仍失败关闭（12 项畸形/组合变异断言 007）。按上轮建议选择"对齐文档、不收紧 schema"，故未新增缺键变异测试；非预算既有 `ran` 分支对 `eligible_sites` 的既有宽松行为与 `skipped` 记录缺键走既有跳过分支均未改，冻结插件始终输出布尔 `budget_limited` 与数值 `eligible_sites`，无当前产品绕过或虚假 changed 计数。C4 低危文档精度项关闭。

**C5 关闭：v6 零候选计数改为派生断言。** [verify-v6.py](../../../23c/entry-20261215/tls-cancel/crypto-cli/verify-v6.py) 第 39–43 行现从内嵌身份报告逐函数重算（`eligible=false, transformations=0, reason=no_eligible_sites, changed=false`）各 pass 计数，断言等于摘要 `zero_candidate_records`，并断言 `-sub` 为 SUB 23、三 pass 精确为 SUB 23/BCF 1/FLA 0（Windows/WSL 各一套）；第 86 行写入派生的 `zero_candidate_records`，已移除常量 `zero_candidate_sub_accepted`。独立核对两平台 identity 报告：SUB 零候选 23 含 `xiao_application_main`，函数记录字段为 `function/eligible/changed/transformations/reason`（flattening 另有 `skipped`），确无 `budget_limited` 原字段；独立重跑 `verify-v6.py` 输出 `verify-v6: OK ['linux-capabilities-v6', 'linux-v6', 'windows-capabilities-v6', 'windows-v6']`，并重写 `checks/v6-verification.json` 与归档逐字节一致，运行后工作区无额外改动。说明：`checks/verify-v6.log` 自 `6d90a9e3` 起即与本次输出同字节，`338a7699` 实际未改动该日志（提交说明称更新日志仅指重跑一致，无 diff）；文档现收窄为 `-sub`/三 pass 的 SUB/BCF/FLA 计数，并明确内嵌报告不含 `budget_limited`、接受结论由 v5 诊断+修复+v6 构建成功共同支持，无残留"每 pass 23 个"表述。C5 低危证据措辞项关闭；未见新问题。

**CI 核实（gh）。** `338a7699` 的 workspace gates run `49797365847`（attempt 1，HEAD `338a7699`）success，job "Linux workspace gates" success。maintenance run `49797366002` attempt 1 为 failure，其中 "Native differential regression (macOS)" 于 2026-12-16T12:32:23Z 启动、12:47:24Z cancelled，其余 5 job success；attempt 2 全部 6 job success，整 run success。

**残余状态与下一步。** R1/R6/R9/R10/C1/C2/C3/C4/C5 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains。高残余阻断仍为 R2（全物料/依赖闭包与缓存矩阵）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐）；R4/R7/R8 仍缺 macOS TLS/受信错误 SAN/内部资源归零/更广 close/drain/其它 pass 组合（含 `-O1 -fla`）、真实 >64 MiB、macOS 1B/对抗深 CFG、EH 实际装载、完整故障/缓存/生命周期、精确发布 kill/断电、TAPI 完整解析与系统 dylib 身份、资源硬边界等。23D 仅限域 draft 文档，23E 继续阻断；继续 23C 补证与来源/许可/签名/信任根及具名终审。

## 23C-TLS-EDGE / TXN-KILL / IR-64M 复审 · 2026-12-17 · 727d4ea8

**无新增产品缺陷；仍不可进入 23E。** 当前 HEAD `727d4ea8605e7bf1f513c1a6710d0f59fa15571c`，复核 `338a7699..727d4ea8` 的 `aaef552d`、`f1f12f58`、`1e7dffb5`、`7bfe6ffb`、`a6d92c7b`、`0d822c6d`、`9dc8fdfb`、`e2dee4a0`、`12bacfe6`、`727d4ea8`。本轮只修改本 review 目录的 `review.json`/`README.md`，保留全部历史快照，未改产品、证据原件、接受记录、冻结或 registry，不 commit/push。`review.json` 已校验为合法 JSON。verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。完整机器记录见 `review.json#/tls_edge_txn_kill_ir64m_reassessment` 与 `#/new_findings`（C6–C9）。

**变更范围。** `338a7699..727d4ea8` 中已跟踪文件仅修改 `core/rust/crates/xiao-runtime-http/src/http/fixture.rs`、`tls-cancel/crypto-cli/README.md`、`checks/README.md` 与本 review 两份；其余为新增（新 `.github/workflows/ollvm-macos-tls.yml`、`macos-v1/`、`edge-v1/`、`macos-edge-v1/`、`txn-kill/`、`ir-64m/`）。`macos-v1` 自 `1e7dffb5` 后、`edge-v1` 自 `7bfe6ffb` 后、旧 v3–v6 与历史证据均未被改写；未改 ABI/协议/工具清单/默认权限/registry/128× 策略/根 README。

**fixture 别名扩展：限域通过。** 工作区 `fixture.rs` 原始 SHA `d0637484…3ca092`（CRLF）与 `fixture-build.json` 一致，LF 归一 SHA `ae4866d4…23979`；`fixture-source.diff` 与 git diff 逐字节一致（diff SHA `d6293224…b1115`）。该模块与 ABI wrapper 仅在 `cfg(all(feature="b8-evidence", 受支持目标))` 编译；`xiao-runtime-http` 无默认 feature，非 fixture 构建与生产构建不启用 `b8-evidence`。`XIAO_B8_TEST_TLS_HOST` 只在 `XIAO_B8_TEST_LOOPBACK_TLS=1` 的 `with_native_loopback` 内读取并作精确名称别名；`tls_client` 由 `local_name(NAME)` 改为 `tls_active()` 与旧实现等价（旧 `local_name(NAME)` 实质只检查 `fixture.tls`）。`XIAO_B8_TEST_LOOPBACK_TLS=1` 时固定测试根/墙钟/名称映射原本已对客户端生效，别名未引入生产根、证书校验、墙钟或 WebPKI 放宽；别名接受任意非空字符串，但仅限测试夹具显式环境且仍受 WebPKI 名称校验（wrong SAN 被拒）。夹具材料：Windows Runtime 归档字节不变、HTTP 归档变化；WSL Runtime/HTTP 归档均变化（WSL Runtime 变化的成员级差异未归档，见 C7）；核心/清单 SHA 与 v6/txn-kill 一致。未发现非预期产品放宽。

**TLS edge/macOS 证据：限域可信。** [edge-v1](../../../23c/entry-20261215/tls-cancel/crypto-cli/README.md) Windows/WSL 各 5 构建/85 运行，plain/FLA/三 pass 缓存 miss→hit 与 EXE SHA 相同，变换 FLA 23 / 三 pass SUB 2+BCF 576+FLA 22，零候选 SUB 23/BCF 1/FLA 0；受信错误 SAN `wrong.xiao.test` 各变体 exit 3 `HTTP_TLS_FAILED`、stdout 仅控制前缀、对端 `trusted_leaf_used=true`/`certificate_dns_mismatch=true` 握手失败且无 HTTP 请求（与不受信自签对照公开诊断逐字相同，`peer_error_identical=true`，未声称不同错误码）；8 类 close/drain 按 plain 3/FLA 2/三 pass 3 重复并加 3 组×4 并发，全回收/线程结束/逐字一致、无挂起；三 pass 正文 `b"secure"` 逐字节；能力负例各 2 次实际 CLI 均 `X06-RUNTIME-026` 保旧/无新 IR/成功缓存；未混淆 `#[cfg(test)]` 3 项测试仅作补充，混淆内部资源计数归零如实 `not_run`；私钥不在证据、清理记录完整。macOS `macos-v1`（run `49816531045`，HEAD `f1f12f58`，9 构建/55 运行，plain/FLA/BCF/SUB/三 pass）与 `macos-edge-v1`（run `49851999298`，HEAD `9dc8fdfb`，5 构建/85 运行，plain/FLA/三 pass）均 `complete=true`，错误 SAN/8 类 close-drain/3×4 并发/正文/缓存/身份/128×/能力负例与 README 一致；本地重跑 `verify-macos-tls.py`、`verify-macos-edge.py` 到临时输出均通过且与归档 `verification.json` 完全相同；`index.json` 文件哈希、`omitted.json`（仅两个 >1MiB 归档）、单文件 <1MiB、无私钥标记均已复核。当前 `.github/workflows/ollvm-macos-tls.yml` 仅 `workflow_dispatch`（无 push 触发），两个 artifact 均 `if: always()`/`if-no-files-found: error`。CRLF/LF 修复（`0d822c6d`/`9dc8fdfb`）只在 `verify-macos-edge.py` 增加 `sha_lf`/`sha_crlf` 并接受等价归一摘要与记录值相等，其余断言未改；旧证据未改写。未覆盖：内部资源归零、>4 并发、`-O1`/其它 pass、完整 CLI 全集、macOS 1B 等仍如实保留。

**txn-kill：边界证据可信，非断电证明。** Windows/WSL 各 14 用例（10 kill + 4 fault），`complete=true` 仅指脚本跑完，`release_authorized=false`、`r4_closed=false`；README 明确仅进程强杀、无真实断电/写缓存丢失/文件系统 journal/并发发布者/rename 内部杀死。Windows `publish-window-1` 如实记为 `kill_performed=false`（任务进程已先退出，归 post-cache-commit，不计成功 kill）；阶段命中/旧 EXE 保持/新 EXE 完整/stale staging 保留不消费/恢复 miss→hit 与 summary、timeline、清理记录一致。Windows 单 PID `TerminateProcess` 后 Job `KILL_ON_JOB_CLOSE` 采样未见工具残留；WSL `killpg` 后独立 pgrp `opt` 在 0/1ms 仍存活、20ms 自然退出，README 未声称 Linux 父死亡自动收割。缓存故障（损坏 artifact/record→OBF-010、同名阻挡→exit0 `published=true` 缓存不落盘后 miss→hit、Windows share=0 锁→OBF-003 后 hit、WSL 12MiB tmpfs ENOSPC→exit2 `X11-PROTOCOL-007/build`，未冒充内核 errno）与未做项（Windows 盘满、WSL 锁）均一致。独立重跑 `verify-txn-kill.py`（Windows 宿主、无 live）：Windows 973 checks/235 files、Linux 995/243 全部通过（归档 Linux 1000 含 5 项仅 Linux 宿主可读的材料文件检查，无失败）。

**ir-64m：真实 CLI 拒绝，非单测。** 确定性生成 27000（Windows）/29400（WSL）语句源码，实际 Bun CLI `--emit-llvm` plain IR 67,173,535 B / 67,119,026 B，按产品 `canonical_ir`+`isolate_startup` 语义重算 obf `input.ll` 67,173,392 B / 67,118,883 B，超出 64 MiB 上限 +64,528 / +10,019 B；实际 CLI `-O0 -fla --obf-seed 1` 两平台 exit 2 `X11-CLI-OBF-007`/`input-ir-size`（原始 331 B JSON），非 OBF-003、非 `ir-growth-or-size`、非 `time-or-memory-budget`，未超时（33.969s/32.193s）；final IR/growth null，非 128× 触发。plain `--emit-llvm` 诊断峰值 RSS 1.996GB/2.334GB（>1GiB，clang 为主）已在 README 如实披露并说明不是混淆预算路径；拒绝时采样树 RSS 569MB/745MB（50ms 轮询下界）<1GiB。旧 EXE 字节/SHA 保持且输出 `7\n`；无新 IR/缓存/staging；清理记录 14 文件/98,424,443 B 与 12 文件/116,771,643 B 与摘要一致。重跑 `verify-ir-64m.py` 通过（5 项顶层 + 各 37 项平台检查）。未覆盖 `input<=64MiB` 经混淆放大到 final IR >64MiB 的真实 `ir-growth-or-size` 样本及 macOS；候选 core SHA 与 `perf-128-revalidation` 核心一致但 ir-64m 未写明行为源提交（C8）。

**CI 核实（gh API，查询时间 2026-12-16T18:43:52Z）。** `1e7dffb5` gates `49822543296` success；`7bfe6ffb` gates `49831995892` success、maintenance `49831996079` attempt 1/2 macOS job cancelled（其余 5 job success）后 attempt 3 全 6 job success；`a6d92c7b` gates `49837990921` success、macOS workflow `49837991733` 实为 attempt 3 在 edge verify 失败（attempt 1/2 job cancelled 无 step），`0d822c6d` gates `49848925589` success、`49848925281` attempt 1 verify 失败，`9dc8fdfb` gates `49851999320` success、`49851999298` success，`e2dee4a0` gates `49856582477` success，`12bacfe6` gates `49869063653` success；`727d4ea8` workspace gates `49873814491`（Linux workspace gates）在查询时刻仍 `in_progress`，结论待后查。macOS v1 首跑 `49813568378` prepare 步骤失败、`49816531045` success；当前 workflow 仅 dispatch。

**新增低危发现（C6–C9，均 open，不阻断产品/证据结论）：** 见 `review.json#/new_findings`。
- **C6 低 · macOS edge 状态文档过时**：`tls-cancel/crypto-cli/README.md:425-431,441` 仍写 macOS wrong-SAN/并发压力 edge 未测、workflow 未改未 dispatch；`macos/README.md:16-19,25,34-38,244,297` 仍写 edge 当前 `not_run` 且触发含临时 push 分支；`checks/README.md:52` 仍写 macOS edge 待办、工作流未改未 dispatch。与已导入 `macos-edge-v1` 及当前仅 dispatch 矛盾（顶层证据表与 `macos-edge-v1/README.md` 正确）。复现：对三份 README grep `not_run`/`push` 并对照当前 workflow 与证据。
- **C7 低 · WSL Runtime 重建 SHA 变化缺少成员级归档**：`edge-v1/fixture-build.json:62` 仅以 note 声称成员差异为 `anon.*.llvm.<number>`，`verify-edge.py` 只核对新旧 SHA/预期值；仓库无提取的成员/`llvm-nm` 差异文件，无法独立复核该归因（Windows Runtime 字节相同、源码 diff 仅 fixture.rs、HTTP 归档按预期变化）。
- **C8 低 · 证据文档小项精度**：`ir-64m/README.md:3` 写 HEAD `12bacfe6`（证据实际提交为 `727d4ea8`）且未写明候选 core 行为源（SHA 与 `perf-128-revalidation` 一致）；`edge-v1/internal-resources.json:13` 仅列 2 项补充测试，而两平台 Rust 日志与 README/checks 记录 3 passed 含 `abi_http::tests::b8_3b_http_abi`。
- **C9 低 · macOS edge CI 尝试叙述省略**：`macos-edge-v1/README.md:5`、`macos/README.md:11-12` 称首跑 `49837991733` 仅 verify 失败，但 API 显示该 run 为 attempt 3（attempt 1/2 job cancelled 无 step 记录）；`49848925281` attempt 1 verify 失败；`49851999298` 全绿。

**残余阻断与下一步。** R1/R6/R9/R10/C1–C5 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；新增 C6–C9 low open。高残余阻断仍为 R2（全物料/依赖闭包与绝对缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名/信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（`input<=64MiB` 放大到 final IR >64MiB 的真实 `ir-growth-or-size`、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统损坏（本批仅进程强杀）、完整生命周期/故障矩阵、macOS 对抗深 CFG、完整 CLI 全集）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作式 deadline 与真实编译器 RSS 硬边界；plain 诊断峰值已 >1GiB）。下一步建议先修 C6–C9 文档与证据留痕，再继续 23C 补证：input≤64MiB 放大/`ir-growth-or-size` 64MiB 真实样本、macOS 1B 与全物料 cache/fault、EH 实际装载、内部资源可观测**不变量**的合规方案、断电/文件系统故障测试、TAPI 与资源硬边界、R2/R3/R5 来源/许可/签名/终审；23D 仅限域 draft 文档，23E 继续阻断。

## 23C-C6–C9 复审关闭 · 2026-12-17 · fb46e633

**C6–C9 全部关闭；无新增问题或阻断；仍不可进入 23E。** 当前 HEAD `fb46e6330fb9194ab0dc7629d058f5a636c451cf`，复核 `727d4ea8..fb46e633`：仅修改 8 个文档/证据文件（`ir-64m/README.md`、`crypto-cli/README.md`、`checks/README.md`、`edge-v1/fixture-build.json`、新增 `edge-v1/fixture-linux/runtime-member-diff.json`、`edge-v1/internal-resources.json`、`macos/README.md`、`macos-edge-v1/README.md`），无产品、工作流、ABI、清单、registry、接受记录或旧证据（v3–v6/macos-v1）变更；产品代码与上次复核 `727d4ea8` 相同。本轮仅更新本 review 目录的 `review.json`/`README.md`，保留全部历史快照，未改其它文件、不 commit/push。`review.json` 已校验为合法 JSON。verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。机器记录见 `review.json#/c6_c9_reassessment`。

**C6 关闭（macOS edge 状态文档）。** `crypto-cli/README.md`、`macos/README.md`、`checks/README.md` 现均记录 macOS edge run `49851999298`（attempt 1，HEAD `9dc8fdfb`，证据提交 `e2dee4a0`，`complete=true`，5 构建/85 运行）并说明当前 `.github/workflows/ollvm-macos-tls.yml` 仅 `workflow_dispatch`；核对当前 workflow 确无 `push` 触发，`e2dee4a0` diff 确已移除临时 `push.branches`，且 workflow 尚不在 `main`。三份 README 与 `macos-edge-v1/README.md` 中剩余 `not_run` 均为明确历史语境或混淆内部资源计数；四份 README 相对链接全部解析（100/0/28/3，0 断链），新增 `fixture-linux/runtime-member-diff.json` 链接目标存在。C6 关闭。

**C7 关闭（WSL Runtime 成员级差异归档）。** [runtime-member-diff.json](../../../23c/entry-20261215/tls-cancel/crypto-cli/edge-v1/fixture-linux/runtime-member-diff.json) 结构合法且内部自洽：方法为 GNU ar 长名解析、llvm-nm/symtab 与 ELF64 节内容摘要（`.llvm.<digits>` 归一）；旧归档 52,644,464 B/`1ea926fa…cbabc9` 与 `tls-cancel/linux-fixture/archives.json` 一致，新归档 52,644,556 B/`fd0b8272…41416d` 与 `edge-v1/fixture-linux/archives.json` 一致；summary 651 成员/643 字节相同/8 差异且成员名一致，与 8 条成员记录一致；本轮逐条复核 53 个符号名与 48 个节名全部仅为旧后缀 `5288726121899432068` → 新后缀 `10242253568712373375`，无其它差异；归一后节名/非名称节内容相等、`.symtab` 大小相等、无意外符号/节差异与记录一致。旧/新归档已不在 WSL 宿主上（无法独立重新提取），故本轮为 JSON 结构/记录级复核：8 个差异成员保留逐成员新旧大小与 SHA256，643 个相同成员仅保留汇总记录；归档总大小差 +92 B 与成员原始差 +56 B 的 36 B 未在 JSON 中分项（可能来自 ar 符号表成员，未发现矛盾）。C7 按已归档证据记录关闭；`fixture-build.json`、README 与本 JSON 描述一致。

**C8 关闭（ir-64m 与补充测试精度）。** `ir-64m/README.md` 现写证据提交 `727d4ea8`（执行基线 `12bacfe6`；已核 `727d4ea8` 父提交为 `12bacfe6` 且 ir-64m 文件由 `727d4ea8` 新增），并补候选 core 完整 SHA：Windows `7d134117…424fda`、WSL `0ce4ec10…34751d`，分别与两平台 `probe.json`、`perf-128-revalidation/aggregate.json` 的 `core_sha256`（入口 HEAD `4a0f2f8f`）及 `v6-core-build.json` 的 `v5_core_sha256` 一致。行为来源 `2b1408ac` 确为 `6d90a9e3` 祖先；`obfuscation.rs`/`process.rs`/`tools.rs` SHA256 `d2c74eb9…`/`47821cd7…`/`ae6bf047…` 在 `2b1408ac` 与 `4a0f2f8f` 均匹配。`internal-resources.json` 已列全 3 项补充测试（含 `abi_http::tests::b8_3b_http_abi`），与两平台 Rust 日志（3 passed / 0 failed / 0 ignored）及 `edge-checks.json` 一致，源码引用行号有效。C8 关闭。

**C9 关闭（macOS edge CI attempt 历史）。** 本轮经 `gh` API 重新查询：`49837991733` attempt 1/2 的 `macos-tls-arm64` job 均为 `cancelled` 且 0 step，attempt 3（HEAD `a6d92c7b`）edge probe 成功、独立 verify edge 失败；`49848925281` attempt 1（HEAD `0d822c6d`）edge probe 成功、独立 verify 失败；`49851999298` attempt 1（HEAD `9dc8fdfb`）全部步骤成功；`49813568378` attempt 1 仅 prepare 失败；`49816531045` attempt 1 全绿。`macos-edge-v1/README.md` 与 `macos/README.md` 的新叙述与 API 记录一致（`ci.json` 中 `49851999298` 的 `event=push` 源于当时临时 push 触发，`e2dee4a0` 已移除，与文档历史说明一致）。C9 关闭。

**残余状态与阻断。** R1/R6/R9/R10/C1–C9 全部 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains。高残余阻断仍为 R2（全物料/依赖闭包与材料变化缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名/信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（input≤64MiB 放大到 final IR >64MiB/真实 `ir-growth-or-size` 边界、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统故障（现有仅进程强杀）、完整生命周期/故障矩阵、macOS 对抗深 CFG、完整 CLI 全集）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作式 deadline 与真实编译器 RSS 硬边界；plain `--emit-llvm` 诊断峰值已 >1 GiB）。23D 仅限域 draft 文档，23E 继续阻断；下一步继续 23C 上述补证与 R2/R3/R5 来源/许可/签名/终审。

## 23C-IR-GROWTH-64M / MACOS-DEEP-CFG 复审 · 2026-12-17 · 47a90d5b

**两批新证据均限域可信；新增 C10 medium、C11/C12 low（均 open、不阻断当前导入证据）；仍不可进入 23E。** 当前 HEAD `47a90d5b36e9bdc2e6927b0cf728bd6f7c736ad8`，复核 `fb46e633..47a90d5b` 的 `18976bce`（ir-growth-64m）、`8f2ad1f4`（macOS deep CFG workflow/脚本/样本/模板）、`0818e696`（探针变量遮蔽修复）、`47a90d5b`（导入 v1 证据、回填 README、移除 push 触发）。产品代码仍为 `727d4ea8`，未改产品/ABI/清单/策略/接受记录；本轮仅更新本 review 目录的 `review.json`/`README.md`，保留全部历史快照，未改其它文件、不 commit/push。`review.json` 已校验为合法 JSON；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。机器记录见 `review.json#/ir_growth_64m_macos_deep_cfg_reassessment` 与 `#/new_findings`（C10–C12）。

### ir-growth-64m：WSL 真实命中目标 stage，Windows 如实未命中

**WSL（目标命中，证据充分）。** 确定性分支丰富源码 13,081 B / SHA `cbf5f522…d7583`（生成器 `gen-branchy-xiao.py` SHA `60b2c784…6759b`，本轮独立重放生成器确认字节/SHA）。实际 Bun CLI `-O0 -sub -bcf -fla --obf-seed 1 --json` 返回 exit 2、`X11-CLI-OBF-007`、stage **`ir-growth-or-size`**；原始 stdout 335 B/SHA `df7d691f…c734a` 与 `probe.json` 记录一致，stderr 空。独立 opt 重放（flags 与 `obfuscation.rs:461-480` 逐项一致，仅诊断）测得：plain `--emit-llvm` IR 661,066 B，canonical 与 plain 相等、startup main 143 B，混淆 input **660,923 B**（≤64 MiB，且在 0.5–4 MiB 区间）；optimized 877,752 B；raw obfuscated 67,108,800 B（LF、无 CRLF）、canonical 67,108,780 B；final = canonical + startup = **67,108,923 B = 64 MiB + 59 B**；**ratio 101.53818675× ≤128×**（input×128=84,598,144，final 低 17,489,221 B），因此排除仅 128× 分支；input 远低于 64 MiB 排除 `input-ir-size`；报告 46/46 必需函数均有三 pass 记录，sub 变换 1 函数/1 次、bcf 46/1,448 次、fla 46/46 次，`budget_limited=0`、`skipped=0`、`function skip=0`，`clean_for_product=true`，排除 `pass-budget-throttled`/`upstream-budget-skip`/OBF-008；raw 67,108,800 ≤64 MiB 说明未触发 `.ll` 扫描守卫；实际墙钟 22.95 s<300 s、50 ms 采样树 RSS 峰值 377,135,104 B≈359.7 MiB<1 GiB（458 样本），排除超时/RSS。校准小样本（input 48,915 B→final 4,400,848 B，89.97×）由实际 CLI 成功构建并读取内嵌 identity，其 `source_ir_sha256=61a80961…`、`startup_sha256=785b06c0…`、`final_ir_sha256=e8875ee7…` 与独立重放逐字节一致（`hashes_match=true`），支持主样本诊断 final/ratio 与产品同 flags。旧 EXE 7,009,704 B/SHA `7d915500…3c48` 拒绝前后保持且输出仍为 `7\n`；无新条目/新 IR/成功缓存/`.xiao-obf-*` staging；清理记录 40 文件/120,742,104 B，本轮确认 WSL `/root/23cg-final-wsl` 已不存在。

**Windows（目标未命中，归因与诚实性成立）。** 同源源码在 Windows lowering 下 input **691,230 B**（≤64 MiB），独立 opt 重放 raw **67,902,626 B**（CRLF 755,466 行）、canonical 67,147,140 B、final **67,147,283 B**（64 MiB+38,419 B）、ratio **97.14173719×** ≤128×；报告同样干净，校准 identity 哈希（`9a1a2e68…`/`785b06c0…`/`c6ca26a9…`）与独立重放一致。实际 CLI 返回 exit 2、`X11-CLI-OBF-007`、stage **`time-or-memory-budget`**（非 `ir-growth-or-size`），stdout 339 B/SHA `bdf9dda7…357a`、stderr 空、墙钟 18.438 s、采样树 RSS 304,914,432 B≈290.8 MiB（325 样本）。因果链可复核：固定 Windows `opt.exe` 逐行 CRLF，使 raw−canonical=755,486 B>startup 143 B；若 raw≤64 MiB 则 final≤64 MiB−755,343 B，不可能 >64 MiB；要让 final>64 MiB 必先 raw>64 MiB，而 `core/rust/crates/xiao-codegen-llvm/src/obfuscation/process.rs:163-171` 在工具运行轮询中扫描 cwd 的 `.ll`/`.bc>IR_BYTES` 并置 exceeded，`:220` 返回 `failure(7,"time-or-memory-budget")`，先于 output-verify/`check_ir_size`。实际墙钟<300 s、外部采样 RSS<1 GiB 排除超时/1 GiB 预算；归因由源码、raw 大小与墙钟/RSS 排除共同支持（产品未暴露内部守卫日志，属推理而非守卫直接日志；不是伪造）。README、`summary.json`、`probe.json`（`target_triggered=false`）与 `verify.json` 均明确 Windows **未到达** `check_ir_size`/`ir-growth-or-size`，诊断 final/ratio 仅用于平台差异说明，未冒充产品观察值，诚实区分充分。产品把 `.ll` 大小守卫归入 `time-or-memory-budget` stage 属既有诊断粒度，本批未改亦不计为新缺陷。

**复核与文件约束。** 本轮在临时副本独立重跑 `verify-ir-growth-64m.py`：12 顶层检查 + Windows 51 + WSL 51 全部通过；`summary.json` 重生成与归档完全相同，`verify.json` 仅副本额外 `.git` 文件列表不同、检查均通过。原始 stdout/stderr 日志 SHA 与 probe 记录逐项匹配。证据 52 文件均 <1 MiB、无 `__pycache__`/`.cmd`/大 IR/EXE；Windows 临时工作目录 `D:/Temp/23cg-final-win` 已不存在。README 无相对链接。样本末尾 6,944 B 字符串常量作为 1 字节尺寸旋钮已在 README 明确披露（同时计入 input 与 final；无旋钮 code-only 形状约 102×），非伪造 IR；每平台单次运行、RSS 为 50 ms 轮询下界，未声明瞬时硬峰值。**C12 low**：README 第 26 行“每个函数都被三 pass 实际变换”与报告/第 12 行不一致（sub 仅变换 `xiao_entry` 1/46；bcf/fla 46/46），见下。

### macOS deep CFG：真机成功/拒绝证据与导入可信，门禁仍偏宽

**工作流与样本。** `.github/workflows/ollvm-macos-deep-cfg.yml` 当前仅 `workflow_dispatch`（`47a90d5b` 已移除临时 push；运行 `49893736704` 当时使用推送触发，`ci.json` 的 `event=push` 与历史一致），单 job `macos-deep-cfg-arm64`、`runs-on: macos-15`、120 分钟、`contents: read`、按 ref 并发不取消；上传 `if: always()`、`if-no-files-found: error`、artifact 名 `ollvm-macos-deep-cfg-49893736704-1`。5 个样本源与 `perf-128-revalidation` stress 副本逐字节一致：wide-16 805 B/`8038c111…`、deep-8 804 B/`210b4e1e…`、deep-24 4,452 B/`5a5e5f25…`、nested-loops 171 B/`6c95abfa…`、condition-empty 41 B/`da42fd07…`；形状分别为 16 连续条件链、8/24 层嵌套条件、双层循环+分支、空输出条件，plain 预期 stdout 分别为 `1\n0\n136\n`、`1\n0\n1\n`、`1\n0\n1\n`、`6\n`、空。

**运行、artifact 与导入一致性。** GitHub API 核对 run `49893736704` attempt 1、HEAD `0818e696`、workflow 名、`macos-deep-cfg-arm64` job 全步 success、总结论 success、runner macOS 15.8.3 arm64、artifact 名与 digest `sha256:58f57b35…10a47`（4,536,996 B）。本轮实际下载该 artifact：156 文件与导入的 `macos-deep-cfg-v1/` 对应文件 SHA256 全部一致（v1 仅多本地 `README.md`）；`index.json` 155 条路径/大小/SHA 全部匹配，v1 共 157 文件，单文件最大 433,448 B（<1 MiB），v1 无 `PRIVATE KEY-----`、`server-key*`/`untrusted-key*`/`*.pk8`；父/子 README 相对链接 23+1 条全部可解析。`setup/compiled-macos-manifest.json` 不可变字段与当前 `macos.json` 一致；隔离构建 core SHA `4968295f…`（56,784,520 B）、runtime SHA `7570695d…`（35,613,080 B）、manifest SHA `e2fb000e…`；startup-object 实测 crt1.o 存在（SHA `261e8308…`）、crti/crtn 不存在。

**13 builds 结果与断言强度。** `complete=true`、`release_authorized=false`；13 = 5 plain success + 3 triple success + 3 triple-repeat success + 2 rejected，因此 **11 success = 5 plain + 3 triple + 3 repeat**，另 2 rejected；未把拒绝写成成功。成功行由探针与独立 verify 双重核对：CLI exit 0 且 JSON exit_code=0；运行二进制 exit 0、stdout/stderr 与 golden/plain 逐字节一致；无辅助 IR；内嵌 identity 校验 domain=`xiao.obfuscation.v1`、target `aarch64-apple-darwin`、budget policy `23c-128x-64MiB-300s-1GiB-v1`、passes `[sub,bcf,fla]`/seed 1/optimization 0、core SHA、tools 文件角色+SHA 与 compiled manifest 相等、runtime archive SHA 进入链接输入、三 pass 变换计数均 >0；首次 cache miss→repeat hit，repeat 的 EXE SHA 与 identity 完全相等；只读观察 staging 的 `input.ll`/`obfuscated.ll`/`embedded.ll` 重建 canonical final IR，必须匹配 identity `final_ir_sha256`/`source_ir_sha256`，且 final≤128×input、≤64 MiB。实测：wide-16 input 68,527 B→final 1,788,932 B（26.11×，sub 1/bcf 64/fla 1），deep-8 31,887 B→2,841,738 B（89.12×，sub 1/bcf 63/fla 2），deep-24 56,987 B→1,740,327 B（30.54×，sub 1/bcf 64/fla 1），均远低于 128×/64 MiB；repeat 缓存命中、EXE/identity 一致。拒绝行：nested-loops `X11-CLI-OBF-008`/`zero-changed`，condition-empty `X11-CLI-OBF-007`/`ir-growth-or-size`（拒绝快照 input 494 B、obfuscated 88,432 B≈179×>128×，为 last-observed 可能竞态快照，仅作观察不作 identity 证明）；两者均旧 sentinel EXE 保持、无辅助 IR、缓存 fresh 前后为空、无 identity/运行日志、无孤儿/超时、无 runtime_exit。全 13 builds harness timeout=false、orphans=[]、采样单 PID 峰值≤1 GiB 且成功行均采到 Bun；最大构建墙钟 21.10 s，最大采样树峰值 388,055,040 B，实际最大采样间隔 0.3449 s；README 明确披露 `/bin/ps` 树采样为下界、共享页重复计、插件共享 opt 地址空间、短命进程可能漏采、不清页缓存，未证明瞬时编译器 RSS 或运行期 RSS/吞吐。限制补充：探针仅对非 repeat 构建强制 Bun/RSS 采样门禁（当前 repeat 记录亦有 Bun 且 <1 GiB）；拒绝快照可能竞态；5 个小样本仅 O0 三 pass。

**首次运行与修复历史。** API 核对首跑 `49888096451`（HEAD `8f2ad1f4`）：attempt 1 job `macos-deep-cfg-arm64` 结论 cancelled、0 steps（19:44:24Z–19:59:24Z；run attempt 级 API 结论为 failure），attempt 2 在 probe 步骤失败，日志确为 `KeyError('stdout')`（`probe-macos-deep-cfg.py:448`，因 `for sample in samples` 遮蔽 `build_case` 参数 `sample`）。`0818e696` 仅将循环变量改为 `obs`（5+/5-），未改断言/阈值/产品；`49893736704` 于修复后全绿。README 叙述与日志实质一致（attempt 1 cancelled 为 job 级描述，run attempt 级为 failure，可在文档中注明层级）。

**C10 medium（open，不阻断当前导入证据）：允许拒绝集合过宽且无逐样本期望。** 探针/verify 使用显式 16 个 stage 允许集合（OBF-007：budget-job-assign/create/resume、build-time、identity-directory-depth、identity-resource-budget、input-ir-size、ir-growth-or-size、link-script-token-budget、link-text-size、memory-budget、pass-budget-throttled、time-or-memory-budget、upstream-budget-skip；OBF-008：unsupported-skip、zero-changed），非任意通配，且旧产物/缓存/identity/孤儿保护真实；但对固定 5 样本没有任何逐样本期望或最小成功要求，`budget-job-*`/环境失败也被当作允许拒绝。复现：在 `macos-deep-cfg-v1` 临时副本把已成功的 `wide-16-triple` 改为 rejected/`X11-CLI-OBF-007`+`time-or-memory-budget`、删去其 repeat、汇总改为 9 success/3 rejected（12 builds），`verify-macos-deep-cfg.py` 仍退出 0（`OK 12 builds 9 success 3 rejected`）。这意味着未来 wide-16/deep-8/deep-24 从成功回归为超时/RSS/作业失败，或 condition-empty 换为无关 stage，仍会被记为 rejected 且 complete=true；当前运行结果并未被影响（11 success/2 rejected 已逐项核实），也不构成产品失败关闭绕过。建议按固定语料/策略冻结逐样本期望（3 个成功样本必须三 pass 成功+repeat；nested-loops 允许 zero-changed/unsupported-skip；condition-empty 期望 007/ir-growth-or-size），环境/作业失败归失败而非拒绝。

**C11 low（open，不阻断）：push 移除后本地 contract 与 README 过期。** `47a90d5b` 已将 workflow 改为仅 `workflow_dispatch`，但 `check-contracts.py:29` 仍断言 `workflow['on']['push']['branches'] == ['codex/23a-ollvm-probe']`（对当前 workflow 访问 `['on']['push']` 得 `KeyError 'push'`，重跑必失败）；`checks/contracts.json`、`workflow-contract.log`、`local-validation.json` 仍记录 `push_branches`；`README.md:84-86` 仍写“当前含临时 push…导入后移除”，与 README 顶部/第 11 行及当前 workflow 矛盾。建议更新检查脚本为 dispatch-only/标记旧 checks 为移除前快照、重新生成并改 README 触发说明为历史。另首跑 attempt 1 的层级精度见上，属同一文档精度类，不单独阻断。

**C12 low（open，不阻断）：ir-growth README SUB 措辞。** `ir-growth-64m/README.md:26` 写“必须让每个函数都被三 pass 实际变换且无跳过”，但插件报告（两平台）substitution `transformed_count=1`（仅 `xiao_entry`）、`records=46`，bcf/flattening 为 46/46；同文件第 12 行已正确写 sub 1/46。仅文档精度，不影响测量与断言；建议改为“每函数均有逐 pass 记录且无跳过；bcf/fla 变换 46/46，sub 变换 xiao_entry（1/46）”。

### CI 核实（gh API，查询时间 2026-12-16T20:34Z）

- `8f2ad1f4` workspace gates `49888096086` success；`0818e696` workspace gates `49893736670` success；macOS deep CFG run `49893736704` success（attempt 1，HEAD `0818e696`）。
- `8f2ad1f4` deep CFG run `49888096451` attempt 1 job cancelled/0 steps、attempt 2 probe KeyError failure（历史保留）；未触发 maintenance。
- `18976bce` workspace gates `49885669884` conclusion **cancelled**：Linux workspace gates job 在 `Run workspace gates` 被取消（19:44:39Z，被随后 `8f2ad1f4` 推送取代），非失败；该提交未触发 maintenance。
- `47a90d5b` workspace gates `49897360462`（attempt 1，HEAD `47a90d5b`）查询时仍为 **in_progress**：`Linux workspace gates` 正在 `Run workspace gates`，无最终结论，尚不能记 success/failure；该 HEAD 仅触发 workspace gates，deep CFG workflow 因仅 dispatch 未触发，未见 maintenance。

### 残余阻断与下一步

R1/R6/R9/R10/C1–C9 保持 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；新增 C10 medium、C11/C12 low 均 open（C10 仅影响 deep CFG 回归门禁，不阻断当前导入证据；C11/C12 文档/本地检查）。高残余阻断仍为 R2（全物料/依赖闭包与材料变化缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（Windows 实际 `ir-growth-or-size` 目标未命中、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统故障（现有仅进程强杀）、完整生命周期/故障矩阵、完整 CLI 全集）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作 deadline 与真实编译器 RSS 硬边界；plain `--emit-llvm` 诊断峰值曾 >1 GiB，新采样为下界），另 C10 回归门禁。下一步建议先修 C10（冻结逐样本期望/收窄允许集合）与 C11/C12 文档/检查漂移，继续 23C 补证 Windows 真实 `ir-growth-or-size`、macOS 1B/内部资源可观测不变量/EH 实际装载/全物料 cache/fault/断电与 TAPI/资源硬边界，并推进 R2/R3/R5 来源、许可、签名信任根与具名终审；23D 仅限域 draft 文档，23E 继续阻断。

## C10–C12 修复复核 · 2026-12-17 · b1c6df73

**C10/C11/C12 均已 closed，无新问题；产品代码与旧证据未改，整体阻断不因本批改变。** 当前 HEAD `b1c6df73666fb96f0672edeb9331f87ac51b2558`（相对 `47a90d5b` 仅 1 个本地提交、尚未推送，故无该 HEAD 的 GitHub Actions 运行记录）。`git show --stat b1c6df73` 仅 9 个脚本/测试/检查/README 文件（398+ / 110-）：`macos-deep-cfg/{README.md,probe-macos-deep-cfg.py,verify-macos-deep-cfg.py,check-contracts.py,checks/*}` 与 `ir-growth-64m/README.md`；产品代码仍为 `727d4ea8`，未改 ABI/清单/策略/接受记录。`git diff 47a90d5b..b1c6df73` 未触及 `macos-deep-cfg-v1/`（含 13 builds 证据与旧 `verification.json`）、`ir-growth-64m/{windows,wsl,summary.json}`；归档 `macos-deep-cfg-v1/macos-deep-cfg.json` 的旧 16 单元 `allowed_rejections` 字段保留为历史，新 verify 不依赖该字段。本轮仅更新 review 两文件，不 commit/push。`review.json` 合法，机器记录见 `review.json#/deep_cfg_c10_c12_fix_reassessment` 与 `#/final_23c_review_b1c6df73`；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`、`stage_23e_allowed=false`。

### C10 closed：冻结逐样本期望并收窄允许拒绝

探针与独立 verify 现在共享完全一致的 `EXPECTED_OUTCOMES` 与 `ALLOWED_REJECTIONS`：`wide-16`/`deep-8`/`deep-24` 必须三 pass **success 且 repeat 缓存命中**；`nested-loops` 必须 **`X11-CLI-OBF-008/zero-changed`**；`condition-empty` 必须 **`X11-CLI-OBF-007/ir-growth-or-size`**；5 个 plain 构建必须全部 success；拒绝允许集合收紧为精确 2 单元，旧允许的 `time-or-memory-budget`/`memory-budget`/`budget-job-*`/`pass-budget-throttled`/`upstream-budget-skip`/`unsupported-skip`/`input-ir-size` 等全部移除。探针在主循环断言 plain 成功、各样本期望 status/code/stage、成功样本 repeat 执行并成功；verify 由冻结 repeat 标志推导期望 case 集合（拒绝样本不得有 repeat、成功样本不得缺 repeat），并逐样本断言状态/精确码与 stage。`check-contracts.py` 断言 probe/verify 常量与自身 `FROZEN_OUTCOMES` 完全相等，并覆盖 15 类非法拒绝单元与 11 类篡改。

**独立重跑全部通过。** `probe-macos-deep-cfg.py --self-check` exit 0（`self_check/parse_ps/descendants/rejection_contract/outcome_expectations` 均 true，host `win32/AMD64`，`macos_execution=false`）；`verify-macos-deep-cfg.py --receipt macos-deep-cfg-v1` exit 0，输出 `verify-macos-deep-cfg: OK 13 builds 11 success 2 rejected`，输出 JSON 与归档 `verification.json` 语义完全相等；`check-contracts.py` exit 0 并输出 `2 allowed rejection cells; 15 invalid rejection classes blocked; 4 workflow negative cases rejected; 13-build synthetic receipt verified; 11 tamper classes rejected; finalize bounds/secret checks passed`，重跑后受管 checks 文件（contracts.json/workflow-contract.log）内容无改动。另在临时 v1 副本上独立构造变异（非产品运行）均被 verify 拒绝：`wide-16` 成功改 `OBF-007/ir-growth-or-size` 并删 repeat → exit 1（缺 `wide-16-triple-repeat`）；保留 repeat 的同类变异 → exit 1（`sample outcome mismatch`）；`nested-loops` 改 `OBF-007/time-or-memory-budget`、`OBF-007/memory-budget`、`OBF-008/unsupported-skip` 或错误 stage `OBF-007/ir-growth-or-size` → 均 exit 1（`sample rejection mismatch`）；`condition-empty` 强行改 success 且无 repeat → exit 1。C10 关闭。范围提示（非缺陷）：期望针对固定 5 样本/O0/既有策略冻结，未来新增样本、改动 flags 或平台结果变化会使探针/verify 失败关闭，需显式复核并更新期望。

### C11 closed：dispatch-only 合同、日志与 README 同步

当前 `.github/workflows/ollvm-macos-deep-cfg.yml` 仅 `workflow_dispatch`。`check-contracts.py` 改为断言 `on` 为映射且精确集合为 `{'workflow_dispatch'}`，并新增 4 个负例（缺 `workflow_dispatch`、同时含 `push`、仅 `push`、额外 `schedule`）均须失败；`checks/workflow-contract.log` 与 `checks/contracts.json` 已按 dispatch-only 重生成，`checks/local-validation.json` 同步记录 `dispatch_only=true`/`push_trigger=false`/`temporary_push_removed_in=47a90d5b`/4 负例/2 单元/15 非法类/11 篡改类。移除 push 前的旧日志完整保留为 `checks/workflow-contract-push-era.log`（提交 blob 249 字节 LF，与 `47a90d5b` 的旧 `workflow-contract.log` 逐字节一致）。`macos-deep-cfg/README.md` 触发说明与历史段已改为当前仅 dispatch、临时 push 于 `47a90d5b` 移除；全文搜索无“当前仍含 push”残留。C11 关闭。

### C12 closed：ir-growth README SUB 措辞精确

`ir-growth-64m/README.md:26` 已改为“每函数均有逐 pass 记录且无跳过（bcf/fla 变换 46/46；sub 仅变换 `xiao_entry`，1/46）”。独立核对 `wsl/probe.json` 与 `windows/probe.json` 的 `report.passes`：substitution `records=46`、`transformed_functions=["xiao_entry"]`、`transformations_total=1`；bcf/flattening 变换 46/46（bcf 共 1,448 次、fla 46 次），与同 README 第 12 行及表格第 98 行一致。C12 关闭。

### 备注与残余阻断

- 非缺陷观察：`checks/local-validation.json` 仍由人工维护（`check-contracts.py` 不写该文件），但更新值与重生成 `contracts.json`/`workflow-contract.log` 一致；`py-compile.log`/`actionlint.log`/`docs-gates.log` 本批未重跑，内容为通用命令与 exit=0，修改后脚本 `py_compile` 成功；Windows 工作区 CRLF 与提交 blob LF 为 checkout 换行转换，不影响提交内容。C10 负例测试侧重固定样本期望与精确 2 单元结构，旧 `OBF-008/unsupported-skip` 单元由精确字典断言与 `wrong-stage-rejected`/独立变异覆盖。
- 残余状态：R1/R6/R9/R10/C1–C12 全部 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains。高残余阻断仍为 R2（全物料/依赖闭包与材料变化缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（Windows 实际 `ir-growth-or-size` 目标未命中、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统故障（现有仅进程强杀）、完整生命周期/故障矩阵、完整 CLI 全集）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作 deadline 与真实编译器 RSS 硬边界；plain `--emit-llvm` 诊断峰值曾 >1 GiB，新采样为下界）。
- 下一步：继续 23C 补证 Windows 真实 `ir-growth-or-size`、macOS 1B/内部资源可观测不变量/EH 实际装载/全物料 cache/fault/断电与 TAPI/资源硬边界，并推进 R2/R3/R5 来源、许可、签名信任根与具名终审；23D 仅限域 draft 文档，23E 继续阻断。

## 23C-CLI-SUITE 复审 · 2026-12-17 · a643582d

**CLI 全集遗留失败修复限域可信；无新阻断，新增 C13 low（Windows 经 cmd 后中止/超时只杀 cmd，孙子进程可能残留）；整体阻断不因本批改变，仍不可进入 23E。** 当前 HEAD `a643582d091af1af7080e1d9efec62b337c5a0d2`（父 `21cf343fec3f9c11cc19282137adc3818f73a88d`）。复核 `21cf343f..a643582d`：21 文件、1539+ / 43-；其中产品/测试 5 文件（`cli/ts/src/ui/git.ts`、`ui/git.test.ts`、`repl/multiline.test.ts`、`main.test.ts`、`environments/activation.test.ts`）与新增证据 16 文件（`docs/DevDocs/assets/23c/entry-20261215/cli-suite/**`）。产品 Rust/核心、协议/ABI/清单/策略/接受记录未改；`git diff --name-only 21cf343f a643582d` 在新 `cli-suite/` 之外没有任何 23c 证据变更，旧证据（含 `tls-cancel/crypto-cli/checks/ts-tests.log` SHA256 `89b92a6b…577e8` 与 `linux-ts-tests.log` SHA256 `dbe6461d…d86e`）在父子提交间逐字节相同。本轮仅更新 review 两文件，未改产品/证据/接受记录，不 commit/push。`review.json` 为合法 JSON；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`、`stage_23e_allowed=false`。机器记录见 `review.json#/cli_suite_reassessment`、`#/final_23c_review_a643582d` 与 `#/new_findings`（C13）。

### 产品 git.ts：固定参数、无注入、跨平台与诊断契约保留

- **Windows 启动**：`readGitStatus` 在 `process.platform === "win32"` 时取 `env.ComSpec ?? process.env.ComSpec ?? "cmd.exe"`，以 `spawn(command, ["/d", "/s", "/c", "git", "status", "--porcelain=v2", "--branch"], { shell: false, windowsHide: true, cwd, env, stdio: [...] })` 启动。参数为固定常量，无 shell 字符串拼接、无用户输入进入命令行；`cwd`/`env` 经 spawn 选项传递而非拼进命令；`/d` 禁用 AutoRun，`/s` 固定引号处理，固定参数无 `&|<>^%` 等元字符，不构成命令注入。ComSpec/PATH/PATHEXT 解析沿用调用方传入环境（受信本地工具环境，未扩大威胁模型；cmd 可能解析 `git.cmd`/`git.bat` 属 PATH 信任边界，非用户输入透传）。`env.ComSpec` 为空串时直接 spawn 空路径会 ENOENT→unavailable，未观察到异常路径。
- **非 Windows 不变**：其他平台仍 `command="git"` 与精确三参数，`shell:false`，无行为变化；`parseGitStatus`、250ms 超时竞态、AbortSignal 取消、stdout/stderr 各 64KiB 上限、退出码处理均未改，外部可观察的成功/失败/超时/中止契约保留。
- **ENOENT 映射**：仅 Windows、`code !== null`、stdout 为空且 stderr 匹配 `/(?:'git'|"git")/iu` 时映射为 `{code:"ENOENT"}`，进而 `unavailable`；本轮在临时目录以 `PATH=C:\Windows\System32`（无 git）真实调用 `probeGitSummary` 复测得到 `{"summary":null,"diagnostic":{"code":"X11-REPL-GIT-001","reason":"unavailable"}}`。该判据为文本启发式（非 cmd 专用退出码/固定句式），本地化或非零 git 错误若 stderr 恰含带引号 `'git'` 且 stdout 为空可能误归 unavailable；未构造出现实复现，且无直接单测覆盖真实 cmd 缺失路径（既有缺失单测为注入 `runStatus` 抛 ENOENT），记非阻断观察。
- **C13 low（open，不阻断）**：Windows 引入 `cmd.exe` 中间进程后，超时/中止/输出超限路径仍仅 `child.kill()`；Node/Windows `TerminateProcess` 只杀直接子进程。本轮独立复现：`spawn(cmd.exe, ["/d","/s","/c","ping","-n","30","127.0.0.1"])`，700ms 后 `child.kill()`，再等 700ms 目标 `PING.EXE` 仍存活（随后人工 taskkill 清理）。即 `probeGitSummary` 超时/中止/限长时可能遗留 `git.exe` 孙子进程直到自然退出；此前直接 spawn 杀的是 `git.exe` 本身。探测结果/诊断/时限仍即时返回，`git status` 只读且短命，未证明数据损坏或输出错误；建议用 Windows Job Object 或 `taskkill /T /PID` 终止进程树，并在 Windows 冷启动/超时测试加孤儿检查。既有 `git.test.ts` 的冷启动测试只断言返回/时限，不检查子进程树，故未捕获该项。

### 测试改动：仅消除竞态/环境依赖，未删弱断言

- **`ui/git.test.ts`**：Windows 冷子进程改为 `Bun.spawn([ComSpec,"/d","/s","/c", process.execPath, scriptPath])`，脚本写入临时目录 `probe.ts`（避免 `-e` 内联）；子进程仍是全新 Bun 进程、冷加载 `git.ts` 并首次调用 `probeGitSummary`。断言未变：`exitCode=0`、stderr 空、耗时 `< spawnBudgetMs`（既有 mingw64/PATH 放宽保留）、JSON 摘要 `{branch:"main",ahead:null,behind:null}`、第二次直接探测、detached 后 `no-branch`；清理保留。写 `probe.ts` 到初始化后的临时仓库不影响解析的 branch 头部断言。
- **`repl/multiline.test.ts`**：8 个失败用例把固定 `setTimeout(0/5/10/15/20)` 换为既有 `waitFor`（2s 期限，超时抛错），等待 raw mode 与 data 监听就绪、确认态可见、输出/错误/尺寸重绘完成或 raw mode 恢复后再写入/结束；其中两例新增 `printed` 收集仅用于同步。所有原有 `expect`（退出码、state.lines、commands、requests、raw 恢复、终端序列、错误文本、标题重绘）逐项保留；未新增/删除 skip，未改 timeout 配置。
- **`main.test.ts`**：`--inLF` 用例三处固定延时换成 `waitFor`（就绪、确认态、执行输出）；原有 `session===0`、请求文本 `first\nsecond`、输出包含断言保留。
- **`environments/activation.test.ts`**：仅对测试生成的临时 `hook.ps1` 的 `powershell.exe` 子进程加 `-ExecutionPolicy Bypass`（默认 Restricted 机器可运行真实 hook），产品激活脚本/断言不变；Windows 该项实测 13 pass/4 skip。

### 证据与独立复验

- **日志自洽**：`windows-before-restricted-policy.log` 252 pass/5 skip/13 fail（1 Git 冷启动 + 12 PowerShell 激活）；`windows-before.log`（`PSExecutionPolicyPreference=Bypass`）264/5/1，失败项 exit 143 @2318.90ms 与旧证据 2280.89ms 同类；`windows-after.log` 265/5/0、1347 expect、270 tests/37 files/85.39s；`linux-before.log` 256/6/8（旧日志第 9 项本次偶发通过，README 已披露）；`linux-after.log` 264/6/0、1343 expect、28.84s；旧 WSL 日志 255/6/9 与 `summary.json`/README 一致；专项 Windows/WSL 均 30 pass/0 fail/316 expect；`windows-typecheck.log`、`linux-typecheck.log` 为空且记录 exit 0；docs/usedocs/layout 三日志均通过；`root-cause-evidence.txt` 记录 Bun 直接 spawn 约 10s vs cmd ~0.1–0.2s 与真实 CLI 20.8s→0.877s 对照。`summary.json` 的 head 为基线 `21cf343f`，与修复前证据定位一致。
- **本轮独立重跑**：Windows `bun test cli/ts` **265 pass/5 skip/0 fail/1347 expect**（83.75s）；WSL Ubuntu-26.04 `bun test cli/ts` **264 pass/6 skip/0 fail/1343 expect**（30.06s，WSL layout 未跑沿用约定）；`bun x tsc --noEmit -p tsconfig.json` Windows/WSL 均 exit 0；Windows `git.test.ts` 4 pass/16 expect、`activation.test.ts` 13 pass/4 skip、`multiline+main` 41 pass/166 expect；WSL 专项 30 pass/0 fail/316 expect；Windows `check:docs`/`check:usedocs`/`check:layout` 均 exit 0。真实 CLI 冷启动（临时 `global.xiao` 开启 `[CLI] git = {summary=true}`，空 stdin）本轮复测约 671ms，仅提示符、无 `X11-REPL-GIT-001 timeout`（该临时目录非 Git 仓库，故仅证明探测不再 20s 超时，不声称显示分支摘要）。
- **证据小注（非缺陷）**：`cli-suite/README.md:7` 仍写“未 commit/push”，与证据已由 `a643582d` 入库的事实并存；同类旧证据 README 通常写“执行期间未 commit/push，本证据目录由 `<commit>` 提交入库”，建议后续措辞对齐。未改证据文件。

### CI 核实

- `a643582d` workspace gates run `49910321638`（push，HEAD `a643582d`）：查询时间 2026-12-16T21:43Z 为 **in_progress**（`Setup Rust` 后进入 `Run workspace gates`），无最终结论，**不计通过/失败**；需后续查终态。workspace-gates `push.paths` 含 `cli/**`、`docs/**`，故该提交触发。
- maintenance：`.github/workflows/maintenance-regression.yml` 的 `push.paths` 仅含 `.github/workflows/maintenance-regression.yml`、`core/rust/**`、`tests/**` 指定目录、`docs/UseDocs/library/**`、指定 `tools/gates/*` 与 `docs/DevDocs/assets/20o-*`/`stdlib/**` 等；`a643582d` 仅改 `cli/ts/**` 与 `docs/DevDocs/assets/23c/entry-20261215/cli-suite/**`，均不在其中。`gh api .../actions/runs?head_sha=a643582d…` 仅返回 workspace gates `49910321638`，未触发 maintenance。
- 旧 `21cf343f` workspace gates `49900426934` 结论 success（`gh run view` 复核）。

### 残余阻断与下一步

R1/R6/R9/R10/C1–C12 保持 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；新增 C13 low open。高残余阻断仍为 R2（全物料/依赖闭包与材料变化缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（Windows 实际 `ir-growth-or-size` 目标未命中、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统故障（现有仅进程强杀）、完整生命周期/故障矩阵；**Windows/WSL 完整 CLI 全集现已 0 fail，macOS 完整 CLI 全集尚未运行**）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作 deadline 与真实编译器 RSS 硬边界；plain `--emit-llvm` 诊断峰值曾 >1 GiB，新采样为下界）；低残余为 C13。23D 仅限域 draft 文档，23E 继续阻断。下一步建议：修复/评估 C13 进程树清理并为 Windows 超时路径补孤儿断言，补跑 macOS 完整 CLI 全集与 typecheck/专项，按既有队列继续 23C 其余补证（Windows 真实 `ir-growth-or-size`、macOS 1B/内部资源可观测不变量/EH 实际装载/全物料 cache/fault/断电与 TAPI/资源硬边界）并推进 R2/R3/R5 来源、许可、签名信任根与具名终审。

## 23C-C13 关闭复核 · 2026-12-17 · 6ef29489

**C13 low 已由 `6ef29489` 关闭；未发现新缺陷；整体阻断不因本批改变，仍不可进入 23E。** 当前 HEAD `6ef29489591776c4f3f7418fe560ad38cd6aa453`（父 `a643582d091af1af7080e1d9efec62b337c5a0d2`）。复核 `a643582d..6ef29489`：15 文件、702+ / 5-；产品/测试 2 文件（`cli/ts/src/ui/git.ts` +28/-2、`ui/git.test.ts` +87/-1）与 `docs/DevDocs/assets/23c/entry-20261215/cli-suite/**` 的 `README.md`/`summary.json` 更新及 11 个新 C13 日志（含 `c13-orphan-check.log`）；无其他目录改动，旧证据（含 `commands.txt`、`windows-after.log`、`linux-after.log`、`windows-focused.log` 等）在父子提交间逐字节相同；无 Rust/核心、协议/ABI/清单/策略/接受记录改动。本轮仅更新 review 两文件，未改产品/证据/接受记录，不 commit/push；`review.json` 为合法 JSON；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`、`stage_23e_allowed=false`。机器记录见 `review.json#/c13_process_tree_fix_reassessment`、`#/final_23c_review_6ef29489` 与 `#/new_findings`（C13 closed）。

### 产品 terminate：固定参数、幂等、竞态与兜底

- **实现范围**：`readGitStatus` 新增 `let terminated = false` 与 `terminate()`；`onAbort`（250ms 超时触发的 `controller.abort()`）与 `collect` 的 stdout/stderr 64KiB 上限均由 `child.kill()` 改调 `terminate()`，`finish` 仍 `settled` 幂等。Windows `child` 启动命令/参数、非 win32 路径、`parseGitStatus`、诊断码、250ms 期限、64KiB 上限与退出码处理均未改；正常成功路径不调用 `terminate`。
- **win32 终止路径**：`systemRoot` 依次取 `env.SystemRoot ?? env.windir ?? process.env.SystemRoot ?? process.env.windir`；`taskkill` 在 `systemRoot === undefined` 时为 `"taskkill"`，否则为 `systemRoot + "\System32\taskkill.exe"`；以 `spawn(env.ComSpec ?? process.env.ComSpec ?? "cmd.exe", ["/d","/s","/c", taskkill, "/PID", String(child.pid), "/T", "/F"], { env, shell:false, windowsHide:true, stdio:"ignore" })` 启动 killer。参数中唯一变量是数字 PID；taskkill 路径来自调用方/系统环境，不拼用户输入，无新增注入边界（`env`/ComSpec/PATH 与既有 cmd git 启动同属受信本地环境）。`/d` 禁用 AutoRun，`/s` 固定 cmd 引号处理；`child.pid === undefined` 直接 `child.kill()`。
- **完成/失败/竞态**：`terminated` 先置 true 防重复启动 killer；`finish` 仍幂等，首个结果决定诊断，超时/上限仍立即返回、不等待 taskkill 或子进程退出；killer 的 `error`/`exit` 或同步 spawn 抛出后才 `child.kill()` 兜底，避免先杀父 `cmd.exe` 使 `/T` 看不到孙子进程；`stdio:"ignore"` 不阻塞探针。若自然退出与 terminate 并发，taskkill 可能对已消失 PID 返回非零，兜底无害，未观察到结果/诊断竞态。理论残余边界（非正常路径缺陷，未升级为新 finding）：killer 无独立超时；若系统 taskkill 缺失/被误解析或 SystemRoot 路径异常（如含空格），taskkill 失败后兜底只杀直接 cmd，孙子进程仍可能残留；本轮以伪造 `SystemRoot=C:\NoSuchRoot-C13` 探针确认该兜底边界（原 cmd 被杀、孙子 Bun PID 存活需人工清理），但正常 `C:\Windows\System32\taskkill.exe` 路径验证整树回收。taskkill 路径未加引号且来自受信调用方 env，属既有信任边界内的健壮性注意点。
- **非 win32**：其他平台仍仅 `child.kill()`，不 spawn killer；WSL `git.test.ts` 4 pass/2 skip/0 fail/16 expect（新增两项 Windows-only 跳过），完整套件 264 pass/8 skip/0 fail/1343 expect（272 tests/37 files，30.42s），与旧记录一致；macOS 未运行（改动仅 win32 分支、新测试仅 Windows）。

### 测试改动与证据

- **`ui/git.test.ts`**：新增 `mkdir`/`readFile` 导入、`processAlive`/`waitForPid`/`waitForExit`/`runFakeGitTreeCase` 与 2 个 `skipIf(process.platform !== "win32")` 用例：临时假 `git.cmd` 启动写 PID 的长期存活 Bun 孙子进程，分别覆盖超时（`timeoutMs=3000`，期望 `timeout`）与 70KiB stdout 超限（`timeoutMs=5000`，期望 `failed`）；断言 `summary===null` 与对应诊断后，经 cmd 包装 `tasklist` 轮询 10s 确认 PID 消失；`finally` 清理残留 PID（`taskkill /T /F`）与临时目录。既有冷进程/解析/诊断/超时用例及断言全部保留；WSL 跳过两项。未单列 stderr 超限用例（与 stdout 共用 `collect`/`terminate`，本轮独立探针补证）。
- **证据日志与自洽**：`windows-after-c13.log` 267 pass/5 skip/0 fail/1353 expect（272 tests/37 files，89.04s）；`windows-git-c13.log` 6 pass/0 fail/22 expect（8.35s）；`windows-focused-c13.log` 30 pass/0 fail/316 expect；`linux-after-c13.log` 264 pass/8 skip/0 fail/1343 expect（29.92s）；`linux-focused-c13.log` 30 pass/0 fail/316 expect；typecheck 两日志为空且记录 exit 0；docs/usedocs/layout 三日志通过（本轮仅 review 改动，未重跑门禁）。`summary.json` 的 C13 计数与日志一致且保留原基线 `head=21cf343f`。`c13-orphan-check.log` 记录修复前 `child.kill()` 后 PING.EXE PID 43548 在 1.2s 后仍存活，修复后 `timeoutMs=2500` 探针 2520ms 返回 timeout、探测中 PING PID 56316 在返回 1.5s 后消失（tasklist 中文提示乱码，但 PID/时序可读）。
- **本轮独立重跑**：Windows `bun test cli/ts/src/ui/git.test.ts` **6 pass/0 fail/22 expect**（8.54s）；Windows `bun test cli/ts` **267 pass/5 skip/0 fail/1353 expect**（272 tests/37 files，90.20s）；WSL `git.test.ts` **4 pass/2 skip/0 fail/16 expect**（18.12s）；WSL `bun test cli/ts` **264 pass/8 skip/0 fail/1343 expect**（30.42s）；Windows/WSL `bun x tsc --noEmit -p tsconfig.json` 均 exit 0。独立探针（不复用测试断言）：先复现旧行为 `spawn(cmd /d /s /c ping -n 30)` 700ms 后 `child.kill()`，新 PING.EXE 在 1.2s 后仍存活；再经真实 `probeGitSummary` 验证假 `git.cmd`→ping，`timeoutMs=1500` 于 1522ms 返回 `{summary:null,diagnostic:{code:"X11-REPL-GIT-001",reason:"timeout"}}`，探测中可见新 PING 且返回 1.2s 后消失；70KiB stdout 与 70KiB stderr 的长期 Bun 孙子进程分别在 197ms/217ms 返回 `failed` 且孙子 PID 在 1.2s 后消失。伪造 `SystemRoot=C:\NoSuchRoot-C13` 探针于 1526ms 返回 timeout，原 cmd 被杀但孙子 Bun PID 13692 仍存活（已人工清理），用于确认 taskkill 失败兜底边界。
- **CI 与证据小注（非缺陷）**：`6ef29489` 当前仅本地提交，分支 `codex/23a-ollvm-probe` 领先 `origin/codex/23a-ollvm-probe` 1（origin 仍为 `a643582d`），未 push，故无 `6ef29489` 的 CI 运行；旧 `a643582d` workspace gates run `49910321638` 本轮经 `gh run view` 复核为 completed/**success**（前轮记录为 in_progress）。`cli-suite/README.md:7` 与 `summary.json` 的 `worktree_state`/修复说明仍写“在工作树/未 commit/push”，现已由 `6ef29489` 入库（未推送）属措辞过期；证据文件未改。

### 残余阻断与下一步

R1/R6/R9/R10/C1–C13 全部 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；本批新增问题为空，C13 关闭后低残余为空。高残余阻断仍为 R2（全物料/依赖闭包与材料变化缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（Windows 实际 `ir-growth-or-size` 目标未命中、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统故障（现有仅进程强杀）、完整生命周期/故障矩阵；Windows/WSL 完整 CLI 全集现已 0 fail，**macOS 完整 CLI 全集尚未运行**）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作 deadline 与真实编译器 RSS 硬边界；plain `--emit-llvm` 诊断峰值曾 >1 GiB，新采样为下界）。23D 仅限域 draft 文档，23E 继续阻断。下一步建议：补跑 macOS 完整 CLI 全集与 typecheck/专项；可选加固 Windows taskkill 失败兜底（路径加引号/引用系统 taskkill 的独立超时），但非阻断；按既有队列继续 23C 其余补证（Windows 真实 `ir-growth-or-size`、macOS 1B/内部资源可观测不变量/EH 实际装载/全物料 cache/fault/断电与 TAPI/资源硬边界）并推进 R2/R3/R5 来源、许可、签名信任根与具名终审。

## 23C-MACOS-CLI-SUITE 复核 · 2026-12-17 · 87146549

**macOS arm64 完整 CLI 测试集真机证据真实、非伪造，无新问题；整体阻断不因本批改变，仍不可进入 23E。** 当前 HEAD `87146549aa8cc78734be607ce15f7776da986e15`（父 `0e81e79ceba8d4a69985f946f1061796798b6901`，其父 `98511b0ebb7cab7b424db49691508de040001786` 为前轮 review 提交）。复核 `98511b0e..87146549`：23 文件；`0e81e79c` 新增 4 文件（967+：workflow、macos-v1 模板 README、finalize/verify 脚本），`87146549` 改 21 文件（+941/−162：18 个 artifact 文件、替换模板 README、移除 push 两行、父 README 追加一行）。无 `cli/ts`/测试/锁/配置/产品/ABI/接受记录改动；旧证据日志（`windows-after-c13.log`、`linux-after-c13.log` 及 macOS 以外所有 23c 证据）逐字节不变。本轮仅更新 review 两文件，不改产品/证据/接受记录，不 commit/push。`review.json` 合法 JSON；verdict 保持 `restricted_23c_continuation_23d_documentation_only`，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`、`stage_23e_allowed=false`。机器记录见 `review.json#/macos_cli_suite_reassessment`、`#/final_23c_review_87146549`。

### 工作流、触发与门禁

- `0e81e79c` 的 workflow SHA256 `00b1bc1d90f7a6a198be5e32e5b2b57654d2527aa8871109c00f9e5070b98bda`（7202 字节）含临时 `push: branches: [codex/23a-ollvm-probe]` + `workflow_dispatch`；`87146549` 删除 push 两行，HEAD 为 `f3cc02e75973787bf0766d498dad8c60bd07976f5eaf7c45a602564522fa8283`（7156 字节），`on` 精确仅 `workflow_dispatch`。本地 actionlint 1.7.7 exit 0。未入默认分支前不能手工 dispatch（README 已注明）；本次 run 由旧 push 触发合法产生。
- 单 job `macos-cli-suite-arm64`：`macos-15`、60min、`contents: read`、按 ref 串行不取消；checkout@v7、setup-bun@v2（1.4.5）、记录宿主工具、`bun install --frozen-lockfile`、`bun test cli/ts`、`tsc --noEmit`、parser/index 专项、docs/usedocs/layout；运行步骤 `continue-on-error` 并各自记录 exit/log，确保全量日志产出；`always()` finalize、上传与 `verify --require-pass` 作为最终门禁，任一失败/跳过必红；上传 `if-no-files-found: error`。

### Run、artifact 与真实性核验

- GitHub API：run `49919449201` attempt 1，`Xiao macOS CLI suite`，event push，HEAD `0e81e79c…`，completed/success（22:20:10Z–22:21:42Z），job `macos-cli-suite-arm64`（label macos-15，success）；run log 明确 image `macos-15-arm64`、checkout fetch/rev-parse/checkout SHA `0e81e79c…`。
- artifact `macos-cli-suite-49919449201-1`（id `17056140256`，19042 字节）API digest `sha256:29d2b44519e801d59d9c2747b8071784a6618c46df52100ae9a6d96cd44c282b`；独立下载 zip 的 SHA256 完全相同，解包 18 项与 repo `macos-v1/` 18 个 artifact 文件逐字节一致（仅 repo 多 README+两个脚本模板；无 hash 差异/缺失）。run log 显示 upload 19042 字节同 digest、finalize `17 files; omitted 0 problems 0 overall passed`、verify OK（`artifact=… run=49919449201/1 overall=passed cli_tests=265/7/0 expect=1453 focused=30/0`），与 `ci.json`/`summary.json`/`index.json` 一致。
- 7 个 `ci.materials` 独立重算大小/SHA256 全部等于 `0e81e79c` blob：workflow 旧 7202 字节 `00b1bc1d…`（HEAD 仅删 push）、`bun.lock`、`package.json`、`tsconfig.json` 419 字节 `9d370d2c…`（HEAD git blob LF 相同；Windows 工作树因 autocrlf 为 CRLF 属本地换行差异）、`cli/ts/package.json`、finalize `ab460954…`、verify `d9e9aef1…`。CLI 代码/测试/锁/配置在 `0e81e79c..87146549` 及 `6ef29489..HEAD` 未变，实测输入等于当前 HEAD 输入。
- 脚本复核：finalize 做 1MiB/私钥 token 扫描、日志头 256KiB+尾 512KiB 截断计量、Bun 计数解析、退出码/哈希/材料记录，problems 非零则失败；verify 校 schema、release_authorized=false、macOS/ARM64、run/attempt/artifact 身份、summary 哈希、index 全文件哈希、日志字节/哈希与解析计数、退出码/outcome、overall/status 与 `--require-pass`，本地两次重跑（repo 根路径与 `--receipt . --require-pass`）均 OK。局限（非缺陷）：verify 只校内部自洽，不重算 materials 对 checkout、不绑定 GitHub artifact digest/commit；本次真实性由 API digest + 下载 zip 逐字节比较 + run log 外部确认，README 仅声称本地 verify 通过，未过度主张。

### 结果与跨平台对账

- 全量 `bun test cli/ts`：**265 pass / 7 skip / 0 fail / 1453 expect**（272 tests/37 files，2.62s），日志唯一 fail 标记 0、唯一 skip 7、37 个 group；日志无截断/敏感模式，单文件最大 26,520 字节。typecheck exit 0；parser/index 专项 30 pass/0 fail/316 expect；docs/usedocs/layout exit 0；install exit 0。
- 7 skip 精确对应代码门控：2 个 Windows-only 进程树用例（`process.platform !== "win32"`）、2 个 fish 用例（runner 未装 fish，`tools.fish=null`）、PowerShell 钩子（`!windows`）、可选 MSYS Bash（`!windows || !XIAO_TEST_MSYS_BASH`）、真实 clang smoke（`XIAO_TOOLCHAIN_SMOKE !== "1"`）。zsh 5.9 存在，故 zsh 激活用例真实运行通过。
- 对账（均 272 tests/37 files，基础 264 pass）：Windows 267 pass/5 skip/1353 expect（=264+2 Windows 进程树+PowerShell；skip=zsh+fish×2+MSYS+smoke；expect=WSL 1343+PowerShell 7+2 进程树×3−3 个非 Windows `profile.test.ts` 分支断言）；WSL 264/8/1343（skip=2 进程树+zsh+fish×2+PowerShell+MSYS+smoke）；macOS 265/7/1453（=264+zsh；skip=2 进程树+fish×2+PowerShell+MSYS+smoke；expect=1343+110，即 zsh 激活测试 9 向量+deactivate 共 10 次 `checkActivation`×11 expect）。差异合理且精确闭合。

### 模板、README、旧证据与断言

- `macos-v1/README.md` 12 行，记录 workflow/run/attempt/head/runner/artifact、成功结果、计数与 skip 原因、工具、日志清单（<1MiB 未截断、无敏感信息）、临时 push 移除与 dispatch 说明及未覆盖范围；数字与日志/JSON 一致；workflow 链接与父 README 的 `macos-v1/README.md` 链接均解析有效。`cli-suite/README.md` 仅追加一行指针；`:4` 的“37 文件 / 270 项”对应 `21cf343f` 时代基线范围（当前含 C13 新增 2 项为 272），属历史表述，非阻断。
- 旧证据未改：`0e81e79c`/`87146549` 未触碰任何既有日志；`git diff 6ef29489..HEAD` 下旧 23c 证据仅 `cli-suite/README.md` 追加与 `cli-suite/summary.json` 的 `worktree_state` 措辞（由前轮 `98511b0e` 更新），其余逐字节相同；`macos-v1/README.md` 由 `0e81e79c` 模板在 `87146549` 替换为真机记录，git 历史保留原模板。
- 未改测试/产品：两提交无 `cli/ts` 或产品文件变化，故无新增/删除/跳过/弱化断言；265/7/0 来自与 HEAD 相同的测试集，日志计数与现有 `skipIf` 门控一致。

### CI 核实

- `0e81e79c` workspace gates run `49919450493`（push）completed/**success**（updated 22:33:56Z，计通过）。
- `87146549` workspace gates run `49922325279`（push，docs/** 命中触发）：22:38Z 查询仍 **in_progress**（仅 `Linux workspace gates` job，22:35:20Z 开始），无最终结论，**不计通过**；`gh api .../runs?head_sha=87146549…` 仅此 1 个 run，maintenance-regression 未触发。

### 残余阻断与下一步

R1/R6/R9/R10/C1–C13 全部 closed；R2/R3/R4/R7/R8 partially_closed；R5 remains；本批新问题为空。高残余阻断仍为 R2（全物料/依赖闭包与材料变化缓存矩阵，含 macOS 1B）、R3（受信本地 TOCTOU 与 rustc 身份边界，仅书面接受未技术消除）、R5（236/282 来源不可证、签收 0/282、许可/签名信任根与具名终审未齐，来源 B/C 未授权）；中残余为 R4（Windows 实际 `ir-growth-or-size` 目标未命中、混淆内部资源计数归零、macOS 1B/全物料 cache/fault、EH 实际装载、真实断电/文件系统故障（现有仅进程强杀）、完整生命周期/故障矩阵；**Windows/WSL/macOS 完整 CLI 全集均 0 fail**）、R7（TAPI 有限模式与系统 dylib 内容闭包）、R8（整输入 Vec/协作 deadline 与真实编译器 RSS 硬边界；plain `--emit-llvm` 诊断峰值曾 >1 GiB，新采样为下界）。23D 仅限域 draft 文档，23E 继续阻断。下一步：复核 `87146549` workspace gates 终态；按既有队列继续 23C 其余补证（Windows 真实 `ir-growth-or-size`、macOS 1B/内部资源可观测不变量/EH 实际装载/全物料 cache/fault/断电与 TAPI/资源硬边界）并推进 R2/R3/R5 来源、许可、签名信任根与具名终审。

## 23C-REVIEW-7 · 2026-12-17 · 087e28ed

Windows 实际 CLI 已命中 `OBF-007/ir-growth-or-size`。固定样本的诊断和校准支持归因为 128× 增长限制；R4 和 R8 仍为 `partially_closed`。本轮以 `087e28ed5bab7c941d897e170b2bfc05726875ba` 为受审 SHA，前轮为 `87146549`。`4475b14d` 新增 Windows 证据，`087e28ed` 修改四个绑定实现文件、目录说明并新增 R8 回执。本轮重算的四份源码摘要均匹配受审 Git blob。后续 Rustdoc 提交 `e1497fa3` 的门禁单独核对。历史证据、来源范围和历次状态见 [review.json](review.json)。

### Windows IR 增长

- 在内存重放生成器，主样本 26 个 expand 函数、1,927 B，校准样本 1 个函数、145 B，源码及生成器 SHA 与回执匹配。plain IR 212,811 B 含 143 B 的启动 `main`，隔离后分母为 **212,668 B**。独立诊断重放同样的 `default<O0>` 和 SUB→BCF→FLA 参数、种子 1 与预算乘数 128。诊断的 input、optimized、raw 和 startup 尺寸与删除清单逐项对照，摘要一致；校准样本从实际成功缓存取出的 source IR、startup、final IR 三个 SHA 均与诊断记录相符。[主诊断](../../../23c/entry-20261215/ir-growth-win/windows/diag.json) · [校准诊断](../../../23c/entry-20261215/ir-growth-win/windows/calibration-diag.json) · [清理回执](../../../23c/entry-20261215/ir-growth-win/windows/cleanup.json)
- raw 为 **31,784,339 B**，有 372,579 个 CRLF；规范化为 **31,411,740 B**。差额 372,599 B 由行尾及 ModuleID、source_filename 规范化构成，回拼启动后为 **31,411,883 B**。复算比值 **147.70385295×**，超出 128× 线 4,190,379 B，距 64 MiB 仍有 35,696,981 B。27 个函数的每个 pass 都有记录，逐行汇总 SUB/BCF/FLA 为 1/786/27 次变换，无 skip、预算限流或遗漏。[尺寸与报告](../../../23c/entry-20261215/ir-growth-win/windows/diag.json)
- 正式 Bun CLI 的 `-O0 -fla -bcf -sub --obf-seed 1` 回执为 exit 2、`X11-CLI-OBF-007/ir-growth-or-size`，公开 report 为 null。旧 EXE 的前后 SHA、目录快照和运行输出 `7\n` 一致，无新 IR、staging 残留或成功缓存。产品在报告校验后、链接身份计算前执行最终尺寸和增长检查。实际 stage 排除了输入尺寸、工具失败、限流、零生效和运行守卫等诊断；128× 归因依赖上面的大小复算和成功样本校准。主样本大 IR 和 EXE 已清理，复审核对留档，未重跑 CLI。21.954 秒及 219,324,416 B 为本次实测墙钟和 50 ms 进程树采样值，RSS 为下界。[CLI 原始响应](../../../23c/entry-20261215/ir-growth-win/windows/obf.stdout.log) · [探针回执](../../../23c/entry-20261215/ir-growth-win/windows/probe.json) · [产品顺序](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L487)

### R8 资源与链接边界

- 库存按清单根的顺序规范化并递归排序。根数最多 64，目录深度最多 16（根为 0），目录、文件与别名合计 20,000 条，读取量 2 GiB。条目在加入排序列表前计费。普通文件每 64 KiB 流式计算 SHA-256，原有名字和内容字段继续使用，目录别名不递归。重复规范目录拒绝，既有悬空别名与非文件目标跳过行为保留，直接扫描到特殊文件则拒绝。根前缀按路径组件比较。确切的 WSL GCC 15 `liblto_plugin.so` 路径对仅用于库存，仍检查普通文件并散列计费。Ubuntu-26.04 上独立复核了真实规范路径与 SHA，匹配 WSL 身份留档。按名解析和脚本入口未引用这一例外。[库存及特例](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L169)
- 链接身份中的 Runtime、按需 HTTP、原生参数、清单显式输入与前后 CRT 对象共用一个计数器。每次解析最多 4,096 个展开节点、32 层（含首节点）、512 MiB 和 65,536 次逻辑查找。节点在解析边前计费，重复引用按顺序逐次计费；活动规范路径集合判环。1 MiB 文本、GNU 16,384 个令牌与 4,096 引用的约束保留。路径查找按候选计次，其中可包含多次系统调用。原生校验使用同一份已散列字节，递归前释放父文件字节。按名解析保留目录优先及目录内原有格式顺序。同级不同规范路径拒绝。[链接身份](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/tools.rs#L228) · [脚本遍历](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs#L26)
- 按名选择与间接脚本引用必须落在规范清单根内。直传 Runtime/HTTP 或其他独立原生文件仍可放在外部明确目录，路径检查限制别名目标，拒绝从清单根跳到根外。根外显式 TBD 及识别出的 TAPI 保留 `tapi-outside-manifest-roots`。已拒绝的普通逃逸内容在 `Budget::read` 之前返回 `OBF-003/link-input-outside-manifest-roots`。这些检查依赖受信本地文件系统，规范化、open 和链接器重开之间仍有 TOCTOU。TAPI 结构及系统 dylib 继续由 R7 跟踪。[路径检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs#L39) · [冻结诊断](../../../../23b-ollvm-freeze.md)
- 节点增加防溢出，检查上限后再做剩余额度减法，实际读请求限制在剩余额度及块大小以内。普通稳定文件在字节恰好相等时 SHA 正确；动态长度见 C16。库存和链接图分别计量，链接前及发布前分别重算，并共用原 300 秒 deadline。一般超限为 `OBF-007/identity-resource-budget`，库存深度与文本/令牌保留专门的 007 stage，脚本深度和环为既有 003 stage。两次检查均先于公开 EXE 发布及成功缓存提交，第二次失败可留下暂存清理工作而不走公开发布。普通构建未接入该分支。[读取预算](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L92) · [发布次序](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L570)
- Windows、WSL 各 5 个归档 CLI 用例。三次成功均输出 `1\n`，完整 `runtime_link_inputs` 与基线相等，三份身份键均独立重算。新 core miss→hit，身份和产物摘要一致；跨 core 的身份仍携带各自 core SHA。1 MiB+1 文本和目录外别名各返回预期阶段，报告中的旧 EXE SHA 与执行结果、缓存文件 SHA 快照和无 IR/staging 断言相符。Windows 符号链接权限不足时探针可记录 not_run，本批两端均实际拒绝。这两项未触发新全局资源计数器的耗尽。HTTP 条件、排序及内容变化由 Rust 用例覆盖。macOS 实际 R8 候选及 SDK 库存仍待复验。[Windows CLI](../../../23c/entry-20261215/r8-bounds/windows-cli/summary.json) · [WSL CLI](../../../23c/entry-20261215/r8-bounds/wsl-cli/summary.json)
- 独立以 `cargo test --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-codegen-llvm --lib -j 2` 和既有外部 target 在 Windows 重跑全库 104 通过、3 ignored，过滤混淆专项 42 通过、3 ignored。WSL 同命令过滤混淆专项 45 通过、4 ignored。使用 `CARGO_PROFILE_DEV_OPT_LEVEL=1`。断言覆盖小额度及跨块恰好用完、超期、查找、重复与二叉脚本图、环、目录层数、路径逃逸与 FIFO，以及 HTTP 条件入身份。固定 lld 的额外 1 项来自归档单跑。公开回执没有当前实际 CLI 的 65 根或全局图额度拒绝，也没有测到阻塞 I/O 可抢占或单文件原生验证的硬 RSS 上界。部分工具/核心身份仍整文件读取，原生 `Vec`、协作 deadline 与总体 1 GiB 保证继续纳入 R8。[测试与边界](../../../23c/entry-20261215/r8-bounds/README.md)

### 新发现与 CI

| 编号 | 严重度与状态 | 复现及影响 |
|---|---|---|
| C14 | 低，`087e28ed` 门禁失败，`e1497fa3` 已修 | 独立在受审 SHA 跑 `bun run check:coverage`，复现 public API 99.93% < 100%、全仓 89.86% < 90%。门禁点名 `Budget::{new,link_inputs}` 和 `SearchRoots::{new,directories,contains}` 缺 Rustdoc。作为独立门禁错误记录。后续 28 行 Rustdoc 使本地检查为 100% / 90.02%，workspace run 也已通过。 |
| C15 | 低，开放，限制证据文案 | `ir-growth-win/README.md:21,145` 与摘要/脚本把样本推成“任何 final>64 MiB 必先 raw>64 MiB”。把 `final = raw - (raw - canonical) + startup` 代入，只有已知规范化缩减至少覆盖启动字节时才有 `raw >= final`。此样本及既往 Windows 超大 raw 回执支持各自结果，未证明全部产物。保留 Windows 纯 size 分支缺口，收窄表述即可。 |
| C16 | 低，开放，影响恰好用完预算时的完整散列保证 | 在 WSL 隔离 harness 中使用受审 `Budget::digest`，额度为 0，输入是报告长度 0 的只读 `/proc/version`，独立读取有 167 B，实际成功返回空串 SHA-256。`identity_budget.rs:124` 以 metadata 长度代替 EOF 检查。一般稳定磁盘文件行为正常，固定 SDK/CRT 的公开产物或缓存错配未复现。建议对打开句柄做可计费的 EOF 验证并加对应回归。 |

`4475b14d` workspace run `49960274582` 成功。受审 `087e28ed` workspace run `49981348201` 失败，maintenance run `49981348208` 六个作业均成功，macOS 也成功。上一轮待查的 `87146549` workspace run `49922325279` 最终取消。后续 `e1497fa3` workspace run `49983747620` 成功，maintenance run `49983747723` 第一轮 macOS job 为 failure，第二轮六个作业均成功（05:49:16 UTC 核对）。R8 材料中的 docs/usedocs/layout 链接和检查结果与归档一致，覆盖率是另一个门禁。[受审 workspace](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49981348201) · [受审 maintenance](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49981348208) · [后续 workspace](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49983747620) · [后续 maintenance](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49983747723)

高残余仍为 R2 的全依赖与材料变化缓存矩阵、R3 的受信本地 TOCTOU 与 rustc 身份、R5 的 236/282 来源缺口、许可、签名信任根和具名终审。A 仍限隔离候选，B/C 待授权。R4 还缺 macOS 1B、EH 实际装载、内部资源归零、完整故障/缓存/生命周期矩阵及断电证据。优先纠正 CRLF 表述和 EOF 边界，补真机 macOS SDK/HTTP 与新增预算的实际 CLI 拒绝，并继续 R7 与 R8 的闭环。

`verdict=restricted_23c_continuation_23d_documentation_only`。可继续 23C 补证和 23D 限域草稿。23E 阻断，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。

## 23C-REVIEW-7b · 2026-12-17 · e107fdde

C14、C16 关闭。C15 的 README 已修，生成摘要的措辞仍开放，严重度为低。本轮无新增发现。受审代码为 `e107fddea7bd52eaa310cda1ed7254791dc48aaf`。两平台实际 R8 CLI 回执沿用 `087e28ed`，复核增量见 [review.json](review.json)。

- **C14 · closed。** `e1497fa3` 的 28 行差异均为 Rustdoc，补齐了原门禁点名的五个方法。该提交的 workspace gates 首轮成功，maintenance 第一轮 macOS 在 Setup Rust 下载时遇到 DNS 错误，第二轮六个作业均成功。本轮在 `e107fdde` 重跑 `check:coverage`，公共 API 6,742/6,742、总体 15,069/16,739（90.02%），退出 0。GitHub 按 `e107fdde` 查得 0 个运行，查询时远端分支仍在 `e1497fa3`。[workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49983747620) · [maintenance](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49983747723)
- **C15 · remains。** README 第 21、145 行将 Windows CRLF 与 raw 守卫限定为固定工具链和样本观察。Windows 的独立 64 MiB 最终尺寸分支仍缺实测。历史 `summary.json` 仍含“必然”措辞，`probe-ir-growth-win.py` 还会生成同样的 `lineending_window_note` 和 `windows_crlf_conclusion`，`verify-ir-growth-win.py` 会转录并再写一条绝对判断。建议统一后续探针和校验器的产出，并用增量勘误说明历史摘要，保留实测原件和 128× 拒绝结论。[修订说明](../../../23c/entry-20261215/ir-growth-win/README.md) · [原摘要](../../../23c/entry-20261215/ir-growth-win/summary.json#L134) · [探针](../../../23c/entry-20261215/ir-growth-win/probe-ir-growth-win.py#L1312) · [校验器](../../../23c/entry-20261215/ir-growth-win/verify-ir-growth-win.py#L571)
- **C16 · closed。** `hash_file` 的两处正常退出均要求打开的句柄实际读到 EOF。字节额度用完后探测 1 字节，读到数据立即返回 `X11-CLI-OBF-007/identity-resource-budget`。探测出的额外字节只出现在拒绝路径，不进入散列或正式读取计数。探测 I/O 错误返回 `OBF-003/identity-input-read`，EOF 后仍检查 deadline。库存 `digest` 和链接输入 `read` 共用这段实现。预算错误经 `link_identity` 在链接前和发布前两处向上传递，公开 EXE 发布和成功缓存提交仍在最后一次核验之后。[EOF 检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L128) · [发布次序](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L576)

Windows 和 Ubuntu 26.04 WSL 分别以 `cargo test --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-codegen-llvm --lib -j 2 obfuscation::identity_budget::tests` 重跑，各 4 通过、0 失败、0 忽略。Windows 新用例验证普通文件恰好用完配额，同组已有测试逐字校对跨块摘要。WSL 新用例验证 `/proc/self/cmdline` 返回 007。另将两版提交的预算源编入隔离程序，以报告长度为 0、实际读出 167 B 的 `/proc/version` 对照。零字节及一字节额度下，`e1497fa3` 的 `read` 和 `digest` 都接受了截断内容，`e107fdde` 两条路径均按 007 拒绝。格式检查通过。[回归用例](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L176)

R8 仍为 `partially_closed`。阻塞文件系统调用仍可能跨过协作式截止时间，原生输入仍有整文件缓冲，完整构建的 RSS 硬上界和当前 macOS SDK、HTTP、真实 CLI 全局额度耗尽仍待取证。完整依赖与缓存矩阵（R2）、受信本地 TOCTOU 与 rustc 身份（R3）、236/282 来源缺口以及许可、签名与具名终审（R5）仍为高残余阻断。R4、R7 继续跟踪 macOS 1B、EH 装载、内部资源归零、全故障和生命周期矩阵、断电以及 TAPI 和系统 dylib 闭包。

`verdict=restricted_23c_continuation_23d_documentation_only`。可继续 23C 补证和 23D 限域文档，23E 仍阻断。完整 23B、23C 签收和发布授权均为 false。

## 23C-REVIEW-7c · 2026-12-17 · a6f7babb

**C15 仍开放，严重度为低。** `a6f7babb` 补了勘误，收窄了两处探针文案与一处校验器文案，README 也指明历史 JSON 的适用范围。26 份既有 JSON 和日志的 Git blob 与 `e107fdde` 一致，两份 Python 脚本除这三处字符串外的语法树相同。实测仍支持固定 Windows 样本在 64 MiB 以下触发 128× 增长限制，Windows 单独命中最终尺寸分支仍待实测。[勘误](../../../23c/entry-20261215/ir-growth-win/ERRATA.md) · [证据说明](../../../23c/entry-20261215/ir-growth-win/README.md)

校验器默认读取归档的 `windows/probe.json`。本轮在内存捕获它的写出内容，证实第 571 行仍把旧 `windows_crlf_conclusion` 原样放入新摘要的顶层。新摘要因此同时含“必然先拒绝”的旧判断和“可能先拒绝”的新限制。诊断检查的 detail 也携带旧注释。仅在内存将输入替换为修订后的探针文案后，这些字段才变为限域表述。建议在生成新摘要时固定使用限域结论，需引用旧文案时标为历史摘录。[校验器输出字段](../../../23c/entry-20261215/ir-growth-win/verify-ir-growth-win.py#L571) · [归档探针结论](../../../23c/entry-20261215/ir-growth-win/windows/probe.json#L2276)

两份脚本的 `py_compile` 和文档门禁通过。两次内存重放各通过 75/77 项，另两项分别因已有复审改动和本地忽略的 Python 缓存触发。重放只检查生成内容和留档断言，未执行实际探针。本轮没有新增 finding，C14、C16 维持关闭。

R8 仍为 `partially_closed`，待补真实 CLI 的全局额度拒绝、macOS SDK/HTTP 和整构建资源硬边界。高残余仍为 R2 依赖与缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可与签名及具名终审。R4 的 macOS 1B、EH 装载、内部资源归零、故障与断电证据和 R7 的 TAPI 与系统 dylib 闭包继续保留。结论维持 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收与发布授权均为 false，23E 仍阻断。

## 23C-REVIEW-7d · 2026-12-17 · b1b93d0a

**C15 的摘要路径已修复，校验明细仍有一处旧文案透传，因此整体保持低严重度开放。** 本轮对同一份归档探针复放两版校验器并在内存捕获输出。`b1b93d0a` 仅修改 `summary.json` 的 `windows_crlf_conclusion`，新摘要限定到固定 Windows 工具链与实测样本，引用勘误，报告 128× 拒绝并保留 Windows 最终尺寸分支待实测。新摘要其余实测指标和 verdict 与前版一致。26 份历史 JSON 和日志的 Git blob 一致。[摘要生成](../../../23c/entry-20261215/ir-growth-win/verify-ir-growth-win.py#L571) · [勘误](../../../23c/entry-20261215/ir-growth-win/ERRATA.md)

第 193 行的 `diag_all_under_64mib_flags` 仍把归档的整个 `size_and_lineending_analysis` 写入新 `verify.json` 的 `checks[31].detail`。复放确认 `lineending_window_note` 由此带入旧的“必然”判断。这是复放检出的唯一残留路径。关闭条件是仅写该检查使用的三个尺寸布尔值，或把旧注释明确标为历史摘录并引用勘误。两份脚本语法检查通过。两版复放各通过 75/77 项，另两项为现有工作区差异和忽略的 Python 缓存检查。复放未执行编译器。C14、C16 保持关闭，本轮无新增 finding。[校验明细生成](../../../23c/entry-20261215/ir-growth-win/verify-ir-growth-win.py#L193)

本地分支比远端跟踪引用 `e1497fa3` 领先三笔，`e107fdde`、`a6f7babb`、`b1b93d0a` 尚未推送，待中枢推送后核对对应 CI。

R2 依赖与缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可与签名及具名终审仍是高残余阻断。R4、R7、R8 仍部分关闭，待补 macOS 1B 和 SDK/HTTP、EH 装载、内部资源归零、故障与断电、TAPI/系统 dylib 及实际资源上限证据。结论维持 `restricted_23c_continuation_23d_documentation_only`。完整 23B、23C 签收和发布授权均为 false，23E 仍阻断。

## 23C-REVIEW-7e · 2026-12-17 · 195e7ecc

**C15 已关闭，无新增发现。** `195e7ecc` 只改校验器的尺寸检查明细。用同一份归档探针在内存复放前后两版，确认新 `verify.json` 的 `diag_all_under_64mib_flags` 只写 raw、canonical、final 三个尺寸标志，新 `summary.json` 沿用限域结论。逐字段比对，两份输出均无旧全称文案，除这处明细外其余字段一致。`windows_crlf_conclusion` 的旧输入只参与布尔检查。把 canonical 标志置为 false，两版均判失败。两份脚本语法检查通过，复放通过 75/77 项，另两项为既有工作区差异及忽略的 Python 缓存检查。[校验器](../../../23c/entry-20261215/ir-growth-win/verify-ir-growth-win.py#L193)

26 份历史 JSON 和日志的 Git blob 一致，早期措辞按勘误解释。Windows 128× 实际拒绝证据仍有效，独立触发 64 MiB 最终尺寸分支仍待实测。本地分支相对远端跟踪引用 `e1497fa3` 领先四笔，`e107fdde`、`a6f7babb`、`b1b93d0a`、`195e7ecc` 待中枢推送后核对 CI。[勘误](../../../23c/entry-20261215/ir-growth-win/ERRATA.md)

C14、C16 保持关闭。R2 全依赖和材料变化缓存矩阵、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可与签名及具名终审仍是高残余阻断。R4、R7、R8 仍部分关闭，待补 macOS 1B、SDK/HTTP、EH 装载、内部资源归零、故障与断电、TAPI/系统 dylib 和实际资源边界。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 false。

## 23C-REVIEW-8 · 2026-12-17 · 26d527f5

**认可 Windows 和 WSL 各三项 CLI 配额拒绝，R8 仍为 `partially_closed`。** `26d527f5` 仅新增 63 份证据文件，最大 421,574 B。前一提交 `2de36230` 收录上轮复审，产品与旧 `r8-bounds/` 的 Git 内容一致。构建日志、平台摘要和内嵌身份的 core SHA 相符，现存两套 core、Runtime、插件及所选 SDK 库也已实地重算 SHA。清单摘要匹配工作区原字节，和产生证据的 Git blob 仅有换行差异。WSL 当时的核验因 Git status 超时跳过跟踪文件清洁检查，本轮独立比对补足提交范围。证据核验基于留档和现存物料，未重跑编译，临时 EXE、实际缓存和夹具按清理记录已删除。[证据目录](../../../23c/entry-20261215/r8-cli-quota/README.md) · [回执汇总](../../../23c/entry-20261215/r8-cli-quota/summary.json)

| 用例 | Windows | WSL | 拒绝归因 |
|---|---:|---:|---|
| 累计输入字节 | 82 次叶子加脚本为 534,383,771 B，第 83 次请求合计 540,900,635 B | 86 次叶子加脚本为 536,558,403 B，第 87 次请求合计 542,797,447 B | 下次库长度分别大于余量 2,487,141 B 与 312,509 B。源码在打开该文件前检查长度，均返回 exit 2、`OBF-007/identity-resource-budget`。 |
| 展开节点 | 4,097 个，拒绝前已读 6,142,518 B | 4,097 个，拒绝前已读 65,538 B | 脚本有 4,096 条合法引用、4,099 个令牌，含根超节点上限。拒绝前叶子名查找分别为 16,380 与 8,190 次，外部路径准入开销也远小于剩余额度。均返回 exit 2、`OBF-007/identity-resource-budget`。 |
| 脚本令牌 | 16,387 个，文本 131,082 B | 16,387 个，文本 131,082 B | 词法扫描先于引用解析，第 16,385 个令牌触发 exit 2、`OBF-007/link-script-token-budget`。 |

六份夹具按脚本形状重建，长度、SHA 和独立词法计数均匹配。四个叶子库按固定清单根各有一个命中，实际长度和库存 SHA 相符。基线和失败用例均走同一 core、工具链、库存、`-O0 -sub --obf-seed 1`，失败只替换显式 Runtime 输入。回执的 code/phase 与产品绑定顺序一致，排除了预检、插件、IR 预算、缺失路径和工具监控错误。字节、节点两项共享错误阶段，具体计数归因来自夹具复算和源码顺序。回执未直接记录逐项计数。[Windows 原始回执](../../../23c/entry-20261215/r8-cli-quota/windows/summary.json) · [WSL 原始回执](../../../23c/entry-20261215/r8-cli-quota/wsl/summary.json)

两端基线都发布成功并 miss→hit，重新编码身份所得 SHA 与 CLI 回执及缓存键一致，缓存记录摘要也可重算。Windows miss/hit 为 47.703/27.516 秒，WSL 为 38.918/31.664 秒。40 份原始构建和运行流逐项核对，六项拒绝均无成功 JSON 回执，记录的旧 EXE SHA 保持且仍执行输出 `1\n`。探针实际对比前后缓存逐文件 SHA 并检查 `.ll/.bc` 和 staging，各平台摘要的保旧、无残留及清理断言均通过。RSS 样本为各平台进程树的 WorkingSetSize 或 VmRSS 之和，只反映抽样观测区间，可能漏掉短峰并重复计共享页。拒绝用例的外部调用约 21–23 秒，采样峰值约 Windows 208–210 MiB、WSL 344–345 MiB。

- **C17 · 低，开放。** 在临时回执副本把 `input-bytes.run.stdout.log` 的 `1\n` 改成 `2\n`，保留摘要，`check_platform` 仍通过。核验器只查运行日志存在且小于上限，正反例输出取自摘要。直接在 `26d527f5` 执行完整核验还会因预设产生证据的 `2de36230` 而中止。建议读取并比对真实流字节，使归档校验能区分材料对应提交和当前工作区，并为复现命令指定新的日志和回执目录。独立逐字节复核支持本批原件。[核验器](../../../23c/entry-20261215/r8-cli-quota/verify.py#L78) · [复现命令](../../../23c/entry-20261215/r8-cli-quota/commands.md)
- **C18 · 低，开放。** 25 ms 是每次遍历和查询后的休眠。按总耗时与有效样本数折算，Windows 约 55.37–57.75 ms/样本，WSL 约 26.60–26.71 ms/样本。有效样本数不含查询失败或为零的样本，不能从中还原精确间隔。建议将 25 ms 标为休眠值，统一共享页的统计说明。两项发现不否定配额拒绝证据。[采样循环](../../../23c/entry-20261215/r8-cli-quota/probe.py#L193)

CI 已核对提交和终态。`2de36230` 的 workspace gates 与 maintenance 均成功，maintenance 六个作业通过。`26d527f5` 的 workspace gates `50001058580` 已成功，该证据提交未触发 maintenance。已重跑 Python 语法、文档与布局检查。[基线 workspace](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49993064186) · [基线 maintenance](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49993064102) · [证据 workspace](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50001058580)

R8 仍缺真实 CLI 的 64 根、20,000 条目、16 层、2 GiB 库存配额以及 65,536 次查找和独立脚本引用边界。固定清单和本批只读 SDK 限定使库存四项记为 `not_run`，单文件超过 512 MiB 也未做。macOS SDK/HTTP 与整构建 RSS、阻塞 I/O 的硬边界仍待补证。R2 全依赖与材料变化缓存矩阵、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名信任根及具名终审仍是高残余阻断。R4 的 macOS 1B、EH 装载、内部资源归零、实际故障与断电及 R7 的 TAPI/系统 dylib 闭包继续保留。C14–C16 保持关闭。

结论维持 `restricted_23c_continuation_23d_documentation_only`，可继续 23C 补证和 23D 限域文档。23E 仍阻断，`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。[结构化复审](review.json)

## 23C-REVIEW-8b · 2026-12-17 · 3e7db3f4

本轮确认原始日志比对、祖先提交检查和 25 ms 的采样说明已修正。C17、C18 各有一处残余，新增 C19，均为低严重度。提交只改证据脚本和说明。57 个既有文件的 Git blob 一致，其中含 40 个原始输出流和 4 份身份。三个摘要解码后仅 RSS 说明字段变化，全部实测数值和状态一致。产品与旧 `r8-bounds/` 的 Git 内容一致。两平台归档均通过新版 `check_platform`，两份 Python 脚本语法检查通过。本轮使用隔离副本核验，未重跑 CLI 构建。[证据说明](../../../23c/entry-20261215/r8-cli-quota/README.md)

- **C17 · remains。** 两平台各四项独立变异覆盖基线与失败后的 stdout、执行 stderr、CLI stderr，旧版均接受，新版均拒绝。Git 祖先查询接受当前后继，拒绝非祖先。在隔离证据快照中，模拟干净状态可完整通过，真实跟踪改动仍拒绝。剩余问题在第 85、149 行：失败记录同时有 `run` 与 `old_exe_run` 时会选前者比日志、用后者比基线。临时副本中，原始流改为 `2\n`，额外 `run` 与其相符，旧 EXE 记录仍是 `1\n`，核验通过。应按用例选择对应字段并拒绝冲突。复现命令也仍将重定向指向归档日志，需使用新目录。[核验器](../../../23c/entry-20261215/r8-cli-quota/verify.py#L78) · [复现命令](../../../23c/entry-20261215/r8-cli-quota/commands.md)
- **C18 · remains，采样周期部分已修。** 25 ms 确为每轮扫描后的休眠。按耗时除以有效样本数复算，Windows 为 55.37–57.75 ms/样本，WSL 为 26.60–26.71 ms/样本。README 已说明共享页可能重复计入。探针和三份 JSON 的英文备注仍将逐进程计入的共享页放在 “are not included” 一句里。应说明逐进程加总可能重复计入共享页，抽样也可能漏峰。整构建内存硬上界仍待验证。[采样说明](../../../23c/entry-20261215/r8-cli-quota/summary.json#L122)
- **C19 · 新增，低，开放。** 隔离快照用临时无效索引运行 Git，祖先检查正常通过，`git status` 退出 128，核验却输出 `status=ok` 与 `head-ok-status-skipped-timeout`。第 251 行把非零退出和超时一起捕获，第 259 行起跳过清洁和旧证据检查。需要区分祖先查询的非祖先结果、实际超时与 Git 错误。本机直接执行还会先遇到既有的忽略 Python 缓存检查，Git 分支在隔离快照中核验。[Git 状态检查](../../../23c/entry-20261215/r8-cli-quota/verify.py#L242)

`3e7db3f4` 相对远端跟踪引用 `26d527f5` 本地领先一笔，GitHub 按该 SHA 查询无运行，待中枢推送后查 CI。前轮六项 CLI 拒绝证据有效。R8 仍为 `partially_closed`，缺真实 CLI 库存与查找边界、macOS SDK/HTTP 和整构建资源硬边界。R2 全依赖与缓存、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名和具名终审继续构成高残余阻断，R4、R7 待补证据沿用上轮。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。`full_23b_acceptance`、`full_23c_acceptance` 和 `release_authorized` 均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-8c · 2026-12-17 · 30f5f5b5

**C18、C19 关闭。C17 的回执核验已修复，复现命令仍有一处低严重度问题。** 两平台归档均通过新版核验。63 个证据文件中 57 个 Git blob 一致，包含全部 40 个原始输出流和 4 份身份。三个摘要解码后仅 RSS 备注变化，旧 `r8-bounds/`、产品和六项 CLI 实测结果保持原样。本轮复验使用隔离副本，实际构建沿用归档证据。

- **C17 · remains。** 两平台临时回执的 `run` 和 `old_exe_run` 冲突时，旧版接受，新版拒绝。单独改旧 EXE 的 stdout 也会拒绝，两个字段相等时通过。构建日志、回执和核验输出已重定向到 `$work`。Windows、WSL 命令分别预建 `$work/windows` 和 `$work/wsl`，随后以同一路径作 `--receipt`，触发探针第 240 行的 `FileExistsError`。已用两种前置条件调用共同的 Python 入口复现。应创建新的工作父目录，让探针创建回执子目录。本轮将此问题计在 C17 下。[复现命令](../../../23c/entry-20261215/r8-cli-quota/commands.md) · [探针入口](../../../23c/entry-20261215/r8-cli-quota/probe.py#L233) · [回执核验](../../../23c/entry-20261215/r8-cli-quota/verify.py#L78)
- **C18 · closed。** 探针和三份 JSON 的英文说明均明确写出共享页可能被多个进程重复计入。25 ms 是每轮扫描后的休眠。用耗时除以有效样本数复算，Windows 约 55.37–57.75 ms，WSL 约 26.60–26.71 ms。各进程 RSS 之和是抽样观测值，整构建内存硬上界仍待补证。[采样说明](../../../23c/entry-20261215/r8-cli-quota/summary.json#L122)
- **C19 · closed。** 隔离备用索引使真实 `git status` 退出 128。旧版记为超时跳过，新版抛出 `CalledProcessError`，无成功回执。真实祖先检查通过，非祖先与跟踪文件有改动的情况均被拒绝。模拟状态查询超时仍得到 `head-ok-status-skipped-timeout`。两份 Python 脚本语法检查通过。[Git 检查](../../../23c/entry-20261215/r8-cli-quota/verify.py#L244)

远端跟踪引用仍指向 `26d527f5`，其 workspace gates 已通过。本地 `3e7db3f4`、`30f5f5b5` 均未查到对应 CI，待中枢推送后核对。R8 维持 `partially_closed`，缺真实 CLI 库存与查找上限、macOS SDK/HTTP 和整构建资源硬边界。R2 依赖与缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名及具名终审仍是高残余阻断。R4、R7 剩余证据见上一轮。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。`full_23b_acceptance`、`full_23c_acceptance` 和 `release_authorized` 均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-8d · 2026-12-17 · d55d0a4e

**C17 已关闭，无新增发现。** `git rev-parse HEAD` 确认为 `d55d0a4e3e5184903797e29df3690248edf8b9e0`。相对 `30f5f5b5` 只有 `commands.md` 两行改动，其余 62 个证据文件的 Git blob 一致。Windows 和 WSL 的命令只创建 `$work`，构建及核验日志写入这个目录，平台回执子目录由探针创建。[复现命令](../../../23c/entry-20261215/r8-cli-quota/commands.md) · [探针入口](../../../23c/entry-20261215/r8-cli-quota/probe.py#L239)

在 Windows PowerShell 和 Ubuntu 26.04 WSL Bash 中分别执行两版目录创建语句，使用临时父目录。旧版预建子目录后，探针报 `FileExistsError`。新版由探针成功创建子目录，并继续到读取清单。该检查使用故意缺失的清单，在启动构建前结束。两平台归档均通过原始流核验，C17 的回执字段修复继续有效。C18、C19 保持关闭。[回执核验](../../../23c/entry-20261215/r8-cli-quota/verify.py#L78)

本地 `3e7db3f4`、`30f5f5b5`、`d55d0a4e` 相对远端跟踪引用 `26d527f5` 领先三笔。按提交查询均无 CI 运行，待中枢推送后核对。前轮六项 CLI 配额拒绝证据有效。R8 仍为 `partially_closed`，真实 CLI 库存与查找上限、macOS SDK/HTTP 与整构建资源硬边界仍待补证。R2、R3、R5 仍是高残余阻断，R4、R7 的剩余证据要求沿用 REVIEW-8。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。`full_23b_acceptance`、`full_23c_acceptance` 和 `release_authorized` 均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-9 · 2026-12-17 · d8ec352f

**接受本轮 macOS arm64 SDK 库存与 HTTP/TLS 正向复验证据。R8 仍为 `partially_closed`。** 受审及证据提交为 `d8ec352f037b8af079c114dc00ac4449d45a48f2`，真机运行代码为 `d79697f1aa3a0c62c982fa079119ba28d4103050`。前轮 `d55d0a4e` 的复审由 `67014fd4` 收录，以下为本轮增量。[结构化复审](review.json)

首次 TLS run `50015478817` 的两份 ZIP 摘要均匹配 GitHub。两套探针首个 FLA 构建均 exit 2、`X11-CLI-OBF-003/link-input-outside-manifest-roots`，均未完成。TLS v1 在拒绝前留有 11 条运行记录，edge 为 0。临时诊断 run `50018686561` 报告 136 个链接，其中 34 个文件别名的规范目标离开 `usr/lib`，仍落在同一 SDK 的 `System/Library`，另有 3 个目录别名。34 个文件别名的相对名全部出现在修复后的两份库存中，包括 `libblas.tbd`、`libtcl.tbd`、`libkrb5.tbd` 和 `libtkstub8.5.a`。[首次 TLS 运行](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50015478817) · [SDK 诊断运行](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50018686561)

修复后的 run `50019163439` attempt 1 在 `macos-15` arm64、Xcode 16.4 上成功。TLS 和 edge artifact 的 ZIP SHA 与 GitHub API 及上传日志一致，解包的 184 和 227 份文件均与导入的 Git blob 逐字节相同，两个 index 的 409 条长度及 SHA 也逐项匹配。最大单文件为 207,099 B，未发现私钥文件名或 PEM 私钥标记。超过 1 MiB 的两个 fixture 归档在 `omitted.json` 中保留长度和摘要。[成功运行](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50019163439) · [证据目录](../../../23c/entry-20261215/r8-bounds/macos-r8-v1/README.md)

两套回执的准备、构建、fixture、探针及核验均成功，`complete=true`。本地离线重跑两份核验脚本均退出 0。v1 为 9 次构建、55 条运行和 2 条能力拒绝，覆盖 plain、FLA、BCF、SUB 与三 pass。edge 为 5 次构建、85 条运行和 2 条能力拒绝，覆盖错误 SAN、8 类 close/drain 场景和三组四并发，其中 24 条只断言与 plain 一致。每个混淆变体有 miss→hit 回执。12 份嵌入身份的 SHA 重算与 CLI 回执一致，均绑定 HTTP 组件、Runtime/HTTP 归档和单个 1,030 文件的 SDK 搜索库存。该覆盖限于固定 fixture 与样本。[TLS 核验](../../../23c/entry-20261215/r8-bounds/macos-r8-v1/tls/verification.json) · [edge 核验](../../../23c/entry-20261215/r8-bounds/macos-r8-v1/edge/verification.json)

- **C20 · 中，开放。** `SearchRoots::contains` 在 macOS 上对原搜索根及各根最近的 `.sdk` 祖先做路径组件判断。该判断也用于直接输入和递归脚本。独立提取谓词并在 WSL 的临时符号链接树中强制 macOS 分支，确认可匹配 SDK 内非库存别名的路径，例如 `usr/include` 下的规范文件。两 SDK 均配置时，从第一 SDK 指向第二 SDK 的文件别名也会匹配。未配置的兄弟 SDK、同前缀目录及最终规范目标在准入区外的目录别名被拒绝。固定 manifest 只有一个 SDK，链接器搜索目录与库存递归仍限定在原 `usr/lib`，选中的输入仍做摘要和格式检查。建议明确准入应覆盖整个 SDK 还是仅覆盖库存文件别名，并补 macOS 真机负例。现有真机回执验证的是正向路径，谓词复测未运行 macOS 产品 CLI。[路径判定](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L52) · [输入绑定](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs#L36)
- **C21 · 低，开放。** maintenance 首跑失败的是 `b8_2_http_server`。其原始 artifact 记录 exit 101，accepted socket 的收发缓冲合计 653,696 B，超过 524,288 B 断言。该 job 于 09:24:01 UTC 结束，TLS job 于 09:24:17 UTC 开始。首跑与这次 TLS job 无重叠，README 的并行资源争用归因缺少依据。原样保留首跑失败及第二轮通过，记为一次间歇性失败，原因待查。[首跑 job](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50019163554/job/154187904443) · [复验 job](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50019163554/job/154201087110)

非 macOS 的 `.sdk` 补充条件恒不成立。独立重跑库存和链接文本专项，Windows 16 项通过、1 项忽略，WSL 19 项通过、2 项忽略。`d79697f1` 的 gates `50019163506` 成功，maintenance `50019163554` 第二轮六个作业均成功。`d8ec352f` 的 gates `50023367108` 成功。临时 SDK 诊断 workflow 已删除，TLS workflow 当前仅 `workflow_dispatch`，文件内容与 `d55d0a4e` 一致。旧 R8 原始证据一致，父 README 增加了本轮链接。[代码 gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50019163506) · [证据 gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50023367108)

R8 仍缺实际 CLI 的 64 根、20,000 条目、16 层、2 GiB 库存和 65,536 次查找上限拒绝，另缺独立脚本引用及单文件尺寸边界、阻塞 I/O 可抢占性和整构建 RSS 硬上界。R2 全依赖与材料变化缓存矩阵、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名及具名终审仍是高残余阻断。R4 的 macOS 1B、EH 装载和完整故障与生命周期、断电证据，以及 R7 的 TAPI/系统 dylib 闭包继续保留。结论维持 `restricted_23c_continuation_23d_documentation_only`。23E 仍阻断，完整 23B、23C 签收和发布授权均为 `false`。

## 23C-REVIEW-9b · 2026-12-17 · a105b721

**C21 关闭。C20 仍为中等严重度，剩余问题是跨 SDK 别名的准入依赖库存扫描顺序。** 受审代码为 `a105b7215a50f3193743e00184429ee8008b7ed0`。本轮相对 `d8ec352f` 仅修改 `inputs.rs`、实现说明和 macOS 证据 README。R8 目录中 478 个文件的 Git blob 一致，包含此前导入的全部 411 个 artifact 文件。两份离线核验重跑均退出 0，其真机运行仍对应 `d79697f1`。[结构化复审](review.json)

- **C20 · remains。** `contains` 现在只匹配搜索根或精确登记的规范目标。用受审库存、预算与绑定代码在 WSL 临时链接树中强制启用 macOS SDK 判定，验证了同 SDK 别名登记后可绑定摘要，未登记的 `.tbd` 在显式输入和脚本引用中均被拒绝。库存跳过目录符号链接。已登记目标可按规范路径绑定，既有显式本地原生输入规则也仍可用。新增单测直接登记并检查成员，未覆盖库存实扫。[路径判定](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L58) · [新增单测](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L716)
- 配置两个临时 SDK 根时，第二个 SDK 的本地别名可先把目标登记进共享集合。随后第一个 SDK 指向该目标的别名会命中 `contains`，跳过当前根的 SDK 检查。交换根顺序即返回 `OBF-003/link-input-outside-manifest-roots`。两种顺序均已用真实临时符号链接复测，已放行的文件仍做摘要绑定。当前真机清单只有一个 SDK，此反例以多个配置根为前提。建议在使用已登记目标前，逐条验证搜索根外的别名目标是否与当前根同属一个 SDK，并补两种顺序的库存测试。本轮按原 C20 跟踪，无新增编号。[库存检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L298)
- **C21 · closed。** README 已按原始回执记录 B8 首跑 accepted socket 缓冲 653,696 B 超过 512 KiB 断言，首跑 job 结束早于 TLS job 启动，失败原因待查，第二轮六个作业均通过。相关日志和历史记录保留。[证据说明](../../../23c/entry-20261215/r8-bounds/macos-r8-v1/README.md) · [首跑 job](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50019163554/job/154187904443)

库存和链接文本两组 Rust 专项合计 Windows 17 项通过、1 项忽略，WSL 20 项通过、2 项忽略。WSL 临时测试覆盖了库存和绑定逻辑，当前代码的 macOS 真机 CLI 复验仍待补做。远端跟踪引用仍指向 `d8ec352f`，本地领先 `a105b721` 一笔。按该 SHA 查得 0 个 CI 运行，待中枢推送后核对。

R8 维持 `partially_closed`，仍缺实际 CLI 库存与查找限额拒绝、独立引用数及单文件边界、阻塞 I/O 和整构建 RSS 硬上界。R2 依赖及缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名信任根及具名终审仍是高残余阻断。R4、R7 维持部分关闭，剩余证据沿用 REVIEW-9。结论维持 `restricted_23c_continuation_23d_documentation_only`。23E 继续阻断，`full_23b_acceptance`、`full_23c_acceptance` 和 `release_authorized` 均为 `false`。

## 23C-REVIEW-9c · 2026-12-17 · 2e620d96

**C20 已关闭。新增 C22，严重度为中等，阻断固定 WSL 混淆构建。** 本轮受审代码为 `2e620d96eda67ad84ffadf9f42f412ade4ad9a1c`。相对 `a105b721` 的差异为两份 Rust 源码和实现 README。479 个 R8 证据文件的 Git blob 一致。上次 macOS 真机证据仍对应 `d79697f1`。[结构化复审](review.json)

- **C20 · closed。** 显式搜索根分别保存别名目标。库存遇到根外文件时按当前根所属 SDK 判断，库名查找与脚本文件名查找也逐根验准。使用两版受审代码在 WSL 临时链接树中选中 macOS 分支。旧版在目标 SDK 先扫描时接受跨 SDK 别名，新版在两种顺序下均返回 `OBF-003/link-input-outside-manifest-roots`。单独核对解析阶段时，跨 SDK 的库名和脚本内文件名、`-l` 均被拒绝，同 SDK 别名仍可绑定。未登记的 `.tbd` 在显式输入与脚本引用中均被拒绝，已登记的规范路径和原有显式原生输入规则可用。新增仓库单测验证集合成员关系，临时树验证了库存扫描和绑定。macOS 真机 CLI 复验待补。[库存判定](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L316) · [脚本查找](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs#L259)
- **C22 · 中，开放。** 逐根限制也作用于 Linux。WSL 默认混淆单测中，`inventory_links_keep_in_root_aliases_skip_directories_and_reject_escape` 在第 633 行因本应允许的已配置根间别名返回 `OBF-003/link-input-outside-manifest-roots` 而失败。独立单项重跑仍失败。固定 WSL 清单实地查得 12 个这样的文件别名，包含 `libatomic.so` 和 `libasan.so`。用两版原库存逻辑和相同 300 秒截止时间只读验证固定清单，旧版成功并记录 2,328 和 226 个文件，新版拒绝。这一检查先于链接和缓存查询，即使构建未选择这些别名也会拒绝。Windows 固定根扫描未查得同类文件别名。应保留非 macOS 的已配置根间规则，同时覆盖库存、库名和脚本查找，再重跑 WSL 混淆 CLI 与 Linux 工作区测试。[库存检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L316) · [失败断言](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L633)

混淆 Rust 专项在 Windows 44 项通过、3 项忽略，WSL 46 项通过、1 项失败、4 项忽略。格式及文档覆盖率检查通过，公共 API 为 6,742/6,742，总体为 15,073/16,743。上述复测覆盖库存和绑定，产物构建沿用历史证据。C21 保持关闭。远端跟踪引用为 `d8ec352f`，本地 `a105b721`、`2e620d96` 均未查到 CI 运行，待中枢推送后核对。

R8 仍为 `partially_closed`。除 C22 和当前代码的 macOS 实际 CLI 外，还缺库存与查找限额实际拒绝、独立引用数与单文件边界、阻塞 I/O 和整构建 RSS 硬上界。R2 依赖及缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名信任根及具名终审仍是高残余阻断。R4、R7 保持部分关闭。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，`full_23b_acceptance`、`full_23c_acceptance` 和 `release_authorized` 均为 `false`。

## 23C-REVIEW-9d · 2026-12-17 · b3677152

**C22 已关闭，无新增发现。** `git rev-parse HEAD` 确认为 `b36771523552b31199c7770fb9ab3a1fb7d9c27a`。提交只改 `inputs.rs` 和实现 README，固定清单、工作流及 479 份 R8 证据文件的 Git blob 一致。非 macOS 恢复对任一已配置搜索根内规范目标的准入，库存、库名和脚本文件名查找共用这一判断。macOS 继续按来源根核对别名登记。实现说明与代码一致。[准入判断](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L72) · [实现说明](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/README.md)

用受审 Rust 代码在 WSL 只读复验固定清单，两根分别记录 2,328 和 226 个文件，完整库存与 `2de36230` 的实际 CLI 身份记录逐项一致。12 个跨已配置根的文件别名均匹配目标内容摘要，按库名、脚本文件名和 `-l` 的 36 项检查都通过。GCC 的 `liblto_plugin.so` 继续只作为库存例外。临时链接树选用 macOS 分支，同 SDK 别名可登记和绑定，两种扫描顺序均拒绝跨 SDK 的库存与按名引用，未登记的显式 TBD 也被拒绝。C20、C21 保持关闭。[库存校验](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L323) · [脚本查找](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs#L259)

Windows 混淆专项 44 项通过、3 项忽略，WSL 47 项通过、4 项忽略，上一轮失败的库存单测已通过。格式与覆盖率检查通过，公共 API 为 6,742/6,742，总体为 15,073/16,743。本轮验证覆盖库存和绑定。当前提交的 WSL 端到端构建和 macOS 真机 CLI 待补测，历史 macOS 真机回执仍对应 `d79697f1`。远端跟踪引用仍为 `d8ec352f`，`a105b721`、`2e620d96` 和 `b3677152` 三个本地提交的 CI 均待推送后核对。

R8 仍为 `partially_closed`，库存与查找限额的实际 CLI 拒绝、独立引用数和单文件边界、阻塞 I/O 与整构建 RSS 硬上界仍待补证。R2 依赖与缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名及具名终审仍是高残余阻断。R4、R7 保持部分关闭。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，`full_23b_acceptance`、`full_23c_acceptance` 和 `release_authorized` 均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-10 · 2026-12-17 · 42ba4bed

**最终 R8 代码的三平台 CLI 复验证据成立，R8 仍为 `partially_closed`。** 证据 HEAD 为 `42ba4bed`，最后一笔产品改动为 `b3677152`。Windows 和 WSL 以 `87bbf683` 为指定源码，构建时的 `b29bac96` 只多了临时 macOS TLS push 触发。macOS 真机运行对应 `b29bac96`，由 `2335a6c3` 导入。复审确认编译器、CLI、固定清单、锁文件及探针输入一致。现有 478 份 R8 历史文件的 Git blob 一致，包括 v1 全部 411 份 artifact 文件。另 63 份配额证据也一致。新版回执加入后，TLS 工作流只保留 `workflow_dispatch`。[Windows/WSL 源码对照](../../../23c/entry-20261215/r8-revalidate-v2/source-check.log) · [macOS v2](../../../23c/entry-20261215/r8-bounds/macos-r8-v2/README.md)

**Windows 和 WSL 各 5 条完成记录。** 每端旧 core 基线、新 core 首次构建和重复构建都执行产物并输出 `1\n`。新 core 重复构建 miss→hit，完整身份和 EXE SHA 一致。同端新旧 core 的 `runtime_link_inputs` 逐项相同，库存分别为 162/8/480/15、2,328/226。重算现存新旧 core、Runtime、插件、清单、样本和归档身份的 SHA，两端核验器的重跑结果与归档一致。42 份 CLI 和产物运行流逐项核对。原探针的临时 EXE 和缓存按回执清理，本轮重算使用留存物料，并以原始回执核对实际构建和运行。[原始回执与摘要](../../../23c/entry-20261215/r8-revalidate-v2/summary.json) · [探针断言](../../../23c/entry-20261215/r8-bounds/probe-cli.py#L131)

两个平台的 1,048,577 B 文本和根外符号链接均退出 2，分别命中 `OBF-007/link-text-size`、`OBF-003/link-input-outside-manifest-roots`。原探针先取得非空成功缓存，再逐文件比较前后 SHA，并核对旧 EXE SHA 和运行输出。四条拒绝回执均无发布成功值，且记录无新 IR/BC 或 staging。Windows 首次旧 core 基线单独保留为 exit 70、`X11-CLI-OBF-003`，phase 为空且 details 为空。后续工具发现与 rustc 预检单独通过，原因仍待定。WSL 首次卡在共享盘 Git 检查，发生于 Cargo 和 CLI 启动前。[Windows 初次回执](../../../23c/entry-20261215/r8-revalidate-v2/windows-cli/summary.json) · [WSL 初次 Git 检查](../../../23c/entry-20261215/r8-revalidate-v2/wsl-initial-source-check.log)

两端完整链接输入身份均与较新的 `r8-cli-quota` 一致。较早的 `r8-bounds` 中，只有 WSL 第一根 22 项内容摘要发生变化，文件名、顺序、数量、第二根及其余字段一致。复审读取现存 22 项内容，核对 9 个包归属及当天升级记录。归档漏录的 `binutils-x86-64-linux-gnu:amd64` 升级行已从本机 dpkg 日志核实，见结构化记录。12 个跨已配置根的别名均重算规范目标摘要，另有一个固定 GCC `liblto_plugin.so` 库存例外。C20–C22 保持关闭。[WSL 包记录](../../../23c/entry-20261215/r8-revalidate-v2/wsl-package-inventory.log) · [结构化复审](review.json)

**macOS v2。** `50044828607` 首轮未获 hosted runner，job 为 cancelled，run attempt 为 failure。第二轮 macOS 15 arm64 job success。两个下载 ZIP 的 SHA 与 GitHub 元数据相符，入库 TLS 184 份、edge 227 份逐文件与 ZIP 相符，两份索引及离线核验均通过。两份回执均为 complete，prepare、build、fixture、probe 和 verify 全部 success。TLS 为 9 次构建、55 次运行，edge 为 5 次构建、85 次运行。复验覆盖对应的 HTTP/TLS、错误 SAN、close/drain、并发和能力用例。混淆身份均登记 1,030 项 SDK 库存，两份超过 1 MiB 的 fixture archive 以摘要留档。入库最大文件为 207,099 B，私钥扫描通过。[macOS 真机 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50044828607/attempts/2) · [TLS 核验回执](../../../23c/entry-20261215/r8-bounds/macos-r8-v2/tls/verification.json) · [edge 核验回执](../../../23c/entry-20261215/r8-bounds/macos-r8-v2/edge/verification.json)

新增三项低严重度发现，状态均为 `remains`。本批原件及实跑结论可采纳。

- **C23 · Windows 复现命令。** 在证据 HEAD 执行第 8 行的 Git 比较，487 条文档和证据差异使命令退出 1，随后在启动 Cargo 前中止。按实际编译和探针输入比较则退出 0。复现说明应指定产生证据的检出版本，或仅比较构建及探针输入。[复现命令](../../../23c/entry-20261215/r8-revalidate-v2/commands.md)
- **C24 · CLI stderr 核验。** 分别在核验器的文件接口模拟两端 `text-size.stderr.log` 和 Windows 初次 `baseline.stderr.log` 缺失，脚本均返回成功。实际 11 份 CLI stderr 文件均存在且为空。核验器应覆盖缺失和非预期内容。[核验器](../../../23c/entry-20261215/r8-revalidate-v2/verify.py#L59)
- **C25 · macOS v2 说明的归因。** Actions 元数据支持第二轮通过，重试触发方式未核实。136 个链接和其中 34 个跨 `usr/lib` 的同 SDK 文件别名来自早期诊断 run。v2 回执证明本轮含 1,030 项 SDK 库存的实际链接成功。README 应注明计数来源，并采用 Actions 记录的两轮状态。[v2 说明](../../../23c/entry-20261215/r8-bounds/macos-r8-v2/README.md) · [SDK 诊断 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50018686561)

`2335a6c3` 的 workspace gates `50051009140` 已取消。`42ba4bed` 的 workspace gates `50052189284` 已通过，该证据提交没有 maintenance run。[导入提交 gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50051009140) · [当前 HEAD gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50052189284)

累计 512 MiB 输入、节点和令牌三项 CLI 拒绝沿用此前归档。R8 仍缺实际 CLI 的 64 根、20,000 条目、16 层、2 GiB 库存及 65,536 次查找耗尽、独立脚本引用和单文件尺寸边界、阻塞 I/O 可抢占性及整构建 RSS 硬上界。R2 全依赖与材料变化缓存矩阵、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名与具名终审继续构成高残余阻断。R4 的 macOS 1B、实际 EH 装载、剩余 IR 尺寸路径、内部资源计数归零和完整故障、生命周期、断电证据，以及 R7 的 TAPI/系统 dylib 闭包仍待补证。

结论维持 `restricted_23c_continuation_23d_documentation_only`，可继续 23C 补证和 23D 限域文档。23E 仍阻断。`full_23b_acceptance=false`、`full_23c_acceptance=false`、`release_authorized=false`。

## 23C-REVIEW-10b · 2026-12-17 · 39fab652

**C24、C25 关闭。C23 的证据提交误拒已修正，源输入检查仍有一处低严重度缺口。** 本轮代码 HEAD 仍为 `b3677152`，原始证据提交仍为 `42ba4bed`。`39fab652` 的三处变更对应复现命令、核验器和 macOS v2 说明。原始回执、日志和 artifact 的 Git blob 一致。[结构化复审](review.json)

- **C23 · remains。** 在当前 HEAD 执行新文档的 Git 检查，退出 0，旧写法退出 1。临时 Git 树逐项改动 core、CLI、主探针或样本，均退出 1，单改归档回执则退出 0。单改 `23b/entry-20261213/probe-cli.py` 时仍退出 0，虽然 R8 探针通过 `exec_module` 加载该文件并调用其中的 `embedded` 校验 EXE 身份。根 `package.json` 和 `bun.lock` 也未纳入检查。把实际调用的身份读取脚本及 workspace 依赖文件纳入路径清单可补齐这处缺口。该问题沿用 C23，本轮记录的构建输入一致。[复现命令](../../../23c/entry-20261215/r8-revalidate-v2/commands.md) · [探针加载身份读取脚本](../../../23c/entry-20261215/r8-bounds/probe-cli.py#L40)
- **C24 · closed。** 11 条 CLI 记录都检查了 stderr 文件存在且为空，包含 Windows 首次失败。逐份模拟缺失和非空，共 22 项，旧核验器均接受，新版均在该文件处失败。Windows 与 WSL 的原件核验通过，输出与归档 JSON 一致。[核验器](../../../23c/entry-20261215/r8-revalidate-v2/verify.py)
- **C25 · closed。** GitHub 记录首轮 job 未获 hosted runner 且被取消，run attempt 为 failure，第二轮成功。手动重跑的归因按中枢说明记录，Actions 核对覆盖作业状态。诊断 run 的原始日志记录 136 个链接和 34 个逃出 `usr/lib` 的文件别名。v2 的 TLS 8 份、edge 4 份身份均记录 1,030 个 SDK 库存文件，README 已注明两组计数各自的来源。[macOS v2](../../../23c/entry-20261215/r8-bounds/macos-r8-v2/README.md) · [复验 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50044828607) · [SDK 诊断 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50018686561)

`39fab652` 相对远端跟踪引用 `42ba4bed` 本地领先一笔，按新 SHA 查询尚无 Actions run，待中枢推送后核对 CI。本轮无新增独立 finding。R8 仍为 `partially_closed`，库存和查找限额实际拒绝、独立输入限额、阻塞 I/O 和整构建 RSS 硬上界仍待补证，其他阻断见 REVIEW-10。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 继续阻断。`full_23b_acceptance`、`full_23c_acceptance`、`release_authorized` 均为 `false`。

## 23C-REVIEW-10c · 2026-12-17 · 9c652e64

**C23 已关闭，新增低严重度 C26。** `9c652e64` 只修改复现命令的 Git 路径范围。按文档与 `87bbf683` 比较，守卫退出 0。隔离 Git 树逐一修改身份读取脚本、`package.json`、`bun.lock` 和 `tsconfig.json`，四项均从旧版退出 0 改为新版退出 1。core、CLI、Windows 和 Linux 清单、主探针及样本的变化也会被拒绝，归档回执的变化继续放行。[复现命令](../../../23c/entry-20261215/r8-revalidate-v2/commands.md)

R8 主探针动态加载 23B 探针并调用 `embedded`，读取的仓库样本及两平台清单都在新路径范围内。Bun 扫描从 CLI 入口可达的 43 份源码，仓库内模块均位于 `cli/`。Cargo metadata 中的 25 份工作区清单、23 个本地依赖路径都位于 `core/rust/`。基线二进制、Runtime 和插件沿用探针的物料摘要记录。[探针加载路径](../../../23c/entry-20261215/r8-bounds/probe-cli.py#L40)

**C26 · `remains`。** 守卫漏检仓库根 `.cargo/config.toml`。 文档从仓库根执行 Cargo。隔离夹具用同形构建命令，只切换该文件的 `build.incremental`，确认 Rust 编译命令随之出现或省略 `-C incremental`。仅变更该文件时，最新版守卫仍退出 0，把它补入 pathspec 后退出 1。这会让使用不同 Cargo 构建设置的复现通过源码检查。该文件当前与基线一致。将它纳入比较可覆盖这项输入。[Cargo 配置](../../../../../../.cargo/config.toml) · [结构化复审](review.json)

`39fab652`、`9c652e64` 比远端跟踪引用 `42ba4bed` 本地领先两笔，按两个 SHA 查询均无 Actions run，待推送后核对。C24、C25 保持关闭，R8 仍为 `partially_closed`。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 继续阻断。完整 23B、23C 签收及发布授权均为 `false`。

## 23C-REVIEW-10d · 2026-12-17 · 2cbc239d

**C26 已关闭，未发现新增问题。** `2cbc239d` 将仓库根 `.cargo/config.toml` 加入复现命令的比较路径。按文档与 `87bbf683` 比较，当前工作树退出 0，Cargo 配置的 Git blob 相同。[复现命令](../../../23c/entry-20261215/r8-revalidate-v2/commands.md)

隔离复测中，仅修改 `build.incremental`、暂存该改动或暂存删除配置，`9c652e64` 均退出 0，`2cbc239d` 均退出 1。恢复原配置后退出 0。只改归档回执也退出 0。core、CLI、根依赖及类型配置、身份读取脚本、主探针和样本的改动继续被拒绝。[结构化复审](review.json)

远端分支指向 `42ba4bed`。`39fab652`、`9c652e64`、`2cbc239d` 均待推送，按三个 SHA 查询尚无 Actions run。R8 仍为 `partially_closed`，R2、R3、R4、R5、R7、R8 的验收阻断见 REVIEW-10。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收和发布授权均为 `false`。

## 23C-REVIEW-11 · 2026-12-17 · 244c0ece

**新增 WSL 固定宿主的真实 EH 装载拒绝证据，R4 仍为 `partially_closed`。** `244c0ece` 仅增加 73 份证据。独立重算 `462f44d6` 的候选 core Git 归档、282 路径内容树、WSL 的 16 项物料摘要及实际源文件字节。两份候选清单相对生产清单仅替换插件路径和 SHA，core 构建及 CLI 输出位于隔离目录。旧 `rtti-eh` 全部 Git blob 一致。来源与许可仍按既有签收范围评估。[原始回执](../../../23c/entry-20261215/eh-probe/wsl/summary.json)

两份 ELF64 x86-64 插件各完成 54 步构建。每份 51 条 C++ 命令和 Ninja 日志逐项相符，均保留 `-fno-rtti -fexceptions -D_GLIBCXX_USE_CXX11_ABI=1`。归一构建目录后，有效编译参数只在 EH 模型上不同。两个插件均导出 `llvmGetPassPluginInfo`，动态依赖相同。独立重建两份插件并运行固定 LLVM 23.1.7 `opt`，DWARF 退出 0，SJLJ 退出 1 且缺 `__gxx_personality_sj0`。重建插件的 SHA 与归档不同，独立实跑复现了装载行为。实际 CLI 与发布保护依据原始回执。[DWARF 编译命令](../../../23c/entry-20261215/eh-probe/wsl/dwarf-compile-commands.json) · [SJLJ 装载日志](../../../23c/entry-20261215/eh-probe/wsl/sjlj-opt.stderr.log)

归档的 Bun CLI 使用匹配清单重编的候选 core。两个 plain 均成功，DWARF 的 O0 FLA 共两次变换，首次 miss、重复 hit，EXE 摘要及内嵌身份一致。五次产物执行均退出 0，stdout 逐字节为 `0\n0\n1\n1\n`，stderr 为空。SJLJ 的 O0 FLA 在 14.586 s 返回 exit 2、`X11-CLI-OBF-004/obfuscation`，无发布成功回执。结合产品的阶段映射与独立装载诊断，支持插件装载失败的归因。拒绝前后的旧 EXE SHA 与成功缓存两文件 SHA 一致，旧 EXE 仍运行，无新增 IR/BC 或 staging。已用归档身份重算缓存键和 `success.json` 的 SHA，并确认原隔离目录与复审临时目录已清理。[汇总](../../../23c/entry-20261215/eh-probe/summary.json) · [SJLJ CLI 错误](../../../23c/entry-20261215/eh-probe/wsl/sjlj-initial.stdout.log)

Windows 现场重算 95 个固定清单文件，复核固定 PE 插件导入 `__gxx_personality_seh0` 和 `_Unwind_Resume`。旧 EH-off 单 TU 编译约 4.47 s 后拒绝，旧回执记为 4.469 s，新汇总记为 4.472 s。Windows 新 EH 候选装载为 `not_run`，macOS 装载负例及成功装载后的跨模块异常传播均待验证。[Windows 固定物料](../../../23c/entry-20261215/eh-probe/windows-fixed-sdk.log) · [历史 Windows 构建回执](../../../23c/entry-20261215/rtti-eh/windows-build.json)

- **C27 · 低，开放。** 在 `244c0ece` 执行复现文档第 8 行与 `462f44d6` 整树比较，73 个新增证据路径使检查退出 1。限定到实际 core、CLI、锁、标准库、样本和辅助脚本的比较退出 0。复现文档应限定比较输入，并在其变化时停止执行。[复现命令](../../../23c/entry-20261215/eh-probe/commands.md)
- **C28 · 低，开放。** 隔离复验让两个 CMake configure 进程返回 1，探针仍退出 0、写出 `complete=true`，两个 CLI 均为 `not_run`。检查 `complete` 或进程退出码无法判断是否复现预期矩阵。用于验收时需逐项核对 DWARF 成功、SJLJ 实际装载拒绝及保护断言。[探针](../../../23c/entry-20261215/eh-probe/probe.py#L215)

73 个 Git blob 合计 1,367,190 B，最大 421,787 B。证据及清理链接可解析。提交区间的 `git diff --check` 报出 11 处原始 CMake、Ninja、readelf 或 opt 输出空白，评审改动另行检查。查询时 workspace gates `50072223695` 仍在运行 Linux workspace gates。[workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50072223695)

R4 剩余 Windows/macOS 的实际 EH 装载负例、跨模块 unwind、macOS 1B、资源归零、完整故障和生命周期矩阵及断电证据。R2 依赖和缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可与具名终审仍为高残余阻断。R7 保留 TAPI 和系统 dylib 边界。R8 保留实际库存与查找耗尽、阻塞 I/O 和整构建 RSS 硬边界等缺口。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。`full_23b_acceptance`、`full_23c_acceptance`、`release_authorized` 均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-11b · 2026-12-17 · 179c3bf5

**C27、C28 各修正了原复现的一部分，仍为 `remains`。新增低严重度 C29。** 本提交改动 `commands.md` 与 `probe.py`，其余 71 份证据的 Git blob 一致。原始 WSL EH 回执对应 `244c0ece`。[结构化复审](review.json)

- **C27 · remains。** 新命令从当前工作树对 `462f44d6` 比较退出 0。隔离 Git 树验证了 Cargo 配置、core、CLI、根依赖配置和四个源与辅助文件均会触发退出 1，归档变化可通过。探针还从当前工作树读取并复制 `semantics/sources/control.xiao`。单改这个样本仍退出 0，把路径加入比较后退出 1。本次样本字节与 `462f44d6` 一致。[复现命令](../../../23c/entry-20261215/eh-probe/commands.md) · [样本读取](../../../23c/entry-20261215/eh-probe/probe.py#L167)
- **C28 · remains。** WSL 隔离复测让两个 configure 均退出 1，修正版退出 1，保存 `complete=false`，两项 CLI 为 `not_run`，临时工作目录已清理。单独执行新版最终判定段时，归档的 DWARF 成功及 SJLJ 拒绝通过。把 SJLJ 状态改成成功且未观测拒绝，判定仍写 `complete=true`。预期矩阵需要分别要求 DWARF 成功与 SJLJ 装载拒绝。[最终判定](../../../23c/entry-20261215/eh-probe/probe.py#L330)
- **C29 · 低，开放。** 第 20 行的 WSL 复现命令只剩 `python3` 及后续参数，缺少脚本路径。提取该命令在 WSL 执行，解释器收到 `--source` 后以 `Unknown option: --source` 退出 2，探针未启动。恢复 `eh-probe/probe.py` 参数即可进入探针。[复现命令](../../../23c/entry-20261215/eh-probe/commands.md)

`244c0ece` 的 workspace gates 已通过。`179c3bf5` 相对远端领先一笔，按新 SHA 查询尚无 Actions run，待推送后查 CI。R4 仍为 `partially_closed`，Windows/macOS 的 EH 装载负例及跨模块异常传播待补。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收与发布授权均为 `false`。[原证据 workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50072223695)

## 23C-REVIEW-11c · 2026-12-17 · 518f52ab

**C27、C28、C29 均已关闭，本轮未发现新增问题。** 两次修复共涉及复现命令与探针两份文件。原始 WSL EH 回执对应 `244c0ece`，其余 71 份证据的 Git blob 一致。[结构化复审](review.json)

- **C27 · closed。** 当前守卫对 `462f44d6` 退出 0。隔离 Git 树中，单改探针读取的 `control.xiao` 使旧版退出 0、新版退出 1。其他已检查输入的变化仍触发退出 1，归档回执单独变化时退出 0。[复现命令](../../../23c/entry-20261215/eh-probe/commands.md)
- **C28 · closed。** 复测最终判定段时，归档的 DWARF 成功与 SJLJ 装载拒绝通过。双配置失败、DWARF 意外拒绝、SJLJ 意外成功、SJLJ 缺 EH 拒绝标志或标志为非布尔值的五种结果均保留 `complete=false`。WSL 受控触发双配置失败时，探针进程退出 1，两个 CLI 记为 `not_run`，临时目录清理完成。[最终判定](../../../23c/entry-20261215/eh-probe/probe.py#L330)
- **C29 · closed。** 从文档提取的 WSL 命令指向 `eh-probe/probe.py`。实际运行其 `--help` 退出 0，列出 `--source`、`--sdk`、`--runtime`、`--receipt` 四项参数。双配置失败路径复测也使用同一组文档入参。[WSL 复现命令](../../../23c/entry-20261215/eh-probe/commands.md)

远端分支仍指向 `244c0ece`，本地 `179c3bf5`、`518f52ab` 按 SHA 查询均无 Actions run，待推送后核对 CI。R4 仍为 `partially_closed`，剩余 Windows/macOS 装载负例、跨模块异常传播等覆盖见 REVIEW-11。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收及发布授权均为 `false`。

## 23C-REVIEW-12 · 2026-12-18 · a68f4a29

**采纳 macOS arm64 的固定基线和 DWARF 正例。SJLJ 停在插件构建，装载结果为 `not_run`。** GitHub run `50091427118` attempt 1 对应 `2fd3e01f`，runner 为 macos-15 arm64。官方下载 ZIP 的 SHA-256 与 API 一致，89 个文件逐字节匹配入库内容，其中 88 个有索引行。解包总计 1,394,759 B，最大 190,563 B，扫描通过，`omitted_count=0`。已用 LF 归档复算源码 tar 摘要，重算 282 文件清单与内容树摘要。当前产品路径和旧 `rtti-eh`、`eh-probe` Git blob 一致。[首跑](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50091427118) · [导入回执](../../../23c/entry-20261215/macos-eh/macos-eh-v1/ci.json)

固定基线 plain/FLA、DWARF plain/FLA 首次与重复构建后的五次执行均退出 0，stdout 逐字节为 `0\n0\n1\n1\n`，stderr 为空。两份候选编译数据库各有 51 条 C++ 命令，同用 arm64、libc++ 和 EH 参数。DWARF 完成 54 步，生成 arm64 dylib，匹配清单仅改插件路径与摘要。其独立 `opt` 退出 0，实际 Bun CLI 的两次 O0 FLA 均记录 2 次变换，cache miss→hit，内嵌身份与 EXE 摘要一致。复算的身份摘要绑定了 core、候选插件与普通 Runtime。缓存逐文件检查由 runner 探针执行，本轮基于原始回执复核。[原始回执](../../../23c/entry-20261215/macos-eh/macos-eh-v1/summary.json) · [探针断言](../../../23c/entry-20261215/macos-eh/macos/probe-macos-eh.py#L295)

SJLJ configure 退出 0，Ninja 构建在 2.197 s 退出 1。Homebrew clang 23.1.7 输出两条 `Cannot select` 后端致命诊断，指向 `EH_SJLJ_SETUP_DISPATCH`。该候选的装载、CLI 与拒绝后旧 EXE/缓存保护均为 `not_run`。这一结论限于本次固定 Darwin arm64 工具链与候选构建。[SJLJ 构建日志](../../../23c/entry-20261215/macos-eh/macos-eh-v1/sjlj-build.stdout.log)

首跑的 prepare、Runtime build 成功，probe、verify、stage 失败，`always()` 上传成功。对原始归档离线复放，verify 返回 1 并记录 `evidence_valid=true`、`complete=false`、`eh_loader_negative_observed=false`。finalize 复放返回 1，86 份输入原字节一致，Windows 只在重生成的三个控制 JSON 上产生行尾及索引摘要差异。`a68f4a29` 的 workspace gates `50095832867` 已通过。[原始核验](../../../23c/entry-20261215/macos-eh/macos-eh-v1/verification.json) · [当前 workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50095832867)

- **C30 · 低，开放。** `a68f4a29` 将工作流改为仅 `workflow_dispatch`。直接运行 `check-contracts.py`，第 44 行仍要求临时 push 并退出 1，README 下文也仍指示推送触发。旧检查报告对应准备阶段，应按当前触发配置复验合同和说明。[合同](../../../23c/entry-20261215/macos-eh/check-contracts.py#L44) · [EH 说明](../../../23c/entry-20261215/macos-eh/README.md)
- **C31 · 低，开放。** 对入库 `macos-eh-v1` 直接运行 `--artifact`，新增的 `README.md` 在索引目录内触发断言，得到 `evidence_valid=false`。官网下载解包目录通过完整性检查并得到有效 partial。将导入说明放在索引目录外即可按原索引复核。[导入说明](../../../23c/entry-20261215/macos-eh/import-template.md) · [索引核验](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L249)
- **C32 · 中，开放。** 在临时 partial 副本中，分别改 `ci.json` 的 SHA、runner，或改 `verification.json` 为与原始回执矛盾的候选状态。重算试验副本索引后，三种情况仍给出 `evidence_valid=true`。`--artifact` 只在完整分支交叉校验这些字段。应让包含 summary 和已保存核验的 partial 回执也校验可用的元数据。实际首跑的 SHA、runner 与候选状态已独立核对一致。[partial 核验](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L295)
- **C33 · 低，开放。** 复现文档的 `set -e` 会在 probe 返回 1 后结束 shell。用同一命令块模拟已知 partial 退出，verify 未执行，无法生成单独的核验回执。工作流已经在 probe 失败后运行 verify。手动复现命令也需保留两个步骤的退出状态。[复现命令](../../../23c/entry-20261215/macos-eh/commands.md)

R4 为 `partially_closed`。Windows/macOS EH 装载负例、跨模块异常传播、macOS 1B、完整材料和故障矩阵仍待补。真实 EH 装载拒绝证据已覆盖 WSL 一个固定场景。R2 依赖与缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名与具名终审仍属高残余阻断。R7 的 TAPI 与系统 dylib 边界、R8 的库存和查找配额实跑、阻塞 I/O 与整构建 RSS 等缺口仍在。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-12b · 2026-12-18 · 5613a88d

**C30–C33 已关闭，新增低严重度 C34。** 独立运行合同退出 0，29 项重建索引后的篡改用例均拒绝。入库目录的 90 份文件（89 份官方 artifact 文件和根导入说明）与 `a68f4a29` 的 Git blob 逐字节一致。prepare 阶段的两份 push-era 日志原样保留，旧 `rtti-eh`、`eh-probe` 和产品路径的 Git 内容一致。[合同日志](../../../23c/entry-20261215/macos-eh/checks/contracts.log) · [结构化复审](review.json)

- **C30 · closed。** 当前 YAML 与合同只允许 `workflow_dispatch`。缺 dispatch、临时 push、仅 push、附加 pull request 四个变体均拒绝。README 已将 push 触发标为历史首跑配置。[工作流合同](../../../23c/entry-20261215/macos-eh/check-contracts.py#L38)
- **C31 · closed。** 直接核验入库目录返回 exit 1、`evidence_valid=true`、`complete=false`、`eh_loader_negative_observed=false`。根未索引 README 可保留。嵌套 README、私钥标记及索引内日志变动均被拒绝。[索引核验](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L422)
- **C32 · closed。** 复测上轮的 CI SHA、runner 与保存判定三类矛盾，索引与变更同步后仍得到 `evidence_valid=false`。核验还重算源码归档摘要，交叉核对固定物料、候选身份与原始 CLI 日志。[回执核验](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L460)
- **C33 · closed。** 用文档 Bash 块独立复测五组退出码，均调用 probe、verify 和 finalize，最终返回第一个非零值或 0。`8/7/3` 返回 8，`0/7/3` 返回 7，`0/0/3` 返回 3。[手动复现命令](../../../23c/entry-20261215/macos-eh/commands.md)

**C34 · 低，开放。** 首跑回执核验会从 `a68f4a29` 读取原始 `ci.json`。当前比较涵盖 SHA、run、attempt、runner 和 image。在临时副本分别改动 `event`、`ref`、`workflow` 或 `repository` 并重算索引，四项仍给出 `evidence_valid=true`。例如，把真实的 `push` 改成 `workflow_dispatch` 仍可通过证据有效性检查。可用同一原始 `ci.json` 补齐首跑来源字段的比较。此项影响自动复核的来源标注，首跑原始字节与结论继续可采纳。[首跑 CI 元数据比较](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L475)

`5613a88d` 相对远端 `a68f4a29` 本地领先一笔，按 SHA 查询尚无 Actions run，待推送后核对。R4 仍为 `partially_closed`，macOS SJLJ 装载为 `not_run`，Windows/macOS EH 装载负例、跨模块异常传播和 macOS 1B 继续待补。R2、R3、R5、R7、R8 的剩余边界见 REVIEW-12。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收和发布授权均为 `false`。

## 23C-REVIEW-12c · 2026-12-18 · b88e1b20

**C34 已关闭。新增中等严重度 C35，影响后续手动运行的回执核验。** 首跑原件直接执行 `--artifact` 仍退出 1，报告 `evidence_valid=true`、`complete=false`，DWARF 为 `success`，SJLJ 装载为 `not_run`。在临时副本中分别改动 `workflow`、`repository`、`event`、`ref` 并重算索引。四项在 `5613a88d` 均返回 `evidence_valid=true`，在 `b88e1b20` 均返回 `false`。首跑来源字段已纳入原始 `ci.json` 对照。[原始回执](../../../23c/entry-20261215/macos-eh/macos-eh-v1/ci.json) · [核验器](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L478)

**C35 · `remains`。** 当前工作流只接受 `workflow_dispatch`。finalize 按 `GITHUB_EVENT_NAME` 写入触发方式。`verify_index` 对所有回执都要求 `event=push`。用仓库的合成成功夹具和当前 finalize 生成 `event=workflow_dispatch` 的完整回执，`5613a88d` 核验通过，`b88e1b20` 退出 1，报告 `evidence_valid=false`。完整 `check-contracts.py` 也退出 1，第 404 行验证合成回执时因夹具缺 `GITHUB_WORKFLOW` 在第 453 行失败。工作流单项合同通过。关闭条件是将首跑的 push 限定用于历史对照，使当前手动运行的回执通过，并补齐合同夹具的来源字段。[工作流](../../../../../../.github/workflows/ollvm-macos-eh.yml) · [通用索引检查](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L453) · [合同夹具](../../../23c/entry-20261215/macos-eh/check-contracts.py#L389)

`5613a88d`、`b88e1b20` 相对远端 `a68f4a29` 本地领先两笔，按两个 SHA 查询均无 Actions run，待推送后核对 CI。首跑证据字节已复核，手动触发场景使用合成回执。R4 仍为 `partially_closed`，Windows/macOS 的 EH 装载负例、跨模块异常传播和 macOS 1B 仍待补证。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-12d · 2026-12-18 · c2c9fed5

**C35 已关闭，低严重度 C34 重新开放。** `check-contracts.py` 完整运行通过，覆盖手动触发回执导入和 `schedule` 拒绝。另用当前 SHA 和现有合成夹具执行 finalize 后复核 `workflow_dispatch` 回执，`b88e1b20` 拒绝，`c2c9fed5` 退出 0，并报告 `evidence_valid=true`、`complete=true`。本轮使用合成回执验证兼容性。[合同用例](../../../23c/entry-20261215/macos-eh/check-contracts.py#L389)

**C34 · `remains`。** Actions 记录首跑 `50091427118` 的事件为 `push`。在临时副本中仅将该回执的 `event` 改为 `workflow_dispatch` 并重算索引，新版 `--artifact` 退出 1，并报告 `evidence_valid=true`、`complete=false`。首跑的原始元数据对照已移除 `event`，一般允许列表无法核对该回执的实际触发来源。对 `workflow`、`repository`、`ref` 的改动仍会被拒绝。`event` 应继续参与首跑原件的对照，同时支持当前工作流的手动触发回执。[首跑 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50091427118) · [首跑元数据核验](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L479)

入库目录的 90 份文件与 `a68f4a29` 的 Git blob 逐字节一致。首跑原件直接复核仍返回 exit 1、`evidence_valid=true`、`complete=false`，SJLJ 装载为 `not_run`。`5613a88d`、`b88e1b20`、`c2c9fed5` 相对远端 `a68f4a29` 本地领先三笔，按 SHA 查询尚无 Actions run，待推送后核对。R4 仍为 `partially_closed`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-12e · 2026-12-18 · f7f51a77

**C34 已关闭，C35 保持关闭。本轮未发现新问题。** 首跑 `50091427118` 的真实事件为 `push`。在临时副本中改为 `workflow_dispatch` 并重算索引，旧版仍判定证据有效，新版拒绝。将 run ID 一并改动也无法通过完整核验。对 `workflow`、`repository`、`ref` 的改动继续被拒绝，首跑的原始 `ci.json` 对照重新包含 `event`。[首跑 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50091427118) · [来源核验](../../../23c/entry-20261215/macos-eh/macos/verify-macos-eh.py#L456)

完整 `check-contracts.py` 退出 0。仓库合同的不同 run ID 用例检查索引。独立复测使用当前 SHA、独立合成 run ID 和匹配的工作目录，经 finalize 生成 `workflow_dispatch` 回执，`--artifact` 退出 0，报告 `evidence_valid=true`、`complete=true`。该合成回执的 `schedule` 对照退出 1，报告 `evidence_valid=false`。[合同用例](../../../23c/entry-20261215/macos-eh/check-contracts.py#L412)

首跑入库目录的 90 份文件与 `a68f4a29` 的 Git blob 逐字节一致。直接复核退出 1，报告 `evidence_valid=true`、`complete=false`，DWARF 为 `success`，SJLJ 装载为 `not_run`。`5613a88d`、`b88e1b20`、`c2c9fed5`、`f7f51a77` 相对远端 `a68f4a29` 本地领先四笔，按 SHA 查询尚无 Actions run，待推送后核对。R4 仍为 `partially_closed`，23E 仍阻断。完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-13 · 2026-12-18 · 0f91e222

**采纳 Windows 固定基线和两个 SEH 正例。Windows EH 装载负例为 `not_run`，R4 为 `partially_closed`。** 候选 core 从 `7d77764c` 归档构建，固定基线沿用 `87bbf683` 的 R8 core。复算源码归档、固定 282 个源文件、清单内 95 个文件、11 项候选编译及链接物料、基线 core 与 Runtime 的 SHA。产品、工作流及旧 `rtti-eh`、`eh-probe`、`macos-eh` 路径的 Git 内容一致。[构建回执](../../../23c/entry-20261215/win-eh/windows/build.json) · [CLI 回执](../../../23c/entry-20261215/win-eh/windows-cli/summary.json)

四个候选各有 51 条 C++ 编译命令。有效选项包含 libstdc++、RTTI、EH 和 C++11 ABI=1，`seh-static` 的最终 DLL 链接命令含 `-static-libgcc`。SJLJ 和 DWARF 的异常源文件编译均成功，Ninja 到达最终链接并退出 1。SJLJ 缺 `__gxx_personality_sj0` 和三个 `_Unwind_SjLj_*` 符号，DWARF 缺 `__gxx_personality_v0`。两项回执均记录 DLL 缺失，装载与 CLI 为 `not_run`。三种 EH 模型的 `ObfuscationConfig.cpp` 已独立重编，未定义 EH 符号与归档一致。[SJLJ 链接](../../../23c/entry-20261215/win-eh/windows/sjlj-shared-build.stdout.log) · [DWARF 链接](../../../23c/entry-20261215/win-eh/windows/dwarf-shared-build.stdout.log)

两份 x64 SEH DLL 均导出 `llvmGetPassPluginInfo`，独立 `opt` 均退出 0，候选清单仅改插件路径和摘要。`seh-shared` 直接导入 `libgcc_s_seh-1.dll`，`seh-static` 经 `libstdc++-6.dll` 间接依赖该运行库。后者已用本机物料复核。归档的八次 CLI 构建和八次执行均成功，执行 stdout 逐字节为 `0\n0\n1\n1\n`，stderr 为空。两个 SEH 候选的 O0 FLA 均有两次变换，各自 miss→hit，身份和 EXE 摘要一致。已重算内嵌身份及三份成功缓存记录的 SHA。独立实跑另覆盖固定基线，完整候选 DLL 和候选 CLI 以原始回执为据。[静态候选 PE](../../../23c/entry-20261215/win-eh/windows/seh-static-plugin-pe.stdout.log) · [libstdc++ 导入](../../../23c/entry-20261215/win-eh/windows/fixed-stdcxx-imports.stdout.log) · [证据汇总](../../../23c/entry-20261215/win-eh/summary.json)

本批 133 个 Git blob 共 3,737,480 B，最大 961,869 B。50 份构建流和 42 份 CLI 流的长度及 SHA 均与回执相符，文档链接可解析。现场确认原工作路径已移除，未见该路径下的匹配进程。清理记录显示约 834 MiB 移入回收站。成功后的无 IR、BC 和 staging 来自批次汇总，CLI 原始回执未单独登记扫描结果。拒绝场景的旧 EXE 与缓存保护为 `not_run`。workspace gates `50125499383` 已通过。[清理记录](../../../23c/entry-20261215/win-eh/checks/cleanup.json) · [workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50125499383)

- **C36 · 低，开放。** 在隔离目录中让四次 CMake configure 返回 1，构建探针仍退出 0。随后真实固定基线的 plain 与 FLA 成功，CLI 探针也退出 0，写出 `complete=true`，四个候选均为 `not_run`。当前判定只检查产出 DLL 的候选，空集合也通过。复现命令的退出码不足以确认本批矩阵已重现。[构建探针](../../../23c/entry-20261215/win-eh/probe-build.py#L254) · [CLI 完成判定](../../../23c/entry-20261215/win-eh/probe-cli.py#L276)
- **C37 · 低，开放。** CLI 读取 R8 Windows 基线回执中的 core 与 Runtime SHA。用隔离 Git 树仅改该回执的 `core_sha256`，现有源码守卫退出 0，显式纳入路径后退出 1。归档和留存基线的摘要匹配。复现可将此回执纳入守卫，或从指定提交读取。[源码守卫](../../../23c/entry-20261215/win-eh/probe-build.py#L47) · [基线摘要读取](../../../23c/entry-20261215/win-eh/probe-cli.py#L57)

R4 仍缺 Windows/macOS 实际 EH 装载负例、成功装载后的跨模块异常传播、macOS 1B、完整 CRT/ABI 和故障生命周期矩阵。真实 EH 拒绝已有 WSL 固定宿主用例。R2 依赖与缓存闭包、R3 受信本地 TOCTOU 与 rustc 身份、R5 来源许可、签名和具名终审仍为高残余阻断。R7 的 TAPI/系统 dylib 及 R8 的库存和查找边界、阻塞 I/O、整构建 RSS 缺口继续保留。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收和发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-13b · 2026-12-18 · 88dce9e4

**C36 已关闭，C37 仍开放，严重度为低。本轮未发现独立新问题。** `88dce9e4` 修改复现说明与构建探针。批次其余 131 份文件与 `0f91e222` 的 Git blob 一致，Windows EH 结果继续以原始回执为据。[结构化复审](review.json)

- **C36 · `closed`。** 在隔离目录驱动实际探针，只让四个 CMake configure 子进程返回 1。构建探针在新断言处退出 1，保存 `complete=false` 和四项配置失败。直接用该回执调用 CLI 探针也退出 1，固定基线尚未启动。原始两项候选构建成功的回执通过新判定，空候选集合被拒绝。[构建探针](../../../23c/entry-20261215/win-eh/probe-build.py#L254) · [CLI 回执准入](../../../23c/entry-20261215/win-eh/probe-cli.py#L49)
- **C37 · `remains`。** 文档新增 R8 基线回执路径后，`git diff --name-only 87bbf683 7d77764c` 列出该文件并退出 0。它比较两笔固定提交。隔离复测只改工作树中这份回执的 `core_sha256`，文档输出和退出码相同，CLI 调用的 `verify_checkout()` 仍退出 0。将该路径加入实际守卫后退出 1。当前工作树中的基线回执与 `7d77764c` 相同。关闭 C37 需要让实际守卫覆盖该路径，或让 CLI 从固定提交读取基线回执。[复现命令](../../../23c/entry-20261215/win-eh/commands.md) · [实际守卫](../../../23c/entry-20261215/win-eh/probe-build.py#L47) · [基线读取](../../../23c/entry-20261215/win-eh/probe-cli.py#L57)

`88dce9e4` 相对远端 `0f91e222` 本地领先一笔，按新 SHA 查询尚无 Actions run，待推送后核对。R4 为 `partially_closed`，Windows EH 装载负例继续为 `not_run`。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。[原证据 workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50125499383)

## 23C-REVIEW-13c · 2026-12-18 · b7e8cb39

**C37 已关闭，C36 保持关闭，本轮未发现新增问题。** 当前提交只给 `verify_checkout()` 增加一条路径。复现说明和运行时守卫覆盖 CLI 实际读取的 R8 基线回执。与 `0f91e222` 相比，除复现说明与构建探针外，批次其余 131 个 Git blob 一致，原始回执字节也一致。[结构化复审](review.json)

- **C37 · `closed`。** 当前工作树的基线回执与 `7d77764c` 一致，实际守卫通过。隔离复测中，单改 `core_sha256`、暂存该改动或删除回执，`88dce9e4` 均退出 0，`b7e8cb39` 均退出 1。恢复回执后通过，修改样本仍被拒绝。用修改后的回执触发 CLI 入口，源码检查在创建 CLI 回执前失败。[实际守卫](../../../23c/entry-20261215/win-eh/probe-build.py#L47) · [基线回执读取](../../../23c/entry-20261215/win-eh/probe-cli.py#L57)
- **C36 · `closed`。** 受控复测让四个 configure 子进程退出 1，构建探针退出 1 并保存 `complete=false` 和四项失败。CLI 读取该回执后退出 1，固定基线未启动。归档中含成功候选的状态通过构建完成判定。[构建判定](../../../23c/entry-20261215/win-eh/probe-build.py#L255) · [CLI 回执准入](../../../23c/entry-20261215/win-eh/probe-cli.py#L49)

远端分支指向 `0f91e222`。`88dce9e4`、`b7e8cb39` 本地领先两笔，按 SHA 查询尚无 Actions run。R4 为 `partially_closed`，Windows EH 装载负例为 `not_run`。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。

## 23C-REVIEW-14 · 2026-12-18 · c5b77c8f

**采纳 WSL 库存条目、目录深度和单文件元数据长度的实际 CLI 拒绝证据。R8 维持 `partially_closed`。** 证据由 `c5b77c8f` 导入，候选 core 的源码快照为 `75a65a71`。独立复算 `.cargo/config.toml`、`core/rust`、`stdlib` 的 Git tar 摘要，与回执一致。原清单和样本的摘要匹配，候选清单只在 `link_directories` 前置一个夹具根。原两个固定根及 14 项固定物料逐项一致，Runtime 摘要也已现场复算。构建日志记载 227.618 s、退出 0。共享 target 中留存的 core SHA 与归档一致，且包含候选清单原字节。产品及历史 R8 证据路径的 Git 内容一致。[候选清单](../../../23c/entry-20261215/r8-inventory/candidate-linux.json) · [构建日志](../../../23c/entry-20261215/r8-inventory/wsl-core-build.log)

独立复跑复制了同 SHA 的 core，并临时恢复清单绑定的夹具路径。五次均走实际 Bun CLI `-O0 -sub --obf-seed 1`。归档的 20 份 CLI 和执行输出流亦逐一核对。空夹具基线记录 miss→hit、一次 SUB 变换，以及一致的身份和 EXE SHA。三个根的文件数为 0、2,328、226，后两根逐项匹配既有 WSL 回执。重跑的身份和 EXE SHA 与归档一致，原 `success.json` 的摘要也已重算。[原始回执](../../../23c/entry-20261215/r8-inventory/summary.json)

| 夹具 | 归档耗时 | 归档及独立重跑结果 |
| --- | ---: | --- |
| 20,001 个扁平空文件 | 18.050 s | exit 2，`OBF-007/identity-resource-budget` |
| 17 层目录，根深度为 0 | 18.100 s | exit 2，`OBF-007/identity-directory-depth` |
| 2,147,483,649 B 稀疏文件，`st_blocks=0` | 18.166 s | exit 2，`OBF-007/identity-resource-budget` |

库存先访问夹具根。第 20,001 个目录项在枚举中超出计数，深度判定在进入第 17 层时触发。稀疏文件的长度超过 2 GiB，源码在打开文件前检查元数据。该用例覆盖长度快拒，累计读取达到 2 GiB 的路径仍待实测。三次拒绝均保留旧 EXE 和成功缓存，旧 EXE 继续退出 0、输出 `1\n`，无新增 IR/BC 或 staging 残留。复跑的临时夹具和工作目录均已删除，共享 target 的 core SHA 复核一致。RSS 仅按进程树 VmRSS 求和抽样，25 ms 是轮询休眠，实际每个有效样本约 26.8–26.9 ms。共享页可重复计入，整构建 RSS 硬上限仍待验证。[目录预算](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L234) · [元数据检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L103) · [清理回执](../../../23c/entry-20261215/r8-inventory/cleanup.json)

40 个证据 Git blob 共 920,201 B，最大 421,611 B，文档链接可解析。截至 19:35 UTC，workspace gates `50137345070` 仍在运行。[workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

- **C38 · 低，开放。** 在 `c5b77c8f` 执行文档中的隔离收据复现，`probe.py` 在候选构建前因要求 HEAD 精确等于 `75a65a71` 而退出 1。产生证据的提交中没有该探针。默认 `verify.py` 在证据提交上也因同一 HEAD 要求退出 1。Windows 和 WSL 用 `--skip-git-status` 可以离线读收据。当前文档复现入口缺少在证据提交上保留已确认生产源码的做法。[探针](../../../23c/entry-20261215/r8-inventory/probe.py#L172) · [核验器](../../../23c/entry-20261215/r8-inventory/verify.py#L275) · [复现命令](../../../23c/entry-20261215/r8-inventory/commands.md)
- **C39 · 中，开放。** 在独立副本中，分别改源码 tar 摘要、拒绝用例的 pass 与 core 路径、基线缓存记录 SHA，或同时改两份基线身份中的 Runtime SHA，保留发布摘要。每种改动执行 `verify.py --skip-git-status` 均退出 0 并报告 `status=ok`。核验器没有将这些字段与生产提交、实际 argv、发布身份 SHA 或缓存记录交叉核对。缺口影响自动验据，归档原件和本轮重跑已独立核对。[核验器](../../../23c/entry-20261215/r8-inventory/verify.py#L86) · [结构化复审](review.json)

R8 剩余 64 根和 65,536 次查找的 CLI 耗尽、累计字节读取、精确允许侧、Windows/macOS 对应用例、独立脚本引用与原生输入边界、阻塞 I/O 与整构建 RSS。R2 依赖及缓存闭包、R3 受信本地 TOCTOU 和 rustc 身份、R5 来源许可、签名与具名终审仍为高残余阻断。R4 的 EH、macOS 1B 与完整故障矩阵，以及 R7 的 TAPI/系统 dylib 闭包继续待补。

结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收和发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-14b · 2026-12-18 · 9e4062ad

**C38、C39 仍开放，新增低严重度 C40、C41。** 本提交改动探针与核验器两份脚本，批次其余 38 个 Git blob 与 `c5b77c8f` 一致。Windows 和 WSL 用 `--skip-git-status` 均通过原件核验。本轮复测了入口、归档和反例，实际 CLI 覆盖依据 REVIEW-14 的独立重跑。[结构化复审](review.json)

- **C38 · 低，`remains`。** 精确 HEAD 限制已解除。WSL 本地文件系统的隔离检出在 `9e4062ad` 通过比较，生成与归档摘要相同的 `75a65a71` 源码 tar，并走到 Cargo 调用点。复测在调用前结束。文档使用的 `/mnt/d` 工作树在新 `git diff` 守卫处超时 60 秒。Windows 的干净检出使用 `core.autocrlf=true` 时，候选清单被转换为 CRLF，默认核验在清单 SHA 处退出 1。在临时检出中保留归档的候选清单和运行输出的 LF 后，默认核验退出 0，构建输入和 Git 清洁检查均通过。单独切换 `core.autocrlf` 也改变相同提交重算的源码 tar 摘要。复现说明需要提供可用的工作目录，并明确归档与证据字节的换行规则。[探针守卫](../../../23c/entry-20261215/r8-inventory/probe.py#L169) · [候选清单核验](../../../23c/entry-20261215/r8-inventory/verify.py#L64) · [命令](../../../23c/entry-20261215/r8-inventory/commands.md)
- **C39 · 中，`remains`。** 在独立副本中分别改动源码 tar 摘要、拒绝用例的 pass 或 core 路径、两份身份中的 Runtime 摘要，修正版均退出 1。错误的缓存 artifact 摘要也被拒绝。仅将 `success.json` 摘要替换为另一串 64 位十六进制文本时，核验仍退出 0，报告 `status=ok`。原始摘要可由基线身份、缓存键和 EXE 摘要按产品记录格式重算，已验证与归档一致。[缓存核验](../../../23c/entry-20261215/r8-inventory/verify.py#L179) · [产品成功记录](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L603)
- **C40 · 低，开放。** 隔离检出只改 `sub-iterator.xiao`，探针的源码比较仍退出 0。只改 Cargo 清单会被拒绝。探针从工作树复制该样本，生成的 `head` 仍标为 `75a65a71`。实际输入比较应覆盖该样本。[源码比较](../../../23c/entry-20261215/r8-inventory/probe.py#L169) · [样本复制](../../../23c/entry-20261215/r8-inventory/probe.py#L400)
- **C41 · 低，开放。** 只模拟核验器的生产版本 `git diff --quiet` 超时，其他 Git 调用正常执行，核验仍返回 `status=ok` 和完整 Git 检查通过标记。`run_git()` 的超时返回值在这个调用点未检查。应让超时导致核验退出或明确报告比较未完成。[Git 核验](../../../23c/entry-20261215/r8-inventory/verify.py#L298)

`c5b77c8f` 已在远端，workspace gates `50137345070` 已通过。`9e4062ad` 本地领先一笔，按 SHA 查询尚无 Actions run。R8 仍为 `partially_closed`。库存允许侧、累计读取、根数与查找上限、其他平台和整构建资源边界仍待补证。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断。完整 23B、23C 签收与发布授权均为 `false`。[workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

## 23C-REVIEW-14c · 2026-12-18 · 9e4062ad 工作树

**C39、C40、C41 在本次核对的工作树中关闭，C38 仍开放。本轮未发现独立新问题。** 实际 HEAD 为 `9e4062ad`。本轮复核了该工作树中的 `probe.py`、`verify.py` 和新增的 `.gitattributes`。结构化记录保存了三份文件的 SHA-256。批次其余 38 个 Git blob 与 `c5b77c8f` 一致。[结构化复审](review.json)

- **C38 · 低，`remains`。** WSL 实际 `/mnt/d` 工作树的源码比较在 26.602 s 内退出 0，`75a65a71` 的源码 tar 摘要与归档一致，探针走到 Cargo 调用点。复测在启动 Cargo 前结束。Windows 隔离检出应用本轮规则后，候选清单保持原 SHA，`baseline-miss.run.stdout.log` 仍被 `core.autocrlf=true` 转成 `310d0a`，原始字节为 `310a`，核验退出 1。同一生产提交在 `core.autocrlf=true` 与 `false` 下重算的 tar SHA 也仍不同。已有 LF 原件的工作树通过内容核验。关闭 C38 还需要让原始运行日志和生产归档的字节规则在复现环境中一致。[证据属性](../../../23c/entry-20261215/r8-inventory/.gitattributes) · [原始流核验](../../../23c/entry-20261215/r8-inventory/verify.py#L140)
- **C39 · `closed`。** 按产品格式重算的 `success.json` SHA 与归档一致。只替换为另一串合法十六进制摘要时，新核验退出 1。归档摘要、拒绝用例的 pass 或 core 路径、缓存 artifact 摘要和内嵌 Runtime 摘要的反例也均被拒绝，恢复原件后退出 0。[缓存核验](../../../23c/entry-20261215/r8-inventory/verify.py#L182)
- **C40 · `closed`。** 隔离检出中只改动 `sub-iterator.xiao`，探针和核验器的生产输入比较均退出 1。[探针比较](../../../23c/entry-20261215/r8-inventory/probe.py#L169) · [核验器比较](../../../23c/entry-20261215/r8-inventory/verify.py#L315)
- **C41 · `closed`。** 只模拟核验器的 Git 比较发生 120 秒超时，触发 `git diff timed out`，程序在查询 Git 状态前停止，未输出 `status=ok`。[超时判定](../../../23c/entry-20261215/r8-inventory/verify.py#L320)

远端分支指向 `c5b77c8f`，其 workspace gates `50137345070` 已通过。本地 `9e4062ad` 尚无 Actions run，本轮工作树修正待提交、推送后核对 CI。R8 为 `partially_closed`，结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断。完整 23B、23C 签收及发布授权均为 `false`。[原证据 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

## 23C-REVIEW-14d · 2026-12-18 · 9e4062ad 工作树

**C38、C39 仍开放。C40、C41 复测通过。** 复审时实际 HEAD 为 `9e4062ad`，四份修正在工作树中。结构化记录列出对应的文件 SHA-256。原始收据的 `archive_sha256` 保留 `0864e3a0…`，汇总只新增 LF 摘要和说明。隔离检出核对了 37 份原始证据文件的字节。[结构化复审](review.json) · [归档摘要](../../../23c/entry-20261215/r8-inventory/summary.json#L287)

- **C38 · 低，`remains`。** Windows 启用新属性后，`core.autocrlf=true` 下原始 stdout 保留 `310a`，候选清单的 SHA 与归档一致。Windows 和 WSL 在两种 `core.autocrlf` 设置下均重算出相同的 LF tar SHA `af999301…`。新版收据在 CRLF 固定清单的 Windows 检出及 WSL 共享工作树通过 `--skip-git-status` 核验。WSL 探针的源码比较耗时 27.267 s，归档耗时 19.405 s，候选清单与准备交给 Cargo 的文件逐字节相同。复测在 Cargo 调用前结束并清理临时目录。[证据属性](../../../23c/entry-20261215/r8-inventory/.gitattributes) · [探针](../../../23c/entry-20261215/r8-inventory/probe.py#L277)
- **C38 剩余复现缺口。** 在隔离目录换回 `c5b77c8f` 原始 `summary.json`，新版核验退出 1。回退读取的是原 CRLF SHA，实际重算仍用 LF。保留新版收据并用 `core.autocrlf=false` 检出时，默认核验也退出 1。此时 tar 比较通过，`fixed_manifest_sha256` 比较使用工作树的 LF 字节 `e0ae1dc1…`，原收据记录的是 CRLF 字节 `d7180166…`。两处均影响收据复现，归入 C38。[核验器](../../../23c/entry-20261215/r8-inventory/verify.py#L42)
- **C39 · 中，`remains`。** 重建的 `success.json` SHA 与归档一致。分别替换成功缓存记录摘要或 canonical tar SHA，核验均退出 1。只将 `snapshot.archive_sha256` 改为 64 个零并保留正确的 LF 摘要时，核验退出 0 并报告 `status=ok`。新字段在场时，核验只比较 LF 摘要，仍会接受错误的实际构建归档摘要。归档原值已独立复算一致。此缺口归入 C39。[归档核验](../../../23c/entry-20261215/r8-inventory/verify.py#L48) · [缓存核验](../../../23c/entry-20261215/r8-inventory/verify.py#L189)
- **C40、C41 · `closed`。** 只改 `sub-iterator.xiao`，探针与核验器的实际 `git diff --quiet` 均退出 1。模拟核验器的 120 s 比较超时，触发 `git diff timed out` 并在 Git 状态查询前结束，stdout 为空。[探针比较](../../../23c/entry-20261215/r8-inventory/probe.py#L169) · [核验器比较](../../../23c/entry-20261215/r8-inventory/verify.py#L321)

两份工作树脚本仍是 CRLF。`* -text` 生效后，库存目录的 `git diff --check` 对这些行报告尾随空白。既有 `verify-windows.log` 的 Git blob 相同，本地旧检出仍有一处 CRLF。待中枢提交后在干净检出验证默认入口和 Git 清洁检查。远端分支指向 `c5b77c8f`，workspace gates `50137345070` 已通过。`9e4062ad` 尚无 Actions run，工作树修正待提交、推送后核对 CI。[原证据 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

R8 为 `partially_closed`。库存允许侧、累计读取、根数与查找上限、Windows/macOS 对应实测、阻塞 I/O 和整构建资源边界仍待补。R2、R3、R5 的高风险及 R4、R7 的剩余证据缺口见 REVIEW-14。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收和发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-14e · 2026-12-18 · d996edcc

**C38、C39 仍开放，C40、C41 保持关闭。** 复审对象为已提交的 `d996edcc`。与 `c5b77c8f` 比较，除探针、核验器与摘要字段外，37 份原证据文件的 Git blob 一致。新版回执保留了原 CRLF 归档摘要，Windows 和 WSL 均重算出与回执相同的 LF 摘要 `af999301…` 和 CRLF 摘要 `0864e3a0…`。提交的 `git diff --check` 通过。[结构化复审](review.json) · [归档摘要](../../../23c/entry-20261215/r8-inventory/summary.json#L287)

- **C38 · 低，`remains`。** Windows 两份干净隔离检出分别使用 `core.autocrlf=true` 和 `false`，默认核验均退出 0，Git 清洁检查通过。两份检出均保持 35 份日志及 JSON 的原始字节，运行 stdout 为 `310a`。固定清单的 LF 和 CRLF 表示均通过摘要核对。WSL 共享工作树以 `--skip-git-status` 核验也退出 0。将 `summary.json` 换成 `c5b77c8f` 原始版本后，两个 Windows 检出均退出 1。原收据仅在 `archive_sha256` 记录 CRLF 摘要，回退仍要求该字段等于 LF 摘要。使用新版探针字段形态、仅记录 LF 摘要的合成收据通过。剩余问题是原始收据的兼容路径。[证据属性](../../../23c/entry-20261215/r8-inventory/.gitattributes) · [归档和清单核验](../../../23c/entry-20261215/r8-inventory/verify.py#L42)
- **C39 · 中，`remains`。** 分别改错三项归档摘要、固定清单的两项摘要或 `success.json` 摘要，核验均退出 1。单独删除新版历史收据的 `snapshot.archive_sha256_original_crlf`，保留两个 LF 摘要和说明，核验退出 0 并报告 `status=ok`。当前判断允许历史收据走新 LF 收据的可选字段路径，因而无法识别历史构建归档摘要的缺失。此复现归入 C39，原始归档摘要已独立核对。[归档核验](../../../23c/entry-20261215/r8-inventory/verify.py#L56) · [缓存核验](../../../23c/entry-20261215/r8-inventory/verify.py#L201)
- **C40、C41 · `closed`。** 只改 `sub-iterator.xiao`，探针与核验器的生产输入比较均退出 1。模拟 120 s 的核验比较超时，程序在 Git 状态查询前触发 `git diff timed out`，stdout 为空。[探针比较](../../../23c/entry-20261215/r8-inventory/probe.py#L169) · [核验器比较](../../../23c/entry-20261215/r8-inventory/verify.py#L333)

本轮复测覆盖收据和源码守卫，实际 CLI 覆盖沿用 REVIEW-14。远端分支指向 `c5b77c8f`，其 workspace gates 已通过。`9e4062ad` 与 `d996edcc` 尚无 Actions run，待推送后核对。[原证据 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

R8 仍为 `partially_closed`，库存允许侧、累计读取、根数与查找上限、Windows/macOS 对应实测、阻塞 I/O 和整构建资源边界待补。R2、R3、R5 的高风险与 R4、R7 的证据缺口继续开放。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-14f · 2026-12-18 · 8d7aa2b2

**C38 关闭，C39 仍开放，C40、C41 保持关闭。** 本轮复核提交 `8d7aa2b2`，`summary.json` 与 `d996edcc` 的 Git blob 一致，37 份原证据文件与 `c5b77c8f` 一致。两份脚本入库为 LF，提交差异检查通过。[结构化复审](review.json)

- **C38 · `closed`。** Windows 两份干净检出使用 `core.autocrlf=true` 和 `false`，默认核验均退出 0。将收据换成 `c5b77c8f` 的原始 `summary.json` 后，两份临时检出的内容核验也均退出 0。WSL 原生文件系统的默认核验通过，探针重算的 LF 和 CRLF 归档摘要分别为 `af999301…` 与 `0864e3a0…`。候选清单与准备交给 Cargo 的 LF 字节一致，复测在启动 Cargo 前结束并清理临时目录。挂载盘首次比较在关闭 Git 可选锁时超时，默认环境下单独重测同一比较耗时 26.592 s 并退出 0。[探针](../../../23c/entry-20261215/r8-inventory/probe.py#L277) · [新旧收据核验](../../../23c/entry-20261215/r8-inventory/verify.py#L42)
- **C39 · 中，`remains`。** 新格式中单独删掉 CRLF 或 LF 摘要、改错任一归档摘要或成功缓存记录摘要均会被拒绝。旧分支仍接受相互冲突的字段。在 `c5b77c8f` 原始收据的临时副本中，只加入值为 64 个零的 `snapshot.archive_sha256_original_crlf`，保留正确的 `archive_sha256`，核验退出 0 并报告 `status=ok`。新版收据去掉 canonical 字段、把正确 CRLF 值移回主字段并写错 original 字段，也会通过。旧格式分支可限定只接受旧字段组合，含新版摘要字段时验证完整组合。此缺口归入 C39。两份原件的归档摘要已复算一致。[归档核验](../../../23c/entry-20261215/r8-inventory/verify.py#L56) · [缓存核验](../../../23c/entry-20261215/r8-inventory/verify.py#L204)

本轮实测覆盖收据和探针到 Cargo 调用点，实际 CLI 的资源拒绝与保旧证据沿用 REVIEW-14。`c5b77c8f` 已通过 workspace gates，`9e4062ad`、`d996edcc` 和 `8d7aa2b2` 待推送，按 SHA 查询均无 Actions run。[原证据 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

R8 仍为 `partially_closed`，库存允许侧、累计读取、根数与查找上限、Windows/macOS 对应实跑及整构建资源边界待补。R2、R3、R5 的高风险与 R4、R7 的证据缺口继续开放。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-14g · 2026-12-18 · 8d7aa2b2 工作树

**C39 在本轮复核范围内关闭。本次复核未发现新问题。** 实际 HEAD 为 `8d7aa2b2`，修正位于工作树的 `verify.py`。C39 关闭范围限本轮实测的工作树，`8d7aa2b2` 的提交内容仍有上一轮缺口。结构化记录保存了核验器原字节及 LF 摘要。 37 份原证据文件的 Git blob 与 `c5b77c8f` 一致。[结构化复审](review.json)

- 旧格式要求 `snapshot` 恰有 `head`、`scope`、`archive_sha256`，并重算 CRLF 摘要。上轮两种混合格式反例均退出 1。单独加入正确的新版 CRLF 字段、说明或未知字段，同样被拒绝。新版三项归档摘要逐项删除或改错均退出 1，替换 `success.json` 摘要也失败。所有负例均未输出 `status=ok`。[归档核验](../../../23c/entry-20261215/r8-inventory/verify.py#L57) · [缓存核验](../../../23c/entry-20261215/r8-inventory/verify.py#L206)
- Windows 两份隔离检出使用 `core.autocrlf=true` 和 `false`，`c5b77c8f` 原始收据与新版收据的内容核验均退出 0，35 份日志及 JSON 的原始字节逐一匹配。C38、C40、C41 保持关闭。本轮用 `--skip-git-status` 核验临时覆盖的文件。默认入口的干净检出结果见 REVIEW-14f。

`c5b77c8f` 的 workspace gates 已通过。`9e4062ad`、`d996edcc`、`8d7aa2b2` 待推送后检查 CI，工作树修正待中枢提交。[原证据 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50137345070)

R8 仍为 `partially_closed`，其余阻断沿用 REVIEW-14f，含 R2、R3、R5 的高风险。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-15 · 2026-12-20 · c9aa38fd

**采纳为 23C 受限证据。** `c9aa38fd` 在 `c5f339ee` 上仅新增 `r8-admit/` 的 64 个文件，共 4,120,174 B，最大 364,741 B。重算生产快照 tar 摘要，确认两个候选清单只改 `link_directories`，并交叉核对构建日志、候选 core 摘要和 CLI 身份。候选二进制已经清理，本轮复核使用归档原件、系统调用见证和 WSL 实盘库存。`c5f339ee` 的旧核验器与 REVIEW-14g 实测的 LF 摘要一致，混合字段对照仍退出 1，C39 在已提交版本关闭。[批次回执](../../../23c/entry-20261215/r8-admit/summary.json) · [旧核验器](../../../23c/entry-20261215/r8-inventory/verify.py#L57)

十次 WSL `-O0 -sub --obf-seed 1` 构建有六次成功、四次拒绝。64 根基线 miss→hit，身份和 EXE 摘要一致。成功回执的身份与规范 JSON、`success.json` 和缓存 artifact 摘要互相匹配。四次拒绝的前后 EXE、身份和缓存摘要一致，旧 EXE 仍退出 0 并输出 `310a`，无新增 IR、BC 或 staging。运行输出来自每条 `run` 记录，十份构建 stderr 原件均为空。本轮复核未重建候选 core 或重跑 CLI 矩阵。[CLI 回执](../../../23c/entry-20261215/r8-admit/summary.json)

- **库存条目和根数。** `entries-20000` 以 2,853 个固定节点加 17,147 个空文件达到上限，`depth-16` 从深度 0 的根成功遍历到第 16 层。`roots-65` 返回 `OBF-007/identity-resource-budget`，17 行过滤后见证没有 `fixture-00` 访问记录，与根数检查先于遍历的源码一致。[库存限额代码](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L13)
- **实际读取。** `bytes-over` 的 32,768 次 64 KiB 成功读共返回 2,147,483,648 B，随后一字节 EOF 探测返回 0。之后 `z-over.bin` 的元数据长度为 1 B，未见打开或读取。`bytes-exact` 的两轮身份评估各读稀疏文件 365,254,272 B，各加固定根 1,782,229,376 B 达到 2 GiB。每轮稀疏文件有 5,575 次 read，含 EOF 探测。系统调用直接见证稀疏文件读数，固定根总量由实盘遍历复算。[读取限额代码](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L97) · [读取核验](../../../23c/entry-20261215/r8-admit/verify.py#L243)
- **查找上限。** 每轮 `98 + 511 × 128 + 30 = 65,536`，98 来自固定解析路径和源码计费。按合成路径重放见证，折叠连续重复的成功元数据记录后，成功两轮 130,879 条，超限一轮 65,440 条。`lookups-over` 的额外缺失引用在首个查找 syscall 前返回 OBF-007。513 个缺失引用的对照在首个名称探测 128 次后报 OBF-003，总见证 130 条。[查找计费](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L65) · [顺序核验](../../../23c/entry-20261215/r8-admit/verify.py#L276)

WSL 实盘匹配 2,554 个文件、298 个目录和 1 个跳过别名，共 2,853 节点、1,782,229,376 B。与旧身份相比，仅 `libarchive.so.13` 和 `libarchive.so.13.8.5` 两项摘要从 `959dcce4…` 变为 `f02755f2…`，均指向同一 899,224 B 文件。其余 2,552 项摘要相同，14 个固定物料及 Runtime 摘要也匹配。现场确认临时工作根、收据和 strace 解包目录均已清理，共享 target 留在仓库外。[库存清单](../../../23c/entry-20261215/r8-admit/fixed-inventory.json) · [清理回执](../../../23c/entry-20261215/r8-admit/cleanup.json)

Windows、WSL 默认核验均退出 0，归档核验日志逐字节一致。48 项摘要均匹配。普通 Python 拒绝临时副本中改错的归档、阶段、身份、EXE、缓存、CLI stdout、read 大小和查找顺序。改动并重新登记旧身份摘要仍被 Git 原件对照拒绝，改动旧运行 stdout 也被旧核验器拒绝。以下缺口影响核验、复跑或说明，原件可按本轮独立核对结果采纳。[核验器](../../../23c/entry-20261215/r8-admit/verify.py)

- **C42 · 中。** 临时收据的归档 SHA 和拒绝阶段均写错时，普通 Python 退出 1，`python -O` 仍退出 0 并报告 `status=ok`。优化一并移除了检查与 `assert __debug__`。需在入口明确拒绝优化模式。[核验入口](../../../23c/entry-20261215/r8-admit/verify.py#L460)
- **C43 · 中。** 在 WSL 将清单一个解析路径替换为不存在的位置并重算清单摘要，核验仍报 `ok`。缺失或尺寸不符会跳过两根实文件摘要的比较。Windows 临时副本换成同数量的虚构目录名也通过。实盘核验需重新枚举文件、目录和别名，并明确报告离线与实盘结果。[固定根核验](../../../23c/entry-20261215/r8-admit/verify.py#L108)
- **C44 · 中。** 删掉 `bytes-over.trace-01.log.gz` 的索引条目、保留文件，核验仍成功并只报告 47 个哈希。改成非空 CLI stderr 并更新摘要也通过。需让索引覆盖实际读取的见证，并核对 stderr 内容。[摘要索引](../../../23c/entry-20261215/r8-admit/verify.py#L373)
- **C45 · 低。** 单改记录的 Runtime 覆盖路径或 `roots-65` 的首个 `-P` 过滤路径，核验均报告 `ok`。已核对归档原件的 Runtime 身份及两个过滤参数。[命令核验](../../../23c/entry-20261215/r8-admit/verify.py#L227)
- **C46 · 低。** 证据提交的探针输入比较退出 0，探针会记录实际 `checkout_head`。核验器拒绝填入 `c9aa38fd` 的收据。复现命令需要可用的检出方式，或核验器需要验证后续检出的输入等价性。[探针版本](../../../23c/entry-20261215/r8-admit/probe.py#L445) · [核验版本](../../../23c/entry-20261215/r8-admit/verify.py#L365)
- **C47 · 低。** 证据 README 应将 2,526 处更正为 2,552，稀疏文件名更正为 `a-sparse.bin`，运行流说明改为 summary 中的内联字节记录。[证据 README](../../../23c/entry-20261215/r8-admit/README.md) · [运行记录](../../../23c/entry-20261215/r8-admit/probe.py#L329)

workspace gates `50509991634` 已通过，提交差异检查干净。以 25 ms 休眠采集树和 core VmRSS，耗时除以有效样本数为约 27.11–27.23 ms。样本可能漏掉峰值，树的 VmRSS 总和可重复计入共享页。实际 CLI 覆盖限 WSL 的 SUB。FLA、Windows/macOS 真机库存和查找、独立脚本引用及原生输入限额、阻塞 I/O 抢占与整构建硬 RSS 和时限仍待验证。[CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50509991634)

R8 保持 `partially_closed`。R2/R3/R5 的依赖与缓存闭包、受信本地执行身份和来源许可签名仍为高风险阻断，R4 的 EH、macOS 1B 和矩阵、R7 的 TAPI/系统 dylib 闭包继续待证。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 仍阻断，完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-15b · 2026-12-20 · 9469204e

**C42–C45、C47 关闭，C46 部分关闭，新增中等严重度 C48。** `9469204e` 的证据目录更新四份脚本与说明，新增六份回归脚本及日志。其余 60 份原件逐字节一致，包括 48 项带摘要的收据文件和 16 个 trace 分片。目录现有 70 个文件，共 4,153,809 B，最大 364,741 B。三份 Python 脚本的 LF 与语法检查通过。WSL 原工作根、临时收据和 strace 解包路径均已清理，共享构建 target 位于仓库外。[原始回执](../../../23c/entry-20261215/r8-admit/summary.json)

Windows 和 WSL 独立重跑 `verify.py` 均退出 0。Windows 报告 `offline=ok`、`live=not_run`。WSL 报告 `live=ok`，复算 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点和 1,782,229,376 B。两平台各跑完 14 项回归，含 12 项拒绝和两项通过对照。WSL 也执行了 `9469204e` 检出的探针输入检查。实际 CLI 证据来自 REVIEW-15 的原始运行。[Windows 核验](../../../23c/entry-20261215/r8-admit/verify-fix-windows.log) · [WSL 核验](../../../23c/entry-20261215/r8-admit/verify-fix-wsl.log) · [回归脚本](../../../23c/entry-20261215/r8-admit/verify-regressions.py)

- **C42、C43 · 关闭。** 普通 Python 拒绝改坏的归档和阶段，`-O` 与 `-OO` 拒绝执行。重新登记摘要后的固定路径替换和同数量虚构目录均未通过。独立模拟实盘缺根和新增目录也失败。[实盘核验](../../../23c/entry-20261215/r8-admit/verify.py#L176) · [入口](../../../23c/entry-20261215/r8-admit/verify.py#L604)
- **C44、C45 · 关闭。** 索引漏项、非空 stderr、归档或内联 stdout 不符、Runtime 覆盖及 `-P` 参数篡改均被拒绝。C48 记录查找见证内容的另一处缺口。[命令核验](../../../23c/entry-20261215/r8-admit/verify.py#L423) · [索引和日志核验](../../../23c/entry-20261215/r8-admit/verify.py#L470)
- **C46 · 低，部分关闭。** 新核验器接受等价输入的 `c9aa38fd`，拒绝 `2e620d96` 的生产输入变化。复现说明仍把 `c9aa38fd` 列为直接复跑入口。该提交的干净检出用自带核验器能验原始收据，但会拒绝记有 `checkout_head=c9aa38fd` 的复跑对照。`9469204e` 的核验器接受同一对照。复现入口需指向含修复脚本的检出点，或说明如何提供新版脚本。[复现命令](../../../23c/entry-20261215/r8-admit/commands.md) · [输入检查](../../../23c/entry-20261215/r8-admit/probe.py#L63)
- **C47 · 关闭。** 证据说明现采用 2,552 项、`a-sparse.bin` 和 `run` 内联字节，与原件一致。[证据说明](../../../23c/entry-20261215/r8-admit/README.md)
- **C48 · 中，开放。** 在临时收据中，把 `lookups-over` 的一条 `statx` 见证改为 `openat`，保留同一路径和 `ENOENT`，重算分片摘要后核验仍退出 0。该用例仅跟踪 `execve`、`statx`、`newfstatat`。查找核验按路径和结果计数，应先检查系统调用种类与路径参数。现有原始见证已在 REVIEW-15 独立复算，仍可采纳为受限证据。[查找核验](../../../23c/entry-20261215/r8-admit/verify.py#L367) · [命令检查](../../../23c/entry-20261215/r8-admit/verify.py#L459)

workspace gates `50523929444` 仍在运行，结论待回填。R8 仍为 `partially_closed`，本批实际 CLI 覆盖限 WSL SUB。R2、R3、R5 的高风险阻断及 R4、R7 的证据缺口仍在。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50523929444) · [结构化复审](review.json)

## 23C-REVIEW-15c · 2026-12-20 · b85fcf08

**C46、C48 关闭。新增 C49（中）和 C50（低）。** 本轮复核 `b85fcf08`，原始 `c9aa38fd` 的 60 份收据和日志逐字节一致，重算的 48 项摘要均匹配，其中有 16 个 trace 分片。目录共 75 个文件、4,172,785 B，最大文件 364,741 B。三份 Python 脚本及新增核验日志使用 LF，两平台语法检查和提交差异检查通过。已确认旧候选工作根、收据、strace 解包目录和本轮临时目录已清理。共享 Cargo target 位于仓库外。[原始收据](../../../23c/entry-20261215/r8-admit/summary.json)

Windows 与 WSL 的 `verify.py` 均退出 0 并输出 `status=ok`，Windows 明确标记实盘 `not_run`。WSL 实盘匹配 2,554 个文件、298 个目录、1 个跳过别名、2,853 节点与 1,782,229,376 B。两平台各完成 15 项回归，包括 13 项拒绝和两项通过对照。本轮执行收据核验，CLI 矩阵沿用 REVIEW-15 原件。[Windows 核验](../../../23c/entry-20261215/r8-admit/verify-fixb-windows.log) · [WSL 核验](../../../23c/entry-20261215/r8-admit/verify-fixb-wsl.log) · [回归脚本](../../../23c/entry-20261215/r8-admit/verify-regressions.py)

- **C46 · 关闭。** 复现说明要求使用含 FIX-15b 的检出，并说明 `c9aa38fd` 的旧核验器会拒绝从其检出产生的收据。WSL 隔离执行 `9469204e` 的探针输入检查通过，`b85fcf08` 的实际检出也通过。两平台接受生产输入等价的 `checkout_head=c9aa38fd`，拒绝 `2e620d96`。[复现命令](../../../23c/entry-20261215/r8-admit/commands.md)
- **C48 · 关闭。** 原 `statx→openat` 反例在两平台均退出 1，诊断为 `unexpected lookup syscall openat`。Windows 额外对照也拒绝了错误 core、首行移位、错误 cwd、非预期库路径、`EACCES` 和相邻不同路径探测互换。[查找核验](../../../23c/entry-20261215/r8-admit/verify.py#L329)
- **C49 · 中，开放。** 临时收据把 `lookups-over.trace-00.log.gz` 第 135 行的首个末根命中从普通 8 B 文件改为 4,096 B 目录，保留返回值 0 并重算摘要，核验仍报 `status=ok`。成功元数据改成 `{}` 也通过。产品解析用 `path.is_file()` 判定候选，核验应在计入命中前验证元数据的类型和夹具尺寸。原件的该条命中是普通 8 B 文件。[元数据核验](../../../23c/entry-20261215/r8-admit/verify.py#L337) · [产品查找](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L200)
- **C50 · 低，开放。** 临时收据只将 `lookups-over` 第 8 行的查找时间改为 `1.000000` 并重算摘要。该值早于同一见证的候选 `execve` 时间 `1797696429.090091`，核验仍通过。三份原始查找见证的时间戳均未出现倒序。自动核验还需检查查找与候选启动的时间关系。[时间戳匹配](../../../23c/entry-20261215/r8-admit/verify.py#L329)

上轮 workspace gates `50523929444` 已通过，本轮 `50527080565` 仍在运行，结论待回填。C49/C50 影响对可变 trace 的自动核验，原始 WSL SUB 收据继续作为 23C 受限证据。R8 为 `partially_closed`，R2/R3/R5 的高风险阻断及 R4/R7 的证据缺口继续开放。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50527080565) · [结构化复审](review.json)

## 23C-REVIEW-15d · 2026-12-20 · 73e921fb

**C50 关闭，C49 部分关闭。新增 C51（中）。** 与 `c9aa38fd` 对比，60 份原始文件逐字节一致，48 项收据摘要及 16 个 trace 分片均匹配。当前目录共 80 个文件、4,194,952 B，最大文件 364,741 B。三份脚本及五份新增验证日志保持 LF，两平台语法检查和提交差异检查通过。旧工作根、收据和 strace 解包路径已清理，共享 Cargo target 位于仓库外。[原始收据](../../../23c/entry-20261215/r8-admit/summary.json)

Windows 和 WSL 默认核验均退出 0，各完成 19 项回归，包括 17 项拒绝和两项通过对照。Windows 实盘检查为 `not_run`，WSL 实盘为 `ok`，确认 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点与 1,782,229,376 B。WSL 的回归还通过了 `73e921fb` 检出的输入检查。CLI 矩阵沿用 REVIEW-15 的原始 WSL SUB 回执。[Windows 核验](../../../23c/entry-20261215/r8-admit/verify-fixc-windows.log) · [WSL 核验](../../../23c/entry-20261215/r8-admit/verify-fixc-wsl.log) · [回归脚本](../../../23c/entry-20261215/r8-admit/verify-regressions.py)

- **C49 · 部分关闭。** 两平台均拒绝目录与空元数据。独立对照拒绝错误或缺失尺寸、重复类型。合成 `newfstatat` 的普通 8 B 文件通过，改成目录或 9 B 后退出 1。`statx` 的返回字段是否有效仍待 C51 收尾。[元数据核验](../../../23c/entry-20261215/r8-admit/verify.py#L330)
- **C50 · 关闭。** 两平台拒绝早于候选 `execve` 的时间和相邻行倒序。在 `lookups-65536` 的分片交界处，将下一分片首行时间改为比上一行早 1 微秒，仍晚于 `execve`，核验在全局第 20,001 行拒绝。边界时间相等的对照通过，符合单调非降要求。[时间核验](../../../23c/entry-20261215/r8-admit/verify.py#L342)
- **C51 · 中，开放。** 在临时副本替换 `lookups-over` 第 135 行命中的返回 `stx_mask` 为 `STATX_INO`，或删除该字段。保留 `S_IFREG`、`stx_size=8` 并重算分片摘要，两例仍退出 0。`statx` 的返回掩码决定字段是否有效，核验需要确认 `STATX_TYPE` 和 `STATX_SIZE`。原始见证返回 `STATX_ALL|STATX_MNT_ID`，该条原始证据仍成立。[元数据核验](../../../23c/entry-20261215/r8-admit/verify.py#L330) · [Linux statx 手册](https://man7.org/linux/man-pages/man2/statx.2.html)

复现命令与本轮核验路径一致。本地文档、布局和差异检查通过。workspace gates `50527080565` 已取消，`50529131503` 仍在运行，结论待回填。[上一轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50527080565) · [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50529131503)

原始 WSL SUB 回执继续作为 23C 受限证据。R8 为 `partially_closed`，Windows/macOS CLI、整构建硬资源边界以及 R2/R3/R5、R4/R7 的既有阻断继续开放。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[结构化复审](review.json)

## 23C-REVIEW-15e · 2026-12-20 · 522375a1

**C49、C51 关闭。新增 C52（中）。** 与 `c9aa38fd` 对比，60 份原始文件逐字节一致。48 项摘要与 16 个 trace 分片均匹配。目录共 85 个文件、4,217,667 B，最大文件 364,741 B。三份 Python 脚本和五份新增日志为 LF，两平台语法及提交差异检查通过。旧候选工作根、临时收据、strace 解包目录与本轮复测临时目录已清理，共享 Cargo target 位于仓库外。[原始收据](../../../23c/entry-20261215/r8-admit/summary.json)

Windows、WSL 默认核验均为 `status=ok`，各完成 21 项回归，含 19 项拒绝和两项通过对照。Windows 实盘标记为 `not_run`，WSL 实盘核对通过，匹配 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点和 1,782,229,376 B。WSL 的探针输入检查接受 `522375a1` 检出。十条实际 CLI 回执沿用 REVIEW-15。本轮复现命令、21 项日志和查找掩码说明与实测一致。[Windows 核验](../../../23c/entry-20261215/r8-admit/verify-fixd-windows.log) · [WSL 核验](../../../23c/entry-20261215/r8-admit/verify-fixd-wsl.log) · [复现命令](../../../23c/entry-20261215/r8-admit/commands.md)

- **C49、C51 · 关闭。** 查找命中的 `statx` 现在要求单个返回 `stx_mask` 同时声明 `STATX_TYPE` 和 `STATX_SIZE`。仅有 inode 或缺失掩码的原反例在两平台均退出 1。临时收据的重复掩码、仅声明尺寸和畸形十六进制均被拒绝。符号类型位与数值尺寸位组合通过。`newfstatat` 的普通 8 B 对照通过，错误类型或尺寸被拒绝。[查找元数据核验](../../../23c/entry-20261215/r8-admit/verify.py#L355)
- **C52 · 中，开放。** `bytes-over` 的 1 B 尾文件见证走单独的读取核验。临时副本只改 `bytes-over.trace-01.log.gz` 第 12,804 行成功 `statx` 的返回掩码为 `STATX_INO`，或删掉该字段，保留 `stx_size=1` 并重算分片摘要，两例仍退出 0。将尺寸改为 2 B 的对照退出 1。尾文件核验在使用该尺寸前应确认调用成功及返回掩码含 `STATX_SIZE`。原始见证返回 `STATX_ALL|STATX_MNT_ID`，保留该条证据的有效性。[尾文件核验](../../../23c/entry-20261215/r8-admit/verify.py#L343) · [Linux statx 手册](https://man7.org/linux/man-pages/man2/statx.2.html)

workspace gates `50529131503` 已通过，`50532429144` 仍在运行，结论待回填。原始 WSL SUB 回执继续作为 23C 受限证据。R8 保持 `partially_closed`，Windows/macOS CLI、整构建硬资源边界及 R2/R3/R5、R4/R7 的既有缺口仍待补。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[上一轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50529131503) · [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50532429144) · [结构化复审](review.json)

## 23C-REVIEW-15f · 2026-12-20 · 41475556

**C52 关闭。** 用于计入字节见证的 `statx` 必须返回 0、提供单个声明 `STATX_SIZE` 有效的返回掩码，并给出预期尺寸。两平台均拒绝仅含 `STATX_INO` 或缺失掩码的原反例，也拒绝本轮新增的另外四个反例。独立对照接受数值 SIZE 位及成功的 1 B `newfstatat`，拒绝重复或畸形掩码、错误尺寸与仅有非跟随查询的尾文件见证。[字节见证核验](../../../23c/entry-20261215/r8-admit/verify.py#L321)

Windows 与 WSL 的 `verify.py` 均退出 0，核验 10 条归档 CLI 回执。`verify-regressions.py` 在每个平台都完成 27 项，25 项按预期拒绝、2 项通过。Windows 实盘为 `not_run`。WSL 实盘确认 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点和 1,782,229,376 B，探针输入检查接受 `41475556`。[Windows 回归归档](../../../23c/entry-20261215/r8-admit/verify-fixe-regressions-windows.log) · [WSL 回归归档](../../../23c/entry-20261215/r8-admit/verify-fixe-regressions-wsl.log)

**C53 · 低，开放。** 比较尾文件跟随查询和 EOF 读取时，核验器使用 EOF 的开始时间，且未核对两行的记录顺序。只把临时副本的尾查询时间提前到 EOF 调用进行期间，两平台整体验证仍退出 0。父提交 `522375a1` 的读取核验也接受该对照。原始 trace 中尾查询发生在 EOF 返回之后，原始见证成立。[时序判断](../../../23c/entry-20261215/r8-admit/verify.py#L351)

60 份原始文件与 `c9aa38fd` 及当前检出逐字节一致，独立复算 48 项 SHA-256（含 16 个 trace 分片）均匹配。目录共 90 个文件、4,247,057 B，最大文件 364,741 B，最大 trace 分片 166,406 B，单文件均小于 1 MiB。三份 Python 脚本、两份说明和五份新增日志均为 LF，两平台语法检查通过。README 与复跑命令的参数、27 项结果和掩码说明一致。本地文档、使用文档、布局和 Git 差异检查均通过。[原始收据](../../../23c/entry-20261215/r8-admit/summary.json) · [复现命令](../../../23c/entry-20261215/r8-admit/commands.md)

Workspace gates `50534801552` 待回填。原始 WSL SUB 回执继续作为 23C 受限证据，R8 为 `partially_closed`。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50534801552) · [结构化复审](review.json)

## 23C-REVIEW-15g · 2026-12-20 · 3cb1d924

**C53 关闭。** 核验器用 `Decimal` 将 `strace -ttt` 的开始时间与 `-T` 耗时相加，并要求尾文件元数据行排在 EOF 行之后，查询开始时间严格晚于 EOF 完成。原始 `bytes-over` 见证的 EOF 开始为 `1797695992.687432`，耗时 `0.000148 s`，完成于 `1797695992.687580`。跟随查询开始于 `1797695992.693976`，晚 6,396 微秒。两平台均拒绝查询处于 EOF 开始、进行中、完成时和行序倒置的四个回归对照，也拒绝 15f 原反例 `1797695992.687433`。将跟随查询单独改为 `1797695992.687581` 通过 EOF 边界检查。延长 EOF 耗时的拒绝对照及拆分 EOF 重组的通过对照均符合预期。[时序核验](../../../23c/entry-20261215/r8-admit/verify.py#L360)

**C54 · 低，开放。** `check_reads` 按行核对读取长度序列，未比较前次读取完成时间与后次开始时间。临时收据仅将 `bytes-over.trace-01.log.gz` 第 12,796 行最后一次 64 KiB 读取的 `-T` 耗时从 `0.000148` 改为 `0.007000`，并重算该分片摘要。按改后的记录，此次读取到 `1797695992.693977` 才完成，晚于同一文件描述符的 EOF 读取开始及尾文件跟随查询。Windows、WSL 的完整核验仍退出 0，父提交 `41475556` 的 `check_reads` 也接受该对照。产品的同步读取循环要求先读完这一块再探测 EOF。原始两组字节见证均无相邻稀疏读取重叠，受限采纳继续有效。[读取核验](../../../23c/entry-20261215/r8-admit/verify.py#L374) · [产品读取循环](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L125)

Windows 与 WSL 独立运行 `verify.py` 均退出 0，核验 10 条归档 CLI 回执。两平台各完成 31 项回归，含 29 项按预期拒绝和两项通过，结果与归档日志一致。Windows 实盘为 `not_run`。WSL 实盘确认 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点及 1,782,229,376 B，另用文档所列宿主 Git 检查接受 `3cb1d924` 检出。CLI 矩阵沿用 REVIEW-15 原始 WSL SUB 回执。[复现命令](../../../23c/entry-20261215/r8-admit/commands.md) · [Windows 回归归档](../../../23c/entry-20261215/r8-admit/verify-fixf-regressions-windows.log) · [WSL 回归归档](../../../23c/entry-20261215/r8-admit/verify-fixf-regressions-wsl.log)

60 份原始证据与 `c9aa38fd` 逐字节一致，48 项 SHA-256 均匹配，其中包含 16 个 trace 分片。目录共 95 个文件、4,278,621 B，最大文件 364,741 B，最大 trace 分片 166,406 B，单文件均小于 1 MiB。三份 Python 脚本、两份说明和五份新增日志均为 LF。README 与复现命令的 C53 条件及 31 项结果一致。两平台语法检查和本地文档、使用文档、布局及 Git 差异检查均通过。旧工作根、临时收据、strace 解包目录与本轮临时副本均已清理，共享 Cargo target 位于仓库外。[原始收据](../../../23c/entry-20261215/r8-admit/summary.json) · [清理回执](../../../23c/entry-20261215/r8-admit/cleanup.json)

Workspace gates `50538018010` 待回填。R8 保持 `partially_closed`，结论仍为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断。完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50538018010) · [结构化复审](review.json)

## 23C-REVIEW-15h · 2026-12-20 · 7ef01ae5

**C54 关闭，未发现新问题。** 核验器按顺序拼接 trace 分片，用 `Decimal` 将稀疏读取的开始时间与耗时相加。下一次读取须在前一次完成时或之后开始。尾文件查询仍须严格晚于 EOF 完成。REVIEW-15g 原反例和 `bytes-exact` 跨轮重叠反例在两平台均退出 1，EOF 恰好衔接的对照退出 0。独立检查覆盖 `bytes-over` 跨分片读取、`bytes-exact` 短块到 EOF，恰好衔接时通过，重叠 1 微秒时被拒绝。两组原始 trace 均无相邻读取重叠。[时序核验](../../../23c/entry-20261215/r8-admit/verify.py#L371)

Windows 与 WSL 的 `verify.py` 均退出 0，核验 10 条归档 CLI 回执。两平台的 `verify-regressions.py` 均退出 0，各完成 34 项，含 31 项按预期拒绝与 3 项通过。Windows 实盘标记为 `not_run`。WSL 实盘核对 2,554 个文件、298 个目录、1 个跳过别名、2,853 个节点和 1,782,229,376 B，并用文档所列宿主 Git 确认检出 `7ef01ae5`。归档 WSL 回归日志记录生成时的检出 `3cb1d924`，各用例退出值和诊断与本轮一致。README 的时序条件、命令参数和结果与复核相符。[复现命令](../../../23c/entry-20261215/r8-admit/commands.md) · [Windows 回归归档](../../../23c/entry-20261215/r8-admit/verify-fixg-regressions-windows.log) · [WSL 回归归档](../../../23c/entry-20261215/r8-admit/verify-fixg-regressions-wsl.log)

60 份原始证据与 `c9aa38fd` 逐字节一致，独立复算 48 项 SHA-256 均匹配，含 16 个 trace 分片。目录共 100 个文件、4,314,034 B，最大文件 364,741 B，最大 trace 分片 166,406 B，单文件均小于 1 MiB。三份 Python 脚本、两份说明和五份新增日志均为 LF，review 两文件保留工作树 CRLF。两平台语法检查、本地文档门禁及 Git 差异检查通过。[原始收据](../../../23c/entry-20261215/r8-admit/summary.json)

Workspace gates `50540810035` 待回填。原始 WSL SUB 回执继续作为 23C 受限证据，R8 为 `partially_closed`，结论为 `restricted_23c_continuation_23d_documentation_only`。23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50540810035) · [结构化复审](review.json)

## 23C-REVIEW-16 · 2026-12-20 · d9ef20cb

**采纳为 23C 受限证据。** `d9ef20cb` 在 `23fb94a5` 上仅新增 `r8-win-inventory/` 的 61 个文件，共 1,032,549 B，最大为 `summary.json` 的 164,573 B。提交对象和工作树逐字节一致，文本为 UTF-8/LF，41 项索引摘要全部匹配。提交范围覆盖新增证据目录，旧证据、产品、仓库清单和限额均与父提交一致。原件链接可解析，`build-command.txt` 已跟踪，对应 `.cmd` 命中忽略规则。 [本轮原件](../../../23c/entry-20261215/r8-win-inventory/README.md)

独立从 `23fb94a5` 重算 canonical-LF tar 和 CRLF 对照摘要，归档的 894 个文件与回执数量相符。以 HEAD blob 重建单行插入，逐字节匹配候选清单，四个固定根原顺序和其余字段均保持。构建命令全文、原始 Cargo 日志的源 HEAD/工具链/隔离 target 和成功退出、三份规范身份里的候选 core SHA-256 `790596ea…733f` 互相匹配。原候选与运行产物已清理，本轮用归档复核六次实际 CLI，并独立重跑收据核验和稀疏锁见证。 [候选清单](../../../23c/entry-20261215/r8-win-inventory/candidate-windows.json) · [构建命令](../../../23c/entry-20261215/r8-win-inventory/build-command.txt) · [构建日志](../../../23c/entry-20261215/r8-win-inventory/windows-core-build.log)

Windows x64 `-O0 -sub --obf-seed 1` 的基线先 miss 后 hit，身份和 EXE SHA-256 一致。20,001 个空文件与 2,147,483,649 B 稀疏文件均返回 exit 2 / `X11-CLI-OBF-007` / `identity-resource-budget`，17 层返回 exit 2 / `X11-CLI-OBF-007` / `identity-directory-depth`。允许侧以 19,316 个空文件、16 个目录和 668 个固定节点达到 **20,000 节点、深度 16** 并成功发布。独立 Windows 对照重现稀疏文件分配 0 B、整段锁及另一句柄读取 0 B / WinError 33。原 CLI 阶段与源码中先检查元数据长度再 `File::open` 的顺序相符。本批稀疏文件证据限于元数据拒绝。 [六例收据](../../../23c/entry-20261215/r8-win-inventory/summary.json) · [节点和深度检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L237) · [字节限额](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L97)

核对三次拒绝和基线 hit 前后的旧 EXE 摘要、嵌入身份和缓存两文件的 SHA-256、字节数及 mtime。三次拒绝后旧 EXE 都退出 0、输出 `310a`，各用例的前后快照均无 IR、BC 或 staging 残留。基线和允许侧的规范身份、CLI 发布 token、缓存 `success.json` 和 artifact 摘要一致。Windows 实盘重算四根的 **668 节点 / 665 文件 / 3 目录 / 955,074,140 B**、665 个文件摘要、95 个清单物料及 Runtime 摘要，并从 Git 重算历史身份，确认固定根和工具输入逐项相等。现场确认本批工作根、原中断工作根和构建备份均已清理。 [固定根库存](../../../23c/entry-20261215/r8-win-inventory/fixed-roots.json) · [清理收据](../../../23c/entry-20261215/r8-win-inventory/cleanup.json)

Windows 与 WSL 的收据核验均退出 0，各完成 27 项回归，26 项按预期拒绝、1 项通过。核验输出及回归诊断与归档一致。WSL 按说明传 `--skip-git-status`，重算固定提交归档，Windows 实盘为 `not_run`。两平台四个脚本语法检查通过。另测错误摘要、候选根换序、阶段双改、身份、稀疏锁见证、残留 BC、构建参数和 Runtime 覆盖，均退出 1。`-O` 和 `-OO` 也退出 1。隔离副本中的 CLI 输入变更被默认模式拒绝，显式跳过状态和差异检查后通过。本轮另以提交差异确认实际检出的生产输入等价。 [Windows 核验](../../../23c/entry-20261215/r8-win-inventory/verify-windows.log) · [WSL 核验](../../../23c/entry-20261215/r8-win-inventory/verify-wsl.log) · [回归脚本](../../../23c/entry-20261215/r8-win-inventory/verify-regressions.py)

- **C55 · 中。** 临时副本的候选清单加入重复 `link_directories` 键并更新摘要，Windows 核验仍通过。生成探针要求原始 blob 加一行所得的精确字节。核验器应比对重建字节。 [候选核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L291) · [探针字节检查](../../../23c/entry-20261215/r8-win-inventory/probe.py#L135)
- **C56 · 中。** 分别修改 `build-command.txt` 的目标二进制和并发数、原始构建输出的 `VCToolsVersion`，重算摘要后两个副本均通过。核验器只检查命令片段和原始输出的成功标记。应核对完整命令及原始工具链输出。 [构建核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L408)
- **C57 · 中。** 只替换三个 MSVC 目录名并保留子文件和总量，WSL 离线核验仍通过，Windows 实盘拒绝。离线核验应检查清单中每个子项的父目录存在。 [离线库存](../../../23c/entry-20261215/r8-win-inventory/verify.py#L319) · [实盘比对](../../../23c/entry-20261215/r8-win-inventory/verify.py#L829)
- **C58 · 中。** 把各份基线状态中的 `success.json` 长度统一改为 1 B，保留 88,493 B 归档和原摘要，Windows 核验仍通过。原件缓存状态一致。EXE 状态只带 SHA-256，README 的命中后 EXE mtime 断言缺少记录。 [缓存核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L779) · [状态采样](../../../23c/entry-20261215/r8-win-inventory/probe.py#L446)
- **C59 · 中。** 增加拒绝用例的未索引身份文件、改副本 `prepare.py`、改归档回归日志为失败文本，三个独立副本均通过。允许名单应来自实际索引，脚本须按副本核验。发布态回执需要明确约束归档核验日志。 [索引及文件检查](../../../23c/entry-20261215/r8-win-inventory/verify.py#L158)
- **C60 · 低。** 交换 `inventory-entries` 与 `inventory-bytes` 的 stdout 并更新摘要，核验仍通过。额外的 EXE 运行参数和带发布声明的拒绝 `report` 也分别通过。应将每条原始响应绑定到用例请求，核对完整运行参数和拒绝响应结构。 [回执核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L657)
- **C61 · 低。** 复现说明指向 `23fb94a5`，该提交无本批脚本。`d9ef20cb` 上按说明使用已有回执目录会被拒绝，使用空回执目录又会命中固定 HEAD 检查。干净的 LF 稀疏检出也因 Windows 原工作树清单的 CRLF 摘要被拒绝。复现文档需给出脚本和空回执的来源，核验应把原工作树换行作为历史记录。 [复现命令](../../../23c/entry-20261215/r8-win-inventory/commands.md) · [磁盘清单检查](../../../23c/entry-20261215/r8-win-inventory/verify.py#L282)
- **C62 · 低。** 将两个清理记录中的 `snapshot` 改为同一运行根下的错误路径并更新摘要，核验仍通过。隔离的预检失败也留下测试运行根，复核后已清理。清理检查应绑定实际子路径，复现说明应反映清理块的覆盖范围。 [清理核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L811) · [探针预检](../../../23c/entry-20261215/r8-win-inventory/probe.py#L581)
- **C63 · 低。** 删除基线进程表里的 Bun PID 对应项、清空 `not_run`，两个副本分别通过。应交叉核对采样进程并验证未覆盖项。原始 25 ms 为每轮休眠，按耗时和样本数折算平均约 57.36–58.13 ms。记录的是进程工作集的采样峰值。 [采样核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L592)

R8 维持 `partially_closed`。Windows 根数和查找边界、实际累计读取、macOS 库存/查找 CLI、FLA、独立脚本引用和原生输入边界、阻塞 I/O 及整构建硬 RSS/时限仍待补证。R2/R3/R5 的高风险阻断及 R4/R7 的证据缺口继续开放。结论维持 `restricted_23c_continuation_23d_documentation_only`，23E 阻断。完整 23B、23C 签收及发布授权均为 `false`。Workspace gates `50551259756` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50551259756) · [结构化复审](review.json)

## 23C-REVIEW-17 · 2026-12-20 · a0a101b4

**C56、C57、C58、C62、C63 关闭。C55、C59、C60、C61 保持开放。** REVIEW-16 中原有的错误收据反例在两平台均按预期拒绝。下列检查补充了原回归覆盖。

- **C55 · 中，开放。** 候选清单的索引检查读取收据内文件，精确字节检查只约束文件名，可能读取收据外的同名文件。Windows 对照中，收据内清单与其快照摘要不符时退出 1，精确字节检查指向另存的正确同名文件时退出 0。原件仍与固定 blob 插入一行后的字节完全一致。[候选清单核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L328)
- **C59 · 中，开放。** 旧验证日志已绑定 `d9ef20cb`，未索引身份和改动过的脚本副本均被拒绝。Windows 将 FIX16 回归日志改成失败文本并重算辅助索引后仍退出 0，删去全部五份 FIX16 日志及其索引也仍退出 0。已发布 FIX16 收据的日志完整性仍需核验。[辅助文件核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L206)
- **C60 · 低，开放。** 格式 1 的原始 stdout 已按用例绑定，完整 EXE 参数和拒绝 `report` 也已验证。格式 2 的 ID 取自响应。Windows 格式 2 对照只交换条目和字节拒绝的 stdout 时退出 1，同时交换由响应写入的 ID 后退出 0。[记录生成](../../../23c/entry-20261215/r8-win-inventory/probe.py#L823) · [回执核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L758)
- **C61 · 低，开放。** FIX16 的脚本入口、空收据目录及固定生产提交已写明。两平台接受等价 LF 检出并拒绝生产输入差异。Windows 把格式 1 的历史工作树 CRLF 摘要改成 LF 摘要后仍退出 0，历史记录应与 Git 原件绑定，当前检出仍可使用 LF 或 CRLF。[复现命令](../../../23c/entry-20261215/r8-win-inventory/commands.md) · [清单摘要核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L295)
- **C64 · 低，新增记录。** Windows 语法检查命令共用固定的 `D:/Temp/xiao-pycheck.pyc`，命令块缺少删除步骤。独立复核只替换输出位置，命令退出 0 后仍留有字节码，随后删除了临时目录。该命令在 `d9ef20cb` 已存在。[Windows 门禁命令](../../../23c/entry-20261215/r8-win-inventory/commands.md)

Windows 和 WSL 的 `verify.py` 均退出 0，核验六条归档 CLI 回执、41 项产物及 24 项辅助摘要，输出 JSON 与 FIX16 归档一致。Windows 实盘核对 4 根、668 节点、665 文件、3 目录、955,074,140 B、95 项固定物料及 Runtime。WSL 按说明传 `--skip-git-status`，实盘为 `not_run`。两平台各完成 49 项回归，46 项按预期拒绝、3 项通过。用例及诊断与归档一致，格式 1 正例的辅助项计数为当前 24、归档 19，差额对应后来归档的五份 FIX16 日志。候选 core 与六例真实 CLI 沿用原始归档，本轮运行收据复核。[Windows 回归](../../../23c/entry-20261215/r8-win-inventory/verify-fix16-regressions-windows.log) · [WSL 回归](../../../23c/entry-20261215/r8-win-inventory/verify-fix16-regressions-wsl.log)

54 份原证据共 713,006 B，与 `d9ef20cb` 逐字节一致。`summary.json` 仅追加 24 项辅助摘要索引。目录共 66 个文件、1,095,582 B，最大文件为 `summary.json` 的 166,866 B，均低于单文件 1 MiB。证据文件为 UTF-8，无 BOM 或 CR 字节。四份规范 JSON 按归档字节保留末尾无换行，review 两文件保留工作树 CRLF。README 与命令的参数、归档链接和 RSS 口径已核对。README 的 27 项对应旧日志，FIX16 链接对应 49 项。两平台各四份脚本通过语法检查，本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查通过。[证据索引](../../../23c/entry-20261215/r8-win-inventory/summary.json) · [门禁记录](../../../23c/entry-20261215/r8-win-inventory/verify-fix16-gates.log)

原运行根及其子路径、原中断运行根、构建备份和本轮临时副本均已清理。Windows 预检失败对照删除运行根并保留已有收据，WSL 通过 `run_probe` 复核同一清理逻辑。[清理收据](../../../23c/entry-20261215/r8-win-inventory/cleanup.json)

Workspace gates `50558024557` 待回填。原始 Windows SUB 收据继续作为 23C 受限证据，R8 为 `partially_closed`，结论为 `restricted_23c_continuation_23d_documentation_only`。23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50558024557) · [结构化复审](review.json)

## 23C-REVIEW-18 · 2026-12-20 · 497c232c

**C55、C59、C60、C61、C64 关闭。新增 C65（中）、C66（低）。**

- **C55 · 关闭。** 摘要、解析和精确字节比对共用收据内的 `candidate-windows.json`。两平台均拒绝指向外部同名文件的绝对路径和父目录相对路径，也拒绝重复键和非规范字节。[收据文件读取](../../../23c/entry-20261215/r8-win-inventory/verify.py#L192) · [候选清单检查](../../../23c/entry-20261215/r8-win-inventory/verify.py#L352)
- **C59 · 关闭。** 五份 FIX16 日志全部必需，并与 `a0a101b4` 逐字节比对。两平台均拒绝重新索引过的 FIX16 失败日志、缺少任意一份 FIX16 日志的收据，以及删除全部 FIX17 日志或必需文档的副本。FIX17 日志的内容校验见 C65。[辅助文件索引](../../../23c/entry-20261215/r8-win-inventory/verify.py#L230) · [归档日志比对](../../../23c/entry-20261215/r8-win-inventory/verify.py#L270)
- **C60 · 关闭。** 格式 2 在启动 Bun 前按运行目录后缀和用例名生成请求 ID。核验器重新推导预期 ID，并比对启动参数、环境变量、用例记录和响应。两平台均拒绝同阶段拒绝响应及记录 ID 一起换位。Windows 用既有 core 跑通 Bun 预加载，响应返回预设 ID，生成的可执行文件退出 0、stdout 为 `310a`。[探针调用](../../../23c/entry-20261215/r8-win-inventory/probe.py#L802) · [预加载脚本](../../../23c/entry-20261215/r8-win-inventory/request-id.ts#L4) · [回执校验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L762)
- **C61 · 关闭。** 格式 1 的历史 CRLF 清单摘要与 `d9ef20cb` 原件绑定。两平台拒绝将它替换为规范 LF 摘要，同时接受等价的干净 LF 检出。Windows 主核验也接受本工作树的 CRLF 清单。[历史清单摘要](../../../23c/entry-20261215/r8-win-inventory/verify.py#L318) · [复现说明](../../../23c/entry-20261215/r8-win-inventory/commands.md#3-离线实盘核验与反例)
- **C64 · 关闭。** Windows 与 WSL 分别执行文档块，四份 Python 脚本语法检查均退出 0，临时目录自动删除。`D:/Temp/xiao-pycheck.pyc` 与收据目录 `__pycache__` 均无残留。[Windows 语法检查](../../../23c/entry-20261215/r8-win-inventory/commands.md#4-门禁与日志归一) · [WSL 语法检查](../../../23c/entry-20261215/r8-win-inventory/commands.md#3-离线实盘核验与反例)
- **C65 · 中，开放。** FIX17 日志均为必需项，内容摘要来自同一收据。独立 Windows 副本将 FIX17 回归日志替换为失败内容，单改日志退出 1，同步更新对应辅助摘要后退出 0。已发布 FIX17 日志需要与可信 Git 原件或独立固定的摘要比对。[辅助文件摘要检查](../../../23c/entry-20261215/r8-win-inventory/verify.py#L276)
- **C66 · 低，开放。** `commands.md` 展示的 Bun 命令缺少 `--preload` 和 `XIAO_R8_INVENTORY_REQUEST_ID`。Windows 对照中，示例命令返回 CLI 自行生成的 ID，按探针参数执行则返回预设 ID。文档中的 `probe.py` 入口可生成格式 2 所需的 ID。[命令示例](../../../23c/entry-20261215/r8-win-inventory/commands.md#2-实际-bun-cli-用例) · [实际调用](../../../23c/entry-20261215/r8-win-inventory/probe.py#L802)

Windows（Python 3.12.10）和 WSL Ubuntu 26.04（Python 3.14.4）的 `verify.py` 均退出 0，离线核对六条归档 CLI 回执、41 项产物及 30 项辅助摘要。Windows 实盘核对 4 根、668 节点、665 文件、3 目录、955,074,140 B、95 项固定物料与 Runtime。WSL 按文档传 `--skip-git-status`，提交差异与归档重算照常执行，Windows 实盘项为 `not_run`。两平台各完成 58 项回归，其中 55 项按预期拒绝、3 项通过。此次复核复用归档候选 core 的原始收据，独立 Bun 烟测使用既有 core。[Windows 回归](../../../23c/entry-20261215/r8-win-inventory/verify-fix17-regressions-windows.log) · [WSL 回归](../../../23c/entry-20261215/r8-win-inventory/verify-fix17-regressions-wsl.log)

54 份原始证据共 713,006 B，与 `d9ef20cb` 逐字节一致。`summary.json` 仅变动辅助索引，相比 FIX16 新增 6 项、更新 5 项。收据目录 72 个文件共 1,150,858 B，最大文件 `summary.json` 为 167,469 B，所有文件均低于 1 MiB。文件为 UTF-8，无 BOM 或 CR 字节。15 个文件为空，53 个以 LF 结尾，四份规范 JSON 保留末尾无换行。README 与命令文档的 49 处本地链接可解析，核验参数及 27／49／58 项回归口径与归档相符。两份 review 文件保留工作树 CRLF。[证据索引](../../../23c/entry-20261215/r8-win-inventory/summary.json)

原运行目录及其子路径、先前中断目录和构建备份均已复查。两平台的临时回执、LF 检出和语法检查目录，以及 Windows 独立验证和 Bun 烟测的临时目录均已清理。预检失败对照删除了本轮临时运行根，并保留既有收据。本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查通过。[清理收据](../../../23c/entry-20261215/r8-win-inventory/cleanup.json)

Workspace gates `50563329947` 待回填。原始 Windows SUB 收据作为 23C 受限证据，R8 为 `partially_closed`，结论为 `restricted_23c_continuation_23d_documentation_only`。23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50563329947) · [结构化复审](review.json)

## 23C-REVIEW-19 · 2026-12-20 · 966b1657

**C65、C66 关闭。新增低严重度 C67。**

- **C65 · 关闭。** 五份 FIX17 日志均与 `497c232c` 的 Git 原件逐字节比对。Windows 和 WSL 逐份改写日志、重算收据摘要后均被拒绝，删除单份日志和索引项也失败。两平台拒绝改写后重算摘要的 README、命令文档和 `verify.py` 副本。Windows 独立对照也拒绝了重算摘要的 `verify-regressions.py` 和 `.gitattributes` 副本。[支持文件核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L258) · [FIX17 日志核验](../../../23c/entry-20261215/r8-win-inventory/verify.py#L291)
- **C66 · 关闭。** 用 Bun 1.4.5 和既有 `23c4a-core.exe` 实跑文档 PowerShell 示例两次，均返回预设的 `build-<suffix>-baseline-miss`。两个可执行文件均退出 0，按 LF 归一后的 stdout 为 `310a`。请求 ID 环境变量原先未设和已有值的两种情况下，示例均恢复原环境变量和工作目录。[命令示例](../../../23c/entry-20261215/r8-win-inventory/commands.md#2-实际-bun-cli-用例) · [探针调用](../../../23c/entry-20261215/r8-win-inventory/probe.py#L802)
- **C67 · 低，开放。** 格式 2 在核对可信检出中的脚本副本之后，仍受历史脚本的固定字节约束。Windows 隔离 LF 检出中，给 `prepare.py` 或 `verify-regressions.py` 单独追加一行注释，采集入口的输入检查仍通过。将同样的脚本字节和摘要写入模拟格式 2 收据后，核验分别在 FIX17 Git 比对和固定摘要比对处退出 1。原样对照退出 0。历史绑定可限定于格式 1，格式 2 保留与可信检出的脚本比对。[核验分支](../../../23c/entry-20261215/r8-win-inventory/verify.py#L258) · [采集入口检查](../../../23c/entry-20261215/r8-win-inventory/probe.py#L146) · [脚本归档](../../../23c/entry-20261215/r8-win-inventory/probe.py#L1136)

Windows（Python 3.12.10）与 WSL Ubuntu 26.04.1（Python 3.14.4）的 `verify.py` 均退出 0，离线核验 6 个归档 CLI 用例、41 项产物及 30 项辅助摘要。Windows 实盘核对 4 根、668 节点、665 个文件、3 个目录、955,074,140 B、95 项固定物料和 Runtime。WSL 使用 `--skip-git-status`，实盘项为 `not_run`。两平台的 `verify-regressions.py` 均完成 67 项，64 项按预期拒绝、3 项按预期通过，逐项退出结果与拒绝诊断一致。六例 CLI 矩阵沿用原始收据，独立 Bun 烟测复用既有 core。[核验器](../../../23c/entry-20261215/r8-win-inventory/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-win-inventory/verify-regressions.py)

54 份原始证据共 713,006 B，与 `d9ef20cb` 逐字节一致。FIX16、FIX17 各 5 份日志分别与 `a0a101b4`、`497c232c` 一致。证据目录更新 5 个文件，`summary.json` 仅更新 4 项辅助摘要。目录共 72 个文件、1,154,159 B，最大为 `summary.json` 的 167,469 B，全部低于 1 MiB。全部为无 BOM 的 UTF-8 且无 CR 字节。53 个文件以 LF 结尾，15 个为空，四份规范 JSON 保留末尾无换行。README 和命令文档的 49 处本地链接可解析，归档回归数分别为 27、49、58。两份 review 文件保留工作树 CRLF。[证据说明](../../../23c/entry-20261215/r8-win-inventory/README.md) · [复现命令](../../../23c/entry-20261215/r8-win-inventory/commands.md) · [证据索引](../../../23c/entry-20261215/r8-win-inventory/summary.json)

原运行根和子路径、先前中断目录及构建备份均已确认清理。两平台的回归副本、LF 检出和语法检查目录，以及本轮隔离核验与 Bun 烟测目录均已清理。预检失败对照删除临时运行根并保留已有收据。两平台各 4 份 Python 脚本的语法检查、本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查均通过。[清理收据](../../../23c/entry-20261215/r8-win-inventory/cleanup.json)

Workspace gates `50566899514` 待回填。原始 Windows SUB 收据作为 23C 受限证据。R8 为 `partially_closed`，结论为 `restricted_23c_continuation_23d_documentation_only`。23E 继续阻断，完整 23B、23C 签收及发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50566899514) · [结构化复审](review.json)

## 23C-REVIEW-20 · 2026-12-20 · 93090dbf

**C67 关闭。本轮未发现新问题。** 格式 2 逐一核对收据所记摘要、收据中的五份脚本与可信检出中的脚本。隔离 LF 检出分别修改 `prepare.py` 和 `verify-regressions.py`，采集入口检查和脚本、摘要一致的模拟格式 2 收据均通过。脚本或摘要不一致均被拒绝，格式 1 改写仍分别触发历史 Git 字节比对和固定摘要检查。[核验分支](../../../23c/entry-20261215/r8-win-inventory/verify.py#L255) · [C67 回归](../../../23c/entry-20261215/r8-win-inventory/verify-regressions.py#L478)

Windows（Python 3.12.10）与 WSL Ubuntu 26.04.1（Python 3.14.4）的 `verify.py` 均退出 0，各离线核验 6 个归档 CLI 用例、41 项产物与 30 项辅助摘要。Windows 实盘核对 4 个固定根、668 个节点、665 个文件、3 个目录、955,074,140 B、95 项固定物料和 Runtime。WSL 按文档使用 `--skip-git-status`，实盘为 `not_run`。两平台的 `verify-regressions.py` 均完成 76 项，6 项通过、70 项按预期拒绝，逐项退出码与诊断相符。新增 C67 的 9 项使用模拟格式 2 收据和格式 1 对照，六例 CLI 沿用原始归档。[核验器](../../../23c/entry-20261215/r8-win-inventory/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-win-inventory/verify-regressions.py)

54 份原始证据共 713,006 B，与 `d9ef20cb` 逐字节一致。FIX16、FIX17 各 5 份日志分别与 `a0a101b4`、`497c232c` 一致。本次更新证据目录内的 5 个文件，`summary.json` 仅更新 4 项辅助摘要。目录共 72 个文件、1,157,753 B，最大文件 `summary.json` 为 167,469 B，单文件均低于 1 MiB。全部为无 BOM 的 UTF-8 且无 CR 字节，53 个文件以 LF 结尾，15 个文件为空，4 份规范 JSON 保留末尾无换行。两份 review 文件保留工作树 CRLF。README 和命令文档的 49 处本地链接可解析，核验命令、平台参数和 27、49、58 项归档回归口径相符。[证据说明](../../../23c/entry-20261215/r8-win-inventory/README.md) · [复现命令](../../../23c/entry-20261215/r8-win-inventory/commands.md) · [证据索引](../../../23c/entry-20261215/r8-win-inventory/summary.json)

原运行根与子路径、先前中断目录和构建备份均已清理。两平台的回归副本、隔离 LF 检出和语法检查目录均已清理。预检失败对照删除了临时运行根并保留既有收据。两平台各 4 份 Python 脚本的语法检查、本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查通过。[清理收据](../../../23c/entry-20261215/r8-win-inventory/cleanup.json)

Workspace gates `50571063922` 待回填。原始 Windows SUB 收据继续作为 23C 受限证据。R8 为 `partially_closed`，结论为 `restricted_23c_continuation_23d_documentation_only`。23E 阻断，完整 23B、23C 签收和发布授权均为 `false`。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50571063922) · [结构化复审](review.json)

## 23C-REVIEW-21 · 2026-12-20 · d10240ba

**原始三例可采纳为 23C 受限证据。新增 C68、C69（中）和 C70–C72（低）。** Windows 与 WSL 均通过原始核验和 39 项回归，各含 1 项通过、38 项按预期拒绝。独立追加的 28 项对照在两平台结果一致，16 个无效副本被拒绝，9 个无效副本被接受，3 个有效对照通过。将下列五类改写叠加到一个发布收据后，Windows 实盘核验仍退出 0，全部 39 项回归也通过。[核验器](../../../23c/entry-20261215/r8-win-roots/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-win-roots/verify-regressions.py)

- **C68 · 中，开放。** 分别把临时收据的 README 换成指向缺失文件的链接、把命令说明换成 `exit 9`，同步更新辅助摘要，两平台均退出 0。发布模式要求两份文档存在，内容摘要仍取自同一收据。应将发布文档与可信检出中的副本比对，并加入重算摘要后的内容改写回归。[辅助文件核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L96)
- **C69 · 中，开放。** 把 65 根 core 的摘要改为 64 个 `1`、尺寸改为 1 B，同步修改构建记录、用例和日志头并重算日志摘要，两平台均退出 0，Windows 实盘也通过。64 根 core 尺寸同步改为 1 B 的另一副本也通过。另将 Cargo 编译路径改为 `wrong-source`，在末尾成功记录前插入 `cargo_exit 17`，重算摘要后仍通过。现有候选换位回归首先命中日志头不一致。归档模式应绑定可信候选元数据与构建日志，并验证退出记录和源码路径的内部一致性，补充同步改写的反例。[构建核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L126) · [换位回归](../../../23c/entry-20261215/r8-win-roots/verify-regressions.py#L69)
- **C70 · 低，开放。** 将 hit 发布后及随后拒绝前后的 EXE mtime 一起改成 miss 的 mtime，或再提前 1 ns，两平台均退出 0，Windows 实盘也接受未更新时间的副本。核验只要求正数及拒绝阶段状态相等，应补核文档所述的 hit 发布时间变化。原始收据和本轮实际复跑均观察到 EXE mtime 增加。[状态链核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L370)
- **C71 · 低，开放。** 将拒绝用例的树工作集采样峰值改为 `616,882,177 B`，超过全部进程各自峰值之和 `616,882,176 B`，两平台仍退出 0。Windows 仅改单个峰值字段的对照也通过。应交叉核对树采样峰值与进程峰值总和。原始记录满足该关系，耗时除以采样数为 59.07–61.46 ms，配置休眠为 25 ms。[资源核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L235)
- **C72 · 低，开放。** 把 rustc 版本预热的 `argv` 改成 `not a command`，把 native-static-libs 的程序名改为 `not-an-executable`、版本标记改为 `not-run`，两平台仍退出 0。Windows 将三个字段逐一单独修改也均退出 0。应校验完整预热调用、两次 rustc 程序的关系和探测标记，并逐字段加入反例。[预热核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L217)

`d10240ba` 的父提交为 `b844d8e0`，提交只新增本批 39 个文件，共 **1,612,345 B**，最大文件为 `artifact-64.exe.gz.b64` 的 869,412 B，单文件均小于 1 MiB。提交对象与工作树逐字节一致，全部为无 BOM 的 UTF-8 且无 CR 字节。28 份文件以 LF 结尾，6 份为空，5 份规范身份或缓存 JSON 保留末尾无换行。旧证据、产品、仓库 manifest 和限额与父提交逐项相同。README 与命令文档共 31 处本地链接可解析，30 项产物和 8 项辅助摘要均匹配。[本批说明](../../../23c/entry-20261215/r8-win-roots/README.md) · [索引](../../../23c/entry-20261215/r8-win-roots/summary.json)

独立重算 canonical-LF tar 得到 `6faf17b4…3f1f`，11,223,040 B，894 个普通文件逐项匹配 Git blob。每份候选清单删除各自追加的字节后，均等于固定 HEAD 的 `windows.json`。64 根候选追加 `roots-64/00` 至 `59`，65 根候选追加 `roots-65/00` 至 `60`。两份候选的前 60 个夹具路径各用自己的组目录，65 侧另有 60 号根。4 个固定根的顺序一致，生产输入与上一批 Windows 库存基线等价。[64 根清单](../../../23c/entry-20261215/r8-win-roots/candidate-windows-64.json) · [65 根清单](../../../23c/entry-20261215/r8-win-roots/candidate-windows-65.json)

归档 EXE 解包为 1,374,208 B 的 PE32+ x86_64，SHA-256 为 `48d6eedd7630f11f7caeb5d039d035b267fd4d98ac2ac3f291fa43d90d5e7923`。身份摘要 `dbb374c2…4113` 与三份身份原件、CLI token、缓存键和 `success.json` 相互匹配。身份中前 4 个根等于历史库存身份，另有 60 个空根。独立运行归档 EXE 退出 0，stdout 为 `310a`，stderr 为空。原始候选 core 已由采集清理删除，其摘要和清单绑定依据构建收据、日志及 64 根 EXE 身份交叉核对。[归档 EXE](../../../23c/entry-20261215/r8-win-roots/artifact-64.exe.gz.b64) · [身份](../../../23c/entry-20261215/r8-win-roots/roots-64.identity.json)

本轮在 `d10240ba` 按文档新建隔离运行目录，完整重建两份 23,030,784 B 的 PE32+ x86_64 core，耗时分别为 696.093 s、98.641 s。逐一检查嵌入的候选清单字节，并在实际 Bun 进程树中观察各自完整 core 路径。三例耗时为 43.890 s、26.360 s、48.078 s，分别得到成功 miss、成功 hit 和 exit 2 / `X11-CLI-OBF-007` / `identity-resource-budget`。三例中的 EXE 运行均退出 0、stdout 为 `310a`、stderr 为空。新身份仅 `core_sha256` 字段与归档不同，新旧 EXE 在嵌入身份之前的字节一致，两份候选清单替换运行目录后与归档逐字节一致。新收据的 `--raw-capture` 核验和 36 项回归均通过，含 1 项通过与 35 项拒绝。[复现入口](../../../23c/entry-20261215/r8-win-roots/commands.md)

Windows 核验实盘确认 4 根、668 节点、665 文件、3 目录、955,074,140 B、95 项固定物料及 Runtime。原始和新收据均保留 hit 之后 EXE、身份及缓存的拒绝保护，缓存文件摘要、长度和 mtime 在 hit 与拒绝期间一致，工作目录和 scratch 无 IR/BC/staging 残留。WSL 离线核验通过，其 Windows 实盘检查记为 `not_run`。新入口复用旧库存核验器也通过格式 1 的 6 个归档用例、41 项产物和 30 项辅助摘要。[库存](../../../23c/entry-20261215/r8-win-roots/fixed-roots.json) · [旧收据入口](../../../23c/entry-20261215/r8-win-inventory/summary.json)

独立反例还拒绝了错误摘要、生产输入不同的提交、错误阶段、缩短身份、缓存成功标记改写、拒绝后的缓存时间变化、清单 `..` 路径、core 环境覆盖、CLI seed 与 EXE 参数改写、额外索引文件、收据子目录、清理路径改写及 `-OO`。自带回归另覆盖 `-O`、重复键、LF、单文件限额、请求 ID、真实空根状态及缺失文件。非空收据预检失败保留既有 sentinel 并删除测试运行根，采集预检失败也删除运行根并写入清理收据。[严格核验](../../../23c/entry-20261215/r8-win-roots/verify.py)

原始运行根与全部记录子路径、本轮候选、隔离 target、工作目录和缓存均确认删除。新收据、两平台反例和回归副本、归档 EXE 烟测目录、语法检查目录及本轮辅助脚本也已清理。两平台各 4 份 Python 脚本语法检查通过，本地 `check:docs`、`check:usedocs`、`check:layout` 与 Git 差异检查通过。review 两文件保留 CRLF，本轮工作树变更限于这两份复审文件。[清理原件](../../../23c/entry-20261215/r8-win-roots/cleanup.json)

Windows 64 根允许和 65 根拒绝已获得独立实际 CLI 复跑。拒绝早于根权限检查、规范化和库存遍历的顺序由固定源码核对，逐路径 Windows 内核跟踪为 `not_run`。FLA、64 根叠加条目/深度上限、Windows 累计读取和查找边界、macOS 库存与查找、独立脚本与原生输入、阻塞 I/O 和整构建硬资源边界继续待证。R8 为 `partially_closed`，R2/R3/R5 为高风险阻断，R4/R7 的其余闭包和矩阵待证。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收与发布授权均为 `false`。Workspace gates `50576249172` 待回填。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50576249172) · [结构化复审](review.json)

## 23C-REVIEW-22 · 2026-12-20 · cdd004f8

**C68–C72 均关闭。新增 C73（低），涉及复用历史运行目录的新采集。** Windows Python 3.12.10 与 WSL Ubuntu-26.04 Python 3.14.4 上，`verify.py` 和 `verify-regressions.py` 均退出 0。两平台各核验 3 例、30 项原始产物和 8 项辅助文件。56 项回归逐项一致，有效副本通过，55 个反例按预期退出 1。Windows 实盘复核了 665 个固定根文件、95 项固定物料及 Runtime，旧库存格式 1 的 6 例也通过。WSL 按文档跳过工作树状态扫描，Windows 实盘项记为 `not_run`。[核验器](../../../23c/entry-20261215/r8-win-roots/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-win-roots/verify-regressions.py)

- **C68 · 关闭。** README 和命令说明在检查摘要后逐字节比对可信检出。两种重新计算摘要的文档替换均被拒绝。[文档核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L96)
- **C69 · 关闭。** 两份归档 core 的摘要、尺寸和完整 Cargo 日志与 `d10240ba` 绑定。核验同时要求 Xiao crate 的编译路径位于快照下，且成功结束行后只有一条 `cargo_exit 0`。协调改写的候选元数据、改写的归档日志、错误源码路径和冲突退出记录均被拒绝。[构建核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L132)
- **C70 · 关闭。** hit 发布后的 EXE mtime 必须严格晚于 miss。两种时间反例均被拒绝。原归档增量为 3,471,820,400 ns，后续拒绝保持 EXE 和缓存状态。[状态链核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L528)
- **C71 · 关闭。** 进程树采样峰值不能超过各进程峰值之和，发布模式还绑定原始采样记录。两种关系或记录改写均被拒绝。[资源核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L272)
- **C72 · 关闭。** 两次 rustc 调用的程序、版本命令、native-static-libs 参数和探测标记已核对，发布模式还绑定原始预热记录。逐项改写和联动改写均被拒绝。[预热核验](../../../23c/entry-20261215/r8-win-roots/verify.py#L227)

**C73 · 低，开放。** `prepare.py` 允许重新创建已清理的历史运行目录。`verify.py --raw-capture` 看到相同 `run_dir` 时仍启用历史记录绑定，可能误拒同路径的新采集。两平台均接受保留原值的原始采集格式对照副本。仅将同路径副本的 rustc 预热耗时从 0.203 s 改为 0.303 s，两平台均退出 1，诊断为 `archived toolchain warmup differs`。这项对照模拟新采样耗时，未重新构建候选或运行 Bun CLI。文档示例会生成新的随机目录后缀。[准备入口](../../../23c/entry-20261215/r8-win-roots/prepare.py#L239) · [核验模式](../../../23c/entry-20261215/r8-win-roots/verify.py#L489)

30 项原始产物共 1,469,032 B，与 `d10240ba` 逐字节一致。`summary.json` 只更新 README、命令说明和两份核验脚本的辅助摘要。证据目录共 39 个文件、1,621,577 B，最大文件 `artifact-64.exe.gz.b64` 为 869,412 B，全部小于 1 MiB。证据文件为无 BOM 的 UTF-8，无 CR 字节，28 份以 LF 结尾，6 份为空，5 份规范 JSON 保留末尾无换行。README 和命令说明的 31 处本地链接可解析，归档核验命令、平台参数及 56 项回归口径与实跑一致。[收据索引](../../../23c/entry-20261215/r8-win-roots/summary.json) · [证据说明](../../../23c/entry-20261215/r8-win-roots/README.md) · [复现命令](../../../23c/entry-20261215/r8-win-roots/commands.md)

Windows 实盘确认原运行目录及记录的 8 个子路径均已删除。两平台的回归副本、独立对照和语法检查临时目录均已清理。各 4 份 Python 脚本的语法检查、本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查通过。两份 review 文件保留 CRLF，变更仅限这两份文件。[清理收据](../../../23c/entry-20261215/r8-win-roots/cleanup.json)

R8 仍为 `partially_closed`，归档三例继续作为 23C 受限证据。完整 23B、23C 签收和发布授权均为 `false`，23E 仍阻断。Workspace gates `50581103054` 待回填。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50581103054) · [结构化复审](review.json)

## 23C-REVIEW-23 · 2026-12-20 · 8a7a4259

**C73 关闭。本次改动范围内未发现新问题。** 发布模式继续将候选 core 元数据、完整 Cargo 日志、预热和进程采样与 `d10240ba` 比对。原始采集模式按本次收据核验文件集合、摘要、可信检出脚本、构建、采样和身份，支持复用已清理的运行目录。独立对照保留历史 `run_dir`，仅将 rustc 预热耗时从 0.203 s 改为 0.303 s，两平台运行 `--raw-capture` 均退出 0，Windows 实盘检查也通过。对照使用收据副本模拟新采集，未重新构建候选或运行 Bun CLI。[核验模式](../../../23c/entry-20261215/r8-win-roots/verify.py#L486)

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 上，`verify.py` 和 `verify-regressions.py` 均退出 0。每个平台核验了 3 个归档用例、30 份原始产物和 8 份辅助文件，63 项回归逐项一致，3 个有效副本通过，60 个反例按预期退出 1。发布收据的预热改动、发布收据传 `--raw-capture`、原始采集的脚本字节、摘要及身份不符均被拒绝。Windows 实盘复核了 665 个固定根文件、95 项固定物料和 Runtime，旧库存格式 1 的 6 例也通过。WSL 按文档使用 `--skip-git-status`，实盘状态为 `not_run`。[回归用例](../../../23c/entry-20261215/r8-win-roots/verify-regressions.py#L283) · [复现命令](../../../23c/entry-20261215/r8-win-roots/commands.md)

30 份原始产物共 1,469,032 B，与 `d10240ba` 和父提交 `cdd004f8` 逐字节一致。`summary.json` 仅更新 README、命令说明和两份核验脚本的辅助摘要。证据目录共 39 个文件、1,623,586 B，最大文件 `artifact-64.exe.gz.b64` 为 869,412 B，均小于 1 MiB。文件均为无 BOM 的 UTF-8，无 CR 字节，28 份以 LF 结尾、6 份为空、5 份规范 JSON 无末尾换行。README 和命令说明的 31 处本地链接均可解析，归档核验命令、平台参数及 63 项回归口径均与实跑一致。[收据索引](../../../23c/entry-20261215/r8-win-roots/summary.json) · [证据说明](../../../23c/entry-20261215/r8-win-roots/README.md)

Windows 实盘确认原运行目录及 8 个记录子路径均已删除。Windows 与 WSL 的回归、独立对照和语法检查临时目录均已清理。两平台各 4 份 Python 脚本语法检查通过，`check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查通过。此次工作树只修改两份 review 文件，均保留 CRLF。[清理收据](../../../23c/entry-20261215/r8-win-roots/cleanup.json)

R8 仍为 `partially_closed`，归档三例作为 23C 受限证据。完整 23B、23C 签收和发布授权均为 `false`，23E 仍阻断。Workspace gates `50583746054` 待回填。[本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50583746054) · [结构化复审](review.json)

## 23C-REVIEW-24 · 2026-12-20 · ba08eea7

**新增 C74–C79，两项中严重度、四项低严重度。** 四个 Windows `-sub` 归档用例可作为 23C 受限证据，R8 仍为 `partially_closed`。

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 实际运行 `verify.py`、`verify-regressions.py`，四次均退出 0。每端核验 4 个用例、33 项产物和 8 项辅助文件。两端 97 项名称及顺序一致，含 81 个发布反例、8 个原始收据反例、2 个模式或解释器配置拒绝、4 个核验通过对照和 2 个清理场景。反例检查预期诊断，修改文件后按需重算索引。Windows 完成工作树检查，实盘重哈希 665 个固定根文件、95 项物料及 Runtime。旧库存格式 1 和 roots 格式 2 的兼容核验各通过 6 例和 3 例。WSL 按命令加 `--skip-git-status`，归档和固定输入提交比较通过，Windows 实盘项记为 `not_run`。 [核验器](../../../23c/entry-20261215/r8-win-bytes/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py) · [命令](../../../23c/entry-20261215/r8-win-bytes/commands.md)

以父提交 `6a03dfda` 重算 canonical-LF 归档及 894 个文件的范围，候选清单仅在原 4 根前加夹具根。固定根库存与上一批的固定 Git 文件逐字节一致，为 668 节点、665 文件、3 目录、955,074,140 B。允许侧加 1,192,409,508 B 夹具，每轮 inventory 恰好 2 GiB。`bytes-exact`、`bytes-exact-hit` 均成功发布，命中后 EXE mtime 增加 5,459,069,400 ns，缓存字节和 mtime 保持。`bytes-over` 退出 2，返回 `OBF-007 / identity-resource-budget`。末字节锁对照退出 2，返回 `OBF-003 / identity-input-read`。两次拒绝均保留 EXE、身份和缓存，前后扫描未见 IR、BC 或 staging 残留。四条请求 ID、命令、退出、耗时、采样峰值和读取计数与收据对账一致。 [总收据](../../../23c/entry-20261215/r8-win-bytes/summary.json) · [构建日志](../../../23c/entry-20261215/r8-win-bytes/windows-core-build.log)

独立还原 1,373,184 B 的 x64 PE EXE，Windows 运行退出 0，stdout 为 `1\n`、stderr 为空。独立稀疏夹具复核了末字节锁，偏移 2,147,483,647 在锁内报 Win32 33，相邻字节可读，解锁后读回 `00`。归档 CLI 的同一故障路径结合固定源码支持锁前至少成功读取 2,147,418,112 B，未锁侧的完整 2 GiB、EOF 和尾文件 metadata 拒绝由源码顺序与收据共同支持。`GetProcessIoCounters` 记录整个 core 进程的读取，逐路径 Windows 内核跟踪为 `not_run`。本次用已提交的摘要锚定归档，另以归档副本验证原始布局，原始收据已清理。独立实跑范围为验证脚本、归档 EXE 和末字节锁。 [末字节收据](../../../23c/entry-20261215/r8-win-bytes/bytes-over-locked.fixture.json) · [摘要核验](../../../23c/entry-20261215/r8-win-bytes/verify.py#L480)

### 新问题

- **C74 · 中 · 构建复现缺少检出步骤。** 在 `ba08eea7` 照命令执行 `prepare.py`，构建前退出 1，诊断为 `prepare must run at the pinned checkout`。指定的 `6a03dfda` 没有该脚本，`probe.py` 同样要求固定 HEAD。复现需要说明如何在固定检出中放置这批采集脚本。 [复现命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-实际运行) · [准备入口](../../../23c/entry-20261215/r8-win-bytes/prepare.py#L96) · [采集入口](../../../23c/entry-20261215/r8-win-bytes/probe.py#L454)
- **C75 · 中 · 原始收据的构建断言偏宽。** 在隔离副本中协调改写构建、用例和日志头，将 x64 core 记为 1 B，重算日志摘要后 `--raw-capture` 仍退出 0，Windows 实盘核验也返回 `ok`。独立删去 vcvars 初始化、MSVC `link.exe` 和 `cl.exe` 路径行，原始模式仍通过。发布模式的固定摘要能拦截这类改写，自带的 `coherent-core-size` 走的也是该摘要断言。 [构建断言](../../../23c/entry-20261215/r8-win-bytes/verify.py#L125) · [回归用例](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py#L189)
- **C76 · 低 · 原始收据未校验采样次数与耗时的关系。** 48.078 s 的首例被改为休眠间隔 25 ms、采样 1,000,000 次，原始副本仍通过，发布副本被固定摘要拒绝。 [采样循环](../../../23c/entry-20261215/r8-win-bytes/probe.py#L102) · [采样断言](../../../23c/entry-20261215/r8-win-roots/verify.py#L271)
- **C77 · 低 · 收据预检的目录读取错误会留下隔离 run。** `receipt.iterdir()` 在 `try/finally` 之前执行。用真实临时目录注入 `PermissionError` 后，探针退出，原收据保留，run 仍存在，随后由本轮复核清除。自带回归覆盖目录非空和进入采集后抛错。 [清理入口](../../../23c/entry-20261215/r8-win-bytes/probe.py#L514) · [清理回归](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py#L256)
- **C78 · 低 · 单文件空白检查退出码不一致。** Git 2.56.1.windows.2 按文档逐一执行 `git diff --no-index --check`，42 份均退出 1、诊断为空，尾随空格对照退出 3。`validation.json` 记为退出 0。普通提交 `git diff --check` 退出 0。 [命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#仓库门禁) · [门禁收据](../../../23c/entry-20261215/r8-win-bytes/validation.json)
- **C79 · 低 · 尾文件实际分配量措辞超出测量口径。** 归档的 1 B 为普通尾文件的 `GetCompressedFileSizeW` 返回值。D 盘独立同型夹具上，该 API 返回 1 B，`FILE_STANDARD_INFO` 同时报逻辑长度 1 B、分配长度 8 B。累计预算使用逻辑长度。 [夹具采集](../../../23c/entry-20261215/r8-win-bytes/probe.py#L267) · [GetCompressedFileSizeW](https://learn.microsoft.com/en-us/windows/win32/api/fileapi/nf-fileapi-getcompressedfilesizew) · [FILE_STANDARD_INFO](https://learn.microsoft.com/en-us/windows/win32/api/winbase/ns-winbase-file_standard_info)

### 原件、清理与门禁

`ba08eea7` 只新增证据目录的 42 个文件，产品和旧证据在父、子提交间一致。本轮逐字节比对 Git 原件，42 份共 1,662,000 B，最大 `artifact-exact.exe.gz.b64` 为 869,407 B。全部小于 1 MiB，为无 BOM 的 UTF-8，且无 CR。28 份以 LF 结尾、8 份为空，6 份规范身份或缓存 JSON 无末尾换行。README 和命令说明的 25 处本地链接均可解析。 [证据索引](../../../23c/entry-20261215/r8-win-bytes/summary.json)

Windows 实盘确认有效 run 根及收据列出的 8 个子路径、前次中断目录和最终临时收据目录均已清除。两端回归副本、独立对照和语法检查临时目录均已清理。两端各 4 份 Python 脚本的语法检查、`check:docs`、`check:usedocs`、`check:layout` 和 Git 提交差异检查通过。工作树只改这两份 review 文件，均保留 CRLF，既有 `.codex-tmp` 保留。 [清理收据](../../../23c/entry-20261215/r8-win-bytes/cleanup.json)

Windows 查找预算、macOS R8、FLA、脚本与原生输入、阻塞 I/O 和整构建硬资源边界仍待证。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收和发布授权均为 `false`。Workspace gates `50601148185` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50601148185) · [结构化复审](review.json)

## 23C-REVIEW-25 · 2026-12-20 · fa51bad4

**C74–C79 全部关闭。新增低严重度 C80，涉及原始收据的 Cargo 耗时校验。**

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 上，`verify.py` 与 `verify-regressions.py` 均退出 0。每端核验 4 个归档用例、33 项产物与 8 项辅助文件。两端 109 项回归名称和顺序完全一致，含 83 个发布反例、17 个原始收据反例、2 个模式或解释器配置拒绝、4 个核验通过对照及 3 个清理场景。Windows 完成工作树检查，实盘复核 665 个固定根文件、95 项物料和 Runtime，兼容入口另通过旧库存 6 例和 roots 3 例。WSL 按文档使用 `--skip-git-status`，离线核验通过，Windows 实盘项为 `not_run`。 [核验器](../../../23c/entry-20261215/r8-win-bytes/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py) · [命令](../../../23c/entry-20261215/r8-win-bytes/commands.md)

- **C74 · 关闭。** 在两个 Windows 隔离克隆中复跑文档的 LF 检出和按摘要导出步骤，分别从当前工作树和 `ba08eea7` 导出 6 份脚本及属性文件。在 `6a03dfda` 上两套准备与采集预检均通过。用归档产物重建原始布局，两版核验器各通过 4 例、32 项产物和 4 项辅助文件，Windows 实盘也通过。新 Cargo 构建和 Bun 四例采集记为 `not_run`。 [复现命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-实际运行)
- **C75 · 关闭。** 两端原始模式都拒绝 1 B core、已知 core 摘要对应尺寸不符、x86 架构、缺少嵌入清单匹配标志、缺少 x64 vcvars 或 MSVC link/cl 路径，以及 Cargo target 不符。 [构建核验](../../../23c/entry-20261215/r8-win-bytes/verify.py#L138) · [原始反例](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py#L262)
- **C76 · 关闭。** 核验以每轮休眠 25 ms 和实测墙钟时间限制采样次数，两端都以预期诊断拒绝首例 1,000,000 次采样的原始副本。 [采样核验](../../../23c/entry-20261215/r8-win-bytes/verify.py#L359)
- **C77 · 关闭。** 两端在收据枚举注入 `PermissionError` 后均传播异常、删除隔离 run 并保留原有 sentinel。非空收据和采集中断的清理对照也通过。 [清理入口](../../../23c/entry-20261215/r8-win-bytes/probe.py#L515) · [清理回归](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py#L299)
- **C78 · 关闭。** Git for Windows 逐一检查 42 份文件，均退出 1 且 stdout/stderr 为空。尾随空格对照退出 3 并报告诊断。`validation.json` 所载命令和退出值与实跑一致。 [门禁记录](../../../23c/entry-20261215/r8-win-bytes/validation.json#L38)
- **C79 · 关闭。** 文档和收据把尾文件的 1 B 记为 `GetCompressedFileSizeW` 读数，并注明原采集的 `FILE_STANDARD_INFO.AllocationSize` 为 `not_run`。独立 D 盘 NTFS 对照再次测到尾文件逻辑长度 1 B、API 读数 1 B、`AllocationSize` 8 B，两种稀疏文件的两类分配读数均为 0 B。 [证据说明](../../../23c/entry-20261215/r8-win-bytes/README.md#夹具与读取顺序) · [测量口径](../../../23c/entry-20261215/r8-win-bytes/summary.json#L1724)

**C80 · 低 · 开放。** 将原始布局副本的 `build.elapsed_seconds` 从 859.891 s 改为 0.001 s，同步日志头和日志摘要，保留 Cargo 完成行的 `14m 14s`。Windows 和 WSL 的 `--raw-capture` 均退出 0，Windows 实盘项也为 `ok`。构建断言分别校验正耗时和完成行格式，缺少二者的一致性检查。同样改写的发布副本在固定采集摘要处被拒绝，归档耗时仍为 859.891 s。 [构建断言](../../../23c/entry-20261215/r8-win-bytes/verify.py#L141) · [完成行断言](../../../23c/entry-20261215/r8-win-bytes/verify.py#L177) · [归档构建日志](../../../23c/entry-20261215/r8-win-bytes/windows-core-build.log)

证据目录 42 份文件均与 `fa51bad4` 的 Git blob 一致。32 份原始采集产物共 1,486,803 B，与 `ba08eea7` 逐字节一致。`summary.json` 只更新验证摘要、五项辅助摘要及夹具测量说明，还原归档原始字段后得到同一采集摘要。894 个源码归档文件逐一匹配固定提交。README 与命令说明 25 处本地链接可解析，构建命令、四例运行记录、采样和读取计数与收据相符。独立解包的 1,373,184 B PE32+ x86_64 EXE 在 Windows 退出 0，stdout 为 `1\n`，stderr 为空。 [证据索引](../../../23c/entry-20261215/r8-win-bytes/summary.json) · [构建命令](../../../23c/entry-20261215/r8-win-bytes/build-command.txt)

证据总大小 1,672,432 B，最大文件 `artifact-exact.exe.gz.b64` 为 869,407 B，单文件均小于 1 MiB。全部为无 BOM 的 UTF-8 且无 CR，28 份以 LF 结尾、8 份为空，6 份规范 JSON 无末尾换行。原运行目录、记录的 8 个子路径、前次中断目录和最终临时收据目录均已清理。本轮的克隆、回归副本、独立对照和语法检查目录均已清理。两端各 4 份 Python 脚本的语法检查及本地 `check:docs`、`check:usedocs`、`check:layout`、Git 差异检查通过。工作树仅修改两份 review 文件，均保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-win-bytes/cleanup.json)

Windows SUB 归档作为 23C 受限证据，R8 为 `partially_closed`。结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收和发布授权均为 `false`，23E 阻断。Workspace gates `50628661007` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50628661007) · [结构化复审](review.json)

## 23C-REVIEW-26 · 2026-12-20 · daeabede

**C80 关闭。新增低严重度 C81，涉及慢启动时的原始收据核验。**

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 上，`verify.py` 与 `verify-regressions.py` 均退出 0。两端发布核验各覆盖 4 例、33 项产物和 8 项辅助文件，116 项回归名称和顺序一致。Windows 通过工作树检查，实盘复核 665 个固定根文件、95 项物料及清理，另通过旧库存格式 1 的 6 例和 roots 格式 2 的 3 例。WSL 按文档加 `--skip-git-status`，离线核验通过，Windows 实盘项为 `not_run`。 [核验入口](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-核验入口) · [回归脚本](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py)

- **C80 · 关闭。** 在临时副本中把外层耗时改为 0.001 s，同步构建日志头和日志摘要，保留 Cargo 完成行的 `14m 14s`。Windows 和 WSL 的原始及发布模式均退出 1，并在耗时断言报告 `0.001 s vs 854 s`。两端原始模式都接受归档的 859.891 s，也接受 Cargo 为 `0.60s`、外层为 6.5 s 的对照。 [耗时断言](../../../23c/entry-20261215/r8-win-bytes/verify.py#L181) · [归档日志](../../../23c/entry-20261215/r8-win-bytes/windows-core-build.log)
- **C81 · 低 · 开放。** 采集从启动 cmd 前开始计时，包含 vcvars 和版本探测，整个进程的等待上限为 2,400 s。核验器另将这部分开销限定在 30 s 加舍入误差，慢启动的成功采集可能无法通过原始核验。保留 `14m 14s` 的模拟副本在两端都接受 885.000 s，拒绝 885.002 s 和 889.891 s。 [采集计时](../../../23c/entry-20261215/r8-win-bytes/prepare.py#L128) · [核验上界](../../../23c/entry-20261215/r8-win-bytes/verify.py#L195)

33 项索引产物与 `fa51bad4` 逐字节一致，其中 32 份原始采集产物与 `ba08eea7` 一致，共 1,486,803 B。`summary.json` 只更新 README、commands 和两份核验脚本的辅助摘要，还原原始采集字段后摘要一致。42 份证据共 1,675,587 B，最大文件 `artifact-exact.exe.gz.b64` 为 869,407 B，单文件均小于 1 MiB。全部为无 BOM 的 UTF-8 且无 CR。28 份以 LF 结尾，8 份为空，6 份是无末尾换行的规范 JSON。 [证据索引](../../../23c/entry-20261215/r8-win-bytes/summary.json)

README 与命令说明的 25 处本地链接均可解析，构建和四例耗时与收据相符。两套脚本来源均按文档在 Windows 上隔离检出 `6a03dfda`，逐份校验后导出 6 个文件并通过原始布局核验。候选 Cargo 构建和 Bun 四例新采集记为 `not_run`。 [复现命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-实际运行)

确认原 run、8 个记录子路径及中断目录均已清理，两端回归返回 `temporary_removed=true`，独立核验与语法检查临时目录均已清除。Windows Git 逐份空白检查均为 exit 1 且无诊断，两端各 4 份脚本的 `py_compile`、本地 `check:docs`、`check:usedocs`、`check:layout` 和提交差异检查均通过。两份复审文件保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-win-bytes/cleanup.json)

Windows SUB 归档为 23C 受限证据，R8 为 `partially_closed`。结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收和发布授权均为 `false`，23E 阻断。Workspace gates `50633791078` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50633791078) · [结构化复审](review.json)

## 23C-REVIEW-27 · 2026-12-20 · 317a8430

**C81 关闭。新增低严重度 C82，涉及准备脚本在耗时舍入后才检查上限。**

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 分别运行 `verify.py` 与 `verify-regressions.py`，四次均退出 0。两端发布核验各覆盖 4 例、33 项产物、8 项辅助文件，122 项回归名称和顺序完全一致。Windows 实盘复核 665 个固定根文件、95 项物料和清理，兼容入口通过旧库存格式 1 的 6 例和 roots 格式 2 的 3 例。WSL 按文档使用 `--skip-git-status`，Windows 实盘项为 `not_run`。 [核验命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-核验入口) · [回归脚本](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py)

- **C81 · 关闭。** 准备脚本从等待预算中扣除 cmd 启动耗时，采集和核验共用 2,400 s 的收据上限。保留 `14m 14s` Cargo 完成行，两端原始模式接受 885.002、889.891、900.000 和 2,400.000 s，拒绝 2,400.001 和 852.998 s。C80 的 0.001 s 反例仍被拒绝。独立对照在两端接受 2,400.000 s 原始副本，同样修改的发布副本在可信采集摘要检查处被拒绝。 [准备计时](../../../23c/entry-20261215/r8-win-bytes/prepare.py#L135) · [收据计时](../../../23c/entry-20261215/r8-win-bytes/verify.py#L187)
- **C82 · 低 · 开放。** `prepare.py` 先把单调钟差舍入到毫秒，再检查上限。Windows 模拟时钟对照将原始钟差设为 2,400.0004 s，生成 `elapsed_seconds=2400.0` 的成功构建记录，2,400.0006 s 被拒绝并清理运行目录。即使启动已耗时 2,400.0002 s，已成功退出的子进程仍可让 `wait(timeout=0)` 返回 0。另用真实已结束的 `cmd.exe` 确认该等待返回 0。可在舍入前用原始钟差检查上限。 [准备计时](../../../23c/entry-20261215/r8-win-bytes/prepare.py#L135)

33 项索引产物与父提交 `daeabede` 逐字节一致，32 份原始采集产物与 `ba08eea7` 一致，共 1,486,803 B。`summary.json` 只更新 6 项辅助文件摘要，恢复原始采集字段后摘要匹配。42 份证据共 1,676,980 B，最大 `artifact-exact.exe.gz.b64` 为 869,407 B，每份均小于 1 MiB。文件均为无 BOM 的 UTF-8 且无 CR，28 份以 LF 结尾，8 份为空，6 份规范 JSON 无末尾换行。 [证据索引](../../../23c/entry-20261215/r8-win-bytes/summary.json)

README 和命令说明的 25 处本地链接均可解析，构建和四例耗时、核验入口与实跑一致。Windows 以工作树和 `ba08eea7` 两种来源按文档各导出 6 个文件，在固定检出上各核验 4 例原始布局副本。新 Cargo 构建和 Bun 四例新采集记为 `not_run`。 [证据说明](../../../23c/entry-20261215/r8-win-bytes/README.md#核验与文件) · [复现命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-实际运行)

原 run、8 个记录子路径和中断目录均不存在，两端回归返回 `temporary_removed=true`，临时克隆、独立对照和 pyc 目录均已清除。两端各 4 份脚本的 `py_compile`、Windows 42 份证据的逐文件空白检查、本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查均通过。工作树仅修改 review 两文件，均保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-win-bytes/cleanup.json)

Windows SUB 归档为 23C 受限证据，R8 为 `partially_closed`。结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收和发布授权均为 `false`，23E 阻断。Workspace gates `50638631393` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50638631393) · [结构化复审](review.json)

## 23C-REVIEW-28 · 2026-12-20 · 975189b5

**C82 关闭。本轮新增问题 0 项。**

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 上，`verify.py` 与 `verify-regressions.py` 均退出 0。每端核验 4 个归档用例、33 项产物和 8 项辅助文件，126 项回归的名称和顺序完全一致。Windows 实盘复核 665 个固定根文件、95 项物料及清理，兼容入口通过旧库存格式 1 的 6 例和 roots 格式 2 的 3 例。WSL 按文档使用 `--skip-git-status`，离线核验通过，Windows 实盘项为 `not_run`。 [核验命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-核验入口) · [回归脚本](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py)

- **C82 · 关闭。** 准备脚本先检查未舍入的单调钟差，再写入毫秒精度的耗时。两端模拟时钟对照均接受 2,400.000 s。启动耗时 2,400.0002 s、模拟子进程在 `wait(timeout=0)` 返回成功时，父提交把 2,400.0004 s 写成 2,400.0 s，本提交在写入前拒绝并清理运行目录。两端的 probe 拒绝发布含该超限耗时的构建记录，`--raw-capture` 在同步构建头和日志摘要后仍退出 1。C80、C81 的边界对照继续通过。 [准备计时](../../../23c/entry-20261215/r8-win-bytes/prepare.py#L135) · [耗时回归](../../../23c/entry-20261215/r8-win-bytes/verify-regressions.py#L396)

33 项索引产物与父提交 `317a8430` 逐字节一致，其中 32 份原始采集产物与 `ba08eea7` 一致，共 1,486,803 B。`summary.json` 仅更新 README、命令、prepare 与回归脚本的 4 项辅助摘要，恢复原始采集字段后摘要匹配。42 份证据共 1,681,321 B，最大文件 `artifact-exact.exe.gz.b64` 为 869,407 B，单文件均小于 1 MiB。全部为无 BOM 的 UTF-8 且无 CR，28 份以 LF 结尾，8 份为空，6 份规范 JSON 无末尾换行。 [证据索引](../../../23c/entry-20261215/r8-win-bytes/summary.json)

README 与命令说明的 25 处本地链接均可解析，构建与四例耗时、核验入口及 126 项回归口径与实跑一致。Windows 按文档从工作树和 `ba08eea7` 各导出 6 个文件，两个固定检出各通过 4 例原始布局核验。新的 Cargo 构建和 Bun CLI 采集均记为 `not_run`。 [证据说明](../../../23c/entry-20261215/r8-win-bytes/README.md#核验与文件) · [复现命令](../../../23c/entry-20261215/r8-win-bytes/commands.md#windows-实际运行)

原 run、8 个记录子路径、前次中断目录和最终临时收据目录均不存在。两端回归报告 `temporary_removed=true`，临时克隆、对照、收据和 pyc 目录均已清除。两端各 4 份脚本的 `py_compile`、Windows 42 份证据的逐文件空白检查、本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查均通过。两份复审文件保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-win-bytes/cleanup.json)

Windows SUB 归档为 23C 受限证据，R8 为 `partially_closed`。复核结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收和发布授权均为 `false`，23E 阻断。Workspace gates `50643894058` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50643894058) · [结构化复审](review.json)

## 23C-REVIEW-29 · 2026-12-21 · b82b3075

**采纳 WSL SUB 四例归档为 23C 受限证据。新增 C83–C92，七项中严重度、三项低严重度。**

`codex/23a-ollvm-probe` 的 `b82b3075` 以 `9701d688` 为直接父提交，全部差异为 `r8-inputs/` 的 34 个新增文件，共 353,326 B，最大为 72,127 B 的 `summary.json`。所有文件逐字节匹配 Git。26 份以 LF 结尾，8 份为空，无 BOM、CR 或超 1 MiB 文件。README 的 7 处本地链接均可解析。旧证据、产品、仓库清单、限额和 CLI 输入在父子提交间均相同。25 项发布产物和 8 项支持文件的摘要全部匹配，复算发布收据的原始采集摘要为 `768f4f09…60ec`。 [提交证据](../../../23c/entry-20261215/r8-inputs/README.md) · [归档索引](../../../23c/entry-20261215/r8-inputs/summary.json)

从 `9701d688` 独立重算 canonical-LF tar，11,223,040 B、894 个普通文件逐项匹配 Git blob，摘要为 `527bddee…d5b0`。固定清单 `e0ae1dc1…a10f` 仅将 `link_directories` 的两根换成隔离根，重建候选字节摘要 `1b6c9ac3…8180`。Cargo 原日志的源 HEAD、快照路径、隔离 target、`-j 2`、成功完成行与 309.327762349 s 收据一致。97,461,928 B 候选 core 的 `29841038…0f50` 在构建、采后、四例记录和基线身份中一致。WSL 实盘重哈希 21 项固定物料与 7 个原生来源。固定搜索根为 7 文件、3,576,136 B，脚本侧加叶子后为 540,447,049 B。 [候选清单](../../../23c/entry-20261215/r8-inputs/candidate-linux.json) · [构建日志](../../../23c/entry-20261215/r8-inputs/cargo.log) · [收据](../../../23c/entry-20261215/r8-inputs/summary.json)

独立 WSL 同型夹具两份均为 536,870,913 B，实际分配 4,096 B，ELF 前缀 1,656 B，`SEEK_DATA=0`、`SEEK_HOLE=4096`，尾部 `SEEK_DATA` 返回 `ENXIO`。脚本为 25 B，只有一个引用。解码原始 trace 后，standalone 的 16 个 syscall 与 1 个 detached 标记相符。core PID 1233 启动后，采样记录中的 TID 1235 以跟随 `statx` 返回普通文件长度 536,870,913 B，对该夹具无被跟踪的打开或读取。script 的 8,233 个 syscall 中，core PID 1309 对应的 TID 1311 打开叶子一次，连续读 8,192 × 65,536 B、1 B 和 EOF。叶子关闭完成于 `1797784551.404335`，脚本打开于 `1797784551.416237`。脚本读取 25 B、EOF 并关闭后，`1797784551.425208` 的跟随 `statx` 再次返回 536,870,913 B，其后没有叶子二次打开或读取。原件逐线程无重叠、在各自用例时窗内。该顺序与源码先用 2 GiB 预算清点库存、再用 512 MiB 预算展开 Runtime 的实现一致。 [standalone trace](../../../23c/entry-20261215/r8-inputs/standalone-over.trace.gz.b64) · [script trace](../../../23c/entry-20261215/r8-inputs/script-over.trace.gz.b64) · [链接身份顺序](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/tools.rs#L228) · [元数据拒绝](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L97)

四条 Bun 1.4.5 的请求 ID、JSON、退出码与原始流逐一对账。基线 miss→hit 成功发布，后两例均为 exit 2 / `X11-CLI-OBF-007` / `identity-resource-budget`。基线 EXE 为 7,689,176 B，摘要 `cdbd6d8e…a14c`，规范嵌入身份 `4ebe5454…3d0d` 与 CLI token、缓存键及 6,933 B 缓存成功记录一致。命中后 EXE mtime 前进 25,267,645,185 ns，缓存目录及两文件的状态一致。两次拒绝前后的 EXE、身份及缓存快照相等，四次运行均退出 0、stdout 为 `310a`、stderr 为空，快照无 IR、BC、staging 残留。四段耗时依次为 27.804、24.867、23.565 和 27.282 s。采样实际平均间隔约 28.63–28.70 ms，树 VmRSS 为采样下界。 [CLI 与状态链](../../../23c/entry-20261215/r8-inputs/summary.json) · [身份](../../../23c/entry-20261215/r8-inputs/baseline.identity.json) · [缓存](../../../23c/entry-20261215/r8-inputs/baseline.success.json)

候选 core 和基线 ELF 均已随采集清理。证据 README 将基线 ELF 的省略归因于压缩并 base64 编码后约 2.9 MiB，超过单文件上限。采集端读取实际 ELF 并核对了唯一嵌入身份及缓存 artifact 字节。本轮独立复核范围为收据、系统调用和夹具，ELF 全文字节与压缩大小的复算、新 Cargo 构建和四例新 Bun CLI 采集均为 `not_run`。 [ELF 与范围说明](../../../23c/entry-20261215/r8-inputs/README.md#bun-cli-实测) · [采集端字节检查](../../../23c/entry-20261215/r8-inputs/probe.py#L570)

Windows Python 3.12.10 与 WSL Python 3.14.4 使用 `--skip-git-status` 的发布核验均通过，Windows 实盘项为 `not_run`，WSL 实盘通过。两套固定 HEAD 稀疏检出各从 `b82b3075` 导出 34 份 LF 文件，打开工作树扫描后分别通过发布布局 25+8 项及原始布局 24+4 项。Windows 完成 245 项回归，WSL 完成同序的 245 项及 3 项清理，共 248 项，两端均报告临时目录已移除。反例涵盖重复键、索引漏项、LF/大小、可信支持文件、候选清单精确字节、生产 HEAD、预热命令、请求 ID、命中 mtime、缓存体积、Cargo 耗时、模式互斥和同路径新采集的模拟对照。两端拒绝 `-O` 与 `-OO`。独立枚举异常对照清除了拥有的 run 并保留原收据。C84–C91 的改写对照均在两端实测，相应发布副本均被固定采集摘要拦截。 [核验入口](../../../23c/entry-20261215/r8-inputs/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-inputs/verify-regressions.py)

### 新问题

- **C83 · 中 · 开放。** `b82b3075` 上按文档执行两端发布核验和 WSL prepare，均在固定 HEAD 检查退出 1，`9701d688` 尚无该批脚本。固定克隆导出原件后可核验历史收据。按克隆的实际位置同步更新新采集模拟收据中的 `checkout_path` 和两组 CLI 参数，原始模式仍以 `checkout path differs` 拒绝。文档需补齐提交后归档入口及固定检出的脚本来源，原始模式还需接受与该检出绑定的实际路径。 [复现命令](../../../23c/entry-20261215/r8-inputs/commands.md) · [HEAD 检查](../../../23c/entry-20261215/r8-inputs/prepare.py#L106) · [路径检查](../../../23c/entry-20261215/r8-inputs/verify.py#L982)
- **C84 · 中 · 开放。** 长度见证按十进制子串匹配。把两例目标 `statx` 的返回掩码改为 `STATX_INO`、各自只保留不跟随查询、把 standalone 尺寸改为 1,536,870,913 B，或把展开侧文件改为目录，原始核验仍通过。需解析成功返回、跟随路径、普通文件类型、有效返回掩码与精确尺寸。 [长度见证](../../../23c/entry-20261215/r8-inputs/verify.py#L661)
- **C85 · 中 · 开放。** 将候选 `execve` 的 TID 或核心夹具事件的 TID 移至采样外，分别可通过原始核验。把用例时窗移到 Unix epoch 后 1 ns 并维持耗时也通过。核验需要将见证绑定到本次候选 PID、确证的工作线程来源及用例时间范围。 [候选与时窗](../../../23c/entry-20261215/r8-inputs/verify.py#L646)
- **C86 · 中 · 开放。** 协调重算 trace 索引后，原始模式接受 1 B 请求返回 65,536 B、记录中未打开的 fd、提前的 EOF、两条同线程记录交换，以及相邻 read 重叠 5 μs。20 μs 重叠对照被拒绝。需核对 fd 生命周期、请求和返回长度、EOF、原始行序与精确完成时刻。 [读取顺序](../../../23c/entry-20261215/r8-inputs/verify.py#L620)
- **C87 · 中 · 开放。** 改错或删除 `summary.core_after`，原始模式仍通过。采集端在四例完成后重读 core，原始核验应要求采后 core 元数据与准备记录相同。 [采后记录](../../../23c/entry-20261215/r8-inputs/probe.py#L570) · [核验入口](../../../23c/entry-20261215/r8-inputs/verify.py#L1003)
- **C88 · 中 · 开放。** 将所有关联快照的 EXE 和缓存 artifact 长度统一改为 1 B、保留身份及摘要，原始模式仍通过。快照需要满足 ELF 头和嵌入身份的最小尺寸，且应核对已知产物摘要对应的长度。 [快照核验](../../../23c/entry-20261215/r8-inputs/verify.py#L565) · [缓存核验](../../../23c/entry-20261215/r8-inputs/verify.py#L866)
- **C89 · 中 · 开放。** 原始模式接受把暂存 strace 可执行文件登记为 1 B、单改解包根而保留来源，以及只保留准备阶段版本首行。原件记录的二进制为 2,370,264 B，两次完整版本输出相同。应绑定暂存路径、来源和可执行文件尺寸，并交叉核对完整版本输出。 [strace 核验](../../../23c/entry-20261215/r8-inputs/verify.py#L171)
- **C90 · 低 · 开放。** baseline-miss 的树峰值改成 744,233 KiB，超过各进程各自峰值之和 1 KiB，原始模式通过。单进程样本数改成 970、总轮数仍为 969 也通过。原件四例均满足两项约束。 [采样计数](../../../23c/entry-20261215/r8-inputs/verify.py#L763)
- **C91 · 低 · 开放。** 命令文档将 2,400 s 描述为含版本探测的上限。脚本给 Cargo 单独计时，两次版本调用各有独立上限。在原始副本保留两次探测的 0.464614375 s，将 Cargo 改为 2,400 s，核验仍通过。应对齐文档的计时范围与实际约束。 [文档](../../../23c/entry-20261215/r8-inputs/commands.md) · [计时实现](../../../23c/entry-20261215/r8-inputs/prepare.py#L295)
- **C92 · 低 · 开放。** WSL 并行目录对照已移除自己负责的 run，因另一个活跃 run 仍存在而报告清理失败。在此期间，已清理的历史收据也不能通过实盘核验。第二个 run 被保留，单独清理后实盘恢复通过。清理和实盘检查应按收据绑定的运行目录报告。 [清理](../../../23c/entry-20261215/r8-inputs/prepare.py#L174) · [实盘检查](../../../23c/entry-20261215/r8-inputs/verify.py#L943)

WSL 确认原 run、清理收据的 16 个子路径、文档所列原始 receipt、strace 解包与两个 .deb、pyc 和中断目录均不存在。本轮临时克隆、回归、反例、稀疏夹具和语法检查均已清理。每端四份脚本的 `py_compile` 通过。Windows 逐文件空白检查 34 份均为 exit 1 且诊断为空，提交差异与本地 `check:docs`、`check:usedocs`、`check:layout` 均通过。两份 review 文件保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-inputs/cleanup.json) · [采集门禁](../../../23c/entry-20261215/r8-inputs/validation.json)

R8 为 `partially_closed`。512 MiB 恰好允许侧、本批 FLA、Windows/macOS 同类 CLI、阻塞 I/O 和整构建硬 RSS/时限待证。R2/R3/R5 为高风险阻断，R4/R7 的剩余覆盖待证。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收和发布授权均为 `false`。Workspace gates `50654503922` 待回填。 [本轮 CI](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50654503922) · [结构化复审](review.json)

## 23C-REVIEW-30 · 2026-12-21 · 548c8cef

**C85–C89、C91–C92 关闭，C83、C84、C90 部分关闭，新增低严重度 C93。** 四例 WSL SUB 继续作为 23C 受限证据。R8 部分关闭，23D 限文档，23E 阻塞。

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 的 `verify.py` 均通过，核验 4 例、25 项发布产物及 8 项支持文件。Windows 实盘为 `not_run`。WSL 按文档使用 `--skip-git-status`，以及另行启用工作树扫描，均复算 21 项固定物料、7 项原生来源并确认收据对应 run 已移除。两端的 `verify-regressions.py` 分别通过 280、285 项，前 280 项同序，均报告 `temporary_removed=true`。WSL 另通过非空收据、采集异常、prepare 清理、并行 run 及自身 run 残留五项对照。 [核验入口](../../../23c/entry-20261215/r8-inputs/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-inputs/verify-regressions.py)

24 项原始采集产物及 `validation.json` 与 `b82b3075` 逐字节一致，共 93,301 B。`summary.json` 仅更新 6 个支持文件摘要，原始采集投影 SHA-256 为 `768f4f091c29ab79b873edf9c2328c4b583bdc786fe4546168d517e5e65d60ec`。34 份文件共 375,530 B，26 份为 UTF-8/LF 且有末尾 LF，8 份为空，最大为 `verify.py` 的 72,557 B，全部小于 1 MiB。两端各通过 4 个脚本的 `py_compile` 和逐文件空白检查，本地三项文档门禁及 `git diff --check` 通过。归档 run 及 16 条绑定子路径均已删除，复核临时副本、检出和编译缓存已清除，工作树中的 `.codex-tmp/` 为本轮前已有。

- **C83（中，部分关闭）。** FIX29 发布命令与两端 raw 路径重绑通过。WSL 按文档把 34 份文件导入 `9701d688` 稀疏检出后，当前版本的发布实盘和 `prepare.check_checkout()` 均通过。切换 `bundle=b82b3075` 后，旧核验器的全局 glob 会把文档创建的 `/root/xiao-r8-inputs-repro.*` 当成 run 残留，退出 1（`leftover isolated run directories remain`）。只替换临时目录前缀后，旧版默认发布核验、工作树扫描及实盘全部通过。 [复现命令](../../../23c/entry-20261215/r8-inputs/commands.md)
- **C84（中，部分关闭）。** 原掩码、跟随标志、文件类型、尺寸及返回值反例均被拒绝。字段匹配未区分结构层级，两端 raw 仍接受仅在嵌套结构中报告目标 `stx_size` 的 standalone 与脚本展开长度见证。 [statx 核验](../../../23c/entry-20261215/r8-inputs/verify.py#L712)
- **C85–C86（关闭）。** 候选 `execve` 与采样 PID 一致，夹具调用绑定采样线程及用例时间范围。原描述符、返回大于请求、提前 EOF、同线程乱序和 5 μs 重叠反例均被拒绝。 [读取与时序核验](../../../23c/entry-20261215/r8-inputs/verify.py#L753)
- **C87–C89（关闭）。** 采后 core 记录必须与准备记录一致。EXE 与缓存 artifact 受尺寸下限、相互一致性及已知摘要对应长度约束。核验逐项绑定 9 份暂存 strace 文件的路径、来源、长度和摘要，并比对两阶段的完整版本输出。 [采后 core](../../../23c/entry-20261215/r8-inputs/verify.py#L1167) · [EXE](../../../23c/entry-20261215/r8-inputs/verify.py#L633) · [strace](../../../23c/entry-20261215/r8-inputs/verify.py#L224)
- **C90（低，部分关闭）。** 原树峰值与采样次数反例均被拒绝。新上限仍会累加同一 PID 切换程序前后的多个峰值。`baseline-hit` 按 PID 取峰值后求和的上界为 583,704 KiB，按程序记录求和为 595,064 KiB。两端 raw 接受 583,705 KiB。 [RSS 核验](../../../23c/entry-20261215/r8-inputs/verify.py#L919)
- **C91–C92（关闭）。** Cargo 独立限 2,400 s，准备阶段版本探测各限 30 s，探针预热各限 60 s，文档与实现一致。WSL 并行对照确认清理及实盘只按收据绑定的 run 执行。 [采集命令](../../../23c/entry-20261215/r8-inputs/commands.md) · [清理](../../../23c/entry-20261215/r8-inputs/prepare.py#L181)
- **C93（低，开放）。** 两端 raw 接受同一工作线程已记录 `detached` 后的夹具 `statx`，并将其作为长度见证。分离标记目前只参与时序比较。C84、C90、C93 的改写副本在发布模式均被固定采集摘要拒绝。 [trace 解析](../../../23c/entry-20261215/r8-inputs/verify.py#L665)

本轮用原始归档和临时对照验证，重新 Cargo 构建和 Bun CLI 采集均记为 `not_run`。仅追加本目录两份 review 记录，未 commit/push。Xiao workspace gates `50662767182` 待回填。 [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50662767182)

## 23C-REVIEW-31 · 2026-12-21 · ae3f4127

**C83、C84、C90、C93 关闭。登记低严重度文档问题 C94。** 四例 WSL SUB 继续作为 23C 受限证据。R8 部分关闭，23D 限文档，23E 阻塞。

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 的 `verify.py` 均通过，核验 4 例、25 项发布产物及 8 项支持文件。Windows 的实盘项为 `not_run`。WSL 有无 `--skip-git-status` 均通过，两次各核验 21 项固定物料、7 项原生来源与归档 run 已移除。`verify-regressions.py` 分别通过 295 项和 300 项，共同的 295 项同序，两端均报告 `temporary_removed=true`。 [核验入口](../../../23c/entry-20261215/r8-inputs/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-inputs/verify-regressions.py)

- **C83（中，关闭）。** 按命令将 `bundle=worktree` 与 `bundle=b82b3075` 各导出 34 份文件到 `9701d688` 稀疏检出，新的 `/root/r8-inputs-repro-XXXXXXXX` 前缀下，两套默认核验的工作树扫描与实盘均通过。现版 `prepare.check_checkout()` 和两个采集入口的 `--help` 通过，两端回归也通过 raw 路径重绑。仅换回 REVIEW-30 的旧前缀时，初版核验退出 1 并报告 `leftover isolated run directories remain`。 [复现命令](../../../23c/entry-20261215/r8-inputs/commands.md)
- **C84（中，关闭）。** 两端拒绝 standalone 与脚本展开侧仅在嵌套结构报告的 `stx_size`、`stx_mask`，拒绝嵌套的 `stx_mode` 和重复顶层尺寸。顶层尺寸正确且另有嵌套时间戳时，raw 核验通过。独立对照也确认脚本叶子 fd 元数据要求顶层模式。 [statx 核验](../../../23c/entry-20261215/r8-inputs/verify.py#L717)
- **C90（低，关闭）。** `baseline-hit` 逐 PID 取最大峰值再求和为 583,704 KiB，按程序记录求和为 595,064 KiB。两端 raw 接受 583,704 KiB，拒绝 583,705 KiB，原样本数约束通过回归。 [RSS 核验](../../../23c/entry-20261215/r8-inputs/verify.py#L956)
- **C93（低，关闭）。** 两端 raw 接受同一 TID 的终止标记，拒绝其后的夹具 `statx` 和重复标记。独立重算临时副本摘要后，两端发布核验拒绝这些语义错误，也用固定采集摘要拦截通过 raw 的边界和终止标记对照。 [trace 解析](../../../23c/entry-20261215/r8-inputs/verify.py#L666)
- **C94（低，开放）。** README 沿用的精确示例 `??? ( <detached ...>` 多了一个空格。原始 trace 与解析器均使用 `???( <detached ...>`，把临时收据改为文档写法后，两端均报 `unparsed trace line`。归档原样通过。 [README 示例](../../../23c/entry-20261215/r8-inputs/README.md)

25 项发布产物（24 项采集产物和 `validation.json`，共 93,301 B）与 `b82b3075` 逐字节一致。`summary.json` 仅更新 README、commands 和两个核验脚本的四项支持摘要，原始采集投影 SHA-256 为 `768f4f091c29ab79b873edf9c2328c4b583bdc786fe4546168d517e5e65d60ec`。34 份文件共 381,301 B，26 份为无 BOM 的 UTF-8/LF 且以 LF 结尾，8 份为空，最大为 `verify.py` 的 73,906 B，全部小于 1 MiB。

两端各 4 份脚本通过 `py_compile`，34 份文件的逐文件空白检查均为 exit 1 且诊断为空。三项本地文档门禁与 `git diff --check` 通过。WSL 的归档 run、16 条绑定子路径、strace 解包目录及本轮回归、临时收据、稀疏检出和编译缓存均已清理。新 Cargo 构建和 Bun CLI 采集记为 `not_run`。

本轮仅更新本目录的两份复核文件，保留历史及 CRLF，未 commit 或 push。Xiao workspace gates `50667078191` 待回填。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50667078191)

## 23C-REVIEW-32 · 2026-12-21 · 909852c9

**C94 关闭。本轮复核未发现新增问题。** README 将精确标记改为 `???( <detached ...>`，与原始 trace 和 `TRACE_DETACHED` 一致。`standalone-over` 的 17 行包含 16 个系统调用事件和 1 个 detached 标记，`script-over` 的 8,233 行均为系统调用事件。两端解析原件通过，在内存副本中换回旧拼写 `??? ( <detached ...>` 后均报告 `unparsed trace line`。 [README 示例](../../../23c/entry-20261215/r8-inputs/README.md#路径级见证与采样口径) · [trace 解析](../../../23c/entry-20261215/r8-inputs/verify.py#L89)

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 实跑 `verify.py` 与 `verify-regressions.py`，均退出 0。两端各核验 4 例、25 项发布产物和 8 项支持文件，分别通过 295、300 项回归，共同的 295 项名称和顺序一致。Windows 实盘项为 `not_run`。WSL 有无 `--skip-git-status` 均通过，各复核 21 项固定物料、7 项原生来源和归档 run 已移除。 [核验命令](../../../23c/entry-20261215/r8-inputs/commands.md) · [回归脚本](../../../23c/entry-20261215/r8-inputs/verify-regressions.py)

25 项发布产物共 93,301 B，与 `b82b3075` 逐字节一致。其中 24 项原始采集产物共 91,889 B。收据内的提交差异限于 README 减少 1 B 和 `summary.json` 同步其辅助 SHA-256，原始采集摘要仍为 `768f4f091c29ab79b873edf9c2328c4b583bdc786fe4546168d517e5e65d60ec`。34 份文件均与 `909852c9` 的 Git blob 一致，共 381,300 B，最大为 `verify.py` 的 73,906 B，单文件均小于 1 MiB。全部为无 BOM、无 CR 的 UTF-8，26 份以 LF 结尾，8 份为空。 [产物索引](../../../23c/entry-20261215/r8-inputs/summary.json)

README 和命令说明的 8 处本地链接均可解析。WSL 按文档向 `9701d688` 的隔离检出分别导出工作树版本与 `b82b3075` 版本，各 34 份，默认核验、工作树检查与实盘检查均通过。3 个 Bash 命令块语法检查通过。两端各 4 份脚本通过 `py_compile`，34 份证据的逐文件空白检查均为 exit 1 且无诊断。本地 `check:docs`、`check:usedocs`、`check:layout` 和 Git 差异检查通过。新 Cargo 构建和 Bun CLI 采集记为 `not_run`。

WSL 归档 run、绑定的 16 条子路径及 strace 解包目录已清理。两端回归均报告 `temporary_removed=true`，复现检出和编译缓存也已清除。既有 `.codex-tmp/` 保留。 [清理收据](../../../23c/entry-20261215/r8-inputs/cleanup.json)

四例 WSL SUB 作为 23C 受限证据，R8 部分关闭，23D 限文档，23E 阻塞。本目录两份复核文件已追加记录，保留历史与 CRLF，未 commit 或 push。Xiao workspace gates `50670604708` 待回填。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50670604708)

## 23C-REVIEW-33 · 2026-12-21 · 4de1806b

**采纳五例 WSL 归档为 23C 受限证据。新增 C95–C101，四项中严重度、三项低严重度。** `codex/23a-ollvm-probe` 上的直接父提交为 `9676ecab`。提交仅新增 `r8-exact512/` 的 44 个文件，共 768,452 B，最大为 270,377 B 的 `exact-512mib.trace.gz.b64`。Git 原件与工作树逐字节一致，36 个非空文件均为无 BOM、无 CR 且以 LF 结尾的 UTF-8，另有 8 个空日志。父子提交的旧证据、产品、manifest、限额及 CLI 输入相同。两份证据文档的 20 处本地链接可解析，34 项发布产物和 9 项支持摘要匹配，原始采集投影为 `b3348c21…3284`。 [证据说明](../../../23c/entry-20261215/r8-exact512/README.md) · [归档索引](../../../23c/entry-20261215/r8-exact512/summary.json)

直接从固定提交重建两个 LF tar，Rust 为 894 个文件、11,223,040 B、`baf85284…80e3`，CLI 为 95 个文件、757,760 B、`55236a0b…ca52`，每个普通文件与 Git blob 一致。候选 manifest `4bcea003…0616` 仅把固定的两个 `link_directories` 换成隔离私有根。Cargo 日志绑定 HEAD、归档、候选、编译路径和隔离 target，记录 `5m 02s` 完成及单一 `cargo_exit 0`，外层墙钟 302.793 s。97,460,912 B 的原候选 core `e66fe238…40c3` 在准备、采后和两份嵌入身份中一致。核对了准备与预热的工具命令、版本、编译链接输出、rustc 原生库列表及固定 strace 暂存记录。WSL 实盘重哈希了 21 项固定物料、7 个原生来源、5 棵 CLI 依赖树，并解析了固定链接器别名。五例样本数及每 PID 峰值关系成立，休眠为 25 ms，墙钟除以取样数约 28.51–28.76 ms。树和 core 的 VmRSS 为采样下界。 [候选清单](../../../23c/entry-20261215/r8-exact512/candidate-linux.json) · [Cargo 日志](../../../23c/entry-20261215/r8-exact512/cargo.log) · [预热与采样](../../../23c/entry-20261215/r8-exact512/summary.json)

独立复算 15 个图节点共 **36 + 52,644,464 + 480,642,764 + 3,576,136 + 7,512 = 536,870,912 B**。按路径重算两份稀疏前缀及零填充的全文件 SHA-256。精确 miss 和 hit 均先后发生两组 `9 项 inventory → 15 项图`，每组 inventory 实读 536,863,364 B、8,208 次 `read`，图实读 536,870,912 B、8,220 次 `read`，计数均含 EOF。逐线程复核了跟随 `statx`、`openat`、fd `statx`、读取、EOF 和关闭。四轮图的末节点 `crtn.o` 均请求并返回 760 B，随后请求 1 B 并返回 0。两组之间另有 36 B 后端指纹读取。原始 miss 共 33,691 个事件，采样记录中的 `lld` PID 786 在两轮之间对补齐对象执行 480,642,764 B 的只读 `mmap`。原始 hit 的 33,589 个事件中无 `ld.lld` 或 `lld` 执行，另有一条终止标记。`fla-over` 的 16 个事件中，core 工作线程 952 跟随 `statx` 得到 536,870,913 B，路径过滤记录中无该夹具的数据访问。固定源码的元数据检查先于打开，库存、后端指纹及链接器访问各自不计入链接输入图预算。 [miss trace](../../../23c/entry-20261215/r8-exact512/exact-512mib.trace.gz.b64) · [hit trace](../../../23c/entry-20261215/r8-exact512/exact-512mib-hit.trace.gz.b64) · [FLA trace](../../../23c/entry-20261215/r8-exact512/fla-over.trace.gz.b64) · [预算源码](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L97)

五条 Bun JSON 的请求 ID、退出、发布 token 和运行输出逐一对账。基线和精确的 miss→hit 分别以 7,689,176 B 和 7,689,592 B ELF 发布，命中后的公开 EXE mtime 分别增加 25,524,625,601 ns 和 49,939,324,889 ns。同组 EXE 摘要、嵌入身份、缓存键和两份缓存文件状态一致。精确 miss 新建第二个缓存项并保留基线项，FLA 以 exit 2 / `X11-CLI-OBF-007` / `identity-resource-budget` 拒绝，前后 EXE、身份和两项缓存均一致。五次实际产物执行皆 exit 0、stdout `310a`、stderr 空，快照无 IR、BC 或 staging 残留。原始 ELF 字节和原候选已清理，本轮通过归档状态链核对其摘要与身份，独立构建得到新的候选及 ELF。 [基线身份](../../../23c/entry-20261215/r8-exact512/baseline.identity.json) · [精确身份](../../../23c/entry-20261215/r8-exact512/exact.identity.json) · [精确缓存](../../../23c/entry-20261215/r8-exact512/exact.success.json)

从 `4de1806b` 将 44 份文件导入 `9676ecab` 的隔离 LF 检出，在同名分支放入 5 棵已有依赖树及指定版本的 strace。发布核验先通过，随后以隔离 target 构建 97,461,296 B x86_64 core `d85f7f59…75f9`，耗时 311.668 s，候选清单嵌入一次。独立复跑墙钟依次为 27.516、24.172、52.161、47.726、21.828 s，重现两组 miss→hit、每轮 15 节点精确读满以及 FLA 元数据拒绝和发布保护。新收据的 `--raw-capture` 通过 5 例、33 项产物和 5 项支持文件，WSL 实盘通过。两份归档、固定物料、依赖树和夹具原件摘要与历史一致。独立构建的 core 与两组 ELF 摘要另记，结果对应本次隔离路径。 [复现入口](../../../23c/entry-20261215/r8-exact512/commands.md#wsl-重新采集) · [采集端 ELF 核对](../../../23c/entry-20261215/r8-exact512/probe.py#L182)

### 新问题

- **C95 · 中 · 复现步骤缺少证据导入。** `4de1806b` 工作树运行准备脚本在构建前以 `checkout is not the pinned production HEAD` 退出 1。文档指定的 `9676ecab` 不含本批脚本，原始核验另要求记录分支为 `codex/23a-ollvm-probe`。本轮在指定提交的同名分支导入 44 个 Git 原件、放入 5 棵依赖树后整批复跑成功。 [复现命令](../../../23c/entry-20261215/r8-exact512/commands.md#wsl-重新采集) · [检出检查](../../../23c/entry-20261215/r8-inputs/prepare.py#L117) · [分支核验](../../../23c/entry-20261215/r8-exact512/verify.py#L546)
- **C96 · 中 · 固定链接器的别名和 PID 绑定不全。** 在命中 trace 补一条解析后路径 `.../bin/lld` 的成功 `execve`，raw 仍返回 `fixed_linker=false`。另一副本把 miss 的 PID 786 整组链接器事件改成未采样 PID 2147000000，raw 仍确认固定链接器执行。原件 miss 的执行者与采样一致，hit 原件两种路径均无执行。 [链接器核验](../../../23c/entry-20261215/r8-exact512/verify.py#L434)
- **C97 · 中 · raw 允许将缓存 ELF 登记成目录。** 把精确项所有相关快照的 `artifact` 改成仅有 `mode` 和 `mtime_ns` 的目录记录，去掉长度和 SHA-256，raw 仍通过精确命中及拒绝保护核验。保留文件类型而将 mtime 统一改到最后一例结束 1,000 s 之后的副本也通过。原件与独立复跑均取得实际缓存字节和一致的状态链。 [发布状态核验](../../../23c/entry-20261215/r8-exact512/verify.py#L297) · [快照类型判断](../../../23c/entry-20261215/r8-inputs/verify.py#L634) · [缓存发布源码](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L588)
- **C98 · 中 · trace 的候选长度与构建记录可互相矛盾。** 将 `fla-over` trace 中预检候选 core 的成功跟随 `statx` 从 97,460,912 B 改为 1 B，其余候选、PID、身份、构建记录不变，raw 仍通过。核验绑定了候选 `execve` 的路径及 PID，预检返回的候选元数据未参与长度比对。 [候选与输入事件核验](../../../23c/entry-20261215/r8-exact512/verify.py#L434) · [归档 trace](../../../23c/entry-20261215/r8-exact512/fla-over.trace.gz.b64)
- **C99 · 低 · 准备与预热的 rustc 版本记录未对账。** 保留 `1.96.0` 版本及 release 字样，将准备阶段 `rustc -vV` 的提交改为 `deadbeef0`、host 改为 `aarch64-unknown-linux-gnu`。原有预热和 x86_64 构建记录不变，raw 仍通过。原件两阶段均为 `ac68faa20`，详细 host 为 `x86_64-unknown-linux-gnu`。 [准备版本检查](../../../23c/entry-20261215/r8-inputs/verify.py#L333) · [预热版本检查](../../../23c/entry-20261215/r8-inputs/verify.py#L486)
- **C100 · 低 · 图的打开前元数据缺少本次读取的时序和权限对账。** 将 miss 首轮 Runtime 脚本的跟随 `statx` 移到前一轮 inventory 的补齐对象仍打开时，保持同线程事件无重叠，raw 仍接受它作为图读取的打开前见证。单将补齐对象的跟随 `statx` 权限由 `0444` 改为 `0666`，描述符和采前后快照仍为 `0444`，raw 也通过。原件两份 exact trace 各有 48 次计费读取，跟随查询均发生于上一描述符关闭之后、对应打开之前，夹具权限与快照一致。 [读取交易核验](../../../23c/entry-20261215/r8-exact512/verify.py#L363) · [元数据核验](../../../23c/entry-20261215/r8-inputs/verify.py#L744)
- **C101 · 低 · 相同 ELF 的压缩记录可在命中时变化。** 仅将精确 hit 的 gzip+base64 长度从 2,885,241 B 改成 2,885,245 B，保留与 miss 相同的 ELF 长度和摘要，raw 仍通过。归档和本轮复跑各自的同字节 ELF 均记录一致的压缩长度。 [ELF 读回核验](../../../23c/entry-20261215/r8-exact512/verify.py#L324) · [压缩记录采集](../../../23c/entry-20261215/r8-exact512/probe.py#L182)

### 核验与清理

Windows Python 3.12.10 和 WSL Python 3.14.4 的默认发布核验均退出 0。Windows 实盘项为 `not_run`，WSL 实盘通过。两端回归分别通过 69、73 项，WSL 多 4 项清理对照。独立临时副本重算修改文件与 trace 的索引后，两端均拒绝重复 manifest 键、错误预热参数、错误 strace 来源和截短版本、0.001 s 对 302 s 的 Cargo 记录、按 PID 求和越界和样本数越界、嵌套长度、仅不跟随的 FLA 查询、分离后事件、跨线程读及相邻读重叠。两端拒绝 `-O`、`-OO`，模拟未舍入耗时 2,400.0004 s 被采集计时拒绝。WSL 收据枚举异常对照删除自有 run，保留既有 sentinel。C96–C101 的 raw 反例在两端通过，对应发布副本均由固定采集摘要拒绝。 [核验器](../../../23c/entry-20261215/r8-exact512/verify.py) · [回归脚本](../../../23c/entry-20261215/r8-exact512/verify-regressions.py)

原始运行根及清理收据所绑的 19 个子路径、原 session、strace/包/收据目录及 `/packages`、`/strace` 均已移除。复跑的 run、隔离检出、外部收据和两端临时对照已清理。两端各 5 个脚本通过 `py_compile`，Bash 复现块语法检查通过，逐文件空白检查每端 44 项均为 exit 1 且无诊断。三项本地文档门禁和 Git 差异检查通过。此次工作树只追加两份 review 记录，原有 CRLF 和 `.codex-tmp/` 保留，未 commit 或 push。 [清理收据](../../../23c/entry-20261215/r8-exact512/cleanup.json) · [原采集门禁](../../../23c/entry-20261215/r8-exact512/validation.json)

R8 维持 `partially_closed`。本批覆盖 WSL 链接输入图的 512 MiB 允许侧与 FLA 字节拒绝，4096 节点、32 层、16,384 令牌的精确允许侧、Windows/macOS 同类 CLI、阻塞 I/O 及整构建硬 RSS 和时限继续待证。结论为 `restricted_23c_continuation_23d_documentation_only`，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。Workspace gates `50676666110` 待回填。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50676666110)

## 23C-REVIEW-34 · 2026-12-21 · 9015366d

**C95、C96、C98–C101 关闭。C97 部分关闭。新增低严重度 C102、C103。** 五例 WSL 归档继续作为 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。

从提交 `9015366d` 的工作树按文档运行四条命令。Windows Python 3.12.10、WSL Ubuntu-26.04 Python 3.14.4 的 `verify.py` 均 exit 0，各核验 5 例、34 项发布产物和 9 项支持文件，工作树检查通过。WSL 实盘复算 21 项固定物料、7 项原生来源和 5 棵 CLI 依赖树，并确认归档 run 已移除。Windows 的实盘项为 `not_run`。两端 `verify-regressions.py` 分别通过 **85 项、90 项**，各自报告 `temporary_removed=true`。WSL 额外执行文档隔离导入和四项清理回归。 [核验器](../../../23c/entry-20261215/r8-exact512/verify.py) · [回归](../../../23c/entry-20261215/r8-exact512/verify-regressions.py)

两端分别比对当前工作树与 44 份 Git blob，全部逐字节一致。对比 `4de1806b` 的 34 项发布产物及索引摘要全同，39 个文件原样保留。证据目录内五个变化文件为 README、commands、summary 和两份核验脚本。summary 仅更新四项支持摘要，原始采集投影 SHA-256 仍为 `b3348c2198be460f734177625f88ff1ef069622dbe8038e56e42eb02898b3284`。归档由 768,452 B 增至 **782,076 B**，最大单件 `exact-512mib.trace.gz.b64` 为 270,377 B。36 个非空文件为无 BOM、无 CR 且以 LF 结尾的 UTF-8，另有 8 个空日志。文档 21 处本地链接和两个 Bash 块均通过检查。 [归档说明](../../../23c/entry-20261215/r8-exact512/README.md) · [归档索引](../../../23c/entry-20261215/r8-exact512/summary.json)

- **C95（关闭）。** 按文档在 WSL 隔离检出中将同名分支固定到 `9676ecab`，逐字节导入 `4de1806b` 的 44 个文件，核对了 5 棵依赖树。raw 的 detached 分支对照被拒绝。 [复现命令](../../../23c/entry-20261215/r8-exact512/commands.md#固定检出与证据导入) · [导入回归](../../../23c/entry-20261215/r8-exact512/verify-regressions.py#L344)
- **C96（关闭）。** 链接器识别 `ld.lld` 和解析后的 `lld`。命中侧拒绝链接器执行，miss 要求执行 PID 与采样链接器进程一致。相关回归在两端通过。 [链接器核验](../../../23c/entry-20261215/r8-exact512/verify.py#L539)
- **C97（中，部分关闭）。** 缓存 ELF 要求普通文件字段，并与公开 ELF 核对长度、SHA-256 和权限。目录形式和采集结束后的 mtime 均被拒绝。独立临时对照仅把精确项缓存 ELF 的 mtime 改为创建该项的 `exact-512mib` 开始前 1 秒，两端 raw 仍通过。核验用 `baseline-miss` 的开始时间作下界，生产实现是在当前 miss 内写入缓存文件。 [快照核验](../../../23c/entry-20261215/r8-exact512/verify.py#L263) · [缓存写入](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L589)
- **C98（关闭）。** 候选 core 要有执行前的跟随 `statx` 见证，长度与构建记录一致。错误尺寸、nofollow 及缺少尺寸掩码的对照均被拒绝。 [core 长度核验](../../../23c/entry-20261215/r8-exact512/verify.py#L469)
- **C99（关闭）。** 准备阶段 `rustc -vV` 比对固定记录和 x86_64 host，首行与预热版本一致。提交、host 和版本不一致的对照均被拒绝。 [rustc 核验](../../../23c/entry-20261215/r8-exact512/verify.py#L590)
- **C100（关闭）。** 跟随 `statx` 绑定对应读取线程和打开前时窗，并要求发生于前一描述符关闭后。夹具路径及描述符的 `statx` 权限与快照核对。原时序、路径权限和描述符权限反例均被拒绝。 [读取核验](../../../23c/entry-20261215/r8-exact512/verify.py#L382)
- **C101（关闭）。** 相同 ELF 摘要绑定 ELF 长度和 gzip+base64 长度。改变精确 hit 长度或同时改变已知摘要对应的 miss、hit 长度，均被拒绝。 [压缩长度核验](../../../23c/entry-20261215/r8-exact512/verify.py#L645)

- **C102（低，开放）。** 两端 raw 接受缓存命名空间带普通文件字段且仍含子目录和文件的快照。允许路径集合与其节点类型尚未绑定。 [快照核验](../../../23c/entry-20261215/r8-exact512/verify.py#L263) · [共享字段核验](../../../23c/entry-20261215/r8-inputs/verify.py#L634)
- **C103（低，开放）。** 复现命令导入 `4de1806b` 的 44 个原件后直接从该目录运行 raw 核验。实际执行的核验器为 blob `9577e4a5`，本轮复核的版本为 `af2e373a`。按文档完成重采集只会运行前版 raw 检查。 [复现命令](../../../23c/entry-20261215/r8-exact512/commands.md#固定检出与证据导入)

WSL 确认归档 run 及 19 条子路径、原 session、`/packages`、`/strace` 和 REVIEW-33 的复跑 run 均已移除。两端无本轮核验、回归、编译或对照临时目录残留，证据目录仍只有 44 个原有路径。两端各 5 个脚本通过 `py_compile`，本地 docs、usedocs、layout 门禁通过。本轮执行归档核验、回归及隔离导入，完整 Cargo 构建与 CLI 重采集记为 `not_run`。仅追加两份复核记录并更新 JSON 当前状态，保留历史和原 CRLF，未 commit/push。 [清理收据](../../../23c/entry-20261215/r8-exact512/cleanup.json)

结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收及发布授权均为 `false`。Workspace gates `50683031667` 待回填。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50683031667)

## 23C-REVIEW-35 · 2026-12-21 · 4c4e8115

**C97 剩余、C102、C103 关闭。新增低严重度 C104，父提交也可复现。** 五例 WSL 归档继续作为 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。

- **C97（关闭）。** 基线和精确缓存项的目录、`artifact`、`success.json` 均按各自创建 miss 的时窗核验。Windows 和 WSL 各通过 24 个边界对照，接受开始及结束的纳秒边界，拒绝越界 1 ns。REVIEW-34 的原对照把精确缓存 ELF 的 mtime 置于其创建开始前 1 秒，父提交仍接受，`4c4e8115` 在两端均拒绝。 [缓存时窗核验](../../../23c/entry-20261215/r8-exact512/verify.py#L285)
- **C102（关闭）。** 两端均拒绝把命名空间和身份目录登记为普通文件、把 `artifact` 或 `success.json` 登记为目录，以及在 `artifact` 下增加子节点。 [缓存路径及类型核验](../../../23c/entry-20261215/r8-exact512/verify.py#L278)
- **C103（关闭）。** WSL 回归执行文档的隔离检出和导入块，逐字节比对 `4de1806b` 的 44 个原件，再覆盖并比对 `4c4e8115` 工作树的 44 份文件，复核 5 棵依赖树。从固定在 `9676ecab` 的同名分支隔离检出执行发布核验，再以修订版核验器（Git blob `af3b479e`）验证临时 raw 收据。正例通过工作树与实盘检查，提前 1 秒的反例退出 1。 [复现命令](../../../23c/entry-20261215/r8-exact512/commands.md#固定检出与证据导入) · [隔离核验回归](../../../23c/entry-20261215/r8-exact512/verify-regressions.py#L374)
- **C104（低，开放）。** 创建精确缓存项时，生产代码将目录重命名到命名空间下，WSL 实测该操作推进父目录 mtime。`exact-512mib` 新增缓存项后的所有快照若仍沿用基线命名空间 mtime，两端 raw 在 `9015366d` 和 `4c4e8115` 均接受。现有检查沿用基线 miss 的开始作为下界，并要求该时间不超过当前快照的时窗上界且不倒退。原收据的命名空间 mtime 位于精确 miss 时窗内，发布核验也以固定采集摘要拒绝这一变动。 [快照时窗](../../../23c/entry-20261215/r8-exact512/verify.py#L284) · [状态转换](../../../23c/entry-20261215/r8-exact512/verify.py#L372) · [缓存发布](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation.rs#L617)

按文档运行四条命令，均 exit 0。Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 的 `verify.py` 各核验 5 例、34 项发布产物及 9 项支持文件，工作树检查通过。Windows 实盘项为 `not_run`。WSL 实盘复算 21 项固定物料、7 项原生来源、5 棵 CLI 依赖树并确认归档 run 已移除。`verify-regressions.py` 分别通过 **90 项、97 项**，各报告 `temporary_removed=true`。WSL 多出的 7 项为 3 项隔离导入和修订版 raw 检查、4 项清理对照。完整 Cargo 构建和 CLI 重采集记为 `not_run`。 [发布核验命令](../../../23c/entry-20261215/r8-exact512/commands.md#发布核验)

两端的 44 份工作树文件均与 `4c4e8115` 的 Git 对象逐字节一致。相对 `9015366d` 和 `4de1806b` 均有 39 份文件逐字节一致，包含 33 项原始采集产物和 `validation.json`。归档只有 README、commands、summary 和两份核验脚本发生变化。`summary.json` 仅刷新四项支持摘要，原始采集投影 SHA-256 为 `b3348c2198be460f734177625f88ff1ef069622dbe8038e56e42eb02898b3284`。归档由 782,076 B 增至 **786,833 B**，最大单件 `exact-512mib.trace.gz.b64` 为 270,377 B。36 份非空文件为无 BOM、无 CR、以 LF 结尾的 UTF-8，另有 8 份空日志。文档 21 处本地链接和两个 Bash 块通过检查。两端各 5 个脚本通过 `py_compile`，各 44 份归档文件的逐件空白检查通过。本地 docs、usedocs、layout 门禁及 `git diff --check` 通过。 [归档说明](../../../23c/entry-20261215/r8-exact512/README.md) · [归档索引](../../../23c/entry-20261215/r8-exact512/summary.json)

WSL 原 run 及收据记录的 19 个子路径、原 session、REVIEW-33 复跑 run、`/packages` 和 `/strace` 均不存在。另有复核前已存在的空目录 `/root/r8-exact512-session-a2g1qz8s`。两端本轮隔离检出、回归、临时对照及编译目录均已清理。复核文件保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-exact512/cleanup.json)

结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收及发布授权均为 `false`。Workspace gates `50686350711` 待回填。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50686350711)

## 23C-REVIEW-36 · 2026-12-21 · db4d46c3

**C104 关闭。复核范围内未发现新问题。** 五例 WSL 归档继续作为 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。

命名空间 mtime 须落在最近一次创建缓存项的 miss 时窗内，新增精确项时须严格前进。原收据的命名空间 mtime 较基线前进 79,222,928,630 ns，落在精确 miss 结束前 52,520,158 ns。Windows 和 WSL 的独立 `--raw-capture --offline-only` 命令行对照各执行 10 项。原始快照和基线、精确 miss 的起止边界均退出 0，提前或延后 1 ns 均退出 1，精确项创建后沿用基线 mtime 也退出 1。 [缓存时窗与状态转换](../../../23c/entry-20261215/r8-exact512/verify.py#L285) · [C104 回归](../../../23c/entry-20261215/r8-exact512/verify-regressions.py#L203)

按文档运行四条命令，均 exit 0。Windows Python 3.12.10 与 WSL Ubuntu-26.04 Python 3.14.4 的 `verify.py` 各核验 5 例、34 项发布产物和 9 项支持文件，工作树检查通过。WSL 实盘核对 21 个固定物料、7 个原生来源、5 棵 CLI 依赖树和固定链接器别名，并确认归档 run 已移除。`verify-regressions.py` 分别通过 **95 项、102 项**，均报告 `temporary_removed=true`。WSL 回归执行文档隔离导入，对照 Git 原件和当前工作树各 44 份文件，再从隔离检出运行修订版发布及 raw 核验。完整 Cargo 构建和 CLI 重采集记为 `not_run`。 [发布核验与隔离导入](../../../23c/entry-20261215/r8-exact512/commands.md)

两端 44 份归档与 `db4d46c3` 的 Git 对象逐字节一致。相对 `4c4e8115` 和 `4de1806b` 各有 39 份逐字节一致，包含 33 项原始采集产物及 `validation.json`。归档内变化为 README、commands、summary 及两个核验脚本，summary 仅刷新四项支持文件摘要。原始采集投影 SHA-256 仍为 `b3348c2198be460f734177625f88ff1ef069622dbe8038e56e42eb02898b3284`。合计 **788,554 B**，较父提交增加 1,721 B，最大文件 `exact-512mib.trace.gz.b64` 为 270,377 B。36 份非空文件为无 BOM、无 CR、以 LF 结尾的 UTF-8，另有 8 份空日志。 [归档说明](../../../23c/entry-20261215/r8-exact512/README.md) · [归档索引](../../../23c/entry-20261215/r8-exact512/summary.json)

21 处本地链接、一个 PowerShell 和两个 Bash 命令块通过检查。两端各 5 个脚本通过 `py_compile`，44 份归档文件逐件空白检查通过。本地 docs、usedocs、layout 门禁及 `git diff --check` 通过。WSL 原 run 及收据记录的 19 条子路径、原 session、REVIEW-33 复跑 run、`/packages` 和 `/strace` 均不存在。两端本轮隔离检出、回归、命令行对照和编译临时目录均已清理。既有的 WSL 空目录 `/root/r8-exact512-session-a2g1qz8s` 保留，两份复核文件保留 CRLF。 [清理收据](../../../23c/entry-20261215/r8-exact512/cleanup.json)

结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收及发布授权均为 `false`。Workspace gates `50689423915` 待回填。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50689423915)

## 23C-REVIEW-37 · 2026-12-21 · 9e13b697

**新增 4 项中、3 项低严重度问题。** 11 例 WSL 归档纳入 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。完整 23B、23C 签收和发布授权均为 `false`。

| 实跑环境 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| 在 `9e13b697` 按发布文档执行 | `verify.py` / `verify-regressions.py` 均 exit 1，HEAD 不符 | 同左 |
| 在 `52202d46` 隔离检出中导入 75 个 Git 原件 | `verify.py` exit 0。原样回归 exit 1，raw 夹具路径不符 | `verify.py` exit 0，实盘核对 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树和链接器别名。原样回归 exit 1，raw 夹具路径不符 |
| 仅在临时 raw 测试收据中替换原采集的 `checkout_path` | exit 0，报告 **106** 项、`temporary_removed=true` | exit 0，报告 **111** 项、`temporary_removed=true` |

两端发布核验均复核 11 例、65 项产物、9 项支持文件及 7 份 trace。Windows 实盘检查为 `not_run`。WSL 隔离检出从可信工作树复制了 5 棵锁定版本的 Bun 依赖树。回归对照保留显式错误路径用例，覆盖归档、身份、样本、trace、缓存时窗与路径类型。WSL 另运行 1 项离线导入及 4 项清理对照。 [发布与复现命令](../../../23c/entry-20261215/r8-exact-graph/commands.md) · [回归脚本](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py)

- **C105（中）· 发布命令在证据提交上不可用。** 文档从仓库根执行四条命令，核验器要求检出恰为采集父提交 `52202d46`。两端四条命令均报 `checkout HEAD differs`。该检查先于 `--skip-git-status`。 [发布命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#发布核验) · [检出检查](../../../23c/entry-20261215/r8-exact-graph/verify.py#L84)
- **C106（中）· 回归夹具绑定原采集绝对路径。** `verifier_raw_archive()` 保留 `/mnt/d/project/Xiao/Xiao`。在两端固定父提交的临时检出中，首个期望 `artifact index` 的 raw 对照先报 `raw trusted checkout path differs`。诊断复跑仅将临时 raw 夹具中的原路径映射到本地隔离检出。 [raw 路径检查](../../../23c/entry-20261215/r8-exact-graph/verify.py#L891) · [夹具生成](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L628)
- **C107（中）· WSL 文档的隔离导入缺少 Bun 依赖。** 原样运行 Bash 块 exit 1，首个缺项为 `node_modules/.bun/ansi-regex@6.3.0/node_modules/ansi-regex/package.json`。WSL 导入回归给命令加了 `--offline-only`，因此跳过这项实盘检查。补齐 5 棵依赖树后发布核验通过。 [隔离检出步骤](../../../23c/entry-20261215/r8-exact-graph/commands.md#固定检出与证据导入) · [WSL 导入回归](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L554)
- **C108（中）· raw 漏查命中和拒绝用例的链接器见证。** 在 Windows 和 WSL 给 `exact-4096-nodes-hit` 或 `over-depth-33` 的临时 raw 收据补一条固定链接器 RSS 采样，核验仍通过。同样的对照在有 trace 的 `exact-32-depth-hit` 被拒绝。三例拒绝的 trace 过滤器排除了固定链接器路径，两例基线及节点、令牌精确命中未采 trace。原归档的命中、拒绝用例均无固定链接器采样。 [trace 过滤器](../../../23c/entry-20261215/r8-exact-graph/probe.py#L353) · [链接器核验](../../../23c/entry-20261215/r8-exact-graph/verify.py#L725)
- **C109（低）· 新 ELF 摘要的压缩长度缺少 miss/hit 对账。** 两端用一致的新测试摘要替换节点组 ELF 摘要，再单改 hit 的 gzip+base64 长度 `2,889,985 → 2,889,989 B`，raw 仍通过。原摘要的同一反例 exit 1，原收据的各组压缩长度一致。 [压缩长度核验](../../../23c/entry-20261215/r8-exact-graph/verify.py#L801) · [同组 ELF 对账](../../../23c/entry-20261215/r8-exact-graph/verify.py#L970)
- **C110（低）· README 三组查找数各少 4 次。** 固定源码对搜索根外的显式 Runtime 脚本逐级计入 4 个祖先，再加 11 次原生库查找、24 次启动对象祖先查找及每条脚本引用 1 次。节点、深度、令牌每轮分别为 **4,122 / 71 / 4,120**，文档写作 **4,118 / 67 / 4,116**。三项均低于 65,536。 [README 数值](../../../23c/entry-20261215/r8-exact-graph/README.md#实测) · [祖先计费](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/link_text.rs#L114)
- **C111（低）· 回归总数少计 1 项。** 主循环前实际执行 2 个正例、7 个反例，计数仍为 `count += 8`。循环执行 85 + 13 项，WSL 额外执行 5 项。脚本报告 106/111，把所有执行的对照计入为 107/112。 [固定对照与计数](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L588)

归档中的 4,096 节点、32 层、16,384 令牌各自 miss 发布成功、随后 hit。三个 +1 对照分别返回 exit 2 和 `X11-CLI-OBF-007/identity-resource-budget`、`X11-CLI-OBF-003/link-script-depth`、`X11-CLI-OBF-007/link-script-token-budget`。请求 ID、耗时、RSS、夹具数、四组身份及缓存收据和 README 对得上，查找数偏差见 C110。每例的 ELF 运行收据均为 exit 0、stdout `1\n`、stderr 空。命中时同字节 ELF 的 mtime 前进、缓存保持一致。三次拒绝的前后 ELF、身份、缓存与残留快照一致。7 份 `execve,read` 归档的摘要及读取账本通过核验。WSL 用固定 clang 重编 448 B 叶子对象，字节与归档一致。候选 core 和发布 ELF 的原字节已清理，本轮核对其归档摘要、身份和状态链。完整 Cargo 构建和 11 例 CLI 重采集为 `not_run`。 [采集收据](../../../23c/entry-20261215/r8-exact-graph/summary.json) · [证据说明](../../../23c/entry-20261215/r8-exact-graph/README.md)

`9e13b697` 相对 `52202d46` 只新增此目录的 75 个普通文件。两端逐字节比对工作树和 Git blob，57 个非空文件均为 UTF-8、无 BOM、无 CR、以 LF 结尾，另有 18 份空日志。合计 **1,047,751 B**，距 1 MiB 上限差 **825 B**。最大文件 `summary.json` 为 339,128 B。独立复算 894 个文件、11,223,040 B 的源码 tar 及 95 个文件、757,760 B 的 CLI tar。候选清单只改 `link_directories`。Cargo 隔离 target、`--locked --offline -j 2`、exit 0、307.346 s 与归档匹配。两端各 5 个脚本通过 `py_compile`，各 75 个文件通过空白检查，9 个归档本地链接可解析。本地 docs、usedocs、layout 和 `git diff --check` 通过。 [候选清单](../../../23c/entry-20261215/r8-exact-graph/candidate-linux.json) · [Cargo 日志](../../../23c/entry-20261215/r8-exact-graph/cargo.log) · [原门禁收据](../../../23c/entry-20261215/r8-exact-graph/validation.json)

WSL 原 run、47 个收据子路径及外部 strace 暂存树均不存在，相关前缀扫描无残留。本轮两端的临时检出、回归、对照及编译目录均已清理。复核前已存在的 `.codex-tmp/` 保留，两份 review 文件保留工作树 CRLF。Workspace gates **50699889409 待回填**。 [清理收据](../../../23c/entry-20261215/r8-exact-graph/cleanup.json) · [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50699889409)

## 23C-REVIEW-38 · 2026-12-21 · ebbb7e2f

**C105–C111 全部关闭。新增 1 项低严重度问题 C112。** 11 例 WSL 归档继续纳入 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。完整 23B、23C 签收和发布授权均为 `false`。

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify.py` | exit 0，工作树检查通过 | exit 0，工作树检查及实盘核验通过 |
| `verify-regressions.py` | exit 0，118 项，`temporary_removed=true` | exit 0，124 项，`temporary_removed=true` |

发布核验在两端各复核 11 例、65 项发布产物、9 项支持文件和 7 份 trace。WSL 另外复核 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树及固定链接器别名。完整 Cargo 构建和 11 例 CLI 重采集为 `not_run`。 [发布与复现命令](../../../23c/entry-20261215/r8-exact-graph/commands.md) · [归档说明](../../../23c/entry-20261215/r8-exact-graph/README.md)

- **C105 已关闭。** `ebbb7e2f` 按文档默认参数通过。向 `9e13b697` 隔离检出导入修订后的证据时，两端默认调用均报告 6 个证据文件已修改，按文档加 `--skip-git-status` 后通过。生产输入已变的提交仍被拒绝。 [检出核验](../../../23c/entry-20261215/r8-exact-graph/verify.py#L88)
- **C106 已关闭。** raw 回归夹具在生成时使用实际检出路径。两端临时检出的 raw 正例通过，显式错误路径反例被拒绝。 [隔离检出回归](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L621) · [raw 夹具](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L742)
- **C107 已关闭。** WSL 回归执行文档中的隔离导入并通过实盘核验，移除隔离副本中的 `ansi-regex` 依赖树后，核验以 exit 1 报告缺少对应 `package.json`。 [隔离导入命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#固定检出与证据导入) · [WSL 导入回归](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L598)
- **C108 已关闭。** 两端均拒绝命中或拒绝用例中的固定链接器 RSS 样本，也拒绝有 trace 的 miss 多出一个链接器 PID。有 trace 的 miss 还逐一绑定 RSS PID 与 `execve`。32 层 hit 有链接器路径 trace，未录该路径的其余命中与拒绝用例以 RSS 采样为见证。 [RSS 与 trace 核验](../../../23c/entry-20261215/r8-exact-graph/verify.py#L747) · [链接器回归](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L484)
- **C109 已关闭。** 核验按 ELF 摘要对账原始和压缩编码长度。两端均接受新测试摘要且长度一致的收据，拒绝同摘要 hit 的 gzip+base64 长度增加 4 B。 [ELF 长度核验](../../../23c/entry-20261215/r8-exact-graph/verify.py#L1024) · [压缩长度回归](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L515)
- **C110 已关闭。** 依据固定源码复算，Runtime 脚本祖先 4 次、原生库探测 11 次、启动对象祖先 24 次，再按脚本引用计数，节点、深度、令牌每轮分别为 **4,122 / 71 / 4,120**。与 README、summary 一致，两端均拒绝旧计数。 [说明](../../../23c/entry-20261215/r8-exact-graph/README.md#实测) · [查找数核验](../../../23c/entry-20261215/r8-exact-graph/verify.py#L1033)
- **C111 已关闭。** 11 个固定对照、88 个通用用例、16 个 core 用例、3 个检出对照合计 118 项。WSL 增加 2 个导入与 4 个清理对照，合计 124 项。实跑、README、commands、summary 与 validation 一致。 [回归计数](../../../23c/entry-20261215/r8-exact-graph/verify-regressions.py#L659)
- **C112（低，开放）· 重采集在准备完成后退出会留存运行目录。** 文档的 EXIT trap 只删除 `scratch`，`prepare.py` 创建的 `run` 位于独立的 `/root/xiao-r8-exact-graph-*` 路径。用文档原 trap 和临时目录模拟准备完成后、采集启动前退出，暂存目录被清除，模拟 run 仍在。父提交也存在此缺口。 [重采集与退出清理](../../../23c/entry-20261215/r8-exact-graph/commands.md#固定检出与证据导入)

两端各将 75 份文件与 `ebbb7e2f` 的 Git blob 逐字节比对。相对 `9e13b697`，64 项原始采集产物及 5 项采集支持文件字节一致，原始采集投影 SHA-256 仍为 `68eac853910e425dca38168d7ed55f065d10894137cf346d8cf6faf8be1504d9`。归档共 **1,017,441 B**，低于 1 MiB 上限 **31,135 B**，最大文件 `summary.json` 为 299,725 B。57 份非空文件均为无 BOM、无 CR、以 LF 结尾的 UTF-8，另有 18 份空日志。 [采集收据](../../../23c/entry-20261215/r8-exact-graph/summary.json) · [门禁收据](../../../23c/entry-20261215/r8-exact-graph/validation.json)

9 处归档本地链接、1 个 PowerShell 和 2 个 Bash 命令块均通过检查。两端各 5 个脚本通过 `py_compile`，各 75 个归档文件通过空白检查。本地 docs、usedocs、layout 与 `git diff --check` 通过。WSL 原 run、收据中的 47 个子路径和外部 strace 暂存树均不存在。本轮临时检出、回归、对照和编译目录均已移除。既有 `.codex-tmp/` 保留，两份 review 文件维持工作树 CRLF。Workspace gates **50707195777 待回填**。 [清理收据](../../../23c/entry-20261215/r8-exact-graph/cleanup.json) · [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50707195777)

## 23C-REVIEW-39 · 2026-12-21 · a6656212

**C112（低，部分关闭）。** WSL 用文档中的 EXIT trap、模拟 prepare 成功输出和真实的 `prepare.py --cleanup` 做退出对照。成功记录完整落盘后，在 probe 启动前退出，两版均保留 exit 91。父版只移除 scratch，修订版移除 run 和 scratch。路径与记录不匹配时保留 run，标记错误时由 `prepare.py --cleanup` 拒绝删除并退出 1，run 已不存在时正常退出。 [退出清理](../../../23c/entry-20261215/r8-exact-graph/commands.md#固定检出与证据导入)

- **C112 剩余问题。** 对照在读取准备进度行后关闭重采集 shell 的标准输出下游。模拟 prepare 成功退出，`tee` 收到 `SIGPIPE`，管道两端退出码为 `0 / 141`。`prepare.stdout` 只保留进度行，EXIT trap 移除 scratch 并退出 141，正确标记的 run 仍在。对照结束后通过真实清理命令移除了该目录。 [采集命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#暂存-strace采集和核验)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify.py` | exit 0，工作树检查通过 | exit 0，工作树及实盘检查通过 |
| `verify-regressions.py` | exit 0，118 项，`temporary_removed=true` | exit 0，124 项，`temporary_removed=true` |

默认发布命令在两端各核验 11 例、65 项发布产物、9 项支持文件和 7 份 trace。WSL 额外复核 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树和固定链接器别名。回归项数与 README、commands、summary 和 validation 一致。完整 Cargo 构建和 11 例 CLI 重采集记为 `not_run`。 [发布命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#发布核验) · [门禁收据](../../../23c/entry-20261215/r8-exact-graph/validation.json)

两端各将 75 份归档与 `a6656212` 的 Git blob 逐字节比对。相比 `ebbb7e2f`，归档只改 `commands.md` 及 `summary.json` 的对应支持文件摘要，原始 64 项采集产物和 5 项采集支持文件与 `9e13b697` 一致。原始采集投影 SHA-256 为 `68eac853910e425dca38168d7ed55f065d10894137cf346d8cf6faf8be1504d9`。归档 **1,018,137 B**，低于 1 MiB **30,439 B**。57 份非空文件均为无 BOM、无 CR、以 LF 结尾的 UTF-8，另有 18 份空日志。 [采集收据](../../../23c/entry-20261215/r8-exact-graph/summary.json)

9 处归档本地链接、1 个 PowerShell 和 2 个 Bash 命令块通过检查。两端各 5 个脚本通过 `py_compile`，各 75 份归档通过空白检查。本地 docs、usedocs、layout 门禁与提交 `git diff --check` 通过。WSL 原 run、收据中的 47 个子路径及外部 strace 暂存树均不存在。本轮回归、编译及退出对照的临时路径均已移除，既有 `.codex-tmp/` 保留，两份复核文件维持工作树 CRLF。 [清理收据](../../../23c/entry-20261215/r8-exact-graph/cleanup.json)

11 例 WSL 归档继续纳入 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。完整 23B、23C 签收及发布授权均为 `false`。Workspace gates **50710564734 待回填**。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50710564734)

## 23C-REVIEW-40 · 2026-12-21 · 90214970

**C112 剩余关闭。新增低严重度 C113。** 11 例 WSL 归档继续作为 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。

- **C112（关闭）。** WSL 对照重放父版和当前版的 prepare 命令与 EXIT trap，以轻量输出替代构建，调用真实 `prepare.py --cleanup`。关闭 stdout 下游后，父版管道返回 `0 / 141`，`prepare.stdout` 只有进度行，trap 清理 scratch 后留下 run。当前版保存完整 `prepared` 回执，`cat` exit 141 后仍继续。在 probe 前注入 exit 91，trap 保留 91 并清理 run 与 scratch。prepare 失败对照保存 stdout 和 stderr，保留 exit 37。路径不符及标记错误的对照保留 run。 [采集命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#暂存-strace采集和核验)
- **C113（低，开放）。** stdout 持续关闭时，真实 probe 的收据写入和 run 清理完成，随后 `Raw capture complete` 的输出触发 `BrokenPipeError`。WSL shell exit 120，末尾的 `verify.py --raw-capture` 未执行，scratch 和本次收据随 trap 清理。轻量采集对照在 stdout 打开时能到达 raw 核验，在两版进入 probe 后关闭 stdout 均复现失败。独立运行归档 raw 核验，stdout 打开时 exit 0，关闭时在输出结果阶段 exit 120。 [采集命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#暂存-strace采集和核验) · [probe 完成输出](../../../23c/entry-20261215/r8-inputs/probe.py#L647)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify.py` | exit 0，工作树检查通过 | exit 0，工作树及实盘检查通过 |
| `verify-regressions.py` | exit 0，118 项，`temporary_removed=true` | exit 0，124 项，`temporary_removed=true` |

发布命令在两端各核验 11 例、65 项发布产物、9 项支持文件和 7 份 trace。WSL 复核 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树和链接器别名。回归项数与 README、commands、summary、validation 一致。9 处归档本地链接、1 个 PowerShell 与 2 个 Bash 命令块均通过检查。完整 Cargo 构建及 11 例 CLI 重采集记为 `not_run`。 [发布命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#发布核验) · [门禁收据](../../../23c/entry-20261215/r8-exact-graph/validation.json)

两端各将 75 份归档与 `90214970` 的 Git blob 逐字节比对。相对 `a6656212`，归档内只改了 `commands.md` 和 `summary.json` 中对应的 SHA-256。64 项原始采集产物和 5 项采集支持文件与 `9e13b697` 字节一致，采集投影 SHA-256 为 `68eac853910e425dca38168d7ed55f065d10894137cf346d8cf6faf8be1504d9`。归档共 **1,018,338 B**，低于 1 MiB **30,238 B**。57 份非空文件为无 BOM、无 CR 且以 LF 结尾的 UTF-8，另有 18 份空日志。 [归档索引](../../../23c/entry-20261215/r8-exact-graph/summary.json)

WSL 确认原始 run、收据中的 47 个子路径及外部 strace 暂存树均已移除。两端回归、编译及断管对照的临时路径已清理。两端各 5 个 Python 脚本通过 `py_compile`，各 75 份归档通过空白检查。本地 docs、usedocs、layout 门禁与 `git diff --check` 通过。仅更新两份 review 文件，保留历史、工作树 CRLF 和既有 `.codex-tmp/`，未 commit/push。 [清理收据](../../../23c/entry-20261215/r8-exact-graph/cleanup.json)

结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收及发布授权均为 `false`。Workspace gates **50713585790 待回填**。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50713585790)

## 23C-REVIEW-41 · 2026-12-21 · 4f24e5c5

**C113 已关闭。本轮发现低严重度 C114，父提交已有此缺口。** 11 例 WSL 归档继续作为 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。完整 23B、23C 签收和发布授权均为 `false`。

- **C113（低，关闭）。** prepare、probe 和 raw 核验各自将 stdout 和 stderr 写入同一份日志。`cat` 回显断管时，后续步骤仍以各命令的退出码为准。WSL 对照沿用文档的 Bash 命令和 EXIT trap，以轻量夹具替代构建和 CLI 采集，实跑 probe 入口、收据写入、清理及从归档重建收据后的 raw 核验。暂存完成后，在 prepare 前或 probe 执行中关闭 stdout 读端，父提交均在写完 probe 收据后退出 120，raw 核验未启动。修订版两次均通过 raw 核验并退出 0，断管的回显退出 141。prepare、probe 和 raw 核验的失败对照分别保留退出码 37、1、1。prepare 成功后提前退出的对照保留退出码 91，run 和 scratch 均已清理。 [采集和核验命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#暂存-strace采集和核验)
- **C114（低，开放）· WSL 重采集的前置命令仍会因断管退出。** 固定检出导入后的 `verify.py` 直接回显发布结果，stdout 读端关闭时两版均报 `BrokenPipeError` 并退出 120。若在固定版本的 `apt-get download` 开始时关闭读端，两个包均已下载，下载命令及 Bash 仍退出 100，解包和 prepare 未启动。两版的包暂存命令一致。两处对照在 stdout 打开时均退出 0，断管退出均清理了 scratch。 [固定检出与证据导入](../../../23c/entry-20261215/r8-exact-graph/commands.md#固定检出与证据导入) · [包暂存命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#暂存-strace采集和核验)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify.py` | exit 0，工作树检查通过 | exit 0，工作树及实盘检查通过 |
| `verify-regressions.py` | exit 0，118 项，`temporary_removed=true` | exit 0，124 项，`temporary_removed=true` |

发布核验在两端各复核 11 例、65 项发布产物、9 项支持文件和 7 份 trace。WSL 实盘复核 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树和链接器别名。回归项数与 README、commands、summary 和 validation 一致。9 处归档本地链接、1 个 PowerShell 和 2 个 Bash 命令块通过检查。完整 Cargo 构建和 11 例 CLI 重采集记为 `not_run`。 [发布命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#发布核验) · [门禁收据](../../../23c/entry-20261215/r8-exact-graph/validation.json)

两端各将 75 份归档与 `4f24e5c5` 的 Git blob 逐字节比对。相对 `90214970`，归档内只有 `commands.md` 及 `summary.json` 中对应的 SHA-256 有变化。64 项原始采集产物与 5 项采集支持文件均与父提交和 `9e13b697` 逐字节一致，采集投影 SHA-256 为 `68eac853910e425dca38168d7ed55f065d10894137cf346d8cf6faf8be1504d9`。归档共 **1,018,565 B**，低于 1 MiB **30,011 B**。57 份非空文件均为无 BOM、无 CR 且以 LF 结尾的 UTF-8，另有 18 份空日志。 [归档索引](../../../23c/entry-20261215/r8-exact-graph/summary.json)

WSL 确认原始 run、收据中的 47 个子路径及外部 strace 暂存树均已清理。两端本轮回归、编译及断管对照的临时路径已移除。两端各 5 个 Python 脚本通过 `py_compile`，各 75 份归档通过空白检查。本地 docs、usedocs、layout 门禁及 `git diff --check` 通过。本轮改动限于两份 review 文件，保留历史、工作树 CRLF 和既有 `.codex-tmp/`，未 commit/push。 [清理收据](../../../23c/entry-20261215/r8-exact-graph/cleanup.json)

结论为 `restricted_23c_continuation_23d_documentation_only`。Workspace gates **50717239561 待回填**。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50717239561)

## 23C-REVIEW-42 · 2026-12-21 · 562ad03d

**C114（低）已关闭，未发现新问题。** 11 例 WSL 归档继续作为 23C 受限证据。R8 为 `partially_closed`，23D 限文档，23E 阻断。

- **导入核验。** WSL 用两版固定检出命令和真实 `verify.py` 做断管对照。关闭 stdout 读端后，父版报 `BrokenPipeError` 并退出 120。修订版在 `import-verify.stdout` 保留完整核验结果，回显退出 141 后继续。缺少一棵固定 Bun 依赖且 stdout、stderr 均断管时，失败诊断完整落盘，shell 保留退出码 1 并清理暂存目录。 [固定检出与导入](../../../23c/entry-20261215/r8-exact-graph/commands.md#固定检出与证据导入)
- **包暂存。** 父版在 stdout 断管时已下载两个包，apt 与 shell 均退出 100，未解包。修订版真实下载退出 0，回显退出 141，两份固定 amd64 包通过 SHA-256 核验、完成解包并到达 prepare 前。在两路输出均断管的对照中，以真实下载的包模拟 apt 落盘后退出 100，仍核验并解包。缺包和摘要不符各退出 1，诊断写入 `package-check.stdout`，均在调用 `dpkg-deb` 前停止。 [包暂存命令](../../../23c/entry-20261215/r8-exact-graph/commands.md#暂存-strace采集和核验)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify.py` | exit 0，工作树检查通过 | exit 0，工作树及实盘检查通过 |
| `verify-regressions.py` | exit 0，118 项，`temporary_removed=true` | exit 0，124 项，`temporary_removed=true` |

两端发布核验各通过 11 例、65 项发布产物、9 项支持文件及 7 份 trace。从归档重建的原始收据在两端均通过 `verify.py --raw-capture`。WSL 实盘复核 21 项固定物料、7 个原生来源、5 棵 Bun 依赖树及链接器别名。回归项数与 README、commands、summary、validation 一致。10 处归档本地链接、1 个 PowerShell 和 2 个 Bash 命令块通过检查。完整 Cargo 构建及 11 例 CLI 重采集记为 `not_run`。 [发布核验](../../../23c/entry-20261215/r8-exact-graph/commands.md#发布核验) · [门禁收据](../../../23c/entry-20261215/r8-exact-graph/validation.json)

两端各将 75 份归档文件与 `562ad03d` 的 Git blob 逐字节比对。相对 `4f24e5c5`，归档内只改了 README、commands 及 summary 中两者的 SHA-256。64 项原始采集产物和 5 项采集支持文件与父提交和 `9e13b697` 逐字节一致，采集投影 SHA-256 为 `68eac853910e425dca38168d7ed55f065d10894137cf346d8cf6faf8be1504d9`。归档共 **1,019,448 B**，低于 1 MiB **29,128 B**。57 份非空文件均为无 BOM、无 CR 且以 LF 结尾的 UTF-8，另有 18 份空日志。 [采集收据](../../../23c/entry-20261215/r8-exact-graph/summary.json)

WSL 原始运行目录、收据中的 47 个路径及外部 strace 暂存树均不存在。本轮核验、回归及断管对照的临时目录均已清理。两端各 5 个 Python 脚本通过 `py_compile`，各 75 份归档通过空白检查。本地 docs、usedocs、layout 门禁及 `git diff --check` 通过。两份复核文件保留工作树 CRLF，既有 `.codex-tmp/` 保留。 [清理收据](../../../23c/entry-20261215/r8-exact-graph/cleanup.json)

结论为 `restricted_23c_continuation_23d_documentation_only`，完整 23B、23C 签收和发布授权均为 `false`。Workspace gates **50722458259 待回填**。 [结构化复核](review.json) · [GitHub Actions](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50722458259)

## 23C-REVIEW-43 · 2026-12-21 · 76e6153f

**5 个 macOS arm64 实际 CLI 用例采纳为 23C 受限证据。新增 C115–C124，其中 7 项中、3 项低。** R8 仍为 `partially_closed`，23D 限文档，23E 阻断。完整 23B、23C 签收及发布授权均为 `false`。 [结构化复核](review.json)

`76e6153f` 基于 `d817fddd`，新增 `macos-v1/` 的 49 份收据，更新本批 README，并从工作流删除临时 `push`。GitHub run `50727279833` 为 `d817fddd` 上的 push attempt 1，镜像为 `macos-15-arm64`，采集、清理、核验和上传均成功。下载 artifact `17406738175`，按 API 摘要核对 120,581 B 的 ZIP，再逐字节比对下载件、Git blob 和工作树。49 份完全一致，共 403,218 B，最大 `success.json` 为 137,392 B，48 项索引摘要全部匹配。三个提交的 35,230 条旧证据树条目一致。 [原始 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833) · [索引](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json)

从 `aa34571e` 重建 12,349,440 B 的源 tar，1,029 个普通文件逐字节匹配固定 Git blob，tar、样本和模板摘要均匹配。候选清单只在 `link_directories` 首位加入夹具根。runner 在执行 CLI 前检查 arm64 Mach-O core 含候选清单原字节，归档中的候选摘要、core 摘要和 CLI 身份一致。Rust、Cargo 为 1.96.0，Bun 为 1.4.5，LLVM/LLD 为 23.1.7。原始工作流与 CI 日志确认 Bun 按冻结锁文件安装、Cargo 使用 `--locked`，核对 LLVM bottle、LLD 来源、6 项 Homebrew 运行时 formula 和 19 项固定物料的回执。Homebrew 构建及测试依赖闭包未核验。基线身份记有完整 rustc 版本、Runtime 摘要、1,030 个 SDK 文件及 `-lSystem/-lc/-lm`。独立 CLI 预热及其逐命令收据未采集，实际 CLI 每次调用自行发现工具链并探测 `native-static-libs`。runner 清理后，本轮以原始回执核对 core、Runtime 和 EXE，macOS 实盘及重新构建记为 `not_run`。 [候选与命令](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/summary.json) · [CI job](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833/job/156532899230) · [CLI 探测](../../../../../../cli/ts/src/commands/index.ts#L439)

| 用例 | 夹具 | CLI exit、结果 | 墙钟 s | RSS 样本、峰值 B |
| --- | --- | --- | ---: | ---: |
| `baseline-miss` | 空根 | `0`，miss | 17.586 | 121 / 402,817,024 |
| `baseline-hit` | 空根 | `0`，hit | 16.773 | 120 / 400,310,272 |
| `inventory-entries` | 20,001 个空文件 | `2`，`OBF-007/identity-resource-budget` | 11.486 | 80 / 334,004,224 |
| `inventory-depth` | 17 层，根为第 0 层 | `2`，`OBF-007/identity-directory-depth` | 10.748 | 76 / 332,611,584 |
| `inventory-bytes` | 2,147,483,649 B，`st_blocks × 512 = 0` | `2`，`OBF-007/identity-resource-budget` | 9.532 | 70 / 335,446,016 |

基线从空发布状态开始，miss 与 hit 使用相同 EXE `17ba44d6…342c`、身份 `07e61dc8…a733` 和两份成功缓存文件。三次拒绝前后的摘要、缓存目录、文件及残留列表一致。五份 CLI stderr 为空，五次运行 EXE 均 exit 0、输出 `310a`、stderr 为空。主循环先遍历夹具根，条目与递归深度由固定源码计费，字节项在打开文件前比较元数据长度。本批未采集 syscall。RSS 由 `/bin/ps` 按 PID/PPID 汇总，50 ms 是每轮休眠，墙钟除以样本数为 136.17–145.34 ms，峰值为采样下界。允许侧及 macOS 根数、查找、原生输入与硬资源边界仍待证。 [CLI、缓存和 RSS](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/summary.json) · [拒绝前长度检查](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/identity_budget.rs#L97)

- **C115（中）· 优化模式移除核验断言。** 临时副本同时改错源 tar 摘要、深度拒绝阶段和字节例残留，保留旧索引。普通 Python 的归档与 `--raw` 均退出 1。`-O`、`-OO` 的两种模式均退出 0 并打印 `complete=true`。合同脚本也使用 `assert`，两入口均无优化模式防护。 [核验入口](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L183) · [合同入口](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py#L240)
- **C116（中）· 归档核验未绑定可信 CI 来源。** 临时副本把仓库改为 `invalid/repository`、head 改为全零、run/attempt 改为 `000/999`，重算 `ci.json` 索引项后仍通过。重复 `run_id` 键、错误的日志摘录台账也通过。独立核对的 GitHub ZIP 与原件一致。 [归档核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L23)
- **C117（中）· 固定物料、core 和工具链记录可以互相矛盾。** 分别改错 LLD 解析路径和 bottle 摘要、仅改准备阶段 rustc 提交、给固定清单加重复键、从两份 manifest 和身份同时删去 `sdk-config` 及 10 个 `dependency`，或只联动替换 core 摘要与身份链并保留构建日志。重算相关摘要后，归档与 `--raw` 均通过。把身份写成 32 位大端 ELF、把 SDK 库存换成单条非法字符串的对照也通过。 [固定清单约束](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L110) · [输入与身份核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L46)
- **C118（中）· CLI 请求与采集日志缺少绑定。** 交换同阶段的条目、字节 stdout，加入非空 CLI stderr，将成功响应的 `operation` 改为 `parse` 并改掉 domain/pipeline，或单改 `probe.log`、`verify.log` 使其与 JSON 回执冲突。重建索引后，各归档副本仍通过。原件五个请求 ID 各异，进度和核验日志均与回执对得上。 [CLI 核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L126)
- **C119（中）· 工作流合同能通过未执行的步骤。** 临时 YAML 分别去掉 `--frozen-lockfile`、把 probe、verify 或 cleanup 命令单独变为 `true` 的参数，合同均通过。精确恢复历史 `push` 块也通过。改 runner 或 Bun 版本的对照被拒绝。当前提交的实际命令与预期一致。 [合同检查](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py#L33)
- **C120（中）· Windows 干净检出的行尾转换使归档核验失败。** 在 `core.autocrlf=true` 的隔离检出中，36 份收据转成 CRLF，README 命令因索引摘要不符退出 1。关闭转换的干净检出及 GitHub 下载原件通过。 [文档命令](../../../23c/entry-20261215/r8-macos-inventory/README.md) · [字节摘要](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L29)
- **C121（中）· 默认分支缺少手动重采集所需的工作流。** GitHub 默认分支 `main` 查询此文件返回 404，专题分支只保留 `workflow_dispatch`。交接仍写作推送触发。GitHub 要求默认分支存在工作流文件，复核使用只读查询确认。 [工作流](../../../../../../.github/workflows/ollvm-macos-r8.yml#L3) · [交接](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接) · [GitHub 触发条件](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch)
- **C122（低）· 原始长日志在摘录前使核验失败。** 将临时 `core-build.log` 扩为 1,048,576 B，保留原行，`--raw` 退出 1。打包器可生成 131,095 B 的带标记摘录，但按真实 `verify=failure` 记账的产物仍因步骤失败被拒绝。原始 run 无超限或摘录。 [原始核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L166) · [打包摘录](../../../23c/entry-20261215/r8-macos-inventory/finalize.py#L38)
- **C123（低）· 核验通过后的回显断管会使步骤失败。** WSL 隔离检出重放工作流核验块，stdout 可读时退出 0。关闭读端时，真实 `--raw` 仍写出 `complete=true`，末尾 `cat` 触发 SIGPIPE，shell 状态为 141。本轮 GitHub run 的该步骤成功。 [回显步骤](../../../../../../.github/workflows/ollvm-macos-r8.yml#L126)
- **C124（低）· 发布快照按字节比较，无法识别同字节替换。** 临时快照用同字节文件替换 EXE 并推进 mtime 1 s，或换成指向原字节的符号链接，`state()` 仍相同。现有收据支持内容保护，缺少拒绝时文件类型、mtime 与命中重新发布的独立见证。 [快照采集](../../../23c/entry-20261215/r8-macos-inventory/probe-macos-r8.py#L107)

Windows Python 3.12.10 与 WSL Ubuntu-26.04 / Python 3.14.4 的归档、`--raw` 和 `check-contracts.py` 均退出 0，各通过 13 个内置拒绝对照。独立副本确认漏索引、额外文件、错误阶段、夹具、argv、缓存、可执行文件 stderr、RSS 峰值、清理 `false` 和私钥标记均被拒绝。6 个本地说明链接可解析，6 份 Python 脚本语法检查、`actionlint`、docs、usedocs、layout 和 `git diff --check` 通过。归档无 BOM 或 CR，36 份以 LF 结束、11 份为空，`identity.json` 与 `success.json` 保留无尾换行的原始字节。 [合同脚本](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py) · [原始回执](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json)

GitHub cleanup 步骤及 `cleanup.json` 确认移除了该次 runner 的 `work`，五例夹具均记录清空。WSL 临时对照验证清理可重复、保留另一活跃目录，并拒绝错误根路径。本轮临时副本已清理。Workspace gates **50728540758 待回填**。 [清理收据](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/cleanup.json) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50728540758)

## 23C-REVIEW-44 · 2026-12-21 · 54c7629f

**C115–C120、C123 关闭。C121、C122、C124 部分关闭。新增 C125–C130。** macOS 首跑的 5 个 CLI 用例继续作为 23C 受限证据。本轮未重采集 macOS。R8 仍为 `partially_closed`，23D 限文档，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。 [结构化复核](review.json) · [首跑 GitHub run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833)

| 问题 | 复核结论 |
| --- | --- |
| C115 | `-O`、`-OO` 下，归档、`--raw` 和合同入口均退出 1。六个 Python 脚本没有依赖可被优化移除的 `assert`。 |
| C116 | 首跑绑定完整 CI 字段和固定索引 SHA-256，改写 CI 并重新建索引、重复键及摘录台账变造均被拒绝。新归档需要外部核实的索引摘要，并绑定 run/attempt、提交格式和 schema 2 工作路径。 |
| C117 | LLD 路径及 bottle、LLVM bottle、rustc commit/host、重复键、缺失物料、core 摘要/尺寸冲突、错误目标和 SDK 格式、Cargo 版本及 Bun 安装日志对照均被拒绝。新版在 Cargo 完成后记录 core 与完整 `rustc -vV`，核验时与摘要交叉检查。 |
| C118 | 同阶段响应互换、非空 CLI stderr、错误 operation/domain/pipeline 及冲突的 probe/verify 日志均被拒绝。Windows Bun 1.4.5 用固定源码和内存 core 逐一验证五个 preload 请求 ID，普通 run ID 照常传递，重复 build 及缺失或非法环境值均被拒绝。 |
| C119 | YAML 与八个 Shell 命令块检查通过。恢复旧 push、移除 frozen lock、将 probe/verify/cleanup 等命令替换为 `true`，以及改变上传行为的对照均被拒绝。 |
| C120 | Windows 和 WSL 的干净 `core.autocrlf=true` 检出逐字节保留 49 份原件。已有检出的升级问题见 C126。 |
| C121 | 交接已写明手动触发前提和经授权的重采集路径。GitHub API 确认默认分支仍为 `main`，该分支的文件查询仍返回 404。专题分支文件与本次提交一致，只保留 `workflow_dispatch`。 |
| C122 | 原 1 MiB 对照的必需行位于可见范围时，`--raw`、打包及归档核验通过，带标记摘录为 131,095 B，原文长度及两种摘要一致。日志中段的问题见 C125、C129。 |
| C123 | 关闭 stdout 读端后，旧核验块在 WSL 收到 SIGPIPE，子进程返回 `-13`，等价 shell 状态为 141。新版在 Windows 和 WSL 均退出 0，`verification.json` 和 `verify.log` 均为 `complete=true`。 |
| C124 | 新版记录文件类型、尺寸及纳秒 mtime，真实 EXE 与缓存符号链接被拒，推进 mtime 的同字节替换可见。两端复现 inode 已换且字节、尺寸及 mtime 全同的替换，快照仍相等。首跑只有内容摘要，命中重新发布判定另见 C128。 |

[合同脚本](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py) · [归档核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py) · [工作流](../../../../../../.github/workflows/ollvm-macos-r8.yml) · [GitHub 手动触发条件](https://docs.github.com/en/actions/reference/workflows-and-actions/events-that-trigger-workflows#workflow_dispatch)

- **C125（中）· 长日志的语义核验只看首尾。** 两端均将 `core-build.log` 扩为 1,048,576 B。唯一 `Compiling xiao-driver` 位于中段时，完整日志通过构建日志检查，`--raw` 退出 1。保留必需行在首尾，将 `error:` 行置于中段时，完整日志检查拒绝，`--raw`、真实打包和可信索引归档核验均通过并给出 `complete=true`。 [原始日志读取](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L87) · [构建日志检查](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L206)
- **C126（低）· 已有 autocrlf 检出升级后保留旧 CRLF。** 两端从 `76e6153f` 直接检出 `54c7629f`，36 份收据仍含 CRLF，最初 `git status --porcelain` 为空，README 核验命令因 `setup/source.json` 摘要退出 1。在隔离副本中重新取出原件后，CRLF 数为 0，核验退出 0。 [行尾属性](../../../23c/entry-20261215/r8-macos-inventory/.gitattributes) · [核验命令](../../../23c/entry-20261215/r8-macos-inventory/README.md)
- **C127（中）· 新归档只允许原专题分支。** 同一 schema 2 合成收据用各自索引摘要核验，`refs/heads/codex/23a-ollvm-probe` 通过，`refs/heads/main`、`refs/heads/r8-recapture` 退出 1。交接提到主分支与单独采集提交，登记命令未写明 ref 限制。 [归档来源约束](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L507) · [交接](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接)
- **C128（中）· 用 mtime 严格递增证明命中重新发布会误判。** 两端用保留时间戳的复制及 rename 模拟固定发布路径，EXE inode 已更换，mtime 相等，`--raw` 报 `cache hit did not republish EXE`。固定源码命中时使用 `fs::copy` 再 rename，Rust 1.96 的 macOS 复制路径可保留文件时间。新版实际 macOS 命中未重跑。 [命中判据](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L438) · [缓存复制](../../../../../../core/rust/crates/xiao-codegen-llvm/src/build.rs#L157) · [Rust 复制实现说明](https://doc.rust-lang.org/1.96.0/std/fs/fn.copy.html) · [macOS copyfile 手册](https://keith.github.io/xcode-man-pages/copyfile.3.html)
- **C129（低）· 输出摘录有界，原始日志按整文件读入。** 对 32 MiB 临时日志运行打包，两端输出均为 131,095 B，Python 跟踪峰值均约 33.8 MB。原始核验和新打包路径都整读日志，父版打包读取固定长度的首尾。 [原始核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L97) · [打包](../../../23c/entry-20261215/r8-macos-inventory/finalize.py#L42)
- **C130（低）· 新收据复用首跑 SDK 文件数。** schema 2 收据增加一条合法且有序的 SDK 记录，再更新身份链，两端均因固定 1,030 条退出 1。工作流选择 `macos-15` 并自动发现 Xcode/SDK，未固定为首跑的 Xcode 16.4。此对照未测量实际 runner 的 SDK 数量变化。 [SDK 核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L289) · [runner 镜像](https://github.com/actions/runner-images/blob/main/images/macos/macos-15-arm64-Readme.md)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify-macos-r8.py` 归档模式 | exit 0，5 例完整 | exit 0，5 例完整 |
| `verify-macos-r8.py --raw` | exit 0 | exit 0 |
| `check-contracts.py` | exit 0，86 条拒绝记录 | exit 0，86 条拒绝记录 |

两端各 6 个 Python 脚本通过 `py_compile`，6 个本地 README 链接可解析，原归档命令与带可信索引参数的合成归档命令均已实跑。`actionlint`、docs、usedocs、layout 与 `git diff --check` 通过。合同脚本依赖 PATH 中的 Bash 和 PyYAML。已安装 PyYAML 的 Windows 6.0.4、WSL 6.0.3 环境通过，新建空虚拟环境均因缺少 `yaml` 退出 1。PyYAML 依赖父版已有，本批 README 的自检命令未列前置依赖。 [自检说明](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接) · [合同入口](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py#L15)

`macos-v1` 在父提交和 `54c7629f` 的 Git 树相同，49 份与工作树及两端干净检出逐字节一致，共 **403,218 B**，最大 `success.json` 为 **137,392 B**，48 项索引摘要匹配。36 份以 LF 结尾、11 份空，`identity.json` 和 `success.json` 无尾换行，均为 UTF-8、无 BOM、无 CR。此次审阅的 10 个脚本、说明、属性和工作流 blob 均为 LF，共 108,842 B。干净 autocrlf 检出中，采集目录的 9 个文件保持 LF，目录外的工作流转换为 CRLF，合同仍通过。 [原始索引](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json) · [行尾属性](../../../23c/entry-20261215/r8-macos-inventory/.gitattributes)

GitHub 首跑 job 的 cleanup 为成功，收据记载 runner `work` 已移除，五例夹具均清空。两端真实 cleanup 命令重复执行均为 exit 0，保留同级目录，拒绝 runner 临时根之外的路径。此次检出、编译和对照的临时目录均已移除，既有 `.codex-tmp/` 保留。两份复核文件保留历史内容及工作树 CRLF，未提交或推送。Workspace gates **50755413477 待回填**。 [原始 job](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833/job/156532899230) · [清理收据](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/cleanup.json) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50755413477)

## 23C-REVIEW-45 · 2026-12-21 · 4bcd6cae

**C122、C125–C130 关闭，C124 仍部分关闭。新增 C131–C133（三项低）。** C121 仍部分关闭，本地 `origin/main` 仍缺该工作流，上轮远端查询见 REVIEW-44。首跑 5 个 CLI 用例继续作为 23C 受限证据。本轮未在 macOS 重采集。R8 仍为 `partially_closed`，23D 限文档，23E 阻断，完整 23B、23C 签收和发布授权均为 `false`。 [结构化复核](review.json) · [首跑 GitHub run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833)

| 问题 | 复核结果 |
| --- | --- |
| C122、C125 | 两端的 1,048,576 B 日志将唯一必需 Cargo 行移至中段，raw、打包和可信索引归档核验均通过，摘录为 131,095 B。台账核对原文长度和摘要、摘录摘要与必需行原始偏移。中段 `error:`、缺失必需行及核验后改动的对照均被拒绝。 |
| C124 | inode 和 ctime 补足了拒绝前后快照。同字节、同 mtime 的替换仍可见，EXE 和缓存文件符号链接均被拒绝。独立样本由真实 `probe.state` 采集，仅把 EXE 的 mtime 推进 2 s，inode、内容和缓存快照均相同。raw、打包和归档回验仍把它视为已重新发布，故仍部分关闭。首跑收据只保留内容快照。 |
| C126 | 两端现有 `core.autocrlf=true` 检出从 `76e6153f` 切至 `4bcd6cae` 后保留 36 份 CRLF，核验 exit 1 并提示 README。实际按文档执行恢复命令后 49 份均恢复为原始字节，核验 exit 0。两条保护命令分别拒绝已暂存和未暂存的内容改动，干净检出也逐字节通过。 |
| C127 | 可信索引归档接受 `refs/heads/main`、`refs/heads/r8/recapture`，拒绝 tag 及格式错误的分支 ref。登记命令与校验一致。 |
| C128 | 两端保留 mtime 的同字节复制加 rename 更换 inode，命中核验 exit 0。同样的替换发生在拒绝用例时 exit 1。仅推进 mtime 的判据缺口归 C124。 |
| C129 | 32 MiB 日志在两端生成 131,095 B 摘录。`tracemalloc` 所测 Python 分配峰值，Windows raw/打包为 1,481,925 / 627,325 B，WSL 为 1,478,915 / 749,919 B。 |
| C130 | schema 2 接受 1,031 条合法有序 SDK 记录，继续拒绝非法路径、乱序和坏摘要。首跑仍绑定 1,030 条。未在实际 macOS runner 测量 SDK 数量变化。 |

[采集合同](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py) · [核验脚本](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py) · [说明](../../../23c/entry-20261215/r8-macos-inventory/README.md)

- **C131（低）· 父版 schema 2 收据与新版同号异构。** 两端用 `54c7629f` 未修改的合同夹具生成并打包收据，父版 raw 和可信索引归档均 exit 0。新版两入口均在 `baseline-miss` 因缺 inode、ctime 退出 1，schema 仍为 2。只用合成收据验证了兼容性。 [快照字段](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L397) · [版本常量](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L34)
- **C132（低）· raw、打包与归档的行尾规则不同。** 新采集夹具的 `setup/snapshot.log` 只有一处改用 CRLF 时，两端 raw 和打包均 exit 0，可信索引归档回验 exit 1，提示刷新 `macos-v1`。父版同类对照全程通过。 [归档校验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L69) · [打包](../../../23c/entry-20261215/r8-macos-inventory/finalize.py#L46)
- **C133（低）· 长缩进行误拒普通日志。** 在原构建日志前加入一条 65,563 B 的普通进度行，其中前 65,536 B 是空格，日志共 76,067 B。两端父版 raw exit 0，新版 exit 1，报 `oversized diagnostic or semantic log line`。必需记录的内容和顺序均未变。 [分块扫描](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L253)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify-macos-r8.py` 归档模式 | exit 0，5 例完整 | exit 0，5 例完整 |
| `verify-macos-r8.py --raw` | exit 0 | exit 0 |
| `check-contracts.py` | exit 0，103 条拒绝记录 | exit 0，103 条拒绝记录 |

两端各通过 6 个 Python 脚本语法检查，6 个本地说明链接可解析。README 已列 PyYAML、Bash 和 Git 依赖。此次 WSL 只有 `python3`，照抄 `python -B` 返回 127，将解释器换为 `python3` 后归档、raw 与合同命令通过。`actionlint`、docs、usedocs、layout 及 `git diff --check` 通过。 [自检与交接](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接)

`macos-v1` 在导入提交 `76e6153f`、父提交 `54c7629f` 与 `4bcd6cae` 的 Git 树一致。两端逐字节核对 49 份原件与工作树，共 **403,218 B**，最大 `success.json` 为 **137,392 B**，48 项索引摘要均匹配。36 份以 LF 结尾，11 份为空，`identity.json`、`success.json` 保留无尾换行的原始字节。所有原件为 UTF-8、无 BOM 和 CR。六个变更输入共 118,540 B，最大为 `check-contracts.py` 的 48,945 B，均保留 LF。工作流及产品代码与父提交一致。 [原始索引](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json)

首跑清理收据记录 runner `work` 已移除及五例夹具均已清空。本轮两端运行真实 cleanup 命令两次均 exit 0，保留同级目录并拒绝外部根路径。临时检出及对照目录均已移除，既有 `.codex-tmp/` 保留。本轮只更新两份 review，保留历史和 CRLF，未 commit 或 push。Workspace gates **50772213501 待回填**。 [清理收据](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/cleanup.json) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50772213501)

## 23C-REVIEW-46 · 2026-12-21 · 75a1a7bf

**C124 剩余与 C131–C133 关闭。新增 C134、C135，均为低。** C121 仍部分关闭，本地 `origin/main` 缺少手动采集工作流。首跑的 5 个 macOS CLI 用例继续作为 23C 受限证据，本轮实跑覆盖 Windows 与 WSL 的核验和打包。R8 仍为 `partially_closed`，23D 限文档，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。 [结构化复核](review.json) · [首跑 GitHub run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833)

| 问题 | 两端复核结果 |
| --- | --- |
| C124 | 用真实 `probe.state` 记录 EXE。保留 mtime 的同字节复制加 rename 更换 inode，raw 与可信索引归档均通过。保持 inode、内容和缓存快照，仅推进 mtime 2 s，两入口均退出 1。相同替换发生在拒绝用例时仍被拒绝。仅有 mtime 的旧版 schema 2 按历史规则校验。 |
| C131 | `54c7629f` 的原版合同夹具生成仅有 mtime 的 schema 2，按原版打包后，当前 raw 和可信索引归档均通过。`4bcd6cae` 的 inode/ctime 版 schema 2 在命中样本满足 inode 更换后，两入口也通过。该父版原夹具只推进 mtime，新版按 C124 拒绝。缺 inode/ctime 的收据改标为 schema 3 时被拒绝。本轮新增 schema 3 样本通过 raw、打包与归档。 |
| C132 | `setup/snapshot.log` 的 LF 对照通过三个入口。把同一处换成 CRLF 或单独的 CR 后，`--raw`、`finalize.py collect` 与可信索引归档核验均退出 1。两端 verifier 的 stdout 均为 LF。失败运行的打包副作用见 C134。 |
| C133 | 加入 65,563 B 和 131,102 B 的长缩进普通进度行后，raw、打包和可信索引回验均通过，摘录为 131,095 B。跨块错误诊断、过长的必需记录和缺失 Cargo 编译行仍被拒绝。 |

[采集合同](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py) · [核验脚本](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py) · [自检与交接](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接)

- **C134（低）· CR 行尾会使失败运行丢失诊断件。** 使用 `build=failure`、`verify=skipped` 的临时收据，在 `core-build.log` 分别写入 CRLF 诊断或含单独 CR 的进度更新。两端父版 `collect` 均退出 0，保留日志及步骤状态。新版两种对照均退出 1 且未生成 `upload`，LF 对照仍通过。工作流只在打包成功后上传诊断件，README 要求失败按实际状态和日志登记。 [打包](../../../23c/entry-20261215/r8-macos-inventory/finalize.py#L22) · [行尾检查](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L247) · [上传条件](../../../../../../.github/workflows/ollvm-macos-r8.yml#L157)
- **C135（低）· 普通 `Finished` 进度行被计为 Cargo 完成记录。** 在 `core-build.log` 前加入 33 B 的 `` Finished `linking native helper` `` 行，原 Cargo 编译和完成记录保留。父版 raw、打包和归档均通过，新版 raw 报 `duplicate semantic log record: finished` 并退出 1。相同的父版短日志归档仍通过新版受信索引核验。 [日志前缀](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L76) · [Cargo 完成记录](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L238)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify-macos-r8.py` 归档模式 | exit 0，5 例完整 | exit 0，5 例完整 |
| `verify-macos-r8.py --raw` | exit 0 | exit 0 |
| `check-contracts.py` | exit 0，109 条拒绝记录 | exit 0，109 条拒绝记录 |

按 README 从仓库根用 Windows `python` 和 WSL `python3` 执行。首跑与带可信索引参数的新归档命令、`core.autocrlf=true` 隔离检出的回验及 README 恢复命令均通过。6 个本地链接可解析，两端各有 6 份 Python 脚本通过语法检查。`actionlint` 1.7.7、docs、usedocs、layout 及 `git diff --check` 均通过。

`macos-v1` 在 `76e6153f`、`54c7629f`、`4bcd6cae` 和 `75a1a7bf` 的 Git 树一致。两端工作树及新检出的 49 份原件逐字节一致，共 **403,218 B**，最大 `success.json` 为 **137,392 B**，48 项索引摘要均匹配。36 份以 LF 结束、11 份为空，`identity.json` 和 `success.json` 保留原始无尾换行字节。原件均为 UTF-8、无 BOM 和 CR。5 个变更输入共 **117,813 B**，最大 `check-contracts.py` 为 **57,421 B**，均为 LF。工作流与产品代码在父提交和本次提交间一致。 [原始索引](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json)

首跑清理收据记录 runner `work` 已移除，五例夹具均已清空。两端实际执行 `finalize.py cleanup` 两次均退出 0，保留同级目录并拒绝 `RUNNER_TEMP` 直接子目录以外的目标。隔离检出和对照目录已清理，既有 `.codex-tmp/` 保留。本轮只更新两份 review，保留历史和 CRLF，未 commit 或 push。Workspace gates **50781873075 待回填**。 [清理收据](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/cleanup.json) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50781873075)

## 23C-REVIEW-47 · 2026-12-21 · aa1137b4

**C134、C135 的原复现关闭。新增低优先级 C136。** C121 仍部分关闭，本地 `origin/main` 缺少手动采集工作流。首跑 `50727279833` 的五个 macOS CLI 用例继续作为 23C 受限证据。本轮在 Windows 和 WSL 核验原件并测试临时收据。R8 仍为 `partially_closed`，23D 限文档，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。 [结构化复核](review.json) · [macOS 首跑](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833)

| 问题 | 两端复核结果 |
| --- | --- |
| C134 | `build=failure`、`probe/verify=skipped` 时，CRLF 和单独 CR 的原始短诊断均随步骤状态和摘要打包，`collect` 退出 0。可信索引归档核验以 `incomplete CI run` 退出 1。步骤全成功时，含 CR 的打包退出 1。187,552 B 的混合行尾失败日志生成 131,095 B 摘录，首尾原字节和全日志摘要与台账一致。 |
| C135 | 在 core 和 runtime 构建日志中加入普通反引号 `Finished` 行，以及耗时字段为 `a moment` 的短进度行，raw、打包、归档均退出 0。重复真实 Cargo 完成行后，三个入口均退出 1。 |

**C136（低）· 跨块的普通 Cargo 进度行仍会触发误判。** 保留真实的 `Compiling` 和 `Finished` 记录，在 `core-build.log` 或 `runtime-build.log` 加入形如 `` Finished `dev` profile [copying] target(s) in a moment `` 的普通进度行，runtime 用 `release`。用字符补到 65,536 B（含 LF）时三个入口均通过。补到 65,537 B 时，raw 和 `collect` 均以 `oversized semantic log line` 退出 1。把同一段未超过摘录阈值的日志放入临时归档并重算测试索引，归档核验仍退出 0。同长度的普通 `` Finished `linking native helper` `` 对照三个入口均通过。跨块分支只匹配到 `profile [` 前缀，未确认完成行的后续字段。 [跨块扫描](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L291) · [归档 Cargo 核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L245)

| 实跑命令 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify-macos-r8.py` 归档模式 | exit 0，5 例完整 | exit 0，5 例完整 |
| `verify-macos-r8.py --raw`（临时收据） | exit 0 | exit 0 |
| `check-contracts.py` | exit 0 | exit 0 |

从仓库根按文档使用 Windows `python` 和 WSL `python3`。README 的 6 个本地链接可解析，可信索引命令、`core.autocrlf=true` 隔离检出和 README 的行尾恢复流程均通过。两端各有 6 份 Python 脚本通过语法检查。`actionlint` 1.7.7、docs、usedocs、layout 和 `git diff --check` 均通过。 [采集合同](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py) · [采集 README](../../../23c/entry-20261215/r8-macos-inventory/README.md)

`macos-v1` 与 `75a1a7bf` 的 Git 树一致。两端工作树及 `core.autocrlf=true` 检出的 49 份原件逐字节一致，共 **403,218 B**，48 项索引摘要均匹配。最大为 `success.json` 的 **137,392 B**，小于 1 MiB。原件均为 UTF-8、无 BOM 和 CR。36 份以 LF 结束，11 份为空，`identity.json`、`success.json` 保留原始无尾换行。5 个变更输入共 **123,446 B**，最大为 `check-contracts.py` 的 **62,066 B**，均为 LF。 [原始索引](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json)

首跑收据记载 runner `work` 已移除，五例夹具均已清空。本轮两端实跑 `finalize.py cleanup` 两次均退出 0，保留同级目录，拒绝 `RUNNER_TEMP` 非直接子目录。临时检出、对照收据和合同目录均已清理，既有 `.codex-tmp/` 保留。本轮只更新两份 review，保留历史和 CRLF。未 commit 或 push。Workspace gates **50790491633 待回填**。 [清理收据](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/cleanup.json) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50790491633)

## 23C-REVIEW-48 · 2026-12-21 · a79fb794

**C136 关闭，本次改动范围内未发现新问题。** 保留 core 和 runtime 日志中真实的编译与完成记录，复跑 REVIEW-47 带 `a moment` 的普通进度行。两端的 65,536 B、65,537 B（含 LF）用例在 raw、打包和可信索引归档核验中均退出 0。合同另覆盖 65,792 B 的普通进度行。重复真实 Cargo 完成行时，短行和 65,792 B 超长行在三个入口均退出 1。跨块扫描等到 LF 或文件末尾再按完整语法判定 Cargo 完成行，归档中的完整日志也使用同一扫描器。 [跨块扫描](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L245) · [归档核验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L133)

| 仓库根目录实跑 | Windows Python 3.12.10 | WSL Ubuntu-26.04 / Python 3.14.4 |
| --- | --- | --- |
| `verify-macos-r8.py` 首跑归档 | exit 0，五例完整 | exit 0，五例完整 |
| `verify-macos-r8.py --raw` 与 `--trusted-index-sha256`（临时收据） | exit 0 / 0 | exit 0 / 0 |
| `check-contracts.py` | exit 0 | exit 0 |

两端各做 1,472 个扫描对照，覆盖不同跨块位置、耗时格式、ANSI 颜色码和文件末尾无换行。超过 128 KiB 摘录阈值的普通进度行通过核验和打包，颜色码跨块且在文件末尾无换行的真实超长完成行仍被三个入口拒绝。两端按采集 README 实跑核验与合同命令，合同在隔离检出执行了五条行尾恢复命令。六个本地链接、两端各六个 Python 文件的语法检查、`actionlint` 1.7.7、`check:docs`、`check:usedocs`、`check:layout` 和 `git diff --check` 均通过。 [采集 README](../../../23c/entry-20261215/r8-macos-inventory/README.md) · [合同](../../../23c/entry-20261215/r8-macos-inventory/check-contracts.py#L690)

`macos-v1` 的 Git 树与导入提交 `76e6153f` 和父提交 `aa1137b4` 一致。两端的工作树及 `core.autocrlf=true` 新检出的 49 份原件逐字节一致，共 **403,218 B**，48 项索引条目的大小和 SHA-256 均匹配。最大 `success.json` 为 **137,392 B**，低于 1 MiB。原件均为 UTF-8，无 BOM、无 CR，36 份以 LF 结束，11 份为空，`identity.json` 和 `success.json` 保留原始字节且无尾换行。三个改动脚本共 **114,244 B**，最大 `check-contracts.py` 为 **64,055 B**，均为 LF。 [原始索引](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/index.json)

首跑收据记录 runner 的 `work` 已移除，五例夹具均已清空。两端实跑 `finalize.py cleanup` 两次均退出 0，保留同级目录，并拒绝清理 `RUNNER_TEMP` 的非直接子目录。隔离检出、临时收据和合同目录均已清理。本轮仅更新两份复核记录，保留原历史和工作树 CRLF，未 commit 或 push。 [清理收据](../../../23c/entry-20261215/r8-macos-inventory/macos-v1/cleanup.json)

C121 仍部分关闭，本地 `origin/main` 缺少手动采集工作流。macOS 首跑 `50727279833` 的五例继续作为 23C 受限证据，本轮在 Windows 和 WSL 复核收据与合同。R8 为 `partially_closed`，23D 限文档，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。Workspace gates **50796558148 待回填**。 [结构化复核](review.json) · [macOS 首跑](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50727279833) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50796558148)

## 23C-REVIEW-49 · 2026-12-21 · 6127f8e1

**采纳为 23C 受限证据。新增 C137–C143（中）、C144–C146（低）。** [GitHub 首跑 50807949487](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487) 是 `codex/23a-ollvm-probe` 的 `7f7bd905` push，attempt 1。[job 156798402736](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487/job/156798402736) 使用 `macos-15-arm64/20261215.0602`，六步、打包和上传均成功。重新下载 [artifact 17441765562](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487/artifacts/17441765562)，127,045 B，ZIP SHA-256 `045b5b6864abbb355dde4c5626fe7fe81835c79b626a1a1159533dfed8840ab8` 与 GitHub 一致。CRC 正常，43 个唯一文件与 `6127f8e1` 的 Git 对象及工作区逐字节相同。[索引](../../../23c/entry-20261215/r8-macos-roots/macos-v1/index.json) SHA-256 `58e210b271c0890d04155a075d9ab10b4537e29cbf192584046bd1070a4879f6`，覆盖其余 42 件；[CI](../../../23c/entry-20261215/r8-macos-roots/macos-v1/ci.json) 无遗漏、摘录或打包错误。

从 `6abf4c8c` 重建的 [LF 快照](../../../23c/entry-20261215/r8-macos-roots/macos-v1/setup/source.json) 为 12,349,440 B，两端摘要一致，1,029 个普通文件全部匹配 Git blob。复核 3 份复用脚本、两份补丁、observer 源身份、6 项 Homebrew 运行时配方闭包与 19 项固定物料记录。LLVM/LLD 23.1.7、Rust/Cargo 1.96.0、Bun 1.4.5、Xcode 16.4 与构建记录相符。[64 根](../../../23c/entry-20261215/r8-macos-roots/macos-v1/setup/candidate-macos-64.json) / [65 根](../../../23c/entry-20261215/r8-macos-roots/macos-v1/setup/candidate-macos-65.json) 分别为 10,410 / 10,496 B；只在 `link_directories` 前置 62 / 63 个编号空目录和 `fixture`，SDK 根居末。两份 56,875,848 B core 摘要不同，记录的嵌入摘要均匹配各自候选。[构建](../../../23c/entry-20261215/r8-macos-roots/prepare-macos-roots.py#L89) 和 [采集](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L77) 均查 arm64 Mach-O、含本清单且不含另一份，结束再查摘要。二进制随工位清理，本轮未独立重建或直接读取原 core。

[实际 Bun CLI](../../../23c/entry-20261215/r8-macos-roots/macos-v1/summary.json) 的 `roots-64` miss 和 `roots-64-hit` hit 均退出 0，身份绑定 63 个空根及 1,030 项 SDK 文件。EXE 均为 1,467,024 B，摘要和身份相同，inode 从 `3654344` 变为 `3654523`，缓存内容和元数据保持不变。[roots-65](../../../23c/entry-20261215/r8-macos-roots/macos-v1/cases/roots-65.stdout.log) 退出 2，`X11-CLI-OBF-007 / identity-resource-budget`，前后 EXE、身份、缓存、元数据与残留快照相同。三次运行 EXE 均退出 0、输出 `1\n`，CLI 与 EXE 的 stderr 均空。拒绝例父目录 `0700 → 000 → 0700`，CLI 前后对 `roots/00` 的 stat、scandir 均为 `EACCES`。[固定源码](../../../23c/entry-20261215/r8-macos-roots/macos-v1/setup/root-guard.json) 的长度检查先于路径校验、规范化和枚举，链接身份先于缓存查找和发布。访问对照支持此顺序，不能代替系统调用跟踪；RSS 采样峰值为下界。

Windows Python 3.12.10 与 WSL Ubuntu 26.04 Python 3.14.4 均用下载索引和独立确认的五项 CI 参数核验成功，stdout 逐字节匹配 [verify.log](../../../23c/entry-20261215/r8-macos-roots/macos-v1/verify.log)。原件 `verify()` 与 [verification.json](../../../23c/entry-20261215/r8-macos-roots/macos-v1/verification.json) 一致。下列收据反例使用系统临时副本，依次调用 `verify()`、重写两份核验输出、`collect()`、`verify_archive()`，末步使用新测试索引和原 CI 上下文。**所有变更过的测试包均被原始受信索引拒绝。** 这些结果说明新收据的内部核验边界。

- **C137（中）· 固定清单接受错误 JSON 类型。** 固定清单和两份候选的 `schema_version` 同改为 `true` 或 `1.0`，同步 host、summary、候选及构建日志中的清单摘要，两端三步均通过；整数 `2` 被拒绝。Python 等值比较放过了 [Rust `u8`](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/tools.rs#L23) 无法接受的输入。[模板核验](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L171)
- **C138（中）· SDK 库存与探测、解析可矛盾。** 分别加入已报不存在的 `crti.o`、删掉清单指定的 `libresolv.tbd`、增加与 `libc.tbd` 摘要不同的同优先级 `libc.dylib`，同步身份、响应与缓存链，两端均通过。反向清空三份清单的 `http_link_inputs` 并保留 `libresolv.tbd` 也通过。应双向核对探测结果与解析歧义，保留合法增项。[库存](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L325) · [配方](../prepare-macos-product.py#L121) · [原生库解析](../../../../../../core/rust/crates/xiao-codegen-llvm/src/obfuscation/inputs.rs#L181)
- **C139（中）· core 与 Runtime 物料断言不足。** 把 65 根 core 摘要在 summary、probe 和构建日志中统一换成 Runtime 摘要，同一摘要对应不同长度的 Mach-O 与 ar。另将 Runtime 两处尺寸同改为 9 B，只比归档头多 1 B。两端均接受。原件 Runtime 为 35,613,080 B，与两个 core 的摘要均不同。[核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L119)
- **C140（中）· 来源和构建日志未充分对账。** 单改 [prepare.log](../../../23c/entry-20261215/r8-macos-roots/macos-v1/setup/prepare.log#L106) 的 observer 最终树摘要、快照 fetch SHA、Clang 版本、driver 版本或 65 根构建的 `xiao-codegen-llvm` 编译行，两端均通过。需对账已输出的来源、固定版本及重编译记录，兼容本地已有源提交时无 fetch 的情形。[构建日志核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L89)
- **C141（中）· 不可读目录会被报告为无残留。** WSL 以 UID 65534 在自有 `cli/tmp` 放入 `.ll`、`.bc` 和 `.xiao-obf-stage`，权限依次 `0700 / 000 / 0700`。真实 `state()` 分别报告 3 / 0 / 3 项；中间直接枚举报 `PermissionError`。应让遍历失败显式中止或标为未完成。原件只支持已报告的空残留。[采集扫描](../../../23c/entry-20261215/r8-macos-inventory/probe-macos-r8.py#L109)
- **C142（中）· 合同未覆盖实际构建和采集调用。** Windows 隔离副本同时移除 Cargo `--locked`、Bun `--frozen-lockfile`；另一副本固定 `XIAO_CORE_PATH` 为 64 根 core 并把封锁改为 `0700`。两次自检均退出 0。原脚本调用正确，直接让工作流跳过 probe、cleanup、verify 则被拒绝。需检查实际传参与访问控制。[合同夹具](../../../23c/entry-20261215/r8-macos-roots/check-contracts.py#L197)
- **C143（中）· Windows 干净检出自检失败。** `core.autocrlf=true` 时，批次 53 件不变、受信归档仍通过，但 YAML 产生 150 个 CRLF，`check-contracts.py` 退出 1。仅按 LF 重新检出该工作流即退出 0。需为工作流固定 LF 并说明已有检出的刷新步骤。[行尾检查](../../../23c/entry-20261215/r8-macos-roots/check-contracts.py#L131) · [局部属性](../../../23c/entry-20261215/r8-macos-roots/.gitattributes)
- **C144（低）· 同一快照的 inode 与尺寸可矛盾。** 把 hit 及后续 EXE 的 inode 换成 `success.json` 的，或让全部非空快照的缓存 artifact 复用该 inode，分别保留 1,467,024 和 138,198 B，两端均通过。应记录设备号或确认同卷后核对同一节点。原件每份非空快照有 6 个不同 inode。[元数据](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L400)
- **C145（低）· Cargo 用时可超过外层预算。** 将 [65 根日志](../../../23c/entry-20261215/r8-macos-roots/macos-v1/setup/core-65-build.log#L5) 的 `13.47s` 改为 `41m 1s`，超过整个构建步骤的 40 分钟，两端均通过。原件三段用时 88、13.47、101 秒，落在 GitHub 构建步骤的 206 秒内。[工作流](../../../../../../.github/workflows/ollvm-macos-r8-roots.yml#L80)
- **C146（低）· 首跑完成后交接仍用将来时。** [首跑记录](../../../23c/entry-20261215/r8-macos-roots/README.md) 正确说明已撤 push，但末段仍描述未来推送和导入，缺少 [交接要求](../../../23c/entry-20261215/r8-macos-roots/commands.md) 的 run URL。应标明首跑流程已结束，并单列后续重采条件。

两端 LF 工作区合同与 6 份 Python 编译检查均通过；各自另有 25 项反例在原始核验中被拒绝，覆盖错误源摘要、候选顺序与重复键、嵌入与工具链、请求与阶段、访问对照、RSS、状态与清理、CRLF、跨块错误和超长重复完成行。五个受信上下文字段逐一改错均失败。合法 SDK 增项、换 inode 且 mtime 相同、跨块普通进度行及超过 1 MiB 的原始日志往返均通过。合同还覆盖 `-O/-OO`、失败诊断和越界清理。

相对 `7f7bd905`，仅新增收据 43 件 439,852 B，修改批次 README 和工作流；单件最大 `success.json` 138,198 B。收据均为 UTF-8、无 BOM 或 CR，35 件末尾 LF，6 件空，`identity.json` 与 `success.json` 保留无尾换行的原字节。批次 README 的 8 个本地链接均有效。排除本批目录，`6abf4c8c`、`7f7bd905`、`6127f8e1` 的 assets 共 35,288 个旧条目一致。[清理收据](../../../23c/entry-20261215/r8-macos-roots/macos-v1/cleanup.json) 与 job 步骤均成功，未重访 runner。本地临时目录已清理。

工作流仅移除临时 push 及注释，保留 `workflow_dispatch`，其余字节相同。GitHub 默认分支 `main` 查询库存和本批工作流均返回 404；C121 仍部分关闭，未触发重采。R8 保持 `partially_closed`，macOS 精确库存准入、查找边界与整构建资源仍待证。23D 限文档，23E 阻断，完整 23B、23C 签收和发布授权均为 `false`。[Workspace gates 50811081936](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50811081936) **待回填**。 [结构化复核](review.json)

## 23C-REVIEW-50 · 2026-12-21 · 47fc30c9

**C137–C139、C141、C143–C146 关闭，C140、C142 部分关闭。新增 C147、C148（中）和 C149（低）。** REVIEW-49 原反例均已处理，但来源日志、实际调用和新收据仍有以下缺口。[首跑 50807949487](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50807949487) 的 64 根 miss/hit、65 根拒绝仍只作 23C 受限证据。本轮未重采 macOS、重建二进制或重新下载 GitHub ZIP。

以下收据变更仅在临时副本进行。用首跑 CI 上下文调用 `verify()`，通过后重写两份核验输出，执行 `collect()` 和 `verify_archive()`。后者使用新测试索引。**所有变更后的测试包都被首跑受信索引拒绝。**

- **C140（中，部分关闭）· 来源日志仍可与成功结论矛盾。** 原来的 observer 树、fetch SHA、Clang 和 driver 版本、codegen 编译行五组反例均被拒绝，无 fetch 的空日志通过。但将 `snapshot.log` 换为仅一行 `fatal: fetch failed`，或将两组 observer 的六条 Git 记录整体移到构建后，或只把 CMake 的 CXX 路径改成 `/usr/bin/clang++`，两端三步仍通过。需区分空日志和失败诊断，并对账跨记录顺序和编译器路径。[核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L93) · [固定配方](../prepare-macos-product.py#L154)
- **C142（中，部分关闭）· 合同未核对实际临时目录和 EXE 命令。** Windows 隔离检出删除两项锁参数、固定 core 64 并改封锁为 `0700` 两组自检均退出 1。但仅在 `case_env` 将 `TMPDIR` 覆盖为 `work`，或将 EXE 调用换为 `true`，完整自检均退出 0。两端 `check_calls()` 对四组的判定一致。前者使临时文件可能落在扫描范围外，后者未执行待验 EXE。当前脚本调用正确；应核对实际环境及运行命令。此处是自检缺口，真实收据仍要求输出 `1\n`。[调用夹具](../../../23c/entry-20261215/r8-macos-roots/check-contracts.py#L713) · [探针](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L158)
- **C147（中）· 相同摘要仍可对应不同尺寸的物料。** 将 65 根 core 的摘要在 `summary.json`、`probe.log` 和构建日志同步换成 EXE 或其候选 JSON 的摘要，保留各自尺寸。两端三步均接受 56,875,848 B 的 core 与 1,467,024 B 的 EXE 或 10,496 B 的 JSON 共用摘要。应按摘要对账已知尺寸和格式。[物料核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L166) · [EXE 核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L298)
- **C148（中）· 日志多 1 B 后漏记矛盾记录。** 在正确 Runtime 内联记录后追加带 `ESC[0m` 前缀的 35,613,082 B 记录；另一组在原 fetch 后追加缩进 65,537 个空格的错误 `* branch` 行。用普通行在开头补到 131,072 B，两组均被拒绝。再加一个 LF，两端三步均通过，尾部摘录仍能看见矛盾内容。仅有一条带颜色的正确 Runtime 记录时结果相反。补扫应与整日志使用一致的去色和跨块识别规则。首跑无摘录。[补扫](../../../23c/entry-20261215/r8-macos-roots/roots_contract.py#L262) · [回验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L79) · [打包](../../../23c/entry-20261215/r8-macos-roots/finalize.py#L54)
- **C149（低）· 指定临时目录被换为链接时漏扫。** 两端用指向同卷 `work/real` 的目录符号链接代替 `cli/tmp`，`tmp/a.bc` 可读而 `state()` 返回空残留。WSL 非特权对照中 `.ll`、`.bc`、`.xiao-obf-stage` 三项在实目录均可见，链接时均不可见。建议前后确认指定目录仍为真实目录，缺失或被重定向即中止。首跑没有证据表明发生过替换。[采集扫描](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L22) · [TMPDIR](../../../23c/entry-20261215/r8-macos-roots/roots_contract.py#L231)

| 关闭项 | 复核依据 |
| --- | --- |
| C137 | 同步三份清单及关联摘要，`schema_version`、`parameters_version` 各改为 `true`、`1.0`、`-1`、`256`、`2`，两端全部拒绝。[整数约束](../../../23c/entry-20261215/r8-macos-roots/roots_contract.py#L189) |
| C138 | 重算身份、响应和缓存链后，三个启动对象、HTTP 输入双向矛盾及三个同级库摘要冲突均被拒绝。合法增项、低优先级 `libc.a`、同摘要别名和同时移除两侧 resolver 记录均通过。同摘要不能证明规范路径相同。[SDK 对账](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L248) |
| C139 | core 65 复用 Runtime 摘要、9 B 的 Runtime、与原日志绑定值或新内联记录相差 2 B 的尺寸均被拒绝。原件与匹配的新内联记录通过。[构建](../../../23c/entry-20261215/r8-macos-roots/prepare-macos-roots.py#L113) · [核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L182) |
| C141 | WSL UID 65534 下，实目录权限 `0700 / 000 / 0700`，旧扫描结果为 3 / 0 / 3 项，新扫描为 3 / `PermissionError(13)` / 3。不可读缓存子目录也中止。模拟 CLI 正常返回或抛错后，封锁目录均恢复 `0700`。 |
| C143 | 两端以 `core.autocrlf=true` 独立检出属性、工作流和两个批次。roots 53 件字节不变，YAML 从 5,597 B 变为 5,747 B（150 个 CRLF），归档与自检通过。混合行尾和孤立 CR 自检退出 1。确认工作流干净后按文档仅刷新该文件，恢复 LF，自检仍通过。成功收据仍拒绝 CRLF。[刷新步骤](../../../23c/entry-20261215/r8-macos-roots/commands.md#本地检查) |
| C144 | hit EXE、缓存 artifact 或缓存根复用 `success.json` 的 inode 均被拒绝；换 inode 保持 mtime 通过。模拟跨设备节点会中止采集。首跑 5 份非空快照各有 6 个不同 inode，未记录设备号。[快照](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L298) |
| C145 | 单段 `41m 1s`、零用时和合计 2,400.01 s 被拒绝，合计 2,400 s 通过。原件合计 202.47 s，构建和 job 限时分别为 40 和 120 分钟。[用时核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L135) |
| C146 | 批次说明和命令均登记首跑 URL、已撤 push 和后续重采条件。8 个本地链接有效，5 段 Bash 通过语法检查，首跑参数与 REVIEW-49 一致。两端用本地重打的 ZIP 实跑提取和回验命令均通过。[批次说明](../../../23c/entry-20261215/r8-macos-roots/README.md) · [首跑回验命令](../../../23c/entry-20261215/r8-macos-roots/commands.md#首跑回验已结束) |

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 实跑 `verify-macos-roots.py`、`check-contracts.py` 均退出 0。归档 `complete=true`，三例齐全，stdout 与 [verify.log](../../../23c/entry-20261215/r8-macos-roots/macos-v1/verify.log) 逐字节一致，`verify()` 与 `verification.json` 一致。两端各编译检查 6 份 Python；快照、prepare、core 65、Runtime 四份超过 1 MiB 的普通长日志分别保留 2、10、4、3 条记录，摘要和偏移匹配，摘录各 131,095 B。

`6127f8e1` 与 `47fc30c9` 的 `macos-v1` 树均为 `1e43fda9`。43 件共 **439,852 B**，最大 `success.json` **138,198 B**，两端与 Git 原件逐字节一致。[索引](../../../23c/entry-20261215/r8-macos-roots/macos-v1/index.json) SHA-256 `58e210b271c0890d04155a075d9ab10b4537e29cbf192584046bd1070a4879f6`，42 项尺寸和摘要全匹配。35 件末尾 LF、6 件为空，`identity.json`、`success.json` 无尾换行；全部 UTF-8、无 BOM 和 CR。批次 53 件共 562,322 B，变更的 6 份脚本和 2 份文档共 121,602 B，最大 `check-contracts.py` 47,042 B，均为 LF。[清理收据](../../../23c/entry-20261215/r8-macos-roots/macos-v1/cleanup.json) 为 `removed=true`，未重访 runner；两端临时检出、夹具和编译产物已清理。

2026-12-30 修正两处标题锚点后，`check:docs` 通过。此前 `check:usedocs` 和 `actionlint` 通过。`check:layout` 已执行，续接时无法取回退出码。

工作流与父版相同，仅 `workflow_dispatch`。本地 `origin/main`（`717e17e6`）仍缺两个 macOS R8 工作流，C121 仍部分关闭。R8 保持 `partially_closed`，macOS 精确库存准入、查找边界和整构建资源仍待证。23D 限文档，23E 阻断，完整 23B、23C 签收及发布授权均为 `false`。[Workspace gates 50828314532](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/50828314532) **待回填**。 [结构化复核](review.json)

## 23C-REVIEW-51 · 2026-12-30 · 019b404d

**结论 `restricted_23c_continuation_23d_documentation_only`。** C140、C142、C149 关闭，C147、C148 部分关闭。新增 C150–C152（中）和 C153（低）。首跑 `50807949487` 的 64 根 miss/hit 与 65 根拒绝继续作为 23C 受限证据。此次复核使用 Windows 和 WSL 上的首跑收据与独立临时夹具。完整 23B、23C 签收及发布授权仍为 `false`，23D 限文档，23E 阻断。R8 保持 `partially_closed`，macOS 精确库存准入、查找边界和整构建资源仍待证。[首跑收据](../../../23c/entry-20261215/r8-macos-roots/macos-v1/index.json) · [结构化复核](review.json)

在两端独立复制首跑收据，以首跑 CI 上下文调用 `verify()`、`collect()` 和使用新测试索引的 `verify_archive()`。raw 拒绝的变体另组测试归档，以独立检验归档路径。所有改动包均被首跑受信索引拒绝。

| 项 | 状态 | 两端实际结果 |
| --- | --- | --- |
| C140 | `closed` | 仅一行 `fatal: the remote end hung up unexpectedly`、六条 Git 记录放到最后一条 Ninja 链接记录后、把 C/CXX 检查改为 `/usr/bin/clang` 或 `/usr/bin/clang++`，三步均拒绝。实跑本地 `snapshot()` 读取 pinned commit、无 fetch 调用且生成与首跑一致的源元数据，空 `snapshot.log` 三步均通过。[来源核验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L105) |
| C142 | `closed` | 原始 `check_calls()` 通过。只在 `case_env` 把 `TMPDIR` 设为 `work`、把 EXE 命令换成 `true`、直接省去 EXE subprocess，分别被环境、命令和调用记录检查拒绝。夹具观测 macOS subprocess 调用边界。[调用夹具](../../../23c/entry-20261215/r8-macos-roots/check-contracts.py#L781) |
| C147 | `partially_closed` | core 65 复用首跑 EXE 或候选 JSON 的摘要且保留 56,875,848 B，三步拒绝。另把 core 尺寸与摘要同时设为 `success.json` 的 138,198 B 与摘要，仍因格式不同被拒绝。首跑的 EXE 与缓存 artifact 别名通过。已知补丁物料的剩余缺口见 C151。[摘要对账](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L355) |
| C148 | `partially_closed` | 131,072/131,073 B 的彩色与纯文本 Runtime 重复记录、65,537 个前导空格的冲突分支行，三步均拒绝。单条正确彩色 Runtime 两尺寸通过，摘录保留原偏移与字节。普通行跨摘录切点的 131,072、131,073、131,593 B 正控均通过。把补录的 `78` 字节换成 `0a`，同步回执和测试索引后拒绝。边界字段缺失、失实及台账逆向对账的缺口见 C150。[摘录回验](../../../23c/entry-20261215/r8-macos-roots/roots_contract.py#L292) |
| C149 | `closed` | 实目录为空或出现三种残留均如实报告。Windows 与 WSL 的同设备目录符号链接指向含 `a.bc` 的 `work/real` 时，`state()` 拒绝；缺失或换成普通文件也拒绝。WSL UID 65534 上，实目录 `0700 / 000 / 0700` 的结果为 3 项 / `PermissionError(13)` / 3 项，符号链接同样被拒绝。[扫描](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L22) |

- **C150（中）· 摘录可接受与完整日志矛盾的边界台账。** 在 131,073 B 的 `snapshot.log` 令 `fatal:` 从偏移 65,536 开始，保留真实首尾和完整摘要，去掉补录的 1 B `gap`，测试索引回验通过。另在 131,136 B 的 64 B 全 LF 间隙中登记并不存在的 55 B `From` 行，或在 131,137 B 的尾部首行放入错误分支并填入虚假的 `tail_prefix`，测试索引回验也通过。两端 raw 和 `collect()` 拒绝三组。小间隙应强制补录，并将台账逐行与重建字节双向对账；大间隙应明确截断行边界，避免只凭前缀声明跳过完整可见行。[边界扫描](../../../23c/entry-20261215/r8-macos-roots/roots_contract.py#L292) · [台账校验](../../../23c/entry-20261215/r8-macos-inventory/verify-macos-r8.py#L96)
- **C151（中）· 摘要对账遗漏固定补丁。** 从 `6abf4c8c` 读取 7,900 B 的 `xollvm-observation.patch`，其摘要匹配 `fixed.patches[1]`。在 core 65 的 summary、case、probe 和 build 记录中复用该摘要，保留 56,875,848 B 工件尺寸。三步均接受矛盾的尺寸和格式声明。建议从 pinned Git 对象把两份补丁及其他已知尺寸的固定物料加入对账，保留同签名的合法别名。[固定补丁](../xollvm-observation.patch) · [摘要对账](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L355)
- **C152（中）· observer 构建失败可与成功回执并存。** 仅把 `prepare.log` 的 `[54/54] Linking CXX shared module Obfuscator.dylib` 改为 `ninja: build stopped: subcommand failed.`，保持 CI 步骤成功，再以普通行补到 131,585 B 复测。两种尺寸三步均通过，首条 Ninja 进度记录只能证明顺序。建议在完整扫描和回验中识别 Ninja 致命失败，并校对 plugin 构建完成记录。[顺序校验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L121) · [构建配方](../prepare-macos-product.py#L168)
- **C153（低）· 另一个实目录可代替原 TMPDIR。** 扫描空 `cli/tmp` 后在其中建 `a.bc`，把该目录改名至 `work/moved-tmp`，再建空的同设备 `cli/tmp`。两次快照一致，移出的实目录仍有 `a.bc`。本次夹具的旧目录仍在 `work` 内，最终清理另行验证。建议在创建时记录 `st_dev` 与 `st_ino`，在 CLI 前后扫描中确认目录身份。[目录扫描](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L22) · [调用前后快照](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L175)

Windows Python 3.12.10 和 WSL Ubuntu-26.04 Python 3.14.4 均执行 roots 与 inventory 的 `python -B …/check-contracts.py`、`verify-macos-roots.py --repo . --receipt …/macos-v1`（使用首跑受信参数）及 `verify-macos-r8.py --repo . --receipt …/macos-v1`，全部退出 0。两端各以 `py_compile` 检查 12 份 Python。roots 回验 stdout 为 6,538 B，与 `verify.log` 逐字节一致，`complete=true` 且三例齐全，inventory 五例齐全。WSL 使用一次性 LF 检出。Windows 运行 `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout`、`git diff --check 47fc30c9..019b404d` 和 `git diff --check` 均退出 0；用本地缓存 v1.7.7 构建的 `actionlint` 检查两个 macOS R8 工作流也退出 0。[首跑完整命令](../../../23c/entry-20261215/r8-macos-roots/commands.md#首跑回验已结束) · [库存检查](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接)

`macos-v1` 在 `6127f8e1`、`47fc30c9`、`019b404d` 的树均为 `1e43fda9`。43 份原件共 439,852 B，42 条索引均与尺寸及摘要匹配，最大 `success.json` 138,198 B。35 份末尾 LF、6 份为空，`identity.json` 与 `success.json` 保留无尾换行的原字节。roots 的 53 件及 inventory 的 58 件均小于 1 MiB，无 BOM 或 CR。两份工作流的 Git 对象为 LF；Windows 工作流检出为 CRLF。全局 `review.json` 在此次追加前的 Git 版本已有 1,342,228 B，保留既有历史。首跑清理收据 `removed=true`，两端夹具及编译产物已清理；独立测试确认未列入白名单的日志和测试私钥标记未进入归档。[清理收据](../../../23c/entry-20261215/r8-macos-roots/macos-v1/cleanup.json)

本地 `origin/main`（`717e17e6`）仍缺两个 macOS R8 工作流，当前工作流仅有 `workflow_dispatch`，C121 保持 `partially_closed`。分支治理核对使用本地引用和此前复核记录。本轮 Workspace gates 标为 `pending_backfill`，由中枢回填。

## 23C-REVIEW-52 · 2026-12-30 · 7de41c6a

**结论 `restricted_23c_continuation_23d_documentation_only`。** C151、C152、C153 关闭；C147、C148、C150 部分关闭，REVIEW-51 所列反例均已拒绝但同类边界缺口仍在，新增 C154（中）与 C155（低）。首跑 `50807949487` 的 64 根 miss/hit 与 65 根拒绝继续作为 23C 受限证据。此次复核使用 Windows 与 WSL 上的首跑收据与独立临时夹具。完整 23B、23C 签收及发布授权仍为 `false`，23D 限文档，23E 阻断。R8 保持 `partially_closed`，macOS 精确库存准入、查找边界和整构建资源仍待证。[首跑收据](../../../23c/entry-20261215/r8-macos-roots/macos-v1/index.json) · [结构化复核](review.json)

在两端独立复制首跑收据，以首跑 CI 上下文调用 `verify()`、`collect()` 和使用新测试索引的 `verify_archive()`；raw 拒绝的变体另组测试归档，以独立检验归档路径。所有改动包均被首跑受信索引拒绝。

| 项 | 状态 | 实际结果 |
| --- | --- | --- |
| C147 | `partially_closed` | 两份固定补丁（451 B `xollvm-cmake.patch`、7,900 B `xollvm-observation.patch`）、pinned `bun.lock`、observer 文本与 PNG 源文件清单、候选 JSON、`success.json`/`identity.json`、固定 manifest、EXE 与 Runtime 的摘要声明均在 raw、collect 与测试索引归档被拒；7,900 B 同尺寸文本与 Mach-O 格式冲突亦被摘要表直接拒绝。首跑 EXE 与缓存 artifact 同摘要同尺寸同格式别名通过。打包阶段仍未纳入生成的 `ci.json`，见 C155。[摘要对账](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L398) |
| C148 | `partially_closed` | 缺失 1 B gap、错误 gap 字节、131,136 B 虚构 `From` 行、131,137 B 伪造 `tail_prefix`、未锚定尾部与可见错误分支均被 raw、collect 与测试索引归档拒绝；正确的 1 B gap 往返恢复原字节。131,072/131,073 B 正确彩色 Runtime 行、普通跨界行（131,073/131,700 B）与 131,593 B 长日志均通过并保留原偏移/字节。头部截断行仍未核对，见 C154。[边界扫描](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L271) · [台账回验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L79) |
| C150 | `partially_closed` | REVIEW-51 三个反例（缺失 gap、伪造 `From` 台账行、伪造 `tail_prefix`）及未锚定尾部、可见错误分支均拒绝；缺口字节重建、摘要核对与双向台账检查生效。头部跨界截断行仍可漏过，见 C154。[边界扫描](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L271) |
| C151 | `closed` | 从 `6abf4c8c` 取得的两份补丁摘要等于 `fixed.patches`，已按尺寸与格式纳入对账。core 65 复用两份补丁、pinned `bun.lock`、observer 文本/PNG 源文件、候选/成功/身份 JSON、固定 manifest 或 EXE 摘要均在 raw、collect 与测试索引归档拒绝；同尺寸 7,900 B 文本与 Mach-O 冲突被直接注册表拒绝。[补丁](../xollvm-observation.patch) |
| C152 | `closed` | 唯一 `[54/54] Linking CXX shared module Obfuscator.dylib` 替换为 `ninja: build stopped: subcommand failed.` 的 70,828 B 与 131,585 B 变体以错误诊断被 raw、collect 与测试索引归档拒绝；缺链接、错目标 `.so`、未完成 `54/55`、重复链接行被 Ninja plugin build completion 拒绝；补齐至 131,585 B 的合法日志三步通过。[构建记录](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L142) |
| C153 | `closed` | 创建 `cli/tmp` 时记录 `st_dev`/`st_ino`，扫描与 CLI 前后强制核对。Windows 与 WSL（含 UID 65534 与 UID 0）拒绝同设备移走并重建空实目录、错误设备或 inode、缺失目录、普通文件及符号链接；稳定目录（含残留及恢复后）通过；`check-contracts.py` 的 `probe-replaced-tmp` 夹具通过。[目录扫描](../../../23c/entry-20261215/r8-macos-roots/probe-macos-roots.py#L22) |

- **C154（中）· 头部截断行未纳入台账核对。** 将冲突分支行放在 65,501 字节处使头部只保留前 35 字节，台账仅登记正确的 fetch 行，131,700 B 测试索引归档回验 `complete=true`，而 raw 与 `collect()` 因完整分支行拒绝；将 `ninja: build stopped: subcommand failed.` 跨 65,536 字节截断并在尾部保留合法 `[54/54]` 链接行时，raw 与 `collect()` 报错误诊断，测试索引归档仍通过。建议对头部末尾无换行片段做部分语义与失败前缀识别，要求台账行覆盖或拒绝，同时保留普通跨界行正例。[摘录回验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L79)
- **C155（低）· 打包摘要对账遗漏生成的 `ci.json`。** 取首跑上下文生成的 797 B `ci.json` 摘要替换 core 65 摘要并保留 56,875,848 B，`verify()` 与 `collect()` 通过且 `pack_error=false`，但测试索引 `verify_archive()` 因 core 与 `ci.json` 尺寸/格式冲突拒绝该包。建议 `pack()` 校验时纳入生成的 `ci.json` 与索引摘要，或在交付前以 `verify_archive` 自检。[打包](../../../23c/entry-20261215/r8-macos-roots/finalize.py#L82)

Windows Python 3.12.10 与 WSL Ubuntu-26.04 Python 3.14.4 均执行 roots 与 inventory 的 `python -B …/check-contracts.py`、`verify-macos-roots.py --repo . --receipt …/macos-v1`（使用首跑受信参数）及 `verify-macos-r8.py --repo . --receipt …/macos-v1`，均退出 0；两端各 `py_compile` 检查 12 份 Python，`git diff --check` 退出 0。WSL 使用一次性 LF 检出，并以 `setpriv --reuid=65534` 复跑 C153 夹具通过。Windows 运行独立小样本脚本（临时目录已清理）覆盖 C147–C155 的全部反例与正例，均按预期拒绝或通过；`bun run check:layout`、`check:docs`、`check:usedocs` 与本地缓存 v1.7.7 构建的 `actionlint` 检查两个 macOS R8 工作流均退出 0。首次在 Git Bash 并发运行 roots `check-contracts.py` 时，Windows `platform.system()` 的 WMI 查询瞬时失败经 `_syscmd_ver` 消耗 test mock 的 `check_output` 序列而抛 `StopIteration`；单独在 pwsh 复跑退出 0 且未复现。[首跑完整命令](../../../23c/entry-20261215/r8-macos-roots/commands.md#首跑回验已结束) · [库存检查](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接)

`macos-v1` 在 `6127f8e1`、`47fc30c9`、`019b404d`、`5e9080cf`、`7de41c6a` 的树均为 `1e43fda9`；43 份原件与 `6127f8e1` 逐字节一致，共 439,852 B，42 条索引均匹配，最大 `success.json` 138,198 B；35 份末尾 LF、6 份为空，`identity.json` 与 `success.json` 保留无尾换行原字节。roots 53 件（587,839 B）与 inventory 58 件（545,884 B）均小于 1 MiB、无 BOM 或 CR；未新增未绑定归档日志，临时脚本与 `__pycache__` 已清理。两份工作流的 Git 对象保持仅 `workflow_dispatch` 且为 LF；`7de41c6a` 未改工作流与产品代码。

本地 `origin/main`（`717e17e6`）仍缺两个 macOS R8 工作流，C121 保持 `partially_closed`。分支治理核对使用本地引用和此前复核记录。本轮 Workspace gates 标为 `pending_backfill`，由中枢回填。

## 23C-REVIEW-53 · 2026-12-30 · e0d69070

**结论 `restricted_23c_continuation_23d_documentation_only`。** C147、C148、C150、C154、C155 关闭；C121 仍部分关闭，未新增问题。提交 `e0d69070` 针对 REVIEW-52 剩余两项：头部无换行截断片段按可能记录/错误前缀结合台账与 gap/tail 重建核对，使 raw、collect 与测试索引归档对同一日志结论一致（C154）；打包阶段将生成的 797 B `ci.json` 纳入摘要/尺寸/格式对账，并在重命名上传前以 `verify_archive()` 自检（C155）。首跑 `50807949487` 的 64 根 miss/hit 与 65 根拒绝继续作为 23C 受限证据。完整 23B、23C 签收及发布授权仍为 `false`，23D 限文档，23E 阻断。R8 保持 `partially_closed`，macOS 精确库存准入、查找边界和整构建资源仍待证。[首跑收据](../../../23c/entry-20261215/r8-macos-roots/macos-v1/index.json) · [结构化复核](review.json)

在 Windows 独立复制首跑收据，以首跑 CI 上下文调用 `verify()`、`collect()` 并使用新测试索引调用 `verify_archive()`；raw 拒绝的变体另组测试归档，以独立检验归档路径。所有改动包均被首跑受信索引拒绝。

| 项 | 状态 | 实际结果 |
| --- | --- | --- |
| C154 | `closed` | 新增 `possible_record_prefix()` 对 `LOG_ERRORS`、`EXTRA_RECORDS` 与 `LOG_RECORDS` 做前缀识别（先做 ANSI 与空白规范化）；raw/collect 的 `scan_log()` 将无记录覆盖的歧义头片段截到前一个 LF 并同步 `excerpt_sha256`，`read_log_excerpt()` 对可能的记录/错误头片段要求台账行覆盖完整行或直接拒绝。独立 131,700 B `snapshot.log`（冲突 `* branch` 从 65,501 起，头留 35 B）与 131,700 B `prepare.log`（`ninja: build stopped: subcommand failed.` 跨 65,536，头留 18 B，尾部保留合法 `[54/54]` 链接行）均被 raw、collect 与测试索引归档拒绝；把冲突行写入台账时由语义检查拒绝。普通跨界行、匹配分支行、131,700 B 长日志、131,072/131,073 B 彩色 Runtime 正例与首跑原日志继续通过并保留原偏移/字节。16,804 个错误/记录行前缀（含 ANSI 颜色与空白）均被识别。[前缀识别](../../../23c/entry-20261215/r8-macos-roots/roots_contract.py#L291) · [摘录回验](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L79) |
| C155 | `closed` | `verify()` 在 `artifact_files` 缺省时按当前上下文与摘录投影 797 B `ci.json` 摘要并纳入物料摘要对账；`pack()` 先写入 `ci.json` 与 `index.json`，再以 `verify_archive()` 自检暂存上传，失败不产生成功包。把核心 65 摘要换成首跑生成 `ci.json` 摘要并保留 56,875,848 B 后，raw `verify()`、`collect()` 与直接 `pack(successful=True)` 均报 `material digest has conflicting size or format`，pack 不留 upload 或临时目录，collect 仅留下 `pack_error=true` 诊断包并被归档核验以 `incomplete CI run` 拒绝；正常首跑打包通过自身 `verify_archive()`。[打包](../../../23c/entry-20261215/r8-macos-roots/finalize.py#L79) |
| C147 | `closed` | 两份固定补丁（451 B、7,900 B）、pinned `bun.lock`、observer PNG 源文件、候选 JSON、`success.json`/`identity.json`（同尺寸）、固定 manifest、EXE 与生成的 `ci.json` 摘要共 9 类 core 65 冲突声明均在 raw 核验被拒；同尺寸 7,900 B 文本与 Mach-O 格式冲突仍由摘要表拒绝，首跑 EXE 与缓存 artifact 别名通过。原剩余原因 C155 已关闭。[摘要对账](../../../23c/entry-20261215/r8-macos-roots/verify-macos-roots.py#L406) |
| C148 | `closed` | 缺失 1 B gap、131,136 B 伪造 `From` 行、未锚定尾部、可见错误分支与伪造 `tail_prefix` 均在 raw 与测试索引归档被拒；1 B gap 正确往返 `0a`。131,072/131,073 B 彩色 Runtime、131,700 B 普通跨界行与长日志仍通过并保留原偏移/字节；原剩余原因 C154 已关闭。[边界扫描](../../../23c/entry-20261215/r8-macos-inventory/r8_contract.py#L271) |
| C150 | `closed` | 小间隙重建、尾部 LF 锚定与双向台账检查保持生效，头部截断片段已纳入台账/错误前缀核对；原剩余原因 C154 已关闭。 |
| C151 | `closed` | 两份固定补丁及其它固定物料尺寸/格式对账保持；冲突 core 65 声明仍被拒，未回退。 |
| C152 | `closed` | 70,828 B 与 131,585 B 的 Ninja 失败日志仍被 raw、collect 与测试索引归档拒绝；缺链接、错目标、未完成计数与重复链接行被拒绝，合法补齐日志通过，未回退。 |
| C153 | `closed` | `cli/tmp` 的 `st_dev`/`st_ino` 身份核对保持；Windows 稳定目录通过，同设备移走重建与错误 inode 被拒；`check-contracts.py` 的 `probe-replaced-tmp` 夹具在 Windows 与 WSL 通过，未回退。 |

本轮未发现新问题。Windows Python 3.12.10 与 WSL Ubuntu-26.04 Python 3.14.4 均执行 roots 与 inventory 的 `python -B …/check-contracts.py`、`verify-macos-roots.py --repo . --receipt …/macos-v1`（首跑受信参数）及 `verify-macos-r8.py --repo . --receipt …/macos-v1`，全部退出 0；roots 归档回验 stdout 6,538 B 与 `verify.log` 逐字节一致，`verify()` 结果与 `verification.json` 一致，inventory 五例齐全。两端各 `py_compile` 检查 12 份 Python，`git diff --check` 退出 0；Windows `bun run check:layout`、`check:docs`、`check:usedocs` 与本地缓存 `actionlint` 1.7.12 检查两个 macOS R8 工作流均退出 0。独立临时夹具脚本（临时目录已清理）覆盖 C154 两场景与正例、C155 冲突及诊断包、C147/C151 九类摘要冲突、C148/C150 边界、C152 失败/完成记录、C153 目录身份与前缀扫描。[首跑完整命令](../../../23c/entry-20261215/r8-macos-roots/commands.md#首跑回验已结束) · [库存检查](../../../23c/entry-20261215/r8-macos-inventory/README.md#自检与交接)

`macos-v1` 在 `6127f8e1`、`47fc30c9`、`019b404d`、`5e9080cf`、`7de41c6a`、`ff4ee4e2`、`e0d69070` 的树均为 `1e43fda9`；43 份原件与 `6127f8e1` 逐字节一致，共 439,852 B，42 条索引均匹配，最大 `success.json` 138,198 B；35 份末尾 LF、6 份为空，`identity.json` 与 `success.json` 保留无尾换行原字节。roots 53 件（594,220 B）与 inventory 58 件（545,884 B）均小于 1 MiB、无 BOM 或 CR；未新增未绑定归档日志，临时脚本与 `__pycache__` 已清理。两份工作流的 Git 对象保持仅 `workflow_dispatch` 且为 LF；`e0d69070` 仅改 roots 批次的 4 份脚本，未改工作流、产品代码或 `macos-v1` 原件。

本地 `origin/main`（`533b1b3c`）仍缺两个 macOS R8 工作流，C121 保持 `partially_closed`。分支治理核对使用本地引用和此前复核记录。本轮 Workspace gates 标为 `pending_backfill`，由中枢回填。

## 23C-CLOSURE-54 · 2027-01-02 · e624a3e0

**C121 已关闭。** PR #20（head `5f776fb3`）于 2027-01-01 以 `01ab4ad2` 合入 `main`，加入 `.github/workflows/ollvm-macos-r8.yml`、`.github/workflows/ollvm-macos-r8-roots.yml` 及运行依赖。本地 `main`（`a10a046f`）包含该合并，两份工作流的 Git blob 与合并时一致。两份 YAML 均仅声明 `workflow_dispatch`，权限为 `contents: read`，runner 为 `macos-15`，收尾上传探针归档。此前记录的默认分支缺少这两个入口的问题已解除。[PR #20](https://github.com/Programming-Language-Xiao/Xiao/pull/20) · [合并提交](https://github.com/Programming-Language-Xiao/Xiao/commit/01ab4ad20f9d18121ea1ee5c3c5846f4312d1abc)

受审提交为 `e624a3e0`（`codex/23a-ollvm-probe`），其 Workspace gates `52769181555` 已确认 `success`。本轮核对 Git 与既有运行状态，未采集新证据或触发 macOS run。库存首跑 `50727279833` 和搜索根首跑 `50807949487` 继续作为 23C 受限证据。[Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/52769181555) · [库存首跑](../../../23c/entry-20261215/r8-macos-inventory/README.md) · [搜索根首跑](../../../23c/entry-20261215/r8-macos-roots/README.md)

结论为 `restricted_23c_continuation_23d_documentation_only`。`full_23b_acceptance`、`full_23c_acceptance`、`release_authorized` 均为 `false`，23D 限文档，23E 阻断。`r8_status` 为 `partially_closed`。[结构化复核](review.json)

### R2–R8 残余定义与验收条件

六项残余沿用 `findings` 中的原始定义及 REVIEW-53 的 `residual_blockers`。R6 已关闭。下列建议供后续 23C 排期。[结构化复核](review.json)

#### R2 链接依赖内容身份与缓存

按名链接库或 SDK/CRT 输入的实际字节若未纳入身份，物料变化后可能复用旧 EXE。当前为 high、`partially_closed`。实际使用的 HTTP 归档已绑定内容，三平台已有受限的物料变化 miss、重复 hit、恢复旧身份 hit 证据。全依赖闭包、逐物料变化的缓存矩阵和 macOS 23C-1B 仍待补齐。[缓存与物料回执](../../../23c/entry-20261214/r4/README.md) · [macOS HTTP 回执](../../../23c/entry-20261215/macos-http-49368495594/README.md)

关闭需证明三平台实际链接的库、SDK、CRT/startup 及工具、插件、Runtime/HTTP、源码和补丁等固定物料的依赖闭包，并用实际 CLI 逐项验证有效物料变化后成功构建并 miss、重复 hit、恢复旧身份后 hit，核对 EXE 和回读身份。若核心摘要同时改变，记录对 miss 归因的限制。[逐物料验收设计](../../../23c/entry-20261214/r4/design.md)

建议继续按平台补采链接物料与缓存证据。发布授权为 `false`。

#### R3 受信本地路径时序与 rustc 来源

工具、依赖和输入的校验与实际使用之间存在 TOCTOU，记录的摘要可能与执行或链接的字节不一致，rustc 仍缺固定二进制的来源和字节证明。当前为 high、`partially_closed`。现有书面接受只覆盖受信本地构建，已有前后哈希、尽力路径保护和身份不符时拒绝。[R3 书面接受](r3-acceptance.json)

关闭需证明实际使用的工具及链接输入与验证时的固定字节一致，补齐 rustc 二进制来源和内容身份，并按目标部署环境独立复审。建议冻结在受信本地范围并文档化残余风险，扩展部署范围前补齐这些证据。发布授权为 `false`。[23C 执行计划](../../../../23c-ollvm-hardening-plan.md#23d23e-与发布边界)

#### R4 产品故障、缓存和生命周期矩阵

部分产品证据尚不足以支撑完整故障、缓存、生命周期与恢复验收。当前为 medium、`partially_closed`。已有 WSL 的真实 EH 装载拒绝和 Windows/macOS 的限定正例，Windows/macOS 的 EH 装载负例仍为 `not_run`。Windows/WSL 已有受限的进程中断及恢复证据。WSL 已命中 final IR 的 64 MiB 大小拒绝，Windows 已命中独立的 128× 增长拒绝。[WSL EH](../../../23c/entry-20261215/eh-probe/README.md) · [Windows EH](../../../23c/entry-20261215/win-eh/README.md) · [macOS EH](../../../23c/entry-20261215/macos-eh/README.md) · [事务回执](../../../23c/entry-20261215/txn-kill/README.md) · [WSL IR](../../../23c/entry-20261215/ir-growth-64m/README.md) · [Windows IR](../../../23c/entry-20261215/ir-growth-win/README.md)

关闭需补齐 macOS 23C-1B 与三平台实际 CLI 的全物料缓存、接纳身份后真实产品故障、Windows/macOS 实际装载负例、跨模块异常展开和完整 CRT/ABI 矩阵。还需内部资源归零、完整生命周期及并发/事务恢复、Windows 和 macOS 的 final IR 大小分支，以及隔离环境的断电与文件系统崩溃恢复证据。[产品验收计划](../../../../23c-ollvm-hardening-plan.md#r4-全物料缓存与产品故障) · [macOS 23C-1B 设计](../../../23c/entry-20261214/r4/macos-1b.md)

建议按缺口继续补采实际 CLI 证据，未到达装载等目标阶段的用例继续记为 `not_run`。发布授权为 `false`。

#### R5 源码来源、许可与签名信任

固定候选的逐文件来源、许可和签名信任根尚未闭合。当前为 high、`remains`。282 个文件中有 236 个缺来源证明，具名来源签收为 0/282。scope A 仅接受固定 23B/23C 隔离候选的残余风险，scope B/C 均未授权。[来源签收与范围](../../../23c/entry-20261215/source-signoff/README.md) · [scope A 决定](../../../23c/entry-20261215/source-signoff/decisions/scope-A-20261216.json)

关闭需逐文件核对来源和权属，补证或替换无法证明来源的文件，验证许可证、NOTICE 和传递依赖闭包，核验工具包签名主体、信任根与最终分发摘要，并取得具名独立技术复审、供应链/许可复审和发布签收。建议冻结对外分发，继续收集可核对的逐文件证明和签收材料。发布授权为 `false`。[发布前门槛](../../../23c/entry-20261215/source-signoff/README.md#发布前门槛清单)

#### R7 TAPI 准入与系统 dylib 内容闭包

原始问题是按文本前缀准入 TAPI，缺少结构与链接语义验证。当前为 medium、`partially_closed`。现有实现限定清单搜索根、宿主目标、系统 install-name 与 TAPI v4 结构子集，已有真实 macOS SDK 的受限 CLI 证据。完整 TAPI/YAML 及实际系统 dylib 字节绑定仍缺。[TAPI 准入规则](../../../../23c-ollvm-hardening-plan.md#r7-限定来源及结构校验) · [macOS SDK 回执](../../../23c/entry-20261215/r8-bounds/macos-r8-v2/README.md)

关闭需验证完整 TAPI/YAML schema、targets/exports/reexports 和链接器解释的一致性，并补齐实际系统 dylib 的内容身份和依赖闭包。建议文档化现有限定子集，继续补验准入正反例和系统库身份。发布授权为 `false`。[TAPI 验收设计](../../../../23c-ollvm-hardening-plan.md#r7-限定来源及结构校验)

#### R8 输入身份资源与整构建硬边界

链接身份计算需限制 SDK/CRT 库存遍历、直接原生输入、递归脚本和查找工作量，并验证整构建的资源上限。当前为 medium、`partially_closed`。WSL 已有库存、65,536 次查找、512 MiB 原生输入和脚本图的边界证据。Windows 已有库存精确准入和超限拒绝。macOS SUB 已覆盖库存基线 miss/hit、条目/深度/元数据长度拒绝，以及 64 根 miss/hit 和 65 根拒绝。[配额定义](../../../23c/entry-20261215/r8-bounds/README.md) · [WSL 库存与查找](../../../23c/entry-20261215/r8-admit/README.md) · [WSL 原生输入拒绝](../../../23c/entry-20261215/r8-inputs/README.md) · [WSL 512 MiB 准入](../../../23c/entry-20261215/r8-exact512/README.md) · [WSL 脚本图](../../../23c/entry-20261215/r8-exact-graph/README.md) · [Windows 库存字节](../../../23c/entry-20261215/r8-win-bytes/README.md) · [macOS 库存](../../../23c/entry-20261215/r8-macos-inventory/README.md) · [macOS 搜索根](../../../23c/entry-20261215/r8-macos-roots/README.md)

关闭需补 Windows/macOS 的实际 CLI 查找上限、原生输入与脚本引用边界，以及 macOS 20,000 条目、16 层、2 GiB 库存的精确准入。验收还需扩展 FLA 覆盖，给出原生文件缓冲的内存上界，并证明阻塞 I/O 下可强制执行截止时间、整构建 RSS 受硬上界约束。现有证据覆盖分项配额与协作式截止检查，RSS 采样提供下界。[结构化复核](review.json) · [资源边界计划](../../../../23c-ollvm-hardening-plan.md#r8-身份资源)

建议继续补采平台边界用例，记录资源测量口径，并为整构建硬边界保留独立验收。发布授权为 `false`。
