# `xiao-runtime/src/json_value`

此目录实现 JSON 和 TOML 共用的六种不可变值及两种格式的内存文本解析与写出。
`JsonValue` 是由单个 Runtime 线程持有的句柄，数组和表的更新交付新根，读取子值时交付独立的强引用。

## 文件与冻结契约

| 文件 | 职责 | 对应的 B4-0 契约 |
| --- | --- | --- |
| [mod.rs](mod.rs) | 定义六种值形状、构造与访问操作、不可变更新、显式相等和展开配额。 | 第二节的共享值与公开签名，第五节的限额和原子性。 |
| [parser.rs](parser.rs) | 校验字节入口的 UTF-8，解析单个 JSON 根值，按解码后的键检查重复，按原文保存数字 token。 | 第三节的 JSON 输入语法，第五节的错误位置和检查顺序。 |
| [writer.rs](writer.rs) | 写出紧凑 JSON，保留数组顺序与数字拼写，按解码后的 UTF-8 字节升序输出表键。 | 第三节的确定性 JSON 输出，第五节的输出限额和原子性交付。 |
| [tests.rs](tests.rs) | 验证语法、错误身份与优先级、限额边界、别名生命周期及失败后的重试。 | 第五节的代表验收向量和第六节的实施验收。 |
| [toml_scan.rs](toml_scan.rs) | 检查容器深度、点分路径和数字原文长度，统计源结构项并定位超限字符串。 | 第五节的 TOML 预扫描和第八节的中间预算。 |
| [toml_parser.rs](toml_parser.rs) | 检查宿主调用前后的运行控制，按源序复核共享树配额并构建值。 | 第四节的 TOML 映射，第五节的错误顺序和第八节的安全点。 |
| [toml_writer.rs](toml_writer.rs) | 检查共享值的可表示性，按键序输出确定性 TOML。 | 第四节的跨格式规则和第五节的输出限额。 |
| [toml_tests.rs](toml_tests.rs) · [toml_memory_tests.rs](toml_memory_tests.rs) | 验证 TOML 错误、两种格式往返、安全点和分配峰值。 | 第五节的验收向量和第八节的资源约束。 |

深度按路径上的容器层数计算，节点和载荷按共享子树在展开值中的每次出现计费。
解析、更新和写出在最终运行控制检查点成功后一次性交付。`Failure::Runtime` 携带数据或资源错误，
`Failure::Interrupted` 原样传回运行控制回调给出的中断值。
[B4-0 冻结契约](../../../../../../docs/DevDocs/20o-b4-0-freeze.md) · [机器契约](../../../../../../docs/DevDocs/assets/20o-b4/entry-20261201-b4-0/freeze.json)

## 工程期

B4A 建立共享值与 JSON 实现，B4B 接入同一值树的 TOML 1.0 子集，B4C 接入语言类型和 VM、LLVM、C ABI 等载体。
