---
id: tooling.cli.build
title: xiao build 原生与归档构建
status: verified
audience: developer
module: ts.xiao-cli
stage: 11X0-E/18B
related:
  - README.md
  - shell.md
  - packaging.md
  - debug.md
  - ../../../DevDocs/11x0e-build-and-toolchain.md
---

# `xiao build` 原生与归档构建

`xiao build` 读取真实的 `.xiao` 源码，经 TypeScript CLI、Rust 核心协议和
`FrontendNativeDriver` 生成 LLVM 原生程序。命令不等待 `xiao run`，也不接受手写 TAC；源码、
配置和目标信息由同一条前端管线处理。

## 命令格式

```text
xiao build -o <output> <file.xiao> [-debug] [--emit-llvm <path>] [-O0|-O1|-O2|-O3]
xiao build -xar <config.xiao|file.xiao> [-o <output.xar>] [-O0|-O1|-O2|-O3] [-debug]
```

`-o`（或 `--output`）指定可执行文件路径，显式路径按原样使用，Windows 不会自动追加 `.exe`。
省略时，默认输出为 `build/<源码基名>`；Windows 仅在默认名上追加 `.exe`，即
`build/<源码基名>.exe`。`--emit-llvm` 可额外保存 LLVM 文本，父目录
不存在时会由构建后端创建。支持 `-O0` 至 `-O3`；缺省按命令行、项目配置、全局配置、
内建 `-O0` 的优先级确定。原生路径使用 clang 对应的 `-O` 参数，并明确报告
`optimization_backend=clang`、`xiao_passes_registered=false`。输入必须是 `.xiao` 文件。

例如：

```text
xiao build -o build/hello.exe examples/hello.xiao
xiao build examples/hello.xiao --emit-llvm build/hello.ll -O0
xiao build -o build/hello-debug.exe examples/hello.xiao -debug
```

## 混淆构建（限域候选，未 verified）

混淆默认关闭，仅供固定工具链的受信本地原生构建。准备好的候选环境可用：

```text
xiao build input.xiao -o output -O0 -fla --obf-seed 1
xiao build input.xiao -o output -O2 -bcf
xiao build input.xiao -o output -O0 -fla -bcf -sub --obf-seed 1
```

`-fla`（控制流平坦化）、`-bcf`（伪控制流）、`-sub`（指令替换）可单选或组合，重复开关去重，执行顺序固定为 sub→bcf→fla，与命令行书写顺序无关。`-O0`–`-O3`仍选择普通优化级别；不会自动开启混淆。先进行默认优化，再执行所选混淆及验证。优化可能消除适用指令，因此同一源在O0可生效，在O1–O3可能零生效拒绝。详见[受限示例](obfuscation-example.md)。

`--obf-seed`为非零uint64十进制字符串，范围1–18446744073709551615，默认1；0、溢出、重复seed或没有pass的孤立seed均拒绝。`xiao run`、VM/REPL、`xiao test`、`-xar`、`.xar`、`.xiaoc`等入口不接受显式混淆。不能用同一命令改为字节码混淆。与`--emit-llvm`同用返回`X11-CLI-OBF-009`，在工具启动/产物发布前拒绝；不支持从混淆构建导出辅助IR。调试/多文件一致性等未支持组合也可能OBF-009，不能删去检查强行构建。

### 身份、种子与缓存

固定源码、seed、核心、工具/插件、SDK/实际链接输入、Runtime/HTTP、源码补丁和策略身份一致时，有限实测中的重复构建可复现并命中缓存；命中仍核验缓存产物摘要和内嵌身份。不同seed的已测有效样本产生不同产物；这不是对任意输入或所有seed逐一不同的数学保证。工具/插件/SDK/Runtime/补丁等进入身份的材料变化使原缓存不可复用，通常新身份miss；若新材料不被接纳则直接拒绝，不能保证任意替换都能构建。完整物料闭包和路径不可变执行证明仍有复审残项。

成功`--json`摘要的`value.kind=obfuscation`携带`cache_hit`、`published`和身份摘要；不公开seed、本地路径或原始第三方诊断。无混淆参数继续普通构建，不查混淆插件、不隐式启用pass；不会因候选文档而改变既有普通产物。相同输入的跨核心/跨平台二进制不承诺相同，核心/目标本身属于身份。

### 常见拒绝

| 稳定code | 含义与处理 |
|---|---|
| `X11-CLI-OBF-001` | 非原生入口、选项/seed/配置非法；先修命令，不自动回退 |
| `X11-CLI-OBF-002` | opt/插件缺失或指定路径不可用；恢复固定配套工具 |
| `X11-CLI-OBF-003` | 工具/依赖摘要、目标、链接内容或构建中材料变化不符；不要禁用身份检查 |
| `X11-CLI-OBF-004` | pass/插件加载或注册路径失败；不等同已证明某个ABI类别失败 |
| `X11-CLI-OBF-005` | 隔离pass进程崩溃/信号退出；保留环境和回执 |
| `X11-CLI-OBF-006` | LLVM输入/输出验证失败等；不是普通语义优化成功 |
| `X11-CLI-OBF-007` | IR增长/硬大小、时间、内存或插件逐函数预算失败；禁止自行提高阈值 |
| `X11-CLI-OBF-008` | 零生效或覆盖/计数不可证；源码含算术不保证产生SUB候选指令 |
| `X11-CLI-OBF-009` | 辅助IR、LTO或其它不支持组合；分开使用普通构建调查 |
| `X11-CLI-OBF-010` | staging、身份读回、缓存或原子发布失败；不将损坏缓存当命中 |

错误的`phase`保留实际阶段，例如`zero-changed`、`ir-growth-or-size`、`obfuscation`，不只看本地化message。CLI参数拒绝与核心阶段不同；有些后端/链接错误仍是`X11-PROTOCOL-007/build`，不能全改称OBF-007。失败不静默降级普通构建。故障输出与退出码通用规则见[诊断结构](../../troubleshooting/diagnostics-structure.md)。

### 成本、适用范围与风险

2026-12-15书面批准的固定候选IR增长上限为128×；IR硬上限64MiB、构建300秒、单编译器进程RSS1GiB不变，插件budget_limited仍拒绝。但插件在预算小且函数无候选时也会置位budget_limited：仅严格零候选记录（`status=ran`、`eligible=false`、`eligible_sites=0`、`transformations=0`、`observation_reason=no_eligible_sites`、`budget_limited=true`）不算限流，且不计入changed/transformations；有候选/变换、其它原因或非`ran`组合仍按`X11-CLI-OBF-007`失败关闭，`budget_limited`非布尔按`X11-CLI-OBF-008`拒绝，缺失该键走既有`ran`分支（冻结观测插件始终输出布尔字段），其它必填字段缺失/类型不符仍失败关闭。零可变换候选本身不构成预算限流。flattening 的结构性跳过仅接受冻结原因 `too few blocks` 与 `too many blocks`，仍不计入 changed/transformations，其它 pass 或跳过原因继续失败关闭。50×是旧回执的历史限制，不能混作当前策略。此批准允许受信本地候选测试，不是发布性能承诺；墙钟/采样RSS与硬预算的计时/统计范围不同。混淆可能显著增加IR、机器指令、EXE体积和运行成本。

单元素示例O0三pass五次冷构建的有限实测如下，来自不同机器/核心/目标，不是平台速度排行或通用程序上界：

| 平台 | IR增长 / 最终IR字节 | 构建墙钟中位 | 采样树RSS最大 |
|---|---|---:|---:|
| Windows x86_64 | 92.29× / 1,277,078 | 44.78秒 | 212.95MiB |
| WSL Linux x86_64 | 99.47× / 1,275,950 | 32.38秒 | 349.88MiB |
| macOS ARM64 | 99.53× / 1,275,938 | 15.85秒 | 387.0MiB |

Windows/WSL该样本EXE分别1,546,240/8,136,960字节，后端对象261,707/459,472字节；不是相对plain的大小比例。用户入口机器指令在4A诊断对照中Windows227→27474、WSL209→27446。数据、采样漏峰/共享页重复/页缓存及观察IO误差见[本地五次基线](../../../DevDocs/assets/23c/entry-20261215/perf-128-revalidation/README.md)、[macOS五次回执](../../../DevDocs/assets/23c/entry-20261215/macos-perf-49492151195/README.md)和[机器码回执](../../../DevDocs/assets/23c/entry-20261215/threshold-128/README.md)。树RSS不是单编译器瞬时RSS证明。

Windows/WSL已做O0–O3×8子集×5语料实际CLI矩阵；macOS有control/denied/error矩阵、4类新语料O0×8子集、三pass与HTTP归档闭环及30次性能记录。成功与OBF-007/008拒绝分开，不声称每格成功。三平台HTTP证据含离线回环/超时。新增显式 `--allow-crypto` 后，Windows/WSL已完成隔离测试根下的TLS1.3成功、不受信证书失败与受控取消 plain/FLA 对照；macOS TLS实际CLI仍待测。内部资源归零和TLS close/drain竞争未完成，详见[HTTP/TLS增量范围](../../../DevDocs/assets/23c/entry-20261215/tls-cancel/crypto-cli/README.md)。

未完成：>64MiB真实拒绝（已有长度单测）、全面对抗/深CFG与macOS深CFG、macOS1B材料/加载、EH实际加载负例、精确发布前后kill/断电、供应链签名/来源和独立最终签收。RTTI/stdlib ABI只覆盖已构造类别，不能泛化为全部ABI。复审R2/R3/R4仍部分关闭、R5仍开放，C1已关闭；只允许限域23D文档，不进入23E签收/发布，不升级registry或混淆verified。详见[独立复审](../../../DevDocs/assets/23b/entry-20261213/review/README.md)。

**非安全保证：**混淆只增加部分逆向工作的成本，不是密码学保护，不承诺阻止所有静态/动态分析、调试、代码提取或攻击。固定工具、输入及依赖目录须由受信本地主体控制；路径校验与前后哈希是尽力防御，不能外推到远程、多租户或不可信构建，也不是恶意插件沙箱。

### 第三方与来源披露

固定xollvm源码共282文件，其中**236个来源不可证**；来源/授权链没有因此获证明。风险接受仅限固定23B/23C候选及其受信本地测试边界，不是发布授权或通用供应链保证，不能把R3路径风险接受当成来源签收。鸣谢**xollvm作者与贡献者**；贡献者可通过[Xiao Issues](https://github.com/Programming-Language-Xiao/Xiao/issues)联系我们提供来源、署名或授权线索。根[第三方与来源披露](../../../../README.md#第三方与来源披露)及原具名接受记录继续有效，本批不删减根披露。

## 构建字节码归档

`-xar` 生成由已安装的 `xiao`/Runtime 运行的 `.xar`，无需 clang。单个 `.xiao` 使用自身
脚本顶层或 `[main]` 入口；指定 `config.xiao` 时，静态查找项目中唯一带 `[main]` 的
`.xiao`，缺失或多个都拒绝。默认输出在输入同目录：`hello.xiao` → `hello.xar`，
`config.xiao` → `config.xar`；`-o` 可覆盖位置。`--emit-llvm` 不适用于归档构建。
输出不得替换编译输入（包括入口、本地模块、配置、锁和资源文件），也不能写入受管理的全局缓存。

```text
xiao build -xar examples/hello.xiao
xiao build -xar config.xiao -O2 -o release/app.xar
xiao verify release/app.xar --detail
xiao -xar release/app.xar
```

22E 起 `xiao verify release/app --detail`（Windows 为 `app.exe`）也可读取并校验原生
并发产物的内嵌元数据，报告 ABI、特性位、目标、生成器和标准库身份。它不运行可执行文件；
没有并发元数据的旧原生产物不能通过这一并发验收。详见
[并发执行与共享句柄](../../language/concurrency/README.md#原生产物校验)。

归档携带入口可达的本地模块和 `[resources]` 显式声明的文件。资源映射仍采用
`"归档逻辑路径" = "项目根相对来源文件"`，不收录未声明文件。官方标准库与 Runtime
由宿主提供，归档只记录实际可达的官方模块及 intrinsic 能力要求。例如仅调用
`stdlib.os.open_file` 不要求进程能力；调用 `spawn` 才要求进程能力。

首版遇到第三方包依赖会以 `X11-PROTOCOL-006` 拒绝，包括配置声明或依赖锁中的外部包，
不会省略依赖后继续打包。项目锁文件使用现有完整校验器读取，不会被构建改写。
调用图无法静态解析的动态调用同样明确拒绝；现有前端及字节码未支持的程序形态保持拒绝。

`.xiaoc` 写入全局内容寻址缓存，源码旁边不产生 `.xiaoc`。命中时仍重新计算完整 SHA-256
并调用权威字节码解码器；损坏命中直接拒绝。归档完成全部校验后才原子写出，失败不会
留下部分归档。`--json` 返回 `operation=build_archive`，`value.kind=archive_build` 的
JSON 摘要包含输出、归档摘要、官方模块、能力位和每个模块的命中、重编译及验证字段。

普通归档保留紧凑源码映射；`-debug` 写入持久激活位及独立调试符号对象，不自动携带源码
正文。调试归档启动继续遵守独立诊断窗口要求。

## 工具链发现

CLI 按以下顺序寻找每个工具：显式环境变量覆盖、独立 CLI/输出目录相邻目录、`PATH`、检测到
仓库根后的开发目录。显式路径无效时不会静默回退。`clang` 是必需工具；`llvm-as`、`llc`、
`rustc`、Runtime 静态库和诊断组件按构建需要记录。发现结果会保留候选路径、来源、版本、
目标和失败原因。

常用环境变量：

```text
XIAO_CLANG             clang 可执行文件
XIAO_LLVM_AS           llvm-as 可执行文件
XIAO_LLC               llc 可执行文件
XIAO_RUSTC             rustc 可执行文件
XIAO_LLVM_BIN          LLVM bin 目录
XIAO_TOOLCHAIN_ROOT    工具链根目录
XIAO_RUNTIME_LIBRARY   Runtime 静态库路径
XIAO_DIAGNOSTICS_PATH  -debug 构建使用的 xiao-diagnostics 路径
XIAO_CORE_PATH         Rust 核心 xiao-core 路径
```

clang 主版本低于仓库 `core/rust/llvm-toolchain.toml` 的最低版本会返回
`X11-CLI-TOOLCHAIN-VERSION-001`。目标三元组不兼容返回
`X11-CLI-TOOLCHAIN-TARGET-001`；真实 C 编译或链接探测失败返回
`X11-CLI-TOOLCHAIN-LINK-001`；显式路径无效返回
`X11-CLI-TOOLCHAIN-OVERRIDE-001`。这些错误发生在生成最终产物前。

Windows 原生构建需要在 Visual Studio Developer Command Prompt（例如 `vsdevcmd.bat -arch=x64
-host_arch=x64`）中启动，使 SDK、链接器和目标环境可用。也可以通过 `XIAO_CLANG` 指定兼容
的 clang；MSYS2 GNU 目标不能冒充冻结的 MSVC 目标。

## 输出与调试构建

普通构建生成可执行文件；若提供 `--emit-llvm`，同时生成 LLVM 文本。构建响应带产物路径、
工具链指纹和目标信息，并在 `artifact.artifact_runtime` 中报告链接后产物事实：
`object_format`（`coff`/`elf`/`macho`）、IR 声明的 `declared_components`、符号表或导出表中
观察到的 `observed_components`、`runtime_symbols`、外部 `dependencies` 和调试相关
`diagnostic_symbols`，以及无法映射到已知组件的 `unclassified_runtime_symbols`。
`artifact.optimization_level` 报告实际使用的 `0` 至 `3`。

这些字段只表示最终文件中实际可观察到的对象格式、符号和依赖，不解释组件为什么被带入，也
不替代平台运行期测试；构建验证在链接后完成，组件证据不完整或与 IR 登记不一致时构建失败。
纯静态标量产物的 Runtime 组件和 Runtime 符号列表为空；动态产物的声明组件与观察组件必须
一致。Windows PE/COFF 的代表符号由构建链接阶段按声明导出，以避免默认链接器剥离 COFF
符号表后无法验证。

`-debug` 构建会在用户入口前启动独立的 `xiao-diagnostics`，并把诊断组件复制到可执行文件
目录。启动桥只记录组件文件名，运行时从自身可执行文件目录寻找相邻组件，所以将可执行文件
和诊断组件整体搬迁后仍可运行。Windows 产物使用独立控制台，并等待诊断首屏就绪后才执行用户代码。旁置的
`<executable>.xiao-debug.json` 是持久激活位；普通构建不会生成它，`config.xiao` 中的
`[debug]` 表也不能自行打开窗口。无法复制组件、创建窗口或在五秒内就绪时返回
`X11-DIAGNOSTIC-START-001`，用户代码不会执行。

经过验证的 `config.xiao` 会固化为 `<executable>.xiao-runtime.json`。文件声明格式版本和
`cli_overrides = true`；命令行覆盖只影响当前构建/进程，不回写源配置，且不能关闭调试产物的
强制激活位。

## 平台证据

Windows 原生已完成真实 Xiao 源码的 build、脱离 CLI 直接运行、独立调试控制台、就绪握手和
缺失组件失败回环。以下为本页普通构建/独立调试交付的历史范围：Linux Docker提供有限证据，不能据此声明所有调试交付平台已复现。后续混淆候选的WSL/macOS实测单列在上方章节，不替代普通调试交付验收。
容器或 WSL 的性能数字不与 Windows 原生并列，也不能据此宣称跨平台验收完成。

## 已知边界

项目测试由[`xiao test`](test.md)负责。归档首版只支持本地模块、显式资源和宿主标准库，
第三方包打包留待后续。构建不改变 Xiao 的语言、退出码或诊断协议语义。


## 原生 crypto / HTTPS 能力

```text
xiao build client.xiao -o client --allow-crypto
xiao build client.xiao -o client -O0 -fla --allow-crypto
```

`--allow-crypto` 仅增加 `0x100`，不授予环境访问；可与 `--allow-environment` 独立组合。
默认权限保持不变。原生构建经既有能力掩码路径嵌入授权，并校验程序的 required capabilities；
需要 crypto 却未授权时仍拒绝（`X06-RUNTIME-026`）。本选项不关闭证书或主机名校验，
不增加生产信任根，不改变 Runtime ABI。

`build -xar --allow-crypto` 明确拒绝；应使用
`xiao run -xar app.xar --allow-crypto`。HTTPS 调用见 [HTTP](../../library/http.md)，
能力边界见 [运行入口](shell.md#显式-crypto-授权)。
