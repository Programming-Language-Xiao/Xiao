# Redis 静态组件源码

工程期 27-DB-REDIS-REAL。`resp.rs` 验证命令和回复，`net.rs` 处理数值拨号与非阻塞收发，`transport.rs` 适配 B7 TLS，`connection.rs` 管理物理会话和终态确认。
`profile.rs` 绑定宿主目标与凭据代次，`pool.rs` 接入公共 FIFO 与 drain，`request.rs` 管理线程内连接和结果句柄。`dispatch.rs` 提供共享操作，`abi.rs` 校验原生值槽和启动授权。`real_tests.rs` 通过服务夹具验证实际 Redis。
