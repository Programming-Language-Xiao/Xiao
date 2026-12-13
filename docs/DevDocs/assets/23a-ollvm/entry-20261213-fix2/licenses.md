# 来源签收状态：研究固定，产品拒绝待补证

`source-audit.py` 先验证完整commit/tree，再对282个Git blob逐文件SHA-256，不受工作树换行转换影响；根LICENSE原文保存在 source/licenses/LICENSE。`source/files.json` 给逐文件声明摘取与 `provenance_signed_off=false`。此算法较FIX的关键词范围不同，275文件未检出声明，计数不能与FIX的265直接当作趋势比较。

仅有根许可证和Git历史不能证明导入源码已保留全部更早版权声明。FLA/BCF/SUB及多个公共实现无独立来源声明；沿历史可追到2026-04-15 Initial release，完整历史证据沿用FIX/provenance-history.json。缺维护者逐文件导入来源、与更早OLLVM代码对照、通知保留证明、传递依赖及独立主审。不能伪造来源签收。本次裁定是**拒绝产品引入与发布，允许固定隔离研究复跑**。GPL与未知许可替代候选保持拒绝，不获取编译其实现。

衍生补丁 xollvm-cmake.patch 仅将LLVM_DEFINITIONS从空格字符串正确拆分为参数，不改pass算法。source/identity.json 的dirty仅记录本机实际工作树；canonical blob manifest对应未打补丁的固定commit，二者必须联合补丁摘要解释。macOS CI从干净commit审计后应用同一补丁，并保存实际diff；源码与补丁摘要进入工具身份，不覆盖上游版本。

LLVM官方23.1.7源包SHA256 `dad1251bcc0b96000c6dc68097b571b7de9794cb77c30c0adbd35d297de6923c`，许可Apache-2.0 WITH LLVM-exception，参见[发布资产](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.7)。macOS Homebrew23.1.7 revision1及源码checksum需同时匹配，保留brew完整依赖和formula/bottle元数据；版本不符立即失败，不静默升级。详见[formula API](https://formulae.brew.sh/api/formula/llvm.json)。二进制工具依赖许可和通知闭包仍未签收，研究产物不分发入仓库。
