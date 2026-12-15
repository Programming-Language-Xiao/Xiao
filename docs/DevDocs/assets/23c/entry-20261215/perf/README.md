# 23C-3A 三 pass 搜索与冷构建基线

本批只调查/测量/保存证据，不改产品、Runtime/ABI、registry、清单、pass 顺序或预算，不 commit/push/发布。基线入口为 HEAD c0f79910 保存的 1C 本地固定核心；核心、Runtime、manifest、SDK/插件摘要详见每平台 summary/compiled-manifest。正式阈值需要星崽书面批准；此目录的统计和后续提案不生效。

## 设计与进度

[measure.py](measure.py) 实际调用 TypeScript CLI，先搜索 6 种小结构 O0、2 种 O1，再运行 16 个代表配置×5 次独立冷构建，共 80 次/平台。覆盖 control、arithmetic-iterator、最小 SUB 的 sub-iterator、最接近三 pass 门槛的 condition，关键 plain/FLA/BCF/SUB/BCF+FLA/三 pass 及 O0/O2。每格五行均保留，包括拒绝，不将 5 次运行冒充 5 次编译。额外 seed 2–5 只搜索 condition-no-else，不改冻结 sub→bcf→fla 顺序。

Windows 完成后才开始 WSL，单次 CLI 串行，CARGO_BUILD_JOBS=2。当前是否完成及原始结果见 [Windows 回执](windows/README.md)、[WSL 回执](linux/README.md)、execution.json。每个平台 aggregate.json 统计每格 min/median/max/mean/stdev，summary.json 与 case/record.json 是原始逐次结果。它们的 complete 表示本轮执行完成，不等于三 pass 成功、macOS 已测或发布验收。

每次单独 work/case 目录，缓存初始不存在，所有成功混淆必须 cache_hit=false、所选 pass transformations>0、运行 stdout/stderr/exit 与同源同 O plain 逐字相同；每次拒绝保留真实 code/phase 并断言旧 EXE 保持、无新 IR、无成功缓存。任何 seed 搜索若成功，同样要过这些条件，不以内部 opt 报告替代真实 CLI。

## 测量方法与误差

墙钟从启动 CLI 前到 CLI 退出，包含工具发现、优化、身份库存扫描、后端/链接与发布；不含后续 gzip、摘要统计、运行和清理。plain 为保存 IR 使用合法 --emit-llvm，存在辅助输出 IO 混杂。每格五次只有产品缓存冷，未清空 OS 文件页缓存，不能称磁盘冷/机器冷。记录 CPU/内存/电源快照，但机器未封锁后台任务或固定频率，这不是无干扰性能实验。

RSS 原始序列在每 case/rss-samples.jsonl.gz：Windows psutil 工作集、Linux /proc/stat 驻留页；请求间隔 20ms，真实间隔 max/mean 在记录中。记录同一采样时刻的进程树 RSS 和各 PID 峰值；插件与 opt 共地址空间，不可虚构独立 plugin RSS。短命子进程可能漏采，角色缺失不是零内存，采样峰值低于真实瞬时峰值；共享页会在进程树求和中重复计入。观察线程/压缩进程不计入目标树，但会产生 CPU/IO 扰动。运行时间是单次实际执行，不预热、不做吞吐统计，运行峰值内存未测。

内部 input/optimized/obfuscated/embedded IR 和 backend.o 只读轮询，最后读取可能竞争写入/删除。保存大小、SHA、gzip，不把压缩后的大小混作 IR/对象字节。成功项 canonical obfuscated.ll+隔离 main 的重建 final IR SHA 必须等于内嵌 final_ir_sha256，并验证 input SHA。拒绝项若无 embedded.ll，使用同 O plain CLI 的 main 重建 startup，并标注诊断性质。reported growth_with_startup 是重建 canonical final/input；growth_without_startup 是原始观察文件字节比，两者不混用。plain IR 大小由 plain.ll 直接取得；plain 后端临时对象可能未捕获，object_bytes=null，不冒称 0。

## 放大来源与未覆盖

固定源码显示 BCF 在 terminator 前拆分原块、生成不透明条件和额外路径；FLA 再对这些块做 dispatcher/state/router 转换，并涉及 CFG 变化前 demote/恢复 SSA。组合成本不是 SUB、BCF、FLA 单次相加。按逐函数报告的 insts_before/after、eligible_sites 和 transformations 分段观察，不改顺序、不替换 pass 或关闭效果检查。

初始 Windows condition-no-else 报告：83→94（SUB=1）→3477（BCF=17）→8138（FLA=1）条指令，重建最终 IR 约55.97×，真实 OBF-007。这说明既有较小源码也可能被 BCF 不透明控制流与 FLA 路由共同放大；不是计数缺失导致。O1 的同源约48.32×却 SUB 零生效、OBF-008，不能只看增长小于50×就判成功。

仍缺 macOS 真机性能与新三 pass 语料。CI 设计为在已有 macOS product job 完成工具准备/普通矩阵后，单独串行运行此测量脚本，最多2个构建 job、独立 work/receipt；macOS 需新增明确的进程 RSS 后端（当前 Linux /proc 后端不可用于 Darwin）或 /usr/bin/time -l 对核心/工具隔离观测，保留 OS page-cache/共享页/采样误差。不得直接声称本脚本当前可采 macOS RSS。本批不改 workflow、不 dispatch；macOS 要中枢批准后另加入口并实测。

23C-2B 的 TLS/证书/取消/close/drain/资源归零仍待专门测试；HTTP 1C 仅既有离线有限证据。性能数据不能替代这些语义/生命周期负例。三 pass 原生教程成功要求是否满足，以实际成功产物/身份/运行日志为准，拒绝不算成功。

## 最终结果与未批准提案

[audit.json](audit.json) 通过：Windows/WSL 各16格×5次=80次独立产品缓存冷构建，均50 success/30 rejected，无failed或语义不一致。另有结构搜索32次、seed补搜32次，总共224次实际CLI构建。[triple-analysis.json](triple-analysis.json) 保存逐函数计数、各pass前后指令数和IR摘要。

有限搜索未找到三 pass 成功。O0 最小重建最终/输入比：Windows **53.05×**（condition-no-else seed5），WSL **58.15×**（同结构seed1），均OBF-007；部分O1小于50×但SUB=0、OBF-008。已尝试6种小结构、O0/O1及seed1–5，不是对所有语法/seed的穷尽证明。未调限额/顺序/效果检查，未用填充分母伪造通过；没有三pass成功EXE可记录机器码，真实SUB单pass机器码证据仍引用2A。

| 五次中位墙钟（秒） | Windows | WSL | 五次结果 |
|---|---:|---:|---|
| control O0 plain | 8.116 | 1.721 | success |
| control O0 FLA | 29.095 | 32.480 | success |
| control O0 BCF | 29.215 | 32.382 | success |
| arithmetic-iterator O0 SUB | 29.020 | 32.184 | success，SUB=1 |
| arithmetic-iterator O0 BCF+FLA | 19.420 | 17.831 | OBF-007 |
| arithmetic-iterator O0 三pass | 19.260 | 17.779 | OBF-007 |
| sub-iterator O0 SUB | 29.004 | 32.181 | success，SUB=1 |
| condition O0 三pass | 19.087 | 17.782 | OBF-007 |
| arithmetic-iterator O2 SUB | 19.116 | 17.680 | OBF-008 |
| arithmetic-iterator O2 FLA | 29.289 | 32.078 | success |

每格五条原始记录、min/max/stdev和大小/RSS见windows/aggregate.json、linux/aggregate.json。冷基线最大wall为29.36/34.09秒；最大采样树RSS为210.71/347.79MiB。所有主测量单PID峰值约161.04/298.70MiB。实际最大采样间隔Windows145ms、WSL33ms，短命工具可能漏采；不当作硬RSS上界。CPU/电源/内存快照保留，温度、频率、后台任务未锁定，数据只作候选基线。

[threshold-proposal.json](threshold-proposal.json)：draft_not_approved，approved=false、effective=false。保守正式候选先保留50×/64MiB/300s/单编译器1GiB，不设三pass或O2/O3自动例外。128×只列研究备选、非默认建议：本批没有在放宽策略下执行后端/链接/运行，拒绝时RSS低不能推断放宽后安全。放宽会扩大CFG/IR/身份扫描/后端/IO及DoS面。

星崽书面批准记录格式已在JSON内列出：具名、签署时间、精确proposal SHA、适用平台、四项数值限额、明确例外与有效期、风险接受、证据链接和独立复审。批准前不写回产品。macOS仍待CI设计审批/dispatch，23C-2B TLS/取消/drain等仍未覆盖。

23C-4A（2026-12-15）书面增量：星崽“接受128膨胀”，固定候选本地受信编译测试的 IR 增长现为128×；50×为历史临时候选。64MiB/300s/单编译器RSS1GiB不变，无pass/O自动例外。批准见 docs/DevDocs/assets/23c/entry-20261215/perf/threshold-approval.json（仓库相对路径）；原提案SHA与历史数据不改，macOS/对抗语料/独立复审pending仍阻止发布与最终签收。
