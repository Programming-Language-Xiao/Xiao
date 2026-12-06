# B4D 教程与 B4E 收口回执

B4D 承接 `56a0c3ca`，把 JSON 与 TOML 的冻结示例纳入正式 UseDocs 和维护回归三平台矩阵。Windows、Linux 与 macOS 各执行两条 VM 和两条受控原生精确入口。每条原生入口验证两种导入和 O0/O3，并在 Windows 校验产品级 COFF `Complete`。 [JSON 教程](../../../../UseDocs/library/json.md) · [TOML 教程](../../../../UseDocs/library/toml.md) · [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

## 依据

Runtime ABI 为 1.21，生成器为 29，标准库接口为 1，`.xiaoc` 与 `.xar` 容器为 1.0，归档索引为 1.1。JSON 与 TOML 共用不可变 `json_value`，模块自身能力掩码为 0。 [B4-0](../entry-20261201-b4-0/README.md) · [B4A](../entry-20261201-b4a/README.md) · [B4B](../entry-20261202-b4b/README.md) · [B4C](../entry-20261202-b4c/README.md)

## 教程取证

| 目标 | 作业 | 精确入口 | 原生产物 | GitHub 工件 |
| --- | ---: | --- | --- | --- |
| Windows MSVC x64 | 143229692977 | 4 项，各 `1 passed / 0 failed / 0 ignored` | 8 件 COFF `Complete`，均绑定同次链接映射 | `b4d-Windows-46813619073-1` |
| Linux GNU x64 | 143229693002 | 4 项，各 `1 passed / 0 failed / 0 ignored` | 8 件 ELF `Complete` | `b4d-Linux-46813619073-1` |
| macOS ARM64 | 143229692991 | 4 项，各 `1 passed / 0 failed / 0 ignored` | 8 件 Mach-O `Complete` | `b4d-macOS-46813619073-1` |

`548e7327` 的维护回归 `46813619073` 第 1 次尝试六作业成功，工作区 `46813619097` 第 1 次尝试成功。B4E 下载三个 ZIP 并核对 GitHub 的字节数和 SHA-256。每台宿主的两种导入均退出 0、stderr 为空，stdout 与冻结黄金逐字节相等。JSON 声明和观测组件均为 `env/json/rc/value/weak`，TOML 增加 `toml`，24 件原生产物均无未分类符号。 [平台清单](platforms.json) · [CI 运行与产物元数据](b4d-ci.json) · [维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46813619073/attempts/1) · [工作区门禁](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46813619097/attempts/1)

Windows 与 WSL Linux 的 B4D 本机教程原件和 `56a0c3ca` 的 B4C 基线继续存档。基线 macOS 作业 `143190674485` 有 JSON/TOML Runtime、TOML 堆峰值预算及 B4C 载体证据。 [B4D 本机教程原件](tutorial-evidence.zip) · [B4C 基线 CI](baseline-ci.zip)

## B4E 性能矩阵

两种格式各用 64、128、256、512 KiB、1 MiB 的规范文本。每档测 `parse`、`stringify` 和共享值的 `array_set`，分别经生产 VM、原生 O0 和原生 O3，共 90 组合、450 个独立进程。每个计时窗口解析一次，序列化 16 次，或在同一棵原值树上连续更新同一个数组布尔值 256 次。语料构造、编译、写出的输入解析、更新的值准备和黄金检查均在计时窗口外。

每个进程预热一次，校准至计时窗口累计至少 100 ms。每组以五批的中位数计时，取最大驻留增量。限值为 VM 每档 10 s、原生每档 2 s、RSS 增量 64 MiB、相邻输入翻倍比 3。样本绑定同次普通 release 构建的 VM Runtime 与原生静态库。资源配额和超额负例沿用 B4A、B4B 的现有验收。 [性能矩阵](b4e-performance.json) · [JSON 资源](../entry-20261201-b4a/README.md) · [TOML 资源](../entry-20261202-b4b/README.md)

| 本机目标 | 通过组合 / 批次 | VM 最大中位数 | O0 最大中位数 | O3 最大中位数 | 最大 RSS 增量 | 最大翻倍比 |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Windows MSVC x64 | 90 / 450 | 97.88 ms | 107.07 ms | 94.01 ms | 40.05 MiB | 2.44 |
| Linux GNU x64（WSL） | 90 / 450 | 62.83 ms | 62.86 ms | 63.64 ms | 57.93 MiB | 2.36 |

Windows 第 2 次采样有四组写出翻倍比超 3，保留完整 450 批。两档诊断通过后，用相同语料且每窗口固定 16 次写出重新测全矩阵。Linux 改用 WSL 本地 Cargo 与证据目录，排除共享盘权限和链接耗时。各次日志与成功矩阵分别保留在 `target/b4e/`。 [尝试记录](evidence.json)

维护回归以 `b4e-perf-<平台>-<run_id>-<attempt>` 上传样本和离线复算记录。采样失败也按尝试号上传已写证据。仓库根执行以下命令，以 Windows 目标为例。 [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

```powershell
python -B -X utf8 tools/gates/b3-module-performance.py --suite b4 --target x86_64-pc-windows-msvc --output-dir target/b4e/windows-new-attempt/performance
python -B -X utf8 tools/gates/b3-module-performance.py --suite b4 --audit target/b4e/windows-new-attempt/performance
```

## Registry 与交接

两库 `usedocs` 均已收录正式教程，registry 与页面状态为 `planned`。教程 `missing_ci=[]`。收口仍缺三平台远端性能工件和独立 macOS 宿主探针。`b4_internal_closeout_ready=false`。证据齐备后同步升级两库与页面。升级后若平台或作业身份、性能批次或阈值、黄金、版本、原生产物或必测门禁失配，将受影响的登记和页面退回 `planned`，交接退回 `restricted`，保留原件及首败。 [收口判定与登记差分](closeout.json)

交接状态为 `restricted`，`b5_started=false`。两种格式逐字段一致，包含规范导入、26 项公开签名、7 项限额、22 个错误身份及 B4 版本。B5-0 单独冻结数值类型和显式转换，JSON 数字沿用精确 token。 [B5 交接 JSON](b5-handoff.json) · [B5 交接 TOML](b5-handoff.toml) · [B5 规划](../../../20o-b5-numeric-libraries-plan.md)

## 复核

B4E 的 Windows 全仓复跑为 1,894 项通过、0 项失败、73 项忽略。新性能协议入口和四条教程入口均精确通过 1 项。Clippy、fmt、维护回归语法、docs、UseDocs、layout、覆盖率及差异检查均退出 0。 [B4E 门禁日志](b4e-gates.zip)

B4D 的 Windows 全仓 1,894 项通过，WSL Linux 全仓 1,893 项通过。B1 两条精确入口各通过 1 项，计数守卫为 28/28，按 B4C 清单复核资源 18/18、契约 9/9。旧 F10 未执行。Clippy、fmt、双锁、benchmark 与驱动自检、docs、UseDocs、layout、文档覆盖率和差异检查均退出 0。公共 API 覆盖率为 6,362/6,362（100.00%），全仓为 13,060/14,483（90.17%）。 [收口判定](closeout.json) · [证据清单](evidence.json) · [B4D 门禁日志](gate-logs.zip)

WSL 先修正启动路径和 Cargo 发现，再把 Runtime 构建与教程执行放入同一次尝试。Windows 的 B1 守卫补齐 Bash 路径，B1 原生补齐目标三元组。Windows 全仓首跑的单线程设置触发 B3 子进程输出格式断言，恢复四线程后同范围通过。文档检查在交接单落盘后通过。校验脚本兼容 B1 探针的分行日志后，正例和七个反例均符合预期。每次失败和重试使用各自的路径。

从仓库根用 Python 3.11 及以上版本执行 `docs/DevDocs/assets/20o-b4/entry-20261202-b4d/validate.py`。`--ci-artifacts <目录>` 从三个原始 GitHub ZIP 重算三平台教程摘要。`--performance-root target/b4e` 从本机原件复算性能矩阵。`--self-test` 复现三平台精确计数少一、性能缺档、未授权升级和交接字段缺失四个拒绝，记录在 `b4e-self-negative-result.json`。 [复核脚本](validate.py) · [B4D 历史自反例](self-negative-result.json)
