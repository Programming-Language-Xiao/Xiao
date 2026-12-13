# FIX2 候选冻结

唯一隔离研究候选 xollvm：commit `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1`，tree `c18e4bc9fc2b770f7957dbbedddb15b32c7910ed`，此 commit 无本地 tag。不得用浮动 main 或 LLVM major 代替源码/二进制身份。

LLVM23.1.7官方全源码比对已完成：282文件中仅LICENSE内容映射闭合，281来源未决，不能标为已证明自有。详见source/audit-llvm23/REPORT.md；技术可用不改变产品引入拒绝结论。

| 候选 | 工具结论 | 来源/产品结论 |
| --- | --- | --- |
| xollvm | Windows GNU opt23插件→MSVC后端真实96/96；Linux23.1.7真实96/96与HTTP关闭32/32；macOS run49102044904真实96/96、最小/effect各32/32 | 根Apache-2.0 WITH LLVM-exception + legacy NCSA已归档；282文件逐文件来源签收未完成，产品引入拒绝 |
| eshard | 未验证23工具与真实语义 | 不作为通过备用，逐文件来源缺证 |
| 原始OLLVM | 旧接口，非stock23插件 | 不进入本批构建 |
| Pluto | 不满足来源要求 | 许可不明拒绝 |
| YANSOllvm | 不进入构建 | GPLv3默认拒绝 |

未新增候选源码到产品；构建工具GCC及其运行库许可不等于候选pass许可，未来工具分发闭包仍需独立审查。详细根许可、逐文件Git blob摘要及衍生补丁见 source/、xollvm-cmake.patch、licenses.md。
