# 固定282文件来源审计（LLVM23.1.7基准）

后续扩展结果见extended/REPORT.md：LLVM14/17全源包、175个非shallow历史commit树、同作者fork检索后，具体内容对应46闭合、236仍缺；原始权属授权与发布签收仍0/282。下文1/281仅为本轮LLVM23官方基准映射，不是最新扩展对应计数。

内容映射已闭合 **1**，未决 **281**；法律/发布责任人来源签收 **0/282**。这里的“闭合”仅指官方源码内容映射可独立校验，不等于发布签收。完整逐文件状态、源路径/原始与当前摘要、许可头行号、Git首次出现/改写差异及缺口见files.json和files.tsv。

已闭合内容：LICENSE → LICENSE.TXT, bolt/LICENSE.TXT, cross-project-tests/debuginfo-tests/dexter/LICENSE.txt, llvm/LICENSE.TXT, llvm/utils/lit/LICENSE.TXT。

本次完整取得官方llvm-project-23.1.7.src.tar.xz并校验SHA256；不是仅凭tar摘要替代文件比对。官方源包信息、扫描文件数见baseline.json。源包/解压内容位于D:/Temp，不入仓库。校验了固定发布摘要，未在此审计验证GPG或attestation签名。

方法：对全官方源包扫描每个普通文件的SHA256；对每个xollvm文件检查明确同逻辑路径（根路径、llvm/前缀、根cpp映射llvm/lib/Transforms/Obfuscator）、全包字节匹配及同basename候选。basename仅用于找候选，不据此认定派生；不同CMakeLists.txt/Utils.cpp等同名不能认作原文件。无匹配不证明原创，也不能排除旧OLLVM或其他第三方移植、改名、重写、片段复制；本次没有做全互联网/全历史代码相似性穷举。

对每个文件追踪固定commit可达的git --follow历史，记录最早版本commit/作者字段/路径/摘要及许可头；文本改变保存逐文件history-patches/*.diff.gz。git的改名/复制追踪基于相似度启发式，不等于真实来源链。108份差异仅证明仓库内演化，不伪称LLVM来源补丁；任何同路径LLVM比较差异均独立保存在llvm-comparison-patches，明确只是对照。二进制图片由原始/当前摘要及历史标注，未生成有损文本diff。

风险分布：{"medium": 153, "high": 128, "low-content-match": 1}。高风险包含pass/公共实现/头文件/生成池以及图片素材：FLA/BCF/SUB、AES、VM/ADec等源文件缺独立原创或导入授权证明；图片还缺素材作者/来源授权。其余构建/测试/文档同样逐文件留有缺口，不因不编译就自动豁免。风险级别是审阅优先级，不是侵权结论。

Git根LICENSE于2026-07-18 b985f4f9fcee9c2b0cde114acc5355b3a3f53876加入，而初始源码导入2066d80b72552c425f00f656b6630ba951859622为2026-04-15；首次作者字段undx不是独立的版权权属证明。后加根LICENSE不能单独证明初始导入时的许可/通知闭包，需维护者解释覆盖授权与更早来源。完整提交证据见history-context.json。

建议签收范围：可签收“固定版本/摘要和逐文件比较过程已复现”以及上述官方内容映射；不建议签收任何尚未证明原创或导入授权的xollvm文件用于产品分发。未决逐文件须提供原项目/URL/commit、作者/贡献授权、原许可证和NOTICE、导入/改写patch及保留通知；自有声明需具名维护者明确到文件并经独立审阅。GPL/未知许可仍拒绝，不推定整个树继承LLVM许可。项目探针补丁xollvm-cmake.patch仅对固定CMakeLists作参数拆分，原blob与patch摘要已有归档，它不能修复上游原始权属缺口。

结论：逐文件证据已整理到可审阅粒度，但无法把未决来源编造成自有实现。保持23B来源硬阻断；不改产品、不commit/push，不代发布责任人签收。
