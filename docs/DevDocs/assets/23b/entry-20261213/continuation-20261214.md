# 23B-1：只观测统计与临时候选预算续批

最终 macOS 探针：[run 49233884665](macos-final-49233884665/README.md)，HEAD `9dfe8a67`，两个 job success；product_complete=true/107 条实际 CLI，resource-tests 30 通过/2 ignored，real_opt_faults_complete=true，crt1.o 与 `-lto_library` 剥离后固定 linker 链接成功。R6–R10 整改在该 HEAD 生效；R4/R5、全物料缓存/故障矩阵、TBD 系统 dylib 闭包与独立复审仍待，release_ready=false。下文“macOS 待 dispatch”均为历史记录。

R6–R9整改：[逐目录选择与固定lld trace](r6-r9-fixes.md)、TAPI严格准入、库存/脚本累计资源上限与deadline、单行rustc标记及rustc版本身份。实际链接计划只保留manifest搜索根；旧跨目录多义/全局共享优先口径已更正。Windows/WSL最终quick结果按新summary回填；macOS仍待重新dispatch，独立复审原结论不改，R1/R3及剩余验收缺口不放宽。

23B-2 dispatch前收尾：macOS新增SDK启动对象存在性探测（crt1/crti前置、crtn后置，缺失保持空），日志/artifact记录实际路径与摘要；不硬编码存在、不改绑定逻辑。link-binding顶部/底部及23b2-environment把WSL quick1拒绝明确标为历史、quick2各17项成功为当前结果；quick1原字节保留。WSL清单摘要未变且Rust21项通过（另2个子进程fixture ignored），macOS仍仅静态验证待dispatch；Windows追加quick3回归见摘要，剩余风险见[链接回执](link-binding.md)。

23B-2相对GNU脚本闭环：新增清单目录内唯一相对文件名及-lNAME解析、32层/canonical环拒绝；Linux启动对象显式前置/后置，Windows顺序保留。WSL实际control-O0-fla已成功并运行差分/身份读回，Windows回归及quick完整进度见[最新链接回执](link-binding.md)和两平台quick2摘要。macOS仍待dispatch，TBD系统dylib残余不变，不改限额/Runtime/ABI/registry/根README，不commit/push。

23B-2续批：[CLI实际库探测/内容绑定回执](link-binding.md)。Windows17项实际CLI quick通过；WSL真实CLI在GCC15相对引用libgcc_s脚本处OBF-003，未放宽绝对引用语法；macOS仅更新生成SDK链接目录、待中枢dispatch，历史成功不算本批通过。

## run 49198516881：探针对齐 R1 辅助 IR 拒绝

中枢报告该macOS run step7预算夹具修复后16通过，但CLI首个混淆control-O0-sub因探针仍追加--emit-llvm而OBF-009。该失败是探针过期，不是产品回归；R1不放宽。probe-cli.py正常混淆build只传seed，不再请求辅助IR；成功仍须真实EXE运行等价、身份读回和缓存断言。新增两个显式R1用例（O0/sub/seed1，以及sub+bcf+fla），在矩阵之前执行，--quick同样覆盖；严格断言退出64/OBF-009、旧EXE不变、无ll及无新增成功缓存，summary保留records/complete结构并用check字段标明拒绝。

同批脚本检查：run-candidate.py、run-smoke.py、inject-product.py也有协议llvm_ir_output过期假设，已改为None并保留独立输出路径不存在断言，避免注入用例被R1提前遮挡。verify-matrix-outputs.py（三样本runtime-bytes重放）只读取已有EXE/验证拒绝无ll，没有构建或emit请求，无需修改；verify-observer.py和probe-real-faults.py的ll为隔离opt进程输出，不是产品辅助输出，不改。历史结果JSON不重写。

本地Windows真实CLI --quick验证见[原始摘要](probe-r1-refresh-windows.json)：两个R1拒绝均退出64/OBF-009，旧EXE/IR/缓存保护通过；普通控制流基线运行成功。随后正常FLA请求已不受R1阻断，但返回OBF-003，stage=unbound-rustc-native-library-probe，summary complete=false，探针严格失败而未伪装成功。R2显式链接输入限制未放宽；macOS还可能进入无link_directories等R2拒绝，须实际dispatch后按新code/stage记录供中枢决策，不跳过断言。

修改脚本py_compile与diff检查通过。本次不改产品、冻结契约、registry、限额，不commit/push；macOS只确认中枢报告的step7已通过，修复后的产品CLI结果仍待中枢重新dispatch，不能宣称macOS矩阵通过。

## macOS run 49196489860 内存夹具驻留窗口修复

中枢提供的 resource-tests.log 显示仅 `process_budget_terminates_and_reaps_timeout_and_memory` 的 memory 分支未触发预算：1200 MiB 分配后立即退出，夹具正常结束约10.06秒；早前 macOS 同监控实现曾通过。根因判断为测试夹具爬升慢且超限驻留窗口过窄，压力下压缩/换页及RSS采样时序可能错过；不是已证明的R1/R2/R3产品逻辑回归，也不能以本地测试保证macOS RSS必定达到阈值。

最小修复仅在 tests.rs：仍分配1200个1 MiB缓冲并每4096字节实际写入，移除逐缓冲1 ms等待；分配完成后至少8秒循环重写每个页面触点，black_box防优化，每轮sleep50 ms。保留1200 MiB工作集并持续重触，扩大被监控器观测到的超限窗口。`process.rs`、1 GiB/64 MiB限额、20秒测试deadline、终止/收割与OBF-007断言均未改。Mac压力下的实际RSS仍须中枢重跑，不能承诺消除所有调度/压缩不确定性。

Windows本地原始结果：[fmt](budget-fixture-fix/fmt.log)退出0；[指定lib/tests clippy -D warnings](budget-fixture-fix/clippy.log)退出0；[obfuscation测试](budget-fixture-fix/obfuscation-tests.log)16通过、2个子进程夹具ignored、0失败；预算测试额外连续三次均通过：[第1次](budget-fixture-fix/budget-repeat-1.log)0.43秒、[第2次](budget-fixture-fix/budget-repeat-2.log)0.42秒、[第3次](budget-fixture-fix/budget-repeat-3.log)0.43秒。父测试仍严格要求OBF-007。另[单独执行内存夹具](budget-fixture-fix/residency.log)正常完成8.35秒，低于15秒目标及20秒deadline，验证保持阶段确实运行；该单独运行不是预算断言的替代。

macOS修复后结果尚未执行，等待中枢重新dispatch回填。本次不改冻结契约/ABI/registry/根README，不commit/push。

最新回填：[macOS 产品CLI证据](macos/README.md)，run49156803838/attempt1/HEAD044c464e662967584a353de8213a38ee9dcb8c38。product/macos jobs均success，product_complete=true、real_opt_faults_complete=true、release_ready=false；本页后文“macOS未执行”保留为此前时点记录，已由该成功证据更新。

Windows真实CLI三样本和Linux真实产品协议矩阵已有本目录证据；macOS新增真实CLI三样本×七集合×O0–O3：27混淆成功、48零生效拒绝、9预算拒绝，另12普通基线；成功输出/错误码/exit逐字节一致，seed/缓存/身份读回及失败关闭额外9项完成，真实opt故障4项完成。仅形成三平台有限产品实现证据，不能替代全物料cache miss/hit、配套身份接纳后的故障插件端到端矩阵或独立复审；正式性能仍留23C。

本页记录 2026-12-14 星崽明确授权后的实现候选；默认关闭，不 commit/push，不改 Runtime/ABI、registry、归档能力或根 README 披露。不宣称发布就绪，独立差异审阅可由后续具名会话签收。

## 源码与工具

[复审材料](source-delta-review.md)记录统计定义、[补丁](xollvm-observation.patch)、[282 文件物料清单](source-files.json)、[身份/补丁顺序](source-identity.json)和[行尾物化审计](materialization-audit.json)。原 236 文件来源不可证、独立来源签收 0/282 的事实不变，风险接受引用见复审页。未将本批代码观察等同于独立安全/许可审阅。

Windows GNU UCRT 插件与 Linux 固定 LLVM 23.1.7 插件各以 -j 2 重建，摘要见 [Windows build](windows-observer-build.json)、[Linux build](linux-observer-build.json)。原 23A 探针工具保留；产品候选清单固定新插件摘要、统计补丁顺序、应用后内容树与清单摘要，不接受任意插件覆盖。Windows 仍使用 GNU opt/GNU DLL → IR → MSVC clang/链接，不构建或误加载 MSVC 动态插件。官方 MSVC SDK 禁用插件，另建 MSVC opt 不在本冻结路线。

新旧插件同输入、seed 的最终 IR 对照：[Windows 28/28](windows-observer-equivalence.json)、[Linux 28/28](linux-observer-equivalence.json)字节一致；均覆盖七非空集合×O0–O3。该有限样本不代替独立差异复审。新增报告保留原 changed 位，产品使用 eligible/实际完成变换计数/原因；SUB 噪声和 BCF 的原 modified 假阳性不计实际变换。原预算节流只加观测标志，产品读到后拒绝，未改变插件内部算法。

## 临时候选预算

本次批准：IR 增长 ≤50×、IR 硬上限 64 MiB、一次构建 ≤300 s、编译器 RSS ≤1 GiB。策略版本进入内嵌身份和缓存域；不是 23C 正式性能/发布阈值。

产品输入/最终 IR 检查尺寸与比例，工具运行时轮询 staging 的 ll/bc 尺寸。deadline 从 driver 准备开始贯穿 opt、机器后端、链接与发布前检查；工具输出持续排空且最多保存各 64 KiB，原始输出不向公共错误透传。Windows 子进程挂起启动、分配至 Job 后恢复；Job 以 1 GiB 提交内存上限作更保守约束（不能将其宣称为精确 RSS 测量），超时/内存错误终止进程树。Linux 按隔离进程组汇总 /proc VmRSS、超限终止组并 wait；10 ms 轮询有采样间隔，不宣称内核严格瞬时 RSS 上界。macOS 监控未验证，候选继续拒绝，不启动无限制工具。正式跨平台资源计量及平台精确度仍待 23C。

## 产品证据

[Windows 三样本/种子](windows-candidate-quick.json)：控制流、能力拒绝、除零的 FLA 混淆 stdout/stderr/exit 与同 O0 基线逐字节一致；相同 seed 不同输出名完整 EXE 相同，seed 2 与 uint64 最大值完整 EXE 不同且语义一致。

Linux 首次同三样本差分成功，但缓存复用丢失可执行权限，保留[失败尝试](linux-candidate-quick.json)，不计完整通过。修复缓存权限后，[Linux 三样本/种子/缓存](linux-candidate-fixed.json)全部完成，相同 seed 完整 EXE 相同，cache_hit=true；不同 seed cache_hit=false、EXE 不同且语义一致。

两平台产品七集合×O0–O3：[Windows](windows-product-matrix.json)、[Linux](linux-product-matrix.json)。每平台 28 个混淆请求加 4 个同 O 级普通基线：8 个成功并逐字节运行差分，16 个含 SUB 的请求因本样本无整数替换站点返回 OBF-008，4 个 BCF+FLA 请求预算不足返回 OBF-007；所有拒绝预置旧 EXE、验证字节不变、无新公开 IR。不可把拒绝格写成成功混淆；没有为通过修改源码变换或放宽限额。

产品失败注入：[Windows](windows-product-injections.json)、[Linux](linux-product-injections.json)。缺插件 OBF-002、非配套/错误 ABI 格式插件 OBF-003（身份阶段即阻断，**不是声称真正加载了错误 ABI**）、零生效 OBF-008；Windows 额外真实锁定旧 EXE 后发布失败 OBF-010，旧 EXE 保持。注入串行、finally 恢复原插件并复核摘要，未添加产品后门或环境绕过。真实 opt 非法 IR/缺注册映射、真实 abort 子进程崩溃映射和超时/内存进程收割另由资源/工具单测验证，不能冒充全部是产品内加载后的故障。

[Windows 缓存矩阵](windows-cache-matrix.json)、[Linux 缓存矩阵](linux-cache-matrix.json)各 7 格完成：初次 miss、精确重建 hit、seed/源码内容/O级/pass 各 miss、仅源路径变化 hit；命中后二进制完整字节与首次相同、执行语义相同。清单/插件/源码补丁/Runtime 等身份纳入键，但尚无逐项重建配套包后再成功 miss 的全物料实测矩阵；预检摘要不符拒绝不能冒充该矩阵。

最终 Windows 相关两库测试：codegen 72 passed、2 个隔离工作负载 fixture ignored（由父测试显式启动验证，并非跳过预算/崩溃断言）；driver 74 passed、1 个既有 ignored。Linux 混淆相关 10 passed、2 个同样的隔离 fixture ignored。Windows 相关 all-targets clippy -D warnings、fmt、CLI/协议 59 tests/333 assertions 与 TypeScript 类型检查通过。样本核心构建使用 -j 2，SHA256 依赖通过命令级 `profile.dev.package.sha2.opt-level=3` 编译以避免 debug 哈希开销，未更改项目 profile 或候选预算；核心字节摘要分别记录，不混用不同核心身份的缓存结果。

## 平台与剩余边界

macOS **本批未重建、未执行、未 dispatch**；现有手动 workflow 不代表本补丁通过。本批不 commit/push，不能把远程旧 HEAD 的执行当本地改动的证据。

尚待具名独立复审、完整签名/递归依赖闭包、错误 ABI 的真实隔离加载而非摘要拒绝、故障插件在已验证配套身份后的真实崩溃/非法 IR 产品矩阵、全部工具/SDK/Runtime/补丁清单变化对应的重建缓存矩阵、并发发布/中断/断电持久性证明。含 config_text 或 debug 的多文件运行配置目前保守拒绝，不冒充支持单 EXE 的所有配置语义。正常默认关闭路径保留既有工具发现、缓存及构建行为。

临时候选预算未被静默提高；BCF+FLA 的预算拒绝是本批实际结果。正式性能阈值和性能优化仍留 23C。

R6–R9最终回归：Windows/WSL实际CLI quick各17项complete=true，固定lld trace与binder首目录选择一致；详见[r6-r9-validation.json](r6-r9-validation.json)及[r6-r9-fixes.md](r6-r9-fixes.md)。macOS仍须本修订重新dispatch，不计入已通过。

链接计划追加修复：固定SDK复现显式ignored并单独执行成功；裸库搜索/框架/响应文件拒绝，Windows/WSL实际对象计划均单条固定linker，macOS仍待dispatch。详见[r6-r9-fixes.md](r6-r9-fixes.md)追加段落。

链接计划追加修复最终回归：Windows/WSL优化开发核心实际quick各17项complete=true；未优化debug身份deadline拒绝另存，不改限额。详见[最终回执](link-plan-fix-validation.json)。macOS本修订未执行，待重新dispatch。

Darwin-lto提示修复：run49229234999保留为CLI矩阵失败历史；仅Mach-O绝对libLTO*.dylib提示严格验证后剥离，LTO禁用/绑定不变。workflow新增原始计划诊断，macOS仍待本修订重新dispatch。详见[r6-r9-fixes.md](r6-r9-fixes.md)。
