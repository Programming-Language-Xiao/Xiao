# 正则 Runtime 内核

## 职责

实现冻结的 Unicode 方言、PikeVM 匹配和有界替换。编译结果用线程内强句柄持有，运行控制由调用方通过安全点提供。 [冻结契约](../../../../../../docs/DevDocs/20o-b6-0-freeze.md#三regex)

## 结构

- [mod.rs](mod.rs) 定义句柄、匹配入口、工作量预扣和标量区间转换。
- [pattern.rs](pattern.rs) 按 AST 前序接纳方言，编译查找和绝对锚定的两份 Thompson NFA。
- [replacement.rs](replacement.rs) 校验模板，在原始文本的上下文中搜索和流式复制。
- [tests.rs](tests.rs) 回放冻结边界、Unicode 语义和中断测试。

## 验证

运行 `cargo test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib regex::tests`。

## 工程期

B6A 交付 Rust Runtime 运算。B6C 接入语言签名、VM 和原生 ABI。
