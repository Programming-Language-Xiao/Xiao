# 20O-B3-4. `env` 实施规划

> **状态（2026-11-28）**　`b3_4_started=true`、`b3_4_passed=true`、`b3_4_entry_ready=true`、`b3_5_entry_ready=true`。B3-4A～E 已实施；`B3-4C-FIX-B` 已修有界注入、原生 001/002 运行控制与性能生产身份，并在 `1e42f501` 完成 D/E 本地复跑；CI `18e7f4fa` 的 maintenance attempt 2 通过 Windows/Linux/macOS env 原生专项、VM/原生教程、运行控制与 macOS 五批性能。B3-4 开工入口为 `3506455e`（`3506455ee5839214082df15af4c760f8d0361e66`）。B3-4C 修复产品为 `00766ca3`，B3-4 收口时的版本为 ABI 1.20、生成器 27、标准库接口 1。[22D/FIX.2 状态回执] · [B3-4A/B 证据](assets/20o-b3/entry-20261127-b3-4/REPORT.md) · [B3-4C 证据](assets/20o-b3/entry-20261127-b3-4/REPORT-1B.md) · [B3-4C 修复](assets/20o-b3/entry-20261127-b3-4/REPORT-FIX-A.md) · [B3-4C-FIX-B](assets/20o-b3/entry-20261127-b3-4/REPORT-FIX-B.md) · [B3-4D 复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN.md) · [B3-4E 本地](assets/20o-b3/entry-20261127-b3-4/REPORT-1D.md) · [B3-4E 五批复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1D-RERUN.md) · [B3-4D 教程/COFF 复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN2.md) · [B3-4E CI](assets/20o-b3/entry-20261127-b3-4/REPORT-1E-CI.md)
>
> **入口依据**　B3-3 已收口（`b3_3_passed=true`）。22D/FIX.2 已收口（`22d_open=false`），固定产品通过严格源码审计与 fs 三平台复验，Windows 六份 fs 产物获产品级 COFF `Complete`。这些回执共同派生 `b3_4_entry_ready=true`。[B3-3 收口] · [B3-3 实施规划] · [22D/FIX.2 严格审计]
>
> **B3-4-ENV-0A（开工前规划）**　唯一交付物为本文。产品代码、ABI/API、intrinsic、标准库、registry、教程、证据 ZIP 和历史文档均为只读输入。实施授权等待星崽批准，由 Claude 会话调度。该规划批记录 B3-5 尚未启动。旧 721 沿用原批证据，本批禁止运行。[B3-5 当前状态与入口](20o-b3-5-log-implementation-plan.md)

## 一、入口与范围

B3-4A～E 只实施 `env`。`std.env` 与 `stdlib.env` 使用同一模块身份 `stdlib.env`，支持必填参数的位置和命名调用。固定入口的 60～63 为 `reserved`。获准实施后只激活 60～62，63 `os_log_write` 继续为 `reserved`，留给 B3-5。已激活的 1～59 及编号 100 的墓碑沿用原义。[B3-0C 契约] · [B3-0D 编号与版本] §5.1 · [B3-3 实施规划] §六

| 编号 | intrinsic | 公开签名 | 效果 | C ABI 参数顺序 |
| --- | --- | --- | --- | --- |
| 60 | `os_env_get` | `get(str name) -> [str]` | 读环境、分配 | `xiao_runtime_env_get(name, out, capabilities)` |
| 61 | `os_env_set` | `set(str name, str value) -> none` | 写环境 | `xiao_runtime_env_set(name, value, capabilities)` |
| 62 | `os_env_unset` | `unset(str name) -> bool` | 写环境 | `xiao_runtime_env_unset(name, out, capabilities)` |

三个入口均声明 `environment` 位 7。函数签名、效果、符号和参数顺序见 B3-0C 公开接口及 B3-0D §5.1、§5.4。[B3-0C 契约] · [B3-0D 编号与版本] · [B3-0D C ABI 表]

## 二、已批准裁定

| 裁定 | 冻结内容与适用范围 | 出处 |
| --- | --- | --- |
| 公开 API | 上表三项。每次 `get` 返回调用者拥有的零项或一项数组，缺失为 `[]`，存在空值为 `[""]`。`unset` 删除存在项返回 `true`，缺失返回 `false`。 | B3-0C2，[B3-0C 裁定] · [B3-0C 契约]「env 快照与继承」 |
| 能力 | `environment` 为位 7，`KNOWN_CAPABILITY_MASK = 0xFF`，旧请求省略 `capabilities` 时默认 `0x7F`。位 8 及以上拒绝。能力上下文为随运行请求携带的不可变 `u64`，对 Xiao 用户值不可见。VM 和原生入口访问宿主前检查授权，缺位报 `X06-RUNTIME-026`。 | B3-0D-ENV、§5.2，[B3-0D 裁定] · [B3-0D 编号与版本] · [20D 能力上下文] §二 |
| 快照与继承 | 授权的 CLI 与直接原生入口各自在应用开始前捕获一次宿主环境，未授权请求跳过宿主读取，嵌入省略环境时使用空快照。快照归单次运行，查找和局部写删单次生效，同一运行的 Xiao 并发任务共享。运行结束释放视图，宿主环境保持独立，`std.os.spawn` 继续继承宿主环境。快照仅用于执行，产物与缓存使用静态身份。 | B3-0C2、B3-0D-ENV，[B3-0C 契约]「env 快照与继承」「联合版本候选」 · [B3-0D 裁定] |
| 大小写与编码 | Windows 名称按宿主序号规则作大小写不敏感比较，Linux 和 macOS 精确比较原始名称。名称非空且排除等号和 NUL，值允许空串且排除 NUL。严格解码原生输入，遇非法输入或按平台比较等价的重复名称时拒绝整份快照。Windows 启动适配层过滤宿主管理的驱动器 cwd 伪变量。 | [B3-0C 契约]「env 快照与继承」 |
| 错误与运行控制 | 入口依次检查类型 `X06-RUNTIME-002`、权限 `X06-RUNTIME-026`、参数 `X06-RUNTIME-012`、输入和工作量预算、运行控制安全点，再执行操作。快照非法报 `X09-DRIVER-006`，快照超限报 `X09-DRIVER-007`，均在执行用户代码前拒绝，退出码为 2。运行内写入超限报 `ResourceError/ENV_LIMIT_EXCEEDED`。沿用运行取消 `X09-DRIVER-001`、运行截止 `X09-DRIVER-002` 与独立并发任务取消 `X06-RUNTIME-027`。写删在线性化前检查运行控制，失败保留旧视图。 | B3-0C4b，[B3-0C 裁定] · [B3-0C 契约]「错误与取消」 |
| 限额 | 每次运行至多 1,024 对，名称至多 256 UTF-8 字节，值至多 65,536 字节，名称与值合计至多 1 MiB，均包含上限。授权快照和局部写入使用同一限额。替换先扣旧项，按提交后的逻辑大小检查，同名更新不增加条目数。 | B3-0C4a，[B3-0C 裁定] · [B3-0C 契约]「资源与性能」 |
| C ABI | 三个符号见 §一。统一为 `extern "C"` 返回 `i32`，输入 `const XiaoValue*` 借读，`get` 和 `unset` 带调用方独立初始化的 `XiaoValue* out`，`set` 省略 `out`。末尾为 `capabilities: u64`。成功 0，释放并替换旧 `out`，调用方拥有结果。结构错误 1/2/3、运行错误 6、Fatal 8，失败保留 `out`。输入、输出槽与结果遵守无别名契约，取消沿既有控制通道。 | B3-0D-CABI、§5.4，[B3-0D 裁定] · [B3-0D 编号与版本] · [B3-0D C ABI 表] |
| 教程与夹具 | 冻结正文、源码、独立黄金、合成输入及摘要。产品阶段使用 `tests/fixtures/docs/env/tutorial.xiao`、`tutorial.stdout`、`tutorial.input.json`，输入为 `{"environment": [[name, value]]}`。正文使用 `std.env`，以 `stdlib.env` 验证别名。VM 与受控原生 O0/O3 均逐字检查，B3-0E 冻结状态为 `planned`。 | B3-0E-PATH/ALIAS/ENTRY/INPUT/STATE，[B3-0E 裁定] · [B3-0E 教程规划] · [env 夹具矩阵] |
| Windows COFF | Windows 公共和发布产物必须由产品验证器报告 COFF `Complete`，声明组件集合与观察组件集合完全相等，未分类 Runtime 符号为空，依赖、目标和格式一致。允许的输入为真实产物保留的 COFF 符号表，或与产物 SHA-256 绑定的受信 linker map/PDB 完整清单。 | B3-0D-COFF、§5.5，[B3-0D 裁定] · [B3-0D 编号与版本] · [B3 总规划] B3-7 |
| 生成器与版本 | B3-0D-VER 的联合版本为 ABI 1.20、生成器 23、标准库接口 1，生成文本变化触发生成器版本增量。B3-4 采用 22D/FIX.2 收口产品作为开工入口，版本为 ABI 1.20、生成器 26、标准库接口 1。容器、索引、IR 和原生元数据沿用冻结格式。缓存按 ABI、生成器、Runtime、目标、能力和标准库身份失配重建，旧 1.19/22 公共产物在执行前拒绝并从源码重生成。 | B3-0D-VER、§5.3，[B3-0D 裁定] · [B3-0D 编号与版本] · [22D/FIX.2 状态回执] |

B3-0D 与 B3-0F 收口回执提供联合冻结输入。B3-4 的实施授权和新增裁定由本批登记。[B3-0D 收口] · [B3-0F 交接]

## 三、已批准裁定（2026-11-27）

| 编号 | 批准内容 | 来源 |
| --- | --- | --- |
| B3-4-GEN | 仅当 env lowering 改变生成文本时申请生成器 26→27。先用固定 Runtime、工具和目标记录接线前后的 LLVM IR 与符号调用；文本无变化则保持 26。 | 星崽 2026-11-27 批准，B3-4 生成器问题卡 |
| B3-4-SNAP | 运行协议新增显式 `RunOptions.environment`。CLI/直接原生入口未提供该字段时，在用户代码前捕获一次宿主环境；嵌入或原生注入未提供时使用空快照；显式提供时不读取宿主。能力位 7 检查先于任何宿主读取。 | 星崽 2026-11-27 批准，B3-4 快照协议问题卡 |
| B3-4-SNAP-SHAPE | `environment` 为有序 `[[name, value]]` 对，与 B3-0E 的 `{"environment": [[name, value]]}` 同构；显式空数组为空快照。快照只参与执行，不进入产物或缓存身份；原生 FFI 的精确编码由 B3-4B 记录并由 B3-4C 复用。 | B3-4-SNAP 的配套实现口径 |
| B3-4-NAME | `get`/`unset` 的名称超过 256 UTF-8 字节时按参数错误 `X06-RUNTIME-012` 处理；`set` 的条目数、值大小和累计写入超限仍按 `ResourceError/ENV_LIMIT_EXCEEDED`；快照非法/超限按 006/007。 | 星崽 2026-11-27 批准，B3-4 名称错误问题卡 |
| B3-4-CABI | C ABI 按 B3-0D-CABI 已冻结的签名、状态码、无别名和失败保留规则执行，不另立契约；B3-4C 记录实际 lowering、输出槽初始化和释放顺序。 | B3-0D-CABI；B3-4 不新增 ABI |
| B3-4-SCOPE | 受限/沙箱模式继续延期；B3-4 只做普通宿主模式、专用位 7 和运行快照。教程和 registry 保持 `planned`，由 B3-7 按实际验证范围升级。 | 星崽 2026-11-27 批准，B3-4 范围问题卡 |

B3-4-SNAP 解决原先缺失的正式运行接线：显式字段是唯一入口，宿主捕获、空快照和原生注入三条路径都按同一能力检查与校验顺序执行。B3-4B 只记录 FFI 编码，不改变本表语义。

## 四、分批执行

### B3-4A　入口与基线

1. 固定入口 Git 提交、树和 `core/rust/Cargo.lock`、`tests/benchmarks/Cargo.lock` 的摘要，读取 B3-3 收口与 22D/FIX.2 严格回执。核对 fs 复验与 Windows 产品 COFF 的对应身份，登记 B1 七库 20 入口、18 项资源、双精确入口和 28 项守卫的原始证据（4 项实测、24 项派生）。[22D/FIX.2 严格审计] · [B3-3 收口] · [B3 总规划] B3-6/B3-7
2. 核对固定产品的 60～63 状态、位 7、两种掩码、版本和冻结夹具摘要。登记实施裁定、三平台工具及 Runtime 身份，建立唯一任务根和独立的 target、Runtime、缓存及用例输出目录。[B3-0D 编号与版本] · [env 夹具矩阵]
3. 基线、输入和授权可复核后交接 B3-4B。缺失的工具、平台及回执按 §六登记。

### B3-4B　intrinsic 与 Runtime 核心

1. 激活 60～62，登记参数、返回类型、效果、能力、错误和 C 符号。63 继续保留给 log。
2. 用单次运行上下文承载局部快照，统一实现 `get`、`set`、`unset` 的名称校验、平台比较、配额核算和运行控制。按 B3-4-SNAP 接入显式 `RunOptions.environment`：CLI/直接原生入口未提供时在用户代码前捕获一次宿主环境，嵌入/原生注入未提供时为空快照，显式提供时不读宿主；局部写删通过一次提交对本运行任务生效。
3. 核对缺失与空值、写入失败保留视图、同步后的并发可见性以及运行间隔离。核心与平台适配通过专项测试后交接 B3-4C。

### B3-4C　VM/TAC、LLVM 与 C ABI

1. 将 60～62 接入 VM/TAC 分派、LLVM lowering 和三个 C ABI 入口，共用 Runtime 的校验和行为。在驱动、嵌入及原生启动路径按确认的协议交付已校验快照，核对 CLI 转原生执行时整次运行只捕获一次。
2. 按 B3-0D-CABI 已冻结的输出槽规则核对借读、结果拥有权、失败保留和异常展开。接通 `std.env`、`stdlib.env` 的同一标准库身份，检查类型、IR、TAC、归档能力要求、导出、移除和普通包隔离。[B3 总规划] B3-6
3. 用生成文本差异完成版本裁定。需要升版时，记录批准与缓存指纹，验证新校验器读取 26 产物、生成器上限为 26 的校验器拒绝 27 产物的实际行为。用同一套专项用例核对 VM、原生 O0/O3 的结果、错误和控制行为。

### B3-4D　教程、边界与三平台

1. 按 B3-0E 的摘要迁入三个 env 夹具，运行 `20o_b3_env_tutorial` 的独立精确入口 `env_tutorial_matches_vm_golden` 与 `env_tutorial_matches_native_golden`。使用 `environment` 与 `stdout`（`0xA0`），双导入和各优化档独立执行，精确筛选预期 1 通过、0 失败、0 忽略。[env 夹具矩阵]
2. 在 Windows `x86_64-pc-windows-msvc`、Linux `x86_64-unknown-linux-gnu`、macOS `aarch64-apple-darwin` 执行 §五矩阵，使用固定的 Rust 1.96.0 release Runtime 与 VM、显式目标和对应工具链。按 §六逐件验 Windows 六份 env 产物并记录等级。[B3-0C 契约]「资源与性能」 · [B3-0E 教程规划] §5.4

### B3-4E　证据、收口与 B3-5 入口

1. 封存执行回执、失败和重试日志。只读审计对账固定源码、夹具、平台、产物、运行和 CI 身份。自反例覆盖错误编号、默认能力误开、黄金或来源替换、重复产物、调换 O0/O3 及链接图失配。[22D/FIX.2 严格审计] · [B3 总规划] B3-7
2. B3-4A～D 必测项通过并完成证据审计后，方可置 `b3_4_passed=true`。据此形成 B3-5 入口回执，交接产品身份、env 边界、保留的 63 和留给 B3-6/B3-7 的矩阵。必测失败、缺项或不可验证时，列明受限交接清单，`b3_4_passed` 和 `b3_5_entry_ready` 均为 `false`。B3-5 的启动归独立批次。

## 五、测试矩阵

| 范围 | 用例与预期 |
| --- | --- |
| 读、写、删 | 缺失 `[]`、空值 `[""]`、首次插入、覆盖、删除存在项 `true` 和重复删除 `false`。验证位置/命名调用、返回值拥有权及修改快照后已返回结果的有效性。 |
| 名称与编码 | 空名称、名称中的等号、名称或值中的 NUL、非法 Unicode（Windows 孤立 UTF-16 代理项、Linux/macOS 非法 UTF-8），以及 Windows 驱动器 cwd 伪变量过滤。嵌入或宿主非法快照整份拒绝，校验错误身份及零用户代码执行；256/257 字节名称分别测 `get`、`unset` 的 012 与 `set` 的限额路径。 |
| 大小写与重复项 | Windows 同名大小写变体读、写、删命中同一项，占用一个配额，快照中的等价重复项触发 006。Linux 和 macOS 验证大小写不同的名称各自独立，精确重复触发 006。 |
| 快照时点与子进程 | 在受控宿主中计数，授权 CLI 和直接原生各在用户代码前捕获一次，未授权时宿主读取次数为零。嵌入省略时视图为空，显式合成快照由入口注入。改变宿主样本后验证本运行视图固定、新运行重新捕获。`std.os.spawn` 观察到宿主预设值，局部写删保持在调用运行内。 |
| 并发可见性 | 用屏障或任务完成顺序建立先后，验证同一次运行内一个任务写删后其他任务可见。同名竞争时读取只观察到完整值或缺失，资源计数与提交状态一致。并行的两次运行隔离，运行结束后局部修改随视图释放。 |
| 资源边界 | 分别测 1,023/1,024/1,025 对、255/256/257 UTF-8 字节名称、65,535/65,536/65,537 字节值，以及累计 1,048,575/1,048,576/1,048,577 字节（1 MiB 及前后各一字节）。用多字节文本验字节口径。快照超限报 007，运行内 `set` 超限报 `ResourceError/ENV_LIMIT_EXCEEDED`。满额同名替换先扣旧项，失败保持旧值、条目数与累计字节。 |
| 权限与错误优先级 | 三入口均测显式缺位、旧请求省略能力（`0x7F`）和显式授予位 7，另测请求的未知位。组合非法类型、缺位和非法参数，断言 002 → 026 → 012 → 预算 → 运行控制的检查顺序，权限拒绝时无宿主读取或局部修改。执行前快照非法/超限 006/007 的进程退出为 2；运行期未捕获的权限错误 026 按既有进程错误映射退出 3，不要求 2。 |
| 取消与超时 | 在提交前注入运行取消、运行截止和独立任务取消，核对 001/002/027 及旧视图保留。超时测试使用运行截止，B3-0C 规定的单次操作期限适用于 fs 和 log。[B3-0C 契约]「错误与取消」 |
| VM、原生和 C ABI | 三平台回跑 VM/原生 O0/O3，对照结果、诊断与退出码。检查 C ABI 参数次序及 0/1/2/3/6/8，使用预置旧值验证成功替换和失败保留，并核对 `unset` 失败时的视图。 |
| 教程逐字输出 | `std.env`、`stdlib.env` 双路径用 `XIAO_B3_TUTORIAL_VALUE=initial` 合成快照。核对退出码 0、独立黄金的 UTF-8/LF 全字节、末尾 LF 和删除后的输出边界。源码、输入、黄金与别名探针摘要和 B3-0E 对应。[env 教程草案] · [env 夹具矩阵] |
| 性能 | 按 B3-0C 协议测 256/512/1,024 对的快照构建与固定次数的读、替换和删，另测满额替换及超限失败。五批独立进程，按冻结预热和校准规则取中位数。VM 至多 10 秒、原生各档至多 2 秒、峰值驻留增量至多 64 MiB、适用翻倍比至多 3。完整六模块性能矩阵归 B3-7。[B3-0C 契约]「资源与性能」 · [B3 总规划] B3-7 |

## 六、证据格式与验收

| 记录 | 必填字段 |
| --- | --- |
| 源码与夹具 | 受测提交、Git tree、两个 Cargo 锁文件摘要、教程来源提交、源码/合成输入/黄金 SHA-256。每个本机矩阵从固定产品的干净工作树执行，记录 `source_unchanged=true` 并对账矩阵 `tree`；旧归档的 `--legacy-source` 仅用于复核其历史记录。[22D/FIX.2 严格审计] |
| Runtime、工具和目标 | Runtime 文件、摘要、构建配置、ABI/生成器/标准库接口、Rust/LLVM/链接及验证工具的版本和身份，目标三元组、平台及 Runner 镜像。每个用例记录导入路径、后端、优化档、命令和独占任务根。 |
| 运行与 CI | 用例身份、实际 CI run/job/attempt、工作流提交 SHA、实际退出码、诊断、原始 stdout/stderr 及产物摘要。单独记录首次失败与重试的日志和结果，性能样本绑定同一受测身份。日志和黄金使用合成值。[B3 总规划] B3-7 |
| Windows 产物 | 每份二进制 SHA-256、验证器回执、声明和观察组件清单、未分类符号、对应的 COFF 符号表或哈希绑定的受信 linker map/PDB。声明与观察组件相等且报告 `Complete` 方可通过。[B3-0D 编号与版本] §5.5 |

Windows 六份 env 产物按 B3-3 的覆盖组合安排。两种导入各在 O0/O3 生成一份教程产物，另在 O0/O3 各生成一份缺 `environment` 位的权限产物。每份分别运行并验证产品级 COFF `Complete`，权限负例须观察到 `X06-RUNTIME-026` 和运行期退出 3；只有执行前 006/007 才要求退出 2。证据矩阵逐项登记失败、缺项或不可验证的范围、原因和实际尝试，按 B3-7 只作受限交接。B3-7 负责完整公共矩阵。[B3-3 收口] · [B3 总规划] B3-7

## 七、风险与禁止

- 禁止进程级隐式环境缓存和局部写删回写宿主。运行快照归单次执行，缓存与产物只使用静态身份。
- 并发断言限于冻结的同运行共享、单次生效及提交前取消。禁止擅自承诺同名竞态的固定胜出顺序或跨调用事务。
- 禁止对非法 Unicode 做有损替换，或在快照接纳、超限更新及取消失败时交付部分视图。
- 禁止在 B3-4 临时加入受限/沙箱策略、额外能力位、未裁定协议或提前激活 63。
- 禁止用同链接候选、仅导出表、未绑定产物的链接图或 `UnverifiedCoffExports` 代替产品级 COFF `Complete`。
- 禁止提前升级 registry/教程、启动 B3-5 或重跑旧 721。[B3 总规划] B3-6/B3-7

[B3 总规划]: 20o-b3-host-libraries-plan.md
[B3-0C 契约]: assets/20o-b3/entry-20261123-b3-0c/contract-draft.md
[B3-0C 裁定]: assets/20o-b3/entry-20261123-b3-0c/decisions.json
[env 教程草案]: assets/20o-b3/entry-20261123-b3-0c/tutorials/env.md
[B3-0D 编号与版本]: 20o-b3-0d-version-intrinsic-abi-coff-plan.md
[B3-0D 裁定]: assets/20o-b3/entry-20261124-b3-0d/decisions.json
[B3-0D 收口]: assets/20o-b3/entry-20261124-b3-0d/closeout.json
[B3-0D C ABI 表]: assets/20o-b3/entry-20261124-b3-0d/c-abi.json
[B3-0E 教程规划]: 20o-b3-0e-tutorials-fixtures-plan.md
[B3-0E 裁定]: assets/20o-b3/entry-20261124-b3-0e/decisions.json
[env 夹具矩阵]: assets/20o-b3/entry-20261124-b3-0e/tutorials.json
[B3-0F 交接]: assets/20o-b3/entry-20261124-b3-0f/README.md
[B3-0F 联合冻结表]: assets/20o-b3/entry-20261124-b3-0f/freeze-table.json
[B3-3 实施规划]: 20o-b3-3-fs-implementation-plan.md
[B3-3 收口]: assets/20o-b3/entry-20261125-b3-3-final/README.md
[22D/FIX.2 严格审计]: assets/22d-fix2/entry-20261126/README.md
[22D/FIX.2 状态回执]: assets/22d-fix2/entry-20261126/status.json
[20D 能力上下文]: 20d-capability-context.md

## 八、实施记录

2026-11-27 完成 B3-4A/B：固定入口 `3506455e`，激活 60～62、保留 63；`Capability::Environment`
位 7、`RunOptions.environment` 有序名值对、Runtime 快照接纳/校验/限额/局部读写和驱动数据层
测试已落地。五项旧负例从 60 改为 63，workspace 当时 195 组、1,810 通过、0 失败、55 忽略。

同日完成 B3-4C：VM/TAC、LLVM、三个 `xiao_runtime_env_*` C ABI、源码/字节码/归档/原生入口
快照接线和 `std.env`/`stdlib.env` 双路径已落地；按 B3-4-GEN 升生成器 27。最终 workspace
196 组、1,821 通过、0 失败、58 忽略；专项、原生 O0/O3、C 探针和工具链回执见
[B3-4C 报告](assets/20o-b3/entry-20261127-b3-4/REPORT-1B.md)。[B3-4A/B 证据](assets/20o-b3/entry-20261127-b3-4/REPORT.md)

同日 B3-4C 复审确认三个阻塞：原生注入只看固定 `argv[1]`、公开 CLI 无位 7 授权、可读
COFF 符号表路径会漏判未分类 Runtime 符号。`B3-4C-FIX-A` 改为随机 nonce 加私有环境变量
握手，新增 `--allow-environment`，并让两条 COFF 证据路径都拒绝未分类符号；workspace
197 组、1,824 通过、0 失败、61 忽略，提交 `00766ca3`。
[修复报告](assets/20o-b3/entry-20261127-b3-4/REPORT-FIX-A.md)

修复前 `0e983b0f` 的 B3-4D 本地证据保留在 `REPORT-1C.md`/`logs/1c/`，只作历史对照。
修复后在 `00766ca3` 的独立源码树上复跑：Windows 与 Ubuntu WSL 的 VM 双导入、原生
O0/O3 均逐字匹配 55 字节黄金；Windows 六份新产物获产品级 COFF `Complete`，回执绑定
产物、map、链接轨迹和产品验证；权限负例运行期报 `X06-RUNTIME-026`、退出 3，执行前
快照 `X09-DRIVER-006/007` 退出 2；新 nonce 握手生效且旧标记可作普通首参。workspace
197 组、1,824 通过、0 失败、61 忽略。macOS 记 `unverifiable`，CI 与 §五性能五批采样
仍缺，归 B3-4E。[复跑报告](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN.md)

FIX-A 仍存三项风险：原生 `run_application` 未消费 `timeout_ms`，env C ABI 安全点只覆盖
任务取消；跨平台链接依赖只实测 Windows；注入载荷先完整解码 JSON 再检查 1 MiB 配额。
前两项与 B3-4E 的平台矩阵合并处理，第三项在 B3-4C-FIX-B 修正。

B3-4E 本地部分已在 `8a0aaadd`（产品代码仍为 `00766ca3`）完成：Windows 与 Ubuntu WSL
各 210 个正式样本、42/42 组合通过，最大中位数 3.247 ms、峰值增量 13.46 MiB、最大翻倍
比 2.312，均在阈值内；六份 COFF 产物/map/回执重算一致。macOS 本机为 `unverifiable`，
Linux/macOS CI、原生运行取消/截止 001/002 和注入配额仍待补齐，故不置 `b3_4_passed`。
[本地性能与审计](assets/20o-b3/entry-20261127-b3-4/REPORT-1D.md)

B3-4C-FIX-B 将两条原生注入入口接到同一个有界解码器，并为原生驱动与 env 安全点接入运行控制。
B3-4E 复跑入口迁到普通发布二进制，启动时核对所链接 Runtime 的特性。复跑命令和本批证据见下列记录。
[性能入口](../../core/rust/crates/xiao-driver/src/bin/b3_env_performance.rs) ·
[修复报告](assets/20o-b3/entry-20261127-b3-4/REPORT-FIX-B.md)

B3-4E-RERUN2 已在 `1e42f501` 上用普通发布二进制复跑：Windows 与 Ubuntu WSL 各 210 个
正式样本、42/42 组合通过，最大中位数 4.195 ms、峰值增量 13.523 MiB、最大翻倍比 2.720；
两端编译事件均为 `features=[]`，确认 Runtime 关闭 `test-failpoints`。macOS 仍为
`unverifiable`，B3-4D 的六份 COFF 与教程需在 FIX-B 产物上重跑后才能收口。
[五批复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1D-RERUN.md)

B3-4D-RERUN2 同在产品 `1e42f501` 完成：Windows 与 Ubuntu WSL 的 VM 双导入、原生 O0/O3
教程均逐字匹配 55 字节黄金；Windows 六份新产物获产品级 COFF `Complete`；两端权限负例
`X06-RUNTIME-026`/退出 3、执行前快照 006/007/退出 2、nonce 握手与旧标记保留均通过。
workspace 为 Windows 197/1,826/64、WSL 196/1,826/66。macOS 由 CI 补验；Windows 六份
COFF 仍只声明 Windows 产物。[教程/COFF 复跑](assets/20o-b3/entry-20261127-b3-4/REPORT-1C-RERUN2.md)

B3-4E CI 在 `18e7f4fa` 的 maintenance attempt 2 通过 `workspace gates` 与
`maintenance regression`：Linux、Windows、macOS 的 env 原生专项各 8 通过，VM/原生教程
各 1 通过，运行控制含 001/002/027；macOS 五批性能 42/42 通过，最大中位数 VM 1.273 ms、
原生 O0 0.287 ms、原生 O3 0.301 ms，峰值增量 20.562 MiB、最大翻倍比 2.763。
attempt 1 的 `native-o0-snapshot-1024` 翻倍比 3.3616 失败，attempt 2 复跑通过并保留失败
对照。`939f2c34`/`87bfa31f`/`18e7f4fa` 只改门禁文档、clippy 和 CI 入口，env 语义不变；
D/E 本地证据仍绑定 `1e42f501`。[CI 回执](assets/20o-b3/entry-20261127-b3-4/REPORT-1E-CI.md)

B3-4C 升生成器 27 后，B3-1/B3-2/B3-3 的原生证据仍绑定各自历史产品与生成器 26
（B3-3 为 `3506455e`），不得把它们写成当前 27 产品的六模块验收。B3-4D/E 只声明 env；
B3-7 在最终产品上重跑六模块公共矩阵后才能更新相应阶段结论。
