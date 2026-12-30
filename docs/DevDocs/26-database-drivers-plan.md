# 26-DB-ARCH：数据库驱动首版架构与契约草案

> 2026-12-21，研究基线 `717e17e6`。本页是 B9 冻结输入。文中的新编号、签名、阈值、依赖和工期均为建议；本批不分配位或符号，不改变 frozen 契约、产品、索引或 registry，不授权开工或发布。

**建议先交付一个可运行的 SQLite 文件切片**：受控任务内建表、绑定写入、回滚、重开读取，VM 和原生输出相同。P0 先签公共边界及 SQLite 子表，网络三组可并行做隔离探针，不让认证、服务镜像和网络依赖阻塞该切片。单连接切片仅供内部试用，首批验收包含显式有界池。

依据：[20N-G](20n-standard-library-expansion-roadmap.md)、[20O 总纲](20o-official-library-program.md)、[20P §二至六](20p-day1-library-architecture.md)、[B8 给 B9 的交接](assets/20o-b8/entry-20261213-b8-final/b9-handoff.md)。D-13 至 D-22 已定模块名、静态内置、独立能力、全量物化、池、顺序和证据。**P2 Redis、P3 PgSQL 是工作包编号；按 D-19 接入主线和上线依次为 P1 SQLite → P3 PostgreSQL → P2 Redis → P4 MySQL**。换序须另签。B8 已内部收口，未授权产品发布；本基线没有已登记的数据库模块。

## 1. 首版边界

| 驱动及首测对象（P0 锁精确版本） | 可依赖的最小行为 | 失败关闭或后置 |
| --- | --- | --- |
| `std.db.sqlite`，随构建固定的 SQLite 3 | 本地文件 `ro/rw/create`、测试私有内存库；单条普通 `CREATE TABLE` 建表，DML、查询、显式事务、绑定、文件池 | 禁 URI、ATTACH/DETACH、用户 PRAGMA、VACUUM、扩展、虚表、触发器和共享缓存；不承诺 WAL、跨进程池或网络盘 |
| `std.db.postgres`，PostgreSQL 18 | TCP、SSLRequest、TLS、SCRAM-SHA-256；扩展查询 Parse/Bind/Describe/Execute/Sync、事务、池 | 无简单查询回退、明文密码、MD5、COPY、通知、数组、游标、流水线或透明重连 |
| `std.db.redis`，单节点 RESP2 | TLS 后 ACL AUTH，DB 0；PING、GET、SET、DEL、EXISTS、MGET、INCR、EXPIRE、TTL，二进制键值、池 | 无任意命令、RESP3、Cluster、Sentinel、订阅、阻塞命令、脚本、MULTI/EXEC、批管线；MOVED/ASK 不跟随 |
| `std.db.mysql`，MySQL 8.4 / InnoDB | TCP、协议 4.1、SSLRequest、TLS、`caching_sha2_password`、`utf8mb4`；COM_STMT_PREPARE/EXECUTE/CLOSE、事务、池 | 禁本地文件请求、隐式 socket、插件切换到未许可机制、多语句/多结果、隐式提交 DDL；不外推 MariaDB |

SQL 公共子集：已建表的单条 `SELECT` 及 `INSERT/UPDATE/DELETE`，单结果，显式列、简单筛选/排序/限制，DML 不带 RETURNING。网络库 schema 由隔离夹具或部署方预建。首版不做 ORM、方言翻译、迁移工具、连接迁移、分布式事务、嵌套事务、存储过程、自动重试、流式大结果或 LOB。首测版本是互操作目标，不代表已验证。

**SQL 是受信结构，外部值只走绑定。** P0 为每方言冻结允许的 AST 节点、标识符和函数清单（候选 `sqlparser` 对照后端）；拒绝注释、可执行注释、事务控制、会话设置、文件操作、未列函数和多语句。禁字符串拆分、正则计数、插值和客户端模拟 prepare。限制解析深度和工作量；SQLite 再用 authorizer 和 prepare 尾段校验，Pg 用单条 Parse，MySQL 禁 MULTI_STATEMENTS/LOCAL_FILES 并核对服务端元数据。存在歧义即拒绝；不把 SQL 过滤当服务器权限隔离，部署用最小权限账户和受控 schema。测试注入样本作为**值**原样往返，标识符只能由应用白名单选择。

## 2. 内置扩展、依赖与链接

**冻结一个封闭的内置扩展契约**（D-15）：每驱动登记规范模块、目标、feature、依赖及摘要、入口签名/效果/能力、资源标签、错误序、限额、维护者和审阅凭据。只接受工具链发布清单内的静态组件；普通包不能声明底层 intrinsic、替换实现或加载库。进程内隔离靠类型、请求、预算和宿主权限，不声称有内存沙箱；SQLite C 与各解析器均进可信计算基。无 shell/CLI 代理。动态插件能独立升级，但需另定签名信任、加载隔离、卸载生命周期和跨版本 ABI；首版不开放 `dlopen` 或任意 FFI。

| 边界 | 实施责任 |
| --- | --- |
| `xiao-runtime`、`xiao-runtime-abi` | 仅增值标签、`ComponentHandle`/生命周期及稳定 C 声明。沿用 `component_support`、请求控制和 B7 TLS 内核；核心不反向依赖数据库实现。 |
| `xiao-runtime-db`（rlib） | `DbContext`、配额、期限、池状态机、绑定/物化、脱敏错误、公用网络适配。定义内部 `Backend` 约定及自有字节消息；无供应商对象出界，不依赖具体驱动。 |
| `xiao-runtime-{sqlite,postgres,redis,mysql}`（rlib） | 仅依赖共享层及各自审定库；负责协议、受限操作、类型映射、会话复位与关闭。驱动独立 feature `db-{sqlite,postgres,redis,mysql}`，默认关。 |
| `xiao-runtime-db-host`（rlib + staticlib） | 单向依赖共享层和启用的驱动，按清单生成 VM 分派与 C 符号；VM 链 rlib，原生按实际需求构建/选取一份组合增量库，防止每后端带一套 Runtime、池计数或分配器。 |

参照 [B6](20o-b6-0-freeze.md)、[B7](20o-b7-0-freeze.md)、[B8 冻结](20o-b8-0-freeze.md) 和 [HTTP 计划](20o-b8-http-plan.md)。`xiao-runtime-http` 的 `http/{budget,host,client/dns}.rs` 是内部实现，不是公共 API。将可复用的可取消 DNS、非阻塞传输提取到受审私有层须单独证明 B8 等价；禁止 DB 依赖 HTTP 请求语义，禁止核心带入 c-ares。无法等价时先用独立适配、共享已锁底层库，验证同进程符号唯一。

**候选与淘汰条件**（未选版）：SQLite 首选 `rusqlite` + `libsqlite3-sys` bundled，最小 hooks/limits 与预生成绑定。固定 amalgamation 摘要、C 宏、编译器/SDK/CRT，核实禁扩展、线程模式、内存临时存储及实际 `compile_options`；不接受宿主自动探测。系统 SQLite 仅作另签的发行版备选，须同等功能/补丁/ABI 证据，禁止失败后回落。Redis 探测 `redis-protocol` RESP2；Pg 探测 `postgres-protocol`，对照 `tokio-postgres` 的 `connect_raw`；MySQL 探测 `mysql_common`，对照成熟完整客户端。优先能接管传输、限制预分配、复用成熟认证的方案。若只能隐藏启动执行器、换 TLS、自动重试、缓存口令、整包无界分配或自研密码/完整协议栈，阻断该驱动，换库复审。

`core/rust/Cargo.toml` 为 edition 2024、声明 Rust 1.85，工作流固定 1.96.0。基线锁有 `rustls 0.23.48`、`ring 0.17.14`、`webpki-roots 1.0.12`、`zeroize 1.9.2` 和 c-ares，未锁上述 DB 驱动或 Tokio。按目标核 MSRV、关默认特性、精确版及传递特性合并、构建脚本、撤回/公告、源码与索引校验、许可原文/NOTICE、SBOM；分开审查 SQLite 公有领域来源、Rust 绑定许可、MySQL 客户端链接义务和 Redis 等服务器镜像再分发条件。同步 `core/rust/Cargo.lock` 与 `tests/benchmarks/Cargo.lock`。受控预取后隔离重放 `--locked --offline`，缺包立即失败；`controlled-cargo.py` 注入 `--locked` 本身不证明离线。

Windows x64 MSVC、Linux x64 GNU、macOS ARM64 分别构建，交叉编译固定目标 C 工具链与 sysroot，禁止链接宿主库；目标上运行方可宣称支持。按 `tools/gates/b8-runtime-archives.py` 核对并去除完全一致的共享成员和重复分配器，验证 core、HTTP、DB 联合链接；差异或重符号即失败。核对 ELF/Mach-O/COFF 导出、动态依赖、COFF 成员归属与 Complete、O0 死引用裁剪。对无 DB、单驱动、全开、HTTP+DB 记录最终二进制、静态库、冷启动、RSS 差值；无 DB 不带驱动或 SQLite 符号。P0 实测设独立预算，不放宽现有体积门禁。

## 3. 权限、连接身份与凭据

按 [20D 当前表](20d-capability-context.md) 和 D-16，建议新增 `database` bit 9（`0x200`），已知 `0x1ff → 0x3ff`，默认仍 `0x7f`。网络/文件权限不能代替数据库授权。静态官方内核按 B6 至 B8 先例不请求 `native_extension`；若另批开放动态加载，须再叠加 bit 4。新组合按下表顺序逐位检查，缺第一项沿用 `X06-RUNTIME-026` 及能力名，便于现有宿主和 `error_code` 识别。

| 操作 | 最低掩码（不含打印等） | 检查时点 |
| --- | --- | --- |
| SQLite 文件及其池、语句、事务 | `database → filesystem`，`0x201` | 在路径解析、stat、打开、初始化 SQLite、临时文件及 journal 前。测试内存入口首版也保守要求同掩码，防隐式落盘。 |
| Pg/MySQL/Redis 连接、池和外部操作 | `database → network → clock → crypto`，`0x30a` | 取凭据、DNS、socket/poll、计时取熵和 TLS 前。明文仅独立测试构建、固定回环、虚拟凭据，仍走同掩码。 |
| 已物化读取、本地绑定与释放 | `database`，`0x200` | 仅触及当前请求内存；凡可能访问后端的操作（含显式回滚、归还、关闭）声明该驱动全组合。 |

每次入口用不可变请求授权与 C 调用掩码交集；无受控请求拒绝，不接受伪造全位。归档及原生启动只核验需求，绝不授予。池借出与每次操作复核身份和授权；缺位不取连接、不占额度。析构只凭创建期授权回收既有资源，不读新配置、不新建连接。内部期限走 B3 单调控制，不暴露用户时钟值。

- SQLite 按 [std.fs](../UseDocs/library/fs.md) 的工作目录、宿主权限和路径字节上限，另限受控本地目录及普通文件。拒绝 NUL、URI、特殊文件、UNC、越界路径及链接/重解析点；受控根与父目录须不可由不可信方替换。以 VFS 打开时的身份校验覆盖主文件和同目录 journal，不能只做一次 realpath。拒绝不支持的既有 WAL 库、禁外部临时溢写、禁 `load_extension`、`trusted_schema` 关闭；内存库测试观测零业务文件。无法证明路径隔离时只开隔离临时目录探针。
- 网络只用宿主逐请求注入的命名 profile：`driver, host, port, database/DB0, user, credential_ref, generation, allowed_peers, TLS policy`。源码只见非秘密别名，宿主将别名绑定到目标和账户，禁止任意改址携带密码。无 DSN、URL 密码、环境自动发现、命令行明文或编译期密钥。`std.csprng.read` 生成随机 `Secret`，不能当密码导入器。建议受控启动器通过独立继承的单次只读管道交付秘密，嵌入宿主可注入等价只读 provider；须另签协议，未配置即 `DB_CONFIG`。声明和审计只留非敏感标识。
- 借用凭据只到认证结束；运行时拥有的密码、挑战材料、令牌和临时缓冲成功/错误/取消均清零，provider 在撤销或请求结束时销毁。禁依赖 logger、key log、DSN、SQL、参数、行、路径、原始服务端消息进入 Debug、异常链、协议帧诊断、缓存、产物和 CI 附件。诊断只留后端、阶段、归一化错误类、计数与耗时；第三方不可擦副本须列明阻断或具名签收。源码常量本身可入归档，严禁把秘密写入源码或黄金夹具。
- 复用 `std.tls` 背后的 B7 rustls 客户端：TLS 1.3、ring、锁定 Mozilla 根、可信墙钟、ASCII 点分 DNS 名统一 SAN/SNI，空 ALPN；不接裸 IP、跳过校验、私加根、降级、0-RTT、代理、重定向或 mTLS。Pg 只接受 SSLRequest 后单字节同意；MySQL 先验 greeting 的 CLIENT_SSL，再发 SSLRequest；二者 TLS 验证后才送账户认证，Redis 直接 TLS 后 AUTH。受控测试专用根和名称解析不得编入发布件。每次解析及借出按 B8 收紧到 profile 白名单，最多 16 条，归一后混入禁址整次拒绝，核实实际 peer；单次仅一个目标，不跨地址重放。

## 4. 模块与 API

`std.db` 是目录命名空间和共享约定，无通用连接。`stdlib/db/{sqlite,postgres,redis,mysql}.xiao` → `std.db.<driver>` / `stdlib.db.<driver>`，后者为唯一内部身份。**不建同名 `stdlib/db.xiao`**：[模块发现](../../core/rust/crates/xiao-modules/src/discovery.rs) 的 `finalize_namespaces` 会报文件与目录冲突。优先实测 `import std.db.sqlite as sq` 及长名路径、同名普通包隔离、移除与根导入；可选驱动不隐式加入 `day1.tsv`。按 `stdlib/http.xiao`、`regex.xiao`、`tls.xiao` 写薄包装，自由函数转私有 `db_<driver>_<op>`，不向用户开放 intrinsic。`json.xiao`/`toml.xiao` 的 `json_value` 不充当 SQL 万能值。

下面是生成签名的简写，不新增泛型、重载或可选参数。`C/S/T/R/P` 展开为 `Sqlite`、`Postgres`、`Mysql` 各自前缀加 `Conn/Stmt/Tx/Result/Pool`；Redis 仅 `RedisConn/RedisReply/RedisPool`（`R` 为 Reply）。`ms` 均为本次调用显式毫秒预算。例：`def connect(str path, str mode, int ms) -> SqliteConn` 的函数体为 `return db_sqlite_connect(path, mode, ms)`。

```text
sqlite: connect(str path, str mode, int ms) -> C
        pool_open(str name, str path, str mode, int capacity) -> P
network: connect(str profile, int ms) -> C
         pool_open(str name, str profile, int capacity) -> P
all: pool_attach(str name) -> P           acquire(P pool, int ms) -> C
     pool_close(P pool, int ms) -> none   close(C conn, int ms) -> none
     ping(C conn, int ms) -> bool         result_close(R result) -> none
sql: begin(C conn, int ms) -> T           tx_close(T tx, int ms) -> none
     commit(T tx, int ms) -> none         rollback(T tx, int ms) -> none
     prepare(C conn, str sql, int ms) -> S
     tx_prepare(T tx, str sql, int ms) -> S
     bind_null(S stmt, int pos) -> none   bind_int(S stmt, int pos, int value) -> none
     bind_bool(S stmt, int pos, bool value) -> none
     bind_float(S stmt, int pos, float value) -> none
     bind_text(S stmt, int pos, str value) -> none
     bind_bytes(S stmt, int pos, [int] value) -> none
     query(S stmt, int ms) -> R           exec(S stmt, int ms) -> R
     stmt_close(S stmt, int ms) -> none   rows_affected(R result) -> int
     step(R result) -> bool               column_count(R result) -> int
     column_name(R result, int col) -> str
     kind(R result, int col) -> str       is_null(R result, int col) -> bool
     fetch_<bool|int|float|text|bytes>(R result, int col) -> bool|int|float|str|[int]
redis: command(C conn, str verb, [[int]] args, int ms) -> R
       count(R reply) -> int              kind(R reply, int index) -> str
       fetch_bytes(R reply, int index) -> [int]
       fetch_int(R reply, int index) -> int
```

- `pool_open` 只注册配置，不做文件/网络 I/O；`acquire` 包括实际连接。`ping` 只在健康应答时返回 true，失败抛错。连接、池与事务的关闭规则见 §5。取消使用现有任务 `cancel`/宿主根取消；没有可以从另一线程调用的 `cancel(C)`，同线程同步调用也无法给自己发送取消。
- SQL 先 prepare，再按 **1 起**的槽绑定；SQLite/MySQL 仅匿名 `?`，Pg 仅连续 `$1…$N`（可重复引用同槽）。拒绝稀疏、混用、缺绑、重绑、越界、类型不明的 NULL；用后端参数元数据校验，不在字符串字面量中替换。`exec` 只接无行语句，`query` 只接有列语句，执行前检查。绑定复制输入，每次执行尝试后清空，成功的预编译句柄可重新绑定。语句和连接都无隐式最近结果。
- `query` 在发布前收齐全部行、列和协议结束标记。`step` 仅移动本地游标，首调指向首行，末尾持续 false；无当前行、列越界、读取 NULL 或类型不匹配均报错。列 **0 起**，重名按位置。`exec` 结果只读 `rows_affected`，按 SQLite 本条直接变化数、Pg 命令计数、MySQL changed rows（关闭 FOUND_ROWS），DDL 返回 0；不把上条计数当本条。结果独立拥有，不保留物理租约，关闭父对象后可继续读至结果关闭/请求结束。
- NULL 独立标签；`int` 有符号 64 位，`float` 有限 binary64，`str` 严格 UTF-8，`[int]` 每项 0…255，文本不含 NUL，二进制保留零字节。Pg bool 原生，SQLite/MySQL bool 绑定 0/1，读回整数不猜布尔。`kind` 为 `null/bool/int/float/text/bytes`。超界 unsigned、非有限值、无损映射未定的 decimal、时间、JSON、数组等拒绝隐式转换；可经已批准的文本列显式用 `std.decimal`/`std.json` 处理。
- Redis `verb` 必须为表内大写常量，按命令验参数数目、键、EXPIRE 秒数，再用 RESP2 bulk 数组编码。禁止 inline 拼接。MGET 展平一层，`count` 等于键数，其余标量为 1，索引 0 起；`kind` 为 `nil/bytes/int`，空串为长度 0 的 bytes，简单成功串也按 bytes。拒绝嵌套或意外类型；AUTH 只由握手发起。`result_close` 幂等。

## 5. 所有权、限额与取消

沿 B8：句柄绑定进程实例、请求、所属线程、驱动、槽和代际；赋值产生别名，消费使全部别名失效。禁止全局、容器、闭包捕获、比较/哈希、反射、序列化、XCON 和跨线程 transfer。只允许同属主重复关闭；末引用释放和请求退出均强制回收。每次先验类型/所属、验权、查根控制、验存活，再预留计数与输出空间；只在终检后发布。借用失败不改槽，已送出的副作用不能靠还原槽撤销。

1. `open → busy → open/poisoned → closed`。一个物理连接同时一个操作。`begin` 只在空闲且无存活语句时创建一笔事务，独占连接，期间只能用 `tx_prepare`；事务外语句禁止混入。使用后端默认隔离级别，SQLite `DEFERRED`。提交前先关事务语句，仍有语句则 `DB_STATE`；执行错误标记仅可回滚。成功提交/回滚消费事务，重复终结报错。`tx_close`、连接关闭和任务退出先停用语句，未完成事务回滚；已自动回滚则核实状态。未获终态确认即废弃物理连接。
2. 池按请求内唯一名显式创建；同请求其他任务按名 `pool_attach` 得到本线程代理，核对同一授权与池代际，不传递原句柄。关闭代理只解绑，创建者关闭才 drain。按驱动、规范目标/文件身份和模式、库、用户、凭据代次、TLS 策略隔离；空闲物理会话只有经过 `Send` 审核、无活动引用且复位完成才可在锁下移交。非 `Send` 实现必须同线程复用或销毁，禁手写不实 `Send`。`close` 对直连物理关闭，对租约先清语句/事务、核对协议边界与基线会话，再归还。脏状态、换密、对端变化和复位失败均逐出。禁止在锁中做 I/O。
3. 池 `open → draining → closed`：拒绝新借用，唤醒排队者、关闭空闲项，允许在途任务在剩余期限内收尾，超时撤销租约、通知中断并隔离迟到完成。过期空闲项在下次借还及关闭时清扫，无定时后台线程；闲置阈值是复用上限。创建者自己持有的租约先回收，避免自等。按申请、占用、关闭、释放、隔离中分账；物理资源实际销毁才扣账。

**候选硬上限**（含边界，KiB/MiB 按 1024；仅 DB 新预算，与 B3/B7/B8 同时适用取严者）：

| 维度 | 默认及拒绝线 |
| --- | --- |
| 入参 | 路径 4096 B、profile/池名 64 B、凭据 4 KiB；SQL 64 KiB、AST 深 32、256 个槽，单值 256 KiB、参数总 1 MiB；Redis 最多 256 个参数、键 1 KiB、总 1 MiB |
| 物化 | 每次 1024 行、64 列、单格 256 KiB、行集含元数据 4 MiB；Redis 256 项、1 层、4 MiB；网络单帧 4 MiB、每操作收发合计 8 MiB（TLS 另受 B7 限制） |
| 资源 | 每进程 32 个物理连接、每目标 8、每请求 8（含建连、空闲、隔离和控制连接）；每请求 4 池、每池容量 1…4、FIFO 等待者 8；每连接 8 语句、1 事务；每请求 8 结果、32 个池代理，DB 受控内存每请求 32 MiB/进程 128 MiB |
| 时间 | 全部 `ms` 为正，示例/最大：连接 3000/10000，借用 1000/10000，语句与命令 5000/30000，关闭 500/2000；池空闲 30000 ms，独立事务寿命 30000 ms（下次操作/收尾时强制检查），重定向和自动重试均 0 |

长度前缀、乘加溢出、解码扩张、数组/列头实际容量、TLS 缓冲、暂存和输出副本均在分配前检查，不能先 collect 再截断。SQLite 另设 `sqlite3_limit`、页数和缓存预算，观测 C 堆、journal、磁盘与进程 RSS，不能把 Rust 受控内存等同总 RSS。超限无部分表；先撤销暂存、失步断连，保留首错。各项用上限前一值、等值、超一值与聚合压力校准后签收。

### 5.1 同步调用与中断

遵守 20P §2.5，不引入第二套调度器、隐式后台线程或 async/await。B8 用非阻塞 socket、c-ares、poll 唤醒和 `Budget` 驱动同步调用，仍占用调用线程。**首版要求在显式 `std.concurrent` 工作任务内执行 DB 会话**：主线程只提交普通值、可中断等待，任务内打开/借用、执行、读取和 finally 关闭，只返回可转移数据。P0 在 `scheduler.rs`、VM `semantics/concurrent.rs` 与原生入口验证同一可信任务上下文标志；主线程开会话、建池或 attach 在宿主访问前报 `DB_CONTEXT`。宿主必须显式提供等价执行域。优先已有有界 `TaskPool`，池等待有期限，禁止所有 worker 持有租约再等同池子任务。任务池和连接池独立计数；不能用无限 spawn、detach 或阻塞式 join 模拟取消。

从入口取绝对截止 `min(根, 调用, 活动事务, drain, 阶段, B7)`，含排队、DNS、握手、认证、编码、物化；DNS 2 s、TCP 3 s、TLS 5 s、连续无进展 1 s 为候选阶段帽，收到分片不延总时。等待按 B8 取消唤醒，兜底每 5 ms 检查；每 4096 B/1024 项、宿主原语前后、发布前复查。根取消停止新的应用 I/O，清理走有界回收。排队取消原子移除；发送后取消锁定连接代际、禁止下一操作、关闭并逐出，迟到完成不得发布或唤醒下一借用者。

| 后端 | 首版中断动作与边界 |
| --- | --- |
| SQLite | progress/busy 回调检查根令牌及剩余预算；取消观察者经受保护的 interrupt handle 调 `sqlite3_interrupt`，与 close 互斥。等活动语句归零、检查 autocommit 和回滚，再销毁。不能中断所有 open/fsync 或抢回已完成操作；卡住的 VFS 仍占 worker/配额。P0 用阻塞注入测退出；无法有界回收则阻断该文件配置，另签进程隔离，不承诺硬杀线程。 |
| Pg | 先停止收发、断连。服务端 `CancelRequest` 单独冻结：仅经另计费、同 peer 同 TLS 校验的控制连接，用本次会话 BackendKeyData，禁止记录密钥；无直接成功确认，不等待它才交付根中断。 |
| MySQL | 首版断连；不自动开管理连接或提权。`KILL QUERY` 另签同账户 TLS 控制通道、线程号复用防护及控制额度；不能排除错杀就禁用。 |
| Redis | 关闭 socket、清空未交付帧；不共享流水线，不重放 SET/INCR。 |

**写入确认丢失不等于回滚。** 已发写操作或 COMMIT 失联且终态未知报 `DB_OUTCOME_UNKNOWN`，废弃连接，应用核对业务状态。根/任务中断或本地超时先命中时保留该身份，附脱敏的结果未知原因，禁止自动重试。参考 SQLite C API `Interrupt A Long-Running Query`、PostgreSQL 18 §54.2.8/10、MySQL 8.4 §15.7.8.4、Redis `RESP protocol specification`；P0 固定对应版本与向量。

## 6. 错误、ABI 与载体

沿 B6 至 B8 的 `HTTP_*`、`TLS_*` 命名方式新增 `DB_*`，不占用旧编号。`error_code(Error value, /) -> str` 是唯一稳定匹配面；保留源码位置、cause、suppressed，原始厂商错误在边界转换成白名单类别，禁止把驱动 `Display` 直传。清理失败附后，不吞主错误。

| 类别 | 候选身份与判据 |
| --- | --- |
| 配置与用法 | `DB_CONFIG`（profile/选项）、`DB_CONTEXT`、`DB_STATE`（占用或消费）、`DB_BIND`、`DB_TYPE`、`DB_UNSUPPORTED`、`DB_UNSUPPORTED_PLATFORM` |
| 连接 | `DB_TARGET_DENIED`、`DB_DNS`、`DB_CONNECT`、`DB_TLS`（链/名称/握手，保留安全 B7 类别）、`DB_AUTH`（如 Pg 28、MySQL 1045、Redis WRONGPASS）、`DB_IO` |
| 执行 | `DB_PROTOCOL`（帧/序列错）、`DB_CONSTRAINT`（SQLite CONSTRAINT、Pg 23、MySQL 1062）、`DB_BUSY`（锁冲突）、`DB_SERVER`（其他已知服务错误）、`DB_OUTCOME_UNKNOWN` |
| 控制 | `DB_LIMIT_EXCEEDED`、`DB_POOL_TIMEOUT`（仅等租约）、`DB_TIMEOUT`（局部截止）、`DB_CANCELLED`（仅池主动撤销）、`DB_INTERNAL`（Fatal）；根与任务沿原码 |

冻结逐入口 `errors_in_order`：静态 `X04-TYPE-002`；槽/动态类型 `X06-RUNTIME-002` → 异线程 `010` → 异请求/代际 `025` → 缺位 `026`（后三者同 `X06-RUNTIME-` 前缀）→ 根取消 `X09-DRIVER-001` → 根截止 `X09-DRIVER-002` → 任务取消 `X06-RUNTIME-027` → 上下文/存活（关闭后普通访问 `X06-RUNTIME-025`）→ 输入、局部截止、限额、分配 `X06-RUNTIME-011`、后端。唤醒和交付前根控制优先。静态错退出 1，启动拒绝/根中断 2，未捕获 Runtime 错误 3。

| 实施面 | P0 差分清单（基线值 → 候选，合并前重查占用） |
| --- | --- |
| 规范与类型 | `xiao-intrinsics/intrinsics.json` 及生成器追加 id（现有最高 178，保留 100 墓碑）、模块、参数、效果、组合能力/缺位序、错误序和 ABI 白名单。18 种句柄按 SQLite 5、Pg 5、Redis 3、MySQL 5 排序，候选 `XiaoValueTag` 从 31、TAC 类型从 32 追加。核对编号宽度、`is_valid` 和穷举分支。同步 syntax/types/IR、优化器效果屏障、bytecode 编解码、VM、LLVM 静态和动态 lowering、driver frontend/协议脱敏。 |
| 运行入口 | `xiao-runtime-abi/src/native_db.rs` 声明，如 `int32_t xiao_runtime_db_sqlite_connect(const XiaoValue* path, const XiaoValue* mode, const XiaoValue* ms, XiaoValue* out, uint64_t caps)`；保持 16 B 槽、借读输入、已初始化且不别名的独立输出、i32 状态。C 入口验证后用 `abi_component::Run`，VM 按 `semantics/data_intrinsics.rs` 加分派，二者调用同一 `DbContext`。拒绝伪造、错驱动、跨请求句柄；错误时旧槽不变。 |
| 授权与构建 | `cli/ts/src/commands/{parser,index,build-archive}.ts` 与 `protocol/messages.ts` 增候选 `--allow-database`、独立 `--allow-crypto`，沿 `--allow-environment` 显式传位。源码、测试、`.xiaoc`、`run -xar`、受控原生启动一致；`build` 显式选驱动，不固化授权或 profile。未知 bit 10…63 协议报 `X11-PROTOCOL-002`；`.xar` 未知位 `X17-XAR-011`，已知缺位在模块初始化前 `X06-RUNTIME-026`，均退出 2、零事件；源码直接调用缺位走 Runtime。 |
| 闭包与预检 | `xiao-driver/src/{archive_closure,archive,run,data_dependencies}.rs` 现有 `http_requirements()` 有 HTTP 特判。扩为可达 intrinsic 能力并集，保留原有 HTTP/非 DB 行为；验证 DB-only、混用、间接调用、未用导入和删源。`xiao-xar` 复算模块/能力与字段 16 一致；`xiao-codegen-llvm/src/native_metadata.rs` 的 `u16` 目前只放 network/clock/crypto，新增 database 和 SQLite filesystem 的 ABI/生成器保护、声明与授权验证。禁止只更新 `KNOWN_CAPABILITY_MASK`。 |
| 版本与链接 | Runtime ABI `1.25 → 1.26`，生成器 `33 → 34` 仅为首个增量候选；分批新增 intrinsic/类型逐次再升。标准库接口/TAC ABI 暂留 1，`.xiaoc`/`.xar` 外层 1.0、归档索引 1.1。刷新 stdlib tree、intrinsic、ABI 区间、驱动 feature/目标/双锁/静态库摘要，与 `toolchain.rs`、`artifact/coff_link.rs`、`build.rs` 联动。不能表达完整需求就先裁定格式升版。 |

运行前对比实际产物及声明，缺驱动、跨代或摘要错配 fail closed；身份不兼容 `.xiaoc` 用 `X11-XIAOC-001`，`.xar`/原生用 `X17-XAR-007`，退出 2、零事件。仅有源码时可按 stale-cache 重建。P0 用同代回放、双向混代拒绝、冷/热缓存、篡改声明、缺组件和独立 C 探针验收。新增兼容性规则和编号均需书面批准，原冻结样本原样保留。

## 7. 验证与证据

**每个驱动都过三层**，结果注明目标、真实服务/替身、测试根/生产配置，缺项标 `unavailable`，不能折算为通过。

1. **离线快测**：三平台固定种子、假钟、配额和故障注入。SQLite 在独占临时目录做内存与真实文件、只读、锁争用、满盘、截断、journal 恢复、越界路径和句柄释放后删除。网络使用仅监听 `127.0.0.1`/`::1` 动态端口的脚本化协议替身，回放分片/畸形长度、错误顺序、延迟、半关闭、断在提交确认前、意外重定向；本地 DNS 映射 `db.xiao.test`，测错 SAN、过期、未知根、拒绝 TLS 和凭据未发出。不实现第二套生产解析器。
2. **真实互操作**：按 D-22 在 `ubuntu-24.04` 加独立矩阵，Pg、Redis、MySQL 各一个固定摘要的预置服务镜像，先验 Docker、镜像、磁盘、TLS 与健康检查。GitHub Actions 服务容器要求 Linux；优先 runner 本机启动受控容器，仅发布回环端口，禁外网，禁自动拉取。每作业独立临时卷、账户、schema/键前缀、测试 CA 和端口，结束必销毁。无 Docker 可用已校验的本地服务进程复跑并单列；两者皆无只跑替身，不豁免 Linux 实服验收。Windows/macOS 跑 SQLite 全链、网络协议、TLS 和连接失败，实服按实登记。测试与教程不访问公网或共享库。
3. **跨层回归**：源码 VM、受控原生 O0/O3、直接 C ABI、删源 `.xiaoc`、真实 `.xar`；逐操作撤掉每一位，断言首缺位和 resolver、socket、poll、VFS、取密、熵、池借出计数为零，以 OS 观测复核。逐窗竞争根取消/截止、子任务取消、关池、断连、迟到完成、重复关闭、跨线程/请求/过代、错驱动和分配失败，校验旧槽、事务终态与脏连接不复用。连续 1000 轮开关、满池排队和取消后检查句柄、FD、语句、线程、等待者、字节预约回基线；泄漏或未回收隔离项阻断。用每次新生成的哨兵覆盖凭据、DSN、SQL 参数和服务端回显，上传前扫描 stdout/stderr、错误链、审计、临时文件、发布包、缓存与解包后的载体，命中即阻断并丢弃敏感附件。

**门禁与教程**：仿 `tools/gates/b7-{tutorials,evidence}.py`、`b8-{native,pressure,performance,runtime-archives}.py`，新增独立 DB 入口；专项 `--exact` 必须恰好一例通过。`docs/UseDocs/library/db/<driver>.md` 按 20P 十项模板，`tests/fixtures/docs/db/<driver>/` 存 `client.xiao.txt`、`client.stdout` 与预期空 stderr、退出 0；测试器用受控任务、专用 profile 真正导入两种路径，VM/原生逐字比对。首例 SQLite 提交一条、回滚一条、重开读取，黄金为 `1` 加 LF。教程草稿先置阶段证据目录，UseDocs `planned/draft`，registry `planned`；实现、双路径示例、必测平台、链接、独立审阅和签收全过才按范围升 `verified`。未来登记 `stdlib.db` 目录和四个子身份，满足 `layout.ts` 对 `stdlib/db` 精确路径、UseDocs/DevDocs、compatibility 的检查，补标准库 README、索引往返与 [registry](../module-registry.json) 的 code/tests/usedocs。

**快慢分层**：保留 [workspace-gates](../../.github/workflows/workspace-gates.yml) Linux 基线；PR 先跑受影响 feature、契约差分和替身，公共层变化全选。按提交、目标、工具链、双锁、feature、ABI、测试构建身份缓存一次，服务矩阵并行消费相同摘要；不跨生产/夹具复用。候选合流后跑 [maintenance-regression](../../.github/workflows/maintenance-regression.yml) 三平台、B1/B6/B7/B8 回归、workspace/Clippy/fmt、benchmark 自检、`check:lock`、`check:docs`、`check:usedocs`、`check:layout` 和覆盖率；不重复跑历史 721。每档用五个独立进程测冷连、借还、1/128/1024 行或等量命令、取消延迟与峰值内存，按 P0 基线判定。未来证据 `docs/DevDocs/assets/26-db/entry-<date>-<phase>/` 记录源码、产物/依赖/镜像摘要、工具与配置、run/job/attempt、脱敏原始失败和重试、未覆盖项及签收人。

## 8. 任务拆分与签收

| 工作包 | 交付及退出条件 | 粗估人日 |
| --- | --- | ---: |
| P0 公共契约 | 中枢先交机器可读冻结表、编号冲突检查、类型/载体矩阵、任务上下文和取消探针、依赖许可清单、阈值与教程黄金；按公共层+SQLite、网络层、各协议分表签收。无批准只做隔离探测。 | 8…12 |
| P1 SQLite + 首次接线 | 共享组落地能力、ABI、句柄、VM/LLVM/归档、池；SQLite 组先交文件建表→绑定→事务→重开切片，再补内存、authorizer、VFS、interrupt、池并发与三平台教程。不得引入网络依赖。 | 16…23 |
| N 网络共用 | 独立实现 profile 注入、B7 适配、DNS/peer、取消唤醒、池复位接口及回环 TLS 夹具；零副作用和秘密扫描通过，B7/B8 等价。 | 8…12 |
| P2 Redis | 并行做 RESP2 向量与本机服务；接 N 后验 AUTH、二进制、nil、MGET、超长、断连不重放和池清退；实服证据齐备后等 P3 上线。 | 8…12 |
| P3 PostgreSQL | 复用 P1 SQL 契约与 N；验证 TLS/SCRAM、重复槽、约束错误、事务失败/回滚、同步边界、取消与 COMMIT 确认丢失；Linux 实服及教程过门。 | 14…20 |
| P4 MySQL | 复用 P3 测试矩阵；验认证快/全路径、二进制 prepare、字符集、unsigned 边界、affected rows、拒文件/多结果、断连和会话隔离。 | 15…23 |
| 合流复审 | 独立主审检查权限、协议、供应链、泄漏与限额；三平台全组合链接代表集、全门禁及各驱动交接单，具名发布责任人签收。 | 6…10 |

估算 **75…112 人日**，含测试、文档和复审，不含等批、CI 排队、上游整改及新增隔离进程。P0 后并跑 P1、N 和三套协议探针；N 就绪后 P2/P3 同时接线，P4 先做认证/向量，再接 SQL。仅中枢维护 workspace、双锁、ABI/id、生成表、CLI、registry 和工作流，驱动组交各自 crate、包装、夹具与契约片段。共用变更先合入统一基线再分发，禁止各分支独占同一候选编号。

**需星崽书面裁定**：① bit 9、默认关闭、静态内置免 bit 4、CLI 与新载体版本/编号；② 仅显式任务、池跨任务代理、SQLite 受控目录及不可中断 I/O 的退出标准；③ 各库与 C 构建、MSRV、双锁、许可证和服务分发；④ profile 注入与清零边界、固定根对私有部署的限制、测试回环例外、只断连不承诺服务端取消，以及 DB 新预算；⑤ 每驱动上线范围、独立主审和发布责任人。重开 [B7 SEC-001](20o-b7-closeout.md) 差异复审（原接受至 2026-12-31 与下一依赖刷新取早，不能外推到 DB）。严重/高危或必测缺证阻断发布；中低风险写明范围、缓解、所有者、期限。首个可批准单元是公共表和 P1 文件切片，开工、内部验收、对外发布分别签收。
