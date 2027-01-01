# 26DB.REDIS Redis 垂直切片

2027-01-01 的公共账本、命名池与容器验证见[本页 27-DB-REDIS-REAL 记录](#27-db-redis-real)。以下 26DB.REDIS 章节保留当时的实现与复审记录。

2026-12-30，基线 `717e17e6`，登记为 `draft`。本批提供静态内置、同步的单节点 RESP2 回环客户端。[使用说明](../UseDocs/library/db/redis.md) · [Day-1 架构](20p-day1-library-architecture.md) · [B8 网络边界](20o-b8-0-freeze.md)

## 接线与依赖

`xiao-runtime-db` 负责授权、固定脱敏错误、操作总期限和进程配额。`xiao-runtime-redis` 实现自己的小型 RESP2 编解码、数值回环 transport 及请求状态，两个 crate 采用仓库 MIT 许可。系统 socket 绑定使用两份 Cargo.lock 已锁定的 crates.io `libc 0.2.189`（MIT 或 Apache-2.0）和 `windows-sys 0.61.2`（MIT 或 Apache-2.0），复用现有版本与 WinSock 特性。两份锁只增加本地 crate 及依赖关系。

合流登记为 intrinsic 210～219，ABI 标签 41～42，TAC 类型标记 42～43，Runtime ABI 1.26 与 LLVM 生成器 34。PostgreSQL 使用 220～251。标准库接口版本为 1。VM 通过默认关闭的 `db-redis` feature 接入 Redis，LLVM 按可达调用选择 Redis 静态归档。原生调用掩码与启动授权取交集，裸 C 调用无启动授权时拒绝。`.xiaoc`、`.xar` 和原生元数据登记可达调用要求，Redis 便携载体同时登记依赖指纹。驱动与归档入口在执行前核对组件和指纹，运行时在调用点复核实际授权。传递调用闭包与能力要求的完整载入侧复算仍待公共层合流。

## 安全与状态

`database` 为 bit 9、`0x200`，已知掩码 `0x3ff`，默认掩码 `0x7f`。连接、命令、PING 和连接清理依次检查 `database → network → clock → crypto`。结果访问与清理仅检查 `database`。任何有效但缺位的请求得到 `X06-RUNTIME-026`，授权早于目标解析和 socket。地址限定 IPv4/IPv6 固定回环，按实际 peer 复核，无 DNS。当前不接受凭据，`connect(profile, ms)` 在授权后返回固定 `DB_CONFIG`。AUTH、TLS 和宿主 profile provider 留待公共网络层接入。

客户端最多同时进行一次交换。验证输入和预留结果句柄后才写入。非阻塞收发每步最多 4 KiB，暂未就绪时按 5 ms 粒度再次检查，现成取消令牌可唤醒调用线程。总期限覆盖单次拨号及 PING 或单条命令，根中断保留原身份。解析器限长并随实际收到的块物化 bulk。精确读取一条回复，拒绝已可观察的额外数据和下一次发送前已有的非请求数据。截断、超时、取消、形状错误、入站超限和大部分服务端错误销毁连接，完整的 `WRONGTYPE` 可保留干净连接。命令不会重放或重连，超时和断连后的写入状态由应用另行核对。

连接与结果由创建它们的入口线程或子任务持有。闭包、容器和并发传输沿用请求资源限制。连接和结果各限每执行单元 8 个、每进程 32 个。一个根请求的多个子任务各有独立计数，根请求合计配额待公共层接入。显式关闭使别名共同失效，最后引用及执行单元退出也回收资源。结果的单项大小、项数和总响应字节均有硬上限。服务端错误行仅按固定 ASCII 错误词映射 `DB_AUTH`、`DB_ACCESS_DENIED`、`DB_WRONGTYPE`、`DB_REDIRECT` 或 `DB_SERVER`。连接、状态、协议、配额和访问错误使用其余固定 `DB_*`，不保留 OS 原文、命令参数或响应正文。

## 切片取舍

受控入口线程和可调用这些入口的任务均可使用回环客户端。明文回环在启用组件的 draft 构建中可用，公共方案的测试专用明文准入、专用工作任务、分阶段期限、连接寿命和共享网络配额留待统一接入。CLI 原生构建沿现有工具链模型登记显式授予的启动掩码，归档只携带要求。独立宿主启动授权和 profile 注入仍需统一。接口以公共计划的命令白名单、`ping → bool` 和展平的 `nil/bytes/int` 为准。`close(conn)` 直接销毁本地 socket。研究规格中的散列、列表命令及 typed 包装后置。池、订阅、Cluster、RESP3 和流水线也留待后续批次。写在源码中的字面量会作为程序内容进入载体，运行时诊断仅保留固定错误身份。

## 验证方法

测试使用仓库内的回环 RESP 对端。Xiao 双导入、黄金输出、便携载体及本机原生入口见[驱动测试](../../core/rust/crates/xiao-driver/tests/26_db_redis.rs)。原生测试需要 LLVM 和同一次发布构建的核心及 Redis 静态归档。以下为 Windows 本机命令。

```powershell
cargo build --manifest-path core/rust/Cargo.toml --release --locked --offline -j 2 -p xiao-runtime -p xiao-runtime-redis
$env:XIAO_RUNTIME_LIBRARY = (Resolve-Path core/rust/target/release/xiao_runtime.lib).Path
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-driver --features db-redis --test 26_db_redis -- redis_tutorial_native --exact --ignored
```

组件归档可放在核心归档旁的 `redis/`，开发构建也接受与核心归档同目录的 Cargo 产物。测试可通过 `XIAO_REDIS_RUNTIME_LIBRARY` 覆盖组件路径。用调试静态库运行 O0 时，COFF 校验因额外的 `xiao_runtime_concurrency_kind` 符号拒绝产物。发布归档通过 COFF `Complete`。Linux/macOS、真实 Redis、TLS/ACL 和共享资源压力待验证。

## 本机结果

实现批于 2026-12-30 在 Windows x86_64 MSVC、Rust 1.96.0 和 Bun 1.4.5 上验证，Cargo 使用 `--locked --offline -j 2`。

| 范围 | 结果 |
| --- | --- |
| 数据库公共层、Redis Runtime | 1 项及 11 项通过，包含有界 RESP、二进制值、授权前无拨号、取消与超时、状态和 C 输出槽 |
| Runtime ABI、intrinsic、LLVM、HTTP Runtime | 分别通过 12、12、66、3 项。ABI 套件另有 1 项原有忽略用例 |
| 生产 VM 与载体 | 2 项通过，两个导入别名、`.xiaoc` 与 `.xar` 删源回放及缺位预检 |
| Windows 原生 | 显式运行 1 项通过，覆盖 O0 `std` 与 O3 `stdlib`、静态链接、COFF `Complete` 和黄金输出 |
| 既有驱动回归 | 归档 11 项、版本 2 项、B8 VM 与载体 2 项通过。B8 原生教程仍为显式运行项，本批未执行 |
| CLI 与仓库门禁 | CLI 参数、命令及协议客户端 46 项通过。两个新增 crate 的定向 Clippy、主 workspace 与 benchmark 的锁定检查和 `check:layout`、`check:docs`、`check:usedocs` 均通过 |

## 独立复审

2026-12-30 在同一 Windows x86_64 MSVC worktree 复跑。Cargo 使用 `--locked --offline -j 4`，原生测试使用 LLVM 23.1.7 和配套发布静态库。

| 范围 | 实测结果 |
| --- | --- |
| 授权、传输、ABI | 公共 DB 1 项、Redis 13 项通过。IPv4 和 IPv6 回环通过。缺权、非回环、参数错误、越权命令、截断、额外帧和超限均被拒绝。超时和取消用例各核对一次发送并观测连接关闭。C 槽失败保留了旧标量和旧拥有值。 |
| 驱动与载体 | Redis 的 VM、`.xiaoc` 和 `.xar` 两项集成通过，覆盖双导入、逐位拒绝、删源回放及缺失或错误指纹。默认驱动的依赖树无 Redis，启用后加载组件。实际 CLI 用两种构建复跑了源码及载体。 |
| 原生 | `redis_tutorial_native` 和 `redis_and_http_native` 各 1 项通过。单组件与配套 HTTP 增量静态库联合链接的 O0/O3 映像均为 COFF `Complete`。调试静态库的 O0 用例在 COFF 校验处失败。 |
| 回归与依赖 | Runtime ABI 12 项通过、1 项忽略，intrinsic 12 项、LLVM 66 项和 HTTP Runtime 3 项通过。默认驱动单测与归档、环境、数值及 B7/B8 的定向 VM 回归通过。两份锁各 92 个外部包的版本、来源与校验和一致。92 个既有 registry 条目和 178 项既有 intrinsic 声明保持原值。 |
| CLI 与布局 | CLI 命令、解析与协议 59 项通过，TypeScript 类型检查及 `check:layout`、`check:docs`、`check:usedocs` 通过。 |

复审结论为 `accept_draft`。合流前须按 D-19 顺序统一四驱动的 ABI、生成器、intrinsic 区间和共享层，并完成公共授权、传输及真实服务验收。当前 Docker daemon 不可用，本机和 WSL 均未找到 `redis-server`。D-22 真实 Redis 与 Linux/macOS 证据待补。

## 27-DB-REDIS-REAL

基线 `9942a8c8`，执行 [27-DB-HOST 冻结契约](27-db-host-contract.md)。组件继续默认关闭，Runtime ABI 1.26、LLVM 生成器 35、Redis intrinsic 210～219 和 registry 登记沿用合流版。

- Rust 宿主用 `RedisContext::for_request` 加入共享 `DbRequest`。VM 和原生携带同一个请求的 SQLite/Redis 配额，子任务继承账本，各线程持有自己的句柄。物理连接、网络目标、FIFO 票、结果句柄和受控内存都进入公共记账。Redis 私有内存请求/进程上限为 16/128 MiB，同时受 32/128 MiB 公共总量约束。参数副本、出站帧、逐块扩容的 RESP 快照、B7 边界转换和 Xiao 结果转换均按存活容量归账。B7 保护内存与 OS 内核 socket 缓冲有各自的计量边界。
- `pool_open` 和 `pool_open_local` 只注册目标及容量。`pool_attach` 绑定现有池实例，`acquire` 和 `acquire_proxy` 受公共 FIFO、限额及每次获取的单一截止控制。借出检查原目标、固定 peer 和安静协议边界。遇到失效空闲连接时，同一 FIFO 槽可在业务发送前释放旧 socket 并建连一次。`release` 使旧别名失效后验证会话并归池，`close` 销毁该连接。池采用 5 s 空闲、30 s 物理寿命和 128 条业务命令上限，借还和 drain 在调用线程上惰性清退。`pool_close` 回收本线程租约并等待其他线程，超时撤销并隔离迟到完成，物理槽在资源销毁后归还。池入口在 Rust 宿主层。
- 可信宿主通过 `with_profiles` 为现有 `connect(profile, ms)` 提供规范 DNS 名和已批准数值 peer。宿主负责提供目标策略与预解析地址。驱动在拨号和借还时核对该 peer，使用 B7 的 TLS 1.3、DNS SAN、可信墙钟和 WebPKI 根。验证后可按 profile 发送无认证启动、单参数密码 AUTH 或 ACL AUTH，随后检查 DB0 的 RESP2 PONG。密码供应者只填入驱动持有的零化缓冲。轮换时宿主撤销旧 profile，安装新一代并注册新的池。显式明文入口仍只接收 `127.0.0.1`、`::1` 和 DB0。
- 白名单维持 PING/GET/SET/DEL/EXISTS/MGET/INCR/EXPIRE/TTL。编码和解码先核形状与大小，保留 3 项参数、64 KiB bulk、72 KiB 出站、256 KiB 入站和一层数组的 Redis 专项上限。只公开固定错误类别。可能写出后丢失确认返回 `DB_OUTCOME_UNKNOWN` 并逐出连接，自动重放和重定向均为零。根/任务中断保留原身份，有诊断载体时附脱敏的未知结果原因。

### 真实服务验证

Windows x64 MSVC，Rust 1.96.0，Bun 1.4.5，Docker Engine 29.10.1（Linux 容器），Compose 5.8.1。Redis 使用 `redis:8.4.10-alpine3.22@sha256:0c0e8ac24792a847348f32f0f319315f450ce05b497cc5ca73aaaa60021e3b45`。探针确认 8.4.10 standalone、RESP2 PONG，明文和 TLS 均经宿主回环转发。TLS 服务器只开放 TLS 1.3，证书和 ACL 随夹具生成并清退。测试根仅从 `cfg(test)` 路径读取。

```powershell
$env:XIAO_DB_SERVICES_REDIS_TLS = '1'
$env:XIAO_DB_HAPROXY_REGISTRY = 'docker.m.daocloud.io'
bun run db:services verify -- cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-runtime-redis --all-features -- --ignored real_redis --test-threads=1
```

真实服务 3 项通过。明文测试覆盖全部白名单命令、二进制键值、nil 与空 bulk、64 KiB 边界、WRONGTYPE、连接/结果限额和共享内存限额。故障代理把请求交给真实 Redis，收到服务端终态后截断或延迟客户端回复，核对 SET/INCR 未重放、INCR 只增加一次、失去终态确认的错误、读超时和取消后关闭。TLS 测试覆盖固定根与名称校验、公共根拒绝夹具、密码 AUTH、ACL 成功/错密/禁写、复用时的认证次数、128 条寿命与凭据撤销。默认明文版 `verify` 也通过。

### 回归与门禁

| 验证 | 实测结果 |
| --- | --- |
| `cargo test -p xiao-runtime-db -p xiao-runtime-redis --all-features` | 公共层 20 项、Redis 14 项通过，覆盖公共 FIFO、迟到打开隔离、Redis 空闲坏连接替换及在途读期间 drain。Redis 的 3 项真实服务测试由上面的容器门禁单独运行。 |
| 四驱动联合库测试 | 补跑 SQLite 18 项、PostgreSQL 20 项、MySQL 10 项通过。 |
| `xiao-driver --no-default-features` | SQLite 禁用 1 项、MySQL 禁用及私有入口 2 项通过。依赖树无 Redis 组件。 |
| `xiao-driver --features db-sqlite,db-redis,db-postgres,db-mysql` | VM、便携载体和静态降低 16 项通过，包含 SQLite 父任务与 Redis 子任务共用连接配额。LLVM 23.1.7 和配对发布静态归档的显式原生用例另通过 5 项，覆盖 Redis 单组件、Redis 与 HTTP、四驱动与 HTTP、SQLite 及 MySQL。 |
| 工程门禁 | `bun run check` 的 `all`、严格 Clippy 和双锁检查通过。锁检查以 worktree 内临时 Git 索引保存本批有意修改的双锁基线。四驱动 feature 联合 Clippy、workspace fmt、`git diff --check` 和门禁脚本语法检查通过。 |

正式构建的 Redis 依赖树无 `tls-test-support`，检查发布版核心和 Redis 静态归档未发现夹具根加载标记或合成密码标记。

### 待验证范围

待补 Linux/macOS 宿主侧运行、公开 CA 的部署互操作、持续混合驱动负载与资源峰值取证。当前生产 profile 使用宿主提供的固定 peer，部署 DNS 解析和地址审批由宿主承担。MySQL 和 PostgreSQL 的独立运行时配额迁移由各自批次处理。
