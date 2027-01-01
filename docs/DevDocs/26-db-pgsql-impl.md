# 26-DB-PGSQL-IMPL：PostgreSQL 首版垂直切片

状态：**draft**。这是隔离 worktree `codex/26-db-pgsql-impl` 的实现记录，不能视为已发布或已跨平台验收。

## 已实现

- 新增 `xiao-runtime-db` 共享层和 `xiao-runtime-postgres` 同步 PostgreSQL 3.0 内核。连接、关闭、ping、BEGIN/COMMIT/ROLLBACK、prepare/tx_prepare、位置参数、query/exec、结果游标和关闭句柄已接入 VM、ABI、intrinsics、TAC 与 LLVM 动态 lowering。
- 支持 Parse、Bind、Describe、Flush、Execute 和 Sync。`$1..$N` 连续绑定支持 `NULL`、bool、int2/int4/int8、float4/float8、text/varchar 和 bytea。驱动先核对 portal 元数据再发送 Execute，并对行数、受影响行数和入站帧设限，超限不发布部分结果。
- 连接路径严格先查 `database -> network -> clock -> crypto`，数据库能力为 bit 9 `0x200`，默认能力掩码不包含它；缺能力使用 `X06-RUNTIME-026`。密码、参数、行数据和服务端诊断不进入 Runtime 错误文本。
- 配置只能由宿主通过线程作用域 profile provider 注入。数值 peer 固定，TLS 主机名用于 B7 SAN/SNI；生产路径不读环境变量、不做 DNS、不明文回退。测试只使用受控 loopback、固定 B7 测试根和临时密码。
- `.xiaoc`/`.xar` 记录并校验 PostgreSQL 依赖指纹；缺少 `db-postgres` 运行组件的归档被拒绝。LLVM 只把可达 PostgreSQL 组件纳入 native 依赖集合。

## 依赖与安全决策

本批没有引入 `postgres-protocol`，因为离线锁缓存中没有该包；实现仅覆盖本规格需要的 wire 子集，不自研密码算法。SCRAM 使用锁定的 `ring = 0.17.14`，编码使用 `base64 = 0.23.1`，敏感缓冲使用 `zeroize = 1.9.2`，非阻塞 TCP 使用 `socket2 = 0.6.5`。TLS 复用 B7 `component_support::tls`，不引入 Tokio、自动重试或未审核 TLS 库。

Cargo.lock 中的来源摘要为：socket2 `c3d1e2c7f27f8d4cb10542a02c49005dbd6e93095799d6f3be745fae9f8fedd4`，base64 `ac07cdecf99051d9a5238b80f35af32cdeba5b336e55d957b318b50137e18da5`，ring `a4689e6c2294d81e88dc6261c768b63bc4fcdb852be6d1352498b114f61383b7`，zeroize `85ccff8a4805aba1eaa4cd4afcd49f7557dd2cf5fd79ffc37f8959466effc5aa`。socket2/base64/zeroize 采用其 crates.io MIT OR Apache-2.0 许可声明；ring 采用 Apache-2.0 AND ISC 许可声明。正式发布仍需完成许可证清单和安全复审。

## 限额与错误

当前实现固定 SQL 64 KiB、参数 256 项、单字段 256 KiB、绑定总量 1 MiB、出站总量 2 MiB、单帧 1 MiB、单次入站 4 MiB、64 列、1024 行和单结果 2 MiB。每请求最多 1 个连接、4 个结果，进程最多 4 个连接、32 个结果。

建连最多 10 秒，普通业务 30 秒，关闭 2 秒。TCP 建连后连接寿命最多 60 秒，事务最多 30 秒，连接空闲最多 5 秒且最多执行 32 次业务调用。同步等待使用 2 ms 轮询，并在分片 I/O 和行、参数循环中检查期限与中断。首字节等待使用操作及当前阶段的剩余期限，之后的读无进展上限为 1 秒。

只从唯一的五位 SQLSTATE `C` 字段映射稳定 `DB_*` 身份，按类别映射认证、约束、SQL、事务、资源、连接和未知服务错误。ErrorResponse 的 message/detail/hint、SQL、地址、凭据和行值全部丢弃。已收到确定的服务端拒绝时，同步失败附在原错误的 suppressed 链上。发出写入或提交后，连接或 TLS 故障使结果无法确认时返回 `DB_OUTCOME_UNKNOWN` 并废弃连接。局部超时保留 `DB_TIMEOUT` 并附结果未知诊断，宿主中断保留原身份。这些错误均无法证明提交是否已生效。

## 明确裁剪

连接池、DNS、多主机、通知、COPY、流式结果、decimal 原生绑定、CancelRequest、B8 注册唤醒和主线程/显式任务强制上下文留待后续。SCRAM 接收可打印 ASCII 密码，SASLprep 和 SCRAM-SHA-256-PLUS 留待后续。当前只有 Rust 宿主的 profile 注入接口，CLI 授权开关和 profile 装载待公共层整合。

SQL 校验只检查受限词法，调用方应使用审定模板并分配最小权限的数据库角色。当前按对象上限和数量许可限制分配。规格中的每请求 16 MiB、进程 128 MiB 私有内存统一预约，以及为宿主中断附加提交结果未知诊断，仍待实现。归档生成会计算可达能力，读取侧对照索引与载荷声明检查，任意外部载体的完整传递闭包复算待公共层整合。

本分支使用候选 Runtime ABI 1.26、生成器 34、intrinsic 220–251、ABI 类型标签 35–38 和 TAC 类型标签 36–39。其他驱动合流时需统一编号、版本、双锁和配套静态归档。registry 与教程维持 `draft`。

## 证据

2026-12-30 在 `x86_64-pc-windows-msvc` 上重跑，Rust 1.96.0，Bun 1.4.5。Cargo 测试使用 `--offline --locked -j 2`，测试进程按 `--test-threads=1` 执行。

- `cargo check --offline --locked -j 2 -p xiao-driver` 在默认配置和 `--features db-postgres` 下均通过。
- `cargo test --offline --locked -j 2 -p xiao-runtime-postgres -p xiao-runtime-db -p xiao-runtime-abi -p xiao-intrinsics --lib -- --test-threads=1` 共 36 项通过，0 项失败，1 项跨平台 C ABI 布局测试忽略。
- `cargo test --offline --locked -j 2 -p xiao-driver --features pg-evidence --test 26_db_postgres -- --test-threads=1` 共 4 项通过。覆盖双导入 VM 回环、能力和私有调用拒绝、TAC/LLVM O0 与 O3，以及移除源码后的 `.xiaoc` 和 `.xar` 回环回放、能力预检和依赖指纹拒绝。教程源码及 stdout 与测试夹具一致。
- 数值、版本和 B7/B8 载体回归共 24 项通过，0 项失败，5 项原生测试忽略。默认 feature 的 `20o_b3_env`、`20o_b7_vm`、`b0_c_driver` 共 24 项通过，0 项失败，8 项原生测试忽略。
- `cargo metadata --offline --locked --manifest-path tests/benchmarks/Cargo.toml --features db-postgres --format-version 1` 成功解析 benchmark 锁文件和两个新 crate。
- `bun run check:layout`、`bun run check:docs`、`bun run check:usedocs` 均退出 0。`cargo fmt --all -- --check` 和 `git diff --check` 通过。

`not_run` 为本节实现方记录的范围，包括真实 PostgreSQL 服务、Linux/macOS、PostgreSQL 配套静态归档制作及最终原生链接和启动、完整 workspace 测试、Clippy、benchmark 编译及性能。

## 2026-12-30 独立复审

- 高。无受控原生入口时，调用方传完整掩码曾触发 profile provider。PostgreSQL ABI 现在求宿主实际授予与调用方掩码的交集，在取 profile、时钟和 socket 前拒绝。用例覆盖无入口、宿主缩权和足额授权三条路径。
- 高。原实现收到 portal 描述前已发出 Execute。回环对端返回与语句描述冲突的元数据，复审前收到 Execute，修复后驱动弃连且对端收不到 Execute。Bind 被服务端拒绝时按 Sync 同步并保留 SQLSTATE。
- 中。已返回 `23505` 后断连曾覆盖 `DB_UNIQUE`。现在保留主错误，以脱敏的连接错误作为 suppressed。复审还校验错误后的事务状态，未交付的命名语句会随连接清退。
- 中。操作首个响应曾被固定一秒的无进展计时截断。回环对端延迟 1.25 秒、操作预算 3 秒的用例现已通过。复审同时为临时绑定、文本与二进制结果的驱动缓冲启用擦除。

Windows MSVC 本地复核采用 `--offline --locked -j 4`，测试进程使用 `--test-threads=1`。新增反例覆盖畸形和截断帧、1024 与 1025 行、SSLRequest 多余明文字节、不支持的认证方式、错误服务端 SCRAM 签名、敏感参数绑定，以及断连、超时与错误脱敏。

- 默认和 `db-postgres` 配置的驱动 `cargo check` 均通过。PG/共享 DB/ABI/intrinsics 单测共 45 项通过，默认忽略的跨目标 C ABI 布局测试单独运行通过。
- 默认配置的环境、B7 VM、C driver 回归合计 24 项通过、8 项原生用例忽略。PG 集成在 `db-postgres` 下 3 项通过，在 `pg-evidence` 下 4 项通过。版本、B7/B8 载体定向回归合计 6 项通过、2 项原生用例忽略。
- benchmark 锁在默认和 `db-postgres` 配置下均离线解析通过。`check:layout`、`check:docs`、`check:usedocs`、`cargo fmt --all -- --check` 与 `git diff --check` 均通过。逐项核对了基线的 178 项 intrinsic 声明与 92 项 registry 条目，新增的 4 个 registry 条目均为 draft。

同一次 Windows 调试静态库构建中，复审比对共享归档成员内容并制作临时增量归档，核对 PostgreSQL C 符号 32 个。PG 单独及 HTTP + PG 在 O0/O3 共四次 COFF 实链并启动，均进入缺 profile 的 `DB_CONFIG` 路径并退出 3。已授权的直调 ABI 和 VM 使用的是隔离 TLS/SCRAM 回环替身。

Docker daemon 在复审环境不可用，真实 PostgreSQL 16/18、Linux/macOS、带 profile 的独立原生进程、生产静态归档门禁和性能仍待验证。整核的 `ureq` 仍合并 rustls 的 `logging` 和 `tls12` 特性。PG 路径继续使用 B7 的 TLS 1.3 配置，B7 SEC-001 的日志与特性差分仍待复审。合流前统一 ABI、生成器、共享 `xiao-runtime-db`、双锁与静态归档，并签收公共限额和剩余证据。

## 2027-01-01 27-DB-PG-REAL 接线记录

本批沿用 Runtime ABI 1.26、生成器 35 和 intrinsic 220–251，PostgreSQL registry 条目保持 draft。VM 的 SQLite、PostgreSQL 及其子 VM 使用同一执行的 `DbRequest`。受控原生入口从共享组件注册表取得同一请求身份。Rust 宿主可用 `PgContext::with_request` 让直连、命名池和不同线程的附着实例共同归账。每请求物理连接上限 8，PG 进程上限 16，PG 进程在途业务上限 8、socket 上限 64、每请求结果上限 4。帧缓冲、绑定与出站副本、结果、协议和 TLS 转接缓冲计入账本，B7 内部保留自己的 TLS 限额。每个 `PgContext` 同时持有一个连接和一个命名语句。

Rust 宿主通过 `with_versioned_profiles` 注入不复用的凭据和 TLS 策略代次。`pool_open` 和 `pool_attach` 先查授权及宿主控制。`acquire` 和 `acquire_proxy` 重新解析对应 profile，并复核规范主机、端口、库、用户和实际 peer，发现代次或目标变化后撤销旧池。借出的连接使用现有 PG 操作。`release` 先消费租约和依附句柄，再回滚活动事务、清除语句、发送 `DISCARD ALL` 并验证 `ReadyForQuery(I)` 和 TLS 边界。失败会逐出，跨线程 drain 整体到期会撤销在途租约，物理账本保留到驱动实际销毁 socket。已发布的结果独立持有账本。

### Windows 独立复审

Windows x64 MSVC，Rust 1.96.0、LLVM 23.1.7、Bun 1.4.5。Cargo 测试使用 `--offline --locked -j 4` 与 `RUST_TEST_THREADS=4`。公共层 21 项、PG 28 项通过。复审反例覆盖宿主缩权、跨驱动第九条连接、跨线程复借、满池自等待、FIFO 取消及超时、凭据代次轮换、复位失败、drain 超时隔离、入站帧分配前拒绝、以及在 Execute 或 COMMIT 后丢失确认且无重放。

- 基线 `bun run db:services verify -- cargo test … --test real_service` 的 PostgreSQL 18.7、MySQL 8.4.13、Redis 8.4.10 探针通过，驱动用例报告 1 ignored。此处的 PostgreSQL 探针是 TCP 回环和登录证据。
- 在同一固定 PostgreSQL 18.7 镜像上使用临时 Compose 覆盖，启用 TLS 1.3、隔离 CA、DNS SAN 和 `hostssl … scram-sha-256`。服务端确认 `pg_stat_ssl` 为 `t | TLSv1.3`，明文登录被拒绝。随后 `cargo test --offline --locked -j 4 -p xiao-runtime-postgres --all-features --test real_service -- --ignored` 通过 1 项，覆盖默认信任拒绝隔离 CA、错口令、ping、位置绑定、读回 42、事务回滚、`42703` 映射、池归还及复借。夹具已清理容器、卷、网络和临时私钥。
- [真实服务用例](../../core/rust/crates/xiao-runtime-postgres/tests/real_service.rs) 使用与扩展夹具一致的 `XIAO_DB_POSTGRES_DSN`、`XIAO_DB_POSTGRES_CA_FILE` 和 `XIAO_DB_POSTGRES_TLS_SERVER_NAME`。显式运行用例缺配置时失败。专用根注入仅编入 `pg-evidence`，限定为指定数值回环地址和 SAN，不改生产根集合。可在扩展 `db-services` 的 `verify --` 前增加按作业生成的证书和 `hostssl` 覆盖，再把 CA 文件与 DNS SAN 注入子命令。

- 四驱动库联合测试通过，SQLite 18、PostgreSQL 28、Redis 13、MySQL 10。用 `b8-runtime-archives.py --offline --component all` 构建 Windows 配套发布静态归档后，四驱动集成带 `--include-ignored` 通过 23 项，SQLite 6、PostgreSQL 4、Redis 6、MySQL 7。首次集成因缺失 `XIAO_RUNTIME_LIBRARY` 在 MySQL 原生用例失败，补齐归档后通过。
- 驱动默认关闭回归通过 33 项、10 项 ignored。PostgreSQL 和 Redis 测试文件在关闭特性时各注册 0 项，SQLite 和 MySQL 共 3 项通过。版本、B7/B8、环境与 C ABI 定向回归共 30 项通过。
- `bun run check` 的 A0 all、workspace 严格 Clippy 和双锁检查通过，四驱动 feature 的定向严格 Clippy、`check:docs`、`check:usedocs`、`check:layout`、workspace fmt 与 diff-check 通过。

待验证范围包括 PostgreSQL 16、Linux/macOS 的 Xiao 客户端、真实 TLS 的独立原生进程和公网根链、三平台性能及 B7 SEC-001 特性与日志差分。PG 目前使用宿主固定数值 peer，DNS、服务端 CancelRequest、Xiao 池 intrinsic 和根中断携带结果未知附因仍属后续切片。
