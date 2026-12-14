# 23C-0 计划及R7/R8前置硬化回执

最终 macOS 真机：[run 49257872822](macos-49257872822/README.md)，HEAD `ffeaa0df`，两 job success；product_complete=true/107 条实际 CLI（32 条混淆成功），resource-tests 36 通过/3 ignored；真实 `libSystem.tbd` 39 文档 TAPI v4 逐篇通过，`-lSystem -lc -lm`。仍非完整 TAPI/YAML 解析，R4/语义/性能/来源/签名未闭合；release_ready=false。

仅23分支实施，不合并main、不发布、不commit/push。23B沿用最终独立restricted_handoff_to_23c，full_23b_acceptance=false、release_authorized=false；不改独立复审原结论。分批范围及证据格式见[执行计划](../../../23c-ollvm-hardening-plan.md)。本批代码修改后macOS须重新dispatch，历史run49233884665/9dfe8a67不代表本修订通过。

## 实现与验证边界

R7：所有TBD（包括显式绝对路径）需canonical实际文件位于manifest link_directories根内；symlink逃逸拒绝。UTF8/无NUL/1MiB文本上限、精确schema行、数字且不重复的顶层tbd-version、targets含宿主macOS架构、/usr/lib或/System/Library下绝对.dylib install-name，关键字段缩进/重复/路径穿越及错目标拒绝。可支持折行targets数组。仅受控SDK结构子集，非完整YAML/TAPI解释；install-name系统dylib字节未哈希，受信本地/OS残余不变，不推广远程/多租户。

R8：原生校验改为接收同一有界读取的字节，不再按路径重复fs::read。库存仍64KiB流式哈希；文本最多1MiB，GNU词法借用原文并限16384 tokens/4096 references，不创建clean/spaced副本，父字节在递归前drop。共享节点/累计字节/深度及deadline不变，R10错误传播保留。原生单文件仍可能持有累计512MiB预算内Vec，未宣称完全流式原生归档验证；全物料重复引用还会按次读/计量。协作deadline不能中断阻塞syscall。原生格式结构验证不因改为单读而放宽，bitcode/薄归档/未知输入继续拒绝。

新增测试覆盖根内合法stub、空根/显式根外/Unix symlink逃逸、错targets/install/version/重复/缩进字段、文本超限、token上限、读取计量，以及隔离RSS夹具。已有循环/深度/小预算/LTO/脚本引用内容变化测试保留。R1辅助IR拒绝、R2内容身份/前后复核、R3受信本地、失败关闭/原子EXE发布及原候选限额均未修改。

## RSS实际测量与限制

[测量脚本](measure-windows-rss.py)通过Windows GetProcessMemoryInfo读取内核PeakWorkingSetSize，10ms轮询，三次独立测试进程；[原始数据](windows-rss.json)与三份windows-rss.N.log保留。夹具为24层各1MiB GNU文本，末端32MiB原生输入，真实调用生产bind逻辑。峰值包含fixture创建和Rust测试框架，不做扣除；不是整个CLI/编译器或进程树总峰值，不证明所有输入小于1GiB，未用于批准正式性能阈值。

本机Windows身份夹具实测，WSL/macOS RSS测量未执行，后续分别time-v/time-l及真实核心/子工具单列；不将Windows单平台测量写成三平台。23C-3需完整冷构建五次及语义/运行路径测量，正式阈值仍待星崽书面批准。

## 未完成与下一批

完整R4工具/SDK/CRT/Runtime/补丁逐项有效变化成功cache miss/hit、接纳身份后的产品故障插件、并发/中断/断电恢复仍缺；建议优先23C-1逐物料cache/fault矩阵，然后23C-2语义/有效SUB调查。三平台完整O级/pass/HTTP/TLS/取消/drain及资源归零、来源236/282缺证、签名/最终具名签收、正式性能阈值均不在本批完成。registry/教程verified/根README不改。macOS当前修订TBD准入和链接实际成功待新dispatch，不预写通过。

本批最终实跑：Windows全库93通过/3忽略，WSL94通过/5忽略（含RSS及原固定SDK复现的显式ignored）；Windows/WSL实际CLI quick各17行complete=true。三样本FLA差分、seed/cache/身份及R1/缺坏插件/零生效/预算保旧通过，不能升级全矩阵。原始摘要：[Windows](windows-quick.json)、[WSL](linux-quick.json)；原始全库日志：[Windows](windows-tests.log)、[WSL](linux-tests.log)。[验证汇总](validation.json)记录代码/核心/摘要SHA256及边界。RSS三次内核峰值39768064–39989248字节，仅Windows隔离fixture，非整个编译器。TS19测试/类型、fmt、相关clippy及公共API覆盖100%通过；本修订macOS仍未执行。

## Apple SDK dotted targets修复

中枢报告macOS run49241651704/HEAD7b8c38e7在control-O0-bcf拒绝OBF-003/indirect-or-unknown-link-input，R1/plain及SUB零生效已过；保留为失败历史，不计本修订通过。target token增加点号以容纳arm64e.x1-macos/arm64e.x2-macos；宿主仍精确匹配arm64-macos或x86_64-macos，不把arm64e后缀当宿主替代。明确拒绝token内空白、斜杠、$、引号、控制字符，其他来源/版本/根目录检查不变。

新增单测同时包含arm64e.x1/arm64e.x2与宿主目标，通过；非法token及仅非宿主目标拒绝。现有install-name已接受/usr/lib/system/...dylib及/System/Library/...dylib，新增正例确认；未放宽到任意绝对路径，未声称本机见到新SDK stub实物。

prepare-macos-product.py只读采集SDK/usr/lib的libSystem/libc/libm/libresolv/libc++.tbd：存在记大小、SHA256、前40行，不存在记null，输出receipt/tapi-samples.json随既有artifact目录上传。保留公开系统路径，不修改SDK，不将解码替换后的展示文本当原始摘要。py_compile通过；实际macOS prepare及stub样本待本修订后中枢dispatch，届时结合原始样本核对其他结构拒绝，不预加未知例外。

Dotted targets修复最终回归：Windows/WSL本修订实际quick各17项complete=true，三样本差分、seed/cache/身份及拒绝保旧通过。Rust全库Windows94通过/3忽略、WSL95通过/5忽略；fmt/相关clippy/TS19测试/类型/py_compile通过。原始日志及摘要见[tapi-dot-validation.json](tapi-dot-validation.json)。macOS仍待本修订重新dispatch；尚未取得本修订真实tapi-samples.json，不预写通过。

## TAPI诊断stage精化（run49245427938后）

run49245427938/6101ef9d仍在control-O0-bcf以OBF-003/indirect-or-unknown-link-input失败。已读取本地导入tapi-samples.json，五个stub前40行含标准顶层对齐字段；libSystem/libc/libm同327843字节摘要。摘要及有限字段见[tapi-stage-input-evidence.json](tapi-stage-input-evidence.json)，未复制Apple全文。前40行不能排除后部多文档/重复/嵌套字段或其他输入失败，故本次不改结构规则、不猜测放宽。

validate_tapi现在保持OBF-003，按text-size-or-nul/utf8/schema/version/install/targets/target-token/target-host/field-duplicate/targets-syntax分别返回tapi-* stage，manifest根外stage保持。visit最终非UTF8/非原生拒绝改link-input-unknown-format。代表性stage有精确单测，来源/内容绑定与准入规则不变。

prepare采样额外保存field_lines，只匹配列首--- /tbd-version:/targets:/install-name:/archs:/platform:，保留原size/SHA256/前40行；不复制Apple全文、不修改SDK。workflow矩阵前新增runner rustc对aarch64-apple-darwin临时staticlib执行--print=native-static-libs，stderr入rustc-native-static-libs.log，stdout另记，trap清理临时源/产物，不改变产品协议或参数。actionlint/py_compile检查；下一次macOS仍由中枢dispatch，本修订未真机验证。

诊断精化最终回归：Windows/WSL本修订实际CLI quick各17项complete=true，Rust全库95/96通过；原始日志tapi-stage-windows-tests.log、tapi-stage-linux-tests.log及摘要见[tapi-stage-validation.json](tapi-stage-validation.json)。fmt/相关clippy/TS19测试/类型/py_compile/actionlint/docs/usedocs/layout/diff通过。本修订不改TAPI结构规则，macOS需中枢重新dispatch，重点核对具体tapi-* stage、完整field_lines（多文档/重复/嵌套范围）及rustc实际native-static-libs列表；不将未定位失败写成已修复真机成功。

## 列0字段与嵌套字段区分修复

按本批要求，field仅用line.strip_prefix匹配列0顶层键；缩进键不再作为顶层重复，0个列0键仍missing拒绝，多个仍tapi-field-duplicate。新增合法顶层+嵌套targets/install-name/version接受、列0install重复拒绝、顶层缩进/缺失精确stage测试。点后缀/宿主/system install-name/数字version规则不变。prepare增加最多20条indented_key_lines（前导空格数、原行截断120字符），不复制全文，保留既有样本。

重要剩余阻断：已实际读取run49251000154导入的完整field_lines，不仅是前40行。libSystem/libc/libm各39个列0schema、version、targets、install-name，含libSystem.B和system/libcache等独立文档。仅去掉缩进误拒后仍会因多个列0键拒绝，按用户指定恰一个规则保持，不擅自扩展多文档语义。证据摘要见[tapi-nested-input-evidence.json](tapi-nested-input-evidence.json)。rustc原始清单确为-lSystem -lc -lm。实际可见嵌套键例为四空格libraries分节内targets；嵌套行不是当前文件唯一失败条件。下一步需中枢明确多文档TAPI设计/逐文档绑定策略，不能把本次Windows/WSL成功当macOS已修复。

嵌套字段修复最终回归：Windows/WSL实际quick各17项complete=true；全库Windows96通过/3忽略、WSL97通过/5忽略，fmt/clippy/TS19测试/类型/py_compile/actionlint/文档通过。原始日志和摘要见[tapi-nested-validation.json](tapi-nested-validation.json)。macOS本修订未执行；已知39组列0文档仍会按本批规则拒绝，需单独设计决定，不把本次修复称作macOS已恢复。

## TAPI v4多文档结构子集

本次授权后支持按列0精确--- !tapi-tbd行切分文档，每篇单独校验恰一个数字version、系统绝对dylib install-name、非空合法targets（折行/点后缀保留）。首标记前只允许空行；任意一篇缺字段/列0重复/非法格式均拒绝整个文件。嵌套键仍忽略，不当顶层重复。按本批“后续缺宿主先拒绝回报”保守要求，每篇均检查宿主；不默认接纳无宿主的后续文档。整个文件仍受UTF8/无NUL/1MiB及manifest canonical根限制，完整文件摘要进身份，非逐篇名字替代内容。

新增2–3文档夹具包含嵌套-targets和system/libfoo.dylib，单篇libresolv/libc++形态仍接受；首篇缺宿主/错install、列0重复及后篇缺字段/错版本/token/空数组均拒绝。prepare保留field_lines并显式记录schema_count，不扩大采样全文。

仍非完整YAML/TAPI，不解释exports/reexports语义，install-name系统dylib字节未哈希，依赖受信本地/OS假设；不扩展远程/多租户。历史39篇样本只提供有限顶层证据，本修订macOS仍需新dispatch确认所有文档targets/字段及实际链接运行，任何新格式拒绝如实保留，不预写通过。此前“多文档未支持”的记录为历史，本段为本次新增实现，非覆盖旧失败证据。

多文档修复最终回归：Windows/WSL本修订实际quick各17项complete=true；Rust全库97/98通过，fmt/相关clippy/TS19测试/类型/py_compile/actionlint/文档通过。原始日志及summary见[tapi-multidoc-validation.json](tapi-multidoc-validation.json)。macOS仍待中枢重新dispatch，若后续文档缺宿主或有新格式先保留tapi-*拒绝并回报样本，不能用两平台quick冒充真机TAPI通过。
