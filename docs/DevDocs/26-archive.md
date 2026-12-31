# 27-ARCHIVE-IMPL 归档首版实施

状态为 `draft`。采用 D-ARCH-1 至 D-ARCH-7 的推荐。运行 ABI 固定为 1.26，标准库接口与 TAC/字节码沿用现有编码，`.xar` 索引沿用 1.1。 [契约](26-archive-contract.md) · [用法](../UseDocs/library/archive.md)

## 接线与兼容

| Intrinsic | 入口 | 效果 | 能力 |
| --- | --- | --- | --- |
| 262 | `list_bytes` | 分配 | 0 |
| 263 | `read_bytes` | 分配 | 0 |
| 264 | `write_bytes` | 分配 | 0 |
| 265 | `list_file` | 读文件系统、分配 | `filesystem` |
| 266 | `extract_file` | 读写文件系统、分配 | `filesystem` |
| 267 | `write_file` | 读写文件系统、分配 | `filesystem` |

生成器从 34 升至 35。新调用和 COFF 组件改变可达 Native 降低及工具链指纹。归档文件入口与原生包装共用既有 `filesystem` 授权位，内存编解码沿 B6 的纯计算能力。VM 与原生走同一 Runtime 内核。便携载体登记可达 `stdlib.archive`、intrinsic 表摘要、生成器及依赖摘要。档案载体与原生元数据使用已有的失配通道。

## 容器与宿主文件

- USTAR 从原始头校验八进制、校验和、`prefix/name`、数据区、填充及两个结束块。写端复用 `tar::Header`，按规范名称排序并使用固定模式和时间。
- ZIP 校验 EOCD、中央目录、本地记录的连续区间和带或不带签名的描述符。允许时间戳 TLV `0x5455`。Store 复制或 raw Deflate 展开后核对选中条目 CRC32，写端使用确定性 DOS 时间并回填本地头。
- 路径按固定 Unicode 16.0.0 NFC 和完全默认大小写折叠检查，按父路径检测目录、文件与别名冲突。查找用区分大小写的规范名称。原始名称字段的 UTF-8 和 USTAR NUL 填充在规范化前核对。
- 文件操作使用打开的普通文件句柄读数据，检查末段链接或重解析点与可观察的长度变化。Linux 使用 `openat`、`renameat2(RENAME_NOREPLACE)`，macOS 使用 `openat`、`renameatx_np(RENAME_EXCL)`。Windows 使用目录句柄相对 `NtCreateFile` 排他暂存，通过暂存文件句柄和目标目录句柄执行 `FileRenameInformation`，`ReplaceIfExists=0`。创建、发布和清理锚定同一已打开的父目录。调用方负责父目录控制和源文件稳定。 [Runtime 源码](../../core/rust/crates/xiao-runtime/src/archive/README.md)

## 固定预算

| 项目 | 内存模式 | 文件模式 |
| --- | ---: | ---: |
| 归档输入或输出 | 1 MiB | 128 MiB |
| 单个普通文件展开 | 1 MiB | 64 MiB |
| 整包展开 | 1 MiB | 256 MiB |
| 累计字节工作量 | 8 MiB | 512 MiB |
| 调用私有预算 | 128 MiB | 16 MiB |
| 截止 | 根运行控制 | 10 秒与更早的根期限 |

两种模式最多 4,096 项，路径 32 分量、每分量 255 字节、全名 1,024 字节，原名与规范名分别累计限 2 MiB。USTAR 另限 100 字节名称、155 字节前缀、10 KiB 结束后整块零填充。ZIP 中央目录限 4 MiB，额外字段每头 1 KiB、16 项、整包 256 KiB，注释限 EOCD 4 KiB、单条目 1 KiB。Deflate 展开上限按 `1 MiB + 200 × 压缩字节`，固定 6 级写入。输入与输出切片各至多 4 KiB。固定 scratch 中至多多探测一字节以判定输出限额。

进程归档新增私有预算 256 MiB。缓冲、索引、值槽与字符串标量索引按申请前的容量和扩容并存期预留，申请后复核实际容量。固定栈 scratch、宿主路径转换与 ABI 壳预留 256 KiB，活动编码器预留 1 MiB、解码器预留 128 KiB。磁盘暂存使用对应输出限额。在受控检查点观察根取消、根截止与文件期限，最终发布是文件写调用的提交点。

## 草案错误身份

| 身份 | 触发 |
| --- | --- |
| `ARCHIVE_INVALID_ARGUMENT` | 格式、方法、字节值、宿主路径参数或目录清单值非法 |
| `ARCHIVE_INVALID_PATH` | USTAR 名称表示、UTF-8 或归档路径规则失败 |
| `ARCHIVE_NAME_CONFLICT` | 显式路径重复、折叠后冲突或文件占据父路径 |
| `ARCHIVE_ENTRY_NOT_FOUND` | 规范名称查无条目 |
| `ARCHIVE_UNSUPPORTED` | 容器特征、压缩方式、额外字段或选中的条目类型超出范围 |
| `ARCHIVE_INVALID_DATA` | 头、目录区间或 raw 数据矛盾 |
| `ARCHIVE_TRUNCATED` | 已识别记录或流终点缺少必需字节 |
| `ARCHIVE_TRAILING_DATA` | 容器或 ZIP 成员有效结束后有额外字节 |
| `ARCHIVE_CHECKSUM_MISMATCH` | USTAR 头校验和或 ZIP 正文 CRC32 失败 |
| `ARCHIVE_LIMIT_EXCEEDED` | 资源额度，类别 `ResourceError` |
| `ARCHIVE_TIMEOUT` | 文件本地期限，类别 `ResourceError` |

动态类型、句柄归属、能力、根中断和受控分配复用既有身份。宿主操作交付 `FS_EXISTS`、`FS_UNSUPPORTED` 或 `FS_IO_FAILED`，清理故障附在原错误上。错误名与顺序继续作为草案等待冻结审阅。

## 依赖与 Unicode 数据

静态 Runtime 直接使用双锁已存在的 `tar 0.4.46`（关闭默认特性，MIT OR Apache-2.0），传递到 `filetime 0.2.29`（MIT OR Apache-2.0）及 `libc 0.2.189`（MIT OR Apache-2.0）。沿 B6 使用 `flate2 1.1.10[rust_backend]`、`crc32fast 1.5.2[std]`（MIT OR Apache-2.0）和 `zlib-rs 0.6.9[rust-allocator]`（Zlib）。两份锁只给 `xiao-runtime` 增加 `tar` 依赖边。 [工作区锁](../../core/rust/Cargo.lock) · [基准锁](../../tests/benchmarks/Cargo.lock) · [B6 许可闭包](20o-b6-0-freeze.md#六依赖承载与版本)

[Unicode 生成器](../../tools/unicode/generate-archive.py) 固定 `UnicodeData.txt`、`CaseFolding.txt`、`DerivedNormalizationProps.txt` 的源摘要。生成的 82,750 字节表 SHA-256 为 `a6ceda588cdd530f25641f4e9ac802004cd057e142169926ac20d342925c0428`。 [Unicode License V3](../../core/rust/crates/xiao-runtime/src/archive/UNICODE-LICENSE.txt)

## 验证记录

两平台均使用 Rust/Cargo 1.96.0。Windows x64 MSVC 使用 LLVM 23.1.7 和 Python 3.12.10。WSL Ubuntu 26.04 的 Linux x64 GNU 使用 LLVM 21.1.8 和 Python 3.14.4。

Runtime 用例覆盖 USTAR、ZIP Store/Deflate、Python 双向互操作、1.5 MiB 展开流、路径和成员类型拒绝、校验与限额、取消后的暂存回收。Windows CLI 另跑了 64 MiB USTAR 写出和提取，内容摘要相同，超出一字节的源文件被拒绝且暂存已清理。驱动验证了 `.xar` 冷热缓存、删源后的 `.xar` 与独立 `.xiaoc` 回放、文件能力预检和 `.xiaoc` 依赖指纹失配。原生用例还核对了六个调用的保留、`filesystem` 元数据和生成器 34 的版本拒绝。 [Runtime 单测](../../core/rust/crates/xiao-runtime/src/archive/tests.rs) · [驱动测试](../../core/rust/crates/xiao-driver/tests/26_archive.rs) · [Python 夹具](../../tests/fixtures/docs/archive/README.md)

WSL 文件用例在 worktree 的临时挂载点内使用独立 mount namespace 和 tmpfs。先前在 WSL 的 Windows 挂载盘上，`renameat2(RENAME_NOREPLACE)` 返回 `EINVAL`，Runtime 交付 `FS_UNSUPPORTED` 并清理暂存。

测试命令在仓库根执行。Runtime 测试设定 `XIAO_ARCHIVE_PYTHON`，驱动原生测试使用本机 LLVM 和本批 release Runtime，由 `XIAO_RUNTIME_LIBRARY` 指定静态库。

~~~text
cargo build --offline --locked --manifest-path core/rust/Cargo.toml -j 4 --release -p xiao-runtime
cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-runtime --lib archive -- --include-ignored
cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test 26_archive -- --include-ignored
cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test label_fhook_baseline --test artifact_size_regression
bun --no-install cli/ts/src/main.ts run tests/fixtures/docs/archive/tutorial.xiao
llvm-nm --defined-only --extern-only --format=posix <runtime-library>
~~~

复审在两平台使用 `archive` 筛选，覆盖 Runtime 容器测试和 C ABI 测试。静态符号以 `xiao_runtime_archive_` 为前缀，后缀与上方六个入口逐项对应。存量回归另跑 `cargo test --offline --locked --manifest-path core/rust/Cargo.toml -p xiao-intrinsics -p xiao-runtime-abi -p xiao-xar --lib`，共 48 项通过，1 项既有跨目标 C ABI 布局测试按默认配置忽略。

### 复审返工 Fix2

#### USTAR 头校验和计账

固定 512 字节头读取计入 512 字节工作量。校验和字段八字节的数字格式读取计入一次，其余 504 字节参加字节和扫描，各计一次。校验和字段求和时按 USTAR 规范视为空格值，因此不重复扫描或重复计入原字段字节。一个空文件条目和两个结束块构成的最小样本总工作量为 2,051 字节。限额 2,050 拒绝，2,051 与 2,052 接受。另有损坏校验和数字边界检查。

#### 原生 Fatal 的清理附属诊断

ABI 错误桥按既有错误链顺序，把暂存删除错误身份和固定操作字段转换为 Fatal suppressed 诊断，根取消或截止仍是主错误并保留 `X09-DRIVER-001` 或 `X09-DRIVER-002`。清理诊断保留 `FS_IO_FAILED`、消息身份、固定操作名和脱敏后的平台错误类别或编号，不含暂存名、源与目标路径或宿主自定义错误文字。故障注入测试让首次删除失败，再由 Stage 析构成功回收，核对报告、旧输出槽、目录项计数和随后成功的同目标提取。

#### 生成器 35 冻结基线

追加的生成器 35 基线清单逐一记录 18 个文件的字节数及 SHA-256。Windows 比较读取历史固定路径的源码夹具，隔离 worktree 可用 `XIAO_25_WINDOWS_BASELINE_FIXTURES` 仅指定该源码路径。合流时与 `27-yaml-native-fix` 统一此路径覆盖。Linux 固定使用 `/tmp/xiao-25-default-off-baseline/{plain,table}-project/main.xiao`。macOS 手动 runner 读取独立的生成器 35 冻结证据，缺少证据时记录 `not_run`。常规测试严格比较冻结字节。 [新基线与捕获说明](assets/25-label-fhook/entry-20261231/b1-baseline-gen35/README.md)

两个平台按 Rust 1.96.0 分别捕获。WSL 使用 Ubuntu 26.04、LLVM 21.1.8 与 Python 3.14.4。Windows 使用 x64 MSVC、LLVM 23.1.7 与 Python 3.12.10。捕获命令运行离线锁定工作区，`capture.log` 记录命令与固定输入。

plain/table 的八份公共产物及两份源码夹具与生成器 34 基线逐字节一致。四份缓存索引的差异限于 `request_key` 与 `codegen_version`。两平台的 `plain.xar` 和 `table.xar` 仍为 1,489 和 1,722 字节。四份 XAR 的差异限于 `META-INF/xiao/index.pb` 的字段 17 `generator_version` 及其在 ZIP 本地头和中央目录中的 CRC32。内嵌 `.xiaoc` 与各自的缓存对象字节一致，SHA-256 匹配对象路径和缓存记录。旧清单中的 18 个文件已按原摘要核验。 [逐文件审计](assets/25-label-fhook/entry-20261231/b1-baseline-gen35/DIFF.md)

生成器版本进入全局缓存请求键及原生产物身份。生成器 34 的读取器会按版本上限拒绝生成器 35 的 XAR，包括普通无标程序。intrinsic 声明、Cargo.lock 和 Runtime 清单也进入密码、HTTP 和数据库的共享依赖指纹。本批改动会使携带旧指纹的载体在相应预检中遇到摘要失配。四份生成器 34 无标 XAR 已在两平台回放，这些组件的跨代实测仍待补齐。 [共享依赖指纹](../../core/rust/crates/xiao-codegen-llvm/src/lib.rs)

#### Fix2 实测结果

| 检查 | Windows x64 MSVC | WSL Linux x64 GNU |
| --- | --- | --- |
| Runtime 归档筛选 | 15 项通过 | 16 项通过 |
| 原生取消与截止复合清理 | 两种根中断各保留一条脱敏 Fatal suppressed，输出槽未变，暂存回收，随后同目标提取通过 | 相同故障注入和回收结果通过 |
| `26_archive` | 5 项通过，含 VM 与双导入原生 O0/O3，COFF 组件验证为 Complete | 5 项通过，同一矩阵，ELF 组件验证为 Complete |
| `label_fhook_baseline` | 生成器 35 逐字节比较与四份生成器 34 XAR 回放通过 | 同样 2 项通过 |
| `artifact_size_regression` | 2 项通过 | 2 项通过 |
| 发布静态库 | MSVC `.lib` 六个 `xiao_runtime_archive_*` 符号各定义一次 | ELF `.a` 六个对应符号各定义一次 |
| CLI 教程 | Bun 1.4.5 退出码 0，stdout 与黄金逐字节一致 | 独立 Linux Bun 1.4.5 退出码 0，stdout 与黄金逐字节一致 |

两平台使用相应的 `xiao-core` 执行 CLI 教程。stdout 的 SHA-256 为 `ab3e1a34c15ff5a927a736b029750cc2ee2f4710557f217e114155180c4f7dea`。macOS 手动 runner 的本地契约测试通过 3 项。 [复合故障测试](../../core/rust/crates/xiao-runtime/src/abi_env_tests.rs) · [基线比较](../../core/rust/crates/xiao-driver/tests/label_fhook_baseline.rs)

### 仓库门禁

| 命令 | 结果 |
| --- | --- |
| `bun run check` | Windows 与 WSL 通过 all、workspace Clippy 和双锁检查 |
| `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout` | Windows 与 WSL 各自退出 0 |
| `cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check` | Windows 与 WSL 退出 0 |
| `git diff --check` | 退出 0，另用临时索引覆盖含未跟踪文件的全部 101 个变更路径 |

门禁使用 Bun 1.4.5 和离线 Cargo 物料。两份 `Cargo.lock` 相对 `db62edad` 各只新增一行 `xiao-runtime → tar` 依赖边。双锁检查把预期内容载入 worktree 内的临时 Git 索引，两端 Cargo 检查前后的锁文件 SHA-256 一致。文档覆盖率为公共 API 100%（7,103/7,103），总体 90.25%（16,212/17,964）。`stdlib.archive` 在 registry 中登记为 `draft`，登记路径及 DevDocs、UseDocs、stdlib 索引均已核对。 [模块登记](../module-registry.json) · [门禁脚本](../../package.json)

## 待验证

- macOS ARM64 的构建、文件发布语义、VM/原生矩阵与独立的生成器 35 冻结产物。
- 独立安全审阅、完整畸形样本与复合损坏的错误优先级、Unicode 官方规范化测试集及各限额的临界值。复审用 Python 3.14.4 对所有 Unicode 标量和 100,000 个固定种子的组合序列比对了 NFC 与完全默认折叠。
- 64 MiB 文件的峰值 RSS、并发调用的内存峰值、系统调用等待时间及持续宿主故障。已注入一次暂存删除失败并验证重试成功，宿主持续拒绝删除时仍可能留下暂存项。文件期限在检查点观测，依赖宿主系统调用返回。
- 携带密码、HTTP 或数据库依赖指纹的历史载体、缺静态组件的矩阵，以及后续批次的 `label_fhook_native` 原生冻结基线。
