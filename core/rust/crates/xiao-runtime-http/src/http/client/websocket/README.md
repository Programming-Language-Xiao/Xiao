# WebSocket 客户端内核

工程期：26-WEBSOCKET / 27-WS-WSS，独立的 WebSocket 客户端扩展。`mod.rs` 负责握手串行、所有权、预算、TLS 会话寿命与回收；`handshake.rs` 只处理复用 B7 流的 Upgrade；`frames.rs` 实现掩码、分片重组、控制帧和关闭。WSS 不引入第二 TLS 栈，复用父模块的固定根、SNI、ALPN、可取消 DNS 和宿主等待，升级后的 TCP/TLS 流不进入 HTTP 池。回环测试在 `../tests/websocket.rs`，测试根只在测试配置中加载。
