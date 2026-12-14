# 23B-1 实现候选与 Windows 续跑

最终 macOS 真机证据：[run 49233884665](macos-final-49233884665/README.md)，HEAD `9dfe8a67`，product-arm64/macos-arm64 均 success；product_complete=true、107 条实际 CLI 记录，其中 BCF/FLA 多级成功、SUB 零生效/预算/R1/插件失败关闭齐全；crt1.o 绑定、Darwin `-lto_library` 剥离与固定 linker 链接通过。`release_ready=false`，独立复审 pending；R4/R5 仍阻断完整签收/发布。下文“macOS 待 dispatch”是历史状态。

最新复审整改：[R6–R9搜索语义、TAPI和资源边界](r6-r9-fixes.md)。逐目录选择对齐固定lld，实际linker仅搜索manifest目录；macOS仍待重新dispatch，不宣称本批真机通过。

23B-2最新：[CLI原生库探测与实际内容绑定](link-binding.md)。Windows真实CLI quick已恢复成功；WSL因实际GCC15相对引用脚本明确拒绝，macOS待dispatch；不是三平台完整验收。

当前R3政策：[星崽书面接受](review/r3-acceptance.json)仅适用于**受信本地构建环境**，不推广远程/多租户/不可信构建；CLI混淆入口已恢复，权限证明保留尽力检查、固定摘要及前后哈希保持，R1/R2限制不放宽。残余high、release_authorized=false；独立复审原结论不改，待复核。后文无条件入口关闭描述为接受前历史，当前边界见[整改增量](review-fixes.md)。

当前独立复审整改：[R1–R4 修复与受限状态](review-fixes.md)。混淆辅助IR预检拒绝；链接输入须唯一解析并绑定文件内容；工具不可变性无法证明则拒绝。当前实验安装及CLI未验证的工具发现不开放成功路径，下面历史成功证据不能冒充本次安全收紧后的验收；仍非发布就绪。

当前状态：[macOS 产品 CLI 成功回填](macos/README.md)，run `49156803838`/attempt1，product-arm64 与 macos-arm64 均 success；product_complete 和 real_opt_faults_complete 均 true，release_ready=false。下文“macOS 未执行/待 dispatch”均为历次修复历史，不代表当前实测状态。

三平台有限产品证据现已具备：Windows [真实CLI三样本/身份/种子/缓存/失败关闭](windows-fix3-cli.json)及[三样本全矩阵](windows-three-product-matrix.json)；Linux [真实产品核心三样本/种子/缓存](linux-fix3-observer.json)及[全矩阵](linux-three-product-matrix.json)；macOS [真实CLI全矩阵与额外检查](macos/product.json)。Linux 本地证据入口是产品协议/driver，不冒充其全部已由CLI外壳运行；macOS已真实执行xiao build外壳。全物料缓存、产品端到端故障矩阵、独立复审仍未完成，性能留23C，不宣称发布就绪。

最新：[FIX2/3 observer manifest 与 COFF/map 修复](manifest-fix3.md)。失败 run 的 sdk-tool 是 llvm-config，macOS 将从固定 bottle 受控重建，禁止使用旧插件清单或跳过身份校验。

最新续批：[产品探针补齐与 macOS 手动 dispatch](product-probe-followup.md)。包含三样本全矩阵、实际 Runtime/链接身份缓存变更和真实 opt 故障证据；macOS 仅准备工作流，尚未执行。

2026-12-14 授权续批见[统计补丁与预算回填](continuation-20261214.md)及[独立差异复审材料](source-delta-review.md)。下文保留 12-13 发现缺口时的历史记录，当前统计补丁、成功差分与预算状态以续批页为准。

本批在用户要求下保留并继续工作区改动，不 commit/push，不改冻结 Runtime/ABI、归档能力、registry 或根 README 来源披露。不是发布就绪回执。

[协议与身份提案](implementation-proposal.md) · [初次 Windows 失败摘要](windows-summary.json) · [Windows 拒绝回归](windows-rejection-summary.json) · [WSL 拒绝回归](wsl-rejection-summary.json) · [真实样本脚本](run-smoke.py)。

当前实现候选包含 parser、核心请求双重校验、固定工具摘要与参数、独立身份/缓存域、目标同卷 staging、发布前验证和同卷替换。非原生、非法 seed、零生效/覆盖不可证均拒绝；无混淆时不要求 opt。

续跑发现固定插件报告的 `Changed` 并非实际变换计数：SUB 辅助 IR 可增长但 Changed=false，BCF Changed=true 时指令增量也可为零。现已要求每必需函数、每所选 pass 恰有一条明确记录及实际计数；旧报告缺计数返回 OBF-008，不开放无证明成功路径。新增统计补丁必须登记并复审；原有固定探针工具未替换。

Windows 初次控制流全开请求 OBF-008，保留 `windows-summary.json`。强化检查后，Windows 与 WSL 的控制流、能力拒绝、除零三个全开请求均 OBF-007（上游预算已耗尽），旧 EXE sentinel 完整、无新公开 IR/成功缓存；未混淆基线实际运行分别核对 stdout、stderr 错误码及 exit。两平台非法 seed、未知 pass、null 配置、非原生入口、缺 opt、错 opt 内容注入通过。两份 `*-rejection-summary.json` 的 `failures=[]` 仅指这些拒绝断言通过，不能解释为混淆成功语义矩阵通过。

本轮 WSL 复用 `/root/23b-target`，`CARGO_BUILD_JOBS=2`、`CARGO_INCREMENTAL=0`，只构建 xiao-core，一个目标约 21 秒完成；未同时构建其他 Rust 目标，未再次 OOM。首次命令因继承 PATH 空格/括号引发 Bash 语法错误，改为固定最小 PATH 后成功。前轮内存压力中止不计通过。macOS 未执行，历史三平台探针不计本批结果。正式时间/RSS/体积预算、签名信任根、完整依赖闭包和新增统计补丁审阅仍待完成；不自行采用上游默认预算作为批准策略。

Windows 验证：CLI/协议 59 tests、333 assertions；TypeScript 类型检查；codegen 库 68 passed；driver 库 73 passed、1 个既有 ignored；相关 all-targets clippy `-D warnings`、fmt，以及 docs/usedocs/layout/diff 检查。发布单测真实锁住 Windows 目标文件，验证 OBF-010 后旧字节不变，解锁后整文件替换成功。首次刷盘因只读句柄失败，改为可写句柄后回归通过。测试并未宣称断电持久性或三平台原子发布矩阵完成。

尚未完成：固定插件实际计数/eligible 统计补丁与独立复审、成功混淆三样本 stdout/stderr/exit 差分、七集合×O0..O3 真实构建、固定/不同 seed 最终 EXE、成功缓存 miss/hit 全项变化矩阵、真实错插件/ABI/注册失败/崩溃/非法 IR/进程超时与 RSS 限额注入、完整依赖/签名闭包、并发/中断/断电与辅助输出事务矩阵。本批不添加任意可执行假工具绕过固定摘要；模拟报告拒绝单测不能冒充上述真实注入证据。

候选仍有未满足冻结的实现项：工具进程尚无三平台超时/RSS 收割机制；Linux/macOS 依赖清单不完整；上游可能在内部预算不足时节流而不报告，应通过统计补丁显式记录；必需函数集合目前从优化后定义提取，尚未完成优化删除原因及启动 shim 排除证明。这些缺口与无实际计数一起阻止开放成功路径。缓存/内嵌身份/发布代码尚属于未验收候选，不能因为单测通过写成完成。

后续验证结果会在本目录追加；任何未执行或受阻项目明确记录，不能用单元模拟代替真实插件/后端运行。
