# 23B-REVIEW 独立复审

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
