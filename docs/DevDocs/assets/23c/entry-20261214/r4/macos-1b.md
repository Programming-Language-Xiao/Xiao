# macOS 23C-1B 手动入口设计

本批不在macOS执行，不修改23C-0产品探针或maintenance/workspace-gates，不dispatch。后续由中枢决定新增product-arm64独立步骤或独立job（仅workflow_dispatch、contents:read、macOS-15、jobs=2）。

1. 复用prepare-macos-product.py已核对版本/revision/bottle/依赖闭包的LLVM/lld、观察插件、SDK/TAPI及startup对象清单；保留run/job/attempt/head与SHA256。基线核心和Runtime/HTTP归档在变体前只读保留。
2. 在隔离git archive快照中修改macos.json后逐候选重建核心，不增加生产信任绕过。clang与ld64.lld候选必须同安装bin目录且配套依赖完整；实际-###对象链接命令首tokencanonical等于清单linker，保留InstalledDir/otool依赖。默认源码诊断计划含cc1不可代替对象计划。
3. MachO非加载内容变化前先记录codesign -dv/verify；任何需重签的变体须有中枢批准的测试签名身份，记录签名前后摘要/签名要求/验证结果。ad-hoc仅在明确批准的隔离测试范围使用，不冒称发布信任或签名就绪；无法构造则not_run。
4. Runtime/HTTP归档加未用ARM64对象；HTTP离线回环请求或本机服务，输出/错误/exit以普通基线为准并逐字比较。身份必须实际包含HTTP组件与归档摘要。TAPI副本exports加未用符号，保留v4多文档/targets/system install-name，所有引用SDK副本路径显式入清单；原SDK不修改。
5. CRT候选以受控startup对象或实际依赖TBD副本缺符号构造，清单接纳后真实ld64失败才算；不能将摘要拒绝算加载/链接证据。RTTI/EH按固定xollvm源和补丁重建不同真实编译flags，保存CMakeCache/ninja命令；若opt接受则记录成功结果，不强迫拒绝。ABI/架构使用可复现arm64/x86_64真实候选，无法构造not_run。
6. 所有候选实际CLI基线miss/hit→候选成功miss/hit→恢复保留原核心/物料hit。core_sha混杂单列。接纳故障后旧EXE哈希不变、无新IR/成功缓存/成功回执；精确中断需阶段观测，kill不能替代断电。断电仅隔离VM另立执行条件。
7. 新步骤日志、候选manifest/核心摘要、EXE内嵌身份、runtime stdout/stderr/exit、cache与旧EXE前后摘要，汇入receipt并always finalize/upload；success/rejected/failed/not_run分开，脚本complete不等于R4 closed。不上传巨型SDK/EXE，不更改Runtime/ABI/registry/根README，不发布。
