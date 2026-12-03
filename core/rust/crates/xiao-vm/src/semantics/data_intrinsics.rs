//! 绑定数据调用参数，并将 VM 检查点交给共享的 Runtime 实现。

use super::{BoundArgument, Carrier, Fault, Vm, VmEventSink, attach_fault_span};
use xiao_intrinsics::DataOperation;
use xiao_runtime::{RuntimeError, RuntimeValue, data_intrinsics::Failure};

impl<C: Carrier, S: VmEventSink> Vm<'_, C, S> {
    /// 以必填参数的声明顺序借读值，保留错误和根中断的原始身份。
    pub(super) fn execute_data(
        &mut self,
        operation: DataOperation,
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
            let parameters = operation.parameters();
            if arguments.len() != parameters.len() {
                return Err(mismatch());
            }
            let mut values = [None; 4];
            let mut named = false;
            for (position, argument) in arguments.iter().enumerate() {
                let slot = match argument.keyword.as_deref() {
                    Some(keyword) => {
                        named = true;
                        parameters
                            .iter()
                            .position(|(name, _)| *name == keyword)
                            .ok_or_else(mismatch)?
                    }
                    None if !named => position,
                    None => return Err(mismatch()),
                };
                if values[slot].replace(&argument.value).is_some() {
                    return Err(mismatch());
                }
            }
            let values = values.map(|value| value.unwrap_or(&RuntimeValue::None));
            xiao_runtime::data_intrinsics::execute(operation, &values[..parameters.len()], || {
                self.host_checkpoint()
            })
            .map(Some)
            .map_err(|error| match error {
                Failure::Runtime(error) => Fault::Error(error),
                Failure::Fatal(error) => Fault::Fatal(error),
                Failure::Interrupted(control) => control,
            })
        })();
        result.map_err(|fault| attach_fault_span(fault, span.start, span.end))
    }
}
