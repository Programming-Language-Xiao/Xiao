# 23C-1E 真实RTTI/EH/stdlib ABI候选

本批只隔离夹具/探针/证据/设计，不改产品工作树、Runtime/ABI/registry/清单/限额，不commit/push/发布。固定282文件源SHA逐字核验后复制，原source、固定SDK/插件不覆盖；候选只修改git archive HEAD的隔离manifest中的plugin路径和SHA，重编核心后调用实际Bun CLI。核心重编本身进入身份，不能称miss仅由插件配置造成。

## 构建与准入方法

Windows SDK为MSYS2 UCRT64 LLVM23.1.7，llvm-config报告RTTI=YES、默认cxxflags带-fno-exceptions；固定xollvm CMake声明LLVM_REQUIRES_EH ON，源码ObfuscationConfig.cpp真实使用throw/catch，所以插件EH和opt EH字符串不同不自动等于不兼容。原manifest abi字符串只是历史描述，不用它替代编译flags和加载结果。

Windows `-fno-rtti`全插件在隔离源/构建目录真实构建，configure约40秒、54步build约190秒，产物SHA cd8fd162698bd43b1ab4dbc2474cfdfdd2c618ab9d23141f57b4ee8f0e7f4c99。`-fno-exceptions` configure成功约14秒，先编译真实异常TU约4.5秒被编译器拒绝exception handling disabled；没有完整plugin，故该类别为**build failed / load not_run**，不算真实EH载入拒绝。原始CMakeCache/build.ninja/规则及日志分别保存。

WSL固定SDK llvm-config RTTI=NO、-fno-rtti/-fno-exceptions；候选用不改xollvm文件的CMake wrapper，在target创建后追加-frtti或-U_GLIBCXX_USE_CXX11_ABI -D_GLIBCXX_USE_CXX11_ABI=0，覆盖默认顺序，保存wrapper、最终ninja命令。前者尝试反向RTTI配置，后者是真实libstdc++ dual ABI编译差异；不靠改API版本常量/随机二进制/模拟崩溃制造ABI负例。每插件构建最多900秒、configure120秒，core最多1200秒；超时是夹具not_run/failed，不更改产品300秒门槛。

首个ABI=0 wrapper未显式保留-fno-rtti，CMake有效flags令其也启用RTTI。其真实CLI拒绝与RTTI-on同为缺少LLVM typeinfo，属于混杂，保留原结果但不算纯ABI隔离证据；追加独立cxxabi0-nortti候选，明确-fno-rtti后再测，未覆盖原候选/plugin/日志。

候选实际CLI plain→O0 FLA initial miss→repeat hit；成功必须输出0/0/1/1各换行、stderr空、exit0、FLA计数>0、内嵌tools身份包含候选plugin SHA、EXE repeat SHA相同。失败保存真实code/stage并断言旧EXE保持/无新IR/无成功缓存；OBF-003摘要预检绝不升级为真实加载拒绝。独立opt -load-pass-plugin的原始stderr仅用于诊断，不替代实际CLI或证明效果。

## 证据与状态

windows-build.json与linux/build-matrix.json保存原始构建状态；windows/*-candidate.json、linux/*-candidate.json保存准入核心/manifest/plugin SHA、实际CLI/运行结果。complete仅表示该脚本执行结束；真正类别统计以matrix.json为准（生成后）。加载成功必须写success，不能因为预期负例而改插件再重试直到失败。

RTTI-off不是C++ ABI一定失配的证明：LLVM大量使用自有isa/cast而不要求C++ dynamic_cast，插件无RTTI仍可能正常运行。EH-off源无法编译时不能用可加载dummy库替代；如果想观测真实EH unwinding/RTTI使用的ABI破坏，需额外有来源/审批的实际源构造，超出本批“固定源/patch”范围。架构候选1A已有真实OBF-004，但不等同所有ABI类别已覆盖。CRT空归档真实链接失败见1B原始回执，不能当插件加载失败。

## macOS 1B

扩展设计见 [macos-1b.md](../../entry-20261214/r4/macos-1b.md)：候选工具/SDK-TBD/Runtime-HTTP/CRT-startup/故障插件/架构/RTTI-EH/stdlib ABI逐项，签名前后SHA、codesign/otool/lipo调查，重签仅明确授权测试身份，不能绕过library validation/SIP或冒称公证/发布。独立手动job按候选串行构建与真实CLI，always上传partial。现有macOS128×语义/HTTP真机不证明1B材料/载入负例，本批不改workflow、不dispatch、不声明1B通过。

R4仍需完整真实配置类别与来源边界、有效材料cache变体恢复、精确发布阶段kill/断电、macOS1B、独立复审；不因本批某插件success/rejected而关闭R4或升级签收。

## 最终实测

| 平台/类别 | 最终状态 | 实际结果 |
|---|---|---|
| Windows RTTI-off | success | 固定282源-fno-rtti完整构建190.05s；匹配清单/core后CLI plain/FLA initial miss/repeat hit，FLA=2，输出0/0/1/1逐字相同；不是负例 |
| Windows EH-off | build failed / load not_run | -fno-exceptions真实异常TU4.47s编译拒绝，无完整DLL，不能伪称已载入 |
| WSL RTTI-on | rejected | 真实-frtti插件70.18s构建；匹配清单/core后实际CLI OBF-004/obfuscation，loader缺typeinfo for llvm::cl::GenericOptionValue |
| WSL ABI0首构造 | rejected，混杂 | ABI0插件69.27s构建，但RTTI也启用，loader同样先缺typeinfo，保留不算纯ABI证明 |
| WSL ABI0+noRTTI | rejected，隔离ABI负例 | 明确-fno-rtti + ABI0真实构建70.03s，loader缺_ZTVN4llvm2cl3optISsLb0ENS0_6parserISsEEEE（旧std::string ABI的LLVM option vtable），CLI OBF-004/obfuscation |

所有Linux拒绝均经过匹配插件SHA的隔离manifest重编core、plain成功后才进入实际opt阶段，旧EXE保持/无新IR/无成功缓存全部true；不是digest预检OBF-003。原始loader stderr为独立opt诊断，CLI原始JSON/argv在各candidate/initial.stdout.log；两者同时保留，不用opt诊断代替CLI。RTTI与双ABI是不同真实未解析符号，不归为同一“任意ABI失败”。

Windows候选core约682.08s，WSL候选core首次211.70s、后续66.22s/69.33s，均在1200s夹具上限内；这不是产品单次300s构建预算，实际CLI仍用128×/64MiB/300s/1GiB。每插件构建-j2且Windows/WSL串行，无系统/环境中止。CMake源码原件和workspace产品manifest未改；wrapper只在隔离构建选择真实配置。独立review仍pending。

R4类别覆盖增量：真实RTTI不匹配加载拒绝（WSL）和真实stdlib双ABI加载拒绝（WSL）已补；Windows无RTTI可正常加载，不能写成Windows RTTI失配必失败。EH-off无法构建，EH载入失败类别仍not_run；不同EH运行库/unwind异常传播、Windows不同CRT/stdlib插件全类别、macOS1B材料/签名/加载、精确事务kill/断电仍未覆盖。1B已有CRT坏输入链接失败仍是链接负例，不能写为插件载入失败。架构历史负例另列，不重写旧回执。

Python编译、实际候选身份/CLI/保护/有效flags审计、文档检查通过；original-material-check.json核验产品清单与初始工作树物理SHA一致、与Git blob仅有checkout CRLF差异，固定Windows插件/Runtime及原282源未变。逐文件清理windows-cleanup.json/linux-cleanup.json共67734883字节，保留变体插件/核心和原始证据。没有commit/push/发布。

共享分支说明：入口HEAD3e7c9409，执行期间外部提交macOS性能回执79a34c3c进入同一工作树；本代理未commit/push。本批候选snapshot.json记录各自真实HEAD，结束HEAD为79a34c3c8f41d4379c46e44c7455b92f5432ba11。外部macOS性能证据不等于本批macOS1B配置/载入负例，未被拿来填补该缺口。
