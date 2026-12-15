# 25-1B-2 LLVM 原生实施与本地证据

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
