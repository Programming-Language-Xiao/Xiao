# Xiao Redis Runtime

工程期 26DB.REDIS。这个静态组件提供固定回环目标的单节点 RESP2、命令白名单和请求内物化结果。
VM 和 C ABI 使用同一个调度层。驱动器以 `db-redis` feature 显式启用组件。原生链接在核心 Runtime 旁的 `redis/` 或 Cargo 同目录产物中查找组件归档，嵌入宿主也可通过 `Toolchain::with_runtime_redis_library` 指定路径。

[构建与验证](../../../../docs/DevDocs/26-db-redis-impl.md)
