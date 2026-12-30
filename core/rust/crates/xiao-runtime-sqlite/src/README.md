# SQLite 组件源码

工程期 26.P1。`lib.rs` 检查归属、授权、操作预算和交付；`abi.rs` 提供独立输出槽；`resources.rs` 管理连接、事务、语句和结果；`path.rs` 做普通宿主路径预检；`backend.rs` 实现 SQLite 打开、授权、参数绑定与物化。`tests.rs` 只用私有内存、进程独占临时目录和本机库。
