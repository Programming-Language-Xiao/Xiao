# B8-4A 独立 HTTP/网络安全复审

## 范围与身份

本复审按 B8-0 冻结威胁模型、拒绝条件和风险分级，检查 B8-1 至 B8-3C 的 HTTP/1.1 客户端与服务端、DNS、限制、B7 TLS 接线、C ABI、VM、LLVM 原生链路及依赖与平台证据。复审绑定提交 `3f71366208bcf86a0cda5dbc239efc5d2b4fa31e`、tree `61d0d5abae874649f969f51972deb50c30c7e024`、双锁 SHA-256、Windows 11 x64 MSVC Rust 工具链及源码清单，详见 [identity.json](identity.json)。

这是未参与 B8 实现的独立会话复审，不是第三方认证审计，也不构成 FIPS 声明。只读检查没有发现可由现有源码证据确认的走私、TLS 降级、DNS peer 绕过、能力前置顺序错误或资源预约遗漏。WSL 补跑已关闭原动态测试环境阻断，结论为通过并保留下述未覆盖项。

## 方法与复核状态

- 阅读 B8-0 冻结文档与机器契约、B8-4 收口计划，以及 B8-1、B8-2、B8-3A、B8-3B、B8-3C 回执。
- 对 `xiao-runtime-http` 收帧、额度账本、DNS、客户端连接池与传输、服务端接入与清退、VM/C ABI，以及 LLVM 原生元数据和运行库拆分做源码交叉检查。
- 逐项核对 B8 依赖锁定、feature 闭包、归档清单、许可证/RustSec 回执与 CI run `48222380758`、`48222380750` 的引用。历史 CI 和批次回执作为来源证据，不被算作本会话的动态复跑。
- 之后在 Ubuntu 26.04 WSL2 将精确被审提交 `3f71366208bcf86a0cda5dbc239efc5d2b4fa31e` 的 Git archive 解到 `/home/xiaoczx/xiao-source-review-3f713`，使用独立 `CARGO_TARGET_DIR=/home/xiaoczx/xiao-target-review` 和 `--features b8-evidence` 运行三个精确入口及完整库测试。四条命令均退出 0，精确入口各 1 passed，完整库 3 passed、0 failed。补跑前工作区 HEAD 已有一个仅增加收口计划文档的后续提交 `8f0db975`，为严格绑定用户指定提交，最终记录以 3f713 的 archive 复跑为准。工具版本与时间见 [wsl-identity.stdout.log](logs/wsl-identity.stdout.log)，命令见 [commands-wsl.txt](logs/commands-wsl.txt)，复跑脚本见 [replay-wsl.sh](probes/replay-wsl.sh)，精确提交的原始 stdout/stderr 见 `logs/*-commit-wsl.*.log`。

## 逐项结论

| 冻结审阅项 | 静态复核结论 | 本会话动态状态 |
| --- | --- | --- |
| Framing 与依赖适配 | 原始 CRLF 和边界由 `Frame` 保存，`httparse` 在完整头上调用一次并只提供语法/偏移。Runtime 执行字段唯一性、CL/TE、chunk、trailer、尾随字节及完整消息检查。证据见 [framing.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/framing.rs#L236)、[framing.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/framing.rs#L336)、[framing.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/framing.rs#L385)、[framing.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/framing.rs#L454)。 | N01–N08 的相应客户端与服务端矩阵已由 `b8_1_http_client`、`b8_2_http_server` 通过。细分测试名见 [coverage.json](probes/coverage.json)。 |
| 限制与资源 | 额度使用原子预约并由 RAII 退还，含进程/请求内存、socket、连接、响应、DNS、固定速率窗及服务端已接入槽。服务端在读入前预约 384 KiB 接收账本。证据见 [limits.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/limits.rs#L15)、[limits.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/limits.rs#L99)、[limits.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/limits.rs#L145)、[socket.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/server/socket.rs#L195)。 | 慢速头/体、资源槽上限、池寿命/清退、零队列及阶段资源归零均通过。未执行持续高并发 DoS 压力测试。 |
| 目的地址、DNS 与跳转 | DNS 关闭搜索后缀和别名，使用绝对名称，限制记录数并整体拒绝禁用地址。连接按解析快照拨号，池复用核对地址与 peer。错误路径取消并销毁 c-ares channel。HTTP 3xx 原样返回，未发现自动跳转接线。证据见 [dns.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/dns.rs#L105)、[dns.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/dns.rs#L121)、[dns.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/dns.rs#L211)、[transport.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/transport.rs#L116)。 | N10、DNS 变化、取消、描述符清退和配额归零已通过。池地址复核由 DNS 快照变化及重新拨号覆盖，未注入 `peer_addr` 实际不匹配故障。应用层 SSRF 授权仍由调用应用承担。 |
| TLS 信任与接线 | HTTPS 走 `xiao-runtime` 的 B7 TLS 接口，ALPN 固定 `http/1.1`，握手期限受共享预算控制。正常产品不接受测试根参数。未见明文回退或 TLS 错误文本输出路径。证据见 [transport.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/transport.rs#L40)、[transport.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/transport.rs#L57)、[transport.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/transport.rs#L81)。 | 固定隔离证书夹具下的有效复用/关闭、过期、错名、未知根、ALPN 错误、TLS 1.2 和截断负例通过。未验证公共 CA 链正例。 |
| 能力、归属、取消与错误 | HTTP 入口先核对 owner，再检查 network；HTTPS 随后按 Runtime 检查 clock、crypto。请求响应登记在最后检查点之后。C ABI 先验证槽标签，再建立请求上下文并借用结果。证据见 [client/mod.rs](../../../../../core/rust/crates/xiao-runtime-http/src/http/client/mod.rs#L238)、[abi_http.rs](../../../../../core/rust/crates/xiao-runtime-http/src/abi_http.rs#L57)、[native_metadata.rs](../../../../../core/rust/crates/xiao-codegen-llvm/src/native_metadata.rs#L282)。 | 缺能力零副作用、取消、server drain、旧输出保持和 ABI 分配失败保持输出均由三个通过入口覆盖。 |
| 归档、元数据、链接与供应链 | 原生元数据对 network 要求 ABI 1.25 与生成器 33，组件归档拆分由 B8-3C 回执记录。双锁和工具身份已在身份文件绑定。B8-3C 记录 Windows/Linux 归档与 C ABI 链接证据，并引用三平台 CI。 | 本次仅运行 Runtime HTTP 库测试，未重新构建归档、复扫 RustSec/在线索引或执行 Darwin ARM64 原生样本。 |

## 发现

| 编号 | 严重度 | 位置 | 可达条件 | 最小复现 | 处置 |
| --- | --- | --- | --- | --- | --- |
| B8-4A-001 | 高危阻断（已关闭） | 原 Windows 主机工具链；复核证据见 `logs/*-wsl.*.log` | 原主机 CMake 启动失败曾阻断精确动态测试 | 同一提交在 Ubuntu 26.04 WSL2、独立 target、`b8-evidence` feature 下重跑客户端、服务端、ABI 精确入口及全量 Runtime HTTP 库测试，均退出 0 | 已由同一复审会话在 WSL 补证关闭。测试矩阵逐项映射见 [coverage.json](probes/coverage.json)。本项原为环境/证据阻断，不是代码缺陷。 |

当前没有确认的实现漏洞发现。B8-4A-001 已关闭。具名发布责任人和书面风险签收尚未提供，中低风险若后续发现仍须由主审与发布责任人书面记录范围、缓解、所有者、期限和触发器。

## 未覆盖

- 本次全量用例实际调用了全部三个精确入口。未覆盖项包括人为注入 `peer_addr` 不匹配、持续高并发 DoS 速率压力、外部日志收集器或 OS 级敏感数据扫描。
- 未在本机重新检查真实三平台 CI 日志内容、attempt 原始日志和原生二进制。当前只核对批次回执及 run 编号引用。Darwin ARM64 未在本机执行。
- 未做公网互操作、真实公共证书链正例、长时间高并发 DoS 速率压力、应用层 SSRF 授权审计或第三方渗透测试。
- B7 CA 快照和 TLS 策略只按实现接线复核，本报告不声称 FIPS 合规，也不覆盖公有 CA 误签、实时撤销、宿主或 OS 失陷。

## 签收建议

当前结论为**通过并保留未覆盖项**。B8-4A-001 已由同一复审会话在 WSL 补证关闭，最终动态测试从被审提交 3f713 的 Git archive 运行，双锁摘要与身份文件一致，并使用独立构建目录。此结论只覆盖已列明的静态和动态范围。若提交、依赖锁、TLS 根/策略、ABI 或网络接线发生变化，需要绑定新身份并做差异复审。中低风险的具名责任人、缓解、期限和触发器应在后续签收记录中书面填写。

摘要证据路径为 `identity.json`、`review.json`、`probes/replay-wsl.sh`、`probes/coverage.json`、`logs/commands-wsl.txt` 与 `logs/*-wsl.*.log`。本次通过结论基于复审会话实际 WSL 执行，不以历史测试回执或 CI 绿灯替代。
