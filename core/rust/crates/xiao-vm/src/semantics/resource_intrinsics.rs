//! 资源与进程原语的契约校验。

use super::{BoundArgument, Fault, RuntimeValue, XiaoError};

/// 校验资源 intrinsic 的静态契约，避免 VM 绑定与生成表漂移。
pub(super) fn validate_resource_contract(
    declaration: &xiao_intrinsics::IntrinsicDecl,
    parameter: xiao_intrinsics::ValueType,
    return_type: xiao_intrinsics::ValueType,
    effects: xiao_intrinsics::Effects,
) -> Result<(), Fault> {
    if declaration.abi_binding == xiao_intrinsics::AbiBinding::None
        || declaration.capability
            != match declaration.vm_binding {
                xiao_intrinsics::VmBinding::ProcessSpawn
                | xiao_intrinsics::VmBinding::ProcessWait
                | xiao_intrinsics::VmBinding::ProcessClose => xiao_intrinsics::Capability::Process,
                _ => xiao_intrinsics::Capability::Filesystem,
            }
        || declaration.signature.arity != xiao_intrinsics::Arity::One
        || declaration.signature.parameter != parameter
        || declaration.signature.return_type != return_type
        || declaration.effects != effects
    {
        return Err(Fault::Error(XiaoError::invalid_value(
            "资源 intrinsic 契约与 VM/ABI 绑定不一致",
        )));
    }
    Ok(())
}

/// 保留资源入口的一元位置参数形状；类型与宿主访问交给共用 Runtime。
pub(super) fn resource_argument(arguments: &[BoundArgument]) -> Result<&RuntimeValue, Fault> {
    match arguments {
        [argument] if argument.keyword.is_none() => Ok(&argument.value),
        _ => Err(Fault::Error(XiaoError::invalid_value(
            "资源入口必须接收一个位置参数",
        ))),
    }
}
