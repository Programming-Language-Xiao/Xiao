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

Xiao 层连接池 intrinsic、DNS、多主机、通知、COPY、流式结果、decimal 原生绑定、CancelRequest、B8 注册唤醒和主线程/显式任务强制上下文留待后续；Rust 宿主层已有显式有界池与租约（见 2027-01-01 与 2027-01-02 两节）。SCRAM 接收可打印 ASCII 密码，SASLprep 和 SCRAM-SHA-256-PLUS 留待后续。当前只有 Rust 宿主的 profile 注入接口，CLI 授权开关和 profile 装载待公共层整合。

SQL 校验只检查受限词法，调用方应使用审定模板并分配最小权限的数据库角色。当前按对象上限和数量许可限制分配，规格中的 PostgreSQL 每请求 16 MiB、进程 128 MiB 私有内存由公共账本执行。宿主中断携带提交结果未知诊断已由 2027-01-02 节补齐。归档生成会计算可达能力，读取侧对照索引与载荷声明检查，任意外部载体的完整传递闭包复算待公共层整合。

当前分支使用已冻结的 Runtime ABI 1.26、生成器 35、intrinsic 220–251、ABI 类型标签 35–38 和 TAC 类型标签 36–39。四驱动已合流，编号、版本、双锁和配套静态归档保持一致。registry 与教程维持 `draft`。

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

待验证范围包括 PostgreSQL 16、Linux/macOS 的 Xiao 客户端、真实 TLS 的独立原生进程和公网根链、三平台性能及 B7 SEC-001 特性与日志差分。PG 目前使用宿主固定数值 peer，DNS、服务端 CancelRequest 和 Xiao 池 intrinsic 仍属后续切片（根中断携带结果未知附因已于 2027-01-02 节补齐）。

## 2027-01-02 27-DB-PG-READY 验收

PostgreSQL 的 registry 条目继续保持 draft。本节记录 Windows x64 MSVC 上实际完成的首版验收。真实服务指 PostgreSQL 18.7，通过隔离 CA、DNS SAN、TLS 1.3 与 SCRAM-SHA-256 夹具访问。容器在隔离网络中运行，宿主只使用测试夹具绑定的回环入口。Linux CI 已配置 XIAO_DB_POSTGRES_TLS=1 和同一类隔离 TLS 测试，但本机验收结果不代表本批提交已经在 Linux CI 执行。

### 写入结果与根中断诊断

逐一检查 ABI、PG context 与 VM 的中断诊断变更时发现，COMMIT 确认丢失将 DB_OUTCOME_UNKNOWN 放在主错误 cause，超时会将其放在 suppressed。初始提取代码只查 suppressed，因此根取消与提交确认丢失同时发生时诊断会丢失。

PG context 现在从主错误、直接 cause 或 suppressed 中识别 DB_OUTCOME_UNKNOWN，随后把诊断交给既有 interruption 通道。VM 保留根取消或截止的原始身份，通过既有清理报告承载诊断。受控 ABI 继续使用原生中断报告。新增集成测试等待 TLS 回环服务确认收到 COMMIT，再触发运行取消，并断言 X09-DRIVER-001 保持为主身份、报告包含 DB_OUTCOME_UNKNOWN 且对端未收到重放。局部 PG commit 协议回归和实际 Xiao VM 端到端回归分别记录在下表。

独立复审发现原集成测试的对端静默检查使用零长度读取；Rustls 对空缓冲区恒返回 `Ok(0)`，无法发现重放。该测试的 3 秒屏障等待也与调试构建下约 3 秒的前端与标准库编译相争，偶发在 COMMIT 到达前超时。复审改为单字节读取并断言未收到负载，等待放宽到 30 秒，受控对端等待放宽到 15 秒；另补根截止（X09-DRIVER-002）、非写入中断不误报结果未知诊断，以及报告仅含一个 DB_OUTCOME_UNKNOWN 的断言。根截止验证先完成前端编译，将 COMMIT 单次操作上限设为 30 秒，再由 4 秒根截止首先中断已发出的 COMMIT，使 X09-DRIVER-002 先于 DB_TIMEOUT 发生。取消项重复单跑 5 次均通过。

### 首版证据矩阵

| 范围 | 复现入口 | 本轮结论 |
| --- | --- | --- |
| PG18.7 TLS 1.3、隔离 CA 与 DNS SAN 验证、错误名称、SCRAM、错误密码、绑定、事务提交/回滚、SQLSTATE 与池复位复用 | XIAO_DB_POSTGRES_TLS=1 bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-postgres --all-features --test real_service -- --ignored --test-threads=1 | 退出 0。1 项通过，覆盖 42703/42P01 映射、真实 COMMIT 与 rollback、回滚后 DISCARD ALL 复位复用。夹具宿主探针报告 PG18.7、TLSv1.3、MySQL 8.4.13、Redis 8.4.10 和三个固定端口服务健康 |
| PG 写入或 COMMIT 后确认丢失，写入不重放；非写入中断不误报 | 本行 PG all-features library 命令中的 unknown_commit_is_never_replayed、unknown_implicit_commit_evicts_without_replay 与 interrupted_non_write_has_no_outcome_diagnostic | PG 31 项、公共层 21 项通过，覆盖事务与自动提交的未知结果、连接逐出及非写入中断 |
| COMMIT 后根取消或根截止携带 DB_OUTCOME_UNKNOWN | cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --features pg-evidence --test 26_db_postgres -- --test-threads=1 | 6 项通过、1 项 ignored。取消与根截止用例分别退出 0；取消项重复单跑 5 次均通过。屏障确认服务器先收到 COMMIT，报告保留 X09-DRIVER-001/002 主身份并仅附一个 DB_OUTCOME_UNKNOWN，对端未收到重放 |
| Wire 坏帧及恶意长度、截断、错误认证签名、明文拒绝、SQL 约束和参数 Bind、脱敏、取消、期限 | cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-postgres --all-features --lib -- --test-threads=1 | PostgreSQL 31 项、公共 DB 21 项通过。也分别以 PostgreSQL no-default-features 跑 31 项通过 |
| Driver feature 边界、VM/TAC/LLVM 与联合驱动 | PG evidence 整合命令见上一行。默认 feature 命令为 cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --features db-postgres --test 26_db_postgres -- --test-threads=1。四驱动联合命令将 features 换为 db-sqlite,db-redis,db-postgres,db-mysql | PG evidence 为 6 passed、1 ignored。默认 feature 与四驱动联合命令均 3 passed、1 ignored 且退出 0。 |
| 默认关闭路径 | cargo check --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --no-default-features；cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-postgres --no-default-features --lib -- --test-threads=1 | driver check 退出 0。PG no-default-features 31 项通过 |
| Windows x64 MSVC 静态归档与原生无 profile | archive 命令为 python -B -X utf8 tools/gates/b8-runtime-archives.py --target x86_64-pc-windows-msvc --target-dir target/pg-ready/cargo --output-dir target/pg-ready/archives-ready --offline --component all。向测试注入生成的 Runtime 和 PG archive，运行 cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --features db-postgres --test 26_db_postgres native_no_profile -- --ignored --exact --test-threads=1 | 复审按最终源码重建归档退出 0。PG ABI 32 个、重复数 0、core_postgres_symbols 0、完整组合验证。O0/O3 原生测试退出 0，均为 DB_CONFIG 且 stderr 为空 |
| SEC-001 整核和独立 TLS 特性图、既有日志计数探针 | cargo tree --manifest-path core/rust/Cargo.toml --offline --locked --target x86_64-pc-windows-msvc -p xiao-driver -e features,no-dev -i rustls；及将 -p xiao-driver 改为 -p xiao-runtime 的同命令。并核读 docs/DevDocs/assets/20o-b7/entry-20261204-b7-sec/logs/probe-kernel-merged.stdout.log | 复审按同一参数复跑，两项 tree 均退出 0。整核图仍含 ureq 的 logging 与 tls12；独立 Runtime 显示 ring 与 std。既有探针 CountingLogger 与日志记录一致：失败路径到达证书 trace 后计数并丢弃格式化参数 |
| DB 真实服务工作流 | 只读复核 .github/workflows/db-services.yml 的 Linux run step 和 tools/gates/db-services/README.md | workflow 已使用 XIAO_DB_POSTGRES_TLS=1 并通过固定夹具运行 PostgreSQL real_service。当前本机不触发远端 workflow |
| 完整仓库检查 | bun run check | 退出 0。A0 all、workspace 全目标严格 Clippy、产品 workspace 与 benchmarks 双锁检查通过 |
| 文档、UseDocs、项目布局、格式与差异 | bun run check:docs、bun run check:usedocs、bun run check:layout、cargo fmt --all --manifest-path core/rust/Cargo.toml -- --check、git diff --check | bun run check 的 A0 all 和本节终稿后的单独复查全部退出 0 |

中断测试用服务器收到 COMMIT 的受控屏障确定发生顺序，再取消或令根截止到期于同一个 VM 运行。它验证客户端在没有收到 ReadyForQuery 最终确认时保留未知结果判断且不会再发 COMMIT。测试不能推断服务端事务的真实终态，应用须按业务唯一键执行核对。

### B7 SEC-001 复审边界

B7 正式的 SEC-001 接受只覆盖当时签收的 B7 与整核产品默认入口，截止日是 2026-12-31 和下一依赖刷新批次两者较早时。本轮核对到的依赖事实是整核 ureq 合并 rustls 的 logging 和 tls12 特性，PG Runtime 独立闭包则仅启用 ring 和 std 并将 TLS 协商限制为 TLS 1.3。日期之后的本地复测不延长书面接受范围，也不授予其他负责人的签收。

本批在 Windows x64 MSVC 用上方精确 cargo tree 参数分别检查整核和独立 Runtime，以同一 Cargo.lock 和固定目标核对活跃 TLS 图。整核图继续显示 xiao-package → ureq 3.4.2 → rustls logging 和 tls12，独立图仅含 rustls ring 和 std。复读已保存的 B7 trace 原始探针日志，既有计数型 logger 在验证失败时观察到 rustls 客户端证书链 trace 到达且没有保留格式化参数。旧正常 CLI 日志与 trace 日志属于其原始 B7 构建和条件，不能伪称为本次 PostgreSQL 运行。此次更改没有修改 rustls 依赖、B7 Runtime TLS 路径或 logger 初始化。本机没有重建独立 B7 trace 探针。

B7 对 SEC-001 的正式书面接受期限为 2026-12-31 或下一依赖刷新批次，以较早者为准。2027-01-02 的本地特性图及既有日志复核不能延长接受期限或代替责任人签收。PostgreSQL 的本批 ready 结论明确保留该安全审批范围，不代表 SEC-001 重新签收。

### Verified 就绪判定

本轮在 Windows x64 MSVC 完成 PG18.7 隔离 CA/TLS 服务互操作，公共 DB 和 PG all-features 测试，PG 端到端中断与不重放回归，pg-evidence driver 集成，默认关闭与四驱动联调，生产形态静态归档和 O0/O3 无 profile 原生进程，SEC-001 特性图和既有日志复核，以及 bun run check。真实服务用例覆盖 TLS 1.3/SCRAM、错误名称与密码、绑定、事务提交/回滚、SQLSTATE（42703/42P01）映射及池复位复用；取消、超时、明文拒绝、坏帧与 drain/限额边界目前由同协议 TLS 回环夹具覆盖，尚未在真实 PostgreSQL 18.7 上执行。以上本机范围内的证据可提交中枢审核 verified-ready；是否接受上述真实服务覆盖边界与 B7 SEC-001 签收由中枢裁定。本工作树仍保留用户要求的 draft 状态，不改 day1.tsv 或已冻结条目。

本结论只适用于上表的 Windows x64 MSVC、固定 PostgreSQL 18.7 TLS 1.3/SCRAM 隔离夹具和此次本地锁文件。原生负例确认缺少宿主 profile 时返回 DB_CONFIG。TLS 正向服务互操作已通过同一 Xiao PostgreSQL Runtime 的受控 Rust 宿主入口，当前没有运行受控原生 C ABI profile 下的 PostgreSQL TLS 成功案例。仍待其他平台的驱动运行、PostgreSQL 16、公开根链、跨平台和多主机长时间高并发压力及性能实测。PG 安全边界继续只使用固定数值 peer，DNS 解析与服务端 CancelRequest 不在首版范围内。

B7 SEC-001 过期的签收需要负责人复核当前适用范围。本轮的本地安全复审没有自行延长其截止或变更其裁定。中枢应把该签收单独收口后，再调整正式 registry 状态。
