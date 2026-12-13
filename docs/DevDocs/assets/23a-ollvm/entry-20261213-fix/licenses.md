# 许可与来源审阅：隔离研究可继续，产品引入阻断

固定 xollvm commit `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1`、tree `c18e4bc9fc2b770f7957dbbedddb15b32c7910ed`，与 23A 相同。`source-files.json` 对 282 个 Git 跟踪文件逐文件给出 SHA256 和声明摘取；`source-identity.json` 登记补丁后的工作树及 manifest 摘要。根许可证原文沿用 [23A 保存副本](../entry-20261213/licenses/xollvm-LICENSE)，Apache-2.0 WITH LLVM-exception，附 legacy NCSA 文本。补丁仅拆分 LLVM CMake 宏参数，单独归档及纳入身份，不改变 pass 算法。

本次取得完整 Git 历史，`provenance-history.json` 对三个 pass、公共工具、AES stub、注册器及 LICENSE 记录沿重命名历史。主要 pass 可追到 2026-04-15 Initial release；导入提交及仓库维护历史不能证明全部原创或已保留更早 OLLVM 声明。自动摘取发现 265/282 文件没有匹配到许可/版权/来源行，包括 Flattening/BogusControlFlow/Substitution/Utils/OpaqueUtils/AES stub；这不是“无许可”的法律判定，却是逐文件来源闭包未完成的实质缺口。不得把根 LICENSE 自动等同于每一来源已签收。须补维护者来源清单、上游 OLLVM 派生通知及逐文件比对、NOTICE/二进制分发通知、传递依赖、公告与独立主审。

MSYS2 LLVM 包声明 Apache-2.0 WITH LLVM-exception；GCC/libstdc++ 等构建工具及动态依赖另有其许可与例外，插件依赖闭包必须随未来分发审查。研究使用 GCC 不等于引入 GPL 混淆候选，本批不分发工具二进制；也不宣称整个工具包均为 Apache。Windows GNU 插件依赖的 libLLVM/libstdc++/libgcc/压缩库身份须单独冻结。

候选结论：仅 xollvm 继续隔离探针；eshard 未完成构建与逐文件来源审阅；原始 OLLVM 老接口不满足 23；Pluto 许可不明拒绝；YANSOllvm GPLv3 默认拒绝。本批没有获取/编译后两者源码，也没有将任何候选导入产品或 registry。

原始包信息来源：[MSYS2 LLVM 包](https://packages.msys2.org/packages/mingw-w64-ucrt-x86_64-llvm)、[Homebrew formula API](https://formulae.brew.sh/api/formula/llvm.json)、[LLVM 23.1.7 发布](https://github.com/llvm/llvm-project/releases/tag/llvmorg-23.1.7)。网页/根许可证的声明不能替代来源审阅。gstack/superpowers 不在本会话技能目录，现有浏览器插件工具未提供，故使用本地命令与网页检索，不额外安装全局技能栈。
