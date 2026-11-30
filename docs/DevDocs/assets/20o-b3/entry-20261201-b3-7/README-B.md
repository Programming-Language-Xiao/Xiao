# B3-7B 模块登记与回滚回执

在入口 `c2a293447258fcd2b77f700512157fc9b928b0dc`（tree `174f876c137c100bb35ba7622e28610d450ca8cc`）静态对账。产品身份为生成器 28、归档索引 1.1、Runtime ABI 1.20、标准库接口 1。六模块的 12 条导入拼写归一为 6 个规范身份，16 个导出及签名与 B3-6A 一致。15 个包装器对应活动 intrinsic 49–63，`cli` 的一个导出由 Xiao 实现。六条登记的候选状态均为 `planned`。登记路径、逐导出数据和条件差分见机器回执。[收尾计划](../../../20o-b3-7-closeout-plan.md) · [模块登记](../../../../module-registry.json) · [registry-review.json](registry-review.json)

## 登记路径与入口

路径按字段逐项核对，`code` 18 项、`tests` 20 项、`usedocs` 10 项，含共享目标在两条登记中各计一次。表中以 `xiao-runtime/`、`xiao-vm/`、`xiao-driver/` 开头的路径位于 `core/rust/crates/`。`tests/fixtures/docs/<模块>` 均有 `tutorial.xiao` 和 `tutorial.stdout`，time、args、env、log 另有 `tutorial.input.json`。登记的单测文件有相应 Rust 模块挂载，集成测试文件均有实际测试函数，env 性能源文件有 `main` 入口。[登记原件](../../../../module-registry.json) · [夹具说明](../../../../../tests/fixtures/docs/README.md)

| 短路径 → 规范身份 | `code` | `tests` | `usedocs` |
| --- | --- | --- | --- |
| `std.time` → `stdlib.time` | 3 项。 `stdlib/time.xiao`、`xiao-runtime/src/time.rs`、`xiao-runtime/src/abi_time.rs` | 2 项。 `xiao-driver/tests/20o_b3_time_tutorial.rs`、`tests/fixtures/docs/time` | 2 项。[实现规划](../../../20o-b3-1-time-implementation-plan.md) · [0E 候选](../entry-20261124-b3-0e/tutorials/time.md) |
| `std.args` → `stdlib.args` | 2 项。 `stdlib/args.xiao`、`xiao-runtime/src/arguments.rs` | 2 项。 `xiao-driver/tests/20o_b3_args_cli.rs`、`tests/fixtures/docs/args` | 1 项。[0E 候选](../entry-20261124-b3-0e/tutorials/args.md) |
| `std.cli` → `stdlib.cli` | 1 项。 `stdlib/cli.xiao` | 2 项。 `xiao-driver/tests/20o_b3_args_cli.rs`、`tests/fixtures/docs/cli` | 1 项。[0E 候选](../entry-20261124-b3-0e/tutorials/cli.md) |
| `std.fs` → `stdlib.fs` | 3 项。 `stdlib/fs.xiao`、`xiao-runtime/src/filesystem.rs`、`xiao-runtime/src/abi_fs.rs` | 3 项。 `xiao-driver/tests/20o_b3_fs_tutorial.rs`、`xiao-runtime/src/filesystem_tests.rs`、`tests/fixtures/docs/fs` | 1 项。[0E 候选](../entry-20261124-b3-0e/tutorials/fs.md) |
| `std.env` → `stdlib.env` | 4 项。 `stdlib/env.xiao`、`xiao-runtime/src/environment.rs`、`xiao-runtime/src/abi_env.rs`、`xiao-driver/src/bin/b3_env_performance.rs` | 4 项。 `xiao-driver/tests/20o_b3_env.rs`、`xiao-driver/tests/20o_b3_env_tutorial.rs`、`xiao-runtime/src/abi_env_tests.rs`、`tests/fixtures/docs/env` | 2 项。[实现规划](../../../20o-b3-4-env-implementation-plan.md) · [0E 候选](../entry-20261124-b3-0e/tutorials/env.md) |
| `std.log` → `stdlib.log` | 5 项。 `stdlib/log.xiao`、`xiao-runtime/src/log.rs`、`xiao-vm/src/semantics/log_intrinsics.rs`、`xiao-runtime/src/abi_log.rs`、`xiao-runtime/src/abi_log_stdout.rs` | 7 项。 `xiao-runtime/src/log_tests.rs`、`xiao-vm/src/semantics/log_intrinsics_tests.rs`、`xiao-driver/tests/20o_b3_log_vm.rs`、`xiao-runtime/src/abi_log_tests.rs`、`xiao-driver/tests/20o_b3_log_native.rs`、`xiao-driver/tests/20o_b3_log_tutorial.rs`、`tests/fixtures/docs/log` | 3 项。[实现规划](../../../20o-b3-5-log-implementation-plan.md) · [0E 候选](../entry-20261124-b3-0e/tutorials/log.md) · [B3-5C](../entry-20261128-b3-5/REPORT-C.md) |

`20o_b3_args_cli` 的共享入口仍可定位到 `both_import_paths_match_the_vm_tutorials` 和受控原生的 `native::args_cli_matches_native_goldens_and_boundaries`。fs 同一测试目标保留 A 批顶层精确入口及历史的 `native::fs_tutorial_matches_native_golden`。登记单测和集成测试的代表入口逐文件记在机器回执的 `registered_test_entries`。[共享目标](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_args_cli.rs) · [fs 目标](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_fs_tutorial.rs) · [机器回执](registry-review.json)

## 16 个导出与最小能力

签名和包装转发对照 B3-6A 与当前 `stdlib/*.xiao`，效果和能力对照 B3-6B/D 与 intrinsic 声明。`0x00` 表示入口无宿主授权要求。教程的 `print` 所需 `stdout` 另计入下方教程矩阵。[B3-6A 导出](../entry-20261130-b3-6/README-A.md) · [B3-6B 类型与效果](../entry-20261130-b3-6/README-B.md) · [B3-6D 授权](../entry-20261130-b3-6/README-D.md) · [intrinsic 声明](../../../../../core/rust/crates/xiao-intrinsics/intrinsics.json)

| 规范导出 | 签名 | intrinsic | 效果 | 能力 |
| --- | --- | --- | --- | --- |
| `stdlib.time.utc_now` | `(str unit) -> int` | 49 `os_time_utc_now` | 读 UTC 墙钟 | `clock 0x02` |
| `stdlib.time.monotonic` | `(str unit) -> int` | 50 `os_time_monotonic` | 读单调钟 | `clock 0x02` |
| `stdlib.time.format_utc` | `(int unix_time, str unit) -> str` | 51 `os_time_format_utc` | 分配 UTC 字符串 | `0x00` |
| `stdlib.time.sleep` | `(int duration, str unit) -> none` | 52 `os_time_sleep` | 可取消等待 | `clock 0x02` |
| `stdlib.args.program_name` | `() -> str` | 53 `os_args_program_name` | 读取并交付程序名 | `process 0x04` |
| `stdlib.args.argv` | `() -> [str]` | 54 `os_args_argv` | 读取并交付拥有的参数数组 | `process 0x04` |
| `stdlib.cli.split_terminator` | `([str] values) -> [[str]]`，返回型推导 | 无 | 构造新外层数组和两组新数组 | `0x00` |
| `stdlib.fs.write_text` | `(str path, str text, bool overwrite) -> none` | 55 `os_fs_write_text` | 原子提交目标目录项 | `filesystem 0x01` |
| `stdlib.fs.list_dir` | `(str path) -> [str]` | 56 `os_fs_list_dir` | 枚举并分配排序后的直接子项名称 | `filesystem 0x01` |
| `stdlib.fs.remove` | `(str path) -> none` | 57 `os_fs_remove` | 删除单个目录项 | `filesystem 0x01` |
| `stdlib.fs.rename` | `(str source, str destination, bool overwrite) -> none` | 58 `os_fs_rename` | 显式控制覆盖并移动目录项 | `filesystem 0x01` |
| `stdlib.fs.metadata` | `(str path) -> dict<str, int>` | 59 `os_fs_metadata` | 读取末段并分配元数据字典 | `filesystem 0x01` |
| `stdlib.env.get` | `(str name) -> [str]` | 60 `os_env_get` | 查快照并返回零项或一项数组 | `environment 0x80` |
| `stdlib.env.set` | `(str name, str value) -> none` | 61 `os_env_set` | 写运行快照 | `environment 0x80` |
| `stdlib.env.unset` | `(str name) -> bool` | 62 `os_env_unset` | 删运行快照条目并返回是否存在 | `environment 0x80` |
| `stdlib.log.write` | `(str level, str message, str target) -> none` | 63 `os_log_write` | 读钟、交付并刷新一条 stdout 记录 | `clock + stdout 0x22` |

当前加载器将两种前缀归一为 `stdlib.`。B3-6A 双路径普通包对照中，官方导入只加载一个规范模块，普通包 `std` 的同名模块无初始化事件，`carrier` 独立包导出可用，普通包占用 `stdlib` 根报 `X05-MODULE-003`。两条路径缺模块、缺导出和坏别名分别报 `X05-MODULE-004`、`X05-MODULE-005`、`X02-TYPE-001`，均退出 1、零用户输出。限定成员缺失沿用 FIX-A 的现行前端 `X05-MODULE-005`，退出 1、零用户输出。[加载器](../../../../../core/rust/crates/xiao-standard-library/src/lib.rs) · [B3-6A 移除与隔离](../entry-20261130-b3-6/README-A.md) · [FIX-A](../entry-20261130-b3-6/README-FIX-A.md)

B3-6A 对已编译 VM 分别移除加载器、模块和导出，诊断为 `X06-RUNTIME-012`。缺官方函数体的克隆 IR 在原生静态降低时返回 `CodegenError::Unsupported`，含规范名及导入区间。真实归档缺官方模块报 `X17-XAR-008`、退出 2，恢复后回放同一归档成功。[B3-6A 原始输出](../entry-20261130-b3-6/logs/a/carrier-attempt9.stdout.log)

## 错误与限额

公开源码确定签名，B3-6B/D 提供直接调用、动态类型、最小授权与运行控制对照，模块限额由 0B/0C 冻结契约和当前实现补足。教程已明示的能力、数值和错误码与对应来源一致。各数值上限均包含边界值，教程省略项见本页发现项。[0B 契约](../entry-20261123-b3-0b/contract-draft.md) · [0C 契约](../entry-20261123-b3-0c/contract-draft.md) · [B3-6D](../entry-20261130-b3-6/README-D.md)

| 模块 | 错误身份 | 限额及边界 |
| --- | --- | --- |
| `time` | `X06-RUNTIME-012` 非法单位、负时长、格式域或时钟失败，`X06-RUNTIME-009` 表示溢出，`X06-RUNTIME-011` 受控分配失败，`X06-RUNTIME-026` 取钟/等待缺授权，`TIME_SLEEP_LIMIT_EXCEEDED` 超时长 | 单位 `ms`/`ns`。sleep ≤60 秒，即 60,000 ms 或 60,000,000,000 ns。毫秒格式域 −62,135,596,800,000 至 253,402,300,799,999，纳秒为有符号 64 位全域，输出分别 24/30 字节。[时间实现](../../../../../core/rust/crates/xiao-runtime/src/time.rs) |
| `args` | `X09-DRIVER-004` 非法原生编码或 NUL，`X09-DRIVER-005` 快照超限，均执行前退出 2。读取缺授权为 `X06-RUNTIME-026`，受控分配失败为 `X06-RUNTIME-011` | argv ≤1,024 项，程序名和每项各 ≤4,096 UTF-8 字节，程序名与 argv 合计 ≤65,536 字节。[参数实现](../../../../../core/rust/crates/xiao-runtime/src/arguments.rs) |
| `cli` | `X04-TYPE-002` 静态调用签名，`X06-RUNTIME-002` 动态类型，`CLI_LIMIT_EXCEEDED` 输入超限，`X06-RUNTIME-011` 受控分配失败 | 输入 ≤1,024 项、单项 ≤4,096 UTF-8 字节、合计 ≤65,536 字节。返回两组，有首个分隔符时移除 1 项，两组总字节至多输入字节数。[分组实现](../../../../../stdlib/cli.xiao) |
| `fs` | `X06-RUNTIME-026` 缺授权，`X06-RUNTIME-012` 非法路径或原生名称编码，`X06-RUNTIME-009` 文件时间/尺寸溢出，`X06-RUNTIME-011` 受控分配失败。另有 `FS_LIMIT_EXCEEDED`、`FS_EXISTS`、`FS_UNSUPPORTED`、`FS_IO_FAILED`、`FS_TIMEOUT` | 每路径 ≤4,096 UTF-8 字节，写入 ≤8 MiB，枚举 ≤1,024 项、每项 ≤4,096 UTF-8 字节、合计 ≤65,536 字节。操作期限 10 秒。[文件系统实现](../../../../../core/rust/crates/xiao-runtime/src/filesystem.rs) |
| `env` | `X09-DRIVER-006` 快照非法，`X09-DRIVER-007` 快照超限，均执行前退出 2。`X06-RUNTIME-026` 缺授权，`X06-RUNTIME-012` 非法名称或值，`X06-RUNTIME-011` 受控分配失败，`ENV_LIMIT_EXCEEDED` 更新超限并保留旧值 | `environment` 为 bit 7。每运行 ≤1,024 对，名 ≤256 UTF-8 字节，值 ≤65,536 字节，名和值合计 ≤1 MiB。[环境实现](../../../../../core/rust/crates/xiao-runtime/src/environment.rs) |
| `log` | `X06-RUNTIME-026` 缺授权，`X06-RUNTIME-012` 非法级别/目标/消息或宿主时钟失败，`X06-RUNTIME-009` 溢出，`X06-RUNTIME-011` 受控分配失败。另有 `LOG_LIMIT_EXCEEDED`、`LOG_OUTPUT_FAILED`、`LOG_TIMEOUT` | 消息 ≤4,096 UTF-8 字节，单条编码 ≤4,128 字节，每运行 ≤1,024 次交付、累计编码 ≤1 MiB。操作期限 10 秒。开始交付后失败计入配额，并保留已写前缀。[日志实现](../../../../../core/rust/crates/xiao-runtime/src/log.rs) |

直接调用静态拒绝为 `X04-TYPE-002`，14 个有参导出的动态错型为 `X06-RUNTIME-002`。默认掩码 `0x7F`、已知掩码 `0xFF`，未知位报 `X11-PROTOCOL-002`。根取消/运行截止分属 `X09-DRIVER-001/002`，独立任务取消沿 `X06-RUNTIME-027` 交付，归档服务取消结束为 `X11-PROTOCOL-005`。[B3-6B](../entry-20261130-b3-6/README-B.md) · [B3-6D](../entry-20261130-b3-6/README-D.md)

## A 教程矩阵与升级资格

六页以 `planned` 登记在各自 front matter，规范模块和历史阶段与 registry 相符。六对源码/输出块与产品夹具逐字相等。源码、长路径派生、输出及适用输入均匹配 0E 冻结摘要，六页和 A 的 25 项受测文件摘要也相符。A 的实测身份保留 `f634e819` 基线及当时工作树。Windows 本机和 Ubuntu WSL2 每个精确入口均记录 1 通过、0 失败、0 忽略，四个已配置 CI 作业的归档 run/job/attempt 仍为空。[A 回执](README-A.md) · [教程矩阵](tutorials.json) · [受测身份](source.json) · [CI 凭据](ci.json)

| 教程 | Cargo 目标 | VM / 受控原生精确名 | 黄金 / 教程能力 | Windows 本机 | Ubuntu WSL2 | macOS |
| --- | --- | --- | --- | --- | --- | --- |
| [time](../../../../UseDocs/library/time.md) | `20o_b3_time_tutorial` | `time_tutorial_matches_vm_golden` / `time_tutorial_matches_native_golden` | 80 字节 / `0x22` | VM 2、COFF 4 | VM 2、ELF 4 | 待执行 |
| [args](../../../../UseDocs/library/args.md) | `20o_b3_args_tutorial` | `args_tutorial_matches_vm_golden` / `args_tutorial_matches_native_golden` | 54 字节 / `0x24` | VM 2、COFF 4 | VM 2、ELF 4 | 待执行 |
| [cli](../../../../UseDocs/library/cli.md) | `20o_b3_cli_tutorial` | `cli_tutorial_matches_vm_golden` / `cli_tutorial_matches_native_golden` | 58 字节 / `0x20` | VM 2、COFF 4 | VM 2、ELF 4 | 待执行 |
| [fs](../../../../UseDocs/library/fs.md) | `20o_b3_fs_tutorial` | `fs_tutorial_matches_vm_golden` / `fs_tutorial_matches_native_golden` | 32 字节 / `0x21` | VM 2、COFF 4 | VM 2、ELF 4 | 待执行 |
| [env](../../../../UseDocs/library/env.md) | `20o_b3_env_tutorial` | `env_tutorial_matches_vm_golden` / `env_tutorial_matches_native_golden` | 55 字节 / `0xA0` | VM 2、COFF 4 | VM 2、ELF 4 | 待执行 |
| [log](../../../../UseDocs/library/log.md) | `20o_b3_log_tutorial` | `log_tutorial_matches_vm_golden` / `log_tutorial_matches_native_golden` | 103 字节 / `0x22` | VM 2、COFF 4 | VM 2、ELF 4 | 待执行 |

每端 time 另有 2 份边界产物，log 的时区补跑单列。args 使用 A 记录的实际原生启动路径预先派生 `program=` 首行，其余输出逐字取冻结黄金，最终三平台口径待中枢裁定并由 D 核对。[A 原件索引](archive-manifest.json) · [收尾计划](../../../20o-b3-7-closeout-plan.md)

- **A 教程矩阵**需补齐同候选三平台的实际作业身份、首败与复跑。每模块在每个平台取得 2 次 VM 导入执行和 4 次原生导入/档位执行，逐条退出 0，精确汇总恰好一条且计数为 1/0/0。对照源码、派生导入、黄金、输入、Runtime 与逐件产物。每件 Windows 必测产物的 PE 与同次链接 map 都绑定产品 COFF `Complete`，声明和观察组件相等，未分类符号为空。[A 回执](README-A.md) · [收尾计划](../../../20o-b3-7-closeout-plan.md)
- **C 必测**需取得当期 `platforms.json` 与原件。覆盖每模块单元、边界、资源/性能、授权和运行控制，以及类型/IR/TAC、源码 VM、删源 `.xiaoc`、真实 `.xar`、兼容与缓存、FIX-A、并发、受支持的原生 O0/O3 及平台产物。普通 release 每组合五个独立进程，复算中位数和峰值驻留增量，核对 VM ≤10 s、原生各档 ≤2 s、峰值驻留增量 ≤64 MiB、适用翻倍比 ≤3。补齐 B1 20/20、18/18、四路双精确入口、28/28 守卫与独立审计。本批入口尚无当期 C 回执。[C 必测规划](../../../20o-b3-7-closeout-plan.md) · [载体入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_carrier.rs)
- **D 复核**需绑定提交、tree、标准库根、锁、工作流、工具、夹具和 Runtime，复算 A/C 原件并核对 B 差分。按冻结必测范围裁定受限项与 args 原生程序名口径。逐模块确认登记、教程和证据可达，再在同一状态候选执行既有工作区与维护门禁，复核最终状态快照、自反例及 B4 交接。[收尾计划](../../../20o-b3-7-closeout-plan.md) · [状态门禁范式](../../../20o-b1-closeout.md)

B3-6 三项受限交接随 D 复核。能力预检在源码 VM/`.xiaoc` 调用时交付 `X06-RUNTIME-026`，可捕获且未捕获退出 3，已提交效果保留。`.xar` 索引预检同码退出 2、零用户事件。动态间接调用可接纳额外位置参数、未知关键字和重复绑定，缺参报 `X06-RUNTIME-001`、退出 3。六模块并发的同源原生保留 `Unsupported` 和跳过凭据，B3-6 补证的三平台 VM 有其原受测身份。D 按必测归属核对每行，涉及尚未完成的语言或后端能力时保留相应缺口。[能力预检](../entry-20261130-b3-6/README-FIX-A.md) · [动态绑定](../entry-20261130-b3-6/README-B.md) · [并发补证](../entry-20261130-b3-6/README-E.md)

## 状态候选与模块专项撤回条件

| 模块 | 当前 → 本轮候选 | D 审定后的条件差分 | C 专项准入及撤回触发 |
| --- | --- | --- | --- |
| `stdlib.time` | `planned → planned` | `planned → verified`，阶段从 `20O-B3-1` 追加 `20O-B3-7` | UTC 和单调精度/回退、格式域、零授权格式化、sleep 0/1 ns/1 ms/60 s/越界、取消顺序与一次清理。真实等待 1/10/100 ms 各五个样本，取消中位数 ≤100 ms、最大 ≤1 s。任一时钟、错误、等待或黄金失配即撤回。 |
| `stdlib.args` | `planned → planned` | `planned → verified`，阶段从 `20O-B3-2` 追加 `20O-B3-7` | 核对 `process`、程序名与 argv 分离、Windows 引号/空项、严格原生编码、同运行子任务快照共享、跨运行隔离、004/005 和限额。启动路径或 argv 错绑、二次拆引号、有损解码、快照或限额失配即撤回。 |
| `stdlib.cli` | `planned → planned` | `planned → verified`，阶段从 `20O-B3-2` 追加 `20O-B3-7` | 核对首个分隔符、空输入及首/中/尾/无分隔符、后续分隔符、空项/重复/NUL、两组新容器和输入输出预算。形状、分组或限额漂移，或出现宿主能力或新增 intrinsic 依赖即撤回。 |
| `stdlib.fs` | `planned → planned` | `planned → verified`，阶段从 `20O-B3-3` 追加 `20O-B3-7` | 核对 `filesystem`、与 `stdlib.os` 分工、cwd 和宿主权限、排他重命名、同目录原子提交及故障清理。覆盖、符号链接、原子性或清理失配，或对外声称提供未交付的受限模式即撤回。 |
| `stdlib.env` | `planned → planned` | `planned → verified`，阶段从 `20O-B3-4` 追加 `20O-B3-7` | 核对 bit 7、授权快照和宿主隔离、空值/缺失、Windows 名称大小写、严格编码、并发可见性、配额与提交前控制。授权、隔离、编码或配额失配，或对外声明越出预检裁定即撤回。 |
| `stdlib.log` | `planned → planned` | `planned → verified`，阶段从 `20O-B3-5` 追加 `20O-B3-7` | 核对双能力、UTC 毫秒、stdout 记录与刷新、短写/断管、运行级配额、控制边界及后端并发范围。授权、记录、已写前缀、配额或性能失配，或声称的并发超出实测即撤回。 |

条件差分以 D 资格审定为入口，在同一候选同步 registry 和正式教程的状态，registry 与教程均沿用历史阶段并追加 `/20O-B3-7`。候选列出补入六个正式教程路径和两个独立精确测试路径的登记项。C 的各模块冻结负载、证据要求和专项触发条件见机器回执。[状态候选](registry-review.json) · [收尾计划](../../../20o-b3-7-closeout-plan.md)

## 共同回滚条件与动作

1. 冻结必测失败、缺证或不可验证，或者提交/tree、版本、Runtime、黄金、工具或同次链接 map 摘要错绑，撤回本轮状态差分。状态与教程错配、门禁失败及模块专项撤回条件同样适用。
2. 若后续已应用条件差分，按入口 `c2a29344` 逐字段撤回该差分涉及的状态、阶段和新增登记路径，同步恢复对应教程 front matter 到入口值。全批必测有缺项时，按计划第八节以六模块 `planned` 快照交付受限回执。
3. 保留原件、首败和每次复跑，逐条附上实际平台、后端和档位、阻塞、归属及复跑命令。补证或产品修正后在新固定身份复验受影响行，由 D 重核资格及状态候选门禁。[收尾计划](../../../20o-b3-7-closeout-plan.md)

## 发现项

- **`usedocs` 登记滞后。** 六份 `docs/UseDocs/library/<module>.md` 草稿已存在，六条登记共 10 个 `usedocs` 路径仍全在 DevDocs。按门禁谓词，单独升 registry 状态会触发 `A0-DOCS-002`，因为缺少直接或通过目录指向的已验证 UseDocs 页面。[模块登记](../../../../module-registry.json) · [文档门禁](../../../../../tools/repo-check/src/docs.ts)
- **`tests` 登记滞后。** args、cli 仍登记共享目标，A 新增的两个独立 Cargo 目标及其各自 VM/原生精确名均存在，尚未加入各自 `tests`。其余四个模块已登记现行精确目标。[args 入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_args_tutorial.rs) · [cli 入口](../../../../../core/rust/crates/xiao-driver/tests/20o_b3_cli_tutorial.rs)
- **签名覆盖。** fs 五项、env 三项、log 一项均出现在教程示例，页面未完整列出这九项的形参和返回型。对账采用源码与 B3-6A 的签名，示例中调用用法与签名相符。[fs 草稿](../../../../UseDocs/library/fs.md) · [env 草稿](../../../../UseDocs/library/env.md) · [log 草稿](../../../../UseDocs/library/log.md) · [B3-6A 导出表](../entry-20261130-b3-6/README-A.md)
- **log 错误与限额覆盖。** 草稿写明消息上限 4,096 字节及次数/累计字节超限报 `LOG_LIMIT_EXCEEDED`，未明确消息超长同样使用该码，也未列单条编码上限 4,128 字节及 `LOG_TIMEOUT` 的 10 秒期限。[log 草稿](../../../../UseDocs/library/log.md) · [日志实现](../../../../../core/rust/crates/xiao-runtime/src/log.rs) · [B3-5B 边界](../entry-20261128-b3-5/REPORT-B.md)

## 本批验证

| 命令 | 退出码 |
| --- | ---: |
| `bun tools/repo-check/src/cli.ts docs` | 0 |
| `bun tools/repo-check/src/cli.ts layout` | 0 |
| `cmd /c git diff --check` | 0 |
