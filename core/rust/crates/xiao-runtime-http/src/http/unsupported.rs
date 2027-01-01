//! 缺必需宿主接线的目标，统一在入口预检拒绝。

use std::sync::Arc;

use xiao_runtime::component_support::values::Result;
use xiao_runtime::time::TimeContext;

use super::{BodyInput, Error, HeaderInput, Request, Run, capability, checkpoint};
use xiao_intrinsics::HttpOperation;
use xiao_runtime::{RuntimeResult, RuntimeValue};

/// 无 HTTP 宿主的目标保留统一的 client 类型签名。
#[derive(Clone, Copy)]
pub(crate) struct HttpClient(std::convert::Infallible);
/// 无 HTTP 宿主的目标保留统一的响应类型签名。
#[derive(Clone, Copy)]
pub(crate) struct HttpResponse(std::convert::Infallible);
/// 无 HTTP 宿主的目标保留统一的监听句柄。
#[derive(Clone, Copy)]
pub(crate) struct HttpServer(std::convert::Infallible);
/// 无 HTTP 宿主的目标保留统一的入站请求句柄。
#[derive(Clone, Copy)]
pub(crate) struct HttpRequest(std::convert::Infallible);
/// 只执行预检的空请求边界。
pub(crate) struct HttpRuntime;

/// 无活动宿主连接的停机令牌。
#[derive(Default)]
pub(crate) struct HttpDrain;

impl HttpDrain {}

impl HttpRuntime {
    /// 在不具备 B8 宿主的目标同样先检查授权和根控制。
    pub(crate) fn ws_connect<C>(
        &self,
        url: &str,
        _: i64,
        mask: u64,
        mut run: Run<'_, C>,
    ) -> Result<HttpClient, C> {
        let required = if url.strip_prefix("wss://").is_some() {
            xiao_intrinsics::Capability::NetworkClockAndCrypto
        } else {
            xiao_intrinsics::Capability::NetworkAndCrypto
        };
        xiao_runtime::component_support::values::require_capability(mask, required)?;
        checkpoint(&mut run)?;
        Err(Error::Platform.into())
    }

    /// 不支持的目标不会产生出站令牌。
    pub(crate) fn ws_call<C>(
        &self,
        client: HttpClient,
        _: super::WsAction<'_>,
        _: i64,
        _: u64,
        _: Run<'_, C>,
    ) -> Result<RuntimeValue, C> {
        match client.0 {}
    }

    /// 创建未持有 HTTP 资源的请求上下文。
    pub(crate) fn new(_: Arc<TimeContext>, _: Arc<HttpDrain>) -> Self {
        Self
    }

    /// 在平台预检拒绝分配 client。
    pub(crate) fn client_open<C>(&self, run: Run<'_, C>) -> Result<HttpClient, C> {
        unavailable(run)
    }

    /// 先检查 network 再报告未接线的目标。
    pub(crate) fn request<C>(
        &self,
        _: HttpClient,
        _: Request<'_>,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<HttpResponse, C> {
        capability(mask, false)?;
        unavailable(run)
    }

    /// 按 network、clock、crypto 顺序检查，再报告平台错误。
    pub(crate) fn request_tls<C>(
        &self,
        _: HttpClient,
        _: Request<'_>,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<HttpResponse, C> {
        capability(mask, true)?;
        unavailable(run)
    }

    /// 保留关闭入口的网络能力顺序。
    pub(crate) fn client_close<C>(
        &self,
        _: HttpClient,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        capability(mask, false)?;
        unavailable(run)
    }

    /// 以平台错误拒绝响应状态访问。
    pub(crate) fn response_status<C>(&self, _: HttpResponse, run: Run<'_, C>) -> Result<u16, C> {
        unavailable(run)
    }

    /// 该平台没有可读取的响应字段。
    pub(super) fn response_value<C>(
        &self,
        _: HttpResponse,
        _: HttpOperation,
        run: Run<'_, C>,
    ) -> Result<RuntimeValue, C> {
        unavailable(run)
    }

    /// 以平台错误拒绝消费响应。
    pub(crate) fn response_close<C>(&self, _: HttpResponse, run: Run<'_, C>) -> Result<(), C> {
        unavailable(run)
    }

    /// 网络能力通过后在创建描述符前拒绝未接线的平台。
    pub(crate) fn server_listen<C>(
        &self,
        _: &str,
        _: i64,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<HttpServer, C> {
        capability(mask, false)?;
        unavailable(run)
    }

    /// 没有可读的监听端口。
    pub(crate) fn server_port<C>(&self, _: HttpServer, run: Run<'_, C>) -> Result<u16, C> {
        unavailable(run)
    }

    /// 在能力检查后拒绝未接线的接入入口。
    pub(crate) fn server_next<C>(
        &self,
        _: HttpServer,
        _: i64,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<HttpRequest, C> {
        capability(mask, false)?;
        unavailable(run)
    }

    /// 该平台没有可读取的请求字段。
    pub(super) fn request_value<C>(
        &self,
        _: HttpRequest,
        _: HttpOperation,
        run: Run<'_, C>,
    ) -> Result<RuntimeValue, C> {
        unavailable(run)
    }

    pub(crate) fn check_handlers(&self) -> RuntimeResult<()> {
        Ok(())
    }

    pub(super) fn release_client(&self, _: HttpClient) {}
    pub(super) fn release_response(&self, _: HttpResponse) -> RuntimeResult<()> {
        Ok(())
    }
    pub(super) fn release_server(&self, _: HttpServer) {}
    pub(super) fn release_request(&self, _: HttpRequest) {}

    /// 先检查回复操作的网络能力。
    pub(crate) fn reply<C>(
        &self,
        _: HttpRequest,
        _: i64,
        _: HeaderInput<'_>,
        _: BodyInput<'_>,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        capability(mask, false)?;
        unavailable(run)
    }

    /// 先检查丢弃入口的网络能力。
    pub(crate) fn server_discard<C>(
        &self,
        _: HttpRequest,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        capability(mask, false)?;
        unavailable(run)
    }

    /// 先检查关闭入口的网络能力。
    pub(crate) fn server_close<C>(
        &self,
        _: HttpServer,
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<(), C> {
        capability(mask, false)?;
        unavailable(run)
    }
}

/// 在入口的运行检查点后交付固定平台错误。
fn unavailable<T, C>(mut run: Run<'_, C>) -> Result<T, C> {
    checkpoint(&mut run)?;
    Err(Error::Platform.into())
}
