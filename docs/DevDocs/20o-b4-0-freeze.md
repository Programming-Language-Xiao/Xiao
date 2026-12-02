# 20O-B4-0 JSON/TOML 探测与冻结契约

> **状态（2026-12-01）**　D-7 和入口基线已核对。下列精确契约是提交中枢签收的冻结稿。B4 产品批未启动。[B4 规划](20o-b4-json-toml-plan.md) · [冻结表](assets/20o-b4/entry-20261201-b4-0/freeze.json) · [回执](assets/20o-b4/entry-20261201-b4-0/closeout.json)

## 一、基线与探测

B3 交接在 `6158e30a` 收口，六个模块均为 `verified`，交接与 closeout 均为 `passed`，交接时 `b4_started=false`。本批检出 `bbd6cb63` 相对该提交只有 B3 文档补记。有效版本身份为 Runtime ABI 1.20、生成器 28、标准库接口 1、归档索引 1.1。[B3 交接单](assets/20o-b3/entry-20261201-b3-7/b4-handoff.json) · [源码、树和两份锁文件核对](assets/20o-b4/entry-20261201-b4-0/logs/baseline.log)

| 探测面 | 宿主观察 | 对冻结的影响 |
| --- | --- | --- |
| 现有边界 | `serde_json 1.0.151` 用于包管理/JCS、配置、锁、归档、诊断、运行载体和测试工具。`xiao-standard-library` 提供官方模块身份及源码根，`stdlib/` 与 registry 均无 JSON/TOML 入口。两份产品锁均无 TOML 解析依赖 | JSON 产品入口需要独立的有界语义层。包管理 JCS 的 I-JSON 安全整数和 UTF-16 排序保持其原有协议约定 |
| JSON 宿主数字 | 默认带 `float_roundtrip` 的 `Value` 会舍入长小数，超出整数表示范围后可落入浮点，`1e309` 报错，`1e-9999` 得到零。独立探测的 `arbitrary_precision` 保留了长小数，却重写指数与 `-0`，还能将探针里的普通键 `$serde_json::private::Number` 读成数字 | 逐字保存已验证的数字 token。现有工作区的 serde 特性组合维持原协议用法 |
| JSON 宿主结构 | 默认和扩展 `Value` 都用后值覆盖重复键，包括解码后相同的键。`RawValue` 保留了原文，也通过了单独高代理的样本。JSON 数组深度 127 通过，128 触发宿主递归限制。两类大文档和超额字符串没有触发拟定的 B4 限额 | 键冲突、字符验证、深度、节点和配额由 B4 的扫描和构造层执行 |
| TOML 候选 | `toml_edit 0.22.27` 的 `ImDocument` 能保留值的源范围，支持表、点分键、表数组，拒绝探测的重复键、表冲突、1.1 短时间和多行内联表。接受文首 BOM、四种日期时间、非有限字面量，日期时间小数探针截到纳秒。测试中的数组 79 层通过、80 层被拒。宿主 `TomlError` 提供 span 和消息 | 冻结 TOML 1.0 子集、独立配额和稳定的错误身份。通过源范围读取十进制浮点拼写。域拒绝不依赖宿主消息文本 |
| 编码与宿主副作用 | 输入与语料全部来自内存。JSON 宿主解析器拒绝不合法 UTF-8。TOML 由 `str::from_utf8` 先行识别非法字节。CRLF、非法代理、Unicode 键和位置均有实测样本 | 源接口接收 `str`。字节入口验证 UTF-8。解析和序列化的宿主能力掩码为 0 |

按 Windows MSVC x64、Linux GNU x64、macOS ARM64 列证据，原生执行和交叉检查分别登记。这里的吞吐数据来自 Rust crate 探针。B4D 另验 Xiao VM、原生 O0/O3 和 Windows 产品 COFF。 [三目标记录、原始命令和回放方式](assets/20o-b4/entry-20261201-b4-0/README.md) · [包管理 JCS](../../core/rust/crates/xiao-package/src/jcs.rs) · [标准库源码边界](../../core/rust/crates/xiao-standard-library/src/lib.rs)

## 二、共享值与公开签名

`json_value` 是 D-7 的独立静态类型。`std.json`、`stdlib.json`、`std.toml`、`stdlib.toml` 的签名使用同一个类型，规范模块身份为 `stdlib.json`、`stdlib.toml`。值的六种形状为 `null`、`bool`、`number`、`string`、`array`、`table`，也是 `kind` 的全部返回字面量。类型域独立于公开 `dynamic`、B2 `lfloat`/`decimal` 和 B5 数值类型，首批仅通过文本读取和构造 number，算术、舍入、隐式数值转换及日期时间类型均延期。普通包通过显式官方模块导入调用接口。 [D-7](20o-official-library-program.md#五决策清单) · [20P](20p-day1-library-architecture.md)

所有参数必填。直接调用支持位置参数与同名参数。偏离下表的直接调用在源端报类型错误。以下数组索引均从 0 开始，范围为 `0 <= index < len`。删除数组项后后续索引左移。表键是任意 Unicode 标量字符串，允许空串，以解码后的 UTF-8 字节精确匹配、升序枚举。

| 模块 | 签名 | 成功语义 |
| --- | --- | --- |
| json | `parse(str text) -> json_value` | 解析单个 JSON 根值 |
| json | `stringify(json_value value) -> str` | 序列化任意值 |
| json | `new_null() -> json_value` | 创建 null |
| json | `new_bool(bool value) -> json_value` | 创建布尔值 |
| json | `new_number(str text) -> json_value` | 经完整 JSON 数字语法检查后保留原文，输入必须恰为一个数字 token |
| json | `new_string(str value) -> json_value` | 保存原标量序列 |
| json | `new_array() -> json_value` | 创建空数组 |
| json | `new_table() -> json_value` | 创建空表 |
| json | `kind(json_value value) -> str` | 查询形状 |
| json | `as_bool(json_value value) -> bool` | 读取布尔值 |
| json | `number_text(json_value value) -> str` | 读取存储的数字 token |
| json | `as_string(json_value value) -> str` | 读取字符串 |
| json | `array_len(json_value array) -> int` | 查询数组长度 |
| json | `array_get(json_value array, int index) -> json_value` | 读取对应元素 |
| json | `array_set(json_value array, int index, json_value value) -> json_value` | 替换现有位置 |
| json | `array_push(json_value array, json_value value) -> json_value` | 在尾部追加 |
| json | `array_remove(json_value array, int index) -> json_value` | 删除现有位置 |
| json | `table_len(json_value table) -> int` | 查询键数 |
| json | `table_has(json_value table, str key) -> bool` | 判断键是否存在，存在且值为 null 时返回 true |
| json | `table_get(json_value table, str key) -> json_value` | 读取对应值，缺失交付键错误 |
| json | `table_key_at(json_value table, int index) -> str` | 按键序读取键名 |
| json | `table_set(json_value table, str key, json_value value) -> json_value` | 插入或替换键值 |
| json | `table_remove(json_value table, str key) -> json_value` | 删除存在的键，缺失交付键错误 |
| json | `equal(json_value left, json_value right) -> bool` | 按下述规则比较 |
| toml | `parse(str text) -> json_value` | 解析 TOML 文档，交付表根 |
| toml | `stringify(json_value value) -> str` | 序列化可用 TOML 表示的表根 |

值不可变。函数借读入参，返回调用者拥有的值或字符串。读取子树可保留内部引用，修改交付新根。调用者持有的原根与其子值持续可读。内部共享按引用生命周期回收，配额按展开后的每个出现位置计费。实现须防止同 Runtime 线程之外的使用，分配、运行控制或校验失败时只释放本次暂存内容。

`equal` 比较形状及内容。空值相等，布尔按值比较，字符串和数字按存储字节比较，数组顺序敏感，表比较键集合及对应值。`1`、`1.0`、`1e0`、`-0` 各有独立拼写。公开面只提供显式相等和显式序列化。通用运算符 `==`/`!=`、哈希键、集合项和隐式显示均拒绝。首批允许在同 Runtime 线程的变量和静态函数签名中承载值。编译期值常量、载体内嵌值快照、容器类型参数、动态装箱、XCON 消息、跨线程任务和跨 Runtime 传值均延期。产物可以携带类型和执行指令，运行时值需在执行期创建。

## 三、JSON 语法与输出

- 采用 RFC 8259 的单根语法。根可以是任意六种形状，根前后只接受 U+0020、U+0009、U+000A 和 U+000D 四种空白。注释、尾逗号、额外根值、文首 BOM、形式不合法的字面量和 `NaN`/`Infinity` 均交付 `JSON_SYNTAX`。
- 整个数字 token 须匹配 `-?(0|[1-9][0-9]*)(\.[0-9]+)?([eE][+-]?[0-9]+)?`。首位 `+`、前导零、缺位小数及空指数均非法。JSON 范围由 token 字节上限决定，`1e309`、`1e-9999`、长整数、指数大小写和负零按原文本存储与输出。
- 字符串和键只接受双引号。支持 `\"`、`\\`、`\/`、`\b`、`\f`、`\n`、`\r`、`\t` 和四位十六进制 `\uXXXX`。U+0000～U+001F 须转义。代理只有在连续的转义高低代理对中才合法，解码成一个 Unicode 标量。保留键和字符串原始标量序列，跳过 NFC、大小写折叠等规范化。解码后同表重键交付 `JSON_DUPLICATE_KEY`，位置取第二个键的开引号。
- 输出为无缩进、无尾部换行的 UTF-8，表键按解码字节升序，数组保持顺序。固定短转义为 `\"`、`\\`、`\b`、`\f`、`\n`、`\r`、`\t`，其它 C0 用小写十六进制 `\u00xx`，斜杠和其它 Unicode 标量直接输出。数字原样输出。输出处在解析输入上限内时，`parse(stringify(value))` 按 `equal` 等于原值。

[RFC 8259](https://www.rfc-editor.org/rfc/rfc8259) · [宿主探测源码](assets/20o-b4/entry-20261201-b4-0/probe/src/main.rs)

## 四、TOML 子集与跨格式

| 项 | 冻结规则 |
| --- | --- |
| 语法 | TOML 1.0.0 子集。接收 UTF-8、LF/CRLF、空文档、注释、裸键与引用键、点分键、基本/字面/多行字符串、混合数组和数组尾逗号。文首 BOM、裸 CR、源文档内联表的尾逗号、内联表键值之间的裸换行，以及 1.1 独有语法交付 `TOML_SYNTAX`。多行字符串和数组内部遵循 1.0 的换行规则，多行字符串解码将 CRLF 归一为 LF |
| 结构 | 根是表，普通表与内联表均成为 `table`，`[[path]]` 成为按输入顺序排列的表数组。合法隐式父表可补显式表头。重复键和冲突均交付 `TOML_SYNTAX`，含解码后同名键、同表重开、标量转表、扩写内联表及数组和表数组互转。TOML 的同表数组连续追加按规范合法 |
| 整数 | 接收 1.0 有符号十进制和无符号拼写的 hex/octal/binary，按 1.0 放置下划线。值域为有符号 64 位，越界来源 `TOML_SYNTAX`。去掉进制、分隔符及正号后存十进制，整数 `-0` 存 `0` |
| 有限浮点 | 在 1.0 合法数字原文上去前置 `+` 和全部下划线，其余字节保留。将 IEEE 754 binary64 的有限性作为接纳判据，使用最近值、同距舍偶。合法次正规值可通过，非零有效数字舍入为有符号零时交付 `TOML_UNSUPPORTED_NUMBER`。宿主拒绝的浮点溢出归 `TOML_SYNTAX`。存储使用规范化的 token，保留精度与浮点拼写，含 `-0.0` |
| 非有限字面量 | 所有合法 `inf`/`nan` 及带号写法交付 `TOML_UNSUPPORTED_NUMBER` |
| 日期时间 | 本地日期、本地时间、本地日期时间和含偏移日期时间都交付 `TOML_UNSUPPORTED_DATETIME`。位置取 token 起点。产品不建立时区、偏移或截断后的时间对象。显式引号内的同样字符作为 `string`。畸形日期时间交付 `TOML_SYNTAX` |
| 共有表示 | TOML 已接纳的值均可直接用 `json.stringify`。JSON 转 TOML 要求表根。任意位置的 null、超出 i64 的整数 token、整数拼写 `-0`、超出浮点有限范围或非零舍入为零的 token 均交付 `TOML_UNREPRESENTABLE_VALUE`。字符串、键、布尔值、数组和表共享，数字按上述规则保持文本和整浮类别 |

TOML 输出按解码后的 UTF-8 键序，每个根键一行 `"key" = value` 加一个 LF，空表输出空串。所有键和字符串使用基本字符串。转义同 JSON 的短转义，剩余 C0 和 U+007F 使用小写 `\uXXXX`。嵌套表统一用内联表 `{"key" = value, "next" = value}`，数组分隔符为逗号加空格。空表/数组为 `{}`/`[]`。此输出保留值、数组顺序和已存数字原文。头部、注释、字面量引号风格等源排版属于被舍弃的输入信息。输出处在解析输入上限内时，`toml.parse(toml.stringify(value))` 按 `json.equal` 等于原值。 [TOML 1.0.0](https://toml.io/en/v1.0.0)

## 五、限额、错误与原子性

| 限额 | 含上限 | 上限加一的错误身份 |
| --- | ---: | --- |
| 输入 UTF-8 字节 | 1,048,576 | `DATA_INPUT_LIMIT_EXCEEDED` |
| 容器深度 | 64 | `DATA_DEPTH_LIMIT_EXCEEDED` |
| 展开后的值节点数 | 65,536 | `DATA_NODE_LIMIT_EXCEEDED` |
| 单字符串或单键解码后的 UTF-8 字节 | 262,144 | `DATA_STRING_LIMIT_EXCEEDED` |
| 单数值 token ASCII 字节 | 256 | `DATA_NUMBER_LIMIT_EXCEEDED` |
| 展开后的字符串、键和数字文本的 UTF-8 字节和 | 1,048,576 | `DATA_PAYLOAD_LIMIT_EXCEEDED` |
| 输出 UTF-8 字节 | 4,194,304 | `DATA_OUTPUT_LIMIT_EXCEEDED` |

深度数路径上的数组与表，容器根为 1，标量根为 0。JSON 根计一个节点，TOML 隐式表、表数组及其中的表也逐个计节点，键计入载荷。节点预算与载荷按共享子树的每次使用计数，字符串和键按解码字节计数。TOML 数字的原始 token（含符号、进制前缀、下划线）在读入时计数字限额，存储后的文本计载荷。输入含空白、注释和换行。构造及更新按将要交付的整个逻辑值检查配额，替换项先扣除旧键值与子树。表查询对传入键也检查单键限额。输出含转义、标点和换行，按写入字节计数。输出超过输入上限时，原样重新解析会得到输入限额错误。

| 错误身份 | 类别和触发 |
| --- | --- |
| `X04-TYPE-002` | 静态签名类型不符，执行前拒绝 |
| `X06-RUNTIME-002` | Runtime 类型或访问形状不符，`TypeError` |
| `X06-RUNTIME-014` / `X06-RUNTIME-015` | 索引负值/越界或缺键，复用容器 `TypeError` |
| `JSON_SYNTAX` / `JSON_DUPLICATE_KEY` | JSON 语法或同表重键，`TypeError` |
| `TOML_SYNTAX` | TOML 1.0 语法、重复/冲突、宿主拒绝的数值范围或畸形日期时间，`TypeError` |
| `TOML_UNSUPPORTED_DATETIME` / `TOML_UNSUPPORTED_NUMBER` | 合法的日期时间或不进入 B4 的数字，`TypeError` |
| `TOML_UNREPRESENTABLE_VALUE` | TOML 输出无法表示给定值，`TypeError` |
| `DATA_INVALID_UTF8` | 底层字节边界解码失败，`TypeError`，源级 `str` 已保证 UTF-8 |
| `DATA_*_LIMIT_EXCEEDED` / `X06-RUNTIME-011` | 上表各配额或受控分配失败，`ResourceError` |
| `X09-DRIVER-001` / `X09-DRIVER-002` | 根运行取消或截止，沿用全局控制，取消优先 |
| `X06-RUNTIME-010` | Runtime 拒绝跨线程传值，沿用 `ConcurrencyError` |

解析错误和构造数字语法错误的诊断参数为整数 `byte_offset`、`line`、`column`。偏移从 0 开始，行、列从 1 开始，列按 UTF-8 字节计且每遇 LF 重置。CRLF 包含一个 LF，EOF 的位置为输入字节数。UTF-8 失败指错误序列的首字节，文首 BOM 指 0。JSON 语法指第一个非法字节，非法转义指转义开头，EOF 截断指 EOF。TOML 句法/冲突使用锁定版宿主错误 span 的起点，缺 span 时用 EOF。B4 自己识别的 TOML 失败用相应 token 的首字节。全输入超额指第一个超额字节，树预算指触发的 token，字符串超额指首个越界标量的原文起点。已有 `error_code(Error value, /) -> str` 读取稳定身份，位置由 VM/原生诊断结构化交付。未捕获的值/类型/资源错误退出 3，静态类型失败退出 1，根运行控制退出 2。类型和错误码保持三平台一致。

1. 直接调用先做静态类型检查。运行入口按类型及形状、单次输入字节或操作参数、运行控制检查点、UTF-8、文首 BOM 的顺序执行。索引和键先检查形状，再检查输入范围，最后读取或复制子树。根取消在检查点先于截止。
2. JSON 按输入顺序消费。遇到容器先查深度，再计该节点。值的开始位置先计节点，已确认语法后检查本 token 的资源，再计总载荷。键解码时执行单键限额，然后测重键，再计载荷和处理冒号。提前触发的检查结束本次操作。
3. TOML 先通过识别字符串、注释和语法记号的有界预扫描，拦截语法嵌套、点分路径与数字长度越界。容器计入根表，点分/表头预算按路径生成的最小容器数检查。预扫描遇到无法继续识别的非法记号时将句法诊断交给解析层。宿主验证完句法和键冲突后，按来源位置顺序接纳值树，核对包含隐式表和表数组的实际深度、节点、单项和累计载荷，再校验数值及日期时间映射。重合时按上表限额行顺序决出该位置的错误。B4B 要证明有界预扫描和中间构建契合这些规则。
4. 构造/更新按深度、节点、单项、累计载荷检查将要交付的值。序列化先按表键序和索引序检查跨格式可表达性，再写入有界暂存输出。解析、更新、序列化通过最终运行控制检查点后一次交付。执行期间至少每 4,096 输入/输出字节或 1,024 节点检查一次已有运行控制，取先达到者。所有配额和错误在公开调用边界执行，失败释放本次临时状态。

能力掩码为 0。两个模块只处理内存文本和本 Runtime 的值。解析配额、运行控制、诊断和释放由同一 Rust 实现承接 VM 与 LLVM 调用，C ABI 使用 Runtime 所有的句柄与既有错误桥接。

| 代表验收向量 | 预期 |
| --- | --- |
| JSON `{"a":1,"\u0061":2}` | `JSON_DUPLICATE_KEY`，偏移 7、行 1、列 8 |
| JSON `["雪😀",?]` | `JSON_SYNTAX`，偏移 11、行 1、列 12。删去 `?]` 后 EOF 仍为偏移 11、列 12 |
| JSON 64/65 层数组，TOML 根表下 63/64 层数组 | 前者通过，后者 `DATA_DEPTH_LIMIT_EXCEEDED`，偏移分别为 64 和 65 |
| TOML `x={a=1, a=2}` | `TOML_SYNTAX`，锁定宿主 span 起点 3 |
| TOML `x = 2026-12-01` 与 `x = 1e-9999` | 分别 `TOML_UNSUPPORTED_DATETIME` 与 `TOML_UNSUPPORTED_NUMBER`，偏移均为 4 |
| TOML 输出 JSON 表 `{"x":-0}` 或 `{"x":null}` | `TOML_UNREPRESENTABLE_VALUE`，整次输出作废 |

## 六、实施与版本

| 批 | 对照原规划 | 交付及退出检查 |
| --- | --- | --- |
| B4A | B4-1 | 共享不可变值、完整 JSON 构造/访问/更新/序列化和错误/限额。先用内部 Rust 验证精确 token、所有配额边界、重键和别名 |
| B4B | B4-2 | TOML 1.0 子集和同一值树。核对源 span、双格式转换、配额在分配中的约束及三平台宿主向量 |
| B4C | B4-3 | 接通类型、IR/TAC、VM、LLVM、C ABI 和产物指纹，双导入、移除、导出、普通包隔离、载体拒绝与回收。按交接复核 B1 双精确和 28 守卫，计划里的 17 项与 B3 已复核的 18 项资源先绑定实际名单 |
| B4D | B4-4 | 两教程与黄金的 VM、原生 O0/O3 精确执行。三平台等价、产品级 COFF、功能/资源/性能、工程门禁及 B5 交接。registry 仅按实际验收结果升级 |

JSON 建议用受控的 Rust token/结构解析与确定性写出，分层用当前 `serde_json` 作探测对照。TOML 建议评估已探测的 `toml_edit =0.22.27`，默认特性关闭，仅 `parse`。纯 Xiao 路径需要另接字节游标、运行控制及 Runtime 新值，现有 `stdlib/` 没有可直接复用的实现。锁定的直接/传递版本、特性图、许可证及校验值随探针存档。实施以 `cargo --locked` 和受控 Cargo 工具跑主 workspace 与 benchmarks。新 TOML 依赖及中间配额路径需经中枢签收，产品实施时重新生成两份依赖差分并审计维护状态。 [探针清单](assets/20o-b4/entry-20261201-b4-0/probe/Cargo.toml) · [探针锁](assets/20o-b4/entry-20261201-b4-0/probe/Cargo.lock) · [依赖许可证](assets/20o-b4/entry-20261201-b4-0/probe/dependencies.json)

B4D 性能预算建议沿用固定 release Runtime、同源 VM 和受控原生 O0/O3。五批独立进程，预热一次，从 50 ms 校准到至少 100 ms，重复上限 `2^24`；分别计解析、序列化、更新的中位数。64/128/256/512 KiB 和 1 MiB 的模式固定，另测最大深度、节点、载荷、输出和配额超额负例。构造语料和编译排除在计时外。建议每项 VM ≤ 10 s、原生 ≤ 2 s、RSS 增量 ≤ 64 MiB、稳定负载字节翻倍比 ≤ 3。最终阈值和 macOS 原生证据由中枢签收。

新增 Runtime 值类型按 20P 至少升 ABI 次版本，候选为 `1.20 → 1.21`。B4C 新增的类型表示、intrinsic 及代码生成会改变产物语义指纹，建议生成器 `28 → 29`，刷新 `.xiaoc`/`.xar` 的 ABI、intrinsic/stdlib 身份与缓存键。标准库接口保留 `1`，外层 `.xiaoc`/`.xar` 格式及索引 `1.1` 在无包络字段变更时保留原版本。新产物在旧 Runtime 上须预检拒绝、零用户事件。旧产物由已有兼容检查接纳或报告失配，失配的缓存以源重建。B4C 逐件核对错误身份、旧产物、重放和冷/热缓存。现有有效 intrinsic 为 1～63，100 为墓碑。新编号、C 符号、错误目录和载体拒绝矩阵在 B4C 落代码前提交中枢复核。

## 七、教程与待裁定

两份候选由同一个值模型生成测试向量。源码、独立 stdout 黄金、空 stderr 和退出 0 的预期在证据目录登记。B4D 才将候选落入 `tests/fixtures/docs/json/`、`tests/fixtures/docs/toml/` 并验证两条导入身份。 [JSON 草案](assets/20o-b4/entry-20261201-b4-0/tutorials/json.md) · [TOML 草案](assets/20o-b4/entry-20261201-b4-0/tutorials/toml.md) · [夹具与入口矩阵](assets/20o-b4/entry-20261201-b4-0/tutorials.json)

1. 签收数值 token、显式相等与不可变更新，确认 TOML 1.0 子集的日期时间、非有限数与跨格式拒绝规则。
2. 签收 TOML 依赖、源 span/错误分组及中间构建的有界方案，补齐 macOS ARM64 原生宿主日志。
3. 签收首发配额、性能阈值和 ABI/生成器差分，确认新编号、C ABI 和归档/并发的精确接线。

流式解析、JSON Pointer、注释和排版保留、日期时间值、隐式显示/哈希及 XCON 传输延期。B4-0 留下可复核的候选和原始证据，签收前以回执中的具体状态为准。 [决定台账](assets/20o-b4/entry-20261201-b4-0/freeze.json) · [B3-0C 回执格式](assets/20o-b3/entry-20261123-b3-0c/README.md)

## 性能内存预算（2026-12-03 裁定）

B3 的 64 MiB 驻留增量预算面向简单宿主库。B4 在 1 MiB 输入上限下解析 JSON，macOS 实测常驻
约 65–74 MiB（基线 21.7 MiB → 预热后 65.3 MiB）、Windows 40 MiB，属值树与分配器的真实放大，
不是测量失真（`ru_maxrss` 单位已按字节处理）。中枢裁定：JSON 与 TOML 性能负载的驻留增量预算统一为 **192 MiB**
（`46834069695` 实测 JSON 124 MiB、TOML 137.3 MiB；`46842781280` 在 128 MiB 下 JSON O3 抖动超线，
故留约 50% 余量），B3 六模块仍为 64 MiB；其余阈值（VM ≤10 s、原生每档 ≤2 s、翻倍比 ≤3）不变。
维护回归 `46826268625` 的 macOS 失败（12 组 JSON、14 组 TOML 超 64 MiB）按此裁定保留为
首败记录，按 128 MiB 复跑取证。

## 八、TOML 解析安全点

B4B 保留 `toml_edit 0.22.27` 的一次性整篇解析，以复用固定版本的 TOML 1.0 句法和冲突诊断位置。入口检查 1 MiB 输入上限，预扫描检查显式嵌套和点分路径的最小容器深度。调用宿主前检查已有运行控制回调（取消、运行截止及调用方提供的操作期限）。解析一返回便再次检查，即使宿主返回句法错误。运行控制通过后才接纳解析结果。

宿主解析期间不可中断。峰值受 1 MiB 输入与 64 层深度上限约束，其中宿主调用前检查预扫可确定的最小深度，返回后再检查展开树的实际深度。调用前按输入字节数和预扫结构计数确定中间树的保守内存上界，适配层按派生容量限制源位置暂存堆。宿主内部沿用固定版库的分配策略。返回后按源序复核 `MAX_NODES`、`MAX_PAYLOAD_BYTES` 和其余树配额，通过最终安全点才交付值。

该例外仅适用于 TOML 宿主调用。第五节的字节和节点安全点间隔适用于预扫描、树接纳和序列化。 [B4B 回执与峰值实测](assets/20o-b4/entry-20261202-b4b/README.md)
