# FIX2 冻结增量（23B不自动开放）

继承FIX/freeze-proposal.md的调用顺序、未来XIAO_OPT候选、CLI集合映射、种子、身份与失败关闭要求，本批不实现产品开关或缓存。

- 输入：现有核心协议在本机生成真实IR；release Runtime避免debug归档引入未登记组件。产品组件验证拒绝必须停止，禁止绕过、伪造元数据或把Windows IR改triple当host产物。
- 管线：verify → default<O0..3> → sub→bcf→fla固定集合/参数、种子1、混淆+verify → clang禁IR普通pass后端 → 仅对象链接，无LTO。后端仍可折叠；FIX2的effectiveness.py检查去文件头后的反汇编指令流，并对额外普通优化生成的对象/运行作诊断对照。
- 有效性仅限固定样本的描述：指令流差异证明未全部消失，不证明原始每个替换指令均保留、对所有输入有效、不可破解或安全强度。真实Xiao样本仍以Runtime调用为主，不能用effect样本外推SUB覆盖率。
- 失败关闭：generate.py任一build/golden失败直接退出；matrix后续行可收集独立失败证据但该行不调用后续阶段；finalize.py对完整96/32/32矩阵逐行、重复IR和缺插件失败注入检查，任何失败让job非零。CI上传成功不代表探针通过，必须同时看job结论和summary。
- 物料：core/Runtime、opt/clang/llvm-as/llc/llvm-config、plugin/SDK配置、源码commit/tree/逐文件摘要、补丁、依赖、目标、O级、pass参数/顺序、种子、输入IR与链接闭包均纳入探针身份；这些尚未接入产品缓存。
- 性能：每行5次运行与对象/EXE体积、命令耗时；仍不是5次独立冷编译/RSS代表性基线。最终二进制确定性、不同种子和完整错ABI/崩溃/预算失败注入仍缺。

macOS独立手动workflow只负责工具与探针，无发布、PR、registry或产品修改。run49102044904已由中枢dispatch成功并回填run/attempt/head、runner/Xcode/SDK身份、artifact manifest摘要及真实矩阵；三平台有限技术证据已齐。许可证来源闭包仍独立阻断，技术通过不能代替来源签收；实现前必须冻结项和建议见gate-recommendation.md。
