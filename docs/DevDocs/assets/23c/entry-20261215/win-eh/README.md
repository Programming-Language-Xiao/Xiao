# 23C-WIN-EH Windows 异常模型候选

本批基于 `7d77764c`，使用 MSYS2 UCRT64 LLVM/Clang 23.1.7，目标 `x86_64-w64-windows-gnu`。`llvm-config` 报告 RTTI 为 `YES`，通用 C++ flags 含 `-fno-exceptions`。固定插件的 CMake 声明 `LLVM_REQUIRES_EH ON`，`ObfuscationConfig.cpp` 使用 `throw` 和 `catch`。[SDK 原始输出](windows/llvm-config.stdout.log) · [历史 Windows EH-off 构建](../rtti-eh/README.md)

从已有观测源复制并逐文件核验固定 xollvm `fd20aaf2f8a14097b16552c0f8d7422cbe6105f1` 的 282 个文件。源清单 SHA-256 为 `7df20a09919dd8ad86fdc7f5bbcf6deebbfb54d9630d2a7620241aaa79e28c3e`。四种 CMake wrapper 保持相同源和编译器，在 `Obfuscator` target 上追加 `-stdlib=libstdc++ -frtti -fexceptions` 以及表中的选项。每种先编译真实异常源文件并核查其未定义符号，再构建完整插件。最终编译数据库确认 51 个 C++ 编译命令均使用对应异常模型。测试前后核对固定清单、源、SDK 和实际链接物料摘要。[构建回执及 SHA-256](windows/build.json) · [固定源身份](../../../23b/entry-20261213/source-identity.json)

## 插件构建

| 候选额外选项 | Configure / 异常源文件 / 完整构建 | 完整 DLL 或链接诊断 |
| --- | --- | --- |
| `seh-shared`，`-fseh-exceptions` | 22.625 / 8.375 / 126.797 s，exit 0 | 2,863,130 字节，SHA-256 `b25ae852bc0b2dbb436d50dc6f0fb5cef8fe04cf837e0a60597ec9eb7c51d8df`。直接导入 `libgcc_s_seh-1.dll` 和 `__gxx_personality_seh0`。[PE 表](windows/seh-shared-plugin-pe.stdout.log) |
| `sjlj-shared`，`-fsjlj-exceptions` | 16.562 / 8.468 / 130.406 s，最终链接 exit 1 | `__gxx_personality_sj0`、`_Unwind_SjLj_Register`、`_Unwind_SjLj_Resume`、`_Unwind_SjLj_Unregister` 未解析。未产出 DLL，装载 `not_run`。[构建日志](windows/sjlj-shared-build.stdout.log) |
| `dwarf-shared`，`-fdwarf-exceptions` | 16.672 / 8.079 / 128.703 s，最终链接 exit 1 | `__gxx_personality_v0` 未解析。未产出 DLL，装载 `not_run`。[构建日志](windows/dwarf-shared-build.stdout.log) |
| `seh-static`，`-fseh-exceptions`，链接 `-static-libgcc` | 16.219 / 7.968 / 127.421 s，exit 0 | 2,867,540 字节，SHA-256 `f1041f0108d8e5f28a130f9e7012b9c5065f4d40c1ff221b12ad35455d29ed85`。候选自身的 PE 导入表没有 `libgcc_s_seh-1.dll`，其依赖的 `libstdc++-6.dll` 仍直接导入该运行库。[候选 PE 表](windows/seh-static-plugin-pe.stdout.log) · [libstdc++ 导入](windows/fixed-stdcxx-imports.stdout.log) |

固定 SEH 运行库及 libstdc++ 的导出表提供 `_Unwind_Resume` 与 `__gxx_personality_seh0`，缺少上述 SJLJ 和 DWARF 符号。两种 flag 在该 Clang 上可生成对象，阻塞点在 Windows DLL 链接。要继续探测这两个模型，需要受审的真实 Windows x64 EH 运行库与相应导入库，能产出完整 DLL 后再检验固定宿主的装载行为。[libgcc 导出](windows/fixed-gcc-exports.stdout.log) · [libstdc++ 导出](windows/fixed-stdcxx-exports.stdout.log) · [WSL 实际 SJLJ 装载证据](../eh-probe/README.md)

## 实际 CLI

固定基线复用 R8 Windows 核心和 B8 fixture Runtime，按历史回执核对两者 SHA-256。`87bbf683` 到 `7d77764c` 的 Rust 核心、Cargo 配置、标准库和 TS CLI 路径没有差异。完整 DLL 使用只改插件路径和摘要的隔离清单，编译对应的候选核心。每个候选的 plain 与 `-O0 -fla --obf-seed 1` 均走真实 Bun CLI。独立 `opt` 装载使用固定 SDK 及与产品隔离相同的 DLL 搜索路径。[历史基线](../r8-revalidate-v2/windows-cli-retry/summary.json) · [CLI 原始记录](windows-cli/summary.json)

| 核心 | 独立 `opt` 退出码 | Plain / O0 FLA / 重复 | 候选核心构建耗时 |
| --- | --- | --- | --- |
| 固定基线 | — | `success` / `success`，miss / — | 复用 |
| `seh-shared` | 0 | `success` / `success`，miss / `success`，hit | 762.296 s，独立 target 首次构建 |
| `seh-static` | 0 | `success` / `success`，miss / `success`，hit | 121.062 s，复用隔离 target 中的依赖 |

各成功产物退出 0，stdout 精确为 `0\n0\n1\n1\n`，stderr 为空。两个候选的 FLA 均实际变换 2 次，首次和重复各自具有相同嵌入身份、EXE SHA-256 与缓存文件 SHA-256。身份绑定对应候选核心、插件、Runtime 归档、样本及 128× 策略。SJLJ 和 DWARF 无法进入装载，保旧 EXE、无新 IR/缓存的拒绝保护本批为 `not_run`。成功回合结束后工作目录无 IR、BC 或 staging 残留。[结构化汇总](summary.json) · [CLI 回执复核](checks/cli-receipt.log)

**Windows EH 装载负例仍为 `not_run`，R4 仍为 partial。** 两个 SEH 结果覆盖普通 FLA 构建与运行，跨 DLL 抛出和栈展开仍未实测。要补上 Windows 装载负例，需有可完成链接、在固定宿主中实际遇到 EH 符号或 ABI 不匹配的候选物料。

## 复现与证据

- [复现命令](commands.md) 包括本机路径、编译和 CLI 的外层限时、串行 `-j 2` 以及文档门禁。
- [构建探针](probe-build.py) 和 [CLI 探针](probe-cli.py) 将日志、计时、插件与核心摘要、缓存、运行字节及内嵌身份写入本目录。
- [构建回执复核](checks/build-receipt.log) 逐条核对原始输出摘要与缺失符号。首次回执检查漏识别了 Ninja 的 `FAILED: [code=1]` 前缀，复核匹配了实际格式，构建日志沿用原件。[首次检查](checks/build-receipt-initial.log)
- [Python 语法](checks/py-compile.log)、[docs](checks/check-docs.log)、[usedocs](checks/check-usedocs.log) 和 [layout](checks/check-layout.log) 均退出 0。隔离工作路径已移入回收站，探针进程检查无残留。[清理记录](checks/cleanup.json)
- 本目录的 `.gitattributes` 对两处原始回执目录禁用换行转换，便于从 Git 检出后复核文件 SHA-256。
