# 26-DB-INTEGRATION 数据库驱动合流回执

2026-12-30，Windows x64 MSVC，Rust 1.96.0、LLVM 23.1.7、Bun 1.4.5。基线 `717e17e6`，分支 `codex/26-db-integration`。实现、教程和模块登记为 `draft`。架构和四份研究规格沿用原文。[数据库驱动架构](26-database-drivers-plan.md)

## 共享层与代际

四个后端共用一个 `xiao-runtime-db`。它提供授权交集、绝对期限、配额许可、脱敏错误、SQL 值与结果存储，以及网络 profile 的身份字段。SQLite 的可中断回调、各驱动的会话状态、线协议元数据和后端限额继续由各驱动处理。PostgreSQL 保留 2 MiB 的结果上限，SQLite 和 MySQL 使用 4 MiB 上限，Redis 按 RESP2 请求与应答限额执行。

| 驱动 | 默认关闭的 feature | Intrinsic | ABI 值标签 | TAC 类型标签 | C 导出 |
| --- | --- | --- | --- | --- | --- |
| SQLite | `db-sqlite` | 179–209 | 31–34 | 32–35 | 31 |
| Redis | `db-redis` | 210–219 | 41–42 | 42–43 | 10 |
| PostgreSQL | `db-postgres` | 220–251 | 35–38 | 36–39 | 32 |
| MySQL | `db-mysql` | 320–353 | 48–51 | 48–51 | 34 |

- Runtime ABI 1.26、生成器 34。基础 1–178 的声明、100 号墓碑和旧值标签逐项校对。原生元数据中的 HTTP 兼容门槛仍使用 ABI 1.25 和生成器 33。数据库草稿载体需要以合流版重新生成。
- Redis 草稿的 240–249 与 PostgreSQL 重叠，合流后使用 210–219。主线合流后，256–261 登记为 [WebSocket v1](26-websocket-compatibility.md) 的 6 个入口。既有回归的 intrinsic 空位检查改至 252 或 270–278。原生 ABI 测试以全宽未知标签替代现属 SQLite 的 31。
- 两锁各有 98 个外部包，集合、版本、来源和校验和均等于基线与各实现锁的并集。SQLite 新增 `rusqlite` 0.40.0、`libsqlite3-sys` 0.38.2、两个迭代器包及 `smallvec`，测试核实 bundled SQLite 3.53.2。PostgreSQL 新增 `socket2` 0.6.5，沿用 B7 TLS、`ring` 和 `base64`，使用已复审的 PostgreSQL wire 子集。MySQL 与 Redis 沿用已锁依赖。
- `repository.manifest.json` 登记五个新增 crate。原模块登记 92 条逐项保留，新增 10 条均为 `draft`，其中 `stdlib.db` 一条。四种驱动实现、C ABI、教程、夹具和归档说明均有实存路径。[模块登记](../module-registry.json)

## 载体与静态归档

前端和 VM 使用同一可选模块索引，两种导入路径解析到 `stdlib.db.<driver>`。归档闭包登记可达调用的能力并集以及每个组件的依赖指纹。`.xiaoc` 与 `.xar` 的入口在执行前校验载体版本、组件可用性、指纹和本次授权。

`b8-runtime-archives.py --component all` 从同次发布构建拆出 core、HTTP 和四个驱动。主线合流后，门禁核对 19 个 B8 HTTP、6 个 WebSocket v1 和 107 个驱动 C 导出，合计 132 个。普通共享对象按内容核对，COFF 中同名 DLL 导入成员按内容区分。相同的共享对象归到一份配套归档，各组件专属导出归到各自归档。LLVM 依据可达符号选择组件，并核对 COFF 链接映像中的组件来源。

## 本机验证

Cargo 使用 `--offline --locked -j 4`，`CARGO_BUILD_JOBS=4`、`RUST_TEST_THREADS=4`。以下命令从仓库根运行，`CARGO_TARGET_DIR` 指向工作树外的验证目录。早期一次单测遗漏目标目录，生成的本地 `core/rust/target` 产物已移入工作树外的验证目录。

| 命令或测试组 | 实测结果 |
| --- | --- |
| `cargo check --workspace --no-default-features` 与 `cargo check -p xiao-driver --no-default-features` | 通过 |
| `cargo test -p xiao-driver --no-default-features` 的定向回归 | 133 项通过，12 个既有原生或工具链用例保持忽略 |
| 受影响 Rust crate 的 `cargo test --lib` | 323 项通过，单独运行的三目标 C ABI 布局探针另 1 项通过 |
| `cargo test -p xiao-bytecode --test b4_cmath_tac` | 2 项通过 |
| `cargo test -p xiao-runtime --features test-failpoints --lib` | 419 项通过，单独运行的 10 秒原生日志期限用例另 1 项通过 |
| `cargo test -p xiao-runtime-db -p xiao-runtime-sqlite -p xiao-runtime-postgres -p xiao-runtime-mysql -p xiao-runtime-redis --features xiao-runtime-sqlite/db-sqlite --lib` | 共享层 4、SQLite 9、PG 20、MySQL 10、Redis 13，全部通过 |
| `cargo test -p xiao-driver --features db-sqlite --test db_sqlite_tutorial` | 4 通过，原生用例另跑 |
| `cargo test -p xiao-driver --features pg-evidence --test 26_db_postgres` | 4 通过 |
| `cargo test -p xiao-driver --features mysql-evidence --test 26_db_mysql` | 6 通过，原生用例另跑 |
| `cargo test -p xiao-driver --features db-redis --test 26_db_redis` | 2 通过，原生用例另跑 |
| 四驱动联合 feature 下的上述四个集成测试，使用 `--include-ignored` | SQLite 5、PG 4、MySQL 7、Redis 及联合 6，全部通过 |
| `cargo metadata --offline --locked --format-version 1` 与 benchmark `cargo check --offline --locked -j 4` | 两锁可解析，基准默认、四个单独 feature 和四驱动联合通过 |
| `bun run check:layout`、`check:docs`、`check:usedocs` | 通过 |
| `bun run --cwd cli/ts typecheck`、三个 CLI 定向测试文件 | 通过，47 项测试通过 |
| `cargo clippy --workspace --all-targets -- -D warnings` | 默认配置和四驱动联合 feature 均通过 |
| `cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check`、`git diff --check` | 通过 |

Rust 的单测、测试和 check 命令使用 `--manifest-path core/rust/Cargo.toml`，基准使用 `--manifest-path tests/benchmarks/Cargo.toml`。CLI 测试命令为 `bun test cli/ts/src/commands/parser.test.ts cli/ts/src/commands/index.test.ts cli/ts/src/protocol/client.test.ts`。

默认关闭回归包含 driver 库、`20e_archive_wiring`、B2/B3 数值与载体、B7/B8 VM、`b0_c_driver`、SQLite 和 MySQL 禁用用例。受影响库测试包括五个数据库 crate、Runtime ABI、intrinsics、bytecode、LLVM、IR、types、lifetime、VM、HTTP、artifacts 和 XAR。三目标布局用例通过 `cargo test -p xiao-runtime-abi --lib -- tests::table_callback_c_layout_matches_three_targets --exact --ignored` 单独运行。

四个驱动已启用时，默认能力掩码 `0x7f` 调用各驱动均触发 `X06-RUNTIME-026`。SQLite 内存与文件库、Redis 回环夹具、PostgreSQL TLS/SCRAM 夹具以及 MySQL TLS 夹具在 VM 中通过。单驱动与四驱动加 HTTP 的 `.xiaoc`、`.xar` 删源回放通过。联合原生用例在 O0/O3 上得到 COFF `Complete`，使用 SQLite 内存库和 Redis 回环夹具，PostgreSQL 与 MySQL 的无 profile 分支返回 `DB_CONFIG`。

联合发布归档的实际命令如下。`XIAO_LLVM_AR`、`XIAO_LLVM_NM`、`XIAO_CLANG` 可指向本机 LLVM 工具。归档检查核对了 126 个组件 C 导出、279 个 core C 入口和 759 个共享对象，组件 C 导出重复数为 0。

```powershell
$env:CARGO_BUILD_JOBS = '4'
$env:RUST_TEST_THREADS = '4'
$env:CARGO_TARGET_DIR = Join-Path $env:TEMP 'xiao-db-integration-build'
$bundle = Join-Path $env:CARGO_TARGET_DIR 'bundle-win'
python -B -X utf8 tools/gates/b8-runtime-archives.py --offline --component all --target x86_64-pc-windows-msvc --target-dir $env:CARGO_TARGET_DIR --output-dir $bundle
$env:XIAO_RUNTIME_LIBRARY = Join-Path $bundle 'xiao_runtime.lib'
$env:XIAO_HTTP_RUNTIME_LIBRARY = Join-Path $bundle 'http/xiao_runtime_http.lib'
$env:XIAO_HTTP_LIBRARY = $env:XIAO_HTTP_RUNTIME_LIBRARY
$env:XIAO_MYSQL_LIBRARY = Join-Path $bundle 'mysql/xiao_runtime_mysql.lib'
$env:XIAO_REDIS_RUNTIME_LIBRARY = Join-Path $bundle 'redis/xiao_runtime_redis.lib'
cargo test --manifest-path core/rust/Cargo.toml --offline --locked -j 4 -p xiao-driver --features db-sqlite,pg-evidence,mysql-evidence,db-redis --test db_sqlite_tutorial --test 26_db_postgres --test 26_db_mysql --test 26_db_redis -- --include-ignored
```

## 交接边界

Windows 本地验证完成后可交中枢提交并进入合并 CI。Linux、macOS 的原生链接和运行，真实 PostgreSQL、MySQL、Redis 服务的互操作与性能留待 CI 或固定版本服务夹具复验。Windows 的 Docker Linux daemon 本次不可用。Redis 范围为回环明文 DB0。池、跨驱动总内存预算和独立原生 PostgreSQL/MySQL 凭据注入属于后续范围。
