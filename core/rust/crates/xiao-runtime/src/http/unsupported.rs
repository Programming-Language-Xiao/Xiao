//! 缺必需宿主接线的目标，统一在入口预检拒绝。

use std::sync::Arc;

use crate::operation_control::{Failure, Result};
use crate::time::TimeContext;

use super::{Error, Headers, Request, Run, capability};

/// 无 HTTP 宿主的目标保留统一的 client 类型签名。
pub(crate) struct HttpClient(());
/// 无 HTTP 宿主的目标保留统一的响应类型签名。
pub(crate) struct HttpResponse(());
/// 无 HTTP 宿主的目标保留统一的监听句柄。
pub(crate) struct HttpServer(());
/// 无 HTTP 宿主的目标保留统一的入站请求句柄。
pub(crate) struct HttpRequest(());
/// 只执行预检的空请求边界。
pub(crate) struct HttpRuntime;

/// 无活动宿主连接的停机令牌。
#[derive(Default)]
pub(crate) struct HttpDrain;

impl HttpDrain {
    /// 已经不存在需要排空的宿主资源。
    pub(crate) fn start(&self) {}

    /// 该目标无监听器需要等待清退。
    pub(crate) fn finish(&self) {}
}

impl HttpRuntime {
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

    /// 以平台错误拒绝复制响应头。
    pub(crate) fn response_headers<C>(
        &self,
        _: HttpResponse,
        run: Run<'_, C>,
    ) -> Result<Vec<(String, String)>, C> {
        unavailable(run)
    }

    /// 以平台错误拒绝复制响应正文。
    pub(crate) fn response_body<C>(&self, _: HttpResponse, run: Run<'_, C>) -> Result<Vec<u8>, C> {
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

    /// 没有正在运行的服务端交换。
    pub(crate) fn server_checkpoint<C>(&self, _: HttpRequest, run: Run<'_, C>) -> Result<(), C> {
        unavailable(run)
    }

    /// 没有可访问的请求方法。
    pub(crate) fn request_method<C>(&self, _: HttpRequest, run: Run<'_, C>) -> Result<String, C> {
        unavailable(run)
    }

    /// 没有可访问的原始 target。
    pub(crate) fn request_target<C>(&self, _: HttpRequest, run: Run<'_, C>) -> Result<String, C> {
        unavailable(run)
    }

    /// 没有可访问的解码路径。
    pub(crate) fn request_path<C>(&self, _: HttpRequest, run: Run<'_, C>) -> Result<String, C> {
        unavailable(run)
    }

    /// 没有可访问的请求头。
    pub(crate) fn request_headers<C>(&self, _: HttpRequest, run: Run<'_, C>) -> Result<Headers, C> {
        unavailable(run)
    }

    /// 没有可访问的请求正文。
    pub(crate) fn request_body<C>(&self, _: HttpRequest, run: Run<'_, C>) -> Result<Vec<u8>, C> {
        unavailable(run)
    }

    /// 先检查回复操作的网络能力。
    pub(crate) fn server_reply<C>(
        &self,
        _: HttpRequest,
        _: i64,
        _: &[(&str, &str)],
        _: &[u8],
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
fn unavailable<T, C>(run: Run<'_, C>) -> Result<T, C> {
    (run.checkpoint)().map_err(Failure::Interrupted)?;
    Err(Error::Platform.into())
}
