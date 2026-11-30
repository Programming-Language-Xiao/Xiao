# 20O-B3-6. 六模块承载与双路径规划

> **状态（2026-12-01）**　`b3_6_planned=true`、`b3_6_started=true`、`b3_6_passed=true`（附受限交接）。B3-6A～E 与 FIX-A 均已提交，维护回归 `46474359633`/`46484796826` 三平台载体入口与原生原件齐备，工作区 `46484796898` 成功。受限交接三项：源码 VM 与 `.xiaoc` 的能力预检差异、动态间接调用绑定（语言批裁定）、含并发调用的程序无原生同源对照（原生后端既有边界）。教程与 registry 仍为 `planned`，公共收口留待 B3-7。[B3-6E 回执](assets/20o-b3/entry-20261130-b3-6/README-E.md) · [B3 总规划](20o-b3-host-libraries-plan.md)

## 一、入口与前置

B3-5E 已记录 `b3_5_passed=true`，入口产品身份为生成器 **28**、归档索引 **1.1**、Runtime ABI **1.20**、标准库接口 **1**。日志性能 CI 受测提交为 `160fbdcd`，maintenance run `46334812493` 和 workspace run `46334812499` 均通过，`dd59675d` 补记收口门禁的 22C 首败与重跑。规划时 HEAD 为 `e674b96e`，包含其后的 22C 边界释放事件修复。实施入口应由调度中枢固定完整提交和 tree，并将前批证据按实际受测身份引用。[B3-5A 基线](assets/20o-b3/entry-20261128-b3-5/README.md) · [B3-5B Runtime/VM](assets/20o-b3/entry-20261128-b3-5/REPORT-B.md) · [B3-5C LLVM/归档](assets/20o-b3/entry-20261128-b3-5/REPORT-C.md) · [B3-5D 平台与边界](assets/20o-b3/entry-20261128-b3-5/REPORT-D.md) · [B3-5E 收口](assets/20o-b3/entry-20261128-b3-5/REPORT-E.md) · [22C 后续修复](assets/22c-flake/entry-20261130-flake01/README.md)

以 B3-0B/C 的裁定及契约确定公开面和错误行为，B3-0D 确定编号、能力与 ABI，B3-0E 确定双导入夹具。六模块已分别内部收口，各自的教程与 registry 状态均为 `planned`。[B3-0B 冻结回执](assets/20o-b3/entry-20261123-b3-0b/README.md) · [time/args/cli 契约](assets/20o-b3/entry-20261123-b3-0b/contract-draft.md) · [B3-0C 冻结回执](assets/20o-b3/entry-20261123-b3-0c/README.md) · [fs/env/log 契约](assets/20o-b3/entry-20261123-b3-0c/contract-draft.md) · [B3-0D 冻结表](assets/20o-b3/entry-20261124-b3-0d/freeze-table.json) · [B3-0E 夹具清单](assets/20o-b3/entry-20261124-b3-0e/tutorials.json) · [模块登记](../module-registry.json)

| 模块 | 冻结导出与 intrinsic | 已有内部收口证据 |
| --- | --- | --- |
| `time` | `utc_now` 49、`monotonic` 50、`format_utc` 51、`sleep` 52 | B3-1，`8d1c09f0` 的 UTC、单调钟、可取消 sleep 和三平台产物。[源码](../../stdlib/time.xiao) · [回执](assets/20o-b3/entry-20261124-b3-1/README.md) |
| `args` | `program_name` 53、`argv` 54 | B3-2，`879ce625` 的严格 argv 解码、运行快照、子任务共享与三入口回放。[源码](../../stdlib/args.xiao) · [回执](assets/20o-b3/entry-20261125-b3-2-final/README.md) |
| `cli` | `split_terminator`，纯 Xiao，推导返回 `[[str]]` | B3-2，`879ce625` 的首次 `--` 分组、返回容器、限额及 VM/O0/O3。[源码](../../stdlib/cli.xiao) · [回执](assets/20o-b3/entry-20261125-b3-2-final/README.md) |
| `fs` | `write_text` 55、`list_dir` 56、`remove` 57、`rename` 58、`metadata` 59 | B3-3，`4e480ebe` 初验、`2460e75f` 排他重命名复验。普通宿主路径操作归 fs，句柄和进程归 os，受限模式延期。[源码](../../stdlib/fs.xiao) · [收口](assets/20o-b3/entry-20261125-b3-3-final/README.md) · [修复复验](assets/20o-b3/entry-20261126-b3-3-rename-fix/README.md) |
| `env` | `get` 60、`set` 61、`unset` 62 | B3-4，`b3_4_passed=true`。FIX-B 的有界注入与 001/002 原生传播在 `1e42f501` 本地复跑，`18e7f4fa` 的 CI 完成三平台验收。[源码](../../stdlib/env.xiao) · [有界注入](assets/20o-b3/entry-20261127-b3-4/REPORT-FIX-B.md) · [本地复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN2.md) · [三平台](assets/20o-b3/entry-20261127-b3-4/REPORT-1E-CI.md) |
| `log` | `write` 63 | B3-5，通过固定 UTC 毫秒时钟、双能力、共享配额、输出失败与三平台发布档性能验收。[源码](../../stdlib/log.xiao) · [平台与边界](assets/20o-b3/entry-20261128-b3-5/REPORT-D.md) · [收口](assets/20o-b3/entry-20261128-b3-5/REPORT-E.md) |

现有双路径由 `canonical_module_identity` 把两种公开拼写解析到同一 `stdlib.<module>`。驱动加载官方源码，归档闭包记录规范身份。B3-6 沿用这三个入口，核对六模块共 **16 个导出**、**15 个已激活 B3 intrinsic**。已声明的 ID 1～63 均为 `active`，64～99 未分配，100 为墓碑。B1 七库是同一套加载、归档和生命周期接口的回归前置，完整清单见本文第四节。[身份归一](../../core/rust/crates/xiao-standard-library/src/lib.rs) · [驱动加载](../../core/rust/crates/xiao-driver/src/module_loader.rs) · [归档闭包](../../core/rust/crates/xiao-driver/src/archive_closure.rs) · [intrinsic 声明](../../core/rust/crates/xiao-intrinsics/intrinsics.json) · [B1 收口](20o-b1-closeout.md)

获授权后，先复核固定源码树、锁文件、冻结夹具、ABI/生成器/索引/接口常量及 B1 前置。每个平台用自己独占的任务根、Cargo target、工具链、Runtime、Xiao 缓存和输出目录。固定工具链以 Rust 1.96.0 锁定构建，记录实际 Clang、LLVM 和链接器身份。发布 Runtime 使用普通 release，固定时钟、分配失败等注入使用另建的 `test-failpoints` Runtime。fs 限定任务目录 cwd，argv/env 用合成输入和隔离进程，log 分开捕获 stdout 和 stderr。[B3-0A 入口](assets/20o-b3/entry-20261122-b3-0/README.md) · [B3-5D 构建与夹具身份](assets/20o-b3/entry-20261128-b3-5/REPORT-D.md)

## 二、实施批拆分

| 批次 | 范围 | 批内验证与产出 |
| --- | --- | --- |
| B3-6A 双路径、导出与移除 | 固定入口。以现有加载器对账两条公开路径、精确导出、缺模块/缺函数和普通包隔离。 | 执行第三节第 2 项。交付六模块导出表、双路径和隔离用例结果、基线身份及 B1 前置来源。[A 批回执](assets/20o-b3/entry-20261130-b3-6/README-A.md) |
| B3-6B 类型、IR 与 TAC | 在 A 的入口清单上核对位置/命名实参、静态与动态类型、返回形状、效果/能力、借读和所有权、调用区间及 intrinsic 编号。 | 执行第 1 项前端和字节码部分。交付同源 IR/TAC、双宽度往返、类型及编号拒绝回执。[B 批回执](assets/20o-b3/entry-20261130-b3-6/README-B.md) |
| B3-6C VM、LLVM 与归档 | 使用 B 的同源 IR，通过生产 VM、原生 LLVM、`.xiaoc` 和真实 `.xar`。核对依赖闭包、原生静态链接、产物验证和缓存身份。 | 执行第 1 项后端和归档部分、第 6 项的构建和平台差分。提交版本差分供中枢裁定，交付兼容矩阵、缓存日志及二进制、IR、map、产品验证回执。[C 批回执](assets/20o-b3/entry-20261130-b3-6/README-C.md) |
| B3-6D 能力、取消、超时与错误 | 复用各模块的 Runtime 和运行控制，聚焦跨入口传播、清理、无副作用拒绝及已提交内容的边界。 | 执行第 3 项。交付每个入口的正反例、错误与退出码、宿主状态和释放轨迹，关联 C 的产物身份。[D 批回执](assets/20o-b3/entry-20261130-b3-6/README-D.md) |
| B3-6E 并发值、B1 与收口 | 用已有 22 系列边界验证六模块结果值与运行上下文，汇总 B1 及三平台回归。 | 执行第 4～6 项。交付逐项对账、当期 CI 原件、只读审计、自反例和 B3-7 交接清单。[E 批回执](assets/20o-b3/entry-20261130-b3-6/README-E.md) |

[B3-6-FIX-A 修复回执](assets/20o-b3/entry-20261130-b3-6/README-FIX-A.md)

A 的导出和加载清单是 B 的输入。B 的类型和 IR/TAC 样本固定后，C 可并行准备三平台产物，D 可并行整理受控故障、VM 和 Runtime 用例。D 的原生结论须使用 C 的候选产物。E 的 B1 基线采集可在 A 固定基线后并行进行，最终四路回归与并发差分须绑定 C/D 完成后的同一候选树。各组并行使用独立目标目录。发现生成文本或索引结构差异时由 C 先取证，受影响产物的正式验收使用中枢裁定的版本。

## 三、B3-6 验收矩阵

下表按总规划 §B3-6 的 1～6 条排序。现有入口见后面的命令表和第四节。跨模块用例可合用一个驱动集成测试目标 `20o_b3_carrier`，表内同名条目是拟议入口，用于补齐现有专项覆盖不到的组合。Cargo 精确入口每次要求退出 0、唯一一条汇总且 **1 passed / 0 failed / 0 ignored**，并核对实际命中的名字。对照程序的 stdout、stderr、结构化诊断和进程退出码另行核对。[B3 总规划 §B3-6 与证据矩阵](20o-b3-host-libraries-plan.md)

| 条款 | 入口与执行 | 通过判据 |
| --- | --- | --- |
| 1 类型、IR、TAC、VM、LLVM、归档 | `carrier_types_ir_tac` 用 `FrontendCompiler` 编译，检查 IR 并经 `lower_program`、`verify_production` 和 `Leb128`/`FixedU16` 往返。`carrier_replays_xiaoc_and_xar` 用 `encode_xiaoc`、`build_archive` 及 `RunXiaoc`/`RunArchive`。同时复用 args/env 的回放、日志的双宽度及独立原生入口。[编译入口](../../core/rust/crates/xiao-driver/src/frontend.rs) · [生产验证](../../core/rust/crates/xiao-bytecode/src/verify.rs) · [归档构建](../../core/rust/crates/xiao-driver/src/archive.rs) | 16/16 入口签名、调用区间、求值/形参顺序、效果和能力匹配冻结契约。覆盖位置/命名实参、错误类型和缺失/重复/未知/多余参数的适用情形。TAC 的 15 个 intrinsic ID 和槽类型与 IR 一致，`cli` 使用语言数组通路。未知 64、墓碑 100 在执行前拒绝，用户输出和加载事件为零。每个模块的两条导入各做源码 VM、删应用源后 `.xiaoc` 和真实 `.xar` 回放，与独立黄金逐字相等。检查索引只登记所需的 `stdlib.*`，官方函数体通过宿主加载。更换合成 argv/env 输入后产物摘要一致。LLVM 输入与 VM 同源，验证 C ABI 符号、参数槽、所有权和实际链接。 |
| 2 双路径、导出、移除、普通包隔离 | `carrier_imports_exports_and_isolation` 复用官方加载器。VM/归档覆盖选择导入、模块限定与同一应用混用别名，原生使用现有静态选择导入。按 B1 用例在独立 `XIAO_STDLIB_ROOT` 及克隆 IR 上验证移除。[B1 测试范式](../../core/rust/crates/xiao-driver/tests/20o_b1_imp_contract.rs) · [既有原生导入边界](20o-b2-b4-4-dual-path-archive-plan.md) | 两条路径均解析到规范身份，同模块在混合导入的加载和归档依赖中各只记一次。导出集合恰好是第一节的 16 项。逐个移除模块（6/6）和导出（16/16），两条路径均应拒绝。VM 缺官方加载器或模块时沿既有诊断，LLVM 缺函数体时拒绝静态链接并带规范函数名与 span。普通包占用 `stdlib` 保留根应报 `X05-MODULE-003`。若普通包提供 `std` 同名路径或同名叶模块，两个官方导入都须保持官方绑定，普通包的非冲突路径按原规则解析。 |
| 3 能力、取消、超时与错误传播 | `carrier_capabilities_and_run_control` 与第三节专项入口。最小程序按公开入口核对能力，再用原生运行控制、VM、归档预检及受控 Runtime 故障对照。[运行请求](../../core/rust/crates/xiao-driver/src/protocol/request.rs) · [Runtime 能力位](../../core/rust/crates/xiao-intrinsics/src/lib.rs) | `filesystem=0x01`、`clock=0x02`、`process=0x04`、`stdout=0x20`、`environment=0x80`。格式化和纯 cli 无模块授权位。仅日志归档为 `0x22`，`0x00`、`0x02`、`0x20` 均拒绝，双缺位先报 clock。已知掩码 `0xFF`、旧默认 `0x7F`，未知位执行前拒绝。验证类型 002 → 权限 026 → 参数 012 → 预算 → 控制 → 宿主侧效应。独立核对运行取消 001、截止 002（程序退出 2）、子任务取消 027（原生未捕获退出 3）、模块期限与错误归属。边界与阈值见下表。 |
| 4 并发值承载 | `carrier_concurrency_value_boundaries`，配合 `22b_concurrency_wiring`、`22c_vm_concurrency`、`22d_llvm_concurrency`、`22e_release`。在同一父子运行及独立运行中校验现有承载。[22A-FIX 类型表](22a-fix-concurrency-freeze.md) · [22D 差分](22d-llvm-concurrency-differential.md) | 既有标量、`str` 及递归安全 tuple 可经 `spawn/join` 和 `submit/wait` 往返。覆盖 time 标量/字符串、args 程序名、cli 分组取出的字符串、fs 元数据取出的标量、env 删除布尔值，以及 log 调用的 `none`。原样传递或返回 `args.argv`、`cli.split_terminator`、`fs.list_dir`/`fs.metadata`、`env.get` 所产出的可变数组或字典必须被拒绝。普通句柄保持 031，非法边界编码保持 029。验证依既有契约跨任务共享的时钟基准、argv/env 视图和 log 配额，以及两个运行间的隔离。逐 transfer 对账逆序清理，实际持有的副本每个释放一次，排队取消时任务体执行次数为零。 |
| 5 B1 七库与守卫 | 按第四节运行 20 入口、18 资源测试、VM/原生双精确入口和四路守卫。 | 契约 20/20、资源 18/18，四条精确路径各 1/0/0，28/28 守卫由 4 条当期真实 Cargo 输出及 24 条派生负例构成。721 条 F10 保留原 run、产品和工具身份。 |
| 6 三平台 VM 与原生 | 在 Windows MSVC、Linux GNU、macOS arm64 逐一执行命令表。用 `FrontendNativeDriver::build` 构建并记录实际 Clang 优化档及产品验证结果。[原生驱动](../../core/rust/crates/xiao-driver/src/native.rs) · [维护工作流](../../.github/workflows/maintenance-regression.yml) | Windows `x86_64-pc-windows-msvc`、Linux `x86_64-unknown-linux-gnu`、macOS `aarch64-apple-darwin` 各有 VM、原生 O0、O3 证据。每平台双导入最低 12 个 VM、24 个原生正向运行组合，按冻结 UTF-8/LF 黄金逐字核对，退出 0、stderr 为空。另附各必测负例及其退出码和副作用。Windows 每份公共/发布原生二进制须由产品验证器给出 COFF `Complete`，声明组件等于观察组件、未分类 Runtime 符号为零。 |

### 模块边界与数值判据

限额均按冻结契约测试适用的上限内、恰好上限、首个超限。计数和 UTF-8 字节分开验证。用确定性输入验证字节输出和错误顺序，真实宿主等待另记录调度延迟。[time/args/cli 契约](assets/20o-b3/entry-20261123-b3-0b/contract-draft.md) · [fs/env/log 契约](assets/20o-b3/entry-20261123-b3-0c/contract-draft.md)

| 模块 | 边界与预期 |
| --- | --- |
| time | 受控时钟核对 Epoch 前舍入、UTC 24/30 字节及单调回拨钳制。sleep 覆盖 0、1 ns、1 ms、60 秒和越界，超过 60 秒为 `TIME_SLEEP_LIMIT_EXCEEDED`，负时长/非法单位为 012。取消优先于运行截止和自然完成，`finally` 恰好一次。真实宿主 1/10/100 ms 各 5 个独立样本，自然返回不早于期限，已收到取消标记起算的响应中位数 ≤100 ms、最大 ≤1 s。 |
| args | 快照 1,024 参数，程序名与单项各 4,096 字节，累计 65,536 字节。照原样保留空串、引号、反斜杠、顺序和重复项，Windows 原生参数只由宿主拆分一次。非法原生 Unicode 或 NUL 为 `X09-DRIVER-004`，超限为 `X09-DRIVER-005`，均在用户代码前退出 2。返回值修改与运行间隔离另作对照。 |
| cli | 1,024 项、单项 4,096、累计 65,536 字节。首个 `--` 恰好移除一次，覆盖首/中/末/无分隔符，保留后续分隔符、空项和合法 NUL，产出两个新数组。超限为 `CLI_LIMIT_EXCEEDED`，失败无半份结果。 |
| fs | 路径 4,096 字节、写入 8 MiB、枚举 1,024 项/单项 4,096/累计 65,536 字节。按 cwd、绝对路径、`..`、符号链接、权限及覆盖分别核对宿主差异。禁止覆盖的并发提交只允许一个成功，原子提交前失败保留旧项且清理暂存，清理失败随主错误报告。元数据只含 `kind/size/modified_ms`，枚举整份成功才交付且按 UTF-8 字节排序。验证 `FS_LIMIT_EXCEEDED`、`FS_EXISTS`、`FS_UNSUPPORTED`、`FS_IO_FAILED` 和 10 秒操作期限 `FS_TIMEOUT`。提交开始后观察实际提交结果。 |
| env | 1,024 对、名称 256、值 65,536、累计 1 MiB，原生注入原始载荷 6,299,650 字节。确认 `[]` 与 `[""]`、Windows 大小写等价、Linux/macOS 精确匹配、未授权时跳过宿主捕获，新增运行获得独立视图。非法/超限接纳为 `X09-DRIVER-006/007`、退出 2、零用户输出，运行内为 `ENV_LIMIT_EXCEEDED`。取消或截止发生在 set/unset 线性化前时，旧值与配额仍可读，宿主和 `std.os.spawn` 的环境继承沿旧契约。 |
| log | 四级、目标 stdout、时间戳固定 UTC 毫秒。拒绝消息里的 CR/LF/NUL 时零读钟、零输出。消息 4,096 字节、最长编码记录 4,128 字节、1,024 次交付尝试、编码总量 1 MiB。逐条串行交付并刷新，接纳失败零记账，开始交付后的短写/刷新失败保留已写字节和尝试计数。验证 `LOG_LIMIT_EXCEEDED`、`LOG_OUTPUT_FAILED`、10 秒操作期限 `LOG_TIMEOUT`，以及 CLI 转发错误的独立归属。 |

六个正向用例的黄金长度和能力掩码分别为 time 80 字节/`0x22`、args 54/`0x24`、cli 58/`0x20`、fs 32/`0x21`、env 55/`0xA0`、log 103/`0x22`。两种导入共用各模块的独立黄金，别名仅替换首个模块导入，复算夹具摘要并逐字比较。[冻结夹具与掩码](assets/20o-b3/entry-20261124-b3-0e/tutorials.json)

增加一个组合用例，让同一进程带合成 argv/env、受控时钟和独立 cwd 依次调用六模块。VM、原生 O0/O3 和删源后归档均按固定黄金与宿主状态核对。只使用上述五种能力，归档所需位应为 `0xA7`。提供 `0xA7` 时通过，给归档传旧默认 `0x7F` 应在入口前因缺 `environment` 报 026、退出 2、零用户代码输出。

fs/log 的操作期限从首次安全点起算，安全点依次检查取消、运行截止、操作期限。已进入不可中断的同步宿主调用时，在返回后检查，并登记实际阻塞限制。错误比对包含代码、调用 span、结构化原因、主错误和 suppressed、释放顺序及文件/快照/流的实际状态。并发值沿用 XCON v1 的 64 个参数、16 MiB 单值、64 MiB 整帧边界。调度可变的输出按夹具预先声明的可交换范围比对，释放按每条 transfer 的 `cleanup_order` 核对。[并发冻结契约](22a-concurrency-freeze.md) · [22C 修复与剩余风险](assets/22c-flake/entry-20261130-flake01/README.md)

B3-6 复核历史性能证据与受测身份。若候选触及某负载的执行路径，定向复测该负载。非等待负载按冻结口径预热一次，五个独立进程，采样批 ≥50 ms，校准目标 100 ms，重复增长 ≤16 倍、总重复数 ≤`2^24`。用未舍入样本复算中位数，VM ≤10 s、原生每档 ≤2 s、最大驻留增量 ≤64 MiB、适用翻倍比 ≤3。env 使用现有 `b3_env_performance`，log 使用现有发布档采样入口。六模块完整性能矩阵由 B3-7 对目标产品收齐。[env 发布档复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1D-RERUN.md) · [log 发布档采样命令](../../tools/gates/b3-log-performance.py) · [log 审计](../../tools/gates/b3-log-audit.py)

### 执行入口

从仓库根执行下列命令模板。将 `目标`、`入口` 换成表中实值，Cargo 特性参数放在分隔符 `--` 之前。原生行在 `--` 后增添 `--ignored`，同时设置对应宿主的 `XIAO_TARGET_TRIPLE`、`XIAO_CLANG`、`XIAO_LLVM_AS`、`XIAO_LLC`、`XIAO_RUNTIME_LIBRARY`。固定时钟 Runtime 用 `--features test-failpoints --target-dir` 在另一个目录构建，time 将 `XIAO_RUNTIME_LIBRARY` 指向固定档，log 通过 `XIAO_FIXED_RUNTIME_LIBRARY` 指定。发布 VM 的协议场景以普通 release `xiao-core` 复跑，另外记录集成测试使用的 Runtime 特性。[time 取证脚本](assets/20o-b3/entry-20261124-b3-1/run.py) · [env 发布 VM 回执](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN2.md) · [log 构建身份](assets/20o-b3/entry-20261128-b3-5/REPORT-D.md)

```text
cargo +1.96.0 build --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --release
cargo +1.96.0 build --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --release --bin xiao-core
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 目标 -- 入口 --exact --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 目标 -- 入口 --exact --ignored --nocapture
```

| 现有驱动测试目标 | VM、归档或运行控制入口 | 原生精确入口 |
| --- | --- | --- |
| [20o_b3_time_tutorial](../../core/rust/crates/xiao-driver/tests/20o_b3_time_tutorial.rs) | `time_tutorial_matches_vm_golden`、`time_vm_errors_and_child_clock_follow_the_frozen_contract`、`time_driver_control_interrupts_a_long_sleep`、`unknown_intrinsic_id_fails_before_execution` | `time_tutorial_matches_native_golden`，加 `--features time-native-test`。 |
| [20o_b3_args_cli](../../core/rust/crates/xiao-driver/tests/20o_b3_args_cli.rs) | `both_import_paths_match_the_vm_tutorials`、`protocol_replays_frozen_args_from_all_three_entries`、`protocol_rejects_invalid_and_oversized_arguments_without_echoing_them`、`args_snapshot_is_shared_with_children_and_scoped_to_one_run`、`cli_checks_static_and_dynamic_argument_types`、`cli_limits_count_and_utf8_bytes_before_grouping`、`cli_returns_two_fresh_groups_and_keeps_nul` | `native::args_cli_matches_native_goldens_and_boundaries`，加 `--features args-cli-native-test`，`XIAO_B3_1_NATIVE_ARTIFACT` 指向同平台生成器 23 原件。[源码](../../core/rust/crates/xiao-driver/tests/support/b3_args_cli_native.rs) |
| [20o_b3_fs_tutorial](../../core/rust/crates/xiao-driver/tests/20o_b3_fs_tutorial.rs) | `fs_tutorial_matches_vm_golden`、`fs_permission_and_validation_precede_host_access` | `native::fs_tutorial_matches_native_golden`，加 `--features fs-native-test`，`XIAO_B3_2_NATIVE_ARTIFACT` 指向同平台生成器 24 原件。[源码](../../core/rust/crates/xiao-driver/tests/support/b3_fs_native.rs) |
| [20o_b3_env_tutorial](../../core/rust/crates/xiao-driver/tests/20o_b3_env_tutorial.rs) | `env_tutorial_matches_vm_golden` | `env_tutorial_matches_native_golden` |
| [20o_b3_env](../../core/rust/crates/xiao-driver/tests/20o_b3_env.rs) | `vm_and_archive_keep_environment_as_a_run_input`、`vm_environment_is_shared_with_workers_and_uses_run_control`，再跑该目标的全部非忽略测试 | `native::native_env_o0_o3_matches_vm_and_owns_outputs`、`native::native_env_entry_resolves_host_and_explicit_inputs`、`native::native_env_preserves_legacy_marker_as_first_argument`、`native::native_env_driver_injects_snapshot_with_random_nonce`、`native::native_env_worker_shares_snapshot_and_cancels_like_vm`、`native::native_env_run_control_before_build_and_spawn`、`native::native_env_running_control_reaches_generated_code`、`native::native_env_run_control_preserves_set_and_unset_budgets`。[源码](../../core/rust/crates/xiao-driver/tests/support/b3_env_native.rs) |
| [20o_b3_log_tutorial](../../core/rust/crates/xiao-driver/tests/20o_b3_log_tutorial.rs) | `log_tutorial_matches_vm_golden` | `log_tutorial_matches_native_golden` |
| [20o_b3_log_vm](../../core/rust/crates/xiao-driver/tests/20o_b3_log_vm.rs) | `log_id_round_trips_through_both_widths_and_xiaoc`、`production_vm_checks_both_bits_and_keeps_the_intrinsic_call_span`、`driver_control_uses_cancellation_before_an_expired_run`、`child_writes_use_one_run_quota_and_capture_even_with_one_debug_event`、`table_drop_uses_the_same_log_output_and_catch_finally_keep_release_order` | |
| [20o_b3_log_native](../../core/rust/crates/xiao-driver/tests/20o_b3_log_native.rs) | `log_only_archive_requires_both_bits` | `log_native_enforces_each_bit_and_releases_inputs`、`log_native_tasks_share_run_quota`、`log_native_control_reaches_generated_code` |

并发回归执行 `22b_concurrency_wiring`、`22c_vm_concurrency` 整目标，同时分别精确执行 `22d_llvm_concurrency` 的 `native_concurrency_shared_c_layout_probe`、`native_concurrency_llvm_assembly_fixtures`、`native_concurrency_vm_native_differential_matches_from_same_ir` 及 `22e_release` 的 `public_native_concurrency_metadata_and_release_matrix`。已有 22C 排队取消保护保留原断言，重现时保留当次全量事件和 TAC 计划。[类型/IR 回归](../../core/rust/crates/xiao-driver/tests/22b_concurrency_wiring.rs) · [VM 并发回归](../../core/rust/crates/xiao-driver/tests/22c_vm_concurrency.rs) · [原生并发回归](../../core/rust/crates/xiao-driver/tests/22d_llvm_concurrency.rs) · [发布回归](../../core/rust/crates/xiao-driver/tests/22e_release.rs)

类型、IR/TAC、索引及 Runtime 专项用下列命令补验。无筛选的目标按失败 0 判定，并保存每组实际计数。Runtime 的 fs 竞争和提交前取消用例分别检查成功次数、目录项与暂存清理。[fs Runtime 回归](../../core/rust/crates/xiao-runtime/src/filesystem_tests.rs)

```text
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-types -p xiao-ir -p xiao-bytecode -p xiao-intrinsics
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-artifacts -p xiao-xar -p xiao-codegen-llvm
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib fs_atomic_no_replace_has_one_winner_and_no_staging_files -- --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-runtime --lib fs_write_precommit_cancel_and_deadline_clean_up -- --nocapture
```

Windows 验收逐件记录产品调用 `verify_artifact_with_link_evidence` 得到的 `Complete`。链接符号表或受信 map/PDB 观察需绑定本次实际 PE 摘要和链接输入，记录二进制、map/PDB、组件、工具链、Runtime、IR、实际编译档和命令。Linux/macOS 保存对应 ELF/Mach-O 组件回执及实际 CI 作业。策略来自 B3-0D，实际证据形式可沿用 B3-3 封存和 B3-5D 的逐件验证。[COFF 冻结政策](assets/20o-b3/entry-20261124-b3-0d/coff-policy.json) · [产品验证器](../../core/rust/crates/xiao-codegen-llvm/src/artifact.rs) · [B3-3 审计范式](assets/20o-b3/entry-20261125-b3-3-final/README.md) · [B3-5D 产物验证](assets/20o-b3/entry-20261128-b3-5/REPORT-D.md)

## 四、B1 回归清单

### 20 个产品入口

逐项对比作为独立签名矩阵的 `CALL_CONTRACTS` 与活跃表 `PRODUCTS`。两个精确入口共用 `case_names()`，另外运行 `aliases` 和 `string-index` 两个辅助样例。历史 B1-CLOSE 记录资源为 17 项，当前资源目标为 18 项，含 `url_decoding_resets_utf8_state_between_escaped_codepoints`，B3-0A 已按 18 项登记。[B1 冻结契约](20o-b1-freeze-draft.md) · [独立签名表](../../core/rust/crates/xiao-driver/tests/20o_b1_imp_contract.rs) · [活跃表](../../core/rust/crates/xiao-driver/tests/support/b1_imp.rs) · [B1 CLOSE](20o-b1-closeout.md) · [B3-0A 实测计数](assets/20o-b3/entry-20261122-b3-0/entry.json)

| 模块 | 逐项入口 | 产品源码 |
| --- | --- | --- |
| math | 1 `abs`、2 `min`、3 `max`、4 `clamp`、5 `gcd`、6 `pow` | [math.xiao](../../stdlib/math.xiao) |
| statistics | 7 `sum`、8 `min`、9 `max` | [statistics.xiao](../../stdlib/statistics.xiao) |
| fmt | 10 `pad_left`、11 `pad_right`、12 `format_int` | [fmt.xiao](../../stdlib/fmt.xiao) |
| hex | 13 `encode`、14 `decode` | [hex.xiao](../../stdlib/hex.xiao) |
| base64 | 15 `encode`、16 `decode` | [base64.xiao](../../stdlib/base64.xiao) |
| url | 17 `encode_component`、18 `decode_component` | [url.xiao](../../stdlib/url.xiao) |
| csv | 19 `parse_record`、20 `format_record` | [csv.xiao](../../stdlib/csv.xiao) |

### 18 项资源回归

以下测试均定义在同一驱动集成测试文件，以 F9 冻结限额为判据。[20o_b1_imp_resources.rs](../../core/rust/crates/xiao-driver/tests/20o_b1_imp_resources.rs) · [B1 冻结契约 §四](20o-b1-freeze-draft.md)

1. `fmt_checks_both_radix_bounds_and_padding_argument_domains`
2. `hex_accepts_the_frozen_maximum_input_and_output`
3. `base64_standard_accepts_the_frozen_maximum`
4. `base64_url_safe_accepts_the_frozen_maximum`
5. `base64_checks_actual_decoded_size_after_the_last_quartet`
6. `url_encoding_reaches_the_ascii_output_budget`
7. `url_encoding_reaches_the_unicode_output_budget`
8. `url_decoding_reaches_the_ascii_result_budget`
9. `url_decoding_reaches_the_unicode_result_budget`
10. `url_decoding_resets_utf8_state_between_escaped_codepoints`
11. `url_limits_and_mixed_error_order_are_streamed`
12. `csv_accepts_the_maximum_ascii_record`
13. `csv_accepts_the_maximum_quoted_record`
14. `csv_accepts_the_maximum_multiline_record`
15. `csv_accepts_the_maximum_unicode_record`
16. `csv_accepts_the_maximum_field_count`
17. `csv_rejects_every_format_budget_dimension`
18. `csv_parse_budget_and_syntax_priority_is_positional`

### 双精确入口与 28 项守卫

四条真实日志路径是 Linux 默认 VM、Windows 原生、Linux 原生、macOS 原生，三条原生各执行 O0/O3。分别保存实际 Cargo 输出、退出码及测试名称，再将四份日志送入当前工作流自己的计数判断。守卫的四个正例对应真实输出，六种负例分别由各自源日志仅改汇总行或 Cargo 退出码派生。当前模拟脚本以 `one` 命名模拟正例，B3 实证沿用 `actual` 名称。四条工作流判断须验证各自七项，拒绝结果、原因、源日志与派生输入摘要逐项存档。[双精确入口源码](../../core/rust/crates/xiao-driver/tests/20o_b1_probe.rs) · [工作流判断](../../.github/workflows/maintenance-regression.yml) · [当前模拟脚本](../../tools/gates/b1-probe-guards.ps1) · [实测输出回放范式](assets/20o-b2-b/entry-20261122-b7/guards.py) · [派生函数](assets/20o-b2-b/entry-20261118-b6-3/guards.py) · [B3-0A 守卫审计](assets/20o-b3/entry-20261122-b3-0/audit_entry.py)

| 路径 | 1 个真实正例 | 6 个派生负例 |
| --- | --- | --- |
| `default` | 01 `default/actual` | 02 `default/zero`、03 `default/two`、04 `default/ignored`、05 `default/failed`、06 `default/failed-exit`、07 `default/duplicate` |
| `windows` | 08 `windows/actual` | 09 `windows/zero`、10 `windows/two`、11 `windows/ignored`、12 `windows/failed`、13 `windows/failed-exit`、14 `windows/duplicate` |
| `linux` | 15 `linux/actual` | 16 `linux/zero`、17 `linux/two`、18 `linux/ignored`、19 `linux/failed`、20 `linux/failed-exit`、21 `linux/duplicate` |
| `macos` | 22 `macos/actual` | 23 `macos/zero`、24 `macos/two`、25 `macos/ignored`、26 `macos/failed`、27 `macos/failed-exit`、28 `macos/duplicate` |

`zero`、`two`、`ignored` 各伪造对应计数，`failed` 具有失败汇总和退出 101，`failed-exit` 保留绿色汇总但退出 101，`duplicate` 有两条汇总。四个 `actual` 均应接纳，24 个派生用例均应拒绝。本期实证应按当前工作流提取判断并绑定摘要，历史脚本的固定提交仅用于复核原件和复用回放方法。

```text
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_imp_contract -- --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_imp_resources -- --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_probe -- b1_capabilities_have_vm_golden_outputs --exact --nocapture
cargo +1.96.0 test --locked --manifest-path core/rust/Cargo.toml -p xiao-driver --test 20o_b1_probe -- b1_capabilities_match_native_golden_outputs --exact --ignored --nocapture
pwsh -NoProfile -File tools/gates/b1-probe-guards.ps1 -BashPath D:/msys64/usr/bin/bash.exe
```

最后一条为 Windows 的模拟脚本回归，Unix 执行同一脚本可省略 `-BashPath`。它的 28/28 仅覆盖判断逻辑。本期审计另收实际输出衍生的四路 28 项。F10 的 721 条是 `44dc9d6e` 配 `df27ca75` 同源工具、run `41464439400` attempt 2 下 VM 103 条和三平台原生各 206 条。实际 B1 F10 工具位于驱动的 `b1_library_performance` 示例。另有独立的 `tests/benchmarks` 包，其清单和多后端工具用于仓库通用基准，锁文件属于构建身份核对范围。维护回归的 `b1_f10` 保持关闭。[B1 REM 证据](20o-b1-rem-evidence.md) · [F10 原件](assets/20o-b1-imp/rem-identity-final-41464439400/README.md) · [B1 测量入口](../../core/rust/crates/xiao-driver/examples/b1_library_performance.rs) · [基准说明](../../tests/benchmarks/README.md) · [基准清单](../../tests/benchmarks/manifest.json) · [基准包](../../tests/benchmarks/Cargo.toml) · [基准锁](../../tests/benchmarks/Cargo.lock)

## 五、版本身份与中枢裁定

建议从 **28 / 1.1 / ABI 1.20 / 接口 1** 做差分。B3-5C 的 27 → 28 有新增 LLVM 调用和运行入口的实证，当时索引 1.0 缺生成器字段，1.1 新增必填生成器并形成旧读端拒绝。当前索引 1.1 能记录产物的生成器，读取端据此检查自身支持的版本上限。B3-6 本身没有冻结的新 intrinsic、值标签或接口。本页给出候选，正式版本由中枢依据 B3-6C 差分裁定。[B3-5C 裁定与实测](assets/20o-b3/entry-20261128-b3-5/REPORT-C.md) · [生成器常量](../../core/rust/crates/xiao-codegen-llvm/src/lib.rs) · [索引格式](../../core/rust/crates/xiao-artifacts/src/lib.rs) · [ABI 常量](../../core/rust/crates/xiao-runtime-abi/src/lib.rs) · [接口常量](../../core/rust/crates/xiao-standard-library/src/lib.rs)

| 候选 | 裁定依据与影响 |
| --- | --- |
| 生成器 28、索引 1.1 | 仅补验收或修正测试时采用。固定同一源文件、Runtime、工具链、目标、能力及 O0/O3，比较变更前后的 IR、ABI 调用/元数据、产物和索引静态身份。生成与读取契约等价时可继续发 28/1.1。Runtime 内容有变化时仍按原身份验证重建。 |
| 生成器升一档、索引 1.1 | 同输入出现需要区分的原生生成文本、调用/释放序列、入口、组件或产物身份差异时，提交说明与实际前后原件。候选生成器为 29，索引 1.1 的生成器字段足以区分新产物时沿用 1.1。验证新旧读端上限、归档预检及缓存失配。 |
| 独立调整归档索引 | 若现有 1.1 无法表达必须写入的新字段或新的读取约束，单独提交最小结构差分、旧读端行为和升级理由。兼容扩展可评估次版本候选，不兼容语义由中枢另行裁定。当前暂无此需求证据。涉及公开 ABI、接口或产物格式的越界变化应返回冻结流程。 |

兼容验证需要用真实旧/新工具和产物。用同一生成器常量先对比前后接线，再单独改变版本做指纹对照。先固定本期候选与 B3-5 工具身份，再按实际分支执行以下矩阵。将 `XIAO_CORE_PATH` 指向各自的核心，用 `bun cli/ts/src/main.ts verify 产物` 校验，用 `bun cli/ts/src/main.ts -xar 归档` 执行真实归档，并用 `Verify`、`RunXiaoc`、`RunArchive` 驱动请求记录结构化结果。`archive_index_generator_follows_its_schema_version` 补验读写字段约束。每行记录实测退出码、拒绝发生层、运行事件、产物与工具 SHA-256。[CLI 入口](../../cli/ts/src/main.ts) · [归档格式测试](../../core/rust/crates/xiao-artifacts/src/tests.rs) · [旧新工具原件](assets/20o-b3/entry-20261128-b3-5/REPORT-C.md) · [B3-0D 兼容约定](assets/20o-b3/entry-20261124-b3-0d/version-matrix.json)

| 对照 | 预期 |
| --- | --- |
| 本期读端 × 合法 B3-5 的 ABI 1.20 / 28 / 1.1 原件 | 接纳兼容的 O0/O3 原生和可移植产物，回放取得同一黄金。保留对合法 27 / 1.0 归档与兼容原生原件的向后读测。 |
| 真实 B3-5 读端 × 本期原件 | 若保持 28/1.1，实测仍接纳。若生成器或索引升版，真实旧读端须在执行前对受该版本轴约束的新原生或归档拒绝，核对 `X17-XAR-007` 和退出 2，零用户代码事件。若 `.xiaoc` 格式和运行要求沿用既有身份，实证其既有兼容路径。 |
| 本期读端 × 真实 ABI 1.19 / 生成器 22 原件 | 按 B3-0D，在公共入口执行前拒绝受旧 ABI 约束的产物。另从同一合法源重生成，验证当期产物可成功运行。 |
| 本期读端 × 未来生成器或无效索引 | 测试未知版本、索引 1.1 缺必填生成器字段、ABI/接口/目标/所需能力失配，逐项验证拒绝及零用户代码事件。 |
| 同一缓存根连续构建 | 旧身份命中 → 改变一个静态输入后实际重建 → 同身份再次命中。验证生成器、索引、ABI、Runtime 内容、目标、优化档、能力及 stdlib 身份在各自适用的缓存键内发挥作用。单独改变运行输入 argv/env 不改变产物与缓存身份。 |

## 六、禁止与风险

- 不得改 B2 数值语义、既有 intrinsic 1～48、ID 100 或冻结的能力含义，不得引入 B4～B9 功能或借本批核销历史债务。
- 不得重跑 721 条 F10，不开启 `b1_f10`，也不得用历史 F10 数字替代本期四路回归。
- registry、教程的状态升级归 B3-7 经验证范围。B3-6 复用冻结夹具，沿用 B3-4 的 env 快照及 B3-5 的日志 Runtime。跨链路缺陷回原所有者和既有实现修复，禁止再造 env、log 或两套别名宿主语义。
- 禁止用导出表、同链接候选、未绑定 sidecar 或 `UnverifiedCoffExports` 代替 Windows 产品级 `Complete`。任一产物的源码、工具、Runtime 或链接证据错绑，按该产物缺证处理。
- 主机状态、真实阻塞和线程调度可能影响复现。使用独占 cwd、受控时钟/流、隔离子进程以及可核对的调度屏障。22C 若重现顺序异常，保存原始全序事件、IR/TAC、提交和运行身份，保留首败，不因重试通过放宽释放断言。

## 七、出口与交接

- [ ] 复核冻结契约、六模块内部回执、入口 Git tree 与本期产品身份。版本保留或升版有中枢裁定，兼容与缓存矩阵完成。
- [ ] §B3-6 第 1～4 项逐项通过。16/16 导出、15 个活动 intrinsic、双路径/移除/隔离、VM/LLVM/归档、能力/取消/错误和并发清理都有当期回执，同一规则由现有 Runtime 承载。
- [ ] 第 5 项通过。B1 的 20、18、双精确四路、28 项逐一对账。F10 721 条可追溯到原 run 和工具，历史证据的身份保持可审计。
- [ ] 第 6 项通过。三平台都有同一候选树的 VM、原生 O0/O3 及真实 run/job/attempt。Windows 逐份产品级 COFF `Complete`、声明等于观察。留存原始命令、退出码、输出、夹具、构建与 Runtime 摘要、二进制和链接证据。
- [ ] 审计从固定 Git 对象和归档原件重算身份、测试计数、黄金、退出码及 COFF 绑定。按 B3-3 范式留存 `closeout.json`、`evidence.json`、`doc-gates.json` 和 `self-negative-result.json`。原样副本应通过。自反例在独立临时副本上逐条验证伪造通过、缺平台/档位、错绑二进制/map、黄金替换、漏首败或守卫计数篡改。每条保存预期和实际拒绝文本、退出码及审计前后摘要。失败与重试各自保留。[B3-3 收口格式](assets/20o-b3/entry-20261125-b3-3-final/README.md) · [B3-3 自反例结果](assets/20o-b3/entry-20261125-b3-3-final/self-negative-result.json)
- [ ] 工作区测试、格式、Clippy、覆盖率、文档和目录门禁通过，并复核范围。B2 语义、前批回执和历史状态可对账，无 721 运行；六模块教程与 registry 保持 `planned`。

全部满足后，收口回执方可派生 `b3_6_passed=true`，供 B3-7 接收产品身份、兼容裁定、三平台及 B1 证据。按总规划 §五，B3-7 仍须完成六份正式教程 CI、全量资源与性能证据、registry 的验证范围升级和 B4 交接。任何必测失败、缺证或平台不可验证，均登记 `b3_6_passed=false` 并仅作受限交接。逐条列明受影响模块、入口、平台、后端/档位、实际结果、首败与重试、阻塞原因、原件位置及可复跑命令。受限交接不得登记 B3 通过或授权状态升级。[总规划 §五和 B3-7](20o-b3-host-libraries-plan.md)

本规划交付检查在仓库根执行。

```text
bun tools/repo-check/src/cli.ts docs
bun tools/repo-check/src/cli.ts layout
cmd /c git diff --check
```
