# 官方标准库

20C 登记官方 Xiao 标准库的源码根目录、工具链加载边界和兼容身份。已交付模块随工具链提供；每个模块的已验证平台和范围以对应教程及运行记录为准。

模块实现必须同时更新本页索引、模块 README、阶段 DevDocs 和标准库兼容身份。官方库不通过普通包依赖安装。

## Unicode 草稿

[Unicode 分类和大小写](unicode.md)：显式导入 `std.unicode`，按标量判断类别或转换整串文字。

## B1 七库

以下七个模块及教程已登记为verified，共20个公开入口。完整示例直接导入真实产品，
核对稳定错误与代表性边界；各项资源上限和性能由专门回归补齐。B0探测保留为历史附录。

- [math：整数计算](math.md)
- [hex：十六进制编码](hex.md)
- [base64：标准与URL-safe编码](base64.md)
- [url：UTF-8组件转义](url.md)
- [csv：严格单记录与字段](csv.md)
- [fmt：码点填充与整数格式](fmt.md)
- [statistics：整数统计](statistics.md)

适用Xiao0.1.0、Runtime ABI1.18、标准库接口版本1；公共路径`std.<module>`，固定身份`stdlib.<module>`。
error_code已由[独立FIX-B](../../DevDocs/20o-b1-fix-b-closeout.md)实现并验收。
精确签名、错误和资源预算见[冻结契约](../../DevDocs/20o-b1-freeze-draft.md)，
三平台产品、归档/包隔离和生成器20释放证据见[收口记录](../../DevDocs/20o-b1-closeout.md)。
固定源码身份的[完整F10](../../DevDocs/assets/20o-b1-imp/rem-identity-final-41464439400/README.md)共721条；
它记录已测硬件条件，旧报告仅作历史快照。当前状态与新门禁运行号统一在收口记录登记。

## B2数值基础与后续库

ABI 1.19、生成器 22 提供 `cmath` 的 15 个浮点包装，以及全局函数 `lfloat_divide`。浮点数学教程和登记为 verified。[浮点数学](cmath.md)

`lint`、`lfloat` 属于语言数值基础。内核、显式除法和转换的证据范围见[转换说明](../language/basics/types/conversions.md)。

## B3 宿主库与参数分组

以下六份草稿包含与冻结夹具逐字一致的完整示例，发布状态为 `planned`。

- [time 时间与时钟](time.md)
- [args 程序参数](args.md)
- [cli 按参数终止符分组](cli.md)
- [fs 文件系统路径操作](fs.md)
- [env 运行环境变量](env.md)
- [log 标准输出日志](log.md)

## B4 JSON 与 TOML

两个模块共用 `json_value`，可在内存中读取、更新和转换结构化数据。完整示例与冻结黄金逐字一致，平台验收状态见 [B4D 回执](../../DevDocs/assets/20o-b4/entry-20261202-b4d/README.md)。

- [JSON 解析与不可变更新](json.md)
- [TOML 解析与跨格式转换](toml.md)

## YAML 安全子集

[解析单文档 YAML](yaml.md)（草稿）：使用同一套 `json_value` 查询接口，需显式导入。

## B5 数值库

B5 冻结示例使用 Runtime ABI 1.22，平台与性能验收见 [B5D 回执](../../DevDocs/assets/20o-b5/entry-20261203-b5d/README.md)。十进制、分数和确定性随机已登记 `verified`；B5 浮点统计原登记为 `planned`，新增三项浮点归约单独登记为 `draft`，需要含该扩展的标准库源码。

- [精确十进制](decimal.md)
- [精确分数](fractions.md)
- [浮点统计](statistics.md#b5-浮点统计)
- [确定性随机](random.md)

## 批次 26 数值草案

源码树 VM，状态 `draft`：[复数运算](complex.md) · [小型实矩阵与线性方程组](linalg.md)。

## B6 原生工具

以下教程使用 Runtime ABI 1.23。各页的可执行示例和标准输出来自 B6-0 冻结清单。平台验收及登记见 [B6D 回执](../../DevDocs/assets/20o-b6/entry-20261203-b6d/README.md)。

- [Unicode 正则表达式](regex.md)
- [整块 gzip 与 zlib](compression.md)
- [fmt 模板格式化](fmt-extensions.md)

## 归档草稿

[ZIP 与 USTAR](archive.md) 支持按显式清单写归档、枚举及读取单个文件。

## B7 密码与 TLS

以下示例使用 Runtime ABI 1.24，各页标明运行所需的能力。文档状态为 `planned`。 [冻结契约](../../DevDocs/20o-b7-0-freeze.md)

- [SHA-2 摘要](hash.md)
- [HMAC 签名与核验](hmac.md)
- [生成和销毁随机秘密](csprng.md)
- [AEAD 封装与打开](aead.md)
- [TLS 客户端和待发记录](tls.md)

## WebSocket 客户端

- [在回环端收发文本、二进制和 Ping](websocket.md)：`draft`，仅 `ws://`，需要网络和取熵授权。

## 26 数据库驱动

各驱动草稿通过独立的 Cargo feature 启用，使用时须显式授权。

- [SQLite 参数绑定、事务与本地文件](db/sqlite.md)
- [PostgreSQL 首版驱动](db/postgres.md)
- [MySQL 预处理语句与事务](db-mysql.md)
- [Redis 回环客户端](db/redis.md)

## 首批模块

- [`text`](text.md) —— 字符扫描、码点长度、查找/切片/切分；20M 增加 ASCII 首尾空白剥除、替换、重复与 ASCII 大写转换。
- [`path`](path.md) —— `/` 文本拼接，以及 20M 的末段、父段和扩展文本提取。

## 20D 首批资源接口

- [`os`](os.md) —— 文件/目录资源的 `open_file`、`open_directory`、`close` 与 `read_text`。
- [`set`](set.md) —— 20F/20G 通用集合的八个泛型入口，以及 20H 对应的
  `values.size()` 等静态集合方法式调用。
- [`dict`](dict.md) —— 20K 开放键集字典的 `get`、`set`、`remove`、`contains`、`keys`、`values` 自由函数。

首批与后续小批接口均是标准库接口版本 1 的兼容新增。`text` 的空白集合和大小写转换限定于
文档明确列出的 ASCII 范围，字符操作按 Unicode 码点计数；不提供完整 Unicode 大小写转换、
完整Unicode字素或locale接口。码点填充与整数进制格式由B1的fmt提供。`path` 只定义 `/` 的文本操作；文件系统访问通过
`os` 模块的冻结资源接口提供。20M 的本批证据见 [实施记录](../../DevDocs/20m-text-and-path-expansion.md)。
