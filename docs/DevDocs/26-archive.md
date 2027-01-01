# 27-ARCHIVE-IMPL 归档首版实施

状态为 `verified`。macOS ARM64 实跑 artifact 已归档，独立复审和安全审阅已签收，星崽已批准升级。采用 D-ARCH-1 至 D-ARCH-7 的推荐。运行 ABI 固定为 1.26，标准库接口与 TAC/字节码沿用现有编码，`.xar` 索引沿用 1.1。 [契约](26-archive-contract.md) · [用法](../UseDocs/library/archive.md)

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

## 错误身份与限额冻结文本

以下错误码、消息身份与固定消息沿用既有实现，27 批未改动任何旧错误码；类别除两个资源项外均为 `Other`。资源项 `ARCHIVE_LIMIT_EXCEEDED` 与 `ARCHIVE_TIMEOUT` 为 `Resource`（`ResourceError` 族）。

| 错误码 | 消息身份 | 固定中文消息 | 触发 |
| --- | --- | --- | --- |
| `ARCHIVE_INVALID_ARGUMENT` | `runtime.archive_invalid_argument` | 归档调用参数无效 | 格式、方法、字节值、宿主路径参数或目录清单值非法 |
| `ARCHIVE_INVALID_PATH` | `runtime.archive_invalid_path` | 归档名称非法或无法表示 | USTAR 名称表示、UTF-8 或归档路径规则失败 |
| `ARCHIVE_NAME_CONFLICT` | `runtime.archive_name_conflict` | 归档条目名称冲突 | 显式路径重复、折叠后冲突或文件占据父路径 |
| `ARCHIVE_ENTRY_NOT_FOUND` | `runtime.archive_entry_not_found` | 不存在指定归档条目 | 规范名称查无条目 |
| `ARCHIVE_UNSUPPORTED` | `runtime.archive_unsupported` | 归档特征或文件类型不受支持 | 容器特征、压缩方式、额外字段或选中的条目类型超出范围 |
| `ARCHIVE_INVALID_DATA` | `runtime.archive_invalid_data` | 归档格式或记录不一致 | 头、目录区间或 raw 数据矛盾 |
| `ARCHIVE_TRUNCATED` | `runtime.archive_truncated` | 归档缺少必需数据 | 已识别记录或流终点缺少必需字节 |
| `ARCHIVE_TRAILING_DATA` | `runtime.archive_trailing_data` | 归档或条目有尾随数据 | 容器或 ZIP 成员有效结束后有额外字节 |
| `ARCHIVE_CHECKSUM_MISMATCH` | `runtime.archive_checksum_mismatch` | 归档校验和不符 | USTAR 头校验和或 ZIP 正文 CRC32 失败 |
| `ARCHIVE_LIMIT_EXCEEDED` | `runtime.archive_limit` | 归档操作的{资源名}超限 | 资源额度，`kind=Resource`，参数附加冻结资源名 |
| `ARCHIVE_TIMEOUT` | `runtime.archive_timeout` | 文件归档操作超时 | 文件本地 10 秒期限，`kind=Resource` |

资源名冻结文本及对应上限（等于上限允许；MiB = 1,048,576）：

| 资源名 | 内存模式 | 文件模式 | 备注 |
| --- | ---: | ---: | --- |
| 内存归档输入字节 | 1 MiB | — | `list_bytes`/`read_bytes` 输入数组 |
| 文件输入字节 | — | 128 MiB | 打开归档输入后的对象长度 |
| 归档或提取输出字节 | 1 MiB | 128 MiB（写出）/ 64 MiB（提取） | 写出归档总长；提取受单文件展开约束 |
| 单文件展开字节 | 1 MiB | 64 MiB | 声明长度与实产展开 |
| 整包展开字节 | 1 MiB | 256 MiB | 全部普通文件展开之和 |
| 归档条目数 | 4,096 | 4,096 | 读写两端显式条目 |
| 路径分量数 | 32 | 32 | 每个归档名 |
| 路径分量字节 | 255 | 255 | 规范化前后分别检查 |
| 归档名称字节 | 1,024 | 1,024 | 原名与规范名缓冲 |
| 原名称累计字节 | 2 MiB | 2 MiB | 全包原始 UTF-8 字节 |
| 规范名称累计字节 | 2 MiB | 2 MiB | 全包 NFC 后字节 |
| ZIP 中央目录 | 4 MiB | 4 MiB | 中央记录含名称、额外字段、注释 |
| ZIP 头额外字段字节 | 1,024 | 1,024 | 每本地头/中央头 |
| ZIP 头额外字段数 | 16 | 16 | 每本地头/中央头 TLV 项 |
| ZIP 累计额外字段字节 | 256 KiB | 256 KiB | 本地与中央合计 |
| ZIP 条目注释 | 1,024 | 1,024 | 中央目录条目注释 |
| ZIP EOCD 注释 | 4,096 | 4,096 | 整包注释；窗口 65,557 字节 |
| ZIP Deflate 展开比 | 1 MiB + 200 × packed | 同左 | 声明与实产共用 |
| ZIP 解码展开预算 | 单文件/整包/展开比最小值 | 同左 | 实产逐片检查 |
| 累计字节工作量 | 8 MiB | 512 MiB | 读、写、校验、压缩与展开 |
| 归档私有内存 | 128 MiB | 16 MiB | 单次调用实际持有预留 |
| 进程归档私有内存 | 256 MiB | 256 MiB | 所有并发归档调用共享 |
| 宿主路径字节 | 4,096 | 4,096 | 归档路径、源路径、目标与父目录 |

USTAR 另冻结 100 字节 `name`、155 字节 `prefix` 与 10 KiB 结束后整块零填充。动态类型、句柄归属、能力、根中断和受控分配复用既有身份（`X06-RUNTIME-002`、`X06-RUNTIME-010`、`X06-RUNTIME-026`、`X09-DRIVER-001`、`X09-DRIVER-002`、`X06-RUNTIME-011`）。宿主操作交付 `FS_EXISTS`、`FS_UNSUPPORTED` 或 `FS_IO_FAILED`；`FS_IO_FAILED` 只带固定操作名、脱敏后的平台原因与可选 `os_error`，操作名冻结为：打开归档目标父目录、排他创建归档暂存、清刷归档暂存、原子发布归档文件、清理归档暂存、打开归档输入、读取归档输入信息、读取归档输入、定位归档输入、检查归档输入长度、归档输入长度变化、写入归档暂存、定位归档输出、恢复归档输出位置。清理故障附在原错误上：普通错误在 `suppressed`，取消与截止进入 `InterruptedWithCleanup`，Fatal 主错误同时保留清理诊断的身份、消息与参数。

## 依赖与 Unicode 数据

静态 Runtime 直接使用双锁已存在的 `tar 0.4.46`（关闭默认特性，MIT OR Apache-2.0），传递到 `filetime 0.2.29`（MIT OR Apache-2.0）及 `libc 0.2.189`（MIT OR Apache-2.0）。沿 B6 使用 `flate2 1.1.10[rust_backend]`、`crc32fast 1.5.2[std]`（MIT OR Apache-2.0）和 `zlib-rs 0.6.9[rust-allocator]`（Zlib）。两份锁只给 `xiao-runtime` 增加 `tar` 依赖边。 [工作区锁](../../core/rust/Cargo.lock) · [基准锁](../../tests/benchmarks/Cargo.lock) · [B6 许可闭包](20o-b6-0-freeze.md#六依赖承载与版本)

[Unicode 生成器](../../tools/unicode/generate-archive.py) 固定 `UnicodeData.txt`、`CaseFolding.txt`、`DerivedNormalizationProps.txt` 的源摘要。生成的 82,750 字节表 SHA-256 为 `a6ceda588cdd530f25641f4e9ac802004cd057e142169926ac20d342925c0428`。 [Unicode License V3](../../core/rust/crates/xiao-runtime/src/archive/UNICODE-LICENSE.txt)

## 验证记录

Windows、WSL 和 macOS 均使用 Rust/Cargo 1.96.0。Windows x64 MSVC 使用 LLVM 23.1.7 和 Python 3.12.10。WSL Ubuntu 26.04 的 Linux x64 GNU 使用 LLVM 21.1.8 和 Python 3.14.4。macOS runner 使用 LLVM 21.1.8 和 Python 3.15.3。

Runtime 用例覆盖 USTAR、ZIP Store/Deflate、Python 双向互操作、1.5 MiB 展开流、路径和成员类型拒绝、校验与限额、取消后的暂存回收。Windows CLI 另跑了 64 MiB USTAR 写出和提取，内容摘要相同，超出一字节的源文件被拒绝且暂存已清理。驱动验证了 `.xar` 冷热缓存、删源后的 `.xar` 与独立 `.xiaoc` 回放、文件能力预检和 `.xiaoc` 依赖指纹失配。原生用例还核对了六个调用的保留、`filesystem` 元数据和生成器 34 的版本拒绝。 [Runtime 单测](../../core/rust/crates/xiao-runtime/src/archive/tests.rs) · [驱动测试](../../core/rust/crates/xiao-driver/tests/26_archive.rs) · [Python 夹具](../../tests/fixtures/docs/archive/README.md)

WSL 文件用例在 worktree 的临时挂载点内使用独立 mount namespace 和 tmpfs。先前在 WSL 的 Windows 挂载盘上，`renameat2(RENAME_NOREPLACE)` 返回 `EINVAL`，Runtime 交付 `FS_UNSUPPORTED` 并清理暂存。

### macOS ARM64 实跑

手动 workflow run `53137724913`、attempt `2` 在 head `4fbde493cb52d0ef8e8f23bbd24fa53ab53d6fd3` 上完成，artifact 名为 `archive-macos-53137724913-2`。原始文件、下载命令、SHA-256 清单和逐项交叉核对保存在 [macos-v1](assets/27-archive/macos-v1/README.md)。

| 检查 | 结果 |
| --- | --- |
| Runtime 归档筛选 | 45 项通过，0 失败，0 忽略 |
| 独立 RSS 与进程私有预算 | 64 MiB 成员、4 并发 × 4 MiB 和 256 MiB 共享预算均通过；独立读数总增量分别为 4,194,304、835,584 字节，预算用例拒绝部分申请 |
| `26_archive` | 5 项通过，0 失败，1 项常规轮忽略；显式 O0/O3 原生用例另有 1 项通过 |
| 归档静态组件 | codegen 组件测试 1 项通过 |
| Python 夹具重建 | 9/9 文件逐字节摘要一致 |
| release Runtime | 构建退出码 0 |

Runtime 日志中的 RSS 行与 `summary.json`、`checklist.json` 对账一致。独立进程峰值读数和 `ARCHIVE_LIMIT_EXCEEDED` 共享预算断言见 [RUN.md](assets/27-archive/macos-v1/RUN.md)。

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

门禁使用 Bun 1.4.5 和离线 Cargo 物料。两份 `Cargo.lock` 相对 `db62edad` 各只新增一行 `xiao-runtime → tar` 依赖边。双锁检查把预期内容载入 worktree 内的临时 Git 索引，两端 Cargo 检查前后的锁文件 SHA-256 一致。文档覆盖率为公共 API 100%（7,103/7,103），总体 90.25%（16,212/17,964）。`stdlib.archive` 现已在 registry 登记为 `verified`，登记路径及 DevDocs、UseDocs、stdlib 索引均已核对。 [模块登记](../module-registry.json) · [门禁脚本](../../package.json)

### 27-ARCHIVE-HARDENING 收口

#### 改动与修复

- **Fatal 清理诊断缺口**：`archive::host::staged` 在构建阶段返回 `Failure::Fatal` 时，暂存删除失败原先会被丢弃。现经 `operation_control::fatal_cleanup` 转换为 Fatal suppressed 诊断，与 `abi_data` 的拦截链共用同一转换函数；主错误身份、ABI 输出槽与已有暂存状态不变。回归覆盖普通错误、Fatal、取消三种主错误下的持续删除失败（两次尝试后保留诊断与残留）、打开后截断触发的真实短读、打开/写入/清刷/同步失败与根取消优先于宿主错误及本地期限。独立复审另修复 VM `data_intrinsics::invoke_data` 在并发 027 取消时未把清理诊断附回 `Fault::ConcurrencyCancelled` 的缺口（与 `fs_intrinsics` 对齐），并补映射回归。
- **限额与复合错误矩阵**：补齐两种模式的 `N-1/N/N+1`，新增 USTAR 内存与文件归档总长的 512 字节步进边界（含稀疏文件 128 MiB 输入与真实 128 MiB 写入）、Deflate 声明/实产展开、ZIP 中央目录、额外字段字节/项数/整包、注释、路径分量与名称累计、工作量与私有容量；复审补充宿主路径 4,096、ZIP 写端名称 1,024、USTAR 读取条目数 4,096 与不可压缩 Deflate 写端输出超限边界。复合错误矩阵覆盖结构、支持特征、路径/冲突、选择、raw Deflate、尺寸、CRC32、成员尾随与 USTAR 校验和/类型/截断的优先级，并在内存与文件入口各跑一次。
- **安全、属性与随机差分**：确定性变异每格式 256 轮（截断、位翻转、追加、纯噪声）核对内存与文件结果一致；固定种子清单往返属性覆盖 24 轮内存与 8 轮文件三种格式/方法；Unicode NFC 与完全默认折叠幂等及已知等价序列；路径穿越/设备名/控制字符/折叠冲突/特殊条目/宿主末段链接/父目录替换/已有目标/并发发布/取消与清理同时发生等回归。
- **静态组件与跨代载体**：新增归档六个 Runtime 符号到 `archive` 组件的映射与“已声明组件未观察到”拒绝测试；新增原生元数据要求校验（带 `filesystem` 能力的产物要求生成器 35 与 ABI 1.26，旧代/旧 ABI 报 `X17-XAR-007`，无文件系统能力的生成器 34 载体仍接受）；扩充载体的错误指纹矩阵（错误归档指纹、正确与错误指纹并存、缺能力声明均拒绝）。
- **Python 互操作扩展**：夹具新增空 USTAR/ZIP、嵌套目录与 USTAR `prefix/name` 拆分、Unicode、Store/Deflate 混合与额外字段/注释、仅 Store 样本；Runtime 测试读取全部夹具并核对内存/文件模式；Python `tarfile`/`zipfile` 反向核对 Runtime 的 USTAR 与 ZIP（嵌套、长前缀、Unicode、空目录/空文件、确定性重复写出）。
- **64 MiB RSS 与进程预算**：新增独立测量用例与子进程预算用例；测量方法、原始读数与增量见下表。
- **macOS 可复现入口**：新增 `.github/workflows/archive-macos.yml`（`macos-15` 手动触发）与 `tools/gates/archive_macos.py`，输出 `summary.json`、`checklist.json` 与逐项日志；未运行项在清单中记为 `not_run`，不伪造平台结果。run `53137724913` attempt `2` 已将全部通过项和原生 O0/O3 日志归档到 [macos-v1](assets/27-archive/macos-v1/README.md)。运行清单：版本与宿主身份、Runtime 归档筛选（含 RSS）、独立 RSS/进程预算、`26_archive`、归档静态组件测试、Python 夹具确定性重建、LLVM 可用时的 release Runtime 构建与 O0/O3 原生矩阵。工作流固定 Rust 1.96.0，先 `cargo fetch --locked` 再离线执行；脚本默认同样固定工具链。

#### 实测结果（Windows x64 MSVC）

环境：Rust/Cargo 1.96.0、Bun 1.4.5、Python 3.12.10（`XIAO_ARCHIVE_PYTHON`）、64 位 Windows 11。

| 命令 / 检查 | 结果 |
| --- | --- |
| `XIAO_ARCHIVE_PYTHON=... RUST_TEST_THREADS=4 cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-runtime --lib archive -- --include-ignored --nocapture` | 42 项通过，0 失败，测试耗时 12.55 s（复审补测后为 44 项，11.84 s） |
| `cargo test --offline --locked --manifest-path core/rust/Cargo.toml -j 4 -p xiao-driver --test 26_archive` | 5 项通过，1 项忽略（`archive_native_o0_o3` 需 LLVM 与 release Runtime），10.94 s |
| `cargo test --offline --locked ... -p xiao-codegen-llvm --lib -- --exact artifact::archive_tests::archive_runtime_symbols_map_and_missing_component_is_rejected` | 1 项通过 |
| `XIAO_25_WINDOWS_BASELINE_FIXTURES=<主仓库 entry-20261215 基线路径> cargo test --offline --locked ... -p xiao-driver --test label_fhook_baseline` | 2 项通过：生成器 35 逐字节基线（源码缓存键按宿主路径记录，隔离 worktree 需指向原夹具路径）与四份生成器 34 XAR 回放 |
| Python 夹具重建一致性（9 个文件） | 9/9 逐字节一致；既有 4 份夹具字节未变 |
| `bun run check` | 通过：all、workspace Clippy、双锁与 benchmark 锁检查，退出 0（见下方门禁表） |

独立进程 RSS 实测使用 OS 峰值驻留读数：Windows 为 `GetProcessMemoryInfo` 的 `PeakWorkingSetSize`，Linux 为 `/proc/self/status` 的 `VmHWM`（另测 `VmRSS` 当前值）；读数单位字节。64 MiB 用例在调试构建下用 Store 流式写出并提取（避免 Deflate 在 10 秒文件期限内超时），内容为固定种子 xorshift；并发用例 4 线程各自提取 4 MiB Deflate 成员（合计 16 MiB）。下表为每项在全新测试进程中的实测值：

| 用例 | Windows 峰值/增量 | WSL 峰值/增量 |
| --- | --- | --- |
| 64 MiB 成员 Store 写出并提取 | 基线 6,311,936 → 写出后 8,728,576 → 提取后 8,822,784；总增量 2,510,848（约 2.39 MiB）；用例 5,233 ms | 基线 6,922,240 → 写出后 12,259,328 → 提取后 12,312,576；总增量 5,390,336（约 5.14 MiB）；用例 4,115 ms |
| 4 并发 × 4 MiB Deflate 提取 | 基线峰值 9,158,656 → 10,039,296；增量 880,640（约 0.84 MiB）；提取耗时 477 ms | 基线峰值 12,566,528 → 13,627,392；增量 1,060,864（约 1.01 MiB）；提取耗时 398 ms |
| 进程私有预算 256 MiB | 2 次内存调用各预留 128 MiB 后，第三调用 1 字节被 `ARCHIVE_LIMIT_EXCEEDED`（`进程归档私有内存`）拒绝；16 次文件调用各 16 MiB 填满后第 17 次被拒绝；释放后可再预留 | 相同断言通过 |

并行跑全量归档套件时进程峰值会被先前的内存模式用例抬高（Windows 读到峰值 201,420,800，WSL 355,262,464，增量 0），因此上表只采用独立进程读数。两个用例均以增量不超过 32 MiB 作为守护断言；实际增量为 0.88–5.14 MiB，小于 64 MiB 成员本身。

#### WSL Linux x64 GNU 实测

环境：WSL Ubuntu 26.04、Rust/Cargo 1.96.0、LLVM 21.1.8、Python 3.14.4；测试临时目录 `/tmp` 为 tmpfs，`renameat2(RENAME_NOREPLACE)` 语义正常。

| 检查 | 结果 |
| --- | --- |
| `RUST_TEST_THREADS=4 cargo test --offline --locked ... -p xiao-runtime --lib archive -- --include-ignored --nocapture` | 43 项通过，0 失败（含 Linux 专属父目录替换发布用例），6.63 s（复审补测后为 45 项，5.95 s） |
| `RUST_TEST_THREADS=4 cargo test --offline --locked ... -p xiao-driver --test 26_archive` | 5 项通过，1 项忽略，12.23 s |
| `cargo test ... -p xiao-codegen-llvm --lib -- --exact artifact::archive_tests::archive_runtime_symbols_map_and_missing_component_is_rejected` | 1 项通过 |
| 独立进程 RSS / 预算 | 见上表；64 MiB 与并发用例均在 32 MiB 增量断言内 |
| Python 夹具重建一致性（Python 3.14.4） | 9/9 逐字节一致；与 Windows Python 3.12.10 产出相同摘要 |
| `python3 -B tools/gates/archive_macos.py --output <新目录> --skip-native --jobs 2`（输出在 worktree `core/rust/target/`，不入库） | 脚本可运行；已执行项全部 `passed`，isolated RSS 与夹具摘要写入 `summary.json`/`checklist.json`；native 两项记 `not_run`，整体 `incomplete` 且退出 1（符合不伪造平台结果的约定） |

WSL 未安装 Bun，因此 `bun run check` 只在 Windows 执行；WSL 以 Cargo 测试覆盖 Linux 专属实现。WSL 的 `archive_native_o0_o3` 本轮未重跑（沿用 Fix2 的 ELF 原生记录）。

#### 仓库门禁（27 收口）

| 命令 | 结果 |
| --- | --- |
| `CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=4 bun run check` | 退出 0：repo-check `all` 无错误（公共 API 覆盖 100%）；`cargo clippy --workspace --all-targets -- -D warnings` 通过（16.94 s）；`cargo check --workspace` 通过，`cargo check --manifest-path tests/benchmarks/Cargo.toml` 通过（9m44s）；`git diff --exit-code` 核对两份 `Cargo.lock` 无差异 |
| `bun run check:docs`、`bun run check:usedocs`、`bun run check:layout` | 各自退出 0，未发现 A0 规则问题 |
| `cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check` | 退出 0 |
| `git diff --check`（临时索引导入含未跟踪文件的 31 个变更路径） | 退出 0 |

说明：首次 `bun run check` 暴露新增测试中的 `clippy::needless_borrows_for_generic_args` 与 `vectors.rs` 结构字段缺文档；修正后重跑通过。

#### 安全审阅与独立复审签收

`27-archive-review --skip-native` 的 `accept_draft` 复核已关闭 Fatal 清理和 VM `027` 清理映射问题，复核了错误、限额、RSS、故障、跨代和安全边界。独立安全审阅由 Claude 子 Agent 完成，发现的一项产品缺陷已修复，没有未修复的高危或中危项。以下自查清单保留为实现过程记录。

自查覆盖：路径穿越与绝对/盘符/UNC/设备名/控制字符、重复与 NFC/完全默认折叠等价冲突、文件占据父目录、符号链接与 Windows 重解析点、目录/设备/FIFO/链接条目、ZIP EOCD 伪签名与重叠/空洞/越界区间、整数溢出与 32/64 位字段边界、截断尾随、Deflate 回溯/无效块/截断/尾随、zip bomb 与实产展开预算、展开比、无界分配（`try_reserve`/上限预检/固定栈 scratch）、`unwrap`/`expect`/`unreachable` 可达性、临时文件残留与原子不覆盖发布、错误文本泄露（固定消息与脱敏宿主错误，不回显原始名称/路径/自定义文本）。

- 发现并修复：Fatal 主错误丢失清理诊断（已在上方修复并回归）；测试代码自身的问题（非法字节转义、错误的 Fatal 常量、子进程输出检查位置）已修正。独立复审发现并修复 VM 并发 027 取消丢弃清理 suppressed 的缺陷，另修正了 macOS 工作流的 Rust 1.96.0 固定与 `cargo fetch --locked` 步骤、资源表中两处与实现不符的描述，并补充宿主路径/写端名称/USTAR 条目数/Deflate 写端超限边界；未发现其他产品安全缺陷。
- 未进行覆盖率引导模糊测试；现有随机/变异测试为固定种子、离线、确定性、耗时可控。独立复审没有发现新的未修复产品缺陷。
- 残余风险：`zlib-rs`/`miniz_oxide` 后端异常路径仅按受控样本验证；持久删除失败时暂存项可能残留（已附诊断，依赖宿主恢复）；文件期限在检查点观测、阻塞系统调用依赖宿主返回；macOS `renameatx_np` 与 APFS 语义已在本次 runner 实跑，但仍受宿主文件系统行为约束。

#### 三平台与 registry 状态

| 平台 | 本轮证据 | 状态 |
| --- | --- | --- |
| Windows x64 MSVC | 上述 Runtime 44 项、`26_archive` 5 项、静态组件测试、夹具 9/9、独立 RSS 与预算、门禁 | 已实跑通过 |
| Linux x64 GNU（WSL） | Runtime 45 项、`26_archive` 5 项、夹具 9/9、独立 RSS 与预算 | 已实跑通过 |
| macOS ARM64 | run `53137724913` attempt `2`，Runtime 45 项、`26_archive` 5 项、显式 O0/O3 1 项、codegen 1 项、夹具 9/9、独立 RSS 与预算 | 已实跑通过，[artifact 证据](assets/27-archive/macos-v1/README.md) |
| 独立安全审阅 | Claude 子 Agent 完成独立审阅，修复 1 项产品缺陷，无未修复高危/中危 | 已签收 |

结论：`docs/module-registry.json` 中 `stdlib.archive` 已登记为 `verified`。Windows 44、WSL 45、macOS 45 的 Runtime 证据、macOS 原生 O0/O3、静态组件、RSS 与夹具清单已入库，ARCHIVE 错误身份和资源限额冻结文本保持不变。未修改旧错误码、ABI 1.26、生成器 35、intrinsic 262–267 或历史证据字节。

## 剩余缺口

- 覆盖率引导 fuzz 和更大规模模糊测试不在本轮范围，现有变异与属性测试使用固定种子。
- 携带密码、HTTP 或数据库依赖指纹的历史载体矩阵、缺静态组件的跨代原生矩阵，以及后续批次的 `label_fhook_native` 原生冻结基线仍未补齐。
- `zlib-rs`/`miniz_oxide` 后端异常路径仅按受控样本验证。宿主持续拒绝删除时暂存项可能残留，文件期限只在检查点观测，阻塞系统调用的完成时机仍依赖宿主返回。
