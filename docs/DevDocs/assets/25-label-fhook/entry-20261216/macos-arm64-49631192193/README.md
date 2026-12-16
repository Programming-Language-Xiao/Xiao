# 25 macOS arm64 专项验证：run 49631192193

- HEAD：`0a174359`（Mach-O weak 保留 + 平台证据目录修复；含此前 25 全实现）
- Workflow：`Xiao 25 label fhook macOS`（分支 push 触发），runner：`macos-15`（arm64）
- 结论：**success**；`summary.json` 所有子项 `passed`，`import-receipt.json` 记录 20 个文件 SHA256。

## 覆盖子项

- 旧提交 `91fb71a4` 捕获 macOS 非标基线，当前 HEAD `baseline` 与 `baseline-repeat` 逐字节一致（IR/TAC/bytecode/.xiaoc/.xar/cache-index）。
- `frontend-vm-bytecode`：syntax/types/i18n/bytecode/vm 测试通过。
- `driver-vm-archive`：`label_fhook_vm` + `type_directives` 通过。
- 原生（Homebrew LLVM bottle，clang/llvm-as/llc/opt 版本已记录）：`native_hooks_execution`、`native_module_hooks`（O0–O3，含 Mach-O `-Wl,-u,_xiao_runtime_value_release_weak` 保留）、`native_inline_and_overflow`、`native_call_transparency`、`native_default_off_baseline`（旧 `91fb71a4` 捕获的原生基线逐字节/归一化比较）全部 passed。
- 原始日志与 `summary.json` 保存在本目录；大二进制/IR 未在此提交（运行机临时目录清理）。

## 边界

本目录证明该 HEAD 在 macOS arm64 的 25 专项测试通过；macOS x86_64 部分（前端/VM/归档/基线）见 `macos-intel-49617170057`（其原生因 Homebrew 无 Intel bottle 标 not_run）。完整收口仍以最终独立复审与合入决定为准；文档示例页当前保持 `draft`。
