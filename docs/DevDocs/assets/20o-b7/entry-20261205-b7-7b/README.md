# B7-7B 依赖终审与交接回执

2026-12-05，以 `e28381f239351651eaada77a7f11a5544c5de383` 为候选。当前 HEAD 的三平台维护回归、workspace gates 和依赖终审已经通过。冻结必测及最终发布签收待齐，B7 保持待收口，五个模块的 registry 和 UseDocs 均为 `planned`。 [收口裁定](../../../20o-b7-closeout.md) · [机器证据](evidence.json) · [原始日志摘要](logs-summary.md)

证据目录记录工件的 run、产生尝试、作业、下载路径、字节数和 SHA-256。本机工件和完整日志归档在仓库根下 `target/b7-7b/`，可按摘要复核。Windows 与 Linux 的成功作业和原始工件沿用 attempt 1，macOS 工件来自 attempt 2。GitHub 最终作业接口列出的 Windows 与 Linux 作业日志与原始作业逐字一致。 [维护回归](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47399277374) · [Workspace gates](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/47399277248)

## B8 受限交接

B8 目前交接接口边界与验收项。开工依据为 B8 规划中的 B2-C、B3 与 B7 前置闸门，当前 `b8_started=false`。 [机器交接](b8-handoff.json) · [B8 规划](../../../20o-b8-http-plan.md)

| 项 | 接手要求 |
| --- | --- |
| 能力与传输 | 消费 20D 已有 `network` 位 3（`0x008`）。DNS、bind、connect、accept 和读写宿主流前检查授权，缺位负例验证零网络副作用，归档与预检声明实际所需位。B7 TLS 始终使用自身的 `clock` 与 `crypto` 要求。 |
| socket 与 HTTP | B8 冻结 DNS、TCP、客户端与服务端 HTTP/1.1 子集及宿主适配器。请求解析唯一，限制消息 framing、重定向与跨源凭据，隔离连接池。HTTPS 客户端只接 B7 TLS 1.3，服务端 TLS 或 mTLS 需要另行冻结和独立审阅。 |
| TLS 字节适配 | 把顺序收到的密文按不超过 16,384 字节的片段交 `feed`，按序发送 `take_output` 的返回值并保留短写游标。应用数据只在认证后通过 `read` 交付，写入按 `write` 的背压规则处理。接受整片后禁止将其重放。 |
| 截止时间、取消与 drain | DNS、连接、握手、读写、重定向与关闭共用单调总预算，等待取根期限、当前阶段预算和 TLS `remaining_ms` 的最短值。关闭时停止接纳、取消未开始任务、按期限排空活动请求与 `finish` 排入的通知，对端通知与传输 EOF 交由 `eof` 核验，超限或失败时关闭 socket、销毁会话、归还额度。 |
| 根证书与限额 | 继承锁定的 Mozilla `webpki-roots 1.0.12`，刷新时核对根增删和约束、产物身份、旧链拒绝与新链正例，重新审阅签收。TLS 的握手累计为每方向 256 KiB，线上字节每方向 16 MiB，明文及密文队列按方向各 128 KiB，每会话 2 MiB，B7 保护预算进程合计 128 MiB。HTTP 的头部、正文、并发、连接、队列、速率和空闲时限由 B8-0 冻结。 |
| 复审触发 | TLS 角色、信任或主机名策略、根或依赖变化，网络能力边界、传输期限或队列、HTTP framing 与日志策略变化均纳入 B8 独立审阅。SEC-001 在 ureq 或日志策略变化、引入 logger 或相关上游公告时复验。 |

继承的 Windows 互操作证据限于 OpenSSL 4.0.4 回环和一条 Mozilla 根链。B8 的教程及验收使用受控本地服务与测试证书，公网正例仅保留作 B7 证据。 [冻结 TLS 接口与限额](../../../20o-b7-0-freeze.md#六tls-客户端和字节传输) · [B7-7A 互操作](../entry-20261204-b7-7a/README.md#tls-正例)
