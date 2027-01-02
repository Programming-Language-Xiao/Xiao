//! 绑定数据调用参数，并将 VM 检查点交给共享的 Runtime 实现。

use super::{BoundArgument, Carrier, Fault, Vm, VmEventSink, attach_fault_span};
use xiao_intrinsics::{DataOperation, ValueType, VmBinding};
use xiao_runtime::{RuntimeError, RuntimeValue, data_intrinsics::Failure};

impl<C: Carrier, S: VmEventSink> Vm<'_, C, S> {
    /// Obtain the shared DB quota identity also inherited by child VMs.
    #[cfg(any(
        feature = "db-sqlite",
        feature = "db-mysql",
        feature = "db-redis",
        feature = "db-postgres"
    ))]
    pub(super) fn db_request(&mut self) -> Result<super::DbRequest, Fault> {
        if let Some(request) = &self.db_request {
            return Ok(request.clone());
        }
        let request = super::DbHost::global()
            .request(self.capabilities)
            .map_err(|error| Fault::Error(error.into()))?;
        self.db_request = Some(request.clone());
        Ok(request)
    }

    /// 以必填参数的声明顺序借读值，保留错误和根中断的原始身份。
    pub(super) fn execute_data(
        &mut self,
        binding: VmBinding,
        arguments: &[BoundArgument],
        span: xiao_ir::IrSpan,
    ) -> Result<Option<RuntimeValue>, Fault> {
        let result = (|| {
            let mismatch = || {
                Fault::Error(RuntimeError::type_mismatch(
                    "值槽操作的必填参数",
                    "调用形态",
                ))
            };
            let (module, parameters) = match binding {
                VmBinding::Data(operation) => (operation.module(), operation.parameters()),
                VmBinding::Crypto(operation) => (operation.module(), operation.parameters()),
                VmBinding::Http(operation) => (operation.module(), operation.parameters()),
                VmBinding::Sqlite(operation) => (operation.module(), operation.parameters()),
                VmBinding::Postgres(operation) => (operation.module(), operation.parameters()),
                VmBinding::Redis(operation) => (operation.module(), operation.parameters()),
                VmBinding::Mysql(operation) => (operation.module(), operation.parameters()),
                _ => unreachable!("值槽分派"),
            };
            if matches!(
                binding,
                VmBinding::Crypto(_)
                    | VmBinding::Http(_)
                    | VmBinding::Sqlite(_)
                    | VmBinding::Postgres(_)
                    | VmBinding::Redis(_)
                    | VmBinding::Mysql(_)
            ) && self.current_module != module
            {
                return Err(mismatch());
            }
            let values = bind_slots(parameters, arguments).ok_or_else(mismatch)?;
            let values = &values[..parameters.len()];
            match binding {
                VmBinding::Data(operation) => self.invoke_data(operation, values),
                VmBinding::Crypto(operation) => {
                    let request = std::rc::Rc::clone(
                        self.crypto_request.get_or_insert_with(Default::default),
                    );
                    request
                        .execute(
                            operation,
                            values,
                            self.capabilities,
                            self.clock.clone(),
                            || self.host_checkpoint(),
                        )
                        .map(Some)
                        .map_err(|error| match error {
                            xiao_runtime::crypto_intrinsics::Failure::Runtime(error) => {
                                Fault::Error(error)
                            }
                            xiao_runtime::crypto_intrinsics::Failure::Interrupted(control) => {
                                control
                            }
                        })
                }
                VmBinding::Http(operation) => self.invoke_http(operation, values),
                #[cfg(feature = "db-sqlite")]
                VmBinding::Sqlite(operation) => {
                    let context = if let Some(context) = &self.sqlite_context {
                        context.clone()
                    } else {
                        let context =
                            xiao_runtime_sqlite::SqliteContext::for_request(self.db_request()?);
                        self.sqlite_context = Some(context.clone());
                        context
                    };
                    let deadline = self
                        .cancellation
                        .as_ref()
                        .and_then(super::CancellationSource::deadline);
                    let wake = self
                        .concurrency
                        .wake_token()
                        .or_else(|| {
                            self.cancellation
                                .as_ref()
                                .and_then(super::CancellationSource::wake_token)
                        })
                        .cloned();
                    context
                        .execute(operation, values, self.capabilities, deadline, wake, || {
                            self.http_control_checkpoint()?;
                            self.check_http_handlers()
                        })
                        .map(Some)
                        .map_err(|failure| match failure {
                            xiao_runtime_sqlite::Failure::Runtime(error) => Fault::Error(error),
                            xiao_runtime_sqlite::Failure::Interrupted(control) => control,
                        })
                }
                #[cfg(not(feature = "db-sqlite"))]
                VmBinding::Sqlite(_) => Err(Fault::Error(RuntimeError::new(
                    xiao_runtime::RuntimeErrorKind::Resource,
                    "DB_UNSUPPORTED",
                    "runtime.database",
                    "SQLite component disabled",
                ))),
                #[cfg(feature = "db-postgres")]
                VmBinding::Postgres(operation) => {
                    use xiao_runtime_postgres::{Failure, PgContext};
                    let request = self.db_request()?;
                    let context = self
                        .postgres_context
                        .get_or_insert_with(|| PgContext::with_request(self.clock.clone(), request))
                        .clone();
                    let mut diagnostic = None;
                    context
                        .execute_with_diagnostics(
                            operation,
                            values,
                            self.capabilities,
                            || self.http_control_checkpoint(),
                            |cause| diagnostic = Some(cause),
                        )
                        .map(Some)
                        .map_err(|e| match e {
                            Failure::Runtime(e) => Fault::Error(e),
                            Failure::Interrupted(control) => match diagnostic {
                                Some(cause) => attach_data_cleanup(control, cause, |cause| {
                                    self.record_cancelled_cleanup(cause)
                                }),
                                None => control,
                            },
                        })
                }
                #[cfg(not(feature = "db-postgres"))]
                VmBinding::Postgres(_) => Err(Fault::Error(RuntimeError::invalid_value(
                    "PostgreSQL component unavailable",
                ))),
                #[cfg(feature = "db-redis")]
                VmBinding::Redis(operation) => self.invoke_redis(operation, values),
                #[cfg(not(feature = "db-redis"))]
                VmBinding::Redis(_) => Err(Fault::Error(RuntimeError::new(
                    xiao_runtime::RuntimeErrorKind::Other,
                    "DB_UNSUPPORTED",
                    "runtime.database",
                    "当前运行时未启用 Redis 组件",
                ))),
                #[cfg(feature = "db-mysql")]
                VmBinding::Mysql(operation) => {
                    use xiao_runtime_mysql::MysqlContext;
                    let context = if let Some(context) = &self.mysql_context {
                        context.clone()
                    } else {
                        let context = MysqlContext::for_request(self.db_request()?);
                        self.mysql_context = Some(context.clone());
                        context
                    };
                    let root = self
                        .cancellation
                        .as_ref()
                        .and_then(super::CancellationSource::deadline);
                    context
                        .execute_controlled(operation, values, self.capabilities, root, || {
                            self.http_control_checkpoint()?;
                            self.check_http_handlers()
                        })
                        .map(Some)
                        .map_err(|error| match error {
                            Failure::Runtime(error) => Fault::Error(error),
                            Failure::Fatal(error) => Fault::Fatal(error),
                            Failure::Interrupted(control) => control,
                            Failure::InterruptedWithCleanup(control, cleanup) => {
                                attach_data_cleanup(control, cleanup, |cause| {
                                    self.record_cancelled_cleanup(cause)
                                })
                            }
                        })
                }
                #[cfg(not(feature = "db-mysql"))]
                VmBinding::Mysql(_) => Err(mismatch()),
                _ => unreachable!("值槽分派"),
            }
        })();
        result.map_err(|fault| attach_fault_span(fault, span.start, span.end))
    }

    #[cfg(feature = "db-redis")]
    fn invoke_redis(
        &mut self,
        operation: xiao_intrinsics::RedisOperation,
        values: &[&RuntimeValue],
    ) -> Result<Option<RuntimeValue>, Fault> {
        use xiao_runtime_redis::{RedisContext, RedisControl};

        let context = if let Some(context) = &self.redis_context {
            context.clone()
        } else {
            let context = RedisContext::for_request(self.db_request()?);
            self.redis_context = Some(context.clone());
            context
        };
        let deadline = self
            .cancellation
            .as_ref()
            .and_then(super::CancellationSource::deadline);
        let wake = self
            .concurrency
            .wake_token()
            .or_else(|| {
                self.cancellation
                    .as_ref()
                    .and_then(super::CancellationSource::wake_token)
            })
            .cloned();
        context
            .execute_controlled(
                operation,
                values,
                self.capabilities,
                RedisControl {
                    deadline,
                    wake: wake.as_ref(),
                },
                || {
                    self.http_control_checkpoint()?;
                    self.check_http_handlers()
                },
            )
            .map(Some)
            .map_err(|failure| match failure {
                Failure::Runtime(error) => Fault::Error(error),
                Failure::Interrupted(control) => control,
                Failure::InterruptedWithCleanup(control, cleanup) => {
                    attach_data_cleanup(control, cleanup, |cause| {
                        self.record_cancelled_cleanup(cause)
                    })
                }
                Failure::Fatal(error) => Fault::Fatal(error),
            })
    }

    /// 将本执行单元的控制及唤醒令牌交给 HTTP 内核。
    fn invoke_http(
        &mut self,
        operation: xiao_intrinsics::HttpOperation,
        values: &[&RuntimeValue],
    ) -> Result<Option<RuntimeValue>, Fault> {
        use xiao_runtime_http::{Failure, HttpContext};
        let context = self
            .http_context
            .get_or_insert_with(|| HttpContext::new(self.clock.clone()))
            .clone();
        let deadline = self
            .cancellation
            .as_ref()
            .and_then(super::CancellationSource::deadline);
        let wake = self
            .concurrency
            .wake_token()
            .or_else(|| {
                self.cancellation
                    .as_ref()
                    .and_then(super::CancellationSource::wake_token)
            })
            .cloned();
        context
            .execute(
                operation,
                values,
                self.capabilities,
                deadline,
                wake.as_ref(),
                || self.http_control_checkpoint(),
            )
            .map(Some)
            .map_err(|failure| match failure {
                Failure::Runtime(error) => Fault::Error(error),
                Failure::Interrupted(control) => control,
            })
    }

    /// 将原有数据内核的故障通道还原为 VM 控制。
    fn invoke_data(
        &mut self,
        operation: DataOperation,
        values: &[&RuntimeValue],
    ) -> Result<Option<RuntimeValue>, Fault> {
        xiao_runtime::data_intrinsics::execute_with_capabilities(
            operation,
            values,
            self.capabilities,
            || self.host_checkpoint(),
        )
        .map(Some)
        .map_err(|error| match error {
            Failure::Runtime(error) => Fault::Error(error),
            Failure::Fatal(error) => Fault::Fatal(error),
            Failure::Interrupted(control) => control,
            Failure::InterruptedWithCleanup(control, cleanup) => {
                attach_data_cleanup(control, cleanup, |cause| {
                    self.record_cancelled_cleanup(cause)
                })
            }
        })
    }
}

/// 把中断后的清理诊断附回取消、并发 027 或可恢复错误通道。
fn attach_data_cleanup(
    mut control: Fault,
    cleanup: RuntimeError,
    record_cancelled: impl FnOnce(RuntimeError),
) -> Fault {
    match &mut control {
        Fault::Cancelled => record_cancelled(cleanup),
        Fault::ConcurrencyCancelled(primary) | Fault::Error(primary) => {
            primary.push_suppressed(cleanup);
        }
        Fault::Fatal(_) => {}
    }
    control
}

/// 把位置和关键字实参重排到声明顺序。
fn bind_slots<'a>(
    parameters: &[(&str, ValueType)],
    arguments: &'a [BoundArgument],
) -> Option<[&'a RuntimeValue; 6]> {
    if arguments.len() != parameters.len() {
        return None;
    }
    let mut values = [None; 6];
    let mut named = false;
    for (position, argument) in arguments.iter().enumerate() {
        let slot = match argument.keyword.as_deref() {
            Some(keyword) => {
                named = true;
                parameters.iter().position(|(name, _)| *name == keyword)?
            }
            None if !named => position,
            None => return None,
        };
        if values[slot].replace(&argument.value).is_some() {
            return None;
        }
    }
    Some(values.map(|value| value.unwrap_or(&RuntimeValue::None)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use xiao_runtime::RuntimeError;

    #[test]
    /// 并发 027 与可恢复错误携带清理 suppressed，取消通道单独保存清理。
    fn interrupted_cleanup_is_preserved_for_all_control_channels() {
        for (control, concurrency) in [
            (
                Fault::ConcurrencyCancelled(RuntimeError::invalid_value("并发取消")),
                true,
            ),
            (Fault::Error(RuntimeError::invalid_value("主错误")), false),
        ] {
            let mut cancelled = None;
            let result = attach_data_cleanup(
                control,
                RuntimeError::invalid_value("清理失败"),
                |cause| cancelled = Some(cause),
            );
            assert!(cancelled.is_none());
            match result {
                Fault::ConcurrencyCancelled(primary) if concurrency => {
                    assert_eq!(primary.suppressed().len(), 1);
                    assert_eq!(primary.suppressed()[0].message(), "清理失败");
                }
                Fault::Error(primary) if !concurrency => {
                    assert_eq!(primary.suppressed().len(), 1);
                    assert_eq!(primary.suppressed()[0].message(), "清理失败");
                }
                other => panic!("{other:?}"),
            }
        }
        let mut cancelled = None;
        let result = attach_data_cleanup(
            Fault::Cancelled,
            RuntimeError::invalid_value("清理失败"),
            |cause| cancelled = Some(cause),
        );
        assert!(matches!(result, Fault::Cancelled));
        assert_eq!(cancelled.unwrap().message(), "清理失败");
    }
}
