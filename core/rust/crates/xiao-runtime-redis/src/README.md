# Redis 静态组件源码

工程期 26DB.REDIS。`resp.rs` 验证命令和回复，`net.rs` 处理数值回环拨号与非阻塞收发，`connection.rs` 拥有 socket。
`request.rs` 管理连接、结果和所属请求，`dispatch.rs` 提供共享操作，`abi.rs` 校验原生值槽和启动授权。
