# Xiao PostgreSQL Runtime

工程期 26。此 crate 是 PostgreSQL 3.0 首版同步垂直切片：B7 TLS、SCRAM-SHA-256、扩展查询、受限参数绑定、事务和有界物化结果。
VM 与 native C ABI 共用同一会话内核；配置由宿主线程作用域显式注入，Xiao 源码只传 profile 别名。

首版不提供池、DNS、COPY、通知、流式结果、decimal 原生绑定、CancelRequest 或自动重试。未通过同步点的连接直接废弃。

