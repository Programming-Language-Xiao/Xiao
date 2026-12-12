# B8-4D-FIX 性能分项与 CI 工件身份

本批仅补充测量与修正回执；不修改冻结契约、产品、阈值或 registry，不 commit/push。delta 复审报告未改，结论等待原复审会话复核。三平台最终分项验收须以随后 full CI 为准，历史三平台绿灯不代表新增字段已验收。

## 分项口径（schema 2）

[采样器](../../../../../tools/gates/b8-performance.py) 输出 performance.json 与逐进程 sample.json，字段约束见 [schema](../../../../../tools/gates/b8-performance.schema.json)。HTTP 32→64 KiB、HTTPS 与 TLS feed 4→8→16 KiB、VM/O0/O3、每档五独立进程及全部冻结阈值不变。

- `external_dns_ns=0`：HTTP 的 argv 是数值 127.0.0.1；HTTPS 的 server.xiao.test 仅在 b8-evidence fixture 中映射为字面量 127.0.0.1，再走 Some(addresses) 分支，跳过 dns::resolve。TLS feed 不创建传输。每份 `network-proof.json` 校验分支内容、记录源码 SHA-256，sample 保留实际 argv、目标、分支与证明路径。它是执行目标与源码路径的证明，不声称 OS 全局 resolver 追踪。
- `external_transport_ns=0`：对端绑定 IPv4 回环；明文接受连接后核对本地/peer 地址，TLS 对端已有 peer loopback 断言。`transport_wait_ns` 与 `loopback_transport_wait_upper_bound_ns` 均以 request_ns 作为包含计算、握手与回环等待的保守上界，非精确 poll 耗时。TLS feed 两者为 0。外部等待与回环上界分别存储，绝不把回环时间写成外部传输。
- `entropy_ns`：TLS/HTTPS 在同一被测进程内单独计时 `std.csprng.read(32)`，随后 destroy。明文为 0。该 Runtime 熵调用不包含 TLS 握手内部熵；HTTPS 后者包含在 `handshake_request_upper_bound_ns=request_ns`，TLS feed 则在 `handshake_call_upper_bound_ns=client_open_ns`。这些上界有意重叠，不能相加或相减推导纯熵时间。
- `host_work_upper_bound_ns` 继续取原五个 API 调用耗时最大值，包含其中回环等待与内部熵；新增 entropy_ns 单独呈报，不减去它、不放宽 ≤250 ms 判定。倍增仍只用原 request/feed 耗时中位数。

## 工件身份

[artifact-provenance.json](artifact-provenance.json) 将每份三平台工件的 ID、名称、attempt、job 与历史工件内部 identity 对照；原始 API 响应为 [attempt 1](ci-attempt1-jobs.json)、[attempt 2](ci-attempt2-jobs.json)、[artifacts](ci-artifacts.json)、[run](ci-run.json)。run 48958840197 最终 attempt 2 success；三份 B8 工件实际均 attempt 1。workspace 重跑 job 150614177194 为 attempt 2。attempt 2 的作业状态不能作为三份 attempt 1 工件的采样身份。

更正交叉引用见 [4C](../entry-20261209-b8-4c/README.md#b8-4d-fix-工件身份更正)、[4B-2](../entry-20261209-b8-4b2/README.md#b8-4d-fix-交叉引用)。旧测量与原始 API 文件保持历史内容。

## 本地验证

本轮从当前源码构建独立 product/fixture，保留 Windows 与 WSL 原始 workload、stdout/stderr、RSS、工具和二进制身份。压力报告复用 4B-2 已记录的本地结果，未宣称重新执行压力测试。

尝试记录：WSL 首次 fixture 命令漏传 --fixture，身份门禁拒绝；纠正后重建。WSL /tmp 在发行版退出后被清理，最终归档与测量改放 /root/b84d 持久目录。Windows 初次 cmd 引号调用失败，改为导入 VsDevCmd 环境；不改变系统配置。

## 本轮结果

Windows 与 WSL 均退出 0，各 120 个样本全部通过；240 份 sample 与两份 performance 均通过 JSON Schema 校验，sample SHA-256 与中位数独立重算一致。

| 平台 | 最大宿主上界 ms | 最大新增 RSS 字节 | HTTPS 熵范围 ns | TLS feed 熵范围 ns |
| --- | ---: | ---: | --- | --- |
| Windows | 27.4977 | 10297344 | 322600–742600 | 336200–727300 |
| WSL | 50.838101 | 7798784 | 20918–179658 | 27781–236582 |

报告与校验见 [Windows](windows/performance.json)、[Windows 校验](windows/validation.json)、[WSL](wsl/performance.json)、[WSL 校验](wsl/validation.json)。各目录 evidence.tar.gz 保留原始 workload、sample、stdout/stderr、构建记录及 identity；不包含可执行文件。解包后 sample 的 proof 相对路径可直接核对。

本轮 docs、UseDocs、layout、git diff --check 通过，命令与原始输出见 gates.json。macOS 分项未本地执行，三平台最终等待推送后的 full CI；本批不触发推送。
