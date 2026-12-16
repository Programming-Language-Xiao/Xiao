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

## 23C-C2 v4 复查（2026-12-16）

- `bun x tsc --noEmit -p tsconfig.json` 通过：`typecheck-v4.log`。
- Windows/WSL parser/index 专项均 30 pass / 0 fail / 316 assertions：`ts-focused-v4.log`、`linux-ts-focused-v4.log`。
- `cargo fmt --manifest-path core/rust/Cargo.toml --all --check` 通过：`rust-fmt-v4.log`（空输出）。
- Python `py_compile`（probe/probe-capabilities/probe-example/cleanup-v4/verify-v4/check-v4）在 Windows/WSL 均通过：`python-syntax-v4.log`、`linux-python-syntax-v4.log`。
- 文档门禁 docs/usedocs/layout 均通过：`docs-v4.log`、`usedocs-v4.log`、`layout-v4.log`。
- `verify-v4.py` 独立复核通过：`v4-verification.json`，核对两平台 3 构建/9 运行、缓存 miss→hit、EXE SHA、FLA 身份/23 次变换、成功正文精确 `b"secure"`（程序与对端 hex `736563757265`）、信任失败/取消退出与能力 12 次调用、示例 4 个构建/运行。
- 汇总记录见 `v4-checks.json`、`linux-v4-checks.json`。原 v3 全集失败记录（Windows 1 / WSL 9）保持原样；本批未改产品代码，也未重跑 CLI 全集。
