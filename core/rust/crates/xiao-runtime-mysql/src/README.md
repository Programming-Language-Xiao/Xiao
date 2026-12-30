# MySQL 组件源码

工程期 26，draft。`profile.rs` 约束单次宿主入口。`wire.rs` 持有 TCP 与 B7 TLS 会话。`auth.rs` 校验握手和认证，`sql.rs` 接纳受限语法，`codec.rs` 处理二进制包和静态错误映射。`session.rs` 维护物理会话与事务，`context.rs` 管理请求内代际、绑定和结果，`abi.rs` 提供借读槽。`fixture.rs` 是独立测试对端，`tests.rs` 覆盖运行内核与原生槽。
