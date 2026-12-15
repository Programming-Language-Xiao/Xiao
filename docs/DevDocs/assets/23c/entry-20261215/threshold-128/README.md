# 23C-4A 128×批准落地与实际验证

批准记录为 [threshold-approval.json](../perf/threshold-approval.json)：2026-12-15星崽（发布责任人，经本会话转达）原话“接受128膨胀”，引用原提案SHA256 `19bdcb1bc65c6d7aa26db8d147059c08af7467a60ae2952bfc9887952f0cecca`。原草案字节保留；批准增量允许固定23B/23C候选、本地受信编译测试128×，无按pass/O自动例外。64MiB/300s/单编译器进程RSS1GiB不变，macOS/对抗深CFG/独立复审pending仍阻止发布/最终签收。不改Runtime/ABI/registry/根README，不commit/push/发布。

## 产品与身份

process.rs 的IR_GROWTH_MAX为唯一数值128，check_ir_size同时保留64MiB硬上限和OBF-007失败关闭。obfuscation.rs的最终canonical IR检查与opt的`-obf-ir-budget-multiplier=128`使用同一常量；固定插件已有该选项，不改插件源、统计补丁或清单摘要。sub→bcf→fla顺序、verify、效果计数和其它flags不变。插件budget_limited仍拒绝。

正式内嵌身份与tools身份预算策略都更新为`23c-128x-64MiB-300s-1GiB-v1`，因此旧50×成功缓存不能和新策略相混。长度级单测覆盖128×边界内通过、>128×返回OBF-007、64MiB边界通过、>64MiB拒绝、saturating乘法不绕过硬上限。该单测不分配超大IR；未声称真实CLI已生成>128×或>64MiB的语料后观察到拒绝。

## 原始回执

[Windows](windows/README.md) 与[WSL](linux/README.md)包含实际CLI三pass、plain运行差分、IR/对象/EXE摘要、逐函数计数、RSS采样及wall。主测复用3A measure.py的只读轮询，旧脚本provenance固定50×/thresholds_approved=false属于历史脚本标签，不是本轮执行策略；不篡改原始日志。以新核心身份、编译代码/opt显式参数及本次批准为准。

Windows已真实成功的O0样本：condition-no-else计数1/17/1、sub-iterator计数1/31/1、arithmetic-iterator计数1/63/2；final/input约55.97×/92.29×/77.27×，与plain逐字运行相同。control以及条件O1仍OBF-008，未绕过效果检查。机器码对比在各平台measured/machine-comparison.json，plain是实际plain CLI IR独立生成诊断对象，triple是实际CLI捕获的后端对象，只比较xiao_entry指令，非仅完整EXE身份差异。

cache-check.py为新隔离缓存验证plain、triple base miss、repeat hit、源码空白变体miss、恢复原源码hit；恢复EXE SHA相等、三pass各>0、身份新预算策略严格匹配。变体改变source_sha，不声称材料变化单因果。每个平台quick.json预期17项完整，采用本批probe-quick.py副本保留旧17项顺序但末项原预算拒绝现在要求成功；旧23B probe及历史JSON未改。

RSS为20ms请求轮询的工作集或Linux /proc resident pages，实际间隔和各PID峰值保留；插件共opt地址空间，短命进程可能漏采，共享页在树求和重复。小于1GiB的采样不是瞬时硬RSS证明；产品资源隔离仍执行1GiB。wall包含CLI及身份库存扫描，单次实测非五次性能验收。成功final IR重建SHA与内嵌身份一致；gzip字节不混入IR大小。

## macOS新期望与未覆盖

probe-macos-semantics.py保留control含SUB必须OBF-008，其它格默认完整成功。非control的BCF+FLA/三pass明确允许集合为：成功且语义/计数/新预算身份/cache全部通过，或仅OBF-007的ir-growth-or-size/pass-budget-throttled/upstream-budget-skip并保旧。理由是Apple CFG与逐函数预算未本机实测，128×不保证任意目标可用；不允许其它错误、任意OBF-008或链接失败。control BCF+FLA要求成功。最多32首次+24repeat=56次，job耗时待dispatch。workflow其它部分不改。

本机不声明macOS通过；中枢commit/push后dispatch。macOS、adversarial/deep-CFG、独立复审、TLS/取消/close/drain、事务kill/断电、正式发布签收仍pending。3A拒绝状态不回写成成功；本批新成功证据单列，批准不授权发布。

## 最终本地结果

两平台各3组O0三pass成功，运行与plain逐字相同。计数依次为condition-no-else 1/17/1、sub-iterator 1/31/1、arithmetic-iterator 1/63/2。Windows final/input为55.97×/92.29×/77.27×，WSL为61.35×/99.47×/83.56×；最大final IR约2.913MB/2.909MB，远低64MiB。Windows wall最大30.40s、WSL37.27s；采样单PID最大164.45MiB/307.79MiB（轮询下界，不是瞬时硬限证明）。

用户入口机器指令对比（plain→triple）：Windows条件134→10393、单元素227→27474、算术585→33463；WSL为115→10366、209→27446、531→33387。对象/反汇编/归一化指令SHA与原日志保留；后端对象含metadata，但计数只比较xiao_entry，未拿身份数据变更冒充变换。此明显放大也说明128×批准仍有资源/DoS风险，不推广到未测深CFG。

两平台cache.json/summary的首次miss、repeat hit、源码变体miss、恢复hit完整通过；quick各17项complete=true。Rust workspace --lib、相关codegen/driver clippy、fmt、TS类型、actionlint、Python编译、macOS verdict/允许集合合同、文档检查通过。新长度边界单测两平台通过，OBF-007/008保留。

TS测试没有全绿：Windows首次299 pass/5 skip/13 fail；仅子进程级PSExecutionPolicyPreference=Bypass、真实Git路径精简PATH复核后311 pass/5 skip/1 fail，唯一残余为历史git冷启动2秒timeout（exit143）。首次及复核原日志均保留，不改TS测试/系统持久策略，也不将skip当pass。该环境失败与本次预算产品改动无文件关联；仍作为未关闭检查报告。

测量复用3A脚本，但本批只做有限成功验证，未完成128×下5次冷构建性能重验。旧50×的3A拒绝数据仍原样保留；不能把它们当作新128×安全验证。真实>128×或>64MiB程序未构造，只有产品长度边界单测；macOS/对抗深CFG/独立复审/发布仍pending。
