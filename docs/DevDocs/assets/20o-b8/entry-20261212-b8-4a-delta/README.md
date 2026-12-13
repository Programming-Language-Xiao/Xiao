# B8-4A-DELTA 独立安全差异复审（补证复核）

**结论：可接受并保留未覆盖项（pass_with_uncovered）。DELTA-001 已由发布责任人书面接受，状态 accepted_by_release_owner，残余风险 low；DELTA-002 保持 closed。** 新增实现漏洞 0，本复审发布阻断 0。此结论不是通用安全保证，不代表整仓 full 全绿，也不授权产品发布。

2026-12-13，同一独立复审会话核对[书面裁定 acceptance.json](acceptance.json)：星崽（B8 发布责任人）经 AskUserQuestion 明确选择接受保守上界，范围、条件和未授权产品发布均有明确记录。裁定 SHA-256 与三平台 schema 2 数据 SHA-256 绑定于 [review.json](review.json) 的 acceptance 字段。

同一独立复审会话继续核对补证提交 `b2ac7cd1eed88b807fc130d4ce27a0c2b353c57b`，原范围 `3f713662..0ec4e89d` 保留在 [review.json](review.json)。本轮只复核两个发现；原报告与机器结论保存于 [历史 README](logs/fix-b2ac7cd1/previous-README.md.txt)、[历史 review](logs/fix-b2ac7cd1/previous-review.json)。双锁、peer 钩子、driver、registry 的原审结论未重做。本轮未改产品、测试、锁、契约或 registry，未 commit/push。

## DELTA-001：accepted_by_release_owner，残余风险 low

三平台 schema 2 的新增 `entropy_ns` 确实来自被测进程 stdout，逐样本与原始输出相符；HTTPS/TLS feed 在同进程执行 `std.csprng.read(32)`，明文写 0。该探针在 `http.request_tls` / `tls.client` 之前单独执行，它测量另一笔熵请求，并未观测握手内部实际取熵。performance.json 也明确声明 `excludes TLS internal entropy`。握手内部熵目前仅包含于 `handshake_request_upper_bound_ns` / `handshake_call_upper_bound_ns`，这些值包含其他工作，不能从中分离实际熵耗时。

新增字段是真实测量，TLS 内部熵仍未精确拆分。发布责任人现已书面裁定接受包含 TLS 内部熵与回环等待的保守上界：宿主 ≤250 ms 判定不扣减这些时间，独立 read(32) 仅作 Runtime 熵参考，不冒充内部熵。经核对裁定与既有三平台阈值证据相符，本项解除发布阻断；未覆盖事实仍保留。后续补充内部熵测量或改变口径时继续做差异复审，不自动推翻本裁定。

外部网络分界部分已解决。`external_dns_ns=0` / `external_transport_ns=0` 是固定范围下的结构性零值，并非秒表测量：HTTP 使用 127.0.0.1 数值地址，HTTPS 在 evidence fixture 当前线程将固定名称映射为回环字面量，Some(addresses) 跳过 DNS resolver，TLS feed 不创建传输。已对照 network-proof 的源码 SHA-256、实际分支上下文、fixture 环境/VM 包装、回环 bind/peer 断言和 sample 实际 argv。每份 sample 的相对 proof 路径均能解析至相应证明。

`network-proof` 单独的字符串存在性检查不构成通用无外网证明；本轮结合已绑定源码控制流与固定 workload，足以支持这些采样没有外部 DNS 或非回环目标传输。未做 OS 全局 resolver/网络跟踪，不能推及整个进程或 OS 的其他活动。

`transport_wait_ns=request_ns` 是包含计算/握手的回环请求上界，字段已明确标注，不能解释为实际 poll 等待。该时间没有从宿主限额中减去，原宿主上界仍保守，未放宽阈值。外部网络与回环上界的证据可接受；实际内部熵未精确拆分作为已接受的低危残余风险保留。

## 三平台数值与 full CI

从用户指定原始 artifact 目录只读提取三平台 performance/pressure、identity、network-proof 及 360 份 sample 和固定计时 stdout。逐份校验 SHA-256、schema 2 分项、原始 stdout、每档五进程中位数、相邻倍增比、RSS、宿主上界和取消。归档 performance 摘要与原始工件逐对象相符；原始 pressure 的阈值通过。证据见 [独立重算](logs/fix-b2ac7cd1/recalculated.json)。本轮再次核对 [schema 2 归档样例](../entry-20261212-b8-4d-fix/ci-48980601612/windows-performance.json) 的三平台 performance/pressure 与此前复核原工件逐对象相同，performance schema 均为 2，六份报告 passed 均为 true；摘要绑定于 review.json。

| 平台 | 最大倍增比 | 最大新增 RSS 字节 | 最大宿主上界 ms | 独立熵探针范围 ns | 取消中位 / 最大 ms |
| --- | --- | --- | --- | --- | --- |
| Windows | 2.121622 | 10,219,520 | 15.942600 | 116100–339100 | 0.301 / 0.404 |
| Linux | 2.350678 | 7,651,328 | 43.109932 | 10471–75880 | 0.141 / 0.308 |
| macOS | 2.242424 | 7,258,112 | 1.634667 | 8000–108750 | 0.174 / 0.466 |

全部已测阈值通过：倍增按后端分别 VM ≤3 / 原生 ≤3.5，RSS ≤64 MiB，宿主 ≤250 ms，取消中位 ≤100 ms / 最大 ≤1000 ms。新增独立熵探针没有新增冻结阈值，也没有计入旧五 API 最大值；此处不将它解释为 TLS 内部熵或完整实际宿主工作分段。

GitHub API 独立确认 [run 48980601612](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48980601612) 为 head b2ac7cd1、workflow_dispatch、attempt 1；full 作业名称和 full-only 性能步骤证明执行 full 路径。三平台 B8 native/ABI/pressure、performance、upload 均 success。工件内部 job 与 API 对应：Windows 150652422856、Linux 150652422952、macOS 150652422578，artifact attempt 均为 1。

该 run 整体 failure，Linux 的 `Measure B3-7F release module performance` 失败；不能把本轮描述为 full 全绿，也不能由此否定其随后成功执行的 B8 采样。新 full 的执行证据关闭了原先“拆分后 full 未实跑”的未覆盖项，但整仓签收仍须保留 B3-7F 失败。

## DELTA-002：关闭

4C README 的更正段与 signoff.ci.artifacts 已将历史 run 48958840197 的三平台工件明确记为 attempt 1，workspace 重跑及最终 run 状态记为 attempt 2。新读取的 API artifact ID/name、attempt 1 job 与原工件内部 identity 相符；修正没有重写旧原始 API。此项关闭于 b2ac7cd1。最终 run 状态和工件真实来源已分开，不再将 attempt 2 job 用作 attempt 1 样本身份。

## 剩余边界与签收建议

- DELTA-001 经发布责任人书面裁定接受保守上界，解除本复审发布阻断，残余风险 low；TLS 内部熵未精确拆分仍为未覆盖。DELTA-002 保持 closed。
- fast run 48980584327 的 macOS b8_2 缓冲断言波动仍未定位。本 full 同测试通过仅说明这一次通过，不能关闭稳定性问题；本复核不重新定级或修复该实现。
- full Linux B3-7F 性能失败仍未关闭；本结论仅处理 B8 差异安全复审，不替代仓库 full 签收。
- 本会话未本地重新编译运行三平台；无 OS 全局网络追踪。继承原审持续高并发 DoS、敏感日志外部采集、公网/公共 CA 正例、应用层 SSRF、宿主失陷和第三方渗透边界。

建议按 acceptance.json 范围和条件接受本差异复审。现有 B3-7F、fast macOS 缓冲波动、公网/DoS 等未覆盖与稳定性边界均保持；本裁定不把 full failure 改为 success，不构成通用安全保证或产品发布授权。本轮仅更新本报告目录的 README.md、review.json 与证据清单，未改 acceptance.json，未 commit/push。
