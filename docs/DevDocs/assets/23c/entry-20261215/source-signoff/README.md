# 23C-SRC 来源签收请求（未签署）

> 2026-12-16 增量：星崽通过本会话选择 **scope A**，已将固定 23B/23C 隔离候选的残余来源风险接受扩展至 23C；记录见 [decisions/scope-A-20261216.json](decisions/scope-A-20261216.json)。原请求 JSON 保持未签署草案，scope B/C 仍未授权；独立审阅者仍待另行具名。

本材料基于 `codex/23a-ollvm-probe` / `153542d23a19d598a6200fd19edf502f85e4c62b`，只核对现存证据并准备签收请求。没有签名、批准或发布授权；不修改历史接受记录。目录沿用指定 entry-20261215，不能将目录日期当签署日期。

## 核对结果与限制

固定 xollvm commit `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1`、tree `c18e4bc9fc2b770f7957dbbedddb15b32c7910ed`。23A 的 source/files.json、audit-llvm23/files.json、extended/files.json 均为 282 个唯一路径，路径/SHA256 映射一致。逐项复算 extended 内容对应 46、缺对应 236，provenance_signed_off 为 0/282，self_authorship_proven 为 0。独立原始作者/授权闭合仍为 0（summary/REPORT 口径）。extended 的 external_origin_proven 有 1 项 LICENSE=true，表示许可文本内容来源，不可误算为 1 项作者授权签收。初轮 REPORT 的 1/281 是 LLVM23 单基线口径，已标注扩展结果，不能与 46/236 混用。

[verification.json](verification.json) 保存实际字节 SHA256、逐项旧 receipt 对比、分支路径和依赖差异；[请求 JSON](source-signoff-request.json) 引用全部 23A FIX2 现存文件摘要及观测补丁摘要。341 项旧 receipt 中，190 项原始字节匹配，150 项仅工作区 CRLF/LF 差异（另核对 HEAD blob），1 项 FIX2 README 内容不匹配。该 README 后由 `4a814749` 增加风险披露，而 receipt 最后更新于 `334aed17`，是旧清单未同步后续披露；保留旧证据，不重写以制造通过。使用前须由审阅者确认该漂移并签收新的精确摘要。本批记录工作区原始摘要，不把换行规范化摘要冒充原始字节。

现存材料未包含完整 xollvm 固定树、LLVM14/17/23 原始源包，本批没有重下载或重放全源文件比对；清单行中源码 SHA 是历史记录，不能称重新证明源码。D:/Temp 的顶层 llvm 名称候选为空，不代表穷尽本机所有缓存。历史报告未验证 GPG/attestation，同作者 fork 正命中也不证明复制方向或授权。

## 许可、NOTICE、补丁与披露

23A source/licenses/LICENSE 有 Apache-2.0 原文、LLVM exception 与 legacy NCSA 文本；固定 282 清单中许可证/NOTICE/COPYING 文件仅 LICENSE，未发现独立 NOTICE。缺 NOTICE 文件不证明没有上游通知义务；逐文件授权、版权与通知保留仍须补证，不能推定全树继承 LLVM 许可。根仓库 LICENSE 不能覆盖该缺口，鸣谢也不能替代许可通知。GPL/未知许可候选仍拒绝。

xollvm-cmake.patch 与 source/actual-working.patch 原始字节相同，仅拆分 LLVM_DEFINITIONS；归档 macOS source/applied.patch 另有独立摘要，不混作上游权属证明。23C 五份 xollvm-observation.patch 原始 SHA 均为 `c7dc02f1089d23122abb1cbc1a9b28973b031b612bbb5f3953f54cd8512a62ef`，LF 摘要均为 `59848628553611302b3f3517b2670538698e99ebe2517389e9d236c1f8e5e329`；它们记录固定候选的观测改动，仍需进入最终交付身份，不修复来源缺口。

根 README 第45/47行已披露 236/282、仅23B风险接受、鸣谢与 Issues 联系，并明确非授权链证明。FIX2 README/licenses.md/gate-recommendation 保留历史“实现前硬阻断”措辞；后续 source-risk-acceptance.json 仅例外接受固定23B隔离候选，不覆盖 main/公开发布，不能据旧措辞否定后续限域接受，也不能据限域接受宣称旧门槛全部关闭。根 README 的“实现仍待另行授权”为历史披露，本批不更新产品进展。未发现当前披露将236文件声称为自有或可发布；发行包许可证/NOTICE 随附与依赖闭包尚不能确认完整。

## 23C 与25路径检查

[23C 路径](23c-paths.txt) 比较首个23C提交 `7b8c38e7` 的父提交至当前 HEAD；[依赖/许可差异](23c-dependency-license.diff) 显示无 Cargo/package 依赖或 LICENSE/NOTICE 变化，新增归档的观测 patch 属固定候选改动。23A 审计目录与原接受记录无23C修改；没有证据显示新增 xollvm 上游来源。检查范围为本地 Git 可见差异与现存清单，不等于穷举新增自有代码的互联网来源。

[25 路径](25-paths.txt) 与[依赖差异](25-dependency-license.diff) 比较 `b485d1d1^1..b485d1d1`；本地 main/origin/main 均指向该25合并提交。仅新增内部 path 依赖 xiao-syntax，未新增外部包、xollvm 依赖或许可证/NOTICE 文件变更。25合并不构成23候选合并或来源签收；没有为本批更新远端引用。

独立复审 review.json 的结论为 restricted_23c_continuation_23d_documentation_only，R5 high/remains，来源签收0/282，发布仍阻断。没有发现新的上游来源问题；发现旧 receipt 的一项内容漂移与换行差异，以及 external_origin_proven 统计口径容易误读，均如实保留。

## 可请求的范围与本人职责

| scope | 可请求声明 | 尚缺前置条件 |
|---|---|---|
| A | 继续固定23B/23C隔离开发测试，仅确认身份/过程与接受残余风险 | 星崽亲自明确23C范围；独立审阅固定身份/差异/失败关闭边界；不自动沿用23B接受扩权 |
| B | main候选合并或明确边界的实验功能分发，需分别选择 | 具名独立来源/许可审阅、最终文件补证与通知/依赖方案；合并默认关闭与回退；实验分发另须签名和交付许可闭包 |
| C | 特定版本/平台/摘要公开发布 | 全部发布门槛与23E最终签收；未决授权须补证或移除替换，否则拒绝该实现 |

三个 scope 都只是待本人采用的声明模板，不是当前可执行授权。signed_by_release_owner、independent_reviewer、signed_at 均为 null，release_authorized=false。星崽须亲自填写决定、边界、实际日期和精确摘要；独立供应链/许可审阅者须亲自具名给出范围、结论与日期。维护者/贡献者提供具名逐文件权属证据，Agent不能替任何人声明原创、代签、填虚署日期或将风险接受写成许可授予。

确认后可另建 `decisions/<scope>-<实际记录标识>.json`，分别保存责任人决定和独立审阅原件，引用本请求及最终摘要。此路径只是说明，本批不创建签署记录，不改 source-risk-acceptance.json。

## 发布前门槛清单

1. 具名独立供应链/许可审阅：真实姓名、审阅范围、固定身份、逐文件结论、实际日期和证据引用；不可由既有风险接受替代。
2. 最终逐文件来源复核/补证：全部282文件，包括46内容对应项；236缺对应项须补证或移除替换。GPL/未知许可拒绝，不接受仅凭根LICENSE或同账号归属。
3. 许可证与NOTICE随附：保留原版权/署名、许可证、LLVM例外及适用旧NCSA/其他通知；验证源码、工具包与二进制各自分发内容。
4. 工具和动态库依赖闭包：opt、插件、LLVM、SDK、CRT、Runtime及传递动态库的版本/来源/摘要/许可；系统受信本地假设不能外推远程、多租户或可再分发许可。
5. 工具包签名与信任根/吊销：签名主体、验签策略、失败关闭、密钥轮换/吊销、撤回/回滚流程和演练证据，不能用普通SHA充当签名认证。
6. CVE/供应链公告响应：指定监控与响应责任人、时限、停发撤回、重新审计和通知渠道；任何源码/补丁/工具身份变化触发复审。
7. 与23E及发布签收对齐：独立技术、安全、来源和发布责任人逐项签收；TLS能力与其他开放high另批核验。候选main合并审批与公开发布审批分别记录；实验分发不能免除许可义务。

## 向维护者/贡献者请求的材料

请经 [Xiao Issues](https://github.com/Programming-Language-Xiao/Xiao/issues) 提交逐文件路径及当前SHA、原项目URL/固定commit/tag/路径、原作者与版权归属、贡献/再授权证明、原许可证/NOTICE、导入及改写patch、保留通知位置。自有实现请具名声明具体文件及授权范围；图片、生成代码、测试/文档和未编译实现也须覆盖。提供可核对原件与提交记录，说明后加根LICENSE如何获得覆盖更早导入的授权。联系渠道仅供请求，本批未对外发送消息，也不承诺贡献者已经同意。
