# 25-1B-2 LLVM 原生实施与本地证据

## 25-3 修正：Mach-O module hooks weak 保留

run `49625298760`（`39644cef`）的 macOS arm64 证据已下载复核：[原始模块失败](25-3-weak-macos-original.log)、[原始摘要](25-3-weak-macos-original-summary.json)。除 native_module_hooks 外各要求项通过；模块 O0 stdout 为 `1/true/1/2/2`，O1 被 NativeBuild 的 weak 组件检查拒绝。这不是放宽产物门禁的理由。

根因：hooks 动态路径已经把现有 weak-release ABI 符号列入 llvm.used，但工具链仅在 ELF 发出 linker undefined root；Mach-O 的 `-dead_strip`/静态库提取仍需要 ld64 保留根。工具链现在对显式 `llvm.used` weak 标记按对象格式选择参数：ELF 原样 `-Wl,--undefined=xiao_runtime_value_release_weak`，Mach-O 为 `-Wl,-u,_xiao_runtime_value_release_weak`（Mach-O C 符号前导下划线），COFF 不变。标记仍仅由启用 hooks 的原有降低路径生成；无标程序/仅普通 ABI 声明/只保留 native metadata 时不加参数。没有修改 Runtime ABI、错误码、组件分类或验证门禁。

新增跨对象格式链接参数测试，包含无标路径不添加参数断言。macOS 真实链接仍待重跑，当前为代码与静态因果定位，不能宣称已在本机修复验证。原生样本、module、inline、transparency 证据目录统一按 windows/linux/macos 区分，macOS 不再写 linux-module 等 Linux 证据目录；原生默认关闭基线继续使用 macOS 专属环境变量目录。

本机验证见 `25-3-weak-checks.json` 及 `25-3-weak-*.log`：Windows/WSL 专用原生完整五项（含模块 O0–O3、并发、内联/溢出、无标基线）复跑；LLVM 单元测试 65 通过，fmt/Clippy 与文档门禁验证。无标 Mach-O 不产生新链接参数的合同测试通过；旧/新 Mach-O 真实字节比较仍需 workflow 用旧 91fb71a4 捕获再比较，不能用 Windows/WSL 代替。未 commit/push/dispatch，复审 restricted 结论不因本地修改自动提升。

## 25-3 macOS 专项验证入口

基线 HEAD `e526c31d`；本批只改测试/脚本/workflow/文档，没有产品语义、Runtime ABI、错误码、registry 或根 README 变动，未 commit/push/dispatch/发布。独立复审 `restricted` 结论不变，macOS 真机证据仍缺。

`label_fhook_baseline` 明确 Windows→windows、Linux→posix、macOS→macos 或 `XIAO_25_MACOS_BASELINE_DIR`。缺少 macOS 基线明确失败，不读 Linux 字节。公共 IR/TAC/bytecode/xiaoc 比较保留，macOS 额外比较旧提交本机捕获的四类公共产物；cache-index/xar 全字节比较。macOS 原生默认关闭测试同样必须设置 `XIAO_25_MACOS_NATIVE_BASELINE_DIR`，不再默认 linux-baseline。

新增 `25-3-capture.rs`（本目录） 测试 harness，仅注入 `git archive 91fb71a4` 的独立目录。使用同一 Rust 1.96.0、固定 `/tmp/xiao-25-default-off-baseline/{plain,table}-project/main.xiao` 和新 cache，捕获全部六类产物；当前 HEAD 不允许捕获模式。旧/当前 target 分离。旧提交原生无标 scalar/table 另捕获 LLVM 与 identity，再由当前原生基线测试逐字节比较，不用当前代码重建旧身份。若旧后端与当前工具不兼容，报告 failed，不忽略差异。

手动入口 `.github/workflows/label-fhook-macos.yml` 仅 workflow_dispatch、contents: read、macos-15、90 分钟；checkout 全历史且不保留凭据。Homebrew LLVM 21 提供 clang/llvm-as/llc/opt，记录版本；Xcode clang 没有完整 opt/llvm-as，故不伪装等价工具。Rust 1.96.0 构建当前 Runtime release staticlib，使用原 NativeBuild。依次跑旧基线捕获、当前 syntax/types/i18n/bytecode/VM、driver 24+25 VM/归档、默认关闭两次比较，再跑原生 O0–O3/并发/模块/强制内联/溢出/调用透明与原生无标基线。工具缺失时 VM/归档仍跑，原生记 not_run 并最终非零；安装失败不绕过产品门禁。

运行器 `tools/gates/label_fhook_macos.py` 无论成功失败写 summary.json；workflow always 上传 evidence（每日志最多 1 MiB，保留尾部；不上传 target、EXE 或生成 IR）。baseline_sha256 记录捕获文件摘要，详细旧/当前原生失败保留日志。macOS 不可在本机实测，必须中枢 commit/push 后 dispatch，再检查 summary 所有要求项 passed；not_run/失败都不能算完整收口。

本地验证：Python/PyYAML 合同 3 项通过；旧提交 capture harness 在 WSL 编译并运行通过，捕获出的 cache-index/xar 与已有 Linux 固定路径基线比较通过（仅为 harness 可运行证据，不冒充 macOS）。Windows 当前 baseline/VM/native IR 契约 16 通过、5 ignored；WSL baseline/VM 15 通过。原始日志 `25-3-contract.log`、`25-3-windows.log`、`25-3-linux.log`、`25-3-old-harness.log`；fmt/clippy/文档门禁与 actionlint 结果见 `25-3-checks.json`。仍待 macOS workflow 实际运行，不能提升 UseDocs draft 或 restricted 复审状态。

本目录同时保存 [25-2 用户文档与回归回执](#25-2-用户文档与最终本地回归)；下方 25-1B-2 早期缺口文字为历史过程，最终结论见“修正 2”与 25-2 记录。

基线 `b3d064fe`；分支 codex/25-label-fhook。未 commit/push/发布，未改 Runtime ABI、错误码、intrinsic registry、限额和根 README。实现和本地验证仍有下列明确缺口，不能将本批宣告为全平台完整收口；25-2 用户文档/教程/最终回归未做。

## 实现

静态标量与动态值生成器共用 hooks.rs 的符号和原子模板。全局符号由模块身份+函数声明 span+族散列生成；槽为 internal i64 0，moni 用 atomic store 1 monotonic，读取用 atomic load monotonic 后转 bool/int。freq 用 load/CAS monotonic 循环：i64::MAX 走既有 numeric overflow 通道，不提交回绕值。函数更新在原参数存储/复制和原检查之后、第一条用户语句之前，直接、方法、递归、并发 trampoline 共用真实函数入口。

模块 IR 新增可省略 hooks/hook_reads 镜像，保持无标 JSON 不变；原生模块上下文按声明身份解析读取，不重新解析名字字符串。项目模块导入沿原静态模块执行顺序初始化，初始化中的函数调用计数保留。标方法按声明共享，不按实例分配。启用标时 codegen fingerprint 加入生成文本，原构建缓存 IR 身份已含非空标元数据；无标 fingerprint 路径不变。

## Windows 实测

LLVM 23.1.7、rustc/cargo 1.96.0；核心 Runtime 使用本仓库 release/xiao_runtime.lib。构建 cargo -j 2；真实产物经 NativeBuild/NativeRun。原始 [完整原生日志](windows-native-final.log) 记录 5 项通过：O0–O3 递归/多次调用、初值与两族、反引号表方法、错误后已更新、两线程调用、模块初始化/别名、强制内联、溢出及调用透明性。首轮失败/EXE 占用和中间测试日志保留，不替代最终结果。

强制内联：生成函数加 alwaysinline，经 opt -passes=always-inline,default<O3>；确认优化 IR 没有对原函数的 call，仍有 cmpxchg，真实输出 2/3/2。溢出夹具仅在测试中将生成槽初值替换为 i64::MAX，返回现有 X06-RUNTIME-009，随后读值仍为 9223372036854775807。[优化 IR](windows-inline/inline-optimized.ll)、[溢出 IR](windows-inline/overflow.ll)。

## WSL/Linux 实测

Ubuntu 26.04，clang/LLVM 21.1.8，rustc 1.96.0；独立 /root/xiao25-native-before 基线快照和 /root/xiao25-native-current 本批源码，独立 target；Runtime 从基线源码 release -j 2 构建，不使用 23 分支产物。[基线捕获](linux-baseline-capture.log)、[最终原生日志](linux-native-final.log)。5 项测试通过，实际运行覆盖与 Windows 相同 O0–O3、线程、内联和溢出。

**产品门禁缺口**：Linux 项目模块 O1–O3 的 NativeBuild 产物检查报告“未观察到 IR 层登记的 Runtime 组件：weak”。测试明确保留该拒绝；随后以同一生成 IR/Runtime/现有 Toolchain 直接链接运行，输出正确，不将其称为产品构建门禁通过。Windows 同夹具 NativeBuild O0–O3 通过。本批没有放宽组件分类/产物门禁。

## 默认关闭基线与限制

改执行代码前捕获 Windows 无标 scalar/table 的 LLVM、codegen/toolchain/metadata 身份及 EXE；Linux 基线来自 git archive b3d064fe。生成 LLVM 与身份逐字节匹配；固定输入路径重新编译对象比较；COFF 对象只归一化头部 TimeDateStamp（新增比较器单测）。Windows EXE 经既有 PE 时间戳/路径归一化一致。[Windows 基线最终日志](windows-baseline-final.log)。

Linux 无标 LLVM、身份、对象和 EXE 的 .text 代码段逐字节一致；**ELF 整文件字节不一致未消除**，差异位于符号/字符串表偏移；完整比较报告保存在 linux-baseline/*.exe-compare.txt，不伪称 EXE 全字节不变。既有可复现工具只处理 build-id/绝对路径，不能自动说明所有符号表布局差异。此项为待收口风险。

基线测试仅显式 XIAO_25_CAPTURE_NATIVE 模式捕获；最终验证不设置该变量。二进制及生成 IR 在 windows-baseline/linux-baseline 与平台目录中。原生测试使用原 NativeBuild，强制内联和边界溢出夹具通过现有 Toolchain 编译生成 IR，不引入产品 ABI。

## 调用语义与未支持项

已有动态后端拒绝默认/关键字/varargs/kwargs 参数形态，普通函数值赋值缺少动态槽；加标前后拒绝类型/原因相同（忽略因注释新增造成的源码 span 偏移），不扩展或收紧旧调用语义。实际支持的普通调用、方法、递归、模块调用和并发回调已真实运行。未新增标专属参数校验。大规模压力和所有异步形式未穷举。

macOS 本机不可用，未构建/运行，待 CI/受控 macOS；实现不按 OS 分支发射原子语义，但不以此代替 macOS 证据。

## 工程检查

[crate 测试](crate-tests.log)、[Clippy](clippy.log)；最终统计与门禁见 checks.json。源码与证据保存于本地工作区，25-2 未完成。


## 最终统计与复现

- Windows 原生 5 项通过；WSL/Linux 原生 5 项通过；标函数项目模块 O1–O3 经 NativeBuild 门禁直接通过。
- LLVM/IR crate 全测试详见 checks.json，15 个既有环境测试 ignored；本批专用真实原生用例已显式 --ignored 实测，不以 ignored 冒充覆盖。
- VM/归档基线及常规 IR 契约回归 15 通过，5 个专用原生测试在常规轮 ignored（另轮真实执行通过）。
- Clippy --all-targets -j 2 -- -D warnings、fmt、docs/layout、覆盖率通过；总体 90.53%，公共 API 100%。
- [统计](checks.json)、[基线摘要](baseline-manifest.json)、[最终 Clippy](clippy-final.log)、[常规回归](regression.log)。
- WSL 脚本：[基线](25-linux-baseline.sh)、[当前源码](25-linux-current.sh)。脚本只使用本批隔离目录及 b3d064fe 快照；未访问 23 分支产物。

Windows/WSL LLVM 版本分别为 23.1.7/21.1.8。macOS 待 CI；现有原生 varargs/kwargs 和函数值赋值形式按既有语义拒绝；macOS 待 CI，25-2 前需继续收口。没有新增 Runtime ABI/错误码，也没有放宽既有产物门禁。生成状态仅进程内，独立 EXE 每次启动从零开始。


## 修正 1 复核（锁文件与原生收口）

- Linux 根因及修复：LLVM 临时 IR basename 是 ELF `STT_FILE` 符号输入；固定 basename 后，在完全相同链接条件下 `linux-baseline-final.log` 对普通函数和表方法均逐字节通过。没有跳过符号表差异。
- 模块 `weak` 门禁：旧 baseline 无标 namespace 数据访问 O1 NativeBuild 通过（[基线门禁复现](linux-baseline-gate.log)）；标启用项目模块 O0–O3 NativeBuild 最终均通过。新增 `llvm.used` 与 ELF linker undefined root 仅保留现有 weak-release ABI，不改门禁和 Runtime ABI。
- 两锁文件：`xiao-codegen-llvm -> xiao-syntax` 是唯一必要增量；[core](core-lock-final.log) 与 [benchmark](benchmark-lock-final.log) 的 `cargo check --locked` 均通过，锁文件差分仅包含该依赖；[check:lock](check-lock-final.log) 在临时暂存预期锁文件后通过并已撤销暂存。


## 修正 2：原生差异与锁文件最终结论

### ELF 根因及整文件验证

旧工具链将输入写为 `xiao-build-<PID>-<time>-<sequence>.ll`，Clang 在 ELF `.symtab` 的本地 `STT_FILE` 中保留该 basename，`.strtab` 的长度/偏移随之变化。`readelf -Ws` 对照仅出现该 FILE 名称变化；不是标改变函数机器码。最小修复是在唯一临时目录内使用固定 basename `xiao-native-input.ll`，仍按调用清理目录、不共享可写输入文件；只调整构建临时路径，不改生成的 LLVM 文本。新单测验证 basename 相同且 parent 不同，保证并行隔离。

[原始差异报告](linux-baseline/scalar.exe-compare.original.txt)保留。使用 b3d064fe 保存的相同 LLVM 文本、同 Runtime、target、工作目录、输出路径和 clang flags 重建基线和当前产物：**Linux scalar/table 整份 ELF 原始 cmp 通过**，SHA256 完全相同，没有 strip、字段归一化或差异白名单。[原始 cmp/SHA256/FILE 证据](elf-byte-proof.log)、[修正后的整文件比较](linux-baseline/scalar.exe-compare.txt)。旧历史 EXE 本身仍含旧随机 basename，不宣称它与修复后的新产物相同；证明的是固定相同构建条件后，旧/新生成器输出整文件一致。

### 模块 gate 的基线审计与修复

b3d064fe 对同一项目函数导入夹具在生成阶段先报“名称 f 没有动态值槽”，不能到达相同产物门禁；该失败是基线对项目函数模块尚无 hook/静态函数支持，不是 weak 门禁失败。基线支持的 namespace 数据导入 O1 NativeBuild 门禁通过（linux-baseline-gate.log）；同时本批带标项目函数模块 O0–O3 NativeBuild 均已通过。问题属于本批新增路径保留 weak Runtime 组件的遗漏，已用现有 ABI 符号修复。

IR 组件集合保守包含 weak，但 O1+ `--gc-sections` 可裁掉通用值路径中未实际使用的 weak-release。修复仅对启用标的动态产物在 `llvm.used` 合并保留现有 `xiao_runtime_value_release_weak`，且 ELF linker 接收对应 `--undefined` root；与现有元数据保留机制同理。不修改 Runtime、ABI、错误码、registry 或产物门禁，不添加运行期假调用。已删除测试中的直接 Toolchain fallback：Linux O0/O1/O2/O3 均必须 NativeBuild 成功后实际运行，现已全部通过；Windows 同样通过。已有元数据 llvm.used 合并成一份，避免并发元数据重复全局。

### 锁与工程门禁

core/rust/Cargo.lock 与 tests/benchmarks/Cargo.lock 各仅新增 codegen 的 xiao-syntax 依赖，未更新任何依赖版本。cargo check --locked 对 core workspace 和 benchmarks 均通过。check:lock 原命令含 git diff --exit-code；为了验证“Cargo 不再改写预期锁文件”，仅临时暂存这两份锁、执行原命令（通过）、随后恢复原暂存状态；未 commit，最终两锁为未暂存变更。见 check-lock-final.log、core-lock-final.log、benchmark-lock-final.log。初次未暂存原命令的预期失败日志 check-lock.log 保留。

macOS 实测仍待 CI，25-2 用户文档/教程/最终回归未完成；两项 Linux 遗留差异已修正，不再保留直接工具链替代门禁。最终测试数以 checks.json 为准。


## Archive note

Large regenerable binaries/objects/generated IR (>1 MiB each) from this batch were moved to `G:/XiaoArchive/25-label-fhook/entry-20261216/` preserving relative paths; logs, JSON summaries, checks and comparison reports remain in this directory.


## 25-2 用户文档与最终本地回归

基线 HEAD `703ebc30`，分支 `codex/25-label-fhook`。本轮只修改文档、示例文件和 driver 中的示例测试入口；未修改产品实现、Runtime ABI、错误码、自动 registry、限额或根 README，未 commit/push/发布。既有 `.codex-tmp/` 未清理或纳入交付。

### 用户文档

- 新增 [函数标与监视变量](../../../../UseDocs/language/functions/labels.md)，frontmatter 为 `draft`，未加入 `docs/module-registry.json`。涵盖两种标形态、命名域/前向绑定、连续标链、精确 `# @` 拼写、未知/畸形标、nochak、两种引用与路径、bool/int/只读、诊断 message_id/阶段、可见性、状态寿命、模块初始化、relaxed 原子和溢出。
- [函数主题索引](../../../../UseDocs/language/functions/README.md)新增阅读入口；[函数错误](../../../../UseDocs/language/functions/errors.md)删除旧“原生待实施”专项说明，链接新页。
- [词法注释](../../../../UseDocs/language/lexical/comments-and-indentation.md)、[表成员与可见性](../../../../UseDocs/language/tables/members-and-visibility.md)、[并发](../../../../UseDocs/language/concurrency/README.md)同步导览与边界。现有 verified 状态没有被用来给新专项页背书。
- 更新 [25 计划](../../../25-label-fhook-plan.md)顶层状态与 25-2 实施记录；历史各批“未完成”语句保留其时间上下文。

### 示例真实执行

新增 [顶层递归示例](examples/moni-freq.xiao)和[表实例共享计数示例](examples/table-shared-state.xiao)。真实前端 → 生产 VM driver 执行；文档中的完整代码块与执行文件做逐字校验（统一 CRLF/LF），避免页面与测试漂移。执行入口为 `core/rust/crates/xiao-driver/tests/label_fhook_vm.rs::documentation_examples_run`。

| 示例 | stdout（每项一行） | exit | 平台 |
| --- | --- | --- | --- |
| moni-freq | false / 0 / 17 / 17 / true / 5 | 0 | Windows、WSL/Linux VM |
| table-shared-state | false / 0 / 1 / 2 / true / 2 | 0 | Windows、WSL/Linux VM |

[Windows 最终示例原始日志](documentation-examples-final.log)、[WSL 最终回归/示例日志](25-2-wsl-regression-final.log)。首次试跑误用 `[Counter]` 单例表再 `new`，前端正确报 X05-TYPE-004；示例改为 `[[Counter]]` 后通过。[失败原始记录](documentation-examples.log)保留，没有修改产品实现来迁就示例。

### 工程命令与证据

构建统一 `-j 2`，没有全 workspace 或 LLVM 重构建。完整命令、退出码与汇总见 [25-2 checks](25-2-checks.json)；原始日志不替代统计。七个核心 crate（syntax/types/i18n/ir/bytecode/vm/codegen-llvm）独立完整测试 695 通过、0 失败、15 既有环境 ignored；driver 24/25 专项 28 通过、6 常规 ignored，其中 5 原生项已显式另轮运行并通过，不把 ignored 当作执行证据。

八个受影响 crate 的完整本地测试最终退出码 0：**1311 通过、0 失败、92 ignored**（160 个测试/文档测试块）。包含 driver 全部非 ignored 集成测试、24 指令、25 前端/VM/归档/默认关闭基线与原生 IR 契约。Windows/WSL 专用真实原生分别 5/5 通过，WSL VM 14/14 通过。docs/usedocs/layout、fmt、Clippy `-D warnings` 均通过；覆盖率 90.53%，公共 API 100%，既有覆盖率警告保留在日志中。

| 命令/范围 | 日志 |
| --- | --- |
| `bun run check:docs`（含 DevDocs 链接） | [docs](25-2-docs.log) |
| `bun run check:usedocs`（含 UseDocs 链接/frontmatter） | [usedocs](25-2-usedocs.log) |
| `bun run check:layout` | [layout](25-2-layout.log) |
| `bun run check:coverage` | [coverage](25-2-coverage.log) |
| 八个受影响 crate 全测试（非 ignored） | [crate tests](25-2-crate-tests.log) |
| 七个核心 crate 独立全测试（含 doctest） | [core regression](25-2-core-regression.log) |
| driver 24 指令/25 VM/归档/无标基线/IR 契约 | [focused regression](25-2-focused-regression.log) |
| `cargo fmt --all -- --check` | [fmt](25-2-fmt.log) |
| 八 crate `clippy --all-targets -j 2 -- -D warnings` | [clippy](25-2-clippy.log) |
| Windows 专用原生五项（显式 `--ignored`） | [native final](25-2-windows-native-final.log) |
| WSL 专用原生五项与 VM 十四项 | [WSL final](25-2-wsl-regression-final.log)、[复现脚本](25-2-wsl.sh) |

Windows 原生首轮 4 项通过、1 项因环境缺 `XIAO_OPT` 在启动工具前 unwrap 失败；补上现有 LLVM 的 `opt.exe` 后完整 5 项通过，[首轮日志](25-2-windows-native.log)保留。WSL 初次命令行转义失败记录于 [首轮启动日志](25-2-wsl-regression.log)，最终通过文件脚本执行。原生两平台仍使用既有 NativeBuild 门禁，项目模块 O0–O3 均通过，不使用直接工具链替代构建门禁。强制内联与溢出夹具沿既有专用测试使用 Toolchain。

### 未覆盖与 25-3 收口建议

macOS 本地不可用，没有编译或执行；三平台文档门禁尚未全跑，本轮文档门禁在 Windows 运行。UseDocs 新页保留 `draft`，后续 25-3 建议在受控 macOS 执行原生 O0–O3、原子/内联、溢出、模块与默认关闭基线，并补三平台文档门禁，再评估是否提升文档状态；不自动注册模块。

现有动态原生默认/关键字/varargs/kwargs 与普通函数值槽仍有接受边界；带标/无标保持同样拒绝，不宣称本轮支持。跨模块表方法未暴露声明接口时 003；没有嵌套表、用户重置或可写监视变量；relaxed 不承诺跨线程立即可见。大规模压力和所有异步形态未穷举。新的双实例示例证明 VM 行为，不代替同形态原生验证。

### 25-2 Linux CI 无标基线修正

CI `49563308373` 与 maintenance `49563152810` 的 Linux workspace 均在 `plain cache index` 断言失败。旧基线在 Windows 捕获；缓存 request key 含完整 IR 的源码路径，除路径分隔符外，checkout 的绝对路径也影响键。直接在 Linux 不同 checkout 下重新捕获仍不能作为稳定基线，已通过实际失败验证，日志保留。

公共 IR/TAC/bytecode/.xiaoc 比较不变；原 Windows cache-index/.xar 原字节移动到 `b1-baseline/windows/`。用 `git archive 91fb71a4` 提取干净产品源码，仅注入 [捕获测试](25-2-linux-baseline-capture.rs) 和公共基线数据，在 WSL 捕获 `b1-baseline/posix/` 四个文件。输入固定为 `/tmp/xiao-25-default-off-baseline/{plain,table}-project/main.xiao`，每次使用新 cache_root。固定输入路径使键不依赖 `CARGO_MANIFEST_DIR`，该宏仅定位仓库里的只读基线文件。Windows 保留原历史输入路径以比较原基线，不冒称 Windows checkout 路径可任意变更。POSIX 基线也用于 macOS 的同路径严格比较，但 macOS 尚未实际复验，待 CI；没有跳过或忽略字段。

旧提交捕获后再次只读比较通过；当前代码在另一 checkout 下比较及重复运行通过。Windows baseline+VM+24 指令回归通过；WSL baseline+VM 回归通过，均 `-j 2`。命令、摘要和原始日志见 [修正 checks](25-2-baseline-fix-checks.json)、[旧提交固定路径捕获](25-2-linux-baseline-fixed-capture.log)、[Linux 重复运行](25-2-baseline-fix-linux-fixed-final.log)、[最终 POSIX 测试](25-2-baseline-fix-posix-final.log)、[Windows 回归](25-2-baseline-fix-windows-final.log)。未改产品代码、缓存键算法、归档格式或运行语义，未 commit/push。

maintenance [任务状态](25-2-maintenance-jobs.json)显示仅 Linux workspace 失败；Windows/Linux/macOS 原生差分、安全与 Windows 产物大小任务成功。[maintenance 失败日志](25-2-maintenance-failed.log)与 [workspace gates 失败日志](25-2-ci-failed.log)均只报告该测试。Linux workspace 在失败处停止，后续测试不算已通过；本轮另跑 VM 补证，但没有声称全部 CI 已恢复。仍需推送后重新运行这两类 CI。
