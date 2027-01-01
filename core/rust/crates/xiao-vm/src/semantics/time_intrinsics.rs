//! time 的 TAC 调用适配与 VM 运行控制。

use super::{BoundArgument, Carrier, Fault, Vm, VmEventSink, attach_fault_span};
use xiao_intrinsics::{IntrinsicDecl, VmBinding, time_parameters};
use xiao_runtime::{RuntimeError, RuntimeValue, time};

impl<C: Carrier, S: VmEventSink> Vm<'_, C, S> {
    /// 取出宿主操作在根取消时保存的清理报告。
    pub(crate) fn take_cancelled_cleanup(&mut self) -> Option<xiao_diagnostics::ReportRecord> {
        self.cancelled_cleanup.take().map(|error| error.report())
    }

    /// Keep a secondary diagnostic while a root interruption unwinds host operations.
    pub(super) fn record_cancelled_cleanup(&mut self, error: RuntimeError) {
        if let Some(first) = &mut self.cancelled_cleanup {
            first.push_suppressed(error);
        } else {
            self.cancelled_cleanup = Some(error);
        }
    }

    /// 把 Runtime 或运行控制的故障关联到语言调用区间。
    pub(super) fn execute_time(
        &mut self,
        declaration: &IntrinsicDecl,
        arguments: &[BoundArgument],
        span: xiao_ir::IrSpan,
    ) -> Result<Option<RuntimeValue>, Fault> {
        self.time_value(declaration, arguments)
            .map(Some)
            .map_err(|fault| attach_fault_span(fault, span.start, span.end))
    }

    /// 绑定已求值的实参，并按调用类型、能力、域的顺序执行。
    fn time_value(
        &mut self,
        declaration: &IntrinsicDecl,
        arguments: &[BoundArgument],
    ) -> Result<RuntimeValue, Fault> {
        let mismatch = || Fault::Error(RuntimeError::type_mismatch("time 必填形参", "调用形态"));
        let parameters = time_parameters(declaration.id).ok_or_else(mismatch)?;
        if parameters.len() != arguments.len() {
            return Err(mismatch());
        }
        let mut values = [None; 2];
        let mut named = false;
        for (position, argument) in arguments.iter().enumerate() {
            let slot = match &argument.keyword {
                Some(keyword) => {
                    named = true;
                    parameters
                        .iter()
                        .position(|(name, _)| name == keyword)
                        .ok_or_else(mismatch)?
                }
                None if !named => position,
                None => return Err(mismatch()),
            };
            if values[slot].replace(&argument.value).is_some() {
                return Err(mismatch());
            }
        }
        let number = if parameters.len() == 2 {
            Some(time::int_argument(values[0].ok_or_else(mismatch)?).map_err(Fault::Error)?)
        } else {
            None
        };
        let unit = time::unit_argument(values[parameters.len() - 1].ok_or_else(mismatch)?)
            .map_err(Fault::Error)?;
        if declaration.capability == xiao_intrinsics::Capability::Clock {
            time::require_clock(self.capabilities).map_err(Fault::Error)?;
        }
        let unit = unit
            .with_str(time::TimeUnit::parse)
            .and_then(|result| result)
            .map_err(Fault::Error)?;
        match declaration.vm_binding {
            VmBinding::TimeUtcNow => self
                .clock
                .utc_now(unit)
                .map(RuntimeValue::Int)
                .map_err(Fault::Error),
            VmBinding::TimeMonotonic => self
                .clock
                .monotonic(unit)
                .map(RuntimeValue::Int)
                .map_err(Fault::Error),
            VmBinding::TimeFormatUtc => time::format_utc(number.ok_or_else(mismatch)?, unit)
                .map(RuntimeValue::Str)
                .map_err(Fault::Error),
            VmBinding::TimeSleep => {
                let duration = time::sleep_duration(number.ok_or_else(mismatch)?, unit)
                    .map_err(Fault::Error)?;
                let clock = self.clock.clone();
                let stopped = clock
                    .sleep(duration, || self.host_checkpoint().err())
                    .map_err(Fault::Error)?;
                stopped.map_or(Ok(RuntimeValue::None), Err)
            }
            _ => Err(mismatch()),
        }
    }

    /// 宿主操作按显式取消、子任务取消、驱动截止顺序检查。
    pub(super) fn host_checkpoint(&mut self) -> Result<(), Fault> {
        if self
            .cancellation
            .as_ref()
            .is_some_and(|source| source.cancellation_requested())
        {
            return Err(Fault::Cancelled);
        }
        self.concurrent_checkpoint()?;
        if self
            .cancellation
            .as_ref()
            .is_some_and(|source| source.deadline_reached())
        {
            return Err(Fault::Cancelled);
        }
        self.check_http_handlers()
    }

    /// HTTP 端先保留根控制身份，再探测子任务取消。
    pub(super) fn http_control_checkpoint(&mut self) -> Result<(), Fault> {
        if self
            .cancellation
            .as_ref()
            .is_some_and(super::CancellationSource::is_cancelled)
        {
            return Err(Fault::Cancelled);
        }
        self.concurrent_checkpoint()
    }

    /// 在既有指令安全点检查活动服务端交换，异常交给当前帧展开。
    pub(super) fn http_instruction_checkpoint(&mut self) -> Result<(), Fault> {
        if self.http_context.is_some()
            && self.options.checkpoints_enabled
            && self.checkpoint_counter.get() % self.options.checkpoint_interval as u64 == 0
        {
            self.http_control_checkpoint()?;
            self.check_http_handlers()?;
        }
        Ok(())
    }

    /// 在非 HTTP 宿主操作的安全点同样检查待回复交换。
    pub(super) fn check_http_handlers(&self) -> Result<(), Fault> {
        if let Some(context) = &self.http_context {
            context.check_handlers().map_err(Fault::Error)?;
        }
        Ok(())
    }
}
