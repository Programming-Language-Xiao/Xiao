# `xiao-runtime-abi`

## ABI 1.23

B6C 追加 `RegexProgram = 23` 与 12 个借读值槽调用。正则程序在创建它的 Runtime 线程内持有。调用者持有输入槽，成功后拥有独立输出槽中的结果。错误保留输出原值。状态 0 为成功，1 为指针为空或未对齐，2 为槽重叠或结构非法，3 为无效句柄，6 为挂起的可恢复错误，8 为根运行中断或内部致命错误。 [ABI 声明](src/native_tools.rs)

## ABI 1.22

B5C 追加 `Decimal = 20`、`Fraction = 21`、`RandomState = 22` 三个线程局部强句柄标签，以及 35 个值槽入口。输入槽按声明顺序借读。成功替换独立且已初始化的输出槽，失败时调用者继续拥有原值。状态 0 表示成功，1 表示槽指针为空或未对齐，2 表示槽重叠或标签结构无效，3 表示无效句柄。状态 6 对应挂起的 Runtime 错误，8 对应根运行中断或内部致命错误。显式随机种子使用 `xiao_runtime_random_seed_value`，选择器继续使用其既有一元入口。 [数值 ABI 声明](src/numeric_values.rs)

## ABI 1.21

B4C 追加 `XiaoValueTag::JsonValue = 19` 和 JSON/TOML 的 26 个值槽调用、两个 UTF-8 字节解析入口。值由当前 Runtime 线程持有。输入槽借读，独立且已初始化的输出槽只在成功时替换，随后由调用者释放。狭义 ABI 状态及错误位置由既有挂起错误桥接交付。 [ABI 声明](src/data.rs)

## ABI 1.20

B3-1 使用 ABI 1.20、生成器 23 和标准库接口 1，激活 time 原语 49～52。两种取钟和
`sleep` 检查 `clock` 位。`format_utc` 只读取输入。四个入口借读 `const XiaoValue*`，有返回值的
入口在成功时替换独立且已初始化的 `out` 槽，失败保持原值。`sleep` 省略 `out`。末尾参数统一为
`capabilities: u64`，沿用 0/1/2/3/6/8 状态。环境位 7 已登记，旧请求省略能力掩码时仍使用 `0x7f`。

B3-2 增加 `xiao_runtime_args_program_name(out, capabilities)` 和 `xiao_runtime_args_argv(out, capabilities)`。两个入口检查 `process` 位，成功替换调用方已初始化的拥有槽，失败保留原值。嵌入入口省略快照时分别交付空字符串和新空数组。[实施进度](../../../../docs/DevDocs/20o-b3-2-args-cli-implementation-plan.md)

## 目录职责

本 crate 保存 Xiao 原生程序与 Rust Runtime 之间的稳定 C ABI 契约。公开层只使用固定宽度
标量、长度参数和不透明句柄，不暴露 `xiao-runtime` 的 Rust 枚举、引用计数对象或容器布局。

## 工程期

10B 已接入 tagged value、强/弱句柄、字符串、数组、元组、字典、集合和表描述符入口；
20D 追加 `XiaoValueTag::ExternalResource = 17`，由 Runtime 盒子承载 `file`/`directory`/`process` 资源种类。
22D 内部原生路径追加 `XiaoValueTag::Concurrency = 18`、`XiaoConcurrencyKind`、不透明并发句柄和线程 trampoline C ABI；并发盒子仍由 Runtime 管理，不暴露 Rust 类型布局。此入口供 LLVM 内部差分使用，22E 再冻结原生产物 required-feature/元数据语义。
20AB 新增 `xiao_runtime_print_values` 与 `xiao_runtime_input` 输出/输入入口；10T 追加表方法与确定性随机种子入口；20D-能力上下文追加带能力掩码的
`xiao_runtime_print_values_with_capabilities` 与 `xiao_runtime_input_with_capabilities`，
该阶段 ABI 为 1.18。1.14 接入文件/目录 API，1.15 新增带能力的
`xiao_runtime_process_spawn_with_capabilities`、`xiao_runtime_process_wait_with_capabilities`、
`xiao_runtime_process_close_with_capabilities`；仍只借用 `XiaoValue`，返回拥有值或 i32 状态。
process 不新增值标签，也不暴露宿主 Child/进程句柄。改变布局或所有权契约必须升主版本。

1.16 扩展既有 `xiao_runtime_dynamic_check` 的检查语义：
`resource_type:<kind>` 校验单个资源，`resource_array:<kind>` 和
`resource_dictionary:<kind>` 分别校验资源可变参数的所有元素或值。
`kind` 为 `file`、`directory`、`process` 或 `resource`；其中 `resource` 只接受文件/目录。
关闭不改变资源种类；检查只读内存，不执行宿主操作或要求能力。没有新增 ABI 符号或值标签。
旧 Runtime 会忽略未知检查，因此 required 1.16 / actual 1.15 必须在执行前拒绝；
旧产物仍可使用 1.16 Runtime。

1.18（20O-B1-FIX-B）新增 `xiao_runtime_error_code(const XiaoValue*, XiaoAbiBytes*)`。
getter 只借读指定错误对象的 UTF-8 code，不分配、不 retain/release、不触碰挂起槽；
状态 0/1/2/3 分别为成功、空入口指针、非 Error 标签、无效错误句柄，失败保持 out 不变。
调用方必须保持输入强引用到复制结束。低层 C ABI 仍接受兼容旧次版本；当前产物的精确
1.18 要求另由 `.xiaoc`/`.xar`/原生校验器检查，不把这两种兼容关系混同。

**旧的两个无掩码入口只供兼容**：`xiao_runtime_print_values` 与 `xiao_runtime_input`
等价于按 `KNOWN_CAPABILITY_MASK` 授权输出和输入，供既有 C 调用兼容。
**新调用点必须使用带能力掩码的入口**；代码生成器只发射带掩码的符号，
`xiao-codegen-llvm/tests/n0_b_dynamic.rs` 有断言守着这一点。
这两个兼容入口的移除或收紧需要升主版本。

异常对象与异常展开仍属于 N0-C。

B3 cmath 实现阶段曾追加15个`xiao_runtime_cmath_*`入口，参数和返回遵守F-5的借读输入、拥有out及状态表。
纯float成功路径不分配数值载荷；结构错误1/2/3保留out与挂起槽，类型002或数学009使用状态6。
该段描述 ABI 1.18/生成器 21 的 cmath 内部实现历史。B4-3 的 LLVM lowering 文本变化时将生成器升至21，ABI布局未变；后续 B5 矩阵只升级ABI。当前 Runtime ABI 版本见本节开头。不能只凭ABI版本号混用Runtime，必须核对生成器和Runtime内容身份。
类型/IR/VM/LLVM和`std.cmath`的语言调用留B4，教程与registry继续planned。

## 允许与禁止依赖

当前不依赖任何工作区 crate，也不反向依赖 LLVM 后端。后续 Runtime 实现可以实现这些 ABI
入口，但不得把内部布局写入本 crate 的公开类型。

10T 新增独立 `XiaoTableDescriptorV2`、注册式方法回调与值指针字段入口，旧描述符仍为 40 字节。
新描述符 88 字节、方法项 56 字节；回调返回 i32 状态，receiver/参数借用、结果指针转移所有权。

B2历史快照追加`xiao_runtime_lfloat_divide`的四个借用输入与拥有输出槽声明，成功替换、失败保持out；仅激活intrinsic33，固定于ABI1.18/生成器20。B4-3按已授权版本裁定将LLVM生成器升至21、ABI仍为1.18，仅供内部验证，不将旧快照或当前过渡快照作为公共发布产物。
