# 22D/B6-4/B3-4 状态对账

2026-11-29 · 工作树入口 `be51d819`

范围限于状态字段、阶段入口身份及文档状态句。历史归档、CI 日志和机器回执均作为只读证据核对。

## 核对表

| 字段 | 文件/行 | 当前值 | 期望值 | 结论 |
| --- | --- | --- | --- | --- |
| `22d_open` | [22D 状态回执](../entry-20261126/status.json)第 4 行 · [收口说明](../entry-20261126/README.md)第 3 行 · [FIX.2 规划](../../../22d-fix2-release-order-stability-plan.md)第 10 行 | `false`，FIX.2 于 2026-11-27 收口 | `false`，来源为 22D-FIX.2 收口 | 一致 |
| B6-4 交接快照中的 `22d_open` | [后续状态](../../20o-b2-b/entry-20261119-b6-4-followup/status.json)第 6 行 · [B6-4 规划](../../../20o-b2-b6-4-ci-gates-plan.md)第 160 行 | `true` | `true`，对应 2026-11-19 交接时点 | 一致 |
| `b6_4_passed` | [B6-4 原批汇总](../../20o-b2-b/entry-20261119-b6-4/summary.json)第 16 行 · [后续状态](../../20o-b2-b/entry-20261119-b6-4-followup/status.json)第 2 行 · [22D 状态回执](../entry-20261126/status.json)第 175 行 | `false` | `false`。B6-4 通过要求原批通过、后续复验通过且 22D 关闭 | 一致 |
| `original_passed` | [B6-4 后续状态](../../20o-b2-b/entry-20261119-b6-4-followup/status.json)第 3 行 · [B6-4 原批 README](../../20o-b2-b/entry-20261119-b6-4/README.md)第 29 行 | `false` | `false`，原批正式结果未通过 | 一致 |
| `followup_passed` | [B6-4 后续状态](../../20o-b2-b/entry-20261119-b6-4-followup/status.json)第 4 行 · [22D 状态回执](../entry-20261126/status.json)第 176 行 | `false` | `false`，三平台完整验证缺少 Windows COFF `Complete` | 一致 |
| 22D 收口时的 B3-4 入口字段 | [22D 状态回执](../entry-20261126/status.json)第 172～174 行 | `b3_4_entry_ready=true`、`b3_4_entry_product=3506455e`、`b3_4_started=false` | 22D 收口时入口已就绪，B3-4 尚未启动 | 与该快照时点一致 |
| B3-4 当前阶段字段 | [B3-4 实施规划](../../../20o-b3-4-env-implementation-plan.md)（第 3 行） | `b3_4_started=true`、`b3_4_passed=true`、`b3_4_entry_ready=true`、`b3_5_entry_ready=true` | 四字段均为 `true` | 一致 |
| B3-4 固定入口产品 | [B3-4 基线](../../20o-b3/entry-20261127-b3-4/baseline.json)第 4 行 · [B3-4 入口说明](../../20o-b3/entry-20261127-b3-4/README.md)第 3 行 · [B3-4 规划](../../../20o-b3-4-env-implementation-plan.md)第 3 行 | `3506455ee5839214082df15af4c760f8d0361e66`（`3506455e`） | B3-4A 冻结入口为 `3506455e` | 一致 |
| B3-5 当前字段 | [B3-5 实施规划](../../../20o-b3-5-log-implementation-plan.md)第 3 行 | `b3_5_planned=true`、`b3_5_started=true`、`b3_5_entry_ready=true`、`b3_5_passed=false` | 规划、启动和入口就绪为 `true`，阶段验收为 `false` | 一致 |
| B3-5 规划入口产品 | [B3-5 基线](../../20o-b3/entry-20261128-b3-5/baseline.json)第 6 行 · [B3-5 规划](../../../20o-b3-5-log-implementation-plan.md)第 9 行 | `d6e5102767f4192416f507432e902884670d0bae`（`d6e51027`） | B3-5A 冻结入口为 `d6e51027` | 与 B3-4 的入口分属两个阶段 |

B3-4 的修复与复验分别绑定 `00766ca3`、`1e42f501` 和 CI `18e7f4fa`。两批冻结入口提交及其 Git 树与基线一致。[B3-4 规划](../../../20o-b3-4-env-implementation-plan.md) · [入口 Git 对象](logs/entry-objects.log)

## 过时句核对

| 位置 | 核对与处理 |
| --- | --- |
| [B6 资源性能规划](../../../20o-b2-b6-resource-performance-plan.md)第 4、23 行 | 原文在状态头及“当前状态”表直接列出 `22d_open=true`。已标为 B6-4 交接快照，并补上 FIX.2 收口后的 `false`。 |
| [22D-FIX.2 规划](../../../22d-fix2-release-order-stability-plan.md)第 12、374～378 行 | 把 B3-4“未启动”和“当前尚未启动”限定在 FIX.2 收口时点，补记 B3-4 于 2026-11-28 收口及 B3-5 独立入口。回执链接位于规划末尾。 |
| [B3-4 实施规划](../../../20o-b3-4-env-implementation-plan.md)第 3、7、34 行 | 标明 B3-4 开工入口和收口时版本。把 B3-5“维持未启动”限定为开工前状态，并链接 B3-5 当前入口。将生成器 26 的入口口径绑定到 B3-4 开工产品。 |
| [B6-4 规划](../../../20o-b2-b6-4-ci-gates-plan.md)第 3、160 行 · [B6-4 后续说明](../../20o-b2-b/entry-20261119-b6-4-followup/README.md)第 3 行 | 交接先于 FIX.2 验收。保留 `22d_open=true` 的历史快照和三个 B6-4 通过字段。 |
| [并发总规划](../../../22-concurrency-execution-and-shared-handles.md)第 3、12 行 · [22D 主规划](../../../22d-llvm-concurrency-differential.md)第 482、497、509 行 | 重开及交接段落记录当时情况，当前状态已明确关闭。 |
| [B6 资源性能规划](../../../20o-b2-b6-resource-performance-plan.md)第 6、187、191、194 行 | 保留 B6 范围内独立登记债务和移交追踪的叙述。实际结论以对应批次回执和状态头为准。 |
| [B7 规划](../../../20o-b2-b7-closeout-plan.md)第 85 行 · [B2-C 规划](../../../20o-b2-c-final-closeout-plan.md)第 67 行 | 两处已按交接时点保留 `true`，并引用 FIX.2 后续关闭。 |

扫描范围内，B6-4 当前结论均为受限交接，两批入口产品各自对应冻结基线。验收条件或反例提到通过的情况，适用范围见 B6-4 后续回执。[B6-4 只读复核](../../20o-b2-b/entry-20261119-b6-4-followup/README.md#只读复核)

## 命令与原始输出

下列命令均在工作树根目录执行。22D 和 B6-4 的历史测试结果取自封存回执。

| 命令 | 结果摘要 | 原始输出 |
| --- | --- | --- |
| `bun tools/repo-check/src/cli.ts docs` | 通过，最终退出码 0。首轮将行号作为锚点导致链接报错，已改用正文行号 | [首轮日志](logs/repo-check-docs.log) · [最终日志](logs/repo-check-docs-final.log) |
| `bun tools/repo-check/src/cli.ts layout` | 通过，最终退出码 0 | [最终日志](logs/repo-check-layout-final.log) |
| `bun run check:coverage` | 复跑通过，退出码 0。总体 12,511/13,881（90.13%），公共 API 6,266/6,266（100%）。默认依赖解析的执行退出码为 1，记录了 98 条 TypeScript 解析错误 | [默认解析日志](logs/check-coverage.log) · [复跑日志](logs/check-coverage-final.log) |
| `cmd /c git diff --check` | 通过，最终退出码 0 | [最终日志](logs/git-diff-check-final.log) |
| `cmd /c git status --short --untracked-files=all` | 仅三个规划文档和本回执目录。覆盖率清单列出的源文件路径无差异 | [工作树状态](logs/git-status.log) |

默认执行加载了 TypeScript 7.0.2，缺少扫描所需的 `ScriptKind.TS`。复跑仅在检查进程中设置 `NODE_PATH=D:/project/Xiao/Xiao/tools/doc-coverage/node_modules`，使用主检出中已安装的锁定版本 5.9.3。[依赖解析对照](logs/coverage-typescript.log)

使用 `rg -n` 按表中字段、入口提交及历史状态措辞搜索规划和回执。日志记录命令、文件与命中行。[字段扫描日志](logs/reconciliation-fields.log)
