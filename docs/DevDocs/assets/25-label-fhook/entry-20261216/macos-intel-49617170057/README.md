# 25 macOS 部分证据（macos-15-intel）：run 49617170057

- HEAD：`84f94469`；runner：`macos-15-intel`（x86_64）
- 结论：job failure，但失败原因仅为原生子项 `not_run`，其余子项全部通过（`summary.json`）。
- 通过项：`old-capture`（91fb71a4 旧提交捕获 macOS 非标基线与原生基线捕获入口）、`frontend-vm-bytecode`、`driver-vm-archive`、`baseline`、`baseline-repeat`（当前 HEAD 与旧提交无标 IR/TAC/bytecode/.xiaoc/.xar/cache-index 逐字节一致）。
- `native`：`not_run`（`missing LLVM tools: ['clang','llvm-as','llc','opt']`）。原因：Homebrew 已停止为 macOS Intel x86_64 构建 bottles，`brew install llvm` 转为源码构建并在 20 分钟步骤超时；未伪造原生结果。
- 该 run 证明 macOS x86_64 上标前端/VM/归档与默认关闭基线；原生/并发/内联/溢出待 `macos-15` arm64 run（LLVM bottle 可用）。
