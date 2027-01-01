# Xiao Redis Runtime

工程期 27-DB-REDIS-REAL。这个静态组件提供单节点 DB0、RESP2 命令白名单、共享请求账本和独立物化结果。
Rust 宿主可用 `RedisContext::for_request` 注册具名池，通过 `RedisProfile` 绑定 TLS 名称、固定 TCP peer 和可撤销的 AUTH 凭据来源。现有 `connect_local` 入口接受 IPv4/IPv6 固定回环。VM 和 C ABI 使用同一个调度层。驱动器以 `db-redis` feature 显式启用组件。原生链接在核心 Runtime 旁的 `redis/` 或 Cargo 同目录产物中查找组件归档，嵌入宿主也可通过 `Toolchain::with_runtime_redis_library` 指定路径。

[构建与验证](../../../../docs/DevDocs/26-db-redis-impl.md)
