# 23B 只观测补丁差异审阅材料

本页是实现者自查及独立会话复核入口，**不是独立签收**。2026-12-14 星崽明确授权固定源码的只观测补丁；原风险接受记录不改写、不扩大为来源证明。

物料：[补丁](xollvm-observation.patch)、[282 文件应用后清单](source-files.json)、[补丁顺序与内容树身份](source-identity.json)、[可复现生成器](prepare-observer.py)。清单包含固定 commit 的全部 282 个路径，基线 tree 与应用后 SHA256 内容树分别记录；不把应用后的源码冒充干净原树。CMake 补丁先应用，统计补丁后应用。

[物化审计](materialization-audit.json)另记 Windows `git archive` 的 CRLF 行尾物化：262 个未改逻辑文件原始工作文件摘要与 blob 不同，但去 CRLF 后逐项等于已归档 Git blob SHA256；非预期内容变化为零。统计补丁修改 6 文件，CMake 单独修改，未把 CRLF 差异伪装成上游变化或观测代码。生成器显式固定 core.autocrlf=true，重现实际被两平台编译的同一物化树；源码基线始终是原 commit/tree/282 blob 清单，来源缺口不变。

## 观测定义

- SUB：进入替换过程时用原有 `collectFromBlock` 收集候选计 eligible_sites；只有原指令已无 uses 并在既有 `eraseFromParent` 后才计一次完成替换。噪声 alloca、marker 或原始 Changed 位不计实际替换。
- BCF：沿原有 canObfuscateBlock 与 split 点条件计非 entry 候选；只有 `addBogusFlow` 完成构造、到达原 `NumAddedBasicBlocks` 增量处才计一次实际站点。原调用者即使无效站点也设置 modified 的行为不更改。
- FLA：原 eligibility 检查通过计 eligible；只有原 flattenFunction 返回成功并到达原 Flattened 增量处才计一次函数变换。跳过原因单独观测，不更改原 skip 通道。
- 原有预算节流、break/return 处只置观测标志；产品读报告后决定失败关闭，不改变插件预算算法或异常语义。
- 观测采用线程局部状态，pass 调用前清空，返回后按函数/pass 保存；不向 IR 加观测 metadata，不调用 RNG、不分配稳定 ID，不改变 PreservedAnalyses。保留原 `changed`，新增 `actual_changed`，产品不混淆二者。

## 自查与有限技术证据

补丁涉及三个 pass、报告结构/JSON 和既有函数管线的报告接线，没有改 pass 注册、排序、变换条件或操作。新增候选遍历是只读计算；独立审阅仍应检查其函数是否无隐藏副作用及边界计数是否完整。

Windows 首次 GNU 链接失败：inline thread_local 在该 GNU 工具链产生重复 TLS 初始化符号；改为头文件 extern、ObfReport.cpp 单一定义。旧失败不算成功证据。最终 Windows GNU 与 Linux 固定 SDK 插件均以 -j 2 重建。冻结 Windows 路线是 GNU opt/GNU DLL 与 MSVC clang 后端隔离；**未构建 MSVC 动态插件**，官方 MSVC SDK 禁用插件，不能把此项写成通过。

[Windows 28 格新旧插件对照](windows-observer-equivalence.json)与[Linux 28 格对照](linux-observer-equivalence.json)逐字节比较同输入、同 seed 的最终 IR，所有七非空集合×O0–O3 相同。只证明该控制流样本未受观测改变，不能代替通用语义证明或独立审阅。报告计数、eligible、跳过/预算原因随每格保留。

macOS ARM64 未执行、未重建统计插件，旧 macOS 清单不是本补丁身份；不得借历史 FIX2 探针宣称三平台通过。现有手动 workflow 没有 dispatch（本批不 commit/push），macOS 产品分支对未验证资源监控继续失败关闭。

## 来源与独立复核

原固定集合 282 文件中 236 来源不可证、逐文件来源独立签收 0/282 的事实保留。统计增量不消除这些缺口，引用[原来源风险接受](../../23a-ollvm/entry-20261213-fix2/source-risk-acceptance.json)。本批只新增明确的观察代码及修改记录，没有更新上游来源、替换 GPL 候选或取得分发许可证明。

独立会话应复核：补丁只有观测副作用；SUB/BCF 成功点和 FLA 函数计数定义；各 return/rollback/预算截断是否完整；函数/pass 不漏报、不重复；对照 IR 字节与 282 摘要可复核；资源限制的 Windows Job 与 Linux 进程组收割边界。复核者、结论、日期与差异要求留空待具名签收，不由实现者代签。
