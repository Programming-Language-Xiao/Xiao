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

2026-12-30 的独立复审在 Windows x64 MSVC 验证了内存和文件库删源回放、缺位预检、ABI 请求授权、真实锁竞争与回滚。另用同批调试静态库和 B8 的增量归档拆分流程，运行了 SQLite 与 HTTP 联合 O0/O3 映像，并核对归档符号与 PE 导入表。Rust 1.85 问题在工作区和隔离依赖工程分别复现。该日期的跨平台、workspace 和开销待办由下方 27-DB 证据矩阵继续更新。UseDocs 仍登记为 `planned`，实现登记为 `draft`。

## 27-DB-SQLITE verified-ready 证据收口

2027-01-02，本轮在 `codex/27-db-sqlite-ready`、基线 `e9325376` 完成 Windows x64 MSVC 和 WSL2 Ubuntu-26.04 x86_64 实测。Rust 为 `1.96.0`，SQLite 仍为锁定的 bundled `3.53.2`，cargo 命令使用独立 `target/sqlite-ready/` 目录。此证据矩阵对应 B3-1 批准的“证据齐全可升 verified”核验。

| 证据面 | Windows x64 MSVC | WSL2 Ubuntu-26.04 x86_64 | macOS arm64 |
| --- | --- | --- | --- |
| Rust `1.96.0` Runtime 与 SQLite `db-sqlite` staticlib | 隔离 feature-on build 通过 | Linux x86_64 `.a` 与 core `.a` 同目录构建通过 | 本机未运行。提供独立手动 workflow |
| 公共 `xiao-runtime-db` 与 SQLite all-features 库回归 | 公共层 21/21、SQLite 30/30 通过 | 公共层 21/21、SQLite 30/30 通过 | workflow 包含同一回归，尚无实测结果 |
| 默认关闭、disabled driver 与符号/依赖检查 | VM disabled 1/1。独立 COFF staticlib 无 `sqlite3_*` 符号，默认图无 SQLite crate | VM disabled 1/1。独立 ELF staticlib 无 `sqlite3_*` 符号，默认图无 SQLite crate | workflow 构建独立 feature-off target，再用平台 `nm` 与 `cargo tree` 检查 |
| VM 双导入、保存点、`.xiaoc` 与 `.xar` 删源回放 | `db_sqlite_tutorial` 的 7 项包括 native 均通过 | `db_sqlite_tutorial` 的 7 项包括 native 均通过 | workflow 在 macOS arm64 真机执行 |
| native SQLite O0/O3、核心单独导入 | memory、file、savepoint、两个导入名和核心单独导入均通过，归档检查为 Complete | memory、file、savepoint 和两个导入名均通过，归档检查为 Complete | workflow 在实际 arm64 runner 执行 O0/O3 |
| VFS 短读、journal 写/删除失败、C 分配失败、root cancel/deadline | SQLite 30/30 通过 | SQLite 30/30 通过 | workflow 的 SQLite 库测试包括故障注入 |

Windows host 的 `bun run check` 完整运行 `all`、workspace strict Clippy、core 和 benchmark 锁检查并通过。最终 `all` 报出 1,841 条非阻塞 `A0-COVERAGE-002` 代码文档警告，未报错误。`check:layout`、`check:docs`、`check:usedocs`、workspace fmt 与 `git diff --check` 分别通过。未另开一轮 WSL Bun 检查。

现存回归覆盖真实独占写锁、持锁等待的 drain、池容量、自等待、取消头票后的 FIFO、迟到租约隔离和池代次。新增覆盖每连接 SQLite C 分配器第一次分配失败、缓存和语句计数、statement finalize 前后的采样与额度回收、512 轮绑定/回滚压力、8 层保存点、栈顶顺序、未释放提交、事务回滚清空和线程取消延迟。新增 VFS 只在测试时注册并转发真实文件操作。它针对主库短读、journal 写入与删除返回一次性错误，不注册到产品默认 VFS。

账本把 `sqlite3_status64(SQLITE_STATUS_MEMORY_USED) - open_baseline`、`SQLITE_DBSTATUS_CACHE_USED`、`SQLITE_DBSTATUS_STMT_USED` 的较大值和受信数据库路径旁的 journal/WAL/SHM 文件长度合并采样。连接的句柄保持打开期间，对旁文件做 `symlink_metadata`。读不到、遇到链接、特殊文件或溢出时返回可诊断错误，不跳过计费。单次 prepare 释放前后、执行物化和结束处复采样后，SQLite 语句析构释放的观测额度可以归还。当前采样方式不能拦截所有 SQLite 内部短暂高水位。SQLite heap 计数是进程级值，同进程并发连接间不能精确归属。已审测的覆盖限于本表的本机回归和本地压力次数。

根截止与 VFS 的人为延迟读测试证明同步文件 I/O 返回后保留 `X09-DRIVER-002`，并丢弃半开连接。现有 progress handler 和 SQLite busy callback 也会传递取消和期限。VFS 的同步 `xOpen`、`xRead`、`xWrite` 与 `xSync` 还在内核等待时没有逐系统调用强制中断能力。延迟读用单独测试线程取消后解开，验证了可观测上限和后续状态，不代表不可中断 I/O 即时终止。文件路径代别在打开后、池复借时复核，替换文件用 SQLite 实际 Windows 句柄或 Unix 设备号/inode 比对。路径别名按已测的系统规范身份归并。本轮没有长时 soak 和真实敌对目录竞态测试。

### Windows 与 WSL 命令

每个绝对目标目录需在目标平台指定的 `target/sqlite-ready/<platform>` 下独立创建。WSL 在 Ubuntu-26.04 中用 `/root/.cargo/bin` 内的 Linux Rust `1.96.0` 执行同一组 Rust 命令，并将 `CARGO_HOME`、`CARGO_TARGET_DIR` 和 `TMPDIR` 分别设置到绝对 Linux 路径。第一次执行先用 `wsl -d Ubuntu-26.04 --exec rustc -vV` 确认 host 为 `x86_64-unknown-linux-gnu`，再运行 cargo；Windows native 日志作为 Linux 日志不得记作 WSL 证据。

实际命令采用以下 PowerShell 入口。`$PWD` 必须指向仓库根目录。Windows 与 WSL 分别指定 Cargo cache、build、临时目录，WSL 子进程用 Linux Rustup 指向 Linux GNU 工具链。

```powershell
$ready = Join-Path $PWD 'target/sqlite-ready'
$env:CARGO_HOME = Join-Path $ready 'win-cargo'
$env:CARGO_TARGET_DIR = Join-Path $ready 'win'
$env:TMP = Join-Path $ready 'win-temp'
$env:TEMP = $env:TMP
$env:RUSTUP_TOOLCHAIN = '1.96.0'
$env:CARGO_NET_OFFLINE = 'true'
$env:RUST_TEST_THREADS = '1'
cargo build --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime -p xiao-runtime-sqlite --features db-sqlite
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime-db --all-features --lib -- --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime-sqlite --all-features --lib -- --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-driver --features db-sqlite --test db_sqlite_tutorial -- --include-ignored --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-driver --no-default-features --test db_sqlite_tutorial -- --test-threads=1
cargo tree --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --no-default-features -e normal
cargo build --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime -p xiao-runtime-sqlite --no-default-features --target-dir "$ready/win-disabled"
llvm-nm --defined-only "$ready/win-disabled/debug/xiao_runtime_sqlite.lib"
cargo clippy --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime-db -p xiao-runtime-sqlite --all-features --all-targets --no-deps -- -D warnings
cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check
git diff --check
bun run check
$wslRoot = '/mnt/' + $PWD.Path.Substring(0, 1).ToLower() + $PWD.Path.Substring(2).Replace('\', '/')
wsl -d Ubuntu-26.04 --exec cp /root/.cargo/config.toml "$wslRoot/target/sqlite-ready/wsl-cargo/config.toml"
wsl -d Ubuntu-26.04 --exec cp -r /root/.cargo/registry/cache /root/.cargo/registry/index "$wslRoot/target/sqlite-ready/wsl-cargo/registry/"
$wslEnv = @('PATH=/root/.cargo/bin:/usr/local/bin:/usr/bin:/bin', 'RUSTUP_TOOLCHAIN=1.96.0', 'RUST_TEST_THREADS=1', "CARGO_HOME=$wslRoot/target/sqlite-ready/wsl-cargo", "CARGO_TARGET_DIR=$wslRoot/target/sqlite-ready/wsl", "TMPDIR=$wslRoot/target/sqlite-ready/wsl-temp", 'CARGO_NET_OFFLINE=true')
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo build --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime -p xiao-runtime-sqlite --features db-sqlite
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime-db --all-features --lib -- --test-threads=1
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime-sqlite --all-features --lib -- --test-threads=1
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-driver --features db-sqlite --test db_sqlite_tutorial -- --include-ignored --test-threads=1
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-driver --no-default-features --test db_sqlite_tutorial -- --test-threads=1
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo tree --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --no-default-features -e normal
wsl -d Ubuntu-26.04 --exec env @wslEnv cargo build --manifest-path core/rust/Cargo.toml --locked --offline -j 4 -p xiao-runtime -p xiao-runtime-sqlite --no-default-features --target-dir "$wslRoot/target/sqlite-ready/wsl-disabled"
wsl -d Ubuntu-26.04 --exec env @wslEnv llvm-nm --defined-only "$wslRoot/target/sqlite-ready/wsl-disabled/debug/libxiao_runtime_sqlite.a"
```

native 测试构建 `xiao-runtime` 与 `xiao-runtime-sqlite` staticlib 后运行 `sqlite_native_golden` ignored 用例。它实际做 O0/O3 的 memory、file、savepoint 和双导入程序，拒绝缺少的能力，删源码后重播 `.xiaoc` 与 `.xar`，比较标准输出和退出码，并验证有调用的程序链接静态 SQLite、只导入未调用 SQLite 的程序不选择组件。disabled 检查还需在全新的 feature-off target directory 实建空 SQLite staticlib，以 `llvm-nm` 或平台 `nm` 确认没有 `sqlite3_` 符号。`cargo tree` 检查默认 driver 图不含 SQLite crate。Windows 和 WSL 的残余验证日志见各自隔离 target 目录，失败的探索日志未覆盖为通过。

### macOS 手动回归

本工作树没有 macOS host。仓库增加 [macOS arm64 workflow](../../.github/workflows/db-sqlite-evidence-macos.yml)，通过 `workflow_dispatch` 用 macOS 15、Rust 1.96.0、Homebrew LLVM 21 运行相同的 bundled build、`xiao-runtime-db` 与 SQLite 库测试、feature-off target/依赖/符号检查、VM 双导入、保存点、`.xiaoc`/`.xar` 删源回放，再调用 ignored native 用例实际运行 O0/O3。workflow 上传每个验证命令的逐项日志。macOS 的 compiler 和 runtime 兼容性仍需实际排队运行并记录 run URL 与产物，workflow 源本身不算平台实测。

本机 Windows 与 WSL 回归、feature-off 依赖和全符号检查，以及 `bun run check` 均已收口。依据 B3-1 可提交中枢复核升级 `verified` 的证据。macOS 使用可复现手动 workflow 路径，macOS 运行记录仍待补入跨平台审查。长时 soak、敌对目录竞态、独立变更复审、Rust 1.85 最低版本、发布 C 宏配置与发行许可清单仍未验证。UseDocs 和 registry 保持 `planned`/`draft`。
