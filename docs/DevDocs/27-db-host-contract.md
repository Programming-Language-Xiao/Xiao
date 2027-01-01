# 27-DB-HOST 公共池与限额冻结契约

D-NEXT-3 于 2026-12-31 获批。本页冻结 B9 公共池与限额，依据编排目录的 `.xiao-orchestrator/plans/27-db-pool-limit-recommendation.md`、26-DB 架构和四份驱动规格。D-18 要求首批显式有界池，D-19 的接线顺序为 SQLite → PostgreSQL → Redis → MySQL。Runtime ABI 1.26、既有错误身份、intrinsic 编号、registry 条目和默认关闭的驱动开关沿用 26-DB 合流版。[架构](26-database-drivers-plan.md) · [SQLite](26-db-sqlite-spec.md) · [PostgreSQL](26-db-pgsql-spec.md) · [Redis](26-db-redis-spec.md) · [MySQL](26-db-mysql-spec.md) · [26-DB 合流](26-db-integration.md)

## 1. 命名池与租约

- 每个受控请求可按唯一名显式注册池，名称为 1–64 UTF-8 字节，禁 NUL。创建者句柄绑定请求和线程。同请求其他任务调用 `pool_attach` 获得当前线程代理。代理绑定已附着的池实例，关闭代理只解绑。旧代理不能借用同名的新池。`pool_open` 只验授权与配置并占池名和名额。文件解析、创建和拨号均在借用时发生。
- 池键含所有者、池实例/代次、驱动和目标策略。SQLite 键含文件身份、`ro/rw/create` 模式及 VFS 策略代次。网络键含规范主机、端口、固定 peer、库、用户、凭据代次与 TLS 策略代次。密码和密码摘要均不入键。轮换凭据或 TLS 策略时淘汰旧会话，新借用须复核授权与实际目标。
- 一个物理连接同一时刻只归一个租约。池可在受控线程之间移交已重置、支持 `Send` 的会话，连接、语句、事务和代理句柄始终限所属线程。归还要先失效旧租约和依附的句柄，再清语句、回滚、复查 autocommit 和复位会话。无法证明会话干净、协议失步、I/O/复位失败、目标变化或到期均逐出。建立中、空闲、归还和隔离占用物理连接额度，直到资源实际销毁。
- 有需要才进入每池 FIFO。新借用不能越过已排队的票，取消或超时连同票额原子出队。调用线程自持整个池且需要自己归还时立即报 `DB_POOL_BUSY`。等待到期报 `DB_POOL_TIMEOUT`。等待者上限和物理连接额度各自检查，物理额度不足可直接返回限额错误。
- 状态按 `open → draining → closed` 迁移。drain 拒绝新借用，唤醒等待者并清退空闲连接。创建者先回收本地租约，再在统一截止内等待其他持有人。到期撤销租约，通知在途驱动协作中断，迟到完成继续占隔离账本。全部资源实际清退后才进入 `closed`。合法创建者重复关闭幂等，根取消触发立即撤销并跳过等待。
- 空闲期是复用上限，在下一次借用、归还或关池时惰性回收。无后台清理线程、异步执行器、锁内 I/O、自动重试或自动重定向。池锁只保护队列、状态和预约。建连、复核、会话复位和物理销毁由当前调用线程在解锁后执行。

## 2. 数量与归账

| 资源 | 公共上限 |
| --- | --- |
| 池、代理 | 每请求 4 池、32 代理，每进程 16 池。池容量 1–4，默认 2 |
| 空闲、等待 | 每池空闲 2、FIFO 等待 8，每进程空闲 8、等待 32 |
| 物理连接 | 每请求 8、每驱动进程 16、全 DB 进程合计 32 |
| 目标 | 每规范 host:port 或文件身份 8，SQLite 每文件 4，网络每规范主机跨端口 4 |
| 每连接资源 | 在途操作 1，命名语句 16，事务 1，SQLite 用户保存点 8 |
| 参数、结果 | 每请求参数句柄 16、结果句柄 8，每进程结果句柄 32 |
| PostgreSQL 专项 | 进程在途业务 8、socket 64（含解析与唤醒）、每请求结果句柄 4 |
| DNS | 进程并发 4 |

建连、租用、空闲、复位/清退、隔离和控制连接分别记账，共用物理硬上限。模式、池名和凭据代次不能扩大目标名额。预约失败保留旧账，字节加法、容量乘法先查溢出。复制或扩容期间同时计入尚存的旧、新缓冲，资源释放后才退还相应额度。

## 3. 截止、阶段与生命周期

| 项目 | 默认或固定值 | 允许范围或阶段上限 |
| --- | ---: | --- |
| connect/建连阶段 | 3,000 ms | 1–10,000 ms，池中建连同时继承 acquire 截止 |
| acquire 总预算（含等待） | 1,000 ms | 1–10,000 ms，MySQL 另收紧为 5,000 ms。PG 草稿 15,000 ms 总帽与公共 10,000 ms 取小 |
| SQL、命令、事务操作 | 5,000 ms | 1–30,000 ms |
| ping | 2,000 ms | 至多 2,000 ms |
| close、归还、drain | 500 ms | 1–2,000 ms |
| 连续无进展 | 2,000 ms | Redis 1,000 ms，SQLite busy 总预算 250 ms |
| DNS / TCP 合计 / TLS 握手 | 2,000 / 3,000 / 5,000 ms | 各取剩余调用期限内的更小值 |
| 启动与认证 | 5,000 ms | MySQL 总建连至多 5,000 ms，Redis AUTH+SELECT+PING 至多 3,000 ms |
| 显式事务寿命 | 30 s | 活动事务用本身截止缩短操作 |
| 空闲 / 物理寿命 / 业务调用次数 | SQLite 30 s。PG 5 s / 60 s / 32 次。Redis 5 s / 30 s / 128 条。MySQL 10 s / 90 s | 到期禁止复用 |
| 自动重试与重定向次数 | 0 | 所有驱动 |

用单调时间取根、操作、活动事务、drain、阶段、无进展和 B7 会话剩余期限中的最早截止。阶段切换或零碎 I/O 不续总期限。等待唤醒、后端调用前后及发布前查控制。复制/编解码循环每累计 4,096 B 或 1,024 项检查取消与截止。

B7 会话全程至多 120,000 ms，每方向线上累计 16 MiB，其中握手各 256 KiB，单片 16,384 B。PostgreSQL、Redis、MySQL 的生产网络入口不得降级明文。Redis 现有显式回环测试入口仍受原授权与禁止外联约束。

## 4. 输入、结果和受控内存

| 项目 | 公共硬上限 |
| --- | --- |
| SQL | UTF-8 65,536 字节，禁 NUL、注释、多语句和未许可 AST，外部值只走绑定 |
| 绑定和出站 | 256 项，单项 256 KiB，编码值合计 1 MiB，单次出站协议请求 2 MiB |
| 结果 | 10,000 行、128 列、100,000 单元格，单格 256 KiB，含所有行、列元数据与单元格合计 4 MiB |
| DB 受控内存 | 每请求 32 MiB、全 DB 进程 128 MiB |

结果整批达到终态并终检后才可发布，超限丢弃暂存。结果句柄持有脱离连接的 DB 快照并继续计费。由结果读取交出的独立 Xiao 字符串或数组进入 Xiao 内存预算，DB 账本在交付后释放相应转换临时预约。SQLite 的 C 堆、页缓存、语句状态和 journal sidecar 单列并进入请求私有字节账本。当前 C 堆值来自 SQLite 进程级状态观测，并发连接间无法做到精确归因，账本按观测增长保守计费。推荐稿给出的原生预算初值为每请求 128 MiB、进程 512 MiB，其他平台和独立 VFS 故障注入仍待实测校准。

驱动上限取公共值和该驱动限制中更严的一项。

| 驱动 | 保留的更严项及草稿差异 |
| --- | --- |
| SQLite | 主内存库同时受 32 MiB 和既有 4,096 页限制，表达式深度至多 64（当前 32），复合 SELECT 至多 16，附加库与辅助线程均为 0。读回 `sqlite3_limit`，使用 authorizer 和 prepare 尾段校验。草稿结果 16 MiB 与 DB 内存 128/512 MiB 收至公共 4 MiB、32/128 MiB。既有结果 1,024 行、64 列和每连接 8 个语句继续适用。 |
| PostgreSQL | 每请求 4 个结果，单帧含标签 1 MiB，操作入站合计 4 MiB，单结果 2 MiB，私有内存 16/128 MiB，单连接命名语句至多 16。草稿请求连接 4 和 PG 进程池 8 可作为更严限值。 |
| Redis | 命令名 16 B，args 3，key/field 1,024 B，value 64 KiB，整请求 72 KiB，总响应 256 KiB，单 bulk 64 KiB，数组深度 1、元素 1,024，结果 4 MiB，私有内存 16/128 MiB。草稿的 30,000 ms acquire 服从公共 1–10,000 ms 范围。旧稿自等待的 `DB_POOL_TIMEOUT` 改用 `DB_POOL_BUSY`。 |
| MySQL | 帧 payload 2 MiB，认证包 16 KiB、握手包 8，结果包和紧凑解码数据各 4 MiB。现有直连实现的 1,024 行和 64 列保留。草稿的私有内存 64/256 MiB 高于公共入口，实际同时受 32/128 MiB 公共账本约束。超过公共值需另批实测批准。 |

## 5. 能力与错误

请求授权不可变。每次注册、附着、借出、调用和显式归还/关闭都检查请求授权与调用掩码的交集。SQLite 文件按 `database → filesystem`（`0x201`），私有内存和脱离连接的本地结果按 `database`（`0x200`），网络按 `database → network → clock → crypto`（`0x30a`）。既有 SQLite `connect` 的载体预检仍带双位，`open_memory` 为专用内存入口。调用缺权在取凭据、触盘、DNS 或取连接之前返回首个缺失的能力。内部回收沿创建授权清理已拥有的资源。

先保留静态类型与动态槽、线程、请求归属检查的顺序，随后依次为能力、根取消、根截止、任务取消、上下文和状态、输入、局部截止、限额/分配、后端失败。根控制使用 `X09-DRIVER-001/002`，任务取消使用 `X06-RUNTIME-027`。沿用 `X06-RUNTIME-026` 缺权、`X06-RUNTIME-025` 过期资源和 `X06-RUNTIME-011` 分配失败。驱动已有 `DB_LIMIT_EXCEEDED` 等稳定身份继续适用于其入口。

| 身份 | 判据 |
| --- | --- |
| `DB_POOL_BUSY` | 调用方自持满池，等待会阻塞自己归还 |
| `DB_POOL_TIMEOUT` | FIFO 等待达到 acquire 截止 |
| `DB_POOL_CLOSED` | 池正在 drain 或已关闭，或租约已被该池撤销 |
| `DB_CLOSE_TIMEOUT` | 清退截止到期，或创建者还有本线程租约而无法同步等待 |
| `DB_TIMEOUT` / `DB_BUSY` | 普通局部期限到期 / SQLite 锁等待用完且操作仍在总期限内 |
| `DB_LIMIT` | 共享计数、容量、工作量或结果超限 |
| `DB_OUTCOME_UNKNOWN` | 写或 COMMIT 已进入可能产生副作用的阶段，终态确认缺失 |

终态未知必须逐出会话，自动重放次数为零。若同次调用由根或任务控制终结，保留其身份并在可承载的诊断通道附脱敏的未知结果原因。应用可按业务键核验终态。清理错误挂在主错误之后。错误消息只含稳定身份与允许公开的阶段，杜绝密码、SQL、绑定、路径、行数据和服务端原文。

## 6. 本批 SQLite 接线

- `xiao-runtime-db` 提供 `DbRequest`、`Pool`、`PoolProxy`、`Lease`、共享额度与检查点，覆盖 FIFO 桶、截止、状态迁移和逐出。供迁移使用的 `ResultLimits` 是公共硬上限。已有 `Rows`、`Bindings`、`Value`、`Budget` 和错误入口保持兼容。
- Rust 宿主可以通过 `SqliteContext::for_request` 共享本次请求的账本，再调用 `pool_open`、`pool_attach`、`acquire`、`acquire_proxy`、`pool_close`。借出值使用已有 `SqliteConn`，可直接走事务、语句和结果调用。`close` 移除租约代次后清理回池。无名直连和池内连接共用连接计数、每文件上限、参数/结果句柄与私有字节账本。
- 文件池按 `ro/rw/create` 打开，`rwc` 归一到 create。首次借用 pin 文件身份，Windows 同时复核 SQLite 所持文件句柄，Unix 在 `NOFOLLOW` 打开前后复核受信路径的设备号与 inode。不同模式共用文件上限，拒绝硬链接避免不同 journal 路径。受信目录约束沿用既有 SQLite 切片。
- 对私有 `:memory:` 池采用单槽，复借同一个物理主库。空闲清退、逐出或关池会使该内存库随连接销毁。多个内存池各自独立。
- busy 与 progress 回调协作检查取消和截止。事务业务操作受 30 秒截止约束，归还时回滚并复核 autocommit。已发布结果可在租约关闭后读取。SQLite COMMIT 的 I/O、损坏或中断等无法确认错误走结果未知分类。
- 本批池入口在 Rust 宿主层。现有 SQLite VM/C 直连入口已经共享同一受控执行的 DbRequest 连接额度，Xiao 宿主面接入 pool_open、pool_attach、acquire、acquire_proxy、pool_borrow、pool_borrow_proxy、pool_return 和 pool_close，SQLite 用户保存点沿用现有 179–209 语句通路，根控制错误保留未知结果附因，C 堆、页缓存、语句状态和 journal sidecar 进入请求私有账本。强中断 VFS 仍待独立验证。

## 7. 网络驱动接线清单

1. **PostgreSQL** 已有单独的进程连接 `Quota<4>`、5 s 空闲、60 s 物理寿命、单结果 2 MiB、请求 4 个结果和 `ReadyForQuery` 终态检查。把独立许可迁入同一个 `DbRequest`，接 profile 代次与 peer 复核、FIFO、`DISCARD ALL`、drain、PG socket / DNS / 在途账本，并保留更严的连接、结果和帧上限。在扩展查询发包及 COMMIT 确认路径复核写结果未知与隔离。
2. **Redis** 当前为回环明文 DB0，采用请求/进程独立计数及 RESP2 预分配检查。接入宿主 TLS profile、ACL/AUTH 与 B7/wire 限额，将连接/结果改用公共进程账本，保留更严 RESP 形状与批量大小。接 1 s 等待默认、会话复位、5 s 空闲、30 s / 128 条寿命、取消与断线后丢弃未知写，继续禁止 MOVED/ASK 自动跟随。
3. **MySQL** 已有 TLS profile、进程连接 `Quota<8>`、每上下文一条连接和一条语句、两个结果、90 s 连接和 30 s 事务截止。把这些更严约束迁入同一账本并覆盖包头、认证和解码临时内存，接 5 s acquire 帽、10 s 空闲和经验证的会话复位。扩大终态确认的覆盖面，处理 COM_STMT_EXECUTE/COMMIT 在发送后失去应答的隔离，保留既有错误身份。

## 8. 门禁与本机验证

`tools/gates/run.sh` 增加公共层和 SQLite 池单测入口。现有 `bun run check` 继续运行 `all`、`check:clippy`、`check:lock`。保留双锁核查和 DevDocs 主索引唯一性。

各驱动接线验收以限制的 N−1、N 和成立 N+1 为边界，另查并发混压、取消/关池竞争和资源归零。网络真实服务、Linux/macOS 与跨平台原生堆预算需要各自取证。

Windows x64 MSVC 使用 Rust 1.96.0、LLVM 23.1.7 与 Bun 1.4.5。Cargo 测试使用 `--offline --locked -j 4`、`RUST_TEST_THREADS=4`。`bun run check` 通过仓库 Cargo 代理注入 `--locked`，离线和并发数由 `CARGO_NET_OFFLINE=true`、`CARGO_BUILD_JOBS=4` 设置。验证临时目录位于 worktree 的 `target/`。

| 验证 | 实测结果 |
| --- | --- |
| 公共层、SQLite `--all-features` | 公共层 20 项、SQLite 18 项通过。包括容量和内存边界、FIFO 取消、拒绝自等待、超时隔离、惰性淘汰、文件锁与回滚、文件目标和模式、路径替换、非法列名编码以及锁等待中的 drain。 |
| 四驱动 `--all-features` 联合库测试 | SQLite 18、PostgreSQL 20、Redis 13、MySQL 10 项通过。 |
| `xiao-driver --no-default-features` DB 集成 | SQLite 禁用 1 项、MySQL 禁用/私有入口 2 项通过。PostgreSQL 和 Redis 特性关时相应文件未注册用例。 |
| `xiao-driver` 四驱动联合 feature 集成（含 `--include-ignored`） | SQLite 6、PostgreSQL 4、Redis 6、MySQL 7 项通过，包含原生 O0/O3 归档链路。 |
| `xiao-driver --features db-sqlite --test db_sqlite_tutorial -- --include-ignored` | 6 项通过。核心和 SQLite 静态库的 COFF 归档验证为 Complete。 |
| 工程门禁 | `bun run check` 的 `all`、严格 Clippy 和双锁检查通过。四驱动联合 feature 严格 Clippy、workspace fmt、`git diff --check` 与 `bash -n tools/gates/run.sh` 通过。 |

本批尚无 Linux/macOS 实测、真实网络服务互操作或独立 VFS/SQLite C 堆故障注入证据。
