# B4D 教程与验收回执

B4D 承接 `56a0c3ca`，把 JSON 与 TOML 的冻结示例纳入正式 UseDocs 和维护回归三平台矩阵。Windows、Linux 与 macOS 各执行两条 VM 和两条受控原生精确入口。每条原生入口验证两种导入和 O0/O3，并在 Windows 校验产品级 COFF `Complete`。 [JSON 教程](../../../../UseDocs/library/json.md) · [TOML 教程](../../../../UseDocs/library/toml.md) · [维护回归](../../../../../.github/workflows/maintenance-regression.yml)

## 依据

Runtime ABI 为 1.21，生成器为 29，标准库接口为 1，`.xiaoc` 与 `.xar` 容器为 1.0，归档索引为 1.1。JSON 与 TOML 共用不可变 `json_value`，模块自身能力掩码为 0。 [B4-0](../entry-20261201-b4-0/README.md) · [B4A](../entry-20261201-b4a/README.md) · [B4B](../entry-20261202-b4b/README.md) · [B4C](../entry-20261202-b4c/README.md)

## 教程取证

| 目标 | 本批 VM | 本批原生 | 本批远端 CI |
| --- | --- | --- | --- |
| Windows MSVC x64 | JSON、TOML 各精确通过 1 项 | 各精确通过 1 项，两种导入与 O0/O3 共 8 件 COFF `Complete` | 待运行 |
| Linux GNU x64（Ubuntu 26.04 WSL） | JSON、TOML 各精确通过 1 项 | 各精确通过 1 项，两种导入与 O0/O3 共 8 件 ELF `Complete` | 待运行 |
| macOS ARM64 | 待取证 | 待取证 | 待运行 |

本机每条精确入口为 `1 passed / 0 failed / 0 ignored`。两种导入的退出码均为 0、stderr 为空，stdout 与同一冻结黄金逐字节相等。归档保存每条执行的源码、输出、链接映像、LLVM 及产物回执。Windows 映像有对应的同次链接映射及摘要。 [平台清单](platforms.json) · [教程原件](tutorial-evidence.zip)

历史维护回归 `46802051322` 第 1 次尝试六作业成功，工作区 `46802051417` 第 1 次尝试成功。两次运行的提交都是 `56a0c3ca`。macOS 作业 `143190674485` 有 JSON/TOML Runtime、TOML 堆峰值预算及 B4C 载体证据。B4D 维护工件按 `b4d-<平台>-<run_id>-<run_attempt>` 命名，测试失败时仍封存已写出的记录。 [基线 CI 作业和日志](baseline-ci.zip) · [维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46802051322/attempts/1) · [工作区门禁](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/46802051417/attempts/1)

## Registry 与交接

`stdlib.json`、`stdlib.toml` 各追加正式教程、精确测试及夹具路径，状态为 `planned`。受限项包括本批三平台维护工件、独立 macOS 宿主探针及 B4 产品性能矩阵。性能待补项包括 VM/O0/O3 的解析、写出、更新时间，RSS 增量及输入翻倍比。性能阈值待中枢签收。未来升级后，若平台作业、黄金、版本、产物或必测门禁失配，将受影响的 registry 和页面状态退回 `planned`，保留原件和首败。

交接状态为 `restricted`，`b5_started=false`。两种格式逐字段一致，包含规范导入、26 项公开签名、7 项限额、22 个错误身份及 B4 版本。B5-0 单独冻结数值类型和显式转换，JSON 数字沿用精确 token。 [B5 交接 JSON](b5-handoff.json) · [B5 交接 TOML](b5-handoff.toml) · [B5 规划](../../../20o-b5-numeric-libraries-plan.md)

## 复核

Windows 全仓复跑 1,894 项通过、0 项失败、73 项忽略。WSL Linux 全仓 1,893 项通过、0 项失败、75 项忽略。B1 两条精确入口各通过 1 项，计数守卫为 28/28，按 B4C 清单复核资源 18/18、契约 9/9。旧 F10 未执行。Clippy、fmt、双锁、benchmark 与驱动自检、docs、UseDocs、layout、文档覆盖率和差异检查均退出 0。公共 API 覆盖率为 6,362/6,362（100.00%），全仓为 13,060/14,483（90.17%）。 [收口判定](closeout.json) · [证据清单](evidence.json) · [门禁日志](gate-logs.zip)

WSL 先修正启动路径和 Cargo 发现，再把 Runtime 构建与教程执行放入同一次尝试。Windows 的 B1 守卫补齐 Bash 路径，B1 原生补齐目标三元组。Windows 全仓首跑的单线程设置触发 B3 子进程输出格式断言，恢复四线程后同范围通过。文档检查在交接单落盘后通过。校验脚本兼容 B1 探针的分行日志后，正例和七个反例均符合预期。每次失败和重试使用各自的路径。

从仓库根用 Python 3.11 及以上版本执行 `docs/DevDocs/assets/20o-b4/entry-20261202-b4d/validate.py`。加 `--self-test` 可在副本上复现七个拒绝结果。反例包含入口少计一项、缺平台申报齐全、版本替换、黄金替换、未授权升级、缺证升级和交接字段缺失。 [复核脚本](validate.py) · [自反例记录](self-negative-result.json)
