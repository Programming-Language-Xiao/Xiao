# SQLite 首版垂直切片

阶段 26.P1，基于 main `717e17e6`。本批交付 SQLite 可选组件和教程草稿，供中枢整合数据库公共契约。实现范围来自并行研究的《数据库驱动计划》和《SQLite 规格》。[教程](../UseDocs/library/db/sqlite.md) · [模块登记](../module-registry.json)

## 实现与兼容

- 同一份官方源码提供 `std.db.sqlite` 和规范身份 `stdlib.db.sqlite`。目录 `stdlib/db/` 作为子模块命名空间。启用 `xiao-driver/db-sqlite` 后，加载器才开放该模块。VM 与原生借读 ABI 共用 `SqliteContext`。
- `xiao-runtime-db` 管理有界的拥有值、参数、物化结果和脱敏错误。`xiao-runtime-sqlite` 管理连接、事务、语句、配额计数及 SQLite 选项。请求结束释放全部连接，句柄别名共享资源状态。文件与内存连接使用相同接口。
- ABI 1.26、生成器 34、标准库接口版本 1。intrinsic 追加 `179..=209`，保留编号 `100` 墓碑。四种强句柄按 Conn、Stmt、Tx、Result 排序，ABI 标签 `31..=34`，TAC 类型标签 `32..=35`。便携载体记录标准库定义、声明、锁文件与组件清单的指纹。原生构建额外记录归档文件指纹和可达组件。ABI 区间和生成器版本会使旧产物需要重建。四驱动整合时须统一核对编号。
- `database` 是 bit 9（`0x200`）。已知掩码为 `0x3ff`，默认授权为 `0x07f`。CLI 运行、项目测试和原生构建使用 `--allow-database`。便携载体和受控原生预检可达 `connect(path, mode, ms)` 的双位要求，专用 `open_memory(ms)` 只要求 database。运行时文件连接仍先验 database，再验 filesystem，随后解析路径和访问宿主。直接 SQLite C ABI 要求有效请求，并取请求授权和调用掩码的交集。脱离连接的结果只需 database。
- 原生组合归档包含核心和 SQLite，Windows 使用 `xiao_runtime_sqlite.lib`，Linux 与 macOS 使用 `libxiao_runtime_sqlite.a`。它与同代核心归档放在同一目录。有可达 SQLite 调用时，组合归档承担核心符号链接。普通程序选择核心归档，HTTP 继续使用增量归档。

## 依赖与来源

锁文件使用 crates.io 的来源标识，本机通过 rsproxy 镜像预取，验证命令使用 `--locked --offline`。两个 Cargo.lock 的 SQLite 依赖版本和校验值一致。

| 软件 | 版本与许可 | 锁定 SHA-256 |
| --- | --- | --- |
| [rusqlite](https://github.com/rusqlite/rusqlite) | `0.40.0`，MIT | `1b3492ea85308705c3a5cc24fb9b9cf77273d30590349070db42991202b214c4` |
| [libsqlite3-sys](https://crates.io/crates/libsqlite3-sys/0.38.2) | `0.38.2`，MIT | `f1d20bef17f513b9b3004532233187769cd072d790971f4e4da0e346eb6401e8` |
| [SQLite amalgamation](https://sqlite.org/copyright.html) | `3.53.2`，public domain | 由 `libsqlite3-sys` 源包摘要覆盖 |

开启 `bundled,hooks,limits,extra_check`，关闭 rusqlite 默认特性。新增 Rust 传递依赖 `fallible-iterator 0.3.0`、`fallible-streaming-iterator 0.1.9` 和 `smallvec 1.16.7` 均可选用 MIT 或 Apache-2.0。构建复用锁定的 `cc`、`pkg-config` 和 `vcpkg`。默认 driver 依赖图中没有 `libsqlite3-sys`。

| 文件 | 本批工作树 SHA-256 |
| --- | --- |
| [core/rust/Cargo.lock](../../core/rust/Cargo.lock) | `052e4e872689511e81dab402df24736ca0397caa2faf435a094e25e609848ca4` |
| [tests/benchmarks/Cargo.lock](../../tests/benchmarks/Cargo.lock) | `03d0db5eb66729dd4289599d143f0af4675b55e4dd51c542d86309c5d27f74e6` |

Windows MSVC 内核实测 `sqlite_source_id()` 为 `2026-06-03 19:12:13 d6e03d8c777cfa2d35e3b60d8ec3e0187f3e9f99d8e2ee9cac695fd6fcdf1a24`。`PRAGMA compile_options` 实测有 `THREADSAFE=1`、`ENABLE_LOAD_EXTENSION`、`USE_URI` 和 `TEMP_STORE=1`。组件通过连接选项、路径检查、prepare 标志和 authorizer 拒绝相应入口。发布配置的 C 宏裁剪、环境覆盖校验和分发许可证清单留待统一审计。

工作区工具链 `1.96.0` 可用。隔离的 `1.85.0` 工作区检查先在基线 `xiao-syntax` 的 12 处 let 链报 `E0658`。独立小工程用相同版本和特性锁定 SQLite 依赖，11 个包的版本和校验值与双锁一致。`libsqlite3-sys` 完成编译，`rusqlite 0.40.0` 因七处 `cfg_select!` 编译失败。查看的 `rusqlite 0.39.0` 和 `0.38.0` 分别依赖更早的 `libsqlite3-sys 0.37` 和 `0.36` 系列。此切片采用已通过 1.96 验证的 SQLite 3.53.2 组合。`rust-version` 和 1.85 兼容性由中枢统一处理。

## 文件与执行边界

- 支持私有 `:memory:` 和可信本地目录中的普通文件。拒绝 URI、父目录跳转、UNC、设备名、可识别的链接和重解析点。文件打开使用 `NOFOLLOW` 并复核实际模式。加载 schema 前，通过 SQLite 已持有的文件句柄检查文件头并拒绝 WAL。Unix 新建权限为 `0600`，Windows 按父目录继承 ACL。写打开失败后可能留有新建的空文件。
- 应用用匿名 `?` 绑定外部值。SQLite 尾指针确认单条语句，应用语句使用 `SQLITE_PREPARE_NO_VTAB`，authorizer 在 prepare 和 step 期间拒绝未获准操作。连接开启 defensive、外键和内存临时存储，关闭可信 schema、触发器、视图、注释和双引号字符串。拒绝用户 PRAGMA、ATTACH 和扩展加载。
- 逻辑 prepare 持有模板和绑定，执行时重新准备。VM 与 ABI 检查请求归属。显式事务用内部保存点撤销部分执行的失败写入，SQLite 自动回滚后失效对应事务和语句。提交遇 `DB_BUSY` 且事务仍活动时可以重试提交。连接关闭或释放时回滚并撤销语句。查询一次物化并按列位置读取。SQLite progress handler 可协作中断，锁等待上限 250 ms。
- 27-DB-HOST 在 Rust 宿主接口提供私有内存/文件池、租约归还、目标与内存账本。SQLite 现已接入 pool_open、pool_attach、acquire、acquire_proxy、pool_borrow、pool_borrow_proxy、pool_return、pool_close 宿主面，用户保存点通过现有 tx_prepare/exec 通路提供受限包装并在事务内维护最多 8 层的栈顶状态。保存点包装沿用现有 intrinsic，因此 Xiao 侧使用受限名称包装，不新增研究稿中的令牌 intrinsic。连接打开和执行会观测 SQLite C 堆、页缓存、语句状态与 journal sidecar，并把增长计入请求账本。ABI 1.26、intrinsic 179–209 和强中断 VFS 入口保持不变。文件受信目录与同步 I/O 边界见 [27-DB-HOST 契约](27-db-host-contract.md)。

## 本地验证命令

从仓库根目录用 Rust 1.96 和目标平台的本机 C 工具链运行。原生测试另需 PATH 上的 LLVM 工具。

```powershell
cargo check --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --features db-sqlite -j 2
cargo check --manifest-path tests/benchmarks/Cargo.toml --locked --offline --features db-sqlite --target-dir core/rust/target -j 2
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-runtime-sqlite --features db-sqlite --lib -j 2
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --features db-sqlite --test db_sqlite_tutorial -j 2
cargo build --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-runtime -p xiao-runtime-sqlite --features db-sqlite -j 2
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --features db-sqlite --test db_sqlite_tutorial -j 2 -- sqlite_native_golden --ignored --exact
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --test db_sqlite_tutorial -j 2
cargo clippy --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-runtime-db -p xiao-runtime-sqlite --features db-sqlite --all-targets --no-deps -j 2 -- -D warnings
bun run check:layout
bun run check:docs
bun run check:usedocs
bun run --cwd cli/ts typecheck
bun test cli/ts/src/commands/parser.test.ts cli/ts/src/commands/index.test.ts
```

## 实测结果

2026-12-30，Windows x64 MSVC，Rust 1.96.0、LLVM 23.1.7、Bun 1.4.5。

| 检查 | 结果 |
| --- | --- |
| 离线构建和锁文件 | driver 开启特性的 check 与 build、核心和 SQLite 静态库 build、benchmark 开关特性的 check 均通过。SQLite 依赖未进入默认 driver 依赖图。 |
| Rust 库测试 | SQLite 7 项，覆盖文件锁、事务、句柄与槽、边界和 SQLite 身份。字节码、LLVM、intrinsics、ABI 另 123 项通过，1 项既有三平台 C 布局探针忽略。 |
| 驱动和载体 | SQLite 4 项通过，覆盖两种导入名、VM、`.xiaoc` 与 `.xar` 删源回放，以及原生 O0/O3 的内存和文件库。原生映像无 SQLite 动态依赖，仅导入而无调用的程序不链接 SQLite 组件。关闭特性 1 项通过。 |
| 既有版本与 HTTP 回归 | 兼容性 2 项、HTTP VM 和归档 2 项通过，HTTP 原生回归保持忽略。B3 日志审计脚本的 9 项自检通过。 |
| CLI 与文档 | CLI 25 项通过，类型检查和三项文档、布局门禁通过。启用驱动的实际 CLI 跑通内存和文件夹具，缺权返回 `X06-RUNTIME-026`，拒绝时未创建文件。 |
| 静态检查 | 本批 Rust 文件的 rustfmt、两个 SQLite 相关 crate 的严格 Clippy、`git diff --check` 通过。 |

同日独立复审在 Windows x64 MSVC 验证了内存和文件库删源回放、缺位预检、ABI 请求授权、真实锁竞争与回滚。另用同批调试静态库和 B8 的增量归档拆分流程，运行了 SQLite 与 HTTP 联合 O0/O3 映像，并核对归档符号与 PE 导入表。Rust 1.85 问题在工作区和隔离依赖工程分别复现。

Linux、macOS、发布归档制作、完整 workspace 门禁和资源开销基线留待验证。UseDocs 仍登记为 `planned`，实现登记为 `draft`。
