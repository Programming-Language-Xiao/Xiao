//! 单节点 RESP2 静态组件。VM 与原生调用共用同一请求上下文。

mod abi;
mod connection;
mod dispatch;
mod net;
mod request;
mod resp;

pub use dispatch::RedisContext;

pub use xiao_runtime::component_support::values::Failure;
