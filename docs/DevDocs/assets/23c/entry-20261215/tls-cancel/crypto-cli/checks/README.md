# 本批检查结果

- `bun x tsc --noEmit -p tsconfig.json` 通过：`typecheck-final.log`。
- Windows/WSL parser/index 专项均为30 pass，0 fail，316 assertions：`ts-focused.log`、`linux-ts-focused.log`。
- Windows CLI 全集：264 pass / 5 skip / 1 fail，Git 冷启动 2 s 期限退出143：`ts-tests.log`。
- WSL CLI 全集：255 pass / 6 skip / 9 fail：`linux-ts-tests.log`。
  失败涉及 main 的多行输入及 repl/multiline 的缓冲/确认态/5 s 超时；这些文件本批未改。
  不将全集记作通过，未调整测试期限/断言；失败原因尚未完全诊断。
- Rust（WSL，串行 `-j 2`）：intrinsics 能力位1、native metadata5、VM全库39项通过。
  `rust-vm-capabilities.log` 的过滤命令为0项，不算通过覆盖；随后 `rust-vm-all.log` 实跑39项。
- `py_compile` 检查本批 probe/verification 脚本通过。
- docs/usedocs/layout 最终复查均通过：`docs-rechecked.log`、`usedocs-rechecked.log`、`layout-rechecked.log`。

原始 `summary.json` 保留初次调用错误：Python 直接调用 bunx.exe 时没有正确路由 tsc；
修正为 `bun x tsc` 后通过。初次 usedocs 的两个锚点已修正；docs-final 的 checks 目录
链接缺 README 已修正，不覆盖初次失败日志。最终修正均限于本批文档/执行命令。

当前核心/夹具真实 CLI 对照全部通过，不等于完整 CLI 测试集通过，也不等于 macOS、
TLS所有生命周期或发布签收通过。
