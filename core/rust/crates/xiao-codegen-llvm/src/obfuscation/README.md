# 原生混淆工具边界

23B-1 工程期职责：固定 23A 工具清单、隔离加载、生效记录校验和边界测试。入口为同级
`obfuscation.rs`；默认关闭，不影响 Runtime ABI 或归档格式。

依赖：`tools.rs` 消费编译进核心的三平台 JSON 清单，校验 SHA256 后才运行外部 opt。
清单是实验探针身份，不是签名产品包，也不证明完整供应链闭包。

测试：`cargo test -p xiao-codegen-llvm --lib obfuscation`。上游报告没有实际变换计数时
必须返回 OBF-008，不能用 Changed、指令增长或摘要差异替代覆盖证明。

`process.rs` 承载 2026-12-14 批准的临时候选限制（50×/64 MiB/300 s/1 GiB），
Windows Job 与 Linux 进程组负责超限终止/收割；macOS 未验证而拒绝。预算不是发布阈值。

边界：不提供任意插件路径、任意 pass pipeline 或动态降级；统计补丁独立审阅及发布签收仍待完成。
