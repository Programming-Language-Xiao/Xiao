//! 为数据模块的便携产物登记工具与规范模块指纹。

use std::collections::BTreeSet;

use xiao_artifacts::Digest256;
use xiao_bytecode::{TacOp, TacProgram};
use xiao_ir::IrProgram;

/// 从实际导入指令选出数据模块。根命名空间需保留已安装的两个候选模块。
pub(super) fn from_program(ir: &IrProgram, program: &TacProgram) -> Vec<String> {
    let imports: BTreeSet<_> = program
        .functions
        .iter()
        .flat_map(|function| &function.blocks)
        .flat_map(|block| &block.instructions)
        .filter_map(|instruction| match &instruction.op {
            TacOp::ImportModule { module, .. } => {
                xiao_standard_library::canonical_module_identity(module)
            }
            _ => None,
        })
        .collect();
    let includes_root = imports.contains(xiao_standard_library::STANDARD_LIBRARY_NAMESPACE);
    for_modules(ir, |name| includes_root || imports.contains(name))
}

/// 从已编译模块的类型化函数体和导出生成与宿主路径无关的身份。
pub(super) fn for_modules(ir: &IrProgram, included: impl Fn(&str) -> bool) -> Vec<String> {
    let mut fingerprints = ir
        .modules
        .iter()
        .filter(|module| {
            matches!(module.name.as_str(), "stdlib.json" | "stdlib.toml") && included(&module.name)
        })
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
        fingerprints.sort_unstable();
    }
    fingerprints
}
