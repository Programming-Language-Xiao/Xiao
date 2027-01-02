# 25. 标与函数监视变量 `@fhook.moni()` 冻结计划

25-3：已准备 macOS 独立旧提交基线捕获与仅手动 workflow，尚未 dispatch/实测，不改变独立复审 `restricted` 结论。平台选择及本地合同证据见 [25-3 回执](assets/25-label-fhook/entry-20261216/README.md#25-3-macos-专项验证入口)。macOS 不得复用 Linux 基线。

状态：**25-0 已裁定；25-1A 前端、25-1B-1 VM/归档、25-1B-2 LLVM 原生已实施并有 Windows 与 WSL/Linux 本地验证；25-2 用户文档和最终本地回归已完成，UseDocs 专项页保持 draft，macOS 待 CI**。实施记录与证据以本计划后续批次条目及各 entry 回执为准；不修改 24 冻结，不 commit/push。23（OLLVM）属于另一条工作，不在本批范围。

## 本批范围与源码核对

本计划基于仓库当前 24 批实现核对：`xiao-syntax/src/lexer.rs` 在正常行首注释分支识别指令，允许指令词两侧空格/Tab，结构化保存原始 span 与 Tab 展开宽度；`type_directives.rs` 在 parse 成功后遍历 AST 语句/声明，按物理下一行及同逻辑缩进绑定；`Program` 暂存指令；`xiao-types/src/checker/directives.rs` 在类型检查结束后按诊断内部分类过滤，未命中或无目标使用 `X24-TYPE-DIRECTIVE-001`（message id `x24.type.unused_directive`）。`# @nochak` 是首个非空行文件级项，绑定 Program 范围。表方法也是 `Statement::Function`，表成员可见性诊断为 `X05-TYPE-003` / `x05.type.private_table_member`。24 细则继续以 [24 计划](24-type-ignore-plan.md) 和其冻结记录为准；本批只增加允许标签成串相邻并共同绑定函数的规则，不重写 24 语义。

当前 `Expression` 有 Name/Member/Call 等节点，lexer 有反引号标识符 token；没有监视引用节点。TAC 有静态/动态调用和函数表，正式 `.xiaoc` 为显式版本头、目录和分区；`.xar` 索引另有 schema/语言/ABI/对象摘要等身份字段。LLVM codegen 生成 LLVM IR，TAC 优化器和原生构建均有版本/指纹。具体新增节点、操作码、全局槽布局、格式版本号和缓存键须由 25-1 按实际实现确定并记录，不在本冻结草案中预设。

## 术语、编号与启用

功能注释的正式术语为“标”（label）。未来标诊断编号必须含 `-LABEL-` 段。本族新开 25 批编号 `X25-LABEL-FHOOK-001` 至 `X25-LABEL-FHOOK-005`，不得复用 24 的 `X24-TYPE-DIRECTIVE-001`。普通无标源码保持现有词法、AST、字节码、IR、缓存和归档产物完全不变；标只在显式出现时启用。

新标为独立注释行 `# @fhook.moni()`，大小写敏感，括号不可省略，空格/Tab 精确识别沿用 24 独立注释指令的行首识别方式，不接受尾随说明。标挂到向下第一个同缩进函数声明（顶层 `def` 或表体方法）。标本身不是文档注释，不应借用 DocComment。

## 标识别、堆叠和目标绑定

从任意函数级标向下，只允许连续已识别标，直到同缩进的 `def`；整串标共同绑定该函数。已识别标包括 `@ignore-type`、`@expect-type-error`、`@fhook.moni()` 及将来已登记的标。相邻标之间以及最后一个标与函数之间不允许空行、普通注释、文档注释、未知 `# @...`、表头或其他非标行。未知 `# @...` 仍按普通注释处理并切断邻接。Tabs 按 lexer 当前逻辑宽度展开规则比较缩进。

本批在语法层扩展 24 的“物理下一行”绑定：连续标组成单个邻接链，链中 24 标和 fhook 标可混排，各自原有行为不变，均指向链后的同一目标。链中的标必须属于可识别函数级标签；不能穿过普通内容寻找目标。有效 `# @nochak` 只允许在首个非空物理行，作用整个文件且不进入函数级堆叠；位置不合规时继续遵循 24 原规则视作普通注释，并打断邻接。

顶层标只能绑定顶层函数；不得跨表头绑定表方法。表内标按表体缩进绑定该表方法。缩进不一致或跨表头均按无效位置/目标诊断处理，不另设“表外标作用表内函数”专属错误。同一函数出现多个 `@fhook.moni()` 报 `X25-LABEL-FHOOK-002`；混合其他标签不构成 fhook 重复。原 24 单标行为（过滤类别、expect 命中规则、错误位置和保护类别）不变，只增加连续已识别标链的绑定能力。

## 监视引用语法与解析

每个被 `@fhook.moni()` 标记的函数声明生成一份布尔只读监视变量。其规范真名写作 `#moni(<函数路径>())`，源代码引用写作 `\#moni(<函数路径>())`；反斜杠仅用于避免 `#` 被当成注释起点，不属于变量名。它是普通变量引用表达式，可出现在任意布尔表达式位置。

路径末尾必须恰好是空 `()`，不得带实参或多余后缀。路径按声明位置解释：

| 引用位置 | 路径例 | 目标 |
| --- | --- | --- |
| 模块顶层 | `foo()` | 当前模块顶层函数 |
| 模块顶层 | `table.foo()` | 当前模块表方法 |
| 模块顶层 | `mod.foo()` | 导入模块函数或表方法，遵循现有模块路径规则 |
| 表体内 | `foo()` | 当前表方法 |
| 表体内 | `..foo()` | 模块顶层函数 |
| 表体内 | `..table.foo()` | 当前模块的其他表方法 |
| 表体内 | `..mod.foo()` | 导入模块函数或表方法 |

`..` 只允许在表体内，且锚定模块/全局作用域；表外使用属于语法/作用域形式错误。语言没有嵌套表，因此只接受一个 `..`。最后一段函数名允许普通标识符或反引号标识符（例如 `` `处理`() ``、`` ..table.`处理`() ``）；表名/模块名段遵循现有 ASCII 标识符规则。`\#moni(` 为此唯一引入的 `\#` 形式；所有其他 `\#` 仍非法或沿用原错误，不泛化为通用转义。普通 `#` 仍是注释起点，`###` 仍按文档注释规则处理，`\#` 不开启注释。

解析必须绑定唯一函数声明身份，并要求该声明带 `@fhook.moni()`；未标记、找不到或歧义均失败，不得按字符串猜测或仅按函数名匹配。监视引用不要求 `#moni` 是普通可声明名字空间中的名字，因为它由标生成。

## 运行时语义、可见性与内存模型

初值为 `false`，模块/程序初始化时建立；进入被标记函数体时置 `true`。精确定义的置位点是参数绑定完成后、执行第一条函数体语句前。进入函数体后提前 return、错误或异常都保持 `true`；在函数体进入前被拒绝的调用保持 `false`。状态不自动复位，不持久化到磁盘；同一函数声明只有一份变量，不按表实例分配。

读取和置位使用 relaxed 原子操作：跨线程可见该原子变量的值，但不建立其他内存访问的先后顺序保证。变量为 bool 且只读；赋值、复合赋值、可写引用及其他写位置报 `X25-LABEL-FHOOK-004`。它不是通用同步原语，不得以其推导其他数据可见性。VM 与原生后端语义一致。直接调用、方法调用、递归、函数值/回调（若语言支持）及跨模块调用都必须经过统一的函数体入口置位。优化或 LLVM 内联不得删除置位，也不得把置位移动到参数校验/绑定完成之前或函数体执行之后；实施须提供原子 IR 与优化/内联证据。

监视变量解析可见域与目标函数声明可访问域一致。表外访问表内 `_` 开头私有方法复用 `X05-TYPE-003`；不得由监视功能绕过表私有或模块可见性。模块函数遵循既有模块可见性。跨模块/表加载时应在模块代码执行前将监视变量置 false，使模块初始化期读取有定义值。

## 诊断冻结草案

Span 默认定位到导致问题的最小源码片段；下面所列 message id 与 span 已在本冻结草案定稿，语言包须注册相应 message id。

| 编号 | message id | 用途与 span | 与 24 的关系 |
| --- | --- | --- | --- |
| `X25-LABEL-FHOOK-001` | `x25.label.fhook.invalid_target` | 标链位置/目标非法；指向链中造成失败的标（若目标行存在但不合格，优先定位链最后一个标） | 独立新诊断，不替换 X24 |
| `X25-LABEL-FHOOK-002` | `x25.label.fhook.duplicate` | 同一声明重复 fhook；指向第二个重复 fhook 标 | 独立新诊断 |
| `X25-LABEL-FHOOK-003` | `x25.label.fhook.unresolved_reference` | 路径未解析为唯一且带 fhook 的声明；指向完整 `\#moni(...)` 引用 | 独立新诊断 |
| `X25-LABEL-FHOOK-004` | `x25.label.fhook.read_only` | 监视变量赋值或进入可写位置；指向写目标/可写引用 | 独立新诊断 |
| `X25-LABEL-FHOOK-005` | `x25.label.fhook.invalid_reference` | 引用语法或表作用域形式错误，包括表外 `..`、缺/多括号、非法路径段、误用 `\#`；指向最小非法引用 | 独立新诊断 |

私有表方法被表外引用时继续复用 `X05-TYPE-003` / `x05.type.private_table_member`，不转换成 003。`X25-LABEL-FHOOK-*` 不是 24 可过滤的 X04 纯类型诊断，不会命中或被 `@ignore-type`、`@expect-type-error` 抑制。位置无效与标签无目标统一落 001；如果一条链因非法中断而同时造成多个表面症状，以最靠近断点的一个 001 为主，避免每个上游标重复报同根错误；24 的每个无目标 24 指令仍按其既有结算规则产生 X24。词法/解析阶段已经产生的原始错误仍保留，是否抑制不由 fhook 控制。

## 边界、错误优先级与未定义行为

处理顺序：词法识别精确行标及 `\#moni(` 起点；语法构造引用节点；解析成功后统一标链及函数身份绑定；名称/可见性与读写类型检查；后端生成状态存储和读取。语法形状不合法优先 005；形状合法但无法唯一解析、无 fhook 标、不可用路径为 003；可见性错误维持既有专属错误。已知 fhook 标重复报 002；位置/邻接目标无效报 001。不得为语法错误自动降级成具有普通变量意义的名称。

EOF 前存在未绑定 fhook 标报 001。空行、普通/文档注释、未知标、表头、非函数声明、缩进不符均截断标链，链不能越过该边界。Parser 恢复后若链后的函数声明无法形成有效 AST，链仍报 001；词法/解析诊断照常出现。所有标均独立注释行，行尾代码不属于合法标形。格式化器若改变物理邻接或缩进会改变语义；格式化/文档工具需保留标位置。

未冻结为语言承诺的行为不得由实现暗定，列于文末裁定清单。除此之外，不定义跨进程共享状态、磁盘持久化、变量复位、relaxed 原子以外的同步保证或绕过访问控制的机制。

## 产物、版本与缓存要求

无标程序的既有 token/AST/TAC/IR/`.xiaoc`/`.xar`/缓存字节保持不变。含标程序的编译产物必须保存监视变量声明身份、false 初始化、读取和入口置位语义；归档运行不依赖源码重解析。须检查 `.xiaoc` 当前 major/minor、目录/必需分区、TAC/bytecode ABI、`.xar` archive/index schema、缓存 request key 和 native codegen fingerprint，明确使用可向后兼容的可选扩展还是提升对应版本/能力位。启用 fhook 的构建与归档身份必须变化，禁止旧缓存或旧归档被错误视为等价。旧归档继续按既有兼容策略读取；遇到无法表达新语义的格式必须明确拒绝，不能静默丢置位或读取。

不得新增 Runtime ABI、运行时错误码或安全能力；可新增语言级诊断。全局 false 初始化必须早于模块用户代码和任何可能读取该变量的调用。多模块导入顺序和循环依赖需验证单次初始化与身份稳定。

## 实施分层与建议批次

### 25-1：词法、绑定、类型、执行与产物

建议涉及：

| 层 | 预计文件/模块 | 主要工作与风险 |
| --- | --- | --- |
| 词法/AST/parser | `xiao-syntax/src/lexer.rs`、`token.rs`、`ast.rs`、`parser.rs`、`parser/*`、`type_directives.rs`、`diagnostics.rs`、`lib.rs` | 精确识别标和 `\#moni(`；只扩展专用转义；新增引用 AST；24 指令链式绑定。风险是 `#` 注释、文档注释、续行及既有 token 快照受影响。 |
| 诊断/i18n | `xiao-types/src/diagnostics.rs`、`xiao-syntax/src/diagnostics.rs`、`xiao-i18n/src/lib.rs` 及目录/门禁 | 注册固定编号与 message id、参数签名。避免 24 编号冲突及门禁遗漏。 |
| 名称/类型/可见性 | `xiao-types/src/checker.rs`、`checker/expression.rs`、`checker/statement.rs`、`checker/directives.rs`、`environment.rs`、`table_checker.rs`、`function_checker.rs`、`functions.rs` | 函数身份索引、路径解析、bool 类型、只读左值拒绝、私有访问复用现有错误。24 绑定扩展必须跑完整回归，确保 expect/ignore 命中不变。 |
| IR/TAC/VM | `xiao-ir/src/model.rs`、`lower.rs`、`xiao-bytecode/src/tac.rs`、`lower/*`、`encode/*`、`verify.rs`、`optimize.rs`、`xiao-vm/src/semantics/exec.rs`、全局/模块初始化路径 | 声明身份存储、初始化、原子读取/置位及所有调用入口覆盖。风险为函数值/回调、递归、错误边界、跨线程读写、优化可达性。 |
| LLVM 原生 | `xiao-codegen-llvm/src/dynamic.rs`、`ir.rs`、`optimization.rs`、`artifact.rs`、`toolchain.rs` | LLVM 原子全局、relaxed load/store、内联后保留入口副作用及缓存指纹。不得误用 Runtime ABI。 |
| 归档/driver | `xiao-bytecode/src/xiaoc.rs`、`xiao-artifacts/src/lib.rs`、`xiao-xar/src/*`、`xiao-driver/src/archive*.rs`、`frontend.rs`、`native.rs` | 格式/能力版本、身份、旧格式读取与拒绝语义、归档无源码运行验证。 |
| 测试 | `xiao-syntax/tests/type_directives.rs`、`xiao-types/tests/type_directives.rs`、bytecode/VM/LLVM/driver/XAR 对应测试 | 覆盖下节矩阵；测试名按最终模块归属确定。 |

### 25-2：用户文档、教程和回归收口

更新词法/函数错误/表可见性/并发限制文档、教程和语言参考，说明“标”、只读状态、路径形式、relaxed 原子限制、格式化器邻接要求、平台/后端支持及归档兼容。同步 DevDocs 实施结果和回执证据，运行 UseDocs、文档覆盖和仓库文档门禁；页面未达到 verified 不得宣告完成。

## 测试矩阵与证据门槛

| 范围 | 必测行为与证据 |
| --- | --- |
| Lexer | 精确拼写/大小写/空格 Tab、行尾说明拒绝、行尾代码、普通注释/doc comment/字符串中的伪标、`###`、仅 `\#moni(` 被识别、其他 `\#` 仍原报错、LF/CRLF、Token/span/默认关闭快照。 |
| Parser/绑定 | 单标、24 与 fhook 混排、连续多标共同绑定、每种断链内容、同缩进/Tab 展开、顶层/表方法、禁止跨表头、EOF、恢复失败、重复 fhook、24 单标/nochak 原规则回归。 |
| 路径/类型 | 表内外全部示例、反引号函数名、ASCII 表/模块段、缺少/多余括号、实参、`..` 位置、歧义/不存在/未标目标、bool 表达式、各赋值和可写引用位置、`X05-TYPE-003` 私有错误、模块可见性、24 不可过滤类别。 |
| VM | 初值 false；函数体第一语句可见 true；参数绑定失败保持 false；内部 return/error/exception 后仍 true；直接/方法/递归/函数值回调/跨模块调用；程序及模块初始化读取；状态不复位。 |
| 原生 | 与 VM 同一语义；检查 LLVM IR 中 atomic monotonic（relaxed）load/store 等价形式；运行真实原生构建；优化级别和内联前后都保留入口置位；codegen 指纹变化且无标代码一致。 |
| 归档/缓存 | `.xiaoc` 与 `.xar` 打包后不靠源码重放；新产物身份变化；旧归档兼容；不支持新语义的旧执行器明确拒绝；缓存键区分有/无标；确定性字节/摘要；损坏和未知必需能力拒绝。 |
| 并发 | 多线程并发调用与读取无数据竞争；relaxed 只保证原子 bool 读取，不声称发布其他数据；VM/native 分别测，并记录平台限制。 |
| 默认关闭/24 回归 | 无标源码全链路 token、AST、TAC/IR、字节码、缓存 key、`.xiaoc`、`.xar` 字节回归；24 type directive 全部既有测试；跨链组合及优先级回归。 |
| 文档门禁 | DevDocs 目录索引、UseDocs links/coverage/verified、教程门禁、repo-check；记录命令、版本、平台、结果及证据路径。 |

三平台要求：Windows、Linux、macOS 均完成词法/parser/type/VM/归档与适用的文档门禁；原生 LLVM 测试在三平台分别真实构建执行，若平台工具链受限必须明确列出缺口、工具版本和复现证据，不得以 IR 文本检查替代真实执行。多线程证据每个平台运行。默认关闭的字节级比较须覆盖每个平台实际生成的正式产物和缓存身份。

完成门槛：三平台证据可复现；VM/native 语义一致；归档策略明确且旧格式行为有证据；24 回归全过；无标产物未变化；文档门禁通过。任何未覆盖项需在回执中标注阻塞原因，不能宣称完整支持。

## 仍需中枢/星崽裁定

以下点不由本草案擅自补定，实现前需裁定并回填冻结记录：

1. **反引号路径拼写**：用户给出的 `` `处理`() `` 例中反引号与空括号的边界是否确认为函数名 token 紧接 `()`，引用文本中的反引号是语法定界符且路径 canonical identity 使用解码后的 Name。
2. **重复 fhook 的目标与绑定结果**：同一函数出现第二个 fhook 时，是否仍将重复标作为已识别标附着该函数后仅报 002，还是将该绑定整体标为失败；此文暂按“绑定函数并报 002”理解。
3. **诊断主次/span**：001 链式断点去重策略、目标非法时选链首/末标的定位规则、005 与词法原错误并存时是否双报；本草案给出建议规则，需确认其是否冻结。
4. **模块间可见性路径**：`mod.foo()` 的具体 `mod` 别名、导出检查与循环导入阶段，按现有模块 resolver 如何暴露函数身份；如现有路径不支持跨模块表方法，需明确拒绝诊断与能力边界。
5. **函数值/回调覆盖**：当前语言各类函数值是否均支持标记函数引用；冻结范围写“若语言支持”，需确定现有调用形式的完整枚举。
6. **多次加载/多入口状态寿命**：同一模块被多个环境加载、热重载或多程序入口时，变量按模块实例还是进程中声明身份共享；本草案只确定每声明一份且初始化置 false。
7. **并发读取时点**：relaxed 下观察到 true 的时间允许延迟；是否允许读到旧 false 并将此作为明确可观察行为。建议承诺只保证原子无数据竞争，不保证调用返回前其他线程立即观察到 true。
8. **格式版本策略**：`.xiaoc` section/required feature 与 TAC/IR/codegen 版本如何分配，`.xar` index schema 是否变化，旧 VM 对新产物拒绝的具体字段；依赖 25-1 格式审计裁定。
9. **“只读引用”覆盖面**：除直接/复合赋值外，语言现有输出参数、可变借用、选择器/解构左值及未来写上下文是否一律归 004，需按表达式写上下文清点确认。

裁定前，25-1 不得对以上点用隐式实现行为代替语言规格；相关代码路径可先作只读调查和原型，但不得宣称该点冻结。

## 25-0 裁定回填（中枢，2026-12-14）

以下按星崽已确认的设计与既定语言规则落定，25-1 按此实现；如星崽另改再回填：

1. **反引号路径**：引用语法为 `` \#moni(`处理`()) `` / `` \#moni(..table.`处理`()) ``；反引号是函数名段的标识符定界符，末尾空 `()` 紧接闭反引号后；解析后的声明身份使用解码后的 Name。表/模块段保持现有 ASCII 标识符规则。
2. **重复 fhook**：重复的 `@fhook.moni()` 仍作为已识别标绑定同一函数声明（链不断），在第二个及以后的 fhook 标处报 `X25-LABEL-FHOOK-002`；因存在错误诊断，不产出成功编译/归档产物。首标仍然生效于诊断恢复意义下。
3. **诊断优先级/span**：采用上文建议：标链断点只报一个 001，定位链中最后一个标（目标行不合格时优先最后一个标）；`\#moni(...)` 形状不合法只报 005，不叠加 003；形状合法但解析失败报 003；重复报 002；写只读报 004；表私有可见性仍报既有 `X05-TYPE-003`。24 的 X24 无目标结算保持原规则；`X25-LABEL-FHOOK-*` 不可被 24 的 `@ignore-type`/`@expect-type-error` 过滤或满足 expect。词法/解析原始错误照常保留。
4. **模块路径**：严格复用现有模块/别名/导出解析能力，不新增模块语义；若现有路径不能表达跨模块表方法，则按 003 明确拒绝并在 25-1 证据中列出支持矩阵。
5. **函数值/回调**：所有实际进入函数体的调用路径都必须置位（包括直接调用、方法调用、递归、`..`/跨模块调用以及语言现有函数值/回调形式）；在函数体入口统一实现置位，不按调用点枚举；25-1 必须先枚举现有调用形式并全部测试。
6. **状态寿命**：每个函数声明在每个程序/VM 实例的模块加载期各有一份标志，初始 false；同一实例内跨调用保持；不同 VM/独立运行互不共享；不持久化；语言当前无热重载共享语义，不定义跨实例共享。模块初始化代码执行前标志已为 false。
7. **并发观察**：只承诺 relaxed 原子读写的无数据竞争与“最终可观察到 true”；不承诺调用返回前其他线程立即可见，不据监视变量建立其他内存的顺序保证。
8. **格式版本策略**：无标源码的 token/AST/TAC/IR/字节码/`.xiaoc`/`.xar`/缓存字节不变。含标产物按 25-1 对现有格式的审计决定：优先使用向后兼容的可选扩展；若必须提升版本/必需能力位，旧执行器必须显式拒绝而不能静默忽略置位/读取；启用 fhook 的缓存键/产物身份必须变化。具体版本字段在 25-1 先审计再冻结到实施记录。
9. **只读覆盖面**：按语言现有全部写上下文清点（直接赋值、复合赋值、可写引用/借用、输出/ref 参数、选择器/解构等可写左值），全部归 `X25-LABEL-FHOOK-004`；25-1 先列出清点结果，不遗漏已有写语法。

补充实施约束：25-1 拆为 25-1A（词法/词法 token、标链绑定扩展、AST/MonitorRef、诊断注册、类型/作用域/只读/可见性及纯语法/类型/24 回归）与 25-1B（TAC/VM、LLVM 原生、`.xiaoc`/`.xar`/缓存身份与无标字节回归、并发与三平台真实执行）；每步先跑受影响 crate 测试与 24 回归，内存受限时先完成可独立验证的层，不跳过门禁。

## 2026-12-15 增量：双形态标与 `fhook.freq`（先文档，暂缓实现）

星崽确认下列增量，并入本冻结；**25 实现暂停，先完成文档**。

### 标的两种形态（`fhook.*` 全族通用）

1. **邻接形态**：`# @fhook.<name>()`（空括号），按标链规则绑定向下第一个同缩进函数声明（即原 `@fhook.moni()` 规则）。
2. **命名形态**：`# @fhook.<name>(<func>())`（括号内写函数名），在**当前作用域**查找该函数：
   - 写在模块顶层：只查找当前模块顶层函数；写在表体内：只查找该表的方法（遵循标所在作用域）。
   - 不要求写在函数声明上方，可在同作用域内任意合法标位置（函数声明之前或之后均可，按该作用域最终函数声明集合解析，允许前向引用）。
   - `<func>` 只允许当前域内的简单函数名（含反引号函数名），不支持点路径、`..`、跨表或跨模块；找不到、歧义、跨作用域（如顶层标指向表方法、表内标指向顶层函数）→ `X25-LABEL-FHOOK-001`。
   - 命名标写在函数体内部时，当前作用域没有可声明的函数（语言无嵌套函数），按找不到目标报 `X25-LABEL-FHOOK-001`。
   - 命名形态自包含：不消耗下一个函数声明，也不打断未命名标的邻接链；标链中的未命名标仍绑定链后第一个函数声明。
3. 标行统一写作 `# @fhook...`（`#` 后一个空格，精确识别沿用 24）；`#@` 不识别。
4. 已注册 fhook 标名匹配但参数形状非法（非 `()` 或 `(<func>())`，如缺/多括号、带实参、非法路径）的标行按 `X25-LABEL-FHOOK-005` 处理，不静默当成普通注释；未知 `# @...` 行仍按普通注释处理并打断邻接。

### `fhook.moni` 与 `fhook.freq` 共用标机制

- `fhook.moni`：生成变量族 `#moni(<路径>())`，类型 `bool`，只读，初值 `false`，进入函数体时置 `true`（relaxed 原子）。
- `fhook.freq`：生成变量族 `#freq(<路径>())`，类型 `int`，只读，初值 `0`，函数**每次进入函数体**时加 1（relaxed 原子 fetch_add）；溢出沿用现有 `int` 运算语义，不新增饱和/回绕规则。
- 源码引用为 `\#moni(...)` / `\#freq(...)`；路径规则、可见性、表私有 `X05-TYPE-003`、只读 `004`、未标/未解析 `003`、引用语法/作用域形式 `005` 对两族一致（表外 `foo()`/`table.foo()`/`mod.foo()`；表内 `foo()`/`..foo()`/`..table.foo()`/`..mod.foo()`；反引号函数名支持）。
- 同一函数同一族重复声明（邻接与命名形态混用亦算）→ `X25-LABEL-FHOOK-002`；不同族可同时存在（例如同函数同时有 moni 与 freq）。
- 监视/计数变量只读：任何语言写上下文均报 `X25-LABEL-FHOOK-004`；用户不可赋值或重置。

### 通用标注册表（可扩展性要求）

- 词法/parser 按 `# @<family>.<name>(...)` 通用形识别已注册标；绑定模式分为“邻接链”与“命名当前域”两种，由标描述声明，均支持空括号/命名括号的形态由描述决定。
- 每个已注册标描述至少包含：`family.name`、允许形态与参数语法、目标种类与作用域要求、生成变量族名、类型、初值、只读性、更新时机（函数体入口等）、原子更新操作枚举（如 `set_true`、`fetch_add(1)`、未来 `add`/`max` 等）、可见性规则、诊断族 `X25-LABEL-<FAMILY>-NNN`。
- 类型检查、VM、LLVM 原生、归档/缓存身份均从同一描述读取语义；新增未来标（如其他 fhook 或其它 family）只注册描述与操作枚举，不复制 moni/freq 流程。
- `fhook` 族当前使用 `X25-LABEL-FHOOK-001..005`；未来诊断族使用自己的 `-LABEL-<FAMILY>-` 段，不复用 24 编号。

### 暂停与后续实施

- 按星崽要求，25 实现暂停：25-1A 的半成品已保存到独立本地分支 `wip/25-1a-partial`（未推送），不在冻结文档分支上混入代码。
- 恢复实现时仍按 25-1A（词法/标链与命名解析/AST/诊断/类型/24 回归）与 25-1B（TAC/VM、LLVM 原生、归档/缓存、并发与三平台）推进；实现前先把本增量反映到代码与测试，不宣称已完成。
- 无标源码全链路产物不变、24 语义不变、默认关闭等既有约束继续有效。


## 25-1A 修订版实施记录（2026-12-15）

本轮仅实施双形态标、通用注册描述、moni/freq 专用 token 与结构化 AST 叶节点访问、绑定与类型/作用域/只读/可见性、诊断/i18n。此前暂停文字是历史记录，本次修订任务已明确恢复 25-1A。验证回执见 [entry-20261215](assets/25-label-fhook/entry-20261215/README.md)。25-1B 的运行时更新、原子实现、TAC/LLVM/归档与缓存身份、三平台执行均未实施。

`Label` / `LabelKind` 是通用结构，24 的 `TypeDirective` / `TypeDirectiveKind` 作为兼容别名保留，Program 继续使用原 `type_directives` 字段。注册表定义标名称、两种参数形态、当前域函数目标、变量族及类型、零值初态、只读、函数可见性、入口时机和原子操作枚举。语法绑定把命名标直接解析到当前域唯一声明 span；同缩进邻接链经过命名标继续向下绑定，24 单标对非函数语句的原有目标能力保留。

专用 `MonitorReference` token 是完整引用，AST 保留 Name 叶节点的源码 span，`Name::monitor_reference` 提供结构化族/路径/锚点访问；它不会成为普通可声明名字。类型结果保留引用到模块身份、声明 span、族的映射；函数/方法/导入签名携带对应标集合，在推断重建时保留。

写上下文清点：普通名称赋值、全部十种赋值/复合运算符、分组根、成员根、选择器根报告 004；带类型/const 声明、参数/循环/catch 名称绑定槽也拒绝监视 token。语言没有 ref/out 参数、可写借用或解构赋值语法，这些不新增语法。索引表达式中的监视读取、普通值参数传递属于读取。

诊断 001..005 的编号和 message id 继续按冻结表；私有表方法仍为 `X05-TYPE-003`。24 有意改变仅为连续已识别标共同绑定：两处既有测试的“前标无目标”断言随规格更新，expect 命中、最小语句范围、nochak 优先级与保护类别继续原规则。

现有模块接口能力边界：复用 `with_module_function_signatures`、导入/别名绑定与模块导出检查；已暴露完整签名的导入函数可解析，两族元数据随接口保留。现有接口不暴露跨模块表方法的声明签名时，监视引用报告 003，不增加跨模块表语义。原生及归档身份策略留待 25-1B 审计。


## 25-1B-1 VM/归档实施记录（2026-12-15）

本轮实现 IR 声明/读取旁路元数据、TAC 入口更新及读取、VM relaxed 原子状态、字节码与 `.xiaoc`/`.xar` 重放。LLVM 原生代码生成/优化/内联和三平台原生执行继续属于 **25-1B-2 未完成**。本轮不修改 Runtime ABI、intrinsic registry、错误码、限额和根 README。

IR 的 `hooks` / `hook_reads` 使用 `serde(default, skip_serializing_if = Vec::is_empty)`；声明和读取绑定函数声明 span、模块身份与族。TAC 不增加程序/函数布局字段，而以追加 opcode 51（HookEnter）和 52（HookRead）表示声明入口更新与读取；稳定族载荷 0=moni、1=freq。入口标记在参数绑定与参数检查之后、第一条用户语句前；验证器拒绝未知族、重复入口、非入口前缀、回跳入口、结果类型不符及不存在的本地声明读取。归档不依赖源码解释标。

格式策略：保留现有 TAC/IR/bytecode ABI、内存格式 3/4、`.xiaoc` 1.0 与 `.xar` 1.0，旧指令编号不重排，不新增 Runtime feature/capability。旧解码器的 opcode 0..50 白名单遇到 51/52 返回 UnknownOpcode，因此带标新产物不可被旧执行器静默执行；新执行器继续读取旧无标产物。新语义不是可忽略的可选段，不能放可选段后让旧执行器忽略。缓存 request key 已包含源摘要及 IR，增加非空标元数据即可区分；有标指令也改变对象摘要与归档身份，无标键及字节保持旧路径。

VM 每个运行实例建立独立原子槽表，以（规范模块、函数声明 span、族）寻址；表实例不持有监视槽。模块代码执行前注册零值，子线程/任务 VM 通过 Arc 共享槽，独立 VM 不共享。槽表索引有 Mutex，数值读取/更新本身使用 relaxed 原子，不以计数发布其他数据。

溢出审计：现有 `int` 为 i64，Runtime 加法使用 checked_add，溢出为既有 numeric_overflow；因此 freq 使用 relaxed CAS/fetch_update 实现检查后原子加一，不能直接用 Rust fetch_add 的回绕行为。达到 i64::MAX 后不提交回绕值，并沿用现有错误码。这是 `fetch_add(1)` 的语言检查语义实现，不新增饱和/回绕规则。

完整命令、基线摘要、验证结果及未覆盖项见 [25 回执](assets/25-label-fhook/entry-20261215/README.md)。


### 25-1B 修正 1

标不得改变参数绑定或调用语义。移除 VM 为标函数额外增加的参数预校验，恢复原有绑定器；只在既有绑定/检查完成后执行入口更新。跨模块读取统一走现有模块初始化路径，不另设只加载声明而绕过初始化的语义；初始化中的调用应计入 moni/freq。TAC 入口位置约束与来源 IR 声明对账、优化/liveness/编码及透明性回归详见[修正回执](assets/25-label-fhook/entry-20261215/README.md)。


## 25-1B-2 LLVM 实施记录（2026-12-16）

已接入静态/动态 LLVM 全局槽、入口原子更新与引用读取，模块 IR 镜像保留声明身份；moni store/load monotonic，freq checked-CAS monotonic 并复用现有溢出通道。Windows 和 WSL/Linux 有真实 O0–O3、线程、内联/溢出执行证据。状态为**实现与本地验证，尚有收口缺口**：macOS 待 CI、Linux 项目模块优化产物 weak 组件门禁未解、ELF 全文件无标字节一致性未证明。不得标记三平台完整完成；25-2 文档/教程/最终回归仍未完成。详见 [entry-20261216 回执](assets/25-label-fhook/entry-20261216/README.md)。


### 25-1B-2 修正（2026-12-16）

Linux 无标 EXE 差异根因是随机临时 LLVM 输入 basename 被 Clang 写为本地 FILE 符号，而非标改变机器代码；Toolchain 使用唯一临时目录内固定 `xiao-native-input.ll`，同路径、target、flags、Runtime 重建后 Linux 整份 ELF 逐字节一致，无差异归一化/白名单。标启用项目模块 weak 组件通过 IR `llvm.used` 与 ELF linker undefined root 保留现有 weak-release ABI 符号，未放松产物门禁；Linux NativeBuild O0–O3 真实通过。基线 b3d064fe 的无标 namespace 数据访问 O1 NativeBuild 已复现通过。两份锁文件各只增加 codegen→syntax 的必要依赖，core/benchmark `--locked` 检查与 check:lock 组合逻辑通过。macOS 仍待 CI，25-2 用户文档/教程/最终回归尚未实施。


## 25-2 用户文档、示例与回归（2026-12-15）

新增 [函数标与监视变量](../UseDocs/language/functions/labels.md) 用户页，标为 `draft`，没有加入 `docs/module-registry.json`；函数错误页改为链接专项说明，词法、表可见性和并发页增加导览。新增两个可执行 `.xiao` 示例，分别展示顶层递归 moni+freq（邻接与命名形混用）和两个表实例共享表方法计数。Windows 上通过真实前端与 VM 执行，stdout/exit 记录见 [最终示例日志](assets/25-label-fhook/entry-20261216/documentation-examples-final.log)；第一次试跑的单例表构造错误及修订通过记录在 `documentation-examples.log` 与最终日志中。

文档门禁、覆盖率、受影响 crate 测试、fmt、clippy 的 25-2 命令和结果分别记录在 `assets/25-label-fhook/entry-20261216/25-2-*.log`。已有 25-1B-2 回执提供 Windows 与 WSL/Linux O0–O3 原生执行证据；macOS 未实测。UseDocs 新页因未完成 macOS 与所有调用形式平台覆盖而保留 `draft`。已知限制包括现有原生后端对若干动态默认/关键字/变参/函数值路径的拒绝、导入接口未提供跨模块表方法身份时按 003 拒绝、relaxed 原子不提供其他数据同步保证。该批仅文档、示例和测试入口；未改产品实现、Runtime ABI、错误码、registry、限额或根 README。

## 27-NATIVE-CI 核对（2027-01-02，`a10a046f`）

维护 CI 的三个 `--skip native_default_off_baseline` 继续保留。它们位于 Windows、Linux、macOS 的 `full` ignored 扫描。三个 job 均用 Rust 1.96.0，由 `controlled-cargo.py` 注入 `--locked`，再用 `b3-tutorials.py runtime` 从检出的提交分别构建普通 release Runtime 和启用 `test-failpoints` 的 fixed Runtime。普通扫描的 `XIAO_RUNTIME_LIBRARY` 指向普通 release 库，构建步骤没有固定 Ninja 或核验冻结 Runtime 的 SHA-256。

冻结用例的 identity 含 generator 指纹、native metadata 和工具链指纹。工具链指纹使用 ABI、目标与优化设置、Runtime 库字节、Rust 版本及 `rustc --print=native-static-libs` 的规范化库列表。捕获和比较均只调用 `probe_native_static_libraries`，LLVM 版本字段保持默认值。LLVM 发行构建、链接器与 SDK 仍是原生回放环境的一部分。测试用同一套当前工具重编译两份 LLVM，因此两套工具各自通过时，其机器产物可以不同。冻结条件及文件清单见 [原生基线审计](assets/25-label-fhook/entry-20261231/native-baseline-abi126-gen35/audit.md)。

| Runner | 同一提交的维护 CI 实测 | 冻结比较所需环境 |
| --- | --- | --- |
| Windows | `windows-2025` 作业实际使用 `windows-2025-vs2026`。MSYS2 UCRT64 更新后安装 clang/LLVM 23.1.8-2，并以 `vcvars64.bat` 初始化 MSVC，`link.exe` 目录置于 PATH 首位。该镜像清单列出的 SDK 为 10.0.26100.0。 | LLVM 23.1.7 的 MSVC 发行包、MSVC 链接器 14.52.37032.0、SDK 10.0.28000.0、Ninja。本机 UCRT64 clang 23.1.7 的版本首行带 MSYS2 构建标记，默认目标为 `x86_64-w64-windows-gnu`。 |
| Linux | `ubuntu-24.04` 通过 apt 安装未指定版本的 `clang llvm`，再从 PATH 取工具。日志为 Ubuntu clang 18.1.3 (1ubuntu1)，镜像清单为 Binutils 2.42。 | Ubuntu 26.04.1 / WSL、Ubuntu LLVM 21.1.8、GNU ld 2.46、Ninja。 |
| macOS | `macos-15` 实为 arm64，日志为 Homebrew clang 23.1.7。维护作业没有执行专项基线捕获或设置 `XIAO_25_MACOS_NATIVE_BASELINE_DIR`。 | 在同一 arm64 环境从 `7cf6c12f` 捕获 Mach-O 基线，用同一份捕获 Runtime 回放。 |

CI 数据来自 [maintenance run 53218684860](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/53218684860) 的三个 native job，以及其 [Windows 镜像清单](https://github.com/actions/runner-images/blob/win25-vs2026/20261213.340/images/windows/Windows2025-VS2026-Readme.md) 和 [Linux 镜像清单](https://github.com/actions/runner-images/blob/ubuntu24/20261129.29/images/ubuntu/Ubuntu2404-Readme.md)。

恢复常规扫描前，需在相应 runner 固定并核验 LLVM 发行构建、Rust 及探测库列表、目标、链接环境、冻结 Runtime 的 SHA-256 和夹具 LF，macOS 还需准备自己的捕获目录。以 `XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC` 指向相应工具，令 `XIAO_RUNTIME_LIBRARY` 指向 SHA-256 匹配的库。先在该 runner 验证下列精确单测，再考虑移除对应 skip，预期 `1 passed; 0 failed; 0 ignored`。下列构建命令用于对照当前 release 库。严格比较与 SHA-256 记录见 [manifest.json](assets/25-label-fhook/entry-20261231/native-baseline-abi126-gen35/manifest.json)。

~~~sh
cargo build --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-runtime --release
cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test label_fhook_native
cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test label_fhook_native -- --ignored --exact native_default_off_baseline --nocapture
~~~

本地用 Rust 1.96.0 和 Ninja 重建当前 release Runtime。Windows SHA-256 前缀为 `a421f8b70d69`，WSL 为 `7052f8bdad8c`，均与冻结清单不同。另从原捕获目录只读复制两份 Runtime 到本 worktree，校验完整 SHA-256 后用于精确回放。清单中八个 `.ll` 与 `.identity` 文件均通过字节数、SHA-256 和 LF 检查。

Windows 默认入口为 1 passed / 5 ignored，运行项为 `native_hook_ir_contract`。精确回放用当前重建 Runtime 时，MSVC 版 LLVM 23.1.7 和本机 UCRT64 LLVM 23.1.7 均在 `scalar.identity` 失败，工具链指纹为 `91d015fd8404a15f`，期望 `5ceb8aa480683540`。使用同一份冻结 Runtime 时，两种 LLVM 都各通过 1 项，scalar/table 分别输出一行 `3`、`7`，退出码均为 0，且各自回放的对象和可执行文件均报告 `identical: true`。两种 LLVM 的产物指纹互异。

WSL 默认入口同为 1 passed / 5 ignored。用 Ubuntu LLVM 21.1.8 和当前重建 Runtime，精确回放在 `scalar.identity` 失败，工具链指纹为 `173878ebbad0bf68`，期望 `2a8b41bd2dd3129c`。换用冻结 Runtime 后通过 1 项，scalar/table 分别输出一行 `3`、`7`，退出码均为 0。两份 ELF 对象和两个可执行文件的比较均报告 `identical: true`，归一化字段为空。Ubuntu 24.04 runner 的 LLVM 差异由托管日志核对。

### macOS 手动门禁

`label-fhook-macos.yml` 仅接受 `workflow_dispatch`。脚本使用 Rust 1.96.0 和 Homebrew LLVM，从可达的 `7cf6c12f` 解包源码，在独立 target 下构建 release Runtime 并运行 `capture_native_abi126`，再让当前代码使用同一份旧 Runtime 和捕获的四个文件做比较。历史 arm64 成功 run `49631192193` 对应 `0a174359` 上的 push。截至本次检查，专项 workflow 的 `workflow_dispatch` 查询返回空，generator 35 / ABI 1.26 的 macOS 实机比较尚待执行。[历史 run](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49631192193)

本地 `python -B tools/gates/test_label_fhook_macos.py -v` 通过四项合同测试，两份 Python 文件语法检查、手动 workflow 的 `bash -n`、两份 workflow 的 actionlint 1.7.12 均通过。模拟测试确认 B1 缺失时退出 1，传给原生回放的是旧提交独立 target 下的 Runtime 路径。

当前 checkout 缺少 generator 35 的 `b1-baseline-gen35/macos/`。原生捕获只生成 LLVM 与 identity，归档门禁另需 macOS 的 plain/table 各六份冻结输出。按当前树手动运行，`summary.json` 会记录 `baseline.status = not_run`（`missing frozen macOS generator 35 baseline`），LLVM 与 Runtime 就绪时仍会尝试原生项。脚本会以 1 退出并保留日志。完整通过需先提供独立捕获的 macOS B1 夹具，放在默认目录，或在 macOS 本机通过 `XIAO_25_MACOS_BASELINE_DIR` 指向它们。[B1 捕获规程](assets/25-label-fhook/entry-20261231/b1-baseline-gen35/README.md)

星崽可在目标 ref 已推送且包含此 workflow 后执行。查看 `label-fhook-macos-<run_id>-<run_attempt>` 中的 `summary.json`。完整通过应有 `baseline`、`baseline-repeat`、四项原生行为测试、`abi126-native-capture` 与 `native_default_off_baseline` 均为 `passed`，并记录四份原生基线的 SHA-256。

~~~sh
gh workflow run label-fhook-macos.yml --repo Programming-Language-Xiao/Xiao --ref main
gh run list --repo Programming-Language-Xiao/Xiao --workflow label-fhook-macos.yml --event workflow_dispatch
~~~
