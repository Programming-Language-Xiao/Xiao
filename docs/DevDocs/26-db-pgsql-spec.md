# 26-DB-PGSQL：PostgreSQL 驱动首版研究规格

> 2026-12-21，基线 `717e17e6`，状态：研究草案（draft）。本文给出 B9 的 PostgreSQL 提案，未分配能力位、错误码、intrinsic 或 ABI。下文数值和签名除注明既有者外均待签收；估算不是实测，验收项不是通过记录。

**建议采用 `postgres-protocol =0.6.13` 的消息编解码和 SCRAM，配合 Xiao 自有的有界 PostgreSQL 3.0 会话状态机。** 同步调用在所属线程驱动可中断的非阻塞 I/O，复用 B7 TLS 客户端及 B8 的等待方式。首版开放经过验证的 TCP + TLS、SCRAM-SHA-256、单条扩展查询、显式预编译和事务、双限额物化结果以及显式有界池。客户端取消以断连为准，写入后失联不能推定回滚。

## 1. 决策依据与准入条件

| 已有约束 | 对 PostgreSQL 的影响 |
| --- | --- |
| [20N-G](20n-standard-library-expansion-roadmap.md) §三、[20O 总纲](20o-official-library-program.md) B9、[20P](20p-day1-library-architecture.md) D-13 至 D-22 | 先冻结 native extension 的声明、静态构建、隔离、权限、ABI、发布信任和公共数据库契约。按 SQLite → PostgreSQL → Redis → MySQL 交付。D-17 全量物化、D-18 首批有界池、D-16 独立数据库位均已裁定。 |
| [B6 调用约定](20o-b6-0-freeze.md)、[B7 冻结](20o-b7-0-freeze.md) 与 [收口](20o-b7-closeout.md) | 借读、独立输出、限额、检查点和销毁遵守既有顺序。复用 B7 客户端的策略和会话额度；整核合并特性与日志风险另验。 |
| [B8 冻结](20o-b8-0-freeze.md)、[HTTP 规划](20o-b8-http-plan.md)、[B9 交接](assets/20o-b8/entry-20261213-b8-final/b9-handoff.md) | B8 已内部收口，未授权产品发布。B9 须重做隔离服务、能力前置、池关闭、依赖和安全审阅，不能沿用 B8 的通过结论。 |
| [registry](../module-registry.json)、[标准库身份](../../core/rust/crates/xiao-standard-library/src/lib.rs)、[加载器](../../core/rust/crates/xiao-driver/src/module_loader.rs) | 基线 `stdlib.http`、`rust.xiao-runtime-http`、`stdlib.tls` 已 verified，尚无数据库条目。`std.` 只归一成 `stdlib.`，加载器按点分段查找并检查可执行白名单。 |

`stdlib/pgsql.xiao` 是本任务指定的包装层草案名。按 D-13，用户导入 **`std.db.postgres`**，唯一规范身份为 `stdlib.db.postgres`。建议实际落在 `stdlib/db/postgres.xiao`，公共约定归 `std.db`，先验证目录命名空间、聚合导入和白名单。若必须用平铺的 `stdlib/pgsql.xiao`，须先冻结规范身份到源文件的显式映射，贯通前端、VM、归档和文档，不自动增加 `std.pgsql` 别名或注册两个模块。公共层不做 ORM、跨方言 SQL 改写或通用连接。

## 2. 驱动与依赖选择

以 [workspace](../../core/rust/Cargo.toml) 的 Rust 1.85、edition 2024、resolver 3 和 [Cargo.lock](../../core/rust/Cargo.lock) 为基准。以下是可复核的候选快照，不跟随 `latest` 浮动。四个上游 crate 的许可证均为 `MIT OR Apache-2.0`，与 Xiao 的 MIT 分发可组合，仍须保留所选许可和逐包声明。体积判断是相对构建面，未编译测量。

| 路径 | 依赖、TLS 与调度 | 结论 |
| --- | --- | --- |
| `postgres =0.19.15`，MSRV 1.85 | 同步 `Client` 包装 `tokio-postgres` 和 Tokio Runtime；仍需 futures、Tokio 和 TLS connector。阻塞等待、DNS、认证策略及缓冲生命周期难直接受 B3/B7 控制。 | 接入 SQL 最快；同步外观不能消除运行时和依赖成本。适合隔离互操作对照。 |
| `tokio-postgres =0.7.19`，MSRV 1.85 | 协议、类型、异步 `Client` 和需持续 poll 的 `Connection`；`connect_raw` 可接自管传输，关闭默认 runtime 特性仍有 Tokio I/O、futures 等约束。需另证 TLS、背压、握手认证与 drop 后的清退。 | 备选。只有单线程手动推进、无隐式执行器且能在分配前限额时才复议；不能每连接起一个 runtime 或后台任务。 |
| `sqlx =0.9.1`，MSRV 1.94 | 异步、池、类型和多后端；即使关默认特性只选 Postgres，仍需运行时及 TLS 适配，默认池语义不等于 D-18。查询宏可能引入编译期数据库或离线元数据。 | 高于仓库声明的最低工具链；依赖面预计最大。首版不升级 MSRV，不使用宏或构建期活库。 |
| `postgres-protocol =0.6.13`，MSRV 1.85，**推荐** | 直接用 frontend/backend 消息与 SASL，Xiao 管 I/O、状态、OID 子集、资源及取消。无需 libpq、额外 TLS 栈、Tokio 或公开第三方类型。 | 构建面较小，代价是独立验证会话状态机、内存峰值与认证封装。完全手写协议虽可再减依赖，但维护和互操作成本更高，不自写密码算法。 |

**已核对的适配风险。** 基线无 `postgres*`、Tokio、SQLx 或 WebSocket 驱动。`postgres-protocol` 发布包 SHA-256 为 `66fa7b6325c7a79f4910bff926c57c858fd5fcd64ce0d8e8da19ab0719466ce0`，源码提交 `33945f9f25d37da6594d0d5ef9a0e49cbeb6c1b7`。`src/message/backend.rs` 的 `Message::parse` 对不完整帧会 `reserve`；只交付已检查长度的完整单帧。`src/authentication/sasl.rs` 的 `ScramSha256::new` 内部用 `rand::rng()`，`update` 限迭代次数至 100,000，运算中没有 Xiao 检查点。外层检查不能保证熵可注入、内部副本可清零或计算可抢占。准入探测须覆盖取熵失败、fork 后状态、最慢认证段、非预期状态、内存及副本；不达标则阻断，优先请求上游可审接口，受控补丁须另签来源、差异、摘要和维护人。

**锁与分发。** 建议显式 `db-pgsql` 构建特性按目标静态接入；直依赖精确 `=0.6.13`、`bytes =1.12.1`，关闭不需的默认特性，复用 `zeroize =1.9.2`。`base64 0.23`、`bytes`、`memchr` 有复用机会；`byteorder`、`fallible-iterator`、`stringprep`、`rand 0.10`、`hmac 0.13`、`md-5 0.11`、`sha2 0.11` 等须重算闭包，现锁 `sha2 0.10.9` 不能替代 0.11。依赖中有 MD5 不表示开放 MD5 认证。禁止隐式 native-tls、OpenSSL、插件和额外系统数据库客户端。

- 实施时同步 `core/rust/Cargo.lock`、`tests/benchmarks/Cargo.lock`，核对其他受影响 workspace。准入环境先按锁取包、核索引及源码摘要、撤回、许可证原文、RustSec 和目标特性图，再把只读缓存或校验过的 vendor 快照交离线作业。`--locked --offline` 缺包即失败；无构建期联网、在线数据库与工具自动安装。候选冻结、刷新和发布前复扫。
- 目标沿 [HTTP crate](../../core/rust/crates/xiao-runtime-http/Cargo.toml)：Windows x86_64 MSVC、Linux x86_64 GNU、macOS aarch64；其他目标组件缺失时启动拒绝，直达不支持入口报 `PG_UNSUPPORTED_PLATFORM`。保留 `c-ares =13.1.0` vendored/build-cmake 与 ring 的目标工具链要求，不能宣称纯 Rust 免 C 工具链。交叉构建成功不替代目标运行。
- 相同工具链、目标、优化和剥离策略做关闭/开启/实际引用三组。记录 `cargo tree -e features`、重复版本、冷编耗时、峰值 RSS、静态库及最终可执行文件字节差；验证未引用 PG 的原生程序无其符号。按实测签预算，不把静态库总和当最终体积。

## 3. 运行时、ABI 与能力

建议新增 `xiao-runtime-db` 管共享参数、错误分类、限额预约和句柄规则；`xiao-runtime-pgsql` 持有 PG 协议、认证、类型转换、池、VM 分派与 C 导出，依赖公共层及核心 Runtime，核心不反向依赖后端。类比 [HTTP 组件](../../core/rust/crates/xiao-runtime-http/src/lib.rs)、[VM 分派](../../core/rust/crates/xiao-runtime-http/src/http/vm.rs)、[ABI 执行](../../core/rust/crates/xiao-runtime-http/src/abi_http.rs) 和 [组件上下文](../../core/rust/crates/xiao-runtime/src/abi_component.rs)。VM 按请求延迟创建 `PgContext`；受控原生从同一作用域取时钟、取消和宿主授权，两者调用同一内核。

**调用线程模型。** [B8 DNS](../../core/rust/crates/xiao-runtime-http/src/http/client/dns.rs) 以 c-ares 在调用线程推进，[Wait](../../core/rust/crates/xiao-runtime-http/src/http/host.rs) 用非阻塞 socket、poll 和注册的取消唤醒，[Budget](../../core/rust/crates/xiao-runtime-http/src/http/budget.rs) 限制每次等待。它们是 HTTP 私有代码。建议先抽取最小内部宿主适配并回归 HTTP，单独注入计数和策略，不直接调用私有模块或借用 HTTP 池。PG 调用占用所属线程至返回；只在可中断等待中让出 CPU，不承诺同线程其他 Xiao 任务会运行。不得持全局池锁等待、用阻塞 `getaddrinfo`、创建隐藏线程或第二调度器。需要并行时由现有显式任务各持本线程资源。

**载体基线。** [intrinsics.json](../../core/rust/crates/xiao-intrinsics/intrinsics.json) 的 HTTP 为 160～178，100 是墓碑；[ABI](../../core/rust/crates/xiao-runtime-abi/src/lib.rs) 为 1.25，`XiaoValue` 16 字节，TLS 标签 26、HTTP 27～30；[生成器](../../core/rust/crates/xiao-codegen-llvm/src/lib.rs) 为 33。B9 统一追加编号、句柄类型与值标签、提升 ABI 次版本及生成器、更新类型/IR/TAC、字节码验证、VM、LLVM 静态与动态 lowering、链接保留及指纹。不独占下一编号，不改变旧标签和默认能力。

按 [native_http.rs](../../core/rust/crates/xiao-runtime-abi/src/native_http.rs) 增加 `native_pgsql` 声明。示意：

```c
int32_t xiao_runtime_pgsql_query(const XiaoValue *conn, const XiaoValue *sql,
    const XiaoValue *params, const XiaoValue *timeout_ms, XiaoValue *out,
    uint64_t capabilities);
```

实参只借读，输出槽已初始化、对齐且独立。成功经最终检查才替换并交付所有权；失败释放暂存，旧槽不动，已发生的外部效果及规定的消费不能撤销。`none` 也走状态与输出约定。ABI 边界捕获可控内部异常、清退并转结构化错误，禁止跨 ABI 展开。每个 intrinsic 声明参数、返回、效果、能力、错误集及符号；Rust 指针、第三方类型和可伪造整数均不公开。

**能力提案。** [当前掩码](../../core/rust/crates/xiao-intrinsics/src/lib.rs) 默认 `0x07f`、已知 `0x1ff`。`D` 表示待 B9 冻结的独立 `database` 位，默认不授予。静态官方组件建议不要求动态装载授权；若 native extension 冻结将其纳入位 4，则所有下表的 `D` 后再查 `native_extension`，同步修改归档和负例。无 Unix socket、配置文件或环境回退，驱动自身不申请 filesystem/environment。

| 调用 | 预检次序和效果 |
| --- | --- |
| 建连、获取、执行、预编译、发协议关闭、事务操作、归还重置 | `D → network(3) → clock(1) → crypto(8)`，即 `D OR 0x10a`。包括可复用的 TLS 连接；B7 的 crypto 指宿主熵。每次都重查。 |
| `pool_open`、参数构建、物化结果访问 | 只查 `D`，纯本地，不打开 socket、不取时或熵。 |
| 本地销毁、请求退出及中断后的强制清退 | 仅释放本人已有资源，允许无新增授权清理；不解析、不重拨、不发 SQL。需要 I/O 的路径须走网络入口。 |

1. 先验请求掩码、ABI 槽/外层类型和所属实例。静态错 `X04-TYPE-002`；动态类型 `X06-RUNTIME-002`，异线程 `010`，异请求/过期实例 `025`（后三位简写沿 `X06-RUNTIME-`）。受控原生实际权限取入口掩码与宿主授权的交集。
2. 按表查能力，缺位 `X06-RUNTIME-026`，在 DSN 语义、DNS、建等待器、socket、poll、TLS、取熵及任何数据库发送之前失败。再查根取消 `X09-DRIVER-001`、根截止 `X09-DRIVER-002`、子任务取消 `X06-RUNTIME-027`，随后查存活、状态、参数、额度、分配和依赖调用。受控分配失败 `X06-RUNTIME-011`。唤醒、依赖前后与发布前重查。清理先完成，再交付已观察到的中断。
3. 按 [归档闭包](../../core/rust/crates/xiao-driver/src/archive_closure.rs) 扩展模块、实际可达操作和组件清单；`.xar` 字段 16 合并真实所需位，间接调用保守取并集。CLI、VM、直接 ABI、受控原生均检查，不能只靠打包。混代 `.xiaoc` 用 `X11-XIAOC-001`，`.xar`/原生元数据用 `X17-XAR-007`，模块初始化前拒绝、退出 2、零用户事件。覆盖删源回放、feature 缺失、真实链接身份、Windows COFF Complete 及 HTTP 与 PG 同时引用时的单一核心和计数器。

## 4. 建连与认证

1. **配置。** 输入限 `postgresql://host[:port]/database[?sslmode=verify-full]`，默认端口 5432（十进制 1～65535），省略策略等于 `verify-full`。用户和密码另传，空值均拒绝。用结构化解析器按原始字节严格分段，首版库名和用户各 1～63 字节，限 ASCII 字母、数字、`_`、`-`；不做路径归一、百分号解码或大小写折叠（主机名除外）。拒绝 userinfo、片段、多主机、多路径、反斜杠、空白、控制符、NUL、重复或未知选项、`options`、`service`、`hostaddr`、libpq 键值串及任何密码字段。无 `PG*`、`.pgpass`、代理、Unix socket、命名管道或本机默认账号回退。Unix socket 留待文件权限、路径及 peer 身份另冻。
2. **目标。** 仅收 [B7 合法 DNS 名](../../core/rust/crates/xiao-runtime/src/tls/config.rs)，1～253 ASCII 字节、至少两标签、小写规范化；拒绝 IP 字面量、单标签、尾点、通配符、Unicode 和 `xn--`。应用对目标做白名单和出口隔离，network 不是目标授权。沿 B8 禁搜索后缀，解析一次，最多 16 条记录，映射 IPv4 先归一；任一 unspecified、multicast、IPv4 全 1 广播、IPv6 link-local 都整次拒绝。允许私网和回环单播。最多顺序尝试两个核准 IP，仅 TCP 尚未建立时可换地址；连接后核对实际 peer IP 和端口。池再次借出时重新解析、核对，防止解析变化造成跨目标复用。
3. **升级。** TCP 后先发送固定 8 字节 `SSLRequest`（长度 8、码 80877103），只读一个响应字节。仅 `S` 允许开始 TLS；`N`、错误、额外预读明文、EOF 均关闭，不发送 StartupMessage 或口令。禁止 `prefer`、`require` 弱校验、明文回退、GSS 加密协商和 direct TLS。首版不是 WebSocket 隧道；基线无可直接复用的 WebSocket 客户端。
4. **TLS。** 经 [B7 字节引擎](../../core/rust/crates/xiao-runtime/src/tls/mod.rs) 的 `component_support::tls`，参考 [HTTP 适配](../../core/rust/crates/xiao-runtime-http/src/http/client/transport.rs) 处理部分读写、背压、`transport_boundary`、`finish`、`eof` 和 `destroy`。传统 PG 升级传空 ALPN，不发送 `http/1.1`。TLS 1.3，`rustls =0.23.48`、显式 `ring =0.17.14`、`webpki-roots =1.0.12`，同一规范 DNS 名用于 SNI、DNS SAN 和证书链/用途/有效期验证。无系统或自定义 CA、跳过校验、mTLS、恢复、0-RTT、密钥日志。私有 CA 部署首版不可用，不能把测试根带进产品。证书失败与认证、超时分开；B7 对外只给 `TLS_FAILED` 时映射为 `PG_TLS_FAILED`，不猜具体子因。
5. **启动。** 握手确认后才发协议 3.0（196608）的 `StartupMessage`，只带用户、库名和固定 `client_encoding=UTF8` 等白名单字段。启动阶段接受有界、合法的 `ParameterStatus`、`BackendKeyData`、`NoticeResponse` 和错误。要求认证成功、编码确认和 `ReadyForQuery(I)` 后才发布。编码改变、非法顺序、未知认证转移或协商其他协议版本均失败关闭。兼容目标为真实 PG 16、18 的 3.0 路径，不宣称已支持 3.2 或任意代理。

| 认证请求 | 行为 |
| --- | --- |
| `AuthenticationSASL` 提供 `SCRAM-SHA-256` | 只选此机制，使用库的无通道绑定模式，按 InitialResponse → Continue → Response → Final → AuthenticationOk 推进。校验服务端 nonce 必须严格扩展客户端值、盐/迭代数及最终服务端签名；认证前无查询。密码为 1～1,024 字节无 NUL 的 UTF-8，按上游 PostgreSQL SASLprep 兼容语义处理。错误口令或签名失败 `PG_AUTH_FAILED`。 |
| 只有 `SCRAM-SHA-256-PLUS`，或要求 channel binding | `PG_AUTH_UNSUPPORTED`，不伪造绑定。服务端同时提供两个机制时，首版明确仅使用普通 SCRAM；无 PLUS 的中继残余风险须签收。未来 `tls-server-end-point` 需 B7 受审接口。 |
| MD5、明文密码、GSS/SSPI、OAuth、无挑战直接 `AuthenticationOk`（可见于 trust） | 生产全部拒绝，绝不自动改用更弱机制。客户端不能从直接成功判明服务端的具体 HBA 规则。trust 和明文只作为隔离负例；测试不新增生产开关。 |

密码用 `[int]` 逐项校验 0～255，运行时只保留受预算的自有秘密缓冲，直连认证后清零，池凭据在池关闭/失败时清零。SASL 报文、临时认证材料、取消密钥在失效时清理。调用方副本、第三方内部副本、崩溃转储不能承诺清除。不得把真实 DSN、账号、密码或参数写入源码、示例常量、命令行、包清单或缓存；编译产物本身可能保留源码字面量。宿主注入秘密需另有已授权渠道。

## 5. `stdlib/pgsql.xiao` 包装层草案

沿 [http.xiao](../../stdlib/http.xiao)、[tls.xiao](../../stdlib/tls.xiao) 的薄包装，以下为待冻结的 Xiao 签名，函数体只转调 `pgsql_*` intrinsic。所有参数必填，不引入公开 `dynamic`、可空联合或重载。`DbParams` 是候选共享类型，其余均为 PG 不透明句柄。字符串枚举只用固定 ASCII 值，不导出供应商枚举编号。

```xiao
def connect(str dsn, str user, [int] password, int timeout_ms) -> PgConn
def close(PgConn conn, int timeout_ms) -> none
def abort(PgConn conn) -> none
def pool_open(str dsn, str user, [int] password, int capacity) -> PgPool
def acquire(PgPool pool, int timeout_ms) -> PgConn
def release(PgConn conn, int timeout_ms) -> none
def pool_close(PgPool pool, int timeout_ms) -> none

def params() -> DbParams
def bind_null(DbParams args, str kind) -> none
def bind_int(DbParams args, int value) -> none
def bind_float(DbParams args, float value) -> none
def bind_bool(DbParams args, bool value) -> none
def bind_text(DbParams args, str value) -> none
def bind_bytes(DbParams args, [int] value) -> none
def bind_decimal(DbParams args, decimal value) -> none
def params_close(DbParams args) -> none

def execute(PgConn conn, str sql, DbParams args, int timeout_ms) -> int
def query(PgConn conn, str sql, DbParams args, int timeout_ms) -> PgResult
def prepare(PgConn conn, str sql, [str] kinds, int timeout_ms) -> PgStmt
def stmt_execute(PgStmt stmt, DbParams args, int timeout_ms) -> int
def stmt_query(PgStmt stmt, DbParams args, int timeout_ms) -> PgResult
def stmt_close(PgStmt stmt, int timeout_ms) -> none

def begin(PgConn conn, int timeout_ms) -> PgTx
def tx_execute(PgTx tx, str sql, DbParams args, int timeout_ms) -> int
def tx_query(PgTx tx, str sql, DbParams args, int timeout_ms) -> PgResult
def tx_stmt_execute(PgTx tx, PgStmt stmt, DbParams args, int timeout_ms) -> int
def tx_stmt_query(PgTx tx, PgStmt stmt, DbParams args, int timeout_ms) -> PgResult
def commit(PgTx tx, int timeout_ms) -> none
def rollback(PgTx tx, int timeout_ms) -> none
def tx_close(PgTx tx, int timeout_ms) -> none

def row_count(PgResult result) -> int
def rows_affected(PgResult result) -> int
def column_count(PgResult result) -> int
def column_name(PgResult result, int col) -> str
def column_kind(PgResult result, int col) -> str
def is_null(PgResult result, int row, int col) -> bool
def get_int(PgResult result, int row, int col) -> int
def get_float(PgResult result, int row, int col) -> float
def get_bool(PgResult result, int row, int col) -> bool
def get_text(PgResult result, int row, int col) -> str
def get_bytes(PgResult result, int row, int col) -> [int]
def get_decimal(PgResult result, int row, int col) -> decimal
def result_close(PgResult result) -> none
```

`params()` 从空序列开始，各 bind 按调用顺序追加拥有的值，校验/分配失败不改变序列。查询只借读，可重复使用；结束显式关闭。`PgResult` 一次性完整发布，行列从 0 开始，重名列按序号区分，getter 返回独立值。结果不持有连接，关闭语句、结束事务或归还连接后仍可读取，回滚不会撤回已交付结果。`NULL` 先用 `is_null` 判断，读空值 `PG_NULL`，越界 `PG_INDEX`，错误 getter `PG_TYPE`。无隐式转型或默认值。

所有句柄绑定进程实例、请求、线程、代际；连接再带租借代，语句和事务校验父连接代。赋值仅产生别名，消费同时使别名失效。禁止全局、容器、闭包捕获、线程转交、XCON、序列化、比较、哈希、反射。合法所属上下文的重复关闭幂等，过期普通访问 `X06-RUNTIME-025`。重复提交/回滚不是重复关闭。请求退出强制清退，不能靠析构器阻塞补发 SQL。

## 6. 协议与类型

**SQL 边界。** 用户 SQL 必须来自可信固定模板；值只通过 `$1`、`$2` 等位置绑定，示例模板为 `SELECT name FROM app.users WHERE id = $1::int8`，对应一次 `bind_int`。表名、列名、排序方向不能当值绑定，业务只可在预先审定的整条模板间选择。驱动不拼接、转义替换、数美元符号、按分号切语句或承诺拦截恶意 SQL。数据库角色只授最小权限。

1. 公开入口一律 Extended Query，零参数也一样。首版允许首词为 `SELECT`、`INSERT`、`UPDATE`、`DELETE` 的单条模板（只跳过 ASCII 空白，按完整词判定），支持 `RETURNING`；拒绝空串、NUL、前置注释、`WITH`、批处理、事务控制、会话管理和 DDL。首词限制只缩小支持面，函数和触发器仍可能产生副作用。由服务端 Parse 强制单语句，字面量中的分号不是分隔符。Simple Query 可产生多结果，只供驱动固定的无参数控制语句，绝不直传用户文本。
2. 一次性请求用未命名语句，显式 `prepare` 用内部生成的无冲突名字。先 `Parse`（按参数声明给 OID）→ `Describe(S)` → `Sync`，接收 `ParseComplete`、`ParameterDescription`、`RowDescription` 或 `NoData` 和 Ready。核对参数个数/OID、列类型和 `query`/`execute` 预期，再 `Bind` 到未命名 portal → `Describe(P)` → `Execute` → `Sync`。不在网络错误后自动重发。类型、参数或结果形状不符，在 Execute 前拒绝；`execute` 不丢弃 `RETURNING`。服务端已建立但未能发布的命名语句必须限时 Close 或弃连。
3. 只接受一个匹配的 `BindComplete`、描述、零到多条 `DataRow`、单一 `CommandComplete` 和预期 `ReadyForQuery`。空结果仍保留列描述。`Execute` 最多请求行上限加一，超行/字节、`PortalSuspended` 或异常额外结果均不发布，弃连。`ErrorResponse` 后丢弃暂存，按已发 Sync 有界读到 Ready；未对齐、FATAL、PANIC、未知消息或状态冲突均断连。`NoticeResponse` 只限量丢弃，状态变化须验证，不允许无限异步消息拖延截止。
4. `row_count` 为实际物化行数。按完整命令标签解析 `INSERT oid n`、`UPDATE n`、`DELETE n` 的非负 `int64`，`execute` 返回此值，`RETURNING` 由 `rows_affected` 读取。`SELECT n` 核对实际行数，受影响行数固定 `-1`（不适用），与 0 区分。标签不匹配、溢出或格式错误为协议错误。无多结果迭代、流水线、显式游标/流式、COPY、LISTEN/NOTIFY、复制、大对象、存储过程、两阶段提交或自动重试。

**类型约定。** `kinds`、`bind_null` 和 `column_kind` 使用下表的逻辑名。发送时指定参数 OID，接收按实际列 OID 决定每列格式；检查 portal 的格式码和元数据。二进制标量按网络字节序，严格核对长度和取值。类型转换由可信 SQL 显式 cast，不做客户端数值截断。

| 名称 | 参数 → PostgreSQL | 结果 → Xiao |
| --- | --- | --- |
| 指定类型的 SQL NULL | 按声明给 OID，Bind 值长 `-1`；空串或空 bytes 长度为 0 | DataRow 的 `-1` 保留为空，其他负长度非法；与 JSON null 无关 |
| `bool` | `bool` → bool(16) | 二进制 1 字节 0/1 → `bool` |
| `int` | `int` → int8(20) | int2(21)、int4(23)、int8(20) 符号扩展至 `int`（i64） |
| `float` | `float` → float8(701) | float4(700)、float8(701) → `float`（f64）；非有限值拒绝，保留负零 |
| `decimal` | 复用 [decimal](../../stdlib/decimal.xiao) 的精确十进制格式 → numeric(1700)，文本格式 | 限定有限十进制语法和 B5 精度/规模，按原文精确解析；超范围拒绝，不转 f64 或静默舍入 |
| `text` | 无 NUL 的 UTF-8 `str` → text(25) | text、varchar(1043) → 严格 UTF-8 `str`，不修复损坏字节 |
| `bytes` | `[int]` 各项 0～255 → bytea(17)，二进制 | 原样返回独立 `[int]`，允许零字节，另计展开后的 Xiao 数组成本 |
| 时间、JSON 及其他 OID | 无隐式原生绑定。时间使用带偏移的规范文本和明确 SQL cast；JSON 先经 [json.stringify](../../stdlib/json.xiao) 绑定 text 后显式 cast | timestamp/timestamptz 由 SQL 明确时区和格式，json/jsonb 显式转 text 后可 `json.parse`。不保证 jsonb 原文或键序。未知 OID、数组、复合、域、枚举、UUID 直接读均 `PG_UNSUPPORTED_TYPE`，禁止静默字符串化 |

## 7. 会话、事务与池

**状态机。** 物理连接 `opening → idle(I) ↔ busy → closing → closed`，事务期间以 `in_tx(T)` 或 `failed_tx(E)` 代替 `idle`。任何状态可因失步进入 `broken → closed`。同一连接一次一个操作，无命令队列；不匹配状态为 `PG_STATE`。`ReadyForQuery` 的事务字节是服务端状态依据；意料外的 I/T/E、被动断线或会话污染不能靠修改本地状态恢复。

- **预编译。** 只在空闲连接上创建，服务端名由连接代和单调序号产生，溢出弃连。句柄记录所属租借代、参数 OID 和列描述，不做 SQL 文本缓存。每次重新 Bind 并核对元数据；事务内走同连接的 `tx_stmt_*`。`stmt_close` 发 `Close(S)` + `Sync`，核对 `CloseComplete` 和 Ready，失败丢弃物理连接。失效计划、`26000`、结构变化只使语句失效并上报，不能重准备并重放。父连接销毁或归还使所有关联语句失效。最后一个别名意外丢失时不阻塞析构，遗留服务端资源计费至重置或弃连。
- **事务。** `begin` 仅从 I 发固定 `BEGIN`，收到正确标签和 T 后独占连接，默认服务端隔离级别。不嵌套或开放 savepoint。原连接普通操作和跨连接语句均拒绝；服务器返回 E 时仅可回滚或关闭。`commit` 只在 T 发 `COMMIT`，必须同时得到 `COMMIT` 标签和 I 才算成功；不能把 `ROLLBACK` 标签当成功。`rollback` 必须收到 `ROLLBACK` 和 I。发出结束命令后消费所有事务别名，失败仅在确认 I 时保留连接；发送前的本地校验失败不消费。`tx_close` 在 T/E 限时回滚，失败断连。丢失仍活动的事务句柄时，禁止继续使用父连接，强制断连。
- **连接关闭。** `close` 使子句柄失效，未完成事务先回滚，再发 `Terminate`、TLS `finish` 并排空，按 B7 检查已观察到的 EOF，最后关闭 socket、销毁会话、释放计数。到期或任一步失败都强制清退。租借连接调用 `close` 直接淘汰；`abort` 只断开和清理，不发协议消息。断连交由服务端中止未提交事务，不保证其立即完成。直接连接或已归还租约不能再次 `release`。
- **池身份。** `pool_open` 本地校验并创建空池，不预热。池归所属请求和线程；键含池实例、规范 host、端口、库、用户、凭据代际、认证方式、TLS 根/策略版本、实际 IP。凭据身份用不可复用的内部代际，不用明文或可逆摘要；轮换就关闭旧池。禁止跨池、用户、租借代或代理复用。池外没有全局空闲连接。
- **获取。** `acquire` 在同一个绝对截止内预约、复核 DNS/peer、空闲期、寿命和 TLS 余量；有未消费明文、残缺记录、额外可读数据或过期则淘汰。无合格连接才新建，成功发新租借代；不自动重发业务请求。自身持满池时无其他线程可归还，立即 `PG_POOL_BUSY`。跨线程竞争进程/目标许可时使用有界 FIFO 唤醒，只有未持该类许可的调用方可排队，避免自锁；超时/取消原子出队，拒绝迟到交付。
- **归还。** `release` 在本地预检后消费租约，先使别名及子句柄失效，必要时回滚到 I，再在事务外单独发固定 `DISCARD ALL` 清会话、临时对象和预编译语句；验证标签、Ready(I)、编码及启动不变量。重置失败、超时、会话余量不足或无法证明干净时直接淘汰。后续只允许新的显式 `acquire` 建连；没有透明重连。服务端或代理不能保证会话亲和及重置时不支持池化。
- **池关闭。** `open → draining → closed`，停止接纳、唤醒并移除未交付请求、关闭空闲连接；所属线程关闭时直接撤销闲置租约、回滚未完成事务。宿主停机时仅已运行的操作可在原截止、根截止和统一 drain 截止最小值内完成，由所属线程执行清理。到期断开，根取消不等待 drain。关闭不为每个连接重新计时。请求退出、异常、取消和正常关闭对所有预约恰好归还一次。

## 8. 限额、超时与取消

以下均为**新增 PG 候选上限**，含边界，KiB/MiB 为 1024 进制。独立于既有 B7/B8 额度，重叠部分取严格者。`timeout_ms` 为必填正整数，超过所在行上限即 `PG_INVALID_INPUT`，无无限等待或 0 特例。

| 对象 | 候选硬限制与计算方式 |
| --- | --- |
| 建连与获取 | `connect`、`acquire` 总计各 ≤15,000 ms；许可排队 ≤2,000，DNS ≤2,000，TCP 共 ≤3,000，SSLRequest + 握手 ≤5,000，启动和认证 ≤5,000 ms。池中建连继承获取截止。 |
| 业务与关闭 | 每次 prepare、查询、执行、事务操作 ≤30,000 ms，含排空和物化；写阶段 ≤5,000 ms，读阶段 ≤30,000 ms。写入或响应首字节之后的连续读无进展 ≤2,000 ms；每次等待服务端开始执行结果可用剩余查询期限。关闭、归还、池 drain 各 ≤2,000 ms。 |
| 连接与池 | 每进程池 ≤8，每池容量 1～4（空闲 ≤2），进程空闲 ≤8；物理连接每请求 ≤4、每规范主机跨端口 ≤4、进程 ≤16，含建连、占用、空闲和清退。单连接活跃查询 1，进程在途业务 ≤8，许可等待者 ≤8，DNS ≤4，PG 持有的 socket 含解析和唤醒 ≤64。 |
| 生命周期 | TCP 建立起 ≤60,000 ms，空闲 ≤5,000 ms，每物理连接 ≤32 次业务调用。归还、获取及每次操作时惰性回收，空闲无定时线程；过期后即使未物理释放也禁止复用、继续计费。事务中到期弃连，不换连接。 |
| B7 既有限额 | TLS 会话全程 ≤120,000 ms，PG 创建时设为根与连接剩余寿命的较短者，握手另受建连预算约束。每方向累计线上 16 MiB（含握手各 256 KiB），队列各 128 KiB，每片 ≤16,384 字节；进程最多 32 个 B7 会话，与其他使用者共享。跟踪实际收发，不随新查询或租约重置。 |
| 输入与认证 | DSN 2 KiB；SQL 64 KiB UTF-8；单个启动/认证消息 8 KiB，启动收发各 64 KiB。SCRAM 迭代 4,096～100,000，解码盐 8～64 字节，nonce ≤256 字节。校验在昂贵计算前完成。 |
| 参数与语句 | ≤256 项，每项 ≤256 KiB，合计编码值 ≤1 MiB，含长度/格式等的单次出站请求 ≤2 MiB。每物理连接同时 ≤16 条命名语句，每请求 ≤16 个参数句柄。 |
| 入站与结果 | 单帧含标签 ≤1 MiB，单次操作 PG 入站总量 ≤4 MiB（含控制、错误和 Notice），列 ≤128，行 ≤10,000，单字段 ≤256 KiB。每结果按列元数据、NULL 标记、索引和数据实占 ≤2 MiB；每请求 ≤4 个结果，进程 ≤32 个。 |
| 内存 | PG 私有增量每请求 ≤16 MiB、进程 ≤128 MiB，含依赖容量、认证、工作缓冲、保留结果和在建输出。B7 保护内存、已发布 Xiao 值和内核 FD/缓冲分别计量；同时存在的原件和副本都计。 |

**计费。** 在复制、分配、枚举行或调用依赖前先用检查算术计算最坏增量并预约。入站先取 1 字节类型 + 4 字节有符号大端长度（长度包含自身，不含类型），拒绝 `<4`、溢出、超帧、超合计，再分片收齐；行内逐字段校验数量、长度和剩余边界，禁止按声明直接扩容。超限 `PG_LIMIT_EXCEEDED`，不截断、不发布部分行；执行中无法保证同步则弃连。额度随真实资源释放，不能只统计已返回的行数。

**时钟。** 从调用入口按 B3 单调时间固定操作截止，取根、操作、阶段、进度、连接与 B7 会话适用截止的最小值。阶段切换、部分写、慢速滴流、地址切换及新消息均不延长总期限；只续写未发送后缀。等待注册取消钩子，单次 poll 最长 5 ms，循环每 4,096 字节或 1,024 项先到即检查。不可抢占的依赖段前后检查并单列最长时间。驱动不拼接 `SET statement_timeout`；建议部署另设服务端 `statement_timeout` 和空闲事务保护，不能当客户端取消确认。

**取消。** 由现有运行控制令牌中断等待，所属线程销毁 c-ares channel、关闭 socket、清空暂存并撤销交付。发送前且状态未变可保留连接；进入协议交换后取消或超时一律弃连。普通句柄不跨线程，阻塞期间本线程无法再调 `cancel(conn)`，故首版不承诺此接口；空闲时可 `abort`。本地超时不证明服务器停止，响应发布后迟到取消不撤销已交付结果。

**服务端取消留后。** 3.0 的 `BackendKeyData` 含 PID 和 4 字节 secret，按秘密处理，首版验证长度后丢弃。3.2 的可变长度密钥另冻。若开放 `CancelRequest`，需独立授权、计费、限时的新连接，固定原 peer，沿相同 SNI 和 TLS 验证，绑定物理代和操作代，密钥用后清零，禁止明文回落。服务端无成功确认且存在迟到竞态，不能取消到下一租户；原连接隔离直至确定清退。首版取消测试须证明无第二次拨号。

## 9. 错误身份与脱敏

按 D-14 和 B8 的符号错误模式，以下是 `error_code(Error)` 可读取的候选身份，公共层冻结时可统一前缀。保留类别、源码位置、脱敏 cause 和 suppressed，禁止用驱动原文匹配。只从 `ErrorResponse` 的唯一 `C` 字段取五位大写 ASCII 字母或数字，先精确匹配再匹配类；缺失、重复、非法或消息边界错误归 `PG_PROTOCOL`。不开放任意错误成员或按本地化消息猜原因。

| 来源 / SQLSTATE | 稳定身份提案 | 类别与处置 |
| --- | --- | --- |
| 本地语义、句柄冲突、参数个数/类型、结果形状 | `PG_INVALID_INPUT`、`PG_STATE`、`PG_BIND`、`PG_RESULT_SHAPE` | Error；可在未 Execute 时修正，已建立的未交付资源须清退 |
| 类型、空值、索引、未支持特性 | `PG_TYPE`、`PG_NULL`、`PG_INDEX`、`PG_UNSUPPORTED_TYPE`、`PG_UNSUPPORTED` | Error；`0A` 类归未支持，不能降级 |
| 地址拒绝、TLS、未支持认证、`28P01` 或其他 `28` | `PG_TARGET_DENIED`、`PG_TLS_FAILED`、`PG_AUTH_UNSUPPORTED`、`PG_AUTH_FAILED` | Error；中断建连；不得暴露用户是否存在 |
| `3D000`、`42501` | `PG_DATABASE_NOT_FOUND`、`PG_PERMISSION_DENIED` | Error；数据库服务端权限与 Xiao 缺能力 `026` 不同 |
| `23505`、`23503`、`23502`、`23514`、其余 `23` | `PG_UNIQUE`、`PG_FOREIGN_KEY`、`PG_NOT_NULL`、`PG_CHECK`、`PG_CONSTRAINT` | Error；失败事务需显式回滚 |
| `42601`、`42P01`、`42703`、其余 `42`、`22` | `PG_SYNTAX`、`PG_UNDEFINED_TABLE`、`PG_UNDEFINED_COLUMN`、`PG_SQL`、`PG_DATA` | Error；不返回 SQL 片段和列值 |
| `26000`、`25P02`、其余 `25` | `PG_STMT_INVALID`、`PG_TX_ABORTED`、`PG_TX_STATE` | Error；废弃语句或按 Ready 状态回滚 |
| `40001`、`40P01`、`57014` | `PG_SERIALIZATION`、`PG_DEADLOCK`、`PG_QUERY_CANCELED` | Error；不自动重试。`57014` 也可能来自服务端 statement timeout，不替换为客户端超时 |
| `08007`、`40003`、COMMIT 已可能发送但未见确定结论 | `PG_OUTCOME_UNKNOWN` | ResourceError；弃连，按业务唯一键核对，禁止猜测已回滚 |
| `08P01`、非法帧；其余 `08`、`57P01`；其他合法未知状态 | `PG_PROTOCOL`；`PG_CONNECTION_LOST`；`PG_SERVER_ERROR` | 前两者分别 Error、ResourceError 并弃连；其他 Error 仅在同步成功后允许继续 |
| 本地 DNS、TCP、传输、期限 | `PG_DNS_FAILED`、`PG_CONNECT_FAILED`、`PG_IO_FAILED`、`PG_TIMEOUT` | ResourceError；超时附固定阶段，B7 期限/额度也映射到相应身份 |
| `53` 类、池占满、获取截止、额度、平台 | `PG_SERVER_RESOURCE`、`PG_POOL_BUSY`、`PG_ACQUIRE_TIMEOUT`、`PG_LIMIT_EXCEEDED`、`PG_UNSUPPORTED_PLATFORM` | ResourceError；获取总期限或排队到期用获取身份，子阶段先到则用阶段身份 |

**发布规则。** 根/子任务中断沿原身份优先；其后本地截止优先于同刻到达的回复。提交已可能发出后若超时或中断，保留主身份并附固定 `outcome_unknown` 诊断；无更高优先级时才报 `PG_OUTCOME_UNKNOWN`。普通自动提交命令的 Execute 发出后若失联、结果超限、解码失败或交付失败，保留主错误并同样标注可能已生效。服务端已明确失败而清理又失败时，清理错误作 suppressed；无法确认连接同步即淘汰。即使拿不到诊断字段，调用方也应把这些失败视为不能盲目重放。

**诊断白名单。** 固定操作、阶段、方向、类别、稳定码、受审 SQLSTATE、封闭原因、计数及耗时。未知 SQLSTATE 不直接回显。错误 message 由固定模板生成；丢弃服务端 message/detail/hint/context、对象名、SQL 和位置片段、通知、参数、返回行、凭据、完整 DSN、地址、池键、PID/密钥、证书链及 OS/依赖格式化文本。约束覆盖 Debug、trace、panic、审计、CLI、归档元数据、快照、CI 原始日志和 cause/suppressed。私有结果缓冲释放前按敏感材料清理；调用方主动输出不由驱动控制。B7 SEC-001 已记录整核 `ureq` 合并 rustls `logging`/`tls12` 的风险，基线要求在下一刷新或 2026-12-31（北京时间）较早者复审；PG 需单独复测，不继承豁免。

## 10. 测试服务与证据

**服务分层。** 测试执行只访问隔离回环网络，不使用公网 DNS、共享数据库、真实账号或在线 CA。以下为未来作业设计，本轮没有启动服务或执行产品测试。

1. 三平台默认跑纯编解码、定钟和受控回环替身。替身按脚本发送分片/粘包、认证挑战、TLS 错误、错误帧、迟到响应与断线，精确记录消息类别、长度和宿主计数。只在内存比对秘密，不落原始报文。测试替身不能证明真实服务的认证、SQL、事务或隔离正确性。
2. Linux CI 按 D-22 增加独立 PostgreSQL 16、18 服务作业，固定补丁版和镜像 digest，预置镜像离线启动，限定回环随机端口，隔离临时数据卷、库、schema 和最小权限角色。启用 `hostssl`、TLS 1.3、SCRAM，禁止明文 HBA 路径和敏感语句/参数日志。管理员夹具独立建表、注入一次性口令，限时等到真实 TLS + SCRAM 查询通过才放行。用例无论成功、取消或失败均回收进程、连接、临时目录和证书。
3. 使用类似 B8 的专用证据构建：固定 `pg.test` 到回环、仅向测试会话注入隔离 CA 和可信测试时钟，实际走同一 SNI、SAN 和证书验证代码。另测无测试特性的发布件对同证书拒绝，核验无测试根、域名重写或信任开关。成功证据标明根来源，不声称覆盖公网根链。
4. 本地无 Docker 时，可用已审核的本机 `initdb` + `pg_ctl` 在独占临时目录起相同配置，只由测试宿主管理；不得接管已有实例。两者均不可用则执行替身并显式登记真实服务缺证，必跑 Linux 作业缺服务即失败。Windows/macOS 至少做单元、协议、TLS 替身和连接失败，未跑真实服务就标不可验证，不用 Linux 结果代替。

| 验收组 | 最小断言 |
| --- | --- |
| 成功与绑定 | 真实服务建连、零行、空值/空串、重复列名、边界整数、浮点、精确 decimal、含零 bytea、显式 JSON/时间 cast；带引号/分号和 `$1` 的值始终只出现在 Bind，模板不变；零参数、重复参数、计数不符、多语句、`RETURNING` 与 0 行更新。 |
| 错误与事务 | 真实 `23505`、`42501`、`25P02`、`57014`，替身补全映射和非法 SQLSTATE。事务提交、显式/关闭回滚、失败后拒绝提交、跨连接错用、COMMIT 回复前后断线；独立观察连接核对持久化效果和无重放。 |
| TLS 与认证 | 正确/错误口令、MD5/trust/明文/PLUS-only 拒绝、迭代上下界、nonce/签名错误；`S`/`N`、多余明文、SNI、无 ALPN、错名、过期、未知根、TLS 1.2、截断、耗尽 B7 时限与方向预算。失败链无明文重试。 |
| 权限与载体 | 逐位置空、默认、未知位、仅 network、足额掩码及宿主缩权；缺位时 DNS、socket、poll、熵、读写、文件和服务器接入计数全零。VM/直接 ABI/原生 O0/O3、删源 `.xiaoc`、真实 `.xar`、混代与组件缺失逐项对照。 |
| 协议与资源 | 短读写、截断、错误长度、列数/OID/格式不符、非法 Ready、Notice 洪泛、内存分配失败。每个限制测边界和 +1，旧槽保持，无部分输出。重复执行、失败、取消、析构、请求退出后句柄、预约、FD、TLS 会话和等待注册回到基线。 |
| 取消与并发 | 受控慢查询和锁等待，分别在 DNS、TCP、握手、SCRAM、写、首字节、物化、提交、发布前阻断；根/子取消与本地超时竞态，统计从唤醒至回收的中位和最大值。测多线程独立连接、跨线程拒绝、池自满、排队取消、清退竞争、DNS 变化、会话状态重置与旧租约失效。 |
| 保密与性能 | 口令、参数、返回值及服务端错误各放不同哨兵，扫描所有诊断出口和工件。按 32/64/128 KiB 结果、不同列数及池压满跑三平台 VM/原生 O0/O3，五独立进程分别记耗时、RSS、FD 和最长宿主段。可中断等待的回收目标沿 B8 中位 ≤100 ms、最大 ≤1 s，计算段另验。 |

**文档和状态。** [registry schema](../../resources/schemas/module-registry.schema.json) 的条目需要 `id/stage/status/code/tests/usedocs`。本轮不登记。实施时为 `stdlib.db.postgres`、`rust.xiao-runtime-pgsql` 分别登记可追溯路径，先 planned，具备实际代码、测试和草案教程后置 draft。按 20P §三补齐十项教程，含签名、能力、上限、错误恢复和兼容边界；建议完整夹具放 `tests/fixtures/docs/db.postgres/`，真实导入两种模块路径，用例注入隔离凭据，VM/原生逐字比对 UTF-8、LF、stdout、stderr 和退出码（成功 0、静态 1、根中断/载体拒绝 2、未捕获 Runtime 3）。

保留提交/tree、工具链、目标、双锁/依赖/镜像摘要、实际特性、Runtime 和归档身份、服务版本、根来源、CI run/job/attempt、失败与重跑及缺证项。参考 `tools/gates/b8-native.py`、`b8-pressure.py`、`b8-runtime-archives.py`，将新专项和教程接入 [工作区门禁](../../.github/workflows/workspace-gates.yml)。实现、服务矩阵、示例、链接与独立安全审阅通过后，再跑三平台维护回归、完整 workspace、`check:lock`、`check:docs`、`check:usedocs`、`check:layout`、`check:coverage`，同步 UseDocs、索引及 registry 到 verified。必测缺证保留 draft，verified 只覆盖明示范围，不等于发布授权。

## 11. 实施拆分与待决项

以 B9 公共契约和 SQLite 样板已可复用为假设，估算 **29～44 人日**，不含公共层首建、上游等待、跨平台排队和审阅返工。

| 阶段 | 人日 | 可验收交付 |
| --- | ---: | --- |
| PG0 准入与冻结 | 3～5 | 依赖/特性/体积探测，证实严格帧入口、熵和认证段边界；签收能力、错误、API、限额和威胁模型 |
| PG1 宿主与连接 | 5～7 | B8 适配抽取及回归、TLS 升级、SCRAM、取消、受控本地服务 |
| PG2 查询与类型 | 5～8 | 绑定、预编译、OID、结果物化、标签、SQLSTATE 和负例 |
| PG3 事务与池 | 5～7 | 事务状态机、租约代际、重置、取消和关闭竞态、额度归零 |
| PG4 语言与产物 | 5～8 | 句柄、intrinsics、ABI、VM/LLVM、模块、静态组件、归档/CLI 与混代拒绝 |
| PG5 验收 | 6～9 | 三平台、真实服务、教程、资源和性能、依赖复扫、独立审阅、证据与状态同步 |

PG0 通过后，协议夹具、受控服务、载体负例可按已签接口并行；核心会话状态机和跨后端能力表须各有唯一维护方。开工前请中枢与星崽书面裁定：

1. B9 静态原生边界、`D` 位与 `native_extension` 是否叠加、ABI/生成器/编号分配、模块实际路径、参数公共类型与错误族。
2. 是否接受 `postgres-protocol` 的依赖和认证残余风险、严格 TLS 的私有 CA 限制、无 PLUS 及不支持 MD5/trust；涉及 B7 变更须另案审阅。
3. 是否接受单线程池、无后台空闲清扫、断连取消和结果不确定语义；需要跨线程共享池、服务端取消或长连接时另冻，不能放宽 B7 限额。
4. 三平台预算、真实服务版本/镜像、测试根隔离、受控秘密注入与发布审阅责任。任一前置无法证明时保留研究状态。

**上游核对入口（2026-12-21）。** PostgreSQL 18 手册第 54 章 `Message Flow`、`SASL Authentication`、`Message Formats`、`Error and Notice Message Fields`，附录 A `PostgreSQL Error Codes` 及 SQL 命令 `DISCARD`；crates.io 索引和对应版本发布包的 `Cargo.toml`，`postgres 0.19.15` 的 `Implementation`、`tokio-postgres 0.7.19` 的 `Config::connect_raw`、`postgres-protocol 0.6.13` 的 `src/message/{frontend,backend}.rs` 与 `src/authentication/sasl.rs`、`sqlx 0.9.1` 的 `Cargo.toml.orig`。此处只核对接口、协议和依赖资料，未做供应链放行或服务互操作认证。
