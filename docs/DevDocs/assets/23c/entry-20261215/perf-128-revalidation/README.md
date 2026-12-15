# 23C-3B 128×预算复验（执行回执）

本批仅探针/测量/证据，不改产品、Runtime/ABI、清单、限额或workflow，不commit/push/发布。入口HEAD为4a0f2f8f，使用4A保存的固定128×核心，批准原文SHA为70a8f13919d9484ab08e93ee091b97d31f5bda0ed3809bb65d97a043a3785f1a；threshold-approval.json历史字节不改。pending更新将另列approval-pending-update.json，不篡改原批准。

## 五次产品缓存冷构建

复制并收窄3A已验证measure.py为本目录measure-128.py，正确记录128×policy。10格×5次/平台：condition-no-else的plain/FLA/BCF/SUB/BCF+FLA/三pass，sub-iterator和arithmetic-iterator的plain/三pass。每次唯一工作目录、XIAO_HOME和空产品缓存；不清OS页缓存、不声称机器冷。成功必须实际CLI、cache_hit=false、所选pass计数>0、输出/exit与同O plain逐字一致；失败/拒绝原样保留，不在统计中过滤。

Windows先完成cold与stress才启动WSL cold/stress。并发构建为1，CARGO_BUILD_JOBS=2。不重新编译产品/插件，不改SDK/Runtime。Windows使用VS开发环境供plain链接探测，生成命令保存在run-windows.cmd/run-stress-windows.cmd。原始summary与case/record、CLI日志、身份、IR/对象gzip、RSS时序在windows-cold、windows-stress、linux-cold、linux-stress目录；summarize.py输出每格min/median/max/stdev及大小/状态，不平均掉拒绝。

## 对抗/深CFG与有限超界搜索

有界样本：4/16/64个连续条件、多函数调用，8/24层嵌套条件，双层数组循环；每个含额外for推进提供SUB直接add候选。附加无输出小条件测试较大的相对IR放大。源码保存sources/，所有来源可复现。每个plain先建基线再测O0三pass。外层380秒等待不替代产品300秒；只读快照最多64MiB、不故意产生无限递归或无界循环。任何产品失败保旧断言必须通过，OBF-007真实stage区分整体ir-growth-or-size、逐函数pass-budget-throttled、时间或RSS；OBF-008效果拒绝不可冒称超界。

初版probe-bounded.py发生探针语法/摘要写入问题，并有Windows plain工具探测失败、无SUB候选样本的OBF-008；初始windows/目录原日志保留，不能计入正式冷构建或真实超界成功证据。之后改用经过2A/3A/4A实际验证的测量器副本、在VS环境重跑，正式目录以*-cold/*-stress为准。最初生成器文件在相邻perf/中是本批新增，不修改旧50×记录。

## 观测方法与误差

墙钟仅CLI build进程启动至结束，包含工具发现、优化、材料身份库存扫描、链接/发布，后续gzip/运行/清理不计。plain额外--emit-llvm用于IR，有IO混杂；不等同纯pass耗时。每格独立缓存但不固定CPU温度/频率或排除后台任务，不把本次与4A墙钟差别直接归因产品变化。

RSS请求20ms采样，实际max/mean间隔逐行记录。Windows psutil工作集，Linux/proc resident pages，记录同一时间树sum与各PID峰值；opt含插件，不能拆plugin RSS。共享页重复计入树sum，不能将sum和产品单编译器1GiB混同；短命clang/linker可能漏采，缺失不填0。采样峰值低于瞬时真实峰值，产品隔离限制仍执行。不采运行RSS，运行时间为单次无预热，非吞吐验收。

内部IR观察会竞争写入/删除且产生IO；成功canonical obfuscated+隔离main重建final SHA必须匹配正式内嵌identity才称完整最终IR；拒绝无法匹配者仅last observed。IR字节为未压缩内容，不混gzip/反汇编大小。objects/EXE保留大小/摘要；用户入口机器码的强对照引用4A新策略已捕获对象，当前cold逐次backend.o快照可供复核，不能以整个EXE身份不同冒充效果。

## macOS及批准pending

已有[macOS run49457157655](../macos-128-49457157655/README.md)在三种O0三pass上真实成功；这是HEAD已经提交的历史真机语义/缓存证据，本批不dispatch、不改写artifact。macOS五次冷构建、RSS、深CFG仍未执行。[macos-design.md](macos-design.md)给出time-l及Darwin采样、30–50次、证据格式与job预算设计，不将Linux/proc方法当成macOS可用。

有限Windows/WSL语料通过不代表所有对抗/深CFG安全；批准pending只能按本批证据范围更新，独立复审与发布签收仍pending。>128×/>64MiB真实CLI如未构造成功须明示缺口，并引用4A长度边界单测，不能捏造超界结果。

## 最终结果

[audit.json](audit.json)通过，Windows/WSL各10格×5次=50次独立冷缓存构建全部成功，语义差分零。三组三pass中位wall（条件/单元素/算术）Windows44.65/44.78/44.93秒，WSL32.18/32.38/32.33秒；全部cold最大wall46.34/35.35秒，单PID采样峰值165.66/307.02MiB。成功IR最大仍约2.91MB、增长最大约99.47×，低于128×/64MiB；所有正式身份均为新128×策略。各格min/max/stdev与对象/EXE摘要见*-cold/aggregate.json，未将观测峰值当瞬时硬上界。

压力每平台7源共14次CLI：plain7成功；三pass2成功（wide4、deep8）、4个OBF-008（wide16/64、deep24、nested-loops）、1个OBF-007真实增长超界。Linux condition-empty作为单独linux-over目录执行，因为串行调度进程加载的列表未含后加样本，不能合并覆盖旧linux-stress摘要。有限语料没有产生>64MiB，未声称已覆盖该真实边界。

真实超128×：condition-empty在Windows输入498字节、canonical final88490字节=177.69×；WSL输入502字节、final88492字节=176.28×。两者真实CLI OBF-007/ir-growth-or-size，旧EXE保持、无新IR/成功缓存；报告SUB/BCF/FLA=1/3/1且未budget_limited。输入/输出IR gzip、逐函数报告和RSS日志均保留；拒绝结果没有EXE/运行结果可填。此项补齐真实增长拒绝，不替代64MiB硬上限单测。

[approval-pending-update.json](approval-pending-update.json)增量记录：本地五次冷构建、有限压力与真实增长拒绝已取证；全面对抗/deep-CFG、>64MiB真实拒绝、macOS五次性能/RSS、独立复审/最终签收仍pending。原批准文件SHA未变；旧3A50×数据未覆盖。macOS设计见macos-design.md，本批无workflow变化/dispatch。TLS/取消/drain等23C-2B仍未执行。
