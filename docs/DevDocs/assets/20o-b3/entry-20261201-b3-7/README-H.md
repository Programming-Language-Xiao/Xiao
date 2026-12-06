# 20O-B3-7H-CLOSE 最终收口与 registry 判定

两项 CI 补证均通过。六项 registry 的实际差分为 `[]`，状态均为 `planned`。用现有正式教程试升六条状态时，UseDocs 检查报出六条 `A0-DOCS-002`，退出 1。最终为受限交接，`b3_internal_closeout_ready=false`，B4 尚未开工。[最终矩阵](closeout.json) · [登记评审](registry-review.json) · [B4 JSON](b4-handoff.json) · [B4 TOML](b4-handoff.toml)

## 两项 CI 原件

维护回归 `46597752831` 第 1 次尝试的六个作业均成功，受测提交为 `1bc177fb86beacb3d440ba4b28079c229764c64a`。审计绑定该提交的 tree、工作流、锁文件和标准库树。六模块教程、先前性能样本及首败按各自实际生产身份引用。[运行](logs/h/run.json) · [作业](logs/h/jobs.json) · [产物元数据](logs/h/artifacts.json)

| 平台与目标 | 作业 | 产物 ID | 原件核对 |
| --- | ---: | ---: | --- |
| macOS `aarch64-apple-darwin` | 142471021494 | 15463579272 | 核对 Rust 1.96.0、CI 内嵌身份、七组实际命令、退出码、逐例与汇总、B3-1 生成器 23 原件摘要 |
| Windows `x86_64-pc-windows-msvc` | 142471021573 | 15464467122 | 载体精确入口 1/0/0。逐件复算 28 条唯一链接命令及 PE、LLVM、同次 map、Runtime 路径和回执摘要。28 件产品均为 COFF `Complete`，声明组件等于观察组件，未分类符号为空 |

macOS 专测按通过／失败／忽略计数为 Runtime 321/0/1、time 4/0/0、args/cli 7/0/1、fs 2/0/0、env 7/0/8、log 6/0/0。args/cli 使用独立任务根、发布版 Runtime 与 LLVM 的原生精确入口另获 1/0/0。env 的 8 条需发布版 Runtime 与固定 LLVM，Runtime 的 1 条日志超时需等待真实十秒。这 9 条专项在原 macOS 作业 `46510958596/2/142198034737` 均有逐例 `ok`。[资源原始流与 Windows 链接追踪](logs/h/supplement-originals.zip) · [旧 macOS 专项日志](logs/c/ci/jobs/142198034737.log)

`fs_rename_refuses_cross_volume_copy` 使用 Linux 的 `/dev/shm` 作为第二文件系统，`fs_windows_long_paths_allow_atomic_no_replace` 依赖 Windows 长路径与目录项提交接口。两项分别由 Linux 和 Windows 的逐例原件签核，在 macOS 登记为平台专用排除。Windows 28 件载体由六模块双导入各两档的 24 件和混合样本两份 Runtime 各两档的 4 件组成。含并发混合样本的同源原生格继续保留 LLVM `Unsupported` 与跳过记录。[逐例及逐件索引](platforms.json) · [Windows、Linux 资源原件索引](resources.json) · [并发受限依据](../entry-20261130-b3-6/README-E.md)

## 最终矩阵

教程和载体列出每模块、每平台的 VM／原生 O0／原生 O3 命中数。每档分别核对两条导入路径，两个 time 扩展产物和混合载体另计。性能以每平台组合数／五批采样总数计。Windows COFF 按教程／载体／log 专项件数计。[收口矩阵](closeout.json) · [性能原样本及补证总数](performance.json)

| 模块 | 资源通过 Windows / Linux / macOS | 每平台教程 | 每平台载体 | 每平台性能 | Windows COFF |
| --- | ---: | ---: | ---: | ---: | ---: |
| `time` | 6 / 6 / 6 | 2 / 2 / 2 | 2 / 2 / 2 | 63 / 315 | 6 / 4 / 0 |
| `args` | 9 / 9 / 9 | 2 / 2 / 2 | 2 / 2 / 2 | 21 / 105 | 4 / 4 / 0 |
| `cli` | 4 / 4 / 4 | 2 / 2 / 2 | 2 / 2 / 2 | 39 / 195 | 4 / 4 / 0 |
| `fs` | 8 / 8 / 7 | 2 / 2 / 2 | 2 / 2 / 2 | 30 / 150 | 4 / 4 / 0 |
| `env` | 15 / 15 / 15 | 2 / 2 / 2 | 2 / 2 / 2 | 42 / 210 | 4 / 4 / 0 |
| `log` | 13 / 13 / 13 | 2 / 2 / 2 | 2 / 2 / 2 | 9 / 45 | 4 / 4 / 12 |

三平台合计 612 组、3,060 批性能通过，缺 0 批。Windows 的 26 件教程、28 件载体和 12 件 log 专项均有 COFF `Complete`。B1 复核为 20/20 产品入口、18/18 资源、四路双精确入口及 28/28 守卫。能力预检时机、间接动态绑定和同源并发原生对照沿用 B3-6 的受限范围。[证据总索引](evidence.json) · [原 B3-6 回执](../entry-20261130-b3-6/README-E.md)

## Registry 差分与回滚

在内存试算中，仅将六条 `status` 从 `planned` 改为 `verified`，调用现有 UseDocs 检查器。六条均缺对应的 `verified` 正式教程。最终登记和交接采用实际 `planned` 快照。交接 JSON 与 TOML 从同一矩阵生成，逐字段解析比对。[试升诊断](logs/h/registry-candidate.json) · [登记评审与六项专项回滚条件](registry-review.json)

复判需在同一候选核验六条 registry 和对应正式教程，且既有门禁通过。任一冻结必测失败、原件缺失、身份或摘要错绑、教程状态不一致、门禁失败或触发模块专项撤回条件时，将拟升级状态撤回至评审中的 `planned` 快照，保留首败和实际重试记录。[收口规划](../../../20o-b3-7-closeout-plan.md)

## 审计与门禁

从仓库根目录运行以下命令。审计由固定 Git 对象重算历史样本，再读取两项补证的原始流、逐件 COFF 回执和链接追踪。Windows 完整 tar.gz 的大小和 SHA-256 见平台索引。三平台性能包、G 批比较包和 H 批 Windows tar.gz 分别使用 `--performance-root`、`--carrier-root`、`--supplement-root` 指定。H 批目录下的相对路径为 `cw/b3-6-carrier-native-Windows-46597752831-1/b3-6-native-46597752831-1.tar.gz`。[审计脚本](audit-d.py)

```powershell
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --build
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --self-test
python -B -X utf8 docs/DevDocs/assets/20o-b3/entry-20261201-b3-7/audit-d.py --verify
```

## 失败与重试

保留 A/C/F/G 的原始运行与回执。G 批 Windows 本机载体首败为链接器选错，退出 101，打包首败退出 127，两步第 2 次均退出 0。旧 CI `46557998115` 第 1 次尝试有 28 件 `Complete`、0 条独立链接命令，该 run 的第 2 次尝试已取消。H 批使用新候选的实际作业身份并入。[G 批回执](README-G.md) · [历史失败索引](evidence.json)
