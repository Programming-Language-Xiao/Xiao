# 20O-B3-7F-CLOSE 三平台性能并入与收口

本回执记录 2026-12-01 的三平台性能补证和 B3 状态复算。维护回归 `46557998115/1` 六个作业成功，受测提交 `8325bf2b5bef74cdfcd34f5f7797225c77c93e73`。

## 性能矩阵

| 平台与目标 | 作业 | Artifact ID | 组合 | 批次 |
| --- | ---: | ---: | ---: | ---: |
| Windows `x86_64-pc-windows-msvc` | 142337831826 | 15447261552 | 153 | 765 |
| Linux `x86_64-unknown-linux-gnu` | 142337831976 | 15445996654 | 153 | 765 |
| macOS `aarch64-apple-darwin` | 142337831618 | 15447381968 | 153 | 765 |

下表为本次维护回归的四模块结果。每格依次列 VM、原生 O0、原生 O3 的最大组合中位数，单位 ms。组合内有五个独立进程，真实 sleep 单独核对期限与唤醒延迟。

| 模块 | 每平台组合／批次 | Windows | Linux | macOS |
| --- | ---: | --- | --- | --- |
| `time` | 63／315 | 389.722 / 39.200 / 37.586 | 164.645 / 14.546 / 13.622 | 241.580 / 24.958 / 22.995 |
| `args` | 21／105 | 0.859 / 0.280 / 0.317 | 0.350 / 0.088 / 0.086 | 0.432 / 0.134 / 0.131 |
| `cli` | 39／195 | 244.368 / 89.029 / 84.638 | 111.686 / 33.033 / 32.143 | 132.369 / 40.943 / 41.085 |
| `fs` | 30／150 | 3.768 / 3.636 / 3.840 | 29.752 / 30.335 / 30.497 | 4.156 / 3.140 / 3.742 |

三平台均为 `passed=true`，使用 Rust 1.96.0、普通 release Runtime 与相同冻结负载。审计核对源码树、运行和作业身份、测量协议、五批原始流、驻留增量及翻倍比。Windows 与 Linux 同本机样本的组合口径一致，各环境实测中位数分别保留。各包的 GitHub 摘要与内层 tar.gz 摘要分别登记。[性能索引](performance.json) · [作业元数据](logs/f/jobs.json) · [产物元数据](logs/f/artifacts.json)

macOS 的四模块补入 153 组、765 批。正式六模块三平台矩阵合计 **612 组、3,060 批通过，缺 0 批**。C 批 Windows、Linux 的全部样本和三个平台的 `env`、`log` 样本保持原身份，后两模块每平台分别为 42 组／210 批和 9 组／45 批。[C 批原回执](README-C.md) · [六模块矩阵](closeout.json)

## 收口与 registry

四项 macOS 性能限制已由对应作业的实测证据关闭。按收口规划 §三、§五、§八复核时，macOS 资源专测仍缺逐例通过行，Windows CI 载体仍缺逐件链接命令。Windows 载体的产品验证均为 COFF `Complete`，映像和同次 map 已核对，本机复跑另有实际链接命令。三个 B3-6 受限事项按原裁定保留。[收口规划](../../../20o-b3-7-closeout-plan.md) · [证据索引](evidence.json) · [收口矩阵](closeout.json)

| 模块 | macOS 资源命中／两端共用资源用例 | Windows CI 载体链接命令 | registry 判定 |
| --- | ---: | --- | --- |
| `time` | 4／6 | 缺逐件记录 | `planned` |
| `args` | 5／9 | 缺逐件记录 | `planned` |
| `cli` | 0／4 | 缺逐件记录 | `planned` |
| `fs` | 6／7 | 缺逐件记录 | `planned` |
| `env` | 11／15 | 缺逐件记录 | `planned` |
| `log` | 10／13 | 缺逐件记录 | `planned` |

中枢授权以六模块必测齐备为条件。本批实际差分为 `[]`，`b3_internal_closeout_ready=false`。登记评审列出模块缺项与通用、模块专项回滚条件。UseDocs 门禁同时要求每项 `verified` 登记至少对应一个 `verified` 正式页面。[登记评审](registry-review.json) · [UseDocs 检查器](../../../../../tools/repo-check/src/docs.ts)

## 审计与验证

`audit-d.py --build` 和 `--verify` 从 C 批固定 Git 对象及三平台原件重算。复算从仓库根目录执行，`--performance-root` 指向保存三个下载包以及 `x-win`、`x-lin`、`x-mac` 解包目录的证据根。自反例核对关闭限制所需的证据、registry 授权和必测齐备条件，并保留每例前后的摘要。[C 批大包清单](archive-large-files.json) · [自反例记录](self-negative-result.json) · [审计日志](logs/f/audit.zip)

工作区测试通过 1,863 项，失败 0 项，忽略 70 项。Clippy、fmt、docs、layout、coverage、UseDocs 和 `git diff --check` 均退出 0。文档覆盖率为 12,717／14,129（90.01%），公共 API 为 6,289／6,289（100%）。[门禁记录](doc-gates.json)

## 失败与重试

- Windows 产物首次下载遇到 EOF。重试 `gh run download 46557998115 -p "b3-7f-perf-Windows-*"` 后取得第 1 次尝试的原件，765 批逐批复算通过。性能入口的 `link.exe /?` 探测退出 1100，采样器退出 0。[产物元数据](logs/f/artifacts.json)
- 审计构建第 6 次从仓库父目录启动，载体脚本路径解析失败，第 7 次改从仓库根目录启动后通过。第 8 次比对本机中位数列表时漏计独立的 sleep 组合，第 9 次分别核对常规计时行和含 sleep 的完整组合数后通过。自反例曾因证据摘要过期提前退出，重建收口数据后复跑。[审计日志](logs/f/audit.zip)
- 文档门禁首次报目录链接，改为产物元数据文件后通过。A/C 首败、历史 F10 与 Windows `args.argv` 的首败和复验保留原始记录。[门禁记录](doc-gates.json) · [历史证据](evidence.json)

## 核心产物

- C 批样本、macOS 新样本与三平台运行摘要见 [performance.json](performance.json)。
- 只读复算、身份与首败见 [evidence.json](evidence.json)。
- 收口判定与 B4 交接见 [closeout.json](closeout.json)、[b4-handoff.json](b4-handoff.json) 和 [b4-handoff.toml](b4-handoff.toml)。
- GitHub API 元数据见 [运行](logs/f/run.json)、[作业](logs/f/jobs.json) 和 [产物](logs/f/artifacts.json)。
