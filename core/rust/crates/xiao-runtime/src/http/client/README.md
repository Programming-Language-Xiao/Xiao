# HTTP 客户端实现

## 职责

- `dns.rs` 在调用线程轮询 c-ares，`transport.rs` 按 B7 的握手、收发和关闭顺序推进 TLS。
- `pool.rs` 管理空闲连接，`mod.rs` 管理出站所有权和一次提交。
- 上级目录的 `protocol.rs`、`framing.rs`、`budget.rs`、`host.rs` 和 `limits.rs` 供客户端和服务端共用。 [Runtime HTTP 内核](../README.md)

## 工程期

B8-1 使用 Windows MSVC x64、Linux GNU x64 和 Darwin ARM64 的宿主接线。`tests/` 提供回环 DNS 和 TLS 对端，测试入口位于 `tests.rs`。
