# 23C 混淆硬化执行计划

状态：23C-0计划与前置实现，非23C完整验收。23B最终独立结论为restricted_handoff_to_23c，full_23b_acceptance=false、release_authorized=false；R1/R6/R9/R10 closed，R2/R3/R7/R8 partially_closed，R4/R5 remains。依据[最终复审](assets/23b/entry-20261213/review/review.json)、[冻结](23b-ollvm-freeze.md)、[总规划](23-ollvm-obfuscation-plan.md)。macOS历史run49233884665/代码9dfe8a67仅是前修订有限证据，不覆盖本批。

## 批次与交付

| 批次 | 实施范围 | 必需证据/退出条件 |
| --- | --- | --- |
| 23C-0 本批 | R7受限SDK TAPI准入、R8重复读取/文本放大前置修复 | 单测、Windows实际quick17行、RSS原始测量及限制；WSL可用则实跑，macOS新dispatch。独立复审另行签署 |
| 23C-1 建议下一批 | R4全物料cache和接纳身份后的产品故障 | 三平台逐物料变化/恢复、实际CLI缓存hit/miss、实际故障插件，不用独立opt替代 |
| 23C-2 | 全语义/有效性矩阵、教程三pass实际生效 | 三平台逐格实际运行、SUB适用性调查、生命周期/宿主负例观测 |
| 23C-3 | 五次冷构建、资源/性能和事务恢复 | 原始采样、统计、超标拒绝及书面阈值审批；独立复审 |
| 23D/23E 后续 | 文档教程交付、来源签名、最终签收 | 单列范围，不在本批完成，不升级registry/verified，不发布 |

每批证据置assets/23c/entry-20261214/下，记录schema_version、batch、head/dirty diff摘要、平台/arch/OS/SDK、工具/插件/源码/补丁/Runtime/manifest摘要、run/job/attempt、argv（脱敏）、exit/code/stage、stdout/stderr文件摘要、产物及内嵌身份、缓存事件、old_exe_before/after、raw_log引用、结论与未执行原因。success/rejected/failed/not_run分开，拒绝不可写成成功混淆。保留失败原文，不覆盖旧证据；release_authorized=false默认保持。

## R7 限定来源及结构校验

本批.tbd只接受canonical实际文件在manifest显式link_directories根内；显式绝对输入也不能绕过，symlink逃逸拒绝。只支持UTF8/无NUL/精确schema行、数字tbd-version、targets数组含宿主架构、绝对/usr/lib或/System/Library下.dylib install-name；按列0精确schema标记切分TAPI v4多文档，逐文档恰一个必需顶层字段，嵌套键忽略；首文档必须匹配宿主，后续targets仍非空且token合法；按本批保守要求，后续缺宿主也先拒绝并回报，不默认接纳。任一文档重复/缺字段或格式非法均失败关闭。支持TAPI v4多文档结构子集，不是完整TAPI/YAML解析，不解释exports/reexports语义。

install-name系统dylib字节未哈希，仍依赖OS和受信本地假设，不称动态依赖完整闭包。任意TBD接纳需另立设计。完整YAML/TAPI解析的候选是受审版本的YAML库加版本化schema及targets/exports/reexports语义，成本包括依赖来源/复杂标签/多文档/alias资源上限、版本兼容与与ld64解释一致性；本批不引入依赖也不扩大支持。

## R8 身份资源

原生格式验证使用同一次有界读取的字节，不再reject_native路径二次fs::read；库存继续64KiB流式哈希。文本脚本和TBD读取硬上限1MiB；GNU词法直接扫描借用原文，不再clean/spaced/tokens三份放大。先提取引用与摘要，释放父字节，再递归绑定。保持4096节点/512MiB累计、32层递归与库存20000条/16层/2GiB上界，候选IR/编译资源限额不变。

Windows测量独立测试进程峰值WorkingSet/PeakWorkingSet，构造接近上限文本和递归链；同时记录fixture规模/读取计量/墙钟/采样间隔。真实CLI记录核心峰值，注意父CLI与子工具分别统计，进程树总和不冒称单进程峰值。WSL后续/usr/bin/time -v，macOS/usr/bin/time -l与CI日志。统计并非所有输入/瞬时内存的证明；单原生文件仍有累计字节上界内缓冲，后续完整流式归档验证单列。deadline是条目/读取块之间协作检查，不能中断阻塞open/read/canonicalize/syscall，需后续隔离worker设计解决硬墙钟。

## R4 全物料缓存与产品故障

23C-1E真实RTTI/EH/stdlib ABI隔离构建、接纳manifest核心与实际CLI结果见[配置载入回执](assets/23c/entry-20261215/rtti-eh/README.md)；编译失败、摘要预检拒绝和实际加载拒绝分别统计，macOS1B仅设计。

每平台从受控候选副本生成受审批的新manifest，逐项更改并恢复opt/clang/llc/linker、插件、SDK库、CRT/startup对象、Runtime/HTTP归档、xollvm源码/补丁身份；每行有效新身份必须先真实构建成功，再证明miss、重复hit、恢复旧身份hit和实际EXE/身份一致。纯digest拒绝不替代成功miss，无法构造有效物料则not_run。

接纳匹配ABI/摘要后的真实故障插件分别注入注册缺失、pass崩溃、非法IR；缺插件/错ABI/架构/CRT/RTTI/EH按可真实构造类别记录预检或加载阶段，不能模拟成实际工具故障。断言未调用后端或未发布、旧EXE不变、无成功缓存/回执。Windows入口actual CLI+COFF/map，Linux actual CLI+固定lld trace，macOS product-arm64手动workflow；各保存cache-materials.json、product-faults.json、tool-call-log、旧新摘要与插件重建来源。

并发同输出/缓存、kill编译/链接/发布前后、输出锁定/目录不可写、staging残留恢复逐平台记录transactions.json；断电只能隔离VM/可回滚磁盘故障演练，未演练不能用kill冒充。禁止生产机断电测试。EXE仍唯一原子发布物，R1辅助IR继续前置拒绝，多文件事务不在本批。

## 语义/有效性矩阵

23C-2B-2受控HTTP/TLS路径调查、公开CLI crypto能力阻塞与取消/close/drain本地实际差分见[网络语义回执](assets/23c/entry-20261215/tls-cancel/README.md)，内部资源计数测试与混淆可观察结果分开，not_run不升级为通过。

23C-2A 本地 Windows/WSL 完整矩阵、SUB/三 pass 调查与未覆盖范围见[语义回执](assets/23c/entry-20261214/semantics/README.md)。执行 complete 与成功覆盖分别统计，不把预算/零生效拒绝算成成功。

23C-2B-1 macOS新语料实际CLI入口与预期拒绝合同见[macOS语义入口](assets/23c/entry-20261215/macos-semantics/README.md)，本机仅合同检查，待中枢push后dispatch，不声明macOS通过。

三平台O0..O3 × 空集合/FLA/BCF/SUB/三pass，共60个平台配置，再乘语料。每格保存plain/obf stdout/stderr原字节、exit、结构化错误码/优先级、逐函数eligible/changed/skipped。语料覆盖算术/控制流、能力负例与零宿主副作用、取消/超时/close竞争/drain/资源归零、受控HTTP/TLS成功与证书/验证失败；复用冻结B8断言，不改Runtime。

至少一例原生教程三pass全部实际生效且逐字输出与exit相同。SUB必须构造实际可替换算术，保留pre/post IR与计数/机器码；macOS历史SUB零生效先对比优化前后IR及pass限制，区分样本结构与实现限制，禁止降低覆盖要求或改统计冒充生效。脚本/HTTP/TLS测试服务仅本机受控，无公网依赖。

## 性能与阈值审批

23C-3C macOS五次冷构建与time/RSS入口见[macOS性能探针](assets/23c/entry-20261215/macos-perf/README.md)，本地仅self-check与合同检查，需中枢push后dispatch取得真机数据。

23C-3B批准128×后的五次冷构建、有限深CFG/对抗语料与真实超128×拒绝见[128×复验回执](assets/23c/entry-20261215/perf-128-revalidation/README.md)；原批准字节保留，pending增量另列，不授权发布。

23C-3A 本地三 pass 搜索、每格五次独立冷构建和未批准阈值草案见[性能回执](assets/23c/entry-20261215/perf/README.md)。数据仅为代表配置，正式阈值须星崽书面批准，探针/草案不改变任何产品限额。

固定机器/电源/CPU/内存/工具/语料/负载；每格五次清空构建缓存的独立冷编译，运行预热与五次运行另计。记录IR前后字节及增长、对象/EXE体积、墙钟、核心/子工具峰值RSS、运行吞吐/延迟/内存和离散值（原始五行+中位数/极值）。不得五次运行代替五次编译。

2026-12-15星崽书面批准固定候选IR增长≤128×；历史50×策略留在旧回执中。IR≤64MiB、构建≤300s、单编译器RSS≤1GiB不变，超限仍OBF-007。批准具名/日期/范围/无例外及原提案SHA见assets/23c/entry-20261215/perf/threshold-approval.json；未完成macOS/对抗语料/独立复审仍阻止发布与最终签收。峰值测量与扫描预算不是发布授权。

## 23D/23E 与发布边界

23D补CLI/UseDocs/教程逐平台真机记录、默认关闭/可复现/性能限制；不提前改verified。23E需最终282文件来源审计、236来源不可证残余、许可与风险接受范围复核、签名主体/信任根/分发摘要、独立技术及供应链具名签收，R2/R3及开放high不得用受信本地假设推广至远程/多租户。不合并main、不发布、不将23B受限交接升级完整签收。

23C-1A开始：有效新身份方法与macOS 1B入口见[隔离材料设计](assets/23c/entry-20261214/r4/design.md)。所有成功缓存/接纳故障证据必须实际CLI，核心SHA变化的miss混杂与not_run单列，不据此提前关闭R4或签收发布。23C-0真机run49257872822/ffeaa0df为历史入口，非本批候选验证。

23C-4A（2026-12-15）书面增量：星崽“接受128膨胀”，固定候选本地受信编译测试的 IR 增长现为128×；50×为历史临时候选。64MiB/300s/单编译器RSS1GiB不变，无pass/O自动例外。批准见 docs/DevDocs/assets/23c/entry-20261215/perf/threshold-approval.json（仓库相对路径）；原提案SHA与历史数据不改，macOS/对抗语料/独立复审pending仍阻止发布与最终签收。

批准实现、Windows/WSL三pass真实运行与回归结果见[23C-4A回执](assets/23c/entry-20261215/threshold-128/README.md)。
