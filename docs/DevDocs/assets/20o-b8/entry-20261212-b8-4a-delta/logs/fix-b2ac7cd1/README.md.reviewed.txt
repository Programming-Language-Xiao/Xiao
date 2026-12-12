# B8-4C 教程、registry 与工程门禁签收

B8-4C-CLOSE 于 2026-12-12 签收。`stdlib.http`、`rust.xiao-runtime-http` 与正式 HTTP UseDocs frontmatter 已由 planned 升为 verified；本次仅改状态与签收证据，教程正文、代码块、产品、测试、锁和冻结契约未改。未 commit、未 push。机器签收见 [signoff.json](signoff.json)，汇总见 [verification.json](verification.json)。

## 最终 CI 证据

已通过 GitHub CLI/API 独立核实 [维护回归 48958840197](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48958840197)，head `265561e21ba86a9b10b7796a22afbdef5483a523`，最终 attempt 2，completed / success，六作业全部 success。attempt 1 曾 cancelled；最终 Linux workspace default tests job `150614177194` 重跑成功，Run default workspace tests 步骤 success，完成于 2026-12-12T11:43:36Z。

| 平台 | attempt 2 Native differential job（最终状态） | B5D 教程/性能 | B8 教程/压力/性能步骤状态 |
|---|---|---|---|
| Windows | 150614178841 | success | success |
| Linux | 150614178904 | success | success |
| macOS | 150614178951 | success | success |

原始响应见 [ci-run.json](close/ci-run.json) 和 [ci-jobs.json](close/ci-jobs.json)，含 job URL、attempt、各步骤结论与时间；本次使用 CI 结果，未在本机重新执行三平台教程或性能测量，不将旧性能数字归于本次 run。

历史 run 48938081181 的三平台 18 条 VM 与 36 条原生 O0/O3 教程明细仍保留于 ci-tutorial-provenance.json、ci-tutorials.json、ci-vm-tutorials.json、ci-tutorials/。本次最终判定使用新 head 的成功 CI，不用历史旧锁结果替代当前结果。

## 依赖升级与链接修复

[FIX 回执](fix/README.md) 保存当时结果及原始限制，其 planned 判定已由本次 CLOSE 签收取代。两份锁此前已将 serde / serde_core / serde_derive 升为 1.0.230、serde_json 升为 1.0.157；本次不再修改锁。FIX 的 cargo-audit 0.23.0 对两锁均退出 0，公告 0、warnings/ignore 空，数据库提交 9af89d8dc6de67777f9d58b78106c8add835ea2b；94 个包的非撤回、摘要与许可证据见 fix/supply/。本次未重新扫描公告，不把历史扫描描述为今日复扫。

正式页五处相对链接及主题索引入链已在 FIX 修复，摘要见 [links.json](fix/links.json)。本次 frontmatter 以外字节不变。旧失败日志和 verification.json 中 historical 字段保留为历史证据，当前已无依赖/链接升级阻断。

## CLI 环境限制与未覆盖

Windows CLI 的已实测结果为 245 pass / 13 fail / 5 skip：12 个 activation 失败与 PowerShell ExecutionPolicy 拒绝 ps1 一致，git 测试受 Bun 子进程约 10 秒启动耗时影响，具体系统层原因未确定。证据和最小复现见 fix/README.md、fix/logs/；未改策略、断言、超时或增加 skip。WSL 缺 Bun；Linux/macOS 完整 CLI 未实测。维护回归成功不等于完整 CLI 三平台全绿；这些是本次限定 B8-4C 签收的显式保留项。

未覆盖：持续高并发 DoS、外部日志扫描、公网互操作、生产服务端 TLS，以及依赖公告的可达性与安全定级。仍待办：B5D 历史性能波动持续跟踪（本次三平台通过）、持续 DoS、服务端 TLS、23 批、最终 B8 收口。本签收不代表 B8 最终收口或产品发布授权。

## CLOSE 门禁

本次运行 bun run check:docs、bun run check:usedocs、bun run check:layout、git diff --check。命令、退出码、时间及原始 stdout/stderr 保存在 close/，结果写入 verification.json 与 signoff.json。历史门禁保留于 historical_gates，不作为本次执行结果。

check:docs 退出 1：既有 docs/DevDocs/assets/ci-ops/entry-20261212-two-tier/logs/rust-cache-README.md 存在 ./.github/workflows/ 失效链接及缺少标题（A0-DOCS-001）；非本批变更，未越界修复。UseDocs、layout、git diff --check 均退出 0。本次 B8-4C 已签收，但仓库文档门禁非全绿。

## B8-4D-FIX 工件身份更正

最终 run attempt 2 success 与可下载 B8 工件的来源分别登记。三份工件均来自同 head 的 attempt 1，不将其数值归于 attempt 2。Linux workspace 重跑作业为 attempt 2 / `150614177194`。上表仅表示最终 attempt 2 作业状态。

| 平台 | artifact ID / 名称 | 实际 attempt | 实际 job |
| --- | --- | ---: | ---: |
| Windows | 16613461214 / `b8-native-Windows-48958840197-1` | 1 | 150583076258 |
| Linux | 16612101948 / `b8-native-Linux-48958840197-1` | 1 | 150583076301 |
| macOS | 16613515166 / `b8-native-macOS-48958840197-1` | 1 | 150583076437 |

API 原始响应、工件内部身份交叉核对见 [4D-FIX 回执](../entry-20261212-b8-4d-fix/README.md)与[机器工件来源](../entry-20261212-b8-4d-fix/artifact-provenance.json)。历史性能口径见 [4B-2](../entry-20261209-b8-4b2/README.md)，新增分项证据另见 4D-FIX。delta 报告结论由原复审会话更新。
