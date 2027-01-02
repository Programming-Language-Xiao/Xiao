---
id: library.websocket
title: 用 WebSocket 客户端收发消息
status: draft
audience: learner
module: stdlib.websocket
stage: 26.WEBSOCKET
version: "0.1.0"
related:
  - README.md
  - ../../DevDocs/26-websocket-compatibility.md
  - ../../DevDocs/27-websocket-hardening.md
---

# 用 WebSocket 客户端收发消息

`std.websocket` 和 `stdlib.websocket` 是同一模块。支持受控回环或可信目标上的 `ws://` 和 `wss://`。WSS 只建立 TLS 1.3 连接，复用 B7 的固定根、主机名校验和 ALPN。`stdlib.websocket` 当前登记为 `draft`。

## 在本机运行

在仓库根目录运行以下命令。需要已缓存的 Rust 依赖；测试会启动一次性 `127.0.0.1` 回显端，自动选择端口并通过第一个程序参数传入 URL，分别执行两种导入。无需公网或常驻服务。

```powershell
cargo test --manifest-path core/rust/Cargo.toml --locked --offline -p xiao-driver --test 26_websocket websocket_vm_golden -- --exact
```

宿主须显式授权 `network | crypto`（`0x108`）。WSS 还须按 B7 规则授权 `clock`（合计 `0x10a`）。握手、出站帧和接收时自动发送的回包都使用系统随机数。示例还使用参数和标准输出，WS 合计 `0x12c`，WSS 合计 `0x12e`。命令行使用 `xiao run --allow-crypto` 授权取熵。上面的受控测试通过 `RunOptions.capabilities` 授权。

```xiao
import std.websocket as ws
from std.args import argv

client = ws.connect(argv()[0], 3000)
try
    ws.send_text(client, "hello", 3000)
    text = ws.receive(client, 3000)
    print(text[0])
    print(len(text) - 1)
    ws.send_binary(client, [0, 255], 3000)
    data = ws.receive(client, 3000)
    print(data[0])
    print(data[2])
    ws.ping(client, [42], 3000)
    pong = ws.receive(client, 3000)
    print(pong[0])
    print(pong[1])
finally
    ws.close(client, 3000)
```

预期标准输出：

```text
1
5
2
255
10
42
```

## 接口和事件

| 调用 | 返回及效果 |
| --- | --- |
| `connect(str url, int timeout_ms)` | 返回本线程、本次运行独占的 `HttpClient`。例如 `ws://127.0.0.1:8080/echo` 或 `wss://api.example.com/echo`。`ws://` 允许经校验的 IP 或 ASCII 主机名，WSS 只允许 ASCII 主机名并校验证书，默认端口分别为 80 和 443，拒绝用户信息和片段。 |
| `send_text(HttpClient client, str text, int timeout_ms)` | 按 UTF-8 发送一条文本消息，返回 `none`。 |
| `send_binary(HttpClient client, [int] data, int timeout_ms)` | 发送一条二进制消息，字节为 0 到 255，返回 `none`。 |
| `ping(HttpClient client, [int] data, int timeout_ms)` | 发送最多 125 字节，不等待 Pong，返回 `none`。 |
| `receive(HttpClient client, int timeout_ms)` | 返回 `[int]`，第一个整数是操作码，其后是原始载荷字节。 |
| `close(HttpClient client, int timeout_ms)` | 发送状态 1000，等待对端 Close，最多 2 秒且不超过调用期限。清退后重复关闭返回 `none`。 |

`receive` 一次交付一个事件。`1` 是已校验的 UTF-8 文本，`2` 是二进制，`9` 是已自动回 Pong 的 Ping，`10` 是 Pong，`8` 是已应答并关闭的 Close（载荷为空，或以两字节大端状态码开头，后接 UTF-8 原因）。示例对端按固定顺序回应；其他对端可能在消息分片之间发送控制帧，应先检查操作码再读取载荷。没有后台读线程，等待事件时需调用 `receive`。

每次调用的 `timeout_ms` 为 1 到 30000，采用总期限，建连各阶段还有更短上限。WSS 从 TCP 建连成功起最多存活 30 秒，收发和新调用的期限都受剩余寿命约束。到期会中止等待。空闲句柄在下一次合法调用时返回 `HTTP_TIMEOUT` 并释放连接，之后重复关闭返回 `none`。

消息最多 128 KiB，单帧最多 64 KiB，单条消息最多 1024 个数据帧。发送时自动分片，接收时按消息重组。句柄不可与 HTTP 客户端互换、跨线程传递或重入，别名共享关闭状态。关闭握手在预算内先交换 WebSocket Close，再交换 TLS `close_notify`。

## 失败处理

用 `error_code` 读取错误身份。缺授权为 `X06-RUNTIME-026`，错误协议的句柄为 `X06-RUNTIME-002`，已关闭为 `X06-RUNTIME-025`。本地输入错误为 `HTTP_INVALID_INPUT`，超限为 `HTTP_LIMIT_EXCEEDED`。发送前的参数错误可修正后继续；握手或帧错误 `HTTP_PROTOCOL`、传输错误 `HTTP_IO_FAILED`、超时 `HTTP_TIMEOUT` 或取消后，不要在原连接重试。已发出的字节无法撤回。

模块提供客户端接口。回环 TLS 夹具使用独立测试信任根。协议限制见[兼容记录](../../DevDocs/26-websocket-compatibility.md)，可复跑的回环与原生证据见[加固记录](../../DevDocs/27-websocket-hardening.md)。
