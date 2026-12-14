# 23B-2 独立复审 R6–R9 整改

对应[复审reviewed_head=2c7fc8eb](review/review.json)，保留独立复审原结论，不由实现者代签。仍仅受信本地构建，R1辅助IR拒绝、R3限域/固定摘要/前后复核、原子发布与原有编译预算不放宽；不改Runtime/ABI/registry/根README，不commit/push。

## R6：逐目录语义与实际linker搜索一致

库名解析改为manifest目录顺序优先，每个目录内Linux .so→.a、macOS .dylib/.tbd→.a、Windows .lib；第一个命中目录即确定所选文件，后目录遮蔽不再当作跨目录多义。同目录同优先级多个不同canonical文件仍拒绝，例如.dylib与.tbd冲突；缺失拒绝。脚本-lNAME复用同一实现，身份绑定所选实际内容和全部引用，目录库存不是选择语义的替代。

[固定lld原始复现](r6-lld-trace.log)与[完整Linux测试原始日志](r6-r9-linux-tests.log)直接调用Rust binder及固定LLVM23.1.7 ld.lld：a含libreview.a、b含libreview.so，binder选择a/.a，--trace实际读取同一a/.a(item.o)，b/.so不被读取。不是Python模拟binder。测试还用clang -###记录实际driver计划，发现清空环境后clang仍在用户-L后追加默认目录。

因此受控产品分支不再把clang默认搜索目录交给实际链接器：固定clang在env_clear环境生成-###计划，严格解析唯一全引号命令，只允许其工具路径canonical匹配固定manifest linker（Windows允许clang省略.exe的等价打印）；移除计划内全部-L与/libpath，再只按manifest顺序注入搜索根，直接执行固定linker。响应文件、框架搜索、无法解析计划或其他工具一律拒绝。实际linker、clang和opt均env_clear，不继承LIBRARY_PATH、LIB、SDKROOT、DYLD_*等附加目录变量；普通构建不变。Rust测试执行归一化计划，确认-L恰两条且实际--trace同binder选择，完整日志同时保留clang默认目录与清除后的trace。

首次Windows计划因clang打印lld-link而manifest是lld-link.exe导致严格拒绝，保留[失败summary](windows-r6-r9-link-plan-first-failure.json)；只做Windows.exe后缀等价处理，不接受其他linker。此前成功但尚未清除默认目录的quick摘要以*-quick-before-link-plan.json保留为中间证据，不能代替最终代码回归。

## R7：TAPI不是任意前缀文本

TAPI候选必须有效UTF-8、无NUL、不超过8MiB，首非空行精确`--- !tapi-tbd`，存在数字tbd-version与绝对install-name（以.dylib结束）；粘连schema、缺字段、二进制或过大统一OBF-003/indirect-or-unknown-link-input，不再落入GNU语法。合法/缺失/前缀粘连/NUL/非UTF8/超限单测保持严格断言。TBD摘要进身份；install-name实际系统dylib字节不哈希的OS/受信本地残余仍显式保留，不称完整动态闭包或macOS真机通过。

## R8：有界库存与递归身份

SDK/CRT库存限制：最多20000条目、16层、2GiB累计读取，canonical目录去重防环；symlink目录跳过不跟随，特殊文件拒绝。新2GiB不是静默放宽既有IR/编译预算：本机固定Windows四搜索目录实际合计955074140字节，512MiB示例不足以容纳其已绑定库存，因此本次新增扫描上限选2GiB并记录。库存用64KiB块流式SHA256，不把整个库存持有内存；每个条目/读块检查同一构建deadline。

所有直接/Runtime/脚本引用/启动输入共享4096节点、512MiB累计读取预算，canonical活动集合检测环，32层引用上限不变。读取前拒绝非普通文件，块级检查deadline和累计实际字节；TAPI另有8MiB格式上限。超限或超时失败关闭（OBF-007），读取/特殊文件等仍结构化拒绝，不新增错误编号。单测以小预算检查节点/字节/超时、库存深度、FIFO特殊文件及symlink目录跳过；生产常量未因测试而降低/绕开。

## R9 与 rustc 身份

CLI仅接受恰一行匹配`^\s*note: native-static-libs:\s*(.+)$`的rustc标记；无标记、多条合法标记（即使相同）、内嵌任意文本标记均拒绝，token白名单和顺序保持。TS测试包含合法单行、内嵌、冲突重复、空输出/错误/清理。产物身份新增`request.toolchain.versions.rustc`版本文本，不含rustc安装路径，随identity/cache key失效；不改变固定工具包机制。

## 平台验证与边界

最终回归以[Windows quick](windows-r6-r9-quick.json)、[WSL quick](linux-r6-r9-quick.json)的complete字段与原始逐行记录为准；不能把中间版本或单测当完整CLI回归。一次WSL尝试与构建同一core路径交叠，导致旧运行进程的current_exe内容身份读取失败，原[失败记录](linux-r6-r9-concurrent-build-failure.json)保留；构建完成后固定核心重新运行，不跳过身份检查。

macOS本批仍待中枢重新dispatch；run49217932087由中枢回填，不计本次代码验证。本次更严格TAPI/链接计划/库存预算也需要真机执行；任何新拒绝须保留，不以历史成功代替。全物料缓存、配套身份接纳后的完整故障矩阵、来源/签名及独立复核、性能23C剩余项不变，release_ready=false。

最终结果：Windows与WSL quick各17项、complete=true；成功样本真实stdout/stderr/exit等价，seed-repeat及source-restored为cache hit，R1/缺坏插件/零生效/预算拒绝保旧。汇总与摘要见[r6-r9-validation.json](r6-r9-validation.json)。Windows Rust 26通过、Linux 28通过，各2个夹具忽略；Windows all-targets clippy -D warnings、fmt --all --check、TS相关19测试/类型检查、docs/usedocs/layout/diff通过，公共API覆盖6734/6734。原始Windows测试见[r6-r9-windows-tests.log](r6-r9-windows-tests.log)。macOS仍未执行本修订，须重新dispatch；不宣称完整验收或发布就绪。

## R6 链接计划复核追加修复

固定SDK复现测试现在显式 `#[ignore = "requires fixed LLVM 23.1.7 toolchain"]`，普通Linux全库测试不执行该硬路径测试；未临时移动SDK，以默认测试输出的ignored条目证明跳过。WSL `cargo test --locked -p xiao-codegen-llvm --lib` 为90通过/4忽略，另用测试名及`-- --ignored --nocapture`运行固定lld复现，1通过，见[默认测试](link-plan-fix-linux-tests.log)和[单独复现](link-plan-fix-lld-trace.log)。Windows全库89通过/2忽略，见[原始日志](link-plan-fix-windows-tests.log)。

计划保留参数前明确拒绝裸-l参数、非绝对.lib/.a/.so（含版本后缀）/.dylib/.tbd、defaultlib按名指令、-iframework/-F/-framework及@响应文件；仍用OBF-003/unbound-driver-link-search。绝对输入与无害选项通过；单测覆盖全部拒绝形式及多命令/非固定工具拒绝。原有-L清除/按manifest重建保持。

实际Windows对象输入的clang -###仅一条lld-link，无cc1，见[Windows计划](link-plan-fix-windows-clang-plan.log)；WSL固定工具复现日志也仅一条ld.lld（传入对象/脚本，源码编译已在之前独立完成）。产品quick通过也要求严格单命令/固定工具检查成功。多行/多工具一律拒绝，不选择其中一条。macOS本修订没有真机计划证据，不声称仅一条ld64已实测：该条件必须由中枢重新dispatch验证，现有代码对不满足条件的计划失败关闭。

追加验证中的未优化debug核心在Windows/WSL首个混淆用例均因identity-resource-budget拒绝；原记录另存windows/linux-link-plan-fix-debug-budget.json（中途停止后续用例，不称完整矩阵），保旧/无IR/无成功缓存成立。现有macOS工作流原本以`--config profile.dev.package.sha2.opt-level=3`编译；此次本地再验证采用`CARGO_PROFILE_DEV_OPT_LEVEL=1`、jobs=2重建，不改仓库profile、限额或身份逻辑。不得把这次debug拒绝替换成历史成功。

本追加修复最终验证：优化开发核心的Windows、WSL真实CLI quick各17项complete=true，三样本运行等价、身份读回、seed-repeat/source-restored hit、变化miss及R1/缺坏插件/零生效/预算保旧均通过。新summary为[Windows](windows-link-plan-fix-quick.json)、[WSL](linux-link-plan-fix-quick.json)；构建参数/核心与摘要SHA256、测试结果见[最终回执](link-plan-fix-validation.json)。未优化debug拒绝记录继续保留；macOS仍须本修订重新dispatch验证唯一固定ld64计划及成功路径。

## R10：保留枚举阶段预算诊断

独立复核HEAD 7008ecc9发现collect_directory在read_dir映射中将Budget::node的OBF-007包装成io::Error，最后丢失为OBF-003/link-directory-read。本次改为逐条取得DirEntry（I/O错误仍OBF-003），再直接budget.node()?，然后收集/排序路径；深度/读取块/字节预算不变。新增零节点预算与已过期deadline精确断言X11-CLI-OBF-007/identity-resource-budget，保留原小预算测试。

明确历史debug口径：windows/linux-link-plan-fix-debug-budget.json的control-O0-fla拒绝，是未优化sha2在300s deadline内处理大库存哈希的本地debug构建现象（Windows库存实测约955MB；不将该字节数冒称Linux实测）。它不是专门的budget用例通过，也不是完整quick成功证据。最终quick使用CARGO_PROFILE_DEV_OPT_LEVEL=1，CI已有sha2优化配置；未放宽任何产品限额。

macOS run49229234999（HEAD7008ecc9）仍按中枢pending记录，不计本修订通过；本修订后仍须重新dispatch。独立复核结论保持：R1/R6/R9 closed，R2/R3/R7/R8 partial，R4/R5 remains；实现者不自行改签复核结论。release_ready=false。

R10最终验证：Windows全库90通过/2忽略，WSL全库91通过/4忽略，相关clippy -D warnings及fmt通过。Windows本修订真实CLI quick [windows-r10-quick.json](windows-r10-quick.json)为17项complete=true；WSL上一轮quick摘要SHA256未变，本次未重新运行WSL quick，不将其冒充本修订实跑。测试原始日志：[Windows](r10-windows-tests.log)、[WSL](r10-linux-tests.log)。摘要/核心SHA256记录在link-plan-fix-validation.json的r10_followup，旧证据字段保留历史。docs/usedocs/layout/diff通过。macOS仍pending且需本修订重新dispatch；不宣称发布就绪。

## Darwin -lto_library 提示剥离（待真机复验）

中枢报告macOS run49229234999/HEAD7008ecc9在Actual CLI矩阵的control-O0-bcf返回OBF-003/unbound-driver-link-search；保留为失败/诊断历史，不能计作通过。可能的Darwin驱动-lto_library误拒仍须新原始计划确认，不将推测写成真机定位已证实。

Mach-O计划现在仅识别精确-lto_library后接值、或-lto_library=值：值必须为绝对路径、文件名大小写精确匹配libLTO*.dylib；满足后整个提示从执行参数剥离，不读取/加载该文件。非Mach-O、相对/错名/缺值保持OBF-003/unbound-driver-link-search；其他-lfoo仍拒绝。全部输入的bitcode/LTO拒绝不变，剥离仅删除未进入身份的插件提示，不启用LTO或放宽内容绑定。单测覆盖两种合法形式、非Mach-O、相对/错名/缺值及其他-l。

已注册ollvm-probe.yml在prepare后新增独立观测步骤：固定clang -### -nostdlib -x c /dev/null，stdout/stderr分别保存darwin-link-plan.*.log，失败容忍且随既有receipt artifact上传。此命令输入源码，可能同时打印编译和链接命令；仅作诊断，不作为产品单命令计划执行。产品仍传已生成对象，严格唯一固定linker命令；未知项不新增例外。本机无Darwin实际计划，未额外剥离其他参数。actionlint、fmt、TS19测试/类型检查通过；Windows全库91通过/2忽略，WSL92通过/4忽略，相关clippy通过。macOS必须本修订后由中枢重新dispatch，尚未验证TBD/ld64成功路径。

Darwin提示剥离最终回归：本修订Windows、WSL实际CLI quick各17项complete=true，原始逐项摘要为[Windows](windows-darwin-lto-quick.json)、[WSL](linux-darwin-lto-quick.json)，三样本stdout/stderr/exit等价、seed/cache/身份及R1/故障保旧均通过。全库原始日志：[Windows](darwin-lto-windows-tests.log)、[WSL](darwin-lto-linux-tests.log)。最终摘要SHA256见link-plan-fix-validation.json/darwin_lto_followup。macOS仍待中枢本修订后dispatch；失败run49229234999不计通过，其他未知Darwin参数无新增例外。
