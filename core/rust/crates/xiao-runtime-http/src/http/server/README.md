# HTTP 服务端内核

## 职责

- `mod.rs` 在 Runtime 所属线程拉取完整请求。请求句柄持有一次回复权，访问器返回有界副本。回复通过共享发送预检后生成唯一长度字段和 `Connection: close`。
- `receive.rs` 在每条接入连接上保存原调用绝对期限、首字节期限，以及头和正文阶段的期限和进度窗。完整请求直接移交给调用方。
- `socket.rs` 管理监听描述符和固定接入槽。受控宿主通过 `HttpDrain::start` 停止接纳并取消未分派连接，通过 `HttpDrain::finish` 在宿主调用线程回收未完成交换。执行入口可用 `server_checkpoint` 检查已交付请求的期限和运行控制。

## 工程期

B8-2 的接口在 Runtime 内部使用。空地址监听 IPv4 回环，IPv6 回环用数值地址显式绑定。验收入口 `http::server::tests::b8_2_http_server` 使用本地回环。 [B8-2 回执](../../../../../../../docs/DevDocs/assets/20o-b8/entry-20261207-b8-2/README.md)
