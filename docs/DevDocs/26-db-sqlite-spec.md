# 26-DB-SQLITE：SQLite 驱动首版研究规格

> 2026-12-21，基线 `717e17e6`，`codex/26-db-sqlite`。状态：**研究草案，待 B9-0 书面冻结**。
> 下文的版本组合、能力编号、签名、错误名、阈值和工期均为提案。没有生成锁、编译驱动、执行产品测试或取得发布授权。

## 1. 建议与前置

推荐把 **`rusqlite` + `libsqlite3-sys` bundled SQLite** 做成显式开启的静态 Runtime 组件。先跑通私有内存库的绑定、查询、取消和关闭，再接本地文件与有界池。**首版交付包括池**。公开导入 `std.db.sqlite`，规范身份 `stdlib.db.sqlite`；`std.db` 只共享参数、结果、错误和生命周期约定。没有 SQL CLI、ORM、通用多态驱动、远端库、动态扩展、流式游标或透明加密。

最小教程的验收目标：在独占临时目录新建库，建表、绑定一行、提交、再插入一行并回滚，关闭后只读重开，按主键读取第一行并捕获一次类型错误。另一个短例只给 `database` 跑私有内存库。同一示例应在 VM 和受控原生得到相同字节与退出码。下文从这两条路径反推接口和能力。

| 依据 | 对本批的约束 |
| --- | --- |
| [20N-G 与修订表](20n-standard-library-expansion-roadmap.md)、[20P §四、六](20p-day1-library-architecture.md)、[B9 交接](assets/20o-b8/entry-20261213-b8-final/b9-handoff.md) | 先冻结原生扩展的声明、构建、信任、隔离、权限、ABI、错误及阻塞取消，再批准产品接线。D-13～19 已定命名、静态可选、独立数据库位、全量有界结果、显式事务、首批有界池、SQLite 先行。B8 内部收口不等于 B9 已开工。 |
| [B6 冻结](20o-b6-0-freeze.md)、[B7 冻结](20o-b7-0-freeze.md)、[B8 冻结](20o-b8-0-freeze.md)与[HTTP 计划](20o-b8-http-plan.md) | 沿用不透明本地强句柄、借入输入与独立输出、请求和线程归属、失败原子性、双锁、实物载体验证与独立复审。参考既有机制，不改旧批阈值或错误优先级。 |
| [20D 能力](20d-capability-context.md)、[B3 文件边界](20o-b3-3-fs-implementation-plan.md)、[22C](22c-concurrency-runtime-abi-vm.md) | 先检查授权再碰宿主；现有 fs 仅普通宿主模式。取消、任务和关闭由 Runtime 统一管理。 |

## 2. 依赖决策

| 选项 | 构建、分发与许可 | 判断 |
| --- | --- | --- |
| `rusqlite` + `bundled` | 包装层及 `libsqlite3-sys` 为 MIT；SQLite 交付源码为 public domain。`cc` 编译随 crate 附带的 amalgamation，使用预生成绑定。多一份 C 编译时间和静态代码，版本、宏和补丁可复现。 | 首选。Rust 侧管理连接、绑定和回调，补丁责任随发行方。 |
| 直接 `libsqlite3-sys` + bundled | 同一 SQLite C 代码、许可证和工具链；省包装依赖，新增大量指针、回调、字符串和析构审计。 | 不为省几项 Rust 依赖重写驱动；安全 API 缺口才在组件内用同一份 `rusqlite::ffi`，逐项审阅。 |
| 系统 SQLite | 同一上游许可，另核发行包补丁与打包许可。动态链接可缩小产物，但需系统库、正确 ABI 和最低版本；静态系统库也需目标头、库和编译选项证明。Windows、Linux、macOS 探测结果可能不同。 | 不作为官方构建或失败回退。`pkg-config`、vcpkg 找到库不等于运行时满足契约。 |
| `sqlx` SQLite | SQLx 为 MIT OR Apache-2.0；SQLite 仍经原生绑定，可有相同 C 成本。异步接口背后有工作线程和通道，另有运行时适配、池及可选宏依赖。 | 对多后端有价值，但会重复 22 的调度、背压和取消管理；首版不引入异步栈或构建时连库。 |

**现在不宜无条件加入 core。** [工作区](../../core/rust/Cargo.toml) 为 resolver 3、edition 2024、`rust-version = 1.85`；维护回归用 Rust 1.96.0。检查 [core 锁](../../core/rust/Cargo.lock) 和 [benchmarks 锁](../../tests/benchmarks/Cargo.lock)：已有 `cc`、`pkg-config`、`vcpkg`，未锁 `rusqlite`、`libsqlite3-sys`、`sqlx`；本机检查的 Cargo registry/cache 也未见 SQLite crate。不可假设现有离线镜像可用。

1. **先做工作区外锁定探针。** 上游参考组 `rusqlite =0.44.0`、`libsqlite3-sys =0.41.0`、SQLite `3.55.0`；两个 crate 分别声明 Rust `1.89.0`、`1.88.0`，只作新版本对照，不能借 CI 版本跳过 1.85。保持现有下限时可从 `=0.40.0 / =0.38.0 / 3.53.1` 做兼容性对照；未声明最低版本不代表兼容。以冻结日仍获修补、通过 1.85 和 1.96 双编译及安全审阅的确切组合为准；无合格版本则阻断，另议显式提升最低版本，禁止为编译通过静默降级。
2. **最小特性。** 候选 `default-features = false`，只开 `bundled, hooks, limits, extra_check`；普通 BLOB 用值绑定，无需增量 `blob`。核对实际合并树（含 hooks 引入项）；不开 `bundled-full`、`load_extension`、`loadable_extension`、`sqlcipher`、`buildtime_bindgen`、trace 或自动缓存。Rust feature 关闭不保证 C 功能消失。审计 `build.rs` 与 `LIBSQLITE3_FLAGS`、`SQLITE_MAX_*`、`SQLITE3_*`、目标 CC/CFLAGS，拒绝未登记覆盖；验证线程安全、禁加载、可降限、无临时落盘配置。优先试编 `SQLITE_OMIT_LOAD_EXTENSION`、`SQLITE_TEMP_STORE=3`；逐目标验证链接、实际 compile options 和行为，不能只看宏名。
3. **批准后接入。** 产品 `db-sqlite` feature 默认关，贯穿 driver、VM、原生组件和构建清单。独立成员内部也将原生依赖设为可选，避免 `--workspace` 默认编 C；关闭 feature 不等于锁解析或 `cargo fetch` 不需要新包。工作区直依赖精确 `=x.y.z`，sys 经双锁和版本断言固定，`links=sqlite3` 只许一个提供者。登记 Cargo checksum、crate/`sqlite3.c`/头/绑定 SHA-256、`sqlite3_sourceid()`、特性、工具链、目标与双锁摘要。核对 MIT 声明、SQLite 公有领域声明、构建工具及传递许可，生成 SBOM，按 RustSec 和 SQLite 上游安全公告独立复审；升级须重走探针、双锁、三平台回放与签收。
4. **分发实测。** 受控预取或校验过的 vendor 镜像后断网，双 manifest 分别验 `--locked --offline`；缺包即失败。Windows x64 MSVC 用匹配 CRT 的 C 工具链，Linux x64 GNU 固定 glibc 基线，macOS arm64 固定 SDK 和最低系统版本。交叉构建显式给目标 CC、AR、sysroot 并在目标机复测，不混宿主库。按同工具链比较关/开/开但不可达、SQLite 与 HTTP 共存的干净构建耗时、缓存字节、静态库、裁剪后 O0/O3 可执行文件和峰值 RSS；查导入表与链接图，禁额外 sqlite 动态依赖、重复 Runtime 和重复 C 实例。占用增量待测，不能拿源码包大小作二进制预算。

## 3. 能力与文件边界

[intrinsics](../../core/rust/crates/xiao-intrinsics/src/lib.rs) 现在默认 `0x07f`，已知 `0x1ff`。D-16 建议下一空位 `database = 1 << 9`（`0x200`），已知变为 `0x3ff`，**默认仍为 `0x07f`**。这是 B9 统一提案，当前请求必须继续拒绝未知位。显式静态组件由构建和载体证明，建议不额外要求 `native_extension`（该位也不能代替 database）；此解释须随 20N-G 一起获批。无 socket、TLS、用户熵或读时钟 API。单调期限沿 B8 内部控制，不自动索取 `clock`。

| 入口 | 最低能力及顺序 | 调用点验证 |
| --- | --- | --- |
| `open_memory`、其连接/语句/事务操作及显式关闭 | `database` | 固定私有 `:memory:`，无文件路径入口。每次打开都是新库，最后物理关闭即销毁。 |
| `open_file`、文件池创建/借还/关闭、文件派生句柄操作（含 prepare、提交、取消和显式释放） | `database` 再 `filesystem`，合计 `0x201` | 只读也要两位。资源记录不可变来源和请求身份，不能凭已有句柄绕过复查。 |
| 纯参数构造、已脱离连接的结果和本地数值快照读取/销毁 | 无外部位 | 仍验类型、归属、存活和限额；不能懒加载、触盘或取新记录。 |

请求先拒绝越界掩码；受控原生和 `.xar` 在模块初始化前预检要求。直接 ABI/VM 依次验槽、外层类型、线程/实例、表中能力，缺位统一 `X06-RUNTIME-026`，两位都缺先报 database。其后查根取消、根期限、子任务取消，再查句柄状态、模式/超时、路径或 SQL、参数、额度，最后才允许创建任务、获取 cwd、解析路径、stat、探测锁、打开或调用 SQLite。显式 close 缺位不动资源；最后引用或请求终止的内部清理使用已绑定授权，只能释放、回滚和关闭，不能借机执行用户 SQL。

**路径与权限。** [fs 现状](../../core/rust/crates/xiao-runtime/src/filesystem.rs) 拒空、NUL，限 UTF-8 4,096 字节，其他交宿主。SQLite 首版采用更窄的本地子集：显式普通文件，路径和解析后的绝对路径分别限 4,096 字节；相对路径只在获权后按请求 cwd 固定一次。接受本地绝对路径，拒 `..` 分量、冒号开头、`file:` URI、DSN、UNC、设备名、盘符相对路径、备用数据流及非普通文件。驱动不创建父目录、不展开环境变量；拒绝可检测的链接、重解析点和远程卷，使用 `NOFOLLOW` 并核对文件身份。允许可信、本地、调用方独占管理的父目录；新文件按宿主私有权限策略（Unix 至多 `0600`，Windows 受限 ACL）安全创建，既有权限不放宽；不能保证时拒绝创建。

这仍是普通宿主权限。路径预检、规范化和 `NOFOLLOW` 无法证明父目录无竞态、挂载均本地或旁文件安全。受限根、敌对可写目录和网络文件系统不在首版承诺内。请求目录沙箱时返回 `DB_UNSUPPORTED`；若将来承诺强隔离，需要基于目录句柄的受审 VFS 或 OS 沙箱，覆盖主库、日志、锁、删除、重命名、临时文件和重开，不能用字符串前缀校验冒充。

| 模式 | 打开和恢复规则 |
| --- | --- |
| `ro` | `READONLY`，必须已存在，复核 `sqlite3_db_readonly(main)`，启用 `query_only` 并拒写授权。遇需写恢复、WAL 共享内存或创建旁文件的场景拒绝，不借 `immutable` 跳过锁。只读路径须在首次触库前就拦截 VFS 写/创建，不能事后检查。 |
| `rw` / `rwc` | `READWRITE` 必须已有；`rwc` 允许不存在时安全新建（非清空、非独占创建）。防止 `READWRITE` 静默退为只读，按实际模式复核。不用无效的 `OPEN_EXCLUSIVE` 保证新建。失败关闭半开连接；只清理可证明属于本次且无并发使用的新建空文件。 |
| 内存 / 临时 | 只经 `open_memory` 使用私有缓存，禁共享 URI、空文件名和内存池。临时文件库由调用方在私有测试目录显式 `rwc` 打开，关闭后调用方清理；无自动选择系统临时目录。 |

初始化先装防护，再读 schema；只支持普通回滚日志文件库，首版不切换已有 WAL。受控 VFS 应在访问前禁止 `-wal`、`-shm` 及额外库，只允许对应主文件和读写模式必要的同目录 `-journal`。不手删热日志、不降低同步保证。固定 `temp_store=MEMORY`、禁 mmap、禁 SQLite 附加工作线程；排序/临时索引不能回退磁盘。`temp_store` 管不了持久库的事务日志。内存模式须用 VFS 与 OS 观测证明无数据库、日志或临时文件访问；另审 VFS 内部时间/随机源、环境探测与系统设备访问。若不能证明符合 20D，阻断该模式并重提能力表，不默许额外权限。

**数据保护。** 明文文件和日志，无 SQLCipher、密码参数、密钥管理或静态加密；磁盘保护由宿主负责。拒收凭据和连接串。仅保留固定错误码、阶段、可公开的 SQLite 数字主/扩展码及脱敏原因链；路径、文件身份、表列名、SQL、绑定值、行、DSN、原始 SQLite/OS 文本不得进入 Debug、日志、诊断、追踪、归档元数据或证据。关闭语句缓存及 expanded SQL 输出，及时清除绑定和暂存；不声称可擦除应用副本、交换区或已持久化数据。源码中的字面量可能进入载体，教程只用合成数据。

## 4. API 与语义

沿 [regex](../../stdlib/regex.xiao)、[fs](../../stdlib/fs.xiao) 和 [http](../../stdlib/http.xiao) 的自由函数薄包装。以下为候选签名，参数均必填，所有延时用 `int` 毫秒。`C/S/T/P/R/A` 仅为表格简写，分别是 `SqliteConnection`、`SqliteStatement`、`SqliteTransaction`、`SqlitePool`、`DbRows`、`DbParams`，不是新的 Xiao 泛型语法。

| 位置 | 签名草案 | 约束 |
| --- | --- | --- |
| `std.db` | `params() -> A`、`push_null(A p) -> none`、`push_int(A p, int v)`、`push_float(A p, float v)`、`push_text(A p, str v)`、`push_blob(A p, [int] v)`、`params_close(A p)` | 所有 push 和 close 返回 `none`，追加失败不改变原对象。空参也用 `params()`。执行借读、快照、按序全绑定，参数可复用。 |
| `std.db.sqlite` | `open_memory(int timeout_ms) -> C`、`open_file(str path, str mode, int timeout_ms) -> C`、`close(C c) -> none` | 模式固定见 §3；打开未完成不交付半成品。 |
| 直接调用 | `execute(C c, str sql, A p, int timeout_ms) -> int`、`query(C c, str sql, A p, int timeout_ms) -> R` | 一次性 prepare、bind、step 到 DONE、finalize。前者返回本条直接影响行数，后者交付完整独立结果。 |
| 预编译 | `prepare(C c, str sql, int timeout_ms) -> S`、`stmt_execute(S s, A p, int timeout_ms) -> int`、`stmt_query(S s, A p, int timeout_ms) -> R`、`stmt_close(S s) -> none` | 每次从 1 连续绑定，复用的是已编译语句。成功失败均 reset 且 clear_bindings，保留首错；无法复位则 finalize 并失效。 |
| 快照 | `changes(C c) -> int`、`last_insert_rowid(C c) -> int` | 只读本租约的已发布快照，不用下一次 SQL 查询。 |
| 事务 | `begin(C c, str mode, int timeout_ms) -> T`、`commit(T tx, int timeout_ms) -> none`、`rollback(T tx, int timeout_ms) -> none`、`tx_close(T tx) -> none` | 连接同时一个事务，`deferred` 或 `immediate`，只读仅前者。`tx_close` 等价于未结束时回滚。 |
| 保存点 | `savepoint(T tx, int timeout_ms) -> int`、`rollback_to(T tx, int token, int timeout_ms) -> none`、`release(T tx, int token, int timeout_ms) -> none` | Runtime 分配正数令牌，绑定事务代际，内部生成固定安全名称。仅操作栈顶，回滚到该点仍保留它，release 弹栈，不提交外层。 |
| `std.db` 结果 | `row_count(R r) -> int`、`column_count(R r) -> int`、`column_name(R r, int col) -> str`、`kind(R r, int row, int col) -> str`、`is_null(R r, int row, int col) -> bool`、`rows_close(R r) -> none` | 下标从 0 起；空集保留列名、重名按位置，不生成字典或隐式选首列。 |
| `std.db` 取值 | `get_int(R r, int row, int col) -> int`、同形 `get_float -> float`、`get_text -> str`、`get_blob -> [int]` | 借行、返回独立拥有值。越界 `DB_INDEX`，NULL 或异类读取 `DB_TYPE`。 |
| 文件池 | `pool_open(str path, str mode, int size, int timeout_ms) -> P`、`acquire(P pool, int timeout_ms) -> C`、`pool_release(C c) -> none`、`pool_close(P pool, int timeout_ms) -> none` | 仅 `ro/rw`，须已存在；借出独占租约。`close` 对租约等同归还，独立连接不能 `pool_release`。 |

候选调用片段（非可执行证据，完整教程必须补异常清理）。数据库本身只需 `0x200`；下例含 `print`，完整程序至少要 `0x220`，文件例同理至少 `0x221`。验证纯 `database` 时由测试宿主检查返回值，不调用 `print`。

```xiao
import std.db as db
import std.db.sqlite as sq
c = sq.open_memory(2000)
p = db.params()
db.push_text(p, "Xiao")
r = sq.query(c, "SELECT ? AS name", p, 5000)
sq.close(c)
print(db.get_text(r, 0, 0))
db.rows_close(r)
db.params_close(p)
```

### 4.1 单条 SQL 与绑定

- 仅应用提供 SQL 模板，值走绑定。列名、排序方向等不能作为参数，需由应用从固定模板选择。SQL 非空、无 NUL，UTF-8 计字节。用 SQLite prepare 的实际尾指针或等价受审接口确认恰好一个非空语句，尾部只允空白和注释；在第一次 step 前完成，不能按分号切割或靠 `extra_check` 代替。绝不使用 `execute_batch` 执行用户输入。
- 允许普通表/索引建删、INSERT/UPDATE/DELETE 和只读 SELECT（含只读 CTE）。`query` 要求 readonly 且有列；`execute` 要求无结果列，DML `RETURNING` 两边均在 step 前拒绝。检查 authorizer 事件和语句属性，不以 SQL 前缀判断。自动 reprepare 同样受限；schema 失效不能安全重编时返回 `DB_SCHEMA`，不重放写入。
- 每次连接先设置并核验 `DEFENSIVE=on`、`TRUSTED_SCHEMA=off`、`foreign_keys=ON`、`ATTACHED=0`、禁扩展加载及共享缓存。用户 prepare 和 step 全程保留默认拒绝的 authorizer；禁止 ATTACH/DETACH、VACUUM（含 INTO）、用户 PRAGMA 及表值变体、事务控制 SQL、TEMP 对象、虚表、触发器和视图间接执行、扩展和外部函数。只放行审定内建纯函数及必要 schema 操作；禁止时钟、随机、环境和文件函数、池历史统计函数。结合 `SQLITE_PREPARE_NO_VTAB`、VFS 和禁用视图/触发器配置做交叉验证。驱动内部初始化/事务 SQL 固定且分开授权，不能被用户调用借用。
- 只支持匿名 `?`，用 SQLite 参数元数据拒绝命名和 `?NNN`，绑定数必须完全匹配；未提供不等于 NULL。先验所有元素、长度、总量，再绑定；按显式长度复制，保持空串、空 blob 和 NULL 有别。文本首版拒绝内嵌 NUL，结果非合法 UTF-8 或含 NUL 报 `DB_ENCODING`，不替换字符。`[int]` 每项 `0..255`，紧凑复制为 BLOB。禁止把借用的 Xiao 槽传给后台线程。
- `kind` 报每个值实际存储类 `null/int/float/text/blob`，不根据列声明推断。INTEGER 为有符号 i64、REAL 为有限 f64；非有限值、超范围、隐式 bool/decimal/JSON/时间转换均拒绝。SQLite 列亲和性可能改变写入后的存储类；精确金额可显式用最小单位整数或 TEXT。

### 4.2 事务、计数与对象

同一连接的 `execute/query/prepare` 在 `begin` 后自动归属当前显式事务，事务控制必须持有 `T`。活动语句不可重入；事务外预编译句柄在事务中暂停，事务内创建的语句在结束时失效。禁止嵌套 begin，未释放保存点时拒绝 commit，rollback 可清空整栈。成功 commit/rollback 消费事务状态，别名同步失效，重复控制为 `DB_STATE`，关闭幂等。普通错误后查 `sqlite3_get_autocommit()`：若已自动回滚则事务及保存点全部失效；仍活动时允许显式回滚，提交遇 BUSY 可由调用者重试提交。取消/超时后先检查并回滚仍活动的事务；状态未知或清理失败即淘汰。提交前禁止暗中重试业务语句。

为防 `OR FAIL` 等部分写入，每次用户写在驱动自有事务或内部保存点内运行，先预留交付资源、验证并完成语句，再过提交前检查点；失败尽可能撤销整条，内部保存点与用户令牌隔离。`changes` 和 `execute` 同步为最近成功写的 `sqlite3_changes64()`，不含级联、触发器及 REPLACE 的辅助删除；DDL 明确置 0，查询和失败不覆盖。`last_insert_rowid` 在同一工作线程采集，只反映最近成功写入 rowid 表的值，初始 0，`WITHOUT ROWID` 不更新，回滚不恢复历史值；不是提交证明。物理连接重新出租前重置底层 rowid 与两份快照，禁 SQL 函数读到旧租约计数。

资源强引用指向同一状态，不复制连接；子句柄记录父代际，不阻止显式关闭。`C/S/T/P/R/A` 都是本地句柄，禁止作为常量、容器元素/键、全局、闭包捕获、比较/哈希、动态装箱、XCON、跨请求或跨线程传输。显式关闭令所有别名不可用，重复同一 close 成功；最后引用释放与请求结束兜底。全量 `R` 脱离语句/事务/连接，连接关闭、回滚后仍可读的是查询时快照。`R` 关闭释放整块，先前取出的值不悬空。

## 5. 工程与 ABI 接线

1. **标准库。** 按需求以 `stdlib/sqlite.xiao` 为包装源码，内部调用 `sqlite_open_file` 等既定形状的 intrinsic。`canonical_module_identity` 只改前缀；当前 [module_loader](../../core/rust/crates/xiao-driver/src/module_loader.rs)、`frontend.rs` 与 [xar runner](../../core/rust/crates/xiao-xar/src/runner.rs) 按点拆分在项目索引查找，仅加平铺文件会得到错误身份。建议工具链共用官方索引将 `sqlite` 唯一映射为 `db.sqlite`，合成父命名空间并保留 `db` 公共函数表，禁止意外开放 `std.sqlite`。前端、签名、成员检查、执行白名单、依赖闭包、归档安装检查、发布清单同源。若模块/目录同名不合法，先冻结 `std.db` 聚合导出办法；另一方案是统一改为 `stdlib/db/sqlite.xiao`，不可并存两份源码。显式功能不随 `day1` 聚合自动开启。
2. **组件。** `xiao-runtime-db` 只定义共用值、结果、错误映射、预算和租约/取消协议，依赖 Runtime 的 `component_support`，不依赖具体驱动。`xiao-runtime-sqlite` 为 `rlib + staticlib`，包含文件策略、SQLite 适配和 VM/C 入口；按 [HTTP 组件](../../core/rust/crates/xiao-runtime-http/src/lib.rs) 让两后端调用同一内核。`xiao-runtime` 仅增通用承载、标签与调度支持，不反向依赖后端。避免两个静态库重复导出共享 DB 符号，归档拆分时公共部分只保留一份。
3. **语言与值。** 更新 syntax/types/lifetime/IR/TAC、`RuntimeValue`、`RuntimeTypeTag`、`XiaoValueTag`、保留/释放和槽校验。复用 [ComponentHandle](../../core/rust/crates/xiao-runtime/src/component_support.rs) 与带弱 owner 的 `ObjectPayload::on_drop`；请求表使用 `(runtime, request, owner, slot, generation, kind)` 防止槽复用。现有 HTTP 最后标签为 30；新编号由 B9 统一分配。`.xiaoc/.xar` 只记类型、调用和组件身份，无句柄、SQLite 指针或官方函数体。
4. **intrinsic 与 ABI。** [intrinsics.json](../../core/rust/crates/xiao-intrinsics/intrinsics.json) 的 HTTP 用 160～178，100 是 tombstone。统一追加未占用 ID，更新生成校验、类型和模块限制、效果、能力、`errors_in_order`、VM 分派、LLVM 静态/动态 lowering、声明、符号保留和 i18n。参照 [native_http](../../core/rust/crates/xiao-runtime-abi/src/native_http.rs)，例 `xiao_runtime_sqlite_query(c: *const XiaoValue, sql: *const XiaoValue, p: *const XiaoValue, timeout_ms: *const XiaoValue, out: *mut XiaoValue, capabilities: u64) -> i32`。输入借读，独立已初始化输出槽，成功才替换，失败原值不变；`none` 也写槽，状态码与错误上下文分离。禁止跨 FFI 展开 panic 或输出 Rust 布局。失败不发布值不等于物理写一定撤销。
5. **能力闭包。** `open_file/pool_open` 声明组合位，`open_memory` 只声明 database，后续共用操作声明 database 加受检来源，纯内存读取为零。文件句柄只能由可达文件构造器产生，保守合并间接调用，来源不明取两位。`archive_closure.rs::http_requirements` 当前按 HTTP 模块开门，须泛化为任一受控组件，复算字段 16 `required_capabilities` 并与真实调用比对。VM 和 ABI 另验资源原始位。CLI `commands/index.ts::requestedCapabilities`、driver 请求、掩码校验与 runner 缺位名表同升，建议显式 `--allow-database`；缺组件与缺授权分开拒绝。
6. **载体。** [ABI](../../core/rust/crates/xiao-runtime-abi/src/lib.rs) 1.25、[生成器](../../core/rust/crates/xiao-codegen-llvm/src/lib.rs) 33 拟随 B9 共升一次至 1.26/34，16 字节值槽、标准库接口 1、TAC ABI 1、容器 1.0、索引 1.1 在可兼容时保持。新增强制字段放不下先另冻格式。刷新 intrinsic、stdlib tree、运行库、优化、目标和 feature 指纹；核对 `data_dependencies.rs`、`artifact_components.rs`、`toolchain.rs`、COFF Complete 及 ELF/Mach-O 裁剪。缺库、错目标、旧 ABI、错误特性/摘要、越界位均须在用户代码前拒绝；不回退系统 SQLite。

## 6. 并发、期限与关闭

### 6.1 谁执行，谁等待

Xiao 接口同步，数据库调用不得在 VM 主线程执行。建议在 22 Runtime 中登记**有界、可见、可关闭**的阻塞工作槽，每个活跃物理连接独占一个槽，计入进程和请求线程配额。工作槽从打开到关闭串行拥有 `Connection`，内部循环的局部 `Statement` 表借用其外层连接，退出先销毁表再关库；不自引用、不延长为 `'static`、不把借用放入 `Send` 消息。事务状态由同一循环管理，使用固定内部事务语句，不跨消息持有 `&mut Connection`。队列中只放已校验、计费的拥有型数据和代际，返回紧凑数据或脱敏错误，由原线程创建 Xiao 值。

[scheduler.rs](../../core/rust/crates/xiao-runtime/src/scheduler.rs) 的 `wait_interruptible` 仍循环 `recv_timeout` 等任务结束。仅把查询放进线程后立即 join 不能满足要求。需增加 22 的可挂起宿主调用：提交后保存 VM 帧和请求令牌，注册完成/取消/时限唤醒并交还执行权，单次恢复时重验代际、控制和交付槽；不跨挂起保存 ABI 借用指针。同步原生 ABI 可在受控调用线程分段等候并过安全点，不占用唯一调度线程。不能在普通任务池占满所有槽后等待同池的清理任务。无第二套调度器、隐藏常驻线程、每查询起线程或 VM 重入；无法证明其他任务可前进则接线不验收。

**回调安装时机。** 在创建第一条语句前一次性安装 authorizer、busy 和 progress 回调。`rusqlite 0.44.0` 的这些注册接口需 `&mut Connection`，常驻语句会借用连接，故回调只持有受控状态槽，按操作更新代际、截止、取消标记和授权阶段。归还时清空旧租约状态，默认拒绝用户 SQL；移除或重装回调须先销毁全部借用语句。旧候选版本须另核回调签名和线程要求。

### 6.2 一次操作的时间线

1. 在入口记录单调起点；`deadline = min(根截止, 起点 + timeout_ms)`，包括排队、prepare、锁、step、复制和发布，不随每行或重试续期。等待、主机调用前后及交付前重查。根取消 `X09-DRIVER-001` 优先于根期限 `X09-DRIVER-002`，再子任务取消 `X06-RUNTIME-027`，再本地取消、操作截止、锁预算、阶段错误。不得把根控制改写成数据库错误。
2. 显式覆盖驱动默认 `busy_timeout`。锁等待总预算 250 ms，且不得超过剩余操作预算。建议 `busy_timeout(0)` 清掉默认处理器，再装**唯一**可取消 busy handler，按剩余预算每次最多等 5 ms，检查原子取消标记和单调截止；后续不再调用会覆盖它的 timeout/PRAGMA。只等 SQLite 允许重试的锁，不重放整条语句。锁预算耗尽或提前返回 BUSY/LOCKED 报 `DB_BUSY`，操作期限先到报 `DB_TIMEOUT`。busy 等待不覆盖 CPU 密集查询或文件 I/O。
3. 以 `(connection_generation, operation_id)` 关联当前取消令牌和 `InterruptHandle`。队列中取消原子撤单，绝不开始；运行中取消置标记、唤醒 busy 等待并通过受保护的 `sqlite3_interrupt` 中断。挂 `progress_handler` 每约 1,000 条 SQLite VM 指令检查取消与期限；回调不重入数据库、不调 Xiao。prepare 前后、每次 step、每行及复制累计 4,096 字节或 1,024 节点重查。首版以根控制/22 子任务令牌触发取消，不公开跨线程 `cancel(C)`；无来源的 `SQLITE_INTERRUPT` 才降为 `DB_INTERRUPTED`。
4. 中断和物理关闭互斥：先锁定活动代际并持有中断许可，回收时撤销登记、等在途中断返回、等语句离开 step，禁新请求，将回调状态切至独立清理期限后执行受限回滚。新一代不能接收旧中断。超时/取消不交付部分行或迟到成功。取消发生在物理提交前且已确认回滚才可断言未写；进入 COMMIT 后可能已经持久化。保留主控制错误并附安全 `outcome=committed/rolled_back/unknown`，独立提交结果不明报 `DB_OUTCOME_UNKNOWN`，丢弃不确定连接，由应用按业务键核实，不自动重试。
5. `close` 或请求结束：`open -> closing -> closed`。拒绝新工作，撤销排队项，中断运行项，销毁语句和绑定，回滚未结束事务，撤销子代际，物理关闭并归还额度。首次清理失败作主错，已有主错时列入 `suppressed`。同一状态的重复关闭共享完成信号；结束后幂等。内核 I/O 不能承诺硬抢占。drain 到期即逻辑失效，报 `DB_CLOSE_TIMEOUT`，由 Runtime 已登记的清理方持有隔离槽至物理完成，不 detach、不提前还配额或复用。隔离槽耗尽时拒绝新打开；未归零的用例不能作通过证据。

### 6.3 有界文件池

- 显式池，`size=1..4`，首次打开一条已验证连接，其余按需创建。按请求、池实例、规范路径与文件身份、模式、VFS/策略版本隔离。目标总额度按文件身份聚合，不能用硬链接或不同模式翻倍；并发开库先预约再按实际身份合并，文件被替换直接拒绝。无全局默认池、跨请求租约或后台保活。
- `P` 是线程本地门面；同一 owner 可借多条连接，跨线程各自创建池并受共同额度约束。仅在存在可独立完成的归还/打开时 FIFO 等待；同一调用方占满且只能由自己释放时立即 `DB_POOL_BUSY`，不得等待自身。跨线程共享门面留待 22 的显式共享契约。借出后连接、事务和语句绑定同一独占租约，取消或超时移除等待票；迟到分配立即回收。
- 归还先失效旧代际，清语句、回滚、复查 autocommit、清计数/回调并复核文件和初始化策略；不洁、损坏、I/O 失败或重置失败关闭淘汰。空闲 30 s 后在下一次操作惰性淘汰，仍受硬容量约束。`pool_close` 停止接纳，唤醒等待者 `DB_POOL_CLOSED`，关闭空闲，撤销租约并按 §6.2 取消、回滚、排空；持有人自行关池不得互等。池和独立连接共用上限，不能靠多建池绕开。

## 7. 候选限额与错误

上限含等号，超限整次失败，无截断。以下是给边界测试的初值，需按三平台实测冻结。除非另述，容量在分配或排队前按检查过的加乘法预约，溢出视作超限。

| 对象 | 上限或范围 | 执行位置 |
| --- | --- | --- |
| SQL / 绑定 | SQL 65,536 UTF-8 字节，256 参数，参数净荷合计 4 MiB | 构造和调用双验，`SQLITE_LIMIT_SQL_LENGTH/VARIABLE_NUMBER` 同降，防编号占位扩容。 |
| 单值 / SQLite 行 | TEXT 1 MiB，BLOB 1 MiB；SQLite 编码行或中间值 4 MiB | `SQLITE_LIMIT_LENGTH` 管整行也管单值，故另验输入/输出单值。`[int]` 按真实布局另计展开成本。 |
| 结果 | 每次 128 列、10,000 行、16 MiB 逻辑总量，先到即停 | 列名按 `4 + UTF-8长度`，每行 4 字节，每格 1 字节标签，加 NULL 0、数字 8、文本/二进制 `4 + 字节数`。探到第 10,001 行即丢整批；不得预先按宣称行数分配。 |
| 解析与存储 | 表达式深度 64、复合 SELECT 16、附加库 0、SQLite 辅助线程 0；内存主库 32 MiB | `sqlite3_limit` 设后读回，内存页数按实际页大小向下取整设 `max_page_count`，页/日志/排序额外计费；文件库磁盘空间由宿主管理。 |
| 资源 | 每连接 16 语句、1 在途、1 事务、8 个用户保存点；每请求各 16 个结果和参数、2 池、4 物理连接 | 每文件最多 4、进程 16 物理连接及工作槽，含预留、空闲和隔离；池等待队列每池 8、进程 32。控制/销毁走保留信号通道。 |
| 内存 | DB 自有分配每请求 128 MiB、进程 512 MiB，含尚未回收的资源 | 紧凑值、扩容并存、队列、句柄、转 Xiao 的输出槽和 C 侧缓存/临时分配分别记高水位。SQLite 页缓存建议值不构成硬限；受控分配器需在唯一 SQLite 实例初始化前安装并验证归属，不得更改外部宿主 SQLite 的全局策略。无法计费须重裁，不宣称总 RSS 封顶。 |
| 时间 | open/池创建/获取 `1..10,000 ms`，SQL 与事务 `1..30,000 ms`，busy 总 250 ms，关闭与清理最多 2,000 ms | 显式 `pool_close` 限 `1..2,000 ms`，其余 close 固定 2,000 ms；0 不表示无限。超范围 `DB_INVALID_INPUT`。 |

沿 B8 的符号错误族和 `error_code(Error)`，以下名称交 B9 统一。静态类型 `X04-TYPE-002`；动态槽/类型 `X06-RUNTIME-002`，异线程 `010`、异请求/过期或已销毁 `025`、缺位 `026`、分配失败 `011`（均 `X06-RUNTIME-` 前缀）。沿现有退出码：静态 1、根控制 2、未捕获 Runtime 3。禁止解析本地化错误文本。

| 条件或 SQLite 主码 | 公开身份和处理 |
| --- | --- |
| 路径/模式/超时非法、占位或参数不符、越界或格式错 | `DB_INVALID_INPUT`、`DB_BIND`、`DB_INDEX`、`DB_TYPE`、`DB_ENCODING`，修正输入；语义不支持 `DB_UNSUPPORTED`，未准入目标 `DB_UNSUPPORTED_PLATFORM`。 |
| `ERROR`、`SCHEMA`、`CONSTRAINT_*` | `DB_SQL`、`DB_SCHEMA`、`DB_CONSTRAINT`。普通 ERROR 不猜“表不存在”；扩展码仅作数字 cause。 |
| `CANTOPEN`、`PERM/AUTH`、`READONLY_*` | `DB_OPEN`、`DB_DENIED`、`DB_READ_ONLY`；authorizer 按已知拒绝理由细分，只读优先于一般策略拒绝，区别于能力缺位。 |
| `IOERR_*`、`FULL`、`CORRUPT/NOTADB` | `DB_IO`、`DB_FULL`、`DB_CORRUPT`；已证实命中内存页配额则 `DB_LIMIT`。不得改写、清空或自动重建。 |
| 超额、`TOOBIG`、`NOMEM` | 已知预算或限制 `DB_LIMIT`，实际分配失败 `X06-RUNTIME-011`；仅能观测为 `SQLITE_ERROR` 且未命中明确限制的 prepare 失败归 `DB_SQL`。 |
| `BUSY/LOCKED`、`INTERRUPT`、期限、准备或执行中断 | 按 §6.2 区分 `DB_BUSY`、控制原码、`DB_INTERRUPTED`、`DB_TIMEOUT`、`DB_CLOSE_TIMEOUT` 和 `DB_OUTCOME_UNKNOWN`；无部分交付。 |
| 重入/事务错序、池耗尽/关闭 | `DB_STATE`、`DB_POOL_BUSY`、`DB_POOL_CLOSED`；队列满为 `DB_LIMIT`，获取截止为 `DB_TIMEOUT`。 |
| `MISUSE`、回调异常、内部不变量破坏 | `DB_INTERNAL`，隔离连接并保留脱敏诊断；不把内部断言变成用户输入错。 |

## 8. 测试与证据

测试仅用私有内存库、每例独占的本机临时目录和同机连接。不依赖公网、数据库服务、系统 sqlite、CLI、用户目录或固定盘符。生产策略与测试注入分开构建；在假时钟/屏障下确定竞态次序，再用真实锁、真实文件和 OS 观测交叉验证。

| 组 | 用例与判据 |
| --- | --- |
| 能力与零副作用 | VM、直接 ABI 给 `0`、`0x001`、`0x07f`、`0x200`、`0x201`、含未知位掩码；叠加非法路径、过期时间、关库和异线程。断言缺位名称与优先级、输出哨兵不变、工作槽/路径探测/VFS 打开/锁/临时文件计数全零。关 feature 且权限齐全仍拒绝。 |
| 内存与文件 | 两个内存连接同名表互不可见，关后重开为空；大排序和回滚无落盘。`ro/rw` 缺文件不创建，`rwc` 新建/重开、Unicode、空/NUL/超长、URI、链接、拒绝写、ACL、只读退化、热日志、WAL、损坏库及失败清理。验证主库与目录变更清单，不凭返回值推断只读。 |
| SQL 与值 | 引号、分号和占位符出现在字符串或注释、尾部第二条、参数缺/多、匿名与命名混用、复用无旧绑定；五种值、i64 两端、有限/非有限、空串/空 BLOB/NULL、无效 UTF-8、字节 -1/256、重复列和空结果。拒绝的语句没有先执行的前缀，合成敏感标记不进错误、日志或归档元数据。 |
| 一致性 | 约束冲突、`OR FAIL`、DDL 后 `changes=0`、rowid 与回滚、无 rowid 表、另一连接写入、保存点顺序与失效、外键、失败提交后实际事务状态、未提交关闭重开。中断提交前/后分别比对独立连接持久状态与 outcome。 |
| 额度与故障 | §7 每个边界做 `N-1/N/N+1`，组合小行超总量、大单值、容量乘法溢出、C/Rust 分配失败、写满、短读、回滚/关闭失败。失败无部分结果，原始错误和 suppressed 顺序一致。 |
| 并发与池 | 同文件 A 持写锁，B 等待、提前释放、超时、取消；长计算时另一 VM 任务持续计数。排队/prepare/step/复制/提交/关闭断点分别取消；验证旧中断不误伤新租约、重复 close、不洁淘汰、等待 FIFO、队列满、跨请求/线程拒绝、关池时持租约及请求结束。 |
| 泄漏与性能 | 固定种子循环 1,000 次开关、语句复用、超限、取消和失败回收；按基线差核对 FD/Windows HANDLE、线程、VFS、未 finalize 语句、事务、槽、等待票和 C/Rust 字节归零，关闭后目录可移除。记录冷启、预编译/单次、批量事务、池竞争延迟 p50/p95/p99、峰值和体积；隔离未回收单列失败。 |
| 兼容与载体 | 源码 VM、C 槽探针、native O0/O3、删项目源 `.xiaoc`、真实 `.xar`，同代回放与跨代拒绝；篡改组件、能力、类型、符号、缓存和版本，验证启动前拒绝。单用内存库不含 fs，文件库含双位，与输出/HTTP 混用取并集；不使用时无 SQLite 符号。 |

**教程与登记。** 参照 [20P §三](20p-day1-library-architecture.md) 和 [regex 夹具](../../tests/fixtures/docs/regex/tutorial.xiao)，在实施批新增 `docs/UseDocs/library/sqlite.md` 和 `tests/fixtures/docs/sqlite/`。教程含状态与版本、导入、五分钟示例、所有权、逐 API 契约、错误恢复、预算与安全、完整可执行案例、兼容策略和排错链接。`memory.xiao`/`file.xiao`/`denied.xiao` 对应 `.stdout` 和固定退出码；示例使用固定排序、固定参数及合成数据，不输出临时路径和时间。例：§4 内存片段完整化后输出 `Xiao` 加 LF、退出 0；文件例输出提交的主键和 `DB_TYPE`，回滚行不可见。负例另测未捕获 Runtime 退出 3 和根取消退出 2。文档代码块与夹具同源，VM/native 都逐字节比较 stdout、退出码并断言 stderr 脱敏，不能只比子串。

[registry](../module-registry.json) 基线无数据库项。[schema](../../resources/schemas/module-registry.schema.json) 有 `planned/draft/verified/deprecated`。当前仅研究；实施时等真实 code/tests/usedocs 路径齐备后登记 `stdlib.db.sqlite`、`rust.xiao-runtime-sqlite` 为 `draft`，共用 `stdlib.db`、`rust.xiao-runtime-db` 由架构批负责；UseDocs 未交付状态沿 20P 为 `planned`。核对 schema 的 stage 模式与既有 `20O-B8` 写法差异，选符合校验器的阶段名，勿照抄冲突值。D-20/21 满足后按条目同步模块说明、UseDocs、DevDocs 索引、registry 和兼容身份至 `verified`；单个平台、探针成功或 CI 绿但缺独立审阅均不升级。

**本地 CI 建议。** 以下仅是未来新增 feature、crate 和测试名后的命令模板，在仓库根运行；离线依赖由受控镜像预置。先验双锁和特性树，再按具体改动选择小测试。

```powershell
cargo metadata --locked --offline --manifest-path core/rust/Cargo.toml --format-version 1
cargo metadata --locked --offline --manifest-path tests/benchmarks/Cargo.toml --format-version 1
cargo tree --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --features db-sqlite -e features
cargo test --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-runtime-sqlite --features db-sqlite --lib -- tests::memory_roundtrip --exact
cargo test --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-driver --features db-sqlite --test db_sqlite_tutorial -- sqlite_vm_golden --exact
```

复用 [B8 native](../../tools/gates/b8-native.py) 的 `--exact` 且恰好 `1 passed`，分别跑 VM、原生与载体，不接受零匹配；按 [B8 静态库拆分](../../tools/gates/b8-runtime-archives.py) 检查实际产物。PR 快检跑锁、能力、内存、真实文件锁和教程。候选收口在 [维护回归](../../.github/workflows/maintenance-regression.yml) 三目标并行跑完整矩阵，再执行 [workspace gates](../../.github/workflows/workspace-gates.yml)（含文档、UseDocs、布局和覆盖率检查，缺项单补）。依赖预取与断网运行分阶段。证据包记录 commit/tree、双锁和工具/产物摘要、SQLite sourceid/宏、平台、命令、预期与实测、run/job/attempt、失败和重试、独立审阅与签收；未执行标 `unavailable`，不沿用 B8 的通过结论。

## 9. 实施拆分与待决项

按新增工作估算人日，含单项测试、不含等待审批、外部 CI 排队和新建强沙箱。共用批只计一次；若已有同等交付，后端只需对接验收。

| 任务 | 前置 | 交付与退出条件 | 人日 |
| --- | --- | --- | ---: |
| P0-A 契约与教程样本 | B9 开工裁定 | 冻结静态原生边界、能力、错误、句柄、限额、示例及归档要求；与四驱动统一编号 | 3～4 |
| P0-B 依赖与宿主探针 | 可与 A 并行 | 工作区外双工具链、许可、离线闭包、VFS/内存计费可行性、目标静态链接及体积基线，书面准入 | 4～6 |
| P1 共用语言与载体 | P0 签收 | DB 公共值与组件、索引映射、ABI、VM/LLVM、CLI、归档和拒绝矩阵，关闭 feature 回归 | 6～9 |
| P2 执行与取消 | P0 签收，与 P1 并行 | 22 挂起恢复、工作槽、代际中断、预算和 drain；用阻塞替身证明 VM 前进与无迟到交付 | 5～8 |
| P3 内存纵向实现 | P1、P2，内核可提前独立测 | 五类值、单语句策略、预编译、全量结果、事务/保存点、错误，内存 Golden 双后端通过 | 5～7 |
| P4 文件与只读 | P0-B，可与 P3 并行 | 路径/VFS、首次打开、旁文件与只读、真实锁冲突、取消、回滚重开和 OS 证据 | 5～8 |
| P5 文件池 | P2～P4 | 身份和额度、租约清洁、获取/关闭竞争、泄漏及压力验证 | 3～5 |
| P6 收口 | P1～P5 | 三平台、载体、性能、独立安全复审、十项教程、证据与 registry 同步 | 4～6 |

合计 **35～53 人日**；若 P0、P1、P2 已由公共批完整交付，SQLite 专项 P3～P6 约 **17～26 人日**。P1 统一维护 ABI、生成器、锁和共享表，P2 维护调度，P3/P4 各自实现值与文件适配；先合入公共契约，避免并行分支争抢编号。

**建议优先裁定四件事：**

1. 是否批准静态组件的原生契约、database 候选位与默认拒绝，及 `stdlib/sqlite.xiao` 的唯一模块映射。未定前不公开接口。
2. 是否坚持 Rust 1.85 兼容，候选依赖及 SQLite 补丁、许可证、体积预算由谁签收；无同时合格组合时暂停准入。
3. 是否接受可信本地目录、无 WAL/扩展/加密的首版范围。若要求任意不可信库、强沙箱或不可中断 I/O 的硬截止，须另估隔离 VFS 或进程边界。内存零落盘、只读零写、C 分配计费任一无法证明均须收窄对应承诺后重审。
4. 22 是否批准挂起宿主调用、受管工作槽和池的线程本地门面；确认取消越过提交点的结果表达、隔离资源最终归零及上述限额。首批池本身已由 D-18 确认。

## 10. 上游核对依据

- 依赖版本与许可：docs.rs 的 `rusqlite 0.44.0` 与 `0.40.0` 发布清单和 README 的构建说明，`libsqlite3-sys 0.41.0` 的 `Cargo.toml`，SQLite 官方《SQLite Copyright》，SQLx 官方 README 的 License 与 `sqlx 0.9.1` 的 `SqliteConnection` 文档。冻结时以下载包和锁内校验和复核，不依赖滚动别名。
- 文件与语句：SQLite 官方《Temporary Files Used By SQLite》《In-Memory Databases》《Limits In SQLite》《Defense Against The Dark Arts》，以及 C 接口 `sqlite3_open_v2`、`sqlite3_db_readonly`、`sqlite3_set_authorizer`、`sqlite3_prepare_v3`、`sqlite3_limit`。
- 运行语义：SQLite C 接口 `sqlite3_busy_handler`、`sqlite3_progress_handler`、`sqlite3_interrupt`、`sqlite3_get_autocommit`、`sqlite3_changes64`、`sqlite3_last_insert_rowid`。本文给出的限制和错误映射是 Xiao 提案，区别于上游默认行为。
