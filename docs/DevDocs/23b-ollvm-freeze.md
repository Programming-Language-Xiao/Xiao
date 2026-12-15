# 23B-0：混淆工具链与 CLI 设计冻结

23B-2复审R6–R9实现增量：[回执](assets/23b/entry-20261213/r6-r9-fixes.md)。链接选择逐manifest目录、目录内共享优先；严格clang计划消除隐式搜索目录，仅执行固定linker。TAPI严格头/字段/UTF8/8MiB，库存20000条目/16层/2GiB、全链接递归4096节点/512MiB/32层并共享build deadline；身份含rustc版本。原编译/IR预算不变，macOS待本次代码重新dispatch，不将run49217932087计为本次通过。

23B-2后续批准实现：GNU脚本GROUP/INPUT/AS_NEEDED内相对文件名及-lNAME仅解析manifest显式目录，唯一canonical路径、递归内容摘要、环及32层深度约束，未知指令仍拒绝；Linux启动对象前后列表分开绑定，Windows既有顺序不变。WSL真实control-O0-fla成功，平台quick2最终结果及macOS待dispatch边界见[链接回执](assets/23b/entry-20261213/link-binding.md)。

23B-2实现增量见[链接内容绑定](assets/23b/entry-20261213/link-binding.md)：混淆+Runtime时CLI受信本地rustc探针；核心按实际文件绑定库、严格GNU系统脚本和TBD内容，TBD系统install-name残余显式记录。R1拒绝、R3限域、nostdlib/禁LTO不变。Windows实际CLI成功；WSL相对libgcc脚本阻断，macOS待新dispatch，不把部分证据写成完整通过。

R3后续书面裁定：[受信本地构建风险接受](assets/23b/entry-20261213/review/r3-acceptance.json)，星崽限23B接受校验/执行间路径TOCTOU，残余high、release_authorized=false；不用于远程/多租户/不可信构建。CLI入口恢复，权限检查保留尽力记录、固定摘要/前后哈希及R1/R2失败关闭不删；原独立复审结论等待独立会话复核，不由实现者改写。

独立复审整改增量：[R1–R4](assets/23b/entry-20261213/review-fixes.md)。本批混淆若请求辅助IR，在发布前OBF-009拒绝，多文件事务留23C；未唯一解析并绑定内容的库、隐式SDK/CRT输入或无法证明受保护的工具路径均失败关闭。CLI受保护发现与跨平台交付未验收，历史三平台成功不表示当前安全准入后已完整复测；保留受限交接而非发布签收。

最新23B产品证据：[macOS run49156803838成功回填](assets/23b/entry-20261213/macos/README.md)，attempt1、HEAD044c464e662967584a353de8213a38ee9dcb8c38；product-arm64与macos-arm64均success，product_complete=true、real_opt_faults_complete=true，**release_ready=false**。三平台有限产品构建/运行证据已具备（Windows/macOS含实际CLI，Linux为产品协议/driver），后文待macOS运行描述是历史状态；全物料缓存/产品端到端故障矩阵、独立复审仍未齐，性能正式门槛留23C，不构成发布签收。

FIX2/3 实现状态见[observer manifest 与 COFF/map 回执](assets/23b/entry-20261213/manifest-fix3.md)：三平台显式 observer-v1，macOS 未生成受控新插件身份前拒绝；Windows 修复 `/Brepro` map 时间戳不一致采用 `/timestamp:0`，保持严格映像校验。macOS 待中枢重新 dispatch，未计通过。

日期：2026-12-13。状态：**已按中枢决定更新设计冻结；等待中枢另开 23B-1，未授权本批产品实现或发布**。本批只写文档，不改 CLI、Runtime、ABI、registry，不 commit/push。下文“冻结”是后续实现的设计约束，不表示现有产品已支持。标作“待中枢/星崽决策”的项不得由实现 Agent 自行补定。

23B-1 续批：用户已授权在当前工作区继续实现和验证，默认关闭、不发布、不 commit/push；上段为 23B-0 历史状态。协议/身份候选见[具体格式提案](assets/23b/entry-20261213/implementation-proposal.md)，本次进度和未覆盖见[23B-1 回执](assets/23b/entry-20261213/README.md)。固定插件缺实际变换计数，覆盖不可证必须失败关闭，不得把实现候选写成验收完成。

2026-12-14 星崽授权增量：允许固定 xollvm 的只观测统计补丁，补丁不得改变 pass 选择、IR 变换、预算或错误语义，独立差异复审留证据待签收。临时候选预算为 IR 增长 ≤50×、IR 硬上限 64 MiB、一次构建 ≤300 s、编译器 RSS ≤1 GiB；超限失败关闭，不静默放宽。这些是 23C 前实验限制，不是正式发布性能阈值；下文历史待决预算描述以本增量为本批临时授权。

实现回填：Windows GNU 与 Linux 统计插件已重建，独立差异审阅材料及实际成功/拒绝矩阵见[12-14 回执](assets/23b/entry-20261213/continuation-20261214.md)。macOS 未执行，Windows 未构建 MSVC 动态插件（继续冻结 GNU 插件隔离路线）。Windows 资源约束采用 Job 提交内存上限作 RSS 的保守上界，Linux RSS 为 10 ms 进程组采样；不宣称三平台严格瞬时 RSS 证明，不宣称发布验收完成。

后续产品探针：[已注册 macOS 手动工作流产品 job 与三样本矩阵回填](assets/23b/entry-20261213/product-probe-followup.md)。macOS 现增加进程组 RSS 采样实现及真实 CLI 验证工作流，待中枢 dispatch；未执行不计通过。Windows/Linux 各 84 个混淆请求全行均记录成功或零生效/预算拒绝，31 成功、48 零生效、5 预算；全物料缓存、配套身份后故障插件端到端注入和独立签收仍未齐。

中枢本次批准三平台固定工具路线、查重后的 CLI 诊断 001–010、seed 0 拒绝、默认关闭、VM/`.xar`/`.xiaoc` 与零生效拒绝，以及 EXE 唯一原子发布物方案。具名审阅者尚未指定不阻止设计文档，但阻止发布签收；性能阈值留待 23C 基线后书面批准。其余待决项保留。

## 1. 依据与证据边界

- [23 总计划](23-ollvm-obfuscation-plan.md)、[FIX2 README](assets/23a-ollvm/entry-20261213-fix2/README.md)、[冻结增量](assets/23a-ollvm/entry-20261213-fix2/freeze.md)、[开闸建议](assets/23a-ollvm/entry-20261213-fix2/gate-recommendation.md)。
- [星崽来源风险接受](assets/23a-ollvm/entry-20261213-fix2/source-risk-acceptance.json)是晚于开闸建议的范围裁定：允许固定来源的 23B 隔离工具链候选推进，不消除独立安全审阅与发布前来源复核，也不构成产品实现授权。
- 指定的 `entry-20261213-fix2/plans/platforms.md` 在本工作树不存在；替代读取实际的 [FIX platforms.md](assets/23a-ollvm/entry-20261213-fix/platforms.md)，其中 macOS“未执行”已由 FIX2 的 [macOS 回填](assets/23a-ollvm/entry-20261213-fix2/macos-ci.md)更新。缺失路径不伪造为已读文件。
- 对照现有 [toolchain.rs](../../core/rust/crates/xiao-codegen-llvm/src/toolchain.rs)、[CLI parser](../../cli/ts/src/commands/parser.ts)、[优化配置](../../cli/ts/src/config/optimization.ts)与 [CLI 工具发现](../../cli/ts/src/platform/toolchain.ts)：后端接收调用方路径，不查 PATH/CLI 配置；`compile_inner` 验证后直接由 clang 带 `-O<n>` 编译链接，并非直接调用 llc。当前无 opt/混淆接口，指纹主要含版本文本，不能充当本设计的工具内容身份。parser 的 build 只接收 `.xiao`，支持 `-xar`、`--emit-llvm`、O0–O3，不识别混淆参数。

23A 有限证据：三平台真实控制流/能力拒绝/除零各 96 行；Linux HTTP/显式 close 32 行；Linux/macOS 低 Runtime 样本各 32 行。固定种子重复 IR 不是最终二进制复现；每行五次运行不是五次独立编译。Windows 没有同等 FIX2 最终有效性复测，三平台 HTTP/TLS/取消/资源完整矩阵未齐。本文不升级这些结论。

## 2. 工具交付与来源

### 2.1 正式路线选择

**中枢已批准：23B 采用 MSYS2 UCRT LLVM 23.1.7 GNU opt + 匹配插件，隔离于 MSVC clang 后端/链接；Linux/macOS 同样固定 LLVM/xollvm 身份。** Windows 不选择专用静态 MSVC opt：它仅有构建方案与成本估算，不能作为已验证交付。以后若转静态 MSVC opt，须另立设计差异审阅、重做身份/依赖/有效性/失败矩阵，不是运行时 fallback。

| 宿主与产物目标 | 冻结工具来源与匹配要求 |
| --- | --- |
| Windows x64 → MSVC x64 | MSYS2 UCRT64 `mingw-w64-ucrt-x86_64-{llvm,clang}` 23.1.7-1 的 GNU opt 与同 SDK 构建的 GNU DLL；LLVM 插件开关 ON、RTTI ON、EH OFF；UCRT、libstdc++/libgcc 等实际递归依赖入闭包。GNU 阶段只交换 IR/bitcode，不向产品或 MSVC 后端链接 GNU 库。MSVC clang/链接工具/Windows SDK/CRT/Runtime 另列身份，IR 保留 MSVC triple/data layout。禁止 GNU DLL 加载进 MSVC opt，禁止修改官方 MSVC SDK 插件开关。 |
| Linux GNU x64 | 固定官方 `LLVM-23.1.7-Linux-X64.tar.zst`，包 SHA256 `bfee2ae6c504a25959214f4af7bfaa7e29b4aaef54f98f59daa3385449c5baf0`；对应 SDK 的 opt 与重建插件；RTTI OFF、EH OFF，保持 C++ ABI 宏，libstdc++/libgcc/glibc/loader 纳入闭包。不得用 apt 的 23.1.8 快照替换。 |
| macOS ARM64 | 固定 Homebrew LLVM 23.1.7_1 的 formula/bottle 与递归依赖快照，禁止滚动安装后仅凭版本号接受。ARM64 opt/dylib 同 SDK，libc++、EH OFF，RTTI 从 SDK 实际配置核验并与插件一致，不以 Linux 配置类推。记录 Xcode、SDK、deployment target、libLLVM install name/rpath 与系统依赖。不能复制其他平台插件或只改 IR triple。 |

Windows LLVM 主包 SHA256 `ad51260e12e064c8e503d6dcf71932ee087d57ad293c1a0f5aec3297f7571d32` 仅覆盖主包，不能代替全部依赖。macOS formula/bottle 固定值见 FIX platforms.md；最终安装内容以 FIX2 [macOS host identity](assets/23a-ollvm/entry-20261213-fix2/macos/host-identity.json)为技术基线。Linux 对应 [host identity](assets/23a-ollvm/entry-20261213-fix2/linux/host-identity.json)。这些是探针身份，不是已签名的产品工具包。

每个平台交付一个配套、版本化工具包清单：原始下载地址/包版本/包摘要、SDK 与头/CMake 配置、opt/插件/llvm-as/clang/llc/链接器/编译器的 SHA256、CMake cache、插件 API 版本、宿主架构、目标集合、CRT/C++ ABI/RTTI/EH、递归动态依赖和系统依赖最低版本、构建命令、补丁顺序与摘要、许可证/NOTICE。静态依赖也登记来源。记录 Rust 编译器和 Runtime，但不能以 Rust 自带 LLVM 22 身份证明 opt 23 插件兼容。

### 2.2 受控加载与签名

仅构建时外部 opt 进程加载一个清单内的绝对路径插件；运行产品不需要插件。CLI 不接受任意 pass pipeline、任意插件列表或透传 opt 参数。工具包在受控只读目录，启动前验证清单、文件内容、ABI 配套、依赖解析和签名；核验后不得从可变路径替换文件。ABI 预检通过仍需真实加载探针与 verifier，不能只比较 `--version` 首行。

清除影响加载的非必要继承环境：Windows 使用受控工作目录与最小 PATH，仅允许工具包目录和登记的系统目录，不依赖当前目录搜 DLL；Linux/macOS 不继承用户的 `LD_PRELOAD`/`LD_LIBRARY_PATH`/`DYLD_*` 注入，依赖限定到清单内 rpath/install name 与登记系统目录。不得为加载成功关闭系统签名检查或全局清除 quarantine。用子进程隔离崩溃，不把隔离称为恶意插件沙箱。

发布工具包必须有可验证的签名清单及 SHA256：Windows 校验 Authenticode 签名/签发者，macOS 校验代码签名、Team ID 和分发所需 notarization，Linux 校验签名清单；摘要本身不证明来源。签名身份、信任根与轮换/吊销机制**待中枢/星崽决策**，未补齐不发布。探针的无签名/本地签名不得冒充发布签名。

### 2.3 固定源码与风险接受边界

固定 xollvm commit `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1`，tree `c18e4bc9fc2b770f7957dbbedddb15b32c7910ed`，以 [282 文件清单](assets/23a-ollvm/entry-20261213-fix2/source/files.json)和 [源码身份](assets/23a-ollvm/entry-20261213-fix2/source/identity.json)为准。tree 是未打补丁基线；已归档 CMake 补丁必须另记摘要/应用次序/应用后树身份，不能将 dirty 状态描述成原树。源码追源的 history patch 是审计资料，不全部作为构建补丁应用。

根许可记录为 `Apache-2.0 WITH LLVM-exception`，保留许可文本、逐文件声明、NOTICE 和修改记录。46 文件内容对应、236 文件来源不可证、独立签收 0/282 的事实保留；内容对应不等于作者/授权证明。星崽接受的 high 风险仅覆盖该固定集合的 23B 候选，不授权自动升级、替换来源、GPL 候选或其他不明来源代码，也不表示已证明自有。任何源码/补丁/依赖清单变化、CVE 或供应链公告触发差异复审；发布前独立安全审阅及最终来源复核不可被风险接受替代。

### 2.4 第三方与来源披露

固定 xollvm 的 282 文件中有 **236 个来源不可证**。星崽于 **2026-12-13 书面接受该来源风险，仅限 23B**；这不是来源已证明，也不是发布授权，见[风险接受原记录](assets/23a-ollvm/entry-20261213-fix2/source-risk-acceptance.json)。鸣谢 **xollvm 作者与贡献者**；贡献者可通过 [Xiao Issues](https://github.com/Programming-Language-Xiao/Xiao/issues) 联系我们，提供来源、署名或授权线索。鸣谢不代表已确认所有文件的作者或授权链。

## 3. CLI 与配置冻结

以下为后续实现目标，不注册新 ABI/能力位，不改 `.xar`/`.xiaoc` 格式。

| 项 | 冻结规则 |
| --- | --- |
| 使用范围 | 只允许 `xiao build <source.xiao>` 原生可执行文件。`run`、VM、REPL、test、`build -xar`、`.xiaoc`/`.xar` 输入显式请求均确定拒绝，在执行/编译用户代码之前停止。`--` 后应用参数仍按既有规则传给应用，不误判为 Xiao 开关；help/version 保持既有非执行语义。 |
| 开关 | 精确识别 `-fla`、`-bcf`、`-sub`，任意组合共七个非空集合；重复同开关幂等去重，不重复执行 pass，不按 CLI 顺序执行。不引入拼接短选项、大小写别名或 `=true`。未知形式拒绝。 |
| 默认 | 三开关全关，无混淆时不要求安装 opt/插件，不改变既有管线；环境中的工具路径不能隐式开启混淆。仅给 seed 而未给任何 pass 拒绝。 |
| 顺序/参数 | 去重后固定 `substitution(loop=1)` → `bcf(prob=100,loop=1)` → `flattening(minBlocks=2)`，只执行所选项；固定 `obfuscation,verify` 入口及 `obf-all`、deterministic、verify 模式，禁其余 pass 与 RDTSC stretch。参数组作为版本化构建计划；不是任意可调产品参数。 |
| O 级 | 支持 O0–O3，包括 O0；沿用现有 CLI > 项目 > 全局 > 内建 O0 的优化级解析与现有重复 O 级行为，不新增字面 `-Ox`。O 级控制混淆前普通优化与机器后端级别，O0 不代表关闭显式混淆；优化已消去可混淆结构时按零生效拒绝。 |
| seed | `--obf-seed <十进制>` 或 `--obf-seed=<十进制>`，只出现一次；仅 ASCII 数字，范围 1..18446744073709551615。uint64 的 **0 明确拒绝**，避免上游特殊随机语义；负数、符号、空白、小数、十六进制、溢出均拒绝。无显式 seed 时固定为公开值 1。TS 必须无损解析/传递，不经 Number 截断；跨协议表示待中枢批准，不自行冻结协议字段。 |
| 工具配置 | `XIAO_OPT` 是显式 opt 路径覆盖，未设置时只取已验证工具包清单中的 opt；显式空值/不存在/身份不符直接拒绝，不回退 PATH。插件仅来自该配套清单，无 `XIAO_OBF_PLUGIN` 或项目/全局任意路径配置。`XIAO_CLANG` 等既有覆盖在混淆分支仍须满足批准工具包身份/目标约束，不能绕过配套检查。路径由 CLI 解析验证后注入后端；后端不读环境或配置。 |
| 输出/日志 | 帮助及 JSON 成功回执反映实际 pass 集合、顺序/参数版本和构建身份；不把请求等同于生效。普通日志与错误不回显 seed/完整配置或原始 argv；seed 进入受控身份/缓存记录，公开说明其不是秘密。不沿用总计划中“帮助 JSON 包含开关”推导为允许完整日志泄露。 |
| emit IR | `--emit-llvm` 在混淆分支仅在 EXE 原子发布成功后写出通过最后 verifier 的混淆 IR；它是可选辅助输出，不参与原子发布，不作为成功引用。EXE 发布失败时不写新公开 IR，不把混淆前 IR 放在请求输出路径。无混淆分支保持现状。 |

### 3.1 生效与跳过

预先按稳定函数身份形成必需函数集合：Xiao 生成且有定义的用户函数；声明、外部 Runtime/启动 shim、元数据不混淆。普通优化已删除的函数记录原因，不伪造生效。每个所选 pass 对每函数记录 eligible/changed/skipped 和可复核原因、变换计数；不符合结构（如 FLA 块数不足）可显式跳过，预算不足或内部不支持不能悄悄算正常跳过。

任一所选 pass 在全部必需函数中 eligible 为零或实际变换为零，整个请求拒绝；不能以其他 pass 生效掩盖。eligible 函数出现未解释漏处理、pass 报错或必需覆盖无法证明亦拒绝。并不要求每函数都适用全部 pass。实现若需新增统计/插桩补丁，须登记源码差异并复审，现有上游不具备该证明时不直接开放开关。

计数不得来自 ModuleID、文件路径或摘要差异。发布验收另需低 Runtime、pass 专属样本的最终机器指令证据，不能以 IR 增长或对象哈希不同替代；后端仍可能折叠。逐 pass 机器码判据和必需函数排除清单由独立技术主审确认，**待中枢/星崽决策**，未确认不能宣称有效性验收通过。

## 4. 管线与缓存

冻结顺序：原始 IR verify → `opt default<O0..O3>` → 所选 sub→bcf→fla、混淆内部校验和末尾 verify → 生效/预算检查 → `clang -O<n> -Xclang -disable-llvm-passes -c` 仅机器后端 → 对象与既有 Runtime/启动对象链接 → 产物身份/完整性验证 → 发布。混淆分支要求独立 verifier；不以编译成功替代验证。暂不增加 llc 备选分支，避免两套未经同等验证的行为。

混淆后禁止默认 IR 优化、链接期 IR 优化及 LTO/ThinLTO；有效配置 `allowLto=true` 或链接参数要求 LTO 时明确冲突拒绝，不默默覆盖。Runtime 等参与链接归档不得携带可触发 LTO 的 bitcode 成员。对象链接仍可进行既有目标链接行为，但不得重新优化混淆 IR。Runtime 是既有外部库，不承诺整个 EXE 或 Runtime 本身均被混淆。额外普通优化只可作为验收负面对照，不能进入交付管线。

缓存键必须包含以下规范化内容，而非仅版本首行或路径：

- 源码/导入闭包、核心/codegen 构建身份、输入 IR 摘要；xollvm commit/tree、282 文件 manifest、实际构建补丁摘要/顺序/应用后身份。
- 所有实际工具二进制 SHA256、SDK/头/配置、插件、编译器/链接器、递归依赖闭包、CRT/RTTI/EH/C++ ABI、系统 SDK 身份。
- 核心/HTTP 等 Runtime 归档与组件清单、启动 shim/诊断组件身份、Rust 工具链、按原顺序的 native-static-libs 与全部链接输入。
- 宿主/目标 triple、架构/CPU/features、data layout、deployment target、O 级、混淆启用位、规范 pass 集合/顺序/参数版本、无损 seed、稳定模块/函数随机派生规则、后端禁 IR 优化及禁 LTO 策略版本。

随机派生只用 seed 和稳定模块/函数身份，不用时钟、工作目录、输出文件名或进程状态。身份内容哈希不含安装绝对路径；路径用于受控诊断。构建身份/缓存必须有独立混淆域和版本，清单/参数/seed 任一变化强制失效；读取失败或身份不完整时拒绝混淆缓存命中，不能沿用 `<unreadable>` 身份。

旧产物缺少混淆身份一律解释为“无混淆”，不得满足混淆请求；仍按旧 ABI/格式读取，不修改能力闭包。缓存命中也需校验内容摘要、完整成功回执和生效记录。中枢批准原生元数据内嵌于 EXE；具体内嵌字段/版本、CLI→核心协议扩展、seed 无损编码仍**待中枢批准**，本批不新增 ABI/归档字段或 registry 状态。

## 5. 失败关闭与原子发布

每次构建使用目标文件系统上独占 staging；工具只写 staging，失败绝不调用未混淆 fallback。校验/混淆失败后不调用后端；后端失败不链接；链接或产物校验失败不发布。超时/崩溃需收割子进程并停止本次构建；不能把部分输出放进成功缓存。IR/对象/临时 EXE/身份在失败时清理或仅留受控失败证据，不被发现为有效产物。

旧 EXE **保留原字节，不预删、不覆盖、不执行、不计为本次成功**。失败回执明确“本次未发布；目标如已存在则为旧产物”，构建返回非零；自动化只根据本次成功回执取得产物，不能按目标存在性判断成功。测试必须预置旧 EXE 并比对失败后摘要。这个规则避免失败时破坏用户已有文件，也避免把旧文件冒充混淆产物。

**中枢批准原生 EXE 为唯一原子发布物，原生元数据内嵌。** 所有阶段通过才同卷原子替换目标；锁定/权限失败视为发布失败并保留旧版本，不采用删除旧文件再移动。并发同目标、进程中断和断电恢复必须做到观察者只获得完整旧 EXE 或完整新 EXE；发布完成前不写成功回执/成功缓存。

可选 `.ll`/身份侧文件仅在 EXE 发布成功后写入，不是权威身份或“成功”引用，失败不得留下本次“成功”引用。辅助文件写入失败须明确报告“EXE 已发布、辅助输出失败”，不能谎称 EXE 已回滚；不得生成成功辅助回执，部分侧文件清理。旧侧文件不得被当作本次身份依据，权威信息读取内嵌元数据。若实现发现必须多文件一致发布，**停止并回报中枢**，不得擅自采用多次 rename、代目录引用或放宽一致性。

### 5.1 拒绝矩阵与已批准诊断编号

中枢已批准下表 CLI/工具链诊断。2026-12-13 对本工作树其余文件执行 `rg -n 'X11-CLI-OBF-00[1-9]|X11-CLI-OBF-010' . --glob '!23b-ollvm-freeze.md'` 查重，无既有命中，保留完整前缀编号 001–010；其他 X11 类别相同数字后缀不是同一编号。本批仅文档确认编号，未写 registry/产品代码，不新增 Runtime 错误或退出码。23B-1 落地前再次查重，若并行工作占用则回报中枢协调，不覆盖既有编号。参数错误沿用现有 usage 退出类别，工具/变换/发布失败沿用现有基础设施非零类别。文本与 JSON 使用同一 code/stage/reason，原始第三方 stderr 只作受控附件，不以不稳定英文文本当错误身份。

| 注入/拒绝原因 | 已批准编号 | 阶段与必须结果 |
| --- | --- | --- |
| 非原生入口、seed 非法/孤立/重复、未知混淆形式 | `X11-CLI-OBF-001` | 参数预检，无用户代码执行、无工具启动、无新产物 |
| 缺 opt/插件、显式路径失效 | `X11-CLI-OBF-002` | 工具预检，禁止后端/发布 |
| 错版本/ABI/架构/CRT/RTTI/EH，清单/签名/依赖不符 | `X11-CLI-OBF-003` | 身份或加载预检，拒绝继续；真实错 ABI 加载仍需隔离注入 |
| 已匹配插件加载/注册失败 | `X11-CLI-OBF-004` | opt 阶段，禁止后端/发布 |
| pass 崩溃、异常退出 | `X11-CLI-OBF-005` | 收割进程，禁止后端/发布，不无混淆重试 |
| 原始/普通优化后/混淆后非法 IR | `X11-CLI-OBF-006` | 记录具体 verify 阶段，禁止后续阶段 |
| 时间、RSS、IR/对象膨胀预算超限 | `X11-CLI-OBF-007` | 终止本次构建，禁止预算跳过后发布 |
| 任一所选 pass 零生效/覆盖不可证 | `X11-CLI-OBF-008` | 生效检查，禁止后端/发布 |
| LTO/混淆后普通 IR 优化冲突 | `X11-CLI-OBF-009` | 构建计划预检，拒绝执行 |
| staging/链接后校验/原子替换失败 | `X11-CLI-OBF-010` | 记录 publish 或 artifact-check 阶段，旧产物保持完整，无成功回执 |

普通后端/链接失败保持既有工具错误类别并标明阶段，不为混淆重定义全部现有错误。优先级按参数→配置/计划→身份→verify→变换→生效→后端→链接→发布的依赖顺序，首个失败阻止后续阶段，不让清理失败覆盖主因。它是构建诊断顺序，不修改语言 Runtime 错误优先级。预算数值尚未签收，不能自行设无限预算或写成已支持资源限制。

## 6. 验收与发布门槛

23B 实现获中枢另行授权后补工具/CLI/缓存/事务/拒绝测试；23C 补完整语义与性能；23D 补三平台交付/文档；23E 最终签收。未完成前保持默认关闭，不宣称发布就绪。

| 验收面 | 必需证据及通过条件 |
| --- | --- |
| CLI 与默认分支 | 三平台 O0–O3 × 空集合及七个非空集合；重复/排列归一化、uint64 最大值/0/溢出、seed 孤立、非原生拒绝；未开启时不查 opt，既有 CLI、VM、`.xar`、`.xiaoc` 行为与 B8 入口不回归。 |
| 语义与宿主副作用 | 与同 O 级未混淆基线逐字节比较 stdout/stderr、退出码、错误码/错误优先级；整数/浮点/容器/分支/循环/清理、panic/abort 边界；能力拒绝发生在文件/网络/进程/环境等宿主副作用之前，对端计数和主机观测均为零，不以空 stdout 推定。 |
| HTTP/TLS/生命周期 | 三平台受控 HTTP/1.1 与 TLS 证书/验证失败；取消各阶段注入、超时、close/取消竞争、drain、重复 close、response/client/server 清理；所有成功/失败/取消/panic 路径资源计数最终归零。复用 B8 已冻结断言/错误顺序，不改协议/ABI/限额，不以 finally 被执行代替归零。 |
| 有效性 | 真实 Xiao 与低 Runtime、各 pass 独立可命中样本；保存逐函数 eligible/changed/skipped 与最终机器指令指标。补 Windows FIX2 缺口；负例常量折叠/不适用结构必须按零生效拒绝。不能把三开关全开的一项变化当三项均生效。 |
| 不同种子与复现 | 至少 seed 1、2、uint64 最大值；相同身份/seed 在不同工作目录、输出名、独立编译中比较完整最终未签名二进制字节/SHA256；不同 seed 在可随机化固定样本上证明真实结构/指令差异且语义相同，不要求所有程序不同。固定路径映射、COFF 时间戳、Mach-O UUID、ELF build-id 和链接非确定性；不能删头后称最终产物逐字节复现。代码签名/时间戳后的分发包另记摘要，区分构建复现与签名非确定性。 |
| 性能基线 | 三平台代表性算术/控制流、容器、HTTP/TLS/取消负载，空集合与每个非空集合、O0–O3；每格至少五次清空构建缓存的独立完整编译，另测运行；保存原始耗时、峰值 RSS、EXE/对象体积、吞吐/延迟及中位数/离散值，固定机器/工具/负载/预热策略。五次运行不能替代五次编译。 |
| 失败与事务 | 覆盖 5.1 全矩阵、缺工具、后端/链接失败、并发/中断/锁定输出；每行断言调用序列、非零稳定诊断、无新发布/成功缓存、旧 EXE 摘要不变。缓存键逐项变化造成 miss，旧产物不可命中混淆缓存。 |
| CI 与 B8 入口 | Windows MSVC x64、Linux GNU x64、macOS ARM64 全部真实 host 生成 IR/Runtime、编译及运行；记录 run/job/attempt/head、runner/SDK/工具与 artifact manifest 摘要、失败/重试，不用 job 上传成功代替断言成功。保留 B8 fast/full、HTTP/TLS 教程与取消/drain/close 入口主审回归；既有 macOS 波动按原 B8 政策记录，不跳过断言或放宽容差。 |

性能正式上限与构建时间/RSS/体积/运行预算 **待中枢/星崽决策**：前批体积/构建 >3×、运行 >2× 只是复审触发候选，不能当已批准阈值；先补上述基线，再书面批准阈值和超标接受。资源预算的测量/终止方式也须有三平台证据。

## 7. 责任与待决清单

| 决策/签收 | 具名状态与放行条件 |
| --- | --- |
| 发布责任人与固定来源风险接受 | **星崽**，依据书面接受记录；仍需最终发布签收，不由本 Agent 代签。 |
| 独立供应链/许可与加载安全审阅者 | **待中枢/星崽决策：指定具名人员**，不得用“安全组”占位冒充已签收；需独立审阅 282 文件缺证、通知/依赖闭包、签名/加载与残余 high 风险。未具名/未签收不发布。 |
| 工具链/有效性技术主审与 B8 入口主审 | **待中枢/星崽决策：分别具名**；签收逐 pass 机器码判据、函数排除边界与 B8 生命周期/错误优先级证据。 |
| 实现授权与协议/身份字段 | 路线、查重后诊断 001–010 和 EXE 唯一原子发布方案**已获中枢批准**；协议/内嵌身份具体字段仍待批准，等待中枢另开 23B-1 实现。本文不新增 Runtime ABI/错误/能力。 |
| 签名/预算/发布 | **待中枢/星崽决策**：签名主体与信任根、正式性能/资源预算；完成独立审阅、最终来源复核及三平台验收后才可签收发布。 |

冻结结果：路线、CLI 行为、pass 参数/顺序、seed 0 拒绝、默认关闭、管线、缓存隔离与失败关闭原则已写明；待决项保持阻断对应签收，不以推测填写姓名或批准状态。下一批不得把本设计文档、23A 技术通过或来源风险接受中的任意一项单独当作产品开闸令。

### 下次 root README 更新清单

- [x] 根 README 已加入第三方与来源披露：固定 xollvm 282 文件中 236 来源不可证；星崽 2026-12-13 书面接受风险仅限 23B，不是来源已证明或发布授权；鸣谢 xollvm 作者与贡献者，并提供 [Xiao Issues 联系方式](https://github.com/Programming-Language-Xiao/Xiao/issues)。后续更新必须保留该边界及风险接受引用，不得将其改为来源已证明。

23B-2链接计划追加修复：固定SDK复现测试显式ignored，WSL单独--ignored执行；严格拒绝裸库名/-l、框架、响应文件等未绑定搜索输入，多命令/非固定工具计划失败关闭。Windows/WSL原始证据及最终quick见[整改追加回执](assets/23b/entry-20261213/r6-r9-fixes.md)。macOS须本修订重新dispatch，不由历史run代签；R1/R3/限额不变。

23C-0入口：[23C硬化执行计划](23c-ollvm-hardening-plan.md)。23B最终仅restricted_handoff_to_23c，full_23b_acceptance=false、release_authorized=false；本批R7/R8前置硬化不改变候选限额或既有冻结边界，macOS历史run49233884665不覆盖本修订。

23C-4A（2026-12-15）书面增量：星崽“接受128膨胀”，固定候选本地受信编译测试的 IR 增长现为128×；50×为历史临时候选。64MiB/300s/单编译器RSS1GiB不变，无pass/O自动例外。批准见 docs/DevDocs/assets/23c/entry-20261215/perf/threshold-approval.json（仓库相对路径）；原提案SHA与历史数据不改，macOS/对抗语料/独立复审pending仍阻止发布与最终签收。
