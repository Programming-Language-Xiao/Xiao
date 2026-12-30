# WebSocket 客户端内核

工程期：26-WEBSOCKET，独立的明文客户端扩展。`mod.rs` 负责握手串行、所有权、预算与回收；`handshake.rs` 只处理 Upgrade；`frames.rs` 实现掩码、分片重组、控制帧和关闭。复用父模块的有界 DNS 和宿主等待，升级后的 TCP 不进入 HTTP 池。回环测试在 `../tests/websocket.rs`。
