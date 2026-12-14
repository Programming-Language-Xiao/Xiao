# 23C-1A 有效新身份设计

先写构造方法再执行。真实TypeScript CLI，不用协议探针。git archive隔离快照及物料副本，缓存/临时/输出隔离，不修改用户固定工具或产品源码，失败留现场。

| 材料 | 有效变化与成本 | 断言/边界 |
| --- | --- | --- |
| Runtime | 复制归档，llvm-ar加入本机未引用对象 | 不改源码/ABI，成功miss/hit/恢复原归档原核心hit |
| HTTP | 配套归档同法，实际绑定HTTP组件的语料 | 未使用归档变化不算miss，无有效语料not_run |
| 额外链接输入 | 本机对象加入隔离manifest.link_inputs，重建核心 | 身份含实际内容，成功运行/miss/hit/恢复hit |
| SDK/CRT | 实际使用.lib/.a副本增加未用成员，替换显式输入并重建 | 按名搜索变化还需克隆根，不能代表全SDK闭包 |
| 插件 | 固定插件副本追加非加载overlay，清单/核心重建 | 真加载/变换/运行成功才计，不称普遍IR等价 |
| opt/clang/llc/linker | 工具/依赖副本，逐工具overlay，清单/核心重建 | --version相同且CLI成功，不可行not_run；macOS重签名另计 |
| xollvm源码/补丁 | JSON不足以通过固定source/patch/tree常量 | 本批not_run，需要来源候选/常量审批及重建，禁止绕过 |

接纳身份故障：既有fault-plugin.cpp派生，定义产品obf-*参数与obfuscation pass，三变体缺注册/abort/非法IR，匹配插件SHA编入隔离核心；实际CLI失败保旧、无新IR/缓存。独立opt不替代。错架构用真实二进制交真实加载器；未构造ABI/CRT/RTTI/EH类别not_run。

事务：同输出并发、锁定EXE/目录、staging残留恢复；精确kill需可验证阶段，不用随机延时冒充发布前后；断电仅隔离VM，本批not_run。每行记录材料/manifest/core/EXE/身份SHA、argv/原始JSON/输出exit、缓存/旧EXE/IR/staging。success/rejected/failed/not_run分开。

core_sha改变混杂miss因果，不声称仅材料导致；读回身份确认物料绑定，恢复用保留原核心字节，不假定重编译同SHA。未完成全序列明确not_run。

macOS 23C-1B：复用product-arm64 prepared SDK/插件，每候选隔离快照重建。TBD副本exports加未使用符号，逐文档合法且固定ld64实跑。MachO overlay先查签名，批准主体重签并记录摘要/信任，不自动ad-hoc冒充发布签名。故障/错误架构/事务逐JSON，always artifact日志/缓存/身份。仅workflow_dispatch/contents:read/macOS-15/jobs=2，本批不真机，不改maintenance/workspace-gates。

不commit/push、不发布；R3仅受信本地不推广，R4不由有限证据自签closed。
