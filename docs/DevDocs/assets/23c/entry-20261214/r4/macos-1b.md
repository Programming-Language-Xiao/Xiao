# macOS 23C-1B 手动入口设计

2026-12-15 23C-1E 补充：当前128×真实语义/HTTP run49457157655不等同下述1B材料/载入负例已通过；本批只设计，不改workflow、不dispatch。Windows/WSL真实RTTI/EH/stdlib ABI调查见[1E回执](../../entry-20261215/rtti-eh/README.md)。128×/64MiB/300s/1GiB不变，失败不能通过增加限额消解。

本批不在macOS执行，不修改23C-0产品探针或maintenance/workspace-gates，不dispatch。后续由中枢决定新增product-arm64独立步骤或独立job（仅workflow_dispatch、contents:read、macOS-15、jobs=2）。

1. 复用prepare-macos-product.py已核对版本/revision/bottle/依赖闭包的LLVM/lld、观察插件、SDK/TAPI及startup对象清单；保留run/job/attempt/head与SHA256。基线核心和Runtime/HTTP归档在变体前只读保留。
2. 在隔离git archive快照中修改macos.json后逐候选重建核心，不增加生产信任绕过。clang与ld64.lld候选必须同安装bin目录且配套依赖完整；实际-###对象链接命令首tokencanonical等于清单linker，保留InstalledDir/otool依赖。默认源码诊断计划含cc1不可代替对象计划。
3. MachO非加载内容变化前先记录codesign -dv/verify；任何需重签的变体须有中枢批准的测试签名身份，记录签名前后摘要/签名要求/验证结果。ad-hoc仅在明确批准的隔离测试范围使用，不冒称发布信任或签名就绪；无法构造则not_run。
4. Runtime/HTTP归档加未用ARM64对象；HTTP离线回环请求或本机服务，输出/错误/exit以普通基线为准并逐字比较。身份必须实际包含HTTP组件与归档摘要。TAPI副本exports加未用符号，保留v4多文档/targets/system install-name，所有引用SDK副本路径显式入清单；原SDK不修改。
5. CRT候选以受控startup对象或实际依赖TBD副本缺符号构造，清单接纳后真实ld64失败才算；不能将摘要拒绝算加载/链接证据。RTTI/EH按固定xollvm源和补丁重建不同真实编译flags，保存CMakeCache/ninja命令；若opt接受则记录成功结果，不强迫拒绝。ABI/架构使用可复现arm64/x86_64真实候选，无法构造not_run。
6. 所有候选实际CLI基线miss/hit→候选成功miss/hit→恢复保留原核心/物料hit。core_sha混杂单列。接纳故障后旧EXE哈希不变、无新IR/成功缓存/成功回执；精确中断需阶段观测，kill不能替代断电。断电仅隔离VM另立执行条件。
7. 新步骤日志、候选manifest/核心摘要、EXE内嵌身份、runtime stdout/stderr/exit、cache与旧EXE前后摘要，汇入receipt并always finalize/upload；success/rejected/failed/not_run分开，脚本complete不等于R4 closed。不上传巨型SDK/EXE，不更改Runtime/ABI/registry/根README，不发布。

## 候选类别与真正准入点

| 类别 | 隔离构造 | 必须记录/限制 |
|---|---|---|
| opt/clang/llc/linker | 固定工具同架构有效副本、非加载内容变体 | Mach-O签名覆盖变更后可能不能加载，先codesign/otool/lipo识别，不能只改digest；同目录配套clang与ld64.lld仍需-###首命令canonical匹配 |
| SDK/TBD | 复制完整被引用v4多文档stub及必要根，保留targets/install-name/exports语义 | 不修改原SDK、不将system dylib内容冒称已散列；显式路径经现有TAPI规则验证，HTTP使用http_link_inputs中的libresolv.tbd副本并真实选择http组件 |
| Runtime/HTTP | 同一次锁定release构建配套归档，追加未用ARM64对象 | plain、miss/hit、恢复原核心/归档hit；HTTP运行受控loopback，不靠未使用归档变动冒称身份覆盖 |
| CRT/startup | 对真实link_inputs_before/after或系统TBD副本做可解释缺依赖变体 | 系统SDK未必有crt对象，不伪造存在；只在生成清单实际列出/链接选中时测试；匹配manifest后真实linker失败才算 |
| 故障plugin | 固定源码/观测补丁来源，分别注册缺失、pass崩溃、非法IR | 编译产物需真正运行opt，保留stderr、signal与CLI code/stage；digest拒绝/配置失败不代替加载或pass执行 |
| 架构 | 能本机实际构建则arm64/x86_64 thin插件、或记录slice | lipo/otool显示真实CPU类型；Apple Silicon翻译层/多架构可能接受，结果如实，不把架构不同预设失败 |
| RTTI/EH | 固定282源逐字核验；隔离CMake target真实-frtti/-fno-rtti/-fexceptions/-fno-exceptions | 保存最后有效flags顺序，SDK导出选项可能覆盖请求；源含throw/catch，EH-off可能编译失败，没有plugin则load not_run；若加载成功必须做语义/计数/cache，不强迫拒绝 |
| C++ ABI/stdlib | libc++/libstdc++不同ABI或合法可构造的部署目标/运行库变体 | 不以_GLIBCXX双ABI机制假定适用于libc++；Mac SDK不存在libstdc++时not_run，不能为负例安装不受控工具链/污染固定目录 |

同一候选只有在独立快照中生成包含其真实路径/摘要的macos.json并重建xiao-core后才测试。原生产清单不改，基线原核心字节保存。源/补丁/abi字符串等其它常量不随意改写；variant的真实配置单列回执，不能把声明字符串当编译证明。接纳后失败须到实际opt/链接阶段；OBF-003等预检不升级为负例已载入。

## 重签条件与信任边界

所有Mach-O工具/plugin复制前保存codesign -dv --verbose=4、codesign --verify --strict、otool -L/-l、文件SHA和签名主体/CDHash；修改后先在隔离目录验证。重签仅在中枢明确授权的测试身份/entitlements/范围内进行，记录授权、签名命令、前后SHA、verification及被试核心manifest SHA。ad-hoc会改变签名/信任与字节身份，只能作为经批准测试手段，不继承上游公证/发布签名。没有签名身份、权限、架构或ABI工具时not_run，不关闭library validation/SIP/Gatekeeper来取巧。不得导出私钥到回执。

## workflow草案（本批不实施）

独立workflow_dispatch的1B job优先串行needs现有product job，避免将每候选核心重编/插件重编塞入现有120分钟语义/性能job。初始化run/job/attempt/checkout SHA与只读基线→prepare固定来源/签名调查→候选逐类构造/构建（-j2，每插件900s、单核心1200s；外层超时只收割，不改产品300s）→实际CLI基线/候选/恢复→always归档。候选超时/失败仍保留partial JSON和原日志；精确一次试验不因预期不符自动修改plugin/签名/flags重试，后续新构造另目录。

每candidate.json至少有来源文件清单/patch SHA、原始CMakeCache/build.ninja及有效编译flags、plugin/tool/material SHA、签名前后记录、匹配manifest/核心SHA、实际CLI argv/JSON code/stage、opt原始stderr/signal、EXE身份与runtime stdout/stderr/exit、cache miss/hit、old EXE before/after SHA、无正式IR/成功缓存断言、wall/RSS采样方法和限制、status(success/rejected/failed/not_run)、blocked reason。artifact索引逐文件SHA；独立opt仅作loader原始诊断，不替代实际CLI。aggregate complete是脚本执行完，不等于各类别有真实加载失败或R4关闭。
