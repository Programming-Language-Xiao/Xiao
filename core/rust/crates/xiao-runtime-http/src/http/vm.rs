//! VM 和 C ABI 共用的 HTTP 值槽、请求边界和句柄所有权。

use std::any::Any;
use std::cell::RefCell;
use std::rc::{Rc, Weak};
use std::sync::Arc;
use std::time::Instant;

use xiao_intrinsics::{HttpOperation, ValueType};

use xiao_runtime::component_support::values::Result;
use xiao_runtime::component_support::{ComponentHandle, ObjectPayload};
use xiao_runtime::containers::ArrayHandle;
use xiao_runtime::time::TimeContext;
use xiao_runtime::{
    ObjectLayout, RuntimeCancellation, RuntimeError, RuntimeResult, RuntimeTypeTag, RuntimeValue,
    StringHandle,
};

use super::{
    BodyInput, HeaderInput, HttpClient, HttpDrain, HttpRequest, HttpResponse, HttpRuntime,
    HttpServer, Request, Run, WsAction,
};

/// HTTP 操作保留 Runtime 错误和调用方的中断身份。
pub use xiao_runtime::component_support::values::Failure;

/// 两种出站令牌共享本地标签，分派时严格区分协议。
#[derive(Clone, Copy)]
enum Token {
    Client(HttpClient),
    Websocket(HttpClient),
    Response(HttpResponse),
    Server(HttpServer),
    Request(HttpRequest),
}

/// 所有同代值共用的强引用载荷。
struct Slot {
    tag: RuntimeTypeTag,
    owner: Weak<HttpRuntime>,
    token: Option<Token>,
}

impl ObjectPayload for Slot {
    /// 返回该值槽的固定种类。
    fn type_tag(&self) -> RuntimeTypeTag {
        self.tag
    }

    /// 返回可恢复分配使用的对象布局。
    fn layout(&self) -> ObjectLayout {
        ObjectLayout::for_type::<Self>(self.tag)
    }

    /// 释放最后一个引用时归还尚存的内核资源。
    fn on_drop(&mut self) -> RuntimeResult<()> {
        let (Some(owner), Some(token)) = (self.owner.upgrade(), self.token.take()) else {
            return Ok(());
        };
        match token {
            Token::Client(client) | Token::Websocket(client) => owner.release_client(client),
            Token::Response(response) => owner.release_response(response)?,
            Token::Server(server) => owner.release_server(server),
            Token::Request(request) => owner.release_request(request),
        }
        Ok(())
    }

    /// 为入口取出私有令牌提供只读视图。
    fn as_any(&self) -> &dyn Any {
        self
    }

    /// 为发布阶段填充私有令牌提供可变视图。
    fn as_any_mut(&mut self) -> &mut dyn Any {
        self
    }
}

/// 单次 Runtime 请求的 HTTP 内核实例。值槽只保留指向它的弱引用。
#[derive(Clone)]
pub struct HttpContext(Rc<HttpRuntime>);

impl HttpContext {
    /// 在执行线程建立请求归属。
    #[must_use]
    pub fn new(clock: Arc<TimeContext>) -> Self {
        Self(Rc::new(HttpRuntime::new(
            clock,
            Arc::new(HttpDrain::default()),
        )))
    }

    /// 清退过期的活动服务端交换。调用方先检查根运行控制。
    pub fn check_handlers(&self) -> RuntimeResult<()> {
        self.0.check_handlers()
    }

    /// 按声明校验外层值槽，在同一内核和运行控制下完成操作。
    pub fn execute<C>(
        &self,
        operation: HttpOperation,
        args: &[&RuntimeValue],
        capabilities: u64,
        deadline: Option<Instant>,
        wake: Option<&RuntimeCancellation>,
        checkpoint: impl FnMut() -> std::result::Result<(), C>,
    ) -> Result<RuntimeValue, C> {
        self.execute_with_output(
            operation,
            args,
            capabilities,
            deadline,
            wake,
            checkpoint,
            None,
        )
    }

    /// 在内核提交之前替原生调用方预留 ABI 结果盒子。
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn execute_with_output<C>(
        &self,
        operation: HttpOperation,
        args: &[&RuntimeValue],
        capabilities: u64,
        deadline: Option<Instant>,
        wake: Option<&RuntimeCancellation>,
        mut checkpoint: impl FnMut() -> std::result::Result<(), C>,
        reserve_output: Option<&dyn Fn() -> RuntimeResult<()>>,
    ) -> Result<RuntimeValue, C> {
        let parameters = operation.parameters();
        if args.len() != parameters.len() {
            return Err(mismatch("HTTP 操作的必填参数").into());
        }
        let mut bound = [Argument::Unit; 6];
        for ((slot, value), &(_, expected)) in bound.iter_mut().zip(args).zip(parameters) {
            *slot = bind(value, expected)?;
        }
        let prepared = RefCell::new(None);
        let handle_tag = match operation {
            HttpOperation::HttpClientOpen | HttpOperation::WebsocketConnect => {
                Some(RuntimeTypeTag::HttpClient)
            }
            HttpOperation::HttpRequest | HttpOperation::HttpRequestTls => {
                Some(RuntimeTypeTag::HttpResponse)
            }
            HttpOperation::HttpServerListen => Some(RuntimeTypeTag::HttpServer),
            HttpOperation::HttpServerNext => Some(RuntimeTypeTag::HttpRequest),
            _ => None,
        };
        let prepare = || {
            if let Some(tag) = handle_tag {
                let slot = Slot {
                    tag,
                    owner: Rc::downgrade(&self.0),
                    token: None,
                };
                prepared.replace(Some(ComponentHandle::try_new(slot)?));
            }
            if let Some(reserve) = reserve_output {
                reserve()?;
            }
            Ok(())
        };
        // 在可能长时间等待的其它交换中，同样观察已交付请求的期限。
        let handlers = || self.check_handlers();
        let checks_other_exchanges = operation.module() == "stdlib.websocket"
            || matches!(
                operation,
                HttpOperation::HttpRequest
                    | HttpOperation::HttpRequestTls
                    | HttpOperation::HttpServerNext
            );
        let run = Run {
            checkpoint: &mut checkpoint,
            deadline,
            wake,
            prepare: Some(&prepare),
            handlers: checks_other_exchanges.then_some(&handlers as &dyn Fn() -> RuntimeResult<()>),
        };
        match self.dispatch(operation, &bound[..args.len()], capabilities, run)? {
            Output::Value(value) => Ok(value),
            Output::Handle(token) => {
                let handle = prepared.into_inner().expect("内核在登记前已预留返回槽");
                handle.with_payload_mut(|slot: &mut Slot| slot.token = Some(token))?;
                Ok(match token {
                    Token::Client(_) | Token::Websocket(_) => RuntimeValue::HttpClient(handle),
                    Token::Response(_) => RuntimeValue::HttpResponse(handle),
                    Token::Server(_) => RuntimeValue::HttpServer(handle),
                    Token::Request(_) => RuntimeValue::HttpRequest(handle),
                })
            }
        }
    }

    /// 只借读已经过外层验证的参数，保持内核的预检顺序。
    fn dispatch<C>(
        &self,
        op: HttpOperation,
        args: &[Argument<'_>],
        mask: u64,
        run: Run<'_, C>,
    ) -> Result<Output, C> {
        use Argument::{Array, Handle, Int, Str};
        use Token::{Client, Request as Incoming, Response, Server, Websocket};
        use xiao_intrinsics::HttpOperation::*;

        let runtime = &self.0;
        let value = match (op, args) {
            (WebsocketConnect, [Str(url), Int(ms)]) => {
                let client = url.with_str(|url| runtime.ws_connect(url, *ms, mask, run))??;
                return Ok(Output::Handle(Websocket(client)));
            }
            (WebsocketSendText, [Handle(Websocket(client)), Str(text), Int(ms)]) => {
                text.with_str(|s| runtime.ws_call(*client, WsAction::Text(s), *ms, mask, run))??
            }
            (
                WebsocketSendBinary | WebsocketPing,
                [Handle(Websocket(client)), Array(bytes), Int(ms)],
            ) => bytes.with_elements(|values| {
                let body = BodyInput::Values(values);
                let action = if op == WebsocketPing {
                    WsAction::Ping(body)
                } else {
                    WsAction::Binary(body)
                };
                runtime.ws_call(*client, action, *ms, mask, run)
            })??,
            (WebsocketReceive | WebsocketClose, [Handle(Websocket(client)), Int(ms)]) => {
                let action = if op == WebsocketClose {
                    WsAction::Close
                } else {
                    WsAction::Receive
                };
                runtime.ws_call(*client, action, *ms, mask, run)?
            }
            (HttpClientOpen, []) => {
                return runtime
                    .client_open(run)
                    .map(|client| Output::Handle(Client(client)));
            }
            (
                HttpRequest | HttpRequestTls,
                [
                    Handle(Client(client)),
                    Str(method),
                    Str(url),
                    Array(headers),
                    Array(body),
                    Int(timeout_ms),
                ],
            ) => {
                let response = method.with_str(|method| {
                    url.with_str(|url| {
                        headers.with_elements(|headers| {
                            body.with_elements(|body| {
                                let input = Request {
                                    method,
                                    url,
                                    headers: HeaderInput::Values(headers),
                                    body: BodyInput::Values(body),
                                    timeout_ms: *timeout_ms,
                                };
                                if op == HttpRequestTls {
                                    runtime.request_tls(*client, input, mask, run)
                                } else {
                                    runtime.request(*client, input, mask, run)
                                }
                            })?
                        })?
                    })?
                })??;
                return Ok(Output::Handle(Response(response)));
            }
            (HttpClientClose, [Handle(Client(client))]) => {
                runtime.client_close(*client, mask, run)?;
                RuntimeValue::None
            }
            (HttpResponseStatus, [Handle(Response(response))]) => {
                RuntimeValue::Int(i64::from(runtime.response_status(*response, run)?))
            }
            (HttpResponseHeaders | HttpResponseBody, [Handle(Response(response))]) => {
                runtime.response_value(*response, op, run)?
            }
            (HttpResponseClose, [Handle(Response(response))]) => {
                runtime.response_close(*response, run)?;
                RuntimeValue::None
            }
            (HttpServerListen, [Str(address), Int(port)]) => {
                let server = address
                    .with_str(|address| runtime.server_listen(address, *port, mask, run))??;
                return Ok(Output::Handle(Server(server)));
            }
            (HttpServerPort, [Handle(Server(server))]) => {
                RuntimeValue::Int(i64::from(runtime.server_port(*server, run)?))
            }
            (HttpServerNext, [Handle(Server(server)), Int(timeout_ms)]) => {
                let request = runtime.server_next(*server, *timeout_ms, mask, run)?;
                return Ok(Output::Handle(Incoming(request)));
            }
            (
                HttpRequestMethod | HttpRequestTarget | HttpRequestPath | HttpRequestHeaders
                | HttpRequestBody,
                [Handle(Incoming(request))],
            ) => runtime.request_value(*request, op, run)?,
            (
                HttpServerReply,
                [
                    Handle(Incoming(request)),
                    Int(status),
                    Array(headers),
                    Array(body),
                ],
            ) => {
                headers.with_elements(|headers| {
                    body.with_elements(|body| {
                        runtime.reply(
                            *request,
                            *status,
                            HeaderInput::Values(headers),
                            BodyInput::Values(body),
                            mask,
                            run,
                        )
                    })?
                })??;
                RuntimeValue::None
            }
            (HttpServerDiscard, [Handle(Incoming(request))]) => {
                runtime.server_discard(*request, mask, run)?;
                RuntimeValue::None
            }
            (HttpServerClose, [Handle(Server(server))]) => {
                runtime.server_close(*server, mask, run)?;
                RuntimeValue::None
            }
            _ => return Err(mismatch("HTTP 操作的必填参数").into()),
        };
        Ok(Output::Value(value))
    }
}

/// 值槽绑定只检查外层，嵌套数组在语义预检中检查。
#[derive(Clone, Copy)]
enum Argument<'a> {
    Unit,
    Int(i64),
    Str(&'a StringHandle),
    Array(&'a ArrayHandle),
    Handle(Token),
}

/// 已提交的用户值或待填写到预留槽的令牌。
enum Output {
    Value(RuntimeValue),
    Handle(Token),
}

/// 从外层值槽借读精确类型。
fn bind(value: &RuntimeValue, expected: ValueType) -> RuntimeResult<Argument<'_>> {
    let (handle, tag) = match (value, expected) {
        (RuntimeValue::Int(value), ValueType::Int) => return Ok(Argument::Int(*value)),
        (RuntimeValue::Str(value), ValueType::Str) => return Ok(Argument::Str(value)),
        (RuntimeValue::Array(value), ValueType::StrArrayArray | ValueType::IntArray) => {
            return Ok(Argument::Array(value));
        }
        (RuntimeValue::HttpClient(handle), ValueType::HttpClient) => {
            (handle, RuntimeTypeTag::HttpClient)
        }
        (RuntimeValue::HttpResponse(handle), ValueType::HttpResponse) => {
            (handle, RuntimeTypeTag::HttpResponse)
        }
        (RuntimeValue::HttpServer(handle), ValueType::HttpServer) => {
            (handle, RuntimeTypeTag::HttpServer)
        }
        (RuntimeValue::HttpRequest(handle), ValueType::HttpRequest) => {
            (handle, RuntimeTypeTag::HttpRequest)
        }
        _ => return Err(mismatch("HTTP 参数类型")),
    };
    let token = handle.with_payload(tag, |slot: &Slot| slot.token)?;
    token
        .map(Argument::Handle)
        .ok_or_else(RuntimeError::resource_closed)
}

/// 以固定诊断报告外层槽形状错误。
fn mismatch(expected: &str) -> RuntimeError {
    RuntimeError::type_mismatch(expected, "实参槽")
}
