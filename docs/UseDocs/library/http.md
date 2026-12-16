---
id: library.http
title: 用 HTTP 客户端和服务端交换字节
status: verified
audience: learner
module: stdlib.http
stage: 20O-B8
version: "0.1.0"
---

# 用 HTTP 客户端和服务端交换字节

本页是 B8-0 教程草案，接口和 Runtime ABI 1.25 / 标准库接口 1 待中枢签收。产品经过验收后，官方库可通过 `std.http` 直接导入，也可使用等价的 `stdlib.http`。三个完整示例的输出均为 UTF-8、LF，stderr 为空，退出 0。 [接口、错误和资源表](../../DevDocs/20o-b8-0-freeze.md)

## 客户端

先启动当前用例独占的回环 HTTP 夹具。将夹具给出的 `http://127.0.0.1:<port>/hello` 作为程序的第一个参数，再运行示例。夹具仅返回状态 200 和正文 `ok` 的两个字节。运行掩码 `0x02c` 授权网络、读取参数和标准输出。打印状态和长度可以避免把响应正文直接带入日志。 [夹具合同](../../DevDocs/assets/20o-b8/entry-20261207-b8-0/tutorials/fixtures.json)

<!-- client-source -->
```xiao
import std.http as http
from std.args import argv

client = http.client_open()
try
    response = http.request(client, "GET", argv()[0], [], [], 5000)
    try
        print(http.response_status(response))
        print(len(http.response_body(response)))
    finally
        http.response_close(response)
finally
    http.client_close(client)
```

<!-- client-stdout -->
```text
200
2
```

HTTPS 示例把夹具 URL 换成 `https://server.xiao.test:<port>/hello`。夹具将这个名称仅解析到本次回环服务，协商 TLS 1.3 和 `http/1.1`，返回状态 200 及正文 `secure` 的六个字节。测试构建沿 B7 的认证路径装入固定 CA 和时间。生产构建采用随 B7 发布锁定的 Mozilla 根。HTTPS 掩码 `0x12e` 额外授予时钟和密码学熵。 [测试证书与名称](../../DevDocs/assets/20o-b8/entry-20261207-b8-0/tutorials/fixtures.json)

<!-- client-tls-source -->
```xiao
import std.http as http
from std.args import argv

client = http.client_open()
try
    response = http.request_tls(client, "GET", argv()[0], [], [], 5000)
    try
        print(http.response_status(response))
        print(len(http.response_body(response)))
    finally
        http.response_close(response)
finally
    http.client_close(client)
```

<!-- client-tls-stdout -->
```text
200
6
```

复用 `client_open` 创建的客户句柄，可在完成一次请求后发起下一次。头部使用二元字符串数组 `[[name, value]]`，正文用 0～255 的整数数组。两种 request 入口都需要显式传入方法、URL、头、正文和毫秒期限。成功后可读取状态、头和完整正文，`response_close` 归还响应额度，`client_close` 清退连接。超时、取消和协议错误下连接自动清理。3xx 是完整返回，调用方决定是否读取 Location。应用若接收任意用户 URL，须先验证目的端授权，再把经授权的目标交给库。

## 服务端

把以下程序交给隔离的本地驱动。它绑定 `127.0.0.1`，由系统选择端口。产品测试夹具从受控监听确认取实际端口，再发一次 `GET /hello`，检查 200 和 `ok`。需要主动查询实际端口时可调用 `server_port(server)`。掩码 `0x028` 授权网络和标准输出。 [夹具合同](../../DevDocs/assets/20o-b8/entry-20261207-b8-0/tutorials/fixtures.json)

<!-- server-source -->
```xiao
import std.http as http

def matches_hello(str method, str path) -> bool
    return method == "GET" and path == "/hello"

server = http.server_listen("", 0)
try
    request = http.server_next(server, 10000)
    try
        if matches_hello(http.request_method(request), http.request_path(request))
            http.server_reply(request, 200, [["content-type", "text/plain"]], [111, 107])
            print("served /hello")
        else
            http.server_reply(request, 404, [], [])
            print("route missing")
    finally
        http.server_discard(request)
finally
    http.server_close(server)
```

<!-- server-stdout -->
```text
served /hello
```

`server_next` 交付完整的请求与一次回复权。按原始方法和解码后的路径匹配路由。用 `request_target` 读取含原始查询的 target，用 `request_headers` / `request_body` 读取副本。每个连接只接收一条请求。`server_reply` 发送响应并消费请求，`server_discard` 可用于放弃或在 finally 中幂等收尾。`server_close` 停止监听并清退资源。公开监听需要明确指定数值 IP，并安排应用访问控制。首批 server 使用明文 HTTP，TLS 服务端在 B7 另批冻结。

## 排查错误与限制

| 稳定错误码 | 排查方式 |
| --- | --- |
| `X06-RUNTIME-026` | 根据入口核对网络、时钟、取熵和输出授权。 |
| `HTTP_INVALID_INPUT` | 检查入口 scheme、白名单方法、保留字段、状态码和字节数组。 |
| `HTTP_PROTOCOL`、`HTTP_UNSUPPORTED` | 检查隔离对端是否采用 HTTP/1.1、唯一长度和本批支持的方法。 |
| `HTTP_TIMEOUT` | 查看总期限、慢速读写与驱动器提供的根期限。重发前先确认应用操作的状态。 |
| `HTTP_ADDRESS_IN_USE` | 选未占用的回环端口，或使用端口 0。 |
| `HTTP_TLS_FAILED` | 在夹具内核对名字、根、有效期和 ALPN。生产环境继续使用 B7 校验。 |
| `HTTP_LIMIT_EXCEEDED`、`HTTP_RATE_LIMITED` | 头连起始行至多 16 KiB，每条正文至多 256 KiB。等待额度归还，缩小单次请求，检查每源及全局连接配额。 |

后续版本如新增协议、流式交付或改动错误身份，沿标准库兼容策略登记。三份源码及黄金将进入三平台的 VM、受控原生 O0/O3 门禁。当前草案供 B8-0 签收。 [版本与完整错误表](../../DevDocs/20o-b8-0-freeze.md)


## CLI crypto 授权

运行包含 TLS 操作的源码：`xiao run main.xiao --allow-crypto`；原生 HTTPS 程序：
`xiao build main.xiao -o client --allow-crypto`，再按示例传入 URL。
该选项显式增加 crypto 位 `0x100`，不包含环境访问；未授权仍拒绝。
证书信任、DNS 名称和 TLS 版本规则保持不变。测试根只存在于隔离夹具，不进入生产默认根。
见 [CLI 能力边界](../tooling/cli/shell.md#显式-crypto-授权) 与
[原生构建](../tooling/cli/build.md)。
