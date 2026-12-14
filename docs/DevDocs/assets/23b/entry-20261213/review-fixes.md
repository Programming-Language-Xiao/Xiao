# 23B 独立复审 R1–R4 修复与受限状态

## R3 本地受信假设书面接受（后续增量）

星崽作为发布责任人通过本会话书面接受 [R3 风险记录](review/r3-acceptance.json)：仅限工具、输入及构建机由本地受信主体控制的23B构建，校验至执行间路径TOCTOU不在本批威胁模型；**不适用于远程、多租户或不可信构建**。残余high，release_authorized=false；原review.json及其restricted_handoff结论不改，等待独立会话复核。

据此移除CLI混淆入口的无条件拒绝，恢复原有工具发现→核心构建请求路径。受保护路径检查仍逐项执行；已存在路径的“可写/平台不可变证明尚缺”仅作为尽力防御结果记录到工具身份，在该受信假设下允许继续。路径不存在、读取/父目录核验异常、setuid身份不一致及其他错误仍失败关闭。固定工具/插件摘要及执行前后双哈希不删；内容变化立即拒绝，不宣称能检测替换后恢复攻击。身份增加 `23b-trusted-local-r3-accepted-v1` 域标识，避免把旧信任策略的缓存解释为同一身份。

R1仍禁止混淆辅助IR；R2的唯一实际库解析、SDK/CRT文件内容绑定及显式链接输入规则不放宽。因此“恢复CLI入口”不保证旧实验工具包在R2下全部成功：空/不完整链接目录、隐式系统库、未绑定rustc库探针仍明确拒绝，新的完整成功构建/全物料矩阵尚未验收。下文无条件关闭及Windows/macOS证明不足即拒绝的文字保留为接受前历史状态，以本增量为当前R3政策。

接受后验证见 [r3-acceptance-validation.json](r3-acceptance-validation.json)：CLI/协议61通过、339断言、类型检查通过；相关Rust codegen15及driver4通过，新增“接受证明限制但拒绝缺路径”“实际文件变化在执行前拒绝”两项在Windows/WSL均通过；fmt、clippy -D warnings、公共API coverage100%、docs/usedocs/layout/diff通过。只验证恢复入口及边界，不冒称R2完整成功构建或全故障矩阵通过。

依据 [独立复审](review/review.json) 的 `restricted_handoff_to_23c`；本次不改冻结 ABI/能力/Runtime/registry/根 README，不 commit/push。原来源风险 236/282、独立来源签收0/282仍保留，不以代码修复代替来源或发布签收。

## R1：拒绝辅助 IR

混淆构建只发布一个原生 EXE；显式请求 `--emit-llvm`/协议 llvm_ir_output 在 CLI parser、核心准备阶段和后端直接 API 三处均以 OBF-009 拒绝。拒绝发生在发现/启动工具与发布前；删除发布后忽略辅助 IR 写入错误的分支。旧 EXE、已有目录/只读 IR 文件保持原字节，不生成成功回执或缓存。目录、只读文件、父路径不存在均有拒绝回归；实际核心协议验证见 [review-fixes-validation.json](review-fixes-validation.json)。旧探针脚本带 emit-llvm 的成功记录仅代表此前版本；当前再跑会按新政策拒绝，多文件事务留23C。

## R2：链接输入按内容绑定

`-l` 仅能在清单明确列出的搜索目录解析；所有可能格式匹配的 canonical 路径必须恰有一个，否则 OBF-003。实际解析文件摘要纳入原有有序身份，并把最终 native-static-libs 参数改成这些绝对文件路径；不是先哈希名字再让链接器重新按名搜索。显式 Runtime/HTTP归档、直接对象输入同样必须绝对路径、内容可读并受保护。

额外绑定搜索目录逐文件名字/摘要，包含 SDK/CRT 默认库库存；无法枚举、嵌套目录或缺少显式搜索目录直接拒绝。链接脚本、thin archive、文本SDK stub及未知文件格式可能引用未绑定文件，拒绝。混淆后端加 `-nostdlib`，COFF另加 `/NODEFAULTLIB`，取消混淆分支硬编码补入 bcrypt/advapi/resolv 等按名输入，启动/默认库必须显式提供并绑定，缺少就链接失败，不能静默发现隐藏 SDK/CRT。普通构建行为不变。

发布前重新计算 Runtime/原生库/搜索目录身份并比较；缓存命中仍经过相同准入和内容复核。请求 Runtime 但缺 native-static-libs 时，混淆分支拒绝现有未绑定 rustc 探针，不能在工具准入之前执行可替换 rustc。当前 Unix 探针清单未提供完整可接纳的显式目录/启动输入，Windows也未有受保护安装证明，因此不声明 R2 成功构建/全物料矩阵已完成。

## R3：受保护路径证明与执行前后复核

没有把“前后相同哈希”当作独立解决替换恢复攻击。Linux额外要求文件及每级原始/解析后父路径均root所有、无组/其他写位，当前调用身份 `access(W_OK)` 不可写；setuid入口拒绝。用户能写/chmod的工具包、root运行实验构建、可写祖先或无法证明的路径直接 OBF-003。Windows/macOS ACL及重解析点的不可变性准入尚无独立验证，明确 `immutable-package-proof-unavailable` 拒绝，不凭 readonly 文件位或POSIX mode冒充这两平台的完整ACL保护。

只有通过上述保护证明后才在每次 opt 调用前后重查全部固定工具/插件/依赖摘要；机器后端调用也验证受保护路径与执行前后摘要。CLI现有发现会先执行 --version/试链接，尚未接入同等证明，因此混淆请求在发现前明确 OBF-003 停止；测试断言核心不启动、旧EXE不变。默认关闭的普通CLI构建不受此限制。

残余风险：Linux证明依赖OS权限模型和受信root管理员，不抵御内核、root、可改变挂载或授权ACL的特权攻击者；工具包交付仍需签名、完整动态加载闭包和独立审阅。跨平台受保护工具包/ACL/文件快照执行路线未验收；当前Windows/macOS及可写WSL实验安装均被拒绝。本修复选择**无法保证就失败关闭**，没有为保留历史成功率绕过保护。

## R4：证据不外推

历史macOS run49156803838及三平台成功/拒绝矩阵保留原字节，属于先前HEAD有限技术证据，不能代表此次更严格准入后成功复测。新增库名解析/内容变化/多义、不可写/目录辅助输出、可变包拒绝是边界测试；真实核心协议拒绝是拒绝证据，均不冒充配套插件内故障的完整端到端矩阵。全物料成功miss/hit、受保护交付后的真实ABI/架构/CRT/RTTI/EH/注册/崩溃/非法IR、并发/中断/断电、HTTP/TLS/取消资源及23C性能仍未完成。

结论保持受限交接、full_23b_acceptance=false、release_ready=false。R1确定缺陷已改为预检拒绝；R2/R3以新增内容绑定和明确拒绝无法证明的环境收紧，不宣称所有平台已恢复可用的混淆成功路径。

验证：Windows相关Rust codegen 15通过、2个子进程工作负载fixture ignored（父测试真实启动）；driver 4通过；WSL同codegen 15通过、2个fixture ignored。Windows相关all-targets clippy、WSL相关lib clippy均以-D warnings通过，fmt通过；CLI/协议61通过、338断言，TypeScript类型检查通过；coverage公共API6717/6717（100%），docs/usedocs/layout/diff通过。实际CLI目录/只读辅助输出请求均usage非零OBF-009，旧EXE不变；无受保护发现请求基础设施非零OBF-003；实际core协议同类请求亦拒绝，见验证JSON。没有以边界测试冒充新的成功混淆、完整动态加载攻击或全缓存矩阵。
