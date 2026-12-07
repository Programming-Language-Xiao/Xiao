# HTTP 客户端实现

## 职责

- `protocol.rs` 校验目标、方法、字段并预检定长发送。`framing.rs` 以 httparse 取得入站语法与偏移，按冻结规则判定消息边界和物化响应。
- `budget.rs` 持有总期限、阶段期限、读写进度和保留 B3 中断身份的检查点。`host.rs` 封装数值套接字和回环唤醒，`dns.rs` 在调用线程轮询 c-ares。
- `transport.rs` 调用 B7 TLS，按握手、收发和关闭顺序推进。`limits.rs`、`pool.rs` 管理进程额度、固定速率窗和空闲连接，`mod.rs` 管理请求归属及一次提交。

## 工程期

B8-1 使用 Windows MSVC x64、Linux GNU x64 和 Darwin ARM64 的宿主接线。`tests/` 提供回环 DNS 和 TLS 对端，测试入口位于 `tests.rs`。
