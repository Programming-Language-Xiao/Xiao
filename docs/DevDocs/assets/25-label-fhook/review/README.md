# 25-REVIEW 独立复审

2026-12-16；审阅者：本次独立Codex复审会话（未参与25实现，不代发布责任人签收）。分支codex/25-label-fhook，HEAD `2bdfeedf59fb6e18d2c5615be359e09d46072fcc`。仅新增本review目录，不改产品/证据/测试/冻结，不commit/push。原有未跟踪`.codex-tmp/`保留。此次25审查独立于此前23报告，不把23风险结论套用到25。

**结论：restricted / Windows与WSL有限实现可接受；不建议以“25完整收口”名义合入。** 本轮未确认可复现的高危产品绕过或VM/原生计数错误；完整三平台退出条件未达。若项目允许保留draft功能的条件性集成，须由维护者明确接受平台缺口，不能从通用CI success推导25专项macOS通过。本复审不执行合并或发布。

[review.json](review.json) · [独立核验](logs/verification.json) · [证据摘要清单](logs/inventory.json) · [核验脚本](logs/audit.py)。独立测试41通过、0失败、5个原生用例ignored：syntax7、types15、driver VM14、默认关闭基线1、原生IR契约1、VM原子/入口拒绝/溢出3。原生5用例本轮没有显式运行，以归档Windows/WSL日志为证，不能重复计为本轮实测。

## 规格、解析与类型边界

阅读25计划包括后发双形态/freq裁定、两entry回执、UseDocs专项和相对main代码。共享LABEL_REGISTRY绑定moni bool零值/SetTrue和freq int零值/FetchAddOne；精确fhook标识别与24既有指令识别分开。命名形仅当前模块或当前表直接函数集合，支持前向引用，候选必须唯一；邻接形沿同缩进已识别标链向下，命名标自包含且透明，不消费下一个声明。普通注释/空行/未知标/表头断链，nochak文件级不入链；同声明同族重复报002，两族并存不重复。注册名畸形参数不降级普通标，按005处理。

monitor专用路径解析不泛化反斜杠：只接受注册族、空函数括号、一次模块锚点、ASCII中间路径段与最后反引号函数名，保存完整引用和分段span。checker依据当前绑定、声明span、模块接口解析，不单按函数名字符串建运行时槽；表内未锚定外部路径拒绝，表私有检查保持X05-TYPE-003。模块未暴露跨模块表方法接口时003，UseDocs明确限制，未假装支持所有点路径。

只读检查覆盖直接/复合、分组、成员/选择器根及语法中的声明/const/for/形参等绑定位置；索引表达式中读取监视值不是写监视本身。标诊断X25不在24的纯类型过滤集合，ignore/expect/nochak保护回归通过；private表错误仍用X05。专项测试涵盖001–005和反引号、歧义、遮蔽、表内外锚点、双族与链断点；本轮未逐一人工重算所有诊断span的每个字节，不能把41测试称完整语法空间穷举。没有确认额外可写借用通道绕过；未来新增左值形态须接入该根检查。

## 入口语义与并发

call_arguments.rs相对main无差异，没有为标增加类型/参数校验。TAC lowering先原参数登记与既有runtime checks，再HookEnter，随后用户语句；VM执行仍先原参数绑定/调用深度拒绝，进入指令后才更新。动态LLVM在参数copy及原检查后emit_hook_updates；静态LLVM先存形参再更新。提前return/错误不重置；入口前拒绝不更新，专项测试实际断言。未支持的原生默认/关键字/varargs/kwargs和普通函数值槽继续按原路径拒绝，不声称新增支持。

VM HookState每新VM实例创建，槽key=(模块身份,声明span,族)，Mutex保护注册、Arc<AtomicI64>共享；模块用户代码前initialize，已有槽不重置。并发spawn/pool子VM共享HookState，原模块初始化仍走独立会话与循环初始化拒绝，不把原子状态误当用户数据发布同步。freq fetch_update Relaxed+checked_add，满值复用数值溢出；本轮3个单测通过，含8线程共80000更新不丢失、拒绝入口不更新、MAX不回绕。双族更新不是事务式整体提交；没有额外承诺moni/freq在并发观察中原子成对一致。

原生全局为internal i64零初始化、align8；moni atomic store/load monotonic；freq load/CAS monotonic循环，MAX分支在add前，成功才提交，复用X06-RUNTIME-009通道。模块身份+声明span+族稳定hash符号降低别名/同名碰撞，不以表实例分配。递归/方法/受支持函数值入口及trampoline共用真实函数定义；原子IR有副作用，强制内联归档留cmpxchg且真实执行2/3/2，不能仅凭IR出现atomic便称后端全形态正确。Windows/WSL原生5/5日志包含O0–O3、模块初始化/别名、线程、内联与溢出夹具；本轮只重跑IR契约。

启用标动态产物合并llvm.used保留现有weak-release ABI并在ELF链接加undefined root，未改Runtime ABI或放松组件门禁；仅启用标路径受影响。该保守保留可能增加体积，未有正式性能预算验收；它不是运行时假调用。没有证明所有异步形态、超大声明集、极端锁争用或并发模块加载次序，保持未覆盖。

## 字节码、归档与基线

opcode51/52显式编码族、声明span与可选模块身份，两个operand宽度往返；decoder未知opcode明确UnknownOpcode，decode后共享输入验证。hooks::validate检查族/类型/入口前缀/重复/entry回边，本地read必须有声明；来源IR对账可发现优化删除全部hook和参数检查错移，优化/liveness保留这些操作副作用。跨模块read由VM实际模块初始化和目标声明核验，不能因编码含任意module字符串就当真实声明已存在。

旧执行器拒绝结论依据为旧decoder不认识51/52、不会跳过未知操作码，不需要给所有无标产物升级公共格式。该依据是仓库旧实现的静态拒绝路径；本轮没有启动旧二进制读取新归档，也不保证任意第三方实现。归档replay测试删除源码后运行、O0–O3和新VM从零状态、缓存身份区分/损坏拒绝本轮通过。无标IR字段按空省略，未改变旧序列化；两锁各只增加codegen→syntax依赖，未更新包版本。

本轮Windows默认关闭基线确实逐字比IR JSON/TAC/bytecode/.xiaoc和平台cache-index/.xar；不是忽略不相同字段。POSIX基线捕获注入测试原件、旧91fb71a4捕获日志及原始固定路径/tmp/xiao-25-default-off-baseline存在，manifest八个摘要重算匹配。输入路径固定是合理隔离路径因素，但只覆盖plain/table两语料、固定路径，不能推导任意checkout缓存key与历史一致。POSIX实际已在WSL验证；macOS共用POSIX fixture尚无25专项运行证据。

原生无标基线区分：旧生成IR/身份与当前比较，对象相同输入路径重编（COFF允许时间戳规范化），EXE在相同工具/Runtime/输出条件下重建比较。Linux原始差异是STT_FILE随机basename，已归档旧比较；固定basename在独占目录中修复不共享输入，最终elf-byte-proof.log给scalar/table原始整文件相同SHA，非strip。**不等于旧随机basename历史EXE与新EXE原字节相同**。Windows是既有PE规范化一致，也不称无条件原始字节相同。这些限定与最终回执吻合。

## 证据核验及CI

独立解析25-2-crate-tests.log所有160个结果块，合计**1311 passed/0 failed/92 ignored**，与checks一致，ignored未并入passed；Windows原生最终日志5/0/0，WSL最终日志两块合计19通过（5 native+14 VM）。失败尝试和后续修复日志保留，不拿中间失败冒充最终成功。141个小证据文件摘要列于inventory，未独立重跑八crate全套或重建旧commit基线。>1MiB生成物已迁G:/XiaoArchive，未逐个取回验证；本轮证据可信度为“源实现+日志/摘要+专项独立执行”，非所有二进制再次执行证明。

网页工具无法访问两run页面，改用已认证gh只读API核验：workspace49577309145、maintenance49577309262结论均success，headSha均2bdfeedf；maintenance六job全部success，含macOS通用Native differential。小JSON留[workspace](logs/workspace.json)/[maintenance](logs/maintenance.json)。这证明CI状态，不证明所有ignored25专用原生测试已运行；workflow未见显式label_fhook的--ignored调用。没有下载全run日志或artifacts给25专用macOS逐项对账，不能把通用job名外推25专项5/5。

UseDocs labels.md frontmatter仍draft，无新模块registry注册；Windows/WSL示例与代码块一致测试通过，未把相邻verified索引替专项页背书。文档macOS待验口径仍属实；CI修复回执末尾“尚需重跑”的历史句应结合本轮API结果阅读，不能据旧句称当前CI仍失败。

## Findings与合入建议

**F25-01 / medium / 验收证据阻断**：冻结三平台要求尚缺25专项macOS原生O0–O3/入口原子/模块/内联/溢出/无标基线与线程执行。可达条件：将通用maintenance macOS绿视作25完整支持并合入签收。复现检查：5个label_fhook_native测试带ignore；CI没有显式该target --ignored；本轮也未执行它们。影响为缺平台语义和默认关闭证明，并非确认macOS实现错误。补受控macOS专项测试、逐项日志与工具/HEAD身份后方可关闭完整验收阻断。

**F25-02 / medium / macOS测试入口适配缺口**：label_fhook_native.rs:24对非Windows统一选linux-baseline。若直接在macOS执行native_default_off_baseline，会读Linux IR/identity/工具指纹，不能作为平台正确基线，且会向既有entry写产物。当前未执行不构成产品bug；需要独立macOS基线目录/相同平台旧commit捕获方案，禁止设置capture覆盖Linux证据来“过测”。Linux POSIX归档基线可作为候选公共fixture，仍必须实际macOS运行验证。此项阻断三平台默认关闭签收。

**F25-03 / low / 测试隔离局限**：默认关闭归档测试使用固定/tmp项目和仅PID区分cache路径，未在开始保证cache为空，项目目录也不独占/不清理；本轮初次通过，不能据此断言并发重复CI或异常中断后仍独立。可达条件：同宿主并行两个checkout运行同名固定fixture。影响主要为基线测试干扰/假失败，不是已证产品缓存错误。建议串行锁/独占受控固定路径策略，并明确清理自建文件，保持输入identity可复现。非单独产品合入阻断。

未发现本轮确定的高危只读/私有泄露、计数回绕或标调用语义改变；这不等于证明所有安全路径。保持draft，Windows/WSL有限结果可签为该范围技术验证；25完整签收/verified提升/全平台支持合入仍受F25-01/02阻断。若必须提前集成，需维护者具名接受这些平台/测试缺口，按restricted功能跟踪；本复审不作此接受。建议先补macOS专属基线与显式专项CI，再做更广字节/诊断span/调用形态与压力回归。
