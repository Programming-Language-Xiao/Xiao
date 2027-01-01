# 27-WS-HARDENING：WebSocket 互操作与安全复审

2027-01-01，基线为本批工作树。`stdlib.websocket` 登记状态为 `draft`。`ws://` 运行须显式具备 `network | crypto`（`0x108`），`wss://` 还须具备 B7 所需的 `clock`（`0x10a`）。默认授权和 `--allow-environment` 都缺少 `crypto`。Runtime ABI 为 1.26，私有 intrinsic 256 到 261 沿用[首版兼容记录](26-websocket-compatibility.md)的契约。

## 互操作与边界回归

- Bun 1.4.5 的 `127.0.0.1` 服务端通过四个场景。双导入分别完成文本、二进制、客户端 Ping/Pong 和主动关闭 1000。Xiao 把 65,538 字节文本拆成跨 UTF-8 字符边界的两帧，Bun 校验整个重组结果后回短文本。Bun 发送 Ping 并校验自动 Pong 后发起 Close 4001，Xiao 交付关闭码和原因并回包。试跑中 Bun 将这条大文本回显为单帧，Xiao 返回 `HTTP_LIMIT_EXCEEDED`，符合 64 KiB 单帧上限。见 [Bun 门禁](../../tools/gates/websocket/README.md)。
- 手写 RFC 6455 回环对端校验 Upgrade、正确与错误 Accept、首帧预读、掩码方向、分片和控制帧。畸形帧覆盖异常操作码、RSV、非最短长度、64 位长度最高位、非法 UTF-8 和关闭码。协议、编码和超限场景分别核对 Close 1002、1007、1009，以及 EOF、超时或取消后的资源归还。见[回环测试](../../core/rust/crates/xiao-runtime-http/src/http/client/tests/websocket.rs)。
- 固定种子 `0x7f4a7c15` 生成 64 条交织 Ping 的分片消息、24 个畸形帧和 30 个 URL 字段变体。另测 224 个 Accept 单比特变体，帧长 125/126、65535/65536、消息长 131072/131073、分片数 1024/1025、交付后孤立续帧、URL 4096/4097，以及响应起始行、字段行、字段数和头部总长度边界。消息载荷和变体可重放，握手 Key 和帧掩码使用真实系统取熵。见[属性测试](../../core/rust/crates/xiao-runtime-http/src/http/client/tests/websocket_properties.rs)。

## WSS 下一小批回环验证

- WSS 复用 `xiao-runtime/src/tls/` 的 B7 TLS 1.3 客户端。回环夹具使用 B7 测试专用根和 `server.xiao.test` 证书，只在测试配置加载，不进入发布信任根。客户端发送 SNI 并校验证书主机名和 `http/1.1` ALPN，回环对端核对收到的 SNI、ALPN 与 TLS 1.3；拒绝裸 IP、错误名称、错误 ALPN、未知根、TLS 1.2 和明文响应。
- TLS 回环场景完成 Upgrade、文本、二进制、分片、Ping/Pong、Close 次序和对端 `close_notify`，并覆盖对端主动 Close 与缺少 `close_notify` 的截断拒绝。WebSocket Close 先发送并接收，再由 B7 流排空 TLS 关闭通知。WSS 连接使用 30 秒绝对会话期限，后续调用不能续期（代码审阅确认，未做 30 秒实睡到期测试）。能力缺失在 resolver、socket 和取熵前返回 `X06-RUNTIME-026`；已建立的 WSS 句柄同样要求 `clock`。
- 本批安全审阅覆盖握手顺序、固定根、SNI/主机名、ALPN、无明文降级、错误脱敏、握手期限、取消和代际句柄；30 秒绝对会话上限按代码核对。`stdlib.websocket` 仍为 `draft`，本记录不宣称生产可用或跨平台 verified。

## 独立安全审阅

在审阅与回环测试覆盖的边界内，未发现授权绕过、明文降级、诊断泄露或高危缺陷。两项资源处理问题已修复。

| 边界 | 核对结果 |
| --- | --- |
| 授权顺序与 WSS | VM 和 C ABI 经同一内核走所有权、能力、目标校验。缺位不触发 resolver、socket 或取熵。`ws://` 检查 network|crypto，`wss://` 追加 clock。通过能力检查后才进入 B7 TLS 和 WSS Upgrade。ABI 用回环监听器和输出槽哨兵核对零连接与失败原子性。 |
| 请求目标、头与诊断 | authority 拒绝 userinfo，原始控制字节、片段和非法转义在建连前拒绝。Upgrade 仅生成固定字段。响应限制为 16 KiB、64 字段、每字段行 4 KiB，拒绝歧义字段、定界及未协商扩展。通过 argv 输入的 URL 查询、服务端头、Key/Accept、Close 载荷均未出现在驱动错误报告中。 |
| 帧与资源 | 先校验方向、长度与控制位，再读载荷。数据帧和重组消息分别有 64/128 KiB 上限，最多 1024 个数据帧。完整文本及 Close 原因校验 UTF-8。每连接保留工作预算，临时结果在提交时交付，畸形输入清退套接字及配额。 |
| 取消与握手并发 | 测到部分帧的 EOF、总期限和取消，以及接收结果提交时的取消。旧代句柄的关闭和释放不影响同槽位的新代。隔离 DNS 别名和不同端口解析到同一 IP 时，等待方超时或取消均未尝试拨号，预约释放后下一条握手成功。 |
| 默认授权、归档与 ABI | 两种标准导入都解析为 `stdlib.websocket`。经包装函数可达的 WebSocket 调用继续登记既有 network|crypto 和 HTTP 组件依赖，WSS 在运行时按 B7 规则核对 clock。删源后回放 `.xiaoc` 和 `.xar`，缺位时在执行前拒绝，具备能力时进入 WSS TLS 检查。LLVM 降低也核对相同能力并使用 WebSocket v1 ABI 声明。 |

| 严重度 | 位置与复现 | 修复与回归 |
| --- | --- | --- |
| 低 | `Socket::perform` 返回接收结果时先释放 HTTP 暂存内存预约，外层仍会在结果发布前运行可重入检查点。在该检查点读取内存账本，能看到结果已构造而预约已提前归还。 | 将内存预约与待交付值一起传到 `ws_call` 的提交路径。`websocket_receive_reservation_and_generation` 在该点检查预约并取消，核对清退及代际复用。见 [websocket/mod.rs](../../core/rust/crates/xiao-runtime-http/src/http/client/websocket/mod.rs)。 |
| 低 | `Socket::receive` 每次接收调用开始前申请 128 KiB + 1，即使下一帧是短 Ping。接收阶段定点注入该大小的分配失败即可命中旧路径。工作配额已覆盖这笔内存，问题在于可反复触发的分配及无谓的接收失败。 | 数据帧复用连接的重组缓冲，控制帧使用 126 字节栈缓冲。`websocket_control_and_message_reuse` 在分片、Ping 和 Close 回环中注入额外大缓冲申请失败，确认实际交付及自动应答通过；`websocket_reused_message_buffer_boundaries` 核对交付后的缓冲不接纳孤立续帧。见 [frames.rs](../../core/rust/crates/xiao-runtime-http/src/http/client/websocket/frames.rs)。 |

## 验证命令与结果

实测环境为 Windows x64 MSVC、Rust 1.96.0、LLVM 23.1.7、Bun 1.4.5。Cargo 从工作树内的缓存副本离线解析，测试的临时目录也位于工作树内。网络夹具均使用回环 TCP 或隔离回环 DNS。

```powershell
$env:CARGO_NET_OFFLINE = 'true'
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-intrinsics -p xiao-runtime-abi -p xiao-runtime-http --lib -- --test-threads=1
$env:XIAO_CLANG = (Get-Command clang).Source
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-runtime-abi --lib table_callback_c_layout_matches_three_targets -- --ignored --test-threads=1
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --test 26_websocket --test 20o_b8_vm --test 220_day1 -- --test-threads=1
cargo build --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --bin xiao-core
bun tools/gates/websocket/interop.ts
bun run check:layout
bun run check:usedocs
bun run check:docs
bun run check
cargo fmt --manifest-path core/rust/Cargo.toml --all -- --check
git diff --check
```

| 检查 | 结果 |
| --- | --- |
| `xiao-intrinsics` / `xiao-runtime-abi` / `xiao-runtime-http` | 12 / 14 / 21 项通过。ABI 的第 14 项为显式运行的三目标 C 槽布局检查。HTTP 全部定向单测约 19 秒。 |
| `26_websocket` / `20o_b8_vm` / `220_day1` | 默认执行的 5 / 2 / 8 项通过。显式运行的 WebSocket 双导入 O0/O3 原生黄金、day1 原生导入表各 1 项通过。 |
| `xiao-core` 与 Bun 回环 | 离线构建成功，`/std`、`/stdlib`、`/fragment`、`/peer-close` 四项通过。 |
| Windows 发布归档 | HTTP 组件含 19 个 B8 HTTP 符号和 6 个 WebSocket v1 符号。核心 HTTP 符号及重复 ABI 均为 0。 |
| 布局、文档、格式、补丁 | `check:layout`、`check:usedocs`、`check:docs`、`cargo fmt`、`git diff --check` 通过。 |

### 2027-01-01 WSS 批次追加结果

| 检查 | 结果 |
| --- | --- |
| `xiao-intrinsics` / `xiao-runtime-abi` | 12 项 / 13 项通过，ABI 三目标 C 布局项保持原 1 项 ignored。 |
| `xiao-runtime-http --lib` | 25 项通过。新增 WSS 回环覆盖 TLS 1.3 Upgrade、文本、二进制、分片、Ping/Pong、Close 与 `close_notify`，对端主动 Close、截断 `close_notify` 拒绝、错误主机名、ALPN、TLS 1.2、未知根、明文降级、握手超时、取消、能力缺失零 I/O，以及已建立 WSS 句柄缺 `clock` 拒绝。 |
| `26_websocket` | 默认 5 项通过（原生黄金默认 ignored）；按文档构建归档后显式运行原生黄金 1 项通过。 |
| Bun 回环门禁 | Bun 1.4.5 的 `/std`、`/stdlib`、`/fragment`、`/peer-close` 四项通过。Bun WSS 实机未执行，WSS 使用 Rustls 回环夹具。 |
| 代码与仓库门禁 | `bun run check`、`check:layout`、`check:usedocs`、`check:docs`、全仓 Clippy、离线锁检查、`cargo fmt --check` 和 `git diff --check` 通过。 |

本批使用 Windows x64 MSVC、Rust 1.96.0、LLVM 23.1.7、Bun 1.4.5，Cargo 采用 `--offline --locked -j 4`，libtest 使用 `RUST_TEST_THREADS=4`。测试仅访问回环 TCP 和隔离回环 DNS。Linux/macOS 实机、真实外网证书链、浏览器及 Bun WSS 互操作、30 秒会话到期实睡、长期压力和协议模糊测试未验证。

Windows 归档首次在较深的构建目录遇到 MSBuild `FTK1011`。以下命令使用工作树根目录的 `target` 构建，并把通过门禁的归档交给原生回归。复跑时为 `$wsArchives` 选择新的输出目录。

```powershell
$env:CMAKE_BUILD_PARALLEL_LEVEL = '4'
$env:XIAO_LLVM_AR = (Get-Command llvm-ar).Source
$env:XIAO_LLVM_NM = (Get-Command llvm-nm).Source
$wsArchives = Join-Path $PWD 'core/rust/target/ws-hardening/release-archives-retry'
python -B -X utf8 tools/gates/b8-runtime-archives.py --target x86_64-pc-windows-msvc --offline --target-dir (Join-Path $PWD 'target') --output-dir $wsArchives
$env:XIAO_RUNTIME_LIBRARY = Join-Path $wsArchives 'xiao_runtime.lib'
$env:XIAO_RUNTIME_HTTP_LIBRARY = Join-Path $wsArchives 'http/xiao_runtime_http.lib'
$env:XIAO_CLANG = (Get-Command clang).Source
$env:XIAO_LLVM_AS = (Get-Command llvm-as).Source
$env:XIAO_LLC = (Get-Command llc).Source
$env:XIAO_LLVM_OBJDUMP = (Get-Command llvm-objdump).Source
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --test 26_websocket websocket_native_golden -- --ignored --exact
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --test 220_day1 native_executable_import_table -- --ignored --exact
```

## 剩余风险与下一批

- 明文 `ws://` 暴露路径、查询和载荷，也无法验证对端身份。`network` 授权可访问地址策略允许的非回环目标，调用方仍需控制目标和出口。超限帧的关闭通知受剩余调用期限和 TCP 状态约束。
- 帧大小、响应头语法及地址语法的受限子集仍可能拒绝其他网络栈的合法输入。应用长期持有的事件数组以及长期空闲连接各自由调用方管理。固定种子测试覆盖已列边界。Linux/macOS 实机互操作与原生归档、全工作区 `cargo test`、B8 原生教程和压力门禁、长期模糊、依赖公告复扫及性能基线对比未执行。
- WSS 的固定根和 TLS 1.3 回环路径已实现并测试。生产信任根变更、真实外网证书链、代理/重定向/子协议、Linux/macOS 实机、30 秒会话到期实睡、长期会话压力、模糊测试和更多 Bun/浏览器版本仍未验证。该批次不宣称生产可用或 verified。
