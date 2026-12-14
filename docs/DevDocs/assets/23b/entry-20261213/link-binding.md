# 23B-2：受信本地 CLI 原生库内容绑定

R6–R9最新整改见[逐目录搜索/严格TAPI/有界身份回执](r6-r9-fixes.md)：**目录顺序先于格式优先级**，后目录遮蔽不当作跨目录多义；同目录共享层冲突仍拒绝。实际linker计划移除clang默认库目录，仅保留manifest顺序；身份新增rustc版本。下文“所有目录先共享”“跨目录多义”是旧实现口径，以本增量为准；macOS仍待新dispatch。

## 后续闭环：严格相对文件名与-l引用、启动对象次序

dispatch前收尾：macOS准备脚本在xcrun SDK确定后逐一检查usr/lib/crt1.o、crti.o、crtn.o，仅实际存在的crt1/crti按此顺序写入link_inputs_before，存在的crtn写入link_inputs_after；全部缺失则两组为空。prepare日志和startup-object-probe.json记录每个路径、exists、存在时SHA256及最终列表；不加入猜测或未绑定对象，仍走既有link_text::bind与前后参数顺序。本机只检查语法及空/完整/部分假SDK的提取代码逻辑，不是macOS prepare或真机链接通过；TBD系统dylib残余及macOS待dispatch口径保持。

本次按中枢追加批准扩展GROUP/INPUT/AS_NEEDED内部引用：无目录分隔符的相对文件名只在manifest显式link_directories中精确查找，canonical去重后恰有一个才接受；-lNAME复用共享优先/唯一解析。每层require_immutable及实际文件摘要保留，脚本自身与全部递归引用进入身份；canonical环拒绝，文件引用深度上限32，嵌套AS_NEEDED限制不允许无限语法递归。SEARCH_DIR/OUTPUT/TARGET/INCLUDE/PROVIDE、赋值/变量/通配符、-l:filename、相对目录、薄归档和随机文本继续拒绝；既有精确OUTPUT_FORMAT(elf64-x86-64)例外不变。TBD系统install-name未哈希残余不变。

Linux固定输入计划拆为link_inputs_before=[Scrt1.o,crti.o,crtbeginS.o]，link_inputs_after=[crtendS.o,crtn.o]，两组内容身份分别登记。实际链接为生成对象→前置启动对象→Runtime/HTTP归档→按rustc顺序的绝对native库/脚本→显式额外库→后置对象。前置组位于所有Runtime/native库前，后置组在最后；-nostdlib和所有引用内容绑定不变。Windows原有成功link_inputs顺序原样保留，前后组默认空；单测核对两平台计划。原文绝对引用子集及WSL拒绝是上轮历史，以本增量为当前规则。

本批WSL重新构建核心和release Runtime（jobs=2），实际CLI [quick2](linux-23b2-quick2.json)已真实通过control-O0-fla与能力拒绝样本运行差分/身份读回，后续seed/缓存/失败关闭进度以summary complete字段为准；[Windows quick2回归](windows-23b2-quick2.json)同样记录完整实际CLI路径。旧quick1拒绝记录保留，不覆盖。新增相对共享对象+归档脚本、引用内容变化、缺失/多义/环/深度/未知指令测试通过；Windows Rust20通过，WSL21通过，均另2个父测试启动fixture ignored；TS63通过/358断言/类型通过，fmt及相关clippy-D warnings通过。

最终回填：**两平台quick2均complete=true，各17条实际CLI检查完成**。WSL控制流/能力拒绝/除零FLA三样本均成功、运行输出/错误码/exit与plain一致，seed1完整EXE复现和cache hit、seed2/uint64最大值差异及miss、源码变化/恢复缓存、R1及缺/坏插件/零生效/预算拒绝均保持原断言。Windows同范围17项回归同样完成。实际WSL EXE读回的[链接身份摘录](linux-23b2-link-identity.json)核验3项before、2项after及脚本递归引用；[验证摘要](23b2-relative-validation.json)与[Windows原始Rust日志](23b2-relative-rust-tests.log)留档。这些结果不覆盖macOS或全物料/多pass矩阵。

macOS仍待中枢dispatch，SDK/usr/lib生成不变；TBD/nostdlib实际链接未在本批真机验证。全物料缓存与接纳身份后的故障矩阵、完整多pass/三平台验收及23C性能仍未齐，不将本地成功外推macOS或发布就绪。

本批恢复实际CLI的native-static-libs探测，不放宽R1辅助IR拒绝、不改变R3仅受信本地构建假设，不改Runtime/ABI/能力/registry/根README，不发布或commit/push。当前Windows与WSL quick2各17项complete=true；macOS待中枢dispatch，完整验收仍未完成。

## CLI 与绑定规则

仅混淆且选择Runtime时，CLI用已发现rustc和目标triple在独占临时目录生成staticlib、查询native-static-libs；清理源码/输出，超时、失败、空清单或缺rustc映射OBF-003，不输出第三方敏感文本。原顺序、重复及MSVC /defaultlib保留。普通构建不调用该探针，原空清单请求保持不变。TS单测使用fake runner验证成功/失败/空清单和清理；首次独立编译fake可执行文件测试因编译开销超时，已改为runner边界测试，不冒充实际rustc证据。真实CLI运行实际调用已发现rustc。

核心把-lname、MSVC name.lib及/defaultlib:name正规化，在固定清单目录内解析到实际文件；共享格式优先（Linux.so，macOS.dylib/.tbd），无共享才.a，同优先级多个不同canonical路径拒绝。/nodefaultlib及未知指令继续拒绝。参数改为绝对路径，保持顺序。Runtime、直接对象、显式启动/CRT输入和实际库文件内容进入身份；发布前重新计算身份。显式搜索目录的递归文件库存也绑定，遍历不跟随symlink目录环，实际解析出的symlink文件独立哈希。现会对完整SDK库目录哈希，成本显著，不声称性能合格；23C再测。

上轮绝对引用子集现已按批准扩展：GNU系统脚本接受注释、GROUP/INPUT/AS_NEEDED、括号、绝对路径、清单目录内唯一相对文件名及-lNAME，递归绑定全部引用，环/超深度/相对目录/未知指令/任意文本/薄归档仍拒绝。实测WSL libc/libm还有`OUTPUT_FORMAT(elf64-x86-64)`，只接受这一精确目标声明，不支持其他搜索/输出指令。TAPI `--- !tapi-tbd`文本作为实际输入哈希并传绝对路径；身份明确残余：install-name所指系统dylib字节不在哈希闭包，依赖OS和受信本地假设，不称完整系统动态库闭包。

清单新增明确link_inputs保存默认启动/CRT文件。Windows固定MSVC目录已核实msvcrt.lib；补入已登记vcruntime/ucrt/bcrypt/advapi/legacy_stdio文件作为显式链接输入。Linux记录真实`/usr/lib/x86_64-linux-gnu`及GCC15目录、启动对象。macOS准备脚本在xcrun SDK确定后写入`[SDK/usr/lib]`，repo模板不猜runner路径，既有cmp/摘要复核保持。-nostdlib及COFF /NODEFAULTLIB保持，不恢复隐式按名库。

## 实际验证与阻断

[Windows quick原始summary](windows-23b2-quick1.json)：实际xiao build CLI共17项complete=true，三样本FLA stdout/stderr/exit与基线相同、身份读回、seed1完整EXE复现且cache hit、seed2/uint64最大值差异且miss、源码变更/恢复缓存、缺/坏插件、零生效、预算及两个R1拒绝检查通过。没有协议替代成功证据。核心/Runtime使用既有本机配套构建；Runtime源码未改。

[Windows多pass额外尝试](windows-23b2-multi.json)：环境能力拒绝源码、O1/bcf+fla返回OBF-007/ir-growth-or-size，旧EXE保持；不算成功，不调高限额。本批未完成多pass成功或全矩阵复跑。

[上轮WSL实际CLI失败历史](linux-23b2-quick1.json)（原字节保留，当前quick2已成功）：Ubuntu-26.04，核心jobs=2构建，安装Bun1.4.5仅作CLI启动器，真实运行R1两项拒绝及普通控制流基线；正常FLA请求OBF-003/link-script-relative-or-unknown，complete=false。**实际GCC15的libgcc_s.so为`GROUP ( libgcc_s.so.1 -lgcc )`脚本，不是真ELF**；这是本机文件观察，区别于中枢之前描述。它不满足已批准的绝对引用子集，未放行、未修改系统文件/伪造目录，当时Linux单pass尚未成功；随后已获批准并实现严格相对引用/-l递归绑定，quick2成功，不动态回退。libc/libm脚本绝对引用解析单测通过不等于Linux完整构建通过。

环境记录见[23b2-environment.json](23b2-environment.json)。Windows Rust18通过/2个父测试调用fixture ignored；WSL19通过/2fixture ignored（含Unix共享优先级），相关clippy-D warnings通过；TS63通过、358断言及类型检查通过。fmt、py_compile/actionlint、docs/usedocs/layout/diff检查。新脚本/TBD单测、MSVC正规化、引用内容变化/多义/随机文本拒绝均有覆盖，但非全故障验收。

## macOS dispatch 前提及剩余项

macOS本批未执行；中枢更新分支后可用既有`ollvm-probe.yml`的product-arm64 job。前提：固定LLVM/lld/运行formula闭包仍精确匹配，统计源码/补丁物化一致，准备脚本生成SDK/usr/lib目录，rustc探针实际结果属于支持token集合，TBD内容绑定及nostdlib链接须真机验证。任何新OBF码/阶段应保留失败，不改探针断言或把历史run当本批通过。

当前WSL单pass成功已达成。尚缺：Windows多pass成功/完整矩阵、本批macOS真机、全物料逐项cache hit/miss与接纳身份后故障插件端到端矩阵、TAPI实际系统dylib闭包和23C性能。R1/R2/R3均不因此放宽，release_authorized=false。

收尾回归最终结果：[Windows quick3](windows-23b2-quick3.json)17项complete=true，包含控制流FLA成功、seed-repeat hit及全部原有断言；[收尾核验](23b2-final-precheck.json)记录Linux manifest未变、quick1字节未变及WSL Rust21通过。此轮WSL不重复quick，保留已独立确认的quick2成功；macOS启动对象探测仍待真机dispatch，不作存在性推测。

链接计划追加复核：除固定manifest搜索根外，拒绝计划里的裸-l、非绝对库文件名、defaultlib按名库、框架搜索和响应文件；不允许clang隐式库名绕过内容身份。多命令或非固定linker失败关闭。固定SDK复现改为显式ignored并在WSL单独执行，见[r6-r9-fixes.md](r6-r9-fixes.md)追加说明。macOS仍待本修订dispatch。

R10：目录枚举直接传播Budget::node的OBF-007/identity-resource-budget，DirEntry I/O仍OBF-003；零节点/过期deadline有精确断言。历史debug control-O0-fla的identity-resource-budget是未优化sha2库存扫描耗尽300s，不是budget用例通过；最终quick采用OPT_LEVEL=1/CI优化配置，限额不变。详见[r6-r9-fixes.md](r6-r9-fixes.md)R10。macOS run49229234999仍pending，本修订须重新dispatch。
