# WebSocket 客户端

阶段 26-WEBSOCKET，状态 `draft`。`std.websocket` 和 `stdlib.websocket` 共用规范身份 `stdlib.websocket`。接口版本 1，[源码](websocket.xiao)提供 `connect`、`send_text`、`send_binary`、`ping`、`receive` 和 `close`。仅 `ws://`；需要 `network | crypto`。`HttpClient` 是本地槽的静态类型，HTTP 与 WebSocket 令牌不可混用。

[使用教程与黄金输出](../docs/UseDocs/library/websocket.md) · [依赖、ABI 与验证边界](../docs/DevDocs/26-websocket-compatibility.md)
