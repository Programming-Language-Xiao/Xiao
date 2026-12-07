//! 缺必需宿主接线的目标，统一在入口预检拒绝。

use std::sync::Arc;

use crate::operation_control::{Failure, Result};
use crate::time::TimeContext;

use super::{Error, Request, Run, capability};

/// 无 HTTP 宿主的目标保留统一的 client 类型签名。
pub(crate) struct HttpClient(());
/// 无 HTTP 宿主的目标保留统一的响应类型签名。
pub(crate) struct HttpResponse(());
/// 只执行预检的空请求边界。
pub(crate) struct HttpRuntime;

/// 无活动宿主连接的停机令牌。
#[derive(Default)]
pub(crate) struct HttpDrain;

impl HttpDrain {
    /// 已经不存在需要排空的宿主资源。
    pub(crate) fn start(&self) {}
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
}

/// 在入口的运行检查点后交付固定平台错误。
fn unavailable<T, C>(run: Run<'_, C>) -> Result<T, C> {
    (run.checkpoint)().map_err(Failure::Interrupted)?;
    Err(Error::Platform.into())
}
