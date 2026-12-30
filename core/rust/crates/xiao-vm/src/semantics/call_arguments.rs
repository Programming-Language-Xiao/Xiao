//! TAC 运行期的位置、关键字和变长实参绑定。

use super::{
    BoundArgument, Carrier, Fault, Frame, RuntimeValue, TacFunction, TacProgram, Vm, VmEventSink,
};
use xiao_bytecode::TacArgument;

impl<C: Carrier, S: VmEventSink> Vm<'_, C, S> {
    /// 按 TAC 顺序求值实参，保留给绑定器使用的关键字。
    pub(super) fn bind(&mut self, arguments: &[TacArgument]) -> Result<Vec<BoundArgument>, Fault> {
        let mut bound = Vec::with_capacity(arguments.len());
        for argument in arguments {
            bound.push(BoundArgument {
                keyword: argument.name.clone(),
                value: self.read(argument.value)?,
            });
        }
        Ok(bound)
    }
}

/// 按调用签名把实参绑定到形参寄存器。
///
/// 位置实参按声明顺序填充；关键字实参按形参名重排——这正是 R1 冻结的
/// 「关键字参数由被调用方按名重排」，调用方只写实际提供的槽位。
pub(super) fn bind_arguments<C: Carrier>(
    function: &TacFunction,
    program: &TacProgram,
    frame: &mut Frame<C>,
    arguments: &[BoundArgument],
) -> Result<(), Fault> {
    use xiao_bytecode::sig::ParamKind;
    use xiao_ir::IrType;
    use xiao_runtime::{ArrayHandle, DictHandle, DictKind};

    let signature = function.signature.and_then(|id| program.signatures.get(id));
    let mut next_positional = 0_usize;
    let mut var_args = Vec::new();
    let mut keyword_args = Vec::new();
    for argument in arguments {
        let slot = match &argument.keyword {
            None => {
                if signature
                    .is_some_and(|signature| signature.var_args_slot == Some(next_positional))
                {
                    super::array_intrinsics::reject_request_handle(&argument.value)
                        .map_err(Fault::Error)?;
                    var_args.push(argument.value.clone());
                    continue;
                }
                let slot = next_positional;
                next_positional = next_positional.saturating_add(1);
                slot
            }
            Some(name) => {
                let slot = signature.and_then(|signature| {
                    signature
                        .parameter_names
                        .iter()
                        .enumerate()
                        .position(|(index, item)| {
                            item == name
                                && !matches!(
                                    signature.parameter_kinds[index],
                                    ParamKind::VarArgs | ParamKind::VarKeywords
                                )
                        })
                });
                if slot.is_none()
                    && signature.is_some_and(|signature| signature.kw_args_slot.is_some())
                {
                    super::array_intrinsics::reject_request_handle(&argument.value)
                        .map_err(Fault::Error)?;
                    keyword_args.push((name.clone(), argument.value.clone()));
                    continue;
                }
                slot.unwrap_or(usize::MAX)
            }
        };
        let request_type = match signature.and_then(|signature| signature.parameter_types.get(slot))
        {
            Some(IrType::Secret) => Some("Secret"),
            Some(IrType::AeadKey) => Some("AeadKey"),
            Some(IrType::TlsSession) => Some("TlsSession"),
            Some(IrType::HttpClient) => Some("HttpClient"),
            Some(IrType::HttpResponse) => Some("HttpResponse"),
            Some(IrType::RedisConnection) => Some("RedisConnection"),
            Some(IrType::RedisResult) => Some("RedisResult"),
            Some(IrType::HttpServer) => Some("HttpServer"),
            Some(IrType::HttpRequest) => Some("HttpRequest"),
            Some(IrType::SqliteConn) => Some("SqliteConn"),
            Some(IrType::SqliteStmt) => Some("SqliteStmt"),
            Some(IrType::SqliteTx) => Some("SqliteTx"),
            Some(IrType::SqliteResult) => Some("SqliteResult"),
            Some(IrType::PostgresConn) => Some("PostgresConn"),
            Some(IrType::PostgresTx) => Some("PostgresTx"),
            Some(IrType::PostgresStmt) => Some("PostgresStmt"),
            Some(IrType::PostgresResult) => Some("PostgresResult"),
            Some(IrType::MysqlConn) => Some("MysqlConn"),
            Some(IrType::MysqlStmt) => Some("MysqlStmt"),
            Some(IrType::MysqlTx) => Some("MysqlTx"),
            Some(IrType::MysqlResult) => Some("MysqlResult"),
            _ => None,
        };
        if let Some(expected) = request_type {
            if argument.value.type_name() != expected {
                return Err(Fault::Error(xiao_runtime::RuntimeError::type_mismatch(
                    expected,
                    "实参槽",
                )));
            }
        } else if argument.value.is_request_handle() {
            return Err(Fault::Error(xiao_runtime::RuntimeError::type_mismatch(
                "静态请求句柄参数",
                argument.value.type_name(),
            )));
        }
        if let Some(register) = function.parameters.get(slot) {
            frame.carrier.write(*register, argument.value.clone());
        }
    }
    if let Some(signature) = signature {
        if let Some(register) = signature
            .var_args_slot
            .and_then(|slot| function.parameters.get(slot))
        {
            let array = ArrayHandle::new(var_args).map_err(Fault::Error)?;
            frame.carrier.write(*register, RuntimeValue::Array(array));
        }
        if let Some(register) = signature
            .kw_args_slot
            .and_then(|slot| function.parameters.get(slot))
        {
            let dictionary =
                DictHandle::new(DictKind::Table, keyword_args).map_err(Fault::Error)?;
            frame
                .carrier
                .write(*register, RuntimeValue::DictTable(dictionary));
        }
    }
    Ok(())
}
