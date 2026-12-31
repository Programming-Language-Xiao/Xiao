//! 借读 C ABI 接线。强引用覆盖调用，临时输入在传播状态前释放。
use super::{DynamicGenerator, VALUE_TYPE};
use crate::error::{CodegenError, Result};
use xiao_ir::{IrCallArgument, IrSpan};

impl<'a> DynamicGenerator<'a> {
    /// 求值与绑定分离；已初始化的独立out不与输入重叠，失败不读取out。
    pub(super) fn emit_cmath(
        &mut self,
        declaration: &xiao_intrinsics::IntrinsicDecl,
        arguments: &[IrCallArgument],
        span: IrSpan,
    ) -> Result<String> {
        let order =
            crate::cmath::argument_order(declaration.id.get(), arguments).ok_or_else(|| {
                CodegenError::Unsupported {
                    feature: format!("{} 参数形态", declaration.public_name),
                    span: Some(span),
                }
            })?;
        let symbol = format!("xiao_runtime_{}", declaration.public_name);
        self.emit_borrowed_intrinsic(&symbol, "cmath", arguments, order, span, true, None)
    }

    /// 降低数据与数值操作的必填借读参数及独立拥有输出槽。
    pub(super) fn emit_data(
        &mut self,
        operation: xiao_intrinsics::DataOperation,
        arguments: &[IrCallArgument],
        span: IrSpan,
    ) -> Result<String> {
        let order = crate::cmath::intrinsic_argument_order(operation.parameters(), arguments)
            .ok_or_else(|| CodegenError::Unsupported {
                feature: format!("{} 参数形态", operation.symbol()),
                span: Some(span),
            })?;
        self.emit_borrowed_intrinsic(
            operation.symbol(),
            "data",
            arguments,
            order,
            span,
            true,
            operation
                .capability()
                .bit()
                .map(|_| self.options.capabilities),
        )
    }

    /// 从冻结形参表绑定借读槽，原生入口使用当前授权掩码。
    pub(super) fn emit_capability_intrinsic(
        &mut self,
        symbol: &str,
        parameters: &[(&str, xiao_intrinsics::ValueType)],
        arguments: &[IrCallArgument],
        span: IrSpan,
    ) -> Result<String> {
        let order =
            crate::cmath::intrinsic_argument_order(parameters, arguments).ok_or_else(|| {
                CodegenError::InvalidIr {
                    message: format!("{symbol} 参数形态无效"),
                }
            })?;
        self.emit_borrowed_intrinsic(
            symbol,
            crate::artifact::value_slot_component(symbol).expect("registered capability slot"),
            arguments,
            order,
            span,
            true,
            Some(self.options.capabilities),
        )
    }

    /// 降低具有固定签名和显式授权掩码的宿主入口。
    pub(super) fn emit_host_intrinsic(
        &mut self,
        declaration: &xiao_intrinsics::IntrinsicDecl,
        arguments: &[IrCallArgument],
        span: IrSpan,
        label: &str,
    ) -> Result<String> {
        let parameters = xiao_intrinsics::time_parameters(declaration.id)
            .or_else(|| xiao_intrinsics::fs_parameters(declaration.id))
            .or_else(|| xiao_intrinsics::env_parameters(declaration.id))
            .or_else(|| xiao_intrinsics::log_parameters(declaration.id))
            .expect("活动宿主库 intrinsic 具有固定形参");
        let order =
            crate::cmath::intrinsic_argument_order(parameters, arguments).ok_or_else(|| {
                CodegenError::Unsupported {
                    feature: format!("{} 参数形态", declaration.public_name),
                    span: Some(span),
                }
            })?;
        let symbol = declaration
            .abi_binding
            .time_symbol()
            .or_else(|| declaration.abi_binding.fs_symbol())
            .or_else(|| declaration.abi_binding.env_symbol())
            .or_else(|| declaration.abi_binding.log_symbol())
            .expect("宿主库 C ABI 绑定");
        let has_out = declaration.signature.return_type != xiao_intrinsics::ValueType::None;
        self.emit_borrowed_intrinsic(
            symbol,
            label,
            arguments,
            order,
            span,
            has_out,
            Some(self.options.capabilities),
        )
    }

    /// 读取入口已接纳的快照，沿用拥有输出槽和 Runtime 错误路径。
    pub(super) fn emit_args(
        &mut self,
        declaration: &xiao_intrinsics::IntrinsicDecl,
        arguments: &[IrCallArgument],
        span: IrSpan,
    ) -> Result<String> {
        if !arguments.is_empty() {
            return Err(CodegenError::InvalidIr {
                message: format!("{} 不接受实参", declaration.public_name),
            });
        }
        let symbol = declaration
            .abi_binding
            .args_symbol()
            .expect("args C ABI 绑定");
        self.emit_borrowed_intrinsic(
            symbol,
            "args",
            arguments,
            Vec::new(),
            span,
            true,
            Some(self.options.capabilities),
        )
    }

    #[allow(clippy::too_many_arguments)]
    fn emit_borrowed_intrinsic(
        &mut self,
        symbol: &str,
        label: &str,
        arguments: &[IrCallArgument],
        order: Vec<usize>,
        span: IrSpan,
        has_out: bool,
        capabilities: Option<u64>,
    ) -> Result<String> {
        let mut types = vec!["ptr"; arguments.len() + usize::from(has_out)];
        if capabilities.is_some() {
            types.push("i64");
        }
        let types = types.join(", ");
        self.declarations
            .insert(format!("declare i32 @{symbol}({types})"));
        let mut slots = Vec::new();
        for _ in arguments {
            let slot = self.next_temp();
            self.emit(format!("  {slot} = alloca {VALUE_TYPE}"));
            self.emit(format!("  store {VALUE_TYPE} zeroinitializer, ptr {slot}"));
            slots.push(slot);
        }
        let failed = self.next_label(&format!("{label}.arguments.fail"));
        let ready = self.next_label(&format!("{label}.arguments.ready"));
        self.push_error_context(failed.clone());
        for (arg, slot) in arguments.iter().zip(&slots) {
            let value = self.emit_expression(&arg.value)?;
            self.store_call_argument(&arg.value, &arg.value, &value, slot);
        }
        self.pop_error_context();
        self.emit(format!("  br label %{ready}"));
        self.terminated = true;
        self.emit_label(&failed);
        let release = self.value_release_symbol();
        for slot in slots.iter().rev() {
            self.emit(format!("  call void @{release}(ptr {slot})"));
        }
        self.emit(format!("  br label %{}", self.error_target()));
        self.terminated = true;
        self.emit_label(&ready);
        let out = has_out.then(|| {
            let out = self.next_temp();
            self.emit(format!("  {out} = alloca {VALUE_TYPE}"));
            self.emit(format!("  store {VALUE_TYPE} zeroinitializer, ptr {out}"));
            out
        });
        let mut inputs = order
            .iter()
            .map(|&i| format!("ptr {}", slots[i]))
            .collect::<Vec<_>>();
        if let Some(out) = &out {
            inputs.push(format!("ptr {out}"));
        }
        if let Some(capabilities) = capabilities {
            inputs.push(format!("i64 {capabilities}"));
        }
        let inputs = inputs.join(", ");
        let status = self.next_temp();
        self.emit(format!("  {status} = call i32 @{symbol}({inputs})"));
        for slot in slots.iter().rev() {
            self.emit(format!("  call void @{release}(ptr {slot})"));
        }
        let ok = self.next_label(&format!("{label}.ok"));
        let error = self.next_label(&format!("{label}.error"));
        let fatal = self.next_label(&format!("{label}.abi.failure"));
        let extra_errors = match label {
            "data" => format!(" i32 5, label %{error} i32 8, label %{error}"),
            "env" | "log" | "crypto" | "http" | "sqlite" | "postgres" | "redis" | "mysql" => {
                format!(" i32 8, label %{error}")
            }
            _ => String::new(),
        };
        self.emit(format!(
            "  switch i32 {status}, label %{fatal} [ i32 0, label %{ok} i32 6, label %{error}{extra_errors} ]"
        ));
        self.terminated = true;
        self.emit_label(&fatal);
        if let Some(out) = &out {
            self.emit(format!("  call void @{release}(ptr {out})"));
        }
        self.emit("  call void @xiao_runtime_fatal_abi()".to_owned());
        self.emit("  unreachable".to_owned());
        self.terminated = true;
        self.emit_label(&error);
        if let Some(out) = &out {
            self.emit(format!("  call void @{release}(ptr {out})"));
        }
        self.emit(format!(
            "  call i32 @xiao_runtime_error_attach_span(i64 {}, i64 {})",
            span.start, span.end
        ));
        self.emit(format!("  br label %{}", self.error_target()));
        self.terminated = true;
        self.emit_label(&ok);
        match out {
            Some(out) => {
                let result = self.next_temp();
                self.emit(format!("  {result} = load {VALUE_TYPE}, ptr {out}"));
                Ok(result)
            }
            None => Ok("zeroinitializer".to_owned()),
        }
    }
}
