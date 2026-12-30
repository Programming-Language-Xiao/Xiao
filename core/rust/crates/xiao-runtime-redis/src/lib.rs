//! 单节点 RESP2 静态组件。VM 与原生调用共用同一请求上下文。

/// 原生 ABI 的借用参数、请求授权和结果槽入口。
mod abi;
/// 单节点连接的所有权和单次 RESP2 命令交换。
mod connection;
/// VM 和原生入口共用的请求级操作派发。
mod dispatch;
/// 支持取消和绝对截止时间的非阻塞 TCP 访问。
mod net;
/// 请求持有的连接与结果句柄、配额和生命周期。
mod request;
/// 受限 Redis 命令的 RESP2 编码与响应解码。
mod resp;

/// VM 和原生调用共用的 Redis 请求上下文，持有该请求的连接和结果。
pub use dispatch::RedisContext;

/// 操作失败类型，区分运行时诊断与宿主中断。
pub use xiao_runtime::component_support::values::Failure;
