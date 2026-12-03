# 20O-B6-0 原生工具探测与冻结

> **状态（2026-12-03）**　中枢已签收版本候选 `1.23 / 31 / 1.1`、PikeVM + Unicode 16.0.0 语法子集（拒绝反向引用、环视、嵌套量词）、单成员 gzip 与 32 KiB 窗口 zlib。B6B 后端裁定使用 `flate2 1.1.10` 的 Rust 后端编码，使用 `zlib-rs 0.6.9` 解码并拒绝越界回溯。公开接口、资源预算与依赖闭包按冻结稿执行。macOS ARM64 原生链接与执行并入 B6D。

## 一、入口与实测

入口 `355991a4` 已记 B5 内部收口，B2-C 公共收口也已完成。B5 交接原件记载生成时的 `restricted`、`b5_passed=false` 和 `b6_started=false`。B6 以入口状态页和实物复核的 ABI **1.22**、生成器 **30**、索引 **1.1** 为基线。当前公开面有 B1 的 `stdlib.fmt` 三项，regex/compression 尚未登记。 [B5 状态](20o-b5-numeric-libraries-plan.md) · [B5 交接原件](assets/20o-b5/entry-20261203-b5d/b6-handoff.json) · [B2-C](20o-b2-c-final-closeout-plan.md) · [基线日志](assets/20o-b6/entry-20261203-b6-0/logs/baseline.log)

| 探测面 | 观察与候选选择 |
| --- | --- |
| regex | 高层 `regex 1.13.2` 接纳 `(a+)+`，拒绝先行断言、数字反向引用，默认返回字节偏移，未识别的替换引用可展开为空。`a.*z\|a` 的全量迭代在 1,024、2,048、4,096 个 `a` 上随输入翻倍约增至四倍耗时。候选直接使用 `regex-automata 0.4.19` 的 Thompson NFA/PikeVM，加 `regex-syntax 0.8.12` 的 AST/HIR 接纳层。PikeVM 对同一固定模式的单次失败查找随输入接近线性。 [Windows](assets/20o-b6/entry-20261203-b6-0/logs/windows.log) · [Linux](assets/20o-b6/entry-20261203-b6-0/logs/linux-wsl.log) |
| compression | `xiao-xar` 已锁 `flate2 1.1.10` 与 `rust_backend`。宿主的多成员 gzip 和较小窗口 zlib 可被通用解码入口接受。B6-0 探针使用 raw DEFLATE 及显式帧校验区分尾随、数据损坏、截断与校验失败。1 MiB 全零输出接纳，增加一字节后在交付前拒绝。Python zlib 复验 20 份各级别编码，并生成 26 份独立输入向量。B6B 复跑时发现原后端接纳越界回溯，解码改用 `zlib-rs 0.6.9`。 [原向量](assets/20o-b6/entry-20261203-b6-0/probe/vectors.tsv) · [互操作](assets/20o-b6/entry-20261203-b6-0/logs/reference.log) · [B6B 裁定与验证](assets/20o-b6/entry-20261203-b6b/README.md) |
| fmt | B1 填充按 Unicode 标量计宽，输入上限 65,536 UTF-8 字节。B1 整数进制使用符号和绝对值语义。Rust 直接以十六进制显示 `i64::MIN` 会省略负号。探针验证显式加符号、补齐、有限浮点最近偶数舍入和负零。存量 B1 fmt 的参数域测试通过。 [B1 契约](../UseDocs/library/fmt.md) · [存量测试](assets/20o-b6/entry-20261203-b6-0/logs/fmt-b1.log) · [宿主输出](assets/20o-b6/entry-20261203-b6-0/logs/windows.log) |

Windows MSVC x64 和 WSL Linux GNU x64 用 Rust/Cargo 1.96.0 release 执行，159 条语义及结构数据逐字一致。macOS ARM64 用校验过的目标标准库完成三组 release 交叉构建，并核验 Mach-O ARM64 目标文件头。macOS 可执行文件链接、原生运行与体积补入 B6D。Windows 与 Linux 留存各组可执行文件的大小、SHA-256 和原始输出。正则生成 2,048 个有界模式，压缩对 gzip/zlib 各变异 2,048 次。后续产品矩阵覆盖 Runtime 取消、积累上限、跨边界生命周期、长语料与性能。 [复算](assets/20o-b6/entry-20261203-b6-0/logs/reference.log) · [macOS 构建](assets/20o-b6/entry-20261203-b6-0/logs/macos-cross.log) · [证据索引](assets/20o-b6/entry-20261203-b6-0/README.md)

## 二、共用调用约定

规范身份为 `stdlib.regex`、`stdlib.compression`、`stdlib.fmt`，相应 `std.*` 是导入别名。所有参数必填，兼容位置和同名传参。新增入口的能力掩码均为 0，静态效果为 `allocates`，使用当前 Runtime 的有界暂存。调用借读实参，成功后交付调用者拥有的结果。失败释放本次暂存，ABI 独立输出槽仍保持原值。新数组各自独立，输入数组的元素和顺序均保留。语言的 `str` 是合法 UTF-8，外来 ABI 的无效值槽走现有错误桥接。

静态签名错为 `X04-TYPE-002`。Runtime 按实参顺序检查槽、类型（`X06-RUNTIME-002 / TypeError`）和句柄线程归属（`X06-RUNTIME-010 / ConcurrencyError`），再经过当前运行控制检查点。随后按各模块规定的顺序执行。在自行处理文本或字节时，每累计 4,096 字节或 1,024 项检查一次，取先到者。单次有界宿主原语在前后检查。已观察到的根取消优先于根截止，分别走 `X09-DRIVER-001`、`X09-DRIVER-002`。最终检查点通过后一次发布结果。受控暂存/输出分配失败为 `X06-RUNTIME-011 / ResourceError`，依赖内部不可恢复的宿主 OOM 走现有致命错误路径。未捕获 Runtime 错误退出 3，静态诊断退出 1，根中断退出 2。断言使用 `error_code`，宿主库提示文本不构成错误身份。 [既有运行控制](../../core/rust/crates/xiao-runtime/src/operation_control.rs) · [借读值槽范式](../../core/rust/crates/xiao-runtime/src/abi_data.rs)

## 三、regex

`regex_program` 是线程内不可变的 Runtime 强句柄。首批允许变量、赋值和函数签名，可独立保留同值。产品产物只记录类型和调用，程序对象在运行时创建。对象的显示、相等/哈希、动态装箱、容器元素/键、值快照、值常量、XCON 传输与跨线程使用延期。

| 签名 | 成功语义 |
| --- | --- |
| `compile(str pattern) -> regex_program` | 解析、接纳并编译查找与全匹配两份 NFA |
| `find(regex_program program, str text) -> [int]` | 首次匹配的 `[start,end)` 区间，未找到返回 `[]` |
| `is_full_match(regex_program program, str text) -> bool` | 按 HIR 组合绝对首尾锚点后判断整串是否匹配 |
| `captures(regex_program program, str text) -> [int]` | 首次匹配的捕获区间按组号展平，未找到返回 `[]` |
| `replace_all(regex_program program, str text, str replacement) -> str` | 依次替换不重叠匹配，无匹配时成功返回原文本值 |

### 方言与遍历

- 接纳普通字符与固定解析器所支持的字符转义（八进制关闭）、空模式、连接、`|`、普通和非捕获分组、`? * + {n} {n,} {m,n}` 及其非贪婪后缀 `?`。方括号接纳字面值、范围、取反及 ASCII POSIX 类，可与 Perl 和 Unicode 类并列。捕获组按开括号顺序由 1 编号，0 为整次匹配。重复组取选中匹配路径上最后一次参与的区间，缺席组为 `[-1,-1]`，参与但为空的组为 `[i,i]`。
- `\d` 使用 Unicode `Nd`，`\s` 使用 `White_Space`，`\w` 为 `Alphabetic ∪ Mark ∪ Nd ∪ Connector_Punctuation ∪ Join_Control`。允许相应反类及 `\pL`、`\p{…}`、`\P{…}`。属性、别名和简单大小写折叠绑定 `regex-syntax 0.8.12` 内置 Unicode 16.0.0 表。`[0-9]`、`[[:alpha:]]` 等 ASCII 类的名义范围使用固定 ASCII 表，启用 `i` 时再按 Unicode 规则折叠。字符串无规范化，匹配与宿主区域设置无关。
- 默认 `.` 匹配一个标量，LF 除外。允许 `i/m/s` 的全局组与作用域组及 `-` 清除形式。`\A/\z` 始终表示整串首尾。默认 `^/$` 同样锚定整串首尾，`m` 下另匹配 LF 之后与 LF 之前，CR 是普通字符。`s` 使点也接纳 LF。`\b/\B` 使用 Unicode 单词边界，边界专用扩展形式延期。
- 以 PikeVM 的 leftmost-first 为序，最左起点优先，同一起点遵循分支顺序和量词贪婪性。向语言返回零基 Unicode 标量半开区间，宿主字节偏移在结果收集后通过一次线性遍历转换。空匹配只落在标量边界。替换搜索始终保留原串锚点和相邻字符上下文。非空命中后从末端继续，允许随后在同一末端命中一次空串。空命中后搜索起点前进一个标量，跨过的原字符仍被复制，末端空命中后结束。
- 模板里的 `$$` 输出单个美元符号，`${0}` 引用整次匹配，`${n}` 引用编号为 `n` 的分组。只接受 ASCII 十进制、0 或无前导零的正整数，必须在已编译组号范围内。缺席组展开为空。其它美元符号用法均报错，反斜杠按普通字符复制。模板在搜索前完整校验，无匹配也检查模板。

### 拒绝路径与资源

| 限额 | 含上限 |
| --- | ---: |
| 模式 UTF-8 字节、每份 NFA 编译大小、每份 NFA 状态数 | 4,096 字节 / 262,144 字节 / 2,048 状态 |
| AST 解析器 `nest_limit`、显式捕获组数、计数量词显式端点 | 32 / 16 / 1,024 |
| 被搜索文本和替换模板 UTF-8 字节 | 262,144 / 8,192 |
| 单次查找的预扣工作量、整次替换的累计工作量 | 16,777,216 / 67,108,864 |
| 单次替换成功命中数、最终替换输出 | 1,024 次 / 1,048,576 UTF-8 字节 |

编译顺序为模式字节、AST 解析、AST 从左到右的前序接纳、HIR 翻译、查找 NFA、绝对锚定 NFA。解析器明确识别的反向引用和环视、命名组、重复节点的后代含重复节点、集合运算/嵌套字符类、其余旗标或断言形式统一交付 `REGEX_UNSUPPORTED_SYNTAX / Error`。解析及翻译的其余语法错误或未知 Unicode 属性为 `REGEX_INVALID_PATTERN / Error`。深度、捕获、量词端点和所有表列资源超限为 `REGEX_LIMIT_EXCEEDED / ResourceError`。非法模板为 `REGEX_INVALID_REPLACEMENT / Error`。查找及替换的检查顺序为文本与模板字节数、模板语法及组号、每次查找前扣工作量、命中数、复制或展开前的输出预算。出现第 1,025 个命中时整次失败。

锁定的 PikeVM 只调用 NFA 状态集推进。令 `S` 为本次使用的 NFA 状态数，`G` 为显式组数，`P = S × 2(G+1)`，`N` 为输入 UTF-8 字节数。单次查找最坏 `O(P×(N+1))`，固定模式下随输入线性。每次搜索先扣 `P×(N−start+1)`，包括最后一次未命中的搜索。允许 `M` 次命中时最多 `M+1` 次搜索，替换搜索工作以 `min(P×(N+1)×(M+1), 67,108,864)` 为上界，另加模板解析、一次原文复制和按输出预算约束的展开。使用命中数上限与累计预扣共同收口。编译时配置宿主 NFA 大小上限，并在持有程序前复核每份 NFA 和状态数。每次搜索缓存只服务本次调用，按状态和捕获槽规模预算，64 位目标验收上限 2 MiB。全匹配用绝对锚在 HIR 上组合，避免先找到较短分支便误判整串。 [PikeVM 探针](assets/20o-b6/entry-20261203-b6-0/probe/src/patterns.rs)

超时走已有根运行截止 `X09-DRIVER-002`，API 不设模块级墙钟参数。工作量、深度、大小和命中上限每次调用相同。宿主原语的检查点间延迟进入 B6A 性能验收。对同一接纳输入，未触发运行控制时，三目标应交付相同的匹配、输出字节或错误身份。

## 四、compression

| 签名 | 成功语义 |
| --- | --- |
| `gzip_compress([int] bytes, int level) -> [int]` | 输出一份确定性 gzip 成员 |
| `gzip_decompress([int] bytes) -> [int]` | 解出恰好一个成员 |
| `zlib_compress([int] bytes, int level) -> [int]` | 输出一份确定性 zlib 帧 |
| `zlib_decompress([int] bytes) -> [int]` | 解出恰好一帧 |

字节使用 B1 编解码已采用的 `[int]`，每项为 0～255，可表示任意二进制数据。`level` 显式传入 0～9（0 为存储，1～9 为各级压缩）。压缩原文与解压输出各限 **1,048,576** 字节。压缩输出与解压输入各限 **1,114,112** 字节，编码输出计入头尾。从第 1,048,577 个解压字节起拒绝；允许高压缩比在绝对限额内成功。输入、结果及临时持有均以每次调用为边界。

### 帧与确定性

| 容器 | 编码 | 解码 |
| --- | --- | --- |
| gzip | `ID1/ID2=1f8b`、`CM=8`、`FLG=0`、`MTIME=0`、`OS=255`。级别 1 的 `XFL=4`，级别 9 为 2，其余为 0。尾部为小端 IEEE CRC32 与 ISIZE | 接纳合法 `FTEXT/FEXTRA/FNAME/FCOMMENT/FHCRC`。按字节处理可选字段，FEXTRA 按 XLEN 跳过，名字与注释以 NUL 结束，FHCRC 为已读头部 CRC32 的低 16 位。核验保留位、魔数、方法、CRC32 和 ISIZE。第二成员或任意尾随字节均拒绝 |
| zlib | `CMF=0x78`，32 KiB 窗口，`FDICT=0`。级别 0～1、2～5、6、7～9 的 `FLEVEL` 分别为 0、1、2、3，据此生成 `FCHECK`。尾部为大端 Adler-32 | 校验方法、窗口字段和头部模 31。只接纳 `CINFO=7`，合法的较小窗口交付专用错误。`FDICT` 存在时先确认完整 4 字节 DICTID，再交付字典错误。核验 Adler-32 并拒绝任意尾随字节 |

编码锁定纯 Rust 后端，同一输入和级别用固定 4,096 字节内部分段。每段 `FlushCompress::None`，末尾用空输入 `Finish` 至 `StreamEnd`，输出每次最多 4,096 字节。gzip 头不取时钟、路径和平台信息。三目标的输出字节（含帧）作为验收契约。解码依据低层 raw DEFLATE 的实际消费位置定位尾部，按 4,096 字节以内的输入与输出分段推进。两个公开格式均为整块；裸 DEFLATE、预置字典、多 gzip 成员、流式和 zip/tar 延期。B1 `fmt` 处理文本格式；压缩字节可以显式交给 `hex/base64`，输入输出没有文本转码。 [压缩探针](assets/20o-b6/entry-20261203-b6-0/probe/src/codec.rs) · [RFC 1950](https://www.rfc-editor.org/rfc/rfc1950) · [RFC 1952](https://www.rfc-editor.org/rfc/rfc1952)

B6B 裁定越界回溯必须拒绝，回溯距离最多为已产出的字节数和 32 KiB 窗口两者的较小值。编码继续用 `flate2[rust_backend]`。解码直接调用 `zlib-rs[rust-allocator]` 的 raw 接口。锁定探针验证了 `flate2[zlib-rs]` 的解码行为，直接依赖避免 Cargo 特性合并切换归档和既有编码的后端。 [首败与复跑](assets/20o-b6/entry-20261203-b6b/README.md) · [RFC 1951](https://www.rfc-editor.org/rfc/rfc1951#section-3.2.3)

### 错误与内存

| 身份 | 类别 | 触发 |
| --- | --- | --- |
| `COMPRESSION_INVALID_LEVEL` | `Error` | 压缩级别在 0～9 之外 |
| `COMPRESSION_INVALID_BYTE` | `Error` | `int` 元素超出 0～255 |
| `COMPRESSION_INVALID_DATA` | `Error` | 完整帧头的字段非法、已判明的 DEFLATE 格式错误（含越界回溯），或非输入末端解码无进展 |
| `COMPRESSION_TRUNCATED` | `Error` | 固定头、可选字段、DICTID 或校验尾缺失，或 raw 解码在输入末端无进展且未到 `StreamEnd` |
| `COMPRESSION_CHECKSUM_MISMATCH` | `Error` | FHCRC、CRC32、ISIZE 或 Adler-32 不符 |
| `COMPRESSION_DICTIONARY_REQUIRED` | `Error` | 头部合法且 `FDICT=1`，完整 DICTID 已读 |
| `COMPRESSION_UNSUPPORTED_WINDOW` | `Error` | 合法 zlib 头的 `CINFO=0..6`，且 `FDICT=0` |
| `COMPRESSION_TRAILING_DATA` | `Error` | 首帧成功校验后仍有数据 |
| `COMPRESSION_LIMIT_EXCEEDED` | `ResourceError` | 输入、压缩输出、解压输出或本次私有内存预算超限 |

共用类型检查后依次检查压缩级别、数组项数、按索引查元素类型及字节值、帧头和可选字段、raw 数据与解压输出预算、完整帧尾、校验、尾随。解码调用明确判定格式错误时交付数据错误。成功产出的字节在追加前查限，已达上限时只允许固定 scratch 再探测一字节，拒绝先于后续帧校验。含级别的编码在写出每段前预留实际帧尾预算，未预期的编码后端故障沿现有 Runtime 内部错误通道。非 `int` 元素沿 `X06-RUNTIME-002`。

单次调用新增私有内存上限为 **134,217,728 字节（128 MiB）**。按实际容量计入紧凑输入/输出字节、扩容并存、codec 状态和 scratch、结果 `Vec<RuntimeValue>` 槽及句柄开销，排除借入的原数组与共享 Runtime。Windows x64 实测 `RuntimeValue` 80 字节、`XiaoValue` 16 字节，最大结果数组元素槽占 89,128,960 字节。结果按经检验的长度一次配置，复用现有拥有数组句柄跨 ABI。每次申请、扩容和结果转换前检查算术与预算。编码与解码各为有界字节处理，后台无持久缓冲或外部资源。 [值布局实测](assets/20o-b6/entry-20261203-b6-0/logs/runtime-shape.log) · [错误向量](assets/20o-b6/entry-20261203-b6-0/probe/vectors.tsv)

## 五、fmt 扩展

| 新增签名 | 格式项及默认值 |
| --- | --- |
| `format_text(str template, str value) -> str` | `s` 保留原文本，默认左对齐 |
| `format_integer(str template, int value) -> str` | `d/b/o/x/X` 分别为 10/2/8/16 小写/16 大写，默认 `d`、右对齐 |
| `format_float(str template, float value) -> str` | 有限 binary64 的定点 `f`，默认 6 位小数、右对齐 |

一份模板可含 0～32 个使用同一实参的字段。模板扫描从左到右，`{{` 与 `}}` 分别输出一个花括号。字段只能为 `{}` 或 `{:spec}`，其余非花括号标量逐字复制，反斜杠按普通字符处理。`spec` 语法如下，`kind` 必填。对齐优先读取两个标量的 `fill+align`，否则读取单个 `align`。填充可用花括号以外的任意一个 Unicode 标量。

~~~text
spec      = [[fill] align] [width] [precision] kind
align     = "<" | ">" | "^"
width     = ASCII 十进制数字序列，0..65536
precision = "." ASCII 十进制数字序列，仅 f，0..17
kind      = "s" | "d" | "b" | "o" | "x" | "X" | "f"
~~~

宽度与精度均允许前导零，按十进制累计。填充缺省为空格。宽度按 Unicode 标量计数，少于内容长度时保留完整内容。居中时左侧填 `floor(余量/2)`，其余在右侧。宽度含整数或浮点的负号和小数点。显式选 `0` 为填充时仍遵循同一对齐法，右对齐填充位于整个值之前。整数以绝对值换进制，负数先输出 `-`，零为 `0`，各进制均无前缀或千分位。浮点从 binary64 精确值舍入到指定小数位，最近值同距取偶。保留符号位为负的零和舍入后的负零；精度 0 省略小数点。输出 ASCII 数字与 `.`，禁用 locale。指数、百分比、位置索引、动态宽度、字素簇和终端列宽后置。B2 的 `lint/lfloat` 和 B5 的 `decimal/fraction/random_state` 暂无直接格式项，可使用各自既有转换/文本入口。

模板最多 **8,192 UTF-8 字节**，文本实参最多 **65,536 UTF-8 字节**，宽度最多 **65,536 标量**，最终输出最多 **262,144 UTF-8 字节**。字段数和这四项共用 `FMT_LIMIT_EXCEEDED / ResourceError`。先查模板、文本输入字节，再从左向右校验模板结构与字段。完整字段先数项，再验格式语法、类型和精度，再验宽度。花括号结构、非空索引/名等字段形状错误为 `FMT_INVALID_TEMPLATE / Error`。字段格式语法不符、类型项不适用或精度越界为 `FMT_INVALID_SPEC / Error`。通过模板检查后，非有限 float 交付 `FMT_NONFINITE / Error`，即使没有字段。最后核算每段 UTF-8 字节及填充，再生成结果。

B1 现有 `pad_left(str text, int width, str fill) -> str`、`pad_right(str text, int width, str fill) -> str`、`format_int(int value, int radix) -> str` 继续按 B1 契约逐项验证。负宽度、非法填充、非 2～36 的进制分别用 `FMT_INVALID_WIDTH`、`FMT_INVALID_FILL`、`FMT_INVALID_RADIX`。其中填充依次检查负宽度、恰一标量填充、宽和文本限额、结果限额。B6 扩展教程使用单独的夹具。 [B1 fmt](../UseDocs/library/fmt.md) · [新草案](assets/20o-b6/entry-20261203-b6-0/tutorials/fmt.md)

## 六、依赖、承载与版本

| 用途 | 精确版本与许可 |
| --- | --- |
| 解析与执行 | `regex-syntax =0.8.12`、`regex-automata =0.4.19`，MIT OR Apache-2.0。Unicode 16 表另附 Unicode 许可原文 |
| 编码与帧校验 | `flate2 =1.1.10`、`crc32fast =1.5.2`（MIT OR Apache-2.0），`adler2 =2.0.1`（0BSD OR MIT OR Apache-2.0） |
| 解码 | `zlib-rs =0.6.9`（Zlib）。 [许可原文](assets/20o-b6/entry-20261203-b6b/zlib-rs-LICENSE) |
| 传递闭包 | `miniz_oxide 0.9.1`（MIT OR Zlib OR Apache-2.0）、`simd-adler32 0.3.10`（MIT）、`cfg-if 1.0.5`（MIT OR Apache-2.0）。正则解析 crate 同时是 PikeVM 依赖 |
| 对照组 | `regex 1.13.2`（MIT OR Apache-2.0），使用 `aho-corasick 1.1.5` 和 `memchr 2.8.3`（均为 Unlicense OR MIT）。对照组独立构建 |

六个产品直接依赖均关默认特性。显式开启 `regex-automata[std,syntax,nfa-pikevm,unicode]`、`regex-syntax[std,unicode]`、`flate2[rust_backend]`、`crc32fast[std]`、`adler2[std]` 和 `zlib-rs[rust-allocator]`。两份产品锁追加 `zlib-rs` 并绑定实际闭包，原有压缩六包沿用锁定版本。B6C 用 `--locked` 分平台构建，核对两份锁和特性合并。Rust 1.96.0 首批固定目标为 Windows x64 MSVC、Linux x64 GNU、macOS ARM64。 [B6-0 探针锁](assets/20o-b6/entry-20261203-b6-0/probe/Cargo.lock) · [B6-0 依赖与许可](assets/20o-b6/entry-20261203-b6-0/probe/dependencies.json) · [B6B 产品闭包](assets/20o-b6/entry-20261203-b6b/README.md) · [D-15](20p-day1-library-architecture.md#46-原生扩展与交付d-15)

静态内置依赖由 `xiao-runtime` 持有，VM 调用共享操作，LLVM 走同一组借读 `const XiaoValue*`、独立拥有 `XiaoValue*` 输出与 `i32` 状态的 C ABI 入口。Xiao 公开包装映射到私有 intrinsic，普通包同名模块分开解析。三平台检查链接器符号清单。Windows 验证 COFF 组件声明与实际映射一致，Linux、macOS 检查可见符号和动态依赖。依赖内部符号只在静态实现中使用，公开白名单只含 Runtime ABI。遵循 20D 现有能力映射。

| 身份 | B5 基线 | B6 候选 |
| --- | ---: | --- |
| Runtime ABI | 1.22 | **1.23**。增加 12 项调用与一个不透明值标签 |
| 生成器 | 30 | **31**。新类型和私有符号降低，刷新产物指纹 |
| 归档索引 | 1.1 | **1.1**。用既有依赖、ABI、生成器、标准库和 intrinsic 字段表达差分 |
| 标准库接口、`.xiaoc`、`.xar` 外层 | 1 / 1.0 / 1.0 | **1 / 1.0 / 1.0**，更新 `.xiaoc` ABI 区间与相关指纹 |
| TAC 字节码 ABI | 1 | **1**，新类型判别值追加，调用和包络沿用现有编码 |

`regex_program` 候选 `XiaoValueTag=23`、TAC 类型标签 `24`。追加 intrinsic 候选 `126–130`（regex）、`131–134`（compression）、`135–137`（fmt），按各章签名顺序对应。保留既有编号与 100 墓碑。C 符号用 `xiao_runtime_<模块>_<函数>`，COFF 分别归类 `regex`、`compression`、`fmt`。编号、符号、参数槽与效果逐项列在冻结 JSON。若接线需要额外必选索引字段或破坏 TAC 编码兼容，单独裁定 1.2 或字节码 ABI 增量。

B6C 验证 B5→B5 与 B6→B6 载体回放、B5↔B6 交叉预检、旧源重建、冷热缓存、同代无源码回放。候选跨代拒绝身份沿 B5C 实测范式，`.xiaoc` 为 `X11-XIAOC-001`，`.xar` 和原生元数据为 `X17-XAR-007`，均退出 2、零用户事件。候选值类型只在版本与身份预检通过后解码。 [B5C 兼容矩阵](assets/20o-b5/entry-20261203-b5c/compatibility-matrix.json) · [intrinsic 基线](../../core/rust/crates/xiao-intrinsics/intrinsics.json) · [冻结 JSON](assets/20o-b6/entry-20261203-b6-0/freeze.json)

## 七、实施顺序与验收

| 批 | 对应规划 | 交付与退出验证 |
| --- | --- | --- |
| B6A | B6-1 | 正则内核。验证语法表、Unicode、匹配优先、引用、空推进、各上限及组合拒绝，回放有界属性用例。验证工作量和取消/截止停顿 |
| B6B | B6-2 | 压缩内核。回放 26 份独立向量，接纳级别 0～9；核对空块、0xff、窗口、字段、各上限与优先级。检查确定性、私有内存与失败原子性 |
| B6C | B6-3、B6-4 | fmt 新入口与三模块语言/IR/TAC/VM/LLVM/C ABI/归档接线。核对双路径、导出/移除/隔离、新值生命周期、三平台符号、载体和缓存矩阵。回归 B1 七库 20 入口、17 项资源基线与当前清单差分、双精确、28 守卫 |
| B6D | B6-5 | 锁定源码、Runtime/构建和测试进程身份，补 macOS 原生探针。三平台逐字执行三份教程两种导入、VM/O0/O3、资源性能和工程门禁。按验证范围完成收口及 B7 交接 |

产品性能候选预热一次，将测量窗校准至 50 ms 以上且接近 100 ms，单窗最多重复 2²⁴ 次。每档五个独立进程，统计每次调用耗时中位数与峰值 RSS 增量最大值。时间窗口排除造数、预热、非被测构建、stdout 和黄金核对，内存基线在创建本档输入前。固定 release Runtime 及调用路径。regex 查找用 64/128/256 KiB 文本和固定拒绝模式，另测 1/2/4 KiB 编译、1,024 次替换及预扣允许的最大负载。压缩测 256/512/1,024 KiB 的随机字节、全零、最高级别及校验失败。fmt 测 16/32/64 KiB 文本、ASCII/四字节填充和最多 32 字段。规模序列使用等效操作，资源超限另做定点验证。

候选每档 VM ≤10 s、原生 O0/O3 ≤2 s，稳定线性负载的相邻档中位数翻倍比 ≤3。载荷峰值 RSS 增量 regex/fmt ≤64 MiB，compression ≤192 MiB。正则最大允许编译和查找的单次宿主原语停顿候选 ≤250 ms，量测带调度回调的产品路径。宿主探针点测单独保存。B6D 绑定三平台 CI run/job/attempt 与实际被测产物，复验 workspace、Clippy、fmt、锁、docs/UseDocs/layout、覆盖率及驱动自检。本轮与后续 B6 各批均排除旧 721。 [探针点测与方法](assets/20o-b6/entry-20261203-b6-0/README.md)

**补充裁定（2026-12-03，B6-FIX-A）**　compression 的 RSS 判据改为预热窗单次运行增量，上限 256 MiB；全程峰值继续记录但不判定。原因：macOS 分配器把每次运行释放的页留在常驻集，校准重复窗会按次数叠加（实测单进程到 1.2 GB，`current` 跟随 `peak`），Windows/Linux 每轮回落到基线；原 192 MiB 取自 Windows 探测值，未覆盖 macOS 单次占用（最大 207.9 MB）。regex/fmt 的 64 MiB 与全程峰值判据不变。 [裁定与实测](20o-b6-native-tools-plan.md#b6-5测试教程与收口)

## 八、教程与待裁定

三份草案都有 UTF-8/LF 源码、逐字 stdout 黄金、预期空 stderr 和退出 0。现有 Xiao 解析器在两种导入与全部示例上给出 0 个诊断。独立参考已复算黄金，B6D 接入产品 VM/受控原生。拟发布范围为 `stdlib.regex`、`stdlib.compression` 与 `stdlib.fmt` 的独立扩展范围，届时按实测决定发布登记。 [regex](assets/20o-b6/entry-20261203-b6-0/tutorials/regex.md) · [compression](assets/20o-b6/entry-20261203-b6-0/tutorials/compression.md) · [fmt](assets/20o-b6/entry-20261203-b6-0/tutorials/fmt.md) · [教程矩阵](assets/20o-b6/entry-20261203-b6-0/tutorials.json)

| 待裁定 | 内容 |
| --- | --- |
| B6-0-API | 12 个公开签名、regex 不透明值及标量偏移、gzip 单成员和 zlib 仅 32 KiB 窗口、fmt 的三类格式项 |
| B6-0-LIMITS | 正则按剩余字节预扣工作量、压缩 128 MiB 私有内存上限、各错误优先级、性能阈值与根中断预算 |
| B6-0-DEPS | 八包选用闭包、显式特性与许可证，产品双锁增量和原生链接策略 |
| B6-0-CARRIER | 1.23/31/1.1 和对应新标签、编号与各载体预检矩阵 |
| B6-0-MACOS | 同锁的 ARM64 原生链接、可执行文件/运行及三后端产品矩阵归 B6D 补验 |

B7 的密码学、TLS 和安全审阅单列。HTTP、数据库和流式能力沿总纲后置。 [证据索引](assets/20o-b6/entry-20261203-b6-0/README.md) · [本批收口回执](assets/20o-b6/entry-20261203-b6-0/closeout.json)
