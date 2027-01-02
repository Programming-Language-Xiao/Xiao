# 26-DB-MYSQL-IMPL MySQL 首版垂直切片

截至 2026-12-30，本批基于 `717e17e6` 提交前工作树交付，状态为 `draft`。实现采用同批架构计划和 MySQL 规格中的 Classic Protocol 子集。现有验证使用固定 TLS 回环替身与 Windows 本机工具链。[用法](../UseDocs/library/db-mysql.md) · [标准库签名](../../stdlib/db/mysql.xiao) · [B7 TLS 约束](20o-b7-0-freeze.md) · [B8 运行边界](20o-b8-0-freeze.md)

## 接线与授权

- `xiao-runtime-db` 保存能力交集、期限、脱敏错误与值。可选 `xiao-runtime-mysql` 维护 MySQL 会话、语句、事务和结果。VM 与拥有独立输出槽的 C ABI 入口共享内核，LLVM 仅在可达调用需要时选择 MySQL 静态归档。驱动器默认关闭 `db-mysql`，前端与 VM 使用同一过滤后的标准库索引。
- `database` 使用 bit 9（`0x200`），默认掩码仍是 `0x7f`。本地绑定、读取和结果释放只需 database。网络调用按 database → network → clock → crypto 校验 `0x30a`，内置组件不叠加 native_extension。缺位返回 `X06-RUNTIME-026`，先于拨号、TLS 与取密。C 调用掩码与受控入口授权取交集。CLI 分别提供 `--allow-database` 和 `--allow-crypto`，归档记录需求。回放仍须取得本次授权。
- 嵌入宿主在调用线程用 `with_profile` 为单次请求绑定非秘密别名、DNS 名、一个获准的 IP/端口、库名、账号、拨号器和一次性取密回调。驱动复核真实 TCP peer，在同一个 socket 上完成 SSLRequest 与 B7 TLS 1.3，成功验证证书链和名称后才取密。生产使用 B7 固定信任根。连接未配置报 `DB_CONFIG`。CLI 与独立原生映像暂未接入凭据提供者。
- 合流版统一为 Runtime ABI 1.26 和 LLVM 生成器 34。TAC ABI 与标准库接口版本均为 1。MySQL 使用 intrinsic 320–353，ABI 值槽标签与 TAC 类型标签均为 48–51。载体跟踪可达调用、MySQL 依赖指纹与标准库身份，原生工具链指纹包含组件静态库摘要。

## 协议与资源

服务端预处理 `SELECT/INSERT/UPDATE/DELETE` 受限语法，支持 `?` 绑定、二进制结果和显式事务。固定初始化字符集 UTF-8（utf8mb4）、会话时区 UTC、严格模式和 autocommit，核对服务端状态。支持 `caching_sha2_password` 快速与完整 TLS 认证，SHA-1 旧认证只在 `legacy-auth` 构建与宿主显式选择同时满足时启用。拒绝插件切换、LOCAL INFILE、多语句、多结果和未知类型。断链时销毁会话，写或提交丢失确认可返回 `DB_OUTCOME_UNKNOWN`，无自动重连或重放。

| 维度 | 本批上限 |
| --- | --- |
| SQL 与参数 | SQL 64 KiB，256 个参数，单值 256 KiB，值合计 1 MiB |
| 传输 | MySQL 帧 2 MiB，认证阶段帧 16 KiB、最多 8 包；另受 B7 TLS 限额 |
| 结果 | 64 列、1024 行、至多 100,000 个单元格，单字段 256 KiB；接收包累计和解码计费分别上限 4 MiB |
| 资源 | 每上下文同时 1 连接、1 语句、1 事务、2 结果，本驱动进程最多 8 条连接 |
| 时间 | 连接最多 5 秒，宿主拨号分配最多 2 秒，ping 与显式关闭最多 2 秒，语句和事务操作最多 30 秒。连接和事务寿命分别为 90 与 30 秒，在下一次网络操作时检查 |

已物化结果支持 NULL、有限浮点、整数、UTF-8 文本、字节和 0/1 布尔读取。无符号整数和写结果只有落在有符号 64 位范围时能公开为 Xiao `int`。按 MYERR 与 SQLSTATE 的组合映射约束、认证、权限、语法、锁等待等错误。服务端自由文本、端点、凭据、SQL、参数与行数据不进入驱动诊断。受控密码、绑定与包缓冲清零，调用方持有的值和依赖内部副本另有生命周期。

## 锁定来源

协议与两个 crate 采用仓库的 MIT 许可。未新增外部生产包，两个 Cargo 锁文件只追加工作区 crate 和依赖边。既有 crates.io 源、精确版本与包校验和沿用 [核心锁](../../core/rust/Cargo.lock) 与 [基准锁](../../tests/benchmarks/Cargo.lock)。许可证字段取自这些版本的发布清单。

| 上游包 | 固定版本 | 许可证 | 用途 |
| --- | --- | --- | --- |
| ring | 0.17.14 | Apache-2.0 AND ISC | B7 provider 与认证摘要 |
| zeroize | 1.9.2 | Apache-2.0 OR MIT | 内核持有的敏感值清零 |
| rustls | 0.23.48 | Apache-2.0 OR ISC OR MIT | B7 TLS；MySQL 仅测试可直接依赖 |
| webpki-roots | 1.0.12 | CDLA-Permissive-2.0 | B7 固定根集 |

## 复现与交接

`cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 2 -p xiao-runtime-mysql --all-features -- --test-threads=1` 覆盖固定认证向量、证书拒绝、协议、事务、超时、取消、绑定和直接 C ABI。使用 `-p xiao-driver --features mysql-evidence --test 26_db_mysql` 可运行两种导入、删源回放以及 LLVM lowering。为测试设置 `XIAO_LLVM_AS` 可验 LLVM IR。

Windows 本机原生验证用 `tools/gates/b8-runtime-archives.py --component mysql` 制作同一发布配置的核心与组件归档。脚本读取 `XIAO_LLVM_AR`、`XIAO_LLVM_NM`，核对 34 个 MySQL 入口的归属与重复符号。为 `native_no_profile` 设置 `XIAO_RUNTIME_LIBRARY`、`XIAO_MYSQL_LIBRARY` 后显式运行忽略用例。O0/O3 都检查链接、正常退出和固定 `DB_CONFIG` 输出。

### 实现方本机结果

环境为 Windows x64 MSVC、Rust 1.96.0、LLVM 23.1.7、Bun 1.4.5。Cargo 使用锁文件、离线模式和最多两个构建作业。

| 检查 | 结果 |
| --- | --- |
| MySQL Runtime 与公共 DB | MySQL 9 passed，DB 2 passed。包括 TLS 认证、零取密证书负例、字节与行上限、事务错误、取消、直接 C ABI 和宿主回调异常后的清退 |
| Intrinsics、Runtime ABI、HTTP、LLVM、Artifacts、XAR | 合计 140 passed、1 ignored。忽略项是既有三目标 C 表布局用例 |
| 不带 MySQL 的驱动回归 | MySQL 禁用与私有入口 2 passed，归档接线 11 passed，B7 VM 10 passed，B8 VM 与归档 2 passed。B8 原生教程 1 ignored |
| MySQL 驱动集成 | 6 passed。含双导入 TLS 回环、删源 `.xiaoc`/`.xar` 回放与缺权拒绝、`llvm-as` 校验和 Windows 原生 O0/O3 缺配置路径 |
| Windows 发布配置归档 | 34 个 MySQL C 导出，核心库内 0 个 MySQL 导出，0 个重复 ABI 符号。拆分后的 MySQL 归档为 1,162,600 字节 |
| 基准 workspace | `cargo check --manifest-path tests/benchmarks/Cargo.toml --locked --offline -j 1 --features db-mysql` 退出 0 |
| CLI 与仓库门禁 | CLI 定向 26 passed。TypeScript 类型检查、`check:layout`、`check:docs`、`check:usedocs`、改动 Rust 文件格式及 `git diff --check` 均通过 |

初轮 COFF 用调试归档时，符号校验拒绝了多出的并发符号。使用同次发布构建的拆分归档复跑通过。另修正了布局登记、冻结表编号断言与旧的 bit 9 未知位测试，保留对 bit 10 的拒绝验证。

### 未覆盖

本批裁剪连接池、独立 DNS、跨线程 profile、服务端取消、流式读、精确小数和日期等类型。连接建立回调由嵌入宿主执行。现有非阻塞读写定期检查中断，B8 的取消唤醒等价性待验证。

真实 MySQL/MariaDB、独立原生映像的 TLS 成功链路、Linux/macOS 链接、全局内存峰值、压力和模糊测试、发布级安全验收均为 `not_run`。连接池、凭据注入协议、线程间交付以及有界取消唤醒仍属 B9 合流工作。

### 独立复审（2026-12-30）

- 原生入口先校验句柄归属，再查能力和运行控制。嵌套原生请求用外层句柄且缺权时，返回 `X06-RUNTIME-025` 并保留旧输出槽。宿主拨号错误归一化为静态类别，失败的二进制绑定清零暂存前缀。
- 认证后先固定 autocommit，允许服务端初始关闭 autocommit。显式提交和回滚指定 `AND NO CHAIN NO RELEASE`，避免继承服务端的完成策略。收到半帧时丢弃连接，读操作报 `DB_PROTOCOL`，提交应答截断报 `DB_OUTCOME_UNKNOWN`。回环也复测了无 SSL、证书错名、未知根、未选用的旧插件、认证拒绝、绑定及结果上限和回滚。
- VM 可用 `std.db` 目录、根命名空间和完整模块路径访问 MySQL。LLVM 复测了完整模块路径与显式选择导入。`.xiaoc` 校验直接导入的组件元数据，禁用组件时在进入 VM 前拒绝。删源回放覆盖每一项缺权、错误依赖指纹和缺字段，并扫描了合成凭据。
- Windows MSVC 按锁离线运行，Cargo 并发上限 4。MySQL 内核 10 项通过，启用 MySQL 的驱动 7 项通过（含显式运行的原生用例）。默认关闭的定向驱动、字节码和归档测试、双锁检查、CLI 命令和协议 58 项、TypeScript 类型检查、`fmt`、`check:layout`、`check:docs`、`check:usedocs` 和差分空白检查通过。CLI 全量为 246 通过、5 跳过、13 失败，12 个 PowerShell 激活用例和 1 个 Git 冷启动用例在 `717e17e6` 同机复现。
- 发布配置的核心、HTTP、MySQL 和 HTTP+MySQL 链接在 O0/O3 通过。MySQL 归档有 34 个导出，HTTP 有 19 个，核心库无这两类符号，归档间无重复 Xiao ABI 定义。两份组件归档拆分时各移除的 619 个共享对象实例均与核心归档对应对象逐字节相同。B7 的 22 个密码 ABI 符号全部保留。两个锁文件各有 92 个外部包，版本、来源及校验和与基线相同。

结论为 `accept_draft`，registry 维持 `draft`。MySQL 隔离稿仍用 ABI 1.25／生成器 33，SQLite 和 PostgreSQL 候选均用 1.26／34。合入 main 前须统一 ABI、生成器、共享 `xiao-runtime-db`、编号及载体兼容策略，再验证合流后的双锁和静态组合。

## 27-DB-MYSQL-REAL 接线记录

2027-01-01 基于 `9942a8c8`，按[公共池与限额冻结契约](27-db-host-contract.md)迁移 MySQL。当前发行载体使用 Runtime ABI 1.26、生成器 35 和 MySQL intrinsic 320–353。Rust 宿主提供命名池接口，Xiao、VM 和 C 入口使用直连签名。

- `MysqlContext::for_request` 直接使用宿主 `DbRequest`。VM 根/子任务与原生受控入口按请求共享 SQLite 和 MySQL 账本。MySQL 保留进程 8 条物理连接、每上下文 1 条直连、每租约 1 个语句和 1 个事务、每请求 2 个结果。命名池可同时借出多个连接，直连和池中各阶段共用物理和目标额度。帧头、认证、编解码、绑定、结果和读取转换由公共 32/128 MiB 账本预约，早于 MySQL 的 64/256 MiB 私有限值。帧 payload 2 MiB，认证帧 16 KiB、至多 8 包。单结果包与紧凑解码数据各 4 MiB，保留 1,024 行、64 列与单值 256 KiB。
- 宿主以 `pool_open` 注册，以 `pool_attach` 在同请求其他线程附着，借用时提交当前可信 `Profile`。池键固定规范主机和端口、数值 peer、库、用户、认证模式及 `with_generations` 指定的凭据和 TLS 策略代次。命中时复核授权和实际 peer，只有新会话在 TLS 验证后调用一次取密。轮换时由创建者 drain 旧池后用新代次重注册，旧代理继续绑定旧代。跨线程只移交已复位的物理会话。
- 公共 FIFO 负责排队、自持拒绝、惰性淘汰和 drain。获取默认 1 秒、至多 5 秒，建连继承获取截止。空闲 10 秒、物理寿命 90 秒。显式归还先使租约和依附句柄失效，再关闭语句、回滚、确认 `COM_RESET_CONNECTION`，重新设置 autocommit、utf8mb4、UTC、严格模式及默认库。复位失败、撤销、失步和超时隔离的连接由持有线程销毁，销毁前继续占额度。脱离连接的结果可独立读取和释放。
- 写入和 COMMIT 从首次实际发送到通过终态校验之间失去确认时逐出连接，禁止自动重放。普通协议/断链故障使用 `DB_OUTCOME_UNKNOWN`。根中断、任务取消、局部超时和池撤销保留主错误，并在 VM、原生或 Rust `execute_controlled` 的诊断上附加脱敏的未知结果原因。显式关闭、归还和 drain 默认共用 500 ms 清退窗口，各自上限 2 s。

## 27-DB-MYSQL-READY 验证记录

2027-01-02，基线 `e9325376`，验证包含工作树内的 MySQL 实现和夹具改动。客户端为 Windows x64 MSVC，工具链为 Rust 1.96.0、LLVM 23.1.7 和 Bun 1.4.5。

### 真实服务

Docker Engine 29.10.1 运行 Linux amd64 固定镜像 `mysql:8.4.13.1@sha256:40cbe63f35f4ebcf8261d4bf3eceabce8a7d0043fef38b36315206a0c91a60ea`。探针返回 `SELECT VERSION() = 8.4.13`。在仓库根目录运行以下命令，HAProxy 镜像源可按环境设置。

    $env:XIAO_DB_MYSQL_TLS = '1'
    $env:XIAO_DB_HAPROXY_REGISTRY = 'docker.m.daocloud.io'
    bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-mysql --all-features --lib real_mysql_84_tls_pool -- --ignored --test-threads=1
    Remove-Item Env:XIAO_DB_MYSQL_TLS, Env:XIAO_DB_HAPROXY_REGISTRY

命令退出 0，真库用例 1 项通过，测试体耗时 36.69 秒。覆盖 TLS 1.3 的 `caching_sha2_password` 完整和快速认证、错口令 `DB_AUTH`、证书错名 `DB_TLS` 且取密 0 次、utf8mb4 和二进制绑定、提交与回滚的可见性、SQLSTATE 映射和结果上限。驱动将 MySQL `1049/42000` 映射为 `DB_NOT_FOUND`。无进展期限按冻结契约由 1 秒修正为 2 秒，服务端 1 秒 InnoDB 锁超时返回 `DB_LOCK_TIMEOUT`。本地写超时和宿主取消分别保留主错误，并附带 `DB_OUTCOME_UNKNOWN`。

归还后的 `CONNECTION_ID()` 与归还前相同。临时表、用户变量和命名锁已清除，autocommit、utf8mb4、UTC 和严格模式已恢复。两个池槽被占用时执行 1,000 次排队取消，随后完成 1,000 次借还。清退后可同时预约 8 条 MySQL 物理连接额度，并重新预约完整的 32 MiB 请求 DB 内存。

宿主通过 `xiao_runtime_env_run_injected` 和受信测试 profile 调用公开 C ABI，完成真库 TLS connect、ping 和 close。夹具在 Rust 测试后用同一账号执行 TLS 正探针，并确认明文连接被服务端以 `1045/28000` 拒绝。主测试账号会话数为 0。Compose 项目 `xiao-27-db-services-2a45213a1ccf` 的容器、卷、网络和夹具 TLS 临时目录均为 0。

### 工程验证

| 检查 | Windows x64 MSVC 结果 |
| --- | --- |
| 公共层和四驱动库 | `cargo test --all-features --lib`，选择 `xiao-runtime-db`、`xiao-runtime-mysql`、`xiao-runtime-postgres`、`xiao-runtime-redis`、`xiao-runtime-sqlite`，依次通过 21、13、28、14、22 项。MySQL 忽略 1 项真库用例，本节已单独运行。Redis 另有 3 项显式环境用例。Rust 测试使用 `--manifest-path core/rust/Cargo.toml --offline --locked -j 4`。 |
| MySQL 协议与写入确认 | 解码器矩阵覆盖 4,096 个确定性畸形包样本（断言不 panic/越界），另验长度前缀与 1049/1146 错误映射边界；回环覆盖截断、超长、序号错乱、多结果、LOCAL INFILE 和认证拒绝。注入 COMMIT 应答丢失或截断、写入应答畸形时返回 `DB_OUTCOME_UNKNOWN`，随后旧句柄被拒绝，驱动未重放。 |
| MySQL 驱动 | `cargo test -p xiao-driver --no-default-features --test 26_db_mysql` 本轮 2 项通过。`cargo test -p xiao-driver --features mysql-evidence --test 26_db_mysql -- --include-ignored --test-threads=1` 本轮 7 项通过，含教程 VM 黄金输出、删源 `.xiaoc`/`.xar` 回放和缺权拒绝、`llvm-as`、Windows O0/O3 `native_no_profile`。两级优化均链接成功并输出 `DB_CONFIG`。 |
| Windows 发布静态归档 | `python tools/gates/b8-runtime-archives.py --component mysql --target x86_64-pc-windows-msvc --offline --target-dir <release-target> --output-dir <output>` 使用最终生产代码重建，O0/O3 测试指向新归档。核心保留 285 个 ABI 符号、0 个 MySQL 符号，MySQL 导出 34 个 C 符号，重复定义 0。MySQL 归档大小为 2,046,982 B，SHA-256 为 `89747c5e6cdfa81481e6af2169fe8366d16c53f82e316405bea3146c881e7340`。 |
| 四驱动联合回归 | `cargo test -p xiao-driver --features db-sqlite,pg-evidence,mysql-evidence,db-redis --test 26_db_mysql --test 26_db_postgres --test 26_db_redis --test db_sqlite_tutorial -- --test-threads=1` 退出 0。MySQL、PG、Redis、SQLite 依次通过 6、4、4、6 项，包含四驱动与 HTTP 联合载体回放。联合配置中保留 5 项显式原生用例。 |
| B7/B8 和默认驱动回归 | 前序完整 `cargo test -p xiao-driver --no-fail-fast` 包含 B7 carrier/tutorial/VM 分别通过 2、5、10 项，B8 VM/归档通过 2 项，C driver 通过 7 项，合计 663 通过、89 忽略、1 失败。唯一失败为 `label_fhook_baseline` 的冻结 Windows 缓存路径比较，使用 `XIAO_25_WINDOWS_BASELINE_FIXTURES` 指向原记录的源目录后整个目标 2 项通过。第二轮全量在中途停止，期间 `20d_process_api` 的 detach 时限用例失败，隔离复测 1 项通过。沿用已完成的目标结果。 |
| Bun、格式与锁门禁 | `bun run check`（含全 workspace 严格 Clippy 和双锁检查）、`bun run check:layout`、`bun run check:docs`、`bun run check:usedocs`、`bun run check:coverage`、`cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check`、`git diff --check` 通过。公共 DB 与 MySQL 的 `cargo clippy --all-features --all-targets -- -D warnings` 通过。MySQL crate 的公共声明覆盖率为 99/99。 |
| Workspace 脚本与 Bun 全量测试 | 前序 `tools/gates/run.sh` 已完成研究原型测试、覆盖率、TypeScript 类型检查、benchmark 检查和测试、性能与日志自测，最终停在 Rust 驱动目标。单独补跑 `bun test`，292 通过、5 跳过、17 失败，退出 1。Windows 激活 12 项、Git 冷启动、核心发现及长临时路径下 REPL 换行断言在 `e9325376` 对照复现。工具链探测的两项超时在隔离复测通过。REPL 确认操作复测通过，Ctrl+D 首次超时、重试通过，后续隔离运行再次超时。完整 workspace 门禁未取得单次全绿回执。 |
| 依赖许可、SBOM 和公告 | MySQL all-features 的锁文件依赖闭包包含 69 个外部 crate。SPDX 2.3 清单含 80 个 package 节点，声明许可缺失、重复 SPDX ID、悬空依赖关系均为 0。清单 SHA-256 为 `d857b83a6cd0b257d398a5a6bf70f01d5a827c1e4255aedad65e2c91642af4a7`。[SPDX 清单](assets/27-db-mysql-ready/xiao-runtime-mysql-all-features.spdx.json) |
| RustSec 复扫 | 在线核对 advisory-db `HEAD` 与本机 `4aa6f0f063d6bc82de71ffb96c2e6ac5477029e2` 相同。用 `cargo audit --db <advisory-db> --no-fetch --file <lock> --json` 复扫，MySQL 闭包 0 公告、退出 0，核心与 benchmark 锁分别扫描 128 和 127 个外部包，各报告 1 条 `RUSTSEC-2026-0459`、退出 1。公告涉及 `libsqlite3-sys 0.38.2`，该包位于 SQLite 依赖中。 |
| Linux 真库 CI | `ubuntu-latest` 已配置 `XIAO_DB_MYSQL_TLS=1`，使用同一门禁串行执行 MySQL、Redis 和 PostgreSQL 的 TLS 真库用例。当前工作树未取得该工作流的执行回执。[数据库服务 CI](../../.github/workflows/db-services.yml) |

### Verified 就绪判定

Windows MySQL 8.4 定向验收通过，当前仍未达到 `verified`。规格要求三平台维护回归与链接、独立复审和全量 workspace 门禁通过。当前缺 Linux 真库 CI 以及 Linux/macOS 原生链接回执、此轮改动的独立复审和完整 workspace 全绿回执。独立 CLI 原生映像仍缺提供 profile 与凭据的入口，真库 TLS 成功路径已在注入 profile 的宿主 C ABI 上验证。[MySQL 规格](26-db-mysql-spec.md)

压力测试覆盖连接与受控内存账本归还。全进程 RSS 峰值、服务端语句计数及吞吐和取消延迟分位数未采集。真库锁等待中断断言未知结果诊断及连接失效，应用仍须通过独立会话按业务键核对可能已提交的写入。MariaDB 在本批 MySQL 8.4 验收范围之外。Registry 的 `stdlib.db.mysql` 和 `rust.xiao-runtime-mysql` 均维持 `draft`，Day1 保持现有范围。
