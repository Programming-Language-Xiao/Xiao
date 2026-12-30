# PostgreSQL Runtime 源码

工程期 26。`transport.rs` 负责数值 peer、SSLRequest、B7 TLS 和有界非阻塞 I/O；`auth.rs` 负责启动与 SCRAM；`wire.rs` 负责帧和 ReadyForQuery；
`query.rs` 负责扩展查询与类型；`session.rs`、`context.rs`、`abi.rs` 负责状态、请求句柄和 native 边界。这里不放宿主配置或发布证书。

