# `xiao-codegen-llvm/src`

`arguments.rs` 为静态与动态降低提供固定参数绑定计划；表达式求值仍由各降低器按源码顺序
执行，只在调用前排列已求值实参。版本 17 为命名调用的缓存指纹，与 ABI 次版本分开维护。

版本 18 修正动态精确路径的负数字面量，防止 IR 文本和 negative 标志重复反转。

版本 19 按真实模块绑定选择导入及模块内函数调用，避免 math/statistics 等同名入口错绑。

版本21为B4-3的Runtime cmath ABI调用及Float `**`共核；Runtime ABI仍为1.18，sfloat幂保留`llvm.pow.f32`。

22E 的 `native_metadata.rs` / `native_metadata_sections.rs` / `native_metadata_tests.rs`
保存公开并发产物的有界编解码、ELF/PE/Mach-O 专用节读取与拒绝回归。构建后从真实文件
重新读取并校验 ABI、最小位集、目标和标准库身份；不执行入口，也不使用外部解析命令。

放置 N0-A LLVM 文本降低、N0-B 动态 Runtime ABI 降低、22D 同源 IR 并发计划与 trampoline
发射、规范化目标描述、显式工具链驱动和
原生运行观察接口。后端只消费 `xiao-ir`，不把 Rust Runtime 内部布局当作 ABI；稳定 ABI
由同级的 `xiao-runtime-abi` crate 提供。优化、诊断窗口和 CLI 仍属于后续阶段。

`ir.rs` 是静态标量降低器，不能依赖 `dynamic.rs`；`dynamic.rs` 是动态降低门面，职责实现
位于 `dynamic/`，详细边界见 `dynamic/README.md`。`text.rs` 提供 `escape_llvm` 和
`stable_hash` 的 crate 级单一来源，静态和动态路径共同消费；`dynamic_architecture_tests.rs`
锁定模块登记、依赖方向和门面不回流实现。


25-1B-2：`hooks.rs` 共用声明槽符号和 relaxed 原子更新模板，静态/动态路径按 hooks/hook_reads 身份读取；freq CAS 复用既有溢出错误。Windows/WSL 实测与未收口门禁见 25 回执，macOS 待 CI。
