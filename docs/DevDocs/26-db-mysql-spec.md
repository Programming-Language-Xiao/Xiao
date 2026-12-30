# 26-DB-MYSQL：MySQL 驱动首版研究规格

2026-12-21 · `codex/26-db-mysql` · 基线 `717e17e6` · 研究提案，未冻结、未实现、未验证。下文的版本选择、签名、错误名、阈值及工期供 B9 决策，不分配正式编号，不改变 B7/B8 契约。

**建议先验证一个很小的 MySQL Classic Protocol 客户端**：静态可选组件，复用 B7 TLS 1.3 和 B8 的可取消网络机制；调用线程同步推进，用户 SQL 一律服务端预处理。首个接受目标是 MySQL 8.4 LTS 的 `caching_sha2_password`、InnoDB 单语句读写、显式事务、全量有界结果及有界池。MariaDB 11.4 单列兼容档，取决于旧认证审批和真库证据。若传输控制、认证审阅或协议互操作不达标，停在 draft，回评同步驱动适配。

## 1. 约束与选型

按 [20N-G](20n-standard-library-expansion-roadmap.md)、[20P §二至六](20p-day1-library-architecture.md)、[20O B9](20o-official-library-program.md) 和 [B8→B9 交接](assets/20o-b8/entry-20261213-b8-final/b9-handoff.md)，先冻结原生扩展的声明、构建隔离、能力、信任、ABI 与发布责任。D-13～D-22 已定 `std.db.<driver>`、静态内置显式开启、独立数据库能力、首版物化和池、SQLite → PostgreSQL → Redis → MySQL。可并行做探针；实现复用前序 SQL/网络骨架，共同约定放 `std.db`。B8 内部收口不授予 B9 发布许可。[registry](../module-registry.json) 基线有 `stdlib.http` 和 `rust.xiao-runtime-http`，没有数据库条目。

[Cargo.toml](../../core/rust/Cargo.toml) 为 MIT、edition 2024、resolver 3、Rust 1.85；[Cargo.lock](../../core/rust/Cargo.lock) 未锁三套驱动、`mysql_common` 或 Tokio。下表是核对发布清单的候选快照，非编译结论。体积为预期增量来源，尚无实测数字。

| 方案与许可 | 收益 | 与 Xiao 的冲突及取舍 |
| --- | --- | --- |
| `mysql =28.0.4`，MIT 或 Apache-2.0 | 同步、语句/认证/池成熟，改动较少，首选对照 | 关默认后可试 `minimal-rust,rustls-tls-ring`，但后者经 `rustls` 特性开启 `tls12,logging`，还引入 `mysql_common`、URL、压缩、socket2、Windows named_pipe 等。自带 DNS、拨号、TLS、缓冲、连接重置不等同 B7/B8。须先证明能注入传输、限制分配、禁止文件请求和中断阻塞调用；仅调 socket 超时不合格。 |
| `mysql_async =0.37.1`，MIT 或 Apache-2.0 | 异步协议，能组合超时与背压 | `minimal-rust,rustls-tls,ring` 可避开默认 zlib/derive；仍需 Tokio net/time/rt、tokio-util、futures、`mysql_common` 和池任务，丢弃 future 不保证服务端取消。与 20P §2.5 冲突。 |
| `sqlx =0.9.1`，MIT 或 Apache-2.0 | 多后端，类型和池完备 | 即使只选 `mysql,runtime-tokio,tls-rustls-ring-webpki`，关宏、迁移、默认特性，仍有异步执行器和通用层；该版清单要求 Rust 1.94.0。宏离线元数据也不能代替 Cargo 离线依赖。 |
| 受限协议，项目自有 MIT，依赖各自许可 | 复用现有传输、运行控制与锁；只保留一种查询结果解码器 | 自负握手、帧、类型、状态机维护。仅依公开协议独立实现，不复制服务器源码、不链接 `libmysqlclient`、不自研密码原语。以双端差分、模糊测试、独立安全审阅为准入条件。 |

**锁定建议**：首选方案不引入上述驱动；沿 `xiao-runtime` 已锁 `rustls =0.23.48`（禁默认，仅 ring/std）、`ring =0.17.14`、`webpki-roots =1.0.12`、`zeroize =1.9.2`，沿 `xiao-runtime-http` 的 `c-ares =13.1.0`（vendored/build-cmake）、`c-ares-sys 13.0.0`；保留 Linux `getrandom =0.2.17` 禁回退策略。目标是零新增外部生产包，新增工作区成员仍需更新锁。`mysql` 对照用独立探针工作区，不让 dev 特性并入发布图。若自研超出边界，只回评能移交 I/O 控制的同步适配或成熟 codec，另审补丁维护人和许可证。

实施批按发布包而非浮动 Git 标签固定版本、源码 checksum、特性、原生源码/根快照摘要、构建工具与目标。核 `core/rust` 和引用它的 `tests/benchmarks` 双锁，查其他消费者；受控预取后断网 `--locked --offline`，缺包直接失败。逐目标导出 normal/build/dev 特性树、SBOM、许可/NOTICE（含 ring 第三方、根数据和 vendored C）、构建脚本、公告库快照及审批；禁止构建期下载、系统库偷换、重复 provider 或生产带测试根。Windows x64 MSVC、Linux x64 GNU、macOS arm64 分别测关/开/HTTP+MySQL 的干净构建、静态库与最终剥符号二进制字节、RSS、符号及动态依赖，先定差额预算再放行；无跨编译或其他目标承诺。

## 2. 入口、权限与凭据

建议 `stdlib/mysql.xiao` 仿 `stdlib/http.xiao`、`tls.xiao`、`regex.xiao` 做薄包装。公开 `std.db.mysql` / `stdlib.db.mysql` 统一成 `stdlib.db.mysql`。`xiao-standard-library/src/lib.rs::canonical_module_identity` 只规范前缀；加载器、标准库清单、导入闭包和源码指纹需显式映射该物理文件，拒绝 `std.mysql` 或同名普通包取得私有 intrinsic。`db-mysql` 构建默认关，启用并不授予访问权限。

| 入场顺序 | 要求 |
| --- | --- |
| 1. ABI、动态类型及归属 | 空槽、非法掩码走既有 ABI 状态；类型错 `X06-RUNTIME-002`，异线程 `010`、异请求/进程实例 `025`（后两者同前缀）。不解引用伪造或失效载荷。 |
| 2. 能力 | B9 候选 `database` bit 9 (`0x200`)，保持默认 `0x7f`，已知位由 `0x1ff` 候选扩至 `0x3ff`。建议内置原生驱动亦要求 bit 4 `native_extension`。依次查 database → native_extension → network (3) → clock (1) → crypto (8)，最小 `0x31a`；若中枢裁定内置豁免 bit 4 则统一 `0x30a`。不得两个掩码择一放行。 |
| 3. 运行控制 | 根取消 `X09-DRIVER-001` 优先根截止 `X09-DRIVER-002`，再子取消 `X06-RUNTIME-027`；随后验句柄存活、参数、协议阶段及本地期限、预算、分配与 I/O。唤醒和发布前重查。受控分配失败 `X06-RUNTIME-011`。 |

含取凭据、建池、借还、ping、语句/事务、可能读写的关闭在内，外部入口每次以请求实际授权复核完整组合。缺位一律 `X06-RUNTIME-026`，先于凭据查取、文件、DNS、socket、poll、TLS 和取熵，连池命中也不能绕过。纯本地结果读取/绑定/释放不触网，建议只验 database 与归属。最后引用释放和请求清退无条件释放本地资源，缺授权不再发包。授权只缩不增；CLI `cli/ts/src/commands/index.ts::requestedCapabilities` 当前仅追加 environment，需另冻显式授权与驱动开关，覆盖源码、便携件、归档和嵌入器。打印示例另需 stdout，不借 environment 隐式取密。

**配置**：`host` 复用 B7 `validate_hostname`（1～253 ASCII 字节，至少两标签，每段 1～63，末段纯字母，小写统一 DNS/SNI/SAN）；拒绝 IP、单标签 localhost、尾点、Unicode、`xn--`、URL、重定向和多主机。TCP 端口 1～65535，约定默认 3306，显式 0 非默认。库名 1～64、用户 1～32 个字节，首版限 ASCII 字母、数字、下划线；库名走协议字段。拒绝 DSN 字符串及 URI userinfo、Unix socket、named pipe、自动本机 socket 探测、环境配置和配置文件；将来的文件入口须先验 filesystem。真实内网私有 CA、自签和 IP-only 部署目前不能直连，须经 B7 另审信任扩展。

**凭据入口是前置工作**：现有 `stdlib/csprng.xiao` 的 `Secret` 可生成、查长度和销毁，不能据此假设可导入口令。建议 B9 由受控宿主经专用内存/继承管道注入一次性配置，用非秘密槽别名取 `DbCredential`，绑定请求、驱动、规范端点、库、用户、认证策略和不可复用的版本号。不得把宿主口令转发到调用者另选的主机。口令 1～256 字节、无 NUL，保持原始字节；不接收源码字符串、argv、DSN 或请求 JSON 中的明文。独连借读至认证结束；池保留受控引用用于新连接；吊销/轮换停止旧代借出、退役旧连接，末引用清零。未完成注入契约前只可用测试专用假凭据。

## 3. 建连和认证

1. 预留槽后用调用线程驱动 c-ares 和非阻塞 TCP；禁解析搜索后缀、代理及后台补拨。最多 16 个地址，整批按宿主端点策略核验，禁未授权回环、链路本地、多播、未指定地址及映射绕行，私网须显式许可。只拨核准地址并核对实际 peer；首版每次只选一个，不跨地址重试。测试独立注入 `db.test` 到回环。
2. 读明文 `HandshakeV10`，核协议 4.1、长度、序号、认证插件及挑战边界。只交集协商所需 `CLIENT_PROTOCOL_41`、`SSL`、`SECURE_CONNECTION`、`PLUGIN_AUTH`、`CONNECT_WITH_DB`、`TRANSACTIONS` 等，缺 SSL 立即关闭。发 `SSLRequest` 后在原 socket 切 TLS；明文阶段不发用户名、库名、挑战响应或密码。首包不可信，禁止据其指定地址、切换策略或加载插件。
3. 走 `xiao-runtime/src/component_support.rs::tls` 的 `client_in`、`feed_in`、`take_in`、`write`、`state`，空 ALPN（无 HTTP 协商），禁 TLS 1.2、0-RTT、会话恢复、密钥日志、自定义 verifier、mTLS 和明文回退。B7 可信墙钟验证链、用途、有效期及 DNS SAN，固定根，不读取系统 CA。TLS 成功后才发 `HandshakeResponse41`；MySQL 序号跨 TLS 升级连续。短写只续后缀；已知截断而未发布的结果丢弃。正常按 B7 `finish`、排空、`eof`、`destroy`，异常限时销毁。
4. `caching_sha2_password` 默认且必测。用锁定 ring 原语与审阅过的协议向量；支持快速认证（`AuthMoreData 0x03` 后仍须最终 OK）和完整认证（`0x04` 只在已验证的 TLS 内交付 NUL 结尾口令）。无 RSA 公钥拉取、明文模式或插件猜测。允许至多一次与固定策略匹配的 `AuthSwitchRequest`，新挑战独立校验；未知插件、重复切换、多因素、`mysql_clear_password`、`sha256_password`、ed25519、PAM 均失败关闭。
5. `mysql_native_password` 在 MySQL 8.4 默认禁用、9.0 已移除。建议仅作显式 legacy 构建和凭据双重开启的兼容档，限验证过的 TLS，须独审 ring 的旧 SHA-1 用途，不给 `std.hash` 加 SHA-1。不得因服务器宣称旧插件就降级。未批准时稳定拒绝，MariaDB 旧认证正例不计通过。认证成功后固定 `utf8mb4`、UTC (`+00:00`)、严格 SQL 模式和 autocommit，逐条核 OK/状态；初始化失败销毁连接。

## 4. 查询协议与值

只开放可信模板的 `SELECT` 与 `INSERT/UPDATE/DELETE`，事务保证限 InnoDB。按保守首关键字白名单和单语句预处理收口；首版拒绝注释（含可执行注释）、分号、会话/事务控制 SQL、DDL、`CALL`、`LOAD DATA`、多语句及 CTE。可保守拒绝含上述分隔符的模板，数据通过绑定传入。SQL 不是安全沙箱，最小权限账户不授 FILE、管理、建对象或执行例程权限。表列名、排序方向只能选预定义模板，`?` 不能代替标识符。禁止拼接、转义模拟、客户端插值、命名参数、数组展开和隐式重试。

| 阶段 | 可执行约束 |
| --- | --- |
| 帧与协商 | 3 字节小端长度 + 1 字节序号，命令从 0 重置，逐包模 256；先验长度/预算再分配。禁压缩、LOCAL_FILES、多语句、MULTI_RESULTS、PS_MULTI_RESULTS、QUERY_ATTRIBUTES、可选元数据及 DEPRECATE_EOF。超长续包拒绝，不拼无界缓冲。 |
| `COM_QUERY` | 仅内部固定会话初始化和 `START TRANSACTION`、`COMMIT`、`ROLLBACK`，只收预期 OK 或 ERR；`COM_PING` 独立。没有用户文本结果集路径。 |
| `COM_STMT_PREPARE` | 包括零参数 SQL。读 id、列数、参数数、各段定义及条件 EOF；以服务端 `num_params` 为准，不能按字符计数（如 `SELECT '?', ?` 只绑一个）。参数数量或结果种类不符在 EXECUTE 前拒绝。 |
| `COM_STMT_EXECUTE` | 单次无游标；按槽序发二进制值。非零参数每次重发完整类型及 unsigned 位，NULL 位图偏移 0，NULL 无值。二进制行头为 `0x00`，位图偏移 2，按实际列定义解码，行阶段不得把它当 OK。按阶段区分 `0xfe` EOF、`0xff` ERR；不支持 `SEND_LONG_DATA`。 |
| 结束 | 限一个 OK 或一个完整结果集；检查最终状态、剩余字节和事务位。`MORE_RESULTS`、意外 `LOCAL INFILE`、错序、截断、歧义或超限均无部分发布，主动断开，绝不打开文件。一次性语句必清；`COM_STMT_CLOSE` 无回包，发送不确定则销毁连接。禁跨租约缓存、自动 reprepare、流水线和流式游标。 |

按列序号从 0 读取，保留列名和重名，不构造异构字典或公开 `dynamic`。类型来自协议 type、flags 和 charset，非显示宽度。以下为候选无损映射：

| MySQL | 绑定 / 读取 | 边界 |
| --- | --- | --- |
| NULL | `bind_null` / `is_null` | 与空串、空 BLOB、0 分离；对 NULL 调具体 getter 报错。 |
| TINY/SHORT/INT24/LONG/LONGLONG | `bind_int` → signed LONGLONG / `get_int` → `int` | 有符号 64 位；TINYINT(1) 仍是数，`bind_bool` 发 0/1。 |
| unsigned 整数 | `bind_uint` / `get_uint` 用 `lint` | 校验 0～18446744073709551615；置 unsigned 标志，禁止绕回负数。 |
| FLOAT/DOUBLE | `bind_float` → DOUBLE / `get_float` → `float` | 只收有限值，单精度无损扩至双精度。 |
| DECIMAL/NEWDECIMAL | `bind_decimal(str)` / `get_decimal` → `str` | 定点十进制文本，无指数；最多 65 位、小数最多 30 位，保留读出 scale。按 NEWDECIMAL 长度编码，需计算显式交 `std.decimal`；不转浮点。 |
| CHAR/VARCHAR/TEXT 与二进制族 | `bind_text` / `get_text` 为 `str`；`bind_blob` / `get_blob` 为 `[int]` | 按字符串族和 binary charset 63 区分，不能单凭 BLOB type 或 `_bin` 排序规则。仅认可已验证 UTF-8 字符集，拒绝坏编码；二进制逐字节 0～255，可含零。 |
| DATE/DATETIME/TIMESTAMP | 绑定走 `bind_text` 加显式 SQL 类型上下文，读 `get_text` | 校验二进制日期、时分秒和微秒，输出 `YYYY-MM-DD` 或 `YYYY-MM-DD HH:MM:SS.ffffff`；TIMESTAMP 按 UTC 会话，DATETIME 不赋时区；零日期、非法日期拒绝。TIME、YEAR 后置。 |
| JSON | `bind_text` 加目标列类型 / `get_text` | MySQL JSON 按 UTF-8 文本，MariaDB JSON 为 LONGTEXT 别名；显式 `std.json.parse`，不承诺键序或空白相同。 |

BIT、几何、向量、未验证字符集及未知类型拒绝，不猜解。`exec` 返回独立命令结果，`rows_affected`、`insert_id` 取该 OK 的无符号值（`lint`）；禁 `CLIENT_FOUND_ROWS`，UPDATE 报实际改变数；无生成值时保留协议 0，多行不推导后续 ID。另给 `warning_count`，不取原始警告。`query` 只返回行结果，空集保留列定义，禁止把行数当影响数。

## 5. API 与所有权草案

下列为签名表，`C/S/T/R/P/K` 分别简写 `MysqlConnection/MysqlStatement/MysqlTransaction/MysqlResult/MysqlPool/DbCredential`，不是新增语言语法。`R` 区分行集、命令两种形态；表中省略返回值均为 `none`，超时参数以毫秒计。`K` 由公共层提供，已绑定端点，传入的配置只作一致性确认。普通 `close` 类操作在同一归属内幂等。

| 操作 | 候选签名 | 约束 |
| --- | --- | --- |
| 凭据和连接 | `credential(str slot) -> K`、`credential_close(K k)`、`connect(str host, int port, str db, str user, K k, int ms) -> C`、`ping(C c, int ms)`、`close(C c)` | 连接独占。凭据关闭释放调用者引用；宿主撤销作用于整代。`ping` 不重连。 |
| 池 | `pool_open(str host, int port, str db, str user, K k, int max) -> P`、`acquire(P p, int ms) -> C`、`release(C c)`、`pool_close(P p)` | 惰性建连。`release` 只归还有效租约，`close` 对租约表示丢弃并归还配额。 |
| 准备与绑定 | `prepare(C c, str sql, int ms) -> S`、`param_count(S s) -> int`、`bind_null(S s, int i)`、`bind_int(S s, int i, int v)`、`clear(S s)` | §4 其他 `bind_*` 同形，值类型依表。0 基，越界、漏绑、重复绑定拒绝；改值先 clear。 |
| 执行 | `query(S s, int ms) -> R`、`exec(S s, int ms) -> R`、`statement_close(S s)` | 每次执行尝试结束清除参数，即使失败；下次必须全绑。查询和命令不可混用。无需隐式语句缓存。 |
| 结果 | `row_count(R r) -> int`、`column_count(R r) -> int`、`column_name(R r, int col) -> str`、`column_kind(R r, int col) -> str`、`is_null(R r, int row, int col) -> bool`、`get_int(R r, int row, int col) -> int` | 其他 `get_*` 同形；按索引本地读取代替网络 `step/fetch`。类型、形态或范围错误不改游标。 |
| 命令与释放 | `rows_affected(R r) -> lint`、`insert_id(R r) -> lint`、`warning_count(R r) -> int`、`result_close(R r)` | 物化成功才发布；结果独立于语句、事务和连接，关闭后所有别名失效。 |
| 事务 | `begin(C c, int ms) -> T`、`tx_prepare(T t, str sql, int ms) -> S`、`commit(T t, int ms)`、`rollback(T t, int ms)`、`transaction_close(T t)` | 不嵌套；独占对应租约。未终结的 `transaction_close` 等价限时回滚。 |

**状态规则**：句柄记录运行实例、请求、线程、槽、代际、父身份和租约代。别名不复制底层资源；禁止伪造、比较、哈希、容器/全局/闭包逃逸、常量化、XCON、跨线程和持久化。一个连接仅一条在途命令。`begin` 前须关普通语句，事务内只能 `tx_prepare`；先关事务语句再终结，提交/回滚一旦进入终结阶段即消费 T。对完整服务器 ERR，事务保守转 rollback-only；死锁已整笔回滚或协议状态不确定时使 T 失效并丢弃 C，绝不误作 autocommit 继续执行。禁保存点、分布式事务、隔离级别切换和隐式提交语句。

有序关闭先拒绝新工作、作废借用代、清绑定和语句、回滚未完成事务，再重置归还或物理关闭。正常关闭失败可报告清理错误，已有主错时只追加脱敏 suppressed。中断、协议失步或 Drop 无法安全发包时直接断开，不等待不可信对端；不得承诺已回滚。请求退出收完结果、凭据、队列和配额，所有路径只释放一次。

**池策略**：首版每请求每线程显式建池，跨线程并发用各自的池/连接，共用进程和目标配额；不把 B7 TLS 句柄在线程间移交。池键含所有者、驱动、规范 host/port、核准 peer IP、库、用户、凭据版本、认证档、TLS 策略/根摘要、会话设置。每次借出重验授权、解析集合、期限及空闲边界，拒绝残留数据。到龄、身份变更和陈旧连接在出借前淘汰。只允许显式 `connect/acquire` 创建连接；已借出后断链不换连接、不重放、不补发 COMMIT。

归还须在原授权和期限内完成回滚、`COM_RESET_CONNECTION`、OK 状态确认、重新应用库/字符集/时区/SQL 模式并更新代际；清除临时表、用户变量、服务端语句、锁和 last-insert 状态须有真库证明。任何一步失败、未读尽、取消或重置能力未证实时销毁；不能把仅执行 `ROLLBACK` 当作重置。无定时后台清扫，借还、宿主安全点和关闭时淘汰。`open → draining → closed`：禁止新借、唤醒等待者、立即清空闲，所属线程未归还的空闲租约作废并限时回滚；宿主并发停机只允许在途命令在原期限和 drain 的较短者内结束，逾期强制断开，迟到归还不能复活池。

## 6. 等待、取消与预算

参照 [B8-0](20o-b8-0-freeze.md)、[B8 计划](20o-b8-http-plan.md) 及 `xiao-runtime-http/src/http/{budget,host,client/dns,client/transport}.rs`。同步调用会占用当前 Xiao 执行线程；非阻塞 socket、可唤醒 poll、c-ares channel 和 B3 检查点使它能及时交还控制。其他任务要并行，显式使用既有工作线程并各自建连。无 Tokio、隐藏 worker、逐次开线程、阻塞 `getaddrinfo` 或持全局锁等待。B8 这些接口多为组件私有；由 B9 公共批提取或提供窄适配，复跑 B8，不能直接套 HTTP ALPN、地址策略或池。

以下是**待压测的硬上限建议**，包括元数据和错误路径；更小的宿主、共享 DB、B7 预算先到先停，调用者不能调高。所有时长使用单调绝对期限，入场计时，0 和负数无效。

| 项 | 候选预算和计费规则 |
| --- | --- |
| 建连 / 获取 | `connect` 1～5,000 ms，DNS 最多 1,000 ms，TCP 最多 2,000 ms，握手、认证及初始化共用余量。`acquire` 1～5,000 ms，含排队、重验和建连，不重置时钟。 |
| 读写 / 查询 | 无有效读写进展 2,000 ms；`prepare/query/exec`、事务操作 1～30,000 ms，`ping` 最多 2,000 ms。局部进展不延长总期限。每次取根、操作、阶段、无进展、连接寿命、TLS 剩余期限中的最小值。 |
| 响应取消 / 清退 | poll 片段 ≤5 ms 并注册取消唤醒；自有循环每 4,096 字节或 1,024 项检查，依赖调用前后、写前、分配前、发布前复查。单次有序清退含回滚、重置、TLS 结束共 ≤2,000 ms，根中断不另等。片段不是系统调用耗时保证。 |
| SQL / 参数 | 单条 UTF-8 1～65,536 字节，无 NUL；≤256 个参数，单值 ≤256 KiB，值总计 ≤1 MiB。协议帧 payload ≤2 MiB，计入前缀、位图和类型后再检；认证阶段单包 ≤16 KiB，最多 8 个 MySQL 握手包。 |
| 结果 | ≤128 列、≤10,000 行、≤100,000 单元格，单字段 ≤256 KiB；单结果 MySQL 包合计和解码后紧凑数据各 ≤4 MiB，含列名、长度、NULL 和索引开销。零长值也计单元。跨界整份失败，不返回截断成功。 |
| 活资源 | 进程 ≤16 条物理连接、每规范目标和每 peer 各 ≤8、每请求 ≤8，均含建连中/空闲/清退中；每连接 ≤8 条语句、1 个事务。每请求 ≤16 个结果、≤4 个池；池容量 1～4，最小空闲 0，空闲 10 s，物理寿命 90 s。 |
| 等待 | 本线程池全租出且只能自己归还时立即 `DB_POOL_BUSY`，不能自等。跨线程共享的目标/进程名额按 FIFO 等待，进程最多 32 个等待者，队满立即拒绝；取消移除预约并唤醒下一位。 |
| 内存 / TLS | 驱动私有内存每请求 ≤64 MiB、进程 ≤256 MiB，实计容量、扩容并存、解码、暂存与 `[int]` 展开成本，不能按一字节一个 RuntimeValue 估算。另受 B7 会话 32 槽、120,000 ms、单片 16,384 字节、握手各向 256 KiB、线上各向 16 MiB 等限制。 |

TLS 创建时以连接剩余寿命设不可续期的 B7 会话期限，另用更短建连截止约束握手；不可把短的建连时长误作池寿命，也不得因新查询延长 TLS。组件侧逐向记实际密文字节并留控制包空间，任一方向达到 10 MiB 后停止新操作、关闭退役；B7 内部先触限仍整次失败。用 checked arithmetic 预扣，超限拒绝；部分读取后越界必须断开。只在句柄交付点原子转移预约，失败释放全部临时额度。

**取消分界**：使用已有根/子任务取消信号，由所属线程取消 DNS、注销 poll、关闭 socket、销毁会话，不提供跨线程 `cancel(C)`。未发出执行包时保证未执行；发出后至收到完整终态前，写入或 COMMIT 的结果可能未知。即使最后只剩发布前取消，根身份优先、禁止发布结果、连接不回池；调用方应按业务幂等键另连核对。断连不保证服务端立即停止。首版不发 `KILL QUERY`：需第二条已授权控制连接，涉及权限、连接 ID 复用、误杀下一次请求与额外限额；它也不结束整个事务。后续需独立审批并证明目标租约保持、限时确认、失败断开，不能以成功发送当作回滚证明。

## 7. 错误与脱敏

建议 `error_code(e)` 只返回共享 `DB_*` 稳定码；`MYERR` 表示内部 MySQL 诊断域，不是新的语言错误对象。保留可审计的闭合 cause（阶段、已知 errno 与 SQLSTATE 枚举、执行结果是否确定）、suppressed 和源码位置。下表为映射提案，非新增既有 `X06` 编号。按 §2 中断优先级裁决，其次本地截止，再处理完整 ERR；未协商 4.1 的首包 ERR 允许无 SQLSTATE，其余须校验 `#` 与五位大写字母/数字。未知合法组合归 generic；不匹配时不得只信 SQLSTATE 类别。

| 条件 / MYERR 例 | 稳定码建议 | 处理 |
| --- | --- | --- |
| 地址、端口、超时值、绑定数量或值型非法 | `DB_INVALID_OPTION` / `DB_BIND` / `DB_TYPE` | 不发执行包；错误 getter 不破坏已物化结果。 |
| DNS、拒连 / TLS 验证或握手失败 | `DB_CONNECT` / `DB_TLS` | 不降级；无认证成功句柄。 |
| `1045/28000`、插件不可用 / `1044/42000`、`1142/42000` | `DB_AUTH`、`DB_AUTH_UNSUPPORTED` / `DB_PERMISSION` | 区分认证和授权，不回显账户。 |
| `1062/23000`、`1451/23000`、`1452/23000` | `DB_CONSTRAINT` | 不泄露冲突值、索引或对象。 |
| `1064/42000` / `1146/42S02` / 其他合规 ERR | `DB_SYNTAX` / `DB_NOT_FOUND` / `DB_SERVER` | 不解析本地化消息。 |
| `1213/40001` / `1205/HY000` | `DB_DEADLOCK` / `DB_LOCK_TIMEOUT` | 锁等待不等于整笔回滚；保守按 §5 处置。 |
| `1317/70100` / `3024/HY000` | `DB_INTERRUPTED` / `DB_SERVER_TIMEOUT` | 服务端终止，区别于本地取消和期限。 |
| 本地截止、池获取截止、无法排队 | `DB_TIMEOUT` / `DB_POOL_TIMEOUT` / `DB_POOL_BUSY` | ResourceError；阶段区分 connect/read/write/query。 |
| 超额、失步、已知但未支持的特性 | `DB_LIMIT` / `DB_PROTOCOL` / `DB_UNSUPPORTED` | 超额为 ResourceError；未消费完整包则弃连。 |
| 已关闭或过期租约 / 活句柄顺序错误 | `X06-RUNTIME-025` / `DB_STATE` | 重复 close 除外；绝不触碰新代。 |
| 空闲断链 / 写入或提交已发出但失去确认 | `DB_DISCONNECTED` / `DB_OUTCOME_UNKNOWN` | 永不自动重试。如根取消或本地超时优先，保留该身份并记录不确定性。 |

生产诊断仅稳定码、固定操作名、静态模板与脱敏计数，拒绝原始 ERR/OK info、驱动 `Display/Debug`、端点、库/用户、SQL/参数/列值、DSN、口令、挑战响应、证书和包转储进入错误链、日志、trace、指标、缓存或证据。归档不得序列化运行期凭据；源码字面量会进入编译产物，示例也只能含非秘密模板。使用 `zeroize` 清受控口令、认证中间值、绑定和临时包缓冲，覆盖取消、异常和末引用；禁止生成隐式副本。调用方已经持有的值、依赖内部副本、内核和服务端留存不承诺可擦除，独审确认残余风险。

## 8. Runtime、ABI 与身份

参考 [B6 载体](20o-b6-0-freeze.md)、[B7 冻结](20o-b7-0-freeze.md)、[B8 收口](20o-b8-4-closeout-plan.md)。以下路径相对 `core/rust/crates/`，均为后续修改点：

1. `xiao-runtime-db` 负责能力、预算、运行控制、凭据、错误和 SQL 公共约定；`xiao-runtime-mysql` 依赖它和核心 `component_support`，仿 `xiao-runtime-http` 分 `rlib`/`staticlib`，拥有协议和句柄载荷。核心不反向依赖；同进程只保留一套资源计数、TLS 和 provider。禁止动态插件发现、命令行客户端代理或向外暴露 Rust 布局。
2. `xiao-intrinsics/intrinsics.json` 追加私有绑定、签名、效果、能力组合与错误顺序；同步语法/类型/生命周期、IR、TAC、VM 和 LLVM 静态及动态 lowering。`xiao-vm/src/semantics/data_intrinsics.rs` 按请求持有上下文，与原生共用操作内核。`xiao-runtime-abi/src/native_http.rs` 为 C 入口参照：`xiao_runtime_mysql_*`，输入 `const XiaoValue*`，独立 `XiaoValue* out`，末尾 `uint64_t capabilities`，返回 `int32_t` 状态；16 字节槽，借入不偷所有权，成功才替换结果，失败不发布，禁止 panic 穿越边界。
3. 基线 Runtime ABI 1.25、生成器 33、intrinsic 至 178（100 墓碑）、`XiaoValueTag` 至 30、TAC 类型至 31。由 B9 共表追加、不复用；若从该基线统一升级，候选 1.26 / 34，后端不得自行抢号。标准库接口 1、TAC ABI 1、`.xiaoc`/`.xar` 外层 1.0、归档索引 1.1 仅在可兼容表达时保留；新增必选编码另裁定。
4. `xiao-driver/src/archive_closure.rs::http_requirements` 当前以 HTTP 为条件，扩到实际可达 DB 调用及能力并集，不能要求同时导入 HTTP。联动 `data_dependencies.rs`、`xiao-codegen-llvm/src/toolchain.rs`、`xiao-xar`、CLI、VM 与原生预检；绑定规范模块、stdlib tree、intrinsic 摘要、掩码、生成器、ABI 区间、目标、优化、特性、锁/根、组件归档指纹。检查 core-only、HTTP-only、MySQL-only、并用四种链接，验 COFF Complete、ELF/Mach-O 符号和依赖，不带测试根或无关组件。
5. 旧读者拒未知能力位；同代冷热缓存、删源回放、混代双向、缺特性、错库/篡改摘要都要覆盖。源码可用的陈旧缓存按原流程重建；不可兼容 `.xiaoc` → `X11-XIAOC-001`，`.xar`/原生元数据 → `X17-XAR-007`，初始化前退出 2、零用户事件。与运行期缺授权 `026` 区分，导入本身不联网。

## 9. 受控验证与登记

测试候选固定 **MySQL 8.4.13.1**（8.4 安全更新）和 **MariaDB Community 11.4.14**，开工时先确认目标平台包可得、审计记录、再分发许可、实际运行版本及 SHA-256；没有对应包则另审固定补丁版，不自动取 latest。只对跑过的版本、平台、认证档和特性声明支持。MySQL 8.0、9.x、代理、云厂商变体、复制/binlog、X Protocol、MariaDB 扩展能力和其他认证均不外推。MariaDB 限共同 4.1 帧、TLS 1.3、获批插件、同一查询子集；单测其握手标志、排序规则编号、JSON、DECIMAL、错误码和 RESET 行为，禁止只看版本字符串猜兼容。

**测试设施**：现有 [workspace-gates](../../.github/workflows/workspace-gates.yml) 是 `ubuntu-24.04`、40 分钟、执行 `tools/gates/run.sh`，未声明数据库服务。不能由 runner 名称或本机有 Docker CLI 推断 daemon、镜像或权限可用。建议拆成并行作业，数据库服务生命周期属于夹具，驱动绝不启动外部命令。

1. 每次变更三平台跑纯帧向量、假单调钟、可控分片/短写和单进程回环协议替身。独立脚本预置报文与期望命令，不复用被测编解码器。专用证据构建仿 B8 `tls-test-support`，只把 `db.test` 解析到 `127.0.0.1` / `::1`、注入临时测试 CA，证书含正确 SAN，仍验证链和名称。明文只限替身的内存协议层或回环负例。生产构建必须拒绝测试证书，不能声称覆盖公网 CA。
2. Linux 真库按引擎分 job。有 Docker 时离线加载预置、摘要固定的镜像，禁止 pull 和外连，只发布到回环动态端口。无 Docker 时从受控预置包直接以非特权子进程运行 `mysqld` / `mariadbd`，各用独立临时 datadir、私有管理 socket、回环随机端口、禁外部监听和 LOCAL INFILE。专用初始化器建固定 InnoDB 表、临时最小权限用户和 TLS；管理凭据不交驱动。主动就绪探测带 30 s 截止，失败也须停子进程、回收目录、端口和密钥，不碰宿主已有实例。
3. 运行阶段无公网 DNS、镜像仓库、包管理器或共享数据库依赖。缺 daemon 且缺受信二进制时保留替身结果，真库项标 `uncovered`，必测 job 不得绿灯。Windows/macOS 如无真库仅登记协议、回环和失败证据；参考 D-22，MySQL 的最低服务平台集合需 B9 确认。替身不能证明真库事务、认证或跨产品兼容。

| 覆盖面 | 必检样本与通过条件 |
| --- | --- |
| 权限与载体 | 默认、全零、仅 network、B8 `0x10a`、最小掩码逐位移除及完整组合；从 VM、C ABI 和归档分别调用。缺位时凭据、DNS、socket、poll、熵、文件计数为零，并用 OS 观测复核。验证 §8 四种链接与混代矩阵。 |
| 认证 / TLS | 新账户冷认证、断开后再次登录命中缓存、错误口令、切换、插件拒绝；legacy 开关双向。无 SSL、错名、过期、未知根、TLS 1.2、握手停顿、截断，验证未认证不交付凭据、无降级、无重拨。 |
| 协议与数据 | SQL 中字面 `?`、缺绑/多绑、引号和分号作为数据、复用语句清槽、NULL 位图跨字节、空串/零字节、整数两端、精确小数、闰日及 JSON；核零行、同名列、UPDATE 未改值为 0、insert_id。逐项上限及 +1、乱序、超长、额外结果、LOCAL INFILE 无文件访问，错误无半份结果。 |
| 事务与错误 | 双连接验证 commit 可见、rollback/显式关闭不可见；唯一键、外键、死锁、锁等待、未知 ERR 和畸形 SQLSTATE。模拟提交确认前断链，观察写入次数 ≤1；不确定结果需独立会话核对。 |
| 取消与池 | 在排队、DNS、拨号、TLS、认证、写、首行、慢行、最终发布、重置和 drain 注入取消/到期；受控锁等待验真库延迟。测线程隔离、旧代别名、凭据轮换、目标并发、池满及取消竞争。用夹具辅助写入会话状态，确认归还后无串户。 |
| 泄漏与性能 | 口令、绑定、模拟 ERR 放不同哨兵；查 stdout/stderr、Debug、错误链、日志、证据、缓存与归档，无运行期哨兵。分配失败和异常清退后检查 socket、DNS channel、TLS、语句、等待者、预约及私有缓冲回到基线；至少 1,000 轮借还/取消后复核服务端连接和语句数，记录峰值、吞吐、p95/p99 与最慢取消。 |

**文档与证据**：实现落地才新增 `stdlib.db.mysql`、`rust.xiao-runtime-mysql` 的 draft，公共层由 B9 单独登记。`docs/module-registry.json` 只列真实 `code/tests/usedocs` 路径，`stage` 先核 schema 与实际校验器（当前 B8 例的连字符与 schema 正则不符，不照抄）。规划 `docs/UseDocs/library/mysql.md` 按 20P 十项覆盖，补模块说明和两套索引。`tests/fixtures/docs/mysql/` 中提供两种导入、事务绑定读写和错误处理完整程序，用受控服务运行，固定输出如 `1` 加 LF，逐字核对 VM、原生 O0/O3 的 stdout、stderr 与退出码。成功 0、静态错 1、根中断/载体拒绝 2、未捕获运行错 3。

参考 `xiao-driver/tests/support/b8_carrier.rs`、`tools/gates/b8-native.py`、`b8-runtime-archives.py`、`b8-pressure.py`。归档提交、run/job/attempt、工具链、平台、服务端包、锁/特性/根、二进制与夹具摘要、限额、原始失败和复跑结论，证据仅保留脱敏结果。真库必测、教程黄金、独审、三平台维护回归、workspace gates、docs/usedocs/layout/coverage 与链接全过再改 verified；MariaDB 未覆盖须从支持声明排除。verified 不替代产品发布授权。

## 10. 拆分与裁定

假设 B9 公共能力、凭据、SQL 资源及可取消传输已可用。以下为单后端净人日估算，含专项测试，不含公共层开发、外部审批和 CI 等待。

| 工作包 | 人日 | 退出条件 |
| --- | ---: | --- |
| M0 契约与依赖探针 | 3～4 | 核双锁、MSRV、三平台增量，比较同步候选与子集，冻结协议矩阵和退出阈值。 |
| M1 网络、认证及独立替身 | 5～7 | 冷热认证和 TLS 正反例、取消及零副作用通过；替身可与 M2 并行。 |
| M2 预处理与结果 | 5～7 | 帧向量、无损类型、限额、错误、差分和模糊测试通过。 |
| M3 事务、配额与池 | 4～6 | 双会话验证、重置、超时、取消、资源归零通过。 |
| M4 语言、组件与载体 | 4～6 | API 冻结后可并行；VM/LLVM、CLI、归档、缓存和符号一致。 |
| M5 服务、教程与验收 | 4～6 | 三平台、压力、离线真库、独立审阅和文档门禁齐备。 |

合计 **25～36 人日**，legacy 认证与 MariaDB 真库全套另估 3～5 人日。先裁定：① 独立 database 位、内置组件是否叠加 native_extension、CLI 授权与凭据注入；② 命名到文件的映射、共享错误/值、ABI 和缓存版本；③ 是否接受受限协议的维护责任、仅公有根与 DNS 的部署限制、旧认证例外；④ B7 短会话下的池收益、限额和三平台真库门槛。若会话重置、取消唤醒、旧认证或内存峰值缺证，分别禁止复用、阻断验收、关闭兼容档或收紧上限，不降低现有冻结标准。

## 11. 上游核对索引

2026-12-21 查阅。按文档名、版本和小节定位；实施批应把实际包与证据摘要一并存档。

- Docs.rs 发布清单及特性表：`mysql 28.0.4` 的 `Cargo.toml.orig`、`rustls-tls-ring → rustls`；`mysql_async 0.37.1` 的 `minimal-rust`、`rustls-tls`、`ring`；SQLx 上游 `v0.9.1/Cargo.toml` 的 `workspace.package.rust-version` 和 `features`。
- MySQL Server 8.4 Developer Documentation：Connection Phase、COM_STMT_PREPARE、COM_STMT_EXECUTE、Binary Protocol Resultset / NULL-Bitmap。MySQL 8.4 Reference Manual §8.4.1.1、§8.4.1.2、§15.7.8.4；8.4 C API §5.4.67 `mysql_reset_connection()`；8.4 Error Reference 第 2 章。
- MySQL 8.4 Release Notes：Changes in MySQL 8.4.13.1（2026-11-24）；MariaDB Community Server Q4 2026 maintenance releases（2026-11-16）及 MariaDB Server 文档 JSON Data Type。GitHub Actions 文档 Communicating with Docker service containers 的 runner 条件。
