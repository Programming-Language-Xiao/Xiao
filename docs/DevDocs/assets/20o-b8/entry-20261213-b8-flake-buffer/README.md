# B8-FLAKE-BUFFER 回执（2026-12-13）

## 结论与边界

本批落地测试诊断；尚未复现 macOS server 缓冲超限，不能宣称根因已确定或 fast macOS 已稳定。产品 setsockopt 接线未改：listener 绑定前和 accepted 接入后均设置 SO_RCVBUF/SO_SNDBUF，各申请 65536 字节。没有放宽双向合计 524288 字节上限，没有 skip、失败重试、契约/ABI/registry 改动，没有 commit/push。

## 改动

- 测试专用 `buffer_bytes` 保留 RCVBUF/SNDBUF 两个原始方向值；客户端原有峰值仍按两方向相加。
- 已连接 accepted 的服务端断言仍为 `bytes <= 512 * 1024`，消息包含总字节数、SO_RCVBUF、SO_SNDBUF、OS/架构、listener/accepted 角色。
- 在原 accepted 配置完成后测量；补充 listener 配置完成后的纯诊断测量，listener 不参与 512 KiB 断言。最终 `server-socket-buffer-peak` 只统计 accepted。两种角色各自首次/新峰值会打印方向值，即使通过也能留下证据，不打印请求内容。
- 不在测量前额外设置 socket，不通过重复测量选择较小结果。

## 本机验证与字节值

Rust 1.96.0，locked/offline，debug libtest。每个入口均以完整名称 `--exact --nocapture` 单独执行，结果各为 1 passed / 0 failed / 0 ignored；原始输出为本目录 `windows-*.log`、`wsl-*.log`。

| 平台 | b8_1 | b8_2 | HTTP ABI b8_3b | listener RCV/SND/合计 | accepted RCV/SND/合计 |
|---|---|---|---|---|---|
| Windows x86_64 MSVC | 通过 | 通过 | 通过 | 65536 / 65536 / 131072 | 65536 / 65536 / 131072 |
| WSL Ubuntu-26.04 x86_64 GNU | 通过 | 通过 | 通过 | 131072 / 131072 / 262144 | 131072 / 131072 / 262144 |
| macOS aarch64（本改动） | 未执行 | 未执行 | 未执行 | 未取得 | 未取得 |

精确命令模板：

```text
cargo +1.96.0 test --locked --offline --manifest-path core/rust/Cargo.toml -p xiao-runtime-http --lib -- <完整名称> --exact --nocapture
http::client::tests::b8_1_http_client
http::server::tests::b8_2_http_server
abi_http::tests::b8_3b_http_abi
```

WSL 通过 `wsl -d Ubuntu-26.04 -e bash -lc` 在 `/mnt/d/project/Xiao/Xiao` 执行。默认 WSL distribution 为 docker-desktop，不能用默认发行版的 bash 缺失误判 WSL 不可用。修正 listener 断言范围及 resolver 的 macOS 取消证据后，Windows/WSL 均重新运行全部三条精确入口，各为 1 passed、0 failed、0 ignored；六份日志已更新。`cargo fmt --check`、`git diff --check` 通过。这里只覆盖 HTTP ABI libtest，未额外执行 C/native ABI probe 或完整 B8 性能/压力套件。

## 指定 CI 对比

- [fast run 48980584327](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48980584327)，attempt 1 job 150652253241、attempt 2 job 150709547400。
- [full run 48980601612](https://github.com/Programming-Language-Xiao/Xiao/actions/runs/48980601612)，macOS job 150652422578。
- head 同为 `b2ac7cd1eed88b807fc130d4ce27a0c2b353c57b`。
- 日志中的 macOS 同为 15.8.3 / 24H241，runner image 同为 macos-15-arm64 / 20261207.0585.1，worker ID 不同。
- 初审后重新下载并逐路径保留两个 fast artifact：attempt 1 `16619825313`、attempt 2 `16627326046`。此前只依据步骤摘要定位失败不足以构成堆栈核对；本次核对了归档内全部 `.log/.json`，扫描结果及 ZIP SHA256 保存为 `artifact-stack-audit.json`。
- **两个 artifact 的原始 panic 均为 `client/tests/resolver.rs:201:9`，`left: 0 / right: 1`**，位于各自 `pressure/cancel-1/http-client-tests-b8_1_http_client.stderr.log`；相应 JSON 的 exit 为 101。两个 artifact 的 `validation/http-server-tests-b8_2_http_server.json` 均为 exit 0、counts `[1,0,0]`，原始 stdout 均通过。所有日志/JSON 中未匹配 `server/tests.rs:33` 或 `assertion failed: bytes`。
- 这只能确认**指定两个 artifact 的失败位置**，不能证明客户端失败的底层原因，也不能否定用户报告的另一份 server 断言堆栈。用户报告的 `server/tests.rs:33` 仍按 accepted 缓冲超限调查；不将其误归因为客户端取消。本批保留 server 诊断，后续按用户确认的 macOS 既有平台分支修正 resolver 测试证据，产品语义不变。
- full 的 B8 验证/压力通过。保存 `fast-attempt1-macos.log`、`fast-macos.log`（attempt 2）、`full-macos.log`；artifact 精确入口 JSON 与 identity 也保存于此。
- fast attempt 1 artifact `16619825313` 的 server stdout 已回收：`server-socket-buffer-peak=392384`，1 passed、0 failed、0 ignored。这是旧代码的 accepted 双向合计峰值，方向值未知，低于 524288；不将它误写为本改动的 macOS 实测。full 的精确入口 JSON 来自 artifact `16621937813`；未回收 full 的 server stdout，故 full 字节峰值不作推测。两个 attempt 的原始失败位置见上述逐路径审计，不能与另一个 server failure 混用。
- fast 跳过前置全量 native gates，但 B8 步骤自身仍单独构建 product/fixture 归档，并用 `b8-native.py` 调用同一 Rust 1.96.0 locked/offline 精确 libtest；不存在“fast 不调用 configure_accepted”的代码分支。不能凭先前全量构建与否认定 socket 配置时序根因。

## 内核语义与根因审计

[Apple XNU uipc_socket.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/kern/uipc_socket.c) 的 SO_RCVBUF/SO_SNDBUF 设置走 sbreserve，成功标记 SB_USRSIZE、清除 SB_AUTOSIZE，失败返回 ENOBUFS；getsockopt 对 TCP 返回相应 sb_hiwat，而不是 Linux 式固定双倍值，也不是物理内存/mbuf 总开销。故 64 KiB 申请不能解释为“macOS 合法返回无限大”，更不能以此放宽冻结上限。

[Apple XNU tcp_input.c](https://github.com/apple-oss-distributions/xnu/blob/main/bsd/netinet/tcp_input.c) 还存在 TCP MSS/路由相关的缓冲调整路径。这里仅为机制参考，查阅的是 main，并非 runner 24H241 对应内核的逐版本验证，**不足以证明本次 flake 的来源**。

目前缺失真正失败那次的 SO_RCVBUF/SO_SNDBUF，无法区分内核调整、测量问题或其他路径。已知两次 runner OS/image 相同；硬件、实时 socket sysctl、实际 uname 内核细节未采集，不能断言硬件/内核差异，也不能完全排除。现有 accepted 已重设缓冲且设置错误会返回并销毁 connection，重复设置没有新的证据依据，因此不增加产品行为修改。

## 交中枢的未覆盖项

中枢推送后执行 macOS fast CI 多个独立 run（保留每次失败，不添加测试内重试）。核对三条精确入口计数，并收集本次新增方向/角色输出，以及 `uname -a`、`sw_vers`、`sysctl kern.osrelease hw.model net.inet.tcp.sendspace net.inet.tcp.recvspace kern.ipc.maxsockbuf`（可用项）。若再次超限，保留原断言和数值后再决定有证据的 fail-closed 产品修复。

macOS fast 稳定性：**待中枢验证**。历史 server 失败的方向值没有被旧断言输出，不能推断超限方向或实际字节；本批保留 accepted 诊断以供后续 CI 定位。

## 并入：macOS DNS 取消清理证据

确认指定 fast run 的 `pressure/cancel-1` 中，b8_1 失败于 `client/tests/resolver.rs:201` 的 `DnsCancelled` 增量为 0；同 run 初次精确 b8_1 通过。两次 attempt 的原始 stderr 与逐文件审计保存于本目录。

依据是测试已有的 macOS poll/EINTR 平台分支：Wake 事件允许以 Poll 增量替代。`client/dns.rs` 中 `DnsCancelled` 只在 get_addrinfo 回调收到 `ECANCELLED` 时计数；它不是 socket 关闭计数。失败路径调用 `channel.cancel()`，随后销毁 channel 并归还 sockets。因此本批只调整**测试清退证据**，不改 c-ares 调用、取消行为或产品错误映射。

- Linux/Windows（以及其他非 macOS 配置）仍严格要求 `DnsCancelled` 增量等于 1。
- 仅 macOS 接受增量为 1，或增量为 0 且 Poll 增加、原 resolver 描述符经 `closed_fd` 确认已关闭；增量大于 1 仍失败。
- 无论采用哪种证据，所有平台都继续独立断言 `closed_fd`，Dial 不增加，`limits::snapshot()` 恢复调用前值；不跳过描述符或资源检查。
- macOS 新增 `dns-cleanup` 诊断，记录场景、DnsCancelled/Poll 增量、closed_fd、platform；不改变压力统计使用的 `dns-cancel-cleanup-ms` 标记。
- Poll 增量与 closed_fd 证明经过等待并完成清退；没有直接采集 EINTR，因此不将该组合描述为已证明某次实际收到 EINTR。

accepted/listener 缓冲诊断保持：listener 仅诊断，accepted 合计严格 ≤524288 字节。macOS 新分支尚未在本机执行，交中枢 fast CI 验证（含压力 cancel-1）；Windows/WSL 的三条精确入口结果见更新日志。
