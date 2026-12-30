//! 为数据模块的便携产物登记工具与规范模块指纹。

use std::collections::BTreeSet;

use xiao_artifacts::Digest256;
use xiao_bytecode::{TacOp, TacProgram};
use xiao_ir::IrProgram;

/// 从实际导入指令选出数据模块。直接保留根命名空间时覆盖其候选模块。
pub(super) fn from_program(
    ir: &IrProgram,
    program: &TacProgram,
    components: Option<&BTreeSet<String>>,
) -> Vec<String> {
    let imports: BTreeSet<_> = program
        .functions
        .iter()
        .flat_map(|function| &function.blocks)
        .flat_map(|block| {
            block
                .instructions
                .iter()
                .enumerate()
                .filter_map(|(index, instruction)| {
                    let TacOp::ImportModule { module, .. } = &instruction.op else {
                        return None;
                    };
                    let identity = xiao_standard_library::canonical_module_identity(module)?;
                    // 选择导入的两条指令共用源码跨度和导入结果寄存器。
                    if identity == xiao_standard_library::STANDARD_LIBRARY_NAMESPACE
                        && let Some(selection) = block.instructions.get(index + 1)
                        && selection.span == instruction.span
                        && let TacOp::MemberGet { object, member } = &selection.op
                        && Some(*object) == instruction.dst
                        && let Some(name) = member.strip_prefix("ascii:")
                    {
                        return Some(format!("{identity}.{name}"));
                    }
                    Some(identity)
                })
        })
        .collect();
    let includes_root = imports.contains(xiao_standard_library::STANDARD_LIBRARY_NAMESPACE);
    fingerprints(ir, |name| {
        if xiao_intrinsics::DATABASE_COMPONENTS
            .iter()
            .any(|component| component.module == name)
        {
            return components.is_some_and(|set| set.contains(name));
        }
        (includes_root
            || imports.contains(name)
            || components.is_some_and(|set| set.contains(name)))
            && (xiao_intrinsics::value_slot_module(name).is_some()
                || xiao_intrinsics::crypto_module(name))
    })
}

/// 从已编译模块的类型化函数体和导出生成与宿主路径无关的身份。
pub(super) fn for_modules(ir: &IrProgram, included: impl Fn(&str) -> bool) -> Vec<String> {
    fingerprints(ir, |name| {
        (xiao_intrinsics::value_slot_module(name).is_some() || xiao_intrinsics::crypto_module(name))
            && included(name)
    })
}

/// 汇总当前载体选中的标准库定义及其共享工具身份。
fn fingerprints(ir: &IrProgram, included: impl Fn(&str) -> bool) -> Vec<String> {
    let uses_crypto = ir
        .modules
        .iter()
        .any(|module| included(&module.name) && xiao_intrinsics::crypto_module(&module.name));
    let mut fingerprints = ir
        .modules
        .iter()
        .filter(|module| included(&module.name))
        .map(|module| {
            let definition = serde_json::to_vec(&(&module.body, &module.symbols))
                .expect("类型化模块包含可序列化定义");
            format!(
                "{}:sha256={}",
                module.name,
                Digest256::of_bytes(&definition)
            )
        })
        .collect::<Vec<_>>();
    if !fingerprints.is_empty() {
        let declaration = xiao_intrinsics::DECLARATION_SOURCE.replace("\r\n", "\n");
        fingerprints.push(format!(
            "intrinsics:sha256={}",
            Digest256::of_bytes(declaration.as_bytes())
        ));
        fingerprints.push(format!("generator:{}", xiao_codegen_llvm::CODEGEN_VERSION));
        fingerprints.push(format!(
            "stdlib-interface:{}",
            xiao_standard_library::STDLIB_INTERFACE_VERSION
        ));
        if uses_crypto {
            fingerprints.push(xiao_codegen_llvm::crypto_dependency_fingerprint());
        }
        fingerprints.sort_unstable();
    }
    fingerprints.extend(ir.import_fingerprints.iter().cloned());
    fingerprints.sort_unstable();
    fingerprints.dedup();
    fingerprints
}
