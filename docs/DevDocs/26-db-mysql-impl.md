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

### 真实服务

Windows x64 MSVC 连接 Docker Engine 29.10.1 的 Linux amd64 固定镜像 `mysql:8.4.13.1@sha256:40cbe63f35f4ebcf8261d4bf3eceabce8a7d0043fef38b36315206a0c91a60ea`。探针报告 `SELECT VERSION() = 8.4.13`。在 Bun 1.4.5、Rust 1.96.0 上执行 `bun run db:services verify --`，实库用例 1 项通过。退出后该项目的容器、卷和网络计数均为 0。复现命令和临时证书注入见[夹具说明](../../tools/gates/db-services/README.md)。

实库验证覆盖 TLS 1.3 的 `caching_sha2_password` 完整和快速认证、错误口令、二进制和 utf8mb4 绑定、提交可见性、显式回滚和池归还回滚、临时表清理、SQLSTATE 映射、行与字段边界、共享内存与目标配额、InnoDB 锁等待超时和取消、跨线程借还、旧代代理、自持拒绝和 drain 后的租约撤销。

### 工程验证

| 检查 | Windows x64 MSVC 结果 |
| --- | --- |
| 公共层和 MySQL `cargo test --all-features` | 20 项和 11 项通过。真库用例由服务门禁单独运行。 |
| 公共层与四驱动联合库测试 | 公共层 20、MySQL 11、PostgreSQL 20、Redis 13、SQLite 18 项通过。 |
| 默认关闭的四驱动入口 | SQLite 1 项，MySQL 2 项通过。PostgreSQL 和 Redis 在特性关闭时各注册 0 项。 |
| 四驱动联合驱动回归 | 使用 LLVM 23.1.7，串行 `--include-ignored --test-threads=1` 下 MySQL 7、PostgreSQL 4、Redis 6、SQLite 6 项通过，含 O0/O3 原生归档。并行首轮 Redis VM 用例触发驱动器截止，串行整组复跑通过。 |
| 四驱动联合严格 Clippy | 通过。 |
| 发布归档 | 锁定发布构建拆分通过，MySQL 组件归档含 34 个 MySQL C 导出，核心归档含 0 个。扫描 7 个归档，固定回环测试根命中数为 0。 |
| 工程门禁 | `bun run check` 的 `all`、严格 Clippy 及核心和基准双锁检查通过。`check:docs`、`check:usedocs`、`check:layout`、workspace fmt、`git diff --check` 和门禁脚本语法检查通过。 |

### 尚未验证

MariaDB、Linux/macOS 宿主、真实服务在独立原生映像中的 TLS 成功链路、公网信任根互操作、用户变量与会话锁的独立复位探针、1,000 轮压力和全进程内存峰值、服务端主动取消、恶意协议模糊测试与独立发布审计待验证。宿主拨号回调需协作响应截止，驱动可拒绝迟到结果并在实际销毁前保留额度。锁等待中断后服务端语句的终态需由业务键核验。测试用 CA 仅由夹具命令注入测试进程，独立原生证据使用默认发布特性和固定 B7 信任路径。
