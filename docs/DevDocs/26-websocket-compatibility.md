# 26-WEBSOCKET：客户端首版兼容记录

基线 `717e17e6`，状态 `draft`。按 [20N 路线图](20n-standard-library-expansion-roadmap.md) 的分层和 [20P](20p-day1-library-architecture.md) 的生命周期、教程和验证要求新增独立模块。历史 [B7 冻结](20o-b7-0-freeze.md)、[B8 规划](20o-b8-http-plan.md)、[B8 冻结](20o-b8-0-freeze.md) 及 [B8 收口证据](assets/20o-b8/entry-20261213-b8-final/README.md) 的验收范围不变。B8 的 HTTP API 仍拒绝 Upgrade 和 1xx；本扩展只在专用连接上处理 101。

## API 与兼容性

公开签名以 [stdlib/websocket.xiao](../../stdlib/websocket.xiao) 为准，见[双导入教程](../UseDocs/library/websocket.md)。只有 `std.websocket`、`stdlib.websocket` 两种标准导入身份，不增加内建短名或普通包依赖。`receive` 一次返回一个 `[int]` 事件，首元素为 1/2/8/9/10，后接载荷。无字符串隐式转码、无依赖宿主回调的后台事件。

- 复用 `HttpClient` 的静态限制、TAC 表示及 ABI 值槽。`Token::Websocket` 与普通 `Token::Client` 运行时互斥，误用为 `X06-RUNTIME-002`。同一代别名共享状态；跨线程和 VM transfer 拒绝 `X06-RUNTIME-010`，异请求或已关闭为 `X06-RUNTIME-025`。不允许容器、闭包捕获、日志或比较。单线程同步调用，检查点可重入但不能在同一连接重叠操作（`HTTP_STATE`）。
- 私有 intrinsic 256 到 261 依次为 `connect`、`send_text`、`send_binary`、`ping`、`receive`、`close`。与数据库驱动合流后使用 Runtime ABI 1.26 和生成器 35。旧 HTTP 的 ABI 1.25／生成器 33 兼容门槛、B8 声明和标签、错误码、限额及标准库接口版本 1 沿用原约定。HTTP 组件导出 `xiao_runtime_http_websocket_v1_*` 六项，见独立[声明](../../core/rust/crates/xiao-runtime-abi/src/websocket_v1.rs)。各入口借读输入，独立拥有输出，末参为 `u64` 掩码，失败保留旧槽。组件归档门禁分别核对 19 个 B8 符号与 6 个 v1 符号。
- LLVM 选用 HTTP 组件。`.xiaoc`、`.xar` 沿用既有编码、可达调用能力并集与依赖指纹检查。声明、源码树及锁文件的更新会刷新指纹，旧的带指纹产物可能需要重建。原生链接需要实际使用的 v1 符号。

## 安全与传输

B8 明文请求只需网络，HTTPS 和本批 WSS 均复用 B7 客户端、固定 Mozilla 根、SNI/认证主机名校验和 HTTP/1.1 ALPN，并按 B7 规则追加时钟和取熵能力。B7 绝对会话期限和 `close_notify` 不能被 WS 长连接绕过。WSS 只接受小写 `wss://`，不能回退为明文或引入其他 TLS 栈。服务端、发布订阅、代理、重定向、子协议、压缩、凭据和自定义头仍不支持。

六项均在宿主 I/O 前检查能力。`ws://` 要求 `network`（`0x008`）和 `crypto`（`0x100`），`wss://` 追加 B7 的 `clock`（`0x002`），缺位均返回 `X06-RUNTIME-026`，不解析 DNS、创建 socket 或取熵。默认 `0x7f` 和 CLI `--allow-environment` 的 `0xff` 都缺 `crypto`，显式 WSS 还需提供 `clock`。接收、关闭也可能发送掩码控制帧。B7 系统熵槽和保护预约只在取熵期间使用。运行时诊断仅给固定身份，不插入 URL、请求头、随机数、负载、关闭原因或底层错误文本。`ws://` 不保证机密性或对端身份。调用方应自行限制可信目标和网络出口，不能把 `network` 当成仅回环授权。

按 [RFC 6455](https://www.rfc-editor.org/rfc/rfc6455) 第 4 到 8 节实现受限客户端：

1. 仅小写 `ws://` 或 `wss://`。明文默认端口 80，WSS 默认端口 443。两者共用 B8 主机、路径、查询、地址策略、可取消 c-ares 和数值 peer 校验，WSS 拒绝裸 IP，不提供证书校验例外。URL 至多 4096 字节，禁止 userinfo、片段和非法转义。空路径按 `/` 发送，空查询省略分隔符。DNS 返回至多 16 条记录，最多尝试两个地址。同一进程按解析后的 IP 串行握手，域名别名和不同端口共用预约。
2. `GET`、`Host`、版本 13、新鲜 16 字节随机 Key 的标准 Base64。用 `httparse` 校验 CRLF 限定的 HTTP/1.1 101，限制 16 KiB 头、64 字段、4 KiB 字段行。只收唯一 Upgrade、Connection（Upgrade，可伴 keep-alive）及正确且唯一的 Accept。拒绝消息定界、主动协商扩展或子协议；保留同次读取的首帧字节。SHA-1 仅计算公开 Key 文本与协议 GUID 的挑战响应，不能认证服务器，不开放摘要 API。
3. 每帧重新取 4 字节掩码，含空载荷和自动应答；服务端掩码、非最短长度、保留位或操作码、乱序续帧、非法控制帧和关闭状态均拒绝。数据帧至多 65536 字节，消息至多 131072 字节且至多 1024 帧，先判断再扩展缓冲；跨分片校验完整 UTF-8。控制帧须 FIN 且至多 125 字节。Ping 自动应答并交付，中途控制帧不丢失分片。已升级的协议、编码和超限错误在剩余期限内尽力通知 1002、1007、1009，不等待回包。

## 生命周期和诊断

WebSocket 独占 TCP，建连前回收 HTTP 池中的过期连接。连接整个生命周期占进程 client 槽、一个 TCP 预约、规范主机连接预约和 768 KiB 工作预算。与 HTTP 共享 16 client、每主机 4 连接、64 socket、单请求 16 MiB/进程 128 MiB 及每秒每主机 32/全局 128 建连入场窗。活动交换槽只在握手和各次收发期间持有，独立的结果及字节副本另预约。测试重置速率窗只在 `cfg(test)` 和共用测试锁下调用。无常驻线程或空闲保活；应用应显式关闭。

每次调用 1 到 30000 ms，使用单调绝对期限。WSS 以 TCP 建连成功为起点保存 30 秒会话截止，分片进度和新调用都受该截止约束。握手阶段 DNS 2 s、连接含串行等待 3 s、TLS 5 s、写 5 s、读头 3 s。握手读写另受无进度 1 s 限制。B7 会话在 WSS 握手中继承连接寿命，握手本身仍由本次调用、阶段、根与停机共同限制。收发复用 B8 非阻塞 poll、最长 5 ms 检查间隔及取消唤醒。

主动关闭发 1000 后在最多 2 s 内等对端，随后 WSS 发送 TLS `close_notify` 并验证对端通知。`receive` 收到有效 Close 则应答、释放 TCP 并交付一次。到期时正在等待的调用返回 `HTTP_TIMEOUT` 并清退。没有后台读线程，空闲句柄在下一次合法调用时触发同一检查并清退，已关闭句柄的 `close` 幂等。排空阶段停止新建与新交换，已有操作受排空期限约束。末引用释放或请求析构时立即回收连接。

输入错误 `HTTP_INVALID_INPUT`、发送预检超限 `HTTP_LIMIT_EXCEEDED` 或缺位不消费连接。协议错误 `HTTP_PROTOCOL`、超时 `HTTP_TIMEOUT`、未完成关闭即 EOF（明文为 `HTTP_IO_FAILED`，WSS 缺少 `close_notify` 的干净 EOF 为 `HTTP_TLS_FAILED`）、接收超限、取熵失败和运行中断均清退，不复用半帧或重发。沿用 `HTTP_TARGET_DENIED`、`HTTP_DNS_FAILED`、`HTTP_CONNECT_FAILED`、`HTTP_RATE_LIMITED`、`HTTP_UNSUPPORTED_PLATFORM`、`CRYPTO_LIMIT_EXCEEDED` 和 `CSPRNG_ENTROPY_FAILED` 等现有身份。根取消、期限及子任务取消保留 `X09-DRIVER-001`、`X09-DRIVER-002`、`X06-RUNTIME-027`。

## 依赖取舍

基线两份锁及本机缓存无 WebSocket 专用 crate。候选 [tungstenite 0.28.0 清单](https://github.com/snapview/tungstenite-rs/blob/v0.28.0/Cargo.toml) 为 MIT OR Apache-2.0，具有成熟的帧和握手实现；其 `rand`、`thiserror` 和握手的 `data-encoding`、`sha1` 等未在当前锁中，新增后需重新做离线归档、许可和供应链审查，并适配 B7 取熵、B8 内存预算、取消和握手头限制。本版保留现有 HTTP 解析器，新增有界帧状态机；相应地需独立协议审阅和更广泛的互操作测试。

仅在 HTTP 支持目标和 driver 测试中新增直接依赖边：`base64 =0.23.1`（MIT OR Apache-2.0）、`ring =0.17.14`（Apache-2.0 AND ISC），均关闭默认 feature、显式 `std`。沿用 `httparse =1.10.1`（MIT OR Apache-2.0）和原有 c-ares。许可据已缓存清单；发行仍需随附各许可。主锁和 benchmark 锁无新外部包、版本或校验和。核心 Runtime 不依赖 HTTP 组件；新帧逻辑及 Base64 可能增加 HTTP 静态归档体积，未测量发布二进制增量，不推定零成本。

## 首版验证（2026-12-30）

2026-12-31 的 Bun 互操作、定种子回归和安全审阅见[第 27 批复审记录](27-websocket-hardening.md)。

2026-12-30 独立复审在 Windows x64 MSVC 上运行，使用 Rust 1.96.0 和 LLVM 23.1.7。Cargo 并发为 2，libtest 使用单线程。WebSocket 夹具使用限时回环 TCP 和隔离 DNS。

| 检查 | 实测结果 |
| --- | --- |
| `xiao-intrinsics` / `xiao-runtime-abi` / `xiao-runtime-http` | 12 / 12 / 13 项通过。含三目标 C 槽布局、原 B8 客户端、服务端和 ABI 回归，以及握手、分片、掩码、错误 Close、64/128 KiB 边界、截断、取消、重入和资源归还。 |
| `26_websocket` / `20o_b8_vm` / `220_day1` | 5 / 3 / 9 项通过，含显式运行的原生用例。覆盖 VM、LLVM、双导入原生 O0/O3 黄金、能力拒绝、句柄隔离、删源后的 `.xiaoc` / `.xar` 回放、B8 原生教程和 day1 原生导入表。 |
| Windows 归档门禁 | 发布和夹具归档均通过。HTTP 组件各有 19 个 B8 符号和 6 个 WebSocket v1 符号。核心 HTTP 符号和重复 ABI 均为 0。发布 HTTP 组件归档为 3,434,860 字节。 |
| 额外探针 | Bun 1.4.5 服务端的双导入文本、二进制、Ping/Pong 和 Close 通过。B8 C ABI 客户端、服务端、能力拒绝及取消探针通过。源码缓存按实际模块登记指纹，缺少 WebSocket 源码时普通程序和 HTTP 程序继续运行。CLI 授权位测试通过。 |
| 轻量门禁 | `cargo fmt --check`、定向 Clippy、benchmark 锁的 Windows 依赖解析、`git diff --check` 及 Bun 的 `check:layout`、`check:usedocs`、`check:docs` 通过。 |

原 `b8-native.py` 在首项 B8 客户端测试通过后误判。它要求测试名称和 `ok` 同行，`--nocapture` 把测试自身诊断插在中间。B8 定向测试和 C ABI 探针分别执行并通过。

定向回归入口如下。

```powershell
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 2 -p xiao-intrinsics -p xiao-runtime-abi -p xiao-runtime-http --lib -- --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -j 2 -p xiao-driver --test 26_websocket --test 20o_b8_vm --test 220_day1 -- --test-threads=1
```

Windows 原生回归使用归档门禁生成的两份库。下列命令需要本机 MSVC 和 PATH 上的 LLVM 工具，使用新的产物目录。

```powershell
$env:CARGO_NET_OFFLINE = 'true'
$env:XIAO_LLVM_AR = (Get-Command llvm-ar).Source
$env:XIAO_LLVM_NM = (Get-Command llvm-nm).Source
$archives = Join-Path $PWD ('core/rust/target/ws-archives-' + [Guid]::NewGuid().ToString('N'))
python tools/gates/b8-runtime-archives.py --target x86_64-pc-windows-msvc --output-dir $archives
$env:XIAO_RUNTIME_LIBRARY = Join-Path $archives 'xiao_runtime.lib'
$env:XIAO_RUNTIME_HTTP_LIBRARY = Join-Path $archives 'http/xiao_runtime_http.lib'
$env:XIAO_CLANG = (Get-Command clang).Source
$env:XIAO_LLVM_AS = (Get-Command llvm-as).Source
$env:XIAO_LLC = (Get-Command llc).Source
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --test 26_websocket websocket_native_golden -- --ignored --exact
```

首版待验项的后续结果见[第 27 批证据矩阵](27-websocket-hardening.md#2027-01-02-ws-wss-ready-证据矩阵)。绝对会话期限使用测试构造注入短寿命，并在真实 TCP/TLS 回环上验证活动连接和空闲句柄的清退。标准库登记状态仍为 `draft`。
