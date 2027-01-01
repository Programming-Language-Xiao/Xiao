//! 为便携产物登记相关标准库模块与工具指纹。

use std::collections::BTreeSet;

use xiao_artifacts::Digest256;
use xiao_bytecode::{TacOp, TacProgram};
use xiao_ir::IrProgram;

/// 从实际导入指令选出数据模块。直接保留根命名空间时覆盖其候选模块。
pub(super) fn from_program(
    ir: &IrProgram,
    program: &TacProgram,
    reachable_modules: Option<&BTreeSet<String>>,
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
    for_modules(ir, |name| {
        let reachable = reachable_modules.is_some_and(|modules| modules.contains(name));
        if name == "stdlib.archive"
            || xiao_intrinsics::DATABASE_COMPONENTS
                .iter()
                .any(|component| component.module == name)
        {
            return reachable;
        }
        // 静态链接可能移除导入指令，从调用闭包补齐实际使用的组件模块。
        includes_root
            || imports.contains(name)
            || reachable
            || (name == "stdlib.json" && imports.contains("stdlib.yaml"))
    })
}

/// 从已编译模块的类型化函数体和导出生成与宿主路径无关的身份。
pub(super) fn for_modules(ir: &IrProgram, included: impl Fn(&str) -> bool) -> Vec<String> {
    fingerprints(ir, |name| {
        (matches!(
            name,
            "stdlib.complex" | "stdlib.linalg" | "stdlib.unicode" | "stdlib.yaml"
        ) || xiao_intrinsics::value_slot_module(name).is_some()
            || xiao_intrinsics::crypto_module(name))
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

#[cfg(test)]
mod tests {
    use super::from_program;
    use crate::{FrontendCompiler, FrontendRequest};

    #[test]
    fn xiaoc_yaml_import_includes_json_dependency() {
        for source in [
            "import std.yaml as y\ny.parse(\"x: 1\")\n",
            "from stdlib import yaml as y\ny.parse(\"x: 1\")\n",
            "from stdlib.yaml import parse\nparse(\"x: 1\")\n",
        ] {
            let artifact = FrontendCompiler::new()
                .compile(&FrontendRequest::from_text(source))
                .unwrap();
            let dependencies = from_program(
                &artifact.ir,
                &xiao_bytecode::lower_program(&artifact.ir),
                None,
            );
            let modules = dependencies
                .iter()
                .filter_map(|entry| entry.split_once(":sha256="))
                .map(|(name, _)| name)
                .filter(|name| name.starts_with("stdlib."))
                .collect::<Vec<_>>();
            assert_eq!(modules, ["stdlib.json", "stdlib.yaml"], "{source}");
        }
    }
}
