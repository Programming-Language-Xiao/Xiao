# 26-DB-REDIS：Redis 驱动首版研究规格

> 2026-12-21，`codex/26-db-redis`，基线 `717e17e6`。研究草案，供 B9 公共契约评审。文中的签名、错误名、限额、版本增量和工期都是建议，未分配编号、实现、构建或实测。当前 [registry](../module-registry.json) 无数据库驱动条目。

**建议交付 `std.db.redis`：单节点、同步调用、可取消的非阻塞传输、严格 RESP2、二进制参数、全量有界结果和显式有界池。** 用 Rust 在 `xiao-runtime-redis` 内实现下述小型编解码器，复用 B7 TLS 客户端和从 B8 提取的传输层。首版不引入 Redis 客户端依赖、第二套调度器或通用原始命令通道。最重要的失败语义：**写出后丢失回复意味着执行结果未知；断连不能撤销写入，驱动不自动重放。**

## 1. 已有裁定与入口

| 依据 | 对本批的约束 |
| --- | --- |
| [20N-G](20n-standard-library-expansion-roadmap.md)、[20O](20o-official-library-program.md) | 20N 是历史路线。先冻结原生扩展的构建、隔离、授权、ABI、可信交付及取消契约，不能用子进程调用 `redis-cli` 实现。B8 [内部收口](20o-b8-4-closeout-plan.md) 不授权 B9 或产品发布。 |
| [20P §四、§六](20p-day1-library-architecture.md) D-13～D-19 | `std.db` 只约定共性，驱动有自己的句柄。静态内置、显式功能、独立数据库位、物化双限、首批有界池。SQLite → PostgreSQL → Redis → MySQL 是已确认上线顺序；同批提示词的 P2 Redis 可作并行研究编号，不能据此调换上线顺序。 |
| [B7 §二、四、六](20o-b7-0-freeze.md)、[B8 §三、五至七](20o-b8-0-freeze.md)、[20D](20d-capability-context.md) | 沿用本地句柄、可信根、检查点、请求授权、静态组件和载体预检。HTTP 的 origin、连接状态和错误码不属于 Redis。 |
| 20P §4.5、D-17、D-20～D-22 | Redis 先做简单命令。下文明确事务差异，不能承诺 SQL 回滚。教程从完整示例反推 API；Linux 真实服务容器与三平台协议测试分别取证。 |

### 目标教程（签名探针，当前不可运行）

受控夹具给出独占回环端口 `port`，服务不要求认证。示例只打印类型和长度；空 bulk 是存在的值，删除后的缺失是 `null`。教程定稿时由测试驱动显式传入端口，另做 TLS + ACL 和错误恢复示例。

```xiao
import std.db.redis as redis

c = redis.connect_local("127.0.0.1", port, 0, 2000)
try
    redis.set(c, [107], [], 1000)
    r = redis.get(c, [107], 1000)
    try
        print(redis.kind(r))
        print(len(redis.as_bytes(r)))
    finally
        redis.result_close(r)
    print(redis.delete(c, [107], 1000))
    missing = redis.get(c, [107], 1000)
    try
        print(redis.kind(missing))
    finally
        redis.result_close(missing)
finally
    redis.close(c)
```

目标 stdout 为 `bytes\n0\n1\nnull\n`，退出 0。每次运行新实例或独占测试库；共享测试服务时键加运行前缀。这里不使用密码字面量或命令行传密。

## 2. 实现选型与供应链

[workspace](../../core/rust/Cargo.toml) 为 edition 2024、resolver 3、`rust-version = 1.85`、MIT。核对 [产品锁](../../core/rust/Cargo.lock) 和 [基准锁](../../tests/benchmarks/Cargo.lock)：无 `redis`、`fred`、`tokio`、`url`。以下为清单比较，不是本地编译或可发布性证明；外部资料见 §9。

| 方案 | 收益、成本与裁决 |
| --- | --- |
| `redis = "=1.8.5"`（redis-rs，BSD-3-Clause） | 有同步与异步客户端、RESP2/3、命令及 pipeline。声明 Rust 1.88，超出仓库承诺；关默认特性可去掉脚本、Streams 等，仍有 `url`、`combine`、`socket2` 等，`tls-rustls` 拉入 `rustls-native-certs`。既有拨号、握手命令、解码分配和中断点都要重新核查。若必须评估成熟库，以同许可、声明 Rust 1.85 的 `=1.0.5, default-features=false` 做隔离对照，先复查维护与公告；不能仅凭 MSRV 回退投产。 |
| `fred = "=10.1.0"`（MIT，Rust 1.75） | 异步、多连接及重连功能适合另一种执行模型。默认 `transactions,i-std`，关闭仍依赖 Tokio（含 `rt-multi-thread`）、futures、`redis-protocol`、`url` 等；`enable-rustls-ring` 仍含 native roots、logging、tls12 特性。任务、取消、队列、池及 TLS 审阅面最大，本批不选。 |
| **推荐：私有 RESP2 子集 v1** | 独立实现协议规范中五个前缀和命令形状，不复制第三方源码；目标新增第三方产品包数 0。读到长度即可在分配前拒绝，传输、预算和输出提交统一。代价是自负协议正确性、模糊测试、真实服务差分和安全审阅。若必须支持任意 RESP3/推送，重开成熟编解码库选型；不在此状态机里逐个放行前缀。 |

**推荐版本。** 保持 [Runtime](../../core/rust/crates/xiao-runtime/Cargo.toml) 的 `rustls =0.23.48`（独立产品 `ring,std`）、`ring =0.17.14`、`rustls-webpki 0.103.17`、`webpki-roots =1.0.12`、`zeroize =1.9.2`；沿用 [HTTP 组件](../../core/rust/crates/xiao-runtime-http/Cargo.toml) 的 `c-ares =13.1.0`（`vendored,build-cmake`）、`c-ares-sys 13.0.0` 与现有目标系统适配。后两项是 Rust 包版本，另核对内嵌 C 源、CMake 和目标工具链。测试服务候选 Redis **7.2.17** 单节点（该标签 `COPYING` 为 BSD 三条款），仅作隔离互操作基准；不随 Xiao 分发服务器，不从客户端许可证推断其他服务端版本或镜像层的授权。

**进入实施的证据。** 两锁精确版本、registry checksum、源码/许可原文和 NOTICE、根包数据、撤回与安全公告快照、目标 feature 树、原生库及镜像 digest 一并审阅。预置只读 vendor 或校验过的 Cargo 缓存和测试镜像，在断网环境分别对两份 manifest 做 `--locked --offline` 解析、构建与测试；缺缓存明确失败，不在测试时下载。双锁只允许解释过的变更。比较同工具链、同目标、同优化的关驱动、仅 Redis、HTTP + Redis 三组，记录包数、冷构建耗时、静态归档、裁剪后可执行文件、链接图及峰值 RSS；检查重复 TLS/C 库和未使用符号。不能由包数推断实际体积。

[B7 SEC-001](20o-b7-closeout.md) 已记录整核经 `xiao-package → ureq` 合并 `tls12,logging` 的风险。原接受范围不自动覆盖 Redis；依赖刷新或 2026-12-31（北京时间）取早复审，重查整核特性、证书日志和拒绝 TLS 1.2，禁止为调试引入全局网络日志。

## 3. 连接与认证

### 候选入口

沿 [stdlib/http.xiao](../../stdlib/http.xiao) 和 [stdlib/tls.xiao](../../stdlib/tls.xiao) 的自由函数与必填参数。下列为签名表，`DbCredential` 是提请 B9 公共层提供的凭据引用，尚非 Xiao 类型。

```text
connect_tls(str host, int port, int db, DbCredential auth, int timeout_ms) -> RedisConnection
connect_local(str host, int port, int db, int timeout_ms) -> RedisConnection
pool_open_tls(str host, int port, int db, DbCredential auth, int capacity, int connect_ms) -> RedisPool
pool_open_local(str host, int port, int db, int capacity, int connect_ms) -> RedisPool
acquire_tls(RedisPool pool, int timeout_ms) -> RedisConnection
acquire_local(RedisPool pool, int timeout_ms) -> RedisConnection
release(RedisConnection c) -> none
close(RedisConnection c) -> none
pool_close(RedisPool pool, int drain_ms) -> none
```

1. **地址。** 显式 `host` 和 `port`（1～65535，惯用 6379，不猜 TLS 端口）。远端只有 TLS，按 B7 `validate_hostname` 规范化点分 ASCII DNS 名，1～253 字节，拒绝 IP、尾点、IDNA 和单标签。明文仅显式 `*_local`，只收 `127.0.0.1`、`::1` 两个字面量，无 DNS、无凭据，复核实际 peer；`localhost`、映射地址、通配、私网明文均拒绝。首版无 Unix socket、代理、环境变量猜测、URL/DSN 解析；`redis://`、`rediss://`、userinfo、路径、查询串整体拒绝且不回显。以后若加 DSN 只作显式受限配置解析，禁止内嵌口令和隐式覆盖。
2. **目的地址。** TLS 每次新建与每次池借出各取一份当次 A/AAAA 快照，不加搜索域、不信缓存；至多 16 条（去重前），映射 IP 先规范化，任一地址违反 B8 分类或部署允许列表则整次拒绝。禁未指定、多播、IPv4 全 1 广播、无作用域 IPv6 link-local；出站授权还要约束主机、端口及实际目标网段。最多顺序试两个已批准数值地址，仅 TCP 尚未建立且纯连接失败才换地址。核对 `peer_addr` 的 IP 和端口，拒绝后不发 TLS 或 AUTH。连接持有期间固定 peer，DNS 变化不迁移连接。
3. **TLS。** DNS、SNI、证书 DNS SAN 和池键共用同一规范名。调用 `component_support::tls` 的 B7 客户端，ALPN 传空串（不发扩展），只协商 TLS 1.3，按锁定 WebPKI 根、服务器用途和可信墙钟验链及名称。禁自选 verifier、宿主根、运行期 PEM、0-RTT、恢复、密钥日志、明文回退及 mTLS。需要私有 CA/客户端证书的部署首版不可用；Redis TLS 默认要求客户端证书，真实正例须在隔离服务端显式配置允许单向 TLS，客户端仍完整验服。握手完成前不交付应用数据。
4. **凭据。** 建议 `std.db` 从受控运行请求按非秘密槽名借出只读 `DbCredential`，绑定请求、代际、允许的驱动/目标/库；槽由宿主在启动时单独注入，缺槽/错域在 DNS 前拒绝。三种互斥模式：显式无认证、仅密码、ACL 用户名 + 密码（Redis 6.0 起）。用户名 1～128 UTF-8 字节且无控制字符，口令 1～4096 原始字节，不提供读回。池只保留受控引用；每次借出和直连/租约命令写入前核对代际。轮换或撤销使旧池及直连失效，拒绝新写，唤醒并清退在途操作；已写出者仍按执行未知处理。B7 `csprng.read` 只创建随机 `Secret`，不能当作已有密码导入口。若 P0 未交付安全注入和撤销，认证正例及发布阻塞，不改用源码常量、argv、明文 DSN 或隐式读环境。
5. **建连序列。** 预检 → 预约 → DNS/TCP → 可选 TLS → 可选 `AUTH password` 或 `AUTH username password` → 可选 `SELECT db` → `PING` → 发布。用新连接默认 RESP2，不发 `HELLO`、`CLIENT SETINFO` 或探测降级。`db` 是本驱动限定的 0～15；0 不发 SELECT，其余须服务端支持。逐条等 `+OK`，最终只收 `+PONG`，ACL 需允许 PING 及实际选库/业务命令。失败立即清退，不换认证形式、不交付半成品。池创建只验证配置及容量，首次新建在 acquire 执行同一序列。

## 4. 命令、数据与失败语义

### 一个执行内核，两种入口

`command(RedisConnection c, str name, [[int]] args, int timeout_ms) -> RedisResult`。名称单独传，只接受下表精确大写 ASCII；`args` 不含命令名，每项是独立的 `[int]`（下称 B），元素严格为 0～255 的 `int`。例如 `command(c, "GET", [[107]], 1000)`。先查命令、个数、总长、各项及数值语法，再按 `*argc\r\n` 和逐项 `$字节数\r\n数据\r\n` 编码，包括命令词。空格、NUL、CRLF、任意非 UTF-8 字节均是数据。无 inline、原始帧、格式串、自动分词或未知命令透传。`args` 与 typed 路径共享同一命令描述表和解码器，不能靠绕开包装调用未授权命令。

下表省略统一首参 `RedisConnection c` 和末参 `int timeout_ms`；中间参数即完整形状。typed 入口对整数作十进制编码，校验响应后直接取标量或返回结果句柄；无多余公开结果需要关闭。普通 `command` 一律返回须关闭的结果。`none` 表示调用成功，不代表空 bulk。

| 命令 | typed 包装与中间参数 | 成功响应及限制 |
| --- | --- | --- |
| PING | `ping() -> none` | 仅 `+PONG`，无自定义消息 |
| GET / HGET | `get(B key) -> RedisResult`、`hget(B key, B field) -> RedisResult` | bulk 或 null；缺键/缺字段不是错误 |
| SET | `set(B key, B value) -> none` | 仅 `+OK`；无条件覆盖，不保留旧 TTL；首版不带选项 |
| DEL | `delete(B key) -> int` | 单键，0 或 1 |
| EXPIRE | `expire(B key, int seconds) -> int` | 0 或 1；本驱动只收 1～2147483647 秒，拒绝非正数，避免隐式删除 |
| INCR | `incr(B key) -> int` | 有符号 64 位新值；非整数或溢出按服务端错误处理 |
| HSET | `hset(B key, B field, B value) -> int` | 限一对；1 新增，0 更新 |
| LPUSH / RPUSH | `lpush(B key, B value) -> int`、`rpush(B key, B value) -> int` | 单元素，新长度 ≥1 |
| LRANGE | `lrange(B key, int start, int stop) -> RedisResult` | 两端含，允许负索引，结果只含 bulk；空列表为 `*0`。同号索引可预知的跨度超限提前拒绝，混合符号仍受回复限额 |

通用入口数字位置只接受规范 ASCII 十进制（`0` 或非零起始，负值只允许负号且不接受 `-0`），范围按 typed 校验，`start/stop` 用 i64，跨度计算检查溢出。`SET` 后另调 `EXPIRE` **不是原子过期写**；需要时另审 `SET ... EX`，不自动拆成两条。仅命令名匹配，额外选项/参数也必须拒绝。

### 结果模型

| RESP | `kind(RedisResult r) -> str` | 访问及校验 |
| --- | --- | --- |
| `+` simple string | `text` | `as_text(r) -> str`，仅命令预期的 `OK` / `PONG` |
| `:` integer | `int` | `as_int(r) -> int`，精确 i64，再验命令值域，不经浮点 |
| `$n` bulk | `bytes` | `as_bytes(r) -> [int]` 独立副本；也可显式 `as_text(r)` 严格 UTF-8 解码，非法报 `REDIS_ENCODING`，原值仍可取 |
| `$-1` null bulk | `null` | `is_null(r) -> bool`，没有可读载荷；`$0\r\n\r\n` 是空 bytes |
| `*n` array | `array` | `array_len(r) -> int`、`array_bytes(r, int index) -> [int]` 零基，独立副本。只接受 LRANGE 的一层非空值 bulk 元素，允许零长度元素 |
| `-` simple error | 不产生结果 | 结构化抛错，见下表；数组内错误不符合 LRANGE 形状 |

`result_close(RedisResult r) -> none` 幂等。结果是独立物化的紧凑字节区和偏移表，连接归还/关闭后仍可读；错访问器与越界分别为 `REDIS_RESULT_TYPE`、`REDIS_INDEX`，不影响连接。首版无 `dynamic`、异构数组、NULL 哨兵整数、流式游标或 JSON 中转。RESP2 `*-1` 虽合法，当前无匹配命令，视为形状错误。RESP3 的 `_`、布尔、double、big number、map、set、属性、push、blob error、流式类型一律拒绝，不把 bulk 猜成 float、文本或 map。以后扩展须单独冻结协商、精度、二进制键、重复键和推送分流。

### 明确后置

- `PUBLISH`、`SUBSCRIBE`、模式订阅和退订全不开放。将来 PUBLISH 可独立返回订阅者数量；订阅需专用连接、背压和取消协议，不能进普通池。
- 无 pipeline 或事务句柄，`command` 收到 `MULTI/EXEC/DISCARD/WATCH` 时写出前报 `REDIS_UNSUPPORTED`。建议确认 D-17 的 begin/commit/rollback 对首版 Redis 不适用。未来 pipeline 按序逐项保留错误、整批设双限，不保证原子性；MULTI 须独占连接，逐条确认 `QUEUED`，区分入队失败、EXEC 中各项错误、WATCH 冲突与断线未知。WATCH 冲突时 EXEC 返回 RESP2 null array（`*-1\r\n`），区别于零元素数组（`*0\r\n`）。EXEC 前可 DISCARD，失步则断连；已执行项不能回滚，不能把 DISCARD 包装成 SQL 回滚。
- 无 Cluster、Sentinel、Streams、阻塞命令、Lua/Functions、模块命令、`KEYS`、管理、监控、客户端跟踪和重定向。`AUTH/SELECT/HELLO/CLIENT/QUIT` 不进入用户白名单。拒绝由端点或服务端文本指定的新目标。

### 机读错误与恢复

建议沿 `error_code(Error)` 和 B8 的大写字符串码，公共 `DB_*` 由 P0 统一，`REDIS_*` 保留非 SQL 差异。只读首个完整、区分大小写的 ASCII 错误词（空格或行尾分界，最长 32 字节）做封闭匹配；其余文字永不进错误对象。`WRONGTYPEX` 不匹配 `WRONGTYPE`。

| 条件 | 候选稳定身份 | 恢复边界 |
| --- | --- | --- |
| 参数错误、命令不支持、连接忙/池模式不符 | `REDIS_INVALID_INPUT`、`REDIS_UNSUPPORTED`、`REDIS_STATE` | 本地 Error，零写出，原连接不变 |
| 目标拒绝、解析、拨号、TLS | `DB_TARGET_DENIED`、`DB_DNS_FAILED`、`DB_CONNECT_FAILED`、`DB_TLS_FAILED` | 阶段失败不发布；证书、名称、握手、截断详情封闭 |
| `-WRONGPASS`、`-NOAUTH`、AUTH 阶段 `-ERR`；`-NOPERM` | `DB_AUTH_FAILED`；`DB_ACCESS_DENIED` | 区分认证与服务端 ACL；失效清退。SELECT 的一般错误 `REDIS_SELECT_FAILED` |
| `-WRONGTYPE` | `REDIS_WRONGTYPE` | 已完整消费且状态干净时可继续；不改变返回类型来掩盖错误 |
| `-MOVED` / `-ASK`、`-READONLY` | `REDIS_REDIRECT_UNSUPPORTED`、`REDIS_READONLY` | 断开，不解析/记录新地址，不重试 |
| `-ERR`、`-OOM`、`-BUSY`、其他合法错误 | `REDIS_SERVER`，原因仅取固定枚举或 unknown | 不匹配自然语言（如 INCR 溢出）；保守丢弃连接 |
| 非法帧、命令回复错型、未请求的数据；读写失败或 EOF | `REDIS_PROTOCOL`；`DB_IO_FAILED` | 清缓冲并销毁，不能留给下一次读；B7 认证截断优先按 TLS 失败 |
| 本地期限、借池超时、配额、平台缺接线 | `DB_TIMEOUT`、`DB_POOL_TIMEOUT`、`DB_LIMIT_EXCEEDED`、`DB_UNSUPPORTED_PLATFORM` | ResourceError；超限发生在入站时断开，借池失败不伤及已借连接 |

I/O、DNS、拨号和额度类走 ResourceError；输入、服务端和协议类走 Error。保留安全的源码位置、cause/suppressed 和阶段，原始库错误换成固定原因。内部不变量异常走既有 Fatal 通道。第一处可能写出之前标为 `not_sent`，一旦把请求交给传输就保守标 `unknown`，完整有效回复才是 `replied`；作为脱敏诊断字段，不要求语言已有成员读取。即使最后分配/发布失败也不能据错误码自动重发，尤其是 INCR、LPUSH。取消与根截止保留原身份，不能被这些包装码覆盖。

## 5. 运行时、ABI 与授权

### 代码归属和交付

| 落点（均为后续工作） | 需要落实的契约 |
| --- | --- |
| `stdlib/redis.xiao` | 按本批指定物理文件作薄包装。逻辑名只提供 `std.db.redis` / `stdlib.db.redis`，不再开放 `std.redis`。当前 [canonical_module_identity](../../core/rust/crates/xiao-standard-library/src/lib.rs) 只归一前缀，[module_loader](../../core/rust/crates/xiao-driver/src/module_loader.rs) 按点拆分查工程索引并检查 `EXECUTABLE_STANDARD_MODULES`。平铺文件不会自动形成子模块。P0 应为四驱动统一建立物理路径到逻辑身份的显式索引，生成 `db` 命名空间、隐藏原平铺名，并让前端、VM、静态导入、归档和 tree 指纹读同一索引。若 P0 选择目录布局则统一改为 `stdlib/db/redis.xiao`，不并存两个副本。 |
| `xiao-runtime-db`、`xiao-runtime-redis` | 前者建议承载凭据、错误、预算、通用许可计数；后者 `rlib` + 受控原生静态组件，显式 `db-redis`，分 `command/resp/connection/pool/limits/vm/abi_redis`。VM 与 LLVM 进同一内核；核心只认识标签与通用载荷，不反依赖各驱动。无动态插件、供应商布局、直接系统 FFI 或普通包依赖求解。 |
| `xiao-intrinsics`、类型与 IR | 以 [intrinsics.json](../../core/rust/crates/xiao-intrinsics/intrinsics.json) 中 162 为元数据样板，登记模块私有入口、精确元数、参数、效果、能力、错误顺序与唯一符号。当前有 `IntArray`、`StrArrayArray`，`[[int]]` 还需 `IntArrayArray` 参数校验和 lowering。连接、池、结果及共享凭据补类型检查、IR/TAC、字节码验证、所有权和拒绝序列化矩阵。 |
| VM / C / LLVM | 仿 [HTTP VM](../../core/rust/crates/xiao-runtime-http/src/http/vm.rs)、[VM 调用点](../../core/rust/crates/xiao-vm/src/semantics/data_intrinsics.rs)、[native_http](../../core/rust/crates/xiao-runtime-abi/src/native_http.rs) 和 [组件桥](../../core/rust/crates/xiao-runtime/src/abi_component.rs)。请求内 `RedisContext`，`RuntimeValue` 对应 `ComponentHandle`，释放走 `ObjectPayload::on_drop`。`xiao_runtime_redis_<op>(const XiaoValue* ..., XiaoValue* out, uint64_t capabilities) -> int32_t`，16 字节槽借读，独立预留输出，成功一次发布；失败保持输入/旧输出不变。同步生成声明、静态/动态 lowering、符号白名单、DCE、COFF Complete 及按需链接。 |
| 版本与载体 | 基线 [ABI 1.25](../../core/rust/crates/xiao-runtime-abi/src/lib.rs)、[生成器 33](../../core/rust/crates/xiao-codegen-llvm/src/lib.rs)、intrinsic 至 178（100 墓碑）、C 标签至 30。若 P0 一次冻结完整增量，可候选 1.26 / 34；否则基于落地代际再递增。编号集中分配，不抢其他驱动区间。stdlib 接口 1、TAC ABI 1 仅在兼容添加时保持；必选编码另审。更新 `.xiaoc`、`.xar`、原生元数据、双锁、缓存、ABI 区间、特性/组件、目标、intrinsic 和 stdlib 摘要。缺模块、组件、链接身份或错代在执行前拒绝；混代 `.xiaoc` 用 `X11-XIAOC-001`、`.xar`/原生用 `X17-XAR-007`，退出 2、零用户事件。 |

### 能力矩阵

[现状](../../core/rust/crates/xiao-intrinsics/src/lib.rs)：`DEFAULT=0x7f`、`KNOWN=0x1ff`，位 9 当前非法。建议 P0 正式修订 20D 后才分配 `database=0x200`，`KNOWN=0x3ff`，默认不变。静态内置没有加载第三方扩展，不因静态链接默认要求 `native_extension`；无文件、进程或环境访问。若 P0 定义另有要求，须统一改掩码、CLI 校验和载体测试。

| 入口 | 最小位（按上述提案） | 说明 |
| --- | --- | --- |
| `connect_local`、`pool_open_local`、`acquire_local` | `database → network` = `0x208` | 纯配置建池也先验授权；内部单调期限沿 B3，不向用户提供时钟值 |
| `connect_tls`、`pool_open_tls`、`acquire_tls` | `database → network → clock → crypto` = `0x30a` | 池类型必须匹配，任何取用凭据、DNS、socket、poll、墙钟、熵之前一次查齐；缺位不进入 resolver，不能先拨号后补验 |
| `command`、typed、`release`、`close`、`pool_close` | 静态 `0x208`，已有 TLS 句柄另复核原 `0x30a` | 只操作已有连接，不能新拨号或刷新握手；入口掩码与启动授权相交，再核句柄的不可变模式与能力。TLS 创建/借出已把完整需求带入可达闭包。强制回收仅销毁原资源，不借清理获得授权 |
| 结果访问与 `result_close` | 0 | 只读本地数据或清理，无网络；打印、读取 argv 等由各自入口另计 |

`.xar` 字段 16 与受控原生记录所有可达真实调用的能力并集；间接调用不能排除 TLS 来源时保守取并集。注意 [ArchiveClosure::http_requirements](../../core/rust/crates/xiao-driver/src/archive_closure.rs) 目前只在 `stdlib.http` 存在时汇总，须同步改 `archive.rs`、`run.rs`、`data_dependencies.rs` 和 [组件识别](../../core/rust/crates/xiao-codegen-llvm/src/artifact_components.rs)，覆盖仅 Redis、仅 HTTP、两者并用和均不使用。缺位 `X06-RUNTIME-026`，源码/VM 调用点可捕获，归档和受控原生预检在模块初始化前退出 2。直接 C 调用也强制检查，禁止把参数掩码当授权来源。

优先级：静态类型 `X04-TYPE-002` → ABI 槽/动态类型 `X06-RUNTIME-002`、异线程 `010`、异请求/实例 `025` → 能力 `026` → 根取消 `X09-DRIVER-001`、根截止 `X09-DRIVER-002`、子任务取消 `X06-RUNTIME-027` → 句柄存活/状态 → 参数与限额 → 可恢复分配（失败 `X06-RUNTIME-011`）→ I/O。每个阶段和发布前重查根控制、本地截止，再交付阶段结果。中断经 `Failure::Interrupted` 原样返回，清退先行。未捕获普通运行错退出 3，静态错 1。

### 等待、取消和复用

**传输复用到字节层。** [host.rs](../../core/rust/crates/xiao-runtime-http/src/http/host.rs) 的非阻塞 dial、peer 核验、poll/WSAPoll、取消唤醒，[dns.rs](../../core/rust/crates/xiao-runtime-http/src/http/client/dns.rs) 的 c-ares 调用线程驱动和 [budget.rs](../../core/rust/crates/xiao-runtime-http/src/http/budget.rs) 的 deadline 是私有 HTTP 模块。[Flow](../../core/rust/crates/xiao-runtime-http/src/http/client/transport.rs) 还绑定 `Origin`、HTTP ALPN 和 `Frame`。P0 建议抽出内部 `xiao-runtime-net`，只收核准端点、预算/取消、限额及 TLS 协议策略，返回有界字节和中性失败，由两侧分别映射错误；先跑 B8 等价回归。Redis 不链接 HTTP 解析器，不复用 HTTP 池，不经 `ureq` 或裸 `ToSocketAddrs`。TLS 继续走 [component_support::tls](../../core/rust/crates/xiao-runtime/src/component_support.rs)，不直接创建第二套 rustls 配置。

**同步不等于无期限阻塞。** 操作占用当前调用线程，VM 在本次调用完成前不会执行该线程后续指令；有并行需求由调用方显式创建 Xiao 任务、在任务内建自己的池。禁隐藏工作线程、Tokio、后台保活和跨线程传句柄。用 B3/22 检查点及 `RuntimeCancellation` 的 hook 唤醒等待，单次 poll ≤5 ms，依赖调用前后、每 4096 字节或 1024 项（取先到者）检查。不能抢占内核/依赖内部临界段，须另测最长停留；不能满足上限就阻断签收。取消由根/任务令牌发起，不提供同线程无法及时调用的 `cancel(c)`；不发 `CLIENT KILL`。

1. **所有权。** 所有句柄绑定进程实例、请求、线程和代际；赋值仅别名。禁止容器、闭包捕获、全局、比较、哈希、序列化、XCON 和跨任务 transfer。`ready → busy → ready`，每连接仅一条在途命令；重入报 `REDIS_STATE`。发起 I/O 后超时、取消、截断、错帧、超限、未知写入进 `broken → closed`，不能复用。根退出强制释放所有别名指向的资源。无自动重连；下次显式 connect/acquire 才能建新连接。
2. **有界池。** `open → draining → closed`。键含请求、池代际、模式、规范 host/port、实际 IP、库号、凭据槽代际、信任根/策略、RESP 版本；不存密码或其摘要作键。新建中 + 在借 + 空闲始终 ≤ capacity，先占许可再拨号，失败回退。每池同线程独有，本线程已借满立即报 `DB_POOL_TIMEOUT`，不等自己归还；共享进程连接许可暂满时允许每池一个可取消等待者，受 acquire 总截止约束。前台借还时惰性淘汰，空闲 TTL 只决定是否可复用，静止时不承诺后台按时释放 FD。
3. **复用检查。** 借出前核凭据和 DNS，校验 peer、空闲/寿命/交换次数、无未读数据、无半帧、无 FIN、无待发送字节或 TLS 部分记录，见 [B7 `transport_boundary`](../../core/rust/crates/xiao-runtime/src/tls/mod.rs)。不合格条目销毁，未发送业务请求且地址策略允许才可在同一次 acquire 的剩余预算内新建。无连接状态修改命令，因此不依赖 RESET。每条命令写入前也查安静边界；预检无法消除随后断开的竞态。
4. **消费。** `release` 只收池租约，成功归还或丢弃后旧别名全部失效；复借有新代际。`close` 直连/租约均物理销毁，绝不归池。相同合法别名重复清理幂等，普通访问已关闭报 `X06-RUNTIME-025`。`pool_close` 拒绝新借出、撤销等待，立即回收空闲与同线程未使用租约；对在途操作发取消，在统一 drain 截止内收尾，超时强制断开，归还不得复活池。正常 TLS 关闭限时 `finish → take_in` 送完密文，处理 peer 通知/`eof` 后 `destroy`；失败和强退直接销毁并清队列，不发送 QUIT。Drop 兜底不等待网络，不覆盖原错误。

## 6. 限额与安全

以下为待压测的**硬上限**，边界含等号，KiB/MiB 为 1024 进制。调用者可缩短期限，不能传 0 或无限等待。P0 公共配额、B7、宿主和下表同时生效，取更严者。

| 对象 | 候选值与计费方式 |
| --- | --- |
| 命令 | 名称 1～16 字节；`args` 0～3 项，含命令最多 4 个 bulk，具体个数按 §4。key、field 各 1～1024 字节，value 0～64 KiB。整条请求含 RESP 头尾 ≤72 KiB；内部 AUTH 等逐条也受总限 |
| 响应 | 单 bulk ≤64 KiB，含头尾总响应 ≤256 KiB，按解密后的 RESP 原始字节计。数组层数 ≤1（标量 0）、元素 ≤1024、含根节点 ≤1025；单行 `+`/`-` 含头尾 ≤1024 字节，整数/长度行含头尾 ≤24 字节。每个握手回复另限 1024 字节 |
| 内存 | 每次 I/O ≤16 KiB，解析器保留区和偏移表合计 ≤288 KiB/回复。Redis 私有堆、在建输出、结果、临时凭据及等待结构按实际容量预约，请求 ≤16 MiB、进程 ≤128 MiB；已发布的独立 Xiao 数组归用户值预算。不能用 1 字节估算一个 `[int]` 元素，转数组前按实际布局再验。B7 保护内存单列 |
| 并发 | 池容量 1～4，池数请求/进程 2/16；物理连接（含在建、空闲、直连）请求/进程 8/32，规范主机 ≤4；结果句柄 8/32；空闲每池 ≤2、进程 ≤8。建议共享传输层总 socket ≤64（含 resolver、唤醒、在建和空闲）、DNS 并发 ≤4，叠加 B7 TLS 会话 8/32。把 HTTP 与 DB 合并计数须经 P0 和 B8 回归批准，不能为每个驱动复制全额 |
| 连接与获取 | connect / `connect_ms`、acquire 各 1～30000 ms。acquire 从入口覆盖等待、复核、可能的新建；新建再取 `connect_ms`。DNS ≤2000、TCP 两次合计 ≤3000、TLS 握手 ≤5000、AUTH + SELECT + PING 合计 ≤3000 ms。等待许可到期报 `DB_POOL_TIMEOUT`，已进入建连阶段超时报 `DB_TIMEOUT` |
| 命令与回收 | 每条 1～30000 ms 含预检、编码、传输、解析和发布。写 ≤5000、读 ≤10000、连续 I/O 无进展 ≤1000 ms；仅实际传输进展可刷新无进展窗口。空闲 ≤5000 ms，TCP 寿命 ≤30000 ms、最多 128 条业务命令，耗尽后关闭；`drain_ms` 1～2000，单连接正常关闭 ≤1000 ms，多个连接共享池截止 |

绝对截止用单调钟，`effective_end = min(根, 调用总限, 当前阶段, 无进展, drain, TCP 寿命, B7 会话截止)`，只取适用项。TLS 创建时用根与连接寿命的剩余较短者作为会话上限，建连/握手阶段在外层独立限时，不能让会话把短建连预算续长；保存绝对截止，复用不重置。B7 仍限定超时 ≤120000 ms、握手每方向 256 KiB、会话每方向 16 MiB、队列每方向 128 KiB，按实际密文另计。协议完整性与会话预算任一失败即丢弃连接。若公共层只能采用 B8 更短的创建操作截止，连接随该截止提前退休。

**解析器验收条件。** 单向游标、固定状态 `prefix → line → payload → CRLF → complete`，数组只维护剩余项数与偏移表。跨片保留游标和半个 CRLF，禁止递归、反复扫描已有前缀、无界 `read_line` 和按声明长度直接扩容。严格 CRLF、十进制长度与 i64 有界累积，长度负数仅 `$-1` 在允许的位置有效；先检查语法、类型、节点、总字节和剩余预算，再做受检加乘、容量预约、复制。比如 `$65537\r\n` 不等正文就拒绝，`*1025\r\n` 不建索引，第二层 `*` 当场拒绝。单帧完成后已知多余字节、部分 TLS 记录或提前 EOF 均不得作为下一条回复。超限不截断、不试图读空巨帧，不发布部分数组。无效语法报协议错，合规尺寸超限报额度错。

**敏感数据。** 只允许固定操作/阶段/错误、方向、粗粒度计数、耗时和执行确定性；AUTH 不记长度。驱动禁止记录或归档运行时 DSN、地址、凭据槽名、用户、密码、键、值、原始命令、返回体、错误行、证书、OS/依赖原文及它们的可反推摘要。覆盖 Debug、诊断、panic、日志、追踪、cause、suppressed、缓存、`.xiaoc`、`.xar` 和 CI 附件。源码字面量仍可能进入编译产物，脱敏不替代宿主注入。AUTH 独立预分配缓冲，发送完、失败、取消和退出均 `zeroize` 已初始化私有材料；非必要不复制，池不留明文。用户已持有的副本、第三方内部、寄存器、换页和异常终止无覆盖保证。禁用测试服务持久化、命令记录和数据转储，异常退出也回收夹具。

## 7. 离线测试与证据

### 服务分层

1. **默认三平台，无 Docker。** Rust 测试进程内建独立 TCP 对端，绑定 `127.0.0.1:0`，可用时再跑 `::1`；以静态字节向量核请求、按脚本分片、延迟、断开，不能复用被测编解码器充当判据。测试域 `redis.xiao.test` 只经回环 DNS 夹具解析，禁公网查询及回退。仿 [B8 本地 TLS 对端](../../core/rust/crates/xiao-runtime-http/src/http/client/tests/tls_peer.rs)，只在不可发布的测试构建注入 CA/时钟，另验产品拒绝测试根、无 `tls-test-support` 与测试私钥。用屏障触发取消，不靠长 sleep 碰时序。
2. **真实服务。** 本地有审定 `redis-server` 可在临时目录启独占实例，无需 Docker。只监听回环、关闭 RDB/AOF、固定资源和就绪截止、按用例隔离键空间，结束回收进程/端口/目录。明文实例无凭据；另起具备 TLS 的实例，`port 0`、独立 `tls-port`、测试证书、`tls-auth-clients no`、最小 ACL，密码只经受保护的测试配置注入。对照真实 AUTH、SELECT、命令返回值和错误；无 TLS 构建不能计作 TLS 正例。
3. **CI。** [workspace-gates](../../.github/workflows/workspace-gates.yml) 已有 `ubuntu-24.04`，建议将 D-22 Linux 真服务设为独立必需 job，和 [维护回归](../../.github/workflows/maintenance-regression.yml) 的协议矩阵并行。先核 Linux + Docker、预置镜像 digest、TLS 能力及端口绑定，服务只映射到宿主回环，测试网络禁止外连，禁止运行中拉取 `latest`。无 Docker 用替身 + 预装进程提供快反馈，D-22 容器证据仍缺，需换 runner 或书面修订；不把 skip 当通过。Windows x64 MSVC、macOS arm64 至少交协议/单元/连接失败，真服务缺项标“不可验证”，不外推 Linux x64 GNU 成功。

### 必测矩阵

| 组 | 刺激 | 通过条件 |
| --- | --- | --- |
| 功能差分 | 逐命令 typed / command；含 NUL、CRLF、非法 UTF-8、空 bulk、缺失、空列表、负索引、i64 边界、错类型、过期 | 替身核字节和真实服务核语义；NULL/空值不混，截断不发布。`WRONGTYPE` 后可 PING，非 UTF-8 仍可取 bytes。过期测试用有界等待 |
| 输入与分帧 | 未开放命令、错误个数、命令名含空格/换行、错误元素、每个切分点、粘连两帧、坏尾、超长数字、负长度、嵌套、RESP3 push | 本地拒绝零写；协议错销毁；按固定种子做属性/模糊回归，分片等价、无 panic、内存有界、解析工作量线性 |
| 大响应 | 对 §6 每个上限测 N−1/N/N+1；许多空元素、单值合法但总量超、只有大长度头、分配失败注入 | 不按虚报长度分配；边界内成功，超额有稳定码；旧输出不改，下一条不能误读剩余帧 |
| 能力与目标 | 0、默认、旧 KNOWN、仅 database、`0x208`、`0x20a`、`0x30a`、逐位剔除、未知位；回环以外明文、混合 DNS 答案、peer 不符、池复借 DNS 变化、MOVED | VM/ABI/归档/原生拒绝顺序一致；缺位时 DNS、socket、poll、读写、取熵和凭据访问计数为零并核 OS 观测；无重定向拨号 |
| 认证与 TLS | 无认证、仅密码、ACL、错密码/权限不足、撤销、错库；TLS 1.3 无 ALPN、错名、过期、未知 CA、坏钟、TLS 1.2、要求 mTLS、截断 | 逐字节核握手后第一条应用命令；校验失败零 AUTH，认证失败零业务命令，不回退。用唯一哨兵扫描错误、日志、归档与证据，命中为零 |
| 超时与取消 | DNS、拨号、TLS、AUTH、池等待、写一半、慢读、解码、发布前分别触发阶段超时/根截止/根取消/子任务取消 | 核超时身份与优先级，无重发。对端执行 INCR 后丢回复，另连观察仅增加一次。根中断无新结果；可中断等待取消至清退中位 ≤100 ms、最大 ≤1 s（沿 B8 候选线） |
| 并发与释放 | 多请求各自池、同时耗尽、同线程借满、跨线程/请求、旧代际、重复释放、池关闭、漏 close、与 HTTP 同时压满 | 不串库/身份，无死锁。每例请求退出后连接、池、租约、在途、等待者、socket/FD、DNS 通道、取消 hook、TLS、结果、私有字节和许可净增量全为 0；并发用隔离进程核全局基线 |
| 载体与开关 | 单导入/别名、只用 Redis、混用 HTTP、关 feature、混代、篡改需求、冷/热缓存、删源同代回放、Windows COFF | VM、原生 O0/O3、直接 C 及两种归档一致；负例预检退出码、用户事件数和宿主计数符合 §5。B7/B8 原路径等价，无私带 HTTP 组件 |

**证据升级。** 后续在 `docs/UseDocs/library/redis.md` 依 20P 十项写教程，在 `tests/fixtures/docs/redis/` 放真实导入的完整成功、失败和清理示例。VM 与受控原生逐字对 stdout、退出码；每个 `--exact` 独立且恰好 `1 passed`。未实现的 UseDocs 保持 `planned`；有实际路径后在 `docs/module-registry.json` 登记 `stdlib.db.redis`、`rust.xiao-runtime-redis` 的 `draft`，按 [schema](../../resources/schemas/module-registry.schema.json) 给 `id/stage/status/code/tests/usedocs`，同步 stdlib README、兼容身份、DevDocs、UseDocs 索引及目录登记。参照 [布局检查](../../tools/repo-check/src/layout.ts) 和 [文档检查](../../tools/repo-check/src/docs.ts)，不能用 registry 代替执行白名单。

实施批证据建议落 `docs/DevDocs/assets/26-db/redis/entry-<日期>-<批次>/`，绑定 commit/tree、两锁摘要、工具链/目标、feature、组件和镜像身份、样本种子、命令、退出码、脱敏日志、资源峰值/归零、性能、CI run/job/attempt、失败及重试。三平台各用 5 个独立进程测 16/32/64 KiB 和阵列项数倍增，分开报编解码、传输、TLS；建议沿 B8 中位耗时相邻比 VM ≤3、原生 ≤3.5，单调用 RSS 增量 ≤64 MiB。经独立网络/协议/供应链审阅、严重与高危清零、中低风险具名接受、D-22 服务证据、完整教程和同代三平台维护、workspace、docs/usedocs/layout/覆盖率门禁全过，才同步转 `verified`。缺证据保持原状态，产品发布另签。

## 8. 实施拆分与待决项

按一名熟悉 Xiao Runtime 的工程师净人日估计，已有 P0 公共 ABI、凭据与 SQLite 样板，CI 排队、跨驱动公共实现与重大返工另计。

| 包 | 人日 | 依赖与验收 |
| --- | ---: | --- |
| R0 契约与夹具 | 2～3 | 与 P0 对齐签名、错误、限额、示例、声明清单和独立字节向量 |
| R1 RESP2 与命令 | 4～6 | R0 后纯内核，白名单、编解码、结果、边界与属性测试 |
| R2 传输与认证 | 4～6 | R0 + 可用公共传输后，与 R1 并行，交 peer、TLS、AUTH、期限及取消证据 |
| R3 池与生命周期 | 3～5 | R1/R2 合流，容量、故障、代际、drain 和混合压力归零 |
| R4 语言、载体与包装 | 5～7 | R0 后先做声明/类型，R3 后接 VM/LLVM、归档/组件/CLI、真实示例 |
| R5 互操作与审阅 | 4～6 | 提前准备离线 Linux 服务，集成后跑真服务、三平台、性能、教程与独立复核 |

**Redis 专属 22～33 人日**；若需本批承担 B8 公共传输提取及等价回归，另加 4～7 人日，共 26～40 人日。先冻结 P0，协议与测试对端可并行准备，网络层由一个公共负责人交付，避免各后端同时改 ABI 表或 HTTP 私有代码。

**待星崽/中枢书面裁定：** ① P0 能力编号、ABI 增量、物理路径映射、凭据配置/撤销与共享配额；② 小型 RESP2 自实现及审阅门槛、服务镜像与许可、依赖合并和 SEC-001 复审；③ 仅回环明文、生产单向 TLS 的部署限制，私有根和 mTLS 另批；④ Redis 事务后置与 D-17 适用范围，池先按线程独有；⑤ 若要先于 PostgreSQL 上线或以无 Docker 进程替代 Linux 容器，分别变更 D-19、D-22。未变更时沿原裁定。

## 9. 外部核对依据

以下是选型与协议依据，版本特性以对应标签清单为准；服务端允许的命令、长度和类型不等于本驱动开放的范围。复核日期 2026-12-21。

```text
redis-rs 1.8.5 / 1.0.5：许可、MSRV、必选依赖、默认和 TLS 特性
https://github.com/redis-rs/redis-rs/blob/redis-1.8.5/redis/Cargo.toml
https://github.com/redis-rs/redis-rs/blob/redis-1.0.5/redis/Cargo.toml
fred 10.1.0：Tokio、redis-protocol、TLS 特性与许可
https://github.com/aembke/fred.rs/blob/v10.1.0/Cargo.toml
Redis：握手、RESP2/3、AUTH、服务端证书策略、事务与命令返回值
https://redis.io/docs/latest/develop/reference/protocol-spec/
https://redis.io/docs/latest/commands/auth/
https://redis.io/docs/latest/operate/oss_and_stack/management/security/encryption/
https://redis.io/docs/latest/develop/using-commands/transactions/
https://github.com/redis/redis/tree/7.2.17/src/commands
真实服务候选版本、许可与 CI 容器前置
https://github.com/redis/redis/blob/7.2.17/00-RELEASENOTES
https://github.com/redis/redis/blob/7.2.17/COPYING
https://docs.github.com/en/actions/tutorials/use-containerized-services/create-redis-service-containers
```
