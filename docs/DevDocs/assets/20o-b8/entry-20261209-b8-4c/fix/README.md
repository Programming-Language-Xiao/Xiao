# B8-4C-FIX 修复回执

本批不 commit、不 push，不修改冻结契约、ABI、限额、错误或能力。正式页及 stdlib.http / rust.xiao-runtime-http 继续 planned：Windows CLI 未绿，升级锁对应的三平台教程证据尚不齐全。

## 已实测的修复

- 正式页仅替换两个 freeze 和三个 fixtures 链接目标；UseDocs 主题索引增加一个入链。正文其他字节完全一致，六个代码块逐字相等，摘要见 links.json；原稿保存为 http-before.txt。冻结资产未改。
- 两份 Cargo.lock 同步升级 serde / serde_core / serde_derive 1.0.229 → 1.0.230，serde_json 1.0.151 → 1.0.157。每锁仅四个包的版本和摘要变化，没有传递依赖变化。候选来自官方在线索引中最新非撤回稳定版，均声明 Rust 1.71，Windows 与 WSL 使用 Rust 1.96。
- candidates.json 与四份原始 index.jsonl 保存选择依据。两锁 cargo-audit 0.23.0 退出 0：公告 0、warnings 空、ignore 空；数据库提交 9af89d8dc6de67777f9d58b78106c8add835ea2b。原始 JSON 见 logs/audit-core.json、logs/audit-bench.json。
- 在线复核两锁合并 94 个发行包，检查非撤回、索引摘要与锁一致；发行包摘要、许可声明及原文保存于 supply/。扫描未关闭撤回断言，命令见 scan-supply.py。

## CLI 根因与限制（已实测）

历史 292 pass / 14 fail / 5 skip / 1 error 日志保留在上级 logs/cli.stderr.log。本次 cli/ts 全量为 245 pass / 13 fail / 5 skip（263 tests）；从根目录选择 cli/ts 结果相同，未重现历史额外的 toolchain 失败，不声称精确重现旧计数。

12 个 activation 失败与 Windows PowerShell 禁止脚本执行一致：最小 Write-Output 42 使用 -Command 成功，写入临时 ps1 后用 -File 被 ExecutionPolicy 拒绝，stderr 明确为 UnauthorizedAccess。没有改用户/机器策略。父进程还继承 PowerShell 7 的 PSModulePath，Windows PowerShell 5.1 查询策略时模块加载失败；移除该变量后查询成功，各 scope 为 Undefined。

git.test.ts 冷进程 143 是现有 2000ms deadline 调用 child.kill() 后的退出。最小 Bun.spawn([bun, -e, console.log(42)]) 在返回前耗时 10066ms，最终退出 0、stdout 正确、stderr 空，管道与退出仅另需约 32ms；无需加载 Git 模块即可复现。清理 MSYS PATH 无效，最小父进程 PATH 下仍约 10068ms；原测试最小环境复跑为 3 pass / 1 timeout（12000ms）。证据见 logs/bun-async-minimal.log、minimal-processes.log、minimal-parent-clean.log 及 cli-*.log，复现脚本见 probe-process.py、probe-minimal-env.py、repro-cli.py。具体系统层原因未确定，不能把 MSYS 猜测当作根因，也不能证明 CI 一定通过。

未增加 skip、未改断言或时限、未改 CLI 产品代码。需干净 Windows CI 复核完整 CLI；Linux/macOS CLI 也仍需实际运行。

## 门禁与未覆盖

最终退出码见 verification.json 和 logs/；gates.json 记录 Windows 命令与耗时。docs/UseDocs 首次失败是修链接过程中的目标目录遗漏和证据副本扩展名问题，已纠正；最终门禁独立重跑。cargo-audit 初次 PATH 查找失败（101），随后调用现场已安装工具成功；没有把未运行当通过。

check:lock 标准命令按 HEAD 比较两锁，因本批授权且未提交的锁升级返回非零。锁检查前后 SHA-256 完全一致，见 logs/lock-stability.json；保留标准失败，不修改脚本或暂存锁规避门禁。

历史三平台教程只对应原 CI 提交与旧锁；上级回执与 provenance 保留。当前升级后的 macOS 未实测，必须由后续授权推送后的 CI 执行 workspace、CLI 和 VM / 原生 O0/O3 教程并核对日志。WSL 未安装 Bun，不能声称 Linux TypeScript/CLI 全绿。现有测试自带 ignored/skip 不代表本批新增跳过，完整门禁不能由默认 cargo test 替代所有原生平台证据。

升级 verified 的剩余条件：CLI 三平台绿、当前锁/源码的三平台精确教程证据齐全、所有要求门禁通过并完成 D-21 判定。本批保持 planned。

## 最终实测结果

Windows workspace 退出 0（2365.86 秒）；WSL workspace、Clippy、fmt、benchmark 均退出 0。Windows fmt、Clippy、benchmark、layout、覆盖率、TypeScript、actionlint、最终 docs / UseDocs、diff check 均退出 0。Windows 与 WSL 默认 B8 VM / carrier 通过；专用 native tutorials 未在本批执行。check:lock 因授权锁差异退出 1，锁前后摘要不变。Windows CLI 245 pass / 13 fail / 5 skip，仍为红。未实测：Linux Bun / CLI、当前锁 macOS、当前锁三平台专用原生 O0/O3 教程。

WSL 执行命令：cargo test --locked --manifest-path core/rust/Cargo.toml --workspace --no-fail-fast；cargo clippy --locked --manifest-path core/rust/Cargo.toml --workspace --all-targets -- -D warnings；cargo fmt --all --manifest-path core/rust/Cargo.toml -- --check；cargo test --locked --manifest-path tests/benchmarks/Cargo.toml --no-fail-fast。原始输出与退出码在 logs/wsl-*。本批未进行新的 benchmark 性能阈值测量，benchmark 通过指锁定测试套件通过。
