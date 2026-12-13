# PR 描述草稿

目标：`main` ← `codex/b8-http`，基于当前 head `2875af26` 的文档工作区；未提交、未推送、未创建远端 PR。

建议标题：docs(b8): 汇总 B8 最终证据并记录 B9 交接

B8 已完成的契约、实现、安全审阅、三平台教程/压力/性能与签收此前分散在各子批。本次新增 B8-FINAL 汇总、机器签收记录和 B9 数据库交接入口，并更新三处 B8 状态链接；冻结条款不变。本批差异仅文档，现有分支相对 main 的完整历史范围需在正式 PR 时另行核对。

B8 内部收口（可合并/交接）。[fast 49002545567](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/49002545567) head `2875af26` 最终 success，六作业全 success；macOS job `150729702764` attempt 2 第二次复核成功，缓冲诊断/DNS 取消清退分支在校验范围内稳定，继续观察波动。[full 48980601612](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48980601612) head `b2ac7cd1` 经 Linux native job `150731830395` attempt 2 重跑后最终 success；B3-7F `fs/write/2097152/native-o3` 重跑通过，历史 flake 未修改阈值/代码，原失败保留。B5D 本轮通过。两条 run 分别绑定各自 head，不宣称根因已彻底消除。

安全原审/差异复审均 pass_with_uncovered，DELTA-001 已有星崽保守上界书面接受、DELTA-002 closed。产品发布未授权；持续 DoS、服务端 TLS、公网/公共 CA 与 macOS 缓冲波动限制详见汇总。

验证：本轮 UseDocs、layout、docs、git diff --check 均通过（exit 0），实际结果见 gates.json。本批未执行产品测试或依赖复扫。
