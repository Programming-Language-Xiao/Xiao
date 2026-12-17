# 23C-EH-PROBE 固定工具链装载验证

WSL 实际 Bun CLI 复现了一个 C++ 异常 ABI 装载负例。使用 `-fsjlj-exceptions` 编译的完整 xollvm
插件通过候选核心的摘要预检，固定 LLVM 23.1.7 `opt` 在装载时找不到 `__gxx_personality_sj0`。
CLI 耗时 14.586 s，退出 2，返回 `X11-CLI-OBF-004/obfuscation`。
[实际 CLI 输出](wsl/sjlj-initial.stdout.log) · [独立装载诊断](wsl/sjlj-opt.stderr.log)

候选核心从 `462f44d6b2f7af3c9298cfaa8543f1651db499f0` 的 Git 归档构建，两个隔离清单各替换
`plugin` 的路径和 SHA-256。两次插件构建都使用固定的 282 份源文件，构建前后逐文件校验。固定 xollvm
提交为 `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1`，基线树为
`c18e4bc9fc2b770f7957dbbedddb15b32c7910ed`，应用既有两项补丁后的内容树 SHA-256 为
`4f5272bc396043942f33bb77617eb16d595a5b57ca01aa01e5c002d12014d3dc`。
许可证与来源边界沿用固定 `Apache-2.0 WITH LLVM-exception` 记录。
[源身份](../../../23b/entry-20261213/source-identity.json) · [冻结说明](../../../../23b-ollvm-freeze.md)

| 候选 | configure / 完整插件构建 / 核心构建 | 实际 CLI 结果 |
| --- | --- | --- |
| DWARF `-fdwarf-exceptions` | 36.167 / 76.043 / 363.129 s | plain 成功，O0 FLA 首次 miss、重复 hit。FLA 变换 2 次，两次产物的嵌入身份和 EXE SHA-256 相同 |
| SJLJ `-fsjlj-exceptions` | 37.680 / 77.245 / 70.321 s | plain 成功，O0 FLA 装载拒绝。匹配清单的核心返回上述 OBF-004 |

两个 CMake wrapper 都对最终目标追加 `-fno-rtti -fexceptions -D_GLIBCXX_USE_CXX11_ABI=1`，只替换
EH 模型 flag。AddLLVM configure 会提示启用 RTTI，实际 C++ 编译命令以 wrapper 的 `-fno-rtti` 为准。
两份 ELF64 x86-64 插件均完成 54 步构建，导出 `llvmGetPassPluginInfo`，有相同的
`DT_NEEDED` 库列表。DWARF 使用 `__gxx_personality_v0`，SJLJ 需要 `__gxx_personality_sj0`
及 `_Unwind_SjLj_*`。固定宿主上的 `libstdc++.so.6` 和 `libgcc_s.so.1` 提供 DWARF 对照所需
符号，SJLJ 所需的符号在固定运行库的导出中缺失。
[DWARF 符号](wsl/dwarf-symbols.log) · [SJLJ 符号](wsl/sjlj-symbols.log)

两份 plain 和 DWARF 混淆产物逐字节输出 `0\n0\n1\n1\n`，stderr 为空，退出 0。SJLJ 拒绝前预置
可运行的 plain EXE，并保留 DWARF 的成功缓存作为哨兵。拒绝后 EXE SHA 和运行结果保持，已有成功缓存
逐文件 SHA 相同，无新增 IR/BC、成功缓存或 staging 残留。独立 `opt -load-pass-plugin` 的 stderr
用于区分装载诊断，实际 CLI 结果来自匹配候选核心的 Bun 调用。
[完整构建与 CLI 收据](wsl/summary.json)

Windows 本批核验 MSYS2 UCRT64 LLVM 23.1.7 的 95 个固定清单文件，确认固定插件导入
`__gxx_personality_seh0` 与 `_Unwind_Resume`。旧 `-fno-exceptions` 的单 TU 编译在
`ObfuscationConfig.cpp:201` 失败，耗时 4.47 s。本批 Windows EH 候选装载为 `not_run`。
本证据覆盖 WSL 固定宿主的动态符号解析失败。跨模块实际异常传播，以及 Windows/macOS 的 EH 负例仍未实测。
[Windows 固定物料核验](windows-fixed-sdk.log) · [旧 EH-off 日志](../rtti-eh/eh-off-build.stdout.log)

[汇总](summary.json) 记录两套插件、核心与候选清单 SHA，链接至 [命令](commands.md)、
[探针](probe.py)、[清理记录](cleanup.json) 及 Windows 三项文档门禁。WSL 临时源码、插件、核心、
EXE 与缓存均随隔离目录清理。所有证据文件小于 1 MiB，产品与历史证据保持原样。
