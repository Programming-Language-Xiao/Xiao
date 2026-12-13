# 来源签收状态：研究固定，产品拒绝待补证

最新扩展审计见source/audit-llvm23/extended/：LLVM14.0.6、17.0.6官方全源包分别扫描112452、132062文件，tag commit及源包摘要已归档；xollvm非shallow全部175可达commit逐树精确blob检索；同作者und3ath/ollvm固定edd79f804a4cdd32dde27c24d2c42fb5d1e131c9提供46非微小文件精确对应，20改写候选有原始/当前摘要与补丁。具体内容对应46闭合/236未闭合，不是原始权属授权闭合；自有已证明0，发布签收仍0/282。API树截断、原文抓取403限流/404逐文件保留，未命中不推定原创。历史源包仅官方URL+本地完整摘要，GPG/attestation未验证。

新增LLVM23.1.7全源码逐文件审计：见source/audit-llvm23/REPORT.md、files.json/tsv及validation.json。已校验源包179158188字节、SHA256 dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c并扫描180651个普通文件；仅LICENSE找到官方全字节匹配（路径迁移），281文件仍无法证明外部来源或原创权属。108份仓库最早可达版本到固定commit的改写patch不等同LLVM派生证明；本地CMake探针补丁另有原始摘要/工作树摘要及反向应用检查。审阅优先级128高、153中、1内容低风险，不是侵权判断。旧unresolved-files清单保留为先前基线，最新逐项证据以audit-llvm23为准；独立签收仍0。

## 逐文件未决清单

已归档固定commit fd20aaf2f8a14097b16552c0f8d7422cbe6105f1、tree c18e4bc9fc2b770f7957dbbedddb15b32c7910ed，source/files.json含282个原始Git blob的SHA256，source/licenses/LICENSE为许可原文；xollvm-cmake.patch与source/actual-working.patch记录衍生改动。macOS干净检出的282文件清单与本地逐条相同，macos/source/applied.patch记录实际应用，不能把技术复现当作版权来源签收。

source/unresolved-files.json及.txt穷举全部282个未签收文件、各自SHA256、缺失证明、风险和补证要求：99个.c/.cpp/.h/.hpp实现、182个构建/测试/文档、1个LICENSE。275文件未命中来源关键词；另7个仅是LICENSE/README/构建及文档等关键词命中，有些只是license示例函数，不证明来源。没有任何一组因命中而自动通过。

高优先：Flattening.cpp、BogusControlFlow.cpp、Substitution.cpp、Utils.cpp、OpaqueUtils.cpp、registration/PluginEntry.cpp、ObfuscationPipeline/Config/Options及对应头；以及虽未启用但进入插件编译闭包的AES stub、VM、ADec等。尚无法独立证明其原创作者、导入项目/版本、历史OLLVM衍生关系和所需通知完整保留。其余构建/测试/文档也缺原作者/导入来源映射，LICENSE需确认声明主体有权覆盖相应内容。具体路径一律以穷举清单为准，不将此重点列表当成完整清单。

风险是原始版权/许可/NOTICE遗漏、许可组合或分发义务不明、导入代码与上游安全修复失联。补证须维护者逐文件来源映射、导入commit/原始许可证、代码比对与通知差异、传递依赖清单及具名独立审阅/发布责任人签收。Agent没有这些证明，不替责任人签收；来源不明实现不得产品化，GPL默认拒绝。

`source-audit.py` 先验证完整commit/tree，再对282个Git blob逐文件SHA-256，不受工作树换行转换影响；根LICENSE原文保存在 source/licenses/LICENSE。`source/files.json` 给逐文件声明摘取与 `provenance_signed_off=false`。此算法较FIX的关键词范围不同，275文件未检出声明，计数不能与FIX的265直接当作趋势比较。

仅有根许可证和Git历史不能证明导入源码已保留全部更早版权声明。FLA/BCF/SUB及多个公共实现无独立来源声明；沿历史可追到2026-04-15 Initial release，完整历史证据沿用FIX/provenance-history.json。缺维护者逐文件导入来源、与更早OLLVM代码对照、通知保留证明、传递依赖及独立主审。不能伪造来源签收。本次裁定是**拒绝产品引入与发布，允许固定隔离研究复跑**。GPL与未知许可替代候选保持拒绝，不获取编译其实现。

衍生补丁 xollvm-cmake.patch 仅将LLVM_DEFINITIONS从空格字符串正确拆分为参数，不改pass算法。source/identity.json 的dirty仅记录本机实际工作树；canonical blob manifest对应未打补丁的固定commit，二者必须联合补丁摘要解释。macOS CI从干净commit审计后应用同一补丁，并保存实际diff；源码与补丁摘要进入工具身份，不覆盖上游版本。

LLVM官方23.1.7源包SHA256 `dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c`，许可Apache-2.0 WITH LLVM-exception，参见[发布资产](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.7)。macOS Homebrew23.1.7 revision1及源码checksum需同时匹配，保留brew完整依赖和formula/bottle元数据；版本不符立即失败，不静默升级。详见[formula API](https://formulae.brew.sh/api/formula/llvm.json)。二进制工具依赖许可和通知闭包仍未签收，研究产物不分发入仓库。
