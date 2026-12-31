# SQLite 组件源码

工程期 26.P1 与 27-DB-HOST。

`lib.rs` 检查归属、授权、操作预算和交付，`abi.rs` 提供独立输出槽。`pool.rs` 提供 Rust 宿主的命名池和代理，`resources.rs` 将直连与租约统一接到事务、语句和结果调用。`path.rs` 预检可信目录并核对文件身份，`backend.rs` 管理 SQLite 会话与查询物化。`tests.rs` 使用私有内存和进程独占临时目录验证真实 SQLite 行为。
