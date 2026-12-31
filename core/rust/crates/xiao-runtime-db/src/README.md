# 数据库共享实现

工程期 27-DB-HOST，接口为 Runtime 内部契约。

`lib.rs` 管理 SQL 值、参数槽和快照，`admission.rs` 管理授权和期限，`host.rs` 记录请求、进程和物理连接额度，`pool.rs` 管理 FIFO 借用与清退，`limits.rs` 提供输入、结果和检查点上限，`error.rs` 映射固定的错误身份。
