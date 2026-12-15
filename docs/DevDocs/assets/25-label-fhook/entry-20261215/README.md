# 25-1A 双形态标与 moni/freq 前端回执

基线：`78430023`，分支 `codex/25-label-fhook`。验证平台 Windows；构建/测试均限制 `-j 2`，不运行全 workspace。前端全测试、受影响五 crate Clippy、24 driver 定向回归、文档/UseDocs/布局和覆盖率均已验证；最后汇总见下表。工具版本：rustc/cargo 1.96.0，Bun 1.4.5。

## 实施范围

- 通用描述表定义 moni/freq 双形态、目标域、变量类型/只读/初值、可见性和入口原子操作元数据；本轮仅保存元数据。
- lexer 原位识别标，合法命名标透明于连续邻接链；parser 将命名标绑定当前模块/表的唯一函数声明。
- `\#moni` / `\#freq` 专用 token，AST Name 叶节点提供结构化 `MonitorReference` 访问；类型结果保留模块、声明 span、族的绑定。
- moni 为 bool、freq 为 int；同族重复、非法参数/路径、未标/歧义、只读写和表私有访问有独立诊断与测试。24 过滤与 nochak 保护规则保留。

## 与旧 wip 的关系

读取并参考了 `wip/25-1a-partial` 的空括号-only 前端接线，没有合并或切换该分支。复用了可用的 token/类型/i18n 接线，重做双形态解析与描述表，补齐 freq、当前域命名绑定、表尾/EOF、歧义声明和写绑定槽。旧分支的单一 monitor 布尔字段已改为声明对应族集合；不把 wip 原有未完成验证当成本次证据。

## 只读写位置清点

现有直接赋值及十种赋值/复合运算符（`=`、`+=`、`-=`、`*=`、`/=`、`//=`、`%=`、`**=`、`&=`、`^=`），分组、成员根、选择器根写目标均报 004。类型/const 声明、参数/循环/catch 的名称绑定槽同样禁止使用监视 token。普通值传参、索引内引用属于读取。当前语言没有 ref/out 参数、可写借用和解构赋值语法，未新增这些语法。

## 诊断与 24 关系

| 编号 | message id | 位置 |
| --- | --- | --- |
| `X25-LABEL-FHOOK-001` | `x25.label.fhook.invalid_target` | 命名标自身或失效链最后一标 |
| `X25-LABEL-FHOOK-002` | `x25.label.fhook.duplicate` | 同函数同族第二个及以后标 |
| `X25-LABEL-FHOOK-003` | `x25.label.fhook.unresolved_reference` | 完整引用 |
| `X25-LABEL-FHOOK-004` | `x25.label.fhook.read_only` | 写目标/绑定名称 |
| `X25-LABEL-FHOOK-005` | `x25.label.fhook.invalid_reference` | 非法已注册标参数或引用 |

中英文 i18n 均注册并测试；私有方法复用 `X05-TYPE-003`。X25 不被 ignore/expect/nochak 过滤或满足 expect。24 既有两个断言按有意扩展调整：连续标共同绑定后，第一条不再产生无目标；expect 命中/过滤类别/最小节点/nochak 语义不变。

## 支持矩阵与未实施

本地模块顶层函数、本模块表方法、表内本表/`..` 模块锚点可解析；导入函数复用现有完整接口/别名和导出检查，未暴露跨模块表方法声明的接口按 003 拒绝。没有新增模块语义。`xiao-driver/frontend.rs` 仅保留导入接口中的标集合；`xiao-ir/lower.rs` 唯一变化是空类型结果构造器补一个空映射，未实现执行 lowering。

25-1B 尚未实施：VM/TAC/LLVM 原子初始化/入口置位/计数、归档与缓存身份及版本审计、默认关闭正式产物字节比较、多线程和三平台真实执行。freq 的 int 溢出必须沿用现有语义，执行策略仍待 25-1B 审计。不宣称这些能力完成。

## 原始证据

- [前端全部测试](frontend-tests.log)：`cargo test --manifest-path core/rust/Cargo.toml -p xiao-syntax -p xiao-types -p xiao-i18n -j 2`。
- [Clippy](clippy.log)：syntax/types/i18n/driver/ir 五 crate `--all-targets -j 2 -- -D warnings`。
- [24 driver 回归](24-driver-tests.log)：`cargo test --manifest-path core/rust/Cargo.toml -p xiao-driver --test type_directives -j 2`。
- [文档](docs.log)、[UseDocs](usedocs.log)、[布局](layout.log)：`bun tools/repo-check/src/cli.ts docs|usedocs|layout`。


## 验证结果

| 检查 | 结果 |
| --- | --- |
| syntax/types/i18n 全测试 | 346 项通过，0 失败；包含 24 全量原有语法/类型测试、两族新增词法/绑定/类型用例，原始结果见 frontend-tests.log |
| 25 新增定向用例 | 词法/parser 7 项、类型 15 项通过，i18n 另有五键中英文注册测试 |
| 24 driver | 12 通过、1 ignored；ignored 为真实原生执行，需 XIAO_CLANG/LLVM_AS/LLC/RUNTIME_LIBRARY。VM、JSON、前端拒绝、并发保护、归档重放等通过 |
| Clippy | 受影响 syntax/types/i18n/driver/ir，`--all-targets -j 2 -- -D warnings` 通过 |
| 格式 | 受影响五 crate `cargo fmt -- --check` 通过 |
| 文档、UseDocs、布局 | 通过；README 链接在回执创建后复检 |
| 文档覆盖率 | 通过，总体约 90.56%，公共 API 100%；日志保留仓库既有缺代码文档警告 |

补充原始日志：[新增边界用例](additional-tests.log)、[格式检查](fmt.log)、[文档覆盖率](coverage.log)。原始全文和最终测试统计保存在 [checks.json](checks.json)。所有产出仅本地工作区；未 commit/push，未切换/修改其他分支。


## 25-1B-1：VM、字节码与归档

基线 `91fb71a4`。本轮状态和测试统计见 [b1-checks.json](b1-checks.json)；验证仍仅 Windows，命令限制 `-j 2`。本节覆盖旧文中“25-1B 全部未实施”的历史状态：**VM/字节码/归档已接入，LLVM 原生 25-1B-2 尚未实施**。

### 表示、版本与身份

- IR 保存可省略的 `hooks` / `hook_reads`，按声明 span、模块及族绑定；不扫描引用字符串。
- TAC 追加 opcode 51 HookEnter、52 HookRead，族载荷固定 0 moni/1 freq；不增加旧程序布局字段。51 同时是声明/入口更新标记，VM 在模块用户代码前扫描并初始化零值；执行到参数检查之后的入口前缀时更新。
- 验证器检查族/结果类型/声明目标/重复及入口位置，禁止回跳入口。编码和解码共用校验；无可写监视指令。
- 不变更 Runtime ABI、限额、错误码、intrinsic registry、`.xiaoc`/`.xar` 格式。保留旧编号和格式，旧 decoder 未知 opcode 分支拒绝 51/52；新 decoder 可读旧产物。没有用可忽略的可选段承载必须执行的语义。
- 归档缓存键本来包含 IR 和 source_digest；非空标元数据及新指令改变有标 request key/对象摘要/归档身份。无标路径不增加字段或指令。

### VM 与并发

原子槽按（模块身份、函数声明 span、族）映射，每 VM 根运行独立；线程/任务子 VM 共享 Arc 原子槽，不按表实例分配。直接/方法/递归/函数值/模块调用均进入被调函数入口。普通值参数绑定失败时不更新；进入后 return/错误不回滚。模块切换复用现有 import_identity，读取不需要源码重解析。

moni 为 relaxed store/load，freq 为 relaxed checked-CAS（fetch_update）。现有 int 为 i64 checked_add，溢出沿用 numeric_overflow 且不写回绕值；直接 atomic fetch_add 会回绕，故不能使用其裸宿主语义。8 线程各 10,000 次更新测试精确得到 80,000；真实 spawn/submit 也检查共享计数。该标不建立其他数据的内存顺序保证。

### 默认关闭证据

修改执行代码之前，已在 `91fb71a4` 保存普通函数和表方法两组 IR JSON、TAC Debug、编码字节、`.xiaoc`、`.xar` 和缓存索引字节：[捕获日志](b1-baseline-capture.log)、[SHA256 清单](b1-baseline-manifest.json)、[基线说明](b1-baseline/README.md)，[最终基线比较](b1-baseline-final.log)。测试没有重新捕获开关，必须逐字节匹配；归档使用新临时缓存，避免旧缓存命中。普通 token/AST/类型代码本批未改；24/25-1A 回归继续验证其行为。旧基线归档在新执行器继续重放。

### 证据与边界

- [VM/归档与 24 driver](b1-vm-tests.log)：直接/递归/函数值、表方法/反引号、两个表实例、模块导入及无源码重放、提前返回与错误、参数拒绝、线程/任务、O0–O3、双编码宽度、损坏/未知族拒绝、默认关闭基线。
- [受影响 crate 全测试](b1-crate-tests-final.log)：IR/bytecode/VM/XAR；[初轮日志](b1-crate-tests.log)保留曾发生的 rustdoc E0460 依赖版本不一致，最终稳定源码顺序重跑另记。
- [Clippy](b1-clippy.log)、[前端回归](b1-frontend-tests.log)、[fmt](b1-fmt.log)、[文档](b1-docs.log)、[UseDocs](b1-usedocs.log)、[布局](b1-layout.log)、[覆盖率](b1-coverage.log)。

未覆盖/待办：LLVM 不消费新标 IR，原生路径不得宣称支持；原子 LLVM IR、内联/优化与三平台真实执行留 25-1B-2。跨模块表方法仍受现有前端接口限制；不扩展该语义。旧 decoder 的拒绝依据为基线源码的 UnknownOpcode 白名单（未另启动旧执行器进程）；基线旧归档的新端读取有实际测试。更大规模/更多平台的并发压力未执行。

自动审批审查拒绝了本批测试临时项目/缓存目录清理（返回 blocked by policy），因此本批早期生成的 b1-run-project、b1-module-project 与 b1-baseline 下两个 *-project 目录保留；它们不是运行时持久化语义。没有 commit/push 或发布。

缓存比较说明：缓存 request key 的历史输入包含项目路径；测试固定与捕获时相同的源码路径，只将 cache_root 换为空目录。不同路径的索引差异不能用来判定默认关闭回归。


### 25-1B-1 最终结果（Windows）

| 检查 | 结果 |
| --- | --- |
| IR/bytecode/VM/XAR 全测试 | 257 通过，0 失败，含 80,000 次原子更新/溢出及归档损坏回归；最终 doctest 通过 |
| 25-1A 前端全测试 | 346 通过，0 失败 |
| VM/归档/24 driver | 23 通过，1 ignored；ignored 是既有真实原生执行测试（需 LLVM/Runtime 环境） |
| 最终无标基线 | 1 测试通过，两组 IR/TAC/编码/xiaoc/xar/缓存索引逐字节一致；旧归档继续实际重放 |
| Clippy / fmt | 受影响 crate，`-j 2` / `-D warnings` 通过 |
| docs / usedocs / layout | 通过 |
| 代码文档覆盖率 | 总体 90.57%，公共 API 100%，通过；既有警告保留原日志 |

所有执行层证据仅 Windows VM，本轮未提供 Linux/macOS 或 LLVM 原生运行证据。版本策略无新增待裁定项；原生原子/优化/内联及平台证据继续由 25-1B-2 完成。


## 25-1B 修正 1：标的调用透明性与模块初始化

删除 `call_arguments.rs` 中仅在检测到 HookEnter 时执行的 `marked` 参数预校验整块。该分支重复了原绑定循环，并可能把既有默认参数、变长参数、关键字与动态数值调用变成“标函数更严格”；修正后此文件与 `91fb71a4` 的原绑定实现完全一致。只保留既有绑定/检查路径，不为标新增调用拒绝规则。

入口时机：`Vm::execute` 先调用原 `bind_arguments`，成功后才运行函数 entry block；lowerer 先发作用域元指令及原有形参 RuntimeCheck，再发连续 HookEnter，随后才降低用户函数体。已有请求句柄绑定错误、调用深度拒绝发生于更新之前；return/函数体错误之后不撤销计数。频率溢出仍为 checked i64 CAS，不提交回绕值。

验证与优化审计：HookEnter 必须位于 entry block 的入口前缀，只允许前置作用域元指令及针对形参的原有 Check；HookEnter 之后插入 Check/作用域指令再出现另一 HookEnter 不合法。拒绝普通指令前移更新、重复更新、控制流（含 Check 失败边）回跳入口；生产验证另把 TAC 更新集合与来源 IR 标声明对账，防止整组更新被错误删除。当前标准 TAC Pass 只有常量池合并、冗余 Move 删除、跳转简化、不可达块删除、槽重排，没有指令移动/内联或通用值 DCE；冗余 Move 删除只匹配 Move，HookEnter/HookRead 不匹配。不可达块可按既有规则删除，已注册函数入口不可删除；checked pipeline 对声明缺失再次拒绝。O0–O3 测试比较实际保留的两种 Hook 指令。liveness 中 HookRead 的 dst 进入 defs，HookEnter 无寄存器；双宽度编码往返及损坏拒绝继续回归。

跨模块 `read_hook` 删除了“只调用 loader.load 而不执行模块代码”的独立通道，改为现有 `initialize_module` 并读取 session 中的程序。未初始化模块先执行既有初始化，初始化中调用函数后的状态可见；初始化一次后重复读取不重复加载；初始化失败原样传播。当前模块内读取仍直接访问在模块执行前建立的零值槽，不再次初始化本模块。本次没有新增模块加载语义。

透明性测试对默认参数、关键字参数、varargs、kwargs、数值提升/动态错误比较加标与不加标：输出和生产接受/拒绝一致。已有生产 TAC 验证器对部分变长/隐式数值调用的拒绝不在本次修复范围，测试显式比较其接受状态，并通过直接 VM 单独验证原绑定器行为；没有将这种既有拒绝宣称为新支持。递归/函数值/方法/跨模块/多实例/线程/归档测试继续保留。新模块测试直接构造已验证族读取，检查读取前未初始化的模块会执行初始化、计入初始化函数调用且只执行一次；失败模块则不返回假初值。

最终命令与统计见 [修正检查摘要](b1-fix1-checks.json)，原始日志：[VM/driver](b1-fix1-vm.log)、[受影响 crate](b1-fix1-crates-final.log)、[Clippy](b1-fix1-clippy.log)、[fmt](b1-fix1-fmt.log)、[文档](b1-fix1-docs.log)。未 commit/push；LLVM 25-1B-2 仍未实施。


### 修正 1 最终验证（Windows，`-j 2`）

- bytecode/VM/XAR 全测试（含 doctest）通过，精确总数见 b1-fix1-checks.json。
- driver 修正测试 13 项通过；24 driver 12 项通过、1 项既有原生环境 ignored；无标字节基线 1 项通过。
- 受影响四 crate 的 Clippy `--all-targets -D warnings`、fmt、docs/usedocs/layout 均通过。
- 代码文档覆盖率总体 90.54%，公共 API 100%，通过。
- 最终 `git diff HEAD -- call_arguments.rs` 为空，确认参数绑定器恢复基线；没有 commit/push。
- 补充验证要求：来源 IR 的形参 span 对账禁止把原有参数 Check 移到整组 HookEnter 后；函数体内用户 Check 不受影响。
